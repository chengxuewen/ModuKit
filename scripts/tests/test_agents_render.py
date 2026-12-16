"""Tests for the agent role renderer (.agents/agents -> host agent files).

Pure parse/render fixtures plus a scratch-root subprocess run of the real
agents-render.py (MODUKIT_AGENT_TESTS=1 / MODUKIT_AGENT_ROOT).
"""

import importlib.util
import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(HERE))
RENDER_SCRIPT = os.path.join(REPO, "scripts", "agents", "agents-render.py")

CANON = """---
name: reviewer
description: Read-only code review. Use after writing code.
mode: subagent
read_only: true
tools: [read, grep, glob, task]
skills: [brainstorming]
model: inherit
---
You are a reviewer.
"""

WRITABLE = """---
name: rust-core
description: Rust implementation.
mode: subagent
read_only: false
tools: [read, grep, glob, shell, write, edit]
skills: [rust-engineering]
model: inherit
---
You implement Rust.
"""


def load_module():
    spec = importlib.util.spec_from_file_location("agents_render_under_test", RENDER_SCRIPT)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def parse_text(mod, text):
    root = tempfile.mkdtemp(prefix="agents-render-parse-")
    try:
        path = os.path.join(root, "role.md")
        with open(path, "w", encoding="utf-8") as handle:
            handle.write(text)
        return mod.parse_agent(path)
    finally:
        shutil.rmtree(root, ignore_errors=True)


class RenderDialectTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.mod = load_module()

    def test_parse_fields_and_defaults(self):
        agent = parse_text(self.mod, CANON)
        self.assertEqual(agent["name"], "reviewer")
        self.assertEqual(agent["mode"], "subagent")
        self.assertTrue(agent["read_only"])
        self.assertEqual(agent["tools"], ["read", "grep", "glob", "task"])
        self.assertEqual(agent["skills"], ["brainstorming"])
        self.assertEqual(agent["model"], "inherit")
        self.assertIn("You are a reviewer.", agent["body"])
        default = parse_text(self.mod, "---\nname: x\ndescription: d\n---\nbody\n")
        self.assertEqual(default["mode"], "subagent")
        self.assertFalse(default["read_only"])
        self.assertEqual(default["tools"], [])

    def test_opencode_v2_readonly_has_deny_rules_and_no_v1_keys(self):
        out = self.mod.render_agent("opencode", parse_text(self.mod, CANON))
        self.assertIn("permissions:", out)
        self.assertIn('action: "edit"', out)
        self.assertIn('action: "shell"', out)
        self.assertIn('action: "ctx_execute"', out)
        self.assertIn('action: "local-serena_*"', out)
        self.assertIn('action: "local-playwright_browser_run_code_unsafe"', out)
        self.assertIn("effect: deny", out)
        self.assertNotIn("tools:", out)
        self.assertNotIn("name:", out)
        self.assertNotIn("model:", out)  # inherit is omitted on opencode

    def test_opencode_v2_writable_allows_without_deny(self):
        out = self.mod.render_agent("opencode", parse_text(self.mod, WRITABLE))
        self.assertIn("permissions:", out)
        self.assertIn('action: "*"', out)
        self.assertIn("effect: allow", out)
        self.assertNotIn("effect: deny", out)
        self.assertNotIn("tools:", out)
        self.assertNotIn("name:", out)

    def test_codebuddy_dialect(self):
        ro = self.mod.render_agent("codebuddy", parse_text(self.mod, CANON))
        self.assertIn("name: reviewer", ro)
        self.assertIn("tools: Read, Grep, Glob, Task", ro)
        self.assertNotIn("Write", ro)
        self.assertIn("skills: brainstorming", ro)
        self.assertIn("model: inherit", ro)
        rw = self.mod.render_agent("codebuddy", parse_text(self.mod, WRITABLE))
        self.assertIn("tools: Read, Grep, Glob, Bash, Write, Edit", rw)

    def test_qoder_dialect(self):
        self.assertEqual(self.mod.QODER_TOOLS["edit"], "SearchReplace")
        self.assertEqual(self.mod.QODER_TOOLS["task"], "Agent")
        ro = self.mod.render_agent("qoder", parse_text(self.mod, CANON))
        self.assertIn("tools: Read, Grep, Glob, Agent", ro)
        self.assertIn("skills: brainstorming", ro)
        self.assertNotIn("model:", ro)  # inherit omitted on qoder
        rw = self.mod.render_agent("qoder", parse_text(self.mod, WRITABLE))
        self.assertNotIn("tools:", rw)  # writable qoder omits tools
        self.assertIn("name: rust-core", rw)
        self.assertIn("skills: rust-engineering", rw)

    def test_render_keeps_body_for_all_hosts(self):
        agent = parse_text(self.mod, CANON)
        for kind in ("codebuddy", "qoder", "opencode"):
            self.assertIn("You are a reviewer.", self.mod.render_agent(kind, agent))


def make_scratch():
    root = tempfile.mkdtemp(prefix="agents-render-scratch-")
    os.makedirs(os.path.join(root, ".agents", "agents"))
    os.makedirs(os.path.join(root, "scripts", "agents"))
    with open(os.path.join(root, ".agents", "agents", "ro.md"), "w", encoding="utf-8") as h:
        h.write(CANON)
    with open(os.path.join(root, ".agents", "agents", "rw.md"), "w", encoding="utf-8") as h:
        h.write(WRITABLE)
    cfg = {
        "targets": [
            {
                "label": "opencode",
                "enabled": True,
                "agents": True,
                "agents_target": ".opencode/agents",
            },
            {
                "label": "codebuddy",
                "enabled": True,
                "optional": True,
                "agents": True,
                "agents_target": ".codebuddy/agents",
            },
            {
                "label": "qoder",
                "enabled": True,
                "optional": True,
                "rules": False,
                "skills": False,
                "mcp": False,
                "agents": True,
                "agents_target": ".qoder/agents",
            },
        ]
    }
    with open(os.path.join(root, "scripts", "agents", "agent-targets.json"), "w", encoding="utf-8") as h:
        json.dump(cfg, h, indent=2)
        h.write("\n")
    return root


def run_render(command, root):
    env = os.environ.copy()
    env["MODUKIT_AGENT_TESTS"] = "1"
    env["MODUKIT_AGENT_ROOT"] = root
    return subprocess.run(
        [sys.executable, RENDER_SCRIPT, command],
        env=env,
        cwd=root,
        capture_output=True,
        text=True,
    )


class RenderLayerTests(unittest.TestCase):
    def setUp(self):
        self.root = make_scratch()

    def tearDown(self):
        shutil.rmtree(self.root, ignore_errors=True)

    def test_sync_creates_three_hosts_and_is_idempotent(self):
        first = run_render("sync", self.root)
        self.assertEqual(first.returncode, 0, first.stdout + first.stderr)
        for rel in (
            ".opencode/agents/ro.md",
            ".codebuddy/agents/ro.md",
            ".qoder/agents/ro.md",
        ):
            self.assertTrue(os.path.isfile(os.path.join(self.root, rel)), rel)
        with open(os.path.join(self.root, ".opencode", "agents", "ro.md"), encoding="utf-8") as h:
            opencode = h.read()
        self.assertIn("effect: deny", opencode)
        self.assertNotIn("tools:", opencode)
        second = run_render("sync", self.root)
        self.assertEqual(second.returncode, 0, second.stdout + second.stderr)
        self.assertNotIn("[ WRITE]", second.stdout)
        self.assertNotIn("[ PRUNE]", second.stdout)

    def test_sync_prunes_stale_only_inside_agents_dir(self):
        self.assertEqual(run_render("sync", self.root).returncode, 0)
        stale = os.path.join(self.root, ".opencode", "agents", "stale.md")
        with open(stale, "w", encoding="utf-8") as h:
            h.write("old\n")
        keep = os.path.join(self.root, ".opencode", "agents", "keep.txt")
        with open(keep, "w", encoding="utf-8") as h:
            h.write("keep\n")
        os.makedirs(os.path.join(self.root, ".qoder", "rules"), exist_ok=True)
        os.makedirs(os.path.join(self.root, ".qoder", "repowiki"), exist_ok=True)
        legacy_rules = os.path.join(self.root, ".qoder", "rules", "keep.md")
        legacy_repowiki = os.path.join(self.root, ".qoder", "repowiki", "keep.md")
        for path in (legacy_rules, legacy_repowiki):
            with open(path, "w", encoding="utf-8") as h:
                h.write("keep\n")
        self.assertEqual(run_render("sync", self.root).returncode, 0)
        self.assertFalse(os.path.exists(stale))
        self.assertTrue(os.path.isfile(keep))
        self.assertTrue(os.path.isfile(legacy_rules))
        self.assertTrue(os.path.isfile(legacy_repowiki))
        self.assertEqual(run_render("check", self.root).returncode, 0)

    def test_absent_optional_dir_is_skip_not_failure(self):
        self.assertEqual(run_render("sync", self.root).returncode, 0)
        shutil.rmtree(os.path.join(self.root, ".qoder"))
        result = run_render("check", self.root)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("SKIP", result.stdout)
        self.assertIn("qoder", result.stdout)


if __name__ == "__main__":
    unittest.main()
