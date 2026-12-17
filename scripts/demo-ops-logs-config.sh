#!/usr/bin/env bash
# demo-ops-logs-config (B5, adoption-last-mile v2 section 9): the operator
# read-only/config path on a real install-root deployment.
#
# Covers:
#   * explicit host log file sink (--log-file, optional --log-stderr):
#     structured JSON lines with level/seq/time/component/message, flushed on
#     shutdown; unwritable path refused at boot with a clear error;
#   * offline `modukit config set|get|list --root <host-root>`: manifest
#     `[config]` default < persisted override, undeclared key refused;
#   * host --root boot applies the persisted override through the kernel
#     config door and emits the normal `config/<bundle-id>` event (observed by
#     the host recorder allowlist);
#   * uninstall removes the data slot and its config.toml.
#
# PASS token: `demo-ops-logs-config: PASS`. Auto-SKIP only when python3 or the
# cargo toolchain is absent; a present instrument that fails is RED (C0).
set -uo pipefail
cd "$(dirname "$0")/.."

export PATH="$PWD/.pixi/envs/default/bin:$HOME/.pixi/bin:$PATH"
if ! command -v python3 >/dev/null 2>&1; then
  echo "demo-ops-logs-config: SKIP (no python3; the script bundle cannot resolve)"
  exit 0
fi
if command -v pixi >/dev/null 2>&1; then
  CARGO=(pixi run cargo)
elif command -v cargo >/dev/null 2>&1; then
  CARGO=(cargo)
else
  echo "demo-ops-logs-config: SKIP (no pixi and no cargo: no build toolchain on this box)"
  exit 0
fi

root="$PWD/out/ops-logs-config-scratch"
rm -rf "$root"
mkdir -p "$root"
log="$root/log.txt"

red() {
  echo "demo-ops-logs-config: RED ($1)"
  [ -f "$log" ] && tail -20 "$log"
  exit 1
}

"${CARGO[@]}" build -p modukit-cli -p modukit-bundle -p modukit-runtime >"$log" 2>&1 ||
  red "cargo build modukit tools"
BIN_DIR=""
for dir in "$PWD/target/debug" "$PWD/build/cargo-target/debug"; do
  if [ -x "$dir/modukit" ] && [ -x "$dir/modukit-bundle" ] && [ -x "$dir/modukit-host" ]; then
    BIN_DIR="$dir"
    break
  fi
done
[ -n "$BIN_DIR" ] || red "tool binaries missing after a green build"
CLI="$BIN_DIR/modukit"
BUNDLE="$BIN_DIR/modukit-bundle"
HOST="$BIN_DIR/modukit-host"

id="com.example.cfg-demo"
src="$root/cfg-demo"
"$CLI" new py "$src" >"$root/new.txt" 2>&1 || red "modukit new py"
python3 - "$src/modukit.toml" <<'PY'
import pathlib
import sys
path = pathlib.Path(sys.argv[1])
text = path.read_text()
insert = 'config_live = ["greeting"]\n\n[config]\ngreeting = "hello"\n\n'
assert "\n[entry]\n" in text
path.write_text(text.replace("\n[entry]\n", "\n" + insert + "[entry]\n", 1))
PY
"$BUNDLE" pack "$src" --manifest "$src/modukit.toml" >>"$log" 2>&1 || red "pack cfg-demo"
host_root="$root/host"
"$BUNDLE" install --root "$host_root" "$src" >>"$log" 2>&1 || red "install cfg-demo"

# Offline ConfigAdmin operator path: default -> override -> read/list/refuse.
default=$("$CLI" config get --root "$host_root" "$id" greeting 2>"$root/cfg-get-default.err") ||
  red "config get default"
[ "$default" = "hello" ] || red "config default was '$default', want hello"
"$CLI" config set --root "$host_root" "$id" greeting hi >"$root/cfg-set.txt" 2>&1 ||
  red "config set greeting"
[ "$("$CLI" config get --root "$host_root" "$id" greeting)" = "hi" ] ||
  red "config get did not return the persisted override"
grep -q "greeting" "$host_root/data/$id/config.toml" ||
  red "config override did not persist in <root>/data/<id>/config.toml"
grep -q "hi" "$host_root/data/$id/config.toml" ||
  red "persisted config.toml lacks the override value"
"$CLI" config list --root "$host_root" "$id" >"$root/cfg-list.txt" 2>&1 ||
  red "config list"
grep -q "greeting=hi" "$root/cfg-list.txt" || red "config list lacks the effective override"
if "$CLI" config set --root "$host_root" "$id" undeclared value >"$root/cfg-refuse.txt" 2>&1; then
  red "config set accepted an undeclared key"
fi
grep -q "not declared in bundle" "$root/cfg-refuse.txt" ||
  red "undeclared config write refused without the NotLive message"

# Host boot: log sink + persisted config event through the kernel door.
log_file="$root/host.jsonl"
stderr_file="$root/host.stderr.txt"
mcap_file="$root/config-event.mcap"
"$HOST" --root "$host_root" --ops=lb \
  --record="$mcap_file" --allow-topic="config/$id" \
  --log-file="$log_file" --log-stderr >"$root/host.out" 2>"$stderr_file"
rc=$?
cat "$root/host.out" || true
[ "$rc" -eq 0 ] || red "root host with log sink/config event exited $rc"
[ -s "$log_file" ] || red "log sink file was not written"
python3 - "$log_file" "$stderr_file" "$id" <<'PY'
import json
import pathlib
import sys
records = [json.loads(line) for line in pathlib.Path(sys.argv[1]).read_text().splitlines() if line.strip()]
assert records, "no structured log records"
for rec in records:
    for key in ("level", "seq", "time", "component", "message"):
        assert key in rec, (rec, key)
assert any(
    rec["component"] == "org.modukit.host"
    and rec["level"] == "INFO"
    and f"ACTIVE bundle={sys.argv[3]}" in rec["message"]
    for rec in records
), records
assert any("org.modukit.host" in line and "ACTIVE bundle=" in line
           for line in pathlib.Path(sys.argv[2]).read_text().splitlines()), "stderr mirror missing"
print("LOG-SINK PASS")
PY
rc=$?
[ "$rc" -eq 0 ] || red "log sink assertions failed"

verify="$root/config-event.verify.txt"
"$HOST" --verify-record="$mcap_file" >"$verify" 2>&1 || red "verify config event recording"
grep -q "^record messages config/$id 1$" "$verify" ||
  { cat "$verify"; red "host boot did not emit one config/$id event for the persisted override"; }

# Unwritable log sink path fails clearly at boot.
if "$HOST" --root "$host_root" --ops=lb \
    --log-file="$root/no-such-dir/host.jsonl" >"$root/bad-log.out" 2>&1; then
  red "host accepted an unwritable log sink path"
fi
grep -q "log sink" "$root/bad-log.out" ||
  { cat "$root/bad-log.out"; red "unwritable log sink failure lacked the clear message"; }

# Uninstall removes the data slot (including config.toml).
"$BUNDLE" uninstall --root "$host_root" "$id" >>"$log" 2>&1 || red "uninstall cfg-demo"
[ ! -d "$host_root/data/$id" ] || red "uninstall left the data/config slot"
if "$CLI" config get --root "$host_root" "$id" greeting >"$root/after-uninstall.txt" 2>&1; then
  red "config get still succeeded after uninstall"
fi

echo "demo-ops-logs-config: PASS"
