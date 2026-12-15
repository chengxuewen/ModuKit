#!/usr/bin/env bash
# demo-ops-status (O1, PLAN §10): run `modukit status <manifest.toml>`
# against a scaffolded py script bundle (exe placement - O1 serves exe
# only) and require the one-screen snapshot to carry the known service id,
# the ACTIVE bundle line, and the counters line. Auto-SKIP only when the
# fixture instrument (python3) or the cargo toolchain is absent; a present
# instrument that fails is RED (C0).
set -uo pipefail
cd "$(dirname "$0")/.."

export PATH="$PWD/.pixi/envs/default/bin:$HOME/.pixi/bin:$PATH"
if ! command -v python3 >/dev/null 2>&1; then
  echo "demo-ops-status: SKIP (no python3; the exe script fixture cannot resolve)"
  exit 0
fi
if command -v pixi >/dev/null 2>&1; then
  CARGO=(pixi run cargo)
elif command -v cargo >/dev/null 2>&1; then
  CARGO=(cargo)
else
  echo "demo-ops-status: SKIP (no pixi and no cargo: no build toolchain on this box)"
  exit 0
fi

root="$PWD/out/ops-status-scratch"
rm -rf "$root"
mkdir -p "$root"
log="$root/log.txt"

red() {
  echo "demo-ops-status: RED ($1)"
  [ -f "$log" ] && tail -15 "$log"
  exit 1
}

"${CARGO[@]}" build -p modukit-cli >"$log" 2>&1 || red "cargo build -p modukit-cli"
CLI=""
for dir in "$PWD/target/debug" "$PWD/build/cargo-target/debug"; do
  if [ -z "$CLI" ] && [ -x "$dir/modukit" ]; then CLI="$dir/modukit"; fi
done
[ -n "$CLI" ] || red "no modukit binary after a green build"

"$CLI" new py "$root/status-demo" >"$root/new.txt" 2>&1 || red "modukit new py"
out=$("$CLI" status "$root/status-demo/modukit.toml" 2>&1)
rc=$?
[ "$rc" -eq 0 ] || {
  printf '%s\n' "$out"
  red "modukit status exited $rc"
}
printf '%s\n' "$out"
case "$out" in
  *"bundle com.example.status-demo state=ACTIVE"*) ;;
  *) red "status output lacks the ACTIVE bundle line" ;;
esac
case "$out" in
  *"service com.example.status-demo"*) ;;
  *) red "status output lacks the known service id" ;;
esac
case "$out" in
  *"counters "*) ;;
  *) red "status output lacks the counters line" ;;
esac
echo "demo-ops-status: PASS"
