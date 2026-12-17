"""Schema-shape tests for the project OpenCode v2 config.

Checks the raw `.opencode/opencode.json` source (not the host-normalised
`opencode debug config` view) against the v2.5.1 shapes recorded in
docs/plans/opencode-v2-governance/PLAN.md. Also proves the validator rejects a
planted legacy document, so the repo check cannot pass by accident.
"""

import copy
import json
import os
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(HERE))
CONFIG = os.path.join(REPO, ".opencode", "opencode.json")

EXPECTED_POLICIES = [
    {"action": "provider.use", "resource": "*", "effect": "deny"},
    {"action": "provider.use", "resource": "new-api", "effect": "allow"},
    {"action": "skill.use", "resource": "*", "effect": "allow"},
    {"action": "mcp.use", "resource": "*", "effect": "allow"},
    {"action": "plugin.use", "resource": "*", "effect": "allow"},  # vocab:plugin:allow external OpenCode schema key
]
EXPECTED_PERMISSIONS = [
    {"action": "subagent", "resource": "*", "effect": "allow"},
    {"action": "external_directory", "resource": "*", "effect": "ask"},
]
EXPECTED_WATCHER_IGNORE = [
    "**/__pycache__/**",
    "**/node_modules/**",
    "**/target/**",
    "**/.pixi/**",
    "**/.git/**",
]
EXPECTED_REFERENCES = {
    "memorys": {"path": "../.agents/memorys", "description": "Project memory (on demand)"},
    "rules": {"path": "../.agents/rules", "description": "Rules (on demand)"},
}
LOCAL_SERVERS = ("local-codegraph", "local-playwright", "local-serena")


def validate_project_doc(doc):
    """Return a list of v2 shape problems for a raw project config document."""
    problems = []
    if not isinstance(doc, dict):
        return ["config is not a JSON object"]
    if doc.get("model") != "new-api/flash":
        problems.append("model must be new-api/flash")
    for banned in ("plugin", "enabled_providers"):  # vocab:plugin:allow external OpenCode schema key
        if banned in doc:
            problems.append("deprecated top-level key present: %s" % banned)
    for required in (
        "plugins", "policies", "permissions", "watcher", "references", "skills",  # vocab:plugin:allow external OpenCode schema key
        "default_agent", "compaction", "mcp",
    ):
        if required not in doc:
            problems.append("missing key: %s" % required)
    if "plugins" in doc and not isinstance(doc["plugins"], list):  # vocab:plugin:allow external OpenCode schema key
        problems.append("plugins must be an array")  # vocab:plugin:allow external OpenCode schema key
    if doc.get("policies") != EXPECTED_POLICIES:
        problems.append("policies must be the ordered v2 array")
    if doc.get("permissions") != EXPECTED_PERMISSIONS:
        problems.append("permissions must be the ordered v2 array")
    watcher = doc.get("watcher")
    if not isinstance(watcher, dict) or watcher.get("ignore") != EXPECTED_WATCHER_IGNORE:
        problems.append("watcher.ignore must be the v2 array")
    if doc.get("references") != EXPECTED_REFERENCES:
        problems.append("references must be the named map")
    if doc.get("skills") != [".agents/skills"]:
        problems.append("skills must be ['.agents/skills']")
    if doc.get("default_agent") != "build":
        problems.append("default_agent must be build")
    if doc.get("compaction") != {"auto": True, "keep": {"tokens": 15000}, "buffer": "15%"}:
        problems.append("compaction must use keep.tokens and buffer, not tail_turns")
    if doc.get("lsp") is not True:
        problems.append("lsp must stay true until the v2 probe settles it")
    problems.extend(_validate_mcp(doc.get("mcp")))
    problems.extend(_validate_commands(doc.get("commands")))
    return problems


def _mounted_roles():
    roles_dir = os.path.join(REPO, ".agents", "agents")
    return {name[:-3] for name in os.listdir(roles_dir) if name.endswith(".md")}


def _validate_commands(commands):
    problems = []
    if not isinstance(commands, dict) or not commands:
        return ["commands must be a non-empty object"]
    if len(commands) > 8:
        problems.append("commands must have at most 8 entries")
    roles = _mounted_roles()
    for name, command in sorted(commands.items()):
        if not isinstance(command, dict):
            problems.append("commands.%s must be an object" % name)
            continue
        if not isinstance(command.get("description"), str) or not command["description"].strip():
            problems.append("commands.%s needs a description" % name)
        if not isinstance(command.get("template"), str) or not command["template"].strip():
            problems.append("commands.%s needs a template" % name)
        agent = command.get("agent")
        if not isinstance(agent, str) or not agent:
            problems.append("commands.%s needs one agent string" % name)
        elif agent not in roles:
            problems.append("commands.%s agent %r is not a mounted role" % (name, agent))
        if command.get("subagent") is not True:
            problems.append("commands.%s must set subagent: true" % name)
    return problems


def _validate_mcp(mcp):
    problems = []
    if not isinstance(mcp, dict) or not isinstance(mcp.get("servers"), dict):
        return ["mcp must be {servers: {...}}"]
    servers = mcp["servers"]
    for name in LOCAL_SERVERS:
        entry = servers.get(name)
        if not isinstance(entry, dict):
            problems.append("mcp.servers.%s missing" % name)
            continue
        if "enabled" in entry:
            problems.append("mcp.servers.%s uses deprecated enabled" % name)
        if entry.get("disabled") is not False:
            problems.append("mcp.servers.%s.disabled must be false" % name)
    web = servers.get("websearch")
    if not isinstance(web, dict) or web.get("disabled") is not True:
        problems.append("mcp.servers.websearch.disabled must be true")
    for name, entry in servers.items():
        if isinstance(entry, dict) and "enabled" in entry:
            problems.append("mcp.servers.%s uses deprecated enabled" % name)
    for name in mcp:
        if name != "servers":
            problems.append("deprecated direct mcp.%s key present" % name)
    return problems


class OpenCodeV2Config(unittest.TestCase):
    def test_project_config_has_v2_shapes(self):
        with open(CONFIG, encoding="utf-8") as handle:
            doc = json.load(handle)
        problems = validate_project_doc(doc)
        self.assertEqual(problems, [], "; ".join(problems))

    def test_reference_paths_exist_from_opencode_dir(self):
        with open(CONFIG, encoding="utf-8") as handle:
            refs = json.load(handle)["references"]
        base = os.path.dirname(CONFIG)
        for name, entry in refs.items():
            path = os.path.normpath(os.path.join(base, entry["path"]))
            self.assertTrue(os.path.isdir(path), "%s reference missing: %s" % (name, path))

    def test_planted_legacy_doc_is_rejected(self):
        with open(CONFIG, encoding="utf-8") as handle:
            legacy = copy.deepcopy(json.load(handle))
        legacy["model"] = "new-api/deepseek-v4-pro"
        legacy["plugin"] = legacy.pop("plugins", [])  # vocab:plugin:allow external OpenCode schema key
        legacy["enabled_providers"] = ["new-api"]
        legacy["compaction"] = {"auto": True, "tail_turns": 15}
        legacy["mcp"] = {
            "local-codegraph": {
                "type": "local",
                "enabled": True,
                "command": ["pixi", "run", "mcp-codegraph"],
            }
        }
        problems = validate_project_doc(legacy)
        self.assertTrue(any("model" in p for p in problems))
        self.assertTrue(any("plugin" in p for p in problems))  # vocab:plugin:allow external OpenCode schema key
        self.assertTrue(any("enabled_providers" in p for p in problems))
        self.assertTrue(any("compaction" in p for p in problems))
        self.assertTrue(any("mcp" in p for p in problems))

    def test_planted_broken_commands_rejected(self):
        with open(CONFIG, encoding="utf-8") as handle:
            doc = json.load(handle)
        doc["commands"]["review"].pop("template")
        doc["commands"]["audit"]["agent"] = "ghost-role"
        problems = validate_project_doc(doc)
        self.assertTrue(any("commands.review needs a template" in p for p in problems))
        self.assertTrue(any("commands.audit agent" in p for p in problems))


if __name__ == "__main__":
    unittest.main()
