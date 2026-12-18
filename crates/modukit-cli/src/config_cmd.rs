//! B5 ConfigAdmin operator path: offline persistence under `modukit config`.
//!
//! ```text
//! modukit config set  --root <host-root> <bundle-id> <key> <value>
//! modukit config get  --root <host-root> <bundle-id> <key>
//! modukit config list --root <host-root> [<bundle-id>]
//! ```
//!
//! Validation uses the installed manifest's `config_live`: an undeclared key
//! is refused with the same NotLive wording as the kernel door. Values persist
//! in the bundle's install data slot (`<root>/data/<id>/config.toml`);
//! `modukit-host --root` applies them through the kernel config door at boot
//! (manifest `[config]` defaults < persisted overrides) and emits the normal
//! `config/<bundle-id>` bus event. Script bundles can declare `config_live`
//! and receive the bus event, but the scaffolded script templates do not
//! subscribe to the config topic by default - that is a script-side choice.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use modukit_core::bundle::{ACTIVE_VERSION_MARKER, PENDING_UPDATE_MARKER, read_version_marker};
use modukit_core::config::ConfigAdmin;
use modukit_core::identity::{BundleId, validate_reverse_dns};
use modukit_core::manifest::Manifest;
use modukit_core::version::validate_version;

pub enum ConfigCommand {
    Set {
        root: PathBuf,
        id: String,
        key: String,
        value: String,
    },
    Get {
        root: PathBuf,
        id: String,
        key: String,
    },
    List {
        root: PathBuf,
        id: Option<String>,
    },
}

pub fn usage_error() -> i32 {
    eprintln!(
        "usage:\n  modukit config set --root <host-root> <bundle-id> <key> <value>\n  modukit config get --root <host-root> <bundle-id> <key>\n  modukit config list --root <host-root> [<bundle-id>]"
    );
    2
}

pub fn parse(args: &[String]) -> Option<ConfigCommand> {
    let (verb, rest) = args.split_first()?;
    let mut root: Option<PathBuf> = None;
    let mut positional: Vec<String> = Vec::new();
    let mut i = 0;
    while i < rest.len() {
        match rest[i].as_str() {
            "--root" if i + 1 < rest.len() => {
                root = Some(PathBuf::from(&rest[i + 1]));
                i += 2;
            }
            other if other.starts_with("--") => return None,
            other => {
                positional.push(other.to_string());
                i += 1;
            }
        }
    }
    let root = root?;
    match verb.as_str() {
        "set" => {
            let [id, key, value] = positional.as_slice() else {
                return None;
            };
            Some(ConfigCommand::Set {
                root,
                id: id.clone(),
                key: key.clone(),
                value: value.clone(),
            })
        }
        "get" => {
            let [id, key] = positional.as_slice() else {
                return None;
            };
            Some(ConfigCommand::Get {
                root,
                id: id.clone(),
                key: key.clone(),
            })
        }
        "list" => match positional.as_slice() {
            [] => Some(ConfigCommand::List { root, id: None }),
            [id] => Some(ConfigCommand::List {
                root,
                id: Some(id.clone()),
            }),
            _ => None,
        },
        _ => None,
    }
}

/// Resolve an installed bundle's selected manifest (pending > active > single
/// version) without writing any marker. Read-only CLI path.
fn resolve_manifest(root: &Path, id: &str) -> Result<Manifest, String> {
    validate_reverse_dns(id).map_err(|e| format!("bundle id {id:?}: {e}"))?;
    let id_dir = root.join("bundles").join(id);
    if !id_dir.is_dir() {
        return Err(format!(
            "no installed bundle {id:?} under {}",
            root.display()
        ));
    }
    let active = read_version_marker(&id_dir.join(ACTIVE_VERSION_MARKER))
        .map_err(|e| format!("{id}: active marker: {e}"))?;
    let pending = read_version_marker(&id_dir.join(PENDING_UPDATE_MARKER))
        .map_err(|e| format!("{id}: pending marker: {e}"))?;
    let version = match (pending, active) {
        (Some(v), _) => v,
        (None, Some(v)) => v,
        (None, None) => {
            let mut versions: Vec<String> = std::fs::read_dir(&id_dir)
                .map_err(|e| format!("read {}: {e}", id_dir.display()))?
                .filter_map(|entry| entry.ok())
                .filter_map(|entry| {
                    let path = entry.path();
                    if path.is_dir() && path.join("modukit.toml").is_file() {
                        entry.file_name().into_string().ok()
                    } else {
                        None
                    }
                })
                .collect();
            for version in &versions {
                validate_version(version)
                    .map_err(|e| format!("{id}: version directory {version:?}: {e}"))?;
            }
            versions.sort();
            match versions.len() {
                1 => versions.remove(0),
                0 => return Err(format!("{id}: no installed version")),
                _ => {
                    return Err(format!(
                        "{id}: multiple installed versions {versions:?} and no active marker"
                    ));
                }
            }
        }
    };
    let manifest_path = id_dir.join(&version).join("modukit.toml");
    let text = std::fs::read_to_string(&manifest_path)
        .map_err(|e| format!("read {}: {e}", manifest_path.display()))?;
    let manifest = Manifest::from_toml_str(&text)
        .map_err(|e| format!("parse {}: {e}", manifest_path.display()))?;
    if manifest.id.as_str() != id {
        return Err(format!(
            "{id}: installed manifest carries id {:?}",
            manifest.id.as_str()
        ));
    }
    Ok(manifest)
}

fn admin_for(manifest: &Manifest, root: &Path) -> Result<ConfigAdmin, String> {
    let admin = ConfigAdmin::new().with_persistence(root.join("data"));
    if let Some(err) = admin.load_error() {
        return Err(format!("config load failed: {err}"));
    }
    admin.declare(manifest.id.clone(), manifest.config_live.clone());
    admin.seed(&manifest.id, manifest.config_defaults.clone());
    Ok(admin)
}

fn require_live(manifest: &Manifest, key: &str) -> Result<(), String> {
    if manifest.config_live.iter().any(|k| k == key) {
        Ok(())
    } else {
        Err(format!(
            "config key {key:?} is not declared in bundle {}'s config_live - hot-apply refused (declare it first, 05 §6)",
            manifest.id.as_str()
        ))
    }
}

pub fn run(command: ConfigCommand) -> Result<(), String> {
    match command {
        ConfigCommand::Set {
            root,
            id,
            key,
            value,
        } => {
            let manifest = resolve_manifest(&root, &id)?;
            require_live(&manifest, &key)?;
            let admin = admin_for(&manifest, &root)?;
            let bundle = BundleId::new(id.clone());
            admin
                .set(&bundle, &key, &value)
                .map_err(|e| e.to_string())?;
            println!("set {id} {key}={value}");
            Ok(())
        }
        ConfigCommand::Get { root, id, key } => {
            let manifest = resolve_manifest(&root, &id)?;
            require_live(&manifest, &key)?;
            let admin = admin_for(&manifest, &root)?;
            let bundle = BundleId::new(id.clone());
            match admin.get(&bundle, &key) {
                Some(value) => {
                    println!("{value}");
                    Ok(())
                }
                None => Err(format!("config key {key:?} is not set for bundle {id}")),
            }
        }
        ConfigCommand::List { root, id } => {
            let ids = match id {
                Some(id) => vec![id],
                None => {
                    let bundles = root.join("bundles");
                    let mut names: Vec<String> = std::fs::read_dir(&bundles)
                        .map_err(|e| format!("read {}: {e}", bundles.display()))?
                        .filter_map(|entry| entry.ok())
                        .filter(|entry| entry.path().is_dir())
                        .filter_map(|entry| entry.file_name().into_string().ok())
                        .collect();
                    names.sort();
                    names
                }
            };
            for id in ids {
                let manifest = resolve_manifest(&root, &id)?;
                let admin = admin_for(&manifest, &root)?;
                let bundle = BundleId::new(id.clone());
                let values: BTreeMap<String, String> = admin
                    .list(&bundle)
                    .into_iter()
                    .filter(|(key, _)| manifest.config_live.iter().any(|live| live == key))
                    .collect();
                if values.is_empty() {
                    println!("{id}: (no declared config values)");
                } else {
                    for (key, value) in values {
                        println!("{id} {key}={value}");
                    }
                }
            }
            Ok(())
        }
    }
}

#[cfg(test)]
mod h9_tests {
    use super::*;

    #[test]
    fn resolve_manifest_rejects_invalid_bundle_id() {
        let root = std::env::temp_dir().join(format!("modukit-cfg-h9-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let err = resolve_manifest(&root, "Bad/../id").unwrap_err();
        assert!(err.contains("bundle id"), "{err}");
    }
}
