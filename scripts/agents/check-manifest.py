#!/usr/bin/env python3
"""Version manifest gate: one workspace version authority.

Checks:
  1. root `[workspace.package] version` exists;
  2. every workspace member from `cargo metadata --locked` declares
     `version.workspace = true` and has no crate-local version literal
     (includes implicit members such as `modukit-bundle-identity`);
  3. `pixi run modukit version` matches the workspace version.

`pixi.toml` keeps the donor placeholder `version = "0.0.0"` and is explicitly
excluded from the comparison (a deliberate divergence: Cargo.toml is the single
version authority; the root CMakeLists reads it at configure time).

Exit 0 clean, 1 findings. `--self-test` plants a crate-local version literal in
a scratch workspace (C0).
"""

import json
import os
import re
import shutil
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))


def read_text(path):
    with open(path, encoding="utf-8", errors="replace") as handle:
        return handle.read()


def parse_sections(text):
    sections = {}
    current = None
    for raw in text.splitlines():
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        if line.startswith("[") and line.endswith("]"):
            current = line.strip("[]").strip()
            sections.setdefault(current, {})
            continue
        line = line.split("#", 1)[0].strip()
        if current is None or "=" not in line:
            continue
        key, _, value = line.partition("=")
        sections[current][key.strip()] = value.strip()
    return sections


def unquote(value):
    value = value.strip()
    if len(value) >= 2 and value[0] == value[-1] and value[0] in ("'", '"'):
        return value[1:-1]
    return value


def workspace_version(root):
    root_toml = os.path.join(root, "Cargo.toml")
    if not os.path.isfile(root_toml):
        return None
    sections = parse_sections(read_text(root_toml))
    value = sections.get("workspace.package", {}).get("version")
    return unquote(value) if value else None


def check_manifest(root, member_manifests, cli_version):
    findings = []
    version = workspace_version(root)
    if not version:
        findings.append("root Cargo.toml lacks [workspace.package] version")
    for manifest in member_manifests:
        rel = os.path.relpath(manifest, root)
        if not os.path.isfile(manifest):
            findings.append("%s: manifest missing" % rel)
            continue
        package = parse_sections(read_text(manifest)).get("package", {})
        if package.get("version.workspace") == "true":
            continue
        if package.get("version.workspace") is not None:
            findings.append("%s: version.workspace must be true" % rel)
            continue
        if "version" in package:
            findings.append(
                "%s: crate-local version literal %r (use version.workspace = true)"
                % (rel, unquote(package["version"]))
            )
            continue
        findings.append("%s: no [package] version declaration" % rel)
    if version and cli_version is not None and cli_version != version:
        findings.append(
            "modukit version %r != workspace version %r" % (cli_version, version)
        )
    return findings, version


def _cargo_cmd():
    if os.environ.get("PIXI_EXE"):
        return [os.environ["PIXI_EXE"], "run", "cargo"]
    for candidate in (shutil.which("pixi"), os.path.expanduser("~/.pixi/bin/pixi")):
        if candidate and os.path.exists(candidate):
            return [candidate, "run", "cargo"]
    return ["cargo"]


def _pixi_cmd(args):
    if os.environ.get("PIXI_EXE"):
        return [os.environ["PIXI_EXE"]] + args
    for candidate in (shutil.which("pixi"), os.path.expanduser("~/.pixi/bin/pixi")):
        if candidate and os.path.exists(candidate):
            return [candidate] + args
    return None


def member_manifests(root):
    cmd = _cargo_cmd() + ["metadata", "--locked", "--format-version", "1"]
    proc = subprocess.run(
        cmd,
        cwd=root,
        stdin=subprocess.DEVNULL,
        capture_output=True,
        text=True,
    )
    if proc.returncode != 0:
        return None, "cargo metadata failed: %s" % ((proc.stderr or proc.stdout).strip().splitlines() or ["unknown"])[-1]
    try:
        meta = json.loads(proc.stdout)
    except ValueError as exc:
        return None, "cargo metadata output unreadable: %s" % exc
    by_id = {pkg["id"]: pkg["manifest_path"] for pkg in meta.get("packages", [])}
    members = meta.get("workspace_members", [])
    missing = [mid for mid in members if mid not in by_id]
    if missing:
        return None, "metadata missing package records for %d member(s)" % len(missing)
    return sorted(by_id[mid] for mid in members), None


def cli_version(root):
    pixi = _pixi_cmd(["run", "modukit", "version"])
    if pixi is not None:
        cmd = pixi
    else:
        fallback = ["cargo", "run", "-q", "-p", "modukit-cli", "--", "version"]
        if shutil.which("cargo") is None:
            return None, "pixi and cargo are both absent"
        cmd = fallback
    proc = subprocess.run(
        cmd,
        cwd=root,
        stdin=subprocess.DEVNULL,
        capture_output=True,
        text=True,
    )
    if proc.returncode != 0:
        lines = (proc.stderr or proc.stdout).strip().splitlines()
        return None, "modukit version failed: %s" % (lines[-1] if lines else "exit %d" % proc.returncode)
    match = re.search(r"^modukit\s+(\S+)", proc.stdout, re.M)
    if not match:
        return None, "modukit version output has no `modukit <version>` line"
    return match.group(1), None


def report(root):
    manifests, err = member_manifests(root)
    if err:
        print("CHECK-MANIFEST ✗ " + err)
        return 1
    cli, err = cli_version(root)
    if err:
        print("CHECK-MANIFEST ✗ " + err)
        return 1
    findings, version = check_manifest(root, manifests, cli)
    if findings:
        for item in findings:
            print("CHECK-MANIFEST ✗ " + item)
        print("CHECK-MANIFEST ✗ %d finding(s)" % len(findings))
        return 1
    print(
        "CHECK-MANIFEST ✓ workspace %s matches %d member(s) and CLI %s"
        % (version, len(manifests), cli)
    )
    return 0


def _write(path, text):
    parent = os.path.dirname(path)
    if parent and not os.path.isdir(parent):
        os.makedirs(parent)
    with open(path, "w", encoding="utf-8") as handle:
        handle.write(text)


ROOT_TOML = """[workspace]
members = ["crates/a", "crates/b"]

[workspace.package]
version = "1.2.3"
"""

MEMBER_OK = """[package]
name = "a"
version.workspace = true
"""


def self_test():
    scratch = tempfile.mkdtemp(prefix="check-manifest-")
    try:
        _write(os.path.join(scratch, "Cargo.toml"), ROOT_TOML)
        a = os.path.join(scratch, "crates", "a", "Cargo.toml")
        b = os.path.join(scratch, "crates", "b", "Cargo.toml")
        _write(a, MEMBER_OK)
        _write(b, MEMBER_OK.replace('name = "a"', 'name = "b"'))
        findings, version = check_manifest(scratch, [a, b], "1.2.3")
        if findings or version != "1.2.3":
            print("CHECK-MANIFEST ✗ self-test: clean fixture red: %s" % findings)
            return 1

        _write(a, MEMBER_OK.replace("version.workspace = true", 'version = "1.2.3"'))
        findings, _version = check_manifest(scratch, [a, b], "1.2.3")
        if not any("crate-local version literal" in item for item in findings):
            print("CHECK-MANIFEST ✗ self-test: crate-local version literal not caught")
            return 1
        _write(a, MEMBER_OK)

        findings, _version = check_manifest(scratch, [a, b], "9.9.9")
        if not any("modukit version" in item for item in findings):
            print("CHECK-MANIFEST ✗ self-test: CLI version mismatch not caught")
            return 1

        _write(os.path.join(scratch, "Cargo.toml"), "[workspace]\nmembers = []\n")
        findings, _version = check_manifest(scratch, [a, b], "1.2.3")
        if not any("workspace.package" in item for item in findings):
            print("CHECK-MANIFEST ✗ self-test: missing workspace version not caught")
            return 1

        print(
            "CHECK-MANIFEST ✓ self-test (crate-local literal red, "
            "CLI mismatch red, missing workspace version red, clean green)"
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
