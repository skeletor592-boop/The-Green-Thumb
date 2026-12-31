//! The chooser as it is seen: a branch that grows before the eye, with the real thing at the end of
//! every twig. What is chosen is larger, and turns.

use super::{InHand, Kit, bare_hand, mesh, tools};
use crate::{
    chooser::{kinds, twig},
    game::Game,
    plants::{self, Pile, PotKind, Species, State},
    play::Tool,
    shape::{Look, Shape, curve, hex, smooth},
};
use bevy::{light::NotShadowCaster, prelude::*};

/// All of it is small and close to the eye, so that no wall comes between.
const NEAR: f32 = 0.45;
/// Before that, everything is laid out this far away: where the branch begins, and how long twigs are.
const AWAY: f32 = -0.55;
const FOOT: Vec3 = Vec3::new(0.0, -0.135, AWAY);
const LONG: f32 = 0.185;
/// How large a thing is, and how much larger once it is chosen.
const THING: f32 = 0.068;
const CHOSEN: f32 = 1.55;
/// Radians a second.
const TURNS: f32 = 1.3;
/// For a light held close by, in lumens.
const GLEAM: f32 = 5_500.0;

/// What a twig belongs to: the first branches, or the kinds of a tool. And which twig it is.
#[derive(Component)]
pub struct Twig {
    of: Option<Tool>,
    at: usize,
    /// How far it has grown, 0 to 1, and how far the thing on it has come forward.
    grown: f32,
    chosen: f32,
    /// The thing itself, not the stem.
    thing: bool,
}

/// All of it.
#[derive(Component)]
pub struct Branch;

fn end(at: usize, many: usize) -> Vec3 {
    let t = twig(at, many) * LONG;
    FOOT + Vec3::new(t.x, t.y, 0.0)
}

/// A thing about its own middle, at the size it has on a twig.
fn sized(mut pile: Pile) -> Pile {
    let all = || pile.values().flat_map(|s| &s.pos).map(|p| Vec3::from_array(*p));
    let (lo, hi) = all().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(p), hi.max(p)));
    // Not by the longest side alone: something long and thin would be too small to know again.
    let mut sides = (hi - lo).to_array();
    sides.sort_by(f32::total_cmp);
    let (middle, by) = ((lo + hi) * 0.5, THING / ((sides[1] + sides[2]) * 0.5).max(1e-3));
    for shape in pile.values_mut() {
        for p in &mut shape.pos {
            *p = ((Vec3::from_array(*p) - middle) * by).to_array();
        }
    }
    pile
}

/// A pot, without the long cord of one that hangs.
fn pot(kind: PotKind) -> Pile {
    let mut pile = plants::pot(kind);
    if kind.hangs() {
        pile.remove(&Look::Metal);
    }
    pile
}

/// A plant as it will be one day.
fn grown(species: Species) -> Pile {
    let kind = PotKind::Terracotta;
    let high = kind.soil_height(1.0);
    let ground = |_: Vec3| -1.0;
    let mut pile = plants::plant(&State { species, age: 1.0, seed: 5, wilt: 0.0, leggy: 0.0, dead: false, soil: high, rim: kind.def().height, wide: kind.inside(high), toward: Vec3::Z, ground: &ground });
    pile.insert(Look::Soil, plants::soil(kind, 1.0, 0.8, 5));
    for (look, shape) in plants::pot(kind) {
        pile.insert(look, shape);
    }
    pile
}

/// The twigs, once and for all; they are only shown and hidden.
pub fn grow(commands: &mut Commands, meshes: &mut Assets<Mesh>, kit: &Kit, eye: Entity) {
    let root = commands.spawn((Branch, Transform::from_scale(Vec3::splat(NEAR)), Visibility::Hidden, ChildOf(eye))).id();
    commands.spawn((PointLight { color: Color::srgb(1.0, 0.95, 0.88), intensity: GLEAM, range: 1.5, radius: 0.05, shadow_maps_enabled: false, ..default() }, Transform::from_xyz(0.05, 0.12, 0.1), ChildOf(root)));
    let first = |tool: Tool| match tool {
        Tool::Pots => pot(PotKind::Terracotta),
        Tool::Hands => bare_hand(),
        // (Of the seeds, the first packet.)
        tool => tools().into_iter().find(|(InHand(t, kind), _)| *t == tool && *kind == 0).map(|(_, pile)| pile).unwrap_or_default(),
    };
    let mut hang = |of: Option<Tool>, at: usize, many: usize, pile: Pile| {
        let to = end(at, many) - FOOT;
        let mut stem = Shape::default();
        let green = hex(0x5f8a3e);
        stem.tube(&curve(&[Vec3::ZERO, Vec3::new(to.x * 0.16, to.y * 0.5, 0.0), Vec3::new(to.x * 0.55, to.y * 0.86, 0.0), to * 0.94], 6), 8, None, |t| 0.0042 - 0.0024 * t, |_| green);
        let mut parts = vec![(false, Pile::from([(Look::Stem, stem)]))];
        parts.push((true, sized(pile)));
        for (thing, pile) in parts {
            let part = commands.spawn((Twig { of, at, grown: 0.0, chosen: 0.0, thing }, Transform::default(), Visibility::Hidden, ChildOf(root))).id();
            for (look, shape) in pile {
                commands.spawn((Mesh3d(meshes.add(mesh(shape))), MeshMaterial3d(kit.looks[&look].clone()), Transform::default(), NotShadowCaster, ChildOf(part)));
            }
        }
    };
    for (at, tool) in Tool::ALL.into_iter().enumerate() {
        hang(None, at, Tool::ALL.len(), first(tool));
        let Some(many) = kinds(tool) else { continue };
        for kind in 0..many {
            hang(Some(tool), kind, many, if tool == Tool::Pots { pot(PotKind::ALL[kind]) } else { grown(Species::ALL[kind]) });
        }
    }
}

/// Twigs grow, and what is chosen comes forward.
pub fn sway(time: Res<Time>, game: Res<Game>, mut branch: Query<&mut Visibility, (With<Branch>, Without<Twig>)>, mut twigs: Query<(&mut Twig, &mut Transform, &mut Visibility), Without<Branch>>) {
    /// Seconds until a twig is grown, and how much later its neighbour begins.
    const GROWS: f32 = 0.22;
    const LATER: f32 = 0.018;
    let open = game.chooser.filter(|_| !game.paused);
    for mut seen in &mut branch {
        seen.set_if_neq(if open.is_some() { Visibility::Inherited } else { Visibility::Hidden });
    }
    let dt = time.delta_secs();
    for (mut twig, mut place, mut seen) in &mut twigs {
        let Some(c) = open.filter(|c| c.of == twig.of) else {
            (twig.grown, twig.chosen) = (-(twig.at as f32) * LATER / GROWS, 0.0);
            seen.set_if_neq(Visibility::Hidden);
            continue;
        };
        seen.set_if_neq(Visibility::Inherited);
        twig.grown = (twig.grown + dt / GROWS).min(1.0);
        let mine = c.at == twig.at;
        twig.chosen += (mine as u8 as f32 - twig.chosen) * (1.0 - (-14.0 * dt).exp());
        let k = smooth(twig.grown.max(0.0)).max(0.001);
        *place = if twig.thing {
            let to = end(twig.at, c.many()) - FOOT;
            let turn = if mine { time.elapsed_secs() * TURNS } else { 0.5 };
            let size = k * (1.0 + (CHOSEN - 1.0) * twig.chosen);
            // A little from above, as one looks at a pot on a table.
            Transform::from_translation(FOOT + to * k + Vec3::Z * 0.05 * twig.chosen).with_rotation(Quat::from_rotation_x(0.32) * Quat::from_rotation_y(turn)).with_scale(Vec3::splat(size))
        } else {
            Transform::from_translation(FOOT).with_scale(Vec3::splat(k))
        };
    }
}
