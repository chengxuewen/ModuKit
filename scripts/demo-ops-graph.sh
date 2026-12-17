#!/usr/bin/env bash
# demo-ops-graph (O1, PLAN §10): two scaffolded py script bundles with
# hand-written requires/provides corrections. `graph --view declared`
# reads the manifests without booting; `--view observed` boots both through
# the Supervisor; the default `diff` view reports the known dead declaration
# (ghost provides), the dead requirement (missing optional service), and the
# observed undeclared consumer service. Auto-SKIP only when the fixture
# instrument (python3) or the cargo toolchain is absent; a present instrument
# that fails is RED (C0).
set -uo pipefail
cd "$(dirname "$0")/.."

export PATH="$PWD/.pixi/envs/default/bin:$HOME/.pixi/bin:$PATH"
if ! command -v python3 >/dev/null 2>&1; then
  echo "demo-ops-graph: SKIP (no python3; the exe script fixture cannot resolve)"
  exit 0
fi
if command -v pixi >/dev/null 2>&1; then
  CARGO=(pixi run cargo)
elif command -v cargo >/dev/null 2>&1; then
  CARGO=(cargo)
else
  echo "demo-ops-graph: SKIP (no pixi and no cargo: no build toolchain on this box)"
  exit 0
fi

root="$PWD/out/ops-graph-scratch"
rm -rf "$root"
mkdir -p "$root"
log="$root/log.txt"

red() {
  echo "demo-ops-graph: RED ($1)"
  [ -f "$log" ] && tail -15 "$log"
  exit 1
}

"${CARGO[@]}" build -p modukit-cli >"$log" 2>&1 || red "cargo build -p modukit-cli"
CLI=""
for dir in "$PWD/target/debug" "$PWD/build/cargo-target/debug"; do
  if [ -z "$CLI" ] && [ -x "$dir/modukit" ]; then CLI="$dir/modukit"; fi
done
[ -n "$CLI" ] || red "no modukit binary after a green build"

"$CLI" new py "$root/graph-provider" >"$root/new-provider.txt" 2>&1 ||
  red "modukit new py (provider)"
"$CLI" new py "$root/graph-consumer" >"$root/new-consumer.txt" 2>&1 ||
  red "modukit new py (consumer)"
cat >>"$root/graph-provider/modukit.toml" <<'EOF'

[[provides]]
service = "com.example.graph-provider"

[[provides]]
service = "com.example.graph-ghost"
EOF
cat >>"$root/graph-consumer/modukit.toml" <<'EOF'

[[requires]]
service = "com.example.graph-provider"
required = true

[[requires]]
service = "com.example.graph-missing"
required = false
EOF

mp="$root/graph-provider/modukit.toml"
mc="$root/graph-consumer/modukit.toml"

declared=$("$CLI" graph --view declared "$mp" "$mc" 2>&1)
rc=$?
[ "$rc" -eq 0 ] || {
  printf '%s\n' "$declared"
  red "graph --view declared exited $rc"
}
printf '%s\n' "$declared"
case "$declared" in
  *"edge com.example.graph-provider provides com.example.graph-ghost"*) ;;
  *) red "declared view lacks the ghost provides edge" ;;
esac
case "$declared" in
  *"edge com.example.graph-consumer requires com.example.graph-provider"*) ;;
  *) red "declared view lacks the consumer requires edge" ;;
esac

observed=$("$CLI" graph --view observed "$mp" "$mc" 2>&1)
rc=$?
[ "$rc" -eq 0 ] || {
  printf '%s\n' "$observed"
  red "graph --view observed exited $rc"
}
printf '%s\n' "$observed"
case "$observed" in
  *"service com.example.graph-provider"*) ;;
  *) red "observed view lacks the provider service" ;;
esac
case "$observed" in
  *"service com.example.graph-consumer"*) ;;
  *) red "observed view lacks the consumer service" ;;
esac
case "$observed" in
  *"edge com.example.graph-provider provides com.example.graph-provider"*) ;;
  *) red "observed view lacks the matched provides edge" ;;
esac
case "$observed" in
  *"ledger retained="*) ;;
  *) red "observed view lacks the ledger summary" ;;
esac
case "$observed" in
  *"ledger seq="*" ts="*) ;;
  *) red "observed view lacks edge timestamps" ;;
esac
case "$observed" in
  *"counters registry_acquires="*) ;;
  *) red "observed view lacks the surfaced counters" ;;
esac

diff=$("$CLI" graph "$mp" "$mc" 2>&1)
rc=$?
[ "$rc" -eq 0 ] || {
  printf '%s\n' "$diff"
  red "graph (default diff) exited $rc"
}
printf '%s\n' "$diff"
case "$diff" in
  *"diff declared-not-observed provides com.example.graph-provider com.example.graph-ghost"*) ;;
  *) red "diff lacks the dead provides declaration" ;;
esac
case "$diff" in
  *"diff declared-not-observed requires com.example.graph-consumer com.example.graph-missing"*) ;;
  *) red "diff lacks the dead requires declaration" ;;
esac
case "$diff" in
  *"diff observed-undeclared com.example.graph-consumer"*) ;;
  *) red "diff lacks the undeclared observed service" ;;
esac
# B5: machine graph export formats (dot, mermaid, json) on the same fixture.
dot=$("$CLI" graph --view declared --format dot "$mp" "$mc" 2>&1)
rc=$?
[ "$rc" -eq 0 ] || {
  printf '%s\n' "$dot"
  red "graph --format dot exited $rc"
}
case "$dot" in
  *"digraph modukit_graph {"*) ;;
  *) printf '%s\n' "$dot"; red "dot graph lacks the digraph header" ;;
esac
case "$dot" in
  *"label=\"provides\""*) ;;
  *) printf '%s\n' "$dot"; red "dot graph lacks provides edges" ;;
esac
case "$dot" in
  *"label=\"requires\""*) ;;
  *) printf '%s\n' "$dot"; red "dot graph lacks requires edges" ;;
esac

mermaid=$("$CLI" graph --view observed --format mermaid "$mp" "$mc" 2>&1)
rc=$?
[ "$rc" -eq 0 ] || {
  printf '%s\n' "$mermaid"
  red "graph --format mermaid exited $rc"
}
case "$mermaid" in
  *"flowchart LR"*"provides"*) ;;
  *) printf '%s\n' "$mermaid"; red "mermaid graph lacks nodes/edges" ;;
esac

graph_json="$root/graph.json"
"$CLI" graph --view diff --json "$mp" "$mc" >"$graph_json" 2>"$root/graph-json.err" ||
  red "graph --json exited non-zero"
python3 - "$graph_json" <<'PY'
import json
import sys

data = json.load(open(sys.argv[1], encoding="utf-8"))
assert data["view"] == "diff", data
assert data["nodes"], data
assert any(e["kind"].endswith("provides") for e in data["edges"]), data["edges"]
assert any(e["kind"] == "observed-undeclared" for e in data["edges"]), data["edges"]
print("GRAPH-JSON PASS")
PY
rc=$?
[ "$rc" -eq 0 ] || red "graph --json assertions failed"

# B5 negative: a dl manifest is refused by graph too (including declared).
dl_manifest="$root/graph-dl.toml"
cat >"$dl_manifest" <<EOF
id = "com.example.graph-dl"
version = "0.1.0"
[entry]
kind = "dl"
artifact = "$root/graph-provider/echo.py"
EOF
if "$CLI" graph --view declared "$dl_manifest" >"$root/graph-dl.txt" 2>&1; then
  red "graph accepted a dl manifest"
fi
grep -q "graph serves exe manifests only" "$root/graph-dl.txt" ||
  red "graph dl refusal lacked the documented message"

echo "demo-ops-graph: PASS"
