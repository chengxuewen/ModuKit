//! `modukit doctor` - a read-only environment report (WP4 §13.3, B2).
//!
//! Every row is PASS/FAIL, except optional C/C++ package-prefix and missing
//! optional tool rows in a source checkout: those print WARN with the fix
//! (so a Python/JS-only user is not failed on a C/C++ package row). The
//! command exits 1 when any FAIL row is printed and modifies nothing.
//! `--prefix <dir>` (or CMAKE_PREFIX_PATH, or the installed binary's own
//! prefix) answers where the tools and `find_package(ModuKit)` live; the row
//! says which source was used. Tool rows report the five installed binaries.

use std::path::{Path, PathBuf};
use std::process::Command;

/// Cargo workspace `rust-version` (Cargo.toml; B4 single track).
const MSRV: (u32, u32) = (1, 88);

const TOOLS: [&str; 5] = [
    "modukit",
    "modukit-bundle",
    "modukit-host",
    "modukit-run",
    "modukit-debug-reader",
];

/// Run every check, print one PASS/FAIL/WARN line each, answer `true` when no
/// FAIL row was printed.
pub fn run(prefix: Option<&str>) -> bool {
    let mut ok = true;
    ok &= check_tool("pixi", "pixi", &["--version"]);
    ok &= check_tool("cargo", "cargo", &["--version"]);
    ok &= check_rustc();
    ok &= check_tool("protoc", "protoc", &["--version"]);
    ok &= check_tool("cmake", "cmake", &["--version"]);
    ok &= check_tool("python3 (py band)", "python3", &["--version"]);
    ok &= check_tool("node (js band)", "node", &["--version"]);
    let resolved = resolve_prefix(prefix);
    ok &= check_package_prefix(prefix, resolved.as_ref());
    ok &= check_tool_binaries(prefix.is_some(), resolved.as_ref());
    ok
}

fn pass(what: &str, detail: &str) {
    println!("PASS {what}: {detail}");
}

fn fail(what: &str, detail: &str) {
    println!("FAIL {what}: {detail}");
}

fn warn(what: &str, detail: &str) {
    println!("WARN {what}: {detail}");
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

fn has_package_config(dir: &Path) -> bool {
    dir.join("lib")
        .join("cmake")
        .join("ModuKit")
        .join("ModuKitConfig.cmake")
        .is_file()
}

/// Resolve the package prefix: explicit `--prefix`, first valid
/// `CMAKE_PREFIX_PATH` entry, or the prefix of an installed `bin/modukit`.
fn resolve_prefix(prefix: Option<&str>) -> Option<(PathBuf, &'static str)> {
    if let Some(dir) = prefix {
        return Some((PathBuf::from(dir), "--prefix"));
    }
    if let Some(value) = std::env::var_os("CMAKE_PREFIX_PATH") {
        for dir in std::env::split_paths(&value) {
            if has_package_config(&dir) {
                return Some((dir, "CMAKE_PREFIX_PATH"));
            }
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(bin) = exe.parent() {
            if bin.file_name().and_then(|n| n.to_str()) == Some("bin") {
                if let Some(root) = bin.parent() {
                    if has_package_config(root) {
                        return Some((root.to_path_buf(), "current executable"));
                    }
                }
            }
        }
    }
    None
}

fn check_package_prefix(prefix: Option<&str>, resolved: Option<&(PathBuf, &'static str)>) -> bool {
    let Some((dir, source)) = resolved else {
        let empty_cma = std::env::var_os("CMAKE_PREFIX_PATH")
            .map(|v| v.is_empty())
            .unwrap_or(false);
        let hint = if empty_cma {
            "CMAKE_PREFIX_PATH is set but empty"
        } else {
            "none given"
        };
        warn(
            "package prefix",
            &format!(
                "{hint} - Python/JS bands do not need it; C/C++ templates need \
                 --prefix <dir> or CMAKE_PREFIX_PATH. Obtain a prefix with \
                 `cmake --install <build-tree> --prefix <dir>` (tools land in <dir>/bin)"
            ),
        );
        return true;
    };
    let _ = prefix;
    if has_package_config(dir) {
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
                "{} (from {source}) carries no lib/cmake/ModuKit/ModuKitConfig.cmake; \
                 obtain it with `cmake --install <build-tree> --prefix <dir>`",
                dir.display()
            ),
        );
        false
    }
}

fn tool_candidates(prefix: Option<&(PathBuf, &'static str)>, name: &str) -> Option<PathBuf> {
    let exe_names: Vec<String> = if cfg!(windows) {
        vec![format!("{name}.exe"), name.to_string()]
    } else {
        vec![name.to_string()]
    };
    if let Some((dir, _)) = prefix {
        for exe in &exe_names {
            let candidate = dir.join("bin").join(exe);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            for exe_name in &exe_names {
                let candidate = parent.join(exe_name);
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }
    find_exe(name)
}

fn check_tool_binaries(prefix_given: bool, resolved: Option<&(PathBuf, &'static str)>) -> bool {
    let mut ok = true;
    for name in TOOLS {
        match tool_candidates(resolved, name) {
            Some(path) => pass(name, &path.display().to_string()),
            None if prefix_given || resolved.is_some() => {
                fail(
                    name,
                    "not found in the package prefix or PATH; rebuild/install the package \
                     (`cmake --install <build-tree> --prefix <dir>`) and add <dir>/bin to PATH",
                );
                ok = false;
            }
            None => {
                warn(
                    name,
                    "not found next to this executable or on PATH; the installed package ships \
                     all tools under <prefix>/bin (`cmake --install <build-tree> --prefix <dir>`)",
                );
            }
        }
    }
    ok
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
        // else can mask it; a valid synthetic prefix passes.
        let tmp = std::env::temp_dir().join(format!("modukit-doctor-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).expect("scratch");
        let some_tool_missing = find_exe("definitely-not-a-real-tool-modukit").is_none();
        assert!(some_tool_missing);
        let bogus = (tmp.clone(), "--prefix");
        assert!(!check_package_prefix(
            Some(&tmp.to_string_lossy()),
            Some(&bogus)
        ));
        let cmake_dir = tmp.join("lib").join("cmake").join("ModuKit");
        std::fs::create_dir_all(&cmake_dir).expect("config dir");
        std::fs::write(cmake_dir.join("ModuKitConfig.cmake"), "# probe\n").expect("config");
        let good = (tmp.clone(), "--prefix");
        assert!(check_package_prefix(
            Some(&tmp.to_string_lossy()),
            Some(&good)
        ));
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn no_prefix_is_a_warning_not_a_failure() {
        assert!(check_package_prefix(None, None));
    }
}
