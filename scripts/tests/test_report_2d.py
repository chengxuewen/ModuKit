"""Tests for the read-only 2D governance reporter (scripts/agents/report-2d.sh).

Runs the reporter with REPORT_2D_ROOT pointing at a scratch root and a
REPORT_2D_GATES fixture overriding every asset command (all pass, then one
failing gate). Discovered by the gate-agents unittest discovery.
"""

import os
import shutil
import subprocess
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(HERE))
SCRIPT = os.path.join(REPO, "scripts", "agents", "report-2d.sh")
ASSETS = ("skills", "rules", "constraints", "config", "scripts", "mcp", "roles", "teams")


class Report2DTest(unittest.TestCase):
    def run_report(self, failing):
        root = tempfile.mkdtemp(prefix="report-2d-")
        self.addCleanup(shutil.rmtree, root, True)
        gates = os.path.join(root, "gates.tsv")
        with open(gates, "w", encoding="utf-8") as handle:
            for asset in ASSETS:
                handle.write("%s\t%s\n" % (asset, "false" if asset == failing else "true"))
        env = dict(os.environ, REPORT_2D_ROOT=root, REPORT_2D_GATES=gates)
        return subprocess.run(
            ["bash", SCRIPT],
            env=env,
            cwd=root,
            capture_output=True,
            text=True,
        )

    def test_all_pass_lists_eight_assets(self):
        proc = self.run_report(None)
        self.assertEqual(proc.returncode, 0, proc.stderr)
        self.assertEqual(len(ASSETS), 8)
        for asset in ASSETS:
            self.assertRegex(proc.stdout, r"\|\s*%s\s*\|\s*PASS\s*\|" % asset)

    def test_injected_failing_gate_marks_fail_row(self):
        proc = self.run_report("mcp")
        self.assertNotEqual(proc.returncode, 0)
        self.assertRegex(proc.stdout, r"\|\s*mcp\s*\|\s*FAIL\s*\|")
        self.assertRegex(proc.stdout, r"\|\s*skills\s*\|\s*PASS\s*\|")
        for asset in ASSETS:
            self.assertIn(asset, proc.stdout)


if __name__ == "__main__":
    unittest.main()
