//! Shared plumbing for every Phoenix crate and tool.
//!
//! * [`config`]: where the user's files live (never inside the repository).
//! * [`policy`]: the runtime half of rule #1, refusing to write
//!   game-derived data into the source tree.
//! * [`logging`]: one tracing setup for all binaries.
//! * [`pad`]: the keys of the keyboard's stand-in gamepad.

pub mod config;
pub mod folders;
pub mod i18n;
pub mod logging;
pub mod pad;
pub mod policy;
pub mod renamed;

pub use config::Config;
pub use policy::{PolicyError, ensure_outside_repo};

/// Raised by F1 each time a `PHOENIX_GAME_*` row that applies at once is changed: the game's
/// settings hook (`phoenix_loader::game_settings`) then hands the new values to the game.
pub static GAME_SETTINGS_CHANGED: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
