//! What the weather lets fall: rain and its splashes, flakes, and leaves in the wind. Some hundred small things
//! around the eye, all in one mesh that is written anew in every frame. None falls through a roof: each asks once
//! where it will come down.

use super::{Eye, Kit};
use crate::{game::{Game, Home}, light::Sky, play::Play, shape::{Dice, Shape, mix}, weather::Weather};
use bevy::{camera::visibility::NoFrustumCulling, light::{NotShadowCaster, NotShadowReceiver}, prelude::*};

/// As far from the eye things fall, in metres, and from as high above it.
const AROUND: f32 = 13.0;
const ABOVE: f32 = 7.0;
/// How many there are of each at the most.
const DROPS: usize = 1300;
const FLAKES: usize = 1100;
const LEAVES: usize = 26;
/// What is nearer to the eye than this is not drawn: it would be as large as a hand.
const NEAREST: f32 = 0.9;
/// Seconds that a splash is seen for.
const SPLASH: f32 = 0.16;

#[derive(Clone, Copy, PartialEq)]
pub enum What {
    Drop,
    Flake,
    Leaf,
}

impl What {
    /// What falls in some weather, and how many of them.
    fn of(kind: Weather) -> Option<(What, f32)> {
        match kind {
            Weather::Rain => Some((What::Drop, 0.6)),
            Weather::Storm => Some((What::Drop, 1.0)),
            Weather::Snow => Some((What::Flake, 1.0)),
            Weather::Wind => Some((What::Leaf, 1.0)),
            _ => None,
        }
    }

    fn most(self) -> usize {
        match self {
            What::Drop => DROPS,
            What::Flake => FLAKES,
            What::Leaf => LEAVES,
        }
    }

    /// Metres a second, in a wind.
    fn way(self, blows: f32) -> Vec3 {
        match self {
            What::Drop => Vec3::new(blows * 2.4, -9.5, blows * 0.9),
            What::Flake => Vec3::new(0.25 + blows * 0.5, -1.1, 0.12),
            What::Leaf => Vec3::new(4.2 * blows, -0.75, 1.5 * blows),
        }
    }
}

/// One of them on its way.
#[derive(Clone, Copy)]
struct Bit {
    at: Vec3,
    /// How high the place is where it comes down.
    low: f32,
    own: f32,
}

/// Everything in the air just now.
#[derive(Default)]
pub struct Air {
    what: Option<What>,
    bits: Vec<Bit>,
    splashes: Vec<(Vec3, f32)>,
    dice: Option<Dice>,
}

/// The mesh of it all.
#[derive(Component)]
pub struct Falls;

pub fn build(mut commands: Commands, kit: Res<Kit>, mut meshes: ResMut<Assets<Mesh>>) {
    commands.spawn((Falls, Mesh3d(meshes.add(super::mesh(speck()))), MeshMaterial3d(kit.falls.clone()), Transform::default(), Visibility::Hidden, NoFrustumCulling, NotShadowCaster, NotShadowReceiver));
}

/// Where the next one begins. It is aimed at the place it comes down at, so that the wind carries none under a roof.
fn begin(play: &Play, home: &Home, dice: &mut Dice, way: Vec3, anywhere: bool) -> Bit {
    let eye = play.eye();
    let (a, r) = (dice.roll() * std::f32::consts::TAU, dice.roll().sqrt() * AROUND);
    let (x, z) = (eye.x + a.cos() * r, eye.z + a.sin() * r);
    let low = play.falls_to(&home.house, x, z);
    let high = eye.y + ABOVE - low;
    let left = if anywhere { dice.roll() } else { 0.8 + dice.roll() * 0.2 } * high.max(0.5);
    Bit { at: Vec3::new(x, low, z) - way / -way.y.min(-0.1) * left, low, own: dice.roll() }
}

/// Something too small to be seen, for when there is nothing.
fn speck() -> Shape {
    let mut s = Shape::default();
    flat(&mut s, Vec3::ZERO, Vec3::X * 1e-4, Vec3::Y * 1e-4, Vec3::ONE);
    s
}

/// A card with its middle at a place, seen from both sides.
fn flat(s: &mut Shape, at: Vec3, right: Vec3, up: Vec3, colour: Vec3) {
    let first = s.pos.len() as u32;
    for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        s.pos.push((at + right * x + up * y).to_array());
        s.nor.push([0.0, 1.0, 0.0]);
        s.uv.push([0.0, 0.0]);
        s.tan.push([1.0, 0.0, 0.0, 1.0]);
        s.col.push(colour.extend(1.0).to_array());
    }
    s.idx.extend([0, 1, 2, 0, 2, 3].map(|i| first + i));
}

/// Lets everything fall on, and draws it.
pub fn fall(time: Res<Time>, game: Res<Game>, home: Res<Home>, kit: Res<Kit>, mut air: Local<Air>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>, eyes: Query<&Transform, With<Eye>>, mut falls: Query<(&Mesh3d, &mut Visibility), With<Falls>>, mut shown: Local<Option<(Option<What>, f32)>>) {
    let Ok((mesh, mut seen)) = falls.single_mut() else { return };
    let p = &game.play;
    let now = p.weather();
    let wanted = What::of(now.kind);
    let air = &mut *air;
    if air.what != wanted.map(|w| w.0) {
        (air.what, air.splashes) = (wanted.map(|w| w.0), Vec::new());
        air.bits.clear();
    }
    let Some((what, share)) = wanted else {
        seen.set_if_neq(Visibility::Hidden);
        return;
    };
    let Ok(from) = eyes.single() else { return };
    let many = (what.most() as f32 * share * now.strong) as usize;
    let way = what.way(now.kind.def().blows);
    let dt = if game.waits() { 0.0 } else { time.delta_secs().min(0.1) };
    let dice = air.dice.get_or_insert_with(|| Dice::new(4711));
    air.bits.truncate(many);
    while air.bits.len() < many {
        air.bits.push(begin(p, &home, dice, way, true));
    }
    let eye = p.eye();
    for bit in &mut air.bits {
        bit.at += way * dt;
        let landed = bit.at.y <= bit.low;
        if landed && what == What::Drop && air.splashes.len() < DROPS / 4 {
            air.splashes.push((bit.at.with_y(bit.low + 0.012), 0.0));
        }
        if landed || (bit.at - eye).with_y(0.0).length() > AROUND * 1.6 {
            *bit = begin(p, &home, dice, way, (bit.at - eye).length() > AROUND * 2.5);
        }
    }
    for splash in &mut air.splashes {
        splash.1 += dt;
    }
    air.splashes.retain(|s| s.1 < SPLASH);

    let (right, up) = (from.right().as_vec3(), from.up().as_vec3());
    let t = time.elapsed_secs_wrapped();
    let mut s = speck();
    for bit in &air.bits {
        // (Far ones are drawn a little wider, or they would flicker away between two points of the picture.)
        let far = (bit.at - from.translation).length();
        if far < NEAREST {
            continue;
        }
        match what {
            What::Drop => {
                let along = way.normalize();
                let side = along.cross(bit.at - from.translation).normalize_or(right);
                flat(&mut s, bit.at, side * (0.0011 * far).clamp(0.002, 0.012), along * mix(0.09, 0.2, bit.own), Vec3::ONE);
            }
            What::Flake => {
                let sways = Vec3::new((t * 1.3 + bit.own * 40.0).sin(), 0.0, (t * 1.1 + bit.own * 70.0).cos()) * 0.13;
                let size = mix(0.006, 0.012, bit.own).max(0.0015 * far);
                // (Two cards, one on its corner: nearly round.)
                flat(&mut s, bit.at + sways, right * size, up * size, Vec3::ONE);
                flat(&mut s, bit.at + sways, (right + up) * size * 0.72, (up - right) * size * 0.72, Vec3::ONE);
            }
            What::Leaf => {
                let turned = Quat::from_euler(EulerRot::XYZ, t * 3.0 + bit.own * 20.0, t * 2.1 + bit.own * 50.0, bit.own * 9.0);
                let bobs = Vec3::Y * (t * 2.6 + bit.own * 30.0).sin() * 0.25;
                let colour = Vec3::new(0.42, 0.3, 0.08).lerp(Vec3::new(0.2, 0.34, 0.08), bit.own);
                flat(&mut s, bit.at + bobs, turned * Vec3::X * 0.032, turned * Vec3::Y * 0.055, colour);
            }
        }
    }
    for (at, gone) in &air.splashes {
        let wide = mix(0.008, 0.03, gone / SPLASH);
        flat(&mut s, *at, Vec3::X * wide, Vec3::Z * wide, Vec3::splat(0.9));
    }
    let _ = meshes.insert(mesh.id(), super::mesh(s));
    seen.set_if_neq(Visibility::Inherited);

    // As light as the day is, or at night as the lamps behind the windows let it be seen.
    let day = Sky::at(p.hour()).day;
    if shown.is_none_or(|(w, d)| w != Some(what) || (d - day).abs() > 0.02) {
        *shown = Some((Some(what), day));
        if let Some(mut m) = materials.get_mut(&kit.falls) {
            let (light, alpha) = match what {
                What::Drop => (mix(0.14, 0.95, day), 0.5),
                What::Flake => (mix(0.16, 0.95, day), 0.9),
                What::Leaf => (mix(0.06, 1.0, day), 1.0),
            };
            m.base_color = Color::linear_rgba(light, light * 1.02, light * if what == What::Leaf { 1.0 } else { 1.1 }, alpha);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing;

    #[test]
    fn nothing_falls_into_the_rooms() {
        let home = testing::home();
        let p = Play::garden_house(&home.house, &home.light);
        let mut dice = Dice::new(3);
        for kind in Weather::ALL {
            let Some((what, _)) = What::of(kind) else { continue };
            let way = what.way(kind.def().blows);
            assert!(way.y < 0.0);
            for _ in 0..400 {
                let bit = begin(&p, home, &mut dice, way, true);
                // (It comes down where it was aimed at.)
                let lands = bit.at + way * ((bit.low - bit.at.y) / way.y);
                assert!((lands.y - bit.low).abs() < 1e-3 && bit.at.y >= bit.low);
                let roof = crate::house::Site::at(lands).covers(lands);
                assert!(!roof || bit.low > 2.5, "{kind:?} at {lands}");
            }
        }
    }
}
