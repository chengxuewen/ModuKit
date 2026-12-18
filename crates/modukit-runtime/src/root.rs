//! B4 install-root deployment resolution (`modukit-host --root <dir>`).
//!
//! Reads `<root>/bundles/<id>/<version>/modukit.toml`, selects the version to
//! boot deterministically from the per-bundle markers (`update.pending`
//! validated wins as next-start candidate; else `active` validated; else
//! exactly one installed version as initial selection; several versions with
//! no marker refuse). Missing/corrupt markers or targets are refusals, never a
//! silent fallback. Promotion (write `active` atomically, then clear
//! `update.pending`) happens only after the host starts the bundle.

use std::path::{Path, PathBuf};

use modukit_core::bundle::{
    ACTIVE_VERSION_MARKER, PENDING_UPDATE_MARKER, read_version_marker, verify_installed_bundle,
    write_version_marker,
};
use modukit_core::identity::{BundleId, validate_reverse_dns};
use modukit_core::manifest::{Manifest, PlacementKind};
use modukit_core::version::validate_version;

/// What the host must do after a root-selected bundle starts successfully.
#[derive(Debug, Clone)]
pub struct Activation {
    id_dir: PathBuf,
    version: String,
    had_pending: bool,
}

impl Activation {
    /// Promote the started version to `active` and clear `update.pending`.
    /// Idempotent: a crash between the two writes re-runs the same promotion.
    ///
    /// # Errors
    ///
    /// Human-readable marker write/remove failure.
    pub fn promote(&self) -> Result<(), String> {
        let active = self.id_dir.join(ACTIVE_VERSION_MARKER);
        write_version_marker(&active, &self.version)
            .map_err(|e| format!("promote active {}: {e}", active.display()))?;
        if self.had_pending {
            let pending = self.id_dir.join(PENDING_UPDATE_MARKER);
            match std::fs::remove_file(&pending) {
                Ok(()) => {}
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
                Err(err) => return Err(format!("clear pending {}: {err}", pending.display())),
            }
        }
        Ok(())
    }
}

/// One selected install-root bundle ready for the host's boot DAG.
pub struct RootEntry {
    pub manifest: Manifest,
    pub id: BundleId,
    pub start_level: i32,
    pub source: String,
    pub raw: Vec<u8>,
    pub activation: Activation,
}

/// Resolve every installed bundle under `<root>/bundles/<id>/`.
///
/// # Errors
///
/// Missing tree, corrupt markers, ambiguous multi-version selection without a
/// marker, missing/mismatched manifest or artifact, or non-exe placements.
pub fn load_root(root: &Path) -> Result<Vec<RootEntry>, String> {
    let bundles_dir = root.join("bundles");
    if !bundles_dir.is_dir() {
        return Err(format!(
            "install root {} has no bundles/ directory",
            root.display()
        ));
    }
    let mut id_dirs: Vec<PathBuf> = std::fs::read_dir(&bundles_dir)
        .map_err(|e| format!("read {}: {e}", bundles_dir.display()))?
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    id_dirs.sort();
    if id_dirs.is_empty() {
        return Err(format!(
            "install root {} carries no installed bundles",
            root.display()
        ));
    }
    let mut entries = Vec::new();
    for id_dir in id_dirs {
        let id_name = id_dir
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(|| format!("unusable bundle directory {}", id_dir.display()))?
            .to_string();
        entries.push(load_one(&id_name, &id_dir)?);
    }
    Ok(entries)
}

fn load_one(id_name: &str, id_dir: &Path) -> Result<RootEntry, String> {
    validate_reverse_dns(id_name).map_err(|e| format!("bundle directory {id_name:?}: {e}"))?;
    let active_path = id_dir.join(ACTIVE_VERSION_MARKER);
    let pending_path = id_dir.join(PENDING_UPDATE_MARKER);
    let active = read_version_marker(&active_path)
        .map_err(|e| format!("bundle {id_name}: active marker: {e}"))?;
    let pending = read_version_marker(&pending_path)
        .map_err(|e| format!("bundle {id_name}: pending marker: {e}"))?;

    let (version, had_pending) = match (pending, active) {
        (Some(version), _) => (version, true),
        (None, Some(version)) => (version, false),
        (None, None) => {
            let mut versions: Vec<String> = std::fs::read_dir(id_dir)
                .map_err(|e| format!("read {}: {e}", id_dir.display()))?
                .filter_map(|entry| entry.ok())
                .filter_map(|entry| {
                    let path = entry.path();
                    if !path.is_dir() || !path.join("modukit.toml").is_file() {
                        return None;
                    }
                    entry.file_name().into_string().ok()
                })
                .collect();
            for version in &versions {
                validate_version(version)
                    .map_err(|e| format!("bundle {id_name}: version directory {version:?}: {e}"))?;
            }
            versions.sort();
            match versions.len() {
                0 => {
                    return Err(format!(
                        "bundle {id_name}: no installed version under {}",
                        id_dir.display()
                    ));
                }
                1 => (versions.remove(0), true),
                _ => {
                    return Err(format!(
                        "bundle {id_name}: multiple installed versions {versions:?} and no active marker"
                    ));
                }
            }
        }
    };

    let version_dir = id_dir.join(&version);
    if !version_dir.is_dir() {
        return Err(format!(
            "bundle {id_name}: selected version {version} directory is missing ({})",
            version_dir.display()
        ));
    }
    let manifest_path = version_dir.join("modukit.toml");
    let raw = std::fs::read(&manifest_path).map_err(|e| {
        format!(
            "bundle {id_name} {version}: read {}: {e}",
            manifest_path.display()
        )
    })?;
    let text = String::from_utf8(raw.clone())
        .map_err(|e| format!("bundle {id_name} {version}: manifest not UTF-8: {e}"))?;
    let mut manifest = Manifest::from_toml_str(&text)
        .map_err(|e| format!("bundle {id_name} {version}: parse manifest: {e}"))?;
    if manifest.id.as_str() != id_name {
        return Err(format!(
            "bundle {id_name} {version}: manifest id {:?} disagrees with its directory",
            manifest.id.as_str()
        ));
    }
    if manifest.version != version {
        return Err(format!(
            "bundle {id_name}: marker names {version} but manifest says {}",
            manifest.version
        ));
    }
    verify_installed_bundle(&version_dir, &text)
        .map_err(|e| format!("bundle {id_name} {version}: verify installed tree: {e}"))?;
    if manifest.entry.kind != PlacementKind::Exe {
        return Err(format!(
            "bundle {id_name} {version}: host --root serves exe manifests only (got {})",
            manifest.entry.kind
        ));
    }
    let artifact_path = if Path::new(&manifest.entry.artifact).is_relative() {
        version_dir.join(&manifest.entry.artifact)
    } else {
        PathBuf::from(&manifest.entry.artifact)
    };
    if !artifact_path.is_file() {
        return Err(format!(
            "bundle {id_name} {version}: artifact missing at {}",
            artifact_path.display()
        ));
    }
    if Path::new(&manifest.entry.artifact).is_relative() {
        manifest.entry.artifact = artifact_path.to_string_lossy().into_owned();
    }
    let start_level = manifest.start_level;
    let id = manifest.id.clone();
    Ok(RootEntry {
        manifest,
        id,
        start_level,
        source: manifest_path.to_string_lossy().into_owned(),
        raw,
        activation: Activation {
            id_dir: id_dir.to_path_buf(),
            version,
            had_pending,
        },
    })
}

#[cfg(test)]
mod h9_tests {
    use super::*;

    fn scratch(tag: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("modukit-root-h9-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn load_root_rejects_bad_bundle_directory_id() {
        let root = scratch("id");
        std::fs::create_dir_all(root.join("bundles").join("Bad")).unwrap();
        let err = match load_root(&root) {
            Ok(_) => panic!("bad id must fail"),
            Err(e) => e,
        };
        assert!(err.contains("bundle directory"), "{err}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn load_root_rejects_non_numeric_version_directory() {
        let root = scratch("ver");
        let ver = root.join("bundles").join("com.acme.b").join("1.0.0-rc1");
        std::fs::create_dir_all(&ver).unwrap();
        std::fs::write(ver.join("modukit.toml"), "").unwrap();
        let err = match load_root(&root) {
            Ok(_) => panic!("bad version dir must fail"),
            Err(e) => e,
        };
        assert!(err.contains("version directory"), "{err}");
        let _ = std::fs::remove_dir_all(&root);
    }
}

#[cfg(test)]
mod h7_tests {
    use super::*;

    #[test]
    fn load_root_rejects_tampered_checklist_member() {
        let root = std::env::temp_dir().join(format!("modukit-root-h7-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let ver = root.join("bundles").join("com.acme.b").join("1.0.0");
        std::fs::create_dir_all(&ver).unwrap();
        let script = ver.join("run.sh");
        std::fs::write(&script, b"tampered").unwrap();
        let manifest = format!(
            "id = \"com.acme.b\"\nversion = \"1.0.0\"\n[entry]\nkind = \"exe\"\nartifact = \"run.sh\"\n[[files]]\npath = \"run.sh\"\nsha256 = \"{}\"\nsize = {}\n",
            "0".repeat(64),
            b"tampered".len()
        );
        std::fs::write(ver.join("modukit.toml"), manifest).unwrap();
        let err = match load_root(&root) {
            Ok(_) => panic!("tampered member must fail"),
            Err(e) => e,
        };
        assert!(err.contains("verify installed tree"), "{err}");
        let _ = std::fs::remove_dir_all(&root);
    }
}
