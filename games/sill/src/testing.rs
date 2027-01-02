//! What several tests need: the house, made once, and somebody who looks where they are told to.

use crate::game::{Game, Home};
pub use crate::shots::{look_at, look_from};
use std::sync::OnceLock;

/// The house and its light. (Baking it takes a while.)
pub fn home() -> &'static Home {
    static HOME: OnceLock<Home> = OnceLock::new();
    HOME.get_or_init(Home::new)
}

/// A game as it is when it was never played, past the intro.
pub fn game() -> Game {
    let mut g = Game::open(home());
    g.leave_stage();
    g.paused = true;
    g.sizes = vec![(2560, 1440), (1920, 1080), (1280, 720)];
    g
}
