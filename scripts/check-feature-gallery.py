#!/usr/bin/env python3
"""Feature-gallery checker: every `Run it` cell must be an executable command.

Formats accepted in docs/features.md `Run it` cells (one backticked command):
  - `bash scripts/<file>.sh [args]` - script exists; a demo-* script must also
    be a standing leg in the scripts/check.sh --list block;
  - `pixi run <task> [args]` - task exists in pixi.toml or is a known tool
    binary (`cargo`, `ctest`);
  - `modukit ...`, `modukit-bundle ...`, `modukit-host ...`, `modukit-run ...`,
    `modukit-debug-reader ...`, `cmake ...` - installed tool commands.

A cell that is prose or points at a missing script/task reds. Self-test plants
a broken script reference, a demo script missing from the gate list and a
non-command cell; all three must red.
"""

from __future__ import annotations

import os
import re
import sys

CELL_RE = re.compile(r"`([^`]+)`")
ALLOWED_TOOLS = (
    "modukit ",
    "modukit-bundle ",
    "modukit-host ",
    "modukit-run ",
    "modukit-debug-reader ",
    "cmake ",
)
PIXI_TOOLS = {"cargo", "ctest"}


def load_gate_legs(root: str) -> set[str]:
    path = os.path.join(root, "scripts", "check.sh")
    if not os.path.isfile(path):
        return set()
    text = open(path, encoding="utf-8").read()
    m = re.search(r'if \[ "\$\{1:-\}" = "--list" \]; then\s*\n\s*cat <<\'EOF\'\n(.*?)\nEOF', text, re.S)
    if not m:
        return set()
    return {line.strip() for line in m.group(1).splitlines() if line.strip()}


def load_pixi_tasks(root: str) -> set[str]:
    path = os.path.join(root, "pixi.toml")
    if not os.path.isfile(path):
        return set()
    tasks: set[str] = set()
    in_tasks = False
    for line in open(path, encoding="utf-8"):
        if line.startswith("["):
            in_tasks = bool(re.match(r"^\[(feature\.[a-z0-9_-]+\.)?tasks\]$", line.strip()))
            continue
        if in_tasks:
            m = re.match(r"^([A-Za-z0-9_-]+)\s*=", line)
            if m:
                tasks.add(m.group(1))
    return tasks


def check_command(root: str, cmd: str, legs: set[str], tasks: set[str]) -> str | None:
    if cmd.startswith("bash scripts/"):
        tokens = cmd.split()
        script = tokens[1]
        if not os.path.isfile(os.path.join(root, script)):
            return f"script missing: {script}"
        name = os.path.basename(script)
        if name.startswith("demo-") and name.endswith(".sh"):
            leg = name[:-3]
            if leg not in legs:
                return f"demo leg not in scripts/check.sh --list: {leg}"
        return None
    if cmd.startswith("pixi run "):
        tokens = cmd.split()
        task = tokens[2] if len(tokens) > 2 else ""
        if not task:
            return "pixi run without a task"
        if task in PIXI_TOOLS or task in tasks:
            return None
        return f"pixi task missing: {task}"
    if cmd.startswith(ALLOWED_TOOLS):
        return None
    return f"not an executable command form: {cmd!r}"


def run(root: str) -> int:
    path = os.path.join(root, "docs", "features.md")
    if not os.path.isfile(path):
        print("check-feature-gallery: RED docs/features.md missing")
        return 1
    legs = load_gate_legs(root)
    tasks = load_pixi_tasks(root)
    failures = 0
    rows = 0
    for lineno, line in enumerate(open(path, encoding="utf-8"), 1):
        if not line.startswith("|"):
            continue
        cells = line.strip().split("|")
        # | Capability | Run it | Read it | Use it | -> cells[2] is Run it
        if len(cells) < 4:
            continue
        cell = cells[2].strip()
        if cell == "Run it" or set(cell) <= set("-: "):
            continue
        rows += 1
        cmds = CELL_RE.findall(cell)
        if len(cmds) != 1:
            print(f"check-feature-gallery: RED docs/features.md:{lineno}: Run it cell must carry one backticked command, got {cmds!r}")
            failures += 1
            continue
        err = check_command(root, cmds[0].strip(), legs, tasks)
        if err:
            print(f"check-feature-gallery: RED docs/features.md:{lineno}: {err}")
            failures += 1
    if failures:
        print(f"check-feature-gallery: RED ({failures} row(s))")
        return 1
    print(f"check-feature-gallery: ok ({rows} executable gallery row(s))")
    return 0


def self_test() -> int:
    import tempfile

    scratch = tempfile.mkdtemp(prefix="feature-gallery-selftest.")
    try:
        os.makedirs(os.path.join(scratch, "docs"))
        os.makedirs(os.path.join(scratch, "scripts"))
        open(os.path.join(scratch, "pixi.toml"), "w", encoding="utf-8").write(
            "[tasks]\nconfigure = \"true\"\n"
        )
        open(os.path.join(scratch, "scripts", "demo-stage1.sh"), "w", encoding="utf-8").write("#!/bin/sh\nexit 0\n")
        open(os.path.join(scratch, "scripts", "check.sh"), "w", encoding="utf-8").write(
            'if [ "${1:-}" = "--list" ]; then\n  cat <<\'EOF\'\ndemo-stage1\nEOF\n  exit 0\nfi\n'
        )
        good = (
            "| Capability | Run it | Read it | Use it |\n"
            "|---|---|---|---|\n"
            "| demo | `bash scripts/demo-stage1.sh` | x | y |\n"
            "| task | `pixi run configure` | x | y |\n"
        )
        feat = os.path.join(scratch, "docs", "features.md")
        open(feat, "w", encoding="utf-8").write(good)
        if run(scratch) != 0:
            print("check-feature-gallery: self-test FAIL clean gallery red")
            return 1
        open(feat, "w", encoding="utf-8").write(good.replace("demo-stage1.sh", "demo-missing.sh"))
        if run(scratch) == 0:
            print("check-feature-gallery: self-test FAIL missing script not caught")
            return 1
        open(os.path.join(scratch, "scripts", "demo-orphan.sh"), "w", encoding="utf-8").write("#!/bin/sh\n")
        open(feat, "w", encoding="utf-8").write(good.replace("demo-stage1.sh", "demo-orphan.sh"))
        if run(scratch) == 0:
            print("check-feature-gallery: self-test FAIL demo not in gate list not caught")
            return 1
        open(feat, "w", encoding="utf-8").write(good.replace("`bash scripts/demo-stage1.sh`", "not a command"))
        if run(scratch) == 0:
            print("check-feature-gallery: self-test FAIL non-command cell not caught")
            return 1
        print("check-feature-gallery: self-test OK (clean green; script/leg/cell red)")
        return 0
    finally:
        import shutil

        shutil.rmtree(scratch, ignore_errors=True)


def main() -> int:
    if "--self-test" in sys.argv:
        return self_test()
    root = os.environ.get("MODUKIT_GATE_INPUT_DIR") or os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    return run(os.path.abspath(root))


if __name__ == "__main__":
    sys.exit(main())
