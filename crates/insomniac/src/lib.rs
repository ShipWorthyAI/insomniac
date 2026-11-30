pub mod cli;
pub mod signal;
pub mod usage_metrics;

pub use insomniac_core::blink;
pub use insomniac_core::config;
pub use insomniac_core::log;

#[cfg(target_os = "macos")]
pub use insomniac_core::mouse;

#[cfg(test)]
mod tests;
