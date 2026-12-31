//! What several tests need: the house, made once, and somebody who looks where they are told to.

use crate::game::Home;
pub use crate::shots::{look_at, look_from};
use std::sync::OnceLock;

/// The house and its light. (Baking it takes a while.)
pub fn home() -> &'static Home {
    static HOME: OnceLock<Home> = OnceLock::new();
    HOME.get_or_init(Home::new)
}

