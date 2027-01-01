//! The hose on the spigots in the yard, once it has been bought: joined to the tap and over the can of whoever
//! fills one with it. While nobody does, nothing of it is seen.

use super::{Folk, Kit, Places, mesh, visible, water::NOZZLE};
use crate::{
    cans::{CanKind, HOSE, HOSE_ENDS},
    game::{Game, Home},
    house::{LOW, Tap},
    play::Pours,
    plants::Pile,
    shape::{Look, Shape, curve, hex, mix, smooth},
};
use bevy::{light::NotShadowCaster, prelude::*};

/// How thick the hose is, from its middle, in metres.
pub const THICK: f32 = 0.0105;
/// It hangs about this height, in rings of that size.
const HANGS: f32 = 0.2;
const RING: f32 = 0.15;

/// The spigot of a number, and all that belongs to its hose.
#[derive(Component)]
pub struct Hung(usize);
/// The nozzle there, when nobody has carried it off.
#[derive(Component)]
pub struct Gun(usize);
/// The end of the hose, from the rings to the nozzle.
#[derive(Component)]
pub struct Tail(usize, Handle<Mesh>);
/// What runs out of it into a can.
#[derive(Component)]
pub struct Jet(usize);

/// How far somebody has come with taking the nozzle, 0 to 1, and how full and large the can before them is.
#[derive(Clone, Copy, Default)]
pub struct Filling {
    taken: f32,
    /// It is the player who does it.
    own: bool,
    can: (f32, f32),
    was: Option<Vec3>,
}

/// Which way is out from the post, towards whoever stands before it.
fn out(tap: &Tap, post: Vec3) -> Vec3 {
    (tap.spout - post).with_y(0.0).normalize_or(Vec3::Z)
}

/// The rings on their hook at the side of the post, and the piece that joins them to the spigot.
fn coil(tap: &Tap, post: Vec3) -> Pile {
    let v = Vec3::new;
    let (mut hose, mut metal) = (Shape::default(), Shape::default());
    for ring in 0..5 {
        let (off, r) = (0.052 + ring as f32 * 0.017, RING - (ring % 2) as f32 * 0.012);
        let way: Vec<Vec3> = (0..=28).map(|i| { let (sin, cos) = (i as f32 / 28.0 * std::f32::consts::TAU).sin_cos(); v(post.x - off, HANGS + cos * r, post.z + sin * r) }).collect();
        hose.tube(&way, 8, None, |_| THICK, |_| hex(HOSE));
    }
    let hook = v(post.x - 0.03, HANGS + 0.14, post.z);
    metal.tube(&[hook, hook - Vec3::X * 0.115, hook + v(-0.13, 0.05, 0.0)], 8, None, |_| 0.008, |_| hex(0xb9bec0));
    // Down from the mouth of the tap, and round to the first of the rings.
    let (mouth, side) = (tap.spout, out(tap, post));
    let first = v(post.x - 0.052, HANGS, post.z) + side * RING;
    hose.tube(&curve(&[mouth, mouth - Vec3::Y * 0.07, (mouth - Vec3::Y * 0.17).lerp(first, 0.45), first - Vec3::Y * 0.05, first + Vec3::Y * 0.03 - side * 0.004], 6), 8, None, |_| THICK, |_| hex(HOSE));
    metal.lathe(mouth - Vec3::Y * 0.03, &[(0.0, 0.0), (0.017, 0.0), (0.019, 0.006), (0.019, 0.03), (0.015, 0.038), (0.0, 0.038)], hex(0xb08a4e), 20);
    Pile::from([(Look::Paint, hose), (Look::Metal, metal)])
}

/// The nozzle on the other side of the post, its mouth down.
fn rests(tap: &Tap, post: Vec3) -> Transform {
    let side = out(tap, post);
    Transform::from_translation(post.with_y(0.47) + Vec3::X * 0.072 + side * 0.1).looking_to(Vec3::NEG_Y, -side)
}

/// The nozzle over a can that stands under the tap: aimed into it by a friend from where their
/// hand is, and by the player from beside it, so that they see the water run.
fn fills(tap: &Tap, post: Vec3, own: bool) -> Transform {
    /// Metres before the mouth of the tap, and over it.
    const BEFORE: [f32; 2] = [0.15, 0.08];
    /// And to the side that the rings do not hang on.
    const ASIDE: [f32; 2] = [0.0, 0.17];
    const OVER: f32 = 0.12;
    /// Over the stone: the middle of a can.
    const INTO: f32 = 0.08;
    let side = out(tap, post);
    let tip = tap.spout + side * BEFORE[own as usize] + Vec3::X * ASIDE[own as usize] + Vec3::Y * OVER;
    let way = (tap.spout.with_y(tap.stand.y + INTO) - tip).normalize_or(Vec3::NEG_Y);
    let turned = Transform::default().looking_to(way, Vec3::Y);
    Transform::from_translation(tip - turned.rotation * NOZZLE).with_rotation(turned.rotation)
}

/// Where the nozzle is, so far on its way from the post.
fn swings(tap: &Tap, post: Vec3, taken: f32, own: bool) -> Transform {
    /// It is lifted off the post before it comes round.
    const LIFT: f32 = 0.13;
    let (from, to, k) = (rests(tap, post), fills(tap, post, own), smooth(taken));
    let up = (Vec3::Y + out(tap, post)) * LIFT * (k * std::f32::consts::PI).sin();
    Transform::from_translation(from.translation.lerp(to.translation, k) + up).with_rotation(from.rotation.slerp(to.rotation, k))
}

/// The end of the hose: out of the rings, down in a bend, and up to the nozzle.
fn tail(tap: &Tap, post: Vec3, gun: &Transform) -> Shape {
    let (ends, side) = (gun.transform_point(HOSE_ENDS), out(tap, post));
    // (The way that the hose goes into the handle.)
    let into = gun.rotation * Vec3::new(0.0, -0.95, 0.25);
    let first = Vec3::new(post.x - 0.12, HANGS - RING, post.z);
    let low = first.lerp(ends, 0.5).with_y(LOW + 0.05) - side * 0.03;
    let mut s = Shape::default();
    s.tube(&curve(&[first, low, ends + into * 0.09, ends], 8), 8, None, |_| THICK, |_| hex(HOSE));
    s
}

pub fn make(commands: &mut Commands, meshes: &mut Assets<Mesh>, kit: &Kit, home: &Home, places: &Places) {
    for (i, tap) in home.house.taps.iter().enumerate() {
        let Some(post) = tap.hose else { continue };
        let root = commands.spawn((Hung(i), Transform::default(), Visibility::Hidden, places.at(tap.spout))).id();
        super::dress(commands, meshes, kit, &home.light, Vec3::ZERO, 0.0, root, coil(tap, post));
        let gun = commands.spawn((Gun(i), rests(tap, post), Visibility::Inherited, ChildOf(root))).id();
        super::dress(commands, meshes, kit, &home.light, tap.spout, 0.0, gun, CanKind::Hose.pile());
        let end = meshes.add(mesh(tail(tap, post, &rests(tap, post))));
        commands.spawn((Tail(i, end.clone()), Mesh3d(end), MeshMaterial3d(kit.looks[&Look::Paint].clone()), bevy::camera::visibility::NoFrustumCulling, Transform::default(), ChildOf(root)));
        commands.spawn((Jet(i), Mesh3d(meshes.add(mesh(super::running()))), MeshMaterial3d(kit.drop.clone()), Transform::default(), Visibility::Hidden, NotShadowCaster, ChildOf(root)));
    }
}

/// The parts of the hoses at the spigots, each asked for on its own.
type Parts<'w, 's> = (Query<'w, 's, (&'static Hung, &'static mut Visibility)>, Query<'w, 's, (&'static Gun, &'static mut Transform)>, Query<'w, 's, (&'static Jet, &'static mut Transform, &'static mut Visibility)>);

/// Whether a hose that has been taken so far is seen at its spigot. One that is put away is not. (Whoever walks
/// about with it pulls one of their own behind them: `scene/water.rs`.)
fn in_use(taken: f32) -> bool {
    const PUT_BACK: f32 = 0.02;
    taken > PUT_BACK
}

/// Brings them out for whoever has bought one, and lets everybody who fills a can take the nozzle.
#[allow(clippy::too_many_arguments)]
pub fn hang(time: Res<Time>, home: Res<Home>, game: Res<Game>, folk: Res<Folk>, mut meshes: ResMut<Assets<Mesh>>, tails: Query<&Tail>, mut parts: ParamSet<Parts>, mut all: Local<Vec<Filling>>) {
    /// How fast it is taken, and from where on water comes: then it is over the can.
    const FAST: f32 = 5.0;
    const THERE: f32 = 0.93;
    /// Metres it moves before the hose behind it is drawn anew.
    const STILL: f32 = 0.002;
    let (p, taps) = (&game.play, &home.house.taps);
    all.resize(taps.len(), Filling::default());
    let has = p.has_hose();
    let mut runs = vec![false; taps.len()];
    for (i, tap) in taps.iter().enumerate().filter(|(_, t)| t.hose.is_some()) {
        let mine = (p.pours == Pours::Tap && !game.paused && p.onto == tap.stand).then(|| (p.can, CanKind::ALL[p.can_kind].def().size));
        // (What is told of a place comes in round numbers.)
        const SAME: f32 = 0.05;
        let theirs = || p.others.iter().filter(|o| o.body.pours == Pours::Tap && o.body.onto.distance(tap.stand) < SAME).find_map(|o| folk.0.get(&o.seat).map(|f| f.can_in_hand()));
        let own = mine.is_some();
        let who = mine.or_else(theirs).filter(|_| has);
        let now = &mut all[i];
        now.can = who.unwrap_or(now.can);
        now.own = if who.is_some() { own } else { now.own };
        now.taken += (who.is_some() as u8 as f32 - now.taken) * (1.0 - (-FAST * time.delta_secs()).exp());
        runs[i] = who.is_some() && now.taken > THERE;
    }
    for (Hung(i), mut shown) in &mut parts.p0() {
        shown.set_if_neq(visible(has && in_use(all[*i].taken)));
    }
    for (Gun(i), mut at) in &mut parts.p1() {
        let Some(post) = taps[*i].hose else { continue };
        let to = swings(&taps[*i], post, all[*i].taken, all[*i].own);
        if all[*i].was.is_some_and(|was| was.distance(to.translation) < STILL) {
            continue;
        }
        (*at, all[*i].was) = (to, Some(to.translation));
        for Tail(_, end) in tails.iter().filter(|t| t.0 == *i) {
            let _ = meshes.insert(end, mesh(tail(&taps[*i], post, &to)));
        }
    }
    for (Jet(i), mut at, mut shown) in &mut parts.p2() {
        shown.set_if_neq(visible(runs[*i]));
        let (tap, now) = (&taps[*i], &all[*i]);
        if let (true, Some(post)) = (runs[*i], tap.hose) {
            let from = swings(tap, post, now.taken, now.own).transform_point(NOZZLE);
            *at = jet(from, tap.spout.with_y(tap.stand.y + super::stands(now.can.0) * now.can.1), time.elapsed_secs());
        }
    }
}

/// A metre of running water, drawn out from one place to another.
fn jet(from: Vec3, to: Vec3, t: f32) -> Transform {
    let wide = mix(1.7, 2.0, (t * 31.0).sin() * 0.5 + 0.5);
    Transform::from_translation(to).with_rotation(Quat::from_rotation_arc(Vec3::Y, (from - to).normalize_or(Vec3::Y))).with_scale(Vec3::new(wide, from.distance(to), wide))
}

/// Whether a can at that tap is filled with the hose, and not straight from it.
pub fn is_hosed(tap: &Tap, game: &Game) -> bool {
    tap.hose.is_some() && game.play.has_hose()
}

/// What runs from a tap itself is not seen where a hose is on it.
pub fn dry(tap: &Tap, game: &Game, runs: Option<Transform>) -> Option<Transform> {
    runs.filter(|_| !is_hosed(tap, game))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::home;

    #[test]
    fn a_hose_that_nobody_uses_is_not_seen() {
        assert!(!in_use(Filling::default().taken) && in_use(0.5) && in_use(1.0));
    }

    /// The nozzle hangs clear of the ground, comes before the tap, and points into the can.
    #[test]
    fn the_nozzle_goes_from_the_post_to_the_can() {
        let taps: Vec<&Tap> = home().house.taps.iter().filter(|t| t.hose.is_some()).collect();
        assert_eq!(taps.len(), 3, "two at the house and one at the cabin");
        for tap in taps {
            let post = tap.hose.expect("a post");
            assert!(post.distance(tap.spout) < 0.5, "its tap is on it, in both yards: {post} {}", tap.spout);
            for own in [false, true] {
                for i in 0..=10 {
                    let at = swings(tap, post, i as f32 / 10.0, own);
                    assert!(at.transform_point(NOZZLE).y > LOW + 0.1 && at.transform_point(HOSE_ENDS).y > LOW + 0.1, "{i}");
                }
                let at = fills(tap, post, own);
                let (tip, way) = (at.transform_point(NOZZLE), at.rotation * Vec3::NEG_Z);
                let down = tip + way * ((tap.stand.y + 0.15 - tip.y) / way.y);
                assert!(down.with_y(0.0).distance(tap.spout.with_y(0.0)) < 0.06, "it goes into the opening");
            }
        }
    }
}
