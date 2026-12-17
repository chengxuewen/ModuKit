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

"${CARGO[@]}" build -p modukit-cli -p modukit-bundle >"$log" 2>&1 ||
  red "cargo build -p modukit-cli -p modukit-bundle"
CLI=""
BUNDLE=""
for dir in "$PWD/target/debug" "$PWD/build/cargo-target/debug"; do
  if [ -z "$CLI" ] && [ -x "$dir/modukit" ]; then CLI="$dir/modukit"; fi
  if [ -z "$BUNDLE" ] && [ -x "$dir/modukit-bundle" ]; then BUNDLE="$dir/modukit-bundle"; fi
done
[ -n "$CLI" ] || red "no modukit binary after a green build"
[ -n "$BUNDLE" ] || red "no modukit-bundle binary after a green build"

"$CLI" new py "$root/status-demo" >"$root/new.txt" 2>&1 || red "modukit new py"
manifest="$root/status-demo/modukit.toml"
out=$("$CLI" status "$manifest" 2>&1)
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

# B5: machine JSON output on a single manifest.
json="$root/status.json"
"$CLI" status --json "$manifest" >"$json" 2>"$root/status-json.err" ||
  red "modukit status --json exited non-zero"
python3 - "$json" <<'PY'
import json
import sys

data = json.load(open(sys.argv[1], encoding="utf-8"))
assert data["bundles"][0]["id"] == "com.example.status-demo", data.get("bundles")
assert data["bundles"][0]["state"] == "ACTIVE", data.get("bundles")
assert any(s["id"] == "com.example.status-demo" for s in data["services"]), data.get("services")
assert "counters" in data and "ledger" in data and "topics" in data, data.keys()
print("STATUS-JSON PASS")
PY
rc=$?
[ "$rc" -eq 0 ] || red "status --json assertions failed"

# B5: install-root input (read-only status over an installed exe bundle).
"$BUNDLE" pack "$root/status-demo" --manifest "$manifest" >>"$log" 2>&1 ||
  red "pack status-demo manifest mode"
"$BUNDLE" install --root "$root/status-host" "$root/status-demo" >>"$log" 2>&1 ||
  red "install status-demo"
root_json="$root/status-root.json"
"$CLI" status --root "$root/status-host" --json >"$root_json" 2>"$root/status-root.err" ||
  red "modukit status --root --json exited non-zero"
python3 - "$root_json" <<'PY'
import json
import sys

data = json.load(open(sys.argv[1], encoding="utf-8"))
assert any(b["id"] == "com.example.status-demo" and b["state"] == "ACTIVE" for b in data["bundles"]), data
print("STATUS-ROOT-JSON PASS")
PY
rc=$?
[ "$rc" -eq 0 ] || red "status --root --json assertions failed"

# B5: multiple manifests in one status invocation.
"$CLI" new py "$root/status-two" >"$root/new-two.txt" 2>&1 || red "modukit new py (second)"
multi_json="$root/status-multi.json"
"$CLI" status --json "$manifest" "$root/status-two/modukit.toml" >"$multi_json" 2>"$root/status-multi.err" ||
  red "multi-manifest status exited non-zero"
python3 - "$multi_json" <<'PY'
import json
import sys

data = json.load(open(sys.argv[1], encoding="utf-8"))
ids = sorted(b["id"] for b in data["bundles"])
assert ids == ["com.example.status-demo", "com.example.status-two"], ids
print("STATUS-MULTI-JSON PASS")
PY
rc=$?
[ "$rc" -eq 0 ] || red "multi-manifest status assertions failed"

# B5 negative: a dl manifest is refused (no fabricated status).
dl_manifest="$root/dl.toml"
cat >"$dl_manifest" <<EOF
id = "com.example.dl"
version = "0.1.0"
[entry]
kind = "dl"
artifact = "$root/status-demo/echo.py"
EOF
if "$CLI" status "$dl_manifest" >"$root/dl-status.txt" 2>&1; then
  red "status accepted a dl manifest"
fi
grep -q "status serves exe manifests only" "$root/dl-status.txt" ||
  red "status dl refusal lacked the documented message"

echo "demo-ops-status: PASS"
