#!/usr/bin/env python3
"""Rules / census lint: always-on annex, layer-2 budget, `check.sh` leg parity.

Checks (true source only):
  1. `.agents/rules/common/constraints.md` keeps a `## Always-On Core` table
     with 1..5 sequential rows (no donor markers required);
  2. `.agents/rules/**/*.md` folders (`<domain>-<stem>`) do not collide and
     include `common-constraints`; the layer-2 description budget
     (`rule_descriptions` from agent-targets.json, H1 fallback) stays within
     12000 characters;
  3. `scripts/check.sh --list` and the leg labels emitted by its `note "..."`
     lines agree statically; every listed leg resolves to an emitted label
     (one documented alias: regen-fdset -> regen-diff) and no emitted label
     is unlisted.

Exit 0 clean, 1 findings. `--self-test` plants a broken annex, an over-budget
description set, a folder collision and a deleted body leg in a scratch tree
(C0).
"""

import json
import os
import re
import shutil
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
BUDGET = 12000
ALIASES = {"regen-fdset": "regen-diff"}
NOTE_RE = re.compile(r'note\s+"([^"\n]*)"')
LABEL_RE = re.compile(r"^(ok|skip|FAIL)\s+([A-Za-z0-9_-]+)")


def read_text(path):
    with open(path, encoding="utf-8", errors="replace") as handle:
        return handle.read()


def parse_core(annex_text):
    match = re.search(r"^## Always-On Core.*$", annex_text, re.M)
    if not match:
        return None
    rest = annex_text[match.end():]
    nxt = re.search(r"^## ", rest, re.M)
    block = rest[:nxt.start()] if nxt else rest
    rows = []
    for line in block.splitlines():
        rm = re.match(r"^\|\s*(\d+)\s*\|\s*(.+?)\s*\|\s*(.+?)\s*\|\s*$", line)
        if rm:
            rows.append((int(rm.group(1)), rm.group(2), rm.group(3)))
    return rows


def first_h1(text):
    if text.startswith("---\n"):
        end = text.find("\n---", 4)
        if end >= 0:
            text = text[end + 4:]
    for line in text.splitlines():
        if line.startswith("# "):
            return line[2:].strip()
    return None


def check_annex(root):
    path = os.path.join(root, ".agents", "rules", "common", "constraints.md")
    findings = []
    if not os.path.isfile(path):
        return None, ["annex missing at .agents/rules/common/constraints.md"]
    rows = parse_core(read_text(path))
    if rows is None:
        return None, ["always-on core annex missing: no `## Always-On Core` heading"]
    if not rows:
        findings.append("always-on core annex has no parsed rows")
    elif len(rows) > 5:
        findings.append("always-on core has %d rows (cap 5)" % len(rows))
    indices = [row[0] for row in rows]
    if rows and indices != list(range(1, len(rows) + 1)):
        findings.append("annex indices not sequential: %s" % indices)
    if any(not text.strip() or not why.strip() for _idx, text, why in rows):
        findings.append("annex row has an empty constraint or rationale")
    return rows, findings


def _descriptions(root):
    path = os.path.join(root, "scripts", "agents", "agent-targets.json")
    try:
        cfg = json.loads(read_text(path))
    except (OSError, ValueError):
        return {}
    merged = {}
    for target in cfg.get("targets", []):
        descs = target.get("rule_descriptions") or {}
        if isinstance(descs, dict):
            merged.update(descs)
    return merged


def check_layer2(root):
    rules_root = os.path.join(root, ".agents", "rules")
    findings = []
    if not os.path.isdir(rules_root):
        return 0, 0, ["rules directory missing at .agents/rules"]
    descriptions = _descriptions(root)
    folders = {}
    total = 0
    for dirpath, dirnames, filenames in os.walk(rules_root):
        dirnames[:] = sorted(d for d in dirnames if not d.startswith(".") and d != "__pycache__")
        domain = os.path.basename(dirpath)
        for name in sorted(filenames):
            if not name.endswith(".md") or name == "README.md":
                continue
            path = os.path.join(dirpath, name)
            stem = name[:-3]
            folder = "%s-%s" % (domain, stem)
            if folder in folders:
                findings.append(
                    "layer-2 folder collision: %s (%s and %s)"
                    % (folder, os.path.relpath(folders[folder], root), os.path.relpath(path, root))
                )
                continue
            folders[folder] = path
            desc = descriptions.get(folder)
            if desc is None:
                desc = first_h1(read_text(path)) or folder
            total += len(desc)
    if "common-constraints" not in folders:
        findings.append("layer-2 does not cover constraints.md itself (self-coverage)")
    if total > BUDGET:
        findings.append("layer-2 description budget exceeded: %d > %d chars" % (total, BUDGET))
    return len(folders), total, findings


def parse_list(check_text):
    start = check_text.find('if [ "${1:-}" = "--list" ]; then')
    if start < 0:
        return None
    marker = check_text.find("cat <<'EOF'", start)
    if marker < 0:
        return None
    body_start = check_text.find("\n", marker)
    end = check_text.find("\nEOF", body_start)
    if body_start < 0 or end < 0:
        return None
    return [line.strip() for line in check_text[body_start + 1:end].splitlines() if line.strip()]


def parse_emitted(check_text):
    labels = set()
    for value in NOTE_RE.findall(check_text):
        match = LABEL_RE.match(value)
        if match:
            labels.add(match.group(2))
    return labels


def check_parity(root):
    path = os.path.join(root, "scripts", "check.sh")
    if not os.path.isfile(path):
        return None, None, ["scripts/check.sh missing"]
    text = read_text(path)
    listed = parse_list(text)
    if listed is None:
        return None, None, ["check.sh --list heredoc not found"]
    emitted = parse_emitted(text)
    findings = []
    resolved = {ALIASES.get(name, name) for name in listed}
    for name in sorted(resolved - emitted):
        findings.append("listed leg not emitted in check.sh body: %s" % name)
    for name in sorted(emitted - resolved):
        findings.append("emitted label unlisted in check.sh --list: %s" % name)
    return listed, emitted, findings


def check_root(root):
    rows, findings = check_annex(root)
    folders, total, layer_findings = check_layer2(root)
    listed, emitted, parity_findings = check_parity(root)
    findings.extend(layer_findings)
    findings.extend(parity_findings)
    summary = {
        "rows": len(rows) if rows else 0,
        "folders": folders,
        "chars": total,
        "listed": len(listed) if listed else 0,
        "emitted": len(emitted) if emitted else 0,
    }
    return findings, summary


def report(root):
    findings, summary = check_root(root)
    if findings:
        for item in findings:
            print("RULES-LINT ✗ " + item)
        print("RULES-LINT ✗ %d finding(s)" % len(findings))
        return 1
    print(
        "RULES-LINT ✓ annex %d/5 rows, layer-2 %d folders, descriptions %d/%d chars, "
        "parity %d listed / %d emitted"
        % (
            summary["rows"],
            summary["folders"],
            summary["chars"],
            BUDGET,
            summary["listed"],
            summary["emitted"],
        )
    )
    return 0


def _write(path, text):
    parent = os.path.dirname(path)
    if parent and not os.path.isdir(parent):
        os.makedirs(parent)
    with open(path, "w", encoding="utf-8") as handle:
        handle.write(text)


ANNEX = """# Constraints

## Always-On Core (fixture)

| # | Constraint | Why always-on |
|---|---|---|
| 1 | Verify immediately. | Evidence. |
| 2 | Never weaken a gate. | Constitution. |
"""

CHECK = """if [ "${1:-}" = "--list" ]; then
  cat <<'EOF'
alpha
beta
regen-fdset
EOF
  exit 0
fi
note "ok alpha"
note "FAIL beta"
note "ok regen-diff"
"""

CONFIG = {
    "targets": [
        {
            "label": "codebuddy",
            "rule_descriptions": {
                "common-constraints": "Always apply: constraints.",
                "common-other": "Other rule.",
                "rust-coding-style": "Rust style.",
            },
        }
    ]
}


def build_fixture(root):
    _write(os.path.join(root, ".agents", "rules", "common", "constraints.md"), ANNEX)
    _write(os.path.join(root, ".agents", "rules", "common", "other.md"), "# Other\n")
    _write(os.path.join(root, ".agents", "rules", "rust", "coding-style.md"), "# Rust Style\n")
    _write(os.path.join(root, "scripts", "check.sh"), CHECK)
    _write(
        os.path.join(root, "scripts", "agents", "agent-targets.json"),
        json.dumps(CONFIG, indent=2) + "\n",
    )


def self_test():
    scratch = tempfile.mkdtemp(prefix="rules-lint-")
    try:
        clean = os.path.join(scratch, "clean")
        build_fixture(clean)
        findings, _summary = check_root(clean)
        if findings:
            print("RULES-LINT ✗ self-test: clean fixture red: %s" % findings)
            return 1

        broken = os.path.join(scratch, "broken")
        build_fixture(broken)
        _write(os.path.join(broken, ".agents", "rules", "common", "constraints.md"), "# No annex\n")
        findings, _summary = check_root(broken)
        if not any("annex" in item for item in findings):
            print("RULES-LINT ✗ self-test: broken annex not caught")
            return 1

        over = os.path.join(scratch, "over")
        build_fixture(over)
        cfg = json.loads(json.dumps(CONFIG))
        cfg["targets"][0]["rule_descriptions"]["common-other"] = "x" * 13000
        _write(
            os.path.join(over, "scripts", "agents", "agent-targets.json"),
            json.dumps(cfg, indent=2) + "\n",
        )
        findings, _summary = check_root(over)
        if not any("budget" in item for item in findings):
            print("RULES-LINT ✗ self-test: over-budget descriptions not caught")
            return 1

        collision = os.path.join(scratch, "collision")
        build_fixture(collision)
        _write(os.path.join(collision, ".agents", "rules", "common", "sub", "dup.md"), "# Dup\n")
        _write(os.path.join(collision, ".agents", "rules", "rust", "sub", "dup.md"), "# Dup\n")
        findings, _summary = check_root(collision)
        if not any("folder collision" in item for item in findings):
            print("RULES-LINT ✗ self-test: folder collision not caught")
            return 1

        deleted = os.path.join(scratch, "deleted")
        build_fixture(deleted)
        _write(
            os.path.join(deleted, "scripts", "check.sh"),
            CHECK.replace('note "FAIL beta"\n', ""),
        )
        findings, _summary = check_root(deleted)
        if not any("alpha" in item or "beta" in item for item in findings):
            print("RULES-LINT ✗ self-test: deleted body leg not caught")
            return 1

        print(
            "RULES-LINT ✓ self-test (broken annex red, over-budget red, "
            "folder collision red, deleted body leg red, clean green)"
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
