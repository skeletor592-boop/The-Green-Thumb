//! Water in the yard: the hose, from the tap to the hand of whoever holds it, what flies out of it, and the
//! sprinklers in the beds with the drippers in the pots.

use super::{Falling, Kit, Places, dress, mesh, people::Folk, spigot::THICK, visible};
use crate::{
    cans::{CanKind, HOSE, HOSE_ENDS},
    game::{Game, Home},
    house::{House, LOW, Site},
    play::{Body, Play, Pours, Sprinklers, Tool},
    plants::{Pile, PotKind},
    shape::{Dice, Look, Shape, curve, hex, mix},
};
use bevy::{light::NotShadowCaster, platform::collections::HashMap, prelude::*};
use std::f32::consts::TAU;

/// Where water leaves the nozzle.
pub const NOZZLE: Vec3 = Vec3::new(0.0, 0.156, -0.23);

/// The hose before the eye, held level while it sprays.
pub fn grip(sprays: f32) -> Transform {
    Transform::from_xyz(mix(0.24, 0.19, sprays), mix(-0.37, -0.33, sprays), mix(-0.5, -0.56, sprays)).with_rotation(Quat::from_rotation_y(mix(0.3, 0.12, sprays)) * Quat::from_rotation_x(mix(-0.25, 0.04, sprays)))
}

/// Whether somebody holds the hose.
pub fn has_hose(b: &Body) -> bool {
    b.tool == Tool::Water && CanKind::ALL.get(b.kind as usize) == Some(&CanKind::Hose)
}

/// A hose that is pulled about the yard: points on the ground, from the tap on.
pub struct Rope {
    /// The mouth of its tap.
    pub tap: Vec3,
    points: Vec<Vec2>,
    /// Metres of it that have been pulled out.
    long: f32,
    end: Vec3,
    drawn: Entity,
    mesh: Handle<Mesh>,
}

/// The hoses that are carried about: by the seats of the others, and the player's own.
#[derive(Resource, Default)]
pub struct Ropes(pub HashMap<Option<u8>, Rope>);

/// Pieces that the part on the ground is made of.
const PIECES: usize = 40;

fn flat(p: Vec3) -> Vec2 {
    Vec2::new(p.x, p.z)
}

/// What stands on the ground of a yard and is in the way of a hose, seen from above: beds, benches, logs.
fn in_the_way(play: &Play, house: &House, site: Site) -> Vec<[f32; 4]> {
    /// Lower than this it goes over it; and what begins higher it goes under.
    const OVER: f32 = 0.09;
    /// Longer than that are walls and fences, which it is never pulled through.
    const LONG: f32 = 6.0;
    let all = house.solids.iter().chain(play.built.iter().map(|b| &b.1));
    all.filter(|s| !s.flat && s.lo.y < LOW + OVER && s.hi.y > LOW + OVER && (s.hi - s.lo).with_y(0.0).max_element() < LONG && Site::at(s.lo) == site && !site.covers((s.lo + s.hi) * 0.5)).map(|s| [s.lo.x, s.lo.z, s.hi.x, s.hi.z]).collect()
}

/// Out of a box that it is in, by the nearest side.
fn out_of([w, n, e, s]: [f32; 4], off: f32, p: Vec2) -> Vec2 {
    let ([w, n], [e, s]) = ([w - off, n - off], [e + off, s + off]);
    if p.x <= w || p.x >= e || p.y <= n || p.y >= s {
        return p;
    }
    let ways = [(p.x - w, Vec2::new(w, p.y)), (e - p.x, Vec2::new(e, p.y)), (p.y - n, Vec2::new(p.x, n)), (s - p.y, Vec2::new(p.x, s))];
    ways.into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).map_or(p, |x| x.1)
}

/// Lays it anew after its end has moved. It lies where it lay, until it is pulled.
fn pull(points: &mut [Vec2], long: &mut f32, from: Vec2, to: Vec2, walls: &[[f32; 4]], things: &[[f32; 4]]) {
    /// How much longer than the straight way it always is.
    const SLACK: f32 = 1.06;
    /// Metres it stays away from a wall.
    const OFF: f32 = 0.12;
    /// And from a bed or a bench. The first and the last of it are where the tap and the feet are.
    const BESIDE: f32 = 0.04;
    const FREE: f32 = 0.35;
    *long = long.max(from.distance(to) * SLACK);
    let piece = *long / (points.len() - 1) as f32;
    let last = points.len() - 1;
    for _ in 0..4 {
        points[last] = to;
        for i in (1..last).rev() {
            let off = points[i] - points[i + 1];
            if off.length() > piece {
                points[i] = points[i + 1] + off.normalize() * piece;
            }
        }
        points[0] = from;
        for i in 1..last {
            let off = points[i] - points[i - 1];
            if off.length() > piece {
                points[i] = points[i - 1] + off.normalize() * piece;
            }
            for wall in walls {
                points[i] = out_of(*wall, OFF, points[i]);
            }
            if points[i].distance(from) > FREE && points[i].distance(to) > FREE {
                for thing in things {
                    points[i] = out_of(*thing, BESIDE, points[i]);
                }
            }
        }
    }
}

/// How it runs: down from the tap, over the ground, and up to the hand.
fn runs(rope: &Rope, house: &House) -> Shape {
    let lies = |p: Vec2| {
        /// It is stiff: it does not fall into the joint between two stones, but lies over both.
        const STIFF: f32 = 0.05;
        let high = |x: f32, z: f32| house.ground(Vec3::new(p.x + x, 0.0, p.y + z));
        let top = [(0.0, 0.0), (STIFF, 0.0), (-STIFF, 0.0), (0.0, STIFF), (0.0, -STIFF)].into_iter().map(|(x, z)| high(x, z)).fold(f32::MIN, f32::max);
        Vec3::new(p.x, top + THICK, p.y)
    };
    let mut way = vec![rope.tap, rope.tap - Vec3::Y * 0.14];
    /// Each piece is laid on the ground at so many places, for it may go over the edge of a stone.
    const PLACES: usize = 3;
    way.extend(rope.points.windows(2).flat_map(|w| (1..=PLACES).map(|k| w[0].lerp(w[1], k as f32 / PLACES as f32))).map(lies));
    let (foot, end) = (lies(rope.points[PIECES]), rope.end);
    way.push(foot.lerp(end, 0.4) - Vec3::Y * 0.12);
    way.push(end - Vec3::Y * 0.1);
    way.push(end);
    let mut s = Shape::default();
    s.tube(&curve(&way, 2), 8, None, |_| THICK, |_| hex(HOSE));
    s
}

/// The hoses of everybody who holds one.
#[allow(clippy::too_many_arguments)]
pub fn hoses(mut commands: Commands, home: Res<Home>, game: Res<Game>, folk: Res<Folk>, kit: Res<Kit>, places: Res<Places>, mut meshes: ResMut<Assets<Mesh>>, hands: Query<(&super::InHand, &Transform)>, mut ropes: ResMut<Ropes>) {
    let ropes = &mut ropes.0;
    let p = &game.play;
    // Who holds one, where they stand, and where it ends.
    let mut held: Vec<(Option<u8>, Vec3, Vec3)> = Vec::new();
    let hose = CanKind::ALL.iter().position(|k| *k == CanKind::Hose).unwrap_or(0);
    if p.hosing() && game.hands_free() && let Some((_, at)) = hands.iter().find(|(h, _)| **h == super::InHand(Tool::Water, hose)) {
        let eye = Transform::from_translation(p.eye()).looking_to(p.ahead(), Vec3::Y);
        held.push((None, p.feet, (eye * *at).transform_point(HOSE_ENDS)));
    }
    held.extend(p.others.iter().filter(|o| has_hose(&o.body) && o.holds.is_none() && !o.body.typing).filter_map(|o| folk.0.get(&o.seat).map(|f| (Some(o.seat), f.feet, f.hose))));
    held.retain(|(_, feet, _)| Site::at(*feet) == p.site() && !p.site().covers(*feet));
    ropes.retain(|who, rope| {
        let stays = held.iter().any(|(x, feet, _)| x == who && Site::at(rope.tap) == Site::at(*feet));
        if !stays {
            commands.entity(rope.drawn).despawn();
        }
        stays
    });
    for (who, feet, end) in held {
        /// Metres it moves before it is laid anew.
        const STILL: f32 = 0.004;
        let Some(tap) = home.house.taps.iter().filter(|t| t.hose.is_some() && Site::at(t.spout) == Site::at(feet)).min_by(|a, b| a.spout.distance(feet).total_cmp(&b.spout.distance(feet))) else { continue };
        // It comes to them from behind.
        let foot = flat(end).lerp(flat(feet), 0.6);
        let fresh = !ropes.contains_key(&who);
        let rope = ropes.entry(who).or_insert_with(|| {
            let mesh = meshes.add(Mesh::from(Rectangle::new(0.01, 0.01)));
            let drawn = commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(kit.looks[&Look::Paint].clone()), bevy::camera::visibility::NoFrustumCulling, Transform::default(), places.here())).id();
            let (from, side) = (flat(tap.spout), (foot - flat(tap.spout)).perp().normalize_or_zero());
            // In a loose bend or two, for somebody has carried it here.
            let points = (0..=PIECES).map(|i| i as f32 / PIECES as f32).map(|t| from.lerp(foot, t) + side * (t * TAU).sin() * 0.35).collect();
            Rope { tap: tap.spout, points, long: 0.0, end, drawn, mesh }
        });
        if !fresh && rope.end.distance(end) < STILL {
            continue;
        }
        rope.end = end;
        let from = flat(rope.tap);
        let site = Site::at(feet);
        pull(&mut rope.points, &mut rope.long, from, foot, site.roofed(), &in_the_way(p, &home.house, site));
        let _ = meshes.insert(&rope.mesh, mesh(runs(rope, &home.house)));
    }
}

/// What flies out of the hoses.
pub fn spray(mut commands: Commands, time: Res<Time>, game: Res<Game>, folk: Res<Folk>, kit: Res<Kit>, mut meshes: ResMut<Assets<Mesh>>, mut ball: Local<Option<Handle<Mesh>>>, mut dice: Local<Option<Dice>>) {
    const GRAVITY: f32 = 9.8;
    /// Drops each second, and how far about the middle they come down, for each metre they fly.
    const DROPS: f32 = 620.0;
    const WIDE: f32 = 0.09;
    let p = &game.play;
    if game.waits() {
        return;
    }
    let eye = Transform::from_translation(p.eye()).looking_to(p.ahead(), Vec3::Y);
    let mine = (p.pours == Pours::Water && p.hosing() && !game.paused).then(|| ((eye * grip(1.0)).transform_point(NOZZLE), p.onto));
    let theirs = p.others.iter().filter(|o| o.body.pours == Pours::Water && has_hose(&o.body)).filter_map(|o| Some((folk.0.get(&o.seat)?.spout, o.body.onto)));
    let ball = ball.get_or_insert_with(|| {
        let mut s = Shape::default();
        s.ball(Vec3::ZERO, 1.0, Vec3::ONE, 6, 1.5);
        meshes.add(mesh(s))
    });
    let dice = dice.get_or_insert_with(|| Dice::new(53));
    for (from, onto) in mine.into_iter().chain(theirs) {
        let onto = leaves(p, onto);
        let far = from.distance(onto).max(0.4);
        for _ in 0..(DROPS * time.delta_secs().min(0.05) + dice.roll()) as usize {
            let (a, out) = (dice.roll() * TAU, dice.roll().sqrt() * (0.06 + far * WIDE));
            let to = onto + Vec3::new(a.cos() * out, 0.0, a.sin() * out);
            let left = (0.12 + far * 0.075) * (0.92 + dice.roll() * 0.16);
            let way = (to - from) / left + Vec3::Y * GRAVITY * 0.5 * left;
            let size = 0.0022 + dice.roll() * 0.0026;
            // (Some are on their way already: all at once they would come in rings.)
            let gone = dice.roll() * 0.02;
            commands.spawn((Falling::drop(way, left), Mesh3d(ball.clone()), MeshMaterial3d(kit.drop.clone()), Transform::from_translation(from + way * gone).with_scale(Vec3::splat(size)), NotShadowCaster));
        }
    }
}

/// Onto the soil of a pot that is aimed at, not onto what it stands on.
fn leaves(p: &Play, onto: Vec3) -> Vec3 {
    const SAME: f32 = 0.02;
    p.pots.iter().find(|x| x.at.distance(onto) < SAME).map_or(onto, |x| x.at + Vec3::Y * x.kind.soil_height(x.soil.max(0.05)))
}

/// The heads of the sprinklers of a house, for as long as they are theirs.
#[derive(Component)]
pub struct Heads(Site);
/// The thin veil of water over one of them.
#[derive(Component)]
pub struct Veil(Site);
/// One of the rings of drops that fly out of one, all the time one after another.
#[derive(Component)]
pub struct Jets {
    site: Site,
    head: Vec3,
    /// How much of its throw the head has.
    far: f32,
    /// How far this ring is behind the first, as a part of the way.
    behind: f32,
}
/// The drippers in all pots of a house.
#[derive(Component)]
pub struct Drippers;

/// How high a head is, and how far it throws.
const HEAD: f32 = 0.2;
const THROWS: f32 = 2.4;
/// Rings of drops that are on their way at a time.
const RINGS: usize = 10;

fn head(at: Vec3) -> Pile {
    let (iron, brass) = (hex(0x2b2f2d), hex(0xb08a4e));
    let mut all = Pile::new();
    all.entry(Look::Paint).or_default().lathe(at, &[(0.0, 0.0), (0.03, 0.0), (0.03, 0.008), (0.011, 0.014), (0.011, HEAD - 0.03), (0.0, HEAD - 0.03)], iron, 16);
    all.entry(Look::Metal).or_default().lathe(at + Vec3::Y * (HEAD - 0.034), &[(0.0, 0.0), (0.017, 0.0), (0.02, 0.008), (0.02, 0.022), (0.012, 0.034), (0.0, 0.036)], brass, 18);
    all
}

/// The least that looks like a drop from a few steps away: there are thousands of them.
fn drop(s: &mut Shape, at: Vec3, r: f32) {
    let first = s.pos.len() as u32;
    for way in [Vec3::X, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Z, Vec3::Y * 1.5, Vec3::Y * -1.5] {
        s.pos.push((at + way * r).to_array());
        s.nor.push(way.normalize().to_array());
        s.uv.push([0.0, 0.0]);
        s.tan.push([1.0, 0.0, 0.0, 1.0]);
        s.col.push([1.0; 4]);
    }
    for i in 0..4 {
        let next = (i + 1) % 4;
        s.idx.extend([first + 4, first + next, first + i, first + 5, first + i, first + next]);
    }
}

/// How high the water is at a part of its way, 0 at the head and 1 where it falls.
fn arc(t: f32) -> f32 {
    /// Metres it would rise by the end if it did not fall.
    const RISES: f32 = 1.9;
    HEAD + t * RISES - t * t * (RISES + HEAD)
}

/// A ring of drops a metre from the middle, in no order. It is drawn wider and wider on its way out.
fn ring() -> Shape {
    const DROPS: usize = 110;
    let mut s = Shape::default();
    let mut dice = Dice::new(12);
    for i in 0..DROPS {
        let a = (i as f32 + dice.roll()) / DROPS as f32 * TAU;
        let out = 0.86 + dice.roll() * 0.28;
        drop(&mut s, Vec3::new(a.cos() * out, (dice.roll() - 0.5) * 0.14, a.sin() * out), 0.004 + dice.roll() * 0.004);
    }
    s
}

/// The finest drops between them, too small to be seen one by one: a thin veil all round that stays where it is.
fn veil() -> Shape {
    const AROUND: u32 = 28;
    const STEPS: u32 = 12;
    let mut s = Shape::default();
    for i in 0..=STEPS {
        let t = i as f32 / STEPS as f32;
        for j in 0..=AROUND {
            let (sin, cos) = (j as f32 / AROUND as f32 * TAU).sin_cos();
            s.pos.push([cos * t * THROWS, arc(t).max(0.01), sin * t * THROWS]);
            s.nor.push([0.0, 1.0, 0.0]);
            s.uv.push([0.0, 0.0]);
            s.tan.push([1.0, 0.0, 0.0, 1.0]);
            // (Thickest at the head, and nothing at all where it ends: an edge would make a dome of glass of it.)
            s.col.push([1.0, 1.0, 1.0, (1.0 - t).powi(2)]);
        }
    }
    for i in 0..STEPS {
        for j in 0..AROUND {
            let a = i * (AROUND + 1) + j;
            let (b, c, d) = (a + 1, a + AROUND + 1, a + AROUND + 2);
            // (From both sides.)
            s.idx.extend([a, b, c, b, d, c, a, c, b, b, c, d]);
        }
    }
    s
}

/// How much of its throw a head has before the next wall.
fn reaches(at: Vec3) -> f32 {
    const LEAST: f32 = 0.35;
    let off = Site::at(at).roofed().iter().map(|[w, n, e, s]| Vec2::new((w - at.x).max(at.x - e).max(0.0), (n - at.z).max(at.z - s).max(0.0)).length()).fold(THROWS, f32::min);
    (off / THROWS).max(LEAST)
}

pub fn make(commands: &mut Commands, meshes: &mut Assets<Mesh>, kit: &Kit, home: &Home, places: &Places) {
    let (drops, thin) = (meshes.add(mesh(ring())), meshes.add(mesh(veil())));
    if let Some(site) = places.site {
        let root = commands.spawn((Heads(site), Transform::default(), Visibility::Hidden, places.here())).id();
        let mut all = Pile::new();
        for at in home.house.sprinklers.iter().filter(|at| Site::at(**at) == site) {
            for (look, shape) in head(*at) {
                all.entry(look).or_default().join(shape);
            }
            let far = reaches(*at);
            commands.spawn((Veil(site), Mesh3d(thin.clone()), MeshMaterial3d(kit.mist.clone()), Transform::from_translation(*at).with_scale(Vec3::new(far, far.sqrt(), far)), Visibility::Hidden, NotShadowCaster, places.here()));
            for i in 0..RINGS {
                let jet = Jets { site, head: *at, far, behind: i as f32 / RINGS as f32 };
                commands.spawn((jet, Mesh3d(drops.clone()), MeshMaterial3d(kit.drop.clone()), Transform::from_translation(*at), Visibility::Hidden, NotShadowCaster, places.here()));
            }
        }
        dress(commands, meshes, kit, &home.light, Vec3::ZERO, 0.0, root, all);
    }
}

/// Shows the heads of whoever bought them, and lets their water fly: out to all sides at once, and nothing turns.
pub fn sprinklers(time: Res<Time>, game: Res<Game>, mut heads: Query<(&Heads, &mut Visibility), (Without<Jets>, Without<Veil>)>, mut veils: Query<(&Veil, &mut Visibility), Without<Jets>>, mut jets: Query<(&Jets, &mut Transform, &mut Visibility)>, mut flown: Local<f32>) {
    /// Seconds from the head to the ground.
    const FLIES: f32 = 0.85;
    /// How wide a ring is as it leaves the head, in metres.
    const NARROW: f32 = 0.03;
    /// Radians from one ring to the next, so that no two drops follow each other.
    const ASIDE: f32 = 2.4;
    let p = &game.play;
    for (head, mut shown) in &mut heads {
        shown.set_if_neq(visible(p.sprinklers(head.0) != Sprinklers::Missing));
    }
    for (veil, mut shown) in &mut veils {
        shown.set_if_neq(visible(p.sprinkling(veil.0)));
    }
    if !game.waits() {
        *flown += time.delta_secs() / FLIES;
    }
    for (jet, mut at, mut shown) in &mut jets {
        let on = p.sprinkling(jet.site);
        shown.set_if_neq(visible(on));
        if !on {
            continue;
        }
        let gone = *flown + jet.behind;
        let t = gone.fract();
        let wide = (t * THROWS * jet.far).max(NARROW);
        *at = Transform::from_translation(jet.head + Vec3::Y * (arc(t) * jet.far.sqrt()).max(0.01))
            .with_rotation(Quat::from_rotation_y((gone.floor() + jet.behind * RINGS as f32) * ASIDE % TAU))
            .with_scale(Vec3::new(wide, 0.5 + t, wide));
    }
}

/// Where a pot stands, how high its soil is, and how wide it is: what a dripper needs to know.
type Standing = (IVec3, i32, PotKind);

/// A dripper in every pot of a house that waters itself.
#[allow(clippy::too_many_arguments)]
pub fn drippers(mut commands: Commands, home: Res<Home>, game: Res<Game>, kit: Res<Kit>, places: Res<Places>, mut meshes: ResMut<Assets<Mesh>>, old: Query<Entity, With<Drippers>>, mut was: Local<Vec<Standing>>) {
    const FINE: f32 = 200.0;
    let p = &game.play;
    let pots = || p.pots.iter().filter(|x| !x.kind.rooted() && x.soil >= 0.1 && places.holds(x.at) && p.sprinklers(Site::at(x.at)) != Sprinklers::Missing);
    let high = |x: &crate::play::Pot| x.kind.soil_height(x.soil);
    let now: Vec<Standing> = pots().map(|x| ((x.at * FINE).round().as_ivec3(), (high(x) * FINE) as i32, x.kind)).collect();
    // (Those of the map that was left went with it.)
    if *was == now && !places.is_changed() {
        return;
    }
    *was = now;
    for e in &old {
        commands.entity(e).despawn();
    }
    let mut all = Pile::new();
    for x in pots() {
        let (soil, out) = (high(x), x.kind.inside(high(x)) * 0.72);
        let foot = x.at + Vec3::new(out * 0.8, soil, out * 0.6);
        let up = |by: f32| foot + Vec3::Y * by;
        let s = all.entry(Look::Paint).or_default();
        s.tube(&[up(-0.01), up(0.05)], 6, None, |_| 0.0032, |_| hex(0x2b2f2d));
        // The thin hose to it, over the rim of the pot.
        let rim = x.at + Vec3::new(x.kind.def().radius * 0.86, x.kind.def().height + 0.012, x.kind.def().radius * 0.645);
        let down = rim + Vec3::new(0.02, -x.kind.def().height * 0.6, 0.015);
        s.tube(&curve(&[up(0.045), up(0.055).lerp(rim, 0.6).max(rim), down], 5), 6, None, |_| 0.0022, |_| hex(0x2b2f2d));
    }
    if !all.is_empty() {
        let root = commands.spawn((Drippers, Transform::default(), Visibility::Inherited, places.here())).id();
        dress(&mut commands, &mut meshes, &kit, &home.light, Vec3::ZERO, 0.0, root, all);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::home;

    #[test]
    fn a_hose_reaches_the_hand_and_goes_round_the_house() {
        let tap = home().house.taps.iter().find(|t| t.hose.is_some() && Site::at(t.spout) == Site::House).expect("one in the yard").spout;
        let from = flat(tap);
        let mut points = vec![from; PIECES + 1];
        let mut long = 0.0;
        for i in 0..=200 {
            let to = from + Vec2::new(-(i as f32) * 0.05, i as f32 * 0.03);
            pull(&mut points, &mut long, from, to, Site::House.roofed(), &[]);
            assert!(points[0] == from && points[PIECES] == to);
            assert!(points[1..PIECES].iter().all(|p| !Site::House.covers(Vec3::new(p.x, 0.0, p.y))));
        }
        let piece = long / PIECES as f32;
        assert!(points.windows(2).all(|w| w[0].distance(w[1]) < piece * 2.0), "it stays in one piece");
    }

    #[test]
    fn both_yards_have_sprinklers_out_in_the_open() {
        for site in Site::ALL {
            let heads: Vec<Vec3> = home().house.sprinklers.iter().copied().filter(|at| Site::at(*at) == site).collect();
            assert!((3..=40).contains(&heads.len()), "{site:?}: {}", heads.len());
            assert!(heads.iter().all(|at| !site.covers(*at)), "{site:?}");
        }
    }
}
