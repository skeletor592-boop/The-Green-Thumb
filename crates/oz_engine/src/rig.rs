//! A creature in six sculpted pieces, before it is given bones by [`crate::skeleton`].

use crate::sculpt::Shape;
use bevy::math::Vec3;

/// A piece of a body, and where the joint it hangs from is.
#[derive(Clone, Default)]
pub struct Limb {
    pub at: Vec3,
    pub shape: Shape,
}

/// Six limbs, and how much larger than it was drawn it stands.
#[derive(Clone)]
pub struct Rig {
    pub parts: [Limb; 6],
    pub scale: f32,
}

pub const TRUNK: usize = 0;
pub const HEAD: usize = 1;
pub const LEFT: usize = 2;
pub const RIGHT: usize = 3;
pub const LEG_L: usize = 4;
pub const LEG_R: usize = 5;
