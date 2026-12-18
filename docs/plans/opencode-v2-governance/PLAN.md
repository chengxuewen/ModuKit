# OpenCode v2 governance round - plan of record (v4)

> STATUS: PLAN OF RECORD v4, 2026-12-16. This plan turns the 2026-12-16 Full
> repo-audit of the agent governance system into a bounded four-batch queue.
> Eight decisions were walked one at a time with the maintainer; v1 rulings
> were A, A, A, C, A, A, A, A on 2026-12-16, none deferred. v2 (maintainer
> revision after the plan brief) superseded decisions 2 and 3: the default
> model is `new-api/flash`; the `superpowers` plugin is not installed and only
> the brainstorming-related skill is ported locally. v3 folded the four-seat
> expert-panel review findings (P-H1..P-H7, P-M1..P-M8, low notes) into the
> task tables, acceptance and rollback before any batch starts. v4 folds the
> three-seat short re-review residuals (T4.2 parity inventory and folder
> collision case, T4.6 fixture wiring, Batch 3/4 rollback gaps, stale-doc
> greps, Qoder probe note, T4.5 canonical path, append-only sibling-plan
> note, and the disposable probe recipe). This document is the authorization
> record for the plan itself; starting each batch still needs the maintainer's
> explicit go word. No configuration, script or memory file has been changed
> by this document.
>
> Donor checkouts are read-only references under `.refinfo/`; nothing there is
> project content. English only (C1); no circled numerals or classical
> option numerals (C4).

## 0. Why this round

The governance tree is mechanically green on its current gates, but the live
OpenCode configuration and several governance layers have drifted from what the
current host and the newer donor mechanisms expect:

- `.opencode/opencode.json` still uses v1 keys (`plugin`, `enabled_providers`,
  `compaction.tail_turns`, direct `mcp` map with `enabled`, `lsp: true`) and
  points at `new-api/deepseek-v4-pro`, which is not in `opencode models`;
  `opencode debug config` silently drops `tail_turns` and normalises the other
  legacy keys. Three of four declared plugins fail to load or install in
  OpenCode v2.
- `.agents/agents/` holds six role cards, but nothing renders them into a host:
  `opencode debug agents` lists seven builtin agents and zero project roles.
  The routing map has no build/CI category, and the team files have no
  scenario mounts or role/team caps.
- `instructions[]` carries 89,956 bytes every turn, 31,358 of them in
  `edit-safety.md`; `status.md` is 8,639 bytes while its own status row claims
  it passes a `< 8000` budget that no script checks; large memory ledgers have
  no index.
- Several governance surfaces (scripts syntax/orphans, rules annex and budget,
  generated-tracked invariant, MCP pin comparison, workspace version source,
  `--list` vs executed legs, 2D mechanical report) have no standing gate.

The donors already solved each of these pieces: MediaServo has v2 role
rendering, split edit-safety, memory-index and quota gates; OpenDIADS has the
`build-ci` role and scenario-mounted review team; ms_rtc has the v2 migration
plan and explicit release rollback; OmniLet has model-tier guidance and MCP
wrapper patterns; remote_control is a downstream multi-project reference and
contributes no new mechanism here.

## 1. Evidence baseline (measured 2026-12-16)

Environment and repo:

| Item | Measured value | Anchor |
|---|---|---|
| OpenCode | `opencode v2.5.1` | `opencode --version` |
| Available models | `new-api/flash`, `new-api/max` | `opencode models` |
| Project config model | `new-api/deepseek-v4-pro` (unavailable) | `.opencode/opencode.json:3`; `opencode run --model new-api/deepseek-v4-pro` -> `Model unavailable` |
| MCP servers | 3 connected (codegraph/playwright/serena), websearch disabled | `opencode mcp list`; `python3 scripts/agents/mcp-cli.py status` (pins 1.6.7 / 0.0.82 / 2.1.0 all ok) |
| Project roles loaded | 0 (7 builtin only) | `opencode debug agents` |
| Project plugins | `ponytail 5.2.0` loads; `context-mode@1.0.169`, `oh-my-openagent@5.1.33` fail load; `superpowers@...@v7.0.0` fails install | `opencode plugin list`; `~/.local/share/opencode/log/opencode.log` |
| Governance gates | `gate-agents` (10 unittest + memory ownership + layers), `run-selftests.sh` 22, `skill-lint` 51 skills 0 fail/0 warn, `agent-lint` 6 roles/3 teams/3 shell, `check-numbering`, `check-ruling-evidence`, `check-doc-recon`, `check-entry`, `check-license`, `check-provenance`, `gate-docs`, `gate-i18n` all green | commands listed in acceptance table |
| Rules / skills / memory | 83 rule files; 51 skill dirs = 51 `SKILL.md` rows; memory 520,896 bytes total (`decisions.md` 268,731; `history-archive.md` 149,900; `pitfalls.md` 71,592; `status.md` 8,639) | `find .agents/rules -name '*.md'`; `ls -d .agents/skills/*/`; `wc -c .agents/memorys/*.md` |

Adjudication-relevant anchors:

- Current config keys and values: `.opencode/opencode.json:3` (model), `:4-7`
  (`compaction` with `tail_turns`), `:8-10` (`enabled_providers`), `:11-16`
  (`plugin`), `:17-35` (`instructions`), `:36-70` (`mcp` direct map with
  `enabled`), `:72` (`"lsp": true`).
- Schema (v2.5.1, `https://opencode.ai/config.json`, fetched 2026-12-16;
  sha256 `017aec7eb9003d3d3e7868a3d1886648a6263fc034a1dacaad0f8af9181b4187`,
  disposable local probe `/tmp/opencode/schema-v251.json`; reproduce by
  downloading the URL and checking that sha256): `plugin` and
  `enabled_providers` are marked deprecated; `plugins` / `policies` /
  `permissions` / `mcp.servers` are the current shapes; `Mcp.LocalConfigEncoded`
  has `disabled`, not `enabled`; `policies` and `permissions` are ordered
  arrays of `{action, resource, effect}`; `references` is a named object map;
  `Config.CommandEncoded` requires `template`; `lsp` is still a valid
  `boolean | object`.
- Generator gaps: `scripts/mcp-links.py:182,194` emits `enabled`;
  `scripts/agents/agent-targets.json` has only opencode/project/codebuddy
  targets and no `agents` surface; `scripts/agents/agent-links.py:45-56` has
  no agent-render layer; `scripts/agents/agent-lint.py:30` checks seven
  frontmatter keys but not skill-name/tool validity or quotas.
- Existing tests that constrain generator changes:
  `scripts/tests/test_agent_config.py:42-47,171-173,211-219` asserts the old
  flat `mcp` shape and `websearch.enabled`; `scripts/tests/test_agents_cli.py`
  copies/hashes the old sync layers; `scripts/agents/agent-lint.py:137,152`
  self-test role uses `skills: [x]`; `pixi.toml:115` runs
  `unittest discover -s scripts/tests -p 'test_*.py'` in `gate-agents`.
- Current tree facts for new gates: `.agents/rules/common/constraints.md:6`
  has the `## Always-On Core` table without donor `always-on-core` markers;
  `scripts/check.sh:38` lists `regen-fdset` while its body emits `regen-diff`
  (`:183,190,195`); `pixi.toml:6` keeps the placeholder `version = "0.0.0"`
  while `Cargo.toml:9` has `0.1.0`; `crates/modukit-bundle-identity` is an
  implicit path member.
- Memory and budget claims: `.agents/memorys/status.md:38` claims `< 8000` and
  pass while `wc -c .agents/memorys/status.md` = 8639; `grep -rn "8000"
  scripts/` finds no checker; `grep -l "memory-index" .agents/memorys/*.md`
  finds no index block.
- Instruction cost: `instructions` totals 89,956 bytes across 17 files;
  `.agents/rules/common/edit-safety.md` is 31,358 bytes (35%) and has 23
  numbered headings (`grep -c '^### [0-9]' .agents/rules/common/edit-safety.md`
  = 23, numbers 8..30), not 24.
- Stale docs: `docs/codegraph-bootstrap.md:12,18,31` describes
  `.opencode/init-mcp-codegraph.sh/.bat` as the launcher while
  `.opencode/opencode.json:40-44` uses `pixi run mcp-codegraph`;
  `.opencode/init-mcp-codegraph.sh:17` pins v1.6.2 while
  `scripts/agents/mcp-servers.json` pins 1.6.7; `.gitignore:115` still says
  "installed by init-mcp-codegraph.sh"; `.agents/AGENTS.md:15` says `C0-C5`
  and `.agents/memorys/conventions.md:120` says `(C0-C5 are live above)` while
  conventions has `C0-C6`; `.agents/AGENTS.md:21` cites `#1-#27` and `:35`
  cites `#8-#27`; `SKILL.md:5` says skills are "loaded through the
  `superpowers` plugin" (with backticks; the heading is `SKILL.md:3`) and must
  be updated in Batch 1; `.opencode/agent-model-tiers.md` describes five tiers
  and provider aliases that do not match the two available models; root
  `AGENTS.md:7` and `.agents/skills/repo-audit/SKILL.md:46` still say six role
  cards, and `.agents/rules/common/agents.md:22` still says a role card is
  "documentation, not a host registration".
- Host layer claim vs reality: `AGENTS.md:103-107` says `.codebuddy/`,
  `.qoder/`, `.trae/`, `.claude/`, `.cursor/` are generated host layers and a
  new host enters only after a discovery probe; `agent-targets.json` has only
  opencode/project/codebuddy; `.qoder/` is an ignored stale directory
  (`git check-ignore` matches `.gitignore:109`); `.codebuddy/` is already
  ignored at `.gitignore:108`; `docs/env.md:174-185,319-320` still describes
  the old generated-layer matrix.

Donor SHAs (local checkouts; MediaServo's `PolyOrch` gitlink is known dirty, so
`pixi run refinfo-sync` would FAIL; no donor file was modified):

| Donor | SHA | Relevant mechanism anchor |
|---|---|---|
| remote_control_host_computer | `e4850757587e9fc27b37dff57f8c17592e365549` | downstream multi-project reference; `scripts/agent-targets.json` + `skills-targets.json`; no roles/teams; Qt and Change-Id are donor-specific |
| OpenDIADS | `cc0d8f9915dd92704e99ef5603d433b933cbdb9c` | `.agents/agents/build-ci.md`; `.agents/teams/delivery-review.md` scenario mounts; `.opencode/opencode.json` v2 shape; `scripts/agents/check-manifest.py`; `scripts/agents/test_agents.py`; brainstorming baseline `@ 3143a58` referenced by local skill provenance |
| OmniLet | `4e3fd3330b78126b5213a290488bc5b87f6c2aa7` | `.opencode/agent-model-tiers.md`; `.opencode/init-lsp-wrap.mjs`; wrapper scripts; v1 config (not a v2 model) |
| ms_rtc | `27b8bebbff100413c2041902606dbf083c0bf586` | `docs/plans/opencode-v2-migration/PLAN.md`; `docs/plans/agent-subagent-layer/PLAN.md`; `.agents/shell/release.md` rollback; `.agents/targets.json` hub/inherit |
| MediaServo | `a2e1c6c6f27e94b8cd58cc4785dc04c5249ecf8e` | `scripts/agents/cli.py:323-470` v2 role render; `scripts/agents/test_agents_render.py`; `.agents/rules/common/edit-safety.md` + `edit-safety-cases.md`; `scripts/agents/check_memory_index.py`, `scripts_lint.py`, `check_quotas.py`, `check_generated_tracked.py`, `rules_lint.py`, `report_2d.sh`; `.gitignore:169-171` ignores posted agent dirs |

## 2. Adjudication ledger (user-adjudicated one by one, 2026-12-16)

| # | Decision point | Ruling | What it fixes |
|---|---|---|---|
| 1 | Round scope: full four-batch upgrade vs config-only vs plan-only | **A** (full four batches, staged) | One plan covers config v2, role rendering, memory cost, gate holes |
| 2 | Project default model | **B** (`new-api/flash`; revised v2 from A/`new-api/max`) | Replaces unavailable `new-api/deepseek-v4-pro`; lower-cost default with `new-api/max` kept available for explicit heavy tasks |
| 3 | Plugin strategy | **A revised** (no `superpowers` plugin; keep/upgrade `ponytail@5.3.3`, `context-mode@2.2.4`; remove `oh-my-openagent`; port/verify only the brainstorming-related skill locally) | Removes v2 empty shell and install failure; brainstorming capability stays local; each retained plugin must pass a real-call check |
| 4 | Role host rendering target | **C** (`.opencode/agents/`, `.codebuddy/agents/`, `.qoder/agents/`) | Roles become real host subagents in three hosts; generated dirs stay untracked |
| 5 | Role/team completion | **A** (add `build-ci`; routing category; `delivery-review` scenario mounts + discipline; quota table + gate) | Closes the build/CI ownerless surface and team/quota gaps |
| 6 | Instruction cost and memory governance | **A** (split `edit-safety.md`; `status.md` budget gate; memory-index gate for >100 KiB ledgers) | Lowers per-turn cost and removes the status false-green and unindexed ledgers |
| 7 | `lsp` handling | **A** (keep `lsp: true`; record verification as an open item) | No unproven deletion while schema/docs evidence conflicts |
| 8 | Gate coverage | **A** (scripts lint, rules lint, generated-tracked, MCP pin, version manifest, `--list` parity, report-2d) | Closes all identified mechanical coverage holes with planted-red self-tests |

Rulings 2 and 3 were revised by the maintainer on 2026-12-16 (v2). The v1
entries (max default; superpowers trial) are superseded explicitly, not silently
rewritten; see section 14. The v3 revision folds the expert-panel review
without re-opening the rulings; see section 15. No separate `HEARING.md` is
kept: the decisions were walked in chat and recorded here.

Hard constraint added during adjudication (maintainer instruction): **`.codebuddy/`
and `.qoder/` must remain git-ignored**; generated role files under
`.opencode/agents/` are also generated layers and must be ignored in the same
round. Current state: `.gitignore:108` ignores `.codebuddy/`, `.gitignore:109`
ignores `.qoder/`; `.opencode/agents/` is not yet covered and must be added in
Batch 2.

No decision was deferred; no D-number is minted by this plan. If execution
changes a contract or ledger rule, mint the decision at execution time.

## 3. Scope and non-goals

In scope:

- `.opencode/opencode.json` hand-maintained keys and generated `mcp{}` shape;
- `scripts/mcp-links.py`, `scripts/agents/agent-targets.json`,
  `scripts/agents/agent-links.py` and new small generator/lint modules;
- `.agents/agents/`, `.agents/teams/`, `.agents/shell/release.md`, `.agents/rules/`;
- `.agents/memorys/` layout (index blocks, status budget, archive moves);
- `scripts/check.sh`, `CONSTRAINTS.md`, `scripts/run-selftests.sh` and new gates;
- docs tied to the changed surfaces (`docs/codegraph-bootstrap.md`,
  `docs/env.md`, `.opencode/agent-model-tiers.md`, `.agents/AGENTS.md`, root
  `AGENTS.md` host-layer paragraph, `.agents/rules/README.md`,
  `docs/plans/README.md`, and an append-only note in
  `docs/plans/agent-governance-borrow/PLAN.md`).

Out of scope:

- Product code, contracts, bindings, wire, CMake targets, demo legs;
- `PolyOrch/.opencode/opencode.json` (upstream submodule, C2 flow; a separate
  decision/upstream change is required);
- Copying donor product content/rules/skills (Qt, UI/design, weaknet,
  `platform.md`, donor memory) and the donor `hub`/`inherit` model;
- Deleting `lsp` key (Open Item until v2 behavior is verified).

## 4. Status board

| Item | Status | Evidence / current anchor |
|---|---|---|
| S1 v2 config shape, model, MCP shape, plugins | pending (Batch 1) | `.opencode/opencode.json:3-16,36-72`; `opencode debug config`; `opencode plugin list`; `scripts/mcp-links.py:182,194` |
| S2 role rendering to three hosts | pending (Batch 2) | `agent-targets.json` no `agents`; `agent-links.py:45-56`; `opencode debug agents` only 7 builtin; official `/docs/agents/` `.opencode/agents/*.md`; disposable scratch probe recipe recorded in T2.2 (`opencode debug agents` needs only `.opencode/agents/<role>.md`) |
| S3 `build-ci`, routing, team mounts, quotas | pending (Batch 2) | `.agents/agents/` 6 roles; `.agents/teams/routing.md` no Build/CI; `delivery-review.md` 2 fixed members; no quota table |
| S4 edit-safety split, status budget, memory index | pending (Batch 3) | `wc -c .agents/memorys/*.md`; `edit-safety.md` 31,358 B, 23 numbered headings; `status.md` 8,639 B vs `:38` claim; no memory index |
| S5 gate coverage holes | pending (Batch 4) | no `bash -n`/`ast.parse`/orphan gate; no rules-lint, generated-tracked, pin, manifest, `--list` parity, report-2d |
| S6 stale docs and host-layer wording | pending (Batch 1-2) | `docs/codegraph-bootstrap.md:12,18,31`; `.opencode/agent-model-tiers.md`; `.agents/AGENTS.md:15,21,35`; `AGENTS.md:103-107`; `docs/env.md:174-185,319-320` |
| S7 LSP behavior | pending verification (Open Item) | `.opencode/opencode.json:72`; v2.5.1 schema keeps `lsp`; `/docs/lsp/` 302 to `/v1/docs/lsp/`; no v2 LSP log evidence |
| S8 audit persistence in `status.md` | pending (Batch 4) | Repo-audit 3C paragraph not yet written; `status.md` is over its 8,000-byte budget until Batch 3 |

## 5. Batch 1 - OpenCode v2 config, plugins, stale docs

Batch goal: make the live host config v2-native and truthful without changing
product behavior; every retained plugin has a real-call observation.

| # | Task | File(s) | Verify |
|---|---|---|---|
| T1.1 | Change default model to `new-api/flash` (v2 revision) | `.opencode/opencode.json` | raw JSON project file has `"model": "new-api/flash"`; `opencode models` includes it; `opencode run` works; `opencode debug config` project document model is `new-api/flash` |
| T1.2 | Convert hand-maintained keys to v2 shapes: `plugins` replaces `plugin`; `policies` is an ordered array `[{"action":"provider.use","resource":"*","effect":"deny"},{"action":"provider.use","resource":"new-api","effect":"allow"},{"action":"skill.use","resource":"*","effect":"allow"},{"action":"mcp.use","resource":"*","effect":"allow"},{"action":"plugin.use","resource":"*","effect":"allow"}]`; `permissions` is `[{"action":"subagent","resource":"*","effect":"allow"},{"action":"external_directory","resource":"*","effect":"ask"}]`; `watcher.ignore` is the array `["**/__pycache__/**","**/node_modules/**","**/target/**","**/.pixi/**","**/.git/**"]`; `references` is the named map `{"memorys":{"path":"../.agents/memorys","description":"Project memory (on demand)"},"rules":{"path":"../.agents/rules","description":"Rules (on demand)"}}`; `skills` is `[".agents/skills"]`; `default_agent` is `"build"`; `compaction` is `{"auto":true,"keep":{"tokens":15000},"buffer":"15%"}` | `.opencode/opencode.json`, `scripts/tests/test_opencode_v2.py` | raw `.opencode/opencode.json` parses with `json.load` and has `plugins`/`policies`/`permissions`/`watcher`/`references`/`skills`/`default_agent`/`compaction.keep.tokens`/`compaction.buffer`/`mcp.servers` and no `plugin`/`enabled_providers`/`tail_turns`/direct `mcp.<name>.enabled`; planted legacy file goes red; `test -d .opencode/../.agents/memorys` and `test -d .opencode/../.agents/rules`; filtered project document from `opencode debug config` retains every key |
| T1.3 | Update generator to v2 MCP shape: emit `mcp.servers` and `disabled` (inverse of source `enabled`), update `opencode_extra_mcp` (`websearch` uses `disabled: true`), update `_extra_guard_reasons` to validate `disabled` not `enabled`, keep full-object rewrite and leak guard; update existing tests to the new shape and add the new v2 test | `scripts/mcp-links.py`, `scripts/agents/agent-targets.json`, `scripts/tests/test_agent_config.py`, `scripts/tests/test_opencode_v2.py` | `scripts/tests/test_agent_config.py` fixtures/assertions updated to `mcp.servers` + `disabled`; planted old `mcp.<name>.enabled`/missing `servers` red; `pixi run gate-agents` green; second `pixi run agents sync` writes nothing; raw JSON and filtered `opencode debug config` show `mcp.servers.*.disabled` |
| T1.4 | Plugin cleanup per adjudication 3 (v2): keep/upgrade `@dietrichgebert/ponytail@5.3.3`, `context-mode@2.2.4`; remove `oh-my-openagent`; remove `superpowers` from config with no plugin install. Probe the host runtime first: `pixi run node --version` is currently v22.23.4 while `context-mode@2.2.4` package metadata declares `engines.node >=24.15.0`; if that blocks loading in a real session, either pin a compatible context-mode version that loads under the current runtime or remove it and record the attempt. Brainstorming-related skills stay local: `.agents/skills/brainstorming` already exists (vendored from OpenDIADS @ 3143a58; mechanism from obra/superpowers, MIT, trimmed for ModuKit); verify parity against that baseline (or a recorded upstream SHA), prose/mechanism only (exclude donor visual-companion/scripts unless needed), port only missing brainstorming-related pieces, do not port other superpowers skills. Update the stale `SKILL.md` "## Superpowers" preamble that claims plugin-loaded skills. | `.opencode/opencode.json`, `SKILL.md`, `.agents/skills/brainstorming/SKILL.md` (only if parity needs it) | `opencode plugin list` gives a real VERSION for each retained plugin and no `superpowers` entry; record the log line count/timestamp before a fresh session and grep only appended lines for `failed to load plugin` (zero); at least one named real probe per retained plugin with recorded output (for example ponytail mode check and context-mode behavior check); `grep -ni 'superpowers' SKILL.md` is empty and observed red before the edit (covers both the heading and the backticked sentence); `python3 scripts/agents/skill-lint.py` green; `brainstorming` remains in the SKILL.md registry |
| T1.5 | Reconcile CodeGraph docs with live wiring (`pixi run mcp-codegraph` -> `scripts/agents/mcp-serve.mjs` + `scripts/agents/mcp-servers.json`); retire the un-wired `.opencode/init-mcp-codegraph.sh` / `.bat` twins whose v1.6.2 pin conflicts with registry 1.6.7; update the `.gitignore:115` comment and references | `docs/codegraph-bootstrap.md`, `.opencode/init-mcp-codegraph.sh`, `.opencode/init-mcp-codegraph.bat`, `.gitignore` | `git grep -n init-mcp-codegraph -- ':!.opencode/init-mcp-codegraph.*' ':!.agents/memorys/**' ':!docs/plans/**' ':!PolyOrch/**'` is empty; `grep -n "installed by init-mcp-codegraph" .gitignore` empty; `gate-docs` green; `pixi run mcp status` (or `python3 scripts/agents/mcp-cli.py status`) prints 3/3 pin==installed ok |
| T1.6 | Correct stale governance doc claims: conventions range `C0-C6` in `.agents/AGENTS.md` and `.agents/memorys/conventions.md`; edit-safety heading range (23 numbered sections, 8..30; no `#1-#27` or `#8-#27`); update `.opencode/agent-model-tiers.md` to the verified two-model reality (`new-api/flash` default; `new-api/max` available for heavy tasks; remove unverified five-tier/provider claims) | `.agents/AGENTS.md`, `.agents/memorys/conventions.md`, `.opencode/agent-model-tiers.md` | `grep -n "C0-C5" .agents/AGENTS.md .agents/memorys/conventions.md` empty; `grep -nE -e "#1-#27" -e "#1–#27" -e "#8-#27" -e "#8–#27" .agents/AGENTS.md` empty; `grep -niE -e "five-tier" -e "deepseek-v4-pro" -e "premium-max" .opencode/agent-model-tiers.md` empty and its `new-api/<name>` tokens are exactly `new-api/flash` and `new-api/max`; `gate-i18n` green |

Batch 1 acceptance:

- Raw `.opencode/opencode.json` has the v2 shapes and no deprecated top-level
  keys (`plugin`, `enabled_providers`); `compaction` carries `keep.tokens` and
  `buffer`, not `tail_turns`; `mcp` is `{servers: ...}` with `disabled`.
- `opencode run` uses `new-api/flash`; `opencode mcp list` keeps 3 connected + websearch disabled.
- `superpowers` is not installed; each retained plugin has a real version and
  recorded real-call probe; the brainstorming skill is local, registered, and
  the stale plugin-loaded preamble is removed from `SKILL.md` (red observed
  on the pre-edit string).
- Existing and new tests pass in `pixi run gate-agents` (`test_agent_config.py`
  updated); every new check has a planted-red observation first (C0).
  `pixi run agents sync` is idempotent.
- No product code, contract, binding or wire file changes.

Batch 1 rollback: restore `.opencode/opencode.json`, `scripts/mcp-links.py`,
`scripts/agents/agent-targets.json`, `scripts/tests/test_agent_config.py`,
`scripts/tests/test_opencode_v2.py` (delete new), `docs/codegraph-bootstrap.md`,
`.opencode/init-mcp-codegraph.sh`, `.opencode/init-mcp-codegraph.bat`,
`.gitignore`, `.agents/AGENTS.md`, `.agents/memorys/conventions.md`,
`.opencode/agent-model-tiers.md`, `SKILL.md`,
and `.agents/skills/brainstorming/SKILL.md` if touched; run `pixi run agents
sync`; run `pixi run gate-agents`; no runtime state.

## 6. Batch 2 - role host rendering, build-ci, teams, quotas, commands

Batch goal: turn role cards into host-readable subagents in three hosts, close
the build/CI owner gap, and make team composition explicit and bounded.

| # | Task | File(s) | Verify |
|---|---|---|---|
| T2.1 | Add modular `agents-render` layer: parse `.agents/agents/*.md`, render per host, prune stale files only inside each target agents dir, register in `agent-links.py` LAYERS; targets: opencode (`agents_target: .opencode/agents`), codebuddy (`agents_target: .codebuddy/agents`), qoder (add `optional: true` target with `agents_target: .qoder/agents`, `rules: false`, `skills: false`, `mcp: false`; do not add `rules_dir`/`skills_dir`; keep stale `.qoder/rules`/`repowiki` untouched). Record the Qoder discovery-probe status in `docs/env.md` (probe log): root `AGENTS.md:107` requires a probe before a new host; if no local Qoder probe exists, keep the target optional and mark probe pending in `docs/env.md`, never claim verified. Absent ignored host dirs are SKIP (fresh clone/CI), matching `rules-links.py` precedent. Add `.opencode/agents/` to `.gitignore`; `.codebuddy/` and `.qoder/` remain ignored. Extend `test_agents_cli.py` scratch root/hash for new sync surfaces. | `scripts/agents/agents-render.py`, `scripts/agents/agent-links.py`, `scripts/agents/agent-targets.json`, `.gitignore`, `docs/env.md`, `scripts/tests/test_agents_render.py`, `scripts/tests/test_agents_cli.py` | `pixi run agents sync` creates all three dirs; second run 0 writes; stale role file removed on sync; absent-dir fixture is SKIP; `.gitignore` covers `.opencode/agents/`; `git check-ignore` still hits `.codebuddy/` and `.qoder/`; `.qoder/rules`/`repowiki` untouched; Qoder probe status recorded in `docs/env.md` |
| T2.2 | Renderer dialect matrix: opencode v2 frontmatter `description`, `mode`, `permissions` (allow `*`; read-only roles deny `edit` and `shell`; never emit v1 `tools`/`name`; omit `model` when the role says `inherit`); codebuddy fields `name`, `description`, `tools` mapped (`Read`, `Grep`, `Glob`, `Write`, `Edit`, `Bash`, `Task`, `WebFetch`, `WebSearch`, `Skill`), `skills`, `model` (including `inherit`); qoder dialect (read-only emits tools with `edit -> SearchReplace`, `task -> Agent`; writable omits `tools`; `skills` emitted; omit `model` when `inherit`) | `scripts/agents/agents-render.py`, `scripts/tests/test_agents_render.py` | fixture tests assert all three dialects and the `inherit` omission rules; planted read-only role produces deny rules on opencode; `opencode debug agents` shows project roles after sync. Disposable probe recipe: in a scratch directory outside the repo create `.opencode/agents/<role>.md` with the rendered opencode frontmatter and run `opencode debug agents`; the role appears with the expected permission count |
| T2.3 | Extend `agent-lint.py`: skills resolve to `.agents/skills/<name>/SKILL.md`; tools verbs in allowed semantic set; mode allowed values; keep acceptance/Forbidden checks; update self-test to use a real skill (or create one in temp tree) and add a ghost-skill planted-red case. Add `check-quotas.py` with a fixed quota table (roles hard cap 7, team member cap 4, MCP no count cap) and wire it as a leg | `scripts/agents/agent-lint.py`, `scripts/agents/check-quotas.py`, `.agents/rules/common/agents.md`, `scripts/check.sh`, `scripts/run-selftests.sh`, `CONSTRAINTS.md` | planted ghost skill/tool red; quota over cap red; clean self-test green; new leg in `check.sh` body + `--list`, `run-selftests.sh` has its `--self-test`, `CONSTRAINTS.md` regenerated by `pixi run agents sync`; `run-selftests.sh` green |
| T2.4 | Add `build-ci` role (pixi.toml/CMakeLists/cmake/.github/workflows/non-agent scripts owner; one acceptance command); add Build/CI category to routing; add scenario mounts and discipline to `delivery-review.md` (no re-delegation, independent conclusions, lead merges); update role roster counts in `.agents/rules/common/agents.md:18-19`, `.agents/AGENTS.md:25`, root `AGENTS.md:7`, `.agents/skills/repo-audit/SKILL.md:46`, and the quota table | `.agents/agents/build-ci.md`, `.agents/teams/routing.md`, `.agents/teams/delivery-review.md`, `.agents/rules/common/agents.md`, `.agents/AGENTS.md`, `AGENTS.md`, `.agents/skills/repo-audit/SKILL.md` | `agent-lint` green with 7 roles; `grep -n "build-ci" .agents/teams/routing.md` non-empty; `grep -nE -e scenario -e mount -e "no re-delegation" .agents/teams/delivery-review.md` non-empty; quota gate reports 7/7 roles, team members <= 4; `grep -n "six role cards" AGENTS.md .agents/skills/repo-audit/SKILL.md` and `grep -n "six of them" .agents/AGENTS.md` both empty, and `grep -n "six" .agents/rules/common/agents.md` shows no six-role claim |
| T2.5 | Add `commands` block after roles are mounted: each entry has `description`, a required `template`, one `agent` string, and `subagent: true`: `review` -> `code-reviewer`; `audit` -> `agent-infra`; `lesson` -> `agent-infra`; `docs` -> `agent-infra` (single owner); `secure` -> `code-reviewer`; at most 8 entries | `.opencode/opencode.json` | `python3 -m json.tool .opencode/opencode.json`; filtered `opencode debug config` project doc shows commands with `template` and no missing required field; each `agent` matches a mounted role; no duplicate command names; no two-agent entries |
| T2.6 | Update host-layer/role documentation: `.agents/AGENTS.md` roles section says roles render to host agents; `.agents/rules/common/agents.md:22` stops saying a card is documentation not a host registration; root `AGENTS.md:103-107` lists actual configured host targets, generated-ignored paths and the optional probe-pending host rule; `docs/env.md` Host matrix (Qoder optional agents render + probe note, opencode agents + `mcp.servers`, optional ignored layers SKIP) and `mcp{}` merge wording; `.agents/rules/README.md` file list when rules change | `.agents/AGENTS.md`, `.agents/rules/common/agents.md`, `AGENTS.md`, `docs/env.md`, `.agents/rules/README.md` | `grep -n "NOT a generated host layer" .agents/AGENTS.md` empty; `grep -n "not a host registration" .agents/rules/common/agents.md` empty; host paragraphs and probe rule match `agent-targets.json`/`docs/env.md`; `grep -n "mcp.servers" docs/env.md` present; `gate-doc-refs`/`gate-docs`/`gate-i18n` green |

Batch 2 acceptance:

- `opencode debug agents` lists 7 project roles with expected permissions;
  a read-only canary session (spawn a read-only role against a temp file and
  ask it to edit/write and run `echo HELLO`) observes denial and no file
  creation; a writable role keeps write/shell.
- `pixi run agents sync` is idempotent; generated agent dirs are ignored
  (`.codebuddy/`, `.qoder/`, `.opencode/agents/`); `git status --short` clean.
- New leg is in `scripts/check.sh` body + `--list`, `CONSTRAINTS.md`
  regenerated by `pixi run agents sync`, `run-selftests.sh` includes its
  `--self-test`, and all new gates are observed red on a planted defect.
- `test_agents_render.py` and updated `test_agents_cli.py` pass in
  `gate-agents`; `agent-lint`, quota self-test, `run-selftests.sh` green.
- `opencode debug config` shows schema-valid commands; `build-ci` and routing
  are covered; docs matrix matches targets.

Batch 2 rollback: remove `agents-render.py`, its LAYERS entry, target agent
entries (including qoder target), `.agents/agents/build-ci.md`,
`check-quotas.py`, `scripts/tests/test_agents_render.py`, restore
`agent-links.py`, `agent-targets.json`, `.gitignore`, `agent-lint.py`,
`test_agents_cli.py`, `.agents/teams/*`, `.agents/rules/common/agents.md`,
`.agents/AGENTS.md`, `AGENTS.md`, `.agents/skills/repo-audit/SKILL.md`,
`docs/env.md`, `.agents/rules/README.md`, `.opencode/opencode.json` commands,
`scripts/check.sh`, `scripts/run-selftests.sh` and `CONSTRAINTS.md`; run
`pixi run agents sync`; delete ignored generated agent dirs; no runtime state.

## 7. Batch 3 - instruction cost, status budget, memory index

Batch goal: lower per-turn injected bytes without dropping a rule, and replace
the status false-green plus unindexed ledgers with checked invariants.

| # | Task | File(s) | Verify |
|---|---|---|---|
| T3.1 | Split `edit-safety.md` into always-on core rules/tables and on-demand case history (`edit-safety-cases.md`), keeping every numbered constraint (23 headings, 8..30); keep a number-to-section index in the core so bare `#N` references still resolve; update `.agents/AGENTS.md` and root `AGENTS.md` anchors, `lesson-memory.md:26` write target, `.agents/rules/README.md` file list, and add `common-edit-safety-cases` to `agent-targets.json` `rule_descriptions`; target core bytes <= 15,000 (down from 31,358) | `.agents/rules/common/edit-safety.md`, `.agents/rules/common/edit-safety-cases.md`, `.agents/AGENTS.md`, `AGENTS.md`, `.agents/rules/common/lesson-memory.md`, `.agents/rules/README.md`, `scripts/agents/agent-targets.json` | `wc -c .agents/rules/common/edit-safety.md` <= 15000 and cases holds the remaining numbered sections; sum of numbered headings across the pair == 23; number index in core resolves each `#N`; `rule-ref-lint` (gate-rules leg) green; `gate-i18n` green; docs references updated |
| T3.2 | Slim `.agents/memorys/status.md` below 8,000 bytes by moving historical narrative to `history-archive.md` (append-only; leave a pointer); fix the `:38` claim; add a status-size gate script with self-test and wire it | `.agents/memorys/status.md`, `.agents/memorys/history-archive.md`, `scripts/check-status-size.sh`, `scripts/check.sh`, `scripts/run-selftests.sh`, `CONSTRAINTS.md` | `wc -c .agents/memorys/status.md` < 8000; planted 9000-byte fixture red, clean green; new leg in `--list`/body, selftest entry present, `CONSTRAINTS.md` regenerated; status row no longer claims an unchecked pass |
| T3.3 | Add memory-index blocks to >100 KiB ledgers (`decisions.md` 268,731 B; `history-archive.md` 149,900 B; `pitfalls.md` 71,592 B stays below threshold) with one row per `## ` heading; add `check-memory-index.py` gate + self-test and wire it | `.agents/memorys/decisions.md`, `.agents/memorys/history-archive.md`, `scripts/agents/check-memory-index.py`, `scripts/check.sh`, `scripts/run-selftests.sh`, `CONSTRAINTS.md` | index row count == `## ` heading count in both ledgers; planted stale index red; history entries not deleted/rewritten; new leg in `--list`/body, selftest entry present, `CONSTRAINTS.md` regenerated; gate green |
| T3.4 | Update `.agents/AGENTS.md` and `.agents/shell/docs-convention.md` for the edit-safety split, memory-index policy and status budget | `.agents/AGENTS.md`, `.agents/shell/docs-convention.md` | doc refs resolve; `gate-i18n`/`check-doc-refs` green |

Batch 3 acceptance:

- `wc -c .agents/memorys/status.md` < 8000, enforced by a failing gate on a
  planted over-budget file.
- `instructions[]` total bytes drop by at least 15,000 (from 89,956 to
  <= 74,956; record the exact sum with the project-document parse).
- Both >100 KiB ledgers carry valid index blocks; memory-index gate green with
  a planted stale index observed red.
- New gates are wired into `--list`/body, `run-selftests.sh` and regenerated
  `CONSTRAINTS.md`; `run-selftests.sh` green.
- Memory content is append-only: no historical entry deleted or rewritten.

Batch 3 rollback: preserve the appended archive entries in
`history-archive.md` (append-only invariant) and leave the pointer; revert
`.agents/rules/common/edit-safety.md`, delete the new
`edit-safety-cases.md`, restore `.agents/AGENTS.md`, root `AGENTS.md`,
`lesson-memory.md`, `.agents/rules/README.md`, `.agents/shell/docs-convention.md`,
`scripts/agents/agent-targets.json` description, `status.md`, remove the new
gate scripts and their `check.sh`/`run-selftests.sh`/`CONSTRAINTS.md` wiring,
and remove the mechanical index blocks only if reverting that task; run
`pixi run agents sync`, `run-selftests.sh`, `gate-agents`; no
product/runtime change.

## 8. Batch 4 - gate coverage and audit persistence

Batch goal: make every previously uncovered mechanical surface a standing gate
with a planted-red self-test, and record the audit where the skill requires.

| # | Task | File(s) | Verify |
|---|---|---|---|
| T4.1 | Add scripts-domain gate: `bash -n` for every `scripts/**/*.sh`, `ast.parse` for every `scripts/**/*.py`; exclude `scripts/out/**`, `__pycache__`, dot dirs; print dynamic counts (never hardcode 61/25); orphan basename WARN-only with predicate: basename absent from `scripts/check.sh`, `pixi.toml`, `CMakeLists.txt`, `docs/**`, `.agents/**`, `README.md`, `AGENTS.md`); add `--self-test` and wire leg `scripts-lint` | `scripts/agents/scripts-lint.py`, `scripts/check.sh`, `scripts/run-selftests.sh`, `CONSTRAINTS.md` | current scripts all syntax-valid with dynamic counts printed; planted syntax error red; planted orphan WARN; leg in `--list`/body, selftest entry, `CONSTRAINTS.md` regenerated |
| T4.2 | Add separate `rules-lint` leg: parse the existing `## Always-On Core` table in `.agents/rules/common/constraints.md` (no donor markers required); check layer-2 description budget (12000 chars total from `rule_descriptions`/H1 fallback), folder collisions, and `check.sh --list` names vs executed leg labels. Make the census truthful: add the three emitted-but-unlisted guard labels `lock-freshness`, `credential-filenames`, `leaks` to `scripts/check.sh --list` (regenerate `CONSTRAINTS.md`), keep one documented alias `regen-fdset` -> emitted `regen-diff`, and require every listed name to resolve to an emitted label with no remaining unlisted emitted labels. Parity parses all `note "..."` labels statically from the `check.sh` body (including fail-only labels `lock-freshness` and `leaks`), not runtime output, so the clean run can be green; add `--self-test` (broken annex, over-budget descriptions, planted folder collision, deleted body leg) and wire leg | `scripts/agents/rules-lint.py`, `scripts/check.sh`, `scripts/run-selftests.sh`, `CONSTRAINTS.md` (and `constraints.md` only if the parser needs a marker addition) | planted broken annex, over-budget descriptions, folder collision, and deleted body leg each red; clean tree green; leg `rules-lint` in `--list`/body, selftest entry, `CONSTRAINTS.md` regenerated; every `--list` name resolves to an emitted label and no emitted label is unlisted; static parse includes fail-only labels |
| T4.3 | Add generated-tracked invariant using ModuKit's schema: `generated_tracked[]` must be tracked and not ignored; target paths from `opencode_file`/`mcp_file` tracked unless target is an ignored host layer; newly ignored `.codebuddy/`, `.qoder/`, `.opencode/agents/` must be ignored and untracked; exclude `*.bak-*`; self-test planted tracked+ignored and neither red | `scripts/agents/check-generated-tracked.py`, `scripts/check.sh`, `scripts/run-selftests.sh`, `CONSTRAINTS.md` | current five tracked projections green; planted both/neither red; leg in `--list`/body, selftest entry, `CONSTRAINTS.md` regenerated |
| T4.4 | Add MCP pin comparison to `gate-mcp` using a shared `mcp-cli` version helper: present server pin != installed => RED; missing npm package / absent pixi env stays SKIP (fresh clone/CI green); add `gate-mcp.py --self-test` using a fake registry/installed map (no real probes) and add its entry to `run-selftests.sh` | `scripts/gate-mcp.py`, `scripts/agents/mcp-cli.py` (shared helper), `scripts/run-selftests.sh` | planted wrong pin on a present fixture red; missing package/env remains SKIP; current 3 pins green; selftest entry present; no change to existing gate leg count if gate-mcp remains the existing leg |
| T4.5 | Add version manifest check: root `[workspace.package] version` exists; every workspace member from `cargo metadata --locked` uses `version.workspace = true` with no crate-local version literal; `pixi run modukit version` matches; explicitly exclude the `pixi.toml` placeholder `0.0.0` from comparison (donor divergence documented) | `scripts/agents/check-manifest.py`, `scripts/check.sh`, `scripts/run-selftests.sh`, `CONSTRAINTS.md` | planted crate-local version literal red; clean tree green including implicit `modukit-bundle-identity`; leg `check-manifest` in `--list`/body, selftest entry, `CONSTRAINTS.md` regenerated |
| T4.6 | Add `report-2d.sh` one-click mechanical evidence table for the eight governance assets defined in `.agents/skills/repo-audit/SKILL.md` (skills, rules, constraints, config, scripts, MCP, roles, teams); exit non-zero if any gate FAIL; it is a read-only reporter, so record it is exempt from the "new gate has planted-red self-test" clause, but add `scripts/tests/test_report_2d.py` (discovered by `gate-agents` unittest discovery) which runs it with `REPORT_2D_ROOT` pointing at a temp root and a gate-command override/`REPORT_2D_GATES` fixture containing one failing gate and expects non-zero/FAIL row | `scripts/agents/report-2d.sh`, `scripts/tests/test_report_2d.py` | output lists all eight assets with PASS/FAIL; injected failing gate produces non-zero exit/FAIL row; test runs in `gate-agents`; no edit to source gates |
| T4.7 | Write the 2026-12-16 audit persistence paragraph into `.agents/memorys/status.md` Repo Audit (after Batch 3 slimming keeps it under budget), including dismissed/refuted claims and this plan reference; add a dated **section plus change-log line** (append-only plan convention) to `docs/plans/agent-governance-borrow/PLAN.md` recording that T4.4 closes only the GB-4 pin-gate half and the `modukit.sh mcp doctor` half remains open (owner `agent-infra`) | `.agents/memorys/status.md`, `docs/plans/agent-governance-borrow/PLAN.md` | status remains <8000 bytes; numbering/doc-refs/gate-agents green; paragraph present; sibling plan has the new dated section and change-log line, names doctor as still open |

Batch 4 acceptance:

- Every new gate is in `scripts/check.sh` body + `--list`, `CONSTRAINTS.md`
  regenerated by `pixi run agents sync`, and `scripts/run-selftests.sh`
  includes its `--self-test`; each new gate has a recorded planted-red
  observation. `report-2d.sh` is the documented reporter exception with its
  injected-failure test.
- `bash scripts/check.sh` is green on a normal (non-sandboxed) machine; no
  existing gate was removed or weakened.
- `bash scripts/check-memory.sh <range>` passes for the closing range; audit
  paragraph present in `status.md`; GB-4 doctor half recorded open.

Batch 4 rollback: remove new gate scripts/fixtures (`scripts/agents/scripts-lint.py`,
`scripts/agents/rules-lint.py`, `scripts/agents/check-generated-tracked.py`,
`scripts/agents/check-manifest.py`, `scripts/agents/report-2d.sh`,
`scripts/tests/test_report_2d.py`), their `check.sh` body and `--list` entries
(including the three guard labels added to the census), `run-selftests.sh`
entries, restore `scripts/gate-mcp.py`, `scripts/agents/mcp-cli.py` helper
edits, `scripts/agents/agent-targets.json` if touched,
`.agents/rules/common/constraints.md` if touched, restore `CONSTRAINTS.md` via
`pixi run agents sync`, revert the status paragraph, and leave the sibling
plan's append-only dated section/change-log line in place (add a superseding
dated note rather than deleting it); run `run-selftests.sh` and
`check-doc-refs`; no product/runtime change.

## 9. Semantic invariants (must hold after every batch)

1. `.agents/` is the single source; generated layers (`.opencode/opencode.json`
   `mcp{}` section, `.codebuddy/`, `.qoder/`, `.opencode/agents/`, AGENTS.md /
   SKILL.md / CONSTRAINTS.md regions) are never hand-edited. `pixi run agents
   sync` is idempotent (second run reports zero writes).
2. `.codebuddy/` and `.qoder/` remain git-ignored (`.gitignore:108-109`), and
   `.opencode/agents/` is added to `.gitignore`; generated role files are
   untracked on every host.
3. No gate is weakened or removed. `scripts/check.sh --list` is the single leg
   census; `CONSTRAINTS.md` is regenerated from it; every new gate is wired
   into the body + `--list` + `run-selftests.sh` and has a planted-red
   self-test in the same batch (the read-only `report-2d.sh` uses its
   injected-failure fixture instead).
4. `.opencode/opencode.json` carries no deprecated top-level keys (`plugin`,
   `enabled_providers`, `tail_turns`, direct `mcp.<name>.enabled`); `mcp` is
   `{servers: {...disabled}}`; `policies`/`permissions` are ordered arrays
   with `resource`/`effect`; `references` is a named map; every command has
   `template` and one `agent`; the default model resolves in `opencode models`.
5. Role cards keep seven frontmatter keys, `My acceptance:` and `## Forbidden`;
   referenced skills resolve; tools use allowed semantic verbs; read-only roles
   render `edit`/`shell` deny on OpenCode and tools-stripped writable form on
   Qoder; OpenCode/Qoder omit `model: inherit`; role count <= 7 and team
   members <= 4.
6. Memory is append-only: no historical entry deleted or rewritten; index
   blocks are mechanical; `status.md` is a living snapshot under 8,000 bytes;
   the edit-safety split keeps every constraint reachable (23 numbered
   headings, number-to-section index, `rule-ref-lint` green).
7. `lsp` stays unchanged until the Open Item verification is settled; no
   unproven claim that v2 drops language servers is treated as fact.
8. All artifacts remain English (C1); no circled numerals or classical option
   numerals (C4); commit shape is C3 (`type(scope): subject` <= 60, body
   bullets ` - ` <= 100 chars).

## 10. Rollback summary

| Batch | Revert set | Re-sync / check | Runtime impact |
|---|---|---|---|
| Batch 1 | `.opencode/opencode.json`, `scripts/mcp-links.py`, `scripts/agents/agent-targets.json`, `scripts/tests/test_agent_config.py`, remove `scripts/tests/test_opencode_v2.py`, `docs/codegraph-bootstrap.md`, `.opencode/init-mcp-codegraph.sh/.bat` (restore), `.gitignore`, `.agents/AGENTS.md`, `.agents/memorys/conventions.md`, `.opencode/agent-model-tiers.md`, `SKILL.md`, `.agents/skills/brainstorming/SKILL.md` if touched | `pixi run agents sync`; `pixi run gate-agents` | config only; next session reloads previous config |
| Batch 2 | `agents-render.py`, `agent-links.py` LAYERS entry, target entries incl qoder, `.gitignore`, `agent-lint.py`, `check-quotas.py`, `build-ci.md`, team/routing/quota edits, `.agents/AGENTS.md`, root `AGENTS.md`, `.agents/skills/repo-audit/SKILL.md`, `docs/env.md`, `.agents/rules/README.md`, `commands`, `test_agents_render.py`, `test_agents_cli.py`, `check.sh`/`run-selftests.sh`/`CONSTRAINTS.md` wiring | `pixi run agents sync`; delete ignored agent dirs; `pixi run gate-agents` | none; generated host files are ignored |
| Batch 3 | edit-safety pair, `.agents/AGENTS.md`/root `AGENTS.md`/lesson-memory/rules README/`.agents/shell/docs-convention.md`/agent-targets description, `status.md`, new status/index gate scripts and `check.sh`/`run-selftests.sh`/`CONSTRAINTS.md` wiring; preserve appended `history-archive.md` entries | `pixi run agents sync`; `gate-agents`; `check-doc-refs` | none; memory text only |
| Batch 4 | new gate scripts and `scripts/tests/test_report_2d.py`, `check.sh` body + `--list` entries (incl. three guard labels), `run-selftests.sh` entries, `gate-mcp.py` pin check, `mcp-cli.py` helper, `check-manifest.py`, `report-2d.sh`, `.agents/rules/common/constraints.md` if touched, `status.md` paragraph; leave the sibling plan's append-only note in place (add a superseding note on rollback) | `pixi run agents sync`; `run-selftests.sh`; `check.sh` | none |

## 11. Open items

- [ ] **LSP v2 behavior** (owner: `agent-infra`): keep `.opencode/opencode.json:72`
  `"lsp": true`; run a reproducible v2.5.1 probe (Rust type-error file, inspect
  session behavior/log and whether diagnostics differ from plain file reading);
  only then decide whether to keep/remove. Evidence so far: schema accepts
  `lsp`; official latest `/docs/lsp/` redirects to `/v1/docs/lsp/`; v2.4.2 log
  has no LSP lines; binary strings mention rust-analyzer/typescript-language-server.
- [ ] **Brainstorming skill port** (owner: `agent-infra`): the `superpowers`
  plugin is NOT installed (v2 revision); local `.agents/skills/brainstorming`
  already exists (vendored from OpenDIADS @ 3143a58; mechanism from
  obra/superpowers, MIT, trimmed for ModuKit). Verify parity against the
  OpenDIADS @ 3143a58 baseline (or a recorded upstream SHA), prose/mechanism
  only, port any missing brainstorming-related pieces, and update `SKILL.md`'s
  stale "loaded through the `superpowers` plugin" preamble in Batch 1; do not
  port other superpowers skills.
- [ ] **PolyOrch config** (owner: maintainer/upstream per C2): its
  `.opencode/opencode.json` is still v1-shaped; not touched here; a separate
  decision/upstream flow is required.
- [ ] **Donor clone drift** (owner: maintainer): `.refinfo/MediaServo` has a
  dirty `PolyOrch` gitlink (` M PolyOrch`), so `pixi run refinfo-sync` would
  FAIL; donor evidence in this plan is bound to the local SHAs in section 1.
- [ ] **Audit persistence** (owner: `agent-infra`): add the 2026-12-16
  repo-audit paragraph (including refuted assumptions and dismissal list) to
  `status.md` in Batch 4 after the status budget is under 8,000 bytes.
- [ ] **GB-4 split** (owner: `agent-infra`): T4.4 closes only the MCP pin-gate
  half of `agent-governance-borrow` GB-4; the `modukit.sh mcp doctor` half
  remains open with `agent-infra` and is recorded in the sibling plan's
  append-only note in T4.7.

## 12. Acceptance table (definition of done)

| Batch | Command / evidence | Pass criterion |
|---|---|---|
| Batch 1 | `python3 -m json.tool .opencode/opencode.json`; raw JSON shape assertion for new keys/no legacy keys/mcp.servers.disabled; filtered `opencode debug config`; `opencode models`; `opencode mcp list`; `opencode plugin list`; fresh-log slice grep `failed to load plugin`; `grep -ni 'superpowers' SKILL.md`; `python3 scripts/agents/skill-lint.py`; `pixi run gate-agents` | v2 shapes present in source, no deprecated keys, model `new-api/flash`, 3 MCP connected + websearch disabled, no superpowers plugin, every retained plugin has a real VERSION and recorded real-call probe (or documented fallback), brainstorming skill local/registered with stale preamble removed (red observed pre-edit), zero fresh-log failed-to-load lines, existing+new generator tests green with planted red |
| Batch 2 | `opencode debug agents`; real read-only canary session (temp file + edit/shell denial); `pixi run agents sync` twice; `pixi run gate-agents`; `bash scripts/run-selftests.sh`; `bash scripts/check.sh --list`; `git check-ignore`; `git status --short` | 7 project roles loaded with expected permissions; read-only cannot write/shell; sync second run zero writes; quotas/lint/render tests green; new leg in `--list` and `CONSTRAINTS.md`; selftest wired; `.codebuddy/`, `.qoder/`, `.opencode/agents/` all ignored and no generated noise; docs matrix matches targets |
| Batch 3 | `wc -c .agents/memorys/status.md`; instructions byte sum from project-document parse; heading count across edit-safety pair; new status/memory-index self-tests; `bash scripts/check.sh --list`; `pixi run gate-agents` | status < 8000; instructions <= 74,956 bytes; 23 numbered headings preserved with index; index row count == headings; each new gate wired into `--list`/body/selftests/CONSTRAINTS and observed red then green; no history deletion |
| Batch 4 | `bash scripts/check.sh`; `bash scripts/check.sh --list`; `bash scripts/run-selftests.sh`; `python3 -m unittest discover -s scripts/tests -p 'test_report_2d.py'`; `bash scripts/check-memory.sh <base>..HEAD`; `bash scripts/check-doc-refs.sh`; `pixi run agents sync`; `git diff --check` | full gate green on a normal machine; every new gate leg in `--list`/body/CONSTRAINTS/selftests; `--list` census includes the three guard labels and every listed name resolves to an emitted label; reporter fixture runs in `gate-agents`; audit paragraph present; sibling plan has dated section + change-log line naming GB-4 doctor still open; no existing leg removed |
| Whole round | `git status --short`; C1/C4/C3 checks; no product surface changed | clean tree after commits; all governance invariants hold; product contracts/wire/bindings untouched |

## 13. Change log

- 2026-12-18: LSP v2 probe run and recorded (keep `lsp: true`; no LSP
  server/log/diagnostic observed on the headless path); see section 20.
- 2026-12-18: remaining agent-infra open items closed (GB-4 doctor half,
  audit persistence, brainstorming parity); LSP probe still open; see section 19.
- 2026-12-17: full-gate blocker resolved under adjudication A (`demo-ops-bridge`
  handshake read-buffer fix, `e2c38cd`); complete `scripts/check.sh` green
  (`ok=29 skip=1 fail=0`); see section 18.
- 2026-12-16 post-review adjudication: three code-review findings walked one
  by one with the maintainer (user-adjudicated one by one) — renderer prune
  scope upgraded to `.md`-only, Playwright permission name confirmed by canary,
  full `scripts/check.sh` rerun required before push; recorded in section 17.
- 2026-12-16 v4: Three-seat short re-review residuals folded (bounded send-back
  reached two rounds; no third panel round): T4.2 census/parity inventory and
  folder-collision self-test, T4.6 named fixture and runner, Batch 1/3/4
  rollback gaps and append-only sibling-note handling, T1.6 stale-token greps
  and conventions.md, T2.1/T2.6 Qoder probe note and role-count docs, T1.5
  exclusions, T2.2 disposable probe recipe, T4.5 canonical path, T4.7 sibling
  plan revision form, and section 1 anchor corrections.
- 2026-12-16 v3: Expert-panel review folded (maintainer instruction "revise,
  re-review"; in-place body revision explicitly authorized): P-H1..P-H7 and
  P-M1..P-M8 fixes applied to task tables, acceptance, rollback and invariants
  (existing test scope, raw-config checks, schema shapes, gate wiring,
  rollback completeness, rules-lint/parity, self-test fixtures, mode/command
  shapes, docs matrix, version-scope, GB-4 split, reproducibility notes).
- 2026-12-16 v2: Maintainer revision after the plan brief: default model is
  `new-api/flash` (supersedes decision 2's `new-api/max`); the `superpowers`
  plugin is not installed and only the brainstorming-related skill is ported
  locally (supersedes decision 3's trial install). Header, section 2 rows 2-3
  (with supersede note), section 5 T1.1/T1.4/T1.6, section 11, section 12
  Batch 1 row and section 14 updated.
- 2026-12-16 v1: Plan of record created. Eight adjudications walked one by one
  (A, A, A, C, A, A, A, A), including the maintainer constraint that
  `.codebuddy/` and `.qoder/` remain git-ignored. No execution started; each
  batch waits for its own explicit go word.

## 14. Revision v2 (2026-12-16)

Maintainer revision issued after the plan brief:

| Decision | v1 ruling | v2 ruling | Scope of change |
|---|---|---|---|
| 2 | A: `new-api/max` | **B: `new-api/flash`** | Default model in `.opencode/opencode.json`; `new-api/max` stays available for explicit heavy tasks |
| 3 | A: trial-install `superpowers` plugin (keep only if verified) | **A revised: do NOT install the `superpowers` plugin**; keep/upgrade `ponytail@5.3.3` and `context-mode@2.2.4`; remove `oh-my-openagent`; port/verify only the brainstorming-related skill locally | `.opencode/opencode.json` plugins; local `.agents/skills/brainstorming`; `SKILL.md` stale plugin preamble |

- The brainstorming-related skill is local: `.agents/skills/brainstorming`
  already exists (vendored from OpenDIADS @ 3143a58; mechanism from
  obra/superpowers, MIT, trimmed for ModuKit); its plan companions
  `writing-plans` and `executing-plans` are also local. Verify parity against
  the OpenDIADS @ 3143a58 baseline (or a recorded upstream SHA), prose/mechanism
  only; do not port any other superpowers skills.
- Unchanged: rulings 1, 4, 5, 6, 7, 8; the `.codebuddy/` + `.qoder/` git-ignore
  constraint; and the `.opencode/agents/` ignore addition in Batch 2.
- No execution started; each batch still waits for its own explicit go word.

## 15. Revision v3 (2026-12-16)

Four-seat expert-panel review of v2 returned approve-with-corrections from all
four seats (correctness, evidence/devil's advocate, config/host mechanics,
gates/acceptance). The maintainer instructed "revise, re-review"; this v3
folds the findings into the body and records the in-place revision explicitly
(v2 was already recorded in section 14 and the change log; no historical
ruling was silently rewritten). No adjudication was re-opened.

| Panel id | Fix landed in v3 |
|---|---|
| P-H1 | T1.3 now includes `scripts/tests/test_agent_config.py` in File(s)/rollback and updates its fixtures/assertions to `mcp.servers` + `disabled`; `_extra_guard_reasons` switches to `disabled` |
| P-H2 | T1.1/T1.2/Batch 1 acceptance assert the raw `.opencode/opencode.json` shape with a planted-legacy red (not merely host-normalised `debug config`); T1.4 requires `grep -ni 'superpowers' SKILL.md` empty (heading plus backticked sentence) and observed red before the edit; v4 keeps this revised check |
| P-H3 | T1.2/T2.5 spell out exact schema shapes: named `references` map, ordered `policies`/`permissions` arrays with `resource`/`effect`, `keep`/`buffer`, and each command's required `template` + single `agent` + `subagent` |
| P-H4 | T2.3/T3.2/T3.3/T4.x now name `scripts/check.sh` body + `--list`, `scripts/run-selftests.sh` entry and `CONSTRAINTS.md` regeneration in File(s)/Verification/acceptance |
| P-H5 | Batch 1-4 rollback lines and section 10 list every touched/deleted file; Batch 3 rollback preserves appended archive entries (append-only invariant) |
| P-H6 | T4.2 defines the existing-table parser (no donor markers required), separate `rules-lint` leg, explicit 12000-char description budget, and the documented `regen-fdset` -> `regen-diff` parity alias with a planted-deleted-leg red |
| P-H7 | T2.3 self-test uses a real skill (or scratch skill) and adds a separate ghost-skill red case so the clean fixture stays green |
| P-M1 | T1.4 adds the Node 22 vs `context-mode@2.2.4` engine probe with a compatible-version/removal fallback, a pinned brainstorming baseline (OpenDIADS @ 3143a58 or recorded upstream SHA; prose/mechanism-only scope), and fresh-log slice + named plugin probes |
| P-M2 | T1.5 adds `.gitignore:115` comment cleanup to File(s)/rollback, corrects the doc anchor to `:12,18,31`, and gives exact status command `pixi run mcp status` |
| P-M3 | T2.1/T2.2 define optional Qoder target fields, prune scope inside `.qoder/agents`, absent-dir SKIP, discovery-probe note, full three-host dialect matrix (including OpenCode `model: inherit` omission), named render tests and `test_agents_cli.py` fixture updates; T2.6 covers `docs/env.md` and role/rule listings |
| P-M4 | T3.1 fixes heading count to 23, keeps a number-to-section index, updates lesson-memory/root AGENTS/rules README/rule_descriptions, sets a <=15,000-byte core target and explicit heading check; duplicate gate naming removed |
| P-M5 | T4.1 uses dynamic counts/exclusions/orphan predicate; T4.3 names ModuKit's field mapping and `*.bak-*` exclusion; T4.4 preserves missing-package/env SKIP and adds non-probing `--self-test`; T4.6 cites repo-audit 2D assets and defines reporter fixture/exit behavior |
| P-M6 | T4.5 fixes manifest scope (Cargo workspace version, `cargo metadata --locked` members including `modukit-bundle-identity`, CLI version match; excludes `pixi.toml` `0.0.0` placeholder) |
| P-M7 | T4.7 records that T4.4 closes only GB-4's pin-gate half; `modukit.sh mcp doctor` remains open via an append-only note in the sibling plan |
| P-M8 | T1.2 adds reference-path resolution commands; T1.6 adds explicit stale-token greps; T2.4/T2.6 add behavioural doc greps; schema URL+sha256 recorded; `/tmp` probe is labelled disposable with the recipe in the tasks |
| Low | Evidence anchors corrected; no separate `HEARING.md` recorded in section 2; append-only revision history kept in sections 13-15 |

No execution started; each batch still waits for its own explicit go word.

## 16. Revision v4 (2026-12-16)

Three-seat short re-review of v3 returned approve-with-corrections from all
three seats (correctness+config, evidence, gates+acceptance); P-H1/P-H3/P-H7
were confirmed fixed, P-H2/P-H4/P-H5/P-H6 were partially fixed, and residual
MEDIUM/LOW items remained. Bounded send-back reached two rounds; this v4 folds
the residual findings into the body without opening a third panel round and
does not re-open any adjudication. (v2 and v3 remain recorded in sections 14
and 15; this in-place revision is explicitly logged in section 13.)

| Re-review residual | Fix landed in v4 |
|---|---|
| T4.2 parity/census | T4.2 adds the emitted-but-unlisted guard labels `lock-freshness`, `credential-filenames`, `leaks` to `scripts/check.sh --list` (regenerate `CONSTRAINTS.md`), keeps the `regen-fdset` -> `regen-diff` alias, requires every listed name to resolve to an emitted label with no remaining unlisted labels, and adds a planted folder-collision self-test case |
| T4.6 fixture wiring | T4.6 names `scripts/tests/test_report_2d.py` (run by `gate-agents` unittest discovery) and `REPORT_2D_ROOT` / gate-command override fixture; added to Batch 4 rollback and section 10 |
| P-H5 rollback gaps | Batch 3 rollback and section 10 add `.agents/shell/docs-convention.md`; Batch 4 rollback and section 10 add conditional `.agents/rules/common/constraints.md` restore and `scripts/tests/test_report_2d.py`; append-only sibling-plan note is preserved (a superseding note is added on rollback, never deletion); Batch 1 rollback/section 10 align the brainstorming path and add `.agents/memorys/conventions.md` |
| P-H2 grep | T1.4 now requires `grep -ni 'superpowers' SKILL.md` empty (heading plus backticked sentence) and observed red before the edit; Batch 1 acceptance row 12 updated to match |
| T1.6 stale greps | T1.6 adds `.agents/memorys/conventions.md`, catches `#8-#27` / `#8–#27`, uses a case-insensitive model-tiers grep and asserts exactly `new-api/flash` + `new-api/max`; section 1 anchors corrected |
| T1.5 verification | T1.5 `git grep` excludes memory, plans and PolyOrch; expects an empty result |
| T2.1/T2.6 role/host docs | T2.1 records Qoder probe status in `docs/env.md`; T2.6 updates `.agents/rules/common/agents.md:22` and root `AGENTS.md` optional probe-pending rule; T2.4/T2.6 add root `AGENTS.md:7` and `.agents/skills/repo-audit/SKILL.md:46` role-count updates and explicit greps |
| T2.2 probe recipe | Disposable `.opencode/agents/<role>.md` probe recipe recorded in T2.2; schema probe labelled disposable in section 1 |
| T4.5 path | Canonical path `scripts/agents/check-manifest.py`, leg `check-manifest` in `--list`/body/rollback/section 10 |
| T4.7 sibling plan | T4.7 requires a dated section plus a change-log line in `docs/plans/agent-governance-borrow/PLAN.md` (append-only convention), naming the `modukit.sh mcp doctor` half still open |
| Late re-review | Removed duplicated T4.3-T4.7 rows in the Batch 4 table (exactly one row per T4.1-T4.7); T4.2 parity parses `note "..."` labels statically from the `check.sh` body including fail-only labels `lock-freshness`/`leaks`; T2.4 role-count greps avoid table-escaped alternation; S2 probe wording matches T2.2 |

No execution started; each batch waits for its own explicit go word.

## 17. Post-review adjudication (2026-12-16)

Three findings from the pre-push code review were walked one by one with the
maintainer; all rulings were made 2026-12-16 (user-adjudicated one by one, no
decision deferred).

| # | Decision point | Ruling | Result |
|---|---|---|---|
| 1 | Renderer prune scope: whole agents dir vs `.md` role files | **B** | `agents-render.py` now prunes/flags only stale `.md` files; non-`.md` files in target agents dirs are preserved; render test covers `keep.txt` |
| 2 | Playwright code-execution permission name | **A** | live canary confirmed `local-playwright_browser_run_code_unsafe` is the real tool/action: calling it succeeds without the deny and is hidden/denied with the rule; render test asserts the deny |
| 3 | Full `scripts/check.sh` rerun before push | **A** | rerun performed with a 900 s timeout: `gate-i18n` now passes and the governance legs pass, but the full gate stays red on pre-existing `demo-ops-bridge` WebSocket advertisement timeout (also reproduced warm in standalone repeats, ~1/20). Deferred as a product-demo issue outside this governance round; full check green remains open (resolved 2026-12-17, see section 18) |

## 18. 2026-12-17 adjudication: full-gate blocker resolved

- **Adjudication 1** (user-adjudicated one by one, 2026-12-17, choice **A**):
  fix the pre-existing `demo-ops-bridge` flake before push, then rerun the
  complete check.
- **Root cause**: the demo WebSocket client kept the bytes left after the HTTP
  handshake response in `rest`, but `read_exact` only read from the socket.
  When the server's advertise frame arrived in the same TCP read as the
  handshake response, the frame header was read from `rest` and the extended
  length/payload from the wrong offset, so the client timed out mid-frame. The
  publisher then waited out its gate timeout and occasionally hit the host
  handshake timeout as well.
- **Fix**: `e2c38cd fix(demo): keep websocket frame bytes after handshake`
  carries the handshake remainder in one `rx_buf` consumed by every
  `read_exact` call (`scripts/demo-ops-bridge.sh`).
- **Evidence**: 50/50 repeated `scripts/demo-ops-bridge.sh` runs passed; full
  `bash scripts/check.sh` exited 0 with `check.sh: all green (ok=29 skip=1
  fail=0)` on 2026-12-17 (log `/tmp/opencode/check-full-final.txt`, untracked).
- **Open item**: push is the maintainer's explicit decision; no push was
  performed by this round.


## 19. 2026-12-18 - remaining agent-infra open items

- **GB-4 doctor half (closed)**: `modukit.sh mcp doctor` landed in
  `scripts/agents/mcp-cli.py` with tests in `scripts/tests/test_mcp_doctor.py`;
  evidence in `docs/plans/agent-governance-borrow/PLAN.md` section 11.
- **Audit persistence (closed)**: the 2026-12-16 repo-audit paragraph is
  present in `.agents/memorys/status.md` Repo Audit (verified 2026-12-18).
- **Brainstorming skill port (closed)**: compared
  `.agents/skills/brainstorming/SKILL.md` against the OpenDIADS @ `3143a58`
  baseline; the ModuKit skill keeps the discovery, approach-choice and
  hard-gate mechanisms, with donor-only dialogue scripts, UI mockup rounds,
  separate `DESIGN.md` and mandatory builder round recorded as non-goals; the
  stale superpowers preamble is absent. No port needed.
- **LSP v2 behavior**: still pending (reproducible v2.5.1 probe not run in
  this pass); `lsp: true` stays unchanged until the probe settles it.


## 20. 2026-12-18 - LSP v2 probe result

- Reproducible probe on the repo config (`lsp: true`, v2.5.1): a throwaway
  `out/lsp-probe/src/main.rs` carried a Rust type error
  (`let x: i32 = "oops";`). Ran `opencode run --standalone --auto
  --log-level debug --print-logs --model new-api/flash --agent build --format
  json "Read ..."` and captured the JSON stream plus debug log.
- Result: exit 0; the JSON stream shows a plain `read` tool call on the file
  path followed by the text `E0308` from reasoning. The 154-line debug log has
  zero matches for `lsp`, `language`, `rust-analyzer` or `diagnostic` (only
  MCP server startup lines). No LSP server spawn, log line or diagnostic
  injection was observed on this path.
- Decision (agent-infra open item): keep `"lsp": true`. Schema still accepts
  the key, this probe covers the headless `opencode run --standalone` path,
  and removing a schema-valid key on a no-observation result is not warranted.
  Interactive/TUI LSP behavior remains unobserved; this is not a claim that
  v2 drops language servers. The section 9.7 invariant stays satisfied.
