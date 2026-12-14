#!/usr/bin/env bash
# check-ruling-evidence.sh -- a coverage claim in the decision ledger names its evidence (C5 shape).
#
# WHAT IT CHECKS
#   In every entry numbered APPLIES_FROM or later, a sentence that says something is
#   covered, tested, verified or proven must name the test or command that does it
#   (a backticked name, `cargo test`, `--test`, or a `scripts/` path).
#
#   It does NOT judge whether the claim is true. It refuses the shape that produced
#   PIT-45: a ruling said a mechanism existed while nothing proved it.
#
# WHY AN ENTRY FLOOR
#   The ledger is append-only; entries written before the convention are not rewritten.
#   The floor is the first entry minted after the gate landed (D117).
#
# SELF-TEST FIRST (C0): plants a coverage claim with no evidence and asserts red,
# then a named test and asserts green. Repo files are never touched.
set -uo pipefail
SELF=$(realpath "$0")
cd "$(dirname "$0")/.." || exit 2

LEDGER_ROOT="${MODUKIT_RULING_ROOT:-$PWD}"
LEDGER="$LEDGER_ROOT/.agents/memorys/decisions.md"
APPLIES_FROM=117
CLAIM='covered by|stays covered|remains covered|is tested|are tested|tested by|verified by|proven by|proved by|is checked by|are checked by|guarded by'
NAMED='`[^`]+`|cargo test|--test |scripts/'

if [ "${1:-}" = "--self-test" ]; then
  s=$(mktemp -d)
  trap 'rm -rf "$s"' EXIT
  mkdir -p "$s/.agents/memorys"
  printf '## D%d: planted claim\n\n- The watchdog is covered by the harness.\n' "$APPLIES_FROM" \
    > "$s/.agents/memorys/decisions.md"
  if MODUKIT_RULING_ROOT="$s" bash "$SELF" >/dev/null 2>&1; then
    echo "self-test FAIL (check-ruling-evidence.sh): unanchored claim NOT caught"
    exit 1
  fi
  printf '## D%d: planted claim\n\n- The watchdog is covered by `scripts/check-entry.sh`.\n' "$APPLIES_FROM" \
    > "$s/.agents/memorys/decisions.md"
  if ! MODUKIT_RULING_ROOT="$s" bash "$SELF" >/dev/null 2>&1; then
    echo "self-test FAIL (check-ruling-evidence.sh): anchored claim did not green"
    exit 1
  fi
  echo "self-test OK (check-ruling-evidence.sh): planted red, anchored green"
  exit 0
fi

if [ ! -f "$LEDGER" ]; then
  echo "check-ruling-evidence: RED (missing $LEDGER)"
  exit 1
fi

fail=0
cur=0
in_scope=0
while IFS= read -r line; do
  if [[ $line =~ ^##\ D([0-9]+): ]]; then
    cur="${BASH_REMATCH[1]}"
    if (( cur >= APPLIES_FROM )); then in_scope=1; else in_scope=0; fi
    continue
  fi
  (( in_scope )) || continue
  [[ $line == *"- **Open**"* ]] && continue
  if [[ $line =~ $CLAIM ]] && ! [[ $line =~ $NAMED ]]; then
    printf 'D%s: coverage claim without evidence: %s\n' "$cur" "$line"
    fail=1
  fi
done < "$LEDGER"

if [ "$fail" -eq 0 ]; then
  echo "check-ruling-evidence: ok (every coverage claim from D$APPLIES_FROM names its evidence)"
fi
exit "$fail"
