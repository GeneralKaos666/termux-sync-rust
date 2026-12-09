# Frequently Asked Questions

## What is termux-sync-tui?

A Ratatui dashboard for the official [termux-sync](https://github.com/djunekz/termux-sync)
CLI. It renders backups, schedules, logs, and live operation progress. The CLI owns
backup and restore.

## Does it work with the current upstream release?

Not yet. Upstream `termux-sync` 1.3.x has no `--json-events` mode. A pull request adding
the protocol is pending. Until it lands, the TUI needs a CLI build that supports the
flag.

## How do I install it?

```bash
pkg install rust git
git clone https://github.com/GeneralKaos666/termux-sync-rust ~/termux-sync-tui
cd ~/termux-sync-tui
bash install.sh
```

Or:

```bash
cargo install --path .
```

This installs only `$PREFIX/bin/termux-sync-tui`. Install the official `termux-sync`
CLI separately.

## Is there a .deb or crates.io package?

Not right now. The package, binary, and deb were renamed to `termux-sync-tui`, the
version line was reset to `0.1.0`, and crates.io publishing is disabled while the name
and version are settled.

## Does the TUI create backups?

No. It calls `termux-sync` for backup, restore, delete, and clear-cache. It reads
`config.json`, `manifest.json`, and `sync.log` for display only.

## Where does it store data?

The TUI keeps its own history in the termux-sync config directory. Backups,
configuration, and logs stay where the official CLI puts them,
`~/.config/termux-sync/`.

## How do I update or uninstall it?

```bash
cd ~/termux-sync-tui
git pull --ff-only
bash install.sh
```

```bash
rm -f "$PREFIX/bin/termux-sync-tui"
```

Uninstalling the TUI does not delete backups or configuration.

## The icons look broken

Use `--ascii` or set `TERMUX_SYNC_TUI_ASCII=1`.

## Where are the keys and recovery steps?

See [docs/tui/README.md](docs/tui/README.md) and
[docs/tui/RUNBOOK.md](docs/tui/RUNBOOK.md).
