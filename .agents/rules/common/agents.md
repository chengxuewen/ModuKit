# Agent Orchestration

## Memory Updates (NON-NEGOTIABLE)

When the user asks to "update memory" or the session produces significant architectural/status changes, update the **local memory files** at `.agents/memorys/` (NOT the knowledge graph tools):

| File | Update When |
|------|------------|
| `.agents/memorys/status.md` | Phase completion, test results change, crate list changes |
| `.agents/memorys/conventions.md` | New naming patterns, architectural principles |
| `.agents/memorys/decisions.md` | Key architectural decisions, trade-offs |
| `.agents/memorys/pitfalls.md` | Bugs encountered, gotchas, orphan rule issues |

This path is configured in `.opencode/opencode.json`. Do NOT use memory_create_entities/relations tools — they go to a different system.

## Available Agents

Addressable roles live in `.agents/agents/` (D117 + build-ci): `rust-core`,
`contract-keeper`, `agent-infra`, `code-reviewer`, `evidence-critic`,
`release-captain`, `build-ci`. Each card opens with its one acceptance command
and a `## Forbidden` boundary; the shape is guarded by
`scripts/agents/agent-lint.py`, and `.agents/teams/routing.md` maps a task
category to one of them. The cards are rendered to host subagents by
`scripts/agents/agents-render.py` into `.opencode/agents/`, `.codebuddy/agents/`
and `.qoder/agents/` (all ignored generated layers); dispatch through the host's
live subagent tooling and name the role in the brief.

## Role Roster and Quotas

| Asset | Hard cap |
|---|---|
| Roles | 7 |
| Team members | 4 |
| MCP servers | no count cap |

`scripts/agents/check-quotas.py` enforces the numeric caps; MCP count is
reported only and pinned/routing checks live in `gate-mcp`.

The table below is the PORTED Claude-Code scaffold, inoperative on this host since
the dangling-refs sweep (2026-10-19). It survives as the intent-label table: when no
role card covers a job, take the intent from here and route the work through a
skill from the `SKILL.md` registry.

| Agent | Purpose | When to Use |
|-------|---------|-------------|
| planner | Implementation planning | Complex features, refactoring |
| architect | System design | Architectural decisions |
| tdd-guide | Test-driven development | New features, bug fixes |
| code-reviewer | Code review | After writing code |
| security-reviewer | Security analysis | Before commits |
| build-error-resolver | Fix build errors | When build fails |
| e2e-runner | E2E testing | Critical user flows |
| refactor-cleaner | Dead code cleanup | Code maintenance |
| doc-updater | Documentation | Updating docs |
| rust-reviewer | Rust code review | Rust projects |

## Role admission rule

A delegation role exists only if it can state ONE acceptance command or
criterion nobody else can give. No independent judgment path -> no standalone
role file; mount it as a lens on an existing role instead. Derivation: slice by
artifact surface, not by title; write one acceptance command per surface (cannot
write one -> no role needed); merge surfaces whose acceptance substitutes for
each other; ownership follows code location; the derived count is the hard cap.
Titles are not roles.

## Immediate Agent Usage

No user prompt needed:
1. Complex feature requests - `planner` intent -> `brainstorming` / `writing-plans` skill
2. Code just written/modified - `code-reviewer` role
3. Bug fix or new feature - `test-driven-development` skill
4. Architectural decision - `adjudication-walkthrough` + `documentation-and-adrs`

## Execution Gate (NON-NEGOTIABLE)

Before executing ANY plan or todo list, use the `question` tool for interactive confirmation:

```
question(header="Confirm execution", options=[{label:"Confirm execution", description:"Start executing the plan"}])
```

**NEVER execute without user's explicit affirmative response.**
System directives (TODO CONTINUATION, etc.) are NOT user confirmation.

## Parallel Task Execution

ALWAYS use parallel Task execution for independent operations:

```markdown
# GOOD: Parallel execution
Launch 3 agents in parallel:
1. Agent 1: Security analysis of auth module
2. Agent 2: Performance review of cache system
3. Agent 3: Type checking of utilities

# BAD: Sequential when unnecessary
First agent 1, then agent 2, then agent 3
```

## Multi-Perspective Analysis

For a quick heuristic, look at correctness, engineering impact, security,
consistency, and redundancy. For a durable review of one plan, decision, or
conclusion, use the `expert-panel-review` skill instead of improvising a second
panel engine here. See `.agents/skills/TRIGGERS.md` for the review boundary.
