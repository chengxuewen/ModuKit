//! modukit-codegen - contract codegen v0 (Stage 1, milestone M4).
//!
//! D13 doctrine: the hand-written `.proto` under `contracts/` is the single
//! source; protoc's `fdset` output is the machine ledger; this crate reads
//! that ledger with a HAND-WRITTEN protobuf wire decoder (no prost / no
//! protobuf crate - the decoder itself dogfoods D12 rule 2, decode-and-skip)
//! and emits, per contract:
//!
//! - a Rust skeleton (SERVICE_ID const, dispatch enum, author trait, and a
//!   `modukit::Error`-shaped record mirrored from the runtime ledger);
//! - a C ABI vtable SHADE + `.h` (Stage 1: shape only, "frozen later" per
//!   modules/04 §1 - function tables with i32 status returns, no Rust types
//!   in the header);
//! - a C++ bundle-face skeleton `.hpp` (Stage-4 M1, ruling C++-3 face A -
//!   messages ride the stock protoc C++ output, C++-1).
//!
//! Module map: `wire` (raw varint/LD reader), `model` (decoded subset
//! types), `descriptor` (descriptor.proto subset decode), `emit` (Rust
//! skeleton), `cabi` (vtable shade + header), `cpp` (C++ bundle face),
//! `embed` (C++ embed-face wrapper generator from
//! `contracts/modukit_embed.h`, C++-3 face B), `py` (Python ctypes embed
//! floor from the same header text, D100 R2-A), `js` (napi embed bridge +
//! JS facade from the same header text, D102 R2-A), `error` (typed failures).

use std::path::{Path, PathBuf};

pub mod bundleface;
pub mod cabi;
pub mod cpp;
pub mod descriptor;
pub mod embed;
pub mod emit;
pub mod error;
pub mod js;
pub mod model;
pub mod plugin;
pub mod py;
pub mod wire;

pub use bundleface::emit_bundle_hpp;
pub use descriptor::decode_file_descriptor_set;
pub use embed::emit_embed_hpp;
pub use error::CodegenError;
pub use js::{emit_embed_js_bridge, emit_embed_js_facade};
use model::{File, RUNTIME_PACKAGE};
pub use py::emit_embed_py;

/// Decode every fdset in `fdsets` and write the generated corpus into
/// `out_dir`. File set per contract package `a.b.c`:
///
/// - `a_b_c.rs` - Rust skeleton (every contract file, the runtime ledger
///   included: its vocabulary is generated output too, same door);
/// - `a_b_c.abi.rs` + `a_b_c.h` + `a_b_c.hpp` - the C ABI shade and the
///   C++ bundle face, only for files that declare services.
///
/// # Errors
///
/// [`CodegenError`] on unreadable inputs, wire failures, contract-rule
/// violations (missing option stamp, unnumbered field, missing sentinel),
/// or io while writing.
pub fn generate(fdsets: &[PathBuf], out_dir: &Path) -> Result<Vec<PathBuf>, CodegenError> {
    let mut files: Vec<File> = Vec::new();
    for path in fdsets {
        let bytes = std::fs::read(path)?;
        files.extend(decode_file_descriptor_set(&bytes)?);
    }
    let _ = files
        .iter()
        .find(|f| f.package == RUNTIME_PACKAGE)
        .ok_or(CodegenError::RuntimeLedgerMissing)?;

    std::fs::create_dir_all(out_dir)?;
    let mut written = Vec::new();
    for file in &files {
        for (name, content) in emit_file(file, Some(&files))? {
            written.push(write(out_dir, &name, &content)?);
        }
    }
    Ok(written)
}

pub(crate) fn emit_file(
    file: &File,
    all_files: Option<&[File]>,
) -> Result<Vec<(String, String)>, CodegenError> {
    let ledger = all_files.and_then(|files| files.iter().find(|f| f.package == RUNTIME_PACKAGE));
    let mut corpus = Vec::new();
    let is_ledger = file.package == RUNTIME_PACKAGE;
    corpus.push((
        format!("{}.rs", file.module_name()),
        emit::emit_rust(file, (!is_ledger).then_some(ledger).flatten())?,
    ));
    if !file.services.is_empty() {
        corpus.push((
            format!("{}.abi.rs", file.module_name()),
            cabi::emit_cabi_rust(file)?,
        ));
        corpus.push((
            format!("{}.h", file.module_name()),
            cabi::emit_cabi_header(file)?,
        ));
        corpus.push((
            format!("{}.hpp", file.module_name()),
            cpp::emit_cpp_header(file)?,
        ));
    }
    Ok(corpus)
}

fn write(out_dir: &Path, name: &str, content: &str) -> Result<PathBuf, CodegenError> {
    let path = out_dir.join(name);
    std::fs::write(&path, content)?;
    Ok(path)
}
