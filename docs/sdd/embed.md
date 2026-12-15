# Embed Contract (SDD)

> Test annotation: `// spec: EMBED-01`; gate: `scripts/check-embed-parity.sh`.

## EMBED-01: HostEmbedV1 verb parity

`EMBED_VERBS` is the ordered C embedding surface (26 verbs today across both
rungs: 18 rung-0 + 8 `modukit_sup_*`). Every verb declared in
`contracts/modukit_embed.h` appears exactly once, in the same order, and the Rust
table is the only mirror used by the generated wrappers. A missing or extra verb is
a parity failure; the gate compares the ordered lists, not a sorted set.

## EMBED-02: The FFI panic wall

Every embed verb body runs inside `codec::guard`. A kernel-side panic is caught
at that boundary and answered with the D51 slot `NEG_KERNEL_BUG` (-10); an
unwind NEVER crosses into C frames or bundle code. The guard is the single
conversion point: a verb that returns normally passes its own code through
unchanged, and a new verb declared without the guard is a contract violation
the parity review must refuse.

**Single-direction boundary (D121 M12, deliberate).** The wall guards the
embed direction only: kernel panics are caught before they reach host C
frames. Host-table callbacks into `dl` bundle code (`start`, `stop`, service
calls) are NOT wrapped - `dl` is the trusted tier (01 §5), a bundle panic
aborts the host process by design rather than being hidden, and `exe`
bundles are isolated in a child process by construction.
