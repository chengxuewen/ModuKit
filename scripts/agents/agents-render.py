#!/usr/bin/env python3
"""Render `.agents/agents/*.md` role cards into per-host agent files.

Single source: `<repo>/.agents/agents/<role>.md`. Targets: any enabled target in
`scripts/agents/agent-targets.json` with an `agents_target` directory:
  - opencode  -> `.opencode/agents/<role>.md` (v2 frontmatter: description, mode,
                 permissions; never v1 tools/name; inherit model omitted)
  - codebuddy -> `.codebuddy/agents/<role>.md` (name, description, tools, skills,
                 model including inherit)
  - qoder     -> `.qoder/agents/<role>.md` (read-only emits tools; writable omits
                 tools; skills emitted; inherit model omitted)

Stale files are pruned ONLY inside each target `agents_target` directory. An
absent optional target directory is a SKIP on check (fresh clone / CI); an
optional target with rules/skills/mcp false never touches other
`.qoder/` directories such as `.qoder/rules` or `.qoder/repowiki`.

Exit codes: 0 clean, 1 findings, 2 guard violation (nothing written).
"""

import os
import re
import sys

try:
    import agent_common as ac
except ModuleNotFoundError:  # importlib load from tests
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    import agent_common as ac

PREFIX = "GATE-AGENTS-RENDER"

CB_TOOLS = {
    "read": "Read",
    "grep": "Grep",
    "glob": "Glob",
    "shell": "Bash",
    "write": "Write",
    "edit": "Edit",
    "task": "Task",
    "webfetch": "WebFetch",
    "websearch": "WebSearch",
    "skill": "Skill",
}
QODER_TOOLS = dict(CB_TOOLS, edit="SearchReplace", task="Agent")
WRITE_VERBS = ("write", "edit")


def parse_agent(path):
    """Parse a canonical role card into a dict."""
    with open(path, encoding="utf-8") as handle:
        text = handle.read()
    match = re.match(r"^---\n(.*?)\n---\n", text, re.S)
    block = match.group(1) if match else ""
    body = text[match.end():] if match else text

    def field(key):
        m = re.search(r"^%s:[ \t]*(.+)$" % key, block, re.M)
        return m.group(1).strip() if m else None

    def lst(key):
        value = field(key)
        if not value:
            return []
        if value.startswith("[") and value.endswith("]"):
            value = value[1:-1]
        return [x.strip().strip("'\"") for x in value.split(",") if x.strip()]

    return {
        "name": field("name") or os.path.basename(path)[:-3],
        "description": field("description") or "",
        "mode": field("mode") or "subagent",
        "read_only": (field("read_only") or "").lower() == "true",
        "tools": lst("tools"),
        "skills": lst("skills"),
        "model": field("model"),
        "body": body,
    }


def _frontmatter(lines, body):
    lines.append("---")
    return "\n".join(lines) + "\n" + body


def _render_opencode(agent):
    lines = [
        "---",
        "description: %s" % agent["description"],
        "mode: %s" % agent["mode"],
    ]
    if agent["model"] and agent["model"] != "inherit":
        lines.append("model: %s" % agent["model"])
    lines.append("permissions:")
    lines.append('  - { action: "*", resource: "*", effect: allow }')
    if agent["read_only"]:
        lines.append('  - { action: "edit", resource: "*", effect: deny }')
        lines.append('  - { action: "shell", resource: "*", effect: deny }')
        # Execution MCP/extension tools bypass edit/shell; deny them so a
        # read-only role cannot write or run code through a side door.
        for action in (
            "ctx_execute",
            "ctx_batch",
            "local-serena_*",
            "local-playwright_browser_run_code_unsafe",
        ):
            lines.append('  - { action: "%s", resource: "*", effect: deny }' % action)
    return _frontmatter(lines, agent["body"])


def _render_codebuddy(agent):
    lines = [
        "---",
        "name: %s" % agent["name"],
        "description: %s" % agent["description"],
    ]
    eff = [v for v in agent["tools"] if not (agent["read_only"] and v in WRITE_VERBS)]
    if eff:
        lines.append("tools: %s" % ", ".join(CB_TOOLS[v] for v in eff if v in CB_TOOLS))
    if agent["skills"]:
        lines.append("skills: %s" % ", ".join(agent["skills"]))
    if agent["model"]:
        lines.append("model: %s" % agent["model"])
    return _frontmatter(lines, agent["body"])


def _render_qoder(agent):
    lines = [
        "---",
        "name: %s" % agent["name"],
        "description: %s" % agent["description"],
    ]
    if agent["read_only"]:
        eff = [v for v in agent["tools"] if v not in WRITE_VERBS] or ["read", "grep", "glob"]
        lines.append("tools: %s" % ", ".join(QODER_TOOLS[v] for v in eff if v in QODER_TOOLS))
    if agent["skills"]:
        lines.append("skills: %s" % ", ".join(agent["skills"]))
    if agent["model"] and agent["model"] != "inherit":
        lines.append("model: %s" % agent["model"])
    return _frontmatter(lines, agent["body"])


def render_agent(kind, agent):
    """Render a canonical role into a host agent dialect."""
    renderers = {
        "opencode": _render_opencode,
        "codebuddy": _render_codebuddy,
        "qoder": _render_qoder,
    }
    if kind not in renderers:
        raise ValueError("unknown agent host dialect: %r" % kind)
    return renderers[kind](agent)

def _target_dir(target):
    if target.get("agents") is False:
        return None
    rel = target.get("agents_target")
    if not rel:
        return None
    return os.path.join(ac.ROOT, rel)


def _active(targets):
    return [t for t in targets if t.get("enabled") and _target_dir(t)]


def _roles(roles_dir):
    roles = {}
    if not os.path.isdir(roles_dir):
        return roles
    for name in sorted(os.listdir(roles_dir)):
        if not name.endswith(".md"):
            continue
        roles[name] = parse_agent(os.path.join(roles_dir, name))
    return roles


def _expected(target, roles):
    return {
        filename: render_agent(target["label"], agent)
        for filename, agent in roles.items()
    }


def _check_target(target, roles, canonical_real):
    target_dir = _target_dir(target)
    rel = target["agents_target"]
    if target.get("optional") and not os.path.isdir(target_dir):
        print(" [ SKIP ] %-10s %s (layer absent)" % (target["label"], rel))
        return 0
    reasons = ac.guard_reasons(target_dir, canonical_real)
    if reasons:
        ac.die_guard(PREFIX, rel, reasons)
    if not os.path.isdir(target_dir):
        print(" [ FIX ] %-10s %s (missing layer)" % (target["label"], rel))
        return 1
    expected = _expected(target, roles)
    findings = []
    for filename, content in sorted(expected.items()):
        path = os.path.join(target_dir, filename)
        if not os.path.isfile(path):
            findings.append((filename, "missing"))
            continue
        with open(path, encoding="utf-8") as handle:
            if handle.read() != content:
                findings.append((filename, "mismatch"))
    for entry in sorted(os.listdir(target_dir)):
        if entry in expected or ".bak-" in entry or not entry.endswith(".md"):
            continue
        if os.path.isfile(os.path.join(target_dir, entry)):
            findings.append((entry, "extra"))
    if findings:
        print(" [ FIX ] %-10s %s" % (target["label"], rel))
        for name, cls in findings:
            print("        %-40s %s" % (name, cls))
        return 1
    print(" [ OK  ] %-10s %s" % (target["label"], rel))
    return 0


def _sync_target(target, roles, canonical_real, dry_run):
    target_dir = _target_dir(target)
    rel = target["agents_target"]
    reasons = ac.guard_reasons(target_dir, canonical_real)
    if reasons:
        ac.die_guard(PREFIX, rel, reasons)
    if not dry_run:
        ac.ensure_dir(target_dir)
    expected = _expected(target, roles)
    for filename, content in sorted(expected.items()):
        path = os.path.join(target_dir, filename)
        if os.path.isfile(path):
            with open(path, encoding="utf-8") as handle:
                if handle.read() == content:
                    continue
        print(" [ WRITE] %-10s %s" % (target["label"], os.path.join(rel, filename)))
        if not dry_run:
            with open(path, "w", encoding="utf-8") as handle:
                handle.write(content)
    if os.path.isdir(target_dir):
        for entry in sorted(os.listdir(target_dir)):
            if entry in expected or ".bak-" in entry or not entry.endswith(".md"):
                continue
            path = os.path.join(target_dir, entry)
            if not os.path.isfile(path):
                continue
            print(" [ PRUNE] %-10s %s" % (target["label"], os.path.join(rel, entry)))
            if not dry_run:
                os.unlink(path)


def run(command, targets, cfg, dry_run):
    roles_dir = os.path.join(ac.ROOT, ".agents", "agents")
    if not os.path.isdir(roles_dir):
        print("%s x canonical-empty %s" % (PREFIX, roles_dir))
        return ac.EXIT_GUARD
    canonical_real = os.path.realpath(roles_dir)
    active = _active(targets)
    if command == "list":
        for target in active:
            print("%-10s agents %s" % (target["label"], target["agents_target"]))
        return ac.EXIT_OK

    roles = _roles(roles_dir)
    if command == "check":
        failures = sum(_check_target(t, roles, canonical_real) for t in active)
        if failures:
            print("%s x %d target(s) need repair (run: agents sync)" % (PREFIX, failures))
            return ac.EXIT_FINDINGS
        print("%s ok (%d role(s) x %d target(s))" % (PREFIX, len(roles), len(active)))
        return ac.EXIT_OK

    for target in active:
        print("%s %-10s %s" % (" [DRY] " if dry_run else "        ", target["label"], target["agents_target"]))
        _sync_target(target, roles, canonical_real, dry_run)
    print("%s ok sync done" % PREFIX)
    return ac.EXIT_OK


if __name__ == "__main__":
    argv = sys.argv[1:]
    command = "check"
    if argv and argv[0] in ("check", "sync", "dry-run", "list"):
        command = argv[0]
    cfg = ac.load_json(os.path.join(ac.ROOT, "scripts", "agents", "agent-targets.json"))
    sys.exit(run(command, cfg["targets"], cfg, command == "dry-run"))
