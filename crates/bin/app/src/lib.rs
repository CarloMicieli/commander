//! Startup and wiring of the Commander desktop application.

pub mod about;
pub mod control;
pub mod localization;
pub mod message;
pub mod shell;
mod storage;
#[cfg(target_os = "linux")]
pub mod system_theme;
pub mod theme;

/// The name of the application. It is the same in every language.
pub const APP_NAME: &str = "Commander";
