# docs Convention

> Scope: every add, move or archive under `docs/` and `book/`. Read before placing any
> file there. Basis: append-only records, one source per fact, gates-first.

## 1. Placement

| Content | Location | Naming |
|---|---|---|
| Living architecture narrative | `docs/architecture.md`, `docs/modules/NN-*.md` | numbered kebab; edited in place |
| Decision ledger / conventions / pitfalls / status | `.agents/memorys/` | fixed six-file set; append-only |
| Plan of record for a round | `docs/plans/<slug>/PLAN.md` (+ `HEARING.md`) | one round = one directory; status table is `docs/plans/README.md` |
| Dated analysis snapshot | `docs/reference/<topic>-YYYY-MM-DD.md` | type `audit` in the reference roster; never promoted to a plan |
| External reference profiles | `docs/reference/` | kebab; register in its `README.md` |
| Contract layer | `contracts/` | headers are originals; fdsets are generated |
| Tutorials | `docs/tutorials/NN-*.md` | every command must be a standing gate leg |
| Book (English mdBook) | `book/` | `toc.toml` is the source; `docs/` globs |
| Scratch / intermediate | `out/` (gitignored) | never `git add` |

## 2. Status lifecycle

- Plans are records: a revision is a new section plus a change-log line, never a rename or
  a silent rewrite of what was ruled.
- A round moves, it does not vanish: on delivery `git mv docs/plans/<slug> docs/plans/_archive/<slug>`
  and move its row in `docs/plans/README.md` with the closing D-number and date. Nothing is
  deleted; `_archive/` is the only home for a finished round.
- A superseded doc names its successor and stays on disk.
- Snapshots keep their date in the name and are never edited into current claims.

## 3. One source per fact

- Counts live in `docs/capability-ledger.md` or the live command, never frozen in prose.
- The contract header is the verb/field source; the ledger row is its enforcement map.
- A doc that states a fact a gate can prove links the gate instead of repeating the number.
- Memory ledgers above 100 KiB carry a mechanical `memory-index` block (one row per `##` heading;
  gate `scripts/agents/check-memory-index.py`); `status.md` stays below 8000 bytes
  (`scripts/check-status-size.sh`). Rule splits keep the always-on core plus a number index in the
  main file and on-demand incident cases in a `-cases.md` sibling (for example `edit-safety.md` and
  `edit-safety-cases.md`).

## 4. Before you commit a doc change

`check-doc-refs`, `gate-docs`, `gate-i18n`, `doc-recon` and (when numbering moved)
`check-numbering` green; a claim about code or gates cites the command that proves it.
