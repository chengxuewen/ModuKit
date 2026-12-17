# Tutorial 08 - Compose and rehearse

Two bundles that need each other are the normal production shape. This
chapter proves the dependency order on the real kernel, then walks the
clean-clone rehearsal that turns the whole closeout program into evidence.

The two-bundle proof is a standing fast-gate leg; the rehearsal is the
manual clean-clone acceptance checklist:

```bash
bash scripts/demo-two-bundle.sh    # demo-two-bundle: PASS
bash scripts/rehearsal-adoption.sh # the manual clean-clone checklist (not a fast-gate leg)
```

## The two-bundle app

`examples/two-bundle-app/` reuses the Slice A cJSON bundle as the
**provider** and adds a small C **consumer** that requires its service:

```text
provider  com.example.modukit.wrap-cjson            (service "summarize")
consumer  com.example.modukit.two-bundle.consumer   ([requires] wrap-cjson)
```

The dependency is a manifest fact, not a binary fact: `consumer.c` never
mentions the provider. The host builds both manifests in memory and walks
the order proof (`examples/two-bundle-app/host.c`):

1. install the consumer **first**;
2. resolve with the provider absent - refused, and the consumer parks on
   the `Resolved` tier;
3. a manual `start` while waiting is refused with the dependency code and
   the state stays `Resolved`;
4. install + resolve + start the provider - the consumer becomes `ACTIVE`
   on the provider's start **return**, not on a later poll (the WP1
   verb-tail advancement);
5. both services answer on the wire while both are `ACTIVE`: the consumer by
   its own id, then the provider.

The waiting-refusal step in `main` (`examples/two-bundle-app/host.c`):

<!-- cite path="examples/two-bundle-app/host.c" symbol="modukit_start" -->
```c
  /* 3. a manual start while waiting is refused, state unchanged. */
  const int32_t start_rc = modukit_start(cid);
  check(start_rc < 0, "manual start while waiting -> refused");
  check(modukit_state(cid, &state) == 0 && state == MODUKIT_STATE_RESOLVED,
        "still RESOLVED after the refusal");
```

Transcript of the green run:

```text
ok:   install the consumer first -> canonical id
ok:   resolve with the provider absent -> refused
ok:   state == RESOLVED (6) while waiting
ok:   manual start while waiting -> refused
ok:   consumer ACTIVE on the provider start return
ok:   consumer service registered (find_services row)
ok:   consumer service answers by its own id while the provider is live
ok:   provider service answers while both are ACTIVE
TWO-BUNDLE PASS (consumer Resolved first, ACTIVE on the provider start return)
```

Two details worth knowing:

- The embed `modukit_service_call` door addresses the id the caller names,
  so two native services can be live at once and each is reachable (D113).
  Until D113 the door reached only the first-registered service and
  answered `NOT_FOUND` for every other id.
- Stopping is consumer-first, then provider - a consumer stopping after
  its provider would exercise the loss policy, which this chapter does not
  claim.

### The red lever

Omit the provider and the consumer must stay `Resolved`:

```bash
DEMO_TWO_BUNDLE_SABOTAGE=1 bash scripts/demo-two-bundle.sh   # expect RED, exit 1
```

The host prints `TWO-BUNDLE SABOTAGE PASS (provider omitted -> consumer
stays RESOLVED, start refused -2)` and exits non-zero; the leg treats that
as its expected red and replays it inline on every green run.

## The clean-clone rehearsal

The program's final definition of done is a clean machine going from clone
to a running composed application. `scripts/rehearsal-adoption.sh` is the
recorded checklist - it is **not** a fast-gate leg (it needs bootstrap and
network), and its output is the acceptance evidence:

```bash
bash scripts/rehearsal-adoption.sh
```

Order (each step must print its own PASS token):

| Step | Token |
|---|---|
| stage-1 lifecycle | `STAGE1-DEMO PASS` |
| stage-4 embed + supervisor | `demo-stage4-m1: PASS`, `demo-stage4-m2: PASS` |
| python bindings | `demo-wave2-py: PASS` |
| one-command scaffold (all four bands) | `demo-cli: PASS` |
| wrap the C library | `demo-wrap-c: PASS` |
| wrap the Python module | `demo-wrap-py: PASS` |
| two-bundle composition | `demo-two-bundle: PASS` |

The script prints one line per step plus a final `REHEARSAL PASS` or
`REHEARSAL FAIL (n)`, so the acceptance run can be pasted into the program
ledger. It runs in the checkout you start it from and does not clone: when
the working tree has uncommitted changes, the header says so and the final
line ends in `DIRTY TREE` - such a run is not clean-clone evidence.

On a fresh clone the prerequisites are the usual ones:

```bash
git clone <repo> && cd ModuKit
git submodule update --init            # PolyOrch
./bootstrap.sh                         # pixi + pinned toolchain
pixi run build                         # optional warm-up
bash scripts/rehearsal-adoption.sh
```

Sandbox note: the memfd/dlopen legs redden only under a filesystem sandbox
(the `ftruncate` denial class); the rehearsal is a normal-machine run.

## Next

That closes the adoption program's proof set. For deeper model material,
go back to [../modules/00-overview.md](../modules/00-overview.md); for the
environment and gate contract, [../env.md](../env.md).
