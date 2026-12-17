# Tutorial 15 - The composed example

`examples/composed-app/` is the coherent end-to-end example. It uses the
**C++ native band**: one exe-placement C++ bundle declares ABI v4, acquires
the runtime context, registers a service with properties, publishes and
receives a bus seed inside start, reads the config declaration path on the
host, schedules a timer job, logs through the runtime context, and is driven
through the full operator lifecycle.

Run the whole scenario from the checkout:

```bash
bash examples/composed-app/run.sh
bash scripts/demo-composed.sh    # standing gate wrapper: demo-composed: PASS
```

The scenario script builds a scratch package prefix if `MODUKIT_PREFIX` is not
set, then:

1. builds the C++ bundle (`examples/composed-app/src/composed.cc`);
2. emits the manifest from `examples/composed-app/modukit.toml.in` (config
   declaration + `[[provides]]`) and runs `modukit-bundle pack --manifest` /
   `verify`;
3. installs it into a scratch host root and sets the declared config key
   offline (`modukit config set ... greeting hi`);
4. boots `modukit-host --root` for read-only ops, recording the heartbeat and
   status topics plus the `config/<bundle-id>` event, and writing the host
   log file;
5. checks `modukit status --root --json` and
   `modukit graph --root --view declared --json`;
6. replays the recorded session into the booted deployment (`--replay`,
   `--pacing=burst`), then verifies the replay recording;
7. builds version `0.2.0`, stages `modukit-bundle update`, restarts the host
   and checks promotion to `active=0.2.0`, cleared `update.pending`, and the
   persisted config event;
8. uninstalls and checks the install and data trees are gone.

What the example demonstrates per capability:

| Capability | Proof in the scenario |
|---|---|
| Service | service registered with properties; `modukit status`/`ops=lb` show it ACTIVE |
| Bus | heartbeat self-echo inside start; status payload recorded |
| Config | offline `modukit config set/get`; boot `config/<id>` event recorded; override persists across update |
| Timer | absolute-deadline `timer_schedule` token logged in the status payload |
| Ops/logs | `status --json`, `graph --json`, `--ops=lb`, structured `--log-file` |
| Record/replay | heartbeat/status/config recording, replay into booted deployment |
| Update | `update.pending` staged, boot promotes `active` to `0.2.0`, config persists |

## Smaller band-matched examples

The script doors have fewer capabilities: Python/JS bundles support the
service + bus wire doors and the same pack/verify/install/update protocol,
but no bundle-side timer or v4 runtime context; host ConfigAdmin events are
observable if the script subscribes to `config/<bundle-id>`. Use:

- `bash scripts/demo-script-lifecycle.sh` - generated Python/JS pack ->
  verify -> tamper RED -> install -> boot -> update -> uninstall;
- `bash scripts/demo-cli.sh` - all four scaffold bands;
- chapters 06, 07 and 08 for script bundles, library wrapping and composition.

Read-only `modukit status` and `modukit graph` accept dl-only deployments
(the in-process kernel) as well as exe-only deployments; mixed `dl` + `exe`
sets are refused explicitly, and `modukit-host` remains exe-only (no
composite executor).
