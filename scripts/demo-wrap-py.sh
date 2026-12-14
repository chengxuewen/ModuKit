#!/usr/bin/env bash
# demo-wrap-py (WP6 Slice B, adoption-closeout plan §14.2): a small EXISTING
# pure-stdlib Python module (json normalization in examples/wrap-py-app/app.py)
# wrapped as a script bundle.
#
# Stages:
#   [0] regenerate the ctypes floor through the emission door (D63/D100), find
#       the core cdylib, stage app.py + bundle.py with an ABSOLUTE interpreter
#       path rendered into the manifest (the runtime skin stays in bindings/py).
#   [1] embed-sup driver: sup_install (install+resolve+start) -> ACTIVE ->
#       sup_service_call("normalize") must answer the module's real output ->
#       key-count -> sup_stop -> sup_uninstall.
#   [2] falsifiability: the ONE lever is the manifest runner - a non-existent
#       interpreter must be refused at the spawn door. Replayed inline every
#       run; DEMO_WRAP_PY_SABOTAGE=1 puts the bogus runner in the MAIN run so
#       the whole leg reddens.
#
# PASS token: `demo-wrap-py: PASS`. Auto-SKIP only when an instrument is
# absent (no python3, no pixi/cargo, no pinned-env protoc); a present
# toolchain that fails is RED (C0).
set -uo pipefail
cd "$(dirname "$0")/.."

export PATH="$PWD/.pixi/envs/default/bin:$HOME/.pixi/bin:$PATH"

if [ -x ".pixi/envs/default/bin/python3" ]; then
  PYBIN=".pixi/envs/default/bin/python3"
elif command -v python3 >/dev/null 2>&1; then
  PYBIN="python3"
else
  echo "demo-wrap-py: SKIP (no python3: the script bundle has no interpreter)"
  exit 0
fi
if command -v pixi >/dev/null 2>&1; then
  CARGO=(pixi run cargo)
elif command -v cargo >/dev/null 2>&1; then
  CARGO=(cargo)
else
  echo "demo-wrap-py: SKIP (no pixi and no cargo: no build toolchain on this box)"
  exit 0
fi
protoc_found=0
[ -x ".pixi/envs/default/bin/protoc" ] && protoc_found=1
command -v protoc >/dev/null 2>&1 && protoc_found=1
if [ "$protoc_found" -eq 0 ]; then
  echo "demo-wrap-py: SKIP (no pinned-env protoc: the emission door cannot regenerate)"
  exit 0
fi
for f in examples/wrap-py-app/app.py examples/wrap-py-app/bundle.py \
         bindings/py/bundle_runtime.py examples/wrap-py-app/modukit.toml.in; do
  [ -f "$f" ] || { echo "demo-wrap-py: RED (tracked content missing: $f)"; exit 1; }
done

root="$PWD/out/wrap-py-scratch"
rm -rf out/wrap-py-scratch
mkdir -p "$root/stage"
log="$root/log.txt"

red() {
  echo "demo-wrap-py: RED ($1)"
  [ -f "$log" ] && tail -15 "$log"
  exit 1
}

# Absolute interpreter (the manifest runner is a site fact).
case "$PYBIN" in
  /*) PYABS="$PYBIN" ;;
  */*) PYABS="$PWD/$PYBIN" ;;
  *) PYABS=$(command -v "$PYBIN") ;;
esac
[ -f "$PYABS" ] || red "the interpreter path is not a file: $PYABS"

# [0] core cdylib + generated floor + stage.
"${CARGO[@]}" build -p modukit-core >"$log" 2>&1 || red "modukit-core cdylib build"
core_so=""
for c in target/debug/libmodukit_core.so build/cargo-target/debug/libmodukit_core.so; do
  if [ -f "$c" ]; then core_so="$c"; break; fi
done
[ -n "$core_so" ] || red "no libmodukit_core.so after a green build"

scratch="$root/codegen"
"${CARGO[@]}" run -q -p modukit-codegen --bin protoc-gen-modukit -- \
  "@contracts/org.modukit.runtime.proto.fdset" \
  "@contracts/com.modukit.demo.proto.fdset" \
  --embed_header contracts/modukit_embed.h \
  --output_dir "$scratch" --py_out bindings/py >>"$log" 2>&1 ||
  red "ctypes floor regeneration"
[ -f bindings/py/modukit_embed.py ] || red "bindings/py/modukit_embed.py not regenerated"

# app.py and bundle.py are staged; the runtime skin is NOT copied - bundle.py
# locates bindings/py/bundle_runtime.py at run time (one source, no drift).
# The runner is rendered by python: a path may carry `#` or `&`, which sed
# would read as its delimiter or as "the whole match".
cp examples/wrap-py-app/app.py examples/wrap-py-app/bundle.py "$root/stage/"
"$PYBIN" - "$PYABS" examples/wrap-py-app/modukit.toml.in >"$root/stage/modukit.toml" <<'PYEOF'
import sys

runner, source = sys.argv[1], sys.argv[2]
with open(source, encoding="utf-8") as handle:
    sys.stdout.write(handle.read().replace("@RUNNER@", runner))
PYEOF
grep -q "^runner = \"/" "$root/stage/modukit.toml" || red "the staged manifest carries no absolute runner"
echo "[0] staged $(ls "$root/stage" | tr '\n' ' ')"

# The ONE sabotage point (named): the manifest runner.
RUNNER="$PYABS"
if [ "${DEMO_WRAP_PY_SABOTAGE:-}" = "1" ]; then
  echo "[sabotage] DEMO_WRAP_PY_SABOTAGE=1 -> using a non-existent interpreter"
  RUNNER="/nonexistent/python3-for-wrap-py"
fi

cat >"$root/stage/driver.py" <<'PYEOF'
# Scratch embed-sup driver for scripts/demo-wrap-py.sh: drives the GENERATED
# ctypes floor over the exe rung. Args: <core-so> <bindings-py> <stage>
# <runner> <mode: ok|sabotage>.
import ctypes
import os
import sys

core_so, bindings_py, stage, runner, mode = sys.argv[1:6]

sys.path.insert(0, bindings_py)
import modukit_embed as skin  # noqa: E402

ID = "com.example.modukit.wrap-json-py"
VERSION = "0.1.0"
ACTIVE = skin.BundleState.STATE_ACTIVE


def manifest(artifact, run):
    return (
        'id = "%s"\nversion = "%s"\n[entry]\nkind = "exe"\n'
        'artifact = "%s"\nrunner = "%s"\n' % (ID, VERSION, artifact, run)
    )


def fail(msg):
    sys.stderr.write("WRAP-PY FAIL: %s\n" % msg)
    sys.exit(1)


lib = skin.bind(ctypes.CDLL(core_so))
if lib.modukit_embed_abi_version() != 1:
    fail("embed ABI %d != 1" % lib.modukit_embed_abi_version())

artifact = os.path.join(stage, "bundle.py")
id_out = ctypes.c_char_p()
rc = lib.modukit_sup_install(manifest(artifact, runner).encode(), ctypes.byref(id_out))
if mode == "sabotage":
    if rc == 0:
        fail("a non-existent runner was accepted (the spawn door is not load-bearing)")
    print("SABOTAGE PASS (bogus runner refused at the spawn door, rc=%d)" % rc)
    sys.exit(0)
if rc != 0 or id_out.value is None:
    fail("sup_install -> %d (runner=%s)" % (rc, runner))
pid = id_out.value

state = ctypes.c_int32(-1)
if lib.modukit_sup_state(pid, ctypes.byref(state)) != 0 or state.value != ACTIVE:
    fail("state=%d (want ACTIVE)" % state.value)


def call(method, data):
    buf = ctypes.create_string_buffer(len(data) + 4096)
    n = lib.modukit_sup_service_call(ID.encode(), method.encode(), data, len(data),
                                     buf, len(buf))
    return n, buf.raw[:max(n, 0)]


expected = b'{"a":1,"b":2}'
rc, out = call("normalize", b'{"b":2,"a":1}')
if rc != len(expected) or out != expected:
    fail("normalize -> rc=%d out=%r" % (rc, out))
print("FIDELITY PASS (stdlib json normalize answered through the wire)")

rc, out = call("key-count", b'{"b":2,"a":1}')
if rc != 1 or out != b"2":
    fail("key-count -> rc=%d out=%r" % (rc, out))

if lib.modukit_sup_stop(pid) != 0:
    fail("sup_stop")
if lib.modukit_sup_uninstall(pid) != 0:
    fail("sup_uninstall")
print("WRAP-PY PASS (the wrapped stdlib module answered both methods)")
PYEOF

# [1] the green run.
"$PYBIN" "$root/stage/driver.py" "$PWD/$core_so" "$PWD/bindings/py" \
  "$root/stage" "$RUNNER" ok >"$root/driver.txt" 2>&1 ||
  { cat "$root/driver.txt"; red "the embed-sup driver failed"; }
grep -q "WRAP-PY PASS" "$root/driver.txt" ||
  { cat "$root/driver.txt"; red "the driver printed no WRAP-PY PASS"; }
echo "[1] wrap-py green (normalize + key-count through the wire)"

# [2] falsifiability, replayed inline every run: a bogus runner must be
# refused; the green refusal is the proof the spawn door checks is_file.
"$PYBIN" "$root/stage/driver.py" "$PWD/$core_so" "$PWD/bindings/py" \
  "$root/stage" "/nonexistent/python3-for-wrap-py" sabotage >"$root/sabotage.txt" 2>&1 ||
  { cat "$root/sabotage.txt"; red "the sabotage run did not print its PASS marker"; }
grep -q "SABOTAGE PASS (bogus runner refused" "$root/sabotage.txt" ||
  { cat "$root/sabotage.txt"; red "the sabotage run died at the wrong door"; }
echo "[2] $(grep 'SABOTAGE PASS' "$root/sabotage.txt")"

echo "demo-wrap-py: PASS"
