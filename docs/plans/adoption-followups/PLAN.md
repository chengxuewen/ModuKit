# Adoption follow-ups - plan of record

> STATUS: PLAN OF RECORD v2, EXECUTED (B1-B5), 2026-12-17. The nine design
> points for this round were adjudicated by the maintainer one by one on
> 2026-12-17 (ledger in section 1; detail in `HEARING.md`). Every ruling
> matched the recommended option. This round closes the actionable section 7
> follow-ups from the adoption-last-mile round; P2 items stay trigger-gated.
> Every batch landed with a standing gate leg; the round closed with the full
> local gate green on a normal machine (section 10).

## 0. Why this round

The adoption-last-mile round closed every P0 and P1 gap in the pre-round
snapshot and left the full gate green (`ok=37 skip=1 fail=0`). Its section 7
left six user-facing follow-ups explicit: C++ and JS existing-library wrap
examples, a complete per-language API reference, the script-bundle runner
relocation policy, `dl` visibility in the read-only operator tools, and
tutorial navigation. The post-round analysis at
`docs/reference/state-gap-analysis-2026-12-17-followups.md` records each
one with evidence at `6ee0f74`.

This round closes those follow-ups without reopening the frozen v1 surface,
without building a composite dl+exe executor under the recommended ruling,
and without starting any P2 item ahead of its trigger.

## 1. Adjudication ledger (2026-12-17, user-adjudicated one by one)

| # | Decision | Ruling | Consequence |
|---|---|---|---|
| 1 | Round scope | **A** | Close the six actionable follow-ups F1-F6 in one ordered round; P2 stays trigger-gated |
| 2 | Analysis snapshot placement | **A** | Keep `docs/reference/state-gap-analysis-2026-12-17-followups.md` as the dated baseline and register it in the reference roster |
| 3 | C++ wrap example shape | **A** | Reuse the vendored cJSON behind a C++ adapter bundle and C++ host; no new vendor dependency |
| 4 | JS wrap example shape | **A** | Mirror the Python wrap pattern with a local pure-JS module and the wire skin; no npm dependency |
| 5 | Per-language API reference | **A** | Generate per-language reference pages from `contracts/modukit_embed.h` plus generated binding metadata, with a regen-diff gate |
| 6 | Script runner policy | **B** | Accept absolute paths and bare command names resolved via PATH; a path with a separator must be absolute |
| 7 | `dl` visibility and host boundary | **A** | Add `dl`-only support to `modukit status` / `graph`; mixed sets still refuse; host stays exe-only; no composite executor |
| 8 | Tutorial and book navigation | **A** | Split the tutorials into learning-path sub-groups and add Rust to the band-choice table |
| 9 | Plan placement | **A** | New independent round at `docs/plans/adoption-followups/`, registered in the plans README active table |

The nine adjudications were walked one by one and ruled on 2026-12-17 in the
order A, A, A, A, A, B, A, A, A. Every ruling matched the recommended option,
so the batch baseline in section 3 stands as written. No adjudication was
skipped or deferred. Execution starts only after explicit maintainer
authorization.

## 2. Scope and non-goals

### In scope

- F1/F2: worked wrap examples and tutorial sections for C++ and JS.
- F3: generated per-language API reference for the embedding face (C, C++,
  Python, JS) with a freshness gate.
- F4: one documented script-bundle runner policy covering absolute paths,
  PATH-resolved names and refusal of relative-with-separator paths.
- F5: `modukit status` / `modukit graph` accept `dl`-only deployments and keep
  mixed placements explicitly refused.
- F6: tutorial/book navigation grouped by visiting path, plus the Rust row in
  the band-choice table.
- Dated analysis registration and round/plan status bookkeeping.

### Out of scope for this round

- P2 items: trust/signing/capability/quotas plus the H2 install probe; native
  Windows PAL; online attach/live control; watch/TUI, DAP, OTLP/Prometheus,
  distributed trace; retention tiers/quota/sharding; generic Foxglove
  config/writeback; Stage-5 remote/WebRTC/Zenoh, UI compositor, I420 media,
  hard real-time, OTA/registry/fleet, C#/Lua/QuickJS/WASM.
- A composite dl+exe executor and mixed-placement `modukit-host` deployment
  (D121 O3 keeps it out unless a named creditor appears).
- Maintainer-only work: architecture and state-gap reviews, the Windows
  naming/scaffold run, the K7 note, the MediaServo hearing, benchmark debts.
- PyPI/npm distribution packaging and the whitespace-free package-manager
  question.

## 3. Work packages and order

Order: B1 -> B2 -> B3 -> B4 -> B5. B1 lands the two language wrap proofs; B2
adds the generated reference; B3 changes the runner policy; B4 widens the
read-only tools to `dl`; B5 finishes navigation and closes the round. Each
batch leaves the workspace green and can be reverted on its own. B1 and B2
are serial to avoid overlapping tutorial/reference edits; B3 and B4 are
independent of each other and of B1/B2 except for shared docs rows.

### B1 - C++ and JS library wrap examples (F1, F2)

**Landing**

- Add a C++ existing-library wrap example (recommended shape: a C++ adapter
  over the already vendored cJSON, with a C++ host using the installed
  package) and a JS library wrap example (recommended shape: a local pure-JS
  module plus a wire-skin adapter over the script runtime).
- Extend tutorial 07 with C++ and JS parts alongside the existing C and Python
  halves, citing source with `path` + `symbol` + snippet anchors.
- Add `scripts/demo-wrap-cpp.sh` and `scripts/demo-wrap-js.sh` as standing
  legs, wire them into `scripts/check.sh --list`/execution and regenerate
  `CONSTRAINTS.md` through the agent sync; re-run the affected example
  entries in `examples/README.md` and `docs/features.md`.
- Update the language support matrix and the tutorial index; remove only the
  follow-up labels that this batch actually closes.

**Decisive proof and gate**

- Each new leg builds, packs, verifies, installs, runs the host/service call
  and uninstalls in a clean scratch directory, with one named sabotage lever
  that must redden the leg (tampered artifact, wrong service/method, or
  bogus runner).
- Tutorial citation check validates the new source anchors; feature-gallery
  check validates the new demo rows.

**Acceptance**

- A C++ team can follow tutorial 07 to wrap an existing library and run the
  result through the package; a Node team can follow the JS part and complete
  the same script-bundle lifecycle.

**Rollback**

- Additive examples, tutorial sections and legs; revert the batch commit and
  remove the gallery/README rows. No runtime or ABI change.

### B2 - Generated per-language API reference (F3)

**Landing**

- Add one generator that reads `contracts/modukit_embed.h` and the generated
  binding metadata/goldens and emits per-language reference pages for C, C++,
  Python and JS under `docs/reference/api/` (or the agreed ruling's placement).
  Pages list every embedding verb with its signature, direction (input/output),
  return channel and error-code dictionary, plus the rung boundary between the
  in-process and exe-supervisor verbs.
- Add a regen-diff gate script with a self-test (planted stale page -> RED,
  regenerated -> GREEN) and wire it into `scripts/check.sh` and
  `CONSTRAINTS.md`.
- Link the reference from tutorials 05/16, `docs/features.md`, `docs/env.md`
  and the reference roster; keep Rust's rustdoc pointer distinct.

**Decisive proof and gate**

- Running the generator on the clean tree produces byte-identical pages; a
  planted stale signature or missing verb reddens the gate.
- The generated pages cover the full embedding face and its enum/code mirrors.

**Acceptance**

- A user of any of the four languages can find a verb signature, its return
  code meaning and the rung boundary in one generated page, and the page
  cannot drift silently from the contract.

**Rollback**

- Docs and a generation/check script only; revert the batch commit and drop
  the new navigation links. No runtime or ABI change.

### B3 - Script-bundle runner relocation policy (F4)

**Landing**

- Implement the adjudicated policy. Under recommended ruling B: a runner value
  with a path separator must be absolute and exist; a bare command name is
  resolved through PATH at the spawn gate with a clear typed failure when not
  found; relative paths with separators are refused before spawn.
- Update manifest/packer validation, scaffold output and doctor checks to
  match the ruling; update tutorial 06 and module 01/05 wording; keep existing
  absolute runners valid.
- Extend the script-lifecycle leg with the policy cases: bare name found,
  absolute path, missing runner, relative-with-separator refusal, and a
  relocated bundle/host case that proves the chosen policy.

**Decisive proof and gate**

- The lifecycle leg proves each accepted and refused runner shape with the
  negative cases observed RED; `demo-script-lifecycle` and any new case stay
  green in `scripts/check.sh`.

**Acceptance**

- A script bundle can move to a host whose interpreter is on PATH when the
  manifest uses a bare name; pinned absolute paths still work; unsafe or
  missing shapes fail with a clear message.

**Rollback**

- Revert the batch commit to the absolute-only rule; the tutorial, scaffold
  and doctor wording revert with it. No v1 ABI change.

### B4 - `dl` read-only visibility and mixed-placement boundary (F5)

**Landing**

- Under recommended ruling A, `modukit status` and `modukit graph` accept
  `dl`-only manifest sets / install roots and boot them on the in-process
  executor to produce the same read-only snapshot and graph views; the
  declared view works from manifests without booting.
- Mixed `dl` + `exe` inputs still refuse with an explicit message naming the
  placement boundary and the follow-up; `modukit-host` stays exe-only and no
  composite executor is added.
- Update `docs/modules/01-bundle-placement-model.md`,
  `docs/modules/03-lifecycle-state-machine.md`,
  `docs/modules/10-observability-and-debugging.md`, tutorials 11/15/16,
  `docs/features.md` and the capability notes so the boundary stays honest.
  Record a decision entry only if the ruling changes a standing boundary.

**Decisive proof and gate**

- A standing leg (extend `demo-ops-status.sh` / `demo-ops-graph.sh` or add a
  focused leg) covers a real `dl` bundle through status text/JSON and graph
  text/JSON/dot/mermaid, plus negative proof that a mixed dl+exe set refuses
  explicitly and that the exe-only host behavior is unchanged.
- No existing exe path regresses; `modukit-host --root` behavior stays as
  delivered in B4 of the prior round.

**Acceptance**

- An operator can inspect an in-process `dl` deployment with the read-only
  tools; the mixed-placement refusal is explicit and matches the docs/host
  boundary; no composite executor is implied.

**Rollback**

- Revert the batch commit; status/graph return to refusing `dl` manifests.
  No v1 ABI or install-layout change.

### B5 - Tutorial navigation, docs sync and round closeout (F6)

**Landing**

- Split `book/toc.toml` and `docs/tutorials/README.md` into learning-path
  sub-groups (for example getting started, authoring, operating, reference)
  while keeping every existing chapter once and its number stable; add Rust
  to the band-choice table and learning paths.
- Update `docs/features.md` rows, `examples/README.md`, the reference roster,
  and any tutorial cross-links touched by B1-B4; keep `check-doc-recon`,
  `check-promises`, `check-doc-refs`, `gate-i18n` and feature/tutorial checks
  green.
- Write the execution ledger in section 10 of this plan, update the plans
  README row and status/history memory at batch close per C5, and record the
  full gate's `ok/skip/fail` counts.

**Decisive proof and gate**

- Book toc validation (chapter census/order) passes; docs gates pass; the
  full `bash scripts/check.sh` is green on a normal machine, with any skip
  named.

**Acceptance**

- The tutorial index lets a newcomer, author, embedder and operator find a
  path without scanning sixteen flat entries; the round ledger records every
  batch commit and the full gate counts.

**Rollback**

- Docs-only; revert the batch commit. Plan/status memory changes follow the
  same revert.

## 4. P2 trigger table (recorded, not executed in this round)

| Item | Current status | Trigger / owner | This round |
|---|---|---|---|
| Trust/signing/capability hard-check/quotas + install-probe fix | Doctrine only; H3 fixed; H2 install dlopen probe remains open | First untrusted-tier bundle; H-untrusted hearing | Not executed; keep docs honest and preserve trigger wording |
| Native Windows PAL | Kernel/runtime/transport Unix-hardwired; packaging face Windows-ready | First real Windows creditor; H-windows | Not executed; docs keep the Linux/WSL limit explicit |
| Online attach / live control (start/stop/restart/reap) | Read-only O1/O2 closed; live control deferred | Real operator creditor + hearing | Not executed |
| watch/TUI, DAP, OTLP/Prometheus, distributed trace | Design/roadmap only | Named operator/fleet creditor | Not executed |
| Retention tiers/quota/sharding, event/log recording, generic Foxglove config/writeback | Recorder/replay basics only | Real retention/ops need | Not executed |
| Composite dl+exe executor / mixed-placement host | Explicitly out under D121 O3 | Named mixed-placement creditor + decision record | Not executed; B4 only widens read-only `dl` visibility |
| Stage-5 remote/WebRTC/Zenoh, UI compositor, I420/media, hard real-time, OTA/registry/fleet, C#/Lua/QuickJS/WASM | Roadmap/trigger-gated | Named architecture creditors | Not executed |

## 5. Round acceptance and verification

1. Every batch has a standing leg in `scripts/check.sh --list` and its
   generated `CONSTRAINTS.md` entry; new checks are observed RED once before
   being trusted (C0).
2. Tutorial 07 covers C, C++ and JS wrapping with source-anchored citations;
   the new legs prove pack / verify / install / run / uninstall.
3. `docs/reference/api/` (or the ruled location) is generated from the
   contract originals, covers the embedding face per language, and a stale
   page reddens its gate.
4. The runner policy has one documented rule and tests for accepted and
   refused shapes; relocation behavior matches the ruling.
5. `modukit status` / `graph` accept `dl`-only deployments and refuse mixed
   sets explicitly; `modukit-host` and the no-composite boundary stay honest.
6. Tutorial/book navigation is grouped by learning path and includes Rust.
7. Full `bash scripts/check.sh` is green on a normal machine; `ok/skip/fail`
   counts are recorded in section 10; `status.md`/history memory updates land
   at close (C5).

## 6. Risks and rollback

- **Scope creep into P2**: each batch names its boundary; a proposed P2 change
  sends back to a hearing/plan revision instead of entering a batch.
- **Overlapping docs edits**: B1 and B2 are serial; B3/B4/B5 touch separate
  docs sections and re-run docs gates. Any shared file (`docs/features.md`,
  tutorials README) is edited in one batch only.
- **Generated reference generator scope**: the generator consumes the existing
  header and binding goldens; if header comments cannot be parsed reliably,
  the batch stops and returns to the hearing rather than hand-editing pages.
- **Runner policy compatibility**: absolute runners stay valid under ruling
  B; the spawn gate's refusal cases are proved before docs claim portability.
- **dl read-only booting**: booting `dl` bundles executes bundle code in the
  CLI process exactly as the embedded host does; the batch documents that and
  keeps mixed placements refused instead of faking a union view.
- **Rollback**: each batch is a separate revertible commit; no frozen v1
  ABI/layout moves.

## 7. Open items and follow-ups (explicit)

- Composite dl+exe executor and mixed-placement host (out under ruling 7-A;
  needs a named creditor and a decision record).
- P2 trigger table in section 4.
- Maintainer review of `docs/architecture.md` + `docs/modules/00-11` and the
  state-gap snapshots.
- Adoption-closeout loose ends: Windows naming/scaffold run; K7 v1-STABLE
  note; armed MediaServo wiring-hearing proposal; benchmark section 7 debts;
  whitepaper wording and China-mirror maintainer calls; CodeBuddy restart
  visibility.
- PyPI/npm distribution packaging remains out of scope.

## 8. Change log

- 2026-12-17 v1 (draft): analysis snapshot
  `docs/reference/state-gap-analysis-2026-12-17-followups.md`; hearing with
  nine adjudication points; draft plan baseline uses the recommended options;
  awaiting maintainer rulings before execution.
- 2026-12-17 v2: nine adjudications walked one by one (A, A, A, A, A, B, A,
  A, A) and written back into section 1; every ruling matched the recommended
  option. Status is adjudicated, awaiting execution authorization.
- 2026-12-17 v3 (execution closeout): B1-B5 landed as separate commits;
  learning-path navigation groups and the `book-toc` gate closed the round;
  full `bash scripts/check.sh` green (`ok=41 skip=1 fail=0`); status/history
  memory updated (C5). Section 9 records the closeout, section 10 the ledger.

## 9. Round closeout (2026-12-17)

All five batches landed in order with standing gate legs and focused proofs:

- B1 added the C++ and JS wrap examples (`examples/wrap-cpp-library/`,
  `examples/wrap-js-app/`), demo legs `demo-wrap-cpp` and `demo-wrap-js`,
  tutorial 07 coverage and the language matrix row.
- B2 added `scripts/gen-api-reference.py` + `scripts/check-api-reference.sh`
  and generated `docs/reference/api/{README,c,cpp,python,js}.md` with a
  regen-diff gate (`api-reference`).
- B3 added the runner policy in `crates/modukit-core/src/runner.rs`, manifest
  validation and spawn resolution, and extended `demo-script-lifecycle`.
- B4 made `modukit status` / `graph` boot `dl`-only sets on the in-process
  kernel, refuse mixed placements explicitly, and extended the status/graph
  demo legs.
- B5 split tutorials into learning-path groups in `book/toc.toml` and
  `docs/tutorials/README.md`, added the Rust band row and API reference
  links, and added the `book-toc` gate with a planted-defect self-test.

Round acceptance (section 5): every new gate leg is registered in
`scripts/check.sh --list` and `CONSTRAINTS.md`, new checks were observed red
before green (C0), and the full local gate passed on a normal machine. The
first full run hit one transient `demo-ops-bridge` failure with no captured
output; the leg passed standalone and the immediate full rerun was green.
There were no changes to frozen v1 surfaces and no P2 work entered.

Open items stay as listed in section 7 (composite dl+exe host, P2 trigger
table, maintainer reviews, adoption-closeout loose ends, PyPI/npm packaging
out of scope).

## 10. Execution ledger (2026-12-17)

| Batch | Commit | Landing evidence |
|---|---|---|
| B1 C++ and JS wrap examples | `1f4f8e2` | `examples/wrap-cpp-library/` (vendored cJSON 1.7.18 + C++ adapter/host), `examples/wrap-js-app/`, `scripts/demo-wrap-cpp.sh`, `scripts/demo-wrap-js.sh`; check.sh + CMake twin census; tutorial 07 / matrix / features sync |
| B2 generated API reference | `8ecd820` | `scripts/gen-api-reference.py` (default/`--check`/`--self-test`), `scripts/check-api-reference.sh`, `docs/reference/api/` five pages; `api-reference` gate leg + selftests; tutorial 05/16 and env/features/reference roster sync |
| B3 runner relocation policy | `3e3cf72` | `crates/modukit-core/src/runner.rs`, `ManifestError::BadRunner`, manifest parse validation, spawn PATH resolution in `executor_proc.rs`, bare runner scaffolds, `demo-script-lifecycle` + `demo-cli` proofs; docs comments and tutorials sync |
| B4 dl read-only visibility | `af148ac` | `crates/modukit-cli/src/ops.rs` in-process kernel boot for dl-only, explicit mixed placement refusal; extended `demo-ops-status.sh` / `demo-ops-graph.sh`; modules 01/03/10 and tutorials 11/15/16 sync |
| B5 navigation + closeout | this commit | `book/toc.toml` learning-path groups, `docs/tutorials/README.md` groups + Rust row, `scripts/check-book-toc.py` + self-test, `book-toc` leg and selftest list, `CONSTRAINTS.md` sync, plan/status/history closeout |

**Final verification (normal machine, 2026-12-17):**
`bash scripts/check.sh` -> `check.sh: all green (ok=41 skip=1 fail=0)`; the
single skip is `book-check` (no built book tree). Focused runs during the
round: `pixi run cargo clippy --workspace --all-targets -- -D warnings`
green; `modukit-core` lib 96 tests, `modukit-cli` 11 tests green; 34
in-family gate self-tests green; `api-reference` and `book-toc` legs green.
