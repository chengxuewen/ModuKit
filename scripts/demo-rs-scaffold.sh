#!/usr/bin/env bash
# demo-rs-scaffold (B6, adoption-last-mile): `modukit new rs` author path.
#
# Clean scratch dir: scaffold a self-contained Rust cdylib project, build it
# with cargo, pack with the installed modukit-bundle (legacy dl flag mode),
# verify, install into a scratch host root, build the generated C host against
# the installed package prefix, and run install/resolve/start/service_call/
# stop/uninstall. The sabotage probe corrupts SERVICE_ID and must red the host.
#
# PASS token: `demo-rs-scaffold: PASS`. Auto-SKIP only when cmake/cargo/python3
# or the PolyOrch submodule is absent.
set -uo pipefail
cd "$(dirname "$0")/.."

root="$PWD/out/rs-scaffold-scratch"
rm -rf "$root"
mkdir -p "$root"
log="$root/log.txt"

if ! command -v cmake >/dev/null 2>&1 && [ ! -x "$PWD/.pixi/envs/default/bin/cmake" ]; then
  echo "demo-rs-scaffold: SKIP (no cmake)"
  exit 0
fi
export PATH="$PWD/.pixi/envs/default/bin:$HOME/.pixi/bin:$PATH"
if ! command -v cargo >/dev/null 2>&1; then
  echo "demo-rs-scaffold: SKIP (no cargo)"
  exit 0
fi
if [ ! -f PolyOrch/CMakeLists.txt ]; then
  echo "demo-rs-scaffold: SKIP (PolyOrch submodule absent)"
  exit 0
fi

red() {
  echo "demo-rs-scaffold: RED ($1)"
  [ -f "$log" ] && tail -20 "$log"
  exit 1
}

prefix="${MODUKIT_PREFIX:-}"
if [ -z "$prefix" ]; then
  prefix="$root/install"
  cmake -S . -B "$root/pkg" -G Ninja -DCMAKE_BUILD_TYPE=Debug >"$log" 2>&1 ||
    red "package configure"
  cmake --build "$root/pkg" --target modukit-core-static-build modukit-cpp-gen \
    modukit-cli-bin-build modukit-bundle-bin-build >>"$log" 2>&1 || red "package build"
  cmake --install "$root/pkg" --prefix "$prefix" >>"$log" 2>&1 || red "package install"
fi
export PATH="$prefix/bin:$PATH"
CLI="$prefix/bin/modukit"
BUNDLE="$prefix/bin/modukit-bundle"
for tool in "$CLI" "$BUNDLE"; do
  [ -x "$tool" ] || red "installed tool missing: $tool"
done

app="$root/rs-app"
"$CLI" new rs "$app" >"$root/new.txt" 2>&1 || { cat "$root/new.txt"; red "modukit new rs"; }
grep -q "cd .*cargo build --release" "$root/new.txt" ||
  { cat "$root/new.txt"; red "modukit new rs did not print the cargo build command"; }
grep -q "modukit-bundle.*pack" "$root/new.txt" || red "modukit new rs did not print the pack command"
id="com.example.rs-app"
lib="librs_app.so"

build_bundle() { # <src-dir> <bundle-dir>
  local src="$1" bdir="$2"
  (cd "$src" && cargo build --release) >>"$log" 2>&1 || red "cargo build --release in $src"
  mkdir -p "$bdir"
  local built="$src/target/release/$lib"
  [ -f "$built" ] || built="$src/target/release/rs_app.dll"
  [ -f "$built" ] || red "cdylib artifact not found under $src/target/release"
  cp "$built" "$bdir/$(basename "$built")"
  local artifact
  artifact="$(basename "$built")"
  "$BUNDLE" pack "$bdir" --id "$id" --version 0.1.0 --artifact "$artifact" >>"$log" 2>&1 ||
    red "pack Rust bundle"
  "$BUNDLE" verify "$bdir" >>"$log" 2>&1 || red "verify Rust bundle"
}

build_bundle "$app" "$app/bundle"
"$BUNDLE" install --root "$root/host" "$app/bundle" >>"$log" 2>&1 || red "install Rust bundle"
cmake -S "$app" -B "$root/build-host" -G Ninja -DCMAKE_PREFIX_PATH="$prefix" >>"$log" 2>&1 ||
  red "host configure"
cmake --build "$root/build-host" >>"$log" 2>&1 || red "host build"
host_out=$("$root/build-host/rs-app-host" "$root/host/bundles/$id/0.1.0" 2>&1)
rc=$?
printf '%s\n' "$host_out"
[ "$rc" -eq 0 ] || red "Rust host exited $rc"
case "$host_out" in
  *"CLI-HOST PASS"*) ;;
  *) red "Rust host did not print CLI-HOST PASS" ;;
esac

# Sabotage lever: corrupt SERVICE_ID in a copy; the host must red at service_call.
probe="$root/rs-probe"
cp -r "$app" "$probe"
rm -rf "$probe/target" "$probe/bundle" "$probe/build-host"
python3 - "$probe/src/lib.rs" "$id" <<'PY'
import pathlib
import sys
path = pathlib.Path(sys.argv[1])
old = f'const SERVICE_ID: &CStr = c"{sys.argv[2]}";'
assert old in path.read_text(), "sabotage point moved (SERVICE_ID line)"
path.write_text(path.read_text().replace(old, 'const SERVICE_ID: &CStr = c"com.example.wrong";', 1))
PY
[ $? -eq 0 ] || red "sabotage rewrite failed"
build_bundle "$probe" "$probe/bundle"
"$BUNDLE" install --root "$root/host-probe" "$probe/bundle" >>"$log" 2>&1 ||
  red "install sabotage probe"
cmake -S "$probe" -B "$root/build-probe-host" -G Ninja -DCMAKE_PREFIX_PATH="$prefix" >>"$log" 2>&1 ||
  red "sabotage host configure"
cmake --build "$root/build-probe-host" >>"$log" 2>&1 || red "sabotage host build"
probe_out=$("$root/build-probe-host/rs-app-host" \
  "$root/host-probe/bundles/$id/0.1.0" 2>&1)
probe_rc=$?
printf '%s\n' "$probe_out"
if [ "$probe_rc" -eq 0 ] || printf '%s\n' "$probe_out" | grep -q "CLI-HOST PASS"; then
  red "sabotage probe stayed green (lever not load-bearing)"
fi
case "$probe_out" in
  *"FAIL: service_call hello echoes"*) ;;
  *) red "sabotage probe failed at the wrong door" ;;
esac
echo "[sabotage] $id wrong SERVICE_ID -> host red, exit $probe_rc"

echo "demo-rs-scaffold: PASS"
