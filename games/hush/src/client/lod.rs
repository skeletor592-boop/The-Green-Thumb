//! How much is drawn, as the options have it. The work itself is the engine's
//! ([`oz_engine::lod`], [`oz_engine::pace`]).

pub use oz_engine::{lod::*, pace::Worth};

use super::{eye::{Eye, WorldEye}, options::{Options, Set}};
use bevy::{light::{DirectionalLightShadowMap, PointLightShadowMap}, prelude::*};

/// What the options ask for, or the frame rate when they leave it to that.
pub fn weigh(o: Res<Options>, time: Res<Time<Real>>, eye: Res<Eye>, fog: Query<&DistanceFog, With<WorldEye>>, mut looked: ResMut<Looked>, mut w: ResMut<Worth>, screens: Query<&bevy::window::Monitor>, mut point: ResMut<PointLightShadowMap>, mut moon: ResMut<DirectionalLightShadowMap>) {
    w.screens(screens.iter());
    let changed = w.watch((o.n(Set::Detail) as usize).checked_sub(1), time.delta_secs());
    if changed || w.is_added() {
        point.size = [256, 512, 1024][w.level];
        moon.size = [512, 1024, 2048][w.level];
    }
    let end = fog.single().ok().map_or(340.0, |f| match f.falloff {
        FogFalloff::Linear { end, .. } => end,
        _ => 340.0,
    });
    // Coarser machines look with bigger pixels.
    let rows = if o.rows() == 0 { 1080.0 } else { o.rows() as f32 };
    *looked = Looked { at: eye.at, pixel: 1.37 / rows * [2.6, 1.6, 1.0][w.level], end, reach: [0.6, 0.85, 1.0][w.level], ..default() };
}
