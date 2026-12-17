# Tutorial 14 - Troubleshooting and error codes

Start with the read-only probes, then match the failure family.

## First probes

```bash
modukit doctor --prefix <installed-ModuKit-prefix>
modukit status --root /tmp/host-root --json
modukit graph --view diff --json --root /tmp/host-root
modukit-host --root /tmp/host-root --ops=lb
modukit-host --root /tmp/host-root --ops=lb --log-file=/tmp/host.jsonl
tail -20 /tmp/host.jsonl
```

## Exit codes and typed failures

| Surface | Code / message | Meaning and fix |
|---|---|---|
| `modukit-host` | exit 2 | usage / bad option / replay without a deployment target |
| `modukit-host` | exit 3 | manifest or install-root read/parse/selection failure |
| `modukit-host` | exit 4 / 5 / 6 | install / resolve / start failure (spawn, HELLO, ABI, registration) |
| `modukit-host` | exit 7 / 8 | recorder open / log sink open failure (unwritable path) |
| `modukit-bundle pack` | exit 2 | usage: manifest mode mixed with `--id/--version/--artifact` |
| `modukit-bundle` | `no artifact` | manifest artifact missing from the directory |
| `modukit-bundle` | `carries no hash-manifest entry` | `verify`/`install` refused an artifact absent from `[[files]]` |
| `modukit-bundle` | checklist/hash mismatch | tampered or drifted member; rebuild and re-pack |
| `modukit-bundle` | `bundle id ... is already installed` | duplicate identity (D34); uninstall or bump version and use `update` |
| `modukit-host --root` | `directory is missing` / `is empty` / `multiple installed versions` | marker/target refusal; fix or remove marker, never expect fallback |
| `modukit config` | `not declared in ... config_live` | undeclared key; declare it in `config_live` first |
| `modukit-host start` | `DependencyMissing` / parked RESOLVED | required dependency absent; install/start provider or check `graph --view diff` |
| `modukit-host --replay` | `replay gap: no live consumer for <topic>` | boot a deployment that subscribes, or add a recorder `--allow-topic` |
| `modukit doctor` | missing tool / prefix row | install the package (`cmake --install <build-tree> --prefix <dir>`), add `<dir>/bin` to PATH |

## Reading logs and recordings

- Host logs: `--log-file` writes JSON lines (`level`, `seq`, `time`,
  `component`, `message`); an unwritable path fails at boot with `log sink`.
  Rotation is external.
- Recording: `--record=<file> --allow-topic=<topic>` (default nothing);
  `--verify-record=<file>` prints metadata, message counts and payload hex.
- Replay prints `replay header` and `replay message` rows; a missing target or
  consumer is an explicit error, not a partial success.
