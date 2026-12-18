#!/usr/bin/env bash
# demo-install-root (B4, adoption-last-mile v2 section 9): modukit-host
# install-root deployment + update activation state model.
#
# Proves:
#   normal upgrade: install v1 -> host --root ACTIVE -> update v2 -> host
#     --root starts v2, promotes active=0.2.0, clears update.pending;
#   host exit (ops and SIGTERM loop) leaves the disk install tree intact;
#   promotion-crash window: active=0.2.0 + pending=0.2.0 boots and clears;
#   rollback pointer switch: active=0.1.0 boots old version without pending;
#   corrupt/missing pending -> refusal, old active retained (no fallback);
#   corrupt/missing/ambiguous active -> refusal, no guess;
#   failed start of pending target -> refusal, old active kept, pending kept;
#   modukit-bundle uninstall removes install + data trees (both markers go).
#
# PASS token: `demo-install-root: PASS`. Auto-SKIP only when python3 or the
# cargo toolchain is absent; a present instrument that fails is RED (C0).
set -uo pipefail
cd "$(dirname "$0")/.."

export PATH="$PWD/.pixi/envs/default/bin:$HOME/.pixi/bin:$PATH"
if ! command -v python3 >/dev/null 2>&1; then
  echo "demo-install-root: SKIP (no python3; the script bundle cannot resolve)"
  exit 0
fi
if command -v pixi >/dev/null 2>&1; then
  CARGO=(pixi run cargo)
elif command -v cargo >/dev/null 2>&1; then
  CARGO=(cargo)
else
  echo "demo-install-root: SKIP (no pixi and no cargo: no build toolchain on this box)"
  exit 0
fi

root="$PWD/out/install-root-scratch"
rm -rf "$root"
mkdir -p "$root"
log="$root/log.txt"

red() {
  echo "demo-install-root: RED ($1)"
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
export PATH="$BIN_DIR:$PATH"

id="com.example.py-v1"
host_root="$root/host"
src1="$root/py-v1"
"$CLI" new py "$src1" >"$root/new.txt" 2>&1 || red "modukit new py"
"$BUNDLE" pack "$src1" --manifest "$src1/modukit.toml" >"$root/pack1.txt" 2>&1 ||
  red "pack v1"
"$BUNDLE" install --root "$host_root" "$src1" >"$root/install.txt" 2>&1 ||
  red "install v1"
id_dir="$host_root/bundles/$id"
[ "$(cat "$id_dir/active")" = "0.1.0" ] || red "install did not establish active=0.1.0"
[ ! -e "$id_dir/update.pending" ] || red "install wrote update.pending unexpectedly"

# 1. Normal boot from install root (ops mode) + disk tree survives host exit.
"$HOST" --root "$host_root" --ops=lb >"$root/boot-v1.txt" 2>&1 ||
  { cat "$root/boot-v1.txt"; red "host --root v1 exited non-zero"; }
grep -q "ACTIVE bundle=$id" "$root/boot-v1.txt" ||
  { cat "$root/boot-v1.txt"; red "v1 did not become ACTIVE"; }
[ -f "$id_dir/0.1.0/modukit.toml" ] || red "host exit removed the installed tree"

# 2. SIGTERM host loop also leaves the disk tree intact.
"$HOST" --root "$host_root" >"$root/loop.txt" 2>&1 &
host_pid=$!
deadline=$((SECONDS + 20))
while [ "$(grep -c "^modukit-host: ACTIVE bundle=$id" "$root/loop.txt" 2>/dev/null || true)" -lt 1 ]; do
  if ! kill -0 "$host_pid" 2>/dev/null; then
    cat "$root/loop.txt" || true
    red "host loop exited before ACTIVE"
  fi
  if [ "$SECONDS" -ge "$deadline" ]; then
    kill -KILL "$host_pid" 2>/dev/null || true
    cat "$root/loop.txt" || true
    red "host loop timed out waiting for ACTIVE"
  fi
  sleep 0.1
done
kill -TERM "$host_pid"
wait "$host_pid"
rc=$?
[ "$rc" -eq 0 ] || { cat "$root/loop.txt"; red "host loop exited $rc on SIGTERM"; }
[ -f "$id_dir/0.1.0/modukit.toml" ] || red "host loop SIGTERM removed the installed tree"

# Build v2 (manifest + script report version 0.2.0) and stage update.
src2="$root/py-v2"
cp -r "$src1" "$src2"
python3 - "$src2" <<'PY'
import pathlib
import sys
base = pathlib.Path(sys.argv[1])
for name in ("modukit.toml", "echo.py"):
    path = base / name
    path.write_text(path.read_text().replace("0.1.0", "0.2.0"))
PY
"$BUNDLE" pack "$src2" --manifest "$src2/modukit.toml" >"$root/pack2.txt" 2>&1 || red "pack v2"
"$BUNDLE" update --root "$host_root" "$src2" --name "v2-stage" >"$root/update.txt" 2>&1 ||
  red "stage update v2"
[ "$(cat "$id_dir/active")" = "0.1.0" ] || red "update changed active before boot"
[ "$(cat "$id_dir/update.pending")" = "0.2.0" ] || red "update did not write pending=0.2.0"
mkdir -p "$host_root/data/$id"
printf 'keep\n' > "$host_root/data/$id/keep.txt"

# 3. Restart: pending target starts, active promotes, pending clears.
"$HOST" --root "$host_root" --ops=lb >"$root/boot-v2.txt" 2>&1 ||
  { cat "$root/boot-v2.txt"; red "host --root v2 exited non-zero"; }
grep -q "ACTIVE bundle=$id" "$root/boot-v2.txt" || red "v2 did not become ACTIVE"
[ "$(cat "$id_dir/active")" = "0.2.0" ] || red "v2 start did not promote active=0.2.0"
[ ! -e "$id_dir/update.pending" ] || red "v2 start did not clear update.pending"
[ -f "$host_root/data/$id/keep.txt" ] || red "update removed the data slot"

# 4. Promotion-crash window: active and pending both name 0.2.0; re-boot is idempotent.
printf '0.2.0\n' > "$id_dir/update.pending"
"$HOST" --root "$host_root" --ops=lb >"$root/boot-crash.txt" 2>&1 ||
  { cat "$root/boot-crash.txt"; red "promotion-crash window restart failed"; }
[ "$(cat "$id_dir/active")" = "0.2.0" ] || red "promotion-crash restart lost active"
[ ! -e "$id_dir/update.pending" ] || red "promotion-crash restart did not clear pending"

# 5. Rollback pointer switch: active=0.1.0 starts the old version.
tmp_active="$id_dir/active.tmp.switch"
printf '0.1.0\n' > "$tmp_active"
mv "$tmp_active" "$id_dir/active"
"$HOST" --root "$host_root" --ops=lb >"$root/boot-rollback.txt" 2>&1 ||
  { cat "$root/boot-rollback.txt"; red "rollback boot failed"; }
grep -q "ACTIVE bundle=$id" "$root/boot-rollback.txt" || red "rollback did not start ACTIVE"
[ "$(cat "$id_dir/active")" = "0.1.0" ] || red "rollback active pointer changed unexpectedly"
# restore v2 active for the following checks
printf '0.2.0\n' > "$id_dir/active.tmp.switch"
mv "$id_dir/active.tmp.switch" "$id_dir/active"

# 6. Invalid pending targets: refusal, old active retained, no fallback, pending kept.
expect_refusal() { # <label> <grep-pattern>
  local label="$1" pattern="$2"
  if "$HOST" --root "$host_root" --ops=lb >"$root/refuse.txt" 2>&1; then
    cat "$root/refuse.txt"
    red "$label: host accepted an invalid root state"
  fi
  grep -q "$pattern" "$root/refuse.txt" || { cat "$root/refuse.txt"; red "$label: refusal message missing '$pattern'"; }
  if grep -q "ACTIVE bundle=" "$root/refuse.txt"; then
    red "$label: host fell back to starting a bundle"
  fi
}
printf '9.9.9\n' > "$id_dir/update.pending"
expect_refusal "missing pending target" "directory is missing"
[ "$(cat "$id_dir/active")" = "0.2.0" ] || red "missing pending changed old active"
[ "$(cat "$id_dir/update.pending")" = "9.9.9" ] || red "missing pending was cleared"
printf '../escape\n' > "$id_dir/update.pending"
expect_refusal "corrupt pending marker" "must be numeric dot-separated segments"
: > "$id_dir/update.pending"
expect_refusal "empty pending marker" "is empty"
rm -f "$id_dir/update.pending"

# 7. Missing/corrupt/ambiguous active with multiple versions installed.
rm -f "$id_dir/active"
expect_refusal "ambiguous versions without active" "multiple installed versions"
printf '9.9.9\n' > "$id_dir/active"
expect_refusal "missing active target" "directory is missing"
: > "$id_dir/active"
expect_refusal "empty active marker" "is empty"
printf '0.2.0\n' > "$id_dir/active"

# 8. Failed start of pending target: old active kept, pending kept (no promotion).
src3="$root/py-v3"
cp -r "$src2" "$src3"
python3 - "$src3" <<'PY'
import pathlib
import sys
base = pathlib.Path(sys.argv[1])
for name in ("modukit.toml", "echo.py"):
    path = base / name
    text = path.read_text().replace("0.2.0", "0.3.0")
    if name == "modukit.toml":
        lines = []
        for line in text.splitlines():
            if line.startswith("runner = "):
                lines.append('runner = "/nonexistent/modukit-python"')
            else:
                lines.append(line)
        text = "\n".join(lines) + "\n"
    path.write_text(text)
PY
"$BUNDLE" pack "$src3" --manifest "$src3/modukit.toml" >"$root/pack3.txt" 2>&1 || red "pack v3"
"$BUNDLE" update --root "$host_root" "$src3" --name "v3-stage" >"$root/update3.txt" 2>&1 ||
  red "stage update v3"
expect_refusal "failed pending start" "resolve bundle=$id"
[ "$(cat "$id_dir/active")" = "0.2.0" ] || red "failed start promoted/changed active"
[ "$(cat "$id_dir/update.pending")" = "0.3.0" ] || red "failed start cleared pending"
rm -f "$id_dir/update.pending"

# 9. Uninstall removes install + data trees (both markers included).
"$BUNDLE" uninstall --root "$host_root" "$id" >"$root/uninstall.txt" 2>&1 || red "uninstall"
[ ! -d "$id_dir" ] || red "uninstall left the install tree"
[ ! -d "$host_root/data/$id" ] || red "uninstall left the data slot"

echo "demo-install-root: PASS"
