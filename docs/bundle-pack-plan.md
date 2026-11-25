# Bundle-pack plan - build outputs become installable bundles

> STATUS: PLAN OF RECORD, 2026-11-25 (revision 1, adjudication points P1-P3
> ARMED). Origin: the maintainer asked for the build tree to carry COMPLETE
> bundles (manifest + hash checklist), not half-finished artifacts; the full
> version was ruled with the generator as a Rust bin in `modukit-runtime`
> (option A). This plan executes that ruling.

## 0. The target shape

```text
build/presets/<preset>/bundles/<name>/
  modukit.toml      id + version + name read from the artifact's OWN descriptor
                    (D7 self-report tier), [entry] kind=dl artifact=<so>,
                    [[files]] sha256 + size for every member
  <artifact>.so     the compiled body
  (lib/ vendor/ resources/ - reserved members, empty until D55)
```

One command turns it into an installed bundle (the install root's
`<bundles>/<id>/<version>/`). The build tree finally speaks the same
shape as the deploy tree.

## 1. Decision provenance

- Maintainer requirement: the build directory must hold the complete package
  (manifest + hash verification), not today's bare artifact.
- Community survey (local clones, evidence): celix generates `MANIFEST.json`
  at BUILD time and zips it into the bundle (`BundlePackaging.cmake:219-296`);
  its deploy step only copies the finished bundle (`ContainerPackaging.cmake:
  442-447`) - deployment never re-derives the manifest. OSGi/bnd and Qt
  (memory-grade) share the build-time shape. Our own D55 blueprint already
  says "output installs via D28 directly" (`architecture.md:139`).
- The lead first recommended a "limited" version fearing a second source of
  truth for identity. Retracted on evidence: the descriptor carries id and
  version (`abi.rs:76-84`), and D7's cross-check REQUIRES the manifest to
  agree with it (`bundle.rs:337-372`). Reading identity from the artifact is
  not a second source - it materializes the self-report tier. The limited
  version was a status-quo reflex (PIT-44 class); the full version is the
  correct one.
- Ruling: FULL version + generator option A (a Rust bin reusing the kernel's
  own executor door and sha256 - one algorithm for packing and verifying).

## 2. Contract facts the generator must honor (verified)

| Fact | Evidence | Consequence for the generator |
|---|---|---|
| Install cross-checks the manifest against the artifact's descriptor | `bundle.rs:337-372` (`cross_check` -> `DlopenExecutor::load().self_report()`); id AND version must match or `BundleError::CrossCheck` | Identity MUST be read from the compiled artifact; a hand-written id is refused at install |
| The hash checklist is verified before any write | `bundle.rs:236-248` | `[[files]]` must list every member with exact sha256 + size, including the artifact |
| The artifact must be listed | `bundle.rs:238-242` (`ArtifactNotListed`) | `[[files]]` always includes `entry.artifact` |
| `install(staged_name)` takes a name RELATIVE to the install root's staging dir | `bundle.rs:222-223` | A built directory is installed by placing it under `<root>/staging/<name>` first |
| Install RENAMES the staged directory into `<bundles>/<id>/<version>/` | `bundle.rs:268-270` | Installing consumes the build-tree directory (P3) |
| Reverse-DNS grammar on id | `bundle.rs:313-315` (`check_grammar`) | The descriptor's id must already be reverse-DNS (our fixtures are) |
| Script-door entries (runner + non-.so) skip the probe | `bundle.rs:349-357` | Out of scope here (their runner path is site-specific) |

## 3. Design

### 3.1 The generator: `modukit-bundle` (new bin in `modukit-runtime`)

Named `modukit-bundle`, deliberately NOT `modukit build` - that verb is D55's
reserved packager for foreign build systems. Two subcommands:

```text
modukit-bundle pack <dir> [--artifact <name>.so]
    reads the descriptor through the kernel's own DlopenExecutor door
    (no bundle code runs - the same probe cross_check uses), writes
    modukit.toml with [[files]] over every member (sha256 + size from
    crates/modukit-core/src/sha256.rs - the SAME code the installer verifies
    with). Re-runnable: an existing modukit.toml is regenerated, never
    appended. Fails typed when the artifact lacks the entry symbol or the
    descriptor is silent (no id/version) - the liar family.

modukit-bundle install --root <host-root> <dir>
    copies <dir> into <root>/staging/<id>, calls BundleInstaller::install -
    the D28 protocol runs untouched (verify, cross-check, atomic rename).
```

Single-source chain: descriptor (authored in the bundle's own code) ->
`modukit-bundle pack` transcribes -> `modukit.toml`. No site writes an id
twice.

### 3.2 The build hook (cmake)

A small helper, `cmake/ModuKitBundlePack.cmake`:

```cmake
modukit_bundle_pack(<target>)   # call after the target exists
```

It adds a POST_BUILD step running `modukit-bundle pack` on the target's
output directory, depending on the `modukit-bundle` build mediator. Eight
targets opt in: cpp-example / cpp-busv2 / cpp-bad / c-example and the
tutorial t1 / t2 / t3 / t7.

### 3.3 What stays out of scope (with reasons)

- Script bundles (py/js door fixtures): their manifest carries an absolute
  runner path - a site fact, not a build fact. They stay staged by their legs.
- Exe-kind bundles: same runner-path reason.
- D55's dep privatization / $ORIGIN RPATH / object-store dedup / vendor/:
  those need real consumers (trigger-gated); `lib/ vendor/ resources/` are
  reserved members the packer lists when present, empty otherwise.

## 4. Adjudication points (ARMED - walk one by one before W1)

| # | Point | Lean |
|---|---|---|
| P1 | Bin shape: one bin with `pack` + `install` subcommands vs `pack` only (document the Rust API for install) | one bin - "build output is installable" is only true for a user who can type one command |
| P2 | rs fixtures: pack a COPY into `bundles/<name>/` as well (ruling 3 kept cargo's shared cache untouched - a copy is the presentation layer it named as a future option) vs leave them in `build/cargo-target` | pack the copy - one bundle, one directory, for every band |
| P3 | Install consumes the build-tree directory (rename): document as-is vs the packer keeps a pristine copy under `bundles/.packed/` | document as-is (rebuild re-materializes; D28's atomic rename is the integrity guarantee) |

## 5. Slices

| Slice | Delivers | Key gates |
|---|---|---|
| W1 | `modukit-bundle` bin: `pack` (descriptor read via DlopenExecutor + self_report; sha256 from the core module; regenerable; typed failures) with unit tests over the real fixtures (silent-descriptor liar -> typed error) | cargo test, clippy |
| W2 | `install` subcommand (copy into staging + `BundleInstaller::install`); integration test: pack -> install -> resolve -> start on a scratch root | the D28 tests, install green |
| W3 | `cmake/ModuKitBundlePack.cmake` + eight targets opt in; both presets produce complete bundles | `ls` evidence: every `bundles/<name>/` carries `modukit.toml`; a cold rebuild from an empty tree |
| W4 | rs fixtures' packed copies (P2); `docs/env.md` gains the build-output path paragraph (the "where is my bundle" confusion that started this); m1 leg asserts the manifest exists and the hash verifies | demo legs, check.sh full |
| W5 | Closure: install-from-build-tree rehearsal on a scratch root (pack -> install -> start), recorded as acceptance | the rehearsal log is the evidence |

## 6. Verification ledger

Every slice ends `bash scripts/check.sh` green. W3 adds the `ls` evidence per
directory. W5's rehearsal runs the exact commands the docs will teach.

## 7. Risks

- A regenerated artifact after `pack` leaves a stale `modukit.toml` until the
  next POST_BUILD - the POST_BUILD hook re-packs on every build, so the window
  is one build. The m1 assertion (W4) catches a stale pair at gate time.
- `modukit-bundle` must be built before any packed target - the helper's
  dependency edge on its mediator makes the order structural, not temporal.
- The pack step adds sha256 over a few small files per build - negligible.

## 8. Change log

- 2026-11-25 revision 1: drawn from the maintainer's full-version ruling, the
  three-donor survey, and the D7 cross-check evidence; P1-P3 ARMED.
