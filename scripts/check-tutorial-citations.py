#!/usr/bin/env python3
"""Tutorial source-citation checker (adjudication 7-C, 2026-12-17).

Every code block quoted from repository source in docs/tutorials/*.md carries
a machine-readable anchor immediately before the fence:

    <!-- cite path="relative/source" symbol="function_or_symbol" -->

The checker verifies that the path exists, the symbol string occurs in the
source, and each snippet segment (normalized whitespace; segments split by a
line containing only `...`) occurs in the source in order. Exact `file:line`
citations are rejected in tutorials: they drift silently once source moves.

Self-test: --self-test plants a clean citation (green), then a bad path, a
bad symbol and a bad snippet (each must red) in a scratch tree.
"""

from __future__ import annotations

import os
import re
import sys

CITE_RE = re.compile(r'<!--\s*cite\s+path="([^"]+)"\s+symbol="([^"]+)"\s*-->')
LINE_CITE_RE = re.compile(r'`[^`\s]+\.(?:rs|c|cc|cpp|py|mjs|js|h|toml|sh):\d+(?:-\d+)?`')


def normalize(text: str) -> str:
    return re.sub(r"\s+", " ", text).strip()


def check_doc(root: str, doc: str) -> int:
    failures = 0
    path = os.path.join(root, doc)
    text = open(path, encoding="utf-8").read()
    lines = text.splitlines()

    for lineno, line in enumerate(lines, 1):
        if LINE_CITE_RE.search(line):
            print(f"check-tutorial-citations: RED {doc}:{lineno}: exact file:line citation is not allowed (use a cite anchor)")
            failures += 1

    in_fence = False
    block: list[str] = []
    pending: tuple[int, str, str] | None = None
    for lineno, line in enumerate(lines, 1):
        if line.strip().startswith("```"):
            if not in_fence:
                in_fence = True
                block = []
                if pending is None:
                    # look back up to two lines for a cite marker
                    for back in range(lineno - 2, max(-1, lineno - 4), -1):
                        m = CITE_RE.search(lines[back])
                        if m:
                            pending = (lineno, m.group(1), m.group(2))
                            break
                continue
            in_fence = False
            if pending is not None:
                failures += verify_citation(root, doc, pending, block)
                pending = None
            continue
        if in_fence:
            block.append(line)

    # A marker not followed by a fenced block is a broken anchor.
    for lineno, line in enumerate(lines, 1):
        if CITE_RE.search(line):
            following = "\n".join(lines[lineno : lineno + 3])
            if "```" not in following:
                print(f"check-tutorial-citations: RED {doc}:{lineno}: cite marker is not followed by a fenced code block")
                failures += 1
    return failures


def verify_citation(root: str, doc: str, pending: tuple[int, str, str], block: list[str]) -> int:
    lineno, rel, symbol = pending
    source_path = os.path.join(root, rel)
    if not os.path.isfile(source_path):
        print(f"check-tutorial-citations: RED {doc}:{lineno}: cited path missing: {rel}")
        return 1
    source = open(source_path, encoding="utf-8", errors="replace").read()
    if symbol not in source:
        print(f"check-tutorial-citations: RED {doc}:{lineno}: symbol {symbol!r} not found in {rel}")
        return 1
    norm_source = normalize(source)
    # Split snippet into segments on ellipsis-only lines.
    segments: list[list[str]] = [[]]
    for line in block:
        if line.strip() == "...":
            segments.append([])
        else:
            segments[-1].append(line)
    cursor = 0
    for segment in segments:
        snippet = normalize("\n".join(segment))
        if not snippet:
            continue
        idx = norm_source.find(snippet, cursor)
        if idx < 0:
            print(f"check-tutorial-citations: RED {doc}:{lineno}: quoted snippet does not match {rel} (symbol {symbol})")
            print("  snippet:", snippet[:160])
            return 1
        cursor = idx + len(snippet)
    return 0


def self_test() -> int:
    import tempfile

    scratch = tempfile.mkdtemp(prefix="cite-selftest.")
    try:
        os.makedirs(os.path.join(scratch, "docs", "tutorials"))
        os.makedirs(os.path.join(scratch, "src"))
        src = os.path.join(scratch, "src", "demo.c")
        open(src, "w", encoding="utf-8").write(
            "int demo_entry(void) {\n    return 42;\n}\n\nint other(void) { return 7; }\n"
        )
        tutorial = os.path.join(scratch, "docs", "tutorials", "t.md")
        good = (
            '# T\n\n'
            '<!-- cite path="src/demo.c" symbol="demo_entry" -->\n'
            '```c\n'
            'int demo_entry(void) {\n    return 42;\n}\n'
            '```\n'
        )
        open(tutorial, "w", encoding="utf-8").write(good)
        if run(scratch) != 0:
            print("check-tutorial-citations: self-test FAIL clean citation red")
            return 1
        bad_path = good.replace("src/demo.c", "src/missing.c")
        open(tutorial, "w", encoding="utf-8").write(bad_path)
        if run(scratch) == 0:
            print("check-tutorial-citations: self-test FAIL bad path not caught")
            return 1
        bad_symbol = good.replace('symbol="demo_entry"', 'symbol="not_in_source"')
        open(tutorial, "w", encoding="utf-8").write(bad_symbol)
        if run(scratch) == 0:
            print("check-tutorial-citations: self-test FAIL bad symbol not caught")
            return 1
        bad_snippet = good.replace("return 42;", "return 43;")
        open(tutorial, "w", encoding="utf-8").write(bad_snippet)
        if run(scratch) == 0:
            print("check-tutorial-citations: self-test FAIL bad snippet not caught")
            return 1
        open(tutorial, "w", encoding="utf-8").write(
            '# T\n\n`src/demo.c:3`\n'
        )
        if run(scratch) == 0:
            print("check-tutorial-citations: self-test FAIL file:line citation not caught")
            return 1
        print("check-tutorial-citations: self-test OK (clean green; path/symbol/snippet/line red)")
        return 0
    finally:
        import shutil

        shutil.rmtree(scratch, ignore_errors=True)


def run(root: str) -> int:
    tutorials = os.path.join(root, "docs", "tutorials")
    if not os.path.isdir(tutorials):
        print("check-tutorial-citations: RED docs/tutorials absent")
        return 1
    docs = sorted(f for f in os.listdir(tutorials) if f.endswith(".md"))
    failures = 0
    cites = 0
    for name in docs:
        doc = os.path.join("docs", "tutorials", name)
        text = open(os.path.join(root, doc), encoding="utf-8").read()
        cites += len(CITE_RE.findall(text))
        failures += check_doc(root, doc)
    if failures:
        print(f"check-tutorial-citations: RED ({failures} failure(s))")
        return 1
    print(f"check-tutorial-citations: ok ({cites} citation anchor(s) verified in {len(docs)} tutorial(s))")
    return 0


def main() -> int:
    if "--self-test" in sys.argv:
        return self_test()
    root = os.environ.get("MODUKIT_GATE_INPUT_DIR") or os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    return run(os.path.abspath(root))


if __name__ == "__main__":
    sys.exit(main())
