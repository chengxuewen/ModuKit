#!/usr/bin/env python3
"""Scripts-domain lint gate: syntax health plus orphan detection (warn-only).

- bash -n on every scripts/**/*.sh (hard failure);
- ast.parse on every scripts/**/*.py (hard failure);
- excludes scripts/out/**, __pycache__ and dot directories;
- a script whose basename appears nowhere in the reference corpus (check.sh,
  pixi.toml, CMakeLists.txt, docs/**, .agents/**, README.md, AGENTS.md) is
  reported as an orphan WARN; deletion is a judgment call for repo-audit 2D.

Counts are measured at run time. Exit 0 when syntax is clean (even with
warnings), 1 on any syntax failure. `--self-test` plants a broken .sh, a
broken .py and an orphan in a scratch tree (C0).
"""

import ast
import os
import shutil
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
CORPUS_FILES = ("scripts/check.sh", "pixi.toml", "CMakeLists.txt", "README.md", "AGENTS.md")
CORPUS_DIRS = ("docs", ".agents")
CORPUS_EXTS = (".md", ".toml", ".txt", ".json", ".sh", ".py", "")


def _skip_dir(parts):
    return any(part.startswith(".") or part == "__pycache__" for part in parts)


def scan_files(root):
    scripts = os.path.join(root, "scripts")
    sh_files = []
    py_files = []
    if not os.path.isdir(scripts):
        return sh_files, py_files
    for dirpath, dirnames, filenames in os.walk(scripts):
        rel_dir = os.path.relpath(dirpath, scripts)
        rel_parts = [] if rel_dir == "." else rel_dir.split(os.sep)
        if rel_parts and rel_parts[0] == "out":
            dirnames[:] = []
            continue
        dirnames[:] = sorted(d for d in dirnames if not _skip_dir(rel_parts + [d]))
        if _skip_dir(rel_parts):
            continue
        for name in sorted(filenames):
            path = os.path.join(dirpath, name)
            if name.endswith(".sh"):
                sh_files.append(path)
            elif name.endswith(".py"):
                py_files.append(path)
    return sh_files, py_files


def _add_corpus_file(corpus, path):
    if os.path.isfile(path):
        try:
            with open(path, encoding="utf-8", errors="replace") as handle:
                corpus.append(handle.read())
        except OSError:
            pass


def reference_corpus(root, exclude_paths):
    corpus = []
    for rel in CORPUS_FILES:
        _add_corpus_file(corpus, os.path.join(root, rel))
    for rel in CORPUS_DIRS:
        base = os.path.join(root, rel)
        if not os.path.isdir(base):
            continue
        for dirpath, dirnames, filenames in os.walk(base):
            dirnames[:] = sorted(d for d in dirnames if not d.startswith(".") and d != "__pycache__")
            for name in sorted(filenames):
                path = os.path.join(dirpath, name)
                if path not in exclude_paths:
                    _add_corpus_file(corpus, path)
    return "\n".join(corpus)


def check_root(root):
    sh_files, py_files = scan_files(root)
    fails = []
    for path in sh_files:
        proc = subprocess.run(["bash", "-n", path], capture_output=True)
        if proc.returncode != 0:
            fails.append("bash -n failed: %s" % os.path.relpath(path, root))
    for path in py_files:
        try:
            with open(path, encoding="utf-8") as handle:
                ast.parse(handle.read(), filename=path)
        except SyntaxError as exc:
            fails.append("ast.parse failed: %s (%s)" % (os.path.relpath(path, root), exc))

    corpus = reference_corpus(root, set(sh_files + py_files))
    orphans = []
    for path in sh_files + py_files:
        base = os.path.basename(path)
        if base in ("check.sh",):
            continue
        stem = base[:-3] if base.endswith(".py") else None
        if base not in corpus and (stem is None or stem not in corpus):
            orphans.append(base)
    return fails, sorted(set(orphans)), len(sh_files), len(py_files)


def report(root):
    fails, orphans, sh_n, py_n = check_root(root)
    for fail in fails:
        print("SCRIPTS-LINT ✗ " + fail)
    for name in orphans:
        print("SCRIPTS-LINT [WARN] orphan script (referenced nowhere in the corpus): %s" % name)
    summary = "sh %d + py %d syntax-checked, orphans %d (warn-only)" % (sh_n, py_n, len(orphans))
    print(("SCRIPTS-LINT ✓ " if not fails else "SCRIPTS-LINT ✗ ") + summary)
    return 1 if fails else 0


def _write(path, text):
    parent = os.path.dirname(path)
    if parent and not os.path.isdir(parent):
        os.makedirs(parent)
    with open(path, "w", encoding="utf-8") as handle:
        handle.write(text)


def self_test():
    scratch = tempfile.mkdtemp(prefix="scripts-lint-")
    try:
        _write(os.path.join(scratch, "scripts", "ok.sh"), "echo ok\n")
        _write(os.path.join(scratch, "scripts", "ok.py"), "value = 1\n")
        _write(os.path.join(scratch, "scripts", "caller.sh"), "bash scripts/ok.sh\n")
        _write(
            os.path.join(scratch, "scripts", "check.sh"),
            "note ok_caller\n# mentions: ok.sh ok.py\n",
        )
        _write(os.path.join(scratch, "AGENTS.md"), "caller.sh\n")

        fails, orphans, sh_n, py_n = check_root(scratch)
        if fails or orphans or sh_n != 3 or py_n != 1:
            print("SCRIPTS-LINT ✗ self-test: clean fixture not green (fails=%s orphans=%s)" % (fails, orphans))
            return 1

        ok_sh = os.path.join(scratch, "scripts", "ok.sh")
        _write(ok_sh, "if then fi\n")
        if not check_root(scratch)[0]:
            print("SCRIPTS-LINT ✗ self-test: broken .sh not caught")
            return 1
        _write(ok_sh, "echo ok\n")

        ok_py = os.path.join(scratch, "scripts", "ok.py")
        _write(ok_py, "def broken(:\n")
        if not check_root(scratch)[0]:
            print("SCRIPTS-LINT ✗ self-test: broken .py not caught")
            return 1
        _write(ok_py, "value = 1\n")

        _write(os.path.join(scratch, "scripts", "orphan-probe.sh"), "echo orphan\n")
        fails, orphans, _sh, _py = check_root(scratch)
        if fails or "orphan-probe.sh" not in orphans:
            print("SCRIPTS-LINT ✗ self-test: orphan WARN not reported")
            return 1

        _write(os.path.join(scratch, "scripts", ".hidden", "bad.sh"), "if then fi #")
        _write(os.path.join(scratch, "scripts", "out", "bad.sh"), "if then fi #")
        _write(os.path.join(scratch, "scripts", "__pycache__", "bad.py"), "def broken(:\n")
        check_root(scratch)
        fails, _orphans, _sh, _py = check_root(scratch)
        if fails:
            print("SCRIPTS-LINT ✗ self-test: excluded dirs were scanned")
            return 1

        print("SCRIPTS-LINT ✓ self-test (broken sh red, broken py red, orphan warn, excluded dirs skipped)")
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
