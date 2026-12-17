# Tutorial 07 - Wrap your library

Most teams already own a library worth exposing: a parser, a codec, a
numeric kernel. This chapter turns one into a ModuKit bundle with a thin
adapter - the library itself stays untouched, and the adapter is the only
new code.

Both halves of the chapter are standing gate legs, so every command below
is replayed by the repo:

```bash
bash scripts/demo-wrap-c.sh        # demo-wrap-c: PASS   (C: cJSON)
bash scripts/demo-wrap-py.sh       # demo-wrap-py: PASS  (Python: stdlib json)
```

Each leg documents its own red lever; run them to see the proof fail on
purpose:

```bash
DEMO_WRAP_C_SABOTAGE=1 bash scripts/demo-wrap-c.sh      # expect RED, exit 1
DEMO_WRAP_PY_SABOTAGE=1 bash scripts/demo-wrap-py.sh    # expect RED, exit 1
```

## Part 1 - a C library (cJSON)

The example lives in `examples/wrap-c-library/`:

```text
third_party/cjson/   cJSON 1.7.18 sources + LICENSE, pin + hashes in NOTICE
src/bundle.c         the adapter: ONE service, calls the library
host.c               install -> resolve -> start -> service_call -> stop
CMakeLists.txt       find_package(ModuKit) + pack adapter
```

Only `examples/wrap-c-library/src/bundle.c` is new logic. Its call slot
really executes the library - parse the request, walk the object, answer a
summary (quoted below at the two load-bearing calls in `summarize_call`):

<!-- cite path="examples/wrap-c-library/src/bundle.c" symbol="summarize_call" -->
```c
  cJSON *root = cJSON_Parse(text);
...
  char *encoded = cJSON_PrintUnformatted(reply);
```

The adapter maps size problems to its own negative codes (below -100, D27)
instead of truncating, and registers exactly one service in `start()`.

### Three rules the example follows

1. **Vendor the source, not the build system.** cJSON ships its own
   CMakeLists; the example does not vendor it - the three files that
   matter (`cJSON.c`, `cJSON.h`, `LICENSE`) are copied unmodified and
   compiled by the example's CMakeLists. `NOTICE` carries the upstream
   pin (tag `v1.7.18`), the tarball sha256 and the file hashes.
2. **The id lives once.** `MODUKIT_BUNDLE_ID` is a CMake property; the
   generated `bundle_identity.h` feeds the descriptor, and the pack adapter
   writes `modukit.toml` from the same property. Nothing is typed twice.
3. **The host proves the library's output, not a placeholder.** The
   assertion is the exact JSON cJSON produces (the `WRAP-C-HOST PASS` check
   in `examples/wrap-c-library/host.c`):

```text
ok:   service_call summarize answers the cJSON summary verbatim
library output: {"keys":3,"sum":6}
WRAP-C-HOST PASS (cJSON 1.7.18 summarize -> {"keys":3,"sum":6})
```

### The red lever

The leg's falsifiability point is the packed artifact's bytes: flip one
byte in a copy and both doors must refuse it - `modukit-bundle verify`
reports the checklist mismatch, and `install` refuses the tampered member
before the install root is touched. The green run replays that red inline:

```text
[3] SABOTAGE PASS (tampered byte -> verify red + install red)
```

## Part 2 - a Python module (stdlib only)

`examples/wrap-py-app/` wraps a module a team could already own
(`app.py`, stdlib `json` normalization). `bundle.py` adds only the wire
skin and two service bodies (`on_call` and `rt.serve`); the runtime itself
is the one copy in `bindings/py/bundle_runtime.py`, which `bundle.py`
locates at run time instead of carrying a second copy:

```text
[1] wrap-py green (normalize + key-count through the wire)
[2] SABOTAGE PASS (bogus runner refused at the spawn door, rc=-1)
```

The manifest is an `exe` manifest whose `runner` is an **absolute**
interpreter path - a site fact, so the file ships as `modukit.toml.in` and
the leg renders it with the interpreter it resolved from PATH. The lever
is that runner: a non-existent path must be refused when the kernel spawns
the child, never treated as a soft failure.

## What the two proofs buy you

- The C half proves the `dl`/C-ABI path with a real library: your code
  links nothing from ModuKit; it only exports the v1 handshake and calls
  the borrowed host table once.
- The Python half proves the process-band path for code that is already
  Python: no library to vendor, no build system to fight.
- Both are graded: every run rebuilds, repacks, reinstalls and re-runs, so
  a drifted adapter or a rotted pin reddens immediately.

## Next

Chapter 08 composes the two bundles: a consumer that requires the cJSON
provider, and the clean-clone rehearsal checklist.
