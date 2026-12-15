/* modukit_bundle.h - the bundle-side self-report contract ORIGINAL
 * (gap ruling A, maintainer-adjudicated 2026-10-20: one contract original
 * per face; this header IS the contract). The bundle side of the C ABI -
 * the only cross-language exit: a `dl`-placed bundle exports the single
 * entry symbol `modukit_bundle_init`, which publishes a
 * `modukit_bundle_abi_v1` descriptor; the bundle's start() is then called
 * once with a borrowed `modukit_host_abi_v1` host table.
 *
 * Layout mirror of crates/modukit-core/src/abi.rs (BundleAbiV1 /
 * HostAbiV1, D87 STABLE). Every struct member keeps the EXACT snake name
 * of the Rust field it mirrors, in declaration order - the #[repr(C)]
 * field order IS the contract, and scripts/check-embed-parity.sh diffs
 * the ordered name lists (abi.rs <-> this header <-> the embed_abi.rs
 * field consts). A rename on one side must be a rename on all sides;
 * abi.rs is frozen, so renames here go through a D83 amendment hearing.
 *
 * Hand-authored; D83 tail-add amendment policy: new slots append to the
 * TABLE TAILS and `size` grows, existing entries never move or change
 * type. v1 tables are frozen (D87): a break is a hearing, never a silent
 * edit. (File order note: HostAbiV1 is declared first because the
 * BundleAbiV1 start slot names it; the Rust declaration order in abi.rs
 * is bundle-then-host and the per-field orders still mirror 1:1.)
 *
 * Coexists with contracts/modukit_embed.h (the application<->kernel
 * embed face): a TU including both compiles clean; no symbol declared by
 * embed.h is re-declared here.
 *
 * C shade conventions follow the codegen cabi precedent and embed.h:
 * NUL-terminated const char* names, byte buffers with explicit len/cap,
 * i32/i64 status on the int channel (D27 author code space).
 */
#ifndef MODUKIT_BUNDLE_H
#define MODUKIT_BUNDLE_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* Host-side ABI major; mirrors `abi::ABI_VERSION` (u32 = 1, 04 §3: one
 * integer compare is the whole negotiation). Each published major (the v1
 * constant here plus V2/V3/V4 below) is matched exactly - no range, no
 * "newer accepted". */
#define MODUKIT_ABI_VERSION 1u

/* The single exported entry symbol name; mirrors `abi::ENTRY_SYMBOL`
 * ("modukit_bundle_init", 04 §3 symbol discipline). */
#define MODUKIT_ENTRY_SYMBOL "modukit_bundle_init"

/* ------------------------------------------------------------------ */
/* Table tags forward-declared at file scope so the slot typedefs below
 * can name them (C parameter-list tag scoping bites otherwise). */
struct modukit_host_abi_v1;
struct modukit_bundle_abi_v1;

/* ------------------------------------------------------------------ */
/* Slot types - one typedef per abi.rs fn-pointer type. The Rust option
 * wrappers (Option<Fn>) are exactly "may be NULL" in C. */

/* Service call shape (mirrors `abi::ServiceCallFn`): message-shaped -
 * method name + owned bytes in, bytes out (04 §2 / 01 §3 rule 3).
 * Returns the number of bytes written to `output`, or a negative
 * bundle-side error code (D27). `method`/`input` are borrowed for the
 * call only; `output` is host-allocated and written only during the
 * call. Needing more than `output_cap` is a negative return, never a
 * truncation (v0 floor is max(input,64)+64; a host that offers a larger
 * response buffer to `modukit_service_call` gives the call that room, D114;
 * real sizing is the codegen lane's job). */
typedef int32_t (*modukit_service_call_fn_t)(const char *method,
                                             const uint8_t *input,
                                             size_t input_len,
                                             uint8_t *output,
                                             size_t output_cap);

/* Host callback (mirrors `abi::RegisterServiceFn`): register one
 * service; returns the RegistrationId as a monotonic i64, or negative
 * on failure. `user` is the HostAbiV1 user context returned verbatim;
 * `service_id` is read during the call; ids under the reserved
 * `org.modukit.*` namespace are refused at the shared registry door
 * (platform services only); `call` is retained by the host for the
 * registration's lifetime. */
typedef int64_t (*modukit_register_service_fn_t)(void *user,
                                                 const char *service_id,
                                                 modukit_service_call_fn_t call);

/* Activation (mirrors `abi::BundleStartFn`): called once with the host
 * context; non-zero = start failure (03 §2 STARTING -> FAILED). The
 * host table is borrowed for the duration of the call - bundles keep no
 * ambient authority past it (01 §3 rule 2). */
typedef int32_t (*modukit_bundle_start_fn_t)(const struct modukit_host_abi_v1 *host);

/* Cooperative stop (mirrors `abi::BundleStopFn`): must be
 * idempotent-friendly (01 §3 rule 6). Returns non-zero on failure. */
typedef int32_t (*modukit_bundle_stop_fn_t)(void);

/* Entry function (mirrors `abi::BundleInitFn`): reads the descriptor,
 * runs no service logic. */
typedef const struct modukit_bundle_abi_v1 *(*modukit_bundle_init_fn_t)(void);

/* ------------------------------------------------------------------ */
/* HostAbiV1 - the host table handed to start (CLAP `host_t` precedent;
 * mirrors `abi::HostAbiV1`). Valid only for the duration of the call.
 * The host fills `size` with the host-compiled size of this table. */
typedef struct modukit_host_abi_v1 {
    /* abi::HostAbiV1.size - table size, same tail-add guard style as the
     * descriptor's size (a bundle checks it is >= what it uses). */
    uint32_t size;
    /* abi::HostAbiV1.user - opaque kernel-side context, returned to the
     * callbacks verbatim. Never inspect it. */
    void *user;
    /* abi::HostAbiV1.register_service - never NULL on a v1 host. */
    modukit_register_service_fn_t register_service;
} modukit_host_abi_v1;

/* ------------------------------------------------------------------ */
/* BundleAbiV1 - the self-report descriptor (04 §3, D7 self-report tier;
 * mirrors `abi::BundleAbiV1`). Handshake guards the host runs before ANY
 * call (executor.rs `open_validated`/`validate` - the single source of
 * truth for the ABI v1 guards):
 *   1. the entry symbol resolves and init() returns non-NULL
 *      (missing symbol or NULL descriptor -> refused at RESOLVING,
 *       never a partial start);
 *   2. abi_version is one of the published host majors 1..=4, exact match
 *      only - no range, no newer accepted (else ABI_MISMATCH);
 *   3. size >= the host's compiled sizeof(modukit_bundle_abi_v1)
 *      (else DESCRIPTOR_TOO_SMALL; a larger size is legal only as a
 *       D83 tail-add extension);
 *   4. start and stop are non-NULL (else HANDSHAKE_INCOMPLETE).
 * The struct is read-only publication data: the C-string members target
 * static bytes inside the bundle's own image, valid while the library
 * stays mapped; the host copies what it reads during the guards. */
typedef struct modukit_bundle_abi_v1 {
    /* abi::BundleAbiV1.abi_version - the declared major 1..=4 (guard 2). */
    uint32_t abi_version;
    /* abi::BundleAbiV1.size - the bundle's compiled
     * sizeof(modukit_bundle_abi_v1); set exactly that (guard 3). */
    uint32_t size;
    /* abi::BundleAbiV1.name - human name (04 §3 shape). Read after the
     * guards pass; NULL degrades to a "<null>" placeholder, so provide
     * it. NUL-terminated static bytes in the bundle image. */
    const char *name;
    /* abi::BundleAbiV1.id - canonical reverse-DNS id for the future
     * cross-check (D7); not policed until M7, NULL allowed. */
    const char *id;
    /* abi::BundleAbiV1.version - the bundle's own semver string (05 §1),
     * independent of the ABI major; NULL allowed. */
    const char *version;
    /* abi::BundleAbiV1.start - Option<BundleStartFn>: must be non-NULL
     * (guard 4). */
    modukit_bundle_start_fn_t start;
    /* abi::BundleAbiV1.stop - Option<BundleStopFn>: must be non-NULL
     * (guard 4). */
    modukit_bundle_stop_fn_t stop;
} modukit_bundle_abi_v1;

/* The bundle's export, declared here so a conforming implementation is
 * signature-checked at its definition. The host resolves it by name
 * (MODUKIT_ENTRY_SYMBOL) and calls it at most during the handshake. */
const modukit_bundle_abi_v1 *modukit_bundle_init(void);

/* ------------------------------------------------------------------ */
/* Stage-5 N1 v2 door (D96 ruling 2) - append-only below. A bundle that
 * declares abi_version = MODUKIT_ABI_VERSION_V2 in its BundleAbiV1
 * descriptor is handed a `modukit_host_abi_v2` table at start (the v1
 * prefix plus the four mailbox slots, mirroring the embed face grammar
 * exactly - zero reverse-direction function pointers). HostAbiV1 and the
 * guards above are untouched; a v1 host never publishes this table. */

/* Host-side ABI major v2; mirrors `abi::ABI_VERSION_V2`. The door accepts
 * declared majors 1 and 2; anything else stays ABI_MISMATCH at RESOLVING
 * (the liar guard is unchanged, D87/D96). */
#define MODUKIT_ABI_VERSION_V2 2u

/* Mailbox slots (mirrors `abi::BusPublishFn` etc., embed-face grammar):
 * `user` is the HostAbiV2 user context returned verbatim; `qos` rides the
 * `modukit_qos` int vocabulary of contracts/modukit_embed.h; status is
 * the negated-D51 int channel (D27/D51). The queue ids a subscribe answers
 * live only while the host table does (the start-call authority law above). */
typedef int32_t (*modukit_bus_publish_fn_t)(void *user, const char *topic,
                                            int32_t qos, const uint8_t *value,
                                            size_t value_len);
typedef int32_t (*modukit_bus_subscribe_fn_t)(void *user, const char *topic,
                                              int32_t *out_queue_id);
/* recv: oldest buffered value out; NULL `out_value` is the size query and
 * does NOT consume; too-small `value_cap` reports the need through
 * `*out_len` and returns negated QUOTA_EXCEEDED (never a truncation). */
typedef int32_t (*modukit_bus_recv_fn_t)(void *user, int32_t queue_id,
                                         uint8_t *out_value, size_t value_cap,
                                         size_t *out_len);
typedef int32_t (*modukit_bus_unsubscribe_fn_t)(void *user, int32_t queue_id);

/* HostAbiV2 - the v2 host table (mirrors `abi::HostAbiV2`). The three v1
 * fields keep their exact order and types, so the table doubles as a valid
 * `modukit_host_abi_v1` prefix; a bundle reads the bus slots only after
 * checking `size >= sizeof(modukit_host_abi_v2)`. */
typedef struct modukit_host_abi_v2 {
    /* abi::HostAbiV2.size - table size (>= the v1 size for a real v2). */
    uint32_t size;
    /* abi::HostAbiV2.user - opaque kernel-side context, verbatim to slots. */
    void *user;
    /* abi::HostAbiV2.register_service - the v1 slot, unchanged semantics. */
    modukit_register_service_fn_t register_service;
    /* abi::HostAbiV2.bus_publish */
    modukit_bus_publish_fn_t bus_publish;
    /* abi::HostAbiV2.bus_subscribe */
    modukit_bus_subscribe_fn_t bus_subscribe;
    /* abi::HostAbiV2.bus_recv */
    modukit_bus_recv_fn_t bus_recv;
    /* abi::HostAbiV2.bus_unsubscribe */
    modukit_bus_unsubscribe_fn_t bus_unsubscribe;
} modukit_host_abi_v2;

/* ------------------------------------------------------------------ */
/* Wave-2 T1 v3 clock door (D99 R2) - append-only below. A bundle that
 * declares abi_version = MODUKIT_ABI_VERSION_V3 in its BundleAbiV1
 * descriptor is handed a `modukit_host_abi_v3` table at start: the
 * byte-identical v2 prefix (which is itself the v1 prefix) plus the two
 * timer slots at the tail (D99 R1-B/R3-A). HostAbiV1/HostAbiV2 and every
 * guard above are untouched; a v1/v2 host never publishes this table. */

/* Host-side ABI major v3; mirrors `abi::ABI_VERSION_V3`. The door accepts
 * declared majors 1, 2 and 3; anything else stays ABI_MISMATCH at RESOLVING
 * (the liar guard is unchanged, D87/D96/D99). */
#define MODUKIT_ABI_VERSION_V3 3u

/* Timer slots (mirrors `abi::TimerScheduleFn` / `abi::ClockNowFn`, D99
 * R3-A): `user` is the HostAbiV3 user context returned verbatim; status
 * is the negated-D51 int channel (D27/D51). `timer_schedule` takes an
 * ABSOLUTE deadline in the same monotonic-nanos domain `clock_now`
 * answers (D20 one water source), a NUL-terminated message-shaped job
 * label (D6), and writes the correlation token (u64, clock.rs JobToken
 * mirror) through `out_token`; `clock_now` writes the kernel clock stamp
 * (i64, saturating) through `out_now_ns`. A NULL out-param or NULL label
 * answers negated SCHEMA_INVALID and schedules nothing; there is NO
 * cancel verb (D99 §3) - the kernel releases a bundle's tokens at
 * stop/uninstall by its own authority law, and a fired job rings on the
 * per-bundle bus topic `org.modukit.timer.<bundle-id>` (payload
 * gen u64 LE ++ token u64 LE ++ label UTF-8, LOSSY_RING 64 - read it with
 * the mailbox verbs). */
typedef int32_t (*modukit_timer_schedule_fn_t)(void *user, uint64_t deadline_ns,
                                               const char *job_label,
                                               uint64_t *out_token);
typedef int32_t (*modukit_clock_now_fn_t)(void *user, int64_t *out_now_ns);

/* HostAbiV3 - the v3 host table (mirrors `abi::HostAbiV3`). The seven v2
 * fields keep their exact order and types, so the table doubles as a valid
 * `modukit_host_abi_v2` (and through it `modukit_host_abi_v1`) prefix;
 * a bundle reads the timer slots only after checking
 * `size >= sizeof(modukit_host_abi_v3)`. */
typedef struct modukit_host_abi_v3 {
    /* abi::HostAbiV3.size - table size (>= the v2 size for a real v3). */
    uint32_t size;
    /* abi::HostAbiV3.user - opaque kernel-side context, verbatim to slots. */
    void *user;
    /* abi::HostAbiV3.register_service - the v1 slot, unchanged semantics. */
    modukit_register_service_fn_t register_service;
    /* abi::HostAbiV3.bus_publish - the v2 slot, unchanged semantics. */
    modukit_bus_publish_fn_t bus_publish;
    /* abi::HostAbiV3.bus_subscribe - the v2 slot, unchanged semantics. */
    modukit_bus_subscribe_fn_t bus_subscribe;
    /* abi::HostAbiV3.bus_recv - the v2 slot, unchanged semantics. */
    modukit_bus_recv_fn_t bus_recv;
    /* abi::HostAbiV3.bus_unsubscribe - the v2 slot, unchanged semantics. */
    modukit_bus_unsubscribe_fn_t bus_unsubscribe;
    /* abi::HostAbiV3.timer_schedule - schedule one absolute-deadline job. */
    modukit_timer_schedule_fn_t timer_schedule;
    /* abi::HostAbiV3.clock_now - the bundle's read of the kernel clock. */
    modukit_clock_now_fn_t clock_now;
} modukit_host_abi_v3;

/* ------------------------------------------------------------------ */
/* D115 ruling 1+2 v4 runtime-context door - append-only below the v3
 * door. A bundle that declares abi_version = MODUKIT_ABI_VERSION_V4 is
 * handed a `modukit_host_abi_v4` table at start: the byte-identical v3
 * prefix plus one `acquire_context` slot. The acquired context is
 * KERNEL-OWNED and stays valid from `start` until `stop` returns - the
 * one sanctioned exception to the "no authority past the call" law
 * (01 section 3 rule 2), because the bundle explicitly asks for it by
 * name. Using it after `stop` returned is undefined behaviour. */

/* Host-side ABI major v4; mirrors `abi::ABI_VERSION_V4`. The door accepts
 * declared majors 1..4; anything else stays ABI_MISMATCH at RESOLVING. */
#define MODUKIT_ABI_VERSION_V4 4u

/* Runtime-context layout version (the context has its own handshake so it
 * can grow without a host-table bump). */
#define MODUKIT_RUNTIME_CONTEXT_VERSION 1u

struct modukit_runtime_context_v1;
typedef struct modukit_runtime_context_v1 modukit_runtime_context_v1;

/* `acquire_context` slot: answers the kernel-owned context or NULL when the
 * kernel cannot build one. `user` is the HostAbiV4 user context. */
typedef const modukit_runtime_context_v1 *(*modukit_acquire_context_fn_t)(
    void *user);

/* HostAbiV4 - the v4 table (mirrors `abi::HostAbiV4`). The nine v3 fields
 * keep their exact order and types, so the table doubles as a valid v3 (and
 * through it v2/v1) prefix; a bundle reads the context slot only after
 * checking `size >= sizeof(modukit_host_abi_v4)`. */
typedef struct modukit_host_abi_v4 {
    uint32_t size;
    void *user;
    modukit_register_service_fn_t register_service;
    modukit_bus_publish_fn_t bus_publish;
    modukit_bus_subscribe_fn_t bus_subscribe;
    modukit_bus_recv_fn_t bus_recv;
    modukit_bus_unsubscribe_fn_t bus_unsubscribe;
    modukit_timer_schedule_fn_t timer_schedule;
    modukit_clock_now_fn_t clock_now;
    /* abi::HostAbiV4.acquire_context */
    modukit_acquire_context_fn_t acquire_context;
} modukit_host_abi_v4;

/* Log levels for the context's `log` slot (0..4; anything else refuses). */
#define MODUKIT_LOG_TRACE 0
#define MODUKIT_LOG_DEBUG 1
#define MODUKIT_LOG_INFO 2
#define MODUKIT_LOG_WARN 3
#define MODUKIT_LOG_ERROR 4

/* Runtime context v1 - the bundle's post-start host access. Every slot is
 * synchronous and answers the same negated-D51 int channel as the embed
 * verbs; `user` is the kernel-owned token, passed back verbatim. */
struct modukit_runtime_context_v1 {
    /* handshake guards first (04 section 3 discipline) */
    uint32_t abi_version; /* MODUKIT_RUNTIME_CONTEXT_VERSION as compiled */
    uint32_t size;        /* sizeof(struct modukit_runtime_context_v1) */
    void *user;           /* kernel-owned token; pass back verbatim */

    /* Append one log record (level 0..4) to the kernel's ring. */
    int32_t (*log)(void *user, int32_t level, const char *component,
                   const char *message);

    /* Register one service with properties: `properties` is one
     * tab-separated `key=value` text (NULL or empty = none). Values that
     * parse as decimal integers ride as integers, so `>=`/`<=` filters and
     * the reserved `ranking` key work; everything else is a string. The
     * registration is released by the kernel at stop/uninstall, like a
     * start-time registration. Ids under the reserved `org.modukit.*`
     * namespace are refused. Returns the registration id (>= 0) or a
     * negative code. */
    int32_t (*register_service)(void *user, const char *service_id,
                                const char *properties,
                                modukit_service_call_fn_t call);

    /* Property-filter query: same grammar and line codec as
     * `modukit_embed_find_services`. NULL out_buf = size query. */
    int32_t (*find_services)(void *user, const char *filter, uint8_t *out_buf,
                             size_t buf_cap, size_t *out_len);

    /* Synchronous call to another service by canonical id (D113/D114
     * semantics: id-addressed, response room follows `response_cap`). */
    int32_t (*call)(void *user, const char *service_id, const char *method,
                    const uint8_t *input, size_t input_len, uint8_t *response,
                    size_t response_cap);

    /* Read one hot-lane config value this bundle declared (K4/K5): bytes
     * written, or NOT_FOUND(14) when the key is unset. NULL out_buf = size
     * query. */
    int32_t (*get_config)(void *user, const char *key, uint8_t *out_buf,
                          size_t buf_cap, size_t *out_len);
};

#ifdef __cplusplus
} /* extern "C" */
#endif

#endif /* MODUKIT_BUNDLE_H */
