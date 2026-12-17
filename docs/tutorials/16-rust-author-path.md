# Tutorial 16 - Rust author path

`modukit new rs <dir>` scaffolds a self-contained Rust bundle: a small
cdylib crate with the v1 ABI handshake (`modukit_bundle.h`) and one `hello`
echo service, plus a C host example and README. It has no dependencies and no
generated shelf, so it builds offline with `cargo`.

## Walk it

```bash
modukit new rs rs-app
cd rs-app
cargo build --release
mkdir -p bundle && cp target/release/librs_app.so bundle/
modukit-bundle pack bundle --id com.example.rs-app --version 0.1.0 \
  --artifact librs_app.so
modukit-bundle verify bundle
modukit-bundle install --root /tmp/host-root bundle
cmake -S . -B build-host -G Ninja -DCMAKE_PREFIX_PATH=<ModuKit-prefix>
cmake --build build-host
./build-host/rs-app-host /tmp/host-root/bundles/com.example.rs-app/0.1.0
```

Replace `librs_app.so` with the crate's cdylib filename (`librs_app.so` on
Linux; `rs_app.dll` on Windows - Cargo replaces `-` with `_`).
`modukit new rs` prints the exact commands with the detected package prefix
and packer path. The Rust template uses the legacy `dl` flag mode of the
packer (the manifest is written by `modukit-bundle pack` into the clean
`bundle/` directory); script templates use the manifest-input mode from
chapter 06.

The generated host builds against `ModuKit::core` and walks
install -> resolve -> start -> state ACTIVE -> `service_call("hello")` ->
stop -> in-memory uninstall; it prints `CLI-HOST PASS` on success. The final
uninstall is kernel-side only; disk removal stays with
`modukit-bundle uninstall`.

The generated Rust bundle is a `dl` bundle, so `modukit status` and
`modukit graph --view observed` accept it (dl-only inputs; mixed dl + exe
sets refuse explicitly). `modukit-host` remains exe-only and does not boot
this bundle.

## Standing proof and sabotage lever

```bash
bash scripts/demo-rs-scaffold.sh    # demo-rs-scaffold: PASS
```

The leg builds the scaffold in a clean scratch directory and also runs a
sabotage probe: a copy changes the `SERVICE_ID` constant to a wrong id, and
the host must red at `service_call hello echoes` (no PASS). This is the same
falsifiability contract as the other scaffold bands.

For the generated per-language lookup of the embedding face, see the
[API reference index](../reference/api/README.md) (C, C++, Python, JS
pages; Rust keeps its rustdoc reference from `pixi run docs-gen`).
