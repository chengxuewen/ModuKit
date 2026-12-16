#!/usr/bin/env python3
"""Memory index gate.

Active memory ledgers (`.agents/memorys/*.md`) above 100 KiB must carry a
`<!-- BEGIN:memory-index ... -->` ... `<!-- END:memory-index -->` block whose
data rows equal the file's `## ` heading count. A stale index is red; a file
under the threshold without an index is fine.

Exit 0 clean, 1 findings. `--self-test` plants an unindexed big ledger, a stale
index and a clean indexed ledger in a scratch tree (C0).
"""

import os
import re
import shutil
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
BEGIN = "<!-- BEGIN:memory-index"
END = "<!-- END:memory-index -->"
LIMIT = 100 * 1024


def check_root(root):
    mem = os.path.join(root, ".agents", "memorys")
    if not os.path.isdir(mem):
        print("MEMORY-INDEX - (no memorys dir)")
        return 0
    fails = []
    checked = 0
    for name in sorted(os.listdir(mem)):
        if not name.endswith(".md"):
            continue
        path = os.path.join(mem, name)
        with open(path, encoding="utf-8") as handle:
            text = handle.read()
        size = len(text.encode("utf-8"))
        has_block = BEGIN in text and END in text
        if size > LIMIT and not has_block:
            fails.append("%s: %d B over %d and no memory-index block" % (name, size, LIMIT))
            continue
        if not has_block:
            continue
        if text.count(BEGIN) != 1 or text.count(END) != 1 or text.index(BEGIN) > text.index(END):
            fails.append("%s: malformed memory-index markers" % name)
            continue
        block = text[text.index(BEGIN):text.index(END)]
        rows = [
            line for line in block.splitlines()
            if line.startswith("| ") and not line.startswith("| ID |") and not line.startswith("|---")
        ]
        heads = len(re.findall(r"^## ", text, re.M))
        checked += 1
        if len(rows) != heads:
            fails.append("%s: index rows %d != sections %d (stale index)" % (name, len(rows), heads))
    for item in fails:
        print("MEMORY-INDEX ✗ " + item)
    if fails:
        print("MEMORY-INDEX ✗ %d problem(s)" % len(fails))
        return 1
    print("MEMORY-INDEX ✓ %d indexed ledger(s) consistent" % checked)
    return 0


def self_test():
    scratch = tempfile.mkdtemp(prefix="memory-index-")
    try:
        mem = os.path.join(scratch, ".agents", "memorys")
        os.makedirs(mem)
        with open(os.path.join(mem, "small.md"), "w", encoding="utf-8") as handle:
            handle.write("# small\n\n## One\n")
        big = os.path.join(mem, "big.md")
        filler = "x" * 110000
        with open(big, "w", encoding="utf-8") as handle:
            handle.write("# big\n\n## A\n" + filler + "\n## B\n")
        if check_root(scratch) == 0:
            print("MEMORY-INDEX ✗ self-test: unindexed big ledger did not red")
            return 1
        with open(big, "w", encoding="utf-8") as handle:
            handle.write(
                "# big\n\n"
                "<!-- BEGIN:memory-index (generated; row count must equal the section count) -->\n"
                "| ID | Section |\n|---|---|\n| A | A |\n"
                "<!-- END:memory-index -->\n\n## A\n" + filler + "\n## B\n"
            )
        if check_root(scratch) == 0:
            print("MEMORY-INDEX ✗ self-test: stale index did not red")
            return 1
        with open(big, "w", encoding="utf-8") as handle:
            handle.write(
                "# big\n\n"
                "<!-- BEGIN:memory-index (generated; row count must equal the section count) -->\n"
                "| ID | Section |\n|---|---|\n| A | A |\n| B | B |\n"
                "<!-- END:memory-index -->\n\n## A\n" + filler + "\n## B\n"
            )
        if check_root(scratch) != 0:
            print("MEMORY-INDEX ✗ self-test: clean indexed ledger did not green")
            return 1
        print("MEMORY-INDEX ✓ self-test (missing block red, stale index red, clean green)")
        return 0
    finally:
        shutil.rmtree(scratch, ignore_errors=True)


def main(argv):
    if "--self-test" in argv:
        return self_test()
    return check_root(ROOT)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
