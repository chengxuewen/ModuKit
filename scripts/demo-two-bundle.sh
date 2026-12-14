#!/usr/bin/env bash
# demo-two-bundle (WP6 Slice C, adoption-closeout plan §14.3): compose the
# Slice A bundle (provider, cJSON) with a small C consumer that REQUIRES its
# service, and prove the dependency order.
#
# Stages:
#   [0] package prefix + the out-of-tree build (both bundles pack).
#   [1] order proof: install the consumer FIRST -> resolve refused, parks
#       RESOLVED -> manual start refused -> install/start the provider ->
#       the consumer is ACTIVE on the provider's start RETURN -> BOTH
#       services answer on the wire (the consumer by its own id, D113).
#   [2] falsifiability: the ONE lever omits the provider - the consumer must
#       stay RESOLVED and the host must print the sabotage marker and exit
#       non-zero. Replayed inline every run; DEMO_TWO_BUNDLE_SABOTAGE=1 puts
#       the lever in the MAIN run so the whole leg reddens.
#
# PASS token: `demo-two-bundle: PASS`. Auto-SKIP only when an instrument is
# absent; a present toolchain that fails is RED (C0).
set -uo pipefail
cd "$(dirname "$0")/.."

export PATH="$PWD/.pixi/envs/default/bin:$HOME/.pixi/bin:$PATH"

if ! command -v cmake >/dev/null 2>&1; then
  echo "demo-two-bundle: SKIP (no cmake; the app cannot configure)"
  exit 0
fi
if [ ! -f PolyOrch/CMakeLists.txt ]; then
  echo "demo-two-bundle: SKIP (PolyOrch submodule absent; the package cannot configure)"
  exit 0
fi
if command -v pixi >/dev/null 2>&1; then
  CARGO=(pixi run cargo)
elif command -v cargo >/dev/null 2>&1; then
  CARGO=(cargo)
else
  echo "demo-two-bundle: SKIP (no pixi and no cargo: no build toolchain on this box)"
  exit 0
fi

root="$PWD/out/two-bundle-scratch"
rm -rf out/two-bundle-scratch
mkdir -p "$root"
log="$root/log.txt"

red() {
  echo "demo-two-bundle: RED ($1)"
  [ -f "$log" ] && tail -15 "$log"
  exit 1
}

# [0] tool + package prefix + the two packed bundles.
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

cmake -S examples/two-bundle-app -B "$root/build" -G Ninja \
  -DCMAKE_PREFIX_PATH="$prefix" -DMODUKIT_BUNDLE_CLI="$BUNDLE_CLI" >"$log" 2>&1 ||
  red "app configure (find_package(ModuKit) + pack adapter)"
cmake --build "$root/build" >>"$log" 2>&1 || red "app build"
provider="$root/build/bundles/wrap-cjson"
consumer="$root/build/bundles/two-bundle-consumer"
[ -f "$provider/modukit.toml" ] || red "the provider bundle carries no modukit.toml"
[ -f "$consumer/modukit.toml" ] || red "the consumer bundle carries no modukit.toml"
echo "[0] package prefix + provider/consumer bundles green"

# [1] the order proof (the lever, when set, rides the MAIN run).
main_out="$("$root/build/two-bundle-host" "$provider" "$consumer" 2>&1)"
main_rc=$?
case "$main_out" in
  *"TWO-BUNDLE PASS"*) ;;
  *) printf '%s\n' "$main_out"; red "the composition host did not print TWO-BUNDLE PASS" ;;
esac
case "$main_out" in
  *"ok:   consumer ACTIVE on the provider start return"*) ;;
  *) printf '%s\n' "$main_out"; red "the advancement assertion line is missing" ;;
esac
case "$main_out" in
  *"ok:   consumer service answers by its own id"*) ;;
  *) printf '%s\n' "$main_out"; red "the consumer's own service did not answer by id" ;;
esac
echo "[1] order proof green (consumer Resolved first, ACTIVE on the provider start return)"

# [2] falsifiability, replayed inline every run: omit the provider and the
# consumer must stay RESOLVED - the host prints the marker and exits 1.
DEMO_TWO_BUNDLE_SABOTAGE=1 "$root/build/two-bundle-host" "$provider" "$consumer" \
  >"$root/sabotage.txt" 2>&1
sab_rc=$?
if [ "$sab_rc" -eq 0 ] || grep -q "TWO-BUNDLE PASS" "$root/sabotage.txt"; then
  cat "$root/sabotage.txt"
  red "the sabotage run stayed GREEN - omitting the provider is not load-bearing"
fi
grep -q "TWO-BUNDLE SABOTAGE PASS (provider omitted -> consumer stays RESOLVED" \
  "$root/sabotage.txt" ||
  { cat "$root/sabotage.txt"; red "the sabotage run died at the wrong door"; }
echo "[2] SABOTAGE PASS (provider omitted -> consumer stays RESOLVED, host exit $sab_rc)"

echo "demo-two-bundle: PASS"
