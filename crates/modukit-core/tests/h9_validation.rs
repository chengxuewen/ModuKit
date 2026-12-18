//! H9: shared reverse-DNS id and numeric dot-segment version validation at
//! manifest parsing, kernel install, markers and config persistence paths.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use modukit_core::bundle::{
    BundleError, BundleInstaller, read_version_marker, write_version_marker,
};
use modukit_core::config::{ConfigAdmin, read_persisted_values};
use modukit_core::error::ManifestError;
use modukit_core::identity::BundleId;
use modukit_core::manifest::Manifest;

const BASE: &str = r#"
id = "com.acme.bundle"
version = "1.2.3"
[entry]
kind = "dl"
artifact = "libfoo.so"
"#;

fn scratch(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("modukit-h9-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn manifest_rejects_bad_id_and_non_numeric_versions() {
    assert!(Manifest::from_toml_str(BASE).is_ok());
    for bad_id in ["com", "Com.acme.bundle", "com.acme.Bad", "com..bundle"] {
        let src = BASE.replace("com.acme.bundle", bad_id);
        let err = Manifest::from_toml_str(&src).expect_err("bad id must fail");
        assert!(matches!(err, ManifestError::BadId(_)), "{bad_id}: {err}");
    }
    for bad_version in ["1.0.0-rc1", "1.0.0+build", "1..0", "abc", ""] {
        let src = BASE.replace("1.2.3", bad_version);
        let err = Manifest::from_toml_str(&src).expect_err("bad version must fail");
        assert!(
            matches!(err, ManifestError::BadVersion(_)),
            "{bad_version}: {err}"
        );
    }
}

#[test]
fn kernel_install_rejects_invalid_manifest_before_staging_moves() {
    let root = scratch("install");
    let installer = BundleInstaller::open(&root, None).unwrap();
    let staged = root.join("staging").join("badver");
    std::fs::create_dir_all(&staged).unwrap();
    std::fs::write(
        staged.join("modukit.toml"),
        BASE.replace("1.2.3", "1.0.0-rc1"),
    )
    .unwrap();
    let err = installer.install("badver").expect_err("must reject");
    assert!(
        matches!(err, BundleError::Manifest(ManifestError::BadVersion(_))),
        "{err}"
    );
    assert!(!root.join("bundles").join("com.acme.bundle").exists());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn version_markers_share_numeric_validation() {
    let root = scratch("marker");
    let marker = root.join("active");
    write_version_marker(&marker, "1.2.3").unwrap();
    assert_eq!(
        read_version_marker(&marker).unwrap().as_deref(),
        Some("1.2.3")
    );
    for bad in ["1.0.0-rc1", "1.0.0+build", "../escape", "1..0"] {
        assert!(
            matches!(
                write_version_marker(&marker, bad),
                Err(BundleError::ManifestField(_))
            ),
            "write {bad:?}"
        );
    }
    std::fs::write(&marker, "1.0.0-rc1\n").unwrap();
    assert!(matches!(
        read_version_marker(&marker),
        Err(BundleError::ManifestField(_))
    ));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn config_persistence_rejects_invalid_bundle_id() {
    let root = scratch("config");
    let admin = ConfigAdmin::new().with_persistence(root.clone());
    let bad = BundleId::new("Bad/../id".to_string());
    admin.declare(bad.clone(), vec!["k".into()]);
    let err = admin.set(&bad, "k", "v").unwrap_err();
    assert!(
        matches!(err, modukit_core::config::ConfigError::InvalidBundle { .. }),
        "{err}"
    );
    assert!(matches!(
        read_persisted_values(&root, &bad),
        Err(modukit_core::config::ConfigError::InvalidBundle { .. })
    ));
    let _ = std::fs::remove_dir_all(&root);
}
