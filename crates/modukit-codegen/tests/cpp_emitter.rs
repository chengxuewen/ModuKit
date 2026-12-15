//! Stage-4 M1 lane #3: C++ emitter golden tests (ruling C++-3, both faces).
//!
//! Face A (bundle): `generate` also emits a `<module>.hpp` bundle skeleton
//! beside the existing Rust/C outputs, wired to the stock protoc C++
//! generated headers (`--cpp_out` output is consumed AS-IS per C++-1 -
//! this emitter writes includes/dispatch, never redefines messages).
//! Face B (embed): `emit_embed_hpp` turns the checked-in contract original
//! `contracts/modukit_embed.h` into a C++ RAII wrapper header.
//!
//! Goldens live in `testdata/golden/` beside the M4 corpus and follow the
//! same byte-compare + regen discipline; the smoke legs compile the emitted
//! text with the pinned pixi-env compiler and skip cleanly without one.

// D104 T2.4: test-scaffolding file; the clippy.toml allow-*-in-tests valve
// exempts #[test] fn bodies only, not plain helper fns in a tests/ target
// (clippy 0.1.99), so the exemption lands here. Production stays denied.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};

use modukit_codegen::{emit_bundle_hpp, emit_embed_hpp, generate};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("crate lives under <repo>/crates/")
        .to_path_buf()
}

fn ledger_fdsets() -> Vec<PathBuf> {
    let contracts = repo_root().join("contracts");
    vec![
        contracts.join("org.modukit.runtime.proto.fdset"),
        contracts.join("com.modukit.demo.proto.fdset"),
    ]
}

#[test]
fn cpp_plugin_face_matches_golden() {
    let root = repo_root();
    let out_dir =
        std::env::temp_dir().join(format!("modukit-codegen-cpp-golden-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out_dir);

    let written = generate(&ledger_fdsets(), &out_dir).expect("generate succeeds");
    let name = "com_modukit_demo.hpp";
    let produced = written
        .iter()
        .find(|p| p.file_name().and_then(|n| n.to_str()) == Some(name))
        .unwrap_or_else(|| panic!("{name} not among generated files: {written:?}"));

    let golden = root
        .join("crates/modukit-codegen/testdata/golden")
        .join(name);
    let produced_bytes = std::fs::read(produced).expect("produced .hpp readable");
    let golden_bytes = std::fs::read(&golden).unwrap_or_else(|e| {
        panic!(
            "golden {} missing (pixi run regen-golden): {e}",
            golden.display()
        )
    });
    assert_eq!(
        produced_bytes, golden_bytes,
        "golden drift in {name} (rerun `pixi run regen-golden` and review the diff)"
    );
    let _ = std::fs::remove_dir_all(&out_dir);
}

#[test]
fn embed_wrapper_matches_golden() {
    let root = repo_root();
    let header = root.join("contracts/modukit_embed.h");
    let text = std::fs::read_to_string(&header).expect("checked-in embed header present");
    let produced = emit_embed_hpp(&text).expect("embed wrapper emits");

    let golden = root
        .join("crates/modukit-codegen/testdata/golden")
        .join("modukit_embed.hpp");
    let golden_text = std::fs::read_to_string(&golden).unwrap_or_else(|e| {
        panic!(
            "golden {} missing (pixi run regen-golden): {e}",
            golden.display()
        )
    });
    assert_eq!(
        produced, golden_text,
        "embed wrapper golden drifted (rerun `pixi run regen-golden` and review the diff)"
    );
}

#[test]
fn bundle_wrapper_matches_golden() {
    // Stage-5 N1: the host-table wrapper rides the same byte-compare
    // discipline; regen is the --bundle_header banner recipe (main door).
    let root = repo_root();
    let text =
        std::fs::read_to_string(root.join("contracts/modukit_bundle.h")).expect("bundle header");
    let produced = emit_bundle_hpp(&text).expect("bundle wrapper emits");
    let golden = root
        .join("crates/modukit-codegen/testdata/golden")
        .join("modukit_bundle.hpp");
    let golden_text = std::fs::read_to_string(&golden).unwrap_or_else(|e| {
        panic!(
            "golden {} missing (see the --bundle_header regen banner): {e}",
            golden.display()
        )
    });
    assert_eq!(
        produced, golden_text,
        "bundle wrapper golden drifted (rerun the --bundle_header regen and review)"
    );
}

#[test]
fn bundle_wrapper_tracks_the_v2_slots() {
    // Structural pin (tripwire): HostAbiV2 is the 3-field v1 prefix plus
    // exactly the four mailbox slots (D96 ruling 2/5); the wrapper carries
    // one forwarder per slot. Counts move only through a D83-class hearing.
    let root = repo_root();
    let header = std::fs::read_to_string(root.join("contracts/modukit_bundle.h")).unwrap();
    let mut in_v2 = false;
    let fields: Vec<&str> = header
        .lines()
        .filter_map(|l| {
            let t = l.trim();
            if t.starts_with("typedef struct modukit_host_abi_v2 {") {
                in_v2 = true;
                return None;
            }
            if in_v2 && t.starts_with('}') {
                in_v2 = false;
                return None;
            }
            if in_v2 && t.ends_with(';') && !t.starts_with('/') && !t.starts_with('*') {
                t.trim_end_matches(';')
                    .rsplit(' ')
                    .next()
                    .map(|n| n.trim_start_matches('*'))
            } else {
                None
            }
        })
        .collect();
    assert_eq!(
        fields,
        [
            "size",
            "user",
            "register_service",
            "bus_publish",
            "bus_subscribe",
            "bus_recv",
            "bus_unsubscribe"
        ],
        "HostAbiV2 field set/order moved"
    );
    let produced = emit_bundle_hpp(&header).unwrap();
    for verb in [
        "bus_publish",
        "bus_subscribe",
        "bus_recv",
        "bus_unsubscribe",
    ] {
        assert!(
            produced.contains(&format!("int32_t {verb}(")),
            "host wrapper lacks the {verb} forwarder"
        );
    }
    assert!(
        produced.contains("int64_t register_service("),
        "v1 prefix verb missing"
    );
}

#[test]
fn bundle_wrapper_tracks_the_v4_context_view() {
    // Structural pin (D1/H1): the hand-written C++ context view is pinned
    // against the header struct's function-pointer member list; a new slot
    // or a renamed member must fail this cell before the golden drifts.
    let root = repo_root();
    let header = std::fs::read_to_string(root.join("contracts/modukit_bundle.h")).unwrap();
    let mut in_ctx = false;
    let mut members = Vec::new();
    for line in header.lines() {
        let t = line.trim();
        if t.starts_with("struct modukit_runtime_context_v1 {") {
            in_ctx = true;
            continue;
        }
        if in_ctx && t.starts_with('}') {
            in_ctx = false;
            continue;
        }
        if !in_ctx {
            continue;
        }
        if let Some(start) = t.find("(*") {
            let rest = &t[start + 2..];
            if let Some(end) = rest.find(')') {
                members.push(rest[..end].to_string());
            }
        }
    }
    assert_eq!(
        members,
        [
            "log",
            "register_service",
            "find_services",
            "call",
            "get_config"
        ],
        "modukit_runtime_context_v1 fn-pointer members moved"
    );
    let produced = emit_bundle_hpp(&header).unwrap();
    assert!(
        produced.contains("acquire_context") && produced.contains("has_context()"),
        "host wrapper lacks the v4 acquire_context door"
    );
    for verb in members {
        assert!(
            produced.contains(&format!("ctx_->{verb}(")),
            "v4 context wrapper lacks the {verb} forwarder"
        );
    }
    assert!(
        produced.contains("MODUKIT_RUNTIME_CONTEXT_VERSION"),
        "context handshake guard missing"
    );
}

#[test]
fn embed_wrapper_tracks_the_real_header_verbs() {
    // Structural pin: the wrapper must carry one method per header verb, in
    // declaration order (26 verbs after the S1 find_services and D115
    // event_fd tail-adds; D83 tail-add keeps order and increments this pin
    // deliberately).
    let root = repo_root();
    let header = std::fs::read_to_string(root.join("contracts/modukit_embed.h")).unwrap();
    let produced = emit_embed_hpp(&header).unwrap();
    let header_verbs: Vec<&str> = header
        .lines()
        .filter_map(|l| l.strip_prefix("int32_t modukit_"))
        .map(|l| l.split('(').next().expect("verb name before ("))
        .collect();
    assert_eq!(header_verbs.len(), 26, "HostEmbedV1 verb count moved");
    for verb in header_verbs {
        assert!(
            produced.contains(&format!("modukit_{verb}(")),
            "wrapper lacks a method for verb modukit_{verb}"
        );
    }
    // The version probe rides the wrapper too (handshake discipline).
    assert!(
        produced.contains("modukit_embed_abi_version"),
        "wrapper lacks the version probe"
    );
}

#[test]
fn emitted_cpp_passes_fsyntax_only() {
    // Smoke: the emitted bundle face + the emitted embed wrapper must be
    // compilable C++ under the pinned pixi-env compiler. Skips cleanly when
    // no compiler is on PATH (the pinned env has one; lane #2 proved it).
    let root = repo_root();
    let out_dir =
        std::env::temp_dir().join(format!("modukit-codegen-cpp-smoke-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out_dir);
    std::fs::create_dir_all(&out_dir).unwrap();

    // The bundle face includes the stock protoc C++ header for the same
    // package; for the smoke we pre-generate that header with the pinned
    // protoc into the same temp dir.
    let contracts = root.join("contracts");
    let pb = protoc_cpp_out(&contracts, &out_dir);
    if !pb {
        eprintln!("SKIP: protoc (pinned pixi env) unavailable; compile smoke not run");
        let _ = std::fs::remove_dir_all(&out_dir);
        return;
    }

    let written = generate(&ledger_fdsets(), &out_dir).expect("generate succeeds");
    let face = written
        .iter()
        .find(|p| p.extension().and_then(|e| e.to_str()) == Some("hpp"))
        .expect("bundle-face .hpp emitted");
    let embed_text =
        std::fs::read_to_string(contracts.join("modukit_embed.h")).expect("embed header");
    // The wrapper's quoted include finds the contract header beside it -
    // mirror that layout in the temp dir (a real consumer ships both).
    std::fs::copy(
        contracts.join("modukit_embed.h"),
        out_dir.join("modukit_embed.h"),
    )
    .expect("copy embed header into smoke dir");
    let embed_hpp = out_dir.join("modukit_embed.hpp");
    std::fs::write(&embed_hpp, emit_embed_hpp(&embed_text).unwrap()).unwrap();
    // Stage-5 N1: the bundle-face host wrapper rides the same smoke leg.
    std::fs::copy(
        contracts.join("modukit_bundle.h"),
        out_dir.join("modukit_bundle.h"),
    )
    .expect("copy bundle header into smoke dir");
    let bundle_text =
        std::fs::read_to_string(contracts.join("modukit_bundle.h")).expect("bundle header");
    let bundle_hpp = out_dir.join("modukit_bundle.hpp");
    std::fs::write(&bundle_hpp, emit_bundle_hpp(&bundle_text).unwrap()).unwrap();

    let cxx = find_cxx();
    let Some(cxx) = cxx else {
        eprintln!("SKIP: no C++ compiler on PATH; compile smoke not run");
        let _ = std::fs::remove_dir_all(&out_dir);
        return;
    };
    let proto_include = root.join(".pixi/envs/default/include");
    for src in [face.as_path(), embed_hpp.as_path(), bundle_hpp.as_path()] {
        let status = std::process::Command::new(&cxx)
            .arg("-std=c++17")
            .arg("-fsyntax-only")
            .arg("-I")
            .arg(&proto_include)
            .arg("-I")
            .arg(&out_dir)
            .arg(src)
            .status()
            .expect("spawn compiler");
        assert!(
            status.success(),
            "emitted {} failed {} -fsyntax-only",
            src.display(),
            cxx.display()
        );
    }
    let _ = std::fs::remove_dir_all(&out_dir);
}

/// Locate a C++ compiler: prefer the pinned pixi env (lane #2 evidence),
/// fall back to PATH order g++ / c++ / clang++.
fn find_cxx() -> Option<PathBuf> {
    let root = repo_root();
    let pinned = root.join(".pixi/envs/default/bin/x86_64-conda-linux-gnu-g++");
    if pinned.is_file() {
        return Some(pinned);
    }
    ["g++", "c++", "clang++"]
        .into_iter()
        .find_map(which_on_path)
}

fn which_on_path(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|dir| dir.join(name))
        .find(|candidate| candidate.is_file())
}

/// Run the pinned-env protoc (or PATH protoc) over every contracts/*.proto
/// with --cpp_out into `out_dir`. Returns false when protoc is unavailable
/// (the smoke leg then SKIPs; golden legs never depend on protoc).
fn protoc_cpp_out(contracts: &Path, out_dir: &Path) -> bool {
    let root = repo_root();
    let pinned = root.join(".pixi/envs/default/bin/protoc");
    let protoc = if pinned.is_file() {
        pinned
    } else {
        match which_on_path("protoc") {
            Some(p) => p,
            None => return false,
        }
    };
    let protos = [
        "modukit.proto",
        "org.modukit.runtime.proto",
        "com.modukit.demo.proto",
    ];
    let mut cmd = std::process::Command::new(protoc);
    cmd.arg(format!("--cpp_out={}", out_dir.display()))
        .arg(format!("--proto_path={}", contracts.display()));
    for p in protos {
        cmd.arg(p);
    }
    cmd.output().map(|o| o.status.success()).unwrap_or(false)
}
