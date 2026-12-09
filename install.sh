#!/data/data/com.termux/files/usr/bin/bash
# Build and install the termux-sync-tui binary.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")" && pwd)"
PREFIX="${PREFIX:-/data/data/com.termux/files/usr}"
BIN="$PREFIX/bin"

echo "Building termux-sync-tui (release)..."
cargo build --locked --release --manifest-path "$ROOT/Cargo.toml" --bins

install -Dm755 "$ROOT/target/release/termux-sync-tui" "$BIN/termux-sync-tui"

echo "Installed:"
"$BIN/termux-sync-tui" --version

if ! command -v termux-sync >/dev/null 2>&1; then
    echo "note: install the official termux-sync CLI before using the dashboard" >&2
fi
