#!/usr/bin/env bash
# check-doc-recon.sh -- normative docs must not freeze a count a live source can measure.
#
# WHAT IT CHECKS
#   In the normative scope (README, root AGENTS.md, architecture, the capability ledger,
#   docs/modules, docs/sdd) a sentence may not state a count that has drifted from the
#   tree. Each family below is measured at gate time, so the doc carries the number only
#   while it is true:
#
#     verbs   "N embed verbs" / "N verbs = EMBED_VERBS"  <-> distinct modukit_* verbs in
#                                                            contracts/modukit_embed.h
#     crates  "N shipped crates"   <-> directories under crates/
#     skills  "N project skills"   <-> directories under .agents/skills/
#     rules   "N rule files"       <-> .md files under .agents/rules/
#
#   Only TOTAL idioms are in family. A qualified subset ("16 rung-0 verbs", "8 sup
#   verbs") names a slice, not the shelf, and stays legal; so does a decision-index row
#   that records what the count WAS at minting.
#
#   One family has no cheap live measure and is banned outright: a demo-leg count.
#   Its live source is `bash scripts/check.sh --list`; prose points there instead.
#
# WHY
#   The 2026-12-14 doc audit repaired four instances of exactly this rot ("five shipped
#   crates" when eight ship, a frozen verb count, a spelled-out demo-leg count). Each was
#   true when written and stayed untouched because nothing measured it. Plans of record,
#   dated snapshots and the external profiles under docs/reference/ are append-only and
#   out of scope on purpose; so is .agents/memorys (history is not rewritten).
#
# SELF-TEST FIRST (C0): plants a stale verb count in a scratch tree and expects red, then
# corrects it and expects green. Repo files are never touched.
set -uo pipefail
SELF=$(realpath "$0")
cd "$(dirname "$0")/.." || exit 2

ROOT="${DOC_RECON_ROOT:-$PWD}"
fail=0

SCOPE=(
  "README.md"
  "AGENTS.md"
  "docs/architecture.md"
  "docs/capability-ledger.md"
)

scope_files() {
  local f
  for f in "${SCOPE[@]}"; do
    [ -f "$ROOT/$f" ] && printf '%s\n' "$ROOT/$f"
  done
  find "$ROOT/docs/modules" "$ROOT/docs/sdd" -maxdepth 1 -name '*.md' 2>/dev/null | sort
}

measure_verbs() {
  grep -oE 'modukit_[a-z0-9_]+\(' "$ROOT/contracts/modukit_embed.h" 2>/dev/null | sort -u | wc -l | tr -d ' '
}
measure_crates() { ls -d "$ROOT"/crates/*/ 2>/dev/null | wc -l | tr -d ' '; }
measure_skills() { ls -d "$ROOT"/.agents/skills/*/ 2>/dev/null | wc -l | tr -d ' '; }
measure_rules() { find "$ROOT/.agents/rules" -name '*.md' 2>/dev/null | wc -l | tr -d ' '; }

# family <label> <total idiom regex> <measured>
family() {
  local label="$1" re="$2" live="$3" file hit num
  if [ -z "$live" ] || [ "$live" = "0" ]; then
    echo "check-doc-recon: skip $label (live source absent under $ROOT)"
    return
  fi
  while IFS= read -r file; do
    while IFS= read -r hit; do
      [ -n "$hit" ] || continue
      # hit is "lineno:content"; drop the prefix, then read the number out of the idiom.
      num=$(printf '%s' "$hit" | sed -E 's/^[0-9]+://' | grep -oE "$re" | grep -oE '[0-9]+' | head -1)
      if [ "${num:-}" != "$live" ]; then
        printf 'check-doc-recon: STALE %s count %s (live %s): %s\n' "$label" "${num:-?}" "$live" "${file#"$ROOT/"}"
        fail=1
      fi
    done <<< "$(grep -InE "$re" "$file" 2>/dev/null || true)"
  done <<< "$(scope_files)"
}

# banned_demo_count <label> <regex>
banned_demo_count() {
  local file
  while IFS= read -r file; do
    local hits
    # A decision-index row records what was true AT MINTING ("two demo legs + a
    # parity leg"); the ledger is append-only, so those lines are exempt.
    hits=$(grep -InE "$2" "$file" 2>/dev/null | grep -vE '^[0-9]+:\| D[0-9]+ \|' || true)
    if [ -n "$hits" ]; then
      printf 'check-doc-recon: BANNED frozen demo-leg count in %s (point at `bash scripts/check.sh --list`):\n%s\n' \
        "${file#"$ROOT/"}" "$hits"
      fail=1
    fi
  done <<< "$(scope_files)"
}

run_checks() {
  family "verb"   '\b[0-9]+ embed verbs\b|\b[0-9]+ verbs = EMBED_VERBS\b' "$(measure_verbs)"
  family "crate"  '\b[0-9]+ shipped crates\b'  "$(measure_crates)"
  family "skill"  '\b[0-9]+ project skills\b'  "$(measure_skills)"
  family "rule"   '\b[0-9]+ rule files\b'      "$(measure_rules)"
  banned_demo_count "demo" '\b(one|two|three|four|five|six|seven|eight|nine|ten|eleven|twelve|thirteen|fourteen|fifteen|sixteen|seventeen|eighteen|nineteen|twenty|[0-9]+) demo legs\b'
}

if [ "${1:-}" = "--self-test" ]; then
  s=$(mktemp -d)
  trap 'rm -rf "$s"' EXIT
  mkdir -p "$s/contracts" "$s/docs/modules" "$s/crates/one" "$s/.agents/skills/alpha" "$s/.agents/rules/common"
  printf 'int modukit_alpha(void);\nint modukit_beta(void);\nint modukit_gamma(void);\n' \
    > "$s/contracts/modukit_embed.h"
  : > "$s/.agents/rules/common/x.md"
  printf 'The embed face carries 26 embed verbs over two rungs.\n' > "$s/docs/modules/00-x.md"
  if DOC_RECON_ROOT="$s" bash "$SELF" >/dev/null 2>&1; then
    echo "self-test FAIL (check-doc-recon.sh): stale verb count NOT caught"
    exit 1
  fi
  printf 'The embed face carries 3 embed verbs over two rungs.\n' > "$s/docs/modules/00-x.md"
  printf 'The shelf lists 1 shipped crates and 1 project skills.\n' > "$s/docs/modules/01-y.md"
  if ! DOC_RECON_ROOT="$s" bash "$SELF" >/dev/null 2>&1; then
    echo "self-test FAIL (check-doc-recon.sh): corrected counts did not green"
    DOC_RECON_ROOT="$s" bash "$SELF"
    exit 1
  fi
  printf 'The gate runs 19 demo legs.\n' > "$s/docs/modules/02-z.md"
  if DOC_RECON_ROOT="$s" bash "$SELF" >/dev/null 2>&1; then
    echo "self-test FAIL (check-doc-recon.sh): frozen demo-leg count NOT caught"
    exit 1
  fi
  printf 'All thirteen demo legs run here.\n' > "$s/docs/modules/02-z.md"
  if DOC_RECON_ROOT="$s" bash "$SELF" >/dev/null 2>&1; then
    echo "self-test FAIL (check-doc-recon.sh): spelled demo-leg count NOT caught"
    exit 1
  fi
  rm -f "$s/docs/modules/02-z.md"
  echo "self-test OK (check-doc-recon.sh): stale red, corrected green, banned red"
  exit 0
fi

run_checks

if [ "$fail" -eq 0 ]; then
  echo "check-doc-recon: ok (no frozen count drifted from its live source)"
fi
exit "$fail"
