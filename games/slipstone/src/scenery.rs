//! What stands around the course: floating islands, a city, ice, smokestacks, asteroids. And
//! the decorations a level can place itself.

use crate::{
    geometry::Patch,
    level::{Kind, Piece, Skin, TINTS},
    look::{self, fbm, look},
    physics::Course,
    stage::{Alive, Builder, put, size},
};
use bevy::{light::NotShadowCaster, prelude::*, render::mesh::VertexAttributeValues};
use oz_core::rng::Rng;
use std::f32::consts::{FRAC_PI_2, TAU};

/// Names of the decoration styles, in order.
pub const STYLES: [&str; 10] = ["TREE", "PINE", "ROCK", "CRYSTAL", "PILLAR", "FLAG", "MUSHROOM", "ARROW SIGN", "TOWER", "PLANET"];

/// A ball knocked out of shape, with hard faces.
fn boulder(seed: u32, rough: f32, squash: Vec3, detail: u32) -> Patch {
    let ball = Sphere::new(1.0).mesh().ico(detail).unwrap();
    let mut patch = Patch::new(Skin::Wall);
    if let (Some(VertexAttributeValues::Float32x3(points)), Some(indices)) = (ball.attribute(Mesh::ATTRIBUTE_POSITION), ball.indices()) {
        let at = |i: usize| {
            let p = Vec3::from(points[i]);
            p * squash * (1.0 + rough * (fbm(p * 1.6 + 4.0, seed, 4) - 0.5) * 2.0)
        };
        let indices: Vec<usize> = indices.iter().collect();
        for t in indices.chunks(3) {
            let [a, b, c] = [at(t[0]), at(t[1]), at(t[2])];
            let n = (b - a).cross(c - a).normalize_or(Vec3::Y);
            let first = patch.positions.len() as u32;
            for p in [a, b, c] {
                patch.positions.push(p);
                patch.normals.push(n);
                patch.uvs.push(Vec2::new(p.x + p.y, p.z) * 0.5);
            }
            patch.indices.extend([first, first + 1, first + 2]);
        }
    }
    patch
}

/// Many of one round thing as a single one, without what is buried inside another. `solid` is
/// how far out from its middle it is surely filled.
fn heap(one: &Patch, places: &[Transform], solid: f32) -> Patch {
    let mut out = Patch::new(one.skin);
    let back: Vec<_> = places.iter().map(|t| t.compute_affine().inverse()).collect();
    for (n, at) in places.iter().enumerate() {
        let mut moved: Vec<Option<u32>> = vec![None; one.positions.len()];
        for t in one.indices.chunks_exact(3) {
            let p = [t[0], t[1], t[2]].map(|i| at.transform_point(one.positions[i as usize]));
            if back.iter().enumerate().any(|(m, b)| m != n && p.iter().all(|p| b.transform_point3(*p).length() < solid)) {
                continue;
            }
            for (i, p) in t.iter().zip(p) {
                let i = *i as usize;
                let to = *moved[i].get_or_insert_with(|| {
                    out.positions.push(p);
                    out.normals.push((at.rotation * (one.normals[i] / at.scale)).normalize());
                    out.uvs.push(one.uvs[i]);
                    out.positions.len() as u32 - 1
                });
                out.indices.push(to);
            }
        }
    }
    out
}

/// The leaves of a round tree one metre high.
pub fn crown() -> Patch {
    let ball = Sphere::new(1.0).mesh().ico(2).unwrap();
    let mut one = Patch::new(Skin::Grass);
    if let (Some(VertexAttributeValues::Float32x3(points)), Some(indices)) = (ball.attribute(Mesh::ATTRIBUTE_POSITION), ball.indices()) {
        one.positions = points.iter().map(|p| Vec3::from(*p)).collect();
        one.normals = one.positions.clone();
        one.uvs = vec![Vec2::ZERO; one.positions.len()];
        one.indices = indices.iter().map(|i| i as u32).collect();
    }
    let places = [(0.0, 0.72, 0.0, 0.62), (0.20, 0.58, 0.08, 0.42), (-0.18, 0.60, 0.12, 0.40), (0.02, 0.56, -0.2, 0.42)].map(|(x, y, z, k)| put(x, y, z) * size(k * 0.5, k * 0.45, k * 0.5));
    heap(&one, &places, 0.94)
}

/// A floating island: turf on top, rock hanging below.
fn island(seed: u32) -> [Patch; 2] {
    const N: usize = 28;
    let edge = |i: usize| {
        let a = (i % N) as f32 / N as f32 * TAU;
        let d = Vec3::new(a.cos(), 0.0, a.sin());
        d * (0.78 + 0.44 * fbm(d * 1.7 + 3.0, seed, 3))
    };
    let mut top = Patch::new(Skin::Accent);
    let mut under = Patch::new(Skin::Wall);
    let tri = |patch: &mut Patch, a: Vec3, b: Vec3, c: Vec3| {
        let n = (b - a).cross(c - a).normalize_or(Vec3::Y);
        let first = patch.positions.len() as u32;
        for p in [a, b, c] {
            patch.positions.push(p);
            patch.normals.push(n);
            patch.uvs.push(Vec2::new(p.x + p.y * 0.7, p.z) * 4.0);
        }
        patch.indices.extend([first, first + 1, first + 2]);
    };
    let hill = |p: Vec3, k: f32| p * k + Vec3::Y * (0.16 * (1.0 - k * k) + 0.05 * fbm(p * k * 4.0, seed + 9, 3));
    for i in 0..N {
        let (a, b) = (edge(i), edge(i + 1));
        for (k0, k1) in [(0.0, 0.45), (0.45, 0.8), (0.8, 1.0)] {
            let [p, q, r, s] = [hill(a, k0), hill(b, k0), hill(b, k1), hill(a, k1)];
            tri(&mut top, p, r, s);
            if k0 > 0.0 {
                tri(&mut top, p, q, r);
            }
        }
        // A lip of turf, then rock narrowing to a jagged point.
        let lip = |p: Vec3| hill(p, 1.0) - Vec3::Y * 0.05 + p * 0.02;
        tri(&mut top, hill(a, 1.0), lip(b), lip(a));
        tri(&mut top, hill(a, 1.0), hill(b, 1.0), lip(b));
        let depth = |p: Vec3, k: f32, y: f32| p * k * (0.8 + 0.45 * fbm(p * 5.0 + y * 3.0, seed + 5, 3)) - Vec3::Y * (y * (0.7 + 0.6 * fbm(p * 3.0, seed + 6, 2)));
        let rings = [lip(a), depth(a, 0.92, 0.22), depth(a, 0.62, 0.55), depth(a, 0.28, 1.0), Vec3::new(0.0, -1.35, 0.0)];
        let other = [lip(b), depth(b, 0.92, 0.22), depth(b, 0.62, 0.55), depth(b, 0.28, 1.0), Vec3::new(0.0, -1.35, 0.0)];
        for j in 0..4 {
            tri(&mut under, rings[j], other[j], other[j + 1]);
            if j < 3 {
                tri(&mut under, rings[j], other[j + 1], rings[j + 1]);
            }
        }
    }
    [top, under]
}

/// Lit windows of a dark building.
fn windows(seed: u32) -> [Image; 2] {
    use bevy::render::render_resource::TextureFormat;
    const N: usize = 128;
    let (mut wall, mut glow) = (Vec::new(), Vec::new());
    for y in 0..N {
        for x in 0..N {
            let (cx, cy) = (x / 8, y / 8);
            let inside = (2..7).contains(&(x % 8)) && (2..6).contains(&(y % 8));
            let n = look::noise(Vec3::new(cx as f32 + 0.5, cy as f32 + 0.5, 0.5) * 7.3, seed);
            let floor = look::noise(Vec3::new(0.5, cy as f32 * 3.1 + 0.5, 0.5), seed + 1);
            let on = inside && n > 0.62 - floor * 0.2;
            let c = match (n * 97.0) as i32 % 5 {
                0 => [90, 200, 255],
                1 => [255, 120, 220],
                _ => [255, 190, 110],
            };
            let k = 0.35 + 0.65 * (n * 31.0).fract();
            glow.extend(if on { [(c[0] as f32 * k) as u8, (c[1] as f32 * k) as u8, (c[2] as f32 * k) as u8, 255] } else { [0, 0, 0, 255] });
            wall.extend(if inside { [20, 24, 36, 255] } else { [44, 46, 62, 255] });
        }
    }
    [look::with_mips(wall, N, TextureFormat::Rgba8UnormSrgb), look::with_mips(glow, N, TextureFormat::Rgba8UnormSrgb)]
}

// ---- What stands where --------------------------------------------------------------------

/// The big things around a course. Solid, all but the farthest: whoever reaches one may use it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Form {
    Island(usize),
    Tower(Vec3),
    Berg(usize),
    Drift(usize),
    Spike,
    Crag(usize),
    Chimney,
    Asteroid(usize),
}

#[derive(Clone, Copy, Debug)]
pub struct Thing {
    pub form: Form,
    pub at: Transform,
    /// Too far for any marble, so it may turn.
    pub far: bool,
}

/// Its surface at size one, for drawing and for rolling on alike.
fn form(form: Form) -> Vec<Patch> {
    match form {
        Form::Island(i) => island(i as u32 * 13 + 1).into(),
        Form::Tower(size) => {
            let mut p = Patch::new(Skin::Wall);
            p.cuboid(Vec3::ZERO, size * 0.5);
            p.uvs.iter_mut().for_each(|uv| *uv *= 0.16);
            vec![p]
        }
        Form::Berg(i) | Form::Drift(i) => vec![boulder(i as u32 * 5 + 40, 0.55, Vec3::ONE, 3)],
        Form::Spike => {
            let mut p = Patch::new(Skin::Wall);
            let round = |i: usize| (i as f32 / 10.0 * TAU).sin_cos();
            for i in 0..10 {
                let ((s, c), (t, d)) = (round(i), round(i + 1));
                let [a, b, top] = [Vec3::new(c, -1.0, s) * 0.5, Vec3::new(d, -1.0, t) * 0.5, Vec3::Y * 0.5];
                let first = p.positions.len() as u32;
                let n = (top - a).cross(b - a).normalize();
                for v in [a, top, b] {
                    p.positions.push(v);
                    p.normals.push(n);
                    p.uvs.push(Vec2::ZERO);
                }
                p.indices.extend([first, first + 1, first + 2]);
            }
            vec![p]
        }
        Form::Crag(i) => vec![boulder(i as u32 * 5 + 60, 0.7, Vec3::ONE, 3)],
        Form::Chimney => {
            let mut p = Patch::new(Skin::Wall);
            crate::geometry::round(&mut p, &[(1.0, -0.5, Vec2::X), (1.0, 0.5, Vec2::X)], Some(0.5));
            vec![p]
        }
        Form::Asteroid(i) => vec![boulder(i as u32 * 5 + 80, 0.6, Vec3::new(1.0, 0.75, 0.85), 4)],
    }
}

/// Always the same for the same course, so everyone racing on it bumps into the same things.
pub fn things(course: &Course, clear: bool) -> Vec<Thing> {
    let world = course.level.world;
    let (floor, mid, reach) = (course.floor, course.centre.y, course.reach.clamp(25.0, 160.0));
    let mut s = Scatter::new(world as u64 * 77 + 5, course, clear);
    let mut out = Vec::new();
    let turned = |s: &mut Scatter| Quat::from_rotation_y(s.rng.range(0.0, TAU));
    match world {
        0 => {
            for i in 0..34 {
                let far = i % 3 == 0;
                let r = s.rng.range(4.0, 13.0) * if far { 2.4 } else { 1.0 };
                let Some(at) = s.spot(reach * 0.2, reach + if far { 210.0 } else { 80.0 }, r * 1.2 + 6.0) else { continue };
                let at = at.with_y(mid + s.rng.range(-26.0, 14.0));
                out.push(Thing { form: Form::Island(i % 4), at: Transform::from_translation(at).with_rotation(turned(&mut s)).with_scale(Vec3::new(r, r * 0.9, r)), far });
            }
        }
        1 => {
            for i in 0..150 {
                let far = i % 3 > 0;
                let (w, d) = (s.rng.range(8.0, 20.0), s.rng.range(8.0, 20.0));
                let Some(at) = s.spot(reach * 0.4, reach + if far { 300.0 } else { 110.0 }, w.max(d) * 0.75 + 8.0) else { continue };
                let h = (mid - floor + 10.0) + s.rng.range(-14.0, 26.0) + if far { s.rng.range(0.0, 55.0) } else { 0.0 };
                out.push(Thing { form: Form::Tower(Vec3::new(w, h, d)), at: Transform::from_translation(at.with_y(floor - 10.0 + h * 0.5)), far });
            }
        }
        2 => {
            for i in 0..44 {
                let far = i % 2 == 0;
                let r = s.rng.range(4.0, 10.0) * if far { 2.6 } else { 1.0 };
                let Some(at) = s.spot(reach * 0.4, reach + if far { 230.0 } else { 70.0 }, r * 1.7 + 6.0) else { continue };
                let h = (mid - floor) + s.rng.range(4.0, 26.0) + if far { 28.0 } else { 0.0 };
                let round = turned(&mut s) * Quat::from_rotation_z(s.rng.range(-0.12, 0.12));
                out.push(Thing { form: Form::Berg(i % 4), at: Transform::from_translation(at.with_y(floor - 14.0)).with_rotation(round).with_scale(Vec3::new(r, h + 14.0, r)), far });
                out.push(Thing { form: Form::Drift((i + 1) % 4), at: Transform::from_translation(at.with_y(floor - 12.0)).with_rotation(round).with_scale(Vec3::new(r * 1.7, 9.0, r * 1.7)), far });
                if !far {
                    for _ in 0..3 {
                        let lean = turned(&mut s) * Quat::from_rotation_z(s.rng.range(0.15, 0.5));
                        out.push(Thing { form: Form::Spike, at: Transform::from_translation(at.with_y(floor - 5.0)).with_rotation(lean) * put(0.0, h * 0.3, 0.0) * size(r * 0.7, h * 0.7, r * 0.7), far });
                    }
                }
            }
        }
        3 => {
            for i in 0..34 {
                let r = s.rng.range(5.0, 16.0);
                let Some(at) = s.spot(reach * 0.4, reach + 170.0, r * 1.2 + 6.0) else { continue };
                let h = s.rng.range(10.0, 34.0);
                out.push(Thing { form: Form::Crag(i % 4), at: Transform::from_translation(at.with_y(floor - 14.0)).with_rotation(turned(&mut s)).with_scale(Vec3::new(r, h, r)), far: false });
            }
            for _ in 0..26 {
                let r = s.rng.range(2.0, 5.0);
                let Some(at) = s.spot(reach * 0.4, reach + 120.0, r + 7.0) else { continue };
                let h = (mid - floor) + s.rng.range(10.0, 40.0);
                out.push(Thing { form: Form::Chimney, at: Transform::from_translation(at.with_y(floor - 12.0 + h * 0.5)).with_scale(Vec3::new(r, h, r)), far: false });
            }
        }
        _ => {
            for i in 0..80 {
                let r = s.rng.range(1.2, 7.0) * if i % 4 == 0 { 2.5 } else { 1.0 };
                let Some(at) = s.spot(reach * 0.2, reach + 230.0, r * 1.3 + 6.0) else { continue };
                let at = at.with_y(mid + s.rng.range(-50.0, 50.0));
                let far = at.distance(course.centre) > course.reach + 70.0;
                out.push(Thing { form: Form::Asteroid(i % 5), at: Transform::from_translation(at).with_rotation(turned(&mut s)).with_scale(Vec3::splat(r)), far });
            }
        }
    }
    out
}

/// One of the things, in triangles where it stands.
pub struct Lump {
    pub low: Vec3,
    pub high: Vec3,
    /// Corners, the way out, what it is like to roll on.
    pub tris: Vec<([Vec3; 3], Vec3, Skin)>,
}

pub fn lumps(course: &Course) -> Vec<Lump> {
    let mut forms: Vec<(Form, Vec<Patch>)> = Vec::new();
    let near = course.reach + 130.0;
    things(course, false)
        .into_iter()
        .filter(|t| t.at.translation.xz().distance(course.centre.xz()) - t.at.scale.max_element() < near)
        .filter(|t| !(t.far && matches!(t.form, Form::Asteroid(_))))
        .map(|t| {
            if !forms.iter().any(|f| f.0 == t.form) {
                forms.push((t.form, form(t.form)));
            }
            let patches = &forms.iter().find(|f| f.0 == t.form).unwrap().1;
            let (mut low, mut high, mut tris) = (Vec3::INFINITY, Vec3::NEG_INFINITY, Vec::new());
            for (n, patch) in patches.iter().enumerate() {
                let skin = match t.form {
                    Form::Island(_) if n == 0 => Skin::Grass,
                    Form::Tower(_) | Form::Chimney => Skin::Metal,
                    Form::Berg(_) | Form::Spike => Skin::Ice,
                    _ => Skin::Stone,
                };
                for i in patch.indices.chunks_exact(3) {
                    let p = [i[0], i[1], i[2]].map(|i| t.at.transform_point(patch.positions[i as usize]));
                    let face = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
                    if face != Vec3::ZERO {
                        p.iter().for_each(|p| (low, high) = (low.min(*p), high.max(*p)));
                        tris.push((p, face, skin));
                    }
                }
            }
            Lump { low, high, tris }
        })
        .collect()
}

struct Scatter<'a> {
    rng: Rng,
    course: &'a Course,
    /// What the course covers, seen from above.
    taken: Vec<(Vec2, Vec2)>,
    /// Keep well clear, so nothing is in the way of building.
    clear: bool,
}

impl<'a> Scatter<'a> {
    fn new(seed: u64, course: &'a Course, clear: bool) -> Self {
        let taken = course
            .level
            .pieces
            .iter()
            .map(|p| {
                let (c, h) = crate::geometry::bounds(p);
                (c.xz(), h.xz())
            })
            .collect();
        Self { rng: Rng::new(seed), course, taken, clear }
    }

    /// Somewhere at least `gap` metres away from the course (seen from above).
    fn spot(&mut self, near: f32, far: f32, gap: f32) -> Option<Vec3> {
        let (near, far, gap) = if self.clear { (near + 95.0, far + 110.0, gap + 70.0) } else { (near, far, gap) };
        for _ in 0..12 {
            let (a, r) = (self.rng.range(0.0, TAU), self.rng.range(near, far));
            let at = self.course.centre + Vec3::new(a.cos() * r, 0.0, a.sin() * r);
            if self.taken.iter().all(|(c, h)| ((at.xz() - c).abs() - h).max(Vec2::ZERO).length() > gap) {
                return Some(at);
            }
        }
        None
    }
}

pub fn backdrop(b: &mut Builder, course: &Course, clear: bool) {
    let world = course.level.world;
    let l = look(world);
    let (floor, mid, reach) = (course.floor, course.centre.y, course.reach.clamp(25.0, 160.0));
    // (What is only to look at has its own luck, so it can change without moving what is solid.)
    let mut s = Scatter::new(world as u64 * 31 + 9, course, clear);
    let all = things(course, clear);
    let mut made: Vec<(Form, Vec<Handle<Mesh>>)> = Vec::new();
    let mut shape = |b: &mut Builder, f: Form| {
        if !made.iter().any(|m| m.0 == f) {
            made.push((f, form(f).into_iter().map(|p| b.meshes.add(p.mesh())).collect()));
        }
        made.iter().find(|m| m.0 == f).unwrap().1.clone()
    };
    let (cube, cylinder, ball, cone, torus) = (b.kit.cube.clone(), b.kit.cylinder.clone(), b.kit.ball.clone(), b.kit.cone.clone(), b.kit.torus.clone());
    match world {
        0 => {
            let grass = b.kit.paint(b.materials, Vec3::new(0.16, 0.42, 0.10), 0.0, 0.95);
            let rock = b.kit.paint(b.materials, Vec3::new(0.34, 0.27, 0.22), 0.0, 0.95);
            for t in &all {
                let (at, r, far) = (t.at.translation, t.at.scale.x, t.far);
                let m = shape(b, t.form);
                b.add(&m[0], grass.clone(), t.at);
                b.add(&m[1], rock.clone(), t.at);
                for _ in 0..(r * 0.5) as i32 {
                    let (a, d) = (s.rng.range(0.0, TAU), s.rng.range(0.1, 0.62) * r);
                    let tree = Transform::from_translation(at + Vec3::new(a.cos() * d, r * 0.10, a.sin() * d));
                    let h = s.rng.range(1.6, 3.4) * if far { 2.0 } else { 1.0 };
                    if s.rng.chance(0.5) { round_tree(b, tree, h, s.rng.next_u64() as usize) } else { pine(b, tree, h) }
                }
            }
            // Cloud banks.
            let white = b.kit.cached_public(b.materials, "cloud", || StandardMaterial { base_color: Color::linear_rgb(0.95, 0.97, 1.0), emissive: LinearRgba::rgb(0.16, 0.19, 0.24), perceptual_roughness: 1.0, reflectance: 0.0, ..default() });
            let puff = boulder(5, 0.12, Vec3::ONE, 3);
            for _ in 0..26 {
                let Some(at) = s.spot(reach * 0.3, reach + 240.0, 22.0) else { continue };
                let at = at.with_y(floor - s.rng.range(4.0, 26.0));
                let puffs: Vec<Transform> = (0..6)
                    .map(|_| {
                        let k = s.rng.range(3.5, 9.0);
                        Transform::from_xyz(s.rng.range(-13.0, 13.0), s.rng.range(-1.5, 2.0), s.rng.range(-7.0, 7.0)).with_scale(Vec3::new(k * 1.5, k * 0.62, k))
                    })
                    .collect();
                let bank = b.meshes.add(heap(&puff, &puffs, 0.84).mesh());
                let e = b.add(&bank, white.clone(), Transform::from_translation(at));
                b.commands.entity(e).insert(NotShadowCaster);
            }
        }
        1 => {
            let water = b.kit.cached_public(b.materials, "water", || StandardMaterial { base_color: Color::linear_rgb(0.006, 0.010, 0.022), metallic: 0.4, perceptual_roughness: 0.12, reflectance: 0.9, ..default() });
            let plane = b.kit.plane.clone();
            b.add(&plane, water, Transform::from_translation(course.centre.with_y(floor - 10.0)).with_scale(Vec3::new(2_600.0, 1.0, 2_600.0)));
            let faces: Vec<Handle<StandardMaterial>> = (0..3)
                .map(|i| {
                    let [wall, glow] = windows(i * 7 + 3).map(|m| b.images.add(m));
                    b.materials.add(StandardMaterial { base_color_texture: Some(wall), emissive: LinearRgba::rgb(5.0, 5.0, 5.0), emissive_texture: Some(glow), perceptual_roughness: 0.35, metallic: 0.3, ..default() })
                })
                .collect();
            let neon: Vec<_> = [Vec3::new(0.05, 0.85, 1.0), Vec3::new(1.0, 0.1, 0.6), Vec3::new(0.6, 0.2, 1.0), Vec3::new(1.0, 0.45, 0.05)].into_iter().map(|c| b.glow(c, 9.0)).collect();
            for (i, t) in all.iter().enumerate() {
                let Form::Tower(Vec3 { x: w, y: h, z: d }) = t.form else { continue };
                let (at, base) = (t.at.translation, floor - 10.0);
                let mesh = b.meshes.add(form(t.form).remove(0).mesh());
                b.add(&mesh, faces[i % 3].clone(), t.at);
                let n = neon[s.rng.below(4)].clone();
                match s.rng.below(4) {
                    0 => {
                        for (x, z, sx, sz) in [(0.0, 0.5, 1.0, 0.0), (0.0, -0.5, 1.0, 0.0), (0.5, 0.0, 0.0, 1.0), (-0.5, 0.0, 0.0, 1.0)] {
                            b.add(&cube, n.clone(), Transform::from_translation(at.with_y(base + h - 0.4) + Vec3::new(x * w, 0.0, z * d)).with_scale(Vec3::new(sx * w + 0.25, 0.3, sz * d + 0.25)));
                        }
                    }
                    1 => {
                        // A sign down the corner.
                        b.add(&cube, n, Transform::from_translation(at.with_y(base + h * 0.72) + Vec3::new(w * 0.5, 0.0, d * 0.5)).with_scale(Vec3::new(0.8, h * 0.35, 0.8)));
                    }
                    2 => {
                        b.add(&cylinder, n.clone(), Transform::from_translation(at.with_y(base + h + 4.0)).with_scale(Vec3::new(0.16, 8.0, 0.16)));
                        b.add(&ball, neon[1].clone(), Transform::from_translation(at.with_y(base + h + 8.2)).with_scale(Vec3::splat(0.7)));
                    }
                    _ => {}
                }
            }
            // Traffic between the towers.
            for i in 0..46 {
                let Some(at) = s.spot(reach * 0.5, reach + 180.0, 14.0) else { continue };
                let way = [Vec3::X, Vec3::Z][i % 2] * if s.rng.chance(0.5) { 120.0 } else { -120.0 };
                let holder = b.holder(Transform::from_translation(at.with_y(mid + s.rng.range(-20.0, 8.0)) - way * 0.5));
                let m = neon[if i % 3 == 0 { 3 } else { 0 }].clone();
                let k = s.rng.unit();
                b.within(holder, |b| {
                    let e = b.add(&cube, m, if i % 2 == 0 { size(1.8, 0.12, 0.3) } else { size(0.3, 0.12, 1.8) });
                    b.commands.entity(e).insert((Alive::Drift(k, way), NotShadowCaster));
                });
            }
        }
        2 => {
            let ice = b.kit.cached_public(b.materials, "glacier", || StandardMaterial { base_color: Color::linear_rgb(0.42, 0.66, 0.86), perceptual_roughness: 0.22, reflectance: 0.8, emissive: LinearRgba::rgb(0.01, 0.03, 0.05), ..default() });
            let snow = b.kit.paint(b.materials, Vec3::new(0.86, 0.91, 0.97), 0.0, 0.9);
            for t in &all {
                let m = shape(b, t.form);
                b.add(&m[0], if matches!(t.form, Form::Drift(_)) { snow.clone() } else { ice.clone() }, t.at);
            }
        }
        3 => {
            let rock = b.kit.paint(b.materials, Vec3::new(0.055, 0.045, 0.045), 0.1, 0.85);
            let iron = b.kit.surface(b.materials, 3, Skin::Wall, 0);
            let hot = b.glow(Vec3::new(1.0, 0.28, 0.04), 10.0);
            for (i, t) in all.iter().enumerate() {
                let m = shape(b, t.form);
                if t.form != Form::Chimney {
                    b.add(&m[0], rock.clone(), t.at);
                    continue;
                }
                b.add(&m[0], iron.clone(), t.at);
                let (at, r, h) = (t.at.translation, t.at.scale.x, t.at.scale.y);
                b.add(&torus, hot.clone(), Transform::from_translation(at + Vec3::Y * (h * 0.5 - 0.2)).with_scale(Vec3::new(r, r * 0.8, r)));
                if i % 2 == 0 {
                    let y = h * s.rng.range(0.0, 0.3);
                    b.add(&torus, hot.clone(), Transform::from_translation(at + Vec3::Y * y).with_scale(Vec3::new(r * 1.02, r * 0.4, r * 1.02)));
                }
            }
            for _ in 0..10 {
                let Some(at) = s.spot(0.0, reach + 60.0, 0.0) else { continue };
                b.light(at.with_y(floor - 2.0), Vec3::new(1.0, 0.30, 0.05), 5_000_000.0, 70.0);
            }
        }
        _ => {
            let rock = b.kit.paint(b.materials, Vec3::new(0.13, 0.11, 0.15), 0.1, 0.95);
            let crystal = b.glow(Vec3::new(0.55, 0.25, 1.0), 2.5);
            for (i, t) in all.iter().enumerate() {
                let r = t.at.scale.x;
                let holder = b.holder(Transform { scale: Vec3::ONE, ..t.at });
                if t.far {
                    b.commands.entity(holder).insert(Alive::Turn(Vec3::new(s.rng.range(-1.0, 1.0), 1.0, s.rng.range(-1.0, 1.0)).normalize(), s.rng.range(50.0, 160.0)));
                }
                let mesh = shape(b, t.form).remove(0);
                b.within(holder, |b| {
                    b.add(&mesh, rock.clone(), Transform::from_scale(Vec3::splat(r)));
                    if i % 3 == 0 {
                        for k in 0..5 {
                            let turned = Quat::from_rotation_y(k as f32 * 1.3) * Quat::from_rotation_z(0.5 + k as f32 * 0.4);
                            b.add(&cone, crystal.clone(), Transform::from_rotation(turned) * put(0.0, r * 0.95, 0.0) * size(r * 0.24, r * 0.7, r * 0.24));
                        }
                    }
                });
            }
            // An old station, turning.
            let steel = b.kit.paint(b.materials, Vec3::new(0.5, 0.52, 0.58), 0.8, 0.35);
            let glow = b.glow(l.trim, 5.0);
            let hub = b.holder(Transform::from_translation(course.centre + Vec3::new(-reach - 90.0, 34.0, -reach * 0.4)).with_rotation(Quat::from_rotation_x(0.6)));
            b.within(hub, |b| {
                let ring = b.holder(Transform::default());
                b.commands.entity(ring).insert(Alive::Turn(Vec3::Y, 70.0));
                b.within(ring, |b| {
                    b.add(&torus, steel.clone(), size(34.0, 34.0, 34.0));
                    b.add(&torus, glow.clone(), size(34.0, 8.0, 34.0) * put(0.0, 0.36, 0.0));
                    b.add(&cylinder, steel.clone(), size(9.0, 16.0, 9.0));
                    for i in 0..4 {
                        b.add(&cube, steel.clone(), Transform::from_rotation(Quat::from_rotation_y(i as f32 * FRAC_PI_2)) * put(0.0, 0.0, 17.0) * size(2.0, 2.0, 34.0));
                    }
                });
            });
        }
    }
}

fn round_tree(b: &mut Builder, at: Transform, h: f32, seed: usize) {
    let bark = b.paint(Vec3::new(0.24, 0.13, 0.07), 0.0, 0.9);
    let leaf = [Vec3::new(0.20, 0.50, 0.10), Vec3::new(0.34, 0.56, 0.10), Vec3::new(0.85, 0.32, 0.42), Vec3::new(0.92, 0.55, 0.10)][seed % 7 % 4];
    let leaf = b.paint(leaf, 0.0, 0.85);
    let (cylinder, crown) = (b.kit.cylinder.clone(), b.kit.crown.clone());
    b.add(&cylinder, bark, at * put(0.0, h * 0.25, 0.0) * size(h * 0.10, h * 0.5, h * 0.10));
    b.add(&crown, leaf, at * size(h, h, h));
}

fn pine(b: &mut Builder, at: Transform, h: f32) {
    let bark = b.paint(Vec3::new(0.20, 0.11, 0.06), 0.0, 0.9);
    let leaf = b.paint(Vec3::new(0.07, 0.30, 0.14), 0.0, 0.85);
    let (cylinder, cone) = (b.kit.cylinder.clone(), b.kit.cone.clone());
    b.add(&cylinder, bark, at * put(0.0, h * 0.12, 0.0) * size(h * 0.09, h * 0.24, h * 0.09));
    for (y, k) in [(0.36, 0.52), (0.58, 0.40), (0.80, 0.26)] {
        b.add(&cone, leaf.clone(), at * put(0.0, y * h, 0.0) * size(k * h, 0.36 * h, k * h));
    }
}

/// A decoration piece.
pub fn decor(b: &mut Builder, p: &Piece) {
    debug_assert_eq!(p.kind, Kind::Decor);
    let h = p.m(1);
    let at = p.transform() * Transform::from_rotation(Quat::from_rotation_y(p.p[2] as f32 * TAU / 8.0));
    let paint = |default: Vec3| if p.tint == 0 { default } else { Vec3::from(TINTS[p.tint as usize].1) };
    let (cube, cylinder, ball, cone, torus) = (b.kit.cube.clone(), b.kit.cylinder.clone(), b.kit.ball.clone(), b.kit.cone.clone(), b.kit.torus.clone());
    match p.p[0] {
        0 => round_tree(b, at, h, (p.at.x + p.at.z).unsigned_abs() as usize),
        1 => pine(b, at, h),
        2 => {
            let mesh = b.meshes.add(boulder((p.at.x * 7 + p.at.z) as u32, 0.6, Vec3::new(1.0, 0.8, 0.9), 3).mesh());
            let m = b.paint(paint(Vec3::new(0.36, 0.33, 0.32)), 0.0, 0.9);
            b.add(&mesh, m, at * put(0.0, h * 0.3, 0.0) * size(h * 0.5, h * 0.5, h * 0.5));
        }
        3 => {
            let m = b.glow(paint(Vec3::new(0.35, 0.75, 1.0)), 1.6);
            for i in 0..5 {
                let k = [1.0, 0.7, 0.6, 0.5, 0.65][i];
                let turned = Quat::from_rotation_y(i as f32 * 1.35) * Quat::from_rotation_z(if i == 0 { 0.05 } else { 0.42 });
                b.add(&cone, m.clone(), at * Transform::from_rotation(turned) * put(0.0, h * k * 0.5, 0.0) * size(h * 0.24, h * k, h * 0.24));
            }
        }
        4 => {
            let m = b.paint(paint(Vec3::new(0.75, 0.70, 0.62)), 0.0, 0.6);
            b.add(&cylinder, m.clone(), at * put(0.0, h * 0.5, 0.0) * size(h * 0.16, h, h * 0.16));
            for y in [0.03, 0.97] {
                b.add(&cube, m.clone(), at * put(0.0, h * y, 0.0) * size(h * 0.26, h * 0.06, h * 0.26));
            }
        }
        5 => {
            let pole = b.paint(Vec3::splat(0.6), 0.9, 0.3);
            let cloth = b.glow(paint(Vec3::new(1.0, 0.25, 0.2)), 0.5);
            b.add(&cylinder, pole, at * put(0.0, h * 0.5, 0.0) * size(0.1, h, 0.1));
            for i in 0..4 {
                let k = i as f32;
                b.add(&cube, cloth.clone(), at * put(h * (0.07 + 0.11 * k), h * 0.86 - h * 0.01 * k, (k * 1.1).sin() * h * 0.02) * Transform::from_rotation(Quat::from_rotation_y((k * 1.1).cos() * 0.3)) * size(h * 0.115, h * (0.24 - 0.03 * k), 0.04));
            }
        }
        6 => {
            let stalk = b.paint(Vec3::new(0.85, 0.80, 0.70), 0.0, 0.8);
            let c = paint(Vec3::new(0.85, 0.10, 0.10));
            let (cap, spot) = (b.glow(c, 0.25), b.glow(Vec3::new(1.0, 0.95, 0.85), 0.7));
            b.add(&cylinder, stalk, at * put(0.0, h * 0.35, 0.0) * size(h * 0.18, h * 0.7, h * 0.18));
            b.add(&ball, cap, at * put(0.0, h * 0.72, 0.0) * size(h * 0.8, h * 0.45, h * 0.8));
            for i in 0..6 {
                let a = i as f32 * TAU / 6.0;
                b.add(&ball, spot.clone(), at * put(a.cos() * h * 0.27, h * 0.86, a.sin() * h * 0.27) * size(h * 0.12, h * 0.06, h * 0.12));
            }
        }
        7 => {
            let pole = b.paint(Vec3::splat(0.12), 0.8, 0.4);
            let m = b.glow(paint(Vec3::new(1.0, 0.75, 0.1)), 4.0);
            b.add(&cube, pole.clone(), at * put(0.0, h * 0.3, 0.0) * size(0.12, h * 0.6, 0.12));
            b.add(&cube, pole, at * put(0.0, h * 0.75, 0.0) * size(h * 0.12, h * 0.42, h * 0.62));
            for s in [-1.0, 1.0] {
                for (dz, lean) in [(0.0, 0.7), (0.0, -0.7)] {
                    b.add(&cube, m.clone(), at * put(s * h * 0.07, h * 0.75 + h * 0.085 * if lean > 0.0 { 1.0 } else { -1.0 }, dz - h * 0.10) * Transform::from_rotation(Quat::from_rotation_x(-lean)) * size(0.03, h * 0.05, h * 0.26));
                }
            }
        }
        8 => {
            let m = b.kit.surface(b.materials, 1, Skin::Wall, p.tint);
            let glow = b.glow(paint(Vec3::new(0.1, 0.85, 1.0)), 6.0);
            for (i, k) in [0.5, 0.36, 0.22].into_iter().enumerate() {
                let y = h * (0.18 + 0.32 * i as f32);
                b.add(&cube, m.clone(), at * put(0.0, y, 0.0) * size(h * k, h * 0.36, h * k));
                b.add(&cube, glow.clone(), at * put(0.0, y + h * 0.17, 0.0) * size(h * k + 0.05, h * 0.015, h * k + 0.05));
            }
            b.add(&cylinder, glow, at * put(0.0, h * 1.08, 0.0) * size(0.08, h * 0.16, 0.08));
        }
        _ => {
            let mesh = b.meshes.add(boulder((p.at.x + 3) as u32, 0.08, Vec3::ONE, 4).mesh());
            let c = paint(Vec3::new(0.9, 0.45, 0.25));
            let (m, ring) = (b.paint(c, 0.0, 0.7), b.glow(c, 0.6));
            let hub = b.holder(at * put(0.0, h, 0.0));
            b.commands.entity(hub).insert(Alive::Turn(Vec3::new(0.2, 1.0, 0.1).normalize(), 24.0));
            b.within(hub, |b| {
                b.add(&mesh, m, size(h * 0.4, h * 0.4, h * 0.4));
                b.add(&torus, ring, size(h * 0.72, h * 0.12, h * 0.72));
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_heap_loses_only_what_nobody_can_see() {
        let one = boulder(5, 0.12, Vec3::ONE, 3);
        let far = [put(0.0, 0.0, 0.0), put(9.0, 0.0, 0.0)];
        assert_eq!(heap(&one, &far, 0.84).indices.len(), one.indices.len() * 2);
        let near = [put(0.0, 0.0, 0.0) * size(3.0, 2.0, 2.0), put(1.0, 0.5, 0.0) * size(2.0, 2.0, 3.0)];
        let (all, some) = (heap(&one, &near, 0.0), heap(&one, &near, 0.84));
        // (A fifth of these two is that deep in the other; whole triangles are fewer.)
        assert!(some.indices.len() < all.indices.len() * 9 / 10, "{} of {}", some.indices.len(), all.indices.len());
        // Looked at from anywhere, the first thing met is the same.
        let hit = |p: &Patch, from: Vec3, dir: Vec3| {
            p.indices.chunks_exact(3).fold(f32::MAX, |best, t| {
                let [a, b, c] = [t[0], t[1], t[2]].map(|i| p.positions[i as usize]);
                let (e, f) = (b - a, c - a);
                let h = dir.cross(f);
                let k = 1.0 / e.dot(h);
                let s = from - a;
                let (u, q) = (s.dot(h) * k, s.cross(e));
                let (v, d) = (dir.dot(q) * k, f.dot(q) * k);
                if k.is_finite() && u >= 0.0 && v >= 0.0 && u + v <= 1.0 && d > 0.0 { best.min(d) } else { best }
            })
        };
        let mut rng = Rng::new(3);
        for _ in 0..2000 {
            let mut any = || Vec3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0));
            let from = any().normalize_or(Vec3::X) * 12.0;
            let dir = (any() * 2.5 - from).normalize();
            assert_eq!(hit(&all, from, dir), hit(&some, from, dir));
        }
    }
}
