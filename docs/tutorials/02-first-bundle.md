# Tutorial 02 - Your first bundle

A bundle author writes exactly two things: the bundle binary that exports
one entry symbol, and a manifest that tells the kernel what it is and where
its binary lives. Everything else - verification, handshake, lifecycle -
is the kernel's job.

This chapter uses the two bands the repository builds and checks through the
standing demo legs: **C++** (the generated-shelf shape) and **C** (the
raw-ABI shape, one source file). Python and JS bundle authors jump to
chapter 06.

## The one-command path (a working project first)

Everything below is what the generator already writes for you:

```bash
pixi run modukit new c my-bundle     # or cpp | py | js
# the printed "next" block: cmake configure/build (packs), install, run
```

The C/C++ templates put the bundle id in ONE CMake property - the packed
manifest and the compiled descriptor are both derived from it, so they
cannot drift. The Python/JS templates write an exe manifest with the
absolute interpreter path resolved at scaffold time. The standing proof
(every gate run) is `bash scripts/demo-cli.sh`, with
`DEMO_CLI_SABOTAGE=1` as its red lever. Read on for what each generated
file carries and why the install door refuses a bad one.

## The manifest (three fields, one shape)

Quoted verbatim from `manifest_for` in `examples/cpp/host_demo.cc`, which
renders the manifest TOML for the fixture:

<!-- cite path="examples/cpp/host_demo.cc" symbol="manifest_for" -->
```cpp
  return "id = \"" + kBundleId + "\"\nversion = \"0.1.0\"\n"
         "[entry]\nkind = \"dl\"\nartifact = \"" + so_path + "\"\n";
```

`id` is a canonical reverse-DNS id (D9). `kind = "dl"` means: the kernel
dlopens this artifact in-process. The full v0 grammar - `requires` with
version ranges, `on_down` policies, `config_live` - is
[../modules/05-manifest-and-deployment.md](../modules/05-manifest-and-deployment.md);
three fields are all a first bundle needs.

## The bundle binary (C++ band)

Quoted verbatim from `test-bundles/cpp/cpp-example/src/cpp-example.cc` - the
entire self-report `DESCRIPTOR`:

<!-- cite path="test-bundles/cpp/cpp-example/src/cpp-example.cc" symbol="DESCRIPTOR" -->
```cpp
const modukit_bundle_abi_v1 DESCRIPTOR = {
    MODUKIT_ABI_VERSION,   /* abi_version - guard 2 */
    sizeof(modukit_bundle_abi_v1), /* size - guard 3 */
    "cpp-example",  /* name */
    MODUKIT_BUNDLE_ID, /* id - generated from the CMake property (W3/R2) */
    MODUKIT_BUNDLE_VERSION, /* version - generated (W3/R2) */
    demo_start,            /* start - guard 4 */
    demo_stop,             /* stop - guard 4 */
};
```

The handshake guards (04 §3) check exactly: the entry symbol resolves and
returns non-NULL; `abi_version` equals the host's; `size` is at least the
host's compiled size; `start`/`stop` are non-NULL. The generated shelf
(`bindings/cpp`) carries the message dispatch; the author implements the
service class above it (`DemoServiceImpl` in the same file).

## The bundle binary (C band)

The C twin is the whole story in one hand-written file under
`test-bundles/c/c-example/` (no generated shelf, no C++ runtime). The
descriptor is the same struct; the service is
`com.modukit.demo.hello` with one method `hello` that echoes the request
payload; the call slot returns a bundle-author negative code on anything
else (D27 code space). Read it top to bottom - it is the minimal complete
bundle.

## Run the walk (and trip the gate on purpose)

```bash
bash scripts/demo-stage4-m1.sh        # CPP-DEMO PASS + C-DEMO PASS
DEMO_STAGE4_SABOTAGE=1 bash scripts/demo-stage4-m1.sh   # expect RED, exit 1
```

The sabotage lever corrupts the manifest's `entry.kind` at exactly one
named point (`manifest_for` in `examples/cpp/host_demo.cc`) - watch the
install door refuse it, then re-run without the lever and watch it pass. The
C host demo carries the same lever (`DEMO_C_SABOTAGE=1`, `manifest_for` in
`examples/c/host_demo.c`). Falsifiability is part of the proof: the gallery
legs document how to make them RED.

The generated C/C++ host ends with the kernel's in-memory uninstall; it does
not delete the on-disk install tree. Disk and data removal stay with
`modukit-bundle uninstall --root <host-root> <id>`.

## The negative fixtures are canonical

`test-bundles/cpp/cpp-bad` and the rust `bad` are the
ABI-lie liars: a descriptor that lies about its ABI version parks the
bundle on the FAILED edge at resolve (D3's Failed edge exists for exactly
this). D23 ruled these fixtures the official bundle-starting answer - when
in doubt, copy the positive one and break it on purpose.

## Where the grammar lives

[../modules/05-manifest-and-deployment.md](../modules/05-manifest-and-deployment.md)
(grammar + the deploy-tier plan),
[../modules/02-service-model.md](../modules/02-service-model.md)
(registration semantics), and the walkthrough
[../modules/08-end-to-end-walkthrough.md](../modules/08-end-to-end-walkthrough.md)
§9 for the fixtures' standing.

## Next

Chapter 03: the bus - what late-join was doing in chapter 01, and how
topics and timers cross the process wall.
