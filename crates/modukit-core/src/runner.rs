//! Script-bundle runner policy (adoption-followups B3).
//!
//! A manifest `entry.runner` is either an absolute existing path or a bare
//! command name resolved through `PATH` at spawn. A value that contains a
//! path separator must be absolute; relative-with-separator paths are
//! refused before spawn. `resolve_runner` is the one shared rule for the
//! spawn gate and tests.

use std::env;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

/// True when the runner value carries a path separator (`/`, or `\` for
/// cross-platform manifests).
#[must_use]
pub fn has_path_separator(value: &str) -> bool {
    value.contains('/') || value.contains('\\')
}

/// Shape check shared by manifest parsing and the spawn gate.
///
/// # Errors
///
/// Returns the clear reason text when the runner is empty or uses a relative
/// path with a separator.
pub fn validate_runner_shape(value: &str) -> Result<(), String> {
    if value.is_empty() {
        return Err("runner must not be empty".to_string());
    }
    if has_path_separator(value) && !Path::new(value).is_absolute() {
        return Err(format!(
            "runner {value:?} contains a path separator but is not absolute; \
             use an absolute path or a bare command name"
        ));
    }
    Ok(())
}

fn candidate_extensions() -> Vec<String> {
    if cfg!(windows) {
        env::var("PATHEXT")
            .unwrap_or_else(|_| ".EXE;.CMD;.BAT;.COM".to_string())
            .split(';')
            .filter(|ext| !ext.is_empty())
            .map(|ext| ext.to_ascii_lowercase())
            .collect()
    } else {
        vec![String::new()]
    }
}

fn resolve_runner_with_path(value: &str, path_var: Option<&OsStr>) -> Result<PathBuf, String> {
    validate_runner_shape(value)?;
    if !has_path_separator(value) {
        let paths = path_var.ok_or_else(|| format!("runner {value:?} needs PATH to resolve"))?;
        let exts = candidate_extensions();
        for dir in env::split_paths(paths) {
            for ext in &exts {
                let candidate = if ext.is_empty() {
                    dir.join(value)
                } else {
                    dir.join(format!("{value}{ext}"))
                };
                if candidate.is_file() {
                    return Ok(candidate);
                }
            }
        }
        return Err(format!("runner {value:?} not found on PATH"));
    }
    let path = PathBuf::from(value);
    if !path.is_file() {
        return Err(format!("runner {value:?} is not an existing file"));
    }
    Ok(path)
}

/// Resolve a manifest runner against the current process environment.
///
/// # Errors
///
/// Shape violations, a bare name missing from `PATH`, or an absolute path
/// that is not an existing file.
pub fn resolve_runner(value: &str) -> Result<PathBuf, String> {
    let path_var = env::var_os("PATH");
    resolve_runner_with_path(value, path_var.as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shape_accepts_bare_and_absolute_and_refuses_relative() {
        assert!(validate_runner_shape("python3").is_ok());
        assert!(validate_runner_shape("/usr/bin/python3").is_ok());
        assert!(validate_runner_shape("bin/python3").is_err());
        assert!(validate_runner_shape("./python3").is_err());
        assert!(validate_runner_shape("").is_err());
    }

    #[test]
    fn bare_runner_resolves_through_path_and_missing_is_refused() {
        let dir = env::temp_dir().join(format!("modukit-runner-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch dir");
        let tool = dir.join("modukit-test-interpreter");
        std::fs::write(&tool, "#!/bin/sh\n").expect("scratch interpreter");
        let joined = env::join_paths([dir.clone()]).expect("join path");
        let resolved = resolve_runner_with_path("modukit-test-interpreter", Some(&joined))
            .expect("bare runner resolves");
        assert_eq!(resolved, tool);
        let missing = resolve_runner_with_path("modukit-missing-interpreter", Some(&joined));
        assert!(missing.is_err(), "missing bare runner must be refused");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn absolute_missing_runner_is_refused() {
        let err = resolve_runner("/nonexistent/modukit-runner-for-test");
        assert!(err.is_err(), "missing absolute runner must be refused");
    }
}
