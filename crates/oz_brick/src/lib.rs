//! `oz_brick` - brick contraptions with real physics, and nothing about how they are drawn.
//!
//! * [`grid`] - cells and the 24 orientations.
//! * [`part`], [`catalog`] - what parts are, and every part there is.
//! * [`build`] - a contraption: placing, linking, wiring, what moves with what.
//! * [`control`] - the in-game controller and its channels.
//! * [`level`], [`levels`] - obstacle courses as data.
//! * [`sim`] - all of it running: rigid bodies, drivetrains, ropes, power, water, triggers.
//! * [`fighters`] - ready-made robots for battles, and their drivers.
//! * [`racers`] - ready-made machines for tracks and pitches, and robots that can play every game.
//! * [`designs`], [`proven`] - reference machines and the drivers that prove each level can be won.

pub mod build;
pub mod catalog;
pub mod control;
pub mod designs;
pub mod fighters;
pub mod grid;
pub mod level;
pub mod levels;
pub mod part;
pub mod proven;
pub mod racers;
pub mod sim;
