//! H10 standard protoc plugin mode: stdin `CodeGeneratorRequest` to stdout
//! `CodeGeneratorResponse`, sharing the same emitters as the `@fdset` batch
//! mode. Only wire-format fields needed by the plugin are modeled;
//! unknown fields decode-and-skip (D12 rule 2).

use crate::RUNTIME_PACKAGE;
use crate::descriptor::decode_file;
use crate::error::CodegenError;
use crate::wire::{FieldCursor, Reader};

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

fn encode_len_field(number: u32, payload: &[u8], out: &mut Vec<u8>) {
    encode_varint(u64::from((number << 3) | 2), out);
    encode_varint(payload.len() as u64, out);
    out.extend_from_slice(payload);
}

#[derive(Debug, Default)]
struct PluginRequest {
    file_to_generate: Vec<String>,
    proto_file: Vec<Vec<u8>>,
}

fn decode_request(buf: &[u8]) -> Result<PluginRequest, CodegenError> {
    let mut r = Reader::new(buf);
    let mut cur = FieldCursor::new(&mut r);
    let mut request = PluginRequest::default();
    while let Some((num, value)) = cur.next_field()? {
        match num {
            // CodeGeneratorRequest.file_to_generate = 1
            1 => request
                .file_to_generate
                .push(value.as_len_str()?.to_string()),
            // CodeGeneratorRequest.proto_file = 15
            15 => request.proto_file.push(value.as_len_bytes()?.to_vec()),
            // parameter (2) and compiler_version (3) decode-and-skip
            _ => {}
        }
    }
    Ok(request)
}

fn encode_response(files: &[(String, String)]) -> Vec<u8> {
    let mut out = Vec::new();
    for (name, content) in files {
        let mut file = Vec::new();
        // CodeGeneratorResponse.File.name = 1
        encode_len_field(1, name.as_bytes(), &mut file);
        // CodeGeneratorResponse.File.content = 15
        encode_len_field(15, content.as_bytes(), &mut file);
        // CodeGeneratorResponse.file = 15
        encode_len_field(15, &file, &mut out);
    }
    out
}

/// Decode one standard `CodeGeneratorRequest` and return the encoded
/// `CodeGeneratorResponse` for the requested corpus.
///
/// # Errors
///
/// [`CodegenError`] on wire failures, missing runtime ledger or emitter rules.
pub fn run_plugin_request(input: &[u8]) -> Result<Vec<u8>, CodegenError> {
    let request = decode_request(input)?;
    let mut files = Vec::with_capacity(request.proto_file.len());
    for raw in &request.proto_file {
        files.push(decode_file(raw)?);
    }
    let ledger = files
        .iter()
        .find(|f| f.package == RUNTIME_PACKAGE)
        .ok_or(CodegenError::RuntimeLedgerMissing)?;
    let _ = ledger;
    let requested: Vec<String> = request.file_to_generate;
    let mut corpus = Vec::new();
    for file in &files {
        if !requested.is_empty() && !requested.iter().any(|name| name == &file.name) {
            continue;
        }
        corpus.extend(crate::emit_file(file, Some(&files))?);
    }
    Ok(encode_response(&corpus))
}
