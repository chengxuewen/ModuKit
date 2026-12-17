# Tutorial 13 - Multi-bundle deploy, update and rollback

The install-root mode deploys every bundle under `<host-root>/bundles/<id>/`
in one host boot, ordered by `start_level` and declared requires/provides
edges (the same DAG as a flat deploy directory).

## Multi-bundle deployment

Install each bundle into the same root:

```bash
modukit-bundle install --root /tmp/host-root provider-bundle
modukit-bundle install --root /tmp/host-root consumer-bundle
modukit-host --root /tmp/host-root --ops=lb
```

The host starts provider and consumer in DAG order, prints one
`modukit-host: ACTIVE bundle=<id>` line per bundle, and stops in reverse
order on SIGTERM/SIGINT. Host shutdown stops bundles and leaves the disk
install tree intact; disk and data removal stays with
`modukit-bundle uninstall --root /tmp/host-root <id>`.

## Update activation

`modukit-bundle update` verifies a new version and stages it with
`update.pending`; it does not change the running `active` version:

```bash
modukit-bundle update --root /tmp/host-root consumer-bundle-v2
cat /tmp/host-root/bundles/com.example.consumer/active         # still 0.1.0
cat /tmp/host-root/bundles/com.example.consumer/update.pending # 0.2.0
modukit-host --root /tmp/host-root --ops=lb                     # boots 0.2.0
cat /tmp/host-root/bundles/com.example.consumer/active         # now 0.2.0
test ! -e /tmp/host-root/bundles/com.example.consumer/update.pending
```

Rules:

- pending target is validated (version directory, manifest id/version,
  artifact presence) before start;
- promotion to `active` and clearing `update.pending` happen only after a
  successful start; a crash between the two writes is idempotent on restart;
- a missing/corrupt pending marker or target refuses boot and keeps the old
  `active` record for diagnosis/rollback - there is no silent fallback;
- explicit `active` wins when there is no pending; without any marker only a
  single installed version is accepted (several versions are ambiguous);
- rollback is an atomic pointer switch: replace `active` with the old version
  (write a temp file, then rename it over `active`) and restart.

Rehearse the refusal paths with `scripts/demo-install-root.sh` and the
script-bundle lifecycle (pack/verify/tamper RED/install/boot/update/uninstall)
with `scripts/demo-script-lifecycle.sh`.
