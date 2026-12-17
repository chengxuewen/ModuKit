//! `modukit new <band> <dir>` - scaffold a project that builds, packs,
//! installs and runs without hand edits (WP4 §13.2).
//!
//! Band split: `c`/`cpp` are dl bundles whose manifest is WRITTEN BY THE
//! PACKER (identity lives once in the generated CMake properties), and
//! `py`/`js` are exe bundles whose manifest is written here with an
//! ABSOLUTE runner resolved from PATH at scaffold time (a missing
//! interpreter fails with a clear message; `modukit doctor` re-checks it).
//!
//! Templates and the two runtime skins are embedded with `include_str!`, so
//! an installed `modukit` is self-contained: no repository access and no
//! new dependency.

use std::path::Path;

/// The version every scaffolded bundle starts at (the package version).
const VERSION: &str = "0.1.0";

const C_CMAKE: &str = include_str!("../templates/c/CMakeLists.txt.in");
const C_IDENTITY: &str = include_str!("../templates/c/cmake/bundle_identity.h.in");
const C_BUNDLE: &str = include_str!("../templates/c/src/bundle.c");
const C_HOST: &str = include_str!("../templates/c/host.c");

const CPP_CMAKE: &str = include_str!("../templates/cpp/CMakeLists.txt.in");
const CPP_IDENTITY: &str = include_str!("../templates/cpp/cmake/bundle_identity.h.in");
const CPP_BUNDLE: &str = include_str!("../templates/cpp/src/bundle.cc");
const CPP_HOST: &str = include_str!("../templates/cpp/host.cc");

const PY_MANIFEST: &str = include_str!("../templates/py/modukit.toml.in");
const PY_ECHO: &str = include_str!("../templates/py/echo.py");
const JS_MANIFEST: &str = include_str!("../templates/js/modukit.toml.in");
const JS_ECHO: &str = include_str!("../templates/js/echo.mjs");

const RS_CARGO: &str = include_str!("../templates/rs/Cargo.toml.in");
const RS_LIB: &str = include_str!("../templates/rs/src/lib.rs.in");
const RS_CMAKE: &str = include_str!("../templates/rs/CMakeLists.txt.in");
const RS_README: &str = include_str!("../templates/rs/README.md.in");

// The two bundle-side runtime skins are the tracked sources, embedded at
// build time (the installed CLI never reads bindings/).
const PY_SKIN: &str = include_str!("../../../bindings/py/bundle_runtime.py");
const JS_SKIN: &str = include_str!("../../../bindings/js/bundle_runtime.mjs");

#[derive(Clone, Copy)]
enum Band {
    C,
    Cpp,
    Py,
    Js,
    Rs,
}

impl Band {
    fn parse(text: &str) -> Result<Self, String> {
        match text {
            "c" => Ok(Band::C),
            "cpp" => Ok(Band::Cpp),
            "py" => Ok(Band::Py),
            "js" => Ok(Band::Js),
            "rs" => Ok(Band::Rs),
            other => Err(format!(
                "unknown band {other:?} (known: c, cpp, py, js, rs)"
            )),
        }
    }

    fn name(self) -> &'static str {
        match self {
            Band::C => "c",
            Band::Cpp => "cpp",
            Band::Py => "py",
            Band::Js => "js",
            Band::Rs => "rs",
        }
    }
}

/// The four files a dl-band scaffold writes (embedded sources + their
/// project-relative destinations).
struct BundleTemplate {
    cmake: &'static str,
    identity: &'static str,
    bundle: &'static str,
    bundle_rel: &'static str,
    host: &'static str,
    host_rel: &'static str,
}

const C_TEMPLATE: BundleTemplate = BundleTemplate {
    cmake: C_CMAKE,
    identity: C_IDENTITY,
    bundle: C_BUNDLE,
    bundle_rel: "src/bundle.c",
    host: C_HOST,
    host_rel: "host.c",
};

const CPP_TEMPLATE: BundleTemplate = BundleTemplate {
    cmake: CPP_CMAKE,
    identity: CPP_IDENTITY,
    bundle: CPP_BUNDLE,
    bundle_rel: "src/bundle.cc",
    host: CPP_HOST,
    host_rel: "host.cc",
};

/// Scaffold one project. On success the directory holds a buildable bundle
/// project and the next-step commands are printed.
pub fn run(band: &str, dir: &Path) -> Result<(), String> {
    let band = Band::parse(band)?;
    let name = project_name(dir)?;
    let id = format!("com.example.{name}");
    prepare(dir)?;
    let files = match band {
        Band::C => bundle_files(&C_TEMPLATE, &name, &id),
        Band::Cpp => bundle_files(&CPP_TEMPLATE, &name, &id),
        Band::Py => {
            let runner = require_runner("python3")?;
            py_files(&name, &id, &runner)
        }
        Band::Js => {
            let runner = require_runner("node")?;
            js_files(&name, &id, &runner)
        }
        Band::Rs => rs_files(&name, &id),
    };
    for (rel, text) in &files {
        write_file(dir, rel, text)?;
    }
    println!(
        "created {} project '{}' in {} (bundle id {})",
        band.name(),
        name,
        show(dir),
        id
    );
    print_next(band, dir, &name, &id);
    Ok(())
}

fn bundle_files(t: &BundleTemplate, name: &str, id: &str) -> Vec<(&'static str, String)> {
    vec![
        ("CMakeLists.txt", render(t.cmake, name, id)),
        ("cmake/bundle_identity.h.in", t.identity.to_string()),
        (t.bundle_rel, render(t.bundle, name, id)),
        (t.host_rel, render(t.host, name, id)),
    ]
}

fn py_files(name: &str, id: &str, runner: &str) -> Vec<(&'static str, String)> {
    vec![
        (
            "modukit.toml",
            render(PY_MANIFEST, name, id).replace("@RUNNER@", runner),
        ),
        ("echo.py", render(PY_ECHO, name, id)),
        ("bundle_runtime.py", PY_SKIN.to_string()),
    ]
}

fn js_files(name: &str, id: &str, runner: &str) -> Vec<(&'static str, String)> {
    vec![
        (
            "modukit.toml",
            render(JS_MANIFEST, name, id).replace("@RUNNER@", runner),
        ),
        ("echo.mjs", render(JS_ECHO, name, id)),
        ("bundle_runtime.mjs", JS_SKIN.to_string()),
    ]
}

fn rs_files(name: &str, id: &str) -> Vec<(&'static str, String)> {
    vec![
        ("Cargo.toml", render(RS_CARGO, name, id)),
        ("src/lib.rs", render(RS_LIB, name, id)),
        ("host.c", render(C_HOST, name, id)),
        ("CMakeLists.txt", render(RS_CMAKE, name, id)),
        ("README.md", render(RS_README, name, id)),
    ]
}

/// One substitution pass over a template: project/target name, bundle id,
/// version. Templates carry no other placeholders except the optional
/// `@BAND@` / `@RUNNER@` handled by their owners.
fn render(template: &str, name: &str, id: &str) -> String {
    template
        .replace("@TARGET@", name)
        .replace("@PROJECT@", name)
        .replace("@ID@", id)
        .replace("@VERSION@", VERSION)
}

/// Refuse a non-empty directory: scaffolding over existing files is never
/// what the user meant.
fn prepare(dir: &Path) -> Result<(), String> {
    if dir.exists() {
        if !dir.is_dir() {
            return Err(format!("{} exists and is not a directory", show(dir)));
        }
        let mut entries = std::fs::read_dir(dir).map_err(|e| format!("read {}: {e}", show(dir)))?;
        if entries.next().is_some() {
            return Err(format!(
                "{} is not empty (refusing to scaffold over existing files)",
                show(dir)
            ));
        }
    }
    std::fs::create_dir_all(dir).map_err(|e| format!("create {}: {e}", show(dir)))
}

fn write_file(root: &Path, rel: &str, text: &str) -> Result<(), String> {
    let path = root.join(rel);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", show(parent)))?;
    }
    std::fs::write(&path, text).map_err(|e| format!("write {}: {e}", show(&path)))
}

/// The project name derived from the directory name, lowered to the
/// manifest grammar's alphabet (`[a-z0-9_-]`, first char a letter).
fn project_name(dir: &Path) -> Result<String, String> {
    let raw = dir
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| format!("{} has no usable directory name", show(dir)))?;
    sanitize_name(raw)
        .ok_or_else(|| format!("cannot derive a project name from {raw:?} (use letters/digits)"))
}

fn sanitize_name(raw: &str) -> Option<String> {
    let mut out = String::new();
    for ch in raw.chars() {
        let lower = ch.to_ascii_lowercase();
        if lower.is_ascii_lowercase() || lower.is_ascii_digit() || lower == '_' || lower == '-' {
            out.push(lower);
        } else {
            out.push('-');
        }
    }
    let out = out.trim_matches('-').to_string();
    if out.is_empty() {
        return None;
    }
    let first_is_digit = out
        .chars()
        .next()
        .map(|c| c.is_ascii_digit())
        .unwrap_or(true);
    Some(if first_is_digit {
        format!("bundle-{out}")
    } else {
        out
    })
}

/// Absolute interpreter path for the py/js manifest. A missing interpreter
/// is a clear failure: the kernel refuses a bare name at the spawn door.
fn require_runner(exe: &str) -> Result<String, String> {
    let path = find_exe(exe).ok_or_else(|| {
        format!(
            "{exe} not found on PATH; the {exe} manifest needs an absolute runner \
             (install {exe} or add it to PATH, then rerun)"
        )
    })?;
    Ok(show(&path))
}

fn find_exe(name: &str) -> Option<std::path::PathBuf> {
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
                return Some(if candidate.is_absolute() {
                    candidate
                } else if let Some(base) = &cwd {
                    base.join(candidate)
                } else {
                    candidate
                });
            }
        }
    }
    None
}

/// Paths in printed commands use forward slashes (Windows-safe) and spaces
/// stay visible.
fn show(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

/// The installed package prefix, when this CLI can identify one: explicit
/// MODUKIT_PREFIX, a CMAKE_PREFIX_PATH entry carrying the package config, or
/// the parent of `<prefix>/bin/modukit`.
fn detect_prefix() -> Option<std::path::PathBuf> {
    let has_config = |dir: &Path| {
        dir.join("lib")
            .join("cmake")
            .join("ModuKit")
            .join("ModuKitConfig.cmake")
            .is_file()
    };
    if let Some(value) = std::env::var_os("MODUKIT_PREFIX") {
        let dir = std::path::PathBuf::from(value);
        if has_config(&dir) {
            return Some(dir);
        }
    }
    if let Some(value) = std::env::var_os("CMAKE_PREFIX_PATH") {
        for dir in std::env::split_paths(&value) {
            if has_config(&dir) {
                return Some(dir);
            }
        }
    }
    let exe = std::env::current_exe().ok()?;
    let bin = exe.parent()?;
    if bin.file_name().and_then(|n| n.to_str()) != Some("bin") {
        return None;
    }
    let root = bin.parent()?;
    if has_config(root) {
        Some(root.to_path_buf())
    } else {
        None
    }
}

fn detect_tool(name: &str) -> Option<std::path::PathBuf> {
    if let Some(prefix) = detect_prefix() {
        let candidate = prefix.join("bin").join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            let candidate = parent.join(name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    find_exe(name)
}

fn print_next(band: Band, dir: &Path, name: &str, id: &str) {
    let d = show(dir);
    println!("next:");
    match band {
        Band::C | Band::Cpp => {
            let prefix = detect_prefix()
                .map(|p| show(&p))
                .unwrap_or_else(|| "<installed-ModuKit-prefix>".to_string());
            let bundle = detect_tool("modukit-bundle").map(|p| show(&p));
            let packer_arg = bundle
                .as_deref()
                .map(|p| format!(" -DMODUKIT_BUNDLE_CLI=\"{p}\""))
                .unwrap_or_default();
            let packer_cmd = bundle
                .as_deref()
                .map(|p| format!("\"{p}\""))
                .unwrap_or_else(|| "modukit-bundle".to_string());
            println!(
                "  cmake -S \"{d}\" -B \"{d}/build\" -G Ninja -DCMAKE_PREFIX_PATH=\"{prefix}\"{packer_arg}"
            );
            println!("  cmake --build \"{d}/build\"");
            println!("  {packer_cmd} install --root <host-root> \"{d}/build/bundles/{name}\"");
            println!("  \"{d}/build/{name}-host\" \"<host-root>/bundles/{id}/{VERSION}\"");
        }
        Band::Py | Band::Js => {
            let packer = detect_tool("modukit-bundle")
                .map(|p| format!("\"{}\"", show(&p)))
                .unwrap_or_else(|| "modukit-bundle".to_string());
            let host = detect_tool("modukit-host")
                .map(|p| format!("\"{}\"", show(&p)))
                .unwrap_or_else(|| "modukit-host".to_string());
            println!("  {packer} pack \"{d}\" --manifest \"{d}/modukit.toml\"");
            println!("  {packer} verify \"{d}\"");
            println!("  {packer} install --root <host-root> \"{d}\"");
            println!(
                "  {host} \"<host-root>/bundles/{id}/{VERSION}/modukit.toml\" --ops=lb   # installed boot"
            );
            println!("  {host} \"{d}/modukit.toml\"              # long-running host loop");
        }
        Band::Rs => {
            let prefix = detect_prefix()
                .map(|p| show(&p))
                .unwrap_or_else(|| "<installed-ModuKit-prefix>".to_string());
            let packer = detect_tool("modukit-bundle")
                .map(|p| format!("\"{}\"", show(&p)))
                .unwrap_or_else(|| "modukit-bundle".to_string());
            let cargo_lib = name.replace('-', "_");
            let lib = if cfg!(windows) {
                format!("{cargo_lib}.dll")
            } else if cfg!(target_os = "macos") {
                format!("lib{cargo_lib}.dylib")
            } else {
                format!("lib{cargo_lib}.so")
            };
            println!("  cd \"{d}\" && cargo build --release");
            println!(
                "  mkdir -p \"{d}/bundle\" && cp \"{d}/target/release/{lib}\" \"{d}/bundle/{lib}\""
            );
            println!(
                "  {packer} pack \"{d}/bundle\" --id {id} --version {VERSION} --artifact {lib}"
            );
            println!("  {packer} verify \"{d}/bundle\"");
            println!("  {packer} install --root <host-root> \"{d}/bundle\"");
            println!(
                "  cmake -S \"{d}\" -B \"{d}/build-host\" -G Ninja -DCMAKE_PREFIX_PATH=\"{prefix}\""
            );
            println!("  cmake --build \"{d}/build-host\"");
            println!("  \"{d}/build-host/{name}-host\" \"<host-root>/bundles/{id}/{VERSION}\"");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn scratch(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("modukit-cli-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn names_follow_the_manifest_grammar() {
        assert_eq!(
            sanitize_name("Hello World"),
            Some("hello-world".to_string())
        );
        assert_eq!(sanitize_name("My_Bundle"), Some("my_bundle".to_string()));
        assert_eq!(sanitize_name("2fast"), Some("bundle-2fast".to_string()));
        assert_eq!(sanitize_name("--"), None);
        assert_eq!(sanitize_name(""), None);
    }

    #[test]
    fn c_scaffold_writes_a_packer_owned_project() {
        let base = scratch("c");
        let dir = base.join("hello-bundle");
        run("c", &dir).expect("scaffold c");
        let cmake = std::fs::read_to_string(dir.join("CMakeLists.txt")).expect("cmake");
        assert!(cmake.contains("set(MODUKIT_BUNDLE_ID \"com.example.hello-bundle\")"));
        assert!(cmake.contains("find_package(ModuKit 0.1 REQUIRED COMPONENTS core)"));
        assert!(
            !dir.join("modukit.toml").exists(),
            "the packer owns the manifest"
        );
        assert!(dir.join("src/bundle.c").is_file());
        assert!(dir.join("host.c").is_file());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn py_scaffold_writes_an_absolute_runner() {
        if find_exe("python3").is_none() {
            eprintln!("skip: python3 not on PATH");
            return;
        }
        let base = scratch("py");
        let dir = base.join("echo-app");
        run("py", &dir).expect("scaffold py");
        let manifest = std::fs::read_to_string(dir.join("modukit.toml")).expect("manifest");
        assert!(manifest.contains("kind = \"exe\""));
        assert!(manifest.contains("artifact = \"echo.py\""));
        let runner = manifest
            .lines()
            .find_map(|l| l.strip_prefix("runner = \""))
            .and_then(|rest| rest.strip_suffix('"'))
            .expect("runner line");
        assert!(
            Path::new(runner).is_absolute(),
            "runner must be absolute: {runner}"
        );
        assert!(Path::new(runner).is_file());
        assert!(dir.join("bundle_runtime.py").is_file());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn non_empty_directory_is_refused() {
        let dir = scratch("refuse");
        std::fs::create_dir_all(&dir).expect("scratch");
        std::fs::write(dir.join("keep.txt"), "x").expect("plant");
        let err = run("c", &dir).expect_err("must refuse");
        assert!(err.contains("not empty"), "got: {err}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn unknown_band_is_refused() {
        let dir = scratch("band");
        let err = run("wasm", &dir).expect_err("must refuse");
        assert!(err.contains("unknown band"), "got: {err}");
        assert!(
            !dir.exists(),
            "a refused band must not create the directory"
        );
    }

    #[test]
    fn rs_scaffold_writes_a_self_contained_cdylib_project() {
        let base = scratch("rs");
        let dir = base.join("hello-rs");
        run("rs", &dir).expect("scaffold rs");
        let cargo = std::fs::read_to_string(dir.join("Cargo.toml")).expect("cargo");
        assert!(cargo.contains("crate-type = [\"cdylib\"]"));
        assert!(cargo.contains("name = \"hello-rs\""));
        let lib = std::fs::read_to_string(dir.join("src/lib.rs")).expect("lib");
        assert!(lib.contains("modukit_bundle_init"));
        assert!(lib.contains("c\"com.example.hello-rs\""));
        assert!(dir.join("host.c").is_file());
        assert!(dir.join("CMakeLists.txt").is_file());
        let _ = std::fs::remove_dir_all(&base);
    }
}
