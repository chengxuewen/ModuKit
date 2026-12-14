# docs Convention

> Scope: every add, move or archive under `docs/` and `book/`. Read before placing any
> file there. Basis: append-only records, one source per fact, gates-first.

## 1. Placement

| Content | Location | Naming |
|---|---|---|
| Living architecture narrative | `docs/architecture.md`, `docs/modules/NN-*.md` | numbered kebab; edited in place |
| Decision ledger / conventions / pitfalls / status | `.agents/memorys/` | fixed six-file set; append-only |
| Plan of record for a volume | `docs/*-plan.md` | kebab; superseded by a new revision in place, never renamed |
| Dated analysis snapshot | `docs/state-gap-analysis-YYYY-MM-DD.md` | never promoted to plan |
| External reference profiles | `docs/reference/` | kebab; register in its `README.md` |
| Contract layer | `contracts/` | headers are originals; fdsets are generated |
| Tutorials | `docs/tutorials/NN-*.md` | every command must be a standing gate leg |
| Book (English mdBook) | `book/` | `toc.toml` is the source; `docs/` globs |
| Scratch / intermediate | `out/` (gitignored) | never `git add` |

## 2. Status lifecycle

- Plans are records: a revision is a new section plus a change-log line, never a rename or
  a silent rewrite of what was ruled.
- A superseded doc names its successor and stays on disk.
- Snapshots keep their date in the name and are never edited into current claims.

## 3. One source per fact

- Counts live in `docs/capability-ledger.md` or the live command, never frozen in prose.
- The contract header is the verb/field source; the ledger row is its enforcement map.
- A doc that states a fact a gate can prove links the gate instead of repeating the number.

## 4. Before you commit a doc change

`check-doc-refs`, `gate-docs`, `gate-i18n`, `doc-recon` and (when numbering moved)
`check-numbering` green; a claim about code or gates cites the command that proves it.
