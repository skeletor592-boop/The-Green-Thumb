//! Spray bottles at work: held out before the plant, the trigger pulled twice, and mist each time. The
//! same for whoever holds one, for all of it follows from what was done and how long ago.

use super::{Falling, InHand, Kit, mesh, people::Folk};
use crate::{
    ails::Cure,
    game::Game,
    play::{Deed, Play, Pot, Tool},
    shape::{Dice, Look, Shape, mix},
};
use bevy::{light::NotShadowCaster, prelude::*};
use std::f32::consts::{PI, TAU};

/// The trigger of a bottle: in the player's own hand, or in that of a seat.
#[derive(Component)]
pub struct Trigger(Option<u8>);

pub fn is_one(held: &InHand) -> bool {
    held.0 == Tool::Care && Cure::ALL.get(held.1).is_some_and(|c| c.sprays())
}

/// Hangs the trigger on a bottle. Other things have none.
pub fn trigger(commands: &mut Commands, meshes: &mut Assets<Mesh>, kit: &Kit, held: &InHand, seat: Option<u8>, root: Entity) {
    if is_one(held) {
        commands.spawn((Trigger(seat), Mesh3d(meshes.add(mesh(Cure::ALL[held.1].trigger()))), MeshMaterial3d(kit.looks[&Look::Glaze].clone()), Transform::from_translation(Cure::HINGE), NotShadowCaster, ChildOf(root)));
    }
}

/// How a bottle is held before the eye: its nozzle away from the player, and at the plant while it sprays.
pub fn grip(deed: Deed, since: f32) -> Transform {
    let (out, pull) = if deed == Deed::Spray { (Deed::aims(since), Deed::squeezes(since)) } else { (0.0, 0.0) };
    let rest = Vec3::new(0.25, -0.32, -0.56);
    let aimed = Vec3::new(0.05, -0.27, -0.6);
    // (The hand gives a little each time.)
    let kick = Vec3::new(0.0, 0.004, 0.014) * pull;
    Transform::from_translation(rest.lerp(aimed, out) + kick).with_rotation(Quat::from_rotation_y(PI + mix(0.22, 0.06, out)) * Quat::from_rotation_x(mix(0.0, -0.3, out) - 0.07 * pull))
}

/// Fingers on the triggers.
pub fn pull(game: Res<Game>, folk: Res<Folk>, mut all: Query<(&Trigger, &mut Transform)>) {
    /// Radians it goes back.
    const FAR: f32 = 0.55;
    let p = &game.play;
    for (trigger, mut at) in &mut all {
        let since = match trigger.0 {
            None => (p.deed == Deed::Spray).then_some(p.since_deed),
            Some(seat) => p.others.iter().find(|o| o.seat == seat && o.body.deed == Deed::Spray).and_then(|_| Some(folk.0.get(&seat)?.since)),
        };
        let to = Quat::from_rotation_x(since.map_or(0.0, Deed::squeezes) * FAR);
        if at.rotation != to {
            at.rotation = to;
        }
    }
}

/// The middle of the leaves of whatever was sprayed.
fn leaves(p: &Play, onto: Vec3) -> Vec3 {
    let near = |x: &&Pot| x.at.distance_squared(onto);
    p.pots.iter().min_by(|a, b| near(a).total_cmp(&near(b))).map_or(onto, |pot| {
        let tall = pot.plant.as_ref().map_or(0.0, |x| x.species.def().tall * x.age);
        pot.at + Vec3::Y * (pot.kind.def().height + tall * 0.5)
    })
}

/// A cone of fine drops, and what hangs in the air of it.
pub fn mist(mut commands: Commands, time: Res<Time>, game: Res<Game>, folk: Res<Folk>, kit: Res<Kit>, mut meshes: ResMut<Assets<Mesh>>, mut ball: Local<Option<Handle<Mesh>>>, mut dice: Local<Option<Dice>>) {
    /// Each second while it puffs.
    const DROPS: f32 = 1600.0;
    const CLOUDS: f32 = 420.0;
    /// How wide the cone is, by how far it goes.
    const WIDE: f32 = 0.24;
    let p = &game.play;
    if game.waits() {
        return;
    }
    let hand = Transform::from_translation(p.eye()).looking_to(p.ahead(), Vec3::Y);
    let mine = (p.deed == Deed::Spray && Deed::puffs(p.since_deed)).then(|| ((hand * grip(p.deed, p.since_deed)).transform_point(Cure::NOZZLE), p.onto));
    let theirs = p.others.iter().filter(|o| o.body.deed == Deed::Spray).filter_map(|o| folk.0.get(&o.seat).filter(|f| Deed::puffs(f.since)).map(|f| (f.spout, o.body.onto)));
    let ball = ball.get_or_insert_with(|| {
        let mut s = Shape::default();
        s.ball(Vec3::ZERO, 1.0, Vec3::ONE, 10, 1.0);
        meshes.add(mesh(s))
    });
    let dice = dice.get_or_insert_with(|| Dice::new(77));
    for (from, onto) in mine.into_iter().chain(theirs) {
        let to = leaves(p, onto) - from;
        let (far, ahead) = (to.length().max(0.2), to.normalize_or(Vec3::NEG_Z));
        let (side, up) = ahead.any_orthonormal_pair();
        for (each, cloud) in [(DROPS, false), (CLOUDS, true)] {
            for _ in 0..(each * time.delta_secs().min(0.05) + dice.roll()) as usize {
                let (a, out) = (dice.roll() * TAU, dice.roll().sqrt() * WIDE);
                let way = ahead + (side * a.cos() + up * a.sin()) * out;
                let left = if cloud { 0.45 + dice.roll() * 0.35 } else { 0.2 + dice.roll() * 0.12 };
                // (Air slows it, so it sets out faster.)
                let fast = far / 0.17 * (0.7 + dice.roll() * 0.4);
                let falling = Falling { way: way * fast, left, heavy: if cloud { 0.015 } else { 0.12 }, spreads: if cloud { 4.5 } else { 0.5 } };
                let size = if cloud { 0.007 + dice.roll() * 0.011 } else { 0.0014 + dice.roll() * 0.0018 };
                let look = if cloud { &kit.mist } else { &kit.drop };
                commands.spawn((falling, Mesh3d(ball.clone()), MeshMaterial3d(look.clone()), Transform::from_translation(from + ahead * dice.roll() * 0.05).with_scale(Vec3::splat(size)), NotShadowCaster));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nozzle_points_away_from_whoever_holds_it() {
        for since in [0.0, 0.1, 0.2, 0.45, 0.8, 2.0] {
            let at = grip(Deed::Spray, since);
            // (Before the eye is -Z.)
            assert!((at.rotation * Vec3::Z).z < -0.9, "{since}: {:?}", at.rotation * Vec3::Z);
            assert!(!Deed::puffs(since) || Deed::aims(since) > 0.95, "{since}");
        }
        assert!(Deed::aims(3.0) == 0.0 && Deed::squeezes(3.0) == 0.0 && !Deed::puffs(3.0));
    }
}
