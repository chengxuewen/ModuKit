# Adoption follow-ups - hearing

> Date: 2026-12-17. Status: ADJUDICATED (A, A, A, A, A, B, A, A, A); rulings
> written into `docs/plans/adoption-followups/PLAN.md` section 1. Question:
> after adoption-last-mile B1-B6 closed (`d2b0505` ... `6ee0f74`, full local
> gate green `ok=37 skip=1 fail=0`), which of the section 7 follow-ups should
> the next round execute and how should each one be shaped? This hearing
> proposes nine adjudications; the analysis baseline is
> `docs/reference/state-gap-analysis-2026-12-17-followups.md`.

The frozen v1 surfaces stay untouched, P2 trigger items stay out of scope, and
every batch needs a standing gate.

## Roster of adjudications

1. Round scope.
2. Analysis snapshot placement.
3. C++ existing-library wrap example shape.
4. JS library wrap example shape.
5. Per-language API reference form.
6. Script-bundle runner relocation policy.
7. `dl` visibility and composite host boundary.
8. Tutorial and book navigation.
9. Plan placement and registration.

---

# Adjudication 1 / 9: Round scope

## Details
Decide how much of the remaining actionable follow-up list this round carries:
the wrappers and API reference for authors, the runner policy, `dl` read-only
visibility, and tutorial navigation. P2 items (trust/signing, native Windows
PAL, live attach, retention, remote carriers, and so on) are not in question.

## Options with Pros/Cons

**A. Close all six actionable follow-ups (F1-F6) in one ordered round**
- Pros: clears the explicit section 7 list in one coherent round; every item
  is user-facing; batches stay individually revertible.
- Cons: touches both docs/examples and runtime/CLI surfaces; needs careful
  serial ordering where docs overlap.

**B. Language and documentation follow-ups only (F1-F3, F6)**
- Pros: low-risk, mostly additive examples, generated docs and navigation.
- Cons: leaves operator gaps (F4, F5) unresolved and the section 7 list only
  half closed.

**C. Runtime and operator follow-ups only (F4, F5)**
- Pros: focuses on behavior changes and the operator path.
- Cons: leaves the user-facing wrap examples and API reference unfinished for
  another round.

## Sources
- `docs/plans/adoption-last-mile/PLAN.md` section 7 (explicit follow-up list).
- `docs/reference/state-gap-analysis-2026-12-17-followups.md` section 2
  (F1-F6 evidence rows).

## Impact
Scope determines the batch count and whether the round touches
`crates/modukit-core`, `crates/modukit-cli`, `crates/modukit-runtime`,
`examples/`, `docs/tutorials/`, and `docs/reference/` in the same round.

## Recommendation
**A**. It closes the six explicit follow-ups in one planned round while
keeping P2 trigger items untouched.

Reply: Adjudication 1 -- A / B / C (or state your own take)

---

# Adjudication 2 / 9: Analysis snapshot placement

## Details
Decide where the post-last-mile analysis lives. The repository convention says
dated analyses live under `docs/reference/` and are not plans; earlier
snapshots stay on disk as historical records.

## Options with Pros/Cons

**A. Add a new dated snapshot and register it in the reference roster**
- Pros: keeps evidence separate from the plan; the new snapshot is the B-batch
  baseline like the prior one; older snapshots remain untouched.
- Cons: one more reference file to keep linked.

**B. Keep the analysis only inside the plan and hearing**
- Pros: fewer files.
- Cons: mixes dated analysis with a plan of record and loses the reference
  roster entry.

**C. Append the new analysis to the 2026-12-17 snapshot**
- Pros: one file.
- Cons: breaks the append-only dated-snapshot practice; the older file is the
  historical record for the prior round.

## Sources
- `docs/plans/README.md` "Adding a round": dated analyses belong under
  `docs/reference/` and never enter the plans tree.
- `docs/reference/README.md:47-48` (existing snapshot roster rows).
- `docs/reference/state-gap-analysis-2026-12-17-followups.md` (new snapshot,
  measured at `6ee0f74`).

## Impact
Adds one `docs/reference/` page and one roster row; no runtime or plan-batch
impact.

## Recommendation
**A**. The analysis already exists as a dated snapshot; registering it keeps
the evidence trail consistent with the prior round.

Reply: Adjudication 2 -- A / B / C (or state your own take)

---

# Adjudication 3 / 9: C++ existing-library wrap example shape

## Details
Tutorial 07 currently teaches two wrap proofs: a C bundle over vendored cJSON
and a Python script bundle over a stdlib module. A C++ wrap path needs a
library to wrap and an adapter shape that stays inside the teaching budget.

## Options with Pros/Cons

**A. Reuse the vendored cJSON behind a C++ adapter bundle and C++ host**
- Pros: the pin, license and hashes already exist in
  `examples/wrap-c-library/third_party/cjson/NOTICE`; no new vendoring or
  license review; shows C++ compiling and calling an existing C library.
- Cons: the wrapped library is written in C, so it does not demonstrate
  wrapping a C++-source library; the reader still needs to spot the C/C++
  boundary.

**B. Vendor a new header-only C++ library with its own pin and notice**
- Pros: demonstrates a native C++-source library end to end.
- Cons: adds a new third-party dependency, license/NOTICE maintenance and a
  download/vendor step; heavier than the chapter needs.

**C. Use a self-contained C++ module with no third-party dependency**
- Pros: zero external dependency and a tiny build.
- Cons: less convincing as "wrapping an existing library" and drops the
  provenance lesson cJSON teaches.

## Sources
- `docs/tutorials/07-wrap-your-library.md:8,24,80` (only C and Python halves).
- `examples/wrap-c-library/CMakeLists.txt`, `examples/wrap-c-library/NOTICE`
  (cJSON 1.7.18 pin and hashes).
- `examples/wrap-c-library/src/bundle.c` (thin adapter pattern).

## Impact
Adds one C++ example directory, a C++ host, a tutorial section and a standing
`demo-wrap-cpp` leg; `examples/README.md` and `docs/features.md` gain a row.

## Recommendation
**A**. It reuses an already pinned library and proves the C++ adaptation path
without adding a new vendor dependency.

Reply: Adjudication 3 -- A / B / C (or state your own take)

---

# Adjudication 4 / 9: JS library wrap example shape

## Details
Tutorial 05 lists a JS library wrap example as a remaining follow-up, and
tutorial 07 has no JS half. The Python half already establishes the pattern:
an untouched "existing" module plus a thin script-bundle adapter over the
runtime skin.

## Options with Pros/Cons

**A. Mirror the Python pattern with a local pure-JS module**
- Pros: no npm dependency or lockfile; `app.mjs` stays untouched and
  `bundle.mjs` adds only the wire skin over `bindings/js/bundle_runtime.mjs`;
  exercises the same pack / verify / install / run lifecycle as other script
  bundles.
- Cons: does not teach wrapping a third-party npm package.

**B. Vendor a small npm package with its own notice**
- Pros: realistic npm dependency shape.
- Cons: new vendored dependency, license tracking and a heavier gate for a
  teaching example.

**C. Wrap a Node built-in module only**
- Pros: smallest possible example.
- Cons: does not look like a module a team already owns.

## Sources
- `examples/wrap-py-app/app.py` and `bundle.py` (existing pattern).
- `bindings/js/bundle_runtime.mjs` (wire skin).
- `docs/tutorials/05-embed-from-your-language.md:157-165` (listed follow-up).
- `docs/tutorials/07-wrap-your-library.md:80` (Python half; no JS part).

## Impact
Adds an example directory, a tutorial section and a standing `demo-wrap-js`
leg; `examples/README.md`, `docs/features.md` and the language matrix update.

## Recommendation
**A**. It matches the Python example's shape, avoids a new dependency, and
still proves the full script-bundle lifecycle.

Reply: Adjudication 4 -- A / B / C (or state your own take)

---

# Adjudication 5 / 9: Per-language API reference form

## Details
Embedders currently read `contracts/modukit_embed.h`, the generated binding
files and the conceptual modules for the 26-verb embedding face. There is no
per-language lookup page for C, C++, Python and JS. D79 K5 rules out a
hand-copied API reference, so the form must be chosen carefully.

## Options with Pros/Cons

**A. Generate per-language reference pages from the contract originals**
- Pros: honors K5 because pages are generated, not hand-copied; signatures,
  enum/code tables and rung boundaries come from `contracts/modukit_embed.h`
  plus generated binding metadata; a regen-diff gate catches drift; Rust keeps
  its rustdoc reference.
- Cons: adds a generator and a gate; the generator must understand the header
  comment blocks and the golden binding names.

**B. Hand-write a per-language reference**
- Pros: can carry narrative examples per language.
- Cons: conflicts with K5's no hand-copied reference ruling; high drift risk
  as the 26-verb face grows.

**C. No standalone reference; add cheat-sheet tables to tutorials and header**
- Pros: smallest change.
- Cons: incomplete lookup; signatures get duplicated in multiple chapters.

## Sources
- `.agents/memorys/decisions.md:754` (D79 K5: no hand-copied API reference).
- `contracts/modukit_embed.h` (26 embed verbs, documented comment blocks).
- `crates/modukit-codegen/testdata/golden/modukit_embed.py` and
  `modukit_embed.js`, plus `modukit_embed.hpp` (generated faces).
- `scripts/gen-llms-txt.sh` (rustdoc reference already generated).

## Impact
Adds generated pages under `docs/reference/api/`, a generator script (or a
codegen subcommand), a regen-diff gate with a self-test, and navigation links
from tutorials/features/env.

## Recommendation
**A**. It gives users one place to look per language while keeping the
contract header as the single source and honoring the no-hand-copy ruling.

Reply: Adjudication 5 -- A / B / C (or state your own take)

---

# Adjudication 6 / 9: Script-bundle runner relocation policy

## Details
A script-bundle manifest names an interpreter in `entry.runner`. Today
scaffolds write an absolute path, the spawn gate checks `is_file()`, and
tutorial 06 calls the runner a site fact. Moving the bundle or host root to a
machine with a different interpreter location is not defined.

## Options with Pros/Cons

**A. Keep absolute-only; add validation and relocation documentation**
- Pros: no grammar or spawn semantics change; matches the current site-fact
  rule and the locked-down-host posture.
- Cons: relocation still requires editing every manifest; no portability gain.

**B. Accept absolute paths and bare command names resolved through PATH**
- Pros: `runner = "python3"` / `"node"` works like a shebang across hosts;
  absolute paths remain available for pinned environments; one clear rule:
  a name with a path separator must be absolute.
- Cons: PATH is environment-dependent and can select a different interpreter;
  the spawn gate and error messages need tests for missing/refused runners.

**C. Resolve relative runner paths against the bundle or install directory**
- Pros: tree-local relocatability if an interpreter lives inside the tree.
- Cons: interpreters normally sit outside the bundle; adds path validation
  and install-root semantics for little gain.

## Sources
- `docs/tutorials/06-script-bundles.md:15-18` (absolute site-fact rule).
- `crates/modukit-core/src/executor_proc.rs:246-261` (runner gate).
- `crates/modukit-cli/src/scaffold.rs:258-295` (scaffold resolves an absolute
  interpreter path).
- `crates/modukit-cli/src/doctor.rs:260` (doctor runner note).

## Impact
Touches manifest validation/packer checks, the spawn gate, scaffold/doctor
wording, tutorial 06 and the script lifecycle leg; no v1 ABI change. If B is
chosen, existing absolute runners stay valid.

## Recommendation
**B**. Bare interpreter names solve the common relocation case without a new
layout contract; absolute paths stay for pinned hosts.

Reply: Adjudication 6 -- A / B / C (or state your own take)

---

# Adjudication 7 / 9: `dl` visibility and composite host boundary

## Details
`modukit status` and `modukit graph` boot the exe-only `Supervisor` and refuse
`dl` manifests. `modukit-host` is also exe-only. A prior ruling (D121 O3)
explicitly kept a composite dl+exe executor out because no creditor existed;
the embedding header also describes two rungs as separate ambient kernels.

## Options with Pros/Cons

**A. Add `dl`-only support to `modukit status` / `graph`; keep host exe-only**
- Pros: an in-process `dl` deployment becomes inspectable in the read-only
  tools; declared views work from manifests; mixed dl+exe sets still refuse
  with a clear message; does not overturn D121 O3 or merge the two rungs.
- Cons: mixed install roots remain unobservable by observed/diff; the
  composite host stays a follow-up.

**B. Build a composite dl+exe executor and let host plus status/graph mix both**
- Pros: closes both section 7 placement items in one move; mixed deployments
  boot in one host.
- Cons: changes the placement/rung boundary, needs a new decision record and
  broad tests, and currently has no named creditor; high blast radius for a
  follow-up round.

**C. Defer both and keep the refusals**
- Pros: no risk.
- Cons: leaves `dl` invisible to the read-only operator tools and the section
  7 item open again.

## Sources
- `crates/modukit-cli/src/ops.rs:4-5,357-360,587-590` (exe-only refusals).
- `crates/modukit-runtime/src/host.rs:8-9` (supervisor uses the exe pair).
- `docs/modules/03-lifecycle-state-machine.md:73` (no composite executor).
- `docs/plans/panel-correctness-pass/PLAN.md:394,568` (D121 O3 ruling).
- `contracts/modukit_embed.h:240-253` (two rungs, two ambient kernels).
- `crates/modukit-core/src/kernel.rs:173-185` (single executor per kernel).

## Impact
Option A changes `modukit-cli` ops boot selection and tests, adds explicit
mixed-set refusal messages, and updates modules 01/03/10 plus tutorials
11/16; option B additionally adds a core dispatcher, runtime host changes and
a D-record.

## Recommendation
**A**. It fixes the operator visibility gap without overturning the recorded
no-composite ruling; a composite host returns only with a named creditor.

Reply: Adjudication 7 -- A / B / C (or state your own take)

---

# Adjudication 8 / 9: Tutorial and book navigation

## Details
Sixteen tutorial chapters now sit in one flat `Tutorials` group in
`book/toc.toml`, and the band-choice table omits Rust. The panel's own
structure rule says the toc splits into sub-groups past roughly nine pages.

## Options with Pros/Cons

**A. Split the tutorials into learning-path sub-groups and add Rust to the table**
- Pros: readers can browse by role (getting started, authoring, operating,
  reference); follows the recorded ceiling rule; keeps chapter numbers.
- Cons: touches `book/toc.toml`, tutorials README and book-build validation;
  needs a check that every chapter is still present once.

**B. Add Rust to the band-choice table and keep the flat list**
- Pros: tiny docs change.
- Cons: sixteen chapters stay one undifferentiated block.

**C. Leave navigation unchanged**
- Pros: no work.
- Cons: issue F6 stays open.

## Sources
- `docs/tutorials/README.md:27-34` (band table without Rust).
- `docs/tutorials/README.md` chapters 1-16.
- `book/toc.toml` (all tutorials in one `Tutorials` group).
- `docs/reference/framework-gap-matrix.md:58-59` (split past ~9 pages).

## Impact
Docs-only: `book/toc.toml`, tutorials README, possibly book-build guard;
no code or ABI change.

## Recommendation
**A**. It matches the recorded navigation ceiling and makes the growing
chapter list readable by role.

Reply: Adjudication 8 -- A / B / C (or state your own take)

---

# Adjudication 9 / 9: Plan placement and registration

## Details
Decide where this round's plan lives and how it is registered. Repository
convention is one round = one directory = one `PLAN.md` with a hearing beside
it; the plans README active table is the single status source.

## Options with Pros/Cons

**A. New independent round `docs/plans/adoption-followups/`**
- Pros: clean record separate from the executed adoption-last-mile plan;
  hearing and plan sit together; plans README row tracks status.
- Cons: one more active row.

**B. Append a revision to adoption-last-mile**
- Pros: one fewer directory.
- Cons: mixes a delivered round with new work; the body is append-only and
  already closed with an execution ledger.

**C. Track in memory/backlog only**
- Pros: no docs.
- Cons: loses the round-of-record discipline.

## Sources
- `docs/plans/README.md` ("Adding a round" rules).
- `docs/plans/adoption-last-mile/PLAN.md` (closed round, section 10).

## Impact
Adds `docs/plans/adoption-followups/PLAN.md` and `HEARING.md`, plus one row
in `docs/plans/README.md`; no code impact.

## Recommendation
**A**. It follows the round-of-record convention and keeps the delivered
last-mile round closed.

Reply: Adjudication 9 -- A / B / C (or state your own take)

---

## Open ledger (explicitly not swallowed)

- P2 trigger items remain untouched: trust/signing/capability/quotas + H2
  install probe, native Windows PAL, live attach/control, watch/TUI, DAP,
  OTLP/Prometheus, retention/quota/sharding, generic Foxglove
  config/writeback, Stage-5 remote/WebRTC/Zenoh, UI compositor, I420 media,
  hard real-time, OTA/registry/fleet, C#/Lua/QuickJS/WASM.
- Maintainer review of `docs/architecture.md` + `docs/modules/00-11` and the
  state-gap snapshots stays pending.
- The Windows naming/scaffold run from adoption-closeout stays pending.
- K7 v1-STABLE note, MediaServo armed hearing, benchmark section 7 debts,
  whitepaper wording and China-mirror calls stay outside this round.
- A composite dl+exe executor stays out under the recommended ruling 7-A;
  it returns only with a named creditor and its own decision record.

## Verified sources (measured 2026-12-17 at `6ee0f74`)

- Working tree clean; `bash scripts/check.sh` last recorded green:
  `ok=37 skip=1 fail=0` (`docs/plans/adoption-last-mile/PLAN.md` section 10).
- `docs/tutorials/07-wrap-your-library.md` has exactly two parts (C at line 24,
  Python at line 80; "Both halves" at line 8).
- `docs/tutorials/README.md:27-34` band table lists C, C++, Python, JS only.
- `crates/modukit-cli/src/ops.rs` exe-only refusals at lines 357-360 and
  587-590; header comment lines 4-5.
- `crates/modukit-runtime/src/host.rs:8-9` boots Supervisor with the exe
  executor pair.
- `crates/modukit-core/src/executor_proc.rs:261` runner `is_file()` gate.
- `contracts/modukit_embed.h` carries the documented 26-verb embed face.
- `docs/plans/panel-correctness-pass/PLAN.md:394,568` records the no-composite
  executor ruling (D121 O3).

## Review trail

- [x] analysis snapshot drafted (2026-12-17)
- [x] hearing + draft plan written (2026-12-17)
- [x] maintainer adjudication of the nine points (A, A, A, A, A, B, A, A, A)
- [x] rulings folded into `PLAN.md` section 1; awaiting execution authorization
