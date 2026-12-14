#!/usr/bin/env bash
# Numbering gate (B0, D109): the decision ledger's max D is the only high-water
# source. The script asserts:
#   1. every "D1-D<n>" claim in AGENTS.md and status.md equals that max;
#   2. AGENTS.md's "high-water today D<n>" equals that max;
#   3. docs/architecture.md section 11 carries a row for that max.
# --self-test copies the four files to a temp tree, plants D<max+1>, expects red,
# restores, expects green (C0: the gate is observed failing once).
set -uo pipefail
cd "$(dirname "$0")/.."
ROOT="${NUMBERING_ROOT:-$PWD}"
fail=0

if [ "${1:-}" = "--self-test" ]; then
  mkdir -p "$ROOT/out"
  tmp=$(mktemp -d "$ROOT/out/numbering.XXXXXX") || {
    echo "NUMBERING ✗ self-test: cannot create a temp dir under $ROOT/out"
    exit 1
  }
  mkdir -p "$tmp/.agents/memorys" "$tmp/docs"
  cp "$ROOT/.agents/memorys/decisions.md" "$tmp/.agents/memorys/"
  cp "$ROOT/.agents/memorys/status.md" "$tmp/.agents/memorys/"
  cp "$ROOT/AGENTS.md" "$tmp/"
  cp "$ROOT/docs/architecture.md" "$tmp/docs/"
  max=$(grep -oE '^## D[0-9]+:' "$tmp/.agents/memorys/decisions.md" | grep -oE '[0-9]+' | sort -n | tail -1)
  printf '\n## D%d: planted self-test\n' "$((max + 1))" >> "$tmp/.agents/memorys/decisions.md"
  if NUMBERING_ROOT="$tmp" bash "$0" >/dev/null 2>&1; then
    echo "NUMBERING ✗ self-test: planted D$((max + 1)) did not red"
    rm -rf "$tmp"
    exit 1
  fi
  cp "$ROOT/.agents/memorys/decisions.md" "$tmp/.agents/memorys/decisions.md"
  if ! NUMBERING_ROOT="$tmp" bash "$0" >/dev/null 2>&1; then
    echo "NUMBERING ✗ self-test: clean copy did not green"
    rm -rf "$tmp"
    exit 1
  fi
  rm -rf "$tmp"
  echo "NUMBERING ✓ self-test (planted D$((max + 1)) red, clean green)"
  exit 0
fi

max=$(grep -oE '^## D[0-9]+:' "$ROOT/.agents/memorys/decisions.md" | grep -oE '[0-9]+' | sort -n | tail -1)
if [ -z "${max:-}" ]; then
  echo "NUMBERING ✗ no '## D<n>:' entries in decisions.md"
  exit 1
fi

dups=$(grep -oE '^## D[0-9]+:' "$ROOT/.agents/memorys/decisions.md" | sort | uniq -d)
if [ -n "$dups" ]; then
  echo "NUMBERING ✗ duplicate D headings: $dups"
  fail=1
fi

check_claims() {
  local file="$1" hits
  hits=$(grep -oE 'D1-D[0-9]+' "$ROOT/$file" 2>/dev/null | sort -u)
  if [ -z "$hits" ]; then
    echo "NUMBERING ✗ $file: no D1-D<n> claim found"
    fail=1
    return
  fi
  while IFS= read -r claim; do
    [ -n "$claim" ] || continue
    if [ "${claim#D1-D}" != "$max" ]; then
      echo "NUMBERING ✗ $file: $claim != D1-D$max"
      fail=1
    fi
  done <<< "$hits"
}

check_claims AGENTS.md
check_claims .agents/memorys/status.md

hw=$(grep -oE 'high-water today D[0-9]+' "$ROOT/AGENTS.md" | grep -oE '[0-9]+' | head -1)
if [ "${hw:-}" != "$max" ]; then
  echo "NUMBERING ✗ AGENTS.md: high-water today D${hw:-?} != D$max"
  fail=1
fi

# PIT/C high-water (repo-audit 2026-12-14, F1): the same "re-sync at every
# mint" rule covers PIT and C, and prose drifted (PIT-48 claimed, PIT-49
# minted) because only D was guarded. Compare the triple against the two
# ledgers; a missing ledger file skips loudly (self-test temp trees).
pit_file="$ROOT/.agents/memorys/pitfalls.md"
conv_file="$ROOT/.agents/memorys/conventions.md"
if [ -f "$pit_file" ] && [ -f "$conv_file" ]; then
  hw_line=$(grep -oE 'high-water today D[0-9]+/C[0-9]+/PIT-[0-9]+' "$ROOT/AGENTS.md" | head -1)
  hw_c=$(printf '%s' "$hw_line" | sed -nE 's#.*/C([0-9]+)/PIT-[0-9]+#\1#p')
  hw_pit=$(printf '%s' "$hw_line" | sed -nE 's#.*/PIT-([0-9]+)#\1#p')
  pit_max=$(grep -oE '^## PIT-[0-9]+' "$pit_file" | grep -oE '[0-9]+' | sort -n | tail -1)
  c_max=$(grep -oE '^## C[0-9]+' "$conv_file" | grep -oE '[0-9]+' | sort -n | tail -1)
  if [ "${hw_pit:-}" != "${pit_max:-}" ]; then
    echo "NUMBERING ✗ AGENTS.md: high-water PIT-${hw_pit:-?} != PIT-${pit_max:-?} (pitfalls.md)"
    fail=1
  fi
  if [ "${hw_c:-}" != "${c_max:-}" ]; then
    echo "NUMBERING ✗ AGENTS.md: high-water C${hw_c:-?} != C${c_max:-?} (conventions.md)"
    fail=1
  fi
else
  echo "NUMBERING - skip PIT/C high-water (ledger files absent under $ROOT)"
fi

if ! grep -qE "^\| D$max \|" "$ROOT/docs/architecture.md"; then
  echo "NUMBERING ✗ docs/architecture.md: section 11 has no D$max row"
  fail=1
fi

# Volatile-count discipline (never-hardcount, PIT-43 lineage): status.md and
# AGENTS.md must not freeze counts that a gate can measure. The 2026-11-25
# audit found "75 book chapters" (real 85) and "13 demo legs" (real 14) - prose
# that nothing checked. Guard the exact classes that drifted.
check_no_frozen_counts() {
  local f="$1" hits
  # Spelled-out counts count too (2026-12-14 audit F2: "EIGHTEEN demo legs"
  # slipped past a digit-only pattern while 19 legs ran).
  hits=$(grep -niE '[0-9]+ (book chapters|demo legs|skills / [0-9]+ rules)|(thirteen|fourteen|fifteen|sixteen|seventeen|eighteen|nineteen|twenty|thirty) (book chapters|demo legs)' "$f" 2>/dev/null || true)
  if [ -n "$hits" ]; then
    printf 'NUMBERING \u2717 %s: frozen volatile count (link the live source instead):\n%s\n' "$f" "$hits"
    fail=1
  fi
}
check_no_frozen_counts "$ROOT/AGENTS.md"
check_no_frozen_counts "$ROOT/.agents/memorys/status.md"

if [ "$fail" -eq 0 ]; then
  echo "NUMBERING ✓ max D$max; AGENTS/status claims and the section-11 row agree"
fi
exit "$fail"
