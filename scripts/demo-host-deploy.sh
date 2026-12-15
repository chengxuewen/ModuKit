#!/usr/bin/env bash
# demo-host-deploy (O3, PLAN §10): multi-manifest host boot DAG over three
# exe script bundles across two start levels (provider level 0; consumer and
# observer level 10). Asserts the observed start order, the reverse stop
# order on SIGTERM, that a bundle whose provider failed parks RESOLVED rather
# than starts, that --ops still works over a multi-bundle host, and that the
# single-manifest path still works. Auto-SKIP only when the fixture
# instrument (python3) or the cargo toolchain is absent; a present instrument
# that fails is RED (C0).
set -uo pipefail
cd "$(dirname "$0")/.."

export PATH="$PWD/.pixi/envs/default/bin:$HOME/.pixi/bin:$PATH"
if ! command -v python3 >/dev/null 2>&1; then
  echo "demo-host-deploy: SKIP (no python3; the exe script fixtures cannot resolve)"
  exit 0
fi
if command -v pixi >/dev/null 2>&1; then
  CARGO=(pixi run cargo)
elif command -v cargo >/dev/null 2>&1; then
  CARGO=(cargo)
else
  echo "demo-host-deploy: SKIP (no pixi and no cargo: no build toolchain on this box)"
  exit 0
fi

root="$PWD/out/host-deploy-scratch"
rm -rf "$root"
mkdir -p "$root"
log="$root/log.txt"

red() {
  echo "demo-host-deploy: RED ($1)"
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

for name in deploy-provider deploy-consumer deploy-observer; do
  "$CLI" new py "$root/scaffolds/$name" >"$root/new-$name.txt" 2>&1 ||
    red "modukit new py ($name)"
done

deploy="$root/deploy"
mkdir -p "$deploy"
cp "$root/scaffolds/deploy-provider/bundle_runtime.py" "$deploy/bundle_runtime.py"
cp "$root/scaffolds/deploy-provider/echo.py" "$deploy/provider.py"
cp "$root/scaffolds/deploy-consumer/echo.py" "$deploy/consumer.py"
cp "$root/scaffolds/deploy-observer/echo.py" "$deploy/observer.py"

python3 - "$root" <<'PY'
import pathlib
import sys

root = pathlib.Path(sys.argv[1])
runner = ""
for line in (root / "scaffolds" / "deploy-provider" / "modukit.toml").read_text().splitlines():
    if line.startswith("runner = "):
        runner = line.split("=", 1)[1].strip().strip('"')
assert runner, "scaffolded manifest carries no runner"


def manifest(name: str, bundle_id: str, level: int, extra: str) -> str:
    return (
        f'id = "{bundle_id}"\n'
        'version = "0.1.0"\n'
        f"start_level = {level}\n\n"
        "[entry]\n"
        'kind = "exe"\n'
        f'artifact = "{name}.py"\n'
        f'runner = "{runner}"\n\n'
        f"{extra}"
    )


deploy = root / "deploy"
(deploy / "provider.toml").write_text(
    manifest(
        "provider",
        "com.example.deploy-provider",
        0,
        '[[provides]]\nservice = "com.example.deploy-provider"\n',
    )
)
(deploy / "consumer.toml").write_text(
    manifest(
        "consumer",
        "com.example.deploy-consumer",
        10,
        '[[provides]]\nservice = "com.example.deploy-consumer"\n\n'
        '[[requires]]\nservice = "com.example.deploy-provider"\nrequired = true\n',
    )
)
(deploy / "observer.toml").write_text(
    manifest(
        "observer",
        "com.example.deploy-observer",
        10,
        '[[provides]]\nservice = "com.example.deploy-observer"\n',
    )
)
PY

# Run 1: healthy deploy directory; observe start order and SIGTERM stop order.
host_log="$root/host.log"
"$HOST" "$deploy" >"$host_log" 2>&1 &
host_pid=$!
deadline=$((SECONDS + 20))
while [ "$(grep -c '^modukit-host: ACTIVE bundle=' "$host_log" 2>/dev/null || true)" -lt 3 ]; do
  if ! kill -0 "$host_pid" 2>/dev/null; then
    cat "$host_log" || true
    red "host exited before three ACTIVE lines"
  fi
  if [ "$SECONDS" -ge "$deadline" ]; then
    kill -KILL "$host_pid" 2>/dev/null || true
    cat "$host_log" || true
    red "timed out waiting for three ACTIVE lines"
  fi
  sleep 0.1
done
kill -TERM "$host_pid"
wait "$host_pid"
rc=$?
cat "$host_log" || true
[ "$rc" -eq 0 ] || red "host exited $rc after SIGTERM"

start_order=$(grep '^modukit-host: ACTIVE bundle=' "$host_log" | sed 's/^modukit-host: ACTIVE bundle=//')
want_start=$(printf '%s\n' \
  com.example.deploy-provider \
  com.example.deploy-consumer \
  com.example.deploy-observer)
[ "$start_order" = "$want_start" ] ||
  red "start order mismatch: got [$(printf '%s' "$start_order" | tr '\n' ' ')]"

stop_order=$(grep '^modukit-host: stopped bundle=' "$host_log" | sed 's/^modukit-host: stopped bundle=//')
want_stop=$(printf '%s\n' \
  com.example.deploy-observer \
  com.example.deploy-consumer \
  com.example.deploy-provider)
[ "$stop_order" = "$want_stop" ] ||
  red "stop order mismatch: got [$(printf '%s' "$stop_order" | tr '\n' ' ')]"

# Run 2: single-manifest path stays working (one manifest, --ops=lb).
single=$("$HOST" "$deploy/observer.toml" --ops=lb 2>&1)
rc=$?
[ "$rc" -eq 0 ] || {
  printf '%s\n' "$single"
  red "single-manifest host exited $rc"
}
case "$single" in
  *"modukit-host: ACTIVE bundle=com.example.deploy-observer"*) ;;
  *) printf '%s\n' "$single"; red "single-manifest host did not print ACTIVE" ;;
esac

# Run 3: provider fails at resolve (bad runner); its consumer must park
# RESOLVED, never start; observer still starts; --ops=lb + dm stay usable.
broken="$root/deploy-broken"
cp -r "$deploy" "$broken"
python3 - "$broken" <<'PY'
import pathlib
import sys

path = pathlib.Path(sys.argv[1]) / "provider.toml"
lines = path.read_text().splitlines()
out = []
for line in lines:
    if line.startswith("runner = "):
        out.append('runner = "/nonexistent/modukit-runner"')
    else:
        out.append(line)
path.write_text("\n".join(out) + "\n")
PY

ops=$("$HOST" "$broken" --ops=lb 2>&1)
rc=$?
printf '%s\n' "$ops"
[ "$rc" -eq 0 ] || red "multi-bundle --ops=lb exited $rc"
case "$ops" in
  *$'com.example.deploy-provider\tFAILED\texe'*) ;;
  *) red "--ops=lb lacks the FAILED provider line" ;;
esac
case "$ops" in
  *$'com.example.deploy-consumer\tRESOLVED\texe'*) ;;
  *) red "--ops=lb lacks the parked RESOLVED consumer line" ;;
esac
case "$ops" in
  *$'com.example.deploy-observer\tACTIVE\texe'*) ;;
  *) red "--ops=lb lacks the ACTIVE observer line" ;;
esac
case "$ops" in
  *"ACTIVE bundle=com.example.deploy-consumer"*)
    red "consumer started despite its provider failing" ;;
esac

dm=$("$HOST" "$broken" --ops=dm 2>&1)
rc=$?
[ "$rc" -eq 0 ] || {
  printf '%s\n' "$dm"
  red "multi-bundle --ops=dm exited $rc"
}
case "$dm" in
  *$'com.example.deploy-consumer\tcom.example.deploy-provider\tstop\tpresent=false'*) ;;
  *) printf '%s\n' "$dm"; red "--ops=dm lacks the absent provider row" ;;
esac
echo "demo-host-deploy: PASS"
