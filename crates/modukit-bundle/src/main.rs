//! modukit-bundle - the build-side CLI (bundle-pack-plan W2, R3 = A-prime).
//!
//! Verbs, mostly thin adapters over mechanisms that already exist:
//!
//! ```text
//! modukit-bundle pack <dir> --manifest <path>
//! modukit-bundle pack <dir> --id <rdns> --version <ver> [--artifact <name>]
//! modukit-bundle install --root <host-root> <dir> [--name <staged-name>]
//! modukit-bundle update --root <host-root> <dir> [--name <staged-name>]
//! modukit-bundle uninstall --root <host-root> <id>
//! modukit-bundle verify <dir>
//! ```
//!
//! `pack` calls `modukit-core::pack` (one language-agnostic core: hash, write,
//! re-parse; it never loads the artifact). `install`/`uninstall` are THIN
//! wrappers over `BundleInstaller` (D28: copy into `<root>/staging`,
//! verify, atomic rename; uninstall removes the install tree + data slot) -
//! never a re-implementation. `verify` re-hashes the checklist, then dlopens
//! the artifact on a native host and asserts the descriptor equals the
//! manifest (the pre-flight for the install-time cross-check); where the
//! artifact cannot be loaded here (cross-built), it prints a skip note and
//! succeeds - install is the gate.
//!
//! Exit codes: 0 ok, 1 failure, 2 usage.

use std::path::{Path, PathBuf};

use modukit_core::bundle::BundleInstaller;
use modukit_core::error::KernelError;
use modukit_core::executor::DlopenExecutor;
use modukit_core::manifest::{Manifest, PlacementKind};
use modukit_core::pack;

fn usage(code: i32) -> i32 {
    eprintln!(
        "usage:\n  modukit-bundle pack <dir> --manifest <path>\n  modukit-bundle pack <dir> --id <rdns> --version <ver> [--artifact <name>]\n  modukit-bundle install --root <host-root> <dir> [--name <staged-name>]\n  modukit-bundle update --root <host-root> <dir> [--name <staged-name>]\n  modukit-bundle uninstall --root <host-root> <id>\n  modukit-bundle verify <dir>"
    );
    code
}

fn main() -> std::process::ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = match args.first().map(String::as_str) {
        Some("pack") => run_pack(&args[1..]),
        Some("install") => run_install(&args[1..]),
        Some("update") => run_update(&args[1..]),
        Some("uninstall") => run_uninstall(&args[1..]),
        Some("verify") => run_verify(&args[1..]),
        _ => usage(2),
    };
    std::process::ExitCode::from(u8::try_from(code).unwrap_or(1))
}

fn run_pack(args: &[String]) -> i32 {
    let mut dir: Option<PathBuf> = None;
    let mut manifest: Option<PathBuf> = None;
    let mut id: Option<String> = None;
    let mut version: Option<String> = None;
    let mut artifact: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--manifest" if i + 1 < args.len() => {
                manifest = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            "--id" if i + 1 < args.len() => {
                id = Some(args[i + 1].clone());
                i += 2;
            }
            "--version" if i + 1 < args.len() => {
                version = Some(args[i + 1].clone());
                i += 2;
            }
            "--artifact" if i + 1 < args.len() => {
                artifact = Some(args[i + 1].clone());
                i += 2;
            }
            other if other.starts_with("--") => return usage(2),
            other => {
                if dir.is_some() {
                    return usage(2);
                }
                dir = Some(PathBuf::from(other));
                i += 1;
            }
        }
    }
    let Some(dir) = dir else {
        return usage(2);
    };
    let packed = if let Some(manifest_path) = manifest {
        if id.is_some() || version.is_some() || artifact.is_some() {
            return usage(2);
        }
        pack::pack_manifest(&dir, &manifest_path)
    } else {
        let (Some(id), Some(version)) = (id, version) else {
            return usage(2);
        };
        pack::pack(&dir, &id, &version, artifact.as_deref())
    };
    match packed {
        Ok(packed) => {
            println!(
                "packed {} member(s) -> {}",
                packed.members,
                packed.manifest_path.display()
            );
            0
        }
        Err(err) => {
            eprintln!("modukit-bundle: {err}");
            1
        }
    }
}

fn run_install(args: &[String]) -> i32 {
    run_stage(args, false)
}

fn run_update(args: &[String]) -> i32 {
    run_stage(args, true)
}

fn run_stage(args: &[String], update: bool) -> i32 {
    let mut root: Option<PathBuf> = None;
    let mut dir: Option<PathBuf> = None;
    let mut name: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--root" if i + 1 < args.len() => {
                root = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            "--name" if i + 1 < args.len() => {
                name = Some(args[i + 1].clone());
                i += 2;
            }
            other if other.starts_with("--") => return usage(2),
            other => {
                if dir.is_some() {
                    return usage(2);
                }
                dir = Some(PathBuf::from(other));
                i += 1;
            }
        }
    }
    let (Some(root), Some(dir)) = (root, dir) else {
        return usage(2);
    };
    let staged = match name {
        Some(name) => name,
        None => match dir.file_name().and_then(|n| n.to_str()) {
            Some(name) => name.to_string(),
            None => return usage(2),
        },
    };
    let installer = match BundleInstaller::open(&root, None) {
        Ok(installer) => installer,
        Err(err) => {
            eprintln!("modukit-bundle: open host tree: {err}");
            return 1;
        }
    };
    let staged_dir = installer.staging_dir().join(&staged);
    if let Err(err) = copy_tree(&dir, &staged_dir) {
        eprintln!("modukit-bundle: stage {dir:?}: {err}");
        return 1;
    }
    let outcome = if update {
        installer.update(&staged)
    } else {
        installer.install(&staged)
    };
    match outcome {
        Ok(installed) => {
            println!(
                "{}: {}",
                if update { "updated" } else { "installed" },
                installed.dir.display()
            );
            println!(
                "manifest:  {}",
                installed.dir.join(pack::MANIFEST_NAME).display()
            );
            if update && let Some(id_dir) = installed.dir.parent() {
                println!(
                    "pending:   {}",
                    id_dir
                        .join(modukit_core::bundle::PENDING_UPDATE_MARKER)
                        .display()
                );
            }
            0
        }
        Err(err) => {
            eprintln!(
                "modukit-bundle: {}: {err}",
                if update { "update" } else { "install" }
            );
            1
        }
    }
}

fn run_uninstall(args: &[String]) -> i32 {
    let mut root: Option<PathBuf> = None;
    let mut id: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--root" if i + 1 < args.len() => {
                root = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            other if other.starts_with("--") => return usage(2),
            other => {
                if id.is_some() {
                    return usage(2);
                }
                id = Some(other.to_string());
                i += 1;
            }
        }
    }
    let (Some(root), Some(id)) = (root, id) else {
        return usage(2);
    };
    let installer = match BundleInstaller::open(&root, None) {
        Ok(installer) => installer,
        Err(err) => {
            eprintln!("modukit-bundle: open host tree: {err}");
            return 1;
        }
    };
    let bundle = modukit_core::identity::BundleId::new(id.clone());
    match installer.uninstall(&bundle) {
        Ok(()) => {
            println!("uninstalled: {id}");
            0
        }
        Err(err) => {
            eprintln!("modukit-bundle: uninstall: {err}");
            1
        }
    }
}

fn run_verify(args: &[String]) -> i32 {
    let [dir] = args else {
        return usage(2);
    };
    let dir = Path::new(dir);
    // W5 pre-flight step 1: the artifact is claimed and the bytes still are
    // what the checklist says.
    let members = match pack::verify(dir) {
        Ok(members) => members,
        Err(err) => {
            eprintln!("modukit-bundle: {err}");
            return 1;
        }
    };
    println!("verify: checklist ok ({members} member(s))");
    let text = match std::fs::read_to_string(dir.join(pack::MANIFEST_NAME)) {
        Ok(text) => text,
        Err(err) => {
            eprintln!("modukit-bundle: read manifest: {err}");
            return 1;
        }
    };
    let manifest = match Manifest::from_toml_str(&text) {
        Ok(manifest) => manifest,
        Err(err) => {
            eprintln!("modukit-bundle: parse manifest: {err}");
            return 1;
        }
    };
    // Script-door bundles carry a runner and a non-.so artifact: the dlopen
    // descriptor probe has nothing to read there; identity is proven at spawn
    // by the HELLO cross-check (D106 amendment A1).
    if manifest.entry.runner.is_some()
        && !manifest.entry.artifact.ends_with(".so")
        && manifest.entry.kind == PlacementKind::Exe
    {
        println!(
            "verify: ok (checklist covers {}, {members} member(s); script runner door checked at spawn)",
            manifest.entry.artifact
        );
        return 0;
    }
    let artifact = {
        let declared = Path::new(&manifest.entry.artifact);
        if declared.is_relative() {
            dir.join(declared)
        } else {
            declared.to_path_buf()
        }
    };
    match DlopenExecutor::probe_self_report(&artifact) {
        Ok(report) => {
            let id_ok = report.id.as_deref() == Some(manifest.id.as_str());
            let version_ok = report.version.as_deref() == Some(manifest.version.as_str());
            if id_ok && version_ok {
                println!(
                    "verify: ok (id {} version {} agree with the descriptor)",
                    manifest.id.as_str(),
                    manifest.version
                );
                0
            } else {
                eprintln!(
                    "modukit-bundle: descriptor disagrees with the manifest: \
                     id {:?} vs {:?}, version {:?} vs {:?}",
                    report.id,
                    manifest.id.as_str(),
                    report.version,
                    manifest.version
                );
                1
            }
        }
        Err(KernelError::LoadFailed { reason, .. }) => {
            // Cross-built artifact: this host cannot dlopen it. Install runs
            // on the target and its D7 cross-check is the real gate.
            println!(
                "verify: skipped: artifact not loadable here ({reason}); the install-time check stands"
            );
            0
        }
        Err(err) => {
            eprintln!("modukit-bundle: verify: {err}");
            1
        }
    }
}

/// Recursive copy for the staging step (D28: the build tree survives; the
/// installer consumes the copy).
fn copy_tree(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        let meta = std::fs::metadata(entry.path())?;
        if meta.is_dir() {
            copy_tree(&entry.path(), &target)?;
        } else if meta.is_file() {
            std::fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}
