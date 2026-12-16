# CodeGraph Bootstrap — Live Wiring

**Status**: CURRENT (reconciled 2026-12-16 with the live MCP wiring).
**Scope**: how the `local-codegraph` MCP server is pinned, launched and checked.

## 1. Live wiring

- `.opencode/opencode.json` (generated MCP section, single source `.agents/mcp.json`)
  declares `mcp.servers.local-codegraph.command = ["pixi", "run", "mcp-codegraph"]`.
- `pixi.toml` task `mcp-codegraph` runs:
  `node scripts/agents/mcp-serve.mjs --from scripts/agents/mcp-servers.json --name local-codegraph`.
- `scripts/agents/mcp-servers.json` is the single pin registry:
  `@colbymchenry/codegraph` version `1.6.7`, bin `codegraph`, args `serve --mcp`.
- `scripts/agents/mcp-serve.mjs` installs the pinned npm package once into the
  gitignored root `node_modules/` if absent and spawns the pinned bin. No
  floating `npx -y` is used.
- `scripts/agents/mcp-cli.py` is the lifecycle CLI (`pixi run mcp setup`,
  `pixi run mcp index`, `pixi run mcp sync`, `pixi run mcp status`). `status`
  prints pin and installed versions for all three local servers.

## 2. Checks

```bash
pixi run mcp status
opencode mcp list
python3 scripts/agents/mcp-cli.py status
```

`pixi run mcp status` reports the codegraph pin (`1.6.7`) and installed version
as `ok`. `opencode mcp list` shows `local-codegraph`, `local-playwright` and
`local-serena` connected and `websearch` disabled.

## 3. Ignored local state

`.gitignore` keeps the npm install (`node_modules/`, local `package.json` /
`package-lock.json` echoes), the project graph `.codegraph/`, and legacy
`.opencode/codegraph/` and `.opencode/bin/` directories out of git.

## 4. Retired launcher twins

The old shell and batch CodeGraph launcher twins under `.opencode/`
(hard-coded v1.6.2, not wired into the live config) were removed on 2026-12-16.
The live path is the pixi task + registry above, so there is one pin source and
one launcher.

## 5. Failure semantics

- Missing npm package: `mcp-serve.mjs` installs the pinned package into
  `node_modules/`; if installation fails the MCP server exits non-zero and the
  host marks it failed for that session.
- `mcp-cli.py status` is read-only and always exits 0; `pixi run mcp setup` is
  the explicit installer.
- `local-serena` spawns through the `serena` pixi environment; a missing pixi
  env is a SKIP in `gate-mcp`, not a red.
