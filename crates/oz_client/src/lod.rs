//! Drawing less of what is far away.
//!
//! - [`Lod`]: a mesh with plainer versions of itself, each good for as long as what it leaves
//!   out is smaller than about a pixel on this screen (so a scope brings everything back);
//! - [`skip_specks`]: anything at all that would cover less than a pixel or so is not drawn.
//!
//! None of it can be seen, so it is the same for everyone, whatever their settings.

use crate::{view::WorldCamera};
use bevy::{
    camera::{primitives::Aabb, visibility::{VisibilitySystems, VisibleEntities}},
    math::Affine3A,
    prelude::*,
};
use oz_sim::prelude::*;

/// Pixels a difference may cover before it matters. (`OPNIX_EXACT` draws everything exactly, to
/// compare pictures.)
pub fn leniency() -> f32 {
    static EXACT: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *EXACT.get_or_init(|| std::env::var("OPNIX_EXACT").is_ok()) { 1e-6 } else { 0.9 }
}

/// A mesh in several versions: what each leaves out or gets wrong (metres), exact one first.
#[derive(Component, Clone)]
pub struct Lod {
    pub levels: Vec<(f32, Handle<Mesh>)>,
    pub now: usize,
}

impl Lod {
    /// The plainest version that still looks right from `distance`, with `scale` pixels to a
    /// metre at one metre. (Going plainer takes a little more than coming back.)
    fn pick(&self, distance: f32, scale: f32, leniency: f32) -> usize {
        let fits = |i: usize| self.levels[i].0 * scale < leniency * distance * if i > self.now { 0.9 } else { 1.0 };
        (1..self.levels.len()).rev().find(|i| fits(*i)).unwrap_or(0)
    }
}

/// Pixels to a metre, one metre away.
pub fn pixels(camera: &Camera, lens: &PerspectiveProjection) -> f32 {
    camera.physical_target_size().map_or(720.0, |s| s.y as f32) / (2.0 * (lens.fov * 0.5).tan())
}

pub struct LodPlugin;

impl Plugin for LodPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostUpdate, (pick_levels.before(VisibilitySystems::CheckVisibility), skip_specks.after(VisibilitySystems::CheckVisibility)).run_if(in_state(MatchPhase::Active)));
    }
}

/// How far the nearest point of a box is.
fn gap(eye: Vec3, place: &Affine3A, bounds: &Aabb) -> f32 {
    let middle = place.transform_point3a(bounds.center);
    let half = place.matrix3.abs() * bounds.half_extents;
    ((middle - bevy::math::Vec3A::from(eye)).abs() - half).max(bevy::math::Vec3A::ZERO).length()
}

fn pick_levels(cameras: Query<(&Camera, &Transform, &Projection), With<WorldCamera>>, mut meshes: Query<(&mut Lod, &mut Mesh3d, &GlobalTransform, &Aabb)>) {
    let Ok((camera, eye, Projection::Perspective(lens))) = cameras.single() else { return };
    let (scale, leniency) = (pixels(camera, lens), leniency());
    for (mut lod, mut mesh, place, bounds) in &mut meshes {
        let pick = lod.pick(gap(eye.translation, &place.affine(), bounds), scale, leniency);
        if pick != lod.now {
            lod.now = pick;
            mesh.0 = lod.levels[pick].1.clone();
        }
    }
}

fn skip_specks(mut cameras: Query<(&Camera, &GlobalTransform, &Projection, &mut VisibleEntities), With<WorldCamera>>, bounds: Query<(&GlobalTransform, &Aabb)>) {
    let Ok((camera, eye, Projection::Perspective(lens), mut seen)) = cameras.single_mut() else { return };
    let least = leniency() / pixels(camera, lens);
    let eye = eye.translation_vec3a();
    for list in seen.entities.values_mut() {
        list.retain(|e| {
            let Ok((place, bounds)) = bounds.get(*e) else { return true };
            let place = place.affine();
            let across = (place.matrix3.abs() * bounds.half_extents).length_squared();
            across > least * least * place.transform_point3a(bounds.center).distance_squared(eye)
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plainer_with_distance_finer_through_a_scope() {
        let lod = |now| Lod { levels: vec![(0.0, default()), (0.1, default()), (0.8, default())], now };
        assert_eq!(lod(0).pick(10.0, 700.0, 1.0), 0);
        assert_eq!(lod(0).pick(100.0, 700.0, 1.0), 1);
        assert_eq!(lod(0).pick(800.0, 700.0, 1.0), 2);
        // Eight times the magnification: the exact one again.
        assert_eq!(lod(1).pick(100.0, 5600.0, 1.0), 0);
        // No to and fro at the edge.
        assert_eq!((lod(0).pick(72.0, 700.0, 1.0), lod(1).pick(72.0, 700.0, 1.0)), (0, 1));
    }
}
