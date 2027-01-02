//! The Green Thumb: a quiet house with good light, and plants to grow in it from seed.
//!
//! The rules know nothing of the picture: [`play`] moves everything on, [`plants`] and [`house`]
//! say what there is to see, and [`light`] how bright it is where. The rest puts that on the
//! screen, with what Opnix Zone's games share.
// `Interaction`: Bevy means to replace it in a later version. It works as ever in this one.
#![allow(deprecated)]

mod asks;
mod bag;
mod bar;
mod board;
mod books;
mod cans;
mod chat;
mod coop;
mod face;
mod files;
mod ails;
mod foods;
mod film;
mod folk;
mod gallery;
mod game;
mod grain;
mod hands;
mod house;
mod keys;
mod lesson;
mod light;
mod menu;
mod net;
mod notices;
mod outfit;
mod units;
mod young;
mod plants;
mod play;
mod scene;
mod search;
mod settings;
mod shape;
mod shelves;
pub mod shelf;
mod shots;
mod sieve;
mod soils;
mod stock;
mod trailer;
#[cfg(feature = "audio")]
mod music;
#[cfg(feature = "audio")]
mod sound;
mod weather;
#[cfg(test)]
mod testing;

use bevy::prelude::*;

pub use files::with_notes;

/// Runs the game until it is left.
pub fn run() {
    // The whole screen from the first moment.
    let window = Window { mode: oz_shell::frame::mode(true), ..oz_shell::window("The Green Thumb") };
    let here = oz_shell::Place { id: "sill", title: "THE GREEN THUMB", accent: [0.62, 0.80, 0.38], run };
    App::new()
        .insert_resource(oz_shell::LoadsFirst(here))
        .add_plugins((oz_shell::frame::plugins(window, default()), oz_shell::ShellPlugin))
        .add_plugins((oz_engine::swift::SwiftPlugin, oz_engine::small::SmallPlugin, oz_engine::frugal::FrugalPlugin, oz_engine::turns::TurnsPlugin))
        .add_plugins((game::plugin, scene::plugin, face::plugin, #[cfg(feature = "audio")] (sound::plugin, music::plugin)))
        .run();
}
