//! The workbench in 3D: a cutting mat in the bedroom, the machine on it, the part in hand as a
//! ghost, and the wires, ropes and belts strung between parts.

use crate::{
    art,
    bench::{MAT, Tool},
    game::Game,
    scene::{self, Bench, Kit, Stage},
    shapes::Shape,
};
use bevy::{light::NotShadowCaster, platform::collections::HashMap, prelude::*};
use oz_brick::{
    build::{Build, Part, Source},
    level::{Block, Ground, Level, Place},
    part::{Family, Rim},
};

/// Rebuilt whenever the machine changes.
#[derive(Component)]
pub struct Model;
/// The part in hand, and what is lit up.
#[derive(Component)]
pub struct Ghost;
/// Sinks to make way for wheels.
#[derive(Component)]
pub struct Mat;

/// The lines on it.
#[derive(Component)]
pub struct Lines;

#[derive(Resource, Default)]
pub struct Tints {
    good: Handle<StandardMaterial>,
    bad: Handle<StandardMaterial>,
    chosen: Handle<StandardMaterial>,
    under: Handle<StandardMaterial>,
    mirror: Handle<StandardMaterial>,
    stickers: HashMap<u8, Handle<StandardMaterial>>,
    card: Option<Handle<Mesh>>,
}

/// One colour for each channel, the same everywhere they are shown.
pub const CHANNEL: [[u8; 3]; 8] = [[230, 57, 48], [48, 122, 214], [44, 160, 80], [240, 150, 30], [150, 84, 200], [30, 170, 180], [226, 90, 160], [120, 126, 136]];

/// The room the bench stands in, as a level nobody drives on.
fn room() -> Level {
    let mut l = Level::new("Workbench", Place::Bedroom, "", "");
    let oak = 0xb98552;
    let mut slab = |lo: Vec3, hi: Vec3| l.blocks.push(Block::span(lo, hi, Ground::Wood, oak));
    slab(vec3(-46.0, -2.8, -20.0), vec3(46.0, -1.2, 20.0));
    for x in [-42.0, 42.0] { for z in [-17.0, 17.0] { slab(vec3(x - 1.5, -46.0, z - 1.5), vec3(x + 1.5, -2.8, z + 1.5)) } }
    l
}

pub fn set(commands: &mut Commands, kit: &mut Kit, b: &mut Bench, tints: &mut Tints) {
    let level = room();
    scene::stage(commands, kit, b, &level, 5);
    let glass = |b: &mut Bench, c: Color, glow: f32| b.materials.add(StandardMaterial { base_color: c, emissive: c.to_linear() * glow, alpha_mode: AlphaMode::Blend, perceptual_roughness: 0.4, ..default() });
    tints.good = glass(b, Color::srgba(0.25, 0.95, 0.45, 0.55), 0.5);
    tints.bad = glass(b, Color::srgba(1.0, 0.18, 0.12, 0.55), 0.5);
    tints.chosen = glass(b, Color::srgba(1.0, 0.82, 0.15, 0.45), 0.9);
    tints.under = glass(b, Color::srgba(1.0, 1.0, 1.0, 0.22), 0.35);
    tints.mirror = b.materials.add(StandardMaterial { base_color: Color::srgba(0.55, 0.85, 1.0, 0.13), alpha_mode: AlphaMode::Blend, unlit: true, cull_mode: None, double_sided: true, ..default() });
    // The mat: dark green, a line every stud and a stronger one every four, and an arrow for "forward".
    let root = commands.spawn((Stage, Mat, Transform::default(), Visibility::default())).id();
    let half = MAT.as_vec3() + 0.5;
    let mut piece = |shape: Shape, ground: Ground, colour: u32| -> Entity { commands.spawn((Mesh3d(b.meshes.add(shape.textured_mesh())), MeshMaterial3d(kit.surface(b, ground, colour, 0.0)), NotShadowCaster, ChildOf(root))).id() };
    let mut s = Shape::new();
    s.at(Transform::from_xyz(0.0, -0.85, 0.0)).block(vec3(half.x * 2.0 + 2.0, 0.7, half.z * 2.0 + 2.0), 0.15);
    piece(s, Ground::Rubber, 0x2f6e58);
    let (mut fine, mut bold) = (Shape::new(), Shape::new());
    let mut line = |at: Vec3, size: Vec3, strong: bool| { (if strong { &mut bold } else { &mut fine }).at(Transform::from_translation(at)).block(size, 0.002); };
    for x in -MAT.x..=MAT.x + 1 { line(vec3(x as f32 - 0.5, -0.5, 0.0), vec3(0.05, 0.015, half.z * 2.0), x.rem_euclid(4) == 0) }
    for z in -MAT.z..=MAT.z + 1 { line(vec3(0.0, -0.5, z as f32 - 0.5), vec3(half.x * 2.0, 0.015, 0.05), z.rem_euclid(4) == 0) }
    let grid = [piece(fine, Ground::Paper, 0x3f8069), piece(bold, Ground::Paper, 0x7ab39b)];
    let mut arrow = Shape::new();
    for (at, size, turn) in [(vec3(20.0, 0.0, 0.0), vec3(5.0, 0.02, 0.5), 0.0), (vec3(21.7, 0.0, 0.75), vec3(2.6, 0.02, 0.5), 0.7), (vec3(21.7, 0.0, -0.75), vec3(2.6, 0.02, 0.5), -0.7)] {
        arrow.at(Transform::from_translation(at - Vec3::Y * 0.485).with_rotation(Quat::from_rotation_y(turn))).block(size, 0.002);
    }
    piece(arrow, Ground::Paper, 0xf2d23c);
    for e in grid { commands.entity(e).insert(Lines); }
}

fn seat(p: &Part) -> Transform {
    Transform::from_translation(p.at.as_vec3()).with_rotation(p.orient().quat())
}

/// A string of short round pieces.
fn cord(s: &mut Shape, points: &[Vec3], r: f32) {
    for w in points.windows(2) {
        let (a, b) = (w[0], w[1]);
        if a.distance(b) < 0.01 { continue }
        s.at(Transform::from_translation((a + b) * 0.5).with_rotation(Quat::from_rotation_arc(Vec3::X, (b - a).normalize()))).disc(r, a.distance(b) + r);
    }
}

fn sagging(a: Vec3, b: Vec3, lift: f32) -> Vec<Vec3> {
    (0..=12).map(|i| { let t = i as f32 / 12.0; a.lerp(b, t) + Vec3::Y * lift * 4.0 * t * (1.0 - t) }).collect()
}

fn paint(c: [u8; 3]) -> u32 {
    (c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32
}

/// Everything that is tied between parts: (what of, colour, glow, shape).
fn strings(build: &Build, wires: bool) -> Vec<(Ground, u32, f32, Shape)> {
    let mut out = Vec::new();
    let brain = build.receiver().map(|p| p.centre() + Vec3::Y * 0.5);
    if wires {
        for w in &build.wires {
            let Some(to) = build.get(w.to) else { continue };
            let (from, colour) = match w.from {
                Source::Channel(c) => (brain, paint(CHANNEL[c as usize % 8])),
                Source::Part(p) => (build.get(p).map(|p| p.centre() + Vec3::Y * 0.4), 0xf6f6f0),
            };
            let Some(from) = from else { continue };
            // Two channels on one motor run side by side.
            let side = match w.from { Source::Channel(c) => (c as f32 - 1.0) * 0.22, Source::Part(_) => 0.4 };
            let end = to.centre() + vec3(side, 0.45, 0.0);
            let mut s = Shape::new();
            cord(&mut s, &sagging(from + vec3(side, 0.0, 0.0), end, 0.8 + from.distance(end) * 0.12), 0.09);
            s.at(Transform::from_translation(end)).ball(0.2);
            out.push((Ground::Plastic, colour, 0.35, s));
        }
    }
    for r in &build.ropes {
        let eye = |id| build.get(id).and_then(|p| Some(p.point(p.def().tie?)));
        let (Some(a), Some(b)) = (eye(r.a), eye(r.b)) else { continue };
        let mut s = Shape::new();
        cord(&mut s, &sagging(a, b, -0.1 - r.slack * 0.3), 0.1);
        out.push((Ground::Fabric, if r.kind == oz_brick::build::RopeKind::Bungee { 0xe0563c } else { 0xe8d9b0 }, 0.0, s));
    }
    for t in &build.belts {
        let (Some(a), Some(b)) = (build.get(t.a), build.get(t.b)) else { continue };
        let r = |p: &Part| match p.def().rim { Some(Rim::Pulley(r) | Rim::Gear(r)) => r, _ => 0.5 };
        let (pa, pb) = (a.at.as_vec3(), b.at.as_vec3());
        let up = a.orient().applyf(Vec3::X).cross((pb - pa).normalize_or_zero());
        let mut s = Shape::new();
        for side in [1.0, -1.0] { cord(&mut s, &[pa + up * r(a) * side, pb + up * r(b) * side], 0.12) }
        out.push((Ground::Rubber, 0x2a2c30, 0.0, s));
    }
    out
}

/// Stickers on a part, as children of `parent` in the frame `at`.
pub fn stickers(commands: &mut Commands, b: &mut Bench, tints: &mut Tints, part: &Part, half: crate::scene::Half, at: Transform, parent: Entity) {
    let card = tints.card.get_or_insert_with(|| b.meshes.add(Rectangle::new(0.86, 0.86))).clone();
    for s in &part.stickers {
        let look = tints.stickers.entry(s.picture).or_insert_with(|| {
            let image = b.images.add(art::sticker(s.picture));
            b.materials.add(StandardMaterial { base_color_texture: Some(image), alpha_mode: AlphaMode::Mask(0.5), perceptual_roughness: 0.35, ..default() })
        }).clone();
        let out = s.dir.as_vec3();
        let up = if s.dir.y == 0 { Vec3::Y } else { Vec3::X };
        let turn = Quat::from_mat3(&Mat3::from_cols(up.cross(out), up, out)) * Quat::from_rotation_z(s.turn as f32 * std::f32::consts::FRAC_PI_2);
        commands.spawn((Mesh3d(card.clone()), MeshMaterial3d(look), at * Transform::from_translation(s.cell.as_vec3() + out * 0.505).with_rotation(turn), NotShadowCaster, half, ChildOf(parent)));
    }
}

/// What the scene last showed.
#[derive(Default)]
pub struct Shown {
    build: u64,
    wires: bool,
    balance: bool,
    ghost: String,
    /// How far the room has been let down.
    level: f32,
}

#[allow(clippy::too_many_arguments)]
pub fn draw(
    mut commands: Commands, game: Res<Game>, mut kit: ResMut<Kit>, mut tints: ResMut<Tints>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>, mut images: ResMut<Assets<Image>>,
    models: Query<Entity, With<Model>>, ghosts: Query<Entity, With<Ghost>>, mut mat: Query<&mut Transform, With<Mat>>, mut was: Local<Shown>, fresh: Query<(), Added<Mat>>, mut lines: Query<&mut Visibility, With<Lines>>,
    mut room: Query<&mut Transform, (With<Stage>, Without<ChildOf>, Without<Mat>, Without<Model>, Without<Ghost>)>,
) {
    if mat.is_empty() { return }
    let bench = &game.bench;
    for mut v in &mut lines { v.set_if_neq(if game.settings.grid { Visibility::Inherited } else { Visibility::Hidden }); }
    let mut b = Bench { meshes: &mut meshes, materials: &mut materials, images: &mut images };
    let wires = game.settings.wires_always || matches!(bench.tool, Tool::Wire | Tool::Select);
    if !fresh.is_empty() { *was = Shown::default() }
    let balance = game.settings.balance;
    if (was.build, was.wires, was.balance) != (bench.version, wires, balance) || models.is_empty() {
        (was.build, was.wires, was.balance) = (bench.version, wires, balance);
        for e in &models { commands.entity(e).despawn() }
        let root = commands.spawn((Model, Stage, Transform::default(), Visibility::default())).id();
        for p in &bench.build.parts {
            for node in 0..p.def().nodes {
                for (s, mesh) in kit.part(&mut b, p.kind, node) {
                    let look = kit.skin(&mut b, s, p.colour, p.material, p.finish);
                    commands.spawn((Mesh3d(mesh), MeshMaterial3d(look), seat(p), ChildOf(root)));
                }
            }
            stickers(&mut commands, &mut b, &mut tints, p, crate::scene::Half(usize::MAX, 0, 0), seat(p), root);
        }
        if balance && bench.build.parts.len() > 1 {
            // Where the weight is: a plumb line through it down to a target on the mat.
            let (at, low) = (bench.build.balance(), bench.level() as f32 - 0.47);
            let top = bench.build.bounds().map_or(at.y, |(_, hi)| hi.y as f32) + 1.6;
            let mut s = Shape::new();
            s.at(Transform::from_translation(vec3(at.x, (top + low) * 0.5, at.z)).with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))).disc(0.035, top - low);
            s.at(Transform::from_translation(vec3(at.x, top, at.z))).ball(0.22);
            for r in [0.75, 0.4] { s.at(Transform::from_translation(vec3(at.x, low + 0.02 - r * 0.02, at.z)).with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))).disc(r, 0.02); }
            commands.spawn((Mesh3d(b.meshes.add(s.mesh())), MeshMaterial3d(kit.surface(&mut b, Ground::Plastic, 0xffd21f, 0.5)), NotShadowCaster, ChildOf(root)));
        }
        for (g, c, glow, s) in strings(&bench.build, wires) {
            if s.is_empty() { continue }
            commands.spawn((Mesh3d(b.meshes.add(if glow > 0.0 { s.mesh() } else { s.textured_mesh() })), MeshMaterial3d(kit.surface(&mut b, g, c, glow)), ChildOf(root)));
        }
    }
    // Wheels that reach below the frame push the mat down, and the desk with it.
    let level = bench.level() as f32;
    for mut m in &mut mat { m.translation.y = level }
    if was.level != level {
        for mut t in &mut room { t.translation.y += level - was.level }
        was.level = level;
    }
    // Ghosts and highlights.
    let hover = bench.hover.and_then(|h| h.part).filter(|_| bench.tool != Tool::Build && bench.hand.is_none());
    let key = format!("{} {:?} {:?} {:?} {:?} {hover:?}", bench.version, bench.planes, bench.ghost.iter().map(|(p, ok)| (p.kind, p.at, p.rot, *ok)).collect::<Vec<_>>(), bench.selected, bench.first);
    if key == was.ghost { return }
    was.ghost = key;
    for e in &ghosts { commands.entity(e).despawn() }
    let low = bench.level() as f32 - 0.48;
    let high = bench.build.bounds().map_or(3.0, |(_, hi)| hi.y as f32 + 3.0);
    let long = bench.build.bounds().map_or(vec3(14.0, 0.0, 12.0), |(lo, hi)| (hi - lo).as_vec3() + 9.0).min(MAT.as_vec3() * 2.0);
    let middle = bench.build.bounds().map_or(Vec3::ZERO, |(lo, hi)| (lo + hi).as_vec3() * 0.5);
    for (at, across, line_at, line_long) in [
        bench.planes[2].map(|m| (vec3(middle.x, 0.0, m as f32 * 0.5), false, vec3(0.0, 0.0, m as f32 * 0.5), MAT.x)),
        bench.planes[0].map(|e| (vec3(e as f32 * 0.5, 0.0, middle.z), true, vec3(e as f32 * 0.5, 0.0, 0.0), MAT.z)),
    ].into_iter().flatten() {
        // Where the two halves meet: a line on the mat and a pane of glass above it.
        let turn = Quat::from_rotation_y(if across { std::f32::consts::FRAC_PI_2 } else { 0.0 });
        let wide = if across { long.z } else { long.x };
        commands.spawn((Ghost, Stage, Mesh3d(b.meshes.add(Rectangle::new(wide, high - low))), MeshMaterial3d(tints.mirror.clone()), Transform::from_translation(at + Vec3::Y * (low + high) * 0.5).with_rotation(turn), NotShadowCaster));
        let mut line = Shape::new();
        line.at(Transform::from_translation(line_at + Vec3::Y * low).with_rotation(turn)).block(vec3(line_long as f32 * 2.0 + 1.0, 0.02, 0.22), 0.002);
        let look = kit.surface(&mut b, Ground::Paper, 0xffcc1f, 0.6);
        commands.spawn((Ghost, Stage, Mesh3d(b.meshes.add(line.mesh())), MeshMaterial3d(look), NotShadowCaster));
    }
    let mut wash = |p: &Part, look: &Handle<StandardMaterial>, grow: f32| {
        // Grown about its middle, so it wraps the part instead of fighting with it.
        let c = p.centre();
        let mut at = seat(p);
        at.translation = c + (at.translation - c) * grow;
        at.scale = Vec3::splat(grow);
        for node in 0..p.def().nodes {
            for (_, mesh) in kit.part(&mut b, p.kind, node) {
                commands.spawn((Ghost, Stage, Mesh3d(mesh), MeshMaterial3d(look.clone()), at, NotShadowCaster));
            }
        }
    };
    for (p, ok) in &bench.ghost { wash(p, if *ok { &tints.good } else { &tints.bad }, 1.0) }
    for id in bench.selected.iter().chain(&bench.first) { if let Some(p) = bench.build.get(*id) { wash(p, &tints.chosen, 1.05) } }
    if let Some(p) = hover.filter(|h| !bench.selected.contains(h)).and_then(|h| bench.build.get(h)) { wash(p, &tints.under, 1.04) }
}

/// Families get a picture of their best-known part.
pub fn emblem(f: Family) -> &'static str {
    match f {
        Family::Beams => "beam4", Family::Plates => "brick22", Family::Wheels => "wheel_m", Family::Drive => "gear24", Family::Motors => "motor",
        Family::Joints => "shock", Family::Ropes => "winch", Family::Control => "receiver", Family::Weights => "wing", Family::Show => "duck", Family::Weapons => "saw_l", Family::Armour => "shield",
    }
}

