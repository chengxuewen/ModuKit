#!/usr/bin/env python3
"""check-provenance.py -- the port ledger and the tree must agree.

WHAT IT CHECKS (three directions, so neither side drifts silently)
  A forward   every adopted ledger row's destination exists (file, dir or glob;
              a row may list two destinations separated by " / ").
  B donor     every adopted row's donor side resolves under the donor clone;
              "same" means the destination path, an explicit path is read as-is.
  C reverse   every skill whose frontmatter names VisiaEngine is named by a
              ledger row -- a copy that forgets its row is exactly the drift a
              ledger without a check cannot see.

WHY
  NOTICE claims a per-file port; docs/reference/visiaengine.md is that ledger.
  2026-12-14 repo-audit (F3) measured 31 VisiaEngine-sourced skills against 27
  ledger rows: four adapted copies and one alias stub had never been registered.
  The ledger is now complete, and this gate keeps it that way. Donor precedent:
  `.refinfo/OpenDIADS/scripts/gate-provenance.sh` (three bidirectional checks).

The donor clone is gitignored, so check B prints a loud SKIP (never a silent
green) on a checkout without `.refinfo/VisiaEngine`.

Exit 0 clean, 1 findings. `--self-test` builds a scratch tree, plants a ghost
destination and an unregistered skill, expects red, then a clean copy green.
"""

import os
import re
import shutil
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
LEDGER = os.path.join(ROOT, "docs", "reference", "visiaengine.md")
DONOR = os.path.join(ROOT, ".refinfo", "VisiaEngine")


def cells(line):
    return [c.strip() for c in line.split("|")]


def rows(text):
    """Yield (destination, donor-side, mode) for adopted ledger rows."""
    for line in text.splitlines():
        if not line.startswith("| `"):
            continue
        c = cells(line)
        if len(c) < 5:
            continue
        dest, source, mode = c[1], c[2], c[3]
        if "`" not in dest:
            continue
        if "not adopted" in source:
            continue
        yield dest, source, mode


def tokens(cell):
    """Split a cell like `a.md` / `b.md` into bare paths."""
    out = []
    for part in cell.split(" / "):
        part = part.strip().strip("`").strip()
        if part:
            out.append(part)
    return out


def exists_any(root, rel):
    if "*" in rel:
        import glob
        return bool(glob.glob(os.path.join(root, rel)))
    rel = rel.rstrip("/")
    return os.path.exists(os.path.join(root, rel))


def check(root):
    findings = []
    ledger = os.path.join(root, "docs", "reference", "visiaengine.md")
    donor = os.path.join(root, ".refinfo", "VisiaEngine")
    if not os.path.isfile(ledger):
        return [f"ledger missing: {os.path.relpath(ledger, root)}"]
    text = open(ledger, encoding="utf-8").read()

    adopted = 0
    named = set()
    have_donor = os.path.isdir(donor)
    for dest_cell, source_cell, _mode in rows(text):
        adopted += 1
        for dest in tokens(dest_cell):
            if dest.startswith(".agents/skills/"):
                named.add(dest.split("/")[2])
            if not exists_any(root, dest):
                findings.append(f"A: destination missing: {dest}")
        if not have_donor:
            continue
        srcs = [tokens(dest_cell)[0]] if source_cell.strip() == "same" else tokens(source_cell)
        for src in srcs:
            if not exists_any(donor, src):
                findings.append(f"B: donor side missing: {src}")

    if not have_donor:
        print("check-provenance: skip check B (no .refinfo/VisiaEngine clone here)")

    skills_dir = os.path.join(root, ".agents", "skills")
    ve_skills = []
    if os.path.isdir(skills_dir):
        for name in sorted(os.listdir(skills_dir)):
            path = os.path.join(skills_dir, name, "SKILL.md")
            if not os.path.isfile(path):
                continue
            head = open(path, encoding="utf-8").read(800)
            if "VisiaEngine" in head:
                ve_skills.append(name)
                if name not in named:
                    findings.append(f"C: VisiaEngine-sourced skill has no ledger row: {name}")

    findings.append(f"info: {adopted} adopted rows, {len(ve_skills)} VisiaEngine-sourced skills")
    return findings


def self_test():
    scratch = tempfile.mkdtemp(prefix="check-provenance-")
    try:
        os.makedirs(os.path.join(scratch, "docs", "reference"))
        os.makedirs(os.path.join(scratch, ".refinfo", "VisiaEngine", ".agents", "skills", "alpha"))
        os.makedirs(os.path.join(scratch, ".agents", "skills", "alpha"))
        os.makedirs(os.path.join(scratch, ".agents", "skills", "beta"))
        with open(os.path.join(scratch, ".refinfo", "VisiaEngine", ".agents", "skills", "alpha", "SKILL.md"), "w") as f:
            f.write("# alpha\n")
        with open(os.path.join(scratch, ".agents", "skills", "alpha", "SKILL.md"), "w") as f:
            f.write('---\nsource: "VisiaEngine (test)"\n---\n')
        with open(os.path.join(scratch, ".agents", "skills", "beta", "SKILL.md"), "w") as f:
            f.write('---\nsource: "VisiaEngine (test)"\n---\n')
        ledger = os.path.join(scratch, "docs", "reference", "visiaengine.md")
        with open(ledger, "w") as f:
            f.write("| Dest | Source | Mode | Batch |\n|---|---|---|---|\n")
            f.write("| `.agents/skills/alpha/` | same | adapt | B5a |\n")
        planted = check(scratch)
        if not any("C: VisiaEngine-sourced skill has no ledger row: beta" in x for x in planted):
            print("self-test FAIL: unregistered skill not caught")
            return 1
        with open(ledger, "a") as f:
            f.write("| `.agents/skills/ghost/` | same | adapt | B5a |\n")
        if not any("A: destination missing: .agents/skills/ghost/" in x for x in check(scratch)):
            print("self-test FAIL: ghost destination not caught")
            return 1
        # Clean copy: register beta, drop the ghost, donor sides exist.
        os.makedirs(os.path.join(scratch, ".refinfo", "VisiaEngine", ".agents", "skills", "beta"))
        with open(ledger, "w") as f:
            f.write("| Dest | Source | Mode | Batch |\n|---|---|---|---|\n")
            f.write("| `.agents/skills/alpha/` | same | adapt | B5a |\n")
            f.write("| `.agents/skills/beta/` | same | adapt | B5a |\n")
        if check(scratch)[0].startswith(("A:", "B:", "C:")):
            print("self-test FAIL: clean copy went red")
            for x in check(scratch):
                print("  " + x)
            return 1
        print("self-test OK (check-provenance.py): ghost dest red, unregistered skill red, clean green")
        return 0
    finally:
        shutil.rmtree(scratch, ignore_errors=True)


def main(argv):
    if "--self-test" in argv:
        return self_test()
    findings = check(ROOT)
    info = [x for x in findings if x.startswith("info: ")]
    bad = [x for x in findings if not x.startswith("info: ")]
    for line in info:
        print("check-provenance: " + line[6:])
    if bad:
        for line in bad:
            print("check-provenance: " + line)
        return 1
    print("check-provenance: ok (ledger destinations, donor sides and the skill reverse check agree)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
