#!/usr/bin/env bash
# Status budget gate: .agents/memorys/status.md must stay under 8000 bytes.
# --self-test plants a 9000-byte fixture (red) and a small fixture (green) (C0).
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]:-$0}")/.." && pwd)"
LIMIT=8000

check_root() {
  local root="$1"
  local path="$root/.agents/memorys/status.md"
  local bytes
  if [ ! -f "$path" ]; then
    echo "STATUS-SIZE ✗ missing $path"
    return 1
  fi
  bytes=$(wc -c < "$path" | tr -d ' ')
  if [ "$bytes" -ge "$LIMIT" ]; then
    echo "STATUS-SIZE ✗ status.md ${bytes} bytes >= ${LIMIT}"
    return 1
  fi
  echo "STATUS-SIZE ✓ status.md ${bytes} bytes (< ${LIMIT})"
  return 0
}

if [ "${1:-}" = "--self-test" ]; then
  tmp=$(mktemp -d)
  trap 'rm -rf "$tmp"' EXIT
  mkdir -p "$tmp/.agents/memorys"
  python3 - "$tmp/.agents/memorys/status.md" <<'PY'
import sys
with open(sys.argv[1], "w", encoding="utf-8") as handle:
    handle.write("x" * 9000)
PY
  if check_root "$tmp" >/dev/null; then
    echo "STATUS-SIZE ✗ self-test: 9000-byte fixture did not red"
    exit 1
  fi
  printf '# small\n' > "$tmp/.agents/memorys/status.md"
  if ! check_root "$tmp" >/dev/null; then
    echo "STATUS-SIZE ✗ self-test: small fixture did not green"
    exit 1
  fi
  echo "STATUS-SIZE ✓ self-test (9000-byte red, small green)"
  exit 0
fi

check_root "$ROOT"
