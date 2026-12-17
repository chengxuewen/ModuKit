#!/usr/bin/env python3
"""Book table-of-contents guard (B5, adoption-followups).

Checks `book/toc.toml` without needing a built book:
  - every tutorial chapter source under docs/tutorials/ appears exactly once;
  - every docs/tutorials/*.md file is listed;
  - tutorial chapters keep the stable numeric order (README first, then 01,
    02, 02b, 03 ... 16);
  - every tutorial chapter carries a group, and group runs are contiguous
    (no group heading repeats after another group);
  - every chapter source file exists.

Self-test: clean scratch toc greens; a planted missing chapter, duplicate
chapter, non-contiguous group and missing source file each redden.
"""

from __future__ import print_function

import os
import re
import shutil
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def parse_chapters(text):
    chapters = []
    current = None
    in_chapter = False
    for raw in text.splitlines():
        line = raw.strip()
        if line == "[[chapter]]":
            if current is not None:
                chapters.append(current)
            current = {}
            in_chapter = True
            continue
        if line.startswith("[[") and line != "[[chapter]]":
            if current is not None:
                chapters.append(current)
                current = None
            in_chapter = False
            continue
        if not in_chapter or current is None:
            continue
        match = re.match(r'^([A-Za-z0-9_]+)\s*=\s*"([^"]*)"', line)
        if match:
            current[match.group(1)] = match.group(2)
    if current is not None:
        chapters.append(current)
    return chapters


def tutorial_order_key(source):
    base = source.rsplit("/", 1)[-1]
    if base == "README.md":
        return (-1, "")
    match = re.match(r"(\d+)([a-z]?)", base)
    if not match:
        return (999, base)
    return (int(match.group(1)), match.group(2))


def check_toc(root):
    path = os.path.join(root, "book", "toc.toml")
    if not os.path.isfile(path):
        return ["missing book/toc.toml"]
    with open(path, encoding="utf-8") as handle:
        chapters = parse_chapters(handle.read())
    failures = []
    if not chapters:
        return ["book/toc.toml has no [[chapter]] entries"]
    for entry in chapters:
        source = entry.get("source")
        if not source:
            failures.append("chapter without source: %r" % (entry,))
            continue
        candidate = os.path.join(root, source)
        if not os.path.isfile(candidate) and not os.path.isfile(
            os.path.join(root, "book", source)
        ):
            failures.append("chapter source missing: %s" % source)

    tutorials_dir = os.path.join(root, "docs", "tutorials")
    disk = []
    if os.path.isdir(tutorials_dir):
        disk = sorted(
            name for name in os.listdir(tutorials_dir) if name.endswith(".md")
        )
    listed = [
        entry["source"]
        for entry in chapters
        if entry.get("source", "").startswith("docs/tutorials/")
    ]
    seen = set()
    for source in listed:
        if source in seen:
            failures.append("duplicate tutorial chapter: %s" % source)
        seen.add(source)
    for name in disk:
        source = "docs/tutorials/" + name
        if source not in seen:
            failures.append("tutorial file not in toc: %s" % source)
    for source in listed:
        base = source.rsplit("/", 1)[-1]
        if base.endswith(".md") and base not in disk:
            failures.append("tutorial chapter has no file: %s" % source)

    ordered = sorted(listed, key=tutorial_order_key)
    if listed != ordered:
        failures.append(
            "tutorial chapters out of numeric order (expected %s)"
            % ", ".join(ordered)
        )

    groups = []
    for entry in chapters:
        source = entry.get("source", "")
        if not source.startswith("docs/tutorials/"):
            continue
        group = entry.get("group", "").strip()
        if not group:
            failures.append("tutorial chapter has no group: %s" % source)
            continue
        if not groups or groups[-1] != group:
            if group in groups:
                failures.append(
                    "non-contiguous tutorial group %r at %s" % (group, source)
                )
            groups.append(group)
    if len(groups) < 2:
        failures.append("tutorials are not split into learning-path groups")
    return failures


def self_test():
    scratch = tempfile.mkdtemp(prefix="book-toc-selftest.")
    try:
        os.makedirs(os.path.join(scratch, "book"))
        tut = os.path.join(scratch, "docs", "tutorials")
        os.makedirs(tut)
        for name in ("README.md", "01-first.md", "02-second.md"):
            with open(os.path.join(tut, name), "w", encoding="utf-8") as handle:
                handle.write("# %s\n" % name)
        good = (
            '[[chapter]]\ntitle = "Tutorials"\nsource = "docs/tutorials/README.md"\n'
            'group = "Start here"\n\n'
            '[[chapter]]\ntitle = "01"\nsource = "docs/tutorials/01-first.md"\n'
            'group = "Start here"\n\n'
            '[[chapter]]\ntitle = "02"\nsource = "docs/tutorials/02-second.md"\n'
            'group = "Next steps"\n'
        )
        toc = os.path.join(scratch, "book", "toc.toml")
        with open(toc, "w", encoding="utf-8") as handle:
            handle.write(good)
        if check_toc(scratch):
            print("check-book-toc self-test FAIL: clean toc did not pass")
            return 1
        with open(toc, "w", encoding="utf-8") as handle:
            handle.write(good.replace(
                '[[chapter]]\ntitle = "02"\nsource = "docs/tutorials/02-second.md"\n'
                'group = "Next steps"\n',
                "",
            ))
        if not check_toc(scratch):
            print("check-book-toc self-test FAIL: missing chapter not caught")
            return 1
        duplicate = good + (
            '[[chapter]]\ntitle = "01 again"\nsource = "docs/tutorials/01-first.md"\n'
            'group = "Next steps"\n'
        )
        with open(toc, "w", encoding="utf-8") as handle:
            handle.write(duplicate)
        if not check_toc(scratch):
            print("check-book-toc self-test FAIL: duplicate chapter not caught")
            return 1
        noncontiguous = good.replace(
            'source = "docs/tutorials/README.md"\ngroup = "Start here"',
            'source = "docs/tutorials/README.md"\ngroup = "Next steps"',
        )
        with open(toc, "w", encoding="utf-8") as handle:
            handle.write(noncontiguous)
        if not check_toc(scratch):
            print("check-book-toc self-test FAIL: non-contiguous group not caught")
            return 1
        with open(toc, "w", encoding="utf-8") as handle:
            handle.write(good.replace("02-second.md", "02-missing-file.md"))
        if not check_toc(scratch):
            print("check-book-toc self-test FAIL: missing source not caught")
            return 1
        print("check-book-toc self-test OK (clean green; four planted defects red)")
        return 0
    finally:
        shutil.rmtree(scratch, ignore_errors=True)


def main(argv):
    if "--self-test" in argv:
        return self_test()
    root = os.environ.get("MODUKIT_BOOK_TOC_ROOT") or ROOT
    failures = check_toc(root)
    if failures:
        for failure in failures:
            print("check-book-toc: RED %s" % failure)
        return 1
    print("check-book-toc: ok (tutorial census, numeric order and contiguous groups)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
