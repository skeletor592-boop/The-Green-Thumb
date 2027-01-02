//! The player's own figure, as it is shown beside the page where it is dressed. It stands close before the eye and is
//! small, so that no wall can come between, and has a light of its own.

use super::{Eye, Kit, people::wear};
use crate::{
    face::menu::DRESSING_SIDE,
    folk::{self, Piece},
    game::Game,
    menu::{Page, Row},
    outfit::{Outfit, Part},
};
use bevy::{prelude::*, render::view::ColorGrading};

/// Metres from the eye: nearer than anybody can stand to a wall, for otherwise it stands in that.
const FAR: f32 = 0.15;
/// How high somebody is with a hat on, and how much of the picture's height that fills.
const TALL: f32 = 1.84;
const FILLS: f32 = 0.78;

/// Who is shown, and what they wear.
#[derive(Component)]
pub struct Mirror(Outfit);

/// What stands and turns in it.
#[derive(Component)]
pub struct Stand;

#[derive(Component)]
pub struct Lit;

/// Keeps the figure before the eye while its page is open.
#[allow(clippy::too_many_arguments)]
pub fn mirror(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<Game>,
    kit: Res<Kit>,
    scale: Res<UiScale>,
    windows: Query<&Window>,
    mut meshes: ResMut<Assets<Mesh>>,
    eyes: Query<(&Transform, &ColorGrading), (With<Eye>, Without<Mirror>, Without<Stand>)>,
    mut all: Query<(Entity, &Mirror, &mut Transform), Without<Stand>>,
    mut stands: Query<&mut Transform, With<Stand>>,
    mut lights: Query<&mut PointLight, With<Lit>>,
    mut turned: Local<f32>,
) {
    let shown = game.paused && game.page == Page::Character;
    let wears = game.settings.outfit;
    let mut there = false;
    let Ok((eye, grade)) = eyes.single() else { return };
    for (e, m, mut at) in &mut all {
        if shown && m.0 == wears {
            (*at, there) = (*eye, true);
        } else {
            commands.entity(e).despawn();
        }
    }
    if !shown {
        *turned = 0.0;
        return;
    }
    // From the front, swaying a little. While hair is chosen, all the way round.
    /// Radians in a second, and how far to each side.
    const ROUND: f32 = 1.1;
    const SWAYS: f32 = 0.45;
    let hair = matches!(game.rows().get(game.row), Some(Row::Wear(Part::Hair | Part::HairColour)));
    *turned = if hair { *turned + time.delta_secs() * ROUND } else {
        let front = (time.elapsed_secs() * 0.7).sin() * SWAYS;
        let off = (front - *turned + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        *turned + off * (1.0 - (-4.0 * time.delta_secs()).exp())
    };
    // In the middle of what the page leaves free.
    let half = (game.view.to_radians() * 0.5).tan() * FAR;
    let (wide, high) = windows.iter().next().map_or((16.0, 9.0), |w| (w.width().max(1.0), w.height().max(1.0)));
    /// On narrow screens it would be out of sight.
    const MOST_ASIDE: f32 = 0.82;
    let aside = (DRESSING_SIDE * scale.0 / wide).clamp(0.0, MOST_ASIDE);
    let size = half * 2.0 * FILLS / TALL;
    let place = Transform::from_xyz(aside * half * wide / high, -TALL * 0.5 * size, -FAR).with_rotation(Quat::from_rotation_y(std::f32::consts::PI + *turned)).with_scale(Vec3::splat(size));
    for mut at in &mut stands {
        *at = place;
    }
    // (The eye gets used to dark places: there it needs less light.)
    /// Lumens that are right where the eye has nothing to get used to.
    const LUMENS: f32 = 97.0;
    let lumens = LUMENS * 2f32.powf(-grade.global.exposure);
    /// The lamp stood well when the figure was this far away: it has come nearer with it.
    const NEARER: f32 = FAR / 0.55;
    for mut light in &mut lights {
        light.intensity = lumens;
    }
    if there {
        return;
    }
    let root = commands.spawn((Mirror(wears), *eye, Visibility::Inherited)).id();
    let stand = commands.spawn((Stand, place, Visibility::Inherited, ChildOf(root))).id();
    for which in Piece::ALL {
        let arm = match which {
            Piece::ArmLeft => -0.1,
            Piece::ArmRight => 0.1,
            _ => 0.0,
        };
        let part = commands.spawn((Transform::from_translation(which.at()).with_rotation(Quat::from_rotation_z(arm)), Visibility::Inherited, ChildOf(stand))).id();
        wear(&mut commands, &mut meshes, &kit, folk::piece(which, &wears), part, false);
    }
    commands.spawn((Lit, PointLight { intensity: lumens, range: 1.6 * NEARER, color: Color::srgb(1.0, 0.94, 0.86), shadow_maps_enabled: false, ..default() }, Transform::from_translation(Vec3::new(0.05, 0.35, 0.05) * NEARER), ChildOf(root)));
}
