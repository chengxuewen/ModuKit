#!/usr/bin/env bash
# demo-wrap-cpp (adoption-followups B1): wrap an EXISTING C library (cJSON,
# MIT, pinned in examples/wrap-cpp-library/NOTICE) behind a C++ adapter
# bundle and C++ host using the installed ModuKit::cpp package component.
#
# Stages:
#   [0] package prefix (core + cpp component) and out-of-tree example build
#       through find_package(ModuKit COMPONENTS core cpp).
#   [1] verify (checklist + descriptor agreement) and install into a scratch
#       host root.
#   [2] run the C++ example host: install -> resolve -> start -> service_call
#       ("summarize" must answer the cJSON summary) -> stop -> uninstall.
#   [3] falsifiability: the ONE lever is the packed artifact's bytes - flip
#       one byte in a COPY of the bundle; `modukit-bundle verify` must red on
#       the checklist and `install` must refuse the tampered member. Replayed
#       inline every run; DEMO_WRAP_CPP_SABOTAGE=1 tampers the MAIN bundle so
#       the whole leg reddens.
#
# PASS token: `demo-wrap-cpp: PASS`. Auto-SKIP only when an instrument is
# absent (no cmake, no cargo/pixi, no PolyOrch submodule); a present
# toolchain that fails is RED (C0).
set -uo pipefail
cd "$(dirname "$0")/.."

export PATH="$PWD/.pixi/envs/default/bin:$HOME/.pixi/bin:$PATH"

if ! command -v cmake >/dev/null 2>&1; then
  echo "demo-wrap-cpp: SKIP (no cmake; the example cannot configure)"
  exit 0
fi
if [ ! -f PolyOrch/CMakeLists.txt ]; then
  echo "demo-wrap-cpp: SKIP (PolyOrch submodule absent; the package cannot configure)"
  exit 0
fi
if command -v pixi >/dev/null 2>&1; then
  CARGO=(pixi run cargo)
elif command -v cargo >/dev/null 2>&1; then
  CARGO=(cargo)
else
  echo "demo-wrap-cpp: SKIP (no pixi and no cargo: no build toolchain on this box)"
  exit 0
fi

root="$PWD/out/wrap-cpp-scratch"
rm -rf out/wrap-cpp-scratch
mkdir -p "$root"
log="$root/log.txt"

red() {
  echo "demo-wrap-cpp: RED ($1)"
  [ -f "$log" ] && tail -15 "$log"
  exit 1
}

prefix="${MODUKIT_PREFIX:-}"
if [ -z "$prefix" ]; then
  prefix="$root/install"
  cmake -S . -B "$root/pkg" -G Ninja -DCMAKE_BUILD_TYPE=Debug >"$log" 2>&1 ||
    red "package configure"
  cmake --build "$root/pkg" --target modukit-core-static-build modukit-cpp-gen \
    modukit-bundle-bin-build >>"$log" 2>&1 || red "package build"
  cmake --install "$root/pkg" --prefix "$prefix" >>"$log" 2>&1 ||
    red "package install"
fi
export PATH="$prefix/bin:$PATH"
BUNDLE_CLI="$prefix/bin/modukit-bundle"
[ -x "$BUNDLE_CLI" ] || red "installed modukit-bundle missing at $BUNDLE_CLI"
[ -f "$prefix/lib/cmake/ModuKit/ModuKitConfig.cmake" ] ||
  red "the installed package carries no ModuKitConfig.cmake"
[ -f "$prefix/include/modukit/cpp/modukit_embed.hpp" ] ||
  red "the installed package carries no C++ wrapper header"

cmake -S examples/wrap-cpp-library -B "$root/build" -G Ninja \
  -DCMAKE_PREFIX_PATH="$prefix" -DMODUKIT_BUNDLE_CLI="$BUNDLE_CLI" >"$log" 2>&1 ||
  red "example configure (find_package(ModuKit) + pack adapter)"
cmake --build "$root/build" >>"$log" 2>&1 || red "example build"
bundle="$root/build/bundles/wrap-cjson-cpp"
[ -f "$bundle/modukit.toml" ] || red "the pack adapter wrote no modukit.toml"
echo "[0] package prefix + C++ example build green"

# The ONE sabotage point (named): the packed artifact's bytes.
if [ "${DEMO_WRAP_CPP_SABOTAGE:-}" = "1" ]; then
  echo "[sabotage] DEMO_WRAP_CPP_SABOTAGE=1 -> flipping one byte of the packed artifact"
  printf 'X' | dd of="$bundle/libwrap-cjson-cpp.so" bs=1 seek=64 conv=notrunc status=none
fi

# [1] verify (byte checklist + descriptor agreement), then install.
"$BUNDLE_CLI" verify "$bundle" >>"$log" 2>&1 || red "modukit-bundle verify on the packed bundle"
"$BUNDLE_CLI" install --root "$root/host-root" "$bundle" >>"$log" 2>&1 ||
  red "modukit-bundle install on the packed bundle"
installed="$root/host-root/bundles/com.example.modukit.wrap-cjson-cpp/0.1.0"
[ -f "$installed/modukit.toml" ] || red "the bundle is not installed at $installed"
echo "[1] verify + install green"

# [2] run the C++ host; the proof is cJSON's real output through ModuKit::cpp.
host_out="$("$root/build/wrap-cpp-host" "$installed" 2>&1)"
rc=$?
case "$host_out" in
  *"WRAP-CPP-HOST PASS"*) ;;
  *) printf '%s\n' "$host_out"; red "the C++ wrapped-library host did not print WRAP-CPP-HOST PASS (rc=$rc)" ;;
esac
case "$host_out" in
  *'library output: {"keys":3,"sum":6}'*) ;;
  *) printf '%s\n' "$host_out"; red "the library output line is missing or differs" ;;
esac
echo "[2] wrap-cpp host green ($(printf '%s\n' "$host_out" | grep -c '^ok:')) assertions)"

# [3] falsifiability, replayed inline every run: flip one byte in a COPY and
# require both doors to refuse it (checklist red, install red).
probe="$root/bundle-tampered"
rm -rf "$root/bundle-tampered"
cp -r "$bundle" "$probe"
printf 'X' | dd of="$probe/libwrap-cjson-cpp.so" bs=1 seek=64 conv=notrunc status=none
if cmp -s "$bundle/libwrap-cjson-cpp.so" "$probe/libwrap-cjson-cpp.so"; then
  red "the tamper did not change the artifact"
fi
if "$BUNDLE_CLI" verify "$probe" >"$root/verify-tampered.txt" 2>&1; then
  cat "$root/verify-tampered.txt"
  red "verify stayed GREEN on a tampered member - the checklist is not load-bearing"
fi
if "$BUNDLE_CLI" install --root "$root/host-root-tampered" "$probe" >"$root/install-tampered.txt" 2>&1; then
  cat "$root/install-tampered.txt"
  red "install stayed GREEN on a tampered member - the install gate is not load-bearing"
fi
echo "[3] SABOTAGE PASS (tampered byte -> verify red + install red)"

echo "demo-wrap-cpp: PASS"
