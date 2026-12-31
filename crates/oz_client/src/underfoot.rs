//! What a step sounds like where it lands, and whether that is under a roof.

use bevy::prelude::*;
use oz_core::{collide::StaticWorld, material::Material, model::Paint, synth::Sfx, worldgen::World};

/// What a step on this spot sounds like.
pub fn underfoot(map: &World, statics: &StaticWorld, feet: Vec3) -> Sfx {
    let ground = map.height(feet.x, feet.z);
    if feet.y - ground > 0.12 {
        // On something that was put there.
        let under = statics.raycast(feet + Vec3::Y * 0.3, Vec3::NEG_Y, 0.7).and_then(|(_, index)| statics.material(index));
        return match under {
            Some(Material::Metal | Material::Armored) => Sfx::StepMetal,
            Some(Material::Masonry) => Sfx::StepStone,
            Some(Material::Vegetation) => Sfx::Step,
            Some(Material::Wood) | None => Sfx::StepWood,
        };
    }
    if ground < map.water - 0.05 {
        return Sfx::StepWater;
    }
    let at = Vec2::new(feet.x, feet.z);
    // (Floors at ground level are only painted on: under a roof it is a floor.)
    if indoors(statics, feet) {
        return Sfx::StepStone;
    }
    // (Sand tracks are laid like roads, but walked like earth.)
    if map.lanes().iter().any(|l| l.paint != Paint::Sand && l.covers(at, 0.0, 0.0)) { Sfx::StepStone } else { Sfx::Step }
}

/// Is there a roof over this point?
pub(crate) fn indoors(statics: &StaticWorld, at: Vec3) -> bool {
    statics.raycast(at + Vec3::Y * 0.3, Vec3::Y, 9.0).is_some()
}
