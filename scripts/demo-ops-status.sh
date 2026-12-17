#!/usr/bin/env bash
# demo-ops-status (O1, PLAN §10; B4 dl visibility): run `modukit status`
# against a scaffolded py script bundle (exe placement) and against a
# compiled dl bundle (in-process placement), requiring the one-screen
# snapshot to carry the known service id, ACTIVE bundle line and counters.
# Mixed dl + exe inputs refuse explicitly (no composite executor). Auto-SKIP
# only when the fixture instrument (python3/cc) or cargo is absent; a present
# instrument that fails is RED (C0).
set -uo pipefail
cd "$(dirname "$0")/.."

export PATH="$PWD/.pixi/envs/default/bin:$HOME/.pixi/bin:$PATH"
if ! command -v python3 >/dev/null 2>&1; then
  echo "demo-ops-status: SKIP (no python3; the exe script fixture cannot resolve)"
  exit 0
fi
if ! command -v cc >/dev/null 2>&1; then
  echo "demo-ops-status: SKIP (no cc; the dl fixture cannot compile)"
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

# B4: dl-only visibility (in-process kernel) + installed root.
dl_bundle="$root/dl-bundle"
mkdir -p "$dl_bundle/gen"
cat >"$dl_bundle/gen/bundle_identity.h" <<'EOF'
#define MODUKIT_BUNDLE_ID "com.example.dl-status"
#define MODUKIT_BUNDLE_VERSION "0.1.0"
EOF
cc -shared -fPIC -I "$PWD/contracts" -I "$dl_bundle/gen" \
  -o "$dl_bundle/libdlhello.so" test-bundles/c/c-example/src/hello.c >>"$log" 2>&1 ||
  red "compile dl fixture"
"$BUNDLE" pack "$dl_bundle" --id com.example.dl-status --version 0.1.0 \
  --artifact libdlhello.so >>"$log" 2>&1 || red "pack dl fixture"
dl_manifest="$dl_bundle/modukit.toml"
dl_json="$root/dl-status.json"
"$CLI" status --json "$dl_manifest" >"$dl_json" 2>"$root/dl-status.err" ||
  { cat "$root/dl-status.err"; red "modukit status --json on dl exited non-zero"; }
python3 - "$dl_json" <<'PY'
import json
import sys

data = json.load(open(sys.argv[1], encoding="utf-8"))
assert data["bundles"][0]["id"] == "com.example.dl-status", data.get("bundles")
assert data["bundles"][0]["placement"] == "dl", data.get("bundles")
assert data["bundles"][0]["state"] == "ACTIVE", data.get("bundles")
assert any(s["id"] == "com.example.dl-status" for s in data["services"]), data.get("services")
print("STATUS-DL-JSON PASS")
PY
rc=$?
[ "$rc" -eq 0 ] || red "status dl JSON assertions failed"
"$BUNDLE" install --root "$root/dl-host" "$dl_bundle" >>"$log" 2>&1 ||
  red "install dl fixture"
"$CLI" status --root "$root/dl-host" --json >"$root/dl-root.json" 2>"$root/dl-root.err" ||
  { cat "$root/dl-root.err"; red "modukit status --root --json on dl exited non-zero"; }
python3 - "$root/dl-root.json" <<'PY'
import json
import sys

data = json.load(open(sys.argv[1], encoding="utf-8"))
assert any(b["id"] == "com.example.dl-status" and b["placement"] == "dl" and b["state"] == "ACTIVE"
           for b in data["bundles"]), data
print("STATUS-DL-ROOT-JSON PASS")
PY
rc=$?
[ "$rc" -eq 0 ] || red "status dl --root JSON assertions failed"

# B4 negative: mixed dl + exe refuses explicitly; unsupported placement names itself.
if "$CLI" status "$manifest" "$dl_manifest" >"$root/mixed-status.txt" 2>&1; then
  red "status accepted a mixed dl + exe input"
fi
grep -q "refuses mixed dl + exe" "$root/mixed-status.txt" ||
  { cat "$root/mixed-status.txt"; red "status mixed refusal lacked the documented message"; }
wasm_manifest="$root/wasm.toml"
cat >"$wasm_manifest" <<EOF
id = "com.example.wasm"
version = "0.1.0"
[entry]
kind = "wasm"
artifact = "$root/libwasm.wasm"
EOF
if "$CLI" status "$wasm_manifest" >"$root/wasm-status.txt" 2>&1; then
  red "status accepted a wasm manifest"
fi
grep -q "status serves dl and exe manifests only" "$root/wasm-status.txt" ||
  { cat "$root/wasm-status.txt"; red "status wasm refusal lacked the documented message"; }

echo "demo-ops-status: PASS"
