//! What several tests need: the house, made once, and somebody who looks where they are told to.

use crate::{game::Home, play::Play};
use glam::Vec3;
use std::sync::OnceLock;

/// The house and its light. (Baking it takes a while.)
pub fn home() -> &'static Home {
    static HOME: OnceLock<Home> = OnceLock::new();
    HOME.get_or_init(Home::new)
}

pub fn look_at(p: &mut Play, at: Vec3) {
    let way = (at - p.eye()).normalize();
    (p.yaw, p.pitch) = ((-way.x).atan2(-way.z), way.y.asin());
}

/// The same, from a place on the floor.
pub fn look_from(p: &mut Play, from: Vec3, at: Vec3) {
    p.feet = from;
    look_at(p, at);
}
