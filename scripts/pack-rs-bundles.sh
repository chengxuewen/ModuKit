#!/usr/bin/env bash
# pack-rs-bundles.sh - the CARGO adapter of the pack family (bundle-pack-plan
# W4, R3 = A-prime): builds the shippable rs fixture copies and packs each
# directory with the ONE pack core.
#
# Reads the identity from the build config (never loads the artifact, never
# dupes a value): `[package.metadata.modukit] id` from the crate's Cargo.toml
# and the WORKSPACE package version. Test-only fixtures (provider, bad, liar)
# are excluded on purpose - they are fixtures, not distributions.
#
# usage: scripts/pack-rs-bundles.sh <bundles-dir>
set -uo pipefail
cd "$(dirname "$0")/.."

OUT="${1:?usage: pack-rs-bundles.sh <bundles-dir>}"
export PATH="$HOME/.pixi/bin:$PATH"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/build/cargo-target}"
mkdir -p "$OUT"

if command -v pixi >/dev/null 2>&1; then
  CARGO=(pixi run cargo)
elif command -v cargo >/dev/null 2>&1; then
  CARGO=(cargo)
else
  echo "pack-rs-bundles: RED (no pixi and no cargo)"
  exit 1
fi

workspace_version=$(sed -n '/^\[workspace.package\]/,/^\[/p' Cargo.toml \
  | sed -n 's/^version *= *"\([^"]*\)".*/\1/p' | head -1)
if [ -z "$workspace_version" ]; then
  echo "pack-rs-bundles: RED (no [workspace.package] version)"
  exit 1
fi

# The shippable rs fixture copies (the plan's W4 list minus test-only ones).
SHIPPABLE=(example busv2 timerv3)
failed=0
for name in "${SHIPPABLE[@]}"; do
  manifest="test-bundles/rs/$name/Cargo.toml"
  id=$(sed -n '/^\[package.metadata.modukit\]/,/^\[/p' "$manifest" \
    | sed -n 's/^id *= *"\([^"]*\)".*/\1/p' | head -1)
  if [ -z "$id" ]; then
    echo "pack-rs-bundles: $name has no [package.metadata.modukit] id"
    failed=1
    continue
  fi
  if ! "${CARGO[@]}" build -q -p "$name"; then
    echo "pack-rs-bundles: RED (cargo build -p $name)"
    failed=1
    continue
  fi
  dir="$OUT/$name"
  rm -rf "$dir"
  mkdir -p "$dir"
  if [ ! -f "$CARGO_TARGET_DIR/debug/lib$name.so" ]; then
    echo "pack-rs-bundles: RED (no $CARGO_TARGET_DIR/debug/lib$name.so)"
    failed=1
    continue
  fi
  cp "$CARGO_TARGET_DIR/debug/lib$name.so" "$dir/lib$name.so"
  if ! "${CARGO[@]}" run -q -p modukit-bundle -- pack "$dir" \
      --id "$id" --version "$workspace_version"; then
    echo "pack-rs-bundles: RED (pack $name)"
    failed=1
  fi
done

if [ "$failed" -ne 0 ]; then
  echo "pack-rs-bundles: RED"
  exit 1
fi
echo "pack-rs-bundles: PASS (${#SHIPPABLE[@]} shippable rs copies)"
