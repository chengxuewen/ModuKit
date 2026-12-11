# ModuKit Module Documentation — Index

Engineering deep-dives complementing [../architecture.md](../architecture.md). Adjudication
provenance: the decision ledger (`.agents/memorys/decisions.md`; index: docs/architecture.md §11),
walked one-by-one with the maintainer since 2026-10-10. Every page carries a machine-readable
status line on row 3 (`module-status: implemented|partial|design-only|superseded`, enum-checked
by `gate-docs`); this index page is the one exemption.

| # | Document | Covers | Status |
|---|---|---|---|
| 01 | [bundle-placement-model.md](01-bundle-placement-model.md) | executor closed set, shadow-runner, switchability preconditions, asymmetries, trust veto, cluster identity | D2/D35/D69 |
| 02 | [service-model.md](02-service-model.md) | C+ registry: six invariants, canonical identity, host-qualified resolution, dependency policies, job pattern, gate/audit split, job-progress discipline, non-goals | D4/D6/D9/D35/D36/D46/D70 |
| 03 | [lifecycle-state-machine.md](03-lifecycle-state-machine.md) | eight states + Failed edge, restart policy, boot orchestration, blocking asymmetry, update path, clock & timers, host lifecycle, control panel, failover naming | D3/D6/D8/D20/D34/D40/D44/D47/D71 |
| 04 | [contract-and-codegen.md](04-contract-and-codegen.md) | `.proto` single door, protoc plugin (Rust/C ABI/fdset), two-stage views, cargo oneof, sidecar framing, error shape + 14-entry dictionary, generated doc catalogs | D2/D4/D6/D7/D9/D12/D13/D14/D15/D23/D27/D48/D51/D63/D66/D67 |
| 05 | [manifest-and-deployment.md](05-manifest-and-deployment.md) | manifest fields (TOML), host identity, three-tier residence, cross-check, capability vocab (13 words), bundle/install, resources (tree-as-route), config layout/ConfigService/web stance, build-to-bundle + recipe path, net-listen grammar, ROS 2 pixi lane | D2/D3/D4/D7-D9/D26/D28-D31/D34/D36/D37/D54/D55/D56-D60/D72 |
| 06 | [topics-and-bus.md](06-topics-and-bus.md) | object table, topic QoS, payload lanes, boundary/naming discipline, tags (envelope/run-value), instrumentation taps, parent-to-child push | D10/D12/D29/D36/D42/D43/D108/D110 |
| 07 | [transport-architecture.md](07-transport-architecture.md) | narrow seam, per-plane slots, descriptor access, bridge exchange, carrier selection, bridges (no gateway), loopback, ROS 2 own-traffic cross-ref, foxglove-ws live bridge | D11/D14/D15/D34/D35/D56/D61/D69 |
| 08 | [end-to-end-walkthrough.md](08-end-to-end-walkthrough.md) | one video frame end to end: three sheets, cargo oneof, faces, template status | D14/D15/D23 |
| 09 | [recording-and-replay.md](09-recording-and-replay.md) | three-part header, gap stats, replay clocks, tiered retention + quota + shards, container policy, site-side upload boundary | D16/D49/D61 |
| 10 | [observability-and-debugging.md](10-observability-and-debugging.md) | introspect trio, logger, edge ledger + counters + resources, testhost, graph views + analyzer, status/watch/ctl, DAP/Foxglove lanes, check gate + live-bridge consumer | D17/D18/D19/D21/D22/D24/D32/D44/D50/D61 |
| 11 | [media-server-base.md](11-media-server-base.md) | doctrine card: P1 posture, frame clause pointers, factories + work units, coexistence doorbell, vocab audit, integration status | D68-D73 |

Reading order for a newcomer: run the [tutorials](../tutorials/README.md) first,
then 03 -> 02 -> 01 -> 05 -> 04.
Reading order for a bundle author: the [tutorials](../tutorials/README.md)
chapters 02 and 06, then 05 -> 02 -> 04 -> 06.
Communication stack reading order: 06 (semantics) -> 07 (mechanics).
End-to-end picture (video-frame worked example): [08-end-to-end-walkthrough.md](08-end-to-end-walkthrough.md).

These documents describe the adjudicated baseline and its landed surfaces. The live
phase, accepted volumes, and trigger-gated remainders are tracked in
[../architecture.md](../architecture.md) §12 and `.agents/memorys/status.md`.
