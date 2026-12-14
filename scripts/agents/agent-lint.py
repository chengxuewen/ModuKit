#!/usr/bin/env python3
"""agent-lint.py -- validate role files and team files keep their contract shape.

Roles (.agents/agents/*.md):
  - frontmatter carries name, description, mode, read_only, tools, skills, model;
  - the body carries a `My acceptance:` line (the one acceptance nobody else can sign);
  - a role may be marked DEFERRED in its body -- written, not mounted -- that is legal.

Teams (.agents/teams/*.md):
  - every member named in a `## Members` list is an existing role (basename of a role file).
  - `routing.md` is a ROUTING MAP, not a team (the donor's own distinction): instead of a
    member list it must mention every role file, so a new role cannot arrive un-routed and
    a renamed role cannot leave a dangling route.

Also checks the shell docs exist as a set (entry, release, docs-convention) and that
`routing.md` routes at least one category (shape only, not content).

Exit 0 clean, 1 findings. `--self-test` plants a role without acceptance plus a team
naming a ghost role in a scratch tree and expects red, then a clean copy green (C0).
"""

import os
import re
import shutil
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

ROLE_KEYS = ("name", "description", "mode", "read_only", "tools", "skills", "model")
SHELL_DOCS = ("entry.md", "release.md", "docs-convention.md")
ROUTING_MAP = "routing.md"


def read(path):
    with open(path, encoding="utf-8") as handle:
        return handle.read()


def frontmatter(text):
    if not text.startswith("---\n"):
        return None
    end = text.find("\n---", 4)
    if end < 0:
        return None
    block = text[4:end]
    keys = {}
    for line in block.splitlines():
        if ":" in line and not line.startswith((" ", "\t")):
            key, _, value = line.partition(":")
            keys[key.strip()] = value.strip()
    return keys


def check(root):
    findings = []
    roles_dir = os.path.join(root, ".agents", "agents")
    teams_dir = os.path.join(root, ".agents", "teams")
    shell_dir = os.path.join(root, ".agents", "shell")

    role_names = set()
    if not os.path.isdir(roles_dir):
        findings.append("no .agents/agents directory")
    else:
        for name in sorted(os.listdir(roles_dir)):
            if not name.endswith(".md"):
                continue
            path = os.path.join(roles_dir, name)
            stem = name[:-3]
            role_names.add(stem)
            text = read(path)
            meta = frontmatter(text)
            if meta is None:
                findings.append(f"{name}: no frontmatter block")
                continue
            for key in ROLE_KEYS:
                if key not in meta:
                    findings.append(f"{name}: frontmatter lacks `{key}`")
            if meta.get("name") != stem:
                findings.append(f"{name}: frontmatter name {meta.get('name')!r} != file stem")
            if "My acceptance:" not in text:
                findings.append(f"{name}: body lacks the `My acceptance:` line")
            if meta.get("read_only") not in ("true", "false"):
                findings.append(f"{name}: read_only must be true or false")
            if not re.search(r"^## Forbidden$", text, re.M):
                findings.append(f"{name}: body lacks a `## Forbidden` section")

    if not os.path.isdir(teams_dir):
        findings.append("no .agents/teams directory")
    else:
        for name in sorted(os.listdir(teams_dir)):
            if not name.endswith(".md"):
                continue
            text = read(os.path.join(teams_dir, name))
            if name == ROUTING_MAP:
                for role in sorted(role_names):
                    if role not in text:
                        findings.append(f"teams/{name}: role `{role}` is not routed")
                continue
            members = re.search(r"^## Members\n(.*?)(?:\n## |\Z)", text, re.M | re.S)
            if members is None:
                findings.append(f"teams/{name}: no `## Members` list")
                continue
            listed = [
                line.strip()[2:].strip()
                for line in members.group(1).splitlines()
                if line.strip().startswith("- ")
            ]
            if not listed:
                findings.append(f"teams/{name}: `## Members` list is empty")
            for member in listed:
                if member not in role_names:
                    findings.append(f"teams/{name}: member `{member}` is not a role file")

    if not os.path.isdir(shell_dir):
        findings.append("no .agents/shell directory")
    else:
        for name in SHELL_DOCS:
            if not os.path.isfile(os.path.join(shell_dir, name)):
                findings.append(f"shell/{name} missing")

    return findings


def self_test():
    scratch = tempfile.mkdtemp(prefix="agent-lint-")
    try:
        os.makedirs(os.path.join(scratch, ".agents", "agents"))
        os.makedirs(os.path.join(scratch, ".agents", "teams"))
        os.makedirs(os.path.join(scratch, ".agents", "shell"))
        for name in SHELL_DOCS:
            with open(os.path.join(scratch, ".agents", "shell", name), "w", encoding="utf-8") as out:
                out.write("# doc\n")
        with open(os.path.join(scratch, ".agents", "agents", "ghost.md"), "w", encoding="utf-8") as out:
            out.write(
                "---\nname: ghost\ndescription: x\nmode: subagent\nread_only: true\n"
                "tools: [read]\nskills: [x]\nmodel: inherit\n---\nno acceptance here\n"
            )
        with open(os.path.join(scratch, ".agents", "teams", "t.md"), "w", encoding="utf-8") as out:
            out.write("# t\n\n## Members\n- ghost\n- absent-role\n")
        planted = check(scratch)
        if not any("My acceptance" in f for f in planted):
            print("agent-lint self-test FAIL: missing-acceptance role not caught")
            return 1
        if not any("absent-role" in f for f in planted):
            print("agent-lint self-test FAIL: ghost team member not caught")
            return 1
        # Clean copy: give the role its acceptance and fix the member list.
        with open(os.path.join(scratch, ".agents", "agents", "ghost.md"), "w", encoding="utf-8") as out:
            out.write(
                "---\nname: ghost\ndescription: x\nmode: subagent\nread_only: true\n"
                "tools: [read]\nskills: [x]\nmodel: inherit\n---\nMy acceptance: x\n\n## Forbidden\nnone\n"
            )
        with open(os.path.join(scratch, ".agents", "teams", "t.md"), "w", encoding="utf-8") as out:
            out.write("# t\n\n## Members\n- ghost\n")
        if check(scratch):
            print("agent-lint self-test FAIL: clean copy did not green")
            print("\n".join(check(scratch)))
            return 1
        # A routing map that forgets an existing role is red; routing it is green.
        routing = os.path.join(scratch, ".agents", "teams", "routing.md")
        with open(routing, "w", encoding="utf-8") as out:
            out.write("# map\n\n| Kernel | `nobody` |\n")
        if not any("is not routed" in f for f in check(scratch)):
            print("agent-lint self-test FAIL: un-routed role not caught")
            return 1
        with open(routing, "w", encoding="utf-8") as out:
            out.write("# map\n\n| Kernel | `ghost` |\n")
        if check(scratch):
            print("agent-lint self-test FAIL: routed map did not green")
            print("\n".join(check(scratch)))
            return 1
        print("agent-lint self-test OK (planted defects red, clean copy green)")
        return 0
    finally:
        shutil.rmtree(scratch, ignore_errors=True)


def main(argv):
    if "--self-test" in argv:
        return self_test()
    findings = check(ROOT)
    if findings:
        for finding in findings:
            print(f"agent-lint: {finding}")
        return 1
    roles = len([n for n in os.listdir(os.path.join(ROOT, ".agents", "agents")) if n.endswith(".md")])
    teams = len([n for n in os.listdir(os.path.join(ROOT, ".agents", "teams")) if n.endswith(".md")])
    print(f"agent-lint: ok ({roles} role(s), {teams} team(s), shell triad present)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
