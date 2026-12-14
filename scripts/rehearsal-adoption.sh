#!/usr/bin/env bash
# rehearsal-adoption - the adoption-closeout program's clean-clone checklist
# (WP6 Slice D, plan section 14.4). NOT a fast-gate leg: it needs bootstrap
# and network on a fresh clone, runs the acceptance legs in order, and prints
# one line per step plus REHEARSAL PASS / FAIL. Its output is the recorded
# acceptance evidence.
#
#   bash scripts/rehearsal-adoption.sh
#
# A SKIP is printed and counted, never presented as green (C0).
#
# The script runs in whatever checkout it is started from; it does not clone.
# Clean-clone evidence needs a clean tree, so an uncommitted change is printed
# in the header and named in the final line as DIRTY TREE.
set -uo pipefail
cd "$(dirname "$0")/.."

legs=(
  demo-stage1
  demo-stage4-m1
  demo-stage4-m2
  demo-wave2-py
  demo-cli
  demo-wrap-c
  demo-wrap-py
  demo-two-bundle
)

echo "=== adoption rehearsal ==="
echo "repo:   $PWD"
echo "rev:    $(git rev-parse --short HEAD 2>/dev/null || echo unknown)"
dirty=$(git status --porcelain 2>/dev/null | wc -l)
if [ "$dirty" -eq 0 ]; then
  tree_note=""
  echo "tree:   clean"
else
  tree_note=", DIRTY TREE"
  echo "tree:   DIRTY ($dirty uncommitted paths) - not clean-clone evidence"
fi
echo "date:   $(date -u '+%Y-%m-%dT%H:%M:%SZ')"
echo

ok=0
skip=0
fail=0
for leg in "${legs[@]}"; do
  if [ ! -f "scripts/${leg}.sh" ]; then
    printf 'skip %-20s (no script)\n' "$leg"
    skip=$((skip + 1))
    continue
  fi
  out=$(bash "scripts/${leg}.sh" 2>&1)
  if printf '%s\n' "$out" | grep -q "${leg}: PASS"; then
    printf 'ok   %-20s %s: PASS\n' "$leg"
    ok=$((ok + 1))
  elif printf '%s\n' "$out" | grep -q "${leg}: SKIP"; then
    printf 'skip %-20s %s: SKIP (instrument absent)\n' "$leg"
    skip=$((skip + 1))
  else
    printf 'FAIL %-20s (last lines below)\n' "$leg"
    printf '%s\n' "$out" | tail -20
    fail=$((fail + 1))
  fi
done

echo
if [ "$fail" -ne 0 ]; then
  echo "REHEARSAL FAIL (ok=$ok skip=$skip fail=$fail)"
  exit 1
fi
echo "REHEARSAL PASS (ok=$ok skip=$skip${tree_note})"
