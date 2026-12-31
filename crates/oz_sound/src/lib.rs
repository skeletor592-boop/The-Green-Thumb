//! `oz_sound` - everything heard, made from nothing while the game runs. No recordings, no
//! Bevy: `oz_engine::speaker` plays it.
//!
//! * [`tone`] - draws sounds: noise, strings, struck things, throats, onto a [`tone::Tape`].
//! * [`band`] - three dozen instruments made with it.
//! * [`score`] - music as data, played live and changing with how much is going on.
//! * [`shelf`] - a game's own sounds, made in the background when first wanted.
//! * [`mixer`] - puts it all left, right, behind walls and in a room.

pub mod band;
pub mod mixer;
pub mod score;
pub mod shelf;
pub mod tone;
