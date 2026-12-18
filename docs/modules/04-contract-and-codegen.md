# 04 — Contract and Codegen: Single Source, Two Transports

<!-- module-status: implemented - the codegen crate, fdset ledger and golden gates shipped (M1 and later) -->
D2/D4. One interface definition generates everything; the process boundary is not written by
hand any more than a language binding is.

## 1. Single source

The contract is authored **in `.proto`** (D13): one hand-written proto file per contract
package — messages, `service{}` blocks, `(modukit.*)` option stamps. From it, one `protoc`
run with our bundle yields:

| Output | For | When |
|---|---|---|
| local dispatch (message enum + direct call) | `dl` placement | Stage 1 |
| wire format (serde-framed messages + proxy/skeleton) | `exe` placement | Stage 2 |
| C-ABI function table (`repr(C)` vtable) + C header | native bundle authors — generated from the same `service{}` (D13; whitepaper §3.2 finally literal) | Stage 1 (shape), frozen later |
| per-language SDKs | Python/C#/JS/Lua... | authors read `.proto`+`fdset` day one; deeper SDKs wave-2 / post-Stage-4 |
| `SERVICE_ID` consts (canonical reverse-DNS, D9) | typed lookup keys + cross-check | Stage 1 (emitted into generated Rust skeleton) |
| topic schema types (D10) | recorder typing, bridges, late-join | Stage 1 in-proc; Stage 2 wire |
| **contract registry (D12/D13)** | `.proto` = authored original (repo); `fdset` = protoc-native ledger (machine consumers, repo) | Stage 1 (no exporter; golden-file tested plugin) | <!-- vocab:plugin:allow external term or file name -->
| **typed data-plane view (D14)** | generated `meta` always-cheap + lazy `plane()/data()`; borrows = locality made honest | Stage 1 (Rust/C faces); SDK mirrors wave-2 / post-Stage-4 |

**Pipeline boundaries (D13 doctrine):** 1) only cross-bundle contract types enter `.proto` —
kernel-internal types (state enums, config structs) stay hand-written Rust and are never
reverse-generated; 2) the generated trait skeleton *is* the contract surface (impl is by
hand); skeletons land in `OUT_DIR` — the only repo originals are `.proto` + `fdset`;
3) transport remains our TL frames/slots — rejecting gRPC/tonic was about the substrate,
never about the `.proto` authoring.

The dispatch enum is placement-agnostic: `dl` executes it in-process without serialization;
`exe` serializes the same enum over the wire. **Local transport may skip serialization but
never the message shape** — shape divergence is what would make 01's switchability a lie.


**Invocation modes (H10):** `protoc-gen-modukit` offers two doors sharing the
same emitters. Batch mode reads checked-in `@<file>.fdset` inputs with
`--output_dir` (and optional header outputs `--embed_header`,
`--bundle_header`, `--py_out`, `--js_out`). Standard protoc-plugin mode takes
no arguments: stdin carries a `CodeGeneratorRequest` and stdout carries a
`CodeGeneratorResponse` (relative file names + contents, no prose). The
dual-entry consistency test proves both doors emit byte-identical files.

## 2. Message shape rules

- Arguments/returns are owned values (`Vec<u8>`, `String`, serde'd structures), never
  references or trait objects crossing the boundary.
- Buffers above a threshold travel as **fd / shared-memory handles** passed via the transport
  abstraction, not byte-copy through the control channel (the stage-2 SHM decision sheet in
  `docs/reference/00-overview.md` §2 attaches here).
- Every call carries the registration id + method id **at the registry/embed door** (D113/D114
  by-id addressing); streams/callbacks are modeled as registered service references (consumer
  side) rather than raw function pointers, keeping cross-boundary calls symmetric.
  **Cross-wall caveat (D121 panel M10)**: the exe wire CALL frame carries seq+method+bytes, NOT a
  service/registration id (`proc_wire.rs:43-47`); the runner dispatches to the top-ranked service,
  so multi-service exe children converge on one author channel — by-id addressing stops at the
  registry, it does not cross the wall. Adding service-id to CALL is a frozen-wire hearing
  (D83/D87), gated on a real multi-service exe-child by-id consumer; a new wire kind + HELLO caps
  negotiation is the preferred tail-add shape over payload redefinition.
- **Synchronous boundary, explicit asynchronous** (D6): contract methods either return
  `Result<T>` directly (short work) or a **job token** (long work, 02 §4). No language-level
  `async`/`await` crosses the boundary — a C ABI has no runtime to await on. Per-language
  async surfaces are runner-side sugar generated above the same message shape; the costed
  precedent for fighting this is uniffi's async-across-FFI machinery and its partial
  withdrawal (`docs/reference/uniffi-rs.md:85-96`).
- The `exe` wire transport is internally message-passing with id-correlated
  request/response (the LSP/Wayland shape) — actor mechanics as *transport*, never as user API.
- **Three registry rules (D12, non-negotiable):** 1) hand-written field numbers in
  `.proto` from day one (positional encoding is the dora failure class — dora.md:166-171);
  2) unknown fields must decode-and-skip; 3) unknown enum variants map to a declared
  sentinel. `fdset` is regenerated by CI and diffed against the checked-in copy (empty diff
  or red); bundle output is golden-file tested; the contract suite runs against generated
  skeletons.
- **Error shape (D27):** two code spaces, one record. Kernel codes are a fixed enum in
  `org.modukit.runtime.proto` (the ledger's first self-registered vocabulary — ABI_MISMATCH,
  EPOCH_EXPIRED, NOT_RESOLVED, TIMEOUT, CARRIER_UNREACHABLE, ...), machine-decidable, with a
  `hint` (retry-now | retry-after | do-not-retry) feeding the adjudicated policy engines
  (D3 `on_down`, D6 backoff). Business codes are author-owned proto enums in their own
  contract packages, sentinel rule (3)) applies. Every cross-boundary failure carries the
  shared body `{code, domain, source, message, kv[], hint}` — message is prose, never a
  decision input. Changing an error enum is changing a contract: the same regen-diff and
  breaking gates guard it.
- **Bulk framing — the sidecar rule (D12):** a batch payload riding a frame stream (no pool
  slot) carries metadata in the proto envelope and Arrow IPC bytes as the *final* opaque
  field — header first, tail never parsed (the technique Arrow Flight ships in production;
  its gRPC substrate is deliberately NOT adopted — D6 sync boundary holds). Below ~1KB
  everything stays ordinary encoded envelope; bigger belongs to the cargo lane.
- **Two-stage retrieval (D14):** the generated interface exposes metadata as a plain
  field (a few bytes, inline, always available) and data as a lazy accessor — borrowed
  view in-host, owned bytes across hosts. The split is the API-level fuse against
  accidental whole-cargo copies; recorder copy-counters can name offenders.
- **Cargo is binary in shape (D15):** descriptor-class cargo appears in exactly one `oneof`
  with two arms — `local{slot,epoch,layout}` (same-host ticket; bytes stay in the pool) or
  `tail` bytes (off-host; cargo rides the waybill at the largest field number). Generated
  accessors branch internally; callers see one `plane()/data()` surface. Pixels never enter
  `.proto` — the type face describes, the ticket locates, the deployment sizes (08 §2).

## 3. Handshake and guards (`dl`, and the same fields over `exe`)

At resolve the host reads, without executing bundle code:

```text
modukit_bundle_init -> *const BundleAbiV1 { abi_version, size, name, start, stop, ... }
```

- **Version integer + struct size** are both checked before any call. (CLAP carries version in
  the first field of an exported global struct — `docs/reference/clap-bundle-abi.md:26-37`;
  one integer compare is the whole negotiation. rutis' lesson is the negative: treating a
  successful `dlopen` as a compatibility test is declared as its own anti-goal —
  `docs/reference/rutis.md:109,183-184`.)
- Unknown major version -> `FAILED` at `RESOLVING` (03 §1), never a partial start.
- **Descriptor cross-check (D7)**: self-reported fields (`id`, `version`, provides/requires
  summary) are compared against the deploy manifest at resolve — mismatch fails resolution
  before any call (05 §6). This is what licenses the boot graph to trust the file tier.
- Symbol discipline: single exported entry symbol (`modukit_bundle_init`); bundle internals stay
  private; edition-2024 `#[unsafe(no_mangle)]` + `extern "C"` on the entry only.
- Pre-load validation exists for hostile shapes: ELF/Dylib sanity checks before executing
  initializers (rutis metadata-first argument — `docs/reference/rutis.md:183-184`; the queued
  polarity question was since ratified by D63: metadata-first — `.proto` is the truth, the C
  ABI is its generated projection and the only binary exit).

## 4. Contract suite

One suite, two placements (01 §3): a fixture bundle must pass the same behavioral tests via
`DlopenExecutor` and (from stage 2) via the shadow-runner. The suite lives in the kernel repo;
third-party bundles may run their own copy against the SDK. The kernel-v0 experiment proved the
harness shape (cdylib artifacts are built inside the test explicitly — a `cargo test` subtlety,
not a design fact).

## 5. What is NOT here yet

**Kernel error-code dictionary (D51)** - frozen 14 entries, four domains with sentinel
tails, never-reuse discipline: lifecycle MANIFEST_INVALID / DEPENDENCY_MISSING /
DEPENDENCY_CYCLE / START_TIMEOUT / START_REJECTED / STOP_TIMEOUT; contract ABI_MISMATCH /
CONTRACT_VIOLATION / SCHEMA_INVALID; runtime NOT_FOUND / EPOCH_EXPIRED / CARRIER_UNREACHABLE;
resource QUOTA_EXCEEDED / CAPABILITY_DENIED. The vocabulary instantiation of D27 (mechanism
unchanged).

**Generated doc catalogs (D48)** - `modukit doc config|services|topics` emit markdown from
the registry + fdset, regen-diff gated like the contract suite; TS types from the same
machine feed the admin web and component route. Reference docs are build artifacts;
narrative docs stay hand-written.

Cross-check and validation failures report in a structured format (D37, DSH ValidationError
pattern): offending bundle, config key path, expected vs actual - machine-parseable, one
line per issue, so deployment-floor triage never decodes prose. The D27 shared error body
is the carrier.

External C-ABI surface freeze (export header versioning policy), cbindgen/uniffi integration
choices, runner SDK generation, capability negotiation vocabulary. All sit in the §11 queue of
architecture.md; none of them change the object model above.

## 6. Bindings layering - generated floor, emitter craft, constrained sugar (D63)

Three tiers, one invariant (one floor, one tool):

- **Generated floor**: contracts are hand-written `.proto` (§1); the C ABI and every
  language's base binding are outputs of the same codegen toolchain. Hand-writing a
  REPLACEMENT floor is forbidden - per-language drift (missing methods, semantics
  diverging between hand copies) is the disease A6 rejected and this rule keeps killing.
- **Emitter is the only craft point**: ergonomics of the generated surface (Python context
  managers, JS promise shapes, C option structs) are fixed centrally in emitter templates -
  one fix, every language benefits. Iceoryx2 evidence: their size/alignment footgun was
  tamed by ffi-macros, not hand-porting (`docs/reference/iceoryx2.md:82`); uniffi keeps
  custom types inside the generator's model (`docs/reference/uniffi-rs.md:84`).
- **Constrained sugar layer**: thin per-language idiom wrappers riding ABOVE the floor are
  allowed under three hard rules - call only the floor (never host internals, never door
  bypass); add no new semantics (contract shapes go back through `.proto`); ship tested
  with the floor against the §4 fixtures (CI red on drift). Lag becomes "sugar arrives
  late", never "floor lies" (iceoryx2 python/cxx lag is the worked precedent).

Sugar demand per language rides the first real bundle need (trigger-gated); emitter v1
stays minimal. C-ABI export freeze timing remains its own trigger-gated question (§11).

Build lane note (D66/D67): at submodule landing the generated floor's lanes ride the single
root CMake assembly graph - header emitters (cbindgen among them) run inside the pipeline,
never as parallel hand-carried FFI surfaces (the two-surface example shape seen in
`docs/reference/polyorch.md` is explicitly refused).
