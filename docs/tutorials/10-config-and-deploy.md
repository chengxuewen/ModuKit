# Tutorial 10 - Configuration and deployment

This chapter walks a bundle from a packed directory to a running
install-root deployment, then changes a declared config key the way an
operator does.

## Build, pack, install

For a scaffolded script bundle the full lifecycle is quoted in chapter 06;
the same steps apply to native bundles packed with `modukit-bundle pack`:

```bash
modukit new py my-app
modukit-bundle pack my-app --manifest my-app/modukit.toml
modukit-bundle verify my-app
modukit-bundle install --root /tmp/host-root my-app
```

The install tree is:

```text
/tmp/host-root/
├── bundles/<bundle-id>/
│   ├── active                  # version the next boot starts
│   ├── update.pending          # staged next-start version (after update)
│   └── <version>/modukit.toml  # installed bundle
├── data/<bundle-id>/           # writable slot; config.toml lives here
├── staging/                    # consumed by install/update
└── objects/                    # content-addressed >1MiB members
```

`runner` in an `exe` manifest is an absolute site fact; moving interpreters
requires updating the manifest and re-packing (`modukit doctor` re-checks the
environment). The generated C/C++ host ends with an in-memory uninstall; the
disk install tree is removed only by `modukit-bundle uninstall`.

## Declare configuration, then override it offline

A manifest declares hot keys and shipped defaults before `[entry]`:

```toml
config_live = ["greeting"]

[entry]
kind = "exe"
artifact = "echo.py"
runner = "/absolute/path/to/python3"

[config]
greeting = "hello"
```

`modukit config` validates the installed manifest's `config_live` and persists
overrides in the bundle data slot:

```bash
modukit config get  --root /tmp/host-root com.example.my-app greeting   # hello (default)
modukit config set  --root /tmp/host-root com.example.my-app greeting hi
modukit config get  --root /tmp/host-root com.example.my-app greeting   # hi
modukit config list --root /tmp/host-root com.example.my-app            # greeting=hi
modukit config set  --root /tmp/host-root com.example.my-app undeclared x
# exit 1: config key "undeclared" is not declared in bundle ...'s config_live
```

Precedence is manifest `[config]` defaults < persisted overrides. On the next
`modukit-host --root /tmp/host-root`, the host applies persisted overrides
through the kernel config door, which emits the normal `config/<bundle-id>`
bus event (payload `key\tvalue\n`) and keeps the value across restarts.
`modukit-bundle uninstall --root /tmp/host-root <id>` removes the data slot
and its `config.toml`.

Script bundles can declare `config_live` and subscribe to
`config/<bundle-id>` like any topic; the scaffolded script templates do not
subscribe to it by default, and script bundles do not have a bundle-side
timer or runtime-context API (see the [capability ledger](../capability-ledger.md)).

## Run from the install root

```bash
modukit-host --root /tmp/host-root --ops=lb
modukit-host --root /tmp/host-root                    # long-running loop
```

On boot the host selects `update.pending` when present and valid, else
`active`, else the single installed version. A corrupt/missing marker or
target refuses boot without falling back; successful start promotes `active`
and clears `update.pending`. See chapter 13 for update and rollback.
