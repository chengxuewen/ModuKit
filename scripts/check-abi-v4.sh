#!/usr/bin/env bash
# leg: abi-v4-door (D1/H1): the declared-major-4 handshake through the REAL
# dl door + the exe cross column, both driven by the ctxv4 fixture. The two
# tests print ABI-V4-DOOR PASS / ABI-V4-CROSS PASS only after the fixture
# built and the context walk held - this leg greps both markers, so a
# fixture build failure or a skip can never count as acceptance (C0).
set -uo pipefail
cd "$(dirname "$0")/.."

export PATH="$HOME/.pixi/bin:$PATH"
if command -v pixi >/dev/null 2>&1; then
  CARGO=(pixi run cargo)
elif command -v cargo >/dev/null 2>&1; then
  CARGO=(cargo)
else
  echo "check-abi-v4: RED (no pixi and no cargo: the v4 door acceptance needs a toolchain)"
  exit 1
fi

log=$(mktemp)
trap 'rm -f "$log"' EXIT
unset MODUKIT_SKIP_DLOPEN
export MODUKIT_REQUIRE_V4_FIXTURE=1
"${CARGO[@]}" test -p modukit-core --test abi_v4_door --test abi_v4_cross -- --nocapture 2>&1 |
  tee "$log"
status=${PIPESTATUS[0]}
if [ "$status" -ne 0 ]; then
  echo "check-abi-v4: RED (suite exited $status)"
  exit 1
fi
if ! grep -qx 'ABI-V4-DOOR PASS' "$log" || ! grep -qx 'ABI-V4-CROSS PASS' "$log"; then
  echo "check-abi-v4: RED (PASS marker missing - fixture build skipped or test absent)"
  exit 1
fi
echo "check-abi-v4: PASS"
