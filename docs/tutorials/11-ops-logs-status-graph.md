# Tutorial 11 - Ops, logs, status and graph

The read-only operator face is `modukit status`, `modukit graph`, and
`modukit-host --ops=...`. None of them writes the install tree.

## Status

```bash
modukit status my-app/modukit.toml
modukit status --json my-app/modukit.toml
modukit status --root /tmp/host-root --json
modukit status --json one/modukit.toml two/modukit.toml
```

Human output prints `bundle`, `service`, `topic`, `ledger` and `counters`
lines. `--json` returns the same fields as one JSON object
(`bundles`, `services`, `topics`, `ledger`, `counters`). Only `exe` manifests
are served; a `dl` manifest is refused with `status serves exe manifests only`.

## Graph

```bash
modukit graph --view declared my-app/modukit.toml
modukit graph --view observed --format dot my-app/modukit.toml
modukit graph --view diff --format mermaid my-app/modukit.toml
modukit graph --view diff --json --root /tmp/host-root
```

Views: `declared` reads manifests without booting; `observed` boots the exe
deployment and reads the live registry/edge ledger; `diff` (default) reports
declared-not-observed and observed-undeclared edges. Formats: `text`
(default), `json`, `dot`, `mermaid`. `--json` is the alias for
`--format json`. `--root` accepts the install root and selects the same
active/pending version read-only (no marker writes).

## Host ops

```bash
modukit-host --root /tmp/host-root --ops=lb
modukit-host --root /tmp/host-root --ops='query:(service.id=com.example.my-app)'
modukit-host --root /tmp/host-root --ops=dm
modukit-host --root /tmp/host-root --ops=header
```

These boot, print one answer, stop gracefully and exit; mutating commands
are deliberately not carried on this channel.

## Logs

The kernel logger writes the event ring; the host exposes an explicit file
sink (and optional stderr mirror):

```bash
modukit-host --root /tmp/host-root --ops=lb \
  --log-file=/tmp/modukit-host.jsonl --log-stderr
tail -f /tmp/modukit-host.jsonl
```

Each line is one JSON record with `level`, `seq`, `time`, `component` and
`message`. The path is validated at boot; an unwritable path fails clearly
with `log sink ...`. The file is flushed on shutdown; rotation is external
(logrotate/systemd/journald), never in-host. See
`scripts/demo-ops-logs-config.sh` for the standing proof.
