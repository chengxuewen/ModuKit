#!/usr/bin/env bash
# demo-ops-bridge (B lane, PLAN §8): one Foxglove WebSocket bridge bundle
# runs end-to-end. The bridge embeds the foxglove-sdk server, maps the
# exported ModuKit topic to a Foxglove channel (type mapping + QoS
# translation), and the host export gate enforces the manifest allowlist
# (default nothing). A raw WebSocket client speaks the Foxglove v1
# subprotocol, receives the advertised channel and a binary message-data
# frame with the exact published bytes. Auto-SKIP only when python3 or the
# cargo toolchain is absent; a present instrument that fails is RED (C0).
set -uo pipefail
cd "$(dirname "$0")/.."

export PATH="$PWD/.pixi/envs/default/bin:$HOME/.pixi/bin:$PATH"
if ! command -v python3 >/dev/null 2>&1; then
  echo "demo-ops-bridge: SKIP (no python3; the script publisher cannot resolve)"
  exit 0
fi
if command -v pixi >/dev/null 2>&1; then
  CARGO=(pixi run cargo)
elif command -v cargo >/dev/null 2>&1; then
  CARGO=(cargo)
else
  echo "demo-ops-bridge: SKIP (no pixi and no cargo: no build toolchain on this box)"
  exit 0
fi

root="$PWD/out/ops-bridge-scratch"
rm -rf "$root"
mkdir -p "$root"
log="$root/build.log"

red() {
  echo "demo-ops-bridge: RED ($1)"
  [ -f "$log" ] && tail -20 "$log"
  exit 1
}

"${CARGO[@]}" build -p modukit-runtime --bin modukit-host -p foxglove-bridge >"$log" 2>&1 ||
  red "cargo build modukit-host + foxglove-bridge"
HOST=""
BRIDGE=""
for dir in "$PWD/target/debug" "$PWD/build/cargo-target/debug"; do
  if [ -z "$HOST" ] && [ -x "$dir/modukit-host" ]; then HOST="$dir/modukit-host"; fi
  if [ -z "$BRIDGE" ] && [ -x "$dir/foxglove-bridge" ]; then BRIDGE="$dir/foxglove-bridge"; fi
done
[ -n "$HOST" ] || red "no modukit-host binary after a green build"
[ -n "$BRIDGE" ] || red "no foxglove-bridge binary after a green build"
PY=$(python3 -c 'import sys; print(sys.executable)')
[ -n "$PY" ] && [ -x "$PY" ] || red "no absolute python3 executable"

deploy="$root/deploy"
mkdir -p "$deploy"
cat >"$deploy/bridge.toml" <<EOF
id = "com.example.modukit.foxglove-bridge"
version = "0.1.0"
start_level = 0
export = [ "com.example.bridge.signal" ]
import = []

[entry]
kind = "exe"
artifact = "$BRIDGE"
EOF
cat >"$deploy/publisher.toml" <<EOF
id = "com.example.ops.bridge.pub"
version = "0.1.0"
start_level = 10

[entry]
kind = "exe"
artifact = "$PWD/test-bundles/py/bridge_pub.py"
runner = "$PY"
EOF

port_file="$root/port.txt"
gate_file="$root/gate"
host_pid=""
cleanup() {
  if [ -n "$host_pid" ] && kill -0 "$host_pid" 2>/dev/null; then
    kill -TERM "$host_pid" 2>/dev/null || true
    wait "$host_pid" 2>/dev/null || true
  fi
}
trap cleanup EXIT

MODUKIT_BRIDGE_PORT_FILE="$port_file" MODUKIT_BRIDGE_GATE="$gate_file" \
  "$HOST" "$deploy" >"$root/host.txt" 2>&1 &
host_pid=$!

# Wait for the bridge to finish its START-window server/channel/subscribe
# work and write the ephemeral port file; the publisher is parked on the
# gate file until the WebSocket client has subscribed.
for _ in $(seq 1 200); do
  [ -s "$port_file" ] && break
  if ! kill -0 "$host_pid" 2>/dev/null; then
    cat "$root/host.txt" || true
    red "host exited before the bridge advertised its port"
  fi
  sleep 0.05
done
[ -s "$port_file" ] || {
  cat "$root/host.txt" || true
  red "bridge never wrote its port file"
}
port=$(tr -d '[:space:]' <"$port_file")

python3 - "$port" "$gate_file" >"$root/client.txt" 2>&1 <<'PY'
import base64
import hashlib
import json
import os
import pathlib
import socket
import struct
import sys

port = int(sys.argv[1])
gate_file = pathlib.Path(sys.argv[2])

sock = socket.create_connection(("127.0.0.1", port), timeout=5)
key = base64.b64encode(os.urandom(16)).decode("ascii")
request = (
    "GET / HTTP/1.1\r\n"
    f"Host: 127.0.0.1:{port}\r\n"
    "Upgrade: websocket\r\n"
    "Connection: Upgrade\r\n"
    f"Sec-WebSocket-Key: {key}\r\n"
    "Sec-WebSocket-Version: 13\r\n"
    "Sec-WebSocket-Protocol: foxglove.sdk.v1\r\n"
    "\r\n"
)
sock.sendall(request.encode("ascii"))
buf = b""
while b"\r\n\r\n" not in buf:
    chunk = sock.recv(4096)
    assert chunk, "handshake EOF"
    buf += chunk
header, rest = buf.split(b"\r\n\r\n", 1)
text = header.decode("latin1")
assert text.startswith("HTTP/1.1 101"), text
assert "foxglove.sdk.v1" in text, "subprotocol echo missing"


def send_frame(opcode, payload):
    mask = os.urandom(4)
    length = len(payload)
    out = bytearray([0x80 | opcode])
    if length < 126:
        out.append(0x80 | length)
    elif length < 65536:
        out.append(0x80 | 126)
        out += struct.pack(">H", length)
    else:
        out.append(0x80 | 127)
        out += struct.pack(">Q", length)
    out += mask
    out += bytes(b ^ mask[i % 4] for i, b in enumerate(payload))
    sock.sendall(bytes(out))


def read_exact(n):
    data = bytearray()
    while len(data) < n:
        chunk = sock.recv(n - len(data))
        assert chunk, "websocket EOF"
        data += chunk
    return bytes(data)


def read_frame():
    global rest
    if rest:
        head = rest[:2]
        rest = rest[2:]
    else:
        head = read_exact(2)
    b1, b2 = head[0], head[1]
    opcode = b1 & 0x0F
    length = b2 & 0x7F
    if length == 126:
        length = struct.unpack(">H", read_exact(2))[0]
    elif length == 127:
        length = struct.unpack(">Q", read_exact(8))[0]
    masked = bool(b2 & 0x80)
    mask = read_exact(4) if masked else None
    payload = read_exact(length)
    if masked:
        payload = bytes(b ^ mask[i % 4] for i, b in enumerate(payload))
    if opcode == 0x9:
        send_frame(0xA, payload)
        return read_frame()
    return opcode, payload


def send_json(obj):
    send_frame(0x1, json.dumps(obj).encode("utf-8"))


channel_id = None
for _ in range(8):
    opcode, payload = read_frame()
    if opcode != 0x1:
        continue
    msg = json.loads(payload.decode("utf-8"))
    if msg.get("op") == "advertise":
        for ch in msg.get("channels", []):
            if ch.get("topic") == "/modukit/bridge/signal":
                channel_id = ch["id"]
                assert ch["encoding"] == "json", ch
                assert ch["schemaName"] == "modukit.BridgeSignal", ch
                assert ch["schemaEncoding"] == "jsonschema", ch
                assert "capture_ts" in ch["schema"], ch
                assert ch.get("metadata", {}).get("modukit.qos") == "latest-value", ch
                assert (
                    ch.get("metadata", {}).get("modukit.source_topic")
                    == "com.example.bridge.signal"
                ), ch
    if channel_id is not None:
        break
assert channel_id is not None, "channel /modukit/bridge/signal was never advertised"
send_json({"op": "subscribe", "subscriptions": [{"id": 1, "channelId": channel_id}]})
gate_file.write_text("go\n")

expected = b'{"seq":7,"capture_ts":1700000000,"value":42}'
deadline = socket.getdefaulttimeout()
while True:
    opcode, payload = read_frame()
    if opcode != 0x2:
        continue
    assert payload[0] == 1, f"not message-data opcode: {payload[0]}"
    sub_id, log_time = struct.unpack_from("<IQ", payload, 1)
    data = payload[13:]
    assert sub_id == 1, sub_id
    assert log_time > 0, log_time
    assert data == expected, data
    break
print("BRIDGE-VERIFY PASS")
PY
client_rc=$?
cat "$root/client.txt" || true
[ "$client_rc" -eq 0 ] || {
  cat "$root/host.txt" || true
  red "websocket bridge client failed"
}
grep -q '^BRIDGE-VERIFY PASS$' "$root/client.txt" ||
  red "bridge client did not print the PASS line"

cleanup
host_pid=""
grep -q "modukit-host: ACTIVE bundle=com.example.modukit.foxglove-bridge" "$root/host.txt" ||
  { cat "$root/host.txt" || true; red "host did not reach ACTIVE for the bridge bundle"; }
grep -q "modukit-host: ACTIVE bundle=com.example.ops.bridge.pub" "$root/host.txt" ||
  { cat "$root/host.txt" || true; red "publisher fixture did not reach ACTIVE"; }

# Negative proof: present-but-empty export list is default-nothing; the
# bridge's subscription is refused by the host gate before it can serve.
neg="$root/deploy-neg"
mkdir -p "$neg"
cat >"$neg/bridge.toml" <<EOF
id = "com.example.modukit.foxglove-bridge"
version = "0.1.0"
export = []
import = []

[entry]
kind = "exe"
artifact = "$BRIDGE"
EOF
"$HOST" "$neg" --ops=lb >"$root/neg.txt" 2>&1
rc=$?
[ "$rc" -eq 0 ] || red "negative-gate host setup exited $rc"
grep -q "bridge gate refused topic com.example.bridge.signal" "$root/neg.txt" || {
  cat "$root/neg.txt" || true
  red "empty export allowlist did not refuse the bridge subscription"
}
if grep -q "ACTIVE bundle=com.example.modukit.foxglove-bridge" "$root/neg.txt"; then
  cat "$root/neg.txt" || true
  red "bridge became ACTIVE despite an empty export allowlist"
fi
echo "BRIDGE-GATE PASS"
echo "demo-ops-bridge: PASS"
