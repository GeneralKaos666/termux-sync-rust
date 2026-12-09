<p align="center">
  <img src="https://raw.githubusercontent.com/GeneralKaos666/termux-sync-rust/main/assets/logo.svg" alt="termux-sync logo" width="420">

[![Rust 1.100+](https://img.shields.io/badge/rust-1.100%2B-8a4b00?badge.svg)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/license-MIT-1b6b3a?badge.svg)](LICENSE)
[![Termux](https://img.shields.io/badge/Termux-compatible-146c2e?badge.svg)](https://termux.dev)
[![PRs welcome](https://img.shields.io/badge/PRs-welcome-146c2e?badge.svg)](CONTRIBUTING.md)
</p>

# termux-sync-tui

A Ratatui dashboard for [termux-sync](https://github.com/djunekz/termux-sync), the
Termux backup and restore CLI maintained by [djunekz](https://github.com/djunekz).

The TUI is a frontend. It does not create archives or write manifests. It runs the
official `termux-sync` CLI with `--json-events`, renders live stages and logs, lists
local and remote backups, and gates restore behind a package diff and a typed
confirmation.

> **Status:** upstream `termux-sync` 1.3.x does not expose `--json-events` yet. A pull
> request adding the protocol is pending. Until that lands, the TUI needs a CLI build
> that supports the flag.

<p align="center">
  <img src="https://raw.githubusercontent.com/GeneralKaos666/termux-sync-rust/main/assets/tui.png" alt="termux-sync-tui dashboard with four backups, storage totals, and recent log lines" width="900">
</p>

## Features

| Feature | Description |
|---|---|
| Dashboard | Backups, storage totals, schedule, and recent log lines in one view |
| Live operations | Stage, progress, log, and error events from the CLI |
| Restore gate | Package diff and a typed `RESTORE` confirmation before changes |
| Local and remote listings | Reads the same backups the CLI creates |
| Terminal friendly | Narrow layouts, touch targets, and an ASCII fallback |

## Requirements

```text
Rust 1.100 or newer (pkg install rust)
termux-sync with --json-events support
dpkg (included in Termux)
```

Optional:

- `rclone` for Google Drive (`pkg install rclone`)
- `git` only to clone this repository (`pkg install git`)

## Installation

```bash
pkg install rust git
git clone https://github.com/GeneralKaos666/termux-sync-rust ~/termux-sync-tui
cd ~/termux-sync-tui
bash install.sh
```

Or build and install with Cargo:

```bash
cargo install --path .
```

The package is not published to crates.io or the apt repository while the name and
version line are being settled. Download or build the TUI only from this repository.

## Usage

```bash
termux-sync-tui
```

Use `--ascii` or `TERMUX_SYNC_TUI_ASCII=1` when the terminal font renders the icons
badly. Keys and layout live in [docs/tui/README.md](docs/tui/README.md); recovery steps
live in [docs/tui/RUNBOOK.md](docs/tui/RUNBOOK.md).

## Compatibility

The official CLI owns `config.json`, `manifest.json`, `packages.txt`, and the
`home.tar.*` / `usr_etc.tar.*` archive layout. The TUI reads those files for display
and does not change their schema. Backups remain compatible with the Python project
in both directions.

## Development

```bash
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
bash tests/pty.sh
bash tests/deb.sh
```

The deb build produces `termux-sync-tui_<version>_<arch>.deb` and installs only the
`termux-sync-tui` binary.

## Credits

- Original CLI and backup format: [djunekz/termux-sync](https://github.com/djunekz/termux-sync)
- TUI implementation: [GeneralKaos666/termux-sync-rust](https://github.com/GeneralKaos666/termux-sync-rust)

## License

MIT License. See [LICENSE](LICENSE).
