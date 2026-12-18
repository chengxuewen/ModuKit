# ModuKit environment guide

Operational companion to `AGENTS.md`: how the environments are laid out, which
entry point to use, and how the gates fit together. The authoritative task names
are in `pixi.toml`; this file explains the intended use.

## Three steps on a new machine

```bash
bash bootstrap.sh      # first run only: pixi envs + git hooks (idempotent)
source pixi.sh         # daily shell activation
./modukit.sh -h        # task list; `pixi run <task>` is always equivalent
```

## Entry points

| File | Role |
|---|---|
| `bootstrap.sh` / `.bat` | One-time provisioning; idempotent; installs the git hooks (`core.hooksPath=scripts/hooks`). |
| `pixi.sh` / `.ps1` / `.bat` | Shell activation of the `default` environment. |
| `modukit.sh` / `.bat` | Pure passthrough: `./modukit.sh <task> [args...]` == `pixi run <task> [args...]`. No command table, so it cannot drift from `pixi.toml`. |

## Environments and features

| Environment | Features | Use |
|---|---|---|
| `default` | `tools`, `rust`, `mcp`, `agents`, `book` | Build, tests, MCP servers, agent layers, docs book. |
| `cov` | `rust`, `cov` | `cargo llvm-cov` boundary runs. |
| `serena` | `serena` | Isolated Python 3.13 + `serena-agent`; never the default env. |
| `msrv` | `msrv` | Rust 1.88 only: the MSRV promise check (not a build env). |

- `tools`: CMake >= 3.25, Ninja, libprotobuf (`protoc`), and the Linux/Windows compiler shim.
- `rust`: the workspace toolchain; cargo/rustfmt/clippy always run through pixi.
- `mcp`: Node 22 + Python 3.11+ for the pinned MCP launchers and CLI.
- `agents`: the Python entry points for the generated layers.
- `serena`: separate solve group; `serena` binary, rust-analyzer, rust-src.

## Build outputs: bundles are complete directories

A build packs every packable target into
`build/presets/<preset>/bundles/<name>/` — the artifact plus `modukit.toml`
(id, version, `[[files]]` sha256+size for every member). CMake targets pack at
POST_BUILD; the cargo adapter (`scripts/pack-rs-bundles.sh`, run by the graph)
adds the shippable rs fixture copies (`example`, `busv2`, `timerv3`) beside
them. The build tree IS the deploy shape — no second packing step.

Install MOVES A COPY of that directory: `modukit-bundle install --root
<host-tree> <bundle-dir>` copies it to `<root>/staging/<name>`, verifies every
hash, then atomically renames it to `<root>/bundles/<id>/<version>/`; the
build-tree directory survives. `modukit-bundle verify <bundle-dir>` re-hashes
the checklist and compares the artifact's descriptor with the manifest
(printing a skip note where the artifact cannot be loaded here, e.g. a
cross-built one — install on the target is the real gate).
`modukit-bundle uninstall --root <host-tree> <id>` removes the install tree
and the bundle's data slot. `modukit-host --root <host-tree>` deploys every
installed bundle under `bundles/<id>/<version>/` using the `active` and
`update.pending` markers: `modukit-bundle install` writes `active`,
`modukit-bundle update` writes `update.pending`, and the next host start
promotes the validated pending target to `active` only after a successful
start. A corrupt or missing marker/target refuses boot; host shutdown leaves
the disk tree intact (removal stays with `modukit-bundle uninstall`). An
embedded C/C++ host that calls `modukit_uninstall` performs the kernel's
in-memory uninstall only; unless it invokes the disk installer, the on-disk
install tree also stays.

## Install the framework as a package

`cmake --install <build-tree> --prefix <prefix>` produces the public package
(WP3): the namespaced CMake targets `ModuKit::core` (static C ABI library),
`ModuKit::embed` (cdylib) and `ModuKit::cpp` (header-only wrapper), plus
`include/modukit/…`, `lib/cmake/ModuKit/…`, `lib/pkgconfig/modukit.pc`, and
the operator/developer tools under `<prefix>/bin` (`modukit`,
`modukit-bundle`, `modukit-host`, `modukit-run`, `modukit-debug-reader`; the
platform executable suffix is applied at install time) and generated host
bindings under `bindings/py/` (`modukit_embed.py` ctypes floor,
`bundle_runtime.py`) and `bindings/js/` (`modukit_embed.js` facade,
`modukit_js.node` native napi bridge, `bundle_runtime.mjs`). The Python floor
and JS facade are byte-identical to the codegen goldens; regenerate from
`contracts/modukit_embed.h` with the documented `protoc-gen-modukit
--embed_header` / `regen-golden` step. Per-language lookup is generated at
[reference/api/README.md](reference/api/README.md) from the header and goldens
(`api-reference` gate). The JS bridge is a host-platform/Node
ABI-specific `.node`; Linux/WSL is validated this round, Windows/macOS are
unverified. No PyPI/npm packages are produced. The tools are copied
from the already-built cargo lanes (`modukit-*-bin` targets) - `cmake --install`
never invokes cargo and never builds anything. They link only the platform
runtime (the ModuKit kernel is statically compiled into them), so no ModuKit
RPATH is needed; on Windows the binaries inherit the usual MSVC/runtime DLL
requirement. `modukit-run` is the exe-placement runner: point an exe
manifest's `entry.runner` at `<prefix>/bin/modukit-run` (or the site's
installed runner path). Put `<prefix>/bin` on `PATH` so the scaffolded
C/C++ templates locate the packer automatically; `modukit new` prints the
exact follow-up commands with the detected prefix and tool paths.
A consumer project needs nothing but the prefix:

```cmake
find_package(ModuKit 0.1 REQUIRED COMPONENTS core cpp)
target_link_libraries(my_host PRIVATE ModuKit::core)   # or ModuKit::cpp
```

```bash
cmake -S examples/external-consumer -B /tmp/consumer -G Ninja \
      -DCMAKE_PREFIX_PATH=<prefix>
cmake --build /tmp/consumer && /tmp/consumer/external-consumer <bundle.so>
```

A pkg-config consumer compiles with
`cc main.c $(pkg-config --cflags --libs modukit)` (point `PKG_CONFIG_PATH` at
`<prefix>/lib/pkgconfig`; the `.pc` is relocatable — it derives `prefix` from
its own location).

Windows naming: rustc names the staticlib and the cdylib's import library
both `modukit_core.lib`; the package installs the static one as
`modukit_core_static.lib`, so `ModuKit::core` (static) and `ModuKit::embed`
(DLL + import lib) never collide.

**Native Windows kernel status (D121 panel H6)**: the packaging/build face is Windows-ready
(win-64 pixi, bootstrap.bat, the naming above), but modukit-core/-runtime/-transport are
Unix-hardwired (zero cfg(windows); UnixStream::pair / SCM_RIGHTS / memfd) and do NOT compile on
native Windows yet — a PAL project is required (socketpair→named-pipe/AF_UNIX shim,
fdpass→HANDLE duplication, memfd→CreateFileMapping, event_fd→IOCP), gated on a Windows creditor.
Demo legs run under WSL. macOS is not a pixi platform; the dl-tier dyld static-init hazard is
recorded unfixed by ruling.

## Tasks

| Task | What it does |
|---|---|
| `ci` | Alias for `bash scripts/check.sh` (the same script CI runs). |
| `modukit` | In-repo convenience wrapper: `cargo run -q -p modukit-cli --` (scaffold/doctor/version/status/graph). |
| `modukit-bundle` / `modukit-host` / `modukit-run` / `modukit-debug-reader` | In-repo convenience wrappers over the same cargo lanes; the installable package ships the same five binaries under `<prefix>/bin`. |
| `agents` / `agent-sync` | Regenerate every agent layer from `.agents/`. |
| `gate-agents` | Verify the generated layers (markers, hub budget, MCP, constraints). |
| `gate-rules` | C/D/PIT citation liveness (local entries + the external allowlist). |
| `gate-memory` | Batch-close memory disposition (`<base>..HEAD`; not in fast ci). |
| `mcp setup/status/index/sync/latest` | Install/verify pins, resolve the browser, show versions, rebuild indexes, report registry latest. |
| `mcp-probe` | End-to-end: open a page through the launched local-playwright. |
| `docs-gen` | `cargo doc` + regenerate the committed `llms.txt` (book merges `target/doc`). |
| `markdownlint` | Manual Markdown check using `.markdownlint.json` (not in fast ci). |
| `book-build` / `book-check` | Assemble build/book-src and build/check build/book/en. |
| `book-serve` | Foreground LAN server with a rebuild watcher. |
| `book-graph` | Refresh `graph.json`/`meta.json` only (no mdbook build). |
| `spec-trace` | SDD clause numbers ↔ `spec:` test tags (5 pairs). |
| `cmake-smoke` | Full cold configure/build/ctest + two negative paths (`ci` runs configure-only). |
| `msrv` | `cargo check --workspace` in the 1.88 env (`pixi run -e msrv msrv`). |
| `vendor-test` | Vendor-shm lane (cold, not in the fast gate). |
| `deny` | `cargo deny check licenses bans advisories` when the tool resolves (same command as `pixi.toml`). |
| `configure` / `build` | CMake/IDE surface under `build/presets/default`. |

## Gate contract

`pixi run ci` and `bash scripts/check.sh` are the same gate. `bash scripts/check.sh
--list` is the single source for the gate list; `CONSTRAINTS.md` is generated from
it by `scripts/agents/constraints-index.py` (do not hand-edit that region).

The named gates:

- `gate-docs`: root CMake purity, PolyOrch gitlink three-way, CLI task names,
  front-door book output path (build/book/en), relative links (delegated to
  `check-doc-refs.sh`), book SUMMARY when built.
- `gate-rules`: every C/D/PIT citation in `.agents/rules` resolves to a local
  entry or the external allowlist.
- `spec-trace`: every SDD clause has a matching `spec:` test tag, and every tag
  stays inside the five-prefix whitelist.
- `gate-i18n`: every tracked or untracked non-ignored artifact is English; the
  `.agents/skills/` activation surface and dependency trees are skipped.
- `check-promises`: a narrow future-tense overclaim lint on README/whitepaper/
  architecture.
- `gate-abi`: the core cdylib's exported `modukit_*` set equals
  `contracts/modukit_embed.h` (the C++ demo run is `demo-stage4-m1`).
- `gate-mcp`: probes the pinned MCP servers without installing anything.
- `doc-recon`: a normative doc may not freeze a count a live source measures
  (verbs, crates, skills, rule files); demo-leg counts are banned outright.
- `ruling-evidence`: from D117 on, a coverage claim in `decisions.md` names the
  test or command that does the covering (C5 shape).
- `entry`: `modukit.sh`'s exit-code contract, and every task its USAGE block
  promises exists in `pixi.toml`.
- `license`: the two license files, the Cargo SPDX id, the README section and
  `NOTICE` agree.
- `agent-lint`: role cards keep frontmatter, a `My acceptance:` line and
  `## Forbidden`; team members resolve to roles; `routing.md` routes every role;
  the shell triad exists.
- `provenance`: the port ledger `docs/reference/visiaengine.md` and the tree
  agree (adopted destinations exist, donor sides resolve, VisiaEngine-sourced
  skills are registered).
- `msrv`: `Cargo.toml` `rust-version` equals the pixi msrv pin, then
  `cargo check --workspace` in the 1.88 env (SKIP when the env is absent).
- `cmake-smoke`: cold configure plus two negative paths in `ci`; the full cold
  build/ctest is `pixi run cmake-smoke` at acceptance.
- `gate-agents`: verifies the generated layers.
- `feature-gallery`: every `Run it` cell in `docs/features.md` is an executable
  command whose script/task/gate leg resolves.
- `tutorial-citations`: every source code block in `docs/tutorials/*.md` carries
  a path + symbol anchor whose quoted snippet still matches the source.

## Skills

- One directory per skill, lower-kebab name; `SKILL.md` carries YAML frontmatter
  (`name`, `description`, `type`, `notes`, and `status` when inoperative/deprecated).
- `.agents/skills/**` is skipped by `gate-i18n`: routing triggers and keyword tables
  are functional CJK, not prose.
- `pixi run agents sync` regenerates the `SKILL.md` registry from the directories;
  `pixi run gate-skills` verifies the registry and `python3 scripts/skill-lint.py`
  validates frontmatter, size, and `@path` references.

## Host matrix

| Host | Discovery | Generated layer | Status |
|---|---|---|---|
| CodeBuddy | Root `AGENTS.md` when `CODEBUDDY.md` is absent; `.codebuddy/rules/<name>/RULE.mdc`; `.codebuddy/skills/<name>`; `.codebuddy/agents/<role>.md`; root `.mcp.json` | `rules-links.py` (`mdc`) + `skills-links.py` (link, `--copy` on Windows) + `agents-render.py` | H3 pass 2026-10-30: `AGENTS.md` fallback, 18 rules, 41 skills then, and MCP tools confirmed; current regeneration is verified live by `python3 scripts/agents/verify-codebuddy-host.py` (no frozen counts here); agent roles rendered to `.codebuddy/agents/` |
| Qoder | `.qoder/agents/<role>.md` (agent roles only; target `optional: true`, `rules: false`, `skills: false`, `mcp: false`) | `agents-render.py` (`.qoder/agents/` only) | Optional / probe pending (see Probe log); `.qoder/rules/` and `.qoder/repowiki/` legacy directories are never generated, checked, or pruned |
| opencode | Native rules/skills; `.opencode/opencode.json` `mcp.servers{}` merge; `.opencode/agents/<role>.md` | `mcp-links.py` + `agents-render.py` | Green; roles rendered to `.opencode/agents/` |
| project | Root `.mcp.json` (`mcpServers`, launcher) | `mcp-links.py` | Green; the only writer of `.mcp.json` |

Generation rules:

- `.agents/skills`, `.agents/rules` and `.agents/agents` are the only editable
  sources. Host link layers, the MCP merge (`mcp.servers{}`) and rendered host
  agents are generated by `pixi run agents sync`; the `.opencode/opencode.json`
  `instructions[]` list is hand-maintained, and `docker.md` stays on-demand (not
  in that list).
- `codebuddy` is an optional target: an absent `.codebuddy/` layer is a SKIP,
  not a gate failure. `.codebuddy/teams/` is host-owned session state and is
  never generated, checked, or pruned.
- `qoder` is an optional target with `agents_target: .qoder/agents` and
  `rules`/`skills`/`mcp` disabled; an absent `.qoder/agents/` directory is a SKIP
  on check, and other `.qoder/` legacy directories are left untouched.
- `.opencode/agents/`, `.codebuddy/` and `.qoder/` are git-ignored generated
  layers; generated roles are untracked on every host.
- Copy mode (`.codebuddy/skills` on Windows) writes a per-target
  `skills-link-map.json` under `.codebuddy/`; link mode does not need it.
- Forbidden paths (`CODEBUDDY.md`, the `mcp.json` mirror under `.codebuddy/`,
  shadow host skill directories) are checked by `gate-agents`; one red
  observation is recorded in the plan review trail.
- Activation policy: **full inventory** (live count; the gate is the source) (H2b,
  2026-10-30). H3 confirmed the host cost is acceptable; no `skills_allowlist` is active.
  Revisit only if the skill surface grows or routing noise appears.
- Repository-side check: `python3 scripts/verify-codebuddy-host.py` verifies the
  AGENTS.md fallback, the generated RULE.mdc set, the skill links, root `.mcp.json`, and
  `agents-cli.py check` (counts are measured live, never frozen here). It cannot see an
  already-running IDE session.

### Probe log

- 2026-12-16 Qoder probe status: no local Qoder CLI/runtime is installed on this
  box (`command -v qoder` absent), so no host discovery probe was possible. The
  Qoder renderer dialect follows the MediaServo donor renderer and stays
  `optional: true` / probe pending; do not claim Qoder host rendering is
  verified until a real discovery probe is recorded here.
- 2026-11-04 CLI probe: 20 `.codebuddy/rules/*/RULE.mdc` and 42 skill links
  generated; no broken symlinks; `verify-codebuddy-host.py` 59 checks / 0 findings;
  IDE session visibility still requires a CodeBuddy restart.
- 2026-10-30 CLI probe: 18 `.codebuddy/rules/*/RULE.mdc` generated; 41 skill
  links generated; `gate-agents` green; `agents sync --dry-run` writes nothing;
  a planted `CODEBUDDY.md` reds `gate-agents` and removal restores green; a
  tampered copy-mode skill is detected by the copied-tree hash.
- 2026-10-30 H2b allowlist probe: a temporary 3-skill `skills_allowlist`
  (repo-audit, think-before-act, skill-authoring) synced/checked green and
  pruned the other links; removing the key and syncing restored all 41. The
  config was restored to full activation; H3 later confirmed the full policy
  (H2b).
- 2026-10-30 H3 host probe: PASS (user-confirmed fresh CodeBuddy session).
  The 41 project skills, always-on `common-constraints`/`common-security`
  rules, and `codegraph`/`serena` MCP tools were visible and usable; the
  four-key `RULE.mdc` frontmatter was accepted without a `provider` change.
  Startup/routing cost was acceptable, so H2b chose full activation.

## Book

Book sources are English-only (VE D46, 2026-10-30). Other languages are covered by
reader-side browser translation (Edge/Chrome built-in, Immersive Translate): there
are no PO catalogs, no `BOOK_LANG` builds, no gettext preprocessor, and no
per-release translation maintenance. `book-build` writes build/book/en only and defaults
to the public build (internal plan chapters excluded; pass `--internal` to include them
for maintainer builds); `book-serve` is a foreground LAN server with a rebuild watcher;
`book-graph` refreshes `graph.json`/`meta.json` without rebuilding the site. The SDD clauses
under `docs/sdd/` are index entries; `scripts/spec-trace.sh` proves each one has a
matching `spec:` tag on an existing test.

## CI

`.github/workflows/ci.yml` is a standby mirror (origin is gitee; it activates on the
GitHub-mirror day). It checks out submodules recursively, installs the frozen
default and `msrv` envs, runs `agents sync`, `pixi run ci`, the explicit MSRV check,
and `spec-trace`. Pin both actions to a commit SHA before enabling it for real.
The local equivalent is `pixi run ci`; the workflow adds no second gate definition.

## Toolchain escape hatch (system toolchain)

`MODUKIT_USE_PIXI=OFF` at configure time switches the rust face to the system
toolchain (`polyorch_rust_setup(FROM system REQUIRED)`). What you gain: the
build works without a pixi env. What you lose: the pinned cmake / ninja /
protobuf versions - `pixi.toml` deliberately does not trust a system cmake
(3.16-class installs break the graph), and the MSRV / cov / serena
environments stay pixi-only regardless of this switch. The default remains
ON; when the pixi route is selected but its default env has no cargo,
configure prints a WARNING with the two fixes (`bash bootstrap.sh` or this
switch) before the required toolchain call fails. The `system*` presets below
pre-fill this switch; everything else stays your command line's business.

## CMake presets (official shape, 2026-11-23 ruling)

Preset = route (pixi/system) x build type, one tree per preset
(`build/presets/<name>`, declared in `CMakePresets.json`, built on first use):

| Preset | Route | Type | Use |
|---|---|---|---|
| `default` | pixi | RelWithDebInfo | daily; the pixi `configure`/`build` tasks run it |
| `debug` | pixi | Debug | crash-diving the C++ faces |
| `release` | pixi | Release | benchmark numbers |
| `system` | system | RelWithDebInfo | escape hatch, default type |
| `system-debug` / `system-release` | system | Debug / Release | same, on the system route |

Division of labor: presets own the tree + generator + toolchain route + a
type default; the C++ faces are the `MODUKIT_BUILD_CPP` option (GUI / `-D` /
preset, ON by default); `-D` always overrides a preset. The gate/demo tree
(`build/presets/demo`) is script-private (`-B` in the demo legs) and never
appears in the preset menu - IDE reconfigures must not touch a tree a gate is
running in (PIT-7 class). This ruling supersedes the #47 preset slimming
(same tree template, more named residents); `MinSizeRel` has no scenario here
and stays out until one appears.

**First build in a fresh tree (or after switching build types)**: the cargo
`.a` files are ninja inputs without a producer edge (cargo rides a lane
stamp), so ninja cannot parse the graph until the artifacts exist on disk.
`pixi run build` handles this via the `warm` step; IDE builders should run
`pixi run warm` once before the first full Build of a cold tree. The warm
step now SELF-HEALS: `cargo clean` (or a wiped `build/cargo-target`) leaves
the lane stamps fresh while the artifacts are gone - warm detects the
missing artifact, busts its tree's stale stamps, and re-materializes it
(`scripts/warm-lanes.sh`). Single-target IDE builds are covered by the same
heal: one `pixi run warm` after any artifact wipe unblocks them.

(Considered and deliberately not pursued, 2026-11-25: declaring the lane
artifacts as ninja BYPRODUCTS would move the parse-time death to build-time
- better error locality, but NO self-heal; the stale-stamp case needs the
heal regardless, so the warm self-heal is the load-bearing fix and the
`add_dependencies` ordering stays as the structural companion.)

## Output territory

| Path | Owner |
|---|---|
| `build/presets/default/` | CMake/Ninja IDE build (preset `default`; type per preset table). |
| build/book-src/ + build/book/en/ | mdBook assembly and English site output (runtime-created, ignored). |
| `build/presets/demo/` | Gate/demo territory: the demo-stage4 legs and the ctest census run here (script-private, not a preset). |
| build/scratch/ | One-off build trees and probe roots (runtime-created; see the convention below). |
| build/cargo-target/ | Shared cargo cache for every lane surface (runtime-created). |
| `target/` | Cargo build and coverage. |
| `.pixi/envs/` | Pixi environments. |
| `.serena/cache/` | Serena LSP cache (ignored). |
| `.codegraph/` | CodeGraph index (ignored). |
| `node_modules/` | Root MCP npm echo (ignored). |

Scratch-tree convention (hearing #46, ve-parity-plan 2.9): any script that
needs a one-off build tree or probe root puts it under `build/scratch/<name>`
(gate logs redirected to files belong there too). No forced auto-clean - a
failure scene stays for debugging; a recurring purge (grep-then-delete,
out-layout-plan S1 shape) is the backstop. The numbering mktemp trees stay
at `out/numbering.*` (self-cleaning by trap, exempt).


Do not add a new root-level build/bin directory; `docs/modules/10-observability-and-debugging.md`
and the `.gitignore` treat these as the only writer classes.

## MCP lifecycle

- Pins live in `scripts/agents/mcp-servers.json`; the canonical server list is
  `.agents/mcp.json`. `scripts/mcp-links.py sync` generates the root `.mcp.json`
  and rewrites the opencode `mcp.servers{}` map (with `disabled`).
- `pixi run mcp setup` installs the two npm pins, resolves a browser for
  `local-playwright`, and verifies the serena env; `mcp status` is read-only;
  `mcp index` rebuilds `.codegraph` and the serena Rust cache; `mcp sync` is
  incremental for codegraph and a full serena re-index.
- Browser resolution is a three-rung ladder (D112; plan of record:
  `docs/plans/_archive/mcp-browser/PLAN.md`): rung 1 runs Playwright's OWN installer for the
  pin's `chromium`, plus `PLAYWRIGHT_HOST_PLATFORM_OVERRIDE` (default
  `ubuntu22.04-x64`, override with `MODUKIT_MCP_PLATFORM_OVERRIDE`) so a host
  the pin dropped still gets the same build (measured on Ubuntu 20.04);
  rung 2 falls back to a live system browser (absolute path + `--version`
  proof, with a drift note); rung 3 is nothing usable -> WARN (strict:
  `MODUKIT_MCP_STRICT=1` reds it). The outcome is recorded atomically in
  `out/mcp-browser.json` and handed to the server via the official envs
  `PLAYWRIGHT_MCP_BROWSER` / `PLAYWRIGHT_MCP_EXECUTABLE_PATH` (mutually
  unset); on a display-less host the launcher passes `--headless`
  (`MODUKIT_MCP_FORCE_HEADLESS=0` forces headed for Xvfb/VNC). The launcher
  also prepends its own node directory to PATH: npm bin shims use
  `#!/usr/bin/env node`, and a system node older than the pin's would
  otherwise resolve instead.
- `gate-mcp` observes the browser resolution read-only (missing or unresolved
  record => SKIP-yellow with the setup hint; same convention as a missing npm
  package; it never downloads or launches a browser). `mcp latest` is the only
  registry-facing surface (reports latest vs the pin; never floats it).
  `pixi run mcp-probe` (`scripts/mcp-browser-probe.sh`) is the end-to-end leg:
  it drives the real launcher through a JSON-RPC handshake and one
  `browser_navigate`, asserting a page snapshot.
- Serena currently enables only the `rust` language server. Python/JS/C++ language
  servers are a recorded gap in `docs/plans/_archive/ve-parity/PLAN.md` (B1).
- O5: a GUI host inherits the login PATH, where `~/.pixi/bin` may be absent.
  `gate-mcp` warns by default; set `MODUKIT_GATE_MCP_STRICT=1` to red. The fix is a
  user-level symlink (for example `~/.local/bin/pixi`), not a repo change.

## Toolchain boundary

pixi is the single toolchain (B4): `bootstrap.sh` provisions pixi and the default
env; `mise.toml` and `rust-toolchain.toml` are deleted. Node 22 lives in the `mcp`
feature, and cargo/rustfmt/clippy run through `pixi run`. The MSRV floor is 1.88
(B4b); the default env still resolves the newest locked rust.

## Troubleshooting

| Symptom | Fix |
|---|---|
| `cargo: command not found` | Use `pixi run cargo ...`; there is no mise shim. |
| `pixi` missing in a GUI MCP host | Add the O5 symlink; rerun `pixi run gate-mcp`. |
| `pin drift` from `mcp-serve.mjs` | `pixi run mcp setup`; never hand-edit `node_modules`. |
| `agents check` marker error | Run `pixi run agents sync`; if it still reds, fix the duplicate/missing marker by hand once. |
| serena index fails | Check `.pixi/envs/serena` exists; `serena project index .` must run from the repo root. |
