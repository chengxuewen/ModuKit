#!/usr/bin/env python3
"""Probe every declared MCP server without installing anything.

`probe_mode` comes from scripts/agents/mcp-servers.json:
  - start:   launch through the pinned npm launcher with empty stdin; expect clean EOF.
  - version: run the installed binary with --version; never start a server or browser.
  - pixi:    run the env binary probe; a missing env is SKIP-ENV, never red.

Missing npm package or missing pixi env is a SKIP (yellow): a fresh clone has no
node_modules, and `pixi run mcp setup` is the explicit installer. A present but
broken server, a pin drift, or a registry drift is red.

The PATH probe mirrors the GUI-inherited PATH (O5): ~/.pixi/bin is removed, so a
pixi that only lives there is caught before a host fails to spawn a server. O5 is a
WARN by default (the fix is a machine-level symlink the repo cannot make); set
MODUKIT_GATE_MCP_STRICT=1 to turn it red in CI.

The `local-codegraph` server and `.agents/rules/common/tool-routing.md` are also
locked in both directions. The rule must be registered in at least the CodeBuddy
always-on list and opencode instructions; an on-disk rule that no host loads is
dead.
Exit: 0 if no red, 1 if any red.
"""

import importlib.util
import json
import os
import re
import shutil
import subprocess
import sys

try:
    import agent_common as ac
except ModuleNotFoundError:  # common lives in scripts/agents/ (aggregation batch two)
    sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "agents"))
    import agent_common as ac

PREFIX = "GATE-MCP"
CFG = os.path.join(ac.ROOT, ".agents", "mcp.json")
REGISTRY = os.path.join(ac.ROOT, "scripts", "agents", "mcp-servers.json")
RULE_PATH = os.path.join(ac.ROOT, ".agents", "rules", "common", "tool-routing.md")
TARGETS_PATH = os.path.join(ac.ROOT, "scripts", "agents", "agent-targets.json")
RECORD_PATH = os.path.join(ac.ROOT, "out", "mcp-browser.json")
OPENCODE_PATH = os.path.join(ac.ROOT, ".opencode", "opencode.json")
RULE_SERVER = "local-codegraph"
RULE_NAME = "common-tool-routing"
TOKEN_HINT = re.compile(
    r"environment variable is not set|unauthorized|401|token|GITHUB_PERSONAL_ACCESS_TOKEN",
    re.I,
)
TIMEOUT = 300


def _load_mcp_cli():
    path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "agents", "mcp-cli.py")
    spec = importlib.util.spec_from_file_location("gate_mcp_cli", path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


MCP_CLI = _load_mcp_cli()


def pin_check(servers, registry, installed):
    """Compare present versions against registry pins.

    Returns (drift_rows, missing_names). Missing packages/envs are SKIP material,
    never red; a present version that differs from the pin is a drift row.
    """
    drift = []
    missing = []
    for name in servers:
        spec = registry.get(name)
        if spec is None:
            continue
        have = installed.get(name)
        state = MCP_CLI.pin_state(spec, have)
        if state == "drift":
            drift.append((name, have, spec.get("version")))
        elif state == "missing":
            missing.append(name)
    return drift, missing


def self_test():
    registry = {
        "npm-ok": {"kind": "npm", "pkg": "a", "version": "1.2.3"},
        "npm-drift": {"kind": "npm", "pkg": "b", "version": "2.0.0"},
        "npm-missing": {"kind": "npm", "pkg": "c", "version": "3.0.0"},
        "pixi-ok": {"kind": "pixi", "pixi_env": "e", "version": "2.1.0", "probe": ["serena", "--version"]},
        "pixi-drift": {"kind": "pixi", "pixi_env": "e", "version": "9.0.0", "probe": ["serena", "--version"]},
        "pixi-missing": {"kind": "pixi", "pixi_env": "e", "version": "1.0.0", "probe": ["serena", "--version"]},
    }
    installed = {
        "npm-ok": "1.2.3",
        "npm-drift": "1.0.0",
        "npm-missing": None,
        "pixi-ok": "2.1.0-git-dirty",
        "pixi-drift": "2.0.0",
        "pixi-missing": None,
    }
    drift, missing = pin_check(list(registry), registry, installed)
    expected = [("npm-drift", "1.0.0", "2.0.0"), ("pixi-drift", "2.0.0", "9.0.0")]
    if drift != expected:
        print("GATE-MCP ✗ self-test: drift rows %r != %r" % (drift, expected))
        return 1
    if sorted(missing) != ["npm-missing", "pixi-missing"]:
        print("GATE-MCP ✗ self-test: missing rows %r" % (missing,))
        return 1
    clean = {
        "npm-ok": "1.2.3",
        "npm-drift": "2.0.0",
        "pixi-ok": "2.1.0",
        "pixi-drift": "9.0.0",
    }
    drift, missing = pin_check(["npm-ok", "pixi-ok"], registry, clean)
    if drift or missing:
        print("GATE-MCP ✗ self-test: clean pins not green")
        return 1
    print("GATE-MCP ✓ self-test (fake registry: drift red, missing skipped, matches green)")
    return 0


def _host_path():
    """PATH as a GUI MCP host would inherit it: no ~/.pixi/bin."""
    pixi_dir = os.path.realpath(os.path.join(os.path.expanduser("~"), ".pixi", "bin"))
    dirs = [
        d
        for d in os.environ.get("PATH", "").split(os.pathsep)
        if d and os.path.realpath(d) != pixi_dir
    ]
    return os.pathsep.join(dirs)


def _bin_path(bin_name):
    name = bin_name + ".cmd" if os.name == "nt" else bin_name
    return os.path.join(ac.ROOT, "node_modules", ".bin", name)


def _env_bin(spec):
    name = spec["probe"][0] + (".exe" if os.name == "nt" else "")
    return os.path.join(ac.ROOT, ".pixi", "envs", spec["pixi_env"], "bin", name)


def _routing_lock(servers):
    """Red on either half of the server/rule pair or a missing registration."""
    problems = []
    has_server = RULE_SERVER in servers
    has_rule = os.path.isfile(RULE_PATH)
    if has_server and not has_rule:
        problems.append("%s exists but %s is absent" % (RULE_SERVER, os.path.relpath(RULE_PATH, ac.ROOT)))
    if has_rule and not has_server:
        problems.append("%s exists but %s is absent" % (os.path.relpath(RULE_PATH, ac.ROOT), RULE_SERVER))

    if has_rule:
        try:
            targets = ac.load_json(TARGETS_PATH)
        except Exception as exc:  # noqa: BLE001 - lock failure is a gate finding
            targets = {}
            problems.append("cannot read agent targets: %s" % exc)
        codebuddy = next((t for t in targets.get("targets", []) if t.get("label") == "codebuddy"), {})
        if RULE_NAME not in codebuddy.get("always_on_rules", []):
            problems.append("rule not registered in CodeBuddy always_on_rules")
        try:
            opencode = ac.load_json(OPENCODE_PATH)
        except Exception as exc:  # noqa: BLE001 - lock failure is a gate finding
            opencode = {}
            problems.append("cannot read opencode config: %s" % exc)
        rule_rel = os.path.relpath(RULE_PATH, ac.ROOT).replace(os.sep, "/")
        if rule_rel not in opencode.get("instructions", []):
            problems.append("rule not registered in opencode instructions")
    return problems


def _browser_resolution(record_path, server):
    """Read-only view of the browser resolution for `server`.

    Returns (state, detail) where state is one of:
      "ok"       - a resolved mode is recorded (or the managed build is present)
      "missing"  - record absent / unreadable / mode-less / no entry for this server
    Never downloads, never launches a browser: this leg is pure filesystem read.
    """
    try:
        with open(record_path) as handle:
            record = json.load(handle)
    except (OSError, ValueError):
        return "missing", "no resolution record (%s)" % os.path.relpath(record_path, ac.ROOT)
    if not isinstance(record, dict):
        return "missing", "resolution record malformed"
    entry = (record.get("resolutions") or {}).get(server)
    if not isinstance(entry, dict) or not entry.get("mode"):
        return "missing", "no resolved mode for %s" % server
    detail = entry["mode"]
    if entry.get("executable"):
        detail += " " + entry["executable"]
    if entry.get("version"):
        detail += " v" + str(entry["version"])
    return "ok", detail


def _browser_dir():
    override = os.environ.get("PLAYWRIGHT_BROWSERS_PATH")
    if override and override != "0":
        return override
    home = os.path.expanduser("~")
    if os.name == "nt":
        base = os.environ.get("LOCALAPPDATA") or os.path.join(home, "AppData", "Local")
        return os.path.join(base, "ms-playwright")
    if sys.platform == "darwin":
        return os.path.join(home, "Library", "Caches", "ms-playwright")
    return os.path.join(home, ".cache", "ms-playwright")


def _managed_browser_present(name):
    prefix = "chromium_headless_shell-" if name == "chromium-headless-shell" else name + "-"
    try:
        return any(entry.startswith(prefix) for entry in os.listdir(_browser_dir()))
    except OSError:
        return False


def _run(cmd, env):
    try:
        proc = subprocess.run(
            cmd,
            cwd=ac.ROOT,
            stdin=subprocess.DEVNULL,
            capture_output=True,
            text=True,
            timeout=TIMEOUT,
            env=env,
        )
    except subprocess.TimeoutExpired:
        return None, "timeout after %ds" % TIMEOUT
    return proc, ""


def main(argv=None):
    argv = sys.argv[1:] if argv is None else argv
    if "--self-test" in argv:
        return self_test()
    with open(CFG) as handle:
        servers = json.load(handle).get("mcpServers", {})
    if not servers:
        print("%s ✓ no servers declared" % PREFIX)
        return 0
    with open(REGISTRY) as handle:
        registry = json.load(handle)

    red = 0
    yellow = 0
    skip_env = 0
    browser_yellow = 0

    for problem in _routing_lock(servers):
        print(" [ RED  ] tool-routing lock: %s" % problem)
        red += 1

    host_path = _host_path()
    env = dict(os.environ, PATH=host_path)

    if shutil.which("pixi", path=host_path) is None:
        message = "pixi not on the GUI-inherited PATH (fix: bootstrap / O5 symlink)"
        if os.environ.get("MODUKIT_GATE_MCP_STRICT") == "1":
            print(" [ RED  ] " + message)
            red += 1
        else:
            print(" [ WARN ] " + message + " (strict: MODUKIT_GATE_MCP_STRICT=1)")

    installed = {}
    for name in servers:
        spec = registry.get(name)
        if spec is not None:
            installed[name] = MCP_CLI.installed_version(spec)
    drift, _missing = pin_check(list(servers), registry, installed)
    drift_names = set(row[0] for row in drift)
    for name, have, pin in drift:
        print(" [ RED  ] %-14s pin drift: installed %s != pin %s" % (name, have, pin))
        red += 1

    for name in servers:
        if name in drift_names:
            continue
        spec = registry.get(name)
        if spec is None:
            print(" [ RED  ] %-14s absent from scripts/agents/mcp-servers.json (registry drift)" % name)
            red += 1
            continue
        mode = spec.get("probe_mode", "start")
        if spec.get("kind") == "pixi":
            binary = _env_bin(spec)
            if not os.path.exists(binary):
                print(
                    " [SKIPENV] %-13s env '%s' not installed (pixi install -e %s)"
                    % (name, spec["pixi_env"], spec["pixi_env"])
                )
                skip_env += 1
                continue
            cmd = [binary] + list(spec["probe"][1:])
        else:
            binary = _bin_path(spec["bin"])
            if not os.path.exists(binary):
                print(
                    " [ SKIP ] %-14s package not installed (run: pixi run mcp setup)" % name
                )
                yellow += 1
                continue
            if mode == "version":
                cmd = [binary, "--version"]
            else:
                cmd = [
                    "node",
                    "scripts/agents/mcp-serve.mjs",
                    "--from",
                    "scripts/agents/mcp-servers.json",
                    "--name",
                    name,
                ]
        print(" [PROBE] %-14s %s" % (name, " ".join(cmd)))
        proc, err = _run(cmd, env)
        if proc is None:
            print(" [ RED  ] %-14s %s" % (name, err))
            red += 1
            continue
        if proc.returncode == 0:
            first = (proc.stdout or proc.stderr).strip().splitlines()
            print(" [ OK   ] %-14s %s" % (name, first[0] if first else "probe ok"))
            continue
        if TOKEN_HINT.search(proc.stderr or "") or TOKEN_HINT.search(proc.stdout or ""):
            print(" [ SKIP ] %-14s missing credential (expected in CI)" % name)
            yellow += 1
            continue
        print(" [ RED  ] %-14s exit=%d" % (name, proc.returncode))
        tail = (proc.stderr or proc.stdout).strip().splitlines()
        if tail:
            print("        %s" % tail[-1])
        red += 1

    # Browser-resolution leg (plan of record: docs/plans/_archive/mcp-browser/PLAN.md, W1).
    # Read-only: a missing/unresolved record is a SKIP-yellow with the setup hint,
    # exactly like a missing npm package above. Never downloads or launches a browser.
    for name, spec in registry.items():
        if name not in servers or not spec.get("browser"):
            continue
        state, detail = _browser_resolution(RECORD_PATH, name)
        if state == "ok":
            print(" [ OK   ] %-14s browser %s" % (name + " br", detail))
            continue
        if _managed_browser_present(spec["browser"]):
            print(
                " [ OK   ] %-14s browser managed %s present (no record -- run: pixi run mcp setup)"
                % (name + " br", spec["browser"])
            )
            continue
        print(
            " [ SKIP ] %-14s browser %s unresolved (%s; run: pixi run mcp setup)"
            % (name + " br", spec["browser"], detail)
        )
        browser_yellow += 1

    if red:
        print("%s ✗ %d red" % (PREFIX, red))
        return 1
    print(
        "%s ✓ (%d green, %d skipped, %d skipped-env, %d browser unresolved)"
        % (PREFIX, len(servers) - yellow - skip_env, yellow, skip_env, browser_yellow)
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
