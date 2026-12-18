//! H10 dual-entry consistency: stdin CodeGeneratorRequest -> stdout
//! CodeGeneratorResponse must produce the same corpus as @fdset batch mode.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use modukit_codegen::descriptor::decode_file_descriptor_set;
use modukit_codegen::generate;
use modukit_codegen::plugin::run_plugin_request;
use modukit_codegen::wire::{FieldCursor, Reader, WireValue};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("crate under <repo>/crates")
        .to_path_buf()
}

fn fdsets() -> Vec<PathBuf> {
    let contracts = repo_root().join("contracts");
    vec![
        contracts.join("org.modukit.runtime.proto.fdset"),
        contracts.join("com.modukit.demo.proto.fdset"),
    ]
}

fn encode_varint(mut value: u64, out: &mut Vec<u8>) {
    loop {
        let byte = (value & 0x7f) as u8;
        value >>= 7;
        if value == 0 {
            out.push(byte);
            break;
        }
        out.push(byte | 0x80);
    }
}

fn ld(number: u32, payload: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    encode_varint(u64::from((number << 3) | 2), &mut out);
    encode_varint(payload.len() as u64, &mut out);
    out.extend_from_slice(payload);
    out
}

fn make_request(fdsets: &[PathBuf], include_names: bool) -> Vec<u8> {
    let mut request = Vec::new();
    for path in fdsets {
        let bytes = std::fs::read(path).unwrap();
        let files = decode_file_descriptor_set(&bytes).unwrap();
        let mut r = Reader::new(&bytes);
        let mut cur = FieldCursor::new(&mut r);
        let mut raws = Vec::new();
        while let Some((num, value)) = cur.next_field().unwrap() {
            if num == 1 {
                raws.push(value.as_len_bytes().unwrap().to_vec());
            }
        }
        assert_eq!(raws.len(), files.len());
        for (file, raw) in files.iter().zip(raws) {
            if include_names {
                request.extend(ld(1, file.name.as_bytes()));
            }
            request.extend(ld(15, &raw));
        }
    }
    request
}

fn decode_response(buf: &[u8]) -> Vec<(String, String)> {
    let mut r = Reader::new(buf);
    let mut cur = FieldCursor::new(&mut r);
    let mut files = Vec::new();
    while let Some((num, value)) = cur.next_field().unwrap() {
        if num != 15 {
            continue;
        }
        let payload = value.as_len_bytes().unwrap();
        let mut fr = Reader::new(payload);
        let mut fcur = FieldCursor::new(&mut fr);
        let mut name = String::new();
        let mut content = String::new();
        while let Some((fnum, fval)) = fcur.next_field().unwrap() {
            match fnum {
                1 => name = fval.as_len_str().unwrap().to_string(),
                15 => content = fval.as_len_str().unwrap().to_string(),
                _ => {}
            }
        }
        files.push((name, content));
    }
    files.sort();
    files
}

#[test]
fn plugin_and_batch_modes_produce_identical_corpus() {
    let fdsets = fdsets();
    let request = make_request(&fdsets, true);
    let response = run_plugin_request(&request).expect("plugin request");
    let mut plugin_files = decode_response(&response);
    plugin_files.sort();

    let out_dir = std::env::temp_dir().join(format!("modukit-plugin-dual-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out_dir);
    let written = generate(&fdsets, &out_dir).expect("batch generate");
    let mut batch_files: Vec<(String, String)> = written
        .iter()
        .map(|p| {
            (
                p.file_name().unwrap().to_str().unwrap().to_string(),
                std::fs::read_to_string(p).unwrap(),
            )
        })
        .collect();
    batch_files.sort();
    assert_eq!(plugin_files, batch_files, "dual-entry corpus drifted");
    let _ = std::fs::remove_dir_all(&out_dir);
}

#[test]
fn binary_stdin_stdout_plugin_mode_emits_binary_response() {
    let request = make_request(&fdsets(), true);
    let mut child = Command::new(env!("CARGO_BIN_EXE_protoc-gen-modukit"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn plugin binary");
    child.stdin.take().unwrap().write_all(&request).unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let files = decode_response(&out.stdout);
    assert!(
        files.iter().any(|(name, _)| name == "com_modukit_demo.rs"),
        "response missing demo skeleton: {files:?}"
    );
    assert!(
        !String::from_utf8_lossy(&out.stdout).contains("wrote "),
        "plugin stdout must stay pure response bytes"
    );
}

#[test]
fn plugin_mode_filters_to_file_to_generate() {
    let fdsets = fdsets();
    // Build a request with only the demo file requested (runtime descriptor
    // still present as context).
    let demo_name = decode_file_descriptor_set(&std::fs::read(&fdsets[1]).unwrap()).unwrap()[0]
        .name
        .clone();
    let mut request = Vec::new();
    request.extend(ld(1, demo_name.as_bytes()));
    for path in &fdsets {
        let bytes = std::fs::read(path).unwrap();
        let mut r = Reader::new(&bytes);
        let mut cur = FieldCursor::new(&mut r);
        while let Some((num, value)) = cur.next_field().unwrap() {
            if num == 1 {
                let raw = match value {
                    WireValue::Len(b) => b,
                    _ => panic!("unexpected"),
                };
                request.extend(ld(15, &raw));
            }
        }
    }
    let response = run_plugin_request(&request).unwrap();
    let files = decode_response(&response);
    assert!(files.iter().any(|(n, _)| n == "com_modukit_demo.rs"));
    assert!(
        files
            .iter()
            .all(|(n, _)| !n.starts_with("org_modukit_runtime"))
    );
}
