//! Wave-2 JS volume M1: the generated bridge + facade pins (D102 R3-A gates
//! 1-2 + 4). Both faces are emitted by `emit_embed_js_bridge` /
//! `emit_embed_js_facade` at the `--js_out` door (beside `--py_out`, per
//! golden.rs:34-37 the `generate()` fdset corpus is NOT the seam) and
//! byte-pinned here - the py_emitter.rs pattern, never in golden.rs's list.

// D104 T2.4: test-scaffolding file; the clippy.toml allow-*-in-tests valve
// exempts #[test] fn bodies only, not plain helper fns in a tests/ target
// (clippy 0.1.99), so the exemption lands here. Production stays denied.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use modukit_codegen::{emit_embed_js_bridge, emit_embed_js_facade};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("crate lives under <repo>/crates/")
        .to_path_buf()
}

fn embed_header() -> String {
    let root = repo_root();
    std::fs::read_to_string(root.join("contracts/modukit_embed.h"))
        .expect("checked-in embed header")
}

fn golden(name: &str) -> String {
    let path = repo_root()
        .join("crates/modukit-codegen/testdata/golden")
        .join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "golden {} missing (pixi run regen-golden): {e}",
            path.display()
        )
    })
}

/// The independent full verb list: every header line starting `int32_t
/// modukit_` (both rungs), re-derived here so the pin does not trust the code
/// it pins.
fn all_verbs(header: &str) -> Vec<String> {
    header
        .lines()
        .filter_map(|l| l.strip_prefix("int32_t modukit_"))
        .map(|l| "modukit_".to_string() + l.split('(').next().expect("verb name before ("))
        .collect()
}

/// The rung-0 subset (the 18 non-sup verbs), kept as an independent assertion
/// alongside the full-set pin: the exe rung must never drop or leak the rung-0
/// set even after the M2 widening.
fn rung0_verbs(header: &str) -> Vec<String> {
    all_verbs(header)
        .into_iter()
        .filter(|n| !n.starts_with("modukit_sup_"))
        .collect()
}

#[test]
fn bridge_face_matches_golden() {
    let produced = emit_embed_js_bridge(&embed_header()).expect("js bridge emits");
    assert_eq!(
        produced,
        golden("modukit_embed_bridge.rs"),
        "js bridge golden drifted (rerun `pixi run regen-golden` and review the diff)"
    );
}

#[test]
fn facade_face_matches_golden() {
    let produced = emit_embed_js_facade(&embed_header()).expect("js facade emits");
    assert_eq!(
        produced,
        golden("modukit_embed.js"),
        "js facade golden drifted (rerun `pixi run regen-golden` and review the diff)"
    );
}

#[test]
fn emitter_is_deterministic() {
    // Same input, same bytes, twice: no timestamps, no order-dependent output.
    let header = embed_header();
    for emit in 0..2 {
        let first = emit_embed_js_bridge(&header).expect("bridge emit");
        let second = emit_embed_js_bridge(&header).expect("bridge emit");
        assert_eq!(
            first, second,
            "bridge emission is not deterministic (run {emit})"
        );
        let f1 = emit_embed_js_facade(&header).expect("facade emit");
        let f2 = emit_embed_js_facade(&header).expect("facade emit");
        assert_eq!(f1, f2, "facade emission is not deterministic (run {emit})");
    }
}

#[test]
fn emitted_bridge_forwarders_equal_all_26_verbs() {
    let header = embed_header();
    let all = all_verbs(&header);
    assert_eq!(
        all.len(),
        26,
        "verb count moved (26 after S1/D115 tail-adds)"
    );
    let sup = all.iter().filter(|n| n.starts_with("modukit_sup_")).count();
    assert_eq!(sup, 8, "sup verb count moved (8 at M2)");
    let rung0 = rung0_verbs(&header);
    assert_eq!(
        rung0.len(),
        18,
        "rung-0 verb count moved (18 after S1 find_services + D115 event_fd)"
    );
    let produced = emit_embed_js_bridge(&header).unwrap();
    // Set-equality over the js_name exports: all 26 verbs (both rungs) have
    // exactly one forwarder and the bridge exports no other modukit_* name.
    let want: BTreeSet<String> = all.iter().cloned().collect();
    let mut got = BTreeSet::new();
    for line in produced.lines() {
        if let Some(rest) = line.trim().strip_prefix("#[napi(js_name = \"")
            && let Some(name) = rest.split('"').next()
        {
            got.insert(name.to_string());
        }
    }
    assert_eq!(
        got, want,
        "bridge forwarder names must equal the full 26-verb set (both rungs)"
    );
    // The rung-0 subset pin (the M1 assertion, kept): every one of the 18
    // non-sup verbs is present among the 26 forwarders.
    for v in &rung0 {
        assert!(got.contains(v), "bridge lost the rung-0 verb {v}");
    }
    // The banner names the generator (D63: generated face, never hand-written).
    assert!(
        produced.contains("Generated by modukit-codegen") && produced.contains("DO NOT EDIT"),
        "bridge banner must state generated-by + do-not-edit"
    );
    // The C door is the only cross-language exit: no modukit-core dependency
    // may appear in the bridge source (it dlopens the .so instead).
    assert!(
        !produced.contains("modukit_core::") && !produced.contains("use modukit_core"),
        "bridge must not reference modukit-core as a Rust dependency (C door only)"
    );
}

#[test]
fn facade_functions_equal_bridge_forwarders() {
    let header = embed_header();
    let bridge = emit_embed_js_bridge(&header).unwrap();
    let facade = emit_embed_js_facade(&header).unwrap();
    let mut bridge_names = BTreeSet::new();
    for line in bridge.lines() {
        if let Some(rest) = line.trim().strip_prefix("#[napi(js_name = \"")
            && let Some(name) = rest.split('"').next()
            && name.starts_with("modukit_")
        {
            bridge_names.insert(name.to_string());
        }
    }
    let mut facade_names = BTreeSet::new();
    for line in facade.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("exports.")
            && let Some((name, tail)) = rest.split_once(" = addon.")
            && tail.trim_end_matches(';') == name
            && name.starts_with("modukit_")
        {
            facade_names.insert(name.to_string());
        }
    }
    assert_eq!(
        facade_names, bridge_names,
        "facade re-exports must be 1:1 with the bridge forwarders"
    );
    assert_eq!(
        facade_names.len(),
        26,
        "facade verb count moved (26 after S1/D115 tail-adds)"
    );
}

#[test]
fn sup_entries_carry_header_citations() {
    // The M2 exe rung must be present on BOTH faces, each doc-comment citing
    // the header line its first declaration sits on (D102 §3 M2: signatures
    // from the header's :308-358 declarations). Derive the lines independently
    // of the emitter here, so a citation drift goes red.
    let header = embed_header();
    let bridge = emit_embed_js_bridge(&header).unwrap();
    let facade = emit_embed_js_facade(&header).unwrap();
    let lines: Vec<&str> = header.lines().collect();
    for verb in [
        "modukit_sup_install",
        "modukit_sup_stop",
        "modukit_sup_state",
        "modukit_sup_step",
        "modukit_sup_dial",
        "modukit_sup_restart",
        "modukit_sup_uninstall",
        "modukit_sup_service_call",
    ] {
        let pat = format!("int32_t {verb}(");
        let line = lines
            .iter()
            .position(|l| l.trim_start().starts_with(&pat))
            .map(|n| n + 1)
            .unwrap_or_else(|| panic!("sup verb {verb} missing from the header"));
        assert!(
            facade.contains(&format!(
                "modukit_embed.h:{line} */\nexports.{verb} = addon.{verb};"
            )),
            "facade lacks the header-cited {verb} export (embed.h:{line})"
        );
        assert!(
            bridge.contains(&format!(
                "forwarder for `{verb}` (contracts/modukit_embed.h:{line})"
            )),
            "bridge lacks the header-cited {verb} forwarder (embed.h:{line})"
        );
        assert!(
            bridge.contains(&format!("#[napi(js_name = \"{verb}\")]")),
            "bridge lacks the {verb} napi export"
        );
    }
}

#[test]
fn enum_mirrors_carry_header_values() {
    // Every `typedef enum modukit_*` block mirrors value-for-value on BOTH
    // faces; the count is pinned at five (the python volume's fact base).
    let header = embed_header();
    let bridge = emit_embed_js_bridge(&header).unwrap();
    let facade = emit_embed_js_facade(&header).unwrap();
    let mut enums: Vec<(String, Vec<(String, i64)>)> = Vec::new();
    let mut current: Option<(String, Vec<(String, i64)>)> = None;
    for line in header.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("typedef enum ")
            && let Some(tag) = rest.strip_suffix(" {")
            && tag.starts_with("modukit_")
        {
            current = Some((tag.to_string(), Vec::new()));
            continue;
        }
        if t.starts_with('}') {
            if let Some(e) = current.take() {
                enums.push(e);
            }
            continue;
        }
        if let Some((_, values)) = current.as_mut()
            && let Some(eq) = t.find("= ")
        {
            let (name, tail) = t.split_at(eq);
            let name = name.trim();
            if name.starts_with("MODUKIT_") {
                let digits: String = tail[2..]
                    .chars()
                    .take_while(|c| c.is_ascii_digit() || *c == '-')
                    .collect();
                if let Ok(n) = digits.parse::<i64>() {
                    values.push((name.to_string(), n));
                }
            }
        }
    }
    assert_eq!(enums.len(), 5, "embed header enum count moved (five at M1)");
    for (tag, values) in &enums {
        for (name, number) in values {
            assert!(
                bridge.contains(&format!("pub const {name}: i32 = {number};")),
                "bridge lost the {tag} value {name} = {number}"
            );
            let short = name.strip_prefix("MODUKIT_").unwrap_or(name);
            assert!(
                facade.contains(&format!("  {short}: {number},")),
                "facade lost the {tag} value {short} = {number}"
            );
        }
    }
    // The sixth mirror: the ABI define, value parsed from the header.
    let abi = header
        .lines()
        .find_map(|l| {
            l.trim()
                .strip_prefix("#define MODUKIT_EMBED_ABI_VERSION")
                .map(|v| {
                    v.trim()
                        .chars()
                        .take_while(|c| c.is_ascii_digit())
                        .collect::<String>()
                })
        })
        .expect("ABI define present");
    assert!(
        bridge.contains(&format!(
            "pub const MODUKIT_EMBED_ABI_VERSION: i32 = {abi};"
        )) && facade.contains(&format!("exports.MODUKIT_EMBED_ABI_VERSION = {abi};")),
        "the ABI-version mirror must equal the header define ({abi})"
    );
}

#[test]
fn emitted_facade_parses_under_node() {
    // Smoke (emitted_python_compiles pattern): the facade must parse under
    // the local node; skips cleanly when node is absent.
    let produced = emit_embed_js_facade(&embed_header()).unwrap();
    let out_dir =
        std::env::temp_dir().join(format!("modukit-codegen-js-smoke-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out_dir);
    std::fs::create_dir_all(&out_dir).unwrap();
    let face = out_dir.join("modukit_embed.js");
    std::fs::write(&face, &produced).unwrap();
    let status = std::process::Command::new("node")
        .args(["--check"])
        .arg(&face)
        // Host shells may inject a language-server preload through NODE_OPTIONS;
        // the emitted facade must parse with a clean node runtime.
        .env_remove("NODE_OPTIONS")
        .status();
    match status {
        Ok(status) => {
            assert!(status.success(), "emitted js facade failed node --check");
            let _ = std::fs::remove_dir_all(&out_dir);
        }
        Err(_) => {
            eprintln!("SKIP: node not on PATH; node --check smoke not run");
            let _ = std::fs::remove_dir_all(&out_dir);
        }
    }
}
