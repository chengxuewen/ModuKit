#!/usr/bin/env bash
# demo-cli (adoption-closeout plan WP4 §13.4, leg fifteen): the one-command
# path from scaffold to a running composed application.
#
# Stages:
#   [0] build the public package (core static, C++ wrapper header and the five
#       operator tools) and install it into a scratch prefix (WP3 rules + B2
#       tools component).
#   [1] installed `modukit version` + `modukit doctor --prefix <scratch-prefix>`
#       (tool binary rows included).
#   [2] `modukit new c` -> configure/build (the pack adapter writes the
#       manifest) -> verify -> install into a scratch host root -> run the
#       generated host (install/resolve/start/service_call/stop/uninstall).
#   [3] `modukit new cpp` -> the same walk through ModuKit::cpp.
#   [4] `modukit new py` and `modukit new js` -> `modukit-host --ops=query`
#       boots the exe placement and shows the registered service.
#   [5] falsifiability: the ONE named lever is the generated service id in
#       src/bundle.c; corrupting it must red the host (exit non-zero, no
#       CLI-HOST PASS). Replayed inline every run; DEMO_CLI_SABOTAGE=1 applies
#       the same corruption to the MAIN C project so the whole leg reddens.
#
# PASS token: `demo-cli: PASS`. Auto-SKIP only when an instrument is absent
# (no cmake, no cargo, no python3/node, no PolyOrch submodule); a present
# toolchain that fails is RED, never a silent skip (C0).
set -uo pipefail
cd "$(dirname "$0")/.."

export PATH="$PWD/.pixi/envs/default/bin:$HOME/.pixi/bin:$PATH"
base_path="$PATH"

if ! command -v cmake >/dev/null 2>&1; then
  echo "demo-cli: SKIP (no cmake; the C/C++ bands cannot configure)"
  exit 0
fi
if ! command -v python3 >/dev/null 2>&1; then
  echo "demo-cli: SKIP (no python3; the py band has no runner to resolve)"
  exit 0
fi
if ! command -v node >/dev/null 2>&1; then
  echo "demo-cli: SKIP (no node; the js band has no runner to resolve)"
  exit 0
fi
if [ ! -f PolyOrch/CMakeLists.txt ]; then
  echo "demo-cli: SKIP (PolyOrch submodule absent; the package cannot configure)"
  exit 0
fi
if command -v pixi >/dev/null 2>&1; then
  CARGO=(pixi run cargo)
elif command -v cargo >/dev/null 2>&1; then
  CARGO=(cargo)
else
  echo "demo-cli: SKIP (no pixi and no cargo: no build toolchain on this box)"
  exit 0
fi

root="$PWD/out/cli-scratch"
rm -rf "$root"
mkdir -p "$root"
log="$root/log.txt"

red() {
  echo "demo-cli: RED ($1)"
  [ -f "$log" ] && tail -15 "$log"
  exit 1
}

# [0] tool + packer + package prefix (the WP3 install rules, not a shortcut;
# B2: all five operator tools come from the installed prefix, not target/debug).
prefix="$root/install"
cmake -S . -B "$root/pkg" -G Ninja -DCMAKE_BUILD_TYPE=Debug >"$log" 2>&1 ||
  red "package configure (cmake -S . -B out/cli-scratch/pkg)"
cmake --build "$root/pkg" --target modukit-core-static-build modukit-cpp-gen \
  modukit-cli-bin-build modukit-bundle-bin-build modukit-host-bin-build \
  modukit-run-bin-build modukit-debug-reader-bin-build modukit-js-build >>"$log" 2>&1 ||
  red "package build (libraries + tool lanes + JS bridge)"
cmake --install "$root/pkg" --prefix "$prefix" >>"$log" 2>&1 ||
  red "package install (cmake --install)"
for f in lib/libmodukit_core.a lib/cmake/ModuKit/ModuKitConfig.cmake \
         include/modukit/modukit_embed.h include/modukit/cpp/modukit_embed.hpp \
         bin/modukit bin/modukit-bundle bin/modukit-host bin/modukit-run \
         bin/modukit-debug-reader; do
  [ -e "$prefix/$f" ] || red "install tree missing $f"
done
CLI="$prefix/bin/modukit"
BUNDLE_CLI="$prefix/bin/modukit-bundle"
HOST="$prefix/bin/modukit-host"
export PATH="$prefix/bin:$PATH"
echo "[0] package prefix ready ($prefix; all five tools installed under bin)"

# [1] version + doctor. The doctor row must see the prefix it was handed.
"$CLI" version >"$root/version.txt" 2>&1 || red "modukit version"
grep -q "^modukit " "$root/version.txt" &&
  grep -q "^package ModuKit " "$root/version.txt" &&
  grep -q "^HostEmbedV1 ABI " "$root/version.txt" ||
  red "modukit version did not print the three rows"
"$CLI" doctor --prefix "$prefix" >"$root/doctor.txt" 2>&1 ||
  red "modukit doctor --prefix (a row FAILed)"
grep -q "^PASS package prefix: $prefix" "$root/doctor.txt" ||
  red "doctor did not report the package prefix it was handed"
for tool in modukit-bundle modukit-host modukit-run modukit-debug-reader; do
  grep -q "^PASS $tool: $prefix/bin/$tool" "$root/doctor.txt" ||
    red "doctor did not report the installed $tool binary"
done
echo "[1] version + doctor green"

# [2] C band: scaffold -> build/pack -> verify -> install -> run.
"$CLI" new c "$root/c-demo" >"$root/new-c.txt" 2>&1 || red "modukit new c"

# [2a] B2: the printed next block uses the actual installed prefix/tool path,
# and a missing packer fails configure clearly instead of producing an
# unpacked bundle.
grep -qF -- "-DCMAKE_PREFIX_PATH=\"$prefix\"" "$root/new-c.txt" ||
  red "modukit new c did not print the actual package prefix"
grep -qF "$prefix/bin/modukit-bundle" "$root/new-c.txt" ||
  red "modukit new c did not print the actual installed packer path"
nobin="$root/prefix-nobin"
cp -r "$prefix" "$nobin"
rm -rf "$nobin/bin"
if env -u MODUKIT_PREFIX -u CMAKE_PREFIX_PATH PATH="$base_path" \
    cmake -S "$root/c-demo" -B "$root/c-nopacker" -G Ninja \
    -DCMAKE_PREFIX_PATH="$nobin" >"$root/nopacker.log" 2>&1; then
  red "C template configured without a packer (must fail clearly)"
fi
grep -q "modukit-bundle not found" "$root/nopacker.log" ||
  red "missing-packer failure lacked the actionable modukit-bundle message"
echo "[2a] installed-tool commands + missing-packer refusal green"
if [ "${DEMO_CLI_SABOTAGE:-}" = "1" ]; then
  echo "[sabotage] DEMO_CLI_SABOTAGE=1 -> corrupting the generated service id"
  sed -i 's/#define SERVICE_ID MODUKIT_BUNDLE_ID/#define SERVICE_ID "com.example.wrong"/' \
    "$root/c-demo/src/bundle.c"
fi
cmake -S "$root/c-demo" -B "$root/c-build" -G Ninja \
  -DCMAKE_PREFIX_PATH="$prefix" >"$log" 2>&1 ||
  red "C project configure (find_package(ModuKit) + pack adapter via installed PATH)"
cmake --build "$root/c-build" >>"$log" 2>&1 || red "C project build"
[ -f "$root/c-build/bundles/c-demo/modukit.toml" ] ||
  red "the C pack adapter wrote no modukit.toml"
"$BUNDLE_CLI" verify "$root/c-build/bundles/c-demo" >>"$log" 2>&1 ||
  red "modukit-bundle verify on the C bundle"
"$BUNDLE_CLI" install --root "$root/host-root" "$root/c-build/bundles/c-demo" >>"$log" 2>&1 ||
  red "modukit-bundle install on the C bundle"
c_installed="$root/host-root/bundles/com.example.c-demo/0.1.0"
[ -f "$c_installed/modukit.toml" ] || red "C bundle not installed at $c_installed"
c_host="$("$root/c-build/c-demo-host" "$c_installed" 2>&1)"
case "$c_host" in
  *"CLI-HOST PASS"*) ;;
  *) printf '%s\n' "$c_host"; red "C host did not print CLI-HOST PASS" ;;
esac
echo "[2] C band green (scaffold -> pack -> install -> run)"

# [3] C++ band.
"$CLI" new cpp "$root/cpp-demo" >"$root/new-cpp.txt" 2>&1 || red "modukit new cpp"
cmake -S "$root/cpp-demo" -B "$root/cpp-build" -G Ninja \
  -DCMAKE_PREFIX_PATH="$prefix" >"$log" 2>&1 ||
  red "C++ project configure (ModuKit::cpp)"
cmake --build "$root/cpp-build" >>"$log" 2>&1 || red "C++ project build"
[ -f "$root/cpp-build/bundles/cpp-demo/modukit.toml" ] ||
  red "the C++ pack adapter wrote no modukit.toml"
"$BUNDLE_CLI" install --root "$root/host-root-cpp" "$root/cpp-build/bundles/cpp-demo" >>"$log" 2>&1 ||
  red "modukit-bundle install on the C++ bundle"
cpp_host="$("$root/cpp-build/cpp-demo-host" "$root/host-root-cpp/bundles/com.example.cpp-demo/0.1.0" 2>&1)"
case "$cpp_host" in
  *"CLI-HOST PASS"*) ;;
  *) printf '%s\n' "$cpp_host"; red "C++ host did not print CLI-HOST PASS" ;;
esac
echo "[3] C++ band green"

# [4] process bands: the manifest carries the bare runner name; the spawn
# gate resolves it through PATH. The installed modukit-host boots the exe
# placement and the query op shows the registered service.
host="$HOST"
"$CLI" new py "$root/py-demo" >"$root/new-py.txt" 2>&1 || red "modukit new py"
grep -qF "$prefix/bin/modukit-host" "$root/new-py.txt" ||
  red "modukit new py did not print the actual installed host path"
grep -q '^runner = "python3"' "$root/py-demo/modukit.toml" ||
  red "the py manifest carries no bare python3 runner"
py_out="$("$host" "$root/py-demo/modukit.toml" --ops="query:(service.id=com.example.py-demo)" 2>&1)"
case "$py_out" in
  *"ACTIVE bundle=com.example.py-demo"*"com.example.py-demo"*) ;;
  *) printf '%s\n' "$py_out"; red "py bundle did not boot ACTIVE with its service registered" ;;
esac
"$CLI" new js "$root/js-demo" >"$root/new-js.txt" 2>&1 || red "modukit new js"
grep -q '^runner = "node"' "$root/js-demo/modukit.toml" ||
  red "the js manifest carries no bare node runner"
js_out="$("$host" "$root/js-demo/modukit.toml" --ops="query:(service.id=com.example.js-demo)" 2>&1)"
case "$js_out" in
  *"ACTIVE bundle=com.example.js-demo"*"com.example.js-demo"*) ;;
  *) printf '%s\n' "$js_out"; red "js bundle did not boot ACTIVE with its service registered" ;;
esac
echo "[4] py + js bands green (bare runner, exe boot, service registered)"

# [5] falsifiability, replayed inline every run: the ONE lever is the
# generated service id line in src/bundle.c. Tampering it keeps the descriptor
# id (install/resolve/start stay green) and makes the host's service_call
# answer NOT_FOUND - the host must exit non-zero with no PASS line.
probe="$root/c-probe"
cp -r "$root/c-demo" "$probe"
sed -i 's/#define SERVICE_ID MODUKIT_BUNDLE_ID/#define SERVICE_ID "com.example.wrong"/' \
  "$probe/src/bundle.c"
grep -q 'SERVICE_ID "com.example.wrong"' "$probe/src/bundle.c" ||
  red "the sabotage point moved (SERVICE_ID line not found in src/bundle.c)"
cmake -S "$probe" -B "$root/c-probe-build" -G Ninja \
  -DCMAKE_PREFIX_PATH="$prefix" >>"$log" 2>&1 ||
  red "sabotage probe configure"
cmake --build "$root/c-probe-build" >>"$log" 2>&1 || red "sabotage probe build"
"$BUNDLE_CLI" install --root "$root/host-root-probe" "$root/c-probe-build/bundles/c-demo" >>"$log" 2>&1 ||
  red "sabotage probe install"
probe_out="$("$root/c-probe-build/c-demo-host" "$root/host-root-probe/bundles/com.example.c-demo/0.1.0" 2>&1)"
probe_rc=$?
if [ "$probe_rc" -eq 0 ] || printf '%s\n' "$probe_out" | grep -q "CLI-HOST PASS"; then
  printf '%s\n' "$probe_out"
  red "the sabotage run stayed GREEN - the lever is not load-bearing"
fi
case "$probe_out" in
  *"FAIL: service_call hello echoes"*) ;;
  *) printf '%s\n' "$probe_out"; red "the sabotage run died at the wrong door (want the service_call row)";;
esac
echo "[5] SABOTAGE PASS (wrong service id -> host red, exit $probe_rc)"

echo "demo-cli: PASS"
