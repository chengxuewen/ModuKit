#!/usr/bin/env bash
# demo-external-hosts (B6, adoption-last-mile): out-of-tree Python and Node
# hosts using only an installed ModuKit prefix.
#
# Builds/installs a scratch package prefix (or uses MODUKIT_PREFIX), asserts
# the generated Python floor, JS facade and JS native bridge are installed
# under <prefix>/bindings/, builds a small dl bundle out-of-tree with the
# installed tools, copies the two example hosts out of the repository, and
# walks install/resolve/start/call/stop/uninstall with no repository imports.
# Validated on Linux/WSL in this round; Windows/macOS unverified.
#
# PASS token: `demo-external-hosts: PASS`. Auto-SKIP when cmake/node/python3
# or the PolyOrch submodule is absent.
set -uo pipefail
cd "$(dirname "$0")/.."

root="$PWD/out/external-hosts-scratch"
rm -rf "$root"
mkdir -p "$root"
log="$root/log.txt"

export PATH="$PWD/.pixi/envs/default/bin:$HOME/.pixi/bin:$PATH"
for tool in cmake node python3; do
  if ! command -v "$tool" >/dev/null 2>&1; then
    echo "demo-external-hosts: SKIP (no $tool)"
    exit 0
  fi
done
if [ ! -f PolyOrch/CMakeLists.txt ]; then
  echo "demo-external-hosts: SKIP (PolyOrch submodule absent)"
  exit 0
fi

red() {
  echo "demo-external-hosts: RED ($1)"
  [ -f "$log" ] && tail -20 "$log"
  exit 1
}

prefix="${MODUKIT_PREFIX:-}"
if [ -z "$prefix" ]; then
  prefix="$root/install"
  cmake -S . -B "$root/pkg" -G Ninja -DCMAKE_BUILD_TYPE=Debug >"$log" 2>&1 ||
    red "package configure"
  cmake --build "$root/pkg" --target modukit-core-static-build modukit-cpp-gen \
    modukit-cli-bin-build modukit-bundle-bin-build modukit-js-build >>"$log" 2>&1 ||
    red "package build (tools + JS bridge)"
  cmake --install "$root/pkg" --prefix "$prefix" >>"$log" 2>&1 || red "package install"
fi
export PATH="$prefix/bin:$PATH"

for f in bindings/py/modukit_embed.py bindings/js/modukit_embed.js \
         bindings/js/modukit_js.node; do
  [ -f "$prefix/$f" ] || red "installed prefix missing $f"
done
[ -f "$prefix/lib/libmodukit_core.so" ] || [ -f "$prefix/lib/modukit_core.dll" ] ||
  red "installed prefix missing the kernel library"
cmp -s "$prefix/bindings/py/modukit_embed.py" \
  crates/modukit-codegen/testdata/golden/modukit_embed.py ||
  red "installed Python floor differs from the generated golden"
cmp -s "$prefix/bindings/js/modukit_embed.js" \
  crates/modukit-codegen/testdata/golden/modukit_embed.js ||
  red "installed JS facade differs from the generated golden"

# Build a small dl bundle out-of-tree with the installed tools/prefix.
bundle_app="$root/app-src/demo"
"$prefix/bin/modukit" new c "$bundle_app" >>"$log" 2>&1 || red "installed modukit new c"
bundle_build="$root/app-build"
cmake -S "$bundle_app" -B "$bundle_build" -G Ninja -DCMAKE_PREFIX_PATH="$prefix" >>"$log" 2>&1 ||
  red "bundle configure"
cmake --build "$bundle_build" >>"$log" 2>&1 || red "bundle build"
manifest="$bundle_build/bundles/demo/modukit.toml"
[ -f "$manifest" ] || red "bundle manifest not produced by the pack adapter"

# Out-of-tree copies: run from directories holding only the example source.
mkdir -p "$root/out-py" "$root/out-js"
cp examples/external-py/host.py "$root/out-py/host.py"
cp examples/external-js/host.mjs "$root/out-js/host.mjs"

py_out=$(cd "$root/out-py" && env -u PYTHONPATH python3 host.py \
  --prefix "$prefix" --manifest "$manifest" --service com.example.demo 2>&1)
rc=$?
printf '%s\n' "$py_out"
[ "$rc" -eq 0 ] || red "external Python host exited $rc"
printf '%s\n' "$py_out" | grep -q "EXTERNAL-PY PASS" || red "external Python host missing PASS"

js_out=$(cd "$root/out-js" && env -u NODE_PATH node host.mjs \
  --prefix "$prefix" --manifest "$manifest" --service com.example.demo 2>&1)
rc=$?
printf '%s\n' "$js_out"
[ "$rc" -eq 0 ] || red "external Node host exited $rc"
printf '%s\n' "$js_out" | grep -q "EXTERNAL-JS PASS" || red "external Node host missing PASS"

echo "demo-external-hosts: PASS"
