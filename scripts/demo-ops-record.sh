#!/usr/bin/env bash
# demo-ops-record (O5b, PLAN §10): a real `modukit-host` records a fixture
# session to mcap with the O5a header, explicit topic allowlist (default
# none), records delivered bytes, and writes LOSSY gaps to a separate stats
# stream. The file is validated HEADLESSLY by parsing it back with the mcap
# crate's own reader (`modukit-host --verify-record=<file>`). Auto-SKIP only
# when the fixture instrument (python3) or the cargo toolchain is absent; a
# present instrument that fails is RED (C0).
set -uo pipefail
cd "$(dirname "$0")/.."

export PATH="$PWD/.pixi/envs/default/bin:$HOME/.pixi/bin:$PATH"
if ! command -v python3 >/dev/null 2>&1; then
  echo "demo-ops-record: SKIP (no python3; the exe script fixture cannot resolve)"
  exit 0
fi
if command -v pixi >/dev/null 2>&1; then
  CARGO=(pixi run cargo)
elif command -v cargo >/dev/null 2>&1; then
  CARGO=(cargo)
else
  echo "demo-ops-record: SKIP (no pixi and no cargo: no build toolchain on this box)"
  exit 0
fi

root="$PWD/out/ops-record-scratch"
rm -rf "$root"
mkdir -p "$root"
log="$root/log.txt"

red() {
  echo "demo-ops-record: RED ($1)"
  [ -f "$log" ] && tail -15 "$log"
  exit 1
}

"${CARGO[@]}" build -p modukit-runtime --bin modukit-host >"$log" 2>&1 ||
  red "cargo build modukit-host"
HOST=""
for dir in "$PWD/target/debug" "$PWD/build/cargo-target/debug"; do
  if [ -z "$HOST" ] && [ -x "$dir/modukit-host" ]; then HOST="$dir/modukit-host"; fi
done
[ -n "$HOST" ] || red "no modukit-host binary after a green build"

PY=$(python3 -c 'import sys; print(sys.executable)')
[ -n "$PY" ] && [ -x "$PY" ] || red "no absolute python3 executable"

manifest="$root/record.toml"
cat >"$manifest" <<EOF
id = "com.example.ops.record"
version = "0.1.0"

[entry]
kind = "exe"
artifact = "$PWD/test-bundles/py/ops_record.py"
runner = "$PY"
EOF

mcap_file="$root/session.mcap"
"$HOST" "$manifest" \
  --record="$mcap_file" \
  --allow-topic=com.example.ops.record.topic \
  --ops=lb >"$root/host.txt" 2>&1
rc=$?
cat "$root/host.txt" || true
[ "$rc" -eq 0 ] || red "recording host exited $rc"
[ -s "$mcap_file" ] || red "recorder produced no file"

verify="$root/verify.txt"
"$HOST" --verify-record="$mcap_file" >"$verify" 2>&1
rc=$?
cat "$verify" || true
[ "$rc" -eq 0 ] || red "verify-record exited $rc"

python3 - "$verify" "$manifest" "$PWD/contracts/org.modukit.runtime.proto.fdset" "$mcap_file" <<'PY'
import pathlib
import socket
import sys

verify = pathlib.Path(sys.argv[1]).read_text().splitlines()
manifest_bytes = pathlib.Path(sys.argv[2]).read_bytes()
fdset_bytes = pathlib.Path(sys.argv[3]).read_bytes()
mcap_bytes = pathlib.Path(sys.argv[4]).read_bytes()

assert mcap_bytes.startswith(b"\x89MCAP0\r\n"), "missing mcap magic"

metadata = {}
attachments = {}
messages = {}
gaps = []
for line in verify:
    parts = line.split(" ", 3)
    if parts[0] != "record":
        continue
    kind = parts[1]
    if kind == "metadata":
        name, kv = parts[2], parts[3]
        key, value = kv.split("=", 1)
        metadata.setdefault(name, {})[key] = value
    elif kind == "attachment":
        p = line.split(" ")
        # record attachment <name> <media_type> <hex>
        attachments[p[2]] = (p[3], bytes.fromhex(p[4]))
    elif kind == "messages":
        p = line.split(" ")
        # record messages <topic> <count>
        messages[p[2]] = int(p[3])
    elif kind == "gap":
        p = line.split(" ")
        # record gap <topic> dropped=<n> total=<n>
        gaps.append((p[2], p[3], p[4]))

header = metadata.get("modukit.header")
assert header, f"missing modukit.header metadata: {metadata!r}"
expected_host = socket.gethostname()
assert header.get("host_id") == expected_host, header
assert header.get("abi_version") == "4", header
assert header.get("clock_domain") == "real", header
assert header.get("manifest_count") == "1", header

fdset_name = "org.modukit.runtime.proto.fdset"
assert fdset_name in attachments, f"missing fdset attachment: {attachments!r}"
assert attachments[fdset_name][1] == fdset_bytes, "fdset attachment bytes differ"
assert len(fdset_bytes) > 0
assert "manifest.0" in attachments, f"missing manifest attachment: {attachments!r}"
assert attachments["manifest.0"][1] == manifest_bytes, "manifest snapshot bytes differ"

assert messages.get("com.example.ops.record.topic") == 64, (
    f"expected 64 delivered values, got {messages!r}"
)
assert gaps == [
    (
        "com.example.ops.record.topic",
        "dropped=17",
        "total=17",
    )
], f"unexpected gap stats: {gaps!r}"

# Default-nothing: a second session with NO --allow-topic records zero streams.
print("RECORD-VERIFY PASS")
PY
py_rc=$?
[ "$py_rc" -eq 0 ] || red "record header/record/gap assertions failed"

# Explicit allowlist default is empty: no data channels, header still there.
empty_file="$root/empty.mcap"
"$HOST" "$manifest" --record="$empty_file" --ops=lb >"$root/empty-host.txt" 2>&1
rc=$?
[ "$rc" -eq 0 ] || {
  cat "$root/empty-host.txt" || true
  red "default-nothing recording host exited $rc"
}
"$HOST" --verify-record="$empty_file" >"$root/empty-verify.txt" 2>&1
rc=$?
[ "$rc" -eq 0 ] || red "verify-record (default nothing) exited $rc"
if grep -q '^record messages ' "$root/empty-verify.txt"; then
  cat "$root/empty-verify.txt"
  red "default-nothing session recorded messages without an allowlist"
fi
if grep -q '^record gap ' "$root/empty-verify.txt"; then
  cat "$root/empty-verify.txt"
  red "default-nothing session recorded gap stats without an allowlist"
fi
grep -q '^record metadata modukit.header ' "$root/empty-verify.txt" ||
  red "default-nothing file lacks the O5a header metadata"
echo "demo-ops-record: PASS"
