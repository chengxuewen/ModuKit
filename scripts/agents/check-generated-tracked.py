#!/usr/bin/env python3
"""Generated-path invariant using ModuKit's `agent-targets.json` schema.

Rules:
  - every `generated_tracked[]` path is tracked and not ignored;
  - every enabled target's `opencode_file` / `mcp_file` is tracked unless the
    path is an ignored host layer (tracked AND ignored, or neither, is red);
  - the ignored host layers `.codebuddy/`, `.qoder/` and `.opencode/agents/`
    are ignored and carry no tracked files;
  - `*.bak-*` backup artefacts are excluded from all checks.

Exit 0 clean, 1 findings. `--self-test` builds a scratch git repo and plants a
tracked+ignored projection and a neither-tracked-nor-ignored projection (C0).
"""

import json
import os
import shutil
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
CONFIG_REL = os.path.join("scripts", "agents", "agent-targets.json")
IGNORED_HOST_LAYERS = (".codebuddy/", ".qoder/", ".opencode/agents/")


def _git(root, *args):
    return subprocess.run(
        ["git", "-C", root] + list(args),
        capture_output=True,
        text=True,
    )


def _is_backup(path):
    return ".bak-" in os.path.basename(path)


def _tracked(root, path):
    return bool(_git(root, "ls-files", "--", path).stdout.strip())


def _ignored(root, path):
    for probe in (path, path.rstrip("/") + "/__generated_probe__"):
        if _git(root, "check-ignore", "--no-index", "-q", "--", probe).returncode == 0:
            return True
    return False


def _tracked_under(root, path):
    out = _git(root, "ls-files", "--", path).stdout
    return [line for line in out.splitlines() if line.strip() and not _is_backup(line)]


def check_root(root):
    findings = []
    config_path = os.path.join(root, CONFIG_REL)
    try:
        with open(config_path, encoding="utf-8") as handle:
            cfg = json.load(handle)
    except (OSError, ValueError) as exc:
        return ["unreadable %s: %s" % (CONFIG_REL, exc)], {}

    generated = [p for p in cfg.get("generated_tracked", []) if not _is_backup(p)]
    for path in generated:
        tracked = _tracked(root, path)
        ignored = _ignored(root, path)
        if tracked and ignored:
            findings.append("%s (tracked and ignored)" % path)
        elif not tracked and not ignored:
            findings.append("%s (neither tracked nor ignored)" % path)
        elif ignored:
            findings.append("%s (untracked but ignored; generated_tracked must be tracked)" % path)

    target_paths = []
    for target in cfg.get("targets", []):
        if not target.get("enabled"):
            continue
        for field in ("opencode_file", "mcp_file"):
            value = target.get(field)
            if value and not _is_backup(value) and value not in target_paths:
                target_paths.append(value)
    for path in target_paths:
        tracked = _tracked(root, path)
        ignored = _ignored(root, path)
        if tracked and ignored:
            findings.append("%s (target path tracked and ignored)" % path)
        elif not tracked and not ignored:
            findings.append("%s (target path neither tracked nor ignored)" % path)

    for layer in IGNORED_HOST_LAYERS:
        if not _ignored(root, layer):
            findings.append("%s (host layer is not git-ignored)" % layer)
        leaked = _tracked_under(root, layer)
        if leaked:
            findings.append("%s (host layer has tracked file(s): %s)" % (layer, ", ".join(leaked)))

    stats = {
        "generated": len(generated),
        "targets": len(target_paths),
        "layers": len(IGNORED_HOST_LAYERS),
    }
    return findings, stats


def report(root):
    findings, stats = check_root(root)
    if findings:
        for item in findings:
            print("GENERATED-TRACKED ✗ " + item)
        print("GENERATED-TRACKED ✗ %d finding(s)" % len(findings))
        return 1
    print(
        "GENERATED-TRACKED ✓ %d generated path(s), %d target path(s), %d ignored host layer(s)"
        % (stats["generated"], stats["targets"], stats["layers"])
    )
    return 0


def _write(path, text):
    parent = os.path.dirname(path)
    if parent and not os.path.isdir(parent):
        os.makedirs(parent)
    with open(path, "w", encoding="utf-8") as handle:
        handle.write(text)


def build_repo(root):
    os.makedirs(root)
    _git(root, "init", "-q")
    _write(
        os.path.join(root, ".gitignore"),
        ".codebuddy/\n.qoder/\n.opencode/agents/\ntracked-and-ignored.txt\n",
    )
    cfg = {
        "generated_tracked": ["AGENTS.md"],
        "targets": [
            {
                "label": "opencode",
                "enabled": True,
                "opencode_file": ".opencode/opencode.json",
                "agents_target": ".opencode/agents",
            },
            {"label": "project", "enabled": True, "mcp_file": ".mcp.json"},
            {"label": "codebuddy", "enabled": True, "agents_target": ".codebuddy/agents"},
            {"label": "qoder", "enabled": True, "agents_target": ".qoder/agents"},
        ],
    }
    _write(os.path.join(root, CONFIG_REL), json.dumps(cfg, indent=2) + "\n")
    _write(os.path.join(root, "AGENTS.md"), "# Agents\n")
    _write(os.path.join(root, ".opencode", "opencode.json"), "{}\n")
    _write(os.path.join(root, ".mcp.json"), "{}\n")
    for layer in (".codebuddy/agents", ".qoder/agents", ".opencode/agents"):
        _write(os.path.join(root, layer, "role.md"), "generated\n")
    _git(root, "add", "AGENTS.md", ".opencode/opencode.json", ".mcp.json", CONFIG_REL)


def self_test():
    scratch = tempfile.mkdtemp(prefix="generated-tracked-")
    try:
        clean = os.path.join(scratch, "clean")
        build_repo(clean)
        findings, _stats = check_root(clean)
        if findings:
            print("GENERATED-TRACKED ✗ self-test: clean fixture red: %s" % findings)
            return 1

        both = os.path.join(scratch, "both")
        build_repo(both)
        cfg_path = os.path.join(both, CONFIG_REL)
        with open(cfg_path, encoding="utf-8") as handle:
            cfg = json.load(handle)
        cfg["generated_tracked"].append("tracked-and-ignored.txt")
        _write(cfg_path, json.dumps(cfg, indent=2) + "\n")
        _write(os.path.join(both, "tracked-and-ignored.txt"), "x\n")
        _git(both, "add", "-f", "tracked-and-ignored.txt")
        findings, _stats = check_root(both)
        if not any("tracked and ignored" in item for item in findings):
            print("GENERATED-TRACKED ✗ self-test: tracked+ignored not caught")
            return 1

        neither = os.path.join(scratch, "neither")
        build_repo(neither)
        cfg_path = os.path.join(neither, CONFIG_REL)
        with open(cfg_path, encoding="utf-8") as handle:
            cfg = json.load(handle)
        cfg["generated_tracked"].append("neither.txt")
        _write(cfg_path, json.dumps(cfg, indent=2) + "\n")
        findings, _stats = check_root(neither)
        if not any("neither tracked nor ignored" in item for item in findings):
            print("GENERATED-TRACKED ✗ self-test: neither tracked nor ignored not caught")
            return 1

        print(
            "GENERATED-TRACKED ✓ self-test (tracked+ignored red, "
            "neither red, clean repo green)"
        )
        return 0
    finally:
        shutil.rmtree(scratch, ignore_errors=True)


def main(argv):
    if "--self-test" in argv:
        return self_test()
    root = os.path.abspath(argv[0]) if argv else ROOT
    return report(root)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
