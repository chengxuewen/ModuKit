# ModuKit state and gap analysis - 2026-12-17 (post adoption-last-mile)

> STATUS: dated analysis snapshot, not a plan of record. Measured against the
> tree at `6ee0f74` (2026-12-17), after adoption-last-mile B1-B6 closed and
> `bash scripts/check.sh` went green (`ok=37 skip=1 fail=0`, recorded in
> `docs/plans/adoption-last-mile/PLAN.md` section 10). It narrows the earlier
> 2026-12-17 snapshot to the post-last-mile position; the earlier file stays
> an append-only historical record for that round.

## 0. One-line position

The P0 and P1 gaps from the pre-last-mile analysis are closed and covered by
standing legs. What remains is the explicit section 7 follow-up list from the
adoption-last-mile plan: two language wrap examples, a generated per-language
API reference, the script-runner relocation policy, `dl` visibility in the
read-only tools, and tutorial navigation. P2 items stay trigger-gated.

## 1. Landed since the prior snapshot (evidence)

| Batch | Commit | Landing evidence |
|---|---|---|
| B1 | `d2b0505` | dated gap snapshot; living-doc corrections; tutorial citation, feature-gallery, bare-filename and v1-ledger checks with self-tests |
| B2 | `52621a4` | five tool binaries installed under `<prefix>/bin`; missing-packer configure error; doctor tool rows; installed-prefix CLI proof |
| B3 | `fd4ce5b` | `modukit-bundle pack --manifest` script/exe mode; verify rejects unlisted artifacts; py/js lifecycle leg |
| B4 | `50da82e` | install-root `modukit-host --root`; atomic `active` / `update.pending` markers (D125); promotion/refusal leg |
| B5 | `47f731e` | status/graph inputs and formats; host `--log-file`; offline config CLI + boot config load; replay into booted deployment; composed C++ example; tutorials 09-15 |
| B6 | `0ed98ac` | `modukit new rs` scaffold + sabotage leg; installed Python/JS bindings; out-of-tree external hosts; language matrix; tutorial 16 |
| hygiene | `422d450` | clippy clean; replay demo start-timeout hardening |

Full local gate at `6ee0f74`: `scripts/check.sh` green with `ok=37 skip=1
fail=0` (the skip is `book-check` with no built book tree). The working tree is
clean.

## 2. Remaining gaps (prioritized)

### P1 follow-ups - actionable, user-facing

| # | Gap | Evidence at snapshot | User impact |
|---|---|---|---|
| F1 | No C++ existing-library wrap tutorial or example | `docs/tutorials/07-wrap-your-library.md:8,24,80` covers only C and Python; `examples/` has `wrap-c-library/` and `wrap-py-app/` only | A C++ team sees the C++ fixture and host demo, not how to wrap a library it already owns |
| F2 | No JS library wrap example | `docs/tutorials/05-embed-from-your-language.md:157-165` lists "JS library wrap example" as a remaining follow-up; no `examples/wrap-js-app/`; tutorial 07 has no JS part | A Node team can run a script bundle or host, but has no worked wrap path |
| F3 | No per-language API reference for C, C++, Python, JS | `docs/reference/` has no API pages; only Rust rustdoc is indexed by `scripts/gen-llms-txt.sh`; `contracts/modukit_embed.h` defines the 26-verb embedding face, and `docs/modules/` are conceptual deep dives; D79 K5 rules out a hand-copied reference (`.agents/memorys/decisions.md:754`) | Embedders must read the header, generated goldens, and tutorials to learn a verb signature in their language |
| F4 | Script-bundle runner relocation policy unresolved | `docs/tutorials/06-script-bundles.md:15-18` states the runner must be an absolute existing path; `crates/modukit-core/src/executor_proc.rs:261` checks `Path::new(&exe).is_file()`; scaffold renders an absolute path at scaffold time (`crates/modukit-cli/src/scaffold.rs:258-295`) | Moving a bundle or host root to a machine whose interpreter lives elsewhere requires editing the manifest; no documented policy or stronger check |
| F5 | `modukit status` / `graph` refuse `dl` manifests; `modukit-host` is exe-only; no composite executor | `crates/modukit-cli/src/ops.rs:4-5,357-360,587-590`; `crates/modukit-runtime/src/host.rs:8-9`; `docs/modules/03-lifecycle-state-machine.md:73` ("No composite executor: the deploy DAG is exe-only"); D121 O3 ruling keeps mixing dl+exe out without a creditor (`docs/plans/panel-correctness-pass/PLAN.md:394,568`) | An in-process (`dl`) bundle cannot be inspected with the read-only operator tools; mixed-placement deployment has no host path |
| F6 | Tutorial navigation is flat and the band table omits Rust | `docs/tutorials/README.md:27-34` lists C, C++, Python, JS but not Rust; `book/toc.toml` keeps every tutorial in one `Tutorials` group; the panel's own ceiling note says the toc splits into sub-groups past ~9 pages (`docs/reference/framework-gap-matrix.md:58-59`) | Sixteen chapters are harder to browse by role, and the newest band is missing from the quick band-choice row |

### P2 - trigger-gated, not this round

Trust/signing/capability hard-check/quotas plus the H2 install-probe fix;
native Windows PAL; online attach/live control; watch/TUI, DAP, OTLP/Prometheus,
distributed trace; retention tiers/quota/sharding and generic Foxglove
config/writeback; Stage-5 remote/WebRTC/Zenoh, UI compositor, I420 media, hard
real-time, OTA/registry/fleet, C#/Lua/QuickJS/WASM.

### Maintainer and non-code items (outside a product round)

Architecture review (`docs/architecture.md` plus `docs/modules/00-11`) and the
state-gap analysis review; the Windows naming/scaffold run from
`docs/plans/adoption-closeout/PLAN.md`; the K7 v1-STABLE note; the armed
MediaServo wiring-hearing proposal; benchmark section 7 debts; the whitepaper
wording and China-mirror maintainer calls; CodeBuddy restart visibility.

## 3. Gap by user path (plain language)

1. **Newcomer**: can install, scaffold all bands, and follow tutorials 01-16.
   Navigation is one flat list and the band-choice table does not name Rust
   (F6); the API surface still points at headers and generated files (F3).
2. **C++ author**: has the native C++ fixture, host demo, and composed app,
   but no worked "wrap my existing library" chapter or example (F1).
3. **JS author**: can write a script bundle and host, but has no worked
   "wrap my existing module" example (F2).
4. **Script-bundle author / operator**: can pack, install, update and run, but
   moving an installed bundle to a host with a different interpreter path is
   not specified (F4).
5. **Operator**: can inspect and control exe deployments; an in-process `dl`
   deployment cannot be inspected by `status` or `graph` (F5).

## 4. What this analysis feeds

A follow-up round (slug candidate `adoption-followups`) that closes F1-F6
without reopening the frozen v1 surface and without firing any P2 trigger. The
decision points for that round, with options, sources, impact and
recommendations, live in `docs/plans/adoption-followups/HEARING.md`; the draft
plan is `docs/plans/adoption-followups/PLAN.md`.
