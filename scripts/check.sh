#!/usr/bin/env bash
# D50 local check gate: fast legs + nineteen demo legs (newest leg nineteen:
# demo-two-bundle, WP6 composition; leg eighteen = demo-wrap-py, WP6 Slice B;
# leg seventeen = demo-wrap-c, WP6 Slice A; leg sixteen = demo-cli, WP4)
# + ctest per-name census +
# lane-table + wire-parity + loud cargo-deny + commit-shape + doc-liveness (D104/D106 named);
# each leg skips cleanly when its target is absent. CI at the revival trigger runs
# THIS SAME script - zero drift between local and CI.
set -uo pipefail
cd "$(dirname "$0")/.."
status=0
# skip census (repo-audit 2C P1, MediaServo lesson 2026-11-23): a SKIP must stay
# visible and countable, never silently green; the tail line reports the split.
ok_n=0; skip_n=0; fail_n=0
note() {
  printf '%s\n' "$*"
  case "$1" in
    ok*)   ok_n=$((ok_n + 1)) ;;
    skip*) skip_n=$((skip_n + 1)) ;;
    FAIL*) fail_n=$((fail_n + 1)) ;;
  esac
}

# --list: the single source for CONSTRAINTS.md (one leg per line). Keep this list
# in step with the legs below; the constraints gate compares counts only.
if [ "${1:-}" = "--list" ]; then
  cat <<'EOF'
lock-freshness
fmt
clippy
unsafe-safety
test
msrv
gate-i18n
gate-i18n-selftest
selftests
skill-lint
abs-paths
book-check
book-toc
regen-fdset
demo-stage1
demo-stage2
demo-stage4-m1
demo-stage4-m2
demo-stage5-n2
demo-rs-examples
demo-wave2-reader
demo-wave2-clock
demo-wave2-py
demo-wave2-py-sup
demo-wave2-js
demo-wave2-js-sup
demo-wave2-bundle-py
demo-wave2-bundle-js
demo-wave2-config
demo-cli
demo-script-lifecycle
demo-install-root
demo-rs-scaffold
demo-external-hosts
demo-wrap-c
demo-wrap-cpp
demo-wrap-js
demo-wrap-py
demo-two-bundle
demo-ops-status
demo-ops-graph
demo-host-deploy
demo-ops-header
demo-ops-record
demo-ops-replay
demo-ops-logs-config
demo-ops-bridge
demo-composed
cargo-deny
credential-filenames
leaks
ctest-stage4
cmake-smoke
embed-parity
gate-abi
abi-v4-door
capability-ledger
gate-agents
gate-rules
spec-trace
commit-shape
gate-docs
feature-gallery
tutorial-citations
api-reference
check-promises
numbering
doc-recon
doc-facts
ruling-evidence
entry
license
agent-lint
check-quotas
status-size
memory-index
scripts-lint
rules-lint
generated-tracked
check-manifest
provenance
lane-table
wire-parity
gate-mcp
EOF
  exit 0
fi

# Toolchain routing per D65: when pixi.toml exists the cargo legs run in the pixi
# build env (pixi is the single toolchain since B4).
HAS_WS=0
CARGO=(cargo)
if [ -d crates ]; then
  HAS_WS=1
  if [ -f pixi.toml ]; then
    export PATH="$HOME/.pixi/bin:$PATH"
    command -v pixi >/dev/null 2>&1 && CARGO=(pixi run cargo)
  fi
fi

# 1. cargo fmt --check, gated on lock freshness (repo-audit 2C P1, dora lesson
#    2026-11-23): a stale Cargo.lock must redden before any build silently
#    re-resolves; metadata --locked is local-only and costs ~0.2s.
if [ "$HAS_WS" -eq 1 ]; then
  "${CARGO[@]}" metadata --format-version 1 --locked > /dev/null 2>&1 || {
    note "FAIL lock-freshness (Cargo.lock out of sync with Cargo.toml; regenerate and commit both)"
    status=1
  }
  "${CARGO[@]}" fmt --all --check || { note "FAIL fmt"; status=1; }
else note "skip fmt (no crates/ workspace)"; fi

# 2. clippy -D warnings
if [ "$HAS_WS" -eq 1 ]; then
  "${CARGO[@]}" clippy --workspace -- -D warnings || { note "FAIL clippy"; status=1; }
else note "skip clippy (no crates/ workspace)"; fi

# 2b. H11 unsafe SAFETY gate: every production unsafe block must carry an
# adjacent `// SAFETY:` rationale (test code is exempt by rule via allow).
if [ "$HAS_WS" -eq 1 ]; then
  "${CARGO[@]}" clippy --workspace --all-targets -- -D clippy::undocumented_unsafe_blocks ||
    { note "FAIL unsafe-safety"; status=1; }
else note "skip unsafe-safety (no crates/ workspace)"; fi

# 3. cargo test
if [ "$HAS_WS" -eq 1 ]; then
  "${CARGO[@]}" test --workspace || { note "FAIL test"; status=1; }
else note "skip test (no crates/ workspace)"; fi

# 4. MSRV (B4): Cargo.toml rust-version == pixi msrv pin; cargo check in 1.88.
if [ -f scripts/check-msrv.sh ]; then
  bash scripts/check-msrv.sh || { note "FAIL msrv"; status=1; }
else note "skip msrv (no script)"; fi

# 5. artifact-language gate (C1: tracked + untracked, whitelist in the script)
if [ -f scripts/gate-i18n.sh ]; then
  # D111 one-word guard ARMED here (bundle-unification plan S5): the gate
  # refuses any retired-word hit outside the recorded allowlist. Scoped here
  # call site on purpose - the self-test leg below runs unarmed so its
  # scratch plant cannot be masked by a vocabulary refusal.
  MODUKIT_VOCAB_ENFORCED=1 bash scripts/gate-i18n.sh ||
    { note "FAIL gate-i18n"; status=1; }
else note "skip gate-i18n (no script)"; fi

# 5c. gate-i18n self-test leg (adjudication #35 / backlog P6): the first
#     checker self-test wired INTO the gate (MediaServo donor practice) - the
#     planted-unmarked-CJK red replays on every run, not once at landing.
#     Scratch root via MODUKIT_GATE_INPUT_DIR; repo files never touched.
if [ -f scripts/gate-i18n.sh ]; then
  bash scripts/gate-i18n.sh --self-test || { note "FAIL gate-i18n-selftest"; status=1; }
else note "skip gate-i18n-selftest (no script)"; fi

# 5d. selftests runner (hearing #41 / backlog P15; plan B1): replays every
#     in-family --self-test in one leg - planted reds stay observed per run.
if [ -f scripts/run-selftests.sh ]; then
  bash scripts/run-selftests.sh || { note "FAIL selftests"; status=1; }
else note "skip selftests (no runner)"; fi

# 5e. absolute-home-path hygiene (hearing #40 / backlog P14; plan B4): no
#     absolute HOME literals in scripts/ or .agents/ (win-64 promise,
#     PIT-34 kin); memorys skipped, gate itself allowlisted.
if command -v python3 >/dev/null 2>&1 && [ -f scripts/check-no-abs-paths.py ]; then
  python3 scripts/check-no-abs-paths.py || { note "FAIL abs-paths"; status=1; }
else note "skip abs-paths (no script)"; fi

# 5. skill-tree lint
if command -v python3 >/dev/null 2>&1 && [ -f scripts/agents/skill-lint.py ]; then
  python3 scripts/agents/skill-lint.py || { note "FAIL skill-lint"; status=1; }
else note "skip skill-lint (python3 or script absent)"; fi

# 5b. built-book check (repo-audit HIGH 2026-11-04: the pixi task existed but no
#     gate called it; skip-when-unbuilt keeps the leg loud, never silent)
if command -v python3 >/dev/null 2>&1 && [ -f scripts/book-check.py ] && [ -d build/book ]; then
  python3 scripts/book-check.py || { note "FAIL book-check"; status=1; }
else note "skip book-check (script or build/book absent)"; fi
if [ -f scripts/check-book-toc.py ]; then
  if python3 scripts/check-book-toc.py > /dev/null 2>&1; then note "ok book-toc"; else note "FAIL book-toc"; status=1; fi
else note "skip book-toc (no script)"; fi

# 6. contract ledger regen-diff (D12, modules/04 §2): re-run protoc over
#    contracts/*.proto and require every checked-in .fdset to match byte for
#    byte - empty diff or red. Skip-when-absent means "no ledger in this
#    repo"; a ledger with an unresolvable protoc is a FAIL, not a silent
#    skip (an unfalsifiable gate is decoration per C0).
if [ -d contracts ] && [ -f scripts/regen-fdset.sh ]; then
  fd_tmp=$(mktemp -d)
  if bash scripts/regen-fdset.sh "$fd_tmp" >/dev/null 2>&1; then
    drift=0
    for fresh in "$fd_tmp"/*.proto.fdset; do
      base=$(basename "$fresh")
      cmp -s "$fresh" "contracts/$base" || { note "FAIL regen-diff ($base drifted or is missing from contracts/)"; drift=1; }
    done
    for checked in contracts/*.proto.fdset; do
      base=$(basename "$checked")
      [ -f "$fd_tmp/$base" ] || { note "FAIL regen-diff ($base checked in but no contracts proto regenerates it)"; drift=1; }
    done
    if [ "$drift" -eq 0 ]; then
      note "ok regen-diff ($(ls "$fd_tmp"/*.proto.fdset | wc -l) fdsets match protoc)"
    else
      status=1
    fi
  else
    note "FAIL regen-diff (protoc unresolvable: no pinned-env pixi, no system protoc)"; status=1
  fi
  rm -rf "$fd_tmp"
else note "skip regen-diff (no contracts/ ledger or regen script)"; fi

# leg: demo gates (D85-drift lesson 2026-10-18 - the drift hid for two
# days because demos were not in any gate). Skip-when-absent per D50;
# each demo is a PASS-line gate with its own falsifiability probe.
if [ -f scripts/demo-stage1.sh ]; then
  if bash scripts/demo-stage1.sh 2>/dev/null | grep -q "demo-stage1: PASS"; then note "ok demo-stage1"; else note "FAIL demo-stage1 (gate did not print PASS)"; status=1; fi
else note "skip demo-stage1 (no script)"; fi
if [ -f scripts/demo-stage2.sh ]; then
  if bash scripts/demo-stage2.sh 2>/dev/null | grep -q "demo-stage2: PASS"; then note "ok demo-stage2"; else note "FAIL demo-stage2 (gate did not print PASS)"; status=1; fi
else note "skip demo-stage2 (no script)"; fi
# Stage-4 M1 embed demo leg: SKIP (cpp band auto-skipped) counts as green
# like the D50 skip-when-absent legs; RED (build/sabotage) fails the gate.
if [ -f scripts/demo-stage4-m1.sh ]; then
  s4=$(bash scripts/demo-stage4-m1.sh 2>/dev/null)
  if echo "$s4" | grep -q "demo-stage4-m1: PASS"; then note "ok demo-stage4-m1";
  elif echo "$s4" | grep -q "demo-stage4-m1: SKIP"; then note "skip demo-stage4-m1 (cpp band auto-skipped)";
  else note "FAIL demo-stage4-m1 (gate did not print PASS)"; status=1; fi
else note "skip demo-stage4-m1 (no script)"; fi
if [ -f scripts/demo-stage4-m2.sh ]; then
  s4b=$(bash scripts/demo-stage4-m2.sh 2>/dev/null)
  if echo "$s4b" | grep -q "demo-stage4-m2: PASS"; then note "ok demo-stage4-m2";
  elif echo "$s4b" | grep -q "demo-stage4-m2: SKIP"; then note "skip demo-stage4-m2 (cpp band auto-skipped)";
  else note "FAIL demo-stage4-m2 (gate did not print PASS)"; status=1; fi
else note "skip demo-stage4-m2 (no script)"; fi
# Stage-5 N2 cross-wall demo leg (D96 ruling 6): same PASS/SKIP grammar as
# the stage4 legs - SKIP (no build toolchain at all) is green, RED fails.
if [ -f scripts/demo-rs-examples.sh ]; then
  if bash scripts/demo-rs-examples.sh 2>/dev/null | grep -q "demo-rs-examples: PASS"; then note "ok demo-rs-examples"; else note "FAIL demo-rs-examples (gate did not print PASS)"; status=1; fi
else note "skip demo-rs-examples (no script)"; fi
if [ -f scripts/demo-stage5-n2.sh ]; then
  s5=$(bash scripts/demo-stage5-n2.sh 2>/dev/null)
  if echo "$s5" | grep -q "demo-stage5-n2: PASS"; then note "ok demo-stage5-n2";
  elif echo "$s5" | grep -q "demo-stage5-n2: SKIP"; then note "skip demo-stage5-n2 (no build toolchain)";
  else note "FAIL demo-stage5-n2 (gate did not print PASS)"; status=1; fi
else note "skip demo-stage5-n2 (no script)"; fi
# Wave-2 reader leg (closes the D97 re-review trigger): same PASS/SKIP grammar
# as the other demo legs - SKIP (no build toolchain) is green, RED fails.
if [ -f scripts/demo-wave2-reader.sh ]; then
  w2=$(bash scripts/demo-wave2-reader.sh 2>/dev/null)
  if echo "$w2" | grep -q "demo-wave2-reader: PASS"; then note "ok demo-wave2-reader";
  elif echo "$w2" | grep -q "demo-wave2-reader: SKIP"; then note "skip demo-wave2-reader (no build toolchain)";
  else note "FAIL demo-wave2-reader (gate did not print PASS)"; status=1; fi
else note "skip demo-wave2-reader (no script)"; fi
# Wave-2 clock-crossing leg (T2, D99 R5-A): same PASS/SKIP grammar as the
# other six demo legs - SKIP (no build toolchain) is green, RED fails.
if [ -f scripts/demo-wave2-clock.sh ]; then
  w2c=$(bash scripts/demo-wave2-clock.sh 2>/dev/null)
  if echo "$w2c" | grep -q "demo-wave2-clock: PASS"; then note "ok demo-wave2-clock";
  elif echo "$w2c" | grep -q "demo-wave2-clock: SKIP"; then note "skip demo-wave2-clock (no build toolchain)";
  else note "FAIL demo-wave2-clock (gate did not print PASS)"; status=1; fi
else note "skip demo-wave2-clock (no script)"; fi
# Wave-2 python embed leg (D100 M1, the eighth demo leg): same PASS/SKIP
# grammar as the other seven demo legs - SKIP (no python3 / toolchain /
# pinned protoc / cpp fixture band) is green, RED fails.
if [ -f scripts/demo-wave2-py.sh ]; then
  w2p=$(bash scripts/demo-wave2-py.sh 2>/dev/null)
  if echo "$w2p" | grep -q "demo-wave2-py: PASS" && echo "$w2p" | grep -q "^RUNNER: "; then note "ok demo-wave2-py";
  elif echo "$w2p" | grep -q "demo-wave2-py: PASS"; then note "FAIL demo-wave2-py (PASS without RUNNER line - T3.1 runner census)"; status=1;
  elif echo "$w2p" | grep -q "demo-wave2-py: SKIP"; then note "skip demo-wave2-py (no python3/toolchain/fixture)";
  else note "FAIL demo-wave2-py (gate did not print PASS)"; status=1; fi
else note "skip demo-wave2-py (no script)"; fi
# Wave-2 python sup-rung leg (D100 M2, the ninth demo leg): same PASS/SKIP
# grammar as the other eight demo legs - SKIP (no python3 / toolchain /
# pinned protoc / cpp fixture band) is green, RED fails.
if [ -f scripts/demo-wave2-py-sup.sh ]; then
  w2ps=$(bash scripts/demo-wave2-py-sup.sh 2>/dev/null)
  if echo "$w2ps" | grep -q "demo-wave2-py-sup: PASS" && echo "$w2ps" | grep -q "^RUNNER: "; then note "ok demo-wave2-py-sup";
  elif echo "$w2ps" | grep -q "demo-wave2-py-sup: PASS"; then note "FAIL demo-wave2-py-sup (PASS without RUNNER line - T3.1 runner census)"; status=1;
  elif echo "$w2ps" | grep -q "demo-wave2-py-sup: SKIP"; then note "skip demo-wave2-py-sup (no python3/toolchain/fixture)";
  else note "FAIL demo-wave2-py-sup (gate did not print PASS)"; status=1; fi
else note "skip demo-wave2-py-sup (no script)"; fi
# Wave-2 JS embed leg (D102 M1, the tenth demo leg): same PASS/SKIP grammar
# as the other nine demo legs - SKIP (no node / toolchain / pinned protoc /
# cpp fixture band) is green, RED fails.
if [ -f scripts/demo-wave2-js.sh ]; then
  w2j=$(bash scripts/demo-wave2-js.sh 2>/dev/null)
  if echo "$w2j" | grep -q "demo-wave2-js: PASS" && echo "$w2j" | grep -q "^RUNNER: "; then note "ok demo-wave2-js";
  elif echo "$w2j" | grep -q "demo-wave2-js: PASS"; then note "FAIL demo-wave2-js (PASS without RUNNER line - T3.1 runner census)"; status=1;
  elif echo "$w2j" | grep -q "demo-wave2-js: SKIP"; then note "skip demo-wave2-js (no node/toolchain/fixture)";
  else note "FAIL demo-wave2-js (gate did not print PASS)"; status=1; fi
else note "skip demo-wave2-js (no script)"; fi
# Wave-2 JS sup-rung leg (D102 M2, the eleventh demo leg): same PASS/SKIP
# grammar as the other ten demo legs - SKIP (no node / toolchain / pinned
# protoc / cpp fixture band) is green, RED fails.
if [ -f scripts/demo-wave2-js-sup.sh ]; then
  w2js=$(bash scripts/demo-wave2-js-sup.sh 2>/dev/null)
  if echo "$w2js" | grep -q "demo-wave2-js-sup: PASS" && echo "$w2js" | grep -q "^RUNNER: "; then note "ok demo-wave2-js-sup";
  elif echo "$w2js" | grep -q "demo-wave2-js-sup: PASS"; then note "FAIL demo-wave2-js-sup (PASS without RUNNER line - T3.1 runner census)"; status=1;
  elif echo "$w2js" | grep -q "demo-wave2-js-sup: SKIP"; then note "skip demo-wave2-js-sup (no node/toolchain/fixture)";
  else note "FAIL demo-wave2-js-sup (gate did not print PASS)"; status=1; fi
else note "skip demo-wave2-js-sup (no script)"; fi
# Wave-2 bundle-door python leg (D106 batch 2, the twelfth demo leg): the
# hand-written skin walks all 11 wire kinds across the exe wall (conformance
# + lifecycle + FIDELITY + BUS ROUNDTRIP + liar typed error + orphan census,
# sabotage lever DEMO_BUNDLE_PY_SABOTAGE=1). Same PASS/SKIP grammar as the
# other eleven demo legs; the PASS-without-RUNNER FAIL arm below is copied
# from the D104-census template (scripts/check.sh:130-135 pattern - the
# runner-origin line is the census proof, its absence reds the leg).
if [ -f scripts/demo-wave2-bundle-py.sh ]; then
  w2pp=$(bash scripts/demo-wave2-bundle-py.sh 2>/dev/null)
  if echo "$w2pp" | grep -q "demo-wave2-bundle-py: PASS" && echo "$w2pp" | grep -q "^RUNNER: "; then note "ok demo-wave2-bundle-py";
  elif echo "$w2pp" | grep -q "demo-wave2-bundle-py: PASS"; then note "FAIL demo-wave2-bundle-py (PASS without RUNNER line - D104-census)"; status=1;
  elif echo "$w2pp" | grep -q "demo-wave2-bundle-py: SKIP"; then note "skip demo-wave2-bundle-py (no python3/toolchain/fixture)";
  else note "FAIL demo-wave2-bundle-py (gate did not print PASS)"; status=1; fi
else note "skip demo-wave2-bundle-py (no script)"; fi

# Wave-2 bundle-door node leg (D106 batch 3, the thirteenth demo leg): the
# hand-written ESM skin walks all 11 wire kinds across the exe wall (same
# conformance + lifecycle + FIDELITY + BUS ROUNDTRIP + liar + census grammar
# as leg twelve, sabotage lever DEMO_BUNDLE_JS_SABOTAGE=1). PASS-without-RUNNER
# arm copied from the D104-census template, like its python twin above.
if [ -f scripts/demo-wave2-bundle-js.sh ]; then
  w2pj=$(bash scripts/demo-wave2-bundle-js.sh 2>/dev/null)
  if echo "$w2pj" | grep -q "demo-wave2-bundle-js: PASS" && echo "$w2pj" | grep -q "^RUNNER: "; then note "ok demo-wave2-bundle-js";
  elif echo "$w2pj" | grep -q "demo-wave2-bundle-js: PASS"; then note "FAIL demo-wave2-bundle-js (PASS without RUNNER line - D104-census)"; status=1;
  elif echo "$w2pj" | grep -q "demo-wave2-bundle-js: SKIP"; then note "skip demo-wave2-bundle-js (no node/toolchain/fixture)";
  else note "FAIL demo-wave2-bundle-js (gate did not print PASS)"; status=1; fi
else note "skip demo-wave2-bundle-js (no script)"; fi

# Wave-2 config-landing leg (K4/K5, the fourteenth demo leg): the kernel path
# - a real installed bundle's [config] default seeds the store, set_config
# publishes config/<bundle-id> on the kernel bus, the value persists at
# <data>/<bundle-id>/config.toml, and uninstall removes the slot WITH the
# config. Sabotage lever DEMO_CONFIG_SABOTAGE=1 (expect RED). Same PASS/SKIP
# grammar as the other wave-2 legs.
if [ -f scripts/demo-wave2-config.sh ]; then
  w2c=$(bash scripts/demo-wave2-config.sh 2>/dev/null)
  if echo "$w2c" | grep -q "demo-wave2-config: PASS"; then note "ok demo-wave2-config";
  elif echo "$w2c" | grep -q "demo-wave2-config: SKIP"; then note "skip demo-wave2-config (no build toolchain)";
  else note "FAIL demo-wave2-config (gate did not print PASS)"; status=1; fi
else note "skip demo-wave2-config (no script)"; fi
# leg: demo-cli (WP4, adoption-closeout §13.4): scaffold -> build/pack ->
# install -> run for all four bands, doctor + version, and the service-id
# sabotage lever replayed inline. Builds its own package prefix, so it is
# order-independent; auto-SKIP only when an instrument is absent.
if [ -f scripts/demo-cli.sh ]; then
  dcli=$(bash scripts/demo-cli.sh 2>/dev/null)
  if echo "$dcli" | grep -q "demo-cli: PASS"; then note "ok demo-cli";
  elif echo "$dcli" | grep -q "demo-cli: SKIP"; then note "skip demo-cli (instrument absent)";
  else note "FAIL demo-cli (gate did not print PASS)"; status=1; fi
else note "skip demo-cli (no script)"; fi
# leg: demo-script-lifecycle (B3, adoption-last-mile): generated py/js script
# bundles pack via manifest mode, verify, tamper RED, install, boot ACTIVE,
# stage update, uninstall; missing/unlisted artifact typed failures.
if [ -f scripts/demo-script-lifecycle.sh ]; then
  dsl=$(bash scripts/demo-script-lifecycle.sh 2>/dev/null)
  if echo "$dsl" | grep -q "demo-script-lifecycle: PASS"; then note "ok demo-script-lifecycle";
  elif echo "$dsl" | grep -q "demo-script-lifecycle: SKIP"; then note "skip demo-script-lifecycle (instrument absent)";
  else note "FAIL demo-script-lifecycle (gate did not print PASS)"; status=1; fi
else note "skip demo-script-lifecycle (no script)"; fi
# leg: demo-install-root (B4, adoption-last-mile): modukit-host --root
# activation model (active/pending markers, update promotion, rollback and
# corrupt/failed-start refusals, uninstall cleanup).
if [ -f scripts/demo-install-root.sh ]; then
  dir_=$(bash scripts/demo-install-root.sh 2>/dev/null)
  if echo "$dir_" | grep -q "demo-install-root: PASS"; then note "ok demo-install-root";
  elif echo "$dir_" | grep -q "demo-install-root: SKIP"; then note "skip demo-install-root (instrument absent)";
  else note "FAIL demo-install-root (gate did not print PASS)"; status=1; fi
else note "skip demo-install-root (no script)"; fi
# leg: demo-rs-scaffold (B6, adoption-last-mile): `modukit new rs` Rust
# author path + sabotage lever.
if [ -f scripts/demo-rs-scaffold.sh ]; then
  drs=$(bash scripts/demo-rs-scaffold.sh 2>/dev/null)
  if echo "$drs" | grep -q "demo-rs-scaffold: PASS"; then note "ok demo-rs-scaffold";
  elif echo "$drs" | grep -q "demo-rs-scaffold: SKIP"; then note "skip demo-rs-scaffold (instrument absent)";
  else note "FAIL demo-rs-scaffold (gate did not print PASS)"; status=1; fi
else note "skip demo-rs-scaffold (no script)"; fi
# leg: demo-external-hosts (B6): out-of-tree Python/JS hosts on installed prefix.
if [ -f scripts/demo-external-hosts.sh ]; then
  deh=$(bash scripts/demo-external-hosts.sh 2>/dev/null)
  if echo "$deh" | grep -q "demo-external-hosts: PASS"; then note "ok demo-external-hosts";
  elif echo "$deh" | grep -q "demo-external-hosts: SKIP"; then note "skip demo-external-hosts (instrument absent)";
  else note "FAIL demo-external-hosts (gate did not print PASS)"; status=1; fi
else note "skip demo-external-hosts (no script)"; fi
# leg: demo-wrap-c (WP6 Slice A, §14.1): an existing C library (cJSON, MIT,
# pinned) wrapped as a bundle - out-of-tree build, pack, verify, install, and
# the library's real output through service_call; the byte-tamper lever is
# replayed inline. Builds its own package prefix (order-independent).
if [ -f scripts/demo-wrap-c.sh ]; then
  dwc=$(bash scripts/demo-wrap-c.sh 2>/dev/null)
  if echo "$dwc" | grep -q "demo-wrap-c: PASS"; then note "ok demo-wrap-c";
  elif echo "$dwc" | grep -q "demo-wrap-c: SKIP"; then note "skip demo-wrap-c (instrument absent)";
  else note "FAIL demo-wrap-c (gate did not print PASS)"; status=1; fi
else note "skip demo-wrap-c (no script)"; fi
# leg: demo-wrap-cpp (adoption-followups B1): the existing cJSON library
# wrapped behind a C++ adapter bundle and C++ host on the installed prefix.
if [ -f scripts/demo-wrap-cpp.sh ]; then
  dwpp=$(bash scripts/demo-wrap-cpp.sh 2>/dev/null)
  if echo "$dwpp" | grep -q "demo-wrap-cpp: PASS"; then note "ok demo-wrap-cpp";
  elif echo "$dwpp" | grep -q "demo-wrap-cpp: SKIP"; then note "skip demo-wrap-cpp (instrument absent)";
  else note "FAIL demo-wrap-cpp (gate did not print PASS)"; status=1; fi
else note "skip demo-wrap-cpp (no script)"; fi
# leg: demo-wrap-js (adoption-followups B1): a pure-JS module wrapped as a
# script bundle - the embed-sup driver proves the module's real output over
# the wire, and the bogus-runner lever is replayed inline.
if [ -f scripts/demo-wrap-js.sh ]; then
  dwjs=$(bash scripts/demo-wrap-js.sh 2>/dev/null)
  if echo "$dwjs" | grep -q "demo-wrap-js: PASS"; then note "ok demo-wrap-js";
  elif echo "$dwjs" | grep -q "demo-wrap-js: SKIP"; then note "skip demo-wrap-js (instrument absent)";
  else note "FAIL demo-wrap-js (gate did not print PASS)"; status=1; fi
else note "skip demo-wrap-js (no script)"; fi
# leg: demo-wrap-py (WP6 Slice B, §14.2): a pure-stdlib Python module wrapped
# as a script bundle - the embed-sup driver proves the module's real output
# over the wire, and the bogus-runner lever is replayed inline.
if [ -f scripts/demo-wrap-py.sh ]; then
  dwp=$(bash scripts/demo-wrap-py.sh 2>/dev/null)
  if echo "$dwp" | grep -q "demo-wrap-py: PASS"; then note "ok demo-wrap-py";
  elif echo "$dwp" | grep -q "demo-wrap-py: SKIP"; then note "skip demo-wrap-py (instrument absent)";
  else note "FAIL demo-wrap-py (gate did not print PASS)"; status=1; fi
else note "skip demo-wrap-py (no script)"; fi
# leg: demo-two-bundle (WP6 Slice C, §14.3): the Slice A provider + a C
# consumer that requires it - install-consumer-first order proof, the waiting
# refusal, and the provider-omitted lever replayed inline.
if [ -f scripts/demo-two-bundle.sh ]; then
  dtb=$(bash scripts/demo-two-bundle.sh 2>/dev/null)
  if echo "$dtb" | grep -q "demo-two-bundle: PASS"; then note "ok demo-two-bundle";
  elif echo "$dtb" | grep -q "demo-two-bundle: SKIP"; then note "skip demo-two-bundle (instrument absent)";
  else note "FAIL demo-two-bundle (gate did not print PASS)"; status=1; fi
else note "skip demo-two-bundle (no script)"; fi
# leg: demo-ops-status (O1): modukit status against a scaffolded exe bundle.
if [ -f scripts/demo-ops-status.sh ]; then
  dos=$(bash scripts/demo-ops-status.sh 2>/dev/null)
  if echo "$dos" | grep -q "demo-ops-status: PASS"; then note "ok demo-ops-status";
  elif echo "$dos" | grep -q "demo-ops-status: SKIP"; then note "skip demo-ops-status (instrument absent)";
  else note "FAIL demo-ops-status (gate did not print PASS)"; status=1; fi
else note "skip demo-ops-status (no script)"; fi
# leg: demo-ops-graph (O1): declared/observed/diff views over two manifests.
if [ -f scripts/demo-ops-graph.sh ]; then
  dog=$(bash scripts/demo-ops-graph.sh 2>/dev/null)
  if echo "$dog" | grep -q "demo-ops-graph: PASS"; then note "ok demo-ops-graph";
  elif echo "$dog" | grep -q "demo-ops-graph: SKIP"; then note "skip demo-ops-graph (instrument absent)";
  else note "FAIL demo-ops-graph (gate did not print PASS)"; status=1; fi
else note "skip demo-ops-graph (no script)"; fi
# leg: demo-host-deploy (O3): multi-manifest host boot DAG + reverse stop +
# provider-failed parking + --ops over a multi-bundle host.
if [ -f scripts/demo-host-deploy.sh ]; then
  dhd=$(bash scripts/demo-host-deploy.sh 2>/dev/null)
  if echo "$dhd" | grep -q "demo-host-deploy: PASS"; then note "ok demo-host-deploy";
  elif echo "$dhd" | grep -q "demo-host-deploy: SKIP"; then note "skip demo-host-deploy (instrument absent)";
  else note "FAIL demo-host-deploy (gate did not print PASS)"; status=1; fi
else note "skip demo-host-deploy (no script)"; fi
# leg: demo-ops-header (O5a): real host LedgerDump exposes fdset, manifest
# snapshot, host/ABI stamps and clock domain byte-equal/correct.
if [ -f scripts/demo-ops-header.sh ]; then
  doh=$(bash scripts/demo-ops-header.sh 2>/dev/null)
  if echo "$doh" | grep -q "demo-ops-header: PASS"; then note "ok demo-ops-header";
  elif echo "$doh" | grep -q "demo-ops-header: SKIP"; then note "skip demo-ops-header (instrument absent)";
  else note "FAIL demo-ops-header (gate did not print PASS)"; status=1; fi
else note "skip demo-ops-header (no script)"; fi
# leg: demo-ops-record (O5b): real host records an mcap session with the O5a
# header, explicit allowlist (default nothing), delivered bytes, and LOSSY gap
# stats on a separate stream; headless mcap reader verifies it.
if [ -f scripts/demo-ops-record.sh ]; then
  dor=$(bash scripts/demo-ops-record.sh 2>/dev/null)
  if echo "$dor" | grep -q "demo-ops-record: PASS"; then note "ok demo-ops-record";
  elif echo "$dor" | grep -q "demo-ops-record: SKIP"; then note "skip demo-ops-record (instrument absent)";
  else note "FAIL demo-ops-record (gate did not print PASS)"; status=1; fi
else note "skip demo-ops-record (no script)"; fi
# leg: demo-ops-replay (O6): record a step-clock session, replay burst and
# step through the virtual publisher, assert identical envelopes, preserved
# capture_ts, rewritten replay seq and preserved consumer ordering.
if [ -f scripts/demo-ops-replay.sh ]; then
  dorp=$(bash scripts/demo-ops-replay.sh 2>/dev/null)
  if echo "$dorp" | grep -q "demo-ops-replay: PASS"; then note "ok demo-ops-replay";
  elif echo "$dorp" | grep -q "demo-ops-replay: SKIP"; then note "skip demo-ops-replay (instrument absent)";
  else note "FAIL demo-ops-replay (gate did not print PASS)"; status=1; fi
else note "skip demo-ops-replay (no script)"; fi
# leg: demo-ops-logs-config (B5, adoption-last-mile): explicit host log-file
# sink + offline config set/get/list + boot config event + uninstall cleanup.
if [ -f scripts/demo-ops-logs-config.sh ]; then
  dolc=$(bash scripts/demo-ops-logs-config.sh 2>/dev/null)
  if echo "$dolc" | grep -q "demo-ops-logs-config: PASS"; then note "ok demo-ops-logs-config";
  elif echo "$dolc" | grep -q "demo-ops-logs-config: SKIP"; then note "skip demo-ops-logs-config (instrument absent)";
  else note "FAIL demo-ops-logs-config (gate did not print PASS)"; status=1; fi
else note "skip demo-ops-logs-config (no script)"; fi
# leg: demo-ops-bridge (B lane): one Foxglove WebSocket bridge bundle
# end-to-end: mapped channel over the Foxglove v1 protocol, manifest export
# gate default nothing, exact bytes received by a raw v1 client.
if [ -f scripts/demo-ops-bridge.sh ]; then
  dob=$(bash scripts/demo-ops-bridge.sh 2>/dev/null)
  if echo "$dob" | grep -q "demo-ops-bridge: PASS"; then note "ok demo-ops-bridge";
  elif echo "$dob" | grep -q "demo-ops-bridge: SKIP"; then note "skip demo-ops-bridge (instrument absent)";
  else note "FAIL demo-ops-bridge (gate did not print PASS)"; status=1; fi
else note "skip demo-ops-bridge (no script)"; fi
# leg: demo-composed (B5, adoption-last-mile): coherent composed example on
# the C++ native band (service + bus + config + timer + ops + record/replay
# + update) driven through the installed package prefix.
if [ -f scripts/demo-composed.sh ]; then
  dcomp=$(bash scripts/demo-composed.sh 2>/dev/null)
  if echo "$dcomp" | grep -q "demo-composed: PASS"; then note "ok demo-composed";
  elif echo "$dcomp" | grep -q "demo-composed: SKIP"; then note "skip demo-composed (instrument absent)";
  else note "FAIL demo-composed (gate did not print PASS)"; status=1; fi
else note "skip demo-composed (no script)"; fi
# leg: cargo-deny (wave-2 benchmark plan T3.4/T3.5): license+bans+advisories
# audit against deny.toml. The tool is a declared pixi dependency since F2
# (2026-12-14), and the advisory leg is armed now that egress is available; a
# missing binary means a stale env, not an offline box - skip loudly with the fix.
if [ "$HAS_WS" -eq 1 ] && [ -f deny.toml ]; then
  if "${CARGO[@]}" deny --version >/dev/null 2>&1; then
    "${CARGO[@]}" deny check licenses bans advisories || { note "FAIL cargo-deny"; status=1; }
  else
    note "skip cargo-deny (cargo-deny absent from the env; run: pixi install)"
  fi
else note "skip cargo-deny (no deny.toml or no workspace)"; fi

# leg-adjacent guard: credential-shaped tracked filenames (repo-audit 2C P1,
# dora lesson 2026-11-23). Zero-dependency: NAME forms only, never file
# content; new shapes join the list as one line. The committed baseline was
# proven clean on 2026-11-23 (zero hits).
cred_bad=$(git ls-files | grep -Ei '(^|/)\.env($|\.)|credential|secret|private[-_]?key|(^|/)id_(rsa|ed25519|ecdsa)|\.pem$|\.p12$|\.pfx$|\.keystore$|\.kdbx$' || true)
if [ -n "$cred_bad" ]; then
  printf '%s\n' "$cred_bad"
  note "FAIL credential-filenames (tracked names match credential forms; untrack them or extend this comment with the reason)"
  status=1
else
  note "ok credential-filenames (no tracked credential-shaped names)"
fi

# leg: leak-liveness (repo-audit 2C P1, MediaServo pattern): a tracked file an
# ignore rule covers is invisible to status and leaks on every commit; the
# credential guard checks name shapes, this checks tracking state. Ships with
# an injected self-test (planted force-add red, clean tree green).
bash scripts/check-leaks.sh || { note "FAIL leaks"; status=1; }

# leg: ctest bridge over the dedicated Stage-4 tree (gate escalation 2026-10-21;
# PIT-17 class - a warm stale tree once fabricated a false 9/9). Incremental rebuild
# THEN full ctest every run, so changed sources cannot hide behind old binaries.
# Skip-when-absent like the D50 legs: no tree (fresh clone) = green, no cost.
if [ -d build/presets/demo ] && command -v pixi >/dev/null 2>&1; then
  if ! pixi run cmake --build build/presets/demo > build/ctest-build.log 2>&1; then
    note "FAIL ctest-stage4 (build red; see build/ctest-build.log)"; status=1
  else
    # census (benchmark batch 1 / D104): since the CTEST keyword mints the six
    # rust-side entries, a dropped keyword would SHRINK the list while plain
    # ctest stays green on the survivors - so assert the NAMES, not just runs.
    # The twin names joined 2026-11-05 / 2026-12-11 / 2026-12-11 (repo-audit HIGH,
    # then K4's config leg): existence is
    # gated here, execution is acceptance-grade `ctest -L demo-twin` - the run
    # below EXCLUDES the twins to keep this leg fast.
    pixi run ctest --test-dir build/presets/demo -N > build/ctest-census.log 2>&1 || true
    census_missing=""
    for _t in modukit-core-test modukit-transport-test modukit-codegen-test \
              example-test provider-test bad-test example_stage1_demo \
              twin-demo-stage1 twin-demo-stage2 twin-demo-stage4-m1 \
              twin-demo-stage4-m2 twin-demo-stage5-n2 twin-demo-wave2-reader \
              twin-demo-wave2-clock twin-demo-wave2-py twin-demo-wave2-py-sup \
              twin-demo-wave2-js twin-demo-wave2-js-sup \
              twin-demo-wave2-bundle-py twin-demo-wave2-bundle-js \
              twin-demo-wave2-config twin-demo-cli twin-demo-wrap-c \
              twin-demo-wrap-cpp twin-demo-wrap-js twin-demo-wrap-py \
              twin-demo-two-bundle; do
      grep -Eq "Test +#[0-9]+: ${_t}( |$)" build/ctest-census.log \
        || census_missing="${census_missing} ${_t}"
    done
    if [ -n "$census_missing" ]; then
      note "FAIL ctest-stage4 census (missing:${census_missing})"; status=1
    elif pixi run ctest --test-dir build/presets/demo --output-on-failure -LE demo-twin > build/ctest-run.log 2>&1; then
      note "ok ctest-stage4 ($(grep -E 'tests passed' build/ctest-run.log | tail -1))"
    else
      cp -f build/presets/demo/Testing/Temporary/LastTest.log build/ctest-lasttest.log 2>/dev/null || true
      note "FAIL ctest-stage4 (tests red; see build/ctest-build.log + build/ctest-run.log + build/ctest-lasttest.log)"; status=1
    fi
  fi
else note "skip ctest-stage4 (no build/presets/demo tree or no pixi)"; fi

# leg: cmake-smoke (B4b-2): configure + two negative paths in ci; the full cold
# build/ctest is the `pixi run cmake-smoke` acceptance task.
if [ -f scripts/cmake-smoke.sh ]; then
  bash scripts/cmake-smoke.sh --configure-only || { note "FAIL cmake-smoke"; status=1; }
else note "skip cmake-smoke (no script)"; fi

# leg: embed-contract parity (Stage-4 M1 lane #2, C++-3): the header IS the
# contract; the Rust mirror must list its verbs exactly. Skip-when-absent
# per D50; present, it is always-on like doc-liveness.
bash scripts/check-embed-parity.sh || { note "FAIL embed-parity"; status=1; }

# leg: gate-abi (B3): the core cdylib's exported modukit_* set equals
# contracts/modukit_embed.h (exact set; the C++ demo run is demo-stage4-m1).
if [ -f scripts/gate-abi.sh ]; then
  bash scripts/gate-abi.sh || { note "FAIL gate-abi"; status=1; }
else note "skip gate-abi (no script)"; fi

# leg: abi-v4-door (D1/H1): declared-major-4 through the real dl door + exe
# cross column; PASS markers forbid skip-green when the fixture cannot build.
if [ -f scripts/check-abi-v4.sh ]; then
  bash scripts/check-abi-v4.sh || { note "FAIL abi-v4-door"; status=1; }
else note "skip abi-v4-door (no script)"; fi

# leg: capability ledger (Stage-4 M1 lane #7, plan §4 gate adoption note):
# every EMBED_VERBS verb has a row in docs/capability-ledger.md; unshipped
# languages ride the planned column, never a red condition. Always-on like
# embed-parity; row-grammar contract documented in both files.
bash scripts/check-capability-ledger.sh || { note "FAIL capability-ledger"; status=1; }

# leg: gate-agents (B2/B3): generated layers match .agents (markers, hub,
# MCP, CONSTRAINTS). Uses the pixi task when available; plain python3 otherwise.
if [ -f scripts/agents/agents-cli.py ]; then
  if command -v pixi >/dev/null 2>&1; then
    pixi run gate-agents || { note "FAIL gate-agents"; status=1; }
  else
    python3 scripts/agents/agents-cli.py check || { note "FAIL gate-agents"; status=1; }
  fi
else note "skip gate-agents (no script)"; fi

# leg: gate-rules (B5b): every C/D/PIT citation in .agents/rules resolves to a
# local entry or the named external allowlist. Always-on when the script exists.
if [ -f scripts/agents/rule-ref-lint.py ]; then
  python3 scripts/agents/rule-ref-lint.py || { note "FAIL gate-rules"; status=1; }
else note "skip gate-rules (no script)"; fi

# leg: spec-trace (B6): every SDD clause has a matching spec: tag on a test, and
# no tag points outside the five-prefix whitelist. Always-on when the script exists.
if [ -f scripts/spec-trace.sh ]; then
  bash scripts/spec-trace.sh || { note "FAIL spec-trace"; status=1; }
else note "skip spec-trace (no script)"; fi

# leg: C3 commit-shape over the pending (unpushed) range (machine gate, PIT-8)
# scope note: the 56 pushed legacy subjects (48 pre-C3 + 8 Oct-16 gap; recounted 2026-10-19) subjects stay RED in any wider window by design
# - pushed history is immutable (reword covered the pre-push 24 only); the gate owns new work
# baseline is derived (@{u} or MODUKIT_C3_BASE) by the leg script -- never hardcoded here (#27)
bash scripts/check-commit-shape.sh || { note "FAIL commit-shape"; status=1; }

# leg: gate-docs (B3): root CMake purity, PolyOrch gitlink, CLI task names,
# relative links (delegated to check-doc-refs.sh), book SUMMARY when built.
if [ -f scripts/gate-docs.sh ]; then
  bash scripts/gate-docs.sh || { note "FAIL gate-docs"; status=1; }
else note "skip gate-docs (no script)"; fi

# leg: feature-gallery (2026-12-17): every docs/features.md Run it cell is an
# executable command resolving to a real script/gate leg or pixi task.
if [ -f scripts/check-feature-gallery.py ]; then
  if python3 scripts/check-feature-gallery.py > /dev/null 2>&1; then note "ok feature-gallery"; else note "FAIL feature-gallery"; status=1; fi
else note "skip feature-gallery (no script)"; fi

# leg: tutorial-citations (2026-12-17): every quoted source block in
# docs/tutorials carries a path + symbol anchor whose snippet still matches.
if [ -f scripts/check-tutorial-citations.py ]; then
  if python3 scripts/check-tutorial-citations.py > /dev/null 2>&1; then note "ok tutorial-citations"; else note "FAIL tutorial-citations"; status=1; fi
else note "skip tutorial-citations (no script)"; fi

# leg: api-reference (B2, adoption-followups): generated per-language API
# reference matches contracts/modukit_embed.h + binding goldens (regen-diff).
if [ -f scripts/check-api-reference.sh ]; then
  if bash scripts/check-api-reference.sh > /dev/null 2>&1; then note "ok api-reference"; else note "FAIL api-reference"; status=1; fi
else note "skip api-reference (no script)"; fi

# leg: check-promises (B3): narrow future-tense overclaim lint on user docs.
if [ -f scripts/check-promises.sh ]; then
  bash scripts/check-promises.sh || { note "FAIL check-promises"; status=1; }
else note "skip check-promises (no script)"; fi

# leg: numbering (B0, D109) - the ledger's max D is the only high-water source;
# every D1-D<n> claim and the architecture section-11 row must match it. The
# script's --self-test plants D<max+1> and expects red (C0).
if [ -f scripts/check-numbering.sh ]; then
  bash scripts/check-numbering.sh || { note "FAIL numbering"; status=1; }
else note "skip numbering (no script)"; fi

# leg: doc-recon (D117): a normative doc may not freeze a count a live source can
# measure (verbs/crates/skills/rules) and no doc may freeze a demo-leg count. Each
# family is measured at gate time; the script's --self-test plants a stale count.
if [ -f scripts/check-doc-recon.sh ]; then
  bash scripts/check-doc-recon.sh || { note "FAIL doc-recon"; status=1; }
else note "skip doc-recon (no script)"; fi

# leg: doc-facts (H12): narrow machine-checkable doc truths - the docs/env.md
# deny row vs the pixi.toml deny task, and SECURITY.md cargo-deny/advisory
# statements vs the live deny.toml shape.
if [ -f scripts/check-doc-facts.py ]; then
  python3 scripts/check-doc-facts.py || { note "FAIL doc-facts"; status=1; }
else note "skip doc-facts (no script)"; fi

# leg: ruling-evidence (D117, C5 shape): from D117 on, a coverage claim in the
# decision ledger must name the test or command that does the covering - the shape
# whose absence produced PIT-45.
if [ -f scripts/check-ruling-evidence.sh ]; then
  bash scripts/check-ruling-evidence.sh || { note "FAIL ruling-evidence"; status=1; }
else note "skip ruling-evidence (no script)"; fi

# leg: entry (D117): the front door's exit-code contract (-h 0, no args 2, no pixi
# 127) holds, and every task its USAGE promises exists in pixi.toml.
if [ -f scripts/check-entry.sh ]; then
  bash scripts/check-entry.sh || { note "FAIL entry"; status=1; }
else note "skip entry (no script)"; fi

# leg: license (D117): the four license surfaces agree - the two files, the Cargo
# SPDX id, the README section and NOTICE.
if [ -f scripts/check-license.sh ]; then
  bash scripts/check-license.sh || { note "FAIL license"; status=1; }
else note "skip license (no script)"; fi

# leg: agent-lint (D117): every role card keeps its frontmatter, `My acceptance:`
# line and `## Forbidden`; every team member is a real role; the shell triad exists.
if [ -f scripts/agents/agent-lint.py ]; then
  python3 scripts/agents/agent-lint.py || { note "FAIL agent-lint"; status=1; }
else note "skip agent-lint (no script)"; fi

# leg: check-quotas (opencode-v2 governance): fixed role cap 7, team member cap 4.
if [ -f scripts/agents/check-quotas.py ]; then
  python3 scripts/agents/check-quotas.py || { note "FAIL check-quotas"; status=1; }
else note "skip check-quotas (no script)"; fi

# leg: status-size (opencode-v2 governance): status.md stays under 8000 bytes.
if [ -f scripts/check-status-size.sh ]; then
  bash scripts/check-status-size.sh || { note "FAIL status-size"; status=1; }
else note "skip status-size (no script)"; fi

# leg: memory-index (opencode-v2 governance): >100 KiB ledgers carry valid indexes.
if [ -f scripts/agents/check-memory-index.py ]; then
  python3 scripts/agents/check-memory-index.py || { note "FAIL memory-index"; status=1; }
else note "skip memory-index (no script)"; fi

# leg: scripts-lint (opencode-v2 governance): bash -n / ast.parse all scripts,
# orphan basenames WARN-only.
if [ -f scripts/agents/scripts-lint.py ]; then
  python3 scripts/agents/scripts-lint.py || { note "FAIL scripts-lint"; status=1; }
else note "skip scripts-lint (no script)"; fi

# leg: rules-lint (opencode-v2 governance): always-on annex, layer-2
# description budget/folder collisions, check.sh --list vs emitted leg parity.
if [ -f scripts/agents/rules-lint.py ]; then
  python3 scripts/agents/rules-lint.py || { note "FAIL rules-lint"; status=1; }
else note "skip rules-lint (no script)"; fi

# leg: generated-tracked (opencode-v2 governance): generated projections are
# tracked and not ignored; ignored host layers stay ignored and untracked.
if [ -f scripts/agents/check-generated-tracked.py ]; then
  python3 scripts/agents/check-generated-tracked.py || { note "FAIL generated-tracked"; status=1; }
else note "skip generated-tracked (no script)"; fi

# leg: check-manifest (opencode-v2 governance): one workspace version source,
# member `version.workspace = true`, CLI version match (pixi placeholder ignored).
if [ -f scripts/agents/check-manifest.py ]; then
  python3 scripts/agents/check-manifest.py || { note "FAIL check-manifest"; status=1; }
else note "skip check-manifest (no script)"; fi

# leg: provenance (F3): the port ledger `docs/reference/visiaengine.md` and the
# tree must agree - every adopted destination exists, every donor side resolves
# under the clone (loud skip without it), and every VisiaEngine-sourced skill is
# registered. Donor precedent: OpenDIADS gate-provenance.sh.
if [ -f scripts/check-provenance.py ]; then
  python3 scripts/check-provenance.py || { note "FAIL provenance"; status=1; }
else note "skip provenance (no script)"; fi

# leg: lane-table reconciliation (benchmark plan T2.3): the cmake lane rows and the
# cargo workspace members must agree - ghost lanes and unregistered crates/*
# members are red. Always-on like embed-parity; the gate ships in-repo.
bash scripts/check-lane-table.sh || { note "FAIL lane-table"; status=1; }

# leg: wire parity (wave-2 bundle door batch 1, D106 plan T1.3): goldens regeneration
# byte-diff + wire.h <-> proc_wire.rs constant cross-check; the --self-test ships
# inside the script (both plants, C0). Skips cleanly when the batch-1 shelf or
# pixi (cargo owner, D65) is absent; the script itself never touches repo files.
if [ -f contracts/modukit_wire.h ] && command -v pixi >/dev/null 2>&1; then
  bash scripts/check-wire-parity.sh || { note "FAIL wire-parity"; status=1; }
else note "skip wire-parity (no wire ledger header or no pixi)"; fi

# leg: gate-mcp (B1/B3): probe the pinned servers without installing anything.
if command -v pixi >/dev/null 2>&1; then
  pixi run gate-mcp || { note "FAIL gate-mcp"; status=1; }
else note "skip gate-mcp (no pixi)"; fi

if [ "$status" -eq 0 ]; then
  note "check.sh: all green (ok=$ok_n skip=$skip_n fail=$fail_n)"
else
  note "check.sh: RED (ok=$ok_n skip=$skip_n fail=$fail_n); a skip is not a green - rerun with output redirected to keep failure evidence"
fi
exit "$status"
