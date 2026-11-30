//! Core library for insomniac.
//!
//! Owns the shared `insomniac_cg` C shim (compiled via `build.rs`) and the
//! config, blink, logging, and mouse modules used by the CLI and future apps.

pub mod blink;
pub mod config;
pub mod engine;
pub mod idle;
pub mod log;
pub mod metrics;
pub mod runtime_status;
pub mod schedule;

#[cfg(target_os = "macos")]
pub mod mouse;
