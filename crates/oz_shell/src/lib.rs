//! What makes Opnix Zone one program: every game and the shelf share one window ([`frame`]),
//! one loading screen between them ([`curtain`]), one lettering for both ([`typeface`]) and the
//! settings that are about the player rather than a game ([`shared`]).
//!
//! A game started by itself uses the same code; it then has no shelf to go back to.

pub mod curtain;
pub mod fit;
pub mod frame;
#[cfg(windows)]
mod icon;
#[cfg(feature = "profile")]
pub mod profile;
pub mod shared;
pub mod outside;
#[cfg(feature = "audio")]
pub mod speaker;
pub mod typeface;

pub use curtain::{Deaf, Leave, LoadsFirst, ShellPlugin};
pub use frame::{Place, launched, quit_label, window};
pub use shared::Shared;
