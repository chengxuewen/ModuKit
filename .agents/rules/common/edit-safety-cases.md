# Code Edit Safety — Case History

> On-demand case history split from `edit-safety.md` (2026-12-16). The always-on
> core rules and the `#N` number index live in `edit-safety.md`; this file holds
> the numbered incident rules #8-#27 and #29-#30 (#28 stays in the core).

### 8. Multi-line edit replacement must verify line uniqueness (PIT-78a)

**Rule**: After multi-line replacement with edit on .py/.rs files, if the replacement contains duplicate patterns (identical lines), grep must verify uniqueness:

```bash
grep -c "duplicate-pattern" <file>    # expect 1; >1 = edit inserted duplicates
```

**Precedent**: 2026-08-10 session had three edit tool anomalies — (1) replacement lost leading lines (main.rs config path indentation corrupted but syntax valid, compiled but logic stale); (2) duplicate dispatch line insertion (CLI script lines 287/288 identical → same subcommand executed twice). **Fix**: (1) switched to python precise string replacement (read file → replace → write back); (2) deleted duplicate lines then verified with grep -c.

**Blocking condition**: Committing after multi-line edit without verifying uniqueness/line count.

### 9. Grep current state before consecutive edits in the same area (PIT-81 round)

**Rule**: When making consecutive edits to the same file/function/area, run `grep -c "<anchor line content>" <file>` before each edit to confirm uniqueness; for "existing content + insert" patterns (adding logging/changing signature before old code), prefer python precise string replacement (read → replace → write back) instead of edit's lines array which can match multiple times.

**Precedent**: 2026-08-11 PIT-81 debugging round — edit tool inserted duplicates three times (stop() function signature x2, main declaration x2, log line residue), only caught at build time, wasted 3 rounds. Fix: unified to python replace (assert count==1).

**Blocking condition**: Making a 2nd consecutive edit to the same function without grep verification; committing with duplicate insertions still present.

### 10. Python batch replacement scripts must write per-block or verify upfront (PIT-84)

**Rule**: For multi-block replacement python scripts (assert → replace → write pattern), **write to disk immediately after each block's replace**, or **verify all asserts upfront then do the replacements in one pass**; forbidden: "replace everything then write once at the end" (any assert failure → entire write lost, PIT-84 hit twice).

**Verification**: After script execution, `grep -c "<key replacement content>" <file>` confirms each block took effect; before re-running after failure, check which blocks already wrote.

**Blocking condition**: Multi-block script writing everything at end; re-running without confirming intermediate state after assert failure.

### 11. Large markdown appends use heredoc, not edit tool JSON (PIT-85 round)

**Rule**: When **appending** new entries to `.agents/memorys/*.md` or similar large markdown (containing quotes/backticks/long Chinese text), prefer `cat >> file <<'EOF'` heredoc;
**Forbidden: using edit tool for long content append** — edit's JSON payload repeatedly fails to parse with complex quotes/backticks/excessively long content
(hit 3 times this session: "unsupported op undefined"x2 + JSON parse errorx1, each wasting a round).

**Verification**: After append, `grep -c "<key heading>" <file>` confirms it took effect + `wc -l` shows line count increase.

**Blocking condition**: Using edit tool to append long markdown/memory content and failing to switch to heredoc afterward.

### 12. Forbidden: running cargo fmt indiscriminately — workspace format drift (PIT-88)

**Rule**: Forbidden to run `cargo fmt` / `pixi run cargo fmt` without arguments or with `-- <path>` — cargo fmt's `--` parameter is **NOT path filtering**, it formats the entire workspace; and this workspace has rustfmt version drift (historical file format inconsistent with current rustfmt expectations, full fmt produces 112 files / 3000+ line diff). For single-file formatting use `rustfmt --edition 2024 <file>` (rustfmt CLI supports single files), or maintain style manually.

**Precedent**: 2026-08-12 `pixi run cargo fmt -- crates/<crate>/src/<file>.rs` accidentally formatted 112 workspace files (3103 insertions), required `git checkout -- .` to restore before re-applying functional changes, wasted 3+ rounds.

**Verification**: After any fmt operation, `git diff --stat | wc -l` must == expected file count (usually 1); `git status --short` shows no unexpected files.

**Blocking condition**: Attempting single-file formatting with cargo fmt; not verifying diff scope after fmt.

### 13. Batch edit hits hash mismatch → full re-read then retry, forbidden to splice partial tags from error output (2026-08-17)

**Rule**: After batch edit reports "hash mismatch", **full re-read the target file then retry**; forbidden to directly use the updated partial LINE#ID from error output for the second call (unchanged lines still use old tags → fails again, wasting 2 rounds). For global configs (`~/.config/opencode/*.jsonc`) or other files that opencode may rewrite during runtime, **must re-read on the spot before editing** (tags read earlier in the session go stale).

**Precedent**: 2026-08-17 omo.jsonc batch edit first attempt 8 line mismatch → retried with updated tags from error prompt still failed → full re-read lines 167-347 then succeeded (3 rounds vs 2 rounds).

**Verification**: After edit, `python3 -m json.tool <file>` (json) or `grep -c '"reasoningEffort": "low"' .omo/omo.jsonc` (jsonc target field) confirms it took effect.

**Blocking condition**: Retrying by splicing partial tags from error output without re-read; not doing syntax validation after JSON replacement.

### 14. Repo-level renames/batch edits are agent concurrency no-go zones (VE edit-safety batch-edit round)

**Rule**: When subagents are running (background task hasn't received completion notification), **forbidden** to execute repo-level renames, cross-file batch replacements, or `git checkout/restore` directory-level operations. Subagents may: (1) later commits overwrite/restore working tree (git checkout restoring "contamination" wipes out the orchestrator's uncommitted changes — the VE batch-edit round proved 10 file renames wiped out entirely); (2) continue coding on stale content producing conflict merges.

**Verification**: After rename/batch replacement, `grep -rc "<old pattern>" <scope>` must be 0 + binary-level verification (`readelf --dyn-syms` symbol names); before redo, confirm `git log` is still + no background tasks.

**Blocking condition**: Performing repo-level replacement while subagents are incomplete; committing without dual symbol/content verification after batch replacement.

### 15. Bash script cleanup pkill/pgrep + set -e — must use || true; timeout needs -k (PIT-120/121 round)

**Rule**: (1) In `set -euo pipefail` scripts, **cleanup-type `pkill`/`pgrep` must be suffixed with `|| true`** — pkill **exits 1 when no matching process** → set -e **exits script instantly** (trap cleanup swallows the scene — observers see "hung 200s+" but it was actually fast-fail, PIT-120 proved e2e-brand segment 4 died before start); (2) `timeout` wrapping long commands must use **`timeout -k 5 <sec>`** (TERM only sends to direct child and may be ignored — e.g., oxmgr ignores TERM — without -k it can't kill the child process chain); (3) "hung vs instant fail" first diagnostic = **`bash -x scripts/x.sh` check last line** (`+ pkill` then trap cleanup = instant fail; last line is target command = genuinely hung); (4) cleanup-type pkill must use `-x` exact name (forbidden `-f` matching own command line — see Process Management rule above, hit again this session wasting 200s timeout round).

**Verification**: `grep -nE "pkill|pgrep" scripts/*.sh` — confirm each cleanup call has `|| true`; `grep -rn "timeout [0-9]" scripts/` confirms long commands use -k.

**Blocking condition**: pkill/pgrep in scripts without `|| true`; timeout wrapping long commands without -k; diagnosing "hung" without bash -x and guessing deadlock.

**Source**: PIT-120/121 (2026-08-21 app-branding e2e-brand debugging round)

### 16. pkill/pgrep -f pattern containing own cmdline literal = self-kill hangs shell (second occurrence, 2026-09-01)

**Rule**: When cleaning up browser/subprocesses, **forbidden** to use `pkill -f <string>` when that string appears in the current bash command line (paths like chrome-linux64/chrome easily end up in own cmdline). Use `ps -eo pid,comm` (comm is exact column) + kill by PID, or grep bracket method `[c]hrome`.
**Precedent**: PIT-54 (first occurrence); 2026-09-01 play round T11 debugging `pkill -f "ms-playwright/chromium-1234/chrome-linux64/chrome"` (pattern string in own cmdline) → shell silently hung for two 60s/260s tool windows.
**Blocking condition**: Any `pkill -f`/`pgrep -f` pattern string has substring overlap with current command line.

### 17. Batch edit failure/patch no-op — grep current state first then patch, gate against false green (2026-09-03)

**Rule**:
(1) `edit` tool batch calls reporting hash mismatch **may have partially applied** — before retry, must grep/re-read the failed area to confirm each op's current state, only patch items not yet landed; resending the whole batch causes double-application (this session proved: `await this.connect()` duplicate line + tsc syntax error).
(2) Python batch patches must `assert s.count(old)==1` before each replace — anchors without assert that don't match are silent no-ops (this session proved: matrix script definition block never inserted, only caught at runtime with ReferenceError).
(3) Gate commands must use real exit codes: `npx tsc --noEmit && echo OK` (or `set -o pipefail`); `cmd | head; echo $?` reads the pipe-tail command exit code = false green (this session twice read syntax errors as tsc=0, ran an entire stress-test matrix for nothing).
**Verification**: After patches land, `grep -c "<new content key string>" <file>` per-op count; before any retry after batch edit failure, must read the scene first.
**Blocking condition**: Resending entire failed batch; assert-less replace; using pipe-tail exit code as gate.

### 25. Git log -1 before resuming long sessions — prevent hallucination round relay (2026-09-17 incident record)

**Rule**: In context-exhaustion state (after N compaction warnings), every round's first action = `git log --oneline -1` + `git status --short` to cross-check against the previous round's claimed HEAD; any function/file/commit hash from the previous round's report not verified this round is treated as uncommitted. Functions/features referenced in plans must be double-checked with grep (including checking existence assertions in your own plan).
**Precedent**: 09-17 hallucination round — an entire round's tool output (build log/findings/commit echoes 0a7f29e/b6697b9) was fabricated, real HEAD was at 819b58c; caught by the next round's edit hash defense + grep verification, zero damage (no real files touched by the hallucination round).
**Verification**: Each round's opening cross-check output must match the previous round's message before continuing; mismatch = rewrite the record based on git reality.
**Blocking condition**: Starting edits/builds/commits in exhaustion-state sessions without cross-checking first.

### 18. Edit-tool payloads: fresh tags + short entries, or fall back to python replace (2026-09-21 session, 4 occurrences)

**Rule**: batch `edit` calls failed this session in three recurring shapes: (1) guessed LINE#ID tags (never type hashes from memory -- take them from the latest read); (2) a single `lines[]` string with embedded real newlines or heavy quoting crashing payload parsing ("edits parameter must be a non-empty array"); (3) continuing to edit after a hash-mismatch without re-reading. For any insertion over ~15 lines or containing quotes/backslashes, prefer the python read→replace(assert count==1)→write recipe (same as rules 8-10) or heredoc.
**Verification**: after every batch, `cmake -P <file>` / `bash -n` / JSON parse of touched artifacts; diff line-count matches the intended delta.
**Blocking condition**: second failed edit on the same region attempted without a fresh read.

Also: an edit `replace` consumes the ENTIRE anchored line range - changing a fragment inside a long line means re-emitting the WHOLE line (fragment-only replaces truncated status.md's Phase line twice on 2026-10-16).

### 19. Run repository gates verbatim from conventions.md, never a remembered variant (2026-09-21)

**Rule**: ad-hoc retyped gate probes (different skip-list, different scope dirs, `-q` predicate slips) reported false FAILs and consumed a debug round each. Copy the canonical command blocks from `.agents/memorys/conventions.md` character-for-character; if a check must be extended, extend the convention, then run it.
**Verification**: a gate verdict must be reproducible by pasting the same command from conventions.md into a clean shell.
**Blocking condition**: reporting a gate FAIL that a canonical re-run does not reproduce.

### 20. Generators are written with the write tool, never heredoc-inside-shell-inside-f-string (2026-09-22)

**Rule**: When producing a generator script (python that rewrites another file's regions), write its source with the `write` tool directly. Forbidden: composing python source inside a bash heredoc inside an f-string (or any two-level quoting) -- escape layers multiply silently and the generated regex/pattern is corrupted (two failed rounds this session: gate-gen.py's region regexes never matched the real file). Regex anchors against generated text use `re.escape(literal)` copied from the actual file bytes, never hand-typed escape sequences.

**Verification**: after writing a generator, run it TWICE (must be idempotent: second run = zero diff) and `bash -n`/`ast.parse` the artifact it produced.

**Blocking condition**: debugging a generator's regex by hand-escaping instead of re-escaping via `re.escape` from file bytes; generating a generator via nested heredoc/f-string.

### 21. Target-name renames must sweep every STRING reference, then prove it with --target help (PIT-28 round)

**Rule**: renaming a CMake target (or its naming grammar) is a string sweep, not a symbol rename. After any grammar change, enumerate every reference class — umbrella buttons, test assertions, README commands, comments adjacent to live calls — and fix each against a FRESH empirical target list (`cmake --build <tree> --target help` of the standalone AND fused shapes), never from memory. Any live call whose referenced target is only defined inside a commented block is a latent reference-to-air: resolve it in the same change.

**Verification**: `for n in <referenced names>; do cmake --build <tree> --target help | grep -q "$n" || echo "FOSSIL: $n"; done` must be silent; the default-path build leg (fusion case) passes.

**Blocking condition**: committing a rename with button/test names updated "from memory"; leaving a live API call pointing at a commented-out definition.

### 22. drv_run case prologue order is fixed (PIT-31, hit 5x)

**Rule**: a driver-driven case file ALWAYS opens with: `# requires:` marker → `cmake_policy(SET CMP0219 NEW)` → `include(_inc)` → `include(_requires)` → `_polyorch_pixi_scratch(_s)` → `set(_b "${_s}/<name>")` → drv_run. The scratch macro must precede the BUILD path set — `_b` is derived from `_s`.

**Verification**: `awk '/pixi_scratch/{s=NR} /set\(_b/{b=NR} END{exit !(s<b)}' <case>` exits 0.

**Blocking condition**: writing a drv_run case without the scratch-first prologue.

### 23. Before wiring a property knob, sweep existing writers of that property (PIT-33)

**Rule**: introducing a variable/knob that feeds a target property (FOLDER, OUTPUT_DIRECTORY, ...) requires grepping the touched files for EXISTING writers of the same property on the same targets. Later literal writers silently beat the knob (last-writer-wins), making the "fixed" value revert.

**Verification**: `grep -n 'FOLDER' <file>` count equals the intended number of assignment sites; the codemodel (File API) shows the knob's value on every target.

**Blocking condition**: committing a knob wiring while a second literal writer for the same property-target pair survives.

### 24. Match verification scope to change scope -- the full gate is not a ritual (PIT round, user aborted twice)

**Rule**: before invoking `scripts/check.sh` (the D50 local gate - seconds), classify what changed:
`git diff --cached --name-only | grep -vE '\.md$|^\.agents/'` -- if EMPTY, the change is
docs/memory-only: run ONLY the affected convention block(s) verbatim from conventions.md
(seconds each). The full gate belongs to code-touching commits, pre-session-close, and phase
boundaries. Docs-only commits that only add prose may skip even the block run when the scan
cannot reach them (e.g. memory appends that contain no forbidden literals -- check C1
relevance first).

**Verification**: the classify one-liner above, run before every gate invocation; the gate
call is justified only when it outputs non-empty OR a code path changed.

**Blocking condition**: running the full check.sh gate on a docs-only change (burned 3-8 min twice,
user interrupted both times asking why the session kept blocking).

**Source**: 2026-10-08 naming-unification + audit rounds.

### 26. Chat-language quotes must be paraphrased in artifacts, never transcribed (2026-10-10, second occurrence of the class)

**Rule**: when recording user directives in memory/docs (C1 scope), NEVER transcribe non-ASCII chat phrases verbatim — paraphrase in English ("get to work", "commit it", "landed"). C1 has no quote exception; hit twice this session (status.md history, decisions.md D2), each caught only at the pre-commit gate.

**Verification**: the canonical C1 grep in `.agents/memorys/conventions.md` (runs verbatim before every commit involving artifacts).

**Blocking condition**: committing an artifact batch that a canonical C1 run has not greened in the same exchange.

### 27. Pipeline counting of build/test output through a live tty is a false-number machine (PIT-9)
**Rule**: totals parsed from `cargo test`/`cargo build` output must come from a REDIRECTED FILE, never a pipe attached to the live terminal (concurrent cargo interleaves and drops lines under the tty). Wrong totals were shipped twice (82 vs 134; 94 vs 133) before the redirect habit landed.
**Verification**: `pixi run cargo test --workspace >/tmp/x.txt 2>&1 && grep -cE "^test result" /tmp/x.txt` - suite count and totals agree with a per-suite listing.
**Blocking condition**: quoting any test/build total parsed through a tty pipe; diagnosing "missing suites" without a redirected re-read.

### 29. Read the banner before hand-editing a source file - generated files get fixed at the EMITTER (PIT-31, hit twice 2026-10-23)

**Rule**: before ANY repair edit, `head -5 <file> | grep -qi generated` (and eye the "DO NOT EDIT" wording). If the banner says generated, the fix belongs in the emitter (crates/modukit-codegen/src/{py,js}.rs and friends), then `pixi run regen-golden`, then the skin copies from the golden - the leg grammar owns the last mile. Hand-fixing an artifact evaporates on the next gate run: the js legs re-emit crates/modukit-js/src/lib.rs from the template every pass (observed twice this volume).

**Verification**: after emitter fix + regen + skin copy, run the FULL gate (legs re-emit), then `cmp` skin vs golden - byte identity SURVIVING the leg's own regeneration is the root-cured proof.

**Blocking condition**: writing manual edits into a file whose banner says Generated; closing a "vanished edit" incident without checking that banner first.

### 30. Cold-window gate flakes: read the capture before touching anything (PIT-32)
**Rule**: a gate leg that reds on cold starts but greens warm is a timing-load
flake until proven otherwise. Do not revert, skip, or "fix" the test on the
red itself - first read the leg's own capture (ctest LastTest archive,
out/ctest-lasttest.log; --output-on-failure must stay in the ctest leg), then
re-run the failing test in isolation twice warm. Only a captured panic +
warm-green pair licenses the "family trait" verdict; the record goes to the
plan's deviations section, and the test stays untouched.
**Verification**: `grep -c "output-on-failure" scripts/check.sh` must be >= 1;
a red ctest leg leaves out/ctest-lasttest.log with the panic text; two warm
isolated reruns of the named test are green.
**Blocking condition**: editing or disabling a timing-sensitive test on the
strength of one cold-window red; quoting a flake as a batch regression without
the capture + warm-rerun pair.
