#!/usr/bin/env bash
# check-entry.sh -- the front door contract (modukit.sh) cannot silently drift.
#
# WHAT IT CHECKS
#   1. Exit codes owned by modukit.sh: -h -> 0, --help -> 0, no args -> 2.
#   2. pixi missing -> 127 (refuse, never fall through to a bare task run). Probed in a
#      stripped environment; SKIPped loudly when pixi is resolvable there.
#   3. Every task the USAGE text promises is a real task in pixi.toml. The front door
#      names tasks in prose, so a rename would otherwise turn the usage block into a
#      list of lies that nothing reads.
#
# WHY
#   modukit.sh is deliberately a pure passthrough with no command table; pixi.toml is the
#   single source of task names. That design is only safe if something checks the prose
#   against the source.
#
# SELF-TEST FIRST (C0): a stub door with the wrong no-args code and a usage block naming a
# ghost task is observed red; the corrected stub is green. Repo files are never touched.
set -uo pipefail
SELF=$(realpath "$0")
cd "$(dirname "$0")/.." || exit 2

ROOT="${ENTRY_ROOT:-$PWD}"
fail=0
seen=0

chk() {  # chk <label> <expected> <actual>
  seen=$((seen + 1))
  if [ "$2" = "$3" ]; then
    echo "check-entry: ok $1 (=$3)"
  else
    echo "check-entry: FAIL $1 expected=$2 actual=$3"
    fail=1
  fi
}

check_codes() {
  local door="$ROOT/modukit.sh"
  if [ ! -x "$door" ] && [ ! -f "$door" ]; then
    echo "check-entry: FAIL no modukit.sh under $ROOT"
    fail=1
    return
  fi
  bash "$door" -h >/dev/null 2>&1; chk "-h" 0 $?
  bash "$door" --help >/dev/null 2>&1; chk "--help" 0 $?
  bash "$door" >/dev/null 2>&1; chk "no-args" 2 $?
  # pixi missing must refuse. Force it by stripping PATH and HOME for this one call.
  if env -i PATH=/usr/bin:/bin HOME=/nonexistent sh -c 'command -v pixi' >/dev/null 2>&1; then
    echo "check-entry: skip pixi-missing-127 (pixi resolvable on a stripped PATH)"
  else
    env -i PATH=/usr/bin:/bin HOME=/nonexistent bash "$door" ci >/dev/null 2>&1
    chk "pixi-missing-127" 127 $?
  fi
}

check_usage_tasks() {
  local toml="$ROOT/pixi.toml" door="$ROOT/modukit.sh" name promised declared
  if [ ! -f "$toml" ]; then
    echo "check-entry: FAIL no pixi.toml under $ROOT"
    fail=1
    return
  fi
  promised=$(grep -oE '^ +\./modukit\.sh +[a-z][a-z0-9-]*' "$door" 2>/dev/null \
    | awk '{print $2}' | sort -u)
  if [ -z "$promised" ]; then
    echo "check-entry: FAIL modukit.sh USAGE names no task"
    fail=1
    return
  fi
  declared=$(awk '
    /^\[/ { in_tasks = ($0 ~ /tasks\]$/); next }
    in_tasks && /^[a-zA-Z0-9_-]+[ \t]*=/ { sub(/[ \t]*=.*$/,""); print }
  ' "$toml" | sort -u)
  while IFS= read -r name; do
    [ -n "$name" ] || continue
    if ! printf '%s\n' "$declared" | grep -qx -- "$name"; then
      echo "check-entry: FAIL USAGE promises task '$name', absent from pixi.toml"
      fail=1
    fi
  done <<< "$promised"
}

run_checks() {
  check_codes
  check_usage_tasks
}

if [ "${1:-}" = "--self-test" ]; then
  s=$(mktemp -d)
  trap 'rm -rf "$s"' EXIT
  # The stub doors are HERMETIC: they never exec a real task. A fixture that wrote its
  # "usage" lines as bare commands once launched the real gate from the repo root, so the
  # promised-task text lives inside a quoted string and every branch exits or refuses.
  # Wrong door: no-args exits 0 and the usage block names a task the toml lacks.
  cat > "$s/modukit.sh" <<'DOOR'
#!/usr/bin/env bash
USAGE='
  ./modukit.sh ci          the gate
  ./modukit.sh ghost-task  a task the toml lacks'
case "${1-}" in
  '') echo "$USAGE"; exit 0 ;;
  -h|--help) echo "$USAGE"; exit 0 ;;
esac
command -v pixi >/dev/null 2>&1 || exit 127
echo "stub would run: pixi run $*"
DOOR
  cat > "$s/pixi.toml" <<'TOML'
[feature.tools.tasks]
ci = "bash scripts/check.sh"
TOML
  if ENTRY_ROOT="$s" bash "$SELF" >/dev/null 2>&1; then
    echo "self-test FAIL (check-entry.sh): wrong no-args code / ghost task NOT caught"
    exit 1
  fi
  # Correct door: right code, and the promised task exists.
  cat > "$s/modukit.sh" <<'DOOR'
#!/usr/bin/env bash
USAGE='
  ./modukit.sh ci  the gate'
case "${1-}" in
  '') echo "$USAGE"; exit 2 ;;
  -h|--help) echo "$USAGE"; exit 0 ;;
esac
command -v pixi >/dev/null 2>&1 || exit 127
echo "stub would run: pixi run $*"
DOOR
  if ! ENTRY_ROOT="$s" bash "$SELF" >/dev/null 2>&1; then
    echo "self-test FAIL (check-entry.sh): corrected door did not green"
    ENTRY_ROOT="$s" bash "$SELF"
    exit 1
  fi
  echo "self-test OK (check-entry.sh): exit-code drift red, ghost task red, corrected green"
  exit 0
fi

run_checks

if [ "$fail" -eq 0 ]; then
  echo "check-entry: ok ($seen exit-code probe(s); every promised task exists in pixi.toml)"
fi
exit "$fail"
