#!/usr/bin/env bash
# demo-wrap-c (WP6 Slice A, adoption-closeout plan §14.1): wrap an EXISTING C
# library (cJSON, MIT, pinned in examples/wrap-c-library/NOTICE) as a bundle.
#
# Stages:
#   [0] tool + package prefix (the WP3 install rules, `--component core`),
#       then build the example OUT OF TREE through find_package(ModuKit).
#   [1] verify (checklist + descriptor id/version) and install into a scratch
#       host root.
#   [2] run the example host: install -> resolve -> start -> service_call
#       ("summarize" must answer the cJSON summary) -> stop -> uninstall.
#   [3] falsifiability: the ONE lever is the packed artifact's bytes - flip
#       one byte in a COPY of the bundle; `modukit-bundle verify` must red on
#       the checklist and `install` must refuse the tampered member. Replayed
#       inline every run; DEMO_WRAP_C_SABOTAGE=1 tampers the MAIN bundle so
#       the whole leg reddens.
#
# PASS token: `demo-wrap-c: PASS`. Auto-SKIP only when an instrument is
# absent (no cmake, no cargo/pixi, no PolyOrch submodule); a present
# toolchain that fails is RED (C0).
set -uo pipefail
cd "$(dirname "$0")/.."

export PATH="$PWD/.pixi/envs/default/bin:$HOME/.pixi/bin:$PATH"

if ! command -v cmake >/dev/null 2>&1; then
  echo "demo-wrap-c: SKIP (no cmake; the example cannot configure)"
  exit 0
fi
if [ ! -f PolyOrch/CMakeLists.txt ]; then
  echo "demo-wrap-c: SKIP (PolyOrch submodule absent; the package cannot configure)"
  exit 0
fi
if command -v pixi >/dev/null 2>&1; then
  CARGO=(pixi run cargo)
elif command -v cargo >/dev/null 2>&1; then
  CARGO=(cargo)
else
  echo "demo-wrap-c: SKIP (no pixi and no cargo: no build toolchain on this box)"
  exit 0
fi

root="$PWD/out/wrap-c-scratch"
rm -rf out/wrap-c-scratch
mkdir -p "$root"
log="$root/log.txt"

red() {
  echo "demo-wrap-c: RED ($1)"
  [ -f "$log" ] && tail -15 "$log"
  exit 1
}

# [0] tool + package prefix + out-of-tree build.
"${CARGO[@]}" build -p modukit-bundle >"$log" 2>&1 || red "cargo build -p modukit-bundle"
BUNDLE_CLI=""
for dir in "$PWD/target/debug" "$PWD/build/cargo-target/debug"; do
  if [ -z "$BUNDLE_CLI" ] && [ -x "$dir/modukit-bundle" ]; then BUNDLE_CLI="$dir/modukit-bundle"; fi
done
[ -n "$BUNDLE_CLI" ] || red "no modukit-bundle binary after a green build"

prefix="$root/install"
cmake -S . -B "$root/pkg" -G Ninja -DCMAKE_BUILD_TYPE=Debug >"$log" 2>&1 ||
  red "package configure"
cmake --build "$root/pkg" --target modukit-core-static-build >>"$log" 2>&1 ||
  red "package build (modukit-core-static-build)"
cmake --install "$root/pkg" --prefix "$prefix" --component core >>"$log" 2>&1 ||
  red "package install (--component core)"
[ -e "$prefix/lib/cmake/ModuKit/ModuKitConfig.cmake" ] ||
  red "the installed package carries no ModuKitConfig.cmake"

cmake -S examples/wrap-c-library -B "$root/build" -G Ninja \
  -DCMAKE_PREFIX_PATH="$prefix" -DMODUKIT_BUNDLE_CLI="$BUNDLE_CLI" >"$log" 2>&1 ||
  red "example configure (find_package(ModuKit) + pack adapter)"
cmake --build "$root/build" >>"$log" 2>&1 || red "example build"
bundle="$root/build/bundles/wrap-cjson"
[ -f "$bundle/modukit.toml" ] || red "the pack adapter wrote no modukit.toml"
echo "[0] package prefix + example build green"

# The ONE sabotage point (named): the packed artifact's bytes.
if [ "${DEMO_WRAP_C_SABOTAGE:-}" = "1" ]; then
  echo "[sabotage] DEMO_WRAP_C_SABOTAGE=1 -> flipping one byte of the packed artifact"
  printf 'X' | dd of="$bundle/libwrap-cjson.so" bs=1 seek=64 conv=notrunc status=none
fi

# [1] verify (byte checklist + descriptor agreement), then install.
"$BUNDLE_CLI" verify "$bundle" >>"$log" 2>&1 || red "modukit-bundle verify on the packed bundle"
"$BUNDLE_CLI" install --root "$root/host-root" "$bundle" >>"$log" 2>&1 ||
  red "modukit-bundle install on the packed bundle"
installed="$root/host-root/bundles/com.example.modukit.wrap-cjson/0.1.0"
[ -f "$installed/modukit.toml" ] || red "the bundle is not installed at $installed"
echo "[1] verify + install green"

# [2] run the example host; the proof is cJSON's real output.
host_out="$("$root/build/wrap-c-host" "$installed" 2>&1)"
case "$host_out" in
  *"WRAP-C-HOST PASS"*) ;;
  *) printf '%s\n' "$host_out"; red "the wrapped-library host did not print WRAP-C-HOST PASS" ;;
esac
case "$host_out" in
  *'library output: {"keys":3,"sum":6}'*) ;;
  *) printf '%s\n' "$host_out"; red "the library output line is missing or differs" ;;
esac
echo "[2] wrap-c host green ($(printf '%s\n' "$host_out" | grep -c '^ok:')) assertions)"

# [3] falsifiability, replayed inline every run: flip one byte in a COPY and
# require both doors to refuse it (checklist red, install red).
probe="$root/bundle-tampered"
rm -rf "$root/bundle-tampered"
cp -r "$bundle" "$probe"
printf 'X' | dd of="$probe/libwrap-cjson.so" bs=1 seek=64 conv=notrunc status=none
if cmp -s "$bundle/libwrap-cjson.so" "$probe/libwrap-cjson.so"; then
  red "the tamper did not change the artifact"
fi
if "$BUNDLE_CLI" verify "$probe" >"$root/verify-tampered.txt" 2>&1; then
  cat "$root/verify-tampered.txt"
  red "verify stayed GREEN on a tampered member - the checklist is not load-bearing"
fi
if "$BUNDLE_CLI" install --root "$root/host-root-tampered" "$probe" >"$root/install-tampered.txt" 2>&1; then
  cat "$root/install-tampered.txt"
  red "install stayed GREEN on a tampered member - the installer hash gate is not load-bearing"
fi
grep -qi "checklist\|sha256\|mismatch" "$root/verify-tampered.txt" "$root/install-tampered.txt" ||
  red "the tamper refusal did not name the checklist/hash door"
echo "[3] SABOTAGE PASS (tampered byte -> verify red + install red)"

echo "demo-wrap-c: PASS"
