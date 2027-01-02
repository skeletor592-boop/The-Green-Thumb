//! The things themselves, as the books and the bag show them: each about its own middle, and all of them
//! about equally large.

use super::{Kit, mesh};
use crate::{
    bag::Held,
    face::PICTURE,
    game::{Game, Home},
    house::{HIGH, Site},
    plants::{self, Pile, PotKind, Species},
    shape::{Look, Shape},
    soils::Mix,
    stock::Item,
};
use bevy::{light::{NotShadowCaster, NotShadowReceiver}, prelude::*, window::PrimaryWindow};

/// How large a thing is in a book, in pixels of the page.
const IN_BOOK: f32 = 100.0;
/// Radians a second.
const TURNS: f32 = 1.3;
/// Metres from the eye to a thing in a book, and to what it is shown before: nearer than the
/// computer's screen ever is.
const BEFORE: f32 = 0.13;
pub const BEHIND: f32 = 0.17;
/// For the light over it, in lumens.
const GLEAM: f32 = 264.0;
/// A thing as a book shows it, and the dark ground behind it.
#[derive(Component)]
pub struct InBook(Item);
#[derive(Component)]
pub struct Behind;
/// A small model of a house that is for sale.
#[derive(Component)]
pub struct Model(Site);

/// Parts of the houses as they are drawn.
pub type Parts = Vec<(Mesh3d, MeshMaterial3d<StandardMaterial>)>;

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
    let mut pile = plants::sample(species);
    let mut add = |look: Look, shape: Shape| pile.entry(look).or_default().join(shape);
    add(Look::Soil, plants::soil(kind, 1.0, 0.8, Mix::default(), 5));
    for (look, shape) in plants::pot(kind) {
        add(look, shape);
    }
    pile
}

/// What a box shows of a thing, or of the bare hands.
pub fn picture_of(what: Held) -> Vec<Shape> {
    let Sized { pile, glow } = what.map_or_else(|| Sized::new(crate::young::Gear::Hands.pile(), None), thing);
    pile.into_values().chain(glow).collect()
}

fn thing(item: Item) -> Sized {
    match item {
        Item::Pot(k) => Sized::new(pot(k), None),
        Item::Seeds(s) => Sized::new(grown(s), None),
        Item::Soil(e) => Sized::new(upright(super::stores::bag(e)), None),
        Item::Can(k) => Sized::new(k.pile(), None),
        Item::Food(f) => Sized::new(f.pile(), None),
        Item::Cure(c) => Sized::new(c.pile(), None),
        Item::Gear(g) => Sized::new(g.pile(), None),
        Item::Cutting(s) => Sized::new(crate::young::looks::cutting(s), None),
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

fn parts(commands: &mut Commands, meshes: &mut Assets<Mesh>, kit: &Kit, root: Entity, thing: Sized) {
    super::shadowless(commands, meshes, kit, root, thing.pile);
    if let Some(shape) = thing.glow {
        commands.spawn((Mesh3d(meshes.add(mesh(shape))), MeshMaterial3d(kit.grow.clone()), Transform::default(), NotShadowCaster, ChildOf(root)));
    }
}

/// Everything, once and for all; it is only shown and hidden.
pub fn make(commands: &mut Commands, meshes: &mut Assets<Mesh>, kit: &Kit, eye: Entity) {
    let mut ground = Shape::default();
    ground.block(Vec3::new(-0.5, -0.5, -0.0001), Vec3::new(0.5, 0.5, 0.0), Vec3::ONE, 0.0, false);
    commands.spawn((Behind, Mesh3d(meshes.add(mesh(ground))), MeshMaterial3d(kit.ground.clone()), Transform::default(), Visibility::Hidden, NotShadowCaster, ChildOf(eye)));
    for item in Item::all() {
        let e = commands.spawn((InBook(item), Transform::default(), Visibility::Hidden, ChildOf(eye))).id();
        parts(commands, meshes, kit, e, thing(item));
        commands.spawn((PointLight { color: Color::srgb(1.0, 0.95, 0.88), intensity: GLEAM, range: 0.8, radius: 0.03, shadow_maps_enabled: false, ..default() }, Transform::from_xyz(0.6, 1.2, 1.9), ChildOf(e)));
    }
}

/// The house that a page offers, small. It is built when its page opens, and gone when it closes.
#[allow(clippy::too_many_arguments)]
pub fn model(mut commands: Commands, game: Res<Game>, home: Res<Home>, kit: Res<Kit>, mut meshes: ResMut<Assets<Mesh>>, eye: Single<Entity, With<super::Eye>>, old: Query<(Entity, &Model)>) {
    let wanted = game.reads().and_then(|b| b.shows_home(&game.play, &game.cart));
    for (e, _) in old.iter().filter(|(_, m)| wanted != Some(m.0)) {
        commands.entity(e).despawn();
    }
    let Some(site) = wanted.filter(|w| old.iter().all(|(_, m)| m.0 != *w)) else { return };
    let root = commands.spawn((Model(site), Transform::default(), Visibility::Hidden, ChildOf(*eye))).id();
    let [w, n, e, s] = site.roofed().iter().fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]);
    let middle = Vec3::new((w + e) * 0.5, HIGH * 0.85, (n + s) * 0.5);
    let by = 1.0 / (e - w);
    for part in super::walls(site, &home, &kit, &mut meshes) {
        commands.spawn((part, Transform::from_translation(-middle * by).with_scale(Vec3::splat(by)), NotShadowCaster, NotShadowReceiver, ChildOf(root)));
    }
    commands.spawn((PointLight { color: Color::srgb(1.0, 0.95, 0.88), intensity: GLEAM, range: 0.8, radius: 0.03, shadow_maps_enabled: false, ..default() }, Transform::from_xyz(0.6, 1.2, 1.9), ChildOf(root)));
}

/// What the open book is about, in the window it leaves for it.
pub fn show(
    time: Res<Time>,
    game: Res<Game>,
    windows: Query<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    mut all: Query<(&InBook, &mut Transform, &mut Visibility), Without<Behind>>,
    mut models: Query<(&Model, &mut Transform, &mut Visibility), (Without<Behind>, Without<InBook>)>,
    mut behind: Query<(&mut Transform, &mut Visibility), With<Behind>>,
) {
    let book = game.reads();
    let shown = book.and_then(|b| b.shows(&game.play, &game.cart));
    let Ok(window) = windows.single() else { return };
    // So near that nothing comes between; and from the pixels of the page to metres there.
    let per = (game.view.to_radians() * 0.5).tan() * BEFORE * 2.0 * scale.0 / window.height().max(1.0);
    let middle = Vec3::new(PICTURE.min.x + PICTURE.max.x, -PICTURE.min.y - PICTURE.max.y, 0.0) * 0.5 * per;
    for (mut place, mut seen) in &mut behind {
        seen.set_if_neq(super::visible(book.is_some()));
        // Further away it has to be larger, to be as large.
        const BACK: f32 = BEHIND / BEFORE;
        *place = Transform::from_translation((middle - Vec3::Z * BEFORE) * BACK).with_scale((PICTURE.size() * per * BACK).extend(1.0));
    }
    let home = book.and_then(|b| b.shows_home(&game.play, &game.cart));
    for (of, mut place, mut seen) in &mut models {
        let mine = home == Some(of.0);
        seen.set_if_neq(super::visible(mine));
        if mine {
            // Wider than it is high, and seen a little from above.
            const LARGER: f32 = 1.6;
            *place = Transform::from_translation(middle - Vec3::Z * BEFORE).with_rotation(Quat::from_rotation_x(0.42) * Quat::from_rotation_y(time.elapsed_secs() * TURNS * 0.25)).with_scale(Vec3::splat(IN_BOOK * LARGER * per));
        }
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
