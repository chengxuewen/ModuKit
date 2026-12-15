#!/usr/bin/env bash
# demo-ops-replay (O6, PLAN §10): record a Step-clock session of an ordered
# envelope fixture, replay it burst through the virtual publisher, and assert
# (1) consumer bytes identical to the envelope, (2) capture_ts preserved,
# (3) replay seq fields rewritten to replay-local values, (4) ordering
# preserved. Also runs step pacing under the Step kernel domain. Auto-SKIP
# only when the fixture instrument (python3) or the cargo toolchain is absent;
# a present instrument that fails is RED (C0).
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

burst="$root/burst.txt"
"$HOST" --replay="$mcap_file" --pacing=burst >"$burst" 2>&1
rc=$?
cat "$burst" || true
[ "$rc" -eq 0 ] || red "burst replay exited $rc"

step_out="$root/step.txt"
"$HOST" --replay="$mcap_file" --pacing=step >"$step_out" 2>&1
rc=$?
[ "$rc" -eq 0 ] || red "step replay exited $rc"

python3 - "$burst" "$step_out" <<'PY'
import pathlib
import struct
import sys

burst_lines = pathlib.Path(sys.argv[1]).read_text().splitlines()
step_lines = pathlib.Path(sys.argv[2]).read_text().splitlines()

assert burst_lines[0] == "replay header clock_domain=step pacing=burst", burst_lines[0]
assert step_lines[0] == "replay header clock_domain=step pacing=step", step_lines[0]

capture_base = 1700000000000000000
expected = []
for i in range(8):
    body = ("frame-%03d" % i).encode("ascii")
    expected.append(struct.pack("<q", capture_base + i * 1000000) + body)


def parse(lines):
    rows = []
    for line in lines[1:]:
        assert line.startswith("replay message "), line
        fields = dict(part.split("=", 1) for part in line.split(" ", 2)[2].split(" "))
        rows.append(fields)
    return rows


for label, lines in (("burst", burst_lines), ("step", step_lines)):
    rows = parse(lines)
    assert len(rows) == 8, (label, len(rows))
    seqs = [int(row["seq"]) for row in rows]
    assert seqs == list(range(1, 9)), (label, "seq not rewritten to replay-local", seqs)
    assert all(row["topic"] == "com.example.ops.replay.topic" for row in rows), label
    assert all(row["qos"] == "lossy(64)" for row in rows), label
    observed = [bytes.fromhex(row["data_hex"]) for row in rows]
    assert observed == expected, (label, "envelope bytes differ or ordering changed")
    for i, payload in enumerate(observed):
        capture_ts = struct.unpack_from("<q", payload, 0)[0]
        assert capture_ts == capture_base + i * 1000000, (label, "capture_ts not preserved")
        assert payload[8:] == ("frame-%03d" % i).encode("ascii"), (label, "body changed")

print("REPLAY-VERIFY PASS")
PY
py_rc=$?
[ "$py_rc" -eq 0 ] || red "replay envelope/capture_ts/seq/order assertions failed"
echo "demo-ops-replay: PASS"
