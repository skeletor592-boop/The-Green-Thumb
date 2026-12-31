//! Slipstone: a marble, a clock and a way down.

// `Interaction` and `Button`: Bevy means to replace them with `Hovered`/`Pressed` in a later
// version. They work as ever in this one; every menu leans on them, so that is its own job.
#![allow(deprecated)]

pub use oz_arcade::{clipboard, face, ui};

pub mod app;
pub mod campaign;
pub mod controls;
pub mod editor;
pub mod endless;
pub mod together;
pub mod twist;
pub mod fx;
pub mod geometry;
pub mod hud;
pub mod level;
pub mod look;
pub mod marbles;
pub mod menus;
pub mod music;
pub mod natures;
pub mod online;
pub mod options;
pub mod physics;
pub mod picture;
pub mod pilot;
pub mod race;
pub mod save;
pub mod scenery;
pub mod shots;
pub mod sound;
pub mod stage;
pub mod studio;
