//! `modukit doctor` - a read-only environment report (WP4 §13.3).
//!
//! Every row is a PASS/FAIL line; the command exits 1 when any row fails and
//! modifies nothing. The package-prefix row answers the one question the
//! C/C++ templates depend on: which installed ModuKit package
//! `find_package(ModuKit)` will reach (`--prefix <dir>` or, when omitted, the
//! first `CMAKE_PREFIX_PATH` entry - the row says which one was used).

use std::path::{Path, PathBuf};
use std::process::Command;

/// Cargo workspace `rust-version` (Cargo.toml; B4 single track).
const MSRV: (u32, u32) = (1, 88);

/// Run every check, print one PASS/FAIL line each, answer `true` when all pass.
pub fn run(prefix: Option<&str>) -> bool {
    let mut ok = true;
    ok &= check_tool("pixi", "pixi", &["--version"]);
    ok &= check_tool("cargo", "cargo", &["--version"]);
    ok &= check_rustc();
    ok &= check_tool("protoc", "protoc", &["--version"]);
    ok &= check_tool("cmake", "cmake", &["--version"]);
    ok &= check_tool("python3 (py band)", "python3", &["--version"]);
    ok &= check_tool("node (js band)", "node", &["--version"]);
    ok &= check_package_prefix(prefix);
    ok
}

fn pass(what: &str, detail: &str) {
    println!("PASS {what}: {detail}");
}

fn fail(what: &str, detail: &str) {
    println!("FAIL {what}: {detail}");
}

/// First line of a command's combined output (both streams: `python3
/// --version` writes to stderr, `protoc` to stdout - the report must not
/// depend on that choice).
fn first_line(exe: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new(exe).args(args).output().ok()?;
    let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&out.stderr));
    text.lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(str::to_string)
}

fn check_tool(label: &str, exe: &str, args: &[&str]) -> bool {
    match find_exe(exe) {
        Some(path) => match first_line(&path, args) {
            Some(line) => {
                pass(label, &format!("{line} [{}]", path.display()));
                true
            }
            None => {
                fail(
                    label,
                    &format!("{} found but did not answer", path.display()),
                );
                false
            }
        },
        None => {
            fail(label, &format!("{exe} not found on PATH"));
            false
        }
    }
}

fn check_rustc() -> bool {
    let Some(path) = find_exe("rustc") else {
        fail("rustc", "rustc not found on PATH");
        return false;
    };
    let Some(line) = first_line(&path, &["--version"]) else {
        fail(
            "rustc",
            &format!("{} found but did not answer", path.display()),
        );
        return false;
    };
    match parse_rustc_version(&line) {
        Some(ver) if ver >= MSRV => {
            pass("rustc", &format!("{line} (>= MSRV {}.{})", MSRV.0, MSRV.1));
            true
        }
        Some(_) => {
            fail(
                "rustc",
                &format!(
                    "{line} is below MSRV {}.{} (Cargo.toml rust-version)",
                    MSRV.0, MSRV.1
                ),
            );
            false
        }
        None => {
            fail("rustc", &format!("cannot parse the version line: {line}"));
            false
        }
    }
}

/// `rustc 1.93.0 (254b59607 2025-01-06)` -> `(1, 93)`.
fn parse_rustc_version(line: &str) -> Option<(u32, u32)> {
    let rest = line.strip_prefix("rustc ")?;
    let mut parts = rest.split_whitespace().next()?.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    Some((major, minor))
}

fn check_package_prefix(prefix: Option<&str>) -> bool {
    let (dir, source) = match prefix {
        Some(dir) => (PathBuf::from(dir), "--prefix"),
        None => match std::env::var_os("CMAKE_PREFIX_PATH") {
            Some(value) => {
                let first = std::env::split_paths(&value).next();
                match first {
                    Some(dir) => (dir, "CMAKE_PREFIX_PATH"),
                    None => {
                        fail("package prefix", "CMAKE_PREFIX_PATH is set but empty");
                        return false;
                    }
                }
            }
            None => {
                fail(
                    "package prefix",
                    "none given: pass --prefix <dir> or set CMAKE_PREFIX_PATH (the C/C++ \
                     templates need find_package(ModuKit))",
                );
                return false;
            }
        },
    };
    let config = dir
        .join("lib")
        .join("cmake")
        .join("ModuKit")
        .join("ModuKitConfig.cmake");
    if config.is_file() {
        pass(
            "package prefix",
            &format!(
                "{} (from {source}; ModuKitConfig.cmake present)",
                dir.display()
            ),
        );
        true
    } else {
        fail(
            "package prefix",
            &format!(
                "{} (from {source}) carries no lib/cmake/ModuKit/ModuKitConfig.cmake",
                dir.display()
            ),
        );
        false
    }
}

/// PATH lookup with PATHEXT on Windows; the answer is absolutized because
/// the Python/JS manifests need an absolute runner.
fn find_exe(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    let exts: Vec<String> = if cfg!(windows) {
        std::env::var("PATHEXT")
            .unwrap_or_else(|_| ".EXE;.CMD;.BAT;.COM".to_string())
            .split(';')
            .filter(|e| !e.is_empty())
            .map(|e| e.to_ascii_lowercase())
            .collect()
    } else {
        vec![String::new()]
    };
    let cwd = std::env::current_dir().ok();
    for dir in std::env::split_paths(&path) {
        for ext in &exts {
            let candidate = dir.join(format!("{name}{ext}"));
            if candidate.is_file() {
                return Some(absolutize(&candidate, cwd.as_deref()));
            }
        }
    }
    None
}

fn absolutize(path: &Path, cwd: Option<&Path>) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else if let Some(base) = cwd {
        base.join(path)
    } else {
        path.to_path_buf()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rustc_version_line_parses() {
        assert_eq!(
            parse_rustc_version("rustc 1.93.0 (254b59607 2025-01-06)"),
            Some((1, 93))
        );
        assert_eq!(parse_rustc_version("rustc 1.88.0"), Some((1, 88)));
        assert_eq!(parse_rustc_version("cargo 1.93.0"), None);
        assert_eq!(parse_rustc_version("rustc"), None);
    }

    #[test]
    fn msrv_comparison_is_reachable() {
        let older = parse_rustc_version("rustc 1.87.9").expect("parse");
        let same = parse_rustc_version("rustc 1.88.0").expect("parse");
        assert!(older < MSRV);
        assert!(same >= MSRV);
    }

    #[test]
    fn doctor_reports_the_missing_prefix() {
        // A directory with no package tree must FAIL that row and nothing
        // else can mask it: `run` answers false for a bogus prefix.
        let tmp = std::env::temp_dir().join(format!("modukit-doctor-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).expect("scratch");
        let some_tool_missing = find_exe("definitely-not-a-real-tool-modukit").is_none();
        assert!(some_tool_missing);
        assert!(!check_package_prefix(Some(&tmp.to_string_lossy())));
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
