"""Behavior tests for `mcp doctor` (agent-governance-borrow GB-4 doctor half).

The doctor is a read-only environment check; every planted fault (missing
launcher, proxy without localhost bypass, unwritable TMPDIR, bad config shape)
must print a readable diagnostic, and the command must always exit 0.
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
MCP_CLI = os.path.join(REPO, "scripts", "agents", "mcp-cli.py")


def load_mcp_cli():
    if os.path.join(REPO, "scripts", "agents") not in sys.path:
        sys.path.insert(0, os.path.join(REPO, "scripts", "agents"))
    spec = importlib.util.spec_from_file_location("mcp_cli_doctor_test", MCP_CLI)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


MCP = load_mcp_cli()
SPECS = {
    "local-alpha": {"kind": "npm", "pkg": "alpha", "version": "1.0.0", "bin": "alpha-bin"},
    "local-beta": {"kind": "npm", "pkg": "beta", "version": "2.0.0", "bin": "beta-bin"},
    "local-gamma": {
        "kind": "pixi",
        "pixi_env": "serena",
        "version": "3.0.0",
        "probe": ["serena", "--version"],
    },
}


class DoctorHelpers(unittest.TestCase):
    def setUp(self):
        self.root = tempfile.mkdtemp(prefix="mcp-doctor-test.")
        os.makedirs(os.path.join(self.root, ".agents"))
        os.makedirs(os.path.join(self.root, "scripts", "agents"))
        os.makedirs(os.path.join(self.root, "node_modules", ".bin"))
        os.makedirs(os.path.join(self.root, ".pixi", "envs", "serena", "bin"))
        with open(os.path.join(self.root, "scripts", "agents", "mcp-launch.sh"), "w") as handle:
            handle.write("#!/bin/sh\n")
        for name in ("alpha-bin", "beta-bin"):
            with open(os.path.join(self.root, "node_modules", ".bin", name), "w") as handle:
                handle.write("#!/bin/sh\n")
        with open(os.path.join(self.root, ".pixi", "envs", "serena", "bin", "serena"), "w") as handle:
            handle.write("#!/bin/sh\n")
        self.write_config(
            {
                "local-alpha": {"command": "pixi", "args": ["run", "mcp-alpha"]},
                "local-beta": {"command": "pixi", "args": ["run", "mcp-beta"]},
                "local-gamma": {"command": "pixi", "args": ["run", "-e", "serena", "mcp-gamma"]},
            }
        )

    def tearDown(self):
        shutil.rmtree(self.root, ignore_errors=True)

    def write_config(self, servers):
        with open(os.path.join(self.root, ".agents", "mcp.json"), "w") as handle:
            json.dump({"mcpServers": servers}, handle)

    def test_clean_config_and_launchers_pass(self):
        self.assertEqual(MCP._doctor_config_problems(self.root, SPECS), [])
        self.assertEqual(MCP._doctor_launcher_problems(self.root, SPECS), [])

    def test_config_shape_and_server_name_faults_reported(self):
        self.write_config(
            {
                "local-alpha": {"command": ["pixi"], "args": "run"},
                "local-extra": {"command": "pixi", "args": ["run", "x"]},
            }
        )
        problems = "\n".join(MCP._doctor_config_problems(self.root, SPECS))
        self.assertIn("server names", problems)
        self.assertIn("command must be a non-empty string", problems)
        self.assertIn("args must be a list of strings", problems)

    def test_missing_launcher_reported(self):
        os.unlink(os.path.join(self.root, "node_modules", ".bin", "alpha-bin"))
        problems = "\n".join(MCP._doctor_launcher_problems(self.root, SPECS))
        self.assertIn("launcher missing for local-alpha", problems)
        self.assertIn("pixi run mcp setup", problems)
        os.unlink(os.path.join(self.root, ".pixi", "envs", "serena", "bin", "serena"))
        problems = "\n".join(MCP._doctor_launcher_problems(self.root, SPECS))
        self.assertIn("launcher missing for local-gamma", problems)
        self.assertIn("pixi install -e serena", problems)

    def test_proxy_without_localhost_bypass_reported(self):
        problems = MCP._doctor_proxy_problems(
            {"http_proxy": "http://proxy.example:8080", "no_proxy": ""}
        )
        self.assertTrue(problems)
        self.assertIn("127.0.0.1", problems[0])
        self.assertEqual(
            MCP._doctor_proxy_problems(
                {"http_proxy": "http://proxy.example:8080", "no_proxy": "localhost,127.0.0.1"}
            ),
            [],
        )
        self.assertEqual(MCP._doctor_proxy_problems({}), [])

    def test_unwritable_tmpdir_reported(self):
        blocker = os.path.join(self.root, "not-a-dir")
        with open(blocker, "w") as handle:
            handle.write("x")
        problems = MCP._doctor_tmpdir_problems({"TMPDIR": blocker})
        self.assertTrue(problems)
        self.assertIn("TMPDIR", problems[0])
        good = tempfile.mkdtemp(prefix="mcp-doctor-tmp.")
        try:
            self.assertEqual(MCP._doctor_tmpdir_problems({"TMPDIR": good}), [])
        finally:
            shutil.rmtree(good, ignore_errors=True)

    def test_collect_findings_clean_and_planted(self):
        fake_bin = tempfile.mkdtemp(prefix="mcp-doctor-bin.")
        pixi = os.path.join(fake_bin, "pixi")
        with open(pixi, "w") as handle:
            handle.write("#!/bin/sh\n")
        os.chmod(pixi, 0o755)
        tmpdir = tempfile.mkdtemp(prefix="mcp-doctor-tmp2.")
        env = {"PATH": fake_bin, "TMPDIR": tmpdir}
        try:
            states = [state for state, _ in MCP.collect_doctor_findings(self.root, env, SPECS)]
            self.assertNotIn("fail", states, states)
            env["http_proxy"] = "http://proxy.example:8080"
            env["no_proxy"] = ""
            findings = MCP.collect_doctor_findings(self.root, env, SPECS)
            self.assertIn("fail", [state for state, _ in findings])
            self.assertTrue(any("127.0.0.1" in message for _, message in findings))
            env.pop("http_proxy")
            os.unlink(os.path.join(self.root, "node_modules", ".bin", "beta-bin"))
            findings = MCP.collect_doctor_findings(self.root, env, SPECS)
            self.assertTrue(any("launcher missing for local-beta" in message for _, message in findings))
        finally:
            shutil.rmtree(fake_bin, ignore_errors=True)
            shutil.rmtree(tmpdir, ignore_errors=True)

    def test_gui_host_path_strips_pixi_dir(self):
        pixi_dir = os.path.join(os.path.expanduser("~"), ".pixi", "bin")
        self.assertEqual(MCP._doctor_host_path(os.pathsep.join([pixi_dir, "/usr/bin"])), "/usr/bin")

    def test_cli_always_exits_zero_with_faults(self):
        handle, blocker = tempfile.mkstemp(prefix="mcp-doctor-blocker.")
        os.close(handle)
        env = os.environ.copy()
        env["http_proxy"] = "http://proxy.invalid:8080"
        env["no_proxy"] = ""
        env["NO_PROXY"] = ""
        env["TMPDIR"] = blocker
        try:
            proc = subprocess.run(
                [sys.executable, MCP_CLI, "doctor"],
                cwd=REPO,
                env=env,
                capture_output=True,
                text=True,
                timeout=120,
            )
        finally:
            os.unlink(blocker)
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
        self.assertIn("127.0.0.1", proc.stdout)
        self.assertIn("TMPDIR", proc.stdout)


if __name__ == "__main__":
    unittest.main()
