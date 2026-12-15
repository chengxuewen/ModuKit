#!/usr/bin/env bash
# demo-ops-header (O5a, PLAN §10): a booted real `modukit-host` must expose
# all four self-describing header parts through the shipped LedgerDump:
#   1. contract fdset bytes (non-empty, byte-equal to the checked-in file),
#   2. the exact manifest snapshot bytes (byte-equal to the file),
#   3. host/ABI stamps (host_id = machine hostname, abi_version = 4),
#   4. the clock domain in force (real|sim|step).
# Auto-SKIP only when the fixture instrument (python3) or the cargo toolchain
# is absent; a present instrument that fails is RED (C0).
set -uo pipefail
cd "$(dirname "$0")/.."

export PATH="$PWD/.pixi/envs/default/bin:$HOME/.pixi/bin:$PATH"
if ! command -v python3 >/dev/null 2>&1; then
  echo "demo-ops-header: SKIP (no python3; the exe script fixture cannot resolve)"
  exit 0
fi
if command -v pixi >/dev/null 2>&1; then
  CARGO=(pixi run cargo)
elif command -v cargo >/dev/null 2>&1; then
  CARGO=(cargo)
else
  echo "demo-ops-header: SKIP (no pixi and no cargo: no build toolchain on this box)"
  exit 0
fi

root="$PWD/out/ops-header-scratch"
rm -rf "$root"
mkdir -p "$root"
log="$root/log.txt"

red() {
  echo "demo-ops-header: RED ($1)"
  [ -f "$log" ] && tail -15 "$log"
  exit 1
}

"${CARGO[@]}" build -p modukit-cli -p modukit-runtime --bin modukit-host >"$log" 2>&1 ||
  red "cargo build modukit + modukit-host"
CLI=""
HOST=""
for dir in "$PWD/target/debug" "$PWD/build/cargo-target/debug"; do
  if [ -z "$CLI" ] && [ -x "$dir/modukit" ]; then CLI="$dir/modukit"; fi
  if [ -z "$HOST" ] && [ -x "$dir/modukit-host" ]; then HOST="$dir/modukit-host"; fi
done
[ -n "$CLI" ] || red "no modukit binary after a green build"
[ -n "$HOST" ] || red "no modukit-host binary after a green build"

"$CLI" new py "$root/header-bundle" >"$root/new.txt" 2>&1 ||
  red "modukit new py (header fixture)"
manifest="$root/header-bundle/modukit.toml"
[ -f "$manifest" ] || red "scaffolded manifest absent"

out="$root/header.txt"
"$HOST" "$manifest" --ops=header >"$out" 2>&1
rc=$?
cat "$out"
[ "$rc" -eq 0 ] || red "modukit-host --ops=header exited $rc"

python3 - "$out" "$manifest" "$PWD/contracts/org.modukit.runtime.proto.fdset" <<'PY'
import pathlib
import socket
import sys

out_path = pathlib.Path(sys.argv[1])
manifest_path = pathlib.Path(sys.argv[2])
fdset_path = pathlib.Path(sys.argv[3])

lines = out_path.read_text().splitlines()
host_id = None
abi_version = None
clock_domain = None
fdset_hex = None
manifest_sources = []
manifest_hexes = []
for line in lines:
    if line.startswith("header host_id "):
        host_id = line[len("header host_id "):]
    elif line.startswith("header abi_version "):
        abi_version = int(line[len("header abi_version "):])
    elif line.startswith("header clock_domain "):
        clock_domain = line[len("header clock_domain "):]
    elif line.startswith("header fdset_hex "):
        fdset_hex = line[len("header fdset_hex "):]
    elif line.startswith("header manifest_source "):
        manifest_sources.append(line[len("header manifest_source "):])
    elif line.startswith("header manifest_hex "):
        manifest_hexes.append(line[len("header manifest_hex "):])

assert host_id, "header lacks host_id"
expected_host = socket.gethostname()
assert host_id == expected_host, f"host_id {host_id!r} != hostname {expected_host!r}"
assert abi_version == 4, f"abi_version {abi_version!r} != 4"
assert clock_domain == "real", f"clock_domain {clock_domain!r} != real"
assert fdset_hex is not None, "header lacks fdset_hex"
fdset = bytes.fromhex(fdset_hex)
checked = fdset_path.read_bytes()
assert checked, "checked-in fdset is empty"
assert fdset == checked, "fdset bytes are not byte-equal to contracts fdset"
assert len(manifest_hexes) == 1, f"expected one manifest snapshot, got {len(manifest_hexes)}"
assert manifest_sources == [str(manifest_path)], f"sources {manifest_sources!r}"
manifest_bytes = bytes.fromhex(manifest_hexes[0])
assert manifest_bytes == manifest_path.read_bytes(), "manifest snapshot not byte-equal to file"
print("HEADER-BYTE-EQUAL PASS")
PY
python3_rc=$?
[ "$python3_rc" -eq 0 ] || red "header assertions failed"
echo "demo-ops-header: PASS"
