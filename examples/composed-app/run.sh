#!/usr/bin/env bash
# B5 coherent composed example - full scenario on the C++ native band.
#
# Uses an installed ModuKit package prefix (MODUKIT_PREFIX if set; otherwise
# builds a scratch prefix from this checkout) and drives:
#   build C++ v4 bundle -> pack --manifest -> verify -> install --root ->
#   config set/get (persisted override) -> host --root ops + record + logs ->
#   status/graph machine outputs -> replay against the booted deployment ->
#   v2 build + update -> restart promotion -> uninstall cleanup.
#
# PASS token: `COMPOSED-APP PASS`.
set -uo pipefail
cd "$(dirname "$0")/../.."

root="$PWD/out/composed-scratch"
rm -rf "$root"
mkdir -p "$root"
log="$root/log.txt"

if [ ! -f scripts/check.sh ] || [ ! -d examples/composed-app ]; then
  echo "COMPOSED-APP FAIL: run this from the ModuKit checkout root"
  exit 1
fi

export PATH="$PWD/.pixi/envs/default/bin:$HOME/.pixi/bin:$PATH"

prefix="${MODUKIT_PREFIX:-}"
if [ -z "$prefix" ]; then
  prefix="$root/install"
  if ! cmake -S . -B "$root/pkg" -G Ninja -DCMAKE_BUILD_TYPE=Debug >"$log" 2>&1; then
    echo "COMPOSED-APP FAIL: package configure failed"
    tail -10 "$log"
    exit 1
  fi
  if ! cmake --build "$root/pkg" --target modukit-core-static-build modukit-cpp-gen \
      modukit-cli-bin-build modukit-bundle-bin-build modukit-host-bin-build \
      modukit-run-bin-build modukit-debug-reader-bin-build modukit-js-build >>"$log" 2>&1; then
    echo "COMPOSED-APP FAIL: package build failed"
    tail -10 "$log"
    exit 1
  fi
  if ! cmake --install "$root/pkg" --prefix "$prefix" >>"$log" 2>&1; then
    echo "COMPOSED-APP FAIL: package install failed"
    tail -10 "$log"
    exit 1
  fi
fi
export PATH="$prefix/bin:$PATH"
for tool in modukit modukit-bundle modukit-host modukit-run; do
  [ -x "$prefix/bin/$tool" ] || {
    echo "COMPOSED-APP FAIL: $tool missing under $prefix/bin (set MODUKIT_PREFIX to an installed package)"
    exit 1
  }
done

build_bundle() { # <version> <dir>
  local version="$1" dir="$2"
  local bdir="$root/build-$version"
  if ! cmake -S examples/composed-app -B "$bdir" -G Ninja \
      -DCMAKE_PREFIX_PATH="$prefix" -DCOMPOSED_VERSION="$version" >>"$log" 2>&1; then
    echo "COMPOSED-APP FAIL: example configure $version"
    tail -10 "$log"; exit 1
  fi
  if ! cmake --build "$bdir" >>"$log" 2>&1; then
    echo "COMPOSED-APP FAIL: example build $version"
    tail -10 "$log"; exit 1
  fi
  mkdir -p "$dir"
  cp "$bdir/bundle/libcomposed.so" "$dir/libcomposed.so"
  python3 - "$PWD/examples/composed-app/modukit.toml.in" "$dir/modukit.toml" \
    "$version" "$prefix/bin/modukit-run" <<'PY'
import pathlib
import sys
src, dst, version, runner = sys.argv[1:5]
text = pathlib.Path(src).read_text()
text = text.replace("@PROJECT@", "composed-app").replace("@VERSION@", version)
text = text.replace("@RUNNER@", runner)
pathlib.Path(dst).write_text(text)
PY
  "$prefix/bin/modukit-bundle" pack "$dir" --manifest "$dir/modukit.toml" >>"$log" 2>&1 || {
    echo "COMPOSED-APP FAIL: pack $version"
    tail -10 "$log"; exit 1
  }
  "$prefix/bin/modukit-bundle" verify "$dir" >>"$log" 2>&1 || {
    echo "COMPOSED-APP FAIL: verify $version"
    tail -10 "$log"; exit 1
  }
}

build_bundle 0.1.0 "$root/bundle-v1"
host_root="$root/host"
"$prefix/bin/modukit-bundle" install --root "$host_root" "$root/bundle-v1" >>"$log" 2>&1 || {
  echo "COMPOSED-APP FAIL: install v1"
  tail -10 "$log"; exit 1
}

id="com.example.composed"
[ "$("$prefix/bin/modukit" config get --root "$host_root" "$id" greeting)" = "hello" ] || {
  echo "COMPOSED-APP FAIL: config default missing"
  exit 1
}
"$prefix/bin/modukit" config set --root "$host_root" "$id" greeting hi >>"$log" 2>&1 || {
  echo "COMPOSED-APP FAIL: config set"
  exit 1
}

# Ops + record + logs on the booted C++ deployment.
v1_log="$root/v1.jsonl"
session="$root/session.mcap"
"$prefix/bin/modukit-host" --root "$host_root" --ops=lb \
  --record="$session" \
  --allow-topic=com.example.composed.heartbeat \
  --allow-topic=com.example.composed.status \
  --allow-topic="config/$id" \
  --log-file="$v1_log" >"$root/v1.out" 2>"$root/v1.err" || {
  echo "COMPOSED-APP FAIL: host --root ops/record/log"
  cat "$root/v1.out"; cat "$root/v1.err"; exit 1
}
grep -q "ACTIVE bundle=$id" "$root/v1.out" || { echo "COMPOSED-APP FAIL: v1 not ACTIVE"; exit 1; }
grep -q '"component":"org.modukit.host"' "$v1_log" || { echo "COMPOSED-APP FAIL: host log missing"; exit 1; }
grep -q '"message":"ACTIVE bundle=com.example.composed"' "$v1_log" || { echo "COMPOSED-APP FAIL: ACTIVE log record missing"; exit 1; }

"$prefix/bin/modukit-host" --verify-record="$session" >"$root/verify.txt" 2>&1 || {
  echo "COMPOSED-APP FAIL: verify-record"
  exit 1
}
grep -q '^record messages com.example.composed.heartbeat 1$' "$root/verify.txt" || {
  echo "COMPOSED-APP FAIL: recorded heartbeat count"
  cat "$root/verify.txt"; exit 1
}
grep -q '^record messages com.example.composed.status 1$' "$root/verify.txt" || {
  echo "COMPOSED-APP FAIL: recorded status count"
  cat "$root/verify.txt"; exit 1
}
grep -q "^record messages config/$id 1$" "$root/verify.txt" || {
  echo "COMPOSED-APP FAIL: persisted config event missing"
  cat "$root/verify.txt"; exit 1
}
python3 - "$root/verify.txt" "$id" <<'PY'
import pathlib
import sys
verify, bundle_id = sys.argv[1:3]
status = None
config_event = None
for line in pathlib.Path(verify).read_text().splitlines():
    parts = line.split(" ")
    if len(parts) == 4 and parts[0] == "record" and parts[1] == "payload":
        if parts[2] == "com.example.composed.status":
            status = bytes.fromhex(parts[3]).decode("utf-8")
        elif parts[2] == f"config/{bundle_id}":
            config_event = bytes.fromhex(parts[3]).decode("utf-8")
assert status is not None, "missing status payload"
assert status.startswith("started 0.1.0 timer="), status
timer = status.rsplit("timer=", 1)[1]
assert timer.isdigit() and int(timer) > 0, status
assert config_event == "greeting\thi\n", repr(config_event)
PY
[ $? -eq 0 ] || { echo "COMPOSED-APP FAIL: bundle status/config payload (timer/bus/config)"; exit 1; }

# Read-only machine outputs on the install root.
"$prefix/bin/modukit" status --root "$host_root" --json >"$root/status.json" 2>"$root/status.err" || {
  echo "COMPOSED-APP FAIL: status --root --json"
  exit 1
}
"$prefix/bin/modukit" graph --root "$host_root" --view declared --json >"$root/graph.json" 2>"$root/graph.err" || {
  echo "COMPOSED-APP FAIL: graph --root --json"
  exit 1
}
python3 - "$root/status.json" "$root/graph.json" "$id" <<'PY'
import json
import sys
status = json.load(open(sys.argv[1], encoding="utf-8"))
assert any(b["id"] == sys.argv[3] and b["state"] == "ACTIVE" for b in status["bundles"]), status
assert any(s["id"] == sys.argv[3] for s in status["services"]), status["services"]
graph = json.load(open(sys.argv[2], encoding="utf-8"))
assert graph["view"] == "declared", graph
assert any(e["from"] == sys.argv[3] and e["kind"] == "provides" for e in graph["edges"]), graph["edges"]
PY
[ $? -eq 0 ] || { echo "COMPOSED-APP FAIL: status/graph JSON assertions"; exit 1; }

# Replay the recorded heartbeat into the booted C++ deployment.
"$prefix/bin/modukit-host" --root "$host_root" \
  --replay="$session" --pacing=burst \
  --record="$root/replayed.mcap" \
  --allow-topic=com.example.composed.heartbeat \
  --allow-topic=com.example.composed.status \
  --allow-topic="config/$id" \
  --log-file="$root/replay.jsonl" >"$root/replay.out" 2>&1 || {
  echo "COMPOSED-APP FAIL: replay against deployment"
  cat "$root/replay.out"; exit 1
}
grep -q '^replay message topic=com.example.composed.heartbeat ' "$root/replay.out" || {
  echo "COMPOSED-APP FAIL: replay message line missing"
  cat "$root/replay.out"; exit 1
}
"$prefix/bin/modukit-host" --verify-record="$root/replayed.mcap" >"$root/replay-verify.txt" 2>&1 || {
  echo "COMPOSED-APP FAIL: verify replay record"
  exit 1
}
grep -q '^record messages com.example.composed.heartbeat 2$' "$root/replay-verify.txt" || {
  echo "COMPOSED-APP FAIL: replay record count (boot + replay)"
  cat "$root/replay-verify.txt" | grep "record messages"; exit 1
}

# Build v2, stage the update, restart, verify promotion + config persistence.
build_bundle 0.2.0 "$root/bundle-v2"
"$prefix/bin/modukit-bundle" update --root "$host_root" "$root/bundle-v2" --name v2-stage >>"$log" 2>&1 || {
  echo "COMPOSED-APP FAIL: update v2"
  tail -10 "$log"; exit 1
}
[ "$(cat "$host_root/bundles/$id/active")" = "0.1.0" ] || { echo "COMPOSED-APP FAIL: update changed active early"; exit 1; }
v2_log="$root/v2.jsonl"
v2_session="$root/v2-session.mcap"
"$prefix/bin/modukit-host" --root "$host_root" --ops=lb \
  --record="$v2_session" --allow-topic=com.example.composed.status \
  --allow-topic="config/$id" \
  --log-file="$v2_log" >"$root/v2.out" 2>"$root/v2.err" || {
  echo "COMPOSED-APP FAIL: restart to v2"
  cat "$root/v2.out"; cat "$root/v2.err"; exit 1
}
[ "$(cat "$host_root/bundles/$id/active")" = "0.2.0" ] || { echo "COMPOSED-APP FAIL: active not promoted"; exit 1; }
[ ! -e "$host_root/bundles/$id/update.pending" ] || { echo "COMPOSED-APP FAIL: pending not cleared"; exit 1; }
"$prefix/bin/modukit-host" --verify-record="$v2_session" >"$root/v2-verify.txt" 2>&1 || {
  echo "COMPOSED-APP FAIL: verify v2 status record"
  exit 1
}
python3 - "$root/v2-verify.txt" "$id" <<'PY'
import pathlib
import sys
verify, bundle_id = sys.argv[1:3]
status = None
config_event = None
for line in pathlib.Path(verify).read_text().splitlines():
    parts = line.split(" ")
    if len(parts) == 4 and parts[0] == "record" and parts[1] == "payload":
        if parts[2] == "com.example.composed.status":
            status = bytes.fromhex(parts[3]).decode("utf-8")
        elif parts[2] == f"config/{bundle_id}":
            config_event = bytes.fromhex(parts[3]).decode("utf-8")
assert status is not None and status.startswith("started 0.2.0 timer="), status
assert config_event == "greeting\thi\n", repr(config_event)
PY
[ $? -eq 0 ] || { echo "COMPOSED-APP FAIL: v2 status/config persistence"; exit 1; }

"$prefix/bin/modukit-bundle" uninstall --root "$host_root" "$id" >>"$log" 2>&1 || {
  echo "COMPOSED-APP FAIL: uninstall"
  exit 1
}
[ ! -d "$host_root/bundles/$id" ] && [ ! -d "$host_root/data/$id" ] || {
  echo "COMPOSED-APP FAIL: uninstall left trees"
  exit 1
}

echo "COMPOSED-APP PASS"
