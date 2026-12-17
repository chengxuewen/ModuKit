#!/usr/bin/env bash
# leg: doc-liveness (M3S-1 c1 - the sole PORT_NOW tribunal survivor, D-ruling 2026-10-19).
# Extract backtick-quoted repo-relative paths AND markdown-link targets from the six
# instruction-scope files (root AGENTS.md, .agents/AGENTS.md, conventions.md, status.md,
# README.md since M3S-2, + llms.txt since the 2026-11-05 HIGH cleanup - the generated
# index had no liveness owner). Since the 2026-11-23 blind-spot fix the docs-scope five
# (architecture, capability-ledger, codegraph-bootstrap, env, whitepaper) are scanned
# too - plan/hearing records stay OUT (they cite then-current filenames on purpose).
# Since 2026-11-24 the tutorials tree rides the scan as well (onboarding-plan A2:
# tutorials link canon heavily and are exactly the rot class this gate fights).
# The link pass closed a blind spot a planted defect proved on 2026-11-05 (PIT-37:
# `[x](dead.md)` sailed through the backtick-only extractor).
# Scope is tight on purpose - on-demand docs are not scanned.
# Filter bias: SKIP the candidate when in doubt, never FAIL on a guess. So anything that
# looks like a command (spaces, shell metachars), prose, an absolute/home path, a pure
# range shorthand (docs/modules/00-11), or a bare filename (no slash - ambiguous to
# resolve) is skipped. Candidates with a slash must have an EXISTING top segment -
# concept/field/package shapes (`resources/`, `host_id/name`, `getstream/rtc`) skip.
# Paths resolve dual-base: repo root first, then the file's own directory (so
# architecture.md may cite `modules/xx.md` relatively). Glob candidates are
# informational: match passes, no-match skips. Fenced code blocks are skipped entirely.
set -uo pipefail
SELF=$(realpath "$0") # absolute for the self-test re-exec below
cd "$(dirname "$0")/.."
IN="${MODUKIT_GATE_INPUT_DIR:-}"; [ -n "$IN" ] && IN="${IN%/}/"

# ---- self-test (benchmark plan T2.2; link round added 2026-11-05 with the link pass) ----
# Copy the five scanned docs to a scratch dir and plant defects one syntax at a
# time: a backtick dead path must redden, a markdown-link dead target must
# redden, clean copies must green. Path candidates still resolve against the
# repo root (only the scanned-file location is redirected). Repo files untouched.
if [ "${1:-}" = "--self-test" ]; then
  seed_scratch() {
    mkdir -p "$1/.agents/memorys"
    cp AGENTS.md README.md llms.txt "$1/"
    cp .agents/AGENTS.md "$1/.agents/"
    cp .agents/memorys/conventions.md .agents/memorys/status.md "$1/.agents/memorys/"
    # the whole docs tree: tutorials link canon relatively (../modules/...),
    # so every linked file must resolve in the scratch exactly as in-repo.
    cp -r docs "$1/docs"
  }
  s=$(mktemp -d)
  trap 'rm -rf "$s"' EXIT
  seed_scratch "$s"
  printf 'Self-test dead pointer: `docs/self-test-defect-dangling-path.md`.\n' >> "$s/AGENTS.md"
  if MODUKIT_GATE_INPUT_DIR="$s" bash "$SELF" > /dev/null 2>&1; then
    echo "self-test FAIL (check-doc-refs.sh): planted backtick defect NOT caught"
    exit 1
  fi
  rm -rf "$s"; mkdir -p "$s"; seed_scratch "$s"
  printf 'Self-test dead link: [defect](docs/self-test-defect-dangling-link.md).\n' >> "$s/README.md"
  if MODUKIT_GATE_INPUT_DIR="$s" bash "$SELF" > /dev/null 2>&1; then
    echo "self-test FAIL (check-doc-refs.sh): planted markdown-link defect NOT caught"
    exit 1
  fi
  rm -rf "$s"; mkdir -p "$s"; seed_scratch "$s"
  printf 'Self-test dead docs-scope pointer: `docs/self-test-defect-in-scope-file.md`.\n' >> "$s/docs/env.md"
  if MODUKIT_GATE_INPUT_DIR="$s" bash "$SELF" > /dev/null 2>&1; then
    echo "self-test FAIL (check-doc-refs.sh): planted docs-scope defect NOT caught"
    exit 1
  fi
  rm -rf "$s"; mkdir -p "$s"; seed_scratch "$s"
  printf 'Self-test dead tutorials pointer: `docs/self-test-defect-tutorials.md`.\n' >> "$s/docs/tutorials/README.md"
  if MODUKIT_GATE_INPUT_DIR="$s" bash "$SELF" > /dev/null 2>&1; then
    echo "self-test FAIL (check-doc-refs.sh): planted tutorials defect NOT caught"
    exit 1
  fi
  rm -rf "$s"; mkdir -p "$s"; seed_scratch "$s"
  printf 'Self-test dead cited filename: `definitely-not-a-repo-file.rs`.\n' >> "$s/docs/tutorials/README.md"
  if MODUKIT_GATE_INPUT_DIR="$s" bash "$SELF" > /dev/null 2>&1; then
    echo "self-test FAIL (check-doc-refs.sh): planted bare-filename defect NOT caught"
    exit 1
  fi
  rm -rf "$s"; mkdir -p "$s"; seed_scratch "$s"
  if ! MODUKIT_GATE_INPUT_DIR="$s" bash "$SELF" > /dev/null 2>&1; then
    echo "self-test FAIL (check-doc-refs.sh): clean copies went RED"
    exit 1
  fi
  rm -rf "$s"; mkdir -p "$s"; seed_scratch "$s"
  printf 'Self-test generated-territory pointer: `build/self-test-territory/probe`.\n' >> "$s/docs/env.md"
  if ! MODUKIT_GATE_INPUT_DIR="$s" bash "$SELF" > /dev/null 2>&1; then
    echo "self-test FAIL (check-doc-refs.sh): generated-territory path was not skipped"
    exit 1
  fi
  rm -rf "$s"
  echo "self-test OK (check-doc-refs.sh): backtick red, link red, docs-scope red, tutorials red, bare-filename red, clean green, territory skipped"
  exit 0
fi

FILES=("${IN}AGENTS.md" "${IN}.agents/AGENTS.md" "${IN}.agents/memorys/conventions.md" "${IN}.agents/memorys/status.md" "${IN}README.md" "${IN}llms.txt" "${IN}docs/architecture.md" "${IN}docs/capability-ledger.md" "${IN}docs/codegraph-bootstrap.md" "${IN}docs/env.md" "${IN}docs/whitepaper.md" "${IN}docs/features.md")

# A2 (onboarding-plan): the tutorials tree rides the scan. The glob is
# expanded here so an empty tutorials tree degrades VISIBLY (the skip-census
# discipline: a silent zero-scan is a blind spot, never a pass). features.md
# joined as a fixed entry when it landed (E6).
if compgen -G "${IN}docs/tutorials/"'*.md' > /dev/null; then
  for f in ${IN}docs/tutorials/*.md; do FILES+=("$f"); done
else
  echo "check-doc-refs: note: docs/tutorials glob matched nothing (tree absent)" >&2
fi

missing=0
checked=0
tracked_names=$(git ls-files | sed 's#.*/##' | sort -u)

cands=$(awk '
  BEGIN { REJ = "[\\\\=&|<>;:,\"$(){}]" }
  FNR == 1 { fence = 0 }
  /^```/   { fence = !fence; next }
  fence    { next }
  {
    n = split($0, p, "`")
    for (i = 2; i <= n; i += 2) {
      c = p[i]
      if (c == "") continue
      if (c ~ /[ \t]/) continue
      if (c ~ REJ) continue
      if (c ~ /^[\/~]/) continue
      last = c; sub(/.*\//, "", last)
      if (last ~ /^[0-9]+-[0-9]+$/) continue
      if (c ~ /[*?\[\]]/) { print "GLOB\t" FILENAME "\t" c; continue }
      if (index(c, "/") == 0) {
        # Cited bare file names with a known extension must name a real tracked
        # file (allowlist below covers generated/symbolic names).
        if (c ~ /^[A-Za-z0-9_.-]+\.(rs|c|cc|cpp|py|mjs|js|h|toml|sh|md|proto|cmake|txt|json|yml|yaml|in)$/)
          print "NAME\t" FILENAME "\t" c
        continue
      }
      print "PATH\t" FILENAME "\t" c
    }
    s = $0
    while (match(s, /\]\([^) \t]*\)/)) {
      t = substr(s, RSTART + 2, RLENGTH - 3)
      s = substr(s, RSTART + RLENGTH)
      sub(/#.*/, "", t)
      if (t == "") continue
      if (t ~ /^[\/~]/) continue        # absolute - skip; ./ and ../ resolve against the file dir
      if (t ~ /^target\//) continue                  # generated-artifact paths (llms.txt)
      if (t ~ /^https?:/ || t ~ /^mailto:/) continue
      if (t ~ /:/ || t ~ /[*?\[\]|]/) continue       # schemes and globs - never guess
      print "LINK\t" FILENAME "\t" t                # structured target: bare names count
    }
  }
' "${FILES[@]}")

if [ -n "$cands" ]; then
  while IFS=$'\t' read -r kind file cand; do
    rel=${file#"$IN"}; dir=${rel%/*}; [ "$dir" = "$rel" ] && dir=.
    # Generated/runtime/upstream territories: absent on a clean checkout by
    # design (docs/env.md build table; AGENTS.md NOTES on .opencode/node_modules
    # and the PolyOrch submodule; modukit_embed.py is codegen output). A
    # reference to these is not a liveness defect. Keep the list narrow and
    # named - every entry needs a stated reason; the self-test proves one
    # skipped-territory path stays green. `.codebuddy/` joined 2026-12-14: it is
    # gitignored host state (docs/env.md names `.codebuddy/teams/` as host-owned
    # session state), so its presence is an accident of the local host, not a
    # repo fact.
    case "$cand" in
      build/*|.opencode/*|.codebuddy/*|.serena/cache/*|PolyOrch/*|bindings/py/modukit_embed.py) continue ;;
    esac
    case "$kind" in
      GLOB)
        compgen -G "$cand" > /dev/null 2>&1 && checked=$((checked + 1))
        ;;
      PATH)
        first=${cand%%/*}
        [ -e "$first" ] || [ -e "$dir/$first" ] || continue   # top segment must exist at root or file dir - concept/field shapes skip
        checked=$((checked + 1))
        if [ ! -e "$cand" ] && [ ! -e "$dir/$cand" ]; then
          printf 'dead doc-ref: %s -> `%s` (no such path from repo root or %s)\n' "$file" "$cand" "$dir"
          missing=$((missing + 1))
        fi
        ;;
      NAME)
        case "$cand" in
          # Generated, runtime, or symbolic names: not source-tree files.
          CODEBUDDY.md|graph.json|meta.json|mise.toml|rust-toolchain.toml|modukit.rs|modukit.toml|config.toml|package-lock.json|package.json|skills-link-map.json|bundle_identity.h|request.proto|reply.proto) continue ;;
        esac
        checked=$((checked + 1))
        if ! printf '%s\n' "$tracked_names" | grep -qxF "$cand"; then
          printf 'dead doc-filename: %s -> `%s` (no tracked file with this basename)\n' "$file" "$cand"
          missing=$((missing + 1))
        fi
        ;;
      LINK)
        case "$cand" in
          */*) first=${cand%%/*}; [ -e "$first" ] || [ -e "$dir/$first" ] || continue ;;
        esac
        checked=$((checked + 1))
        if [ ! -e "$cand" ] && [ ! -e "$dir/$cand" ]; then
          printf 'dead doc-link: %s -> (%s) target missing from repo root or %s\n' "$file" "$cand" "$dir"
          missing=$((missing + 1))
        fi
        ;;
    esac
  done <<< "$cands"
fi

if [ "$missing" -gt 0 ]; then
  echo "check-doc-refs: RED ($missing dead ref(s))"
  exit 1
fi
echo "check-doc-refs: ok ($checked path candidates checked, 0 dead)"
