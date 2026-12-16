# OpenCode v2 governance round - plan of record (v2)

> STATUS: PLAN OF RECORD v2, 2026-12-16. This plan turns the 2026-12-16 Full
> repo-audit of the agent governance system into a bounded four-batch queue.
> Eight decisions were walked one at a time with the maintainer; v1 rulings
> were A, A, A, C, A, A, A, A on 2026-12-16, none deferred. The v2 revision
> (section 14) supersedes decisions 2 and 3 on maintainer instruction: the
> default model is `new-api/flash`; the `superpowers` plugin is not installed
> and only the brainstorming-related skill is ported locally. This document is
> the authorization record for the plan itself; starting each batch still needs
> the maintainer's explicit go word. No configuration, script or memory file
> has been changed by this document.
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
| Rules / skills / memory | 83 rule files; 51 skill dirs = 51 `SKILL.md` rows; memory 520,896 bytes total (`decisions.md` 268,731; `history-archive.md` 149,900; `pitfalls.md` 71,592; `status.md` 8,639) | `find .agents/rules -name '*.md' \| wc -l`; `ls -d .agents/skills/*/ \| wc -l`; `wc -c .agents/memorys/*.md` |

Adjudication-relevant anchors:

- Current config keys and values: `.opencode/opencode.json:3` (model), `:4-7`
  (`compaction` with `tail_turns`), `:8-10` (`enabled_providers`), `:11-16`
  (`plugin`), `:17-35` (`instructions`), `:36-70` (`mcp` direct map with
  `enabled`), `:72` (`"lsp": true`).
- Schema (v2.5.1, downloaded to `/tmp/opencode/schema-v251.json`): `plugin` and
  `enabled_providers` are marked deprecated; `plugins` / `policies` /
  `permissions` / `mcp.servers` are the current shapes; `Mcp.LocalConfigEncoded`
  has `disabled`, not `enabled`; `lsp` is still a valid `boolean | object`.
- Generator gaps: `scripts/mcp-links.py:182,194` emits `enabled`;
  `scripts/agents/agent-targets.json` has only opencode/project/codebuddy
  targets and no `agents` surface; `scripts/agents/agent-links.py:45-56` has
  no agent-render layer; `scripts/agents/agent-lint.py:30` checks seven
  frontmatter keys but not skill-name/tool validity or quotas.
- Memory and budget claims: `.agents/memorys/status.md:38` claims `< 8000` and
  pass while `wc -c .agents/memorys/status.md` = 8639; `grep -rn "8000"
  scripts/` finds no checker; `grep -l "memory-index" .agents/memorys/*.md`
  finds no index block.
- Instruction cost: `instructions` totals 89,956 bytes across 17 files;
  `.agents/rules/common/edit-safety.md` is 31,358 bytes (35%).
- Stale docs: `docs/codegraph-bootstrap.md:6,18,31` describes
  `.opencode/init-mcp-codegraph.sh/.bat` as the launcher while
  `.opencode/opencode.json:40-44` uses `pixi run mcp-codegraph`;
  `.opencode/init-mcp-codegraph.sh:17` pins v1.6.2 while
  `scripts/agents/mcp-servers.json` pins 1.6.7; `.agents/AGENTS.md:15` says
  `C0-C5` while conventions has `C0-C6`; `:21,35` cite `#1-#27` while
  `edit-safety.md` has numbered sections `8` through `30` (24 headings);
  `.opencode/agent-model-tiers.md` describes five tiers and provider aliases
  that do not match the two available models.
- Host layer claim vs reality: `AGENTS.md:103-105` says `.codebuddy/`,
  `.qoder/`, `.trae/`, `.claude/`, `.cursor/` are generated host layers, but
  `scripts/agents/agent-targets.json` has only opencode/project/codebuddy;
  `.qoder/` is an ignored stale directory (`git check-ignore` matches
  `.gitignore:109`). `.codebuddy/` is already ignored at `.gitignore:108`.

Donor SHAs (local checkouts; MediaServo's `PolyOrch` gitlink is known dirty, so
`pixi run refinfo-sync` would FAIL; no donor file was modified):

| Donor | SHA | Relevant mechanism anchor |
|---|---|---|
| remote_control_host_computer | `e4850757587e9fc27b37dff57f8c17592e365549` | downstream multi-project reference; `scripts/agent-targets.json` + `skills-targets.json`; no roles/teams; Qt and Change-Id are donor-specific |
| OpenDIADS | `cc0d8f9915dd92704e99ef5603d433b933cbdb9c` | `.agents/agents/build-ci.md`; `.agents/teams/delivery-review.md` scenario mounts; `.opencode/opencode.json` v2 shape; `scripts/agents/check-manifest.py`; `scripts/agents/test_agents.py` |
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
rewritten; see section 14.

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
  `.opencode/agent-model-tiers.md`, `.agents/AGENTS.md`, root `AGENTS.md`
  host-layer paragraph, `docs/plans/README.md`).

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
| S2 role rendering to three hosts | pending (Batch 2) | `agent-targets.json` no `agents`; `agent-links.py:45-56`; `opencode debug agents` only 7 builtin; official `/docs/agents/` `.opencode/agents/*.md`; `/tmp/opencode/v6probe` verified |
| S3 `build-ci`, routing, team mounts, quotas | pending (Batch 2) | `.agents/agents/` 6 roles; `.agents/teams/routing.md` no Build/CI; `delivery-review.md` 2 fixed members; no quota table |
| S4 edit-safety split, status budget, memory index | pending (Batch 3) | `wc -c .agents/memorys/*.md`; `edit-safety.md` 31,358 B; `status.md` 8,639 B vs `:38` claim; no memory index |
| S5 gate coverage holes | pending (Batch 4) | no `bash -n`/`ast.parse`/orphan gate; no rules-lint, generated-tracked, pin, manifest, `--list` parity, report-2d |
| S6 stale docs and host-layer wording | pending (Batch 1-2) | `docs/codegraph-bootstrap.md:6,18`; `.opencode/agent-model-tiers.md`; `.agents/AGENTS.md:15,21,35`; `AGENTS.md:103-105` |
| S7 LSP behavior | pending verification (Open Item) | `.opencode/opencode.json:72`; v2.5.1 schema keeps `lsp`; `/docs/lsp/` 302 to `/v1/docs/lsp/`; no v2 LSP log evidence |
| S8 audit persistence in `status.md` | pending (Batch 4) | Repo-audit 3C paragraph not yet written; `status.md` is over its 8,000-byte budget until Batch 3 |

## 5. Batch 1 - OpenCode v2 config, plugins, stale docs

Batch goal: make the live host config v2-native and truthful without changing
product behavior; every retained plugin has a real-call observation.

| # | Task | File(s) | Verify |
|---|---|---|---|
| T1.1 | Change default model to `new-api/flash` (v2 revision) | `.opencode/opencode.json` | `opencode models` includes it; `opencode run` works; `opencode debug config` project model is `new-api/flash` |
| T1.2 | Convert hand-maintained keys to v2 shape: `plugins` (replaces `plugin`), `policies` (`provider.use` deny `*` + allow `new-api`; `skill.use`/`mcp.use`/`plugin.use` allow), `permissions` (`subagent` allow; `external_directory` ask), `watcher.ignore` (`**/__pycache__/**`, `**/node_modules/**`, `**/target/**`, `**/.pixi/**`, `**/.git/**`), `references` (`../.agents/memorys`, `../.agents/rules`), `skills` (`[".agents/skills"]`), `default_agent` (`"build"`), `compaction` (`auto: true`, `keep: {tokens: 15000}`, `buffer: "15%"`) | `.opencode/opencode.json` | `opencode debug config` shows all keys with no `plugin`/`enabled_providers`/`tail_turns`; `opencode mcp list` unchanged 3 connected + websearch disabled; `opencode debug config` references paths resolve |
| T1.3 | Update generator to v2 MCP shape: emit `mcp.servers` and `disabled` (inverse of source `enabled`), update `opencode_extra_mcp` (`websearch` uses `disabled: true`), keep full-object rewrite and leak guard; add tests | `scripts/mcp-links.py`, `scripts/agents/agent-targets.json`, `scripts/tests/test_opencode_v2.py` | planted old `mcp.<name>.enabled` / missing `servers` red; `pixi run gate-agents` green; second `pixi run agent-sync` writes nothing; `opencode debug config` shows `mcp.servers.*.disabled` |
| T1.4 | Plugin cleanup per adjudication 3 (v2): keep/upgrade `@dietrichgebert/ponytail@5.3.3`, `context-mode@2.2.4`; remove `oh-my-openagent`; remove `superpowers` from config with no plugin install. Brainstorming-related skills stay local: `.agents/skills/brainstorming` already exists (vendored from OpenDIADS @ 3143a58; mechanism from obra/superpowers, MIT, trimmed for ModuKit); verify parity against upstream `skills/brainstorming`, port only missing brainstorming-related pieces, and do not port other superpowers skills. Update the stale `SKILL.md` "## Superpowers" preamble that claims plugin-loaded skills. | `.opencode/opencode.json`, `.agents/skills/brainstorming/SKILL.md` (only if parity needs it), `SKILL.md` | `opencode plugin list` gives a real VERSION for each retained plugin and no `superpowers` entry; a fresh session log has zero `failed to load plugin`; at least one real behavior observation per retained plugin; `python3 scripts/agents/skill-lint.py` green; `grep -n "loaded through the superpowers plugin" SKILL.md` empty; `brainstorming` remains in the SKILL.md registry |
| T1.5 | Reconcile CodeGraph docs with live wiring (`pixi run mcp-codegraph` -> `scripts/agents/mcp-serve.mjs` + `scripts/agents/mcp-servers.json`); retire the un-wired `.opencode/init-mcp-codegraph.sh` / `.bat` twins whose v1.6.2 pin conflicts with registry 1.6.7; update references | `docs/codegraph-bootstrap.md`, `.opencode/init-mcp-codegraph.sh`, `.opencode/init-mcp-codegraph.bat` | `git grep -n init-mcp-codegraph` has no current-wiring claims outside memory/history; `gate-docs` green; `mcp-cli status` still 3/3 ok |
| T1.6 | Correct stale governance doc claims: conventions range `C0-C6`; edit-safety heading range (see Batch 3 split; at minimum do not claim `#1-#27`); update `.opencode/agent-model-tiers.md` to the verified two-model reality (`new-api/flash` default; `new-api/max` available for heavy tasks; remove unverified five-tier/provider claims) | `.agents/AGENTS.md`, `.opencode/agent-model-tiers.md` | `grep -n "C0-C5" .agents/AGENTS.md` empty; model tiers file names only available models; `gate-i18n` green |

Batch 1 acceptance:

- `opencode debug config` shows the v2 keys and no deprecated top-level keys
  (`plugin`, `enabled_providers`); `compaction` carries `keep.tokens` and
  `buffer`, not `tail_turns`.
- `opencode run` uses `new-api/flash`; `opencode mcp list` keeps 3 connected + websearch disabled.
- `superpowers` is not installed; each retained plugin has a real version and
  real-call observation; the brainstorming skill is local, registered, and the
  stale plugin-loaded preamble is removed from `SKILL.md`.
- New tests pass in `pixi run gate-agents`; every new check has a planted-red
  observation first (C0). `pixi run agents sync` is idempotent.
- No product code, contract, binding or wire file changes.

Batch 1 rollback: restore `.opencode/opencode.json`, `scripts/mcp-links.py`,
`scripts/agents/agent-targets.json`, `SKILL.md`, any brainstorming skill file
touched, and remove `scripts/tests/test_opencode_v2.py`; run `pixi run agents
sync`; run `pixi run gate-agents`; no runtime state.

## 6. Batch 2 - role host rendering, build-ci, teams, quotas, commands

Batch goal: turn role cards into host-readable subagents in three hosts, close
the build/CI owner gap, and make team composition explicit and bounded.

| # | Task | File(s) | Verify |
|---|---|---|---|
| T2.1 | Add modular `agents-render` layer: parse `.agents/agents/*.md`, render per host, prune stale files, register in `agent-links.py` LAYERS; targets: opencode (`agents_target: .opencode/agents`), codebuddy (`agents_target: .codebuddy/agents`), qoder (add/enable target with `agents_target: .qoder/agents`) | `scripts/agents/agents-render.py`, `scripts/agents/agent-links.py`, `scripts/agents/agent-targets.json`, `.gitignore` | `pixi run agents sync` creates all three dirs; second run 0 writes; stale role file removed on sync; `.gitignore` now ignores `.opencode/agents/`; `.codebuddy/` and `.qoder/` remain ignored (`git check-ignore` hits) |
| T2.2 | Renderer dialects: opencode v2 frontmatter (`description`, `mode`, `permissions`: allow `*`; read-only roles deny `edit` and `shell`; never emit v1 `tools`/`name`); codebuddy fields (`name`, `description`, `tools` mapped, `skills`, `model`); qoder dialect (read-only emits tools; writable omits tools; do not emit `model: inherit`) | `scripts/agents/agents-render.py`, new tests | fixture tests assert all three dialects; planted read-only role must produce deny rules on opencode; `opencode debug agents` shows all project roles |
| T2.3 | Extend `agent-lint.py` (skills resolve to `.agents/skills/<name>/SKILL.md`; tools verbs in allowed semantic set; mode allowed values; keep acceptance/Forbidden checks) and add `check-quotas.py` with a fixed quota table (roles hard cap 7, team member cap 4, MCP no count cap); wire quota check into gates with self-test | `scripts/agents/agent-lint.py`, `scripts/agents/check-quotas.py`, `.agents/rules/common/agents.md` | planted ghost skill/tool red; quota over cap red; clean tree green; `run-selftests.sh` extended |
| T2.4 | Add `build-ci` role (pixi.toml/CMakeLists/cmake/.github/workflows/non-agent scripts owner; one acceptance command); add Build/CI category to routing; add scenario mounts and discipline to `delivery-review.md` (and keep teams as orchestration intent) | `.agents/agents/build-ci.md`, `.agents/teams/routing.md`, `.agents/teams/delivery-review.md` | `agent-lint` green with 7 roles; routing mentions every role; `build-ci` has `My acceptance:` and `## Forbidden`; quota gate reports 7/7 roles, team members <= 4 |
| T2.5 | Add `commands` block after roles are mounted (`review` -> `code-reviewer`, `audit` -> `agent-infra`, `lesson` -> `agent-infra`, `docs` -> `code-reviewer`/`agent-infra`, `secure` -> `code-reviewer`; <= 8 entries) | `.opencode/opencode.json` | `opencode debug config` shows `commands`; each command's `agent` is a mounted role; no duplicate command names |
| T2.6 | Update role/team and host-layer documentation statements: `.agents/AGENTS.md` roles section now says roles render to host agents; root `AGENTS.md:103-105` lists actual configured host targets and generated-ignored paths | `.agents/AGENTS.md`, `AGENTS.md` | `grep -n "NOT a generated host layer" .agents/AGENTS.md` empty; host paragraphs match `agent-targets.json` |

Batch 2 acceptance:

- `opencode debug agents` lists 7 project roles with expected permissions;
  a real session using a read-only role cannot write or run shell (canary
  probe), and a writable role keeps write/shell.
- `pixi run agents sync` is idempotent; generated agent dirs are ignored
  (`.codebuddy/`, `.qoder/`, `.opencode/agents/`); `git status --short` clean.
- `gate-agents`, `agent-lint`, quota self-test, render tests and
  `run-selftests.sh` green; every new gate observed red on a planted defect.
- `opencode debug config` shows commands; `build-ci` and routing are covered.

Batch 2 rollback: remove `agents-render.py`, its LAYERS entry, target agent
entries, `.agents/agents/build-ci.md`, team/routing/quota edits, `commands`
block and test files; run `pixi run agents sync`; delete ignored generated
agent dirs; no runtime state.

## 7. Batch 3 - instruction cost, status budget, memory index

Batch goal: lower per-turn injected bytes without dropping a rule, and replace
the status false-green plus unindexed ledgers with checked invariants.

| # | Task | File(s) | Verify |
|---|---|---|---|
| T3.1 | Split `edit-safety.md` into always-on core rules/tables and on-demand case history (`edit-safety-cases.md`), keeping every numbered constraint; core links to cases; update `.agents/AGENTS.md` heading range references | `.agents/rules/common/edit-safety.md`, `.agents/rules/common/edit-safety-cases.md`, `.agents/AGENTS.md` | all numbered sections still exist across the pair; core bytes materially lower; `rule-ref-lint` and `gate-rules` green; `instructions[]` still lists the core path only |
| T3.2 | Slim `.agents/memorys/status.md` below 8,000 bytes by moving historical narrative to `history-archive.md` (append-only; leave a pointer); fix the `:38` claim; add a status-size gate script with self-test | `.agents/memorys/status.md`, `.agents/memorys/history-archive.md`, new `scripts/check-status-size.sh` | `wc -c .agents/memorys/status.md` < 8000; planted 9000-byte fixture red, clean green; status row no longer claims an unchecked pass |
| T3.3 | Add memory-index blocks to >100 KiB ledgers (`decisions.md` 268,731 B; `history-archive.md` 149,900 B; `pitfalls.md` 71,592 B stays below threshold) with one row per `## ` heading; add `check-memory-index.py` gate + self-test | `.agents/memorys/decisions.md`, `.agents/memorys/history-archive.md`, new `scripts/agents/check-memory-index.py` | index row count == `## ` heading count; planted stale index red; history entries not deleted/rewritten; gate green |
| T3.4 | Update `.agents/AGENTS.md` and any short pointers for the new edit-safety split, memory index policy, and status budget | `.agents/AGENTS.md`, `.agents/shell/docs-convention.md` if needed | doc refs resolve; `gate-i18n` green |

Batch 3 acceptance:

- `wc -c .agents/memorys/status.md` < 8000, enforced by a failing gate on a
  planted over-budget file.
- `instructions[]` total bytes drop measurably (from 89,956) while all
  rule constraints remain reachable; `rule-ref-lint` green.
- Both >100 KiB ledgers carry valid index blocks; memory-index gate green with
  a planted stale index observed red.
- Memory content is append-only: no historical entry deleted or rewritten.

Batch 3 rollback: restore the affected `.agents/` files and remove the two new
gate scripts/tasks; sync generated layers; `gate-agents` and `check-doc-refs`
green again.

## 8. Batch 4 - gate coverage and audit persistence

Batch goal: make every previously uncovered mechanical surface a standing gate
with a planted-red self-test, and record the audit where the skill requires.

| # | Task | File(s) | Verify |
|---|---|---|---|
| T4.1 | Add scripts-domain gate: `bash -n` for every `scripts/**/*.sh`, `ast.parse` for every `scripts/**/*.py`, orphan basename WARN-only | `scripts/agents/scripts-lint.py`, `scripts/check.sh`, `scripts/run-selftests.sh` | current 61 sh + 25 py green; planted syntax error red; listed in `--list` and regenerated `CONSTRAINTS.md` |
| T4.2 | Add rules gate: always-on annex parses with 1..5 sequential rows; layer-2 description budget/collision checks; `check.sh --list` names all appear in executed body (parity) | `scripts/agents/rules-lint.py` (or fold into `gate-rules`), `scripts/check.sh` | planted broken annex / missing budget / missing leg name red; clean tree green |
| T4.3 | Add generated-tracked invariant: derive projection paths from targets and require tracked XOR ignored | `scripts/agents/check-generated-tracked.py` | current projections green; planted tracked+ignored and neither red |
| T4.4 | Add MCP pin comparison to `gate-mcp` using the shared `mcp-cli` helper: registry pin == installed version; report mismatches red | `scripts/gate-mcp.py` (or shared helper) | planted wrong pin red; current three pins green |
| T4.5 | Add workspace version single-source check: root `[workspace.package] version` present, every crate uses `version.workspace = true`, no crate-local version literal; `pixi run modukit version` matches | `scripts/check-manifest.py` or equivalent | planted crate version literal red; clean green; matches `Cargo.toml` and CLI output |
| T4.6 | Add `report-2d.sh` one-click mechanical evidence table for the eight governance assets (judgment column stays template) | `scripts/agents/report-2d.sh` | output lists all eight assets with PASS/FAIL; exits non-zero on a failing gate |
| T4.7 | Write the 2026-12-16 audit persistence paragraph into `.agents/memorys/status.md` Repo Audit (after Batch 3 slimming keeps it under budget), including the dismissed/refuted claims and this plan reference; record overlap with `agent-governance-borrow` GB-4 (implemented once here) | `.agents/memorys/status.md` | status remains <8000 bytes; numbering/doc-refs/gate-agents green; paragraph present |

Batch 4 acceptance:

- Every new gate is in `scripts/check.sh --list`, `CONSTRAINTS.md` regenerated
  by `pixi run agents sync`, and `scripts/run-selftests.sh` includes its
  `--self-test`; each new gate has a recorded planted-red observation.
- `bash scripts/check.sh` is green on a normal (non-sandboxed) machine; no
  existing gate was removed or weakened.
- `bash scripts/check-memory.sh <range>` passes for the closing range; audit
  paragraph present in `status.md`.

Batch 4 rollback: remove the new gate scripts, their `--list` entries,
selftest entries and test fixtures; regenerate `CONSTRAINTS.md` with
`pixi run agents sync`; revert the status paragraph; run the targeted gates.

## 9. Semantic invariants (must hold after every batch)

1. `.agents/` is the single source; generated layers (`.opencode/opencode.json`
   `mcp{}` section, `.codebuddy/`, `.qoder/`, `.opencode/agents/`, AGENTS.md /
   SKILL.md / CONSTRAINTS.md regions) are never hand-edited. `pixi run agents
   sync` is idempotent (second run reports zero writes).
2. `.codebuddy/` and `.qoder/` remain git-ignored (`.gitignore:108-109`), and
   `.opencode/agents/` is added to `.gitignore`; generated role files are
   untracked on every host.
3. No gate is weakened or removed. `scripts/check.sh --list` is the single leg
   census; `CONSTRAINTS.md` is regenerated from it; every new gate has a
   planted-red self-test in `scripts/run-selftests.sh` (C0).
4. `.opencode/opencode.json` carries no deprecated top-level keys (`plugin`,
   `enabled_providers`, `tail_turns`, direct `mcp.<name>.enabled`); `mcp` is
   `{servers: {...disabled}}`; the default model resolves in `opencode models`.
5. Role cards keep seven frontmatter keys, `My acceptance:` and `## Forbidden`;
   referenced skills resolve; tools use allowed semantic verbs; read-only roles
   render `edit`/`shell` deny on OpenCode and tools-stripped writable form on
   Qoder; role count <= 7 and team members <= 4.
6. Memory is append-only: no historical entry deleted or rewritten; index
   blocks are mechanical; `status.md` is a living snapshot under 8,000 bytes;
   the edit-safety split keeps every constraint reachable (`rule-ref-lint`).
7. `lsp` stays unchanged until the Open Item verification is settled; no
   unproven claim that v2 drops language servers is treated as fact.
8. All artifacts remain English (C1); no circled numerals or classical option
   numerals (C4); commit shape is C3 (`type(scope): subject` <= 60, body
   bullets ` - ` <= 100 chars).

## 10. Rollback summary

| Batch | Revert set | Re-sync / check | Runtime impact |
|---|---|---|---|
| Batch 1 | `.opencode/opencode.json`, `scripts/mcp-links.py`, `scripts/agents/agent-targets.json`, `scripts/tests/test_opencode_v2.py`, stale docs touched | `pixi run agents sync`; `pixi run gate-agents` | config only; next session reloads previous config |
| Batch 2 | `agents-render.py`, `agent-links.py` LAYERS entry, target agent entries, `build-ci.md`, team/routing/quota edits, `commands`, tests | `pixi run agents sync`; delete ignored agent dirs; `pixi run gate-agents` | none; generated host files are ignored |
| Batch 3 | affected `.agents/` files (edit-safety pair, status, history archive, decisions index, agents hub) and new gate scripts | `pixi run agents sync`; `gate-agents`; `check-doc-refs` | none; memory text only |
| Batch 4 | new gate scripts, `--list` entries, selftest entries, status paragraph | `pixi run agents sync`; `bash scripts/run-selftests.sh`; `bash scripts/check.sh` | none |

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
  obra/superpowers, MIT, trimmed for ModuKit). Verify parity against upstream
  `skills/brainstorming` only, port any missing brainstorming-related pieces,
  and update `SKILL.md`'s stale "loaded through the superpowers plugin"
  preamble in Batch 1; do not port other superpowers skills.
- [ ] **PolyOrch config** (owner: maintainer/upstream per C2): its
  `.opencode/opencode.json` is still v1-shaped; not touched here; a separate
  decision/upstream flow is required.
- [ ] **Donor clone drift** (owner: maintainer): `.refinfo/MediaServo` has a
  dirty `PolyOrch` gitlink (` M PolyOrch`), so `pixi run refinfo-sync` would
  FAIL; donor evidence in this plan is bound to the local SHAs in section 1.
- [ ] **Audit persistence** (owner: `agent-infra`): add the 2026-12-16
  repo-audit paragraph (including refuted assumptions and dismissal list) to
  `status.md` in Batch 4 after the status budget is under 8,000 bytes.
- [ ] **Overlap with `agent-governance-borrow` GB-4** (owner: `agent-infra`):
  the MCP pin gate is implemented once in Batch 4; record the cross-reference
  in the Batch 4 commit so a future session does not build it twice.

## 12. Acceptance table (definition of done)

| Batch | Command / evidence | Pass criterion |
|---|---|---|
| Batch 1 | `opencode debug config`; `opencode models`; `opencode mcp list`; `opencode plugin list`; fresh log grep `failed to load plugin`; `python3 scripts/agents/skill-lint.py`; `grep -n "loaded through the superpowers plugin" SKILL.md`; `pixi run gate-agents` | v2 keys present, no deprecated keys, model `new-api/flash`, 3 MCP connected + websearch disabled, no superpowers plugin, every retained plugin has a real VERSION and real-call observation, brainstorming skill local/registered with stale preamble removed, zero failed-to-load lines, generator tests green with planted red |
| Batch 2 | `opencode debug agents`; real read-only canary session; `pixi run agents sync` twice; `pixi run gate-agents`; `bash scripts/run-selftests.sh`; `git status --short` | 7 project roles loaded with expected permissions; read-only cannot write/shell; sync second run zero writes; quotas/lint/render tests green; `.codebuddy/`, `.qoder/`, `.opencode/agents/` all ignored and no generated noise |
| Batch 3 | `wc -c .agents/memorys/status.md`; byte sum of `instructions[]`; new status/memory-index self-tests; `gate-agents` | status < 8000; instructions bytes reduced; index row count == headings; each new gate observed red then green; no history deletion |
| Batch 4 | `bash scripts/check.sh`; `bash scripts/check.sh --list`; `bash scripts/run-selftests.sh`; `bash scripts/check-memory.sh <base>..HEAD`; `bash scripts/check-doc-refs.sh`; `git diff --check` | full gate green on a normal machine; new legs in `--list` and `CONSTRAINTS.md`; selftests extended; audit paragraph present; no existing leg removed |
| Whole round | `git status --short`; C1/C4/C3 checks; no product surface changed | clean tree after commits; all governance invariants hold; product contracts/wire/bindings untouched |

## 13. Change log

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
  upstream `skills/brainstorming` and port only missing brainstorming-related
  pieces; do not port any other superpowers skills.
- Unchanged: rulings 1, 4, 5, 6, 7, 8; the `.codebuddy/` + `.qoder/` git-ignore
  constraint; and the `.opencode/agents/` ignore addition in Batch 2.
- No execution started; each batch still waits for its own explicit go word.
