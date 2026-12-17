//! modukit - the one tool (adoption-closeout plan WP4, ruling 5.3 = A; B2).
//!
//! ```text
//! modukit new <c|cpp|py|js> <dir>
//! modukit doctor [--prefix <dir>]
//! modukit version
//! modukit status <manifest.toml>
//! modukit graph [--view declared|observed|diff] <manifest.toml>...
//! ```
//!
//! `new` scaffolds a bundle project that builds, packs (dl bands), installs
//! and runs without hand edits; the C/C++ identity lives ONCE in the
//! generated CMake property, so the packer's manifest and the compiled
//! descriptor cannot drift. `doctor` is a read-only environment report
//! (PASS/FAIL lines, exit 1 on any FAIL). `version` prints the CLI version,
//! the package version and the HostEmbedV1 ABI version. `status` and
//! `graph` are the O1 read-only monitors: exe-only Supervisor, zero kernel
//! growth (`ops.rs`).
//!
//! `modukit.sh` stays a pure pixi passthrough: `modukit` is the tool, the
//! wrapper is the repo entry point.
//!
//! Exit codes: 0 ok, 1 environment/template failure, 2 usage.

mod doctor;
mod ops;
mod scaffold;

use std::process::ExitCode;

const USAGE: &str = "usage:\n  modukit new <c|cpp|py|js> <dir>\n  modukit doctor [--prefix <dir>]\n  modukit version\n  modukit status <manifest.toml>\n  modukit graph [--view declared|observed|diff] <manifest.toml>...";

fn usage() -> i32 {
    eprintln!("{USAGE}");
    2
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = match args.first().map(String::as_str) {
        Some("new") => match (args.get(1), args.get(2), args.len()) {
            (Some(band), Some(dir), 3) => match scaffold::run(band, std::path::Path::new(dir)) {
                Ok(()) => 0,
                Err(err) => {
                    eprintln!("modukit new: {err}");
                    1
                }
            },
            _ => usage(),
        },
        Some("doctor") => {
            let mut prefix = None;
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "--prefix" if i + 1 < args.len() => {
                        prefix = Some(args[i + 1].clone());
                        i += 2;
                    }
                    _ => {
                        eprintln!("{USAGE}");
                        return ExitCode::from(2);
                    }
                }
            }
            if doctor::run(prefix.as_deref()) { 0 } else { 1 }
        }
        Some("status") => match args.as_slice() {
            [_, path] => match ops::status(path) {
                Ok(()) => 0,
                Err(err) => {
                    eprintln!("modukit status: {err}");
                    1
                }
            },
            _ => usage(),
        },
        Some("graph") => match parse_graph_args(&args[1..]) {
            Some((view, paths)) => match ops::graph(view, &paths) {
                Ok(()) => 0,
                Err(err) => {
                    eprintln!("modukit graph: {err}");
                    1
                }
            },
            None => usage(),
        },
        Some("version") if args.len() == 1 => {
            println!("modukit {}", env!("CARGO_PKG_VERSION"));
            println!("package ModuKit {}", env!("CARGO_PKG_VERSION"));
            println!(
                "HostEmbedV1 ABI {}",
                modukit_core::embed_abi::EMBED_ABI_VERSION
            );
            0
        }
        Some("-h" | "--help") if args.len() == 1 => {
            println!("{USAGE}");
            0
        }
        _ => usage(),
    };
    ExitCode::from(u8::try_from(code).unwrap_or(1))
}

fn parse_graph_args(args: &[String]) -> Option<(ops::GraphView, Vec<String>)> {
    let mut view = ops::GraphView::Diff;
    let mut paths = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--view" => {
                i += 1;
                let value = args.get(i)?;
                view = match value.as_str() {
                    "declared" => ops::GraphView::Declared,
                    "observed" => ops::GraphView::Observed,
                    "diff" => ops::GraphView::Diff,
                    _ => return None,
                };
            }
            option if option.starts_with("--") => return None,
            path => paths.push(path.to_string()),
        }
        i += 1;
    }
    if paths.is_empty() {
        None
    } else {
        Some((view, paths))
    }
}
