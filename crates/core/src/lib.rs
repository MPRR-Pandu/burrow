//! `burrow-core` — shared types for the burrow reverse-proxy / tunnel manager.
//!
//! burrow is a Rust rewrite of [boringproxy](https://github.com/boringproxy/boringproxy).
//! This crate holds the wire/data types shared by `burrow-server` and `burrow-client`.

/// Crate version, surfaced by both binaries' `--version`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub mod dto;
