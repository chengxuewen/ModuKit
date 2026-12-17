#!/usr/bin/env python3
"""Quota gate for roles and teams.

Parses the fixed quota table from `.agents/rules/common/agents.md`
(`## Role Roster and Quotas`) and enforces:
  - role files (`.agents/agents/*.md`): hard cap 7
  - members per team (`.agents/teams/*.md` except routing.md): hard cap 4
  - MCP servers: no count cap (reported only; pins/routing live in gate-mcp)

Exit 0 clean, 1 findings. `--self-test` plants over-cap roles and team
members in a scratch tree, observes red, then a clean copy green (C0).
"""

import os
import re
import shutil
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))


def parse_caps(agents_md_path):
    if not os.path.isfile(agents_md_path):
        return {}
    with open(agents_md_path, encoding="utf-8") as handle:
        text = handle.read()
    section = re.search(r"## Role Roster and Quotas.*?(?=\n## |\Z)", text, re.S)
    if not section:
        return {}
    caps = {}
    for line in section.group(0).splitlines():
        match = re.match(r"^\|\s*([^|]+?)\s*\|\s*(\d+)\s*\|", line)
        if match:
            caps[match.group(1).strip().lower()] = int(match.group(2))
    return caps


def count_roles(root):
    roles_dir = os.path.join(root, ".agents", "agents")
    if not os.path.isdir(roles_dir):
        return 0
    return len([name for name in os.listdir(roles_dir) if name.endswith(".md")])


def count_members(root):
    teams_dir = os.path.join(root, ".agents", "teams")
    members = {}
    if not os.path.isdir(teams_dir):
        return members
    for name in sorted(os.listdir(teams_dir)):
        if not name.endswith(".md") or name == "routing.md":
            continue
        with open(os.path.join(teams_dir, name), encoding="utf-8") as handle:
            text = handle.read()
        block = re.search(r"## Members[^\n]*\n(.*?)(?=\n## |\Z)", text, re.S)
        if not block:
            members[name] = 0
            continue
        members[name] = len([
            line for line in block.group(1).splitlines() if line.strip().startswith("- ")
        ])
    return members


def count_mcp(root):
    path = os.path.join(root, ".agents", "mcp.json")
    if not os.path.isfile(path):
        return 0
    import json
    with open(path, encoding="utf-8") as handle:
        return len(json.load(handle).get("mcpServers", {}))


def run(root):
    caps = parse_caps(os.path.join(root, ".agents", "rules", "common", "agents.md"))
    if not caps:
        return 1, ["quota table missing or unparseable in rules/common/agents.md"]
    role_cap = next((value for key, value in caps.items() if "role" in key), None)
    team_cap = next((value for key, value in caps.items() if "team" in key), None)
    fails = []
    if role_cap is None:
        fails.append("quota table lacks a Roles cap row")
    if team_cap is None:
        fails.append("quota table lacks a Team members cap row")

    roles = count_roles(root)
    if role_cap is not None and roles > role_cap:
        fails.append("role files %d > cap %d" % (roles, role_cap))

    teams = count_members(root)
    worst_team = max(teams.values()) if teams else 0
    if team_cap is not None:
        for name, count in sorted(teams.items()):
            if count > team_cap:
                fails.append("team %s has %d members > cap %d" % (name, count, team_cap))

    mcp = count_mcp(root)
    role_fmt = "%d/%s" % (roles, role_cap if role_cap is not None else "?")
    team_fmt = "%d/%s" % (worst_team, team_cap if team_cap is not None else "?")
    summary = (
        "roles %s, team members %s (max per team), mcp %d (no count cap)"
        % (role_fmt, team_fmt, mcp)
    )
    return len(fails), fails + [summary]


def self_test():
    scratch = tempfile.mkdtemp(prefix="check-quotas-")
    try:
        common = os.path.join(scratch, ".agents", "rules", "common")
        os.makedirs(common)
        os.makedirs(os.path.join(scratch, ".agents", "agents"))
        os.makedirs(os.path.join(scratch, ".agents", "teams"))
        with open(os.path.join(common, "agents.md"), "w", encoding="utf-8") as handle:
            handle.write(
                "# Agents\n\n## Role Roster and Quotas\n\n"
                "| Asset | Hard cap |\n|---|---|\n"
                "| Roles | 2 |\n| Team members | 2 |\n| MCP servers | no count cap |\n"
            )
        for name in ("a.md", "b.md", "c.md"):
            with open(os.path.join(scratch, ".agents", "agents", name), "w", encoding="utf-8") as h:
                h.write("role\n")
        with open(os.path.join(scratch, ".agents", "teams", "team.md"), "w", encoding="utf-8") as h:
            h.write("# team\n\n## Members\n- a\n- b\n- c\n")
        count, lines = run(scratch)
        if count != 2 or not any("role files 3 > cap 2" in line for line in lines):
            print("check-quotas self-test FAIL: over-cap roles not caught: %s" % lines)
            return 1
        if not any("has 3 members > cap 2" in line for line in lines):
            print("check-quotas self-test FAIL: over-cap team not caught")
            return 1
        os.unlink(os.path.join(scratch, ".agents", "agents", "c.md"))
        with open(os.path.join(scratch, ".agents", "teams", "team.md"), "w", encoding="utf-8") as h:
            h.write("# team\n\n## Members\n- a\n- b\n")
        count, lines = run(scratch)
        if count:
            print("check-quotas self-test FAIL: clean copy did not green: %s" % lines)
            return 1
        if "roles 2/2" not in lines[-1] or "team members 2/2" not in lines[-1]:
            print("check-quotas self-test FAIL: summary lacks ratios: %s" % lines[-1])
            return 1
        with open(os.path.join(common, "agents.md"), "w", encoding="utf-8") as handle:
            handle.write(
                "# Agents\n\n## Role Roster and Quotas\n\n"
                "| Asset | Hard cap |\n|---|---|\n"
                "| Team members | 2 |\n| MCP servers | no count cap |\n"
            )
        count, lines = run(scratch)
        if not count or not any("lacks a Roles cap row" in line for line in lines):
            print("check-quotas self-test FAIL: missing Roles cap row not caught: %s" % lines)
            return 1
        os.unlink(os.path.join(common, "agents.md"))
        count, lines = run(scratch)
        if not count or "quota table missing" not in lines[0]:
            print("check-quotas self-test FAIL: missing quota table not caught")
            return 1
        print(
            "check-quotas self-test OK (over-cap red, clean green, "
            "missing cap row red, missing table red)"
        )
        return 0
    finally:
        shutil.rmtree(scratch, ignore_errors=True)


def main(argv):
    if "--self-test" in argv:
        return self_test()
    root = os.path.abspath(argv[0]) if argv else ROOT
    fails, lines = run(root)
    for line in lines[:-1]:
        print("CHECK-QUOTAS ✗ " + line)
    mark = "✓" if not fails else "✗"
    print("CHECK-QUOTAS %s %s" % (mark, lines[-1]))
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
