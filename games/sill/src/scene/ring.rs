//! The ring to choose from as it is seen: dark plates with thin pale edges, the real things on them,
//! and beside the wedge that is chosen the arc of what it holds. The same things, larger, are shown in
//! the books.

use super::{InHand, Kit, bare_hand, mesh, tools};
use crate::{
    chooser::{ARC, Group, HOLE, WEDGE, WEDGES, tile, way, wedge},
    face::PICTURE,
    game::Game,
    plants::{self, Pile, PotKind, Species, State},
    play::Tool,
    shape::{Look, Shape, smooth},
    shelves::ShelfKind,
    soils::Mix,
    stock::Item,
};
use bevy::{light::NotShadowCaster, prelude::*, window::PrimaryWindow};
use std::f32::consts::TAU;

/// All of it is small and close to the eye, so that no wall comes between.
const NEAR: f32 = 0.45;
/// Before that, everything is laid out this far away, and the arc ends so far out.
const AWAY: f32 = -0.55;
const RIM: f32 = 0.252;
/// How far from the middle of the screen the arc ends, as a part of half its height, once it is open.
pub const SEEN_RIM: f32 = 0.741;
/// The angle of view it is laid out for, in radians.
const VIEW: f32 = 1.06;
/// How large things are on a wedge that holds one, on one that holds several, and in the arc.
const ALONE: f32 = 0.058;
const SEVERAL: f32 = 0.036;
const IN_ARC: f32 = 0.041;
/// And in a book, in pixels of the page.
const IN_BOOK: f32 = 100.0;
/// How much larger the chosen one is.
const CHOSEN: f32 = 1.28;
/// Radians a second.
const TURNS: f32 = 1.3;
/// For a light held close by, in lumens.
/// Metres from the eye to a thing in a book, and to what it is shown before: nearer than the
/// computer's screen ever is.
const BEFORE: f32 = 0.13;
pub const BEHIND: f32 = 0.17;
const GLEAM: f32 = 4_800.0;
/// Half the gap between two plates, and how wide their edges are.
const GAP: f32 = 0.0016;
const EDGE: f32 = 0.0011;
const MARK: f32 = 0.0034;

#[derive(Clone, Copy, PartialEq)]
enum Part {
    Plate,
    /// A broad edge, only about what is chosen.
    Mark,
    /// The thing itself. (Of several on a wedge, each has its place.)
    Thing(Vec2, f32),
}

/// Something in the ring: on the wedge of a group, or one of the things in its arc.
#[derive(Component)]
pub struct InRing {
    group: usize,
    /// Its place in the arc, among how many.
    kind: Option<(usize, usize)>,
    part: Part,
    chosen: f32,
}

/// All of it, and for how many seconds it has been open.
#[derive(Component, Default)]
pub struct Ring {
    grown: f32,
    /// The group whose arc is seen, and for how long.
    arc: Option<(Group, f32)>,
}

/// A thing as a book shows it, and the dark ground behind it.
#[derive(Component)]
pub struct InBook(Item);
#[derive(Component)]
pub struct Behind;

/// A thing about its own middle, `to` metres large.
struct Sized {
    pile: Pile,
    glow: Option<Shape>,
}

impl Sized {
    fn new(mut pile: Pile, mut glow: Option<Shape>) -> Self {
        let all = || pile.values().flat_map(|s| &s.pos).map(|p| Vec3::from_array(*p));
        let (lo, hi) = all().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(p), hi.max(p)));
        // Not by the longest side alone: something long and thin would be too small to know again.
        let mut sides = (hi - lo).to_array();
        sides.sort_by(f32::total_cmp);
        let (middle, by) = ((lo + hi) * 0.5, 1.0 / ((sides[1] + sides[2]) * 0.5).max(sides[2] * 0.72).max(1e-3));
        for shape in pile.values_mut().chain(&mut glow) {
            for p in &mut shape.pos {
                *p = ((Vec3::from_array(*p) - middle) * by).to_array();
            }
        }
        Self { pile, glow }
    }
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
    let mut add = |look: Look, shape: Shape| pile.entry(look).or_default().join(shape);
    add(Look::Soil, plants::soil(kind, 1.0, 0.8, Mix::default(), 5));
    for (look, shape) in plants::pot(kind) {
        add(look, shape);
    }
    pile
}

/// What a box at the bottom of the screen shows of a thing.
pub fn picture_of(what: Item) -> Vec<Shape> {
    let Sized { pile, glow } = thing(what);
    pile.into_values().chain(glow).collect()
}

fn thing(item: Item) -> Sized {
    match item {
        Item::Pot(k) => Sized::new(pot(k), None),
        Item::Seeds(s) => Sized::new(grown(s), None),
        Item::Soil(e) => Sized::new(upright(super::stores::bag(e)), None),
        Item::Can(k) => Sized::new(k.pile(), None),
        Item::Shelf(k) => Sized::new(paler(k.pile(0)), k.shine(0)),
    }
}

/// Something flat, set up so that its front is seen.
fn upright(mut pile: Pile) -> Pile {
    let up = Quat::from_rotation_x(1.15);
    for shape in pile.values_mut() {
        for p in shape.pos.iter_mut().chain(&mut shape.nor) {
            *p = (up * Vec3::from_array(*p)).to_array();
        }
    }
    pile
}

/// Iron would not be seen before a dark plate.
fn paler(mut pile: Pile) -> Pile {
    const BY: f32 = 0.2;
    for c in pile.values_mut().flat_map(|s| &mut s.col) {
        *c = c.map(|x| x + (1.0 - x) * BY);
    }
    pile
}

/// A pot that hangs from its hook, to stand for all hooks.
fn on_a_hook() -> Pile {
    let mut pile = paler(ShelfKind::WallHook.pile(0));
    let under = Vec3::new(0.0, -0.015 - PotKind::ROPE, 0.25);
    for (look, mut shape) in plants::pot(PotKind::Hanging) {
        for p in &mut shape.pos {
            *p = (Vec3::from_array(*p) + under).to_array();
        }
        pile.entry(look).or_default().join(shape);
    }
    pile
}

/// What lies on the wedge of a group.
fn signs(group: Group) -> Vec<Sized> {
    let of = |tool: Tool, kind: usize| Sized::new(tools().into_iter().find(|(InHand(t, k), _)| *t == tool && *k == kind).map(|(_, pile)| pile).unwrap_or_default(), None);
    let shelf = |k: ShelfKind| thing(Item::Shelf(k));
    match group {
        Group::Pots => [PotKind::Terracotta, PotKind::Blue, PotKind::White].map(|k| thing(Item::Pot(k))).into(),
        Group::Seeds => [0, 8, 13].map(|k| of(Tool::Seeds, k)).into(),
        Group::Soil => vec![of(Tool::Soil, 0)],
        Group::Water => vec![of(Tool::Water, 0)],
        Group::Hands => vec![Sized::new(bare_hand(), None)],
        Group::Shelves => [ShelfKind::Rack, ShelfKind::Stand, ShelfKind::Steps].map(shelf).into(),
        Group::Hooks => vec![Sized::new(on_a_hook(), None)],
        Group::Lights => vec![shelf(ShelfKind::LampStand)],
    }
}

/// A piece of a ring about the middle: the plate, and a strip along its edge.
fn piece(middle: f32, wide: f32, near: f32, far: f32, edge: f32) -> (Shape, Shape) {
    /// Radians between two corners.
    const FINE: f32 = 0.03;
    let steps = (wide / FINE).ceil() as usize;
    let at = |r: f32, t: f32, inward: f32| {
        // The gap is as wide outside as it is within.
        let half = wide * 0.5 - (GAP + inward) / r;
        let w = way(middle - half + 2.0 * half * t) * r;
        Vec3::new(w.x, w.y, 0.0)
    };
    let mut plate = Shape::default();
    let mut rim = Shape::default();
    let point = |s: &mut Shape, p: Vec3| s.point(p, Vec3::Z, Vec2::ZERO, Vec3::X, Vec3::ONE);
    let (a, b) = (near + GAP, far - GAP);
    let mut outline = Vec::new();
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let (p, q) = (point(&mut plate, at(a, t, 0.0)), point(&mut plate, at(b, t, 0.0)));
        if i > 0 {
            plate.quad(p - 2, p, q, q - 2);
        }
        outline.push((at(b, t, 0.0), at(b - edge, t, edge)));
    }
    outline.extend((0..=steps).rev().map(|i| { let t = i as f32 / steps as f32; (at(a, t, 0.0), at(a + edge, t, edge)) }));
    outline.push(outline[0]);
    let first: Vec<[u32; 2]> = outline.iter().map(|(p, q)| [point(&mut rim, *p), point(&mut rim, *q)]).collect();
    for pair in first.windows(2) {
        rim.quad(pair[0][0], pair[1][0], pair[1][1], pair[0][1]);
    }
    (plate, rim)
}

fn parts(commands: &mut Commands, meshes: &mut Assets<Mesh>, kit: &Kit, root: Entity, thing: Sized) {
    for (look, shape) in thing.pile {
        commands.spawn((Mesh3d(meshes.add(mesh(shape))), MeshMaterial3d(kit.looks[&look].clone()), Transform::default(), NotShadowCaster, ChildOf(root)));
    }
    if let Some(shape) = thing.glow {
        commands.spawn((Mesh3d(meshes.add(mesh(shape))), MeshMaterial3d(kit.grow.clone()), Transform::default(), NotShadowCaster, ChildOf(root)));
    }
}

/// Everything, once and for all; it is only shown and hidden.
pub fn make(commands: &mut Commands, meshes: &mut Assets<Mesh>, kit: &Kit, eye: Entity) {
    let root = commands.spawn((Ring::default(), Transform::from_scale(Vec3::splat(NEAR)), Visibility::Hidden, ChildOf(eye))).id();
    commands.spawn((PointLight { color: Color::srgb(1.0, 0.95, 0.88), intensity: GLEAM, range: 1.6, radius: 0.05, shadow_maps_enabled: false, ..default() }, Transform::from_xyz(0.08, 0.14, 0.05), ChildOf(root)));
    // The hole, so that what stands in it can be read before anything.
    let mut hole = Shape::default();
    let middle = hole.point(Vec3::ZERO, Vec3::Z, Vec2::ZERO, Vec3::X, Vec3::ONE);
    const SIDES: u32 = 64;
    for i in 0..=SIDES {
        let w = way(i as f32 / SIDES as f32 * TAU) * (HOLE * RIM - GAP * 2.0);
        hole.point(Vec3::new(w.x, w.y, 0.0), Vec3::Z, Vec2::ZERO, Vec3::X, Vec3::ONE);
        if i > 0 {
            hole.tri(middle, i, i + 1);
        }
    }
    commands.spawn((Mesh3d(meshes.add(mesh(hole))), MeshMaterial3d(kit.plate.clone()), Transform::from_xyz(0.0, 0.0, AWAY - 0.03), NotShadowCaster, ChildOf(root)));

    let mut plates = Vec::new();
    for (g, group) in Group::ALL.into_iter().enumerate() {
        plates.push((g, None, piece(wedge(g), WEDGE, HOLE * RIM, WEDGES * RIM, EDGE), piece(wedge(g), WEDGE, HOLE * RIM, WEDGES * RIM, MARK).1));
        let signs = signs(group);
        let spread: &[(f32, f32)] = match signs.len() {
            1 => &[(0.0, 0.0)],
            2 => &[(-0.021, 0.0), (0.021, 0.0)],
            _ => &[(-0.026, -0.006), (0.026, -0.006), (0.0, 0.012)],
        };
        let size = if signs.len() == 1 { ALONE } else { SEVERAL };
        for (sign, (x, y)) in signs.into_iter().zip(spread) {
            let e = commands.spawn((InRing { group: g, kind: None, part: Part::Thing(Vec2::new(*x, *y), size), chosen: 0.0 }, Transform::default(), Visibility::Inherited, ChildOf(root))).id();
            parts(commands, meshes, kit, e, sign);
        }
        let items = group.items();
        for (k, item) in items.iter().enumerate() {
            let (angle, wide) = tile(g, k, items.len());
            plates.push((g, Some((k, items.len())), piece(angle, wide, ARC * RIM, RIM, EDGE), piece(angle, wide, ARC * RIM, RIM, MARK).1));
            let e = commands.spawn((InRing { group: g, kind: Some((k, items.len())), part: Part::Thing(Vec2::ZERO, IN_ARC), chosen: 0.0 }, Transform::default(), Visibility::Hidden, ChildOf(root))).id();
            parts(commands, meshes, kit, e, thing(*item));
        }
    }
    let mut ground = Shape::default();
    ground.block(Vec3::new(-0.5, -0.5, -0.0001), Vec3::new(0.5, 0.5, 0.0), Vec3::ONE, 0.0, false);
    commands.spawn((Behind, Mesh3d(meshes.add(mesh(ground))), MeshMaterial3d(kit.ground.clone()), Transform::default(), Visibility::Hidden, NotShadowCaster, ChildOf(eye)));
    for item in Item::all() {
        let e = commands.spawn((InBook(item), Transform::default(), Visibility::Hidden, ChildOf(eye))).id();
        parts(commands, meshes, kit, e, thing(item));
        commands.spawn((PointLight { color: Color::srgb(1.0, 0.95, 0.88), intensity: GLEAM * 0.055, range: 0.8, radius: 0.03, shadow_maps_enabled: false, ..default() }, Transform::from_xyz(0.6, 1.2, 1.9), ChildOf(e)));
    }
    for (group, kind, (plate, edge), mark) in plates {
        let hidden = if kind.is_some() { Visibility::Hidden } else { Visibility::Inherited };
        let e = commands.spawn((InRing { group, kind, part: Part::Plate, chosen: 0.0 }, Mesh3d(meshes.add(mesh(plate))), MeshMaterial3d(kit.plate.clone()), Transform::from_xyz(0.0, 0.0, AWAY - 0.03), hidden, NotShadowCaster, ChildOf(root))).id();
        commands.spawn((Mesh3d(meshes.add(mesh(edge))), MeshMaterial3d(kit.edge.clone()), Transform::from_xyz(0.0, 0.0, 0.0004), NotShadowCaster, ChildOf(e)));
        commands.spawn((InRing { group, kind, part: Part::Mark, chosen: 0.0 }, Mesh3d(meshes.add(mesh(mark))), MeshMaterial3d(kit.mark.clone()), Transform::from_xyz(0.0, 0.0, AWAY - 0.0292), Visibility::Hidden, NotShadowCaster, ChildOf(root)));
    }
}

/// The ring opens, arcs come out from under their wedges, and what is chosen comes forward.
pub fn sway(
    time: Res<Time>,
    game: Res<Game>,
    kit: Res<Kit>,
    mut ring: Query<(&mut Ring, &mut Transform, &mut Visibility), Without<InRing>>,
    mut all: Query<(&mut InRing, &mut Transform, &mut Visibility, Option<&mut MeshMaterial3d<StandardMaterial>>)>,
) {
    /// Seconds until it is open, and an arc is out.
    const OPENS: f32 = 0.16;
    let Ok((mut state, mut root, mut seen)) = ring.single_mut() else { return };
    let Some(c) = game.chooser.filter(|_| !game.paused) else {
        *state = Ring::default();
        seen.set_if_neq(Visibility::Hidden);
        return;
    };
    let dt = time.delta_secs();
    seen.set_if_neq(Visibility::Inherited);
    state.grown = (state.grown + dt / OPENS).min(1.0);
    state.arc = Some(state.arc.filter(|a| a.0 == c.group).map_or((c.group, 0.0), |a| (a.0, (a.1 + dt / OPENS).min(1.0))));
    let out = smooth(state.arc.map_or(0.0, |a| a.1)).max(0.01);
    // As large in every angle of view.
    let view = game.settings.picture.view.to_radians();
    let across = (view * 0.5).tan() / (VIEW * 0.5).tan();
    let grown = 0.7 + 0.3 * smooth(state.grown);
    root.scale = Vec3::new(across * grown, across * grown, 1.0) * NEAR;
    for (mut it, mut place, mut seen, material) in &mut all {
        let own = Group::ALL[it.group] == c.group;
        let there = it.kind.is_none() || own;
        let chosen = own && it.kind.map(|k| k.0) == c.inside;
        let show = there && (it.part != Part::Mark || chosen);
        seen.set_if_neq(if show { Visibility::Inherited } else { Visibility::Hidden });
        if !show {
            it.chosen = 0.0;
            continue;
        }
        // Nothing is left of it: a red plate, and the thing small upon it.
        let out_of = match it.kind {
            Some((k, _)) => Group::ALL[it.group].items().get(k).is_some_and(|i| game.play.stock.count(*i) == 0),
            None => Group::ALL[it.group].is_out(&game.play),
        };
        it.chosen += (chosen as u8 as f32 - it.chosen) * (1.0 - (-16.0 * dt).exp());
        // Things in the arc slide out from behind the ring.
        let slide = if it.kind.is_some() { 0.8 + 0.2 * out } else { 1.0 };
        match it.part {
            Part::Plate | Part::Mark => {
                place.scale = Vec3::new(slide, slide, 1.0);
                if let Some(mut material) = material.filter(|_| it.part == Part::Plate) {
                    // (The wedge stays lit while one of its things is chosen.)
                    let want = if out_of { &kit.plate_out } else if chosen || own && it.kind.is_none() { &kit.plate_lit } else { &kit.plate };
                    if material.0 != *want {
                        material.0 = want.clone();
                    }
                }
            }
            Part::Thing(aside, size) => {
                let at = match it.kind {
                    Some((k, many)) => way(tile(it.group, k, many).0) * (ARC + 1.0) * 0.5 * RIM * slide,
                    None => way(wedge(it.group)) * (HOLE + WEDGES) * 0.5 * RIM + aside,
                };
                let turn = if chosen { time.elapsed_secs() * TURNS } else { 0.5 };
                const LESS: f32 = 0.72;
                let size = size * (1.0 + (CHOSEN - 1.0) * it.chosen) * if out_of { LESS } else { 1.0 };
                // Before the plates, and so a little further in to be seen in the middle of them.
                const NEARER: f32 = AWAY / (AWAY - 0.03);
                let at = at * NEARER;
                // A little from above, as one looks at a pot on a table.
                *place = Transform::from_xyz(at.x, at.y, AWAY + 0.012 * it.chosen + aside.y * -0.6).with_rotation(Quat::from_rotation_x(0.32) * Quat::from_rotation_y(turn)).with_scale(Vec3::splat(size));
            }
        }
    }
}

/// What the open book is about, in the window it leaves for it.
pub fn show(
    time: Res<Time>,
    game: Res<Game>,
    windows: Query<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    mut all: Query<(&InBook, &mut Transform, &mut Visibility), Without<Behind>>,
    mut behind: Query<(&mut Transform, &mut Visibility), With<Behind>>,
) {
    let book = game.reads();
    let shown = book.and_then(|b| b.shows(&game.play, &game.cart));
    let Ok(window) = windows.single() else { return };
    // So near that nothing comes between; and from the pixels of the page to metres there.
    let per = (game.settings.picture.view.to_radians() * 0.5).tan() * BEFORE * 2.0 * scale.0 / window.height().max(1.0);
    let middle = Vec3::new(PICTURE.min.x + PICTURE.max.x, -PICTURE.min.y - PICTURE.max.y, 0.0) * 0.5 * per;
    for (mut place, mut seen) in &mut behind {
        seen.set_if_neq(if book.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        // Further away it has to be larger, to be as large.
        const BACK: f32 = BEHIND / BEFORE;
        *place = Transform::from_translation((middle - Vec3::Z * BEFORE) * BACK).with_scale((PICTURE.size() * per * BACK).extend(1.0));
    }
    for (of, mut place, mut seen) in &mut all {
        if shown != Some(of.0) {
            seen.set_if_neq(Visibility::Hidden);
            continue;
        }
        seen.set_if_neq(Visibility::Inherited);
        *place = Transform::from_translation(middle - Vec3::Z * BEFORE).with_rotation(Quat::from_rotation_x(0.26) * Quat::from_rotation_y(time.elapsed_secs() * TURNS * 0.4)).with_scale(Vec3::splat(IN_BOOK * per));
    }
}
