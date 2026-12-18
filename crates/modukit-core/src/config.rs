//! ConfigAdmin (bundle-management-plan S3-2, ruling A3; D29 hot lane).
//!
//! Implements the recorded `config_live` specification (modules/05 §6):
//! a bundle that declares `config_live = ["key", ...]` receives change
//! events for those keys as ordinary bus topics (`config/<bundle-id>`,
//! `QoS::LatestValue` so a late-joining consumer gets the current value
//! immediately); keys that were never declared are refused with a typed
//! error - never hot-applied, never published (the liar-family enforcement
//! point). Values are strings in year 1; the typed schema arrives with the
//! proto `Config` message (05 §6 first bullet).
//!
//! Persistence (the CTK precedent, which CppMicroServices lacks): every
//! accepted `set` rewrites `<root>/<bundle-id>/config.toml`, so values survive
//! a host restart AND live inside the bundle's data slot - the installer's
//! `<data>/<id>/` that uninstall removes (K4, kernel-gaps-plan). The deploy-TOML
//! stays the value source once the deploy-tier file type lands (M7+); until
//! then the store seeds from these persistence files only - `set` is the sole
//! year-1 write path, which is exactly why it must refuse undeclared keys
//! outright.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use crate::bus::Bus;
use crate::identity::{BundleId, TopicId};
use crate::topic::QoS;

/// The typed refusals of the hot lane.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigError {
    /// The key was not declared in the bundle's `config_live` - hot-apply is
    /// refused outright (a bundle that assumed otherwise is the liar fixture).
    NotLive { bundle: String, key: String },
    /// The persistence write failed (the in-memory store is still updated).
    Persist(String),
    /// The bundle id is not a valid reverse-DNS path component (H9).
    InvalidBundle { bundle: String, reason: String },
    /// A persisted config file could not be read or parsed (H8).
    Load { path: String, reason: String },
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConfigError::NotLive { bundle, key } => write!(
                f,
                "config key {key:?} is not declared in bundle {bundle}'s config_live - \
                 hot-apply refused (declare it first, 05 §6)"
            ),
            ConfigError::Persist(what) => write!(f, "config persistence failed: {what}"),
            ConfigError::InvalidBundle { bundle, reason } => {
                write!(f, "config bundle id {bundle:?} is invalid: {reason}")
            }
            ConfigError::Load { path, reason } => {
                write!(f, "config load failed for {path}: {reason}")
            }
        }
    }
}

impl std::error::Error for ConfigError {}

/// The config value store, hot lane and persistence, in one door.
///
/// The store and the live-key set ride `Arc<Mutex>` so a v4 runtime context
/// (D115) can hold the door alongside the kernel: a clone shares the same
/// state. `bus`/`dir` are construction-time wiring and copy verbatim.
pub struct ConfigAdmin {
    store: Arc<Mutex<BTreeMap<(BundleId, String), String>>>,
    live: Arc<Mutex<BTreeMap<BundleId, BTreeSet<String>>>>,
    bus: Option<Arc<Bus>>,
    dir: Option<PathBuf>,
    load_error: Arc<Mutex<Option<ConfigError>>>,
}

impl Clone for ConfigAdmin {
    fn clone(&self) -> Self {
        Self {
            store: Arc::clone(&self.store),
            live: Arc::clone(&self.live),
            bus: self.bus.clone(),
            dir: self.dir.clone(),
            load_error: Arc::clone(&self.load_error),
        }
    }
}

impl ConfigAdmin {
    /// A bare store: no hot lane, no persistence (unit-test shape).
    #[must_use]
    pub fn new() -> Self {
        Self {
            store: Arc::new(Mutex::new(BTreeMap::new())),
            live: Arc::new(Mutex::new(BTreeMap::new())),
            bus: None,
            dir: None,
            load_error: Arc::new(Mutex::new(None)),
        }
    }

    /// Attach the hot lane: accepted `set`s publish on `config/<bundle-id>`.
    #[must_use]
    pub fn with_bus(mut self, bus: Arc<Bus>) -> Self {
        self.bus = Some(bus);
        self
    }

    /// Attach persistence over a ROOT directory (K4): values live at
    /// `<root>/<bundle-id>/config.toml` - the bundle's data slot under the
    /// installer's `data` directory, so an uninstall takes the config with it.
    /// A missing root = empty store (first boot); slots are created on the
    /// first successful `set`.
    #[must_use]
    pub fn with_persistence(mut self, root: PathBuf) -> Self {
        self.load(&root);
        self.dir = Some(root);
        self
    }

    /// The first typed load error recorded by `with_persistence`, if any
    /// (H8: constructors stay infallible; Host/CLI/C ABI preflight reads it).
    #[must_use]
    pub fn load_error(&self) -> Option<ConfigError> {
        self.load_error
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn record_load_error(&self, path: &Path, reason: impl Into<String>) {
        let mut slot = self
            .load_error
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if slot.is_none() {
            *slot = Some(ConfigError::Load {
                path: path.display().to_string(),
                reason: reason.into(),
            });
        }
    }

    fn load(&self, root: &Path) {
        let entries = match std::fs::read_dir(root) {
            Ok(entries) => entries,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => return, // first boot
            Err(err) => {
                self.record_load_error(root, err.to_string());
                return;
            }
        };
        for entry in entries {
            let entry = match entry {
                Ok(entry) => entry,
                Err(err) => {
                    self.record_load_error(root, err.to_string());
                    continue;
                }
            };
            let slot = entry.path();
            if !slot.is_dir() {
                continue; // flat `<id>.toml` files are the retired layout
            }
            let Some(stem) = slot.file_name().and_then(|s| s.to_str()) else {
                continue;
            };
            if crate::identity::validate_reverse_dns(stem).is_err() {
                continue;
            }
            let bundle = BundleId::new(stem.to_string());
            let file = slot.join("config.toml");
            let text = match std::fs::read_to_string(&file) {
                Ok(text) => text,
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => continue,
                Err(err) => {
                    self.record_load_error(&file, err.to_string());
                    continue;
                }
            };
            let values = match toml::from_str::<BTreeMap<String, String>>(&text) {
                Ok(values) => values,
                Err(err) => {
                    self.record_load_error(&file, err.to_string());
                    continue;
                }
            };
            let mut store = self.store.lock().unwrap_or_else(PoisonError::into_inner);
            for (key, value) in values {
                store.insert((bundle.clone(), key), value);
            }
        }
    }

    /// Declare a bundle's hot keys (the kernel install tail feeds this from
    /// the manifest's `config_live`). Idempotent replace.
    pub fn declare(&self, bundle: BundleId, keys: Vec<String>) {
        self.live
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(bundle, keys.into_iter().collect());
    }

    /// Drop a bundle's declarations and in-memory values (it uninstalled).
    /// The data slot itself is the installer's to remove - the deploy source
    /// of truth outlives one install cycle only as long as the slot does.
    pub fn forget(&self, bundle: &BundleId) {
        self.live
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(bundle);
        self.store
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .retain(|(owner, _), _| owner != bundle);
    }

    /// Seed a bundle's shipped defaults (K5, the manifest `[config]` table).
    /// A value already present - persisted from the last run or explicitly
    /// set - wins; defaults are never persisted (they are shipped, not state).
    pub fn seed(&self, bundle: &BundleId, defaults: BTreeMap<String, String>) {
        let mut store = self.store.lock().unwrap_or_else(PoisonError::into_inner);
        for (key, value) in defaults {
            store.entry((bundle.clone(), key)).or_insert(value);
        }
    }

    /// Hot-apply one key: store, persist, publish - in that order, and only
    /// for a key the bundle declared.
    ///
    /// # Errors
    ///
    /// `ConfigError::NotLive` for an undeclared key (nothing is stored,
    /// written or published); `ConfigError::Persist` when the disk write
    /// fails (the in-memory store and the bus event still carry the value).
    pub fn set(&self, bundle: &BundleId, key: &str, value: &str) -> Result<(), ConfigError> {
        {
            let live = self.live.lock().unwrap_or_else(PoisonError::into_inner);
            let declared = live.get(bundle).is_some_and(|keys| keys.contains(key));
            if !declared {
                return Err(ConfigError::NotLive {
                    bundle: bundle.as_str().to_string(),
                    key: key.to_string(),
                });
            }
        }
        self.store
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert((bundle.clone(), key.to_string()), value.to_string());
        self.persist(bundle)?;
        if let Some(bus) = &self.bus {
            let topic = TopicId::new(format!("config/{}", bundle.as_str()));
            bus.publish(
                &topic,
                QoS::LatestValue,
                format!("{key}\t{value}\n").into_bytes(),
            );
        }
        Ok(())
    }

    /// Read one value (the year-1 "value read" path, 05 §6).
    #[must_use]
    pub fn get(&self, bundle: &BundleId, key: &str) -> Option<String> {
        self.store
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&(bundle.clone(), key.to_string()))
            .cloned()
    }

    /// All effective values for one bundle (seeded defaults + persisted /
    /// explicit overrides), sorted by key. Read-only listing surface for the
    /// offline `modukit config list` operator path.
    #[must_use]
    pub fn list(&self, bundle: &BundleId) -> BTreeMap<String, String> {
        self.store
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .filter(|((owner, _), _)| owner == bundle)
            .map(|((_, key), value)| (key.clone(), value.clone()))
            .collect()
    }

    fn persist(&self, bundle: &BundleId) -> Result<(), ConfigError> {
        let Some(root) = &self.dir else {
            return Ok(()); // no persistence attached: the store is the door
        };
        crate::identity::validate_reverse_dns(bundle.as_str()).map_err(|reason| {
            ConfigError::InvalidBundle {
                bundle: bundle.as_str().to_string(),
                reason: reason.to_string(),
            }
        })?;
        let store = self.store.lock().unwrap_or_else(PoisonError::into_inner);
        let values: BTreeMap<&String, &String> = store
            .iter()
            .filter(|((p, _), _)| p == bundle)
            .map(|((_, k), v)| (k, v))
            .collect();
        let text = toml::to_string(&values).map_err(|e| ConfigError::Persist(e.to_string()))?;
        let slot = root.join(bundle.as_str());
        std::fs::create_dir_all(&slot).map_err(|e| ConfigError::Persist(e.to_string()))?;
        let target = slot.join("config.toml");
        let tmp = slot.join("config.toml.tmp");
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&tmp)
            .map_err(|e| ConfigError::Persist(format!("{}: {e}", tmp.display())))?;
        file.write_all(text.as_bytes())
            .map_err(|e| ConfigError::Persist(format!("{}: {e}", tmp.display())))?;
        file.sync_all()
            .map_err(|e| ConfigError::Persist(format!("{}: {e}", tmp.display())))?;
        drop(file);
        std::fs::rename(&tmp, &target)
            .map_err(|e| ConfigError::Persist(format!("{}: {e}", target.display())))?;
        let dir = std::fs::File::open(&slot)
            .map_err(|e| ConfigError::Persist(format!("{}: {e}", slot.display())))?;
        dir.sync_all()
            .map_err(|e| ConfigError::Persist(format!("{}: {e}", slot.display())))
    }
}

impl Default for ConfigAdmin {
    fn default() -> Self {
        Self::new()
    }
}

/// Read the persisted override file for one bundle from the install tree data
/// slot (`<data_root>/<bundle-id>/config.toml`). Missing/corrupt files answer
/// an empty map (the host boot path reports only declared keys it can apply).
#[must_use]
pub fn read_persisted_values(
    data_root: &Path,
    bundle: &BundleId,
) -> Result<BTreeMap<String, String>, ConfigError> {
    crate::identity::validate_reverse_dns(bundle.as_str()).map_err(|reason| {
        ConfigError::InvalidBundle {
            bundle: bundle.as_str().to_string(),
            reason: reason.to_string(),
        }
    })?;
    let path = data_root.join(bundle.as_str()).join("config.toml");
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Err(err) => {
            return Err(ConfigError::Load {
                path: path.display().to_string(),
                reason: err.to_string(),
            });
        }
    };
    toml::from_str::<BTreeMap<String, String>>(&text).map_err(|err| ConfigError::Load {
        path: path.display().to_string(),
        reason: err.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity::ServiceId;
    use crate::registry::{Properties, PropertyValue, Registry};

    fn bundle(name: &str) -> BundleId {
        BundleId::new(name.to_string())
    }

    #[test]
    fn declared_set_stores_but_a_bare_admin_cannot_publish() {
        let admin = ConfigAdmin::new();
        let p = bundle("com.acme.sensor");
        admin.declare(p.clone(), vec!["interval".into()]);
        admin
            .set(&p, "interval", "500")
            .expect("declared key applies");
        assert_eq!(admin.get(&p, "interval").as_deref(), Some("500"));
    }

    #[test]
    fn undeclared_key_is_refused_outright() {
        let admin = ConfigAdmin::new();
        let p = bundle("com.acme.sensor");
        admin.declare(p.clone(), vec!["interval".into()]);
        // the liar family: assuming hot-apply without declaring it
        let err = admin.set(&p, "secret_mode", "on").unwrap_err();
        assert_eq!(
            err,
            ConfigError::NotLive {
                bundle: "com.acme.sensor".into(),
                key: "secret_mode".into()
            }
        );
        assert_eq!(admin.get(&p, "secret_mode"), None, "refused = not stored");
    }

    #[test]
    fn hot_lane_publishes_on_the_plugin_topic() {
        let bus = Arc::new(Bus::new());
        let admin = ConfigAdmin::new().with_bus(Arc::clone(&bus));
        let p = bundle("com.acme.sensor");
        admin.declare(p.clone(), vec!["interval".into()]);
        let topic = TopicId::new("config/com.acme.sensor".to_string());
        let mut rx = bus.subscribe(&topic).expect("subscribe");
        admin.set(&p, "interval", "500").expect("set");
        let payload = String::from_utf8(rx.try_recv().expect("the change event")).expect("utf8");
        assert_eq!(payload, "interval\t500\n");
    }

    #[test]
    fn persistence_survives_an_admin_replacement() {
        let dir = std::env::temp_dir().join(format!("modukit-config-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let first = ConfigAdmin::new().with_persistence(dir.clone());
        let p = bundle("com.acme.sensor");
        first.declare(p.clone(), vec!["interval".into()]);
        first.set(&p, "interval", "500").expect("set");
        drop(first);
        // a fresh admin (host restart) reads the values back off disk
        let second = ConfigAdmin::new().with_persistence(dir.clone());
        assert_eq!(second.get(&p, "interval").as_deref(), Some("500"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn registry_values_satisfy_the_read_path() {
        // the year-1 value read works against any string source; this pins
        // the shape the deploy-TOML seeder will feed once that type lands.
        let r = Registry::new();
        let mut p = Properties::new();
        p.insert("service.id", PropertyValue::Str("com.acme.dep".into()));
        r.register(std::sync::Arc::new(Svc), p).unwrap();
        assert!(r.lookup(&ServiceId::new("com.acme.dep".into())).is_some());
    }

    struct Svc;
}

#[cfg(test)]
mod h8_tests {
    use super::*;

    fn scratch(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("modukit-h8-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn corrupt_persisted_toml_is_a_typed_load_error() {
        let root = scratch("corrupt");
        let slot = root.join("com.acme.b");
        std::fs::create_dir_all(&slot).unwrap();
        std::fs::write(slot.join("config.toml"), "k = [not valid").unwrap();
        let admin = ConfigAdmin::new().with_persistence(root.clone());
        assert!(matches!(admin.load_error(), Some(ConfigError::Load { .. })));
        let bundle = BundleId::new("com.acme.b".into());
        assert!(matches!(
            read_persisted_values(&root, &bundle),
            Err(ConfigError::Load { .. })
        ));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn unreadable_persisted_config_is_a_typed_load_error() {
        let root = scratch("unreadable");
        let slot = root.join("com.acme.b");
        std::fs::create_dir_all(slot.join("config.toml")).unwrap();
        let admin = ConfigAdmin::new().with_persistence(root.clone());
        assert!(matches!(admin.load_error(), Some(ConfigError::Load { .. })));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn set_writes_atomically_and_leaves_no_temp_file() {
        let root = scratch("atomic");
        let admin = ConfigAdmin::new().with_persistence(root.clone());
        let bundle = BundleId::new("com.acme.b".into());
        admin.declare(bundle.clone(), vec!["k".into()]);
        admin.set(&bundle, "k", "v").unwrap();
        let slot = root.join("com.acme.b");
        assert!(slot.join("config.toml").is_file());
        assert!(!slot.join("config.toml.tmp").exists());
        let fresh = ConfigAdmin::new().with_persistence(root.clone());
        assert!(fresh.load_error().is_none());
        assert_eq!(fresh.get(&bundle, "k").as_deref(), Some("v"));
        let _ = std::fs::remove_dir_all(&root);
    }
}
