# Tutorial 12 - Recording and replay

The recorder is an ordinary bus subscriber with an explicit topic allowlist
(default nothing). Replay boots the real deployment and injects recorded
messages into its live bus.

## Record

```bash
modukit-host --root /tmp/host-root --ops=lb \
  --record=/tmp/session.mcap \
  --allow-topic=com.example.my-app.heartbeat

modukit-host --verify-record=/tmp/session.mcap
```

`--verify-record` prints header metadata, attachments, per-topic message
counts, `record payload <topic> <hex>` lines, and gap records
(`record gap <topic> dropped=N total=K`). A topic not named by
`--allow-topic` is not recorded.

## Replay into a booted deployment

```bash
modukit-host /tmp/host-root/bundles/com.example.my-app/0.1.0/modukit.toml \
  --replay=/tmp/session.mcap --pacing=burst
modukit-host --root /tmp/host-root \
  --replay=/tmp/session.mcap --pacing=step
```

Replay boots the target normally, waits for the deployment to become ACTIVE
and for a live subscriber on every recorded topic (bundle subscription or a
recorder allowlist), then injects messages in recorded order into the live
bus. Pacing: `realtime` wall-paces recorded deltas, `burst` publishes
back-to-back, `step` advances the kernel Step/Sim clock by recorded deltas.
Recorded topic bytes and in-payload `capture_ts` are unchanged; replay prints
`replay message topic=... seq=... qos=... data_hex=...`.

Failure modes are explicit:

- `modukit-host --replay=<file>` without a deployment target exits 2 with
  `replay requires a deployment target`;
- a recorded topic with no live consumer exits 1 with
  `replay gap: no live consumer for <topic>`, never a silent drop;
- bundle-originated publishes during replay are normal bus side effects.

Boundaries: the current recorder writes one mcap file from the allowlist
(no log/lifecycle/counter recording, no retention tiers, no rotation, no live
attach). The replay session's boot events may also appear in a concurrent
recording; see `scripts/demo-ops-replay.sh` and
`scripts/demo-ops-record.sh` for the standing proofs.
