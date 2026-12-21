//! Shared core of the `calculator` CLI and the `calculator-server` HTTP API.

pub mod cost;
pub mod helpers;
pub mod prices;

#[cfg(feature = "server")]
pub mod server;
