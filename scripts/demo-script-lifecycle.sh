#!/usr/bin/env bash
# demo-script-lifecycle (B3, adoption-last-mile v2 section 9): generated
# Python and JS script bundles join the same manifest/hash install lifecycle
# as native bundles.
#
# Per band (py, js):
#   scaffold (bare runner) -> pack --manifest -> verify -> tamper RED ->
#   install -> boot ACTIVE with service query -> relocated copy boots from
#   its new path -> stage update (0.2.0, pending marker, data preserved) ->
#   uninstall (install + data trees gone).
# Negative proofs: a missing artifact fails typed at pack; an artifact absent
# from the [[files]] checklist fails verify AND install with a distinct typed
# error before any bundle directory appears under the install root.
# Runner policy (B3): bare name resolves through PATH, absolute path stays
# valid, relative path with a separator is refused at manifest parse, and a
# missing bare runner is refused at the spawn door.
#
# PASS token: `demo-script-lifecycle: PASS`. Auto-SKIP only when python3/node
# or the build toolchain is absent; a present instrument that fails is RED.
set -uo pipefail
cd "$(dirname "$0")/.."

export PATH="$PWD/.pixi/envs/default/bin:$HOME/.pixi/bin:$PATH"
if ! command -v python3 >/dev/null 2>&1; then
  echo "demo-script-lifecycle: SKIP (no python3; the py band cannot resolve)"
  exit 0
fi
if ! command -v node >/dev/null 2>&1; then
  echo "demo-script-lifecycle: SKIP (no node; the js band cannot resolve)"
  exit 0
fi
if command -v pixi >/dev/null 2>&1; then
  CARGO=(pixi run cargo)
elif command -v cargo >/dev/null 2>&1; then
  CARGO=(cargo)
else
  echo "demo-script-lifecycle: SKIP (no pixi and no cargo: no build toolchain on this box)"
  exit 0
fi

root="$PWD/out/script-lifecycle-scratch"
rm -rf "$root"
mkdir -p "$root"
log="$root/log.txt"

red() {
  echo "demo-script-lifecycle: RED ($1)"
  [ -f "$log" ] && tail -20 "$log"
  exit 1
}

"${CARGO[@]}" build -p modukit-cli -p modukit-bundle -p modukit-runtime >"$log" 2>&1 ||
  red "cargo build modukit tools"
BIN_DIR=""
for dir in "$PWD/target/debug" "$PWD/build/cargo-target/debug"; do
  if [ -x "$dir/modukit" ] && [ -x "$dir/modukit-bundle" ] && [ -x "$dir/modukit-host" ]; then
    BIN_DIR="$dir"
    break
  fi
done
[ -n "$BIN_DIR" ] || red "tool binaries missing after a green build"
CLI="$BIN_DIR/modukit"
BUNDLE="$BIN_DIR/modukit-bundle"
HOST="$BIN_DIR/modukit-host"
export PATH="$BIN_DIR:$PATH"

# Rewrite the manifest version line in a scratch copy (site-fact test data).
set_version() {
  python3 - "$1" "$2" <<'PY'
import pathlib
import sys
path = pathlib.Path(sys.argv[1]) / "modukit.toml"
text = path.read_text()
lines = []
for line in text.splitlines():
    if line.startswith("version = "):
        lines.append(f'version = "{sys.argv[2]}"')
    else:
        lines.append(line)
path.write_text("\n".join(lines) + "\n")
PY
}

# Drop the artifact's [[files]] block from a packed manifest (unlisted plant).
unlist_artifact() {
  python3 - "$1" "$2" <<'PY'
import pathlib
import sys
manifest = pathlib.Path(sys.argv[1]) / "modukit.toml"
artifact = sys.argv[2]
blocks = manifest.read_text().split("\n[[files]]\n")
out = []
for index, block in enumerate(blocks):
    if index > 0 and block.startswith(f'path = "{artifact}"'):
        continue
    if index == 0:
        out.append(block)
    else:
        out.append("\n[[files]]\n" + block)
manifest.write_text("".join(out))
PY
}

for band in py js; do
  src="$root/$band-v1"
  id="com.example.$band-v1"
  artifact="echo.$([ "$band" = py ] && echo py || echo mjs)"
  version=0.1.0
  "$CLI" new "$band" "$src" >"$root/new-$band.txt" 2>&1 || red "modukit new $band"
  grep -qF -- "--manifest" "$root/new-$band.txt" ||
    red "modukit new $band did not print the manifest-mode pack command"
  bare_runner=$([ "$band" = py ] && echo python3 || echo node)
  grep -q "^runner = \"$bare_runner\"" "$src/modukit.toml" ||
    red "modukit new $band did not write the bare runner $bare_runner"

  "$BUNDLE" pack "$src" --manifest "$src/modukit.toml" >"$root/pack-$band.txt" 2>&1 ||
    red "pack $band v1 (manifest mode)"
  grep -q 'packed 2 member(s)' "$root/pack-$band.txt" ||
    red "pack $band v1 member census (want 2: script + runtime skin)"

  "$BUNDLE" verify "$src" >"$root/verify-$band.txt" 2>&1 ||
    red "verify $band v1"
  grep -q 'verify: ok' "$root/verify-$band.txt" ||
    red "verify $band v1 lacked the ok line"

  # Tamper one member: verify must redden.
  tamper="$root/$band-tamper"
  cp -r "$src" "$tamper"
  printf '\n# tampered\n' >> "$tamper/$artifact"
  if "$BUNDLE" verify "$tamper" >"$root/tamper-$band.txt" 2>&1; then
    red "verify $band tampered member stayed green"
  fi
  grep -Eq 'checklist mismatch|hash mismatch|missing' "$root/tamper-$band.txt" ||
    red "verify $band tamper failure was not a checklist/hash error"

  # Install -> boot installed manifest -> query the registered service.
  host_root="$root/$band-host"
  "$BUNDLE" install --root "$host_root" "$src" >"$root/install-$band.txt" 2>&1 ||
    red "install $band v1"
  installed="$host_root/bundles/$id/$version"
  [ -f "$installed/modukit.toml" ] || red "install $band v1 missing installed manifest"
  [ -f "$installed/$artifact" ] || red "install $band v1 missing installed artifact"
  mkdir -p "$host_root/data/$id"
  printf 'keep:%s\n' "$band" > "$host_root/data/$id/keep.txt"

  boot="$root/boot-$band.txt"
  timeout 40 "$HOST" "$installed/modukit.toml" --ops="query:(service.id=$id)" >"$boot" 2>&1
  rc=$?
  [ "$rc" -eq 0 ] || { cat "$boot"; red "$band host boot exited $rc"; }
  grep -q "ACTIVE bundle=$id" "$boot" || { cat "$boot"; red "$band bundle not ACTIVE"; }
  grep -q "$id" "$boot" || { cat "$boot"; red "$band service query did not show the bundle service"; }

  # Relocated copy: the bare runner resolves on PATH and the bundle-relative
  # artifact follows the manifest to its new path.
  relocated="$root/$band-relocated"
  cp -r "$host_root" "$relocated"
  reloc_boot="$root/reloc-boot-$band.txt"
  timeout 40 "$HOST" "$relocated/bundles/$id/$version/modukit.toml" \
    --ops="query:(service.id=$id)" >"$reloc_boot" 2>&1
  rc=$?
  [ "$rc" -eq 0 ] || { cat "$reloc_boot"; red "relocated $band host boot exited $rc"; }
  grep -q "ACTIVE bundle=$id" "$reloc_boot" ||
    { cat "$reloc_boot"; red "relocated $band bundle did not boot from its new path"; }

  # Stage update 0.2.0 -> pending marker + preserved data; then uninstall.
  src2="$root/$band-v2"
  cp -r "$src" "$src2"
  set_version "$src2" 0.2.0
  "$BUNDLE" pack "$src2" --manifest "$src2/modukit.toml" >"$root/pack2-$band.txt" 2>&1 ||
    red "pack $band v2"
  "$BUNDLE" update --root "$host_root" "$src2" --name "$band-v2-stage" >"$root/update-$band.txt" 2>&1 ||
    red "update $band v2 staging"
  [ -d "$host_root/bundles/$id/0.2.0" ] || red "update $band did not stage 0.2.0"
  [ "$(cat "$host_root/bundles/$id/update.pending")" = "0.2.0" ] ||
    red "update $band pending marker wrong"
  [ -f "$host_root/data/$id/keep.txt" ] || red "update $band removed the data slot"
  [ ! -d "$host_root/staging/$band-v2-stage" ] || red "update $band left staging behind"

  "$BUNDLE" uninstall --root "$host_root" "$id" >"$root/uninstall-$band.txt" 2>&1 ||
    red "uninstall $band"
  [ ! -d "$host_root/bundles/$id" ] || red "uninstall $band left the install tree"
  [ ! -d "$host_root/data/$id" ] || red "uninstall $band left the data slot"
  echo "[$band] lifecycle green (pack -> verify -> tamper red -> install -> boot -> update -> uninstall)"
done

# Negative 1: missing artifact fails typed at pack (no install root touched).
missing="$root/missing-artifact"
mkdir -p "$missing"
cat >"$missing/modukit.toml" <<'EOF'
id = "com.example.missing-artifact"
version = "0.1.0"

[entry]
kind = "exe"
artifact = "absent.py"
runner = "/usr/bin/python3"
EOF
if "$BUNDLE" pack "$missing" --manifest "$missing/modukit.toml" >"$root/missing-pack.txt" 2>&1; then
  red "pack accepted a manifest whose artifact file is missing"
fi
grep -q "no artifact" "$root/missing-pack.txt" ||
  red "missing-artifact pack failure is not the typed no-artifact error"
[ ! -d "$missing/bundles" ] || red "missing-artifact failure touched an install tree"

# Negative 2: artifact absent from the [[files]] checklist fails verify and
# install with a distinct typed error before the install root gets a bundle.
unlisted="$root/unlisted-artifact"
cp -r "$root/py-v1" "$unlisted"
unlist_artifact "$unlisted" "echo.py"
if "$BUNDLE" verify "$unlisted" >"$root/unlisted-verify.txt" 2>&1; then
  red "verify accepted an artifact with no [[files]] entry"
fi
grep -q "carries no hash-manifest entry" "$root/unlisted-verify.txt" ||
  red "unlisted verify failure is not the typed ArtifactNotListed error"
unroot="$root/unlisted-host"
if "$BUNDLE" install --root "$unroot" "$unlisted" >"$root/unlisted-install.txt" 2>&1; then
  red "install accepted an artifact with no [[files]] entry"
fi
grep -q "carries no hash-manifest entry" "$root/unlisted-install.txt" ||
  red "unlisted install failure is not the typed ArtifactNotListed error"
[ ! -d "$unroot/bundles/com.example.py-v1" ] ||
  red "unlisted install created a bundle directory under the install root"
grep -q "no artifact" "$root/missing-pack.txt" &&
  grep -q "carries no hash-manifest entry" "$root/unlisted-install.txt" ||
  red "missing and unlisted failures are not distinct"

# Runner policy negative 1: a relative path with a separator is refused at
# manifest parse (before spawn or install).
relative="$root/relative-runner"
cp -r "$root/py-v1" "$relative"
python3 - "$relative/modukit.toml" <<'PY'
import pathlib
import sys
path = pathlib.Path(sys.argv[1])
lines = []
for line in path.read_text().splitlines():
    lines.append('runner = "./python3"' if line.startswith("runner = ") else line)
path.write_text("\n".join(lines) + "\n")
PY
if "$BUNDLE" verify "$relative" >"$root/relative-verify.txt" 2>&1; then
  red "verify accepted a relative runner with a path separator"
fi
grep -q "path separator" "$root/relative-verify.txt" &&
  grep -q "not absolute" "$root/relative-verify.txt" ||
  { cat "$root/relative-verify.txt"; red "relative runner refusal is not the typed shape error"; }

# Runner policy negative 2: a missing bare runner fails at the spawn door.
missing_runner="$root/missing-runner"
cp -r "$root/py-v1" "$missing_runner"
python3 - "$missing_runner/modukit.toml" <<'PY'
import pathlib
import sys
path = pathlib.Path(sys.argv[1])
lines = []
for line in path.read_text().splitlines():
    lines.append('runner = "modukit-missing-interpreter"' if line.startswith("runner = ") else line)
path.write_text("\n".join(lines) + "\n")
PY
timeout 40 "$HOST" "$missing_runner/modukit.toml" >"$root/missing-runner-boot.txt" 2>&1
rc=$?
if [ "$rc" -eq 0 ]; then
  cat "$root/missing-runner-boot.txt"
  red "a missing bare runner was accepted at the spawn door"
fi
grep -q "not found on PATH" "$root/missing-runner-boot.txt" ||
  { cat "$root/missing-runner-boot.txt"; red "missing bare runner refusal is not the PATH error"; }

# Runner policy positive: an absolute interpreter path remains valid.
absolute="$root/absolute-runner"
cp -r "$root/py-v1" "$absolute"
py_abs=$(command -v python3)
python3 - "$absolute/modukit.toml" "$py_abs" <<'PY'
import pathlib
import sys
path = pathlib.Path(sys.argv[1])
lines = []
for line in path.read_text().splitlines():
    lines.append('runner = "' + sys.argv[2] + '"' if line.startswith("runner = ") else line)
path.write_text("\n".join(lines) + "\n")
PY
timeout 40 "$HOST" "$absolute/modukit.toml" --ops="query:(service.id=com.example.py-v1)" \
  >"$root/absolute-boot.txt" 2>&1
rc=$?
[ "$rc" -eq 0 ] || { cat "$root/absolute-boot.txt"; red "absolute runner boot exited $rc"; }
grep -q "ACTIVE bundle=com.example.py-v1" "$root/absolute-boot.txt" ||
  { cat "$root/absolute-boot.txt"; red "absolute runner bundle did not boot ACTIVE"; }
[ -x "$py_abs" ] || red "resolved python3 path is not executable: $py_abs"

echo "demo-script-lifecycle: PASS"
