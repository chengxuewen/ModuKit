#!/usr/bin/env python3
"""Thin dispatcher over the per-layer agent single-source generators.

Layers: rules (rules-links), mcp (mcp-links), memory (memory-aggregate). Each
generator exposes run(command, targets, cfg, dry_run). This dispatcher shares
one parsed config (scripts/agents/agent-targets.json) and one command across all
layers and holds NO per-layer translation logic -- that lives in each generator
(adjudication 2-B: "per-layer small generators + shared base", avoid one mega-script).

usage:
    python3 scripts/agents/agent-links.py check|sync|dry-run|list
exit: 0 clean, 1 findings, 2 guard violation. Highest exit code wins.
"""

import importlib.util
import json
import os
import sys

import agent_common as ac

CONFIG = os.path.join(ac.ROOT, "scripts", "agents", "agent-targets.json")


def _layer_path(name, subdir):
    parts = ["scripts"] + ([subdir] if subdir else []) + [name + ".py"]
    return os.path.join(ac.ROOT, *parts)


def _load_layer(name, subdir=""):
    """Load a generator module by file path (filenames use hyphens, not importable)."""
    path = _layer_path(name, subdir)
    spec = importlib.util.spec_from_file_location(name.replace("-", "_"), path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def _optional_layer(name, subdir=""):
    """Load a layer only when its script exists; B3/B8 layers land later."""
    path = _layer_path(name, subdir)
    return _load_layer(name, subdir) if os.path.exists(path) else None


LAYERS = [
    layer
    for layer in (
        _optional_layer("rules-links", "agents"),
        _optional_layer("mcp-links"),  # chain-adjacent sync/check, stays top-level
        _optional_layer("memory-aggregate", "agents"),
        _optional_layer("skills-index", "agents"),
        _optional_layer("constraints-index", "agents"),
        _optional_layer("mcp-file-guard", "agents"),
        _optional_layer("agents-render", "agents"),
    )
    if layer is not None
]


def main(argv):
    if len(argv) < 2 or argv[1] not in ("check", "sync", "dry-run", "list"):
        print(__doc__.strip())
        return 0
    command = argv[1]
    dry_run = command == "dry-run"
    with open(CONFIG) as handle:
        cfg = json.load(handle)
    targets = cfg["targets"]
    worst = 0
    for mod in LAYERS:
        rc = mod.run(command, targets, cfg, dry_run)
        worst = max(worst, rc)
        if worst == ac.EXIT_GUARD:
            break  # guard violation: stop, nothing was written
    if command in ("check", "sync") and worst != ac.EXIT_GUARD:
        hub = os.path.join(ac.ROOT, cfg["memory_hub"])
        if os.path.exists(hub) and not ac.hub_budget(hub):
            worst = max(worst, ac.EXIT_FINDINGS)
    if command == "check":
        if worst == ac.EXIT_OK:
            print("GATE-AGENT-LAYERS ✓ all layers clean")
        elif worst == ac.EXIT_GUARD:
            print("GATE-AGENT-LAYERS ✗ guard violation -- nothing written")
        else:
            print("GATE-AGENT-LAYERS ✗ findings -- run: pixi run agent-sync")
    return worst


if __name__ == "__main__":
    sys.exit(main(sys.argv))
