#!/usr/bin/env bash
# report-2d.sh -- read-only mechanical evidence table for the repo-audit 2D
# eight-asset governance inventory (SKILL.md 2D): skills, rules, constraints,
# config, scripts, MCP, roles, teams. Runs one existing gate per asset and
# prints PASS/FAIL; exits non-zero when any gate fails.
#
# Reporter exception (opencode-v2 governance T4.6): this script is read-only
# and has no planted-red self-test of its own; scripts/tests/test_report_2d.py
# injects a failing gate through REPORT_2D_GATES.
#   REPORT_2D_ROOT   optional working root (default: repo root)
#   REPORT_2D_GATES  optional TSV override file, one "<asset>\t<command>" line
set -u
SELF_DIR="$(cd "$(dirname "${BASH_SOURCE[0]:-$0}")" && pwd)"
DEFAULT_ROOT="$(cd "$SELF_DIR/../.." && pwd)"
ROOT="${REPORT_2D_ROOT:-$DEFAULT_ROOT}"
cd "$ROOT" || exit 2

ASSETS=(skills rules constraints config scripts mcp roles teams)

default_gate() {
  case "$1" in
    skills) echo "python3 scripts/agents/skill-lint.py" ;;
    rules) echo "python3 scripts/agents/rules-lint.py" ;;
    constraints) echo "python3 scripts/agents/constraints-index.py check" ;;
    config) echo "python3 scripts/agents/agents-cli.py check" ;;
    scripts) echo "python3 scripts/agents/scripts-lint.py" ;;
    mcp) echo "python3 scripts/gate-mcp.py" ;;
    roles) echo "python3 scripts/agents/agent-lint.py" ;;
    teams) echo "python3 scripts/agents/check-quotas.py" ;;
  esac
}

declare -A OVERRIDE=()
if [ -n "${REPORT_2D_GATES:-}" ] && [ -f "$REPORT_2D_GATES" ]; then
  while IFS=$'\t' read -r asset cmd; do
    [ -z "$asset" ] && continue
    case "$asset" in \#*) continue ;; esac
    OVERRIDE["$asset"]="$cmd"
  done < "$REPORT_2D_GATES"
fi

printf '| %-12s | %-6s | %s |\n' "Asset" "Result" "Mechanical evidence (gate)"
printf '|--------------|--------|----------------------------------------|\n'
fail=0
for asset in "${ASSETS[@]}"; do
  if [ -n "${REPORT_2D_GATES:-}" ] && [ -f "${REPORT_2D_GATES:-}" ] \
     && [ "${OVERRIDE[$asset]+x}" = "x" ]; then
    cmd="${OVERRIDE[$asset]}"
  else
    cmd="$(default_gate "$asset")"
  fi
  if bash -c "$cmd" >/dev/null 2>&1; then
    result=PASS
  else
    result=FAIL
    fail=1
  fi
  printf '| %-12s | %-6s | %s |\n' "$asset" "$result" "$cmd"
done
exit "$fail"
