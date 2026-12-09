//! Terminal UI for `termux-sync`.
//!
//! The library is an implementation detail of the `termux-sync-tui` binary. It
//! is public because Cargo binaries cannot access private library items, but no
//! API stability is promised.

pub mod core;
pub mod frontdoor;
pub mod port;
pub mod tui;
