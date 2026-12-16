# Code Edit Safety

> **Target audience**: AI agents editing ModuKit source code.
> **Violation of these rules causes token waste from repeated fix cycles.**
> **Port provenance**: rule bodies and the PIT citations (PIT-28/31/33/41/54/56/68/78a/81/
> 84/85/88/98/120/121) were carried from the PolyOrch governance tree; those numbered
> originals live in `PolyOrch/.agents/memorys/pitfalls.md` (reference checkout), NOT in this
> repo's local PIT ledger - treat the numbers as provenance pointers, not local references.
> Verified 2026-10-19 (dangling-refs sweep): the reference checkout exists and
> PIT-28/31/33/41/54/56 resolve in it (its ledger ends at PIT-65); 68/78a/81/84/85/88/
> 98/120/121 have no entry in the pinned checkout. Every rule below is self-contained,
> so the pointers stay as provenance and are never load-bearing for the content.

## Tool Selection

| Change Size | Tool | Reason |
|-------------|------|--------|
| Rewrite entire function/file | `write` | Guarantees brace balance, no stale lines |
| ≤20 line single-location edit | `edit` | Minimal diff, safe for small changes |
| Structural pattern replacement | `ast_grep_replace` | Syntax-aware, preserves matching |
| Complex multi-file refactor | Delegate to subagent | Isolated context, verify independently |

## Forbidden Patterns

| Anti-Pattern | Why |
|--------------|-----|
| `sed` for code modification | Quote escaping errors, regex silent failures |
| Multiple sequential `edit` calls without re-reading | Line numbers drift, stale hash IDs |
| Deleting a line by replacing with empty `lines: []` and assuming brace count is still correct | May leave unbalanced braces |
| Appending `}` to "fix" an unclosed delimiter without counting braces first | Masks root cause, may create double-close |

## Verify Immediately

After EVERY code change (edit, write, or ast_grep_replace):

```
Rust:   cargo check -p <crate>       (5-15s)
TS/TSX: npx tsc --noEmit             (3-5s)
YAML:   docker compose config --quiet (compose file)
Shell:  bash -n <script>             (script)
```

### Batch edits array must be verified per-operation (PIT-41)

Multiple replace operations referencing adjacent areas can easily misalign boundary line numbers/content (one operation may overwrite another's reserved region). Run the corresponding format validation immediately after each edit call; if corruption is found, re-read the file to restore, do not layer fixes on top.

If verification fails, STOP. Do NOT apply another edit on top. Instead:
1. `git diff` to see what changed
2. If the change is wrong, `git checkout -- <file>` to revert
3. Re-apply the fix correctly

## Brace Safety Checklist

Before marking any multi-line edit complete, verify:
- [ ] Every `{` has a matching `}` at the same indent level
- [ ] Every `(` has a matching `)`
- [ ] Every `[` has a matching `]`
- [ ] No duplicate function definitions or closing braces
- [ ] `cargo check` / `tsc --noEmit` passes

## When to Delegate

Delegate to a `deep` category subagent when:
- The change touches 3+ files
- The change requires understanding cross-module dependencies
- You've failed the same edit 2+ times

The subagent gets a clean context, reads the files fresh, and applies all changes atomically.

### 28. Range replaces need BOTH `pos` and `end`; after any removal, verify the old side is gone (PIT-25, 2026-10-21)

**Rule**: an edit op carrying `end` but no `pos` is malformed - the tool applies it anyway and reports "Updated" while leaving the consumed region alive (observed three times in one session: unclosed brace in a .rs file, duplicated Status paragraph in a doc, leftover continuation line in status.md). After every edit that removes or replaces lines, grep BOTH directions: the new distinctive phrase must be present, the old consumed phrase must return 0 hits. A success message is evidence of insertion only, never of consumption.

```bash
for p in "<new-phrase>" "<old-line-phrase>"; do echo "$p $(grep -c "$p" <file>)"; done  # new side >= 1, old side == 0
```

**Verification**: both counts correct after the call; `git diff --stat` shows exactly the intended files; a full re-read of the touched region when any doubt remains (the status.md remnant only showed up on the full re-read).

**Blocking condition**: proceeding on an "Updated" verdict without the old-side grep; layering a repair edit over damaged content instead of re-reading the region first.

## Architectural Decision Gate (NON-NEGOTIABLE)

Before implementing ANY architectural change (protocol, data flow, transport mode, API contract):
- **ALWAYS ask the user first** using the `question` tool with explicit options
- **NEVER fall back to an alternative architecture** without user approval
- **NEVER silently switch** from the agreed architecture (e.g., SFU → P2P) even if it seems "easier"
- **NEVER implement a workaround** that changes the system's design without explicit user consent

If the agreed approach fails, report the failure and ask: "Approach X failed because of Y. Suggest switching to Z. Proceed?"

## Test Execution Constraint (NON-NEGOTIABLE)

After claiming tests are written or features are working:
- **ALWAYS run the tests** against the live system. Writing test files without executing them is a violation.
- **ALWAYS report actual test output** — pass/fail counts, error messages. Never claim "tests pass" without evidence.
- **E2E tests MUST run against the actual running service**, not mocked endpoints.
- If tests fail, fix them in the same turn. Do not defer to "later".

## Verification Honesty (NON-NEGOTIABLE)

- **NEVER claim a feature works based on a partial test.** A Python WS test passing does NOT mean the browser flow works.
- **ALWAYS verify at the actual user-facing layer.** If the feature is browser-based, test in the browser. If it's API-based, test with curl.
- **ALWAYS report exactly what was tested and what was NOT tested.** Example: "Python WS test passed. Browser flow NOT yet verified."
- **NEVER present a component test as end-to-end proof.** Each layer must be verified independently.
- **If you cannot verify at the user-facing layer, say so explicitly.** Do not imply success.

## Feature Flag Discipline

- **ALL required features MUST be in `default` features** in Cargo.toml — never require manual `--features` for core functionality
- **Build commands in docs MUST include all features** — never document `cargo build` without required features
- **Before running the app, ALWAYS verify**: `cargo build` (with defaults) produces a working binary
- **If a feature is optional, it must be explicitly opt-out** (disable with `--no-default-features`)

## Self-Verification Requirement (NON-NEGOTIABLE)

- **WHEN a browser-automation mechanism is registered on the host (Playwright MCP or the `browser` skill), ALWAYS verify browser-based features yourself with it** (`local-playwright_browser_navigate`, `local-playwright_browser_evaluate`, etc.); on hosts without one (this box today), say so explicitly and hand browser-layer QA to the user - never imply browser evidence that was not produced
- **NEVER ask the user to test what you can test yourself.** If Playwright is available, use it.
- **After fixing a browser bug, ALWAYS re-test in the browser** before reporting the fix.
- **Report the actual browser console output** as evidence of verification.

## User Confirmation Before Edit (NON-NEGOTIABLE)

- **NEVER start editing files without explicit user approval.** Describing a plan ≠ approval to execute.
- **When user asks 'what can be done' or 'is it possible to...', they are asking a question, not giving an instruction to edit.** Answer the question. Do NOT edit files.
- **Before editing, present the plan AND use the `question` tool to confirm.** Wait for affirmative response before touching files.
- **Silence / 'continue' / timeout ≠ approval.** Only explicit 'yes' / 'do it' / 'execute' counts.

## Process Management (shell)

- **NEVER use `pgrep -f` / `pkill -f` with a pattern that matches your own shell command line** (e.g. `pgrep -f "<app-binary>"` from a bash tool whose command string contains that literal) — it kills the shell itself, hanging the tool. Use `pgrep -x <exact-process-name>` (matches process name only, e.g. `myapp`), or exclude own PID.
- **Killing + relaunching in one shell command** can kill the just-started process (SIGTERM/SIGHUP to the process group on tool timeout). Launch with `setsid nohup ... < /dev/null & disown` and verify with `pgrep -x` in a separate call.
- **Port-in-use on relaunch** (e.g. `Failed to bind 0.0.0.0:9801`) almost always means the old process survived the kill — verify with `ss -tlnp | grep <port>` and kill by PID.
- **Container-recreated services lose apt-installed tools** (gdb etc.) — install debug tools in the Dockerfile dev target, not per-container.

**Source**: PIT-54 debugging round (2026-08-04: pgrep -f self-kill, container rebuild loses gdb)

## Network Tooling (bash)

- **curl to localhost must use --noproxy**: When the bash environment has `http_proxy` set, `curl http://127.0.0.1:5173` routes through the proxy → timeout/hang (manifests as "Vite unresponsive"). Use `curl --noproxy "*" http://127.0.0.1:PORT/`.
- **Container tcpdump filtering beware of NAT**: Packets from host to container subnet (172.18.0.2) have their source IP rewritten to the gateway (172.18.0.1) — `not host 172.18.0.1` filters out the local browser/application traffic too. Distinguish by **source port** (host fixed port vs browser random port), not by source IP.

**Source**: PIT-56/58 debugging round (2026-08-04)

## Git Recovery Operations

- **Batch `git restore <paths>` to recover staged deletions may not fully write back all directories** — `git ls-files` (index) has files but disk (worktree) is empty, grep returns nothing for that directory. Root cause: `restore` is incomplete for staged deletion paths. **Prefer `git checkout HEAD -- <paths>`** (forces write-back from HEAD to worktree).
- **`git reset --hard` to clean up a probe/test commit destroys UNRELATED uncommitted worktree changes** (observed 2026-10-21: `reset --hard HEAD~1` after a hook probe wiped an uncommitted scripts/ edit; redo cost one round). Probe commits get cleaned with MIXED `git reset <sha>`; check `git status --short` BEFORE any --hard.
- **Verification must be exhaustive, not sampled**: After recovering/deleting N directories, check each one with `for d in ...; do echo "[$d] index=$(git ls-files $d/ | wc -l) worktree=$(ls $d/ 2>/dev/null | wc -l)"; done` — index and worktree counts must all match. Only checking some directories = missed (PIT-68: recovered 10 directories but only 7 actually written back, 3 empty on disk went undetected).

**Source**: PIT-68 (2026-08-06 .agents trim recovery round)

## Numbered rule index (8-30)

Bare `#N` references resolve here. The always-on table rules above stay in this file;
the incident case history for #8-#27 and #29-#30 lives in
`edit-safety-cases.md` (on demand). #28 stays in this file above.

| # | Rule | File |
|---|---|---|
| 8 | Multi-line edit replacement must verify line uniqueness (PIT-78a) | `edit-safety-cases.md` |
| 9 | Grep current state before consecutive edits in the same area (PIT-81 round) | `edit-safety-cases.md` |
| 10 | Python batch replacement scripts must write per-block or verify upfront (PIT-84) | `edit-safety-cases.md` |
| 11 | Large markdown appends use heredoc, not edit tool JSON (PIT-85 round) | `edit-safety-cases.md` |
| 12 | Forbidden: running cargo fmt indiscriminately — workspace format drift (PIT-88) | `edit-safety-cases.md` |
| 13 | Batch edit hits hash mismatch → full re-read then retry, forbidden to splice partial tags from error output (2026-08-17) | `edit-safety-cases.md` |
| 14 | Repo-level renames/batch edits are agent concurrency no-go zones (VE edit-safety batch-edit round) | `edit-safety-cases.md` |
| 15 | Bash script cleanup pkill/pgrep + set -e — must use \|\| true; timeout needs -k (PIT-120/121 round) | `edit-safety-cases.md` |
| 16 | pkill/pgrep -f pattern containing own cmdline literal = self-kill hangs shell (second occurrence, 2026-09-01) | `edit-safety-cases.md` |
| 17 | Batch edit failure/patch no-op — grep current state first then patch, gate against false green (2026-09-03) | `edit-safety-cases.md` |
| 18 | Edit-tool payloads: fresh tags + short entries, or fall back to python replace (2026-09-21 session, 4 occurrences) | `edit-safety-cases.md` |
| 19 | Run repository gates verbatim from conventions.md, never a remembered variant (2026-09-21) | `edit-safety-cases.md` |
| 20 | Generators are written with the write tool, never heredoc-inside-shell-inside-f-string (2026-09-22) | `edit-safety-cases.md` |
| 21 | Target-name renames must sweep every STRING reference, then prove it with --target help (PIT-28 round) | `edit-safety-cases.md` |
| 22 | drv_run case prologue order is fixed (PIT-31, hit 5x) | `edit-safety-cases.md` |
| 23 | Before wiring a property knob, sweep existing writers of that property (PIT-33) | `edit-safety-cases.md` |
| 24 | Match verification scope to change scope -- the full gate is not a ritual (PIT round, user aborted twice) | `edit-safety-cases.md` |
| 25 | Git log -1 before resuming long sessions — prevent hallucination round relay (2026-09-17 incident record) | `edit-safety-cases.md` |
| 26 | Chat-language quotes must be paraphrased in artifacts, never transcribed (2026-10-10, second occurrence of the class) | `edit-safety-cases.md` |
| 27 | Pipeline counting of build/test output through a live tty is a false-number machine (PIT-9) | `edit-safety-cases.md` |
| 28 | Range replaces need BOTH `pos` and `end`; after any removal, verify the old side is gone (PIT-25, 2026-10-21) | `edit-safety.md` |
| 29 | Read the banner before hand-editing a source file - generated files get fixed at the EMITTER (PIT-31, hit twice 2026-10-23) | `edit-safety-cases.md` |
| 30 | Cold-window gate flakes: read the capture before touching anything (PIT-32) | `edit-safety-cases.md` |
