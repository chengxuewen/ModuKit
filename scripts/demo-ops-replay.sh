#!/usr/bin/env bash
# demo-ops-replay (O6 + B5, adoption-last-mile v2 section 9): record a
# Step-clock session of an ordered envelope fixture, then replay it into a
# REAL booted deployment whose script bundle consumes the recorded topic across
# the process wall. Asserts:
#   (1) the live bundle received identical envelope bytes in order;
#   (2) capture_ts inside each payload stayed unchanged;
#   (3) replay-local seq fields are rewritten (1..8);
#   (4) replay without a deployment target fails clearly;
#   (5) a recorded topic with no live consumer is an explicit replay gap.
# Both burst and step pacing run under the recorded Step clock domain.
# Auto-SKIP only when python3 or the cargo toolchain is absent; a present
# instrument that fails is RED (C0).
set -uo pipefail
cd "$(dirname "$0")/.."

export PATH="$PWD/.pixi/envs/default/bin:$HOME/.pixi/bin:$PATH"
if ! command -v python3 >/dev/null 2>&1; then
  echo "demo-ops-replay: SKIP (no python3; the exe script fixture cannot resolve)"
  exit 0
fi
if command -v pixi >/dev/null 2>&1; then
  CARGO=(pixi run cargo)
elif command -v cargo >/dev/null 2>&1; then
  CARGO=(cargo)
else
  echo "demo-ops-replay: SKIP (no pixi and no cargo: no build toolchain on this box)"
  exit 0
fi

root="$PWD/out/ops-replay-scratch"
rm -rf "$root"
mkdir -p "$root"
log="$root/log.txt"

red() {
  echo "demo-ops-replay: RED ($1)"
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

manifest="$root/replay.toml"
cat >"$manifest" <<EOF
id = "com.example.ops.replay"
version = "0.1.0"
start_timeout = "10s"

[entry]
kind = "exe"
artifact = "$PWD/test-bundles/py/ops_replay.py"
runner = "$PY"
EOF

mcap_file="$root/session.mcap"
"$HOST" "$manifest" \
  --clock=step \
  --record="$mcap_file" \
  --allow-topic=com.example.ops.replay.topic \
  --ops=lb >"$root/host.txt" 2>&1
rc=$?
cat "$root/host.txt" || true
[ "$rc" -eq 0 ] || red "step-clock recording host exited $rc"
[ -s "$mcap_file" ] || red "recorder produced no file"

verify="$root/verify.txt"
"$HOST" --verify-record="$mcap_file" >"$verify" 2>&1
rc=$?
cat "$verify" || true
[ "$rc" -eq 0 ] || red "verify-record exited $rc"
grep -q '^record metadata modukit.header clock_domain=step$' "$verify" ||
  red "recorded header did not capture the Step clock domain"
grep -q '^record messages com.example.ops.replay.topic 8$' "$verify" ||
  red "recorded session lacks the 8-message fixture topic"

# Real deployment target: a script bundle that consumes the recorded topic.
consumer="$root/consumer.toml"
cat >"$consumer" <<EOF
id = "com.example.b5.replay-consumer"
version = "0.1.0"
start_timeout = "10s"

[entry]
kind = "exe"
artifact = "$PWD/test-bundles/py/replay_consumer.py"
runner = "$PY"
EOF

for pacing in burst step; do
  capture="$root/captured-$pacing.txt"
  rm -f "$capture"
  out="$root/replay-$pacing.txt"
  MODUKIT_REPLAY_CAPTURE="$capture" \
    "$HOST" "$consumer" --replay="$mcap_file" --pacing="$pacing" >"$out" 2>&1
  rc=$?
  cat "$out" || true
  [ "$rc" -eq 0 ] || red "real-deployment $pacing replay exited $rc"
  grep -q "^replay header clock_domain=step pacing=$pacing$" "$out" ||
    red "$pacing replay header lost the recorded clock domain/pacing"
  [ -s "$capture" ] || red "$pacing replay bundle captured no messages"
done

python3 - "$root/replay-burst.txt" "$root/replay-step.txt" \
  "$root/captured-burst.txt" "$root/captured-step.txt" <<'PY'
import pathlib
import struct
import sys

burst_lines = pathlib.Path(sys.argv[1]).read_text().splitlines()
step_lines = pathlib.Path(sys.argv[2]).read_text().splitlines()
burst_capture = pathlib.Path(sys.argv[3]).read_text().splitlines()
step_capture = pathlib.Path(sys.argv[4]).read_text().splitlines()

capture_base = 1700000000000000000
expected = []
for i in range(8):
    body = ("frame-%03d" % i).encode("ascii")
    expected.append(struct.pack("<q", capture_base + i * 1000000) + body)
expected_hex = [payload.hex() for payload in expected]


def parse(lines):
    rows = []
    for line in lines:
        if not line.startswith("replay message "):
            continue
        fields = dict(part.split("=", 1) for part in line.split(" ", 2)[2].split(" "))
        rows.append(fields)
    return rows


for label, lines, captured in (
    ("burst", burst_lines, burst_capture),
    ("step", step_lines, step_capture),
):
    rows = parse(lines)
    assert len(rows) == 8, (label, len(rows))
    seqs = [int(row["seq"]) for row in rows]
    assert seqs == list(range(1, 9)), (label, "seq not rewritten to replay-local", seqs)
    assert all(row["topic"] == "com.example.ops.replay.topic" for row in rows), label
    assert all(row["qos"] == "lossy(64)" for row in rows), label
    observed = [row["data_hex"] for row in rows]
    assert observed == expected_hex, (label, "envelope bytes differ or ordering changed")
    assert captured == expected_hex, (label, "live bundle consumer bytes/order differ")
    for i, payload in enumerate(bytes.fromhex(captured[i]) for i in range(8)):
        capture_ts = struct.unpack_from("<q", payload, 0)[0]
        assert capture_ts == capture_base + i * 1000000, (label, "capture_ts not preserved")
        assert payload[8:] == ("frame-%03d" % i).encode("ascii"), (label, "body changed")

print("REPLAY-VERIFY PASS")
PY
py_rc=$?
[ "$py_rc" -eq 0 ] || red "replay envelope/capture_ts/seq/order assertions failed"

# Negative 1: replay without a deployment target fails clearly.
if "$HOST" --replay="$mcap_file" --pacing=burst >"$root/no-target.txt" 2>&1; then
  red "replay without a deployment target succeeded"
fi
grep -q "replay requires a deployment target" "$root/no-target.txt" ||
  red "replay-without-target failure lacked the clear message"

# Negative 2: a recorded topic with no live consumer is an explicit gap.
if "$HOST" "$manifest" --replay="$mcap_file" --pacing=burst >"$root/no-consumer.txt" 2>&1; then
  red "replay with no live consumer succeeded"
fi
grep -q "replay gap: no live consumer for com.example.ops.replay.topic" "$root/no-consumer.txt" ||
  red "missing-consumer replay failure was not the explicit replay gap"

echo "demo-ops-replay: PASS"
