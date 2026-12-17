//! Build-side packer (bundle-pack-plan W1; ruling R3 = A-prime): ONE
//! language-agnostic core that turns a build-tree directory into a complete
//! bundle - manifest + hash checklist, exactly the shape `BundleInstaller`
//! verifies.
//!
//! Two laws decide the design:
//! - the packer NEVER loads the artifact (R1: identity comes from the build
//!   config); cross-compilation works by construction, and a packer must not
//!   execute what it packs;
//! - the bytes are deterministic (stable walk order, total key order, `\n`,
//!   no timestamps / hostnames / build paths) - the precondition for any
//!   future signature and what makes a re-pack byte-identical.
//!
//! The manifest is the trust root and is never a member of its own checklist
//! (05 §4); every OTHER file in the directory must appear (completeness is
//! checked after writing - the installer verifies only listed members).

use std::collections::BTreeSet;
use std::fmt;
use std::path::{Path, PathBuf};

use crate::bundle_files;
use crate::identity::validate_reverse_dns;
use crate::manifest::{Manifest, PlacementKind};
use crate::sha256;

/// The one manifest file name (05 §1). Never a checklist member.
pub const MANIFEST_NAME: &str = "modukit.toml";

/// Typed refusal of the pack core (the bin prints it; tests match it).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PackError {
    /// The id was empty - the build config carries no identity at all.
    EmptyId,
    /// The version was empty or blank.
    EmptyVersion,
    /// The id violates the installer's reverse-DNS grammar.
    Grammar { value: String, reason: String },
    /// The directory does not exist or is not a directory.
    NotADirectory(String),
    /// The directory has no `*.so` candidate, or the named artifact is absent.
    ArtifactNotFound(String),
    /// Several `*.so` files at the top level - the caller must name one.
    ArtifactAmbiguous(Vec<String>),
    /// The manifest's entry artifact has no [[files]] checklist row.
    ArtifactNotListed(String),
    /// A manifest-input field is not supported by the packer.
    UnsupportedManifest(String),
    /// A member path is not valid UTF-8 (the manifest is text).
    NonUtf8Path(String),
    /// Filesystem refusal.
    Io { path: String, reason: String },
    /// The text this core wrote would be rejected by the installer's parser.
    SelfCheck(String),
    /// A listed member no longer matches its declared size/sha256.
    Checklist(String),
}

impl fmt::Display for PackError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PackError::EmptyId => write!(
                f,
                "pack: the bundle id is empty (identity comes from the build config)"
            ),
            PackError::EmptyVersion => write!(f, "pack: the bundle version is empty"),
            PackError::Grammar { value, reason } => {
                write!(
                    f,
                    "pack: id {value:?} violates the reverse-DNS grammar: {reason}"
                )
            }
            PackError::NotADirectory(path) => write!(f, "pack: {path} is not a directory"),
            PackError::ArtifactNotFound(what) => {
                write!(f, "pack: no artifact: {what} (name one with --artifact)")
            }
            PackError::ArtifactAmbiguous(names) => {
                write!(
                    f,
                    "pack: several *.so candidates ({names:?}); name one with --artifact"
                )
            }
            PackError::ArtifactNotListed(path) => {
                write!(f, "pack: artifact {path} carries no hash-manifest entry")
            }
            PackError::UnsupportedManifest(what) => {
                write!(f, "pack: unsupported manifest field: {what}")
            }
            PackError::NonUtf8Path(path) => {
                write!(f, "pack: member path {path:?} is not valid UTF-8")
            }
            PackError::Io { path, reason } => write!(f, "pack: io at {path}: {reason}"),
            PackError::SelfCheck(what) => {
                write!(
                    f,
                    "pack: the written manifest would be rejected by the installer: {what}"
                )
            }
            PackError::Checklist(what) => write!(f, "pack: checklist mismatch: {what}"),
        }
    }
}

impl std::error::Error for PackError {}

/// What one pack produced (plain data - the bin prints it, tests assert it).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackedBundle {
    pub manifest_path: PathBuf,
    pub id: String,
    pub version: String,
    pub artifact: String,
    /// Every checklist member (the artifact included, the manifest excluded).
    pub members: usize,
}

/// Pack `dir` into a complete bundle.
///
/// `artifact` names the entry member; `None` accepts the directory's single
/// top-level `*.so`. The manifest is (re)written as `modukit.toml` and
/// re-parsed through `Manifest::from_toml_str` + `bundle_files::parse`
/// before this function returns, so a manifest the installer would refuse
/// cannot be produced.
///
/// # Errors
///
/// `PackError` - identity (empty / grammar), directory shape (artifact
/// selection), filesystem refusals, or the post-write self-check.
pub fn pack(
    dir: &Path,
    id: &str,
    version: &str,
    artifact: Option<&str>,
) -> Result<PackedBundle, PackError> {
    pack_entry(dir, id, version, PlacementKind::Dl, artifact, None, None)
}

/// Pack a directory in manifest-input mode (adjudication 6-B): read
/// `id`, `version`, `entry.kind`, `entry.artifact` and `entry.runner` from an
/// existing manifest, keep those fields, and re-emit the deterministic
/// manifest (comments are not preserved) with the complete `[[files]]`
/// checklist written to `dir/modukit.toml`.
///
/// # Errors
///
/// `PackError` - manifest read/parse, unsupported kind, missing artifact,
/// filesystem refusals, or the post-write self-check.
pub fn pack_manifest(dir: &Path, manifest_path: &Path) -> Result<PackedBundle, PackError> {
    if !dir.is_dir() {
        return Err(PackError::NotADirectory(dir.display().to_string()));
    }
    let input = std::fs::read_to_string(manifest_path).map_err(|e| io_err(manifest_path, e))?;
    let manifest = Manifest::from_toml_str(&input)
        .map_err(|e| PackError::SelfCheck(format!("input manifest: {e}")))?;
    match manifest.entry.kind {
        PlacementKind::Dl | PlacementKind::Exe => {}
        PlacementKind::Wasm => {
            return Err(PackError::UnsupportedManifest(
                "entry.kind = wasm is not packed by this tool".into(),
            ));
        }
    }
    if manifest.entry.kind == PlacementKind::Exe && manifest.entry.runner.is_none() {
        return Err(PackError::UnsupportedManifest(
            "entry.kind = exe requires a runner path".into(),
        ));
    }
    let runner = manifest.entry.runner.clone();
    pack_entry(
        dir,
        manifest.id.as_str(),
        &manifest.version,
        manifest.entry.kind,
        Some(&manifest.entry.artifact),
        runner.as_deref(),
        Some(&manifest),
    )
}

#[allow(clippy::too_many_arguments)]
fn pack_entry(
    dir: &Path,
    id: &str,
    version: &str,
    kind: PlacementKind,
    artifact: Option<&str>,
    runner: Option<&str>,
    source_manifest: Option<&Manifest>,
) -> Result<PackedBundle, PackError> {
    if !dir.is_dir() {
        return Err(PackError::NotADirectory(dir.display().to_string()));
    }
    if id.is_empty() {
        return Err(PackError::EmptyId);
    }
    if version.trim().is_empty() {
        return Err(PackError::EmptyVersion);
    }
    validate_reverse_dns(id).map_err(|reason| PackError::Grammar {
        value: id.to_string(),
        reason: reason.to_string(),
    })?;

    let members = walk(dir)?;
    let artifact = match artifact {
        Some(name) => {
            bundle_files::validate_rel(name)
                .map_err(|e| PackError::SelfCheck(format!("artifact path: {e}")))?;
            if !members.iter().any(|m| m == name) {
                return Err(PackError::ArtifactNotFound(format!(
                    "{name:?} is not a member of {}",
                    dir.display()
                )));
            }
            name.to_string()
        }
        None => pick_so(dir, &members)?,
    };

    let mut hashed: Vec<(String, String, u64)> = Vec::with_capacity(members.len());
    for rel in &members {
        let path = dir.join(rel);
        let size = std::fs::metadata(&path)
            .map_err(|e| io_err(&path, e))?
            .len();
        let hex = sha256::hash_file_hex(&path).map_err(|e| io_err(&path, e))?;
        hashed.push((rel.clone(), hex, size));
    }
    let text = render(
        id,
        version,
        kind,
        &artifact,
        runner,
        source_manifest,
        &hashed,
    );

    // Self-check BEFORE the write: the parser pair the installer uses must
    // accept this text, and the checklist must cover exactly the walked set.
    self_check(
        &text,
        id,
        version,
        kind,
        &artifact,
        runner,
        source_manifest,
        &hashed,
    )?;

    let manifest_path = dir.join(MANIFEST_NAME);
    std::fs::write(&manifest_path, text.as_bytes()).map_err(|e| io_err(&manifest_path, e))?;

    Ok(PackedBundle {
        manifest_path,
        id: id.to_string(),
        version: version.to_string(),
        artifact,
        members: hashed.len(),
    })
}

/// Re-verify one packed/installed directory against its own checklist (the
/// W5 pre-flight): the manifest's entry artifact must appear in the checklist,
/// then every listed member exists and matches its declared size and sha256.
/// Member completeness (no unlisted stray) is the packer's job at write time;
/// this door proves the artifact is claimed and the bytes match.
///
/// # Errors
///
/// `PackError::SelfCheck` when the manifest does not parse/validate,
/// `PackError::ArtifactNotListed` when the entry artifact has no checklist row,
/// `PackError::Checklist` on a missing or betrayed member.
pub fn verify(dir: &Path) -> Result<usize, PackError> {
    let manifest_path = dir.join(MANIFEST_NAME);
    let text = std::fs::read_to_string(&manifest_path).map_err(|e| io_err(&manifest_path, e))?;
    let manifest =
        Manifest::from_toml_str(&text).map_err(|e| PackError::SelfCheck(e.to_string()))?;
    bundle_files::validate_rel(&manifest.entry.artifact)
        .map_err(|e| PackError::SelfCheck(format!("artifact path: {e}")))?;
    let entries = bundle_files::parse(&text).map_err(|e| PackError::SelfCheck(e.to_string()))?;
    if !entries
        .iter()
        .any(|entry| entry.path == manifest.entry.artifact)
    {
        return Err(PackError::ArtifactNotListed(
            manifest.entry.artifact.clone(),
        ));
    }
    for entry in &entries {
        bundle_files::verify_member(dir, entry).map_err(|e| PackError::Checklist(e.to_string()))?;
    }
    Ok(entries.len())
}

/// Deterministic manifest text: fixed top-level order, `[[files]]` sorted by
/// path (the walk already sorts), newline-separated, nothing ambient.
fn quote_list(values: &[String]) -> String {
    let items: Vec<String> = values.iter().map(|value| quote(value)).collect();
    format!("[{}]", items.join(", "))
}

fn render(
    id: &str,
    version: &str,
    kind: PlacementKind,
    artifact: &str,
    runner: Option<&str>,
    source: Option<&Manifest>,
    members: &[(String, String, u64)],
) -> String {
    let mut text = String::new();
    text.push_str(&format!("id = {}\n", quote(id)));
    text.push_str(&format!("version = {}\n", quote(version)));
    if let Some(source) = source {
        if source.team != "default" {
            text.push_str(&format!("team = {}\n", quote(&source.team)));
        }
        if source.start_level != 0 {
            text.push_str(&format!("start_level = {}\n", source.start_level));
        }
        if !source.config_live.is_empty() {
            text.push_str(&format!(
                "config_live = {}\n",
                quote_list(&source.config_live)
            ));
        }
        if let Some(export) = &source.export {
            text.push_str(&format!("export = {}\n", quote_list(export)));
        }
        if let Some(import) = &source.import {
            text.push_str(&format!("import = {}\n", quote_list(import)));
        }
    }
    text.push_str(&format!("\n[entry]\nkind = \"{}\"\n", kind.as_str()));
    text.push_str(&format!("artifact = {}\n", quote(artifact)));
    if let Some(runner) = runner {
        text.push_str(&format!("runner = {}\n", quote(runner)));
    }
    if let Some(source) = source {
        if !source.config_defaults.is_empty() {
            text.push_str("\n[config]\n");
            for (key, value) in &source.config_defaults {
                text.push_str(&format!("{} = {}\n", quote(key), quote(value)));
            }
        }
        for req in &source.requires {
            text.push_str(&format!(
                "\n[[requires]]\nservice = {}\n",
                quote(req.service.as_str())
            ));
            if req.required {
                text.push_str("required = true\n");
            }
            match req.policy {
                crate::manifest::DepPolicy::Wait => {}
                crate::manifest::DepPolicy::FailFast => text.push_str("policy = \"failfast\"\n"),
            }
            if let Some(on_down) = &req.on_down {
                let word = match on_down {
                    crate::manifest::OnDown::RestartSelf => "restart-self",
                    crate::manifest::OnDown::Block => "block",
                    crate::manifest::OnDown::FailSelf => "fail-self",
                };
                text.push_str(&format!("on_down = \"{word}\"\n"));
            }
            if let Some(version) = &req.version {
                text.push_str(&format!("version = {}\n", quote(&version.to_string())));
            }
        }
        for prov in &source.provides {
            text.push_str(&format!(
                "\n[[provides]]\nservice = {}\n",
                quote(prov.service.as_str())
            ));
            if prov.ranking != 0 {
                text.push_str(&format!("ranking = {}\n", prov.ranking));
            }
            if prov.parallel_ok {
                text.push_str("parallel_ok = true\n");
            }
        }
    }
    for (path, sha, size) in members {
        text.push_str(&format!(
            "\n[[files]]\npath = {}\nsha256 = \"{sha}\"\nsize = {size}\n",
            quote(path)
        ));
    }
    text
}

/// The installer-shaped self-check: `Manifest::from_toml_str` plus the
/// checklist parser, then set equality between the checklist and the walk.
#[allow(clippy::too_many_arguments)]
fn self_check(
    text: &str,
    id: &str,
    version: &str,
    kind: PlacementKind,
    artifact: &str,
    runner: Option<&str>,
    source: Option<&Manifest>,
    members: &[(String, String, u64)],
) -> Result<(), PackError> {
    let manifest =
        Manifest::from_toml_str(text).map_err(|e| PackError::SelfCheck(e.to_string()))?;
    if manifest.id.as_str() != id
        || manifest.version != version
        || manifest.entry.kind != kind
        || manifest.entry.artifact != artifact
        || manifest.entry.runner.as_deref() != runner
    {
        return Err(PackError::SelfCheck(
            "parsed identity does not equal the request".into(),
        ));
    }
    if let Some(source) = source
        && (manifest.config_live != source.config_live
            || manifest.config_defaults != source.config_defaults
            || manifest.export != source.export
            || manifest.import != source.import
            || manifest.requires.len() != source.requires.len()
            || manifest.provides.len() != source.provides.len())
    {
        return Err(PackError::SelfCheck(
            "parsed manifest fields do not equal the manifest input".into(),
        ));
    }
    let listed = bundle_files::parse(text).map_err(|e| PackError::SelfCheck(e.to_string()))?;
    let listed: BTreeSet<&str> = listed.iter().map(|e| e.path.as_str()).collect();
    let walked: BTreeSet<&str> = members.iter().map(|(p, _, _)| p.as_str()).collect();
    if listed != walked {
        return Err(PackError::SelfCheck(
            "the checklist does not cover exactly the walked members".into(),
        ));
    }
    Ok(())
}

/// Every regular file under `dir` as a `/`-separated relative path, sorted;
/// the root `modukit.toml` is skipped (trust root, not a member).
fn walk(dir: &Path) -> Result<Vec<String>, PackError> {
    let mut out = Vec::new();
    walk_into(dir, "", &mut out)?;
    out.sort();
    Ok(out)
}

fn walk_into(root: &Path, prefix: &str, out: &mut Vec<String>) -> Result<(), PackError> {
    let here = if prefix.is_empty() {
        root.to_path_buf()
    } else {
        root.join(prefix)
    };
    let entries = std::fs::read_dir(&here).map_err(|e| io_err(&here, e))?;
    for entry in entries {
        let entry = entry.map_err(|e| io_err(&here, e))?;
        let name = entry.file_name().into_string().map_err(|raw| {
            PackError::NonUtf8Path(
                format!("{prefix}/{raw:?}")
                    .trim_start_matches('/')
                    .to_string(),
            )
        })?;
        let rel = if prefix.is_empty() {
            name.clone()
        } else {
            format!("{prefix}/{name}")
        };
        let path = entry.path();
        let meta = std::fs::metadata(&path).map_err(|e| io_err(&path, e))?;
        if meta.is_dir() {
            walk_into(root, &rel, out)?;
        } else if meta.is_file() {
            if prefix.is_empty() && name == MANIFEST_NAME {
                continue; // never its own member
            }
            bundle_files::validate_rel(&rel).map_err(|e| PackError::SelfCheck(e.to_string()))?;
            out.push(rel);
        }
    }
    Ok(())
}

/// The single top-level `*.so` (the auto artifact rule).
fn pick_so(dir: &Path, members: &[String]) -> Result<String, PackError> {
    let candidates: Vec<&String> = members
        .iter()
        .filter(|m| !m.contains('/') && m.ends_with(".so"))
        .collect();
    match candidates.as_slice() {
        [one] => Ok((*one).clone()),
        [] => Err(PackError::ArtifactNotFound(dir.display().to_string())),
        many => Err(PackError::ArtifactAmbiguous(
            many.iter().map(|m| (*m).clone()).collect(),
        )),
    }
}

/// TOML basic-string quoting for the two value shapes a manifest carries
/// (paths and identity strings); control chars cannot reach here (paths are
/// validated to `/`-separated members, identity is grammar-checked).
fn quote(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            _ => out.push(ch),
        }
    }
    out.push('"');
    out
}

fn io_err(path: &Path, reason: impl fmt::Display) -> PackError {
    PackError::Io {
        path: path.display().to_string(),
        reason: reason.to_string(),
    }
}
