//! What stands for the game on the shelf of Opnix Zone: the well, somebody in good armour with a
//! lamp, and what is coming up to meet them.

use super::beings::{self, Outfit};
use crate::{
    data::{arms::{Element, Weapon}, foes::Kind, gear::{Quality, Slot, What}, looks::Looks, suits::{PLACES, Suit}},
    sim::wardrobe::{Dressed, Seen},
    sound::cues::Cue,
};
use bevy::prelude::*;
use oz_core::synth::stereo_wav;
use oz_engine::{rig::{HEAD, LEFT, RIGHT, Rig}, sculpt::Shape};
use oz_sound::{shelf::Cue as _, tone::RATE};
use std::f32::consts::PI;

/// How a figure holds itself, in radians: forward and up is more than nothing.
struct Stand {
    head: Vec3,
    left: Vec3,
    right: Vec3,
}

/// Over the edge with both arms, and its face turned up.
const CLIMBING: Stand = Stand { head: Vec3::new(0.35, 0.25, 0.22), left: Vec3::new(1.75, 0.0, -0.30), right: Vec3::new(1.95, 0.0, 0.42) };
/// The lamp held out, the blade low.
const WAITING: Stand = Stand { head: Vec3::new(-0.10, 0.30, 0.0), left: Vec3::new(0.95, 0.0, -0.18), right: Vec3::new(0.25, 0.0, 0.22) };

/// The limbs turned about their joints and made one, facing +z as things on the shelf do.
fn posed(rig: &Rig, stand: &Stand) -> Shape {
    let mut whole = Shape::default();
    for (i, limb) in rig.parts.iter().enumerate() {
        let turn = match i {
            HEAD => stand.head,
            LEFT => stand.left,
            RIGHT => stand.right,
            _ => Vec3::ZERO,
        };
        whole.join(&limb.shape, Transform::from_translation(limb.at).with_rotation(Quat::from_euler(EulerRot::ZYX, turn.z, turn.y, turn.x)));
    }
    whole.moved(Transform::from_rotation(Quat::from_rotation_y(PI)).with_scale(Vec3::splat(rig.scale)))
}

/// The well in the middle of the town.
pub fn well() -> Shape {
    super::village::well()
}

/// What comes up out of it. Its feet are at nought.
pub fn climber() -> Shape {
    posed(&beings::made(Kind::Ghoul), &CLIMBING)
}

/// Whoever goes down tonight, dressed for it. Their feet are at nought.
pub fn delver() -> Shape {
    let mut worn = Dressed::default();
    for slot in PLACES {
        worn.worn[slot as usize] = Some(Seen { what: What::Piece(Suit::Gravewarden, slot), tier: 5, named: None, quality: Quality::Dread });
    }
    worn.worn[Slot::Mask as usize] = None;
    posed(&beings::delver(&Outfit { seat: 0, looks: Looks::default(), weapon: Some((Weapon::Sword, Element::None)), off: None, lit: true, worn }), &WAITING)
}

/// The bell of the parish, as a WAV file.
pub fn call() -> Vec<u8> {
    const LOUDEST: f32 = i16::MAX as f32;
    let both: Vec<f32> = Cue::Snd(crate::sim::Snd::Bell).draw(0).iter().flat_map(|s| [f32::from(*s) / LOUDEST; 2]).collect();
    stereo_wav(&both, RATE)
}
