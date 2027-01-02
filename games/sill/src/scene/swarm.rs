//! The bugs that run about on a plant while somebody is after them (`play/hunt.rs`), and the small light that is held
//! over them, so that they are seen at night as well.

use super::{Eye, Kit, mesh};
use crate::{
    ails::Ail,
    game::Game,
    play::{BUGS, Hunt, Work},
    shape::{Look, Shape, hex},
};
use bevy::{light::NotShadowCaster, prelude::*, render::view::ColorGrading};

/// One of them, by its place among them.
#[derive(Component)]
pub struct Crawler(usize);
#[derive(Component)]
pub struct Torch;

/// A bug about as large as 1, which looks along -z and stands on y = 0.
fn body(ail: Ail) -> Shape {
    let (back, head, legs) = match ail {
        Ail::Mites => (0xd0401c, 0x7a1c0e, 0x5a140a),
        Ail::Mealybugs => (0xf4f1ea, 0xd9a9a4, 0xa88a84),
        _ => (0xb6cf3c, 0x55661c, 0x39440f),
    };
    let v = Vec3::new;
    let mut s = Shape::default();
    for (z, r, high) in [(0.34, 0.34, 0.34), (0.0, 0.44, 0.4), (-0.32, 0.33, 0.34)] {
        s.ball(v(0.0, high, z), r, hex(back), 14, 0.82);
    }
    s.ball(v(0.0, 0.32, -0.66), 0.25, hex(head), 12, 0.9);
    for side in [-1.0, 1.0] {
        s.ball(v(side * 0.13, 0.42, -0.84), 0.075, hex(0xf6f2e4), 8, 1.0);
        s.ball(v(side * 0.14, 0.44, -0.9), 0.04, hex(0x100c0a), 6, 1.0);
        s.tube(&[v(side * 0.1, 0.5, -0.8), v(side * 0.22, 0.72, -1.05), v(side * 0.34, 0.7, -1.25)], 5, None, |_| 0.022, |_| hex(legs));
        for z in [-0.28, 0.04, 0.34] {
            s.tube(&[v(side * 0.3, 0.3, z), v(side * 0.68, 0.46, z * 1.25), v(side * 0.86, 0.0, z * 1.5)], 5, None, |_| 0.035, |_| hex(legs));
        }
    }
    if ail == Ail::Mealybugs {
        // Woolly all round.
        for i in 0..16 {
            let a = i as f32 * std::f32::consts::TAU / 16.0;
            s.tube(&[v(a.cos() * 0.34, 0.3, a.sin() * 0.55), v(a.cos() * 0.62, 0.22, a.sin() * 0.86)], 5, None, |t| 0.05 * (1.0 - t * 0.7), |_| hex(0xfffdf6));
        }
    }
    s
}

fn hunt(game: &Game) -> Option<&Hunt> {
    match &game.play.chore.as_ref()?.work {
        Work::Hunt(h) => Some(h),
        _ => None,
    }
}

#[allow(clippy::too_many_arguments)]
pub fn crawl(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<Game>,
    kit: Res<Kit>,
    mut meshes: ResMut<Assets<Mesh>>,
    eyes: Query<(&Transform, &ColorGrading), (With<Eye>, Without<Crawler>, Without<Torch>)>,
    mut bugs: Query<(Entity, &Crawler, &mut Transform), Without<Torch>>,
    mut torches: Query<(Entity, &mut Transform, &mut PointLight), With<Torch>>,
) {
    let Some(h) = hunt(&game) else {
        bugs.iter().map(|b| b.0).chain(torches.iter().map(|t| t.0)).for_each(|e| commands.entity(e).despawn());
        return;
    };
    if bugs.is_empty() {
        let body = meshes.add(mesh(body(h.ail)));
        for i in 0..BUGS {
            commands.spawn((Crawler(i), Mesh3d(body.clone()), MeshMaterial3d(kit.looks[&Look::Fruit].clone()), Transform::from_scale(Vec3::ZERO), NotShadowCaster));
        }
        commands.spawn((Torch, PointLight { intensity: 0.0, range: 4.0, color: Color::srgb(1.0, 0.95, 0.86), shadow_maps_enabled: false, ..default() }, Transform::default()));
    }
    let t = time.elapsed_secs();
    for (_, which, mut at) in &mut bugs {
        let Some(b) = h.bugs.get(which.0) else { continue };
        // (They waddle.)
        let waddles = (t * 22.0 + which.0 as f32).sin() * 0.14;
        let way = (b.way - b.up * b.way.dot(b.up)).normalize_or(b.up.any_orthonormal_vector());
        at.rotation = Transform::default().looking_to(way, b.up).rotation * Quat::from_rotation_y(waddles);
        at.translation = b.at;
        at.scale = Vec3::splat(h.size());
        if let Some(since) = b.fell {
            /// Seconds that one is seen falling, on its back.
            const SEEN: f32 = 0.9;
            at.rotation = Quat::from_rotation_x(since * 9.0) * at.rotation;
            at.scale *= (1.0 - since / SEEN).clamp(0.0, 1.0).sqrt();
        }
    }
    let Ok((eye, grade)) = eyes.single() else { return };
    for (_, mut at, mut light) in &mut torches {
        /// Lumens for a plant that is a metre of the picture high, where the eye has nothing to get used to.
        const LUMENS: f32 = 620.0;
        *at = Transform::from_translation(eye.translation + eye.right() * h.high * 0.25 + Vec3::Y * h.high * 0.35);
        light.intensity = LUMENS * h.high * h.high * 2f32.powf(-grade.global.exposure);
    }
}
