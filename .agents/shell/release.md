# Release and push discipline

> Scope: the PolyOrch pin, the version surfaces, and the push gate. Read before any
> release-shaped change.

## Version

- One source: `[workspace.package] version` in the root `Cargo.toml`.
- `modukit-cli version` reports the CLI, package and ABI versions from that source;
  `scripts/check-entry.sh` guards the front-door contract, not the version text.
- The ABI version (`MODUKIT_EMBED_ABI_VERSION`) is independent of the package version.

## PolyOrch pin (C2)

- `PolyOrch/` is an upstream submodule; edits happen on its `dev-modukit` branch, tests are
  blessed on `main`.
- The pin is the fresh `dev-modukit` tip, bumped as a standalone commit
  (`chore(deps): bump PolyOrch <old>..<new>`), never mixed with feature work.
- No floating refs; a gitlink bump is always its own commit.

## Push

- `origin` is gitee. **Push only on the maintainer's explicit word**; silence is a hold.
- Never force-push `master`. A history rewrite stays local and is reported, not pushed.
- Pushed history is immutable; commit rewords happen before the push only.

## Closing evidence

`bash scripts/check.sh` green on the closing commit, pasted as the tail; a green claim
without the tail is not evidence.
