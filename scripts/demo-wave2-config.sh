#!/usr/bin/env bash
# Wave-2 config-landing leg (K4/K5, kernel-gaps-plan; the fourteenth demo leg):
# runs examples/rs/config_demo.rs, which walks BOTH config doors -
#   part 1 the bare ConfigAdmin: declare -> set -> hot topic -> NotLive
#          refusal -> persistence across an admin replacement;
#   part 2 the KERNEL path: a real installed bundle's `[config]` default seeds
#          the store -> set_config publishes `config/<bundle-id>` on the
#          kernel bus -> the value persists at `<data>/<bundle-id>/config.toml`
#          -> uninstall removes the data slot WITH the config.
# The gate is the final 'CONFIG-DEMO PASS' line. cargo legs route through
# pixi per D65. Auto-SKIP only when NO build toolchain exists at all; a
# present toolchain that fails to build or assert is RED, never a silent skip.
#
# C0 observed-RED lever: DEMO_CONFIG_SABOTAGE=1 (documented at exactly ONE
# named point in examples/rs/config_demo.rs) never attaches the kernel-bus
# subscriber, so the `config/<bundle-id>` assertion reds and no PASS line may
# print:
#   DEMO_CONFIG_SABOTAGE=1 bash scripts/demo-wave2-config.sh   # expect RED, exit 1
set -uo pipefail
cd "$(dirname "$0")/.."

# repo-internal TMPDIR (the demo legs' convention).
export TMPDIR="$(pwd)/build/tmp-scratch"
mkdir -p "$TMPDIR"

export PATH="$HOME/.pixi/bin:$PATH"
if command -v pixi >/dev/null 2>&1; then
  CARGO=(pixi run cargo)
elif command -v cargo >/dev/null 2>&1; then
  CARGO=(cargo)
else
  echo "demo-wave2-config: SKIP (no pixi and no cargo: no build toolchain on this box)"
  exit 0
fi

log=$(mktemp)
trap 'rm -f "$log"' EXIT
"${CARGO[@]}" run -q -p modukit-examples --example config_demo 2>&1 | tee "$log"
status=${PIPESTATUS[0]}
if [ "$status" -ne 0 ]; then
  echo "demo-wave2-config: RED (config_demo exited $status)"
  exit 1
fi
if ! grep -qx 'CONFIG-DEMO PASS' "$log"; then
  echo "demo-wave2-config: RED (no CONFIG-DEMO PASS line in the transcript)"
  exit 1
fi
echo "demo-wave2-config: PASS"
