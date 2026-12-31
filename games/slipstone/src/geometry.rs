//! Turns pieces into triangles. The marble rolls on exactly the triangles that are drawn.

use crate::level::{Kind, Piece, Skin};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

/// Thickness of ramps, bends and loops.
pub const SLAB: f32 = 0.5;

/// Triangles of one material.
#[derive(Clone, Default)]
pub struct Patch {
    pub skin: Skin,
    /// Index into [`crate::level::TINTS`].
    pub tint: u8,
    pub positions: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub uvs: Vec<Vec2>,
    pub indices: Vec<u32>,
}

impl Patch {
    pub fn new(skin: Skin) -> Self {
        Self { skin, ..default() }
    }

    fn vertex(&mut self, position: Vec3, normal: Vec3, uv: Vec2) -> u32 {
        self.positions.push(position);
        self.normals.push(normal.normalize_or_zero());
        self.uvs.push(uv);
        self.positions.len() as u32 - 1
    }

    /// Corners anticlockwise seen from outside, each with its own normal.
    pub fn quad(&mut self, corners: [(Vec3, Vec3, Vec2); 4]) {
        let first = self.positions.len() as u32;
        for (p, n, uv) in corners {
            self.vertex(p, n, uv);
        }
        self.indices.extend([0, 1, 2, 0, 2, 3].map(|i| first + i));
    }

    pub fn cuboid(&mut self, centre: Vec3, half: Vec3) {
        for (normal, u, v) in [
            (Vec3::Y, Vec3::X, Vec3::NEG_Z),
            (Vec3::NEG_Y, Vec3::X, Vec3::Z),
            (Vec3::X, Vec3::NEG_Z, Vec3::Y),
            (Vec3::NEG_X, Vec3::Z, Vec3::Y),
            (Vec3::Z, Vec3::X, Vec3::Y),
            (Vec3::NEG_Z, Vec3::NEG_X, Vec3::Y),
        ] {
            let (hu, hv) = ((u.abs() * half).element_sum(), (v.abs() * half).element_sum());
            let c = centre + normal * half;
            let corner = |a: f32, b: f32| (c + u * a * hu + v * b * hv, normal, Vec2::new(a * hu, -b * hv) * 0.5);
            self.quad([corner(-1.0, -1.0), corner(1.0, -1.0), corner(1.0, 1.0), corner(-1.0, 1.0)]);
        }
    }

    pub fn moved(mut self, transform: Transform) -> Self {
        for p in &mut self.positions {
            *p = transform * *p;
        }
        for n in &mut self.normals {
            *n = transform.rotation * *n;
        }
        self
    }

    pub fn mesh(self) -> Mesh {
        use bevy::{asset::RenderAssetUsages, mesh::{Indices, PrimitiveTopology}};
        // Which way the texture runs on each face, for bumps.
        let mut tangents = vec![[1.0f32, 0.0, 0.0, 1.0]; self.positions.len()];
        for t in self.indices.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|i| t[i] as usize);
            let (e1, e2) = (self.positions[b] - self.positions[a], self.positions[c] - self.positions[a]);
            let (d1, d2) = (self.uvs[b] - self.uvs[a], self.uvs[c] - self.uvs[a]);
            let det = d1.x * d2.y - d2.x * d1.y;
            if det.abs() < 1e-9 {
                continue;
            }
            let along = (e1 * d2.y - e2 * d1.y) / det;
            for i in [a, b, c] {
                let n = self.normals[i];
                let side = (along - n * along.dot(n)).normalize_or(n.any_orthonormal_vector());
                tangents[i] = [side.x, side.y, side.z, if det < 0.0 { 1.0 } else { -1.0 }];
            }
        }
        // (Kept in main memory too: the bounds that culling needs are measured there, later.)
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions.iter().map(|p| p.to_array()).collect::<Vec<_>>())
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals.iter().map(|p| p.to_array()).collect::<Vec<_>>())
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs.iter().map(|p| p.to_array()).collect::<Vec<_>>())
            .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, tangents)
            .with_inserted_indices(Indices::U32(self.indices))
    }

    pub fn append(&mut self, other: &Patch) {
        let first = self.positions.len() as u32;
        self.positions.extend(&other.positions);
        self.normals.extend(&other.normals);
        self.uvs.extend(&other.uvs);
        self.indices.extend(other.indices.iter().map(|i| i + first));
    }
}

/// A place along a swept piece. `lift` is the way thickness goes (straight up on ramps, so
/// their ends meet flat pieces flush); `up` is the surface normal.
#[derive(Clone, Copy)]
struct Frame {
    at: Vec3,
    right: Vec3,
    up: Vec3,
    lift: Vec3,
    along: f32,
}

impl Frame {
    fn point(&self, p: Vec2) -> Vec3 {
        self.at + self.right * p.x + self.lift * p.y
    }
    fn normal(&self, n: Vec2) -> Vec3 {
        self.right * n.x + self.up * n.y
    }
}

/// One strip of a cross-section, from `a` to `b` (left to right seen from outside), with normals.
struct Strip {
    a: Vec2,
    b: Vec2,
    na: Vec2,
    nb: Vec2,
}

fn strip(a: Vec2, b: Vec2, n: Vec2) -> Strip {
    Strip { a, b, na: n, nb: n }
}

fn slab(width: f32) -> Vec<Strip> {
    let w = width * 0.5;
    let v = Vec2::new;
    vec![
        strip(v(-w, 0.0), v(w, 0.0), Vec2::Y),
        strip(v(w, -SLAB), v(-w, -SLAB), Vec2::NEG_Y),
        strip(v(w, 0.0), v(w, -SLAB), Vec2::X),
        strip(v(-w, -SLAB), v(-w, 0.0), Vec2::NEG_X),
    ]
}

fn sweep(patch: &mut Patch, frames: &[Frame], strips: &[Strip]) {
    for s in strips {
        let across = (s.b - s.a).length();
        // (Texture runs along the track, centred across it.)
        let (ua, ub) = if s.na.y > 0.5 || s.na.x.abs() < 0.9 { (s.a.x, s.a.x + across) } else { (0.0, across) };
        for pair in frames.windows(2) {
            let (f, g) = (&pair[0], &pair[1]);
            patch.quad([
                (f.point(s.a), f.normal(s.na), Vec2::new(ua, -f.along) * 0.5),
                (f.point(s.b), f.normal(s.nb), Vec2::new(ub, -f.along) * 0.5),
                (g.point(s.b), g.normal(s.nb), Vec2::new(ub, -g.along) * 0.5),
                (g.point(s.a), g.normal(s.na), Vec2::new(ua, -g.along) * 0.5),
            ]);
        }
    }
}

/// Closes the two ends of a slab.
fn slab_ends(patch: &mut Patch, frames: &[Frame], width: f32) {
    let w = width * 0.5;
    let (Some(first), Some(last)) = (frames.first(), frames.last()) else { return };
    for (f, side) in [(first, 1.0), (last, -1.0)] {
        let n = f.right.cross(f.lift) * side;
        let c = |x: f32, y: f32| (f.point(Vec2::new(x * side, y)), n, Vec2::new(x, -y) * 0.5);
        patch.quad([c(-w, -SLAB), c(w, -SLAB), c(w, 0.0), c(-w, 0.0)]);
    }
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How finely a curve is cut: the marble feels anything coarser.
fn cuts(length: f32) -> usize {
    ((length / 0.5).ceil() as usize).clamp(8, 400)
}

/// Follows `path` (0..1 → position, right, up) as a slab-like piece.
fn frames(count: usize, length: f32, path: impl Fn(f32) -> (Vec3, Vec3, Vec3)) -> Vec<Frame> {
    (0..=count)
        .map(|i| {
            let t = i as f32 / count as f32;
            let (at, right, up) = path(t);
            Frame { at, right, up, lift: up, along: t * length }
        })
        .collect()
}

fn path_of(piece: &Piece) -> Vec<Frame> {
    let sloped = |rise: f32, length: f32, count: usize, height: &dyn Fn(f32) -> (f32, f32)| {
        let mut out = frames(count, (rise * rise + length * length).sqrt(), |t| {
            let (y, slope) = height(t);
            (Vec3::new(0.0, y, -length * t), Vec3::X, Vec3::new(0.0, length, slope).normalize())
        });
        out.iter_mut().for_each(|f| f.lift = Vec3::Y);
        out
    };
    match piece.kind {
        Kind::Ramp => {
            let (rise, length) = (piece.m(1), piece.m(2));
            sloped(rise, length, 1, &|t| (rise * t, rise))
        }
        Kind::Hill => {
            let (rise, length) = (piece.m(1), piece.m(2));
            sloped(rise, length, cuts(length), &|t| (rise * smooth(t), rise * 6.0 * t * (1.0 - t)))
        }
        Kind::Pipe => {
            let (length, rise) = (piece.m(1), piece.m(2));
            sloped(rise, length, cuts(length), &|t| (rise * smooth(t), rise * 6.0 * t * (1.0 - t)))
        }
        Kind::Tube => {
            let (length, rise) = (piece.m(1), piece.m(2));
            sloped(rise, length, cuts(length), &|t| (rise * smooth(t), rise * 6.0 * t * (1.0 - t)))
        }
        Kind::Wave => {
            let (rise, length, high, bumps) = (piece.m(1), piece.m(2), piece.m(3), piece.p[4].max(1) as f32);
            sloped(rise, length, cuts(length * 1.5), &|t| {
                let a = t * bumps * TAU;
                (rise * smooth(t) + high * (0.5 - 0.5 * a.cos()), rise * 6.0 * t * (1.0 - t) + high * 0.5 * a.sin() * bumps * TAU)
            })
        }
        Kind::Bend | Kind::Spiral | Kind::PipeBend => {
            // (A pipe bend keeps its numbers in another order, and pipes need no bank.)
            let pipe = piece.kind == Kind::PipeBend;
            let (radius, bank, rise) = (piece.m(0), if pipe { 0.0 } else { (piece.p[2] as f32).to_radians() }, piece.m(if pipe { 2 } else { 3 }));
            let side = if piece.p[if pipe { 3 } else { 4 }] == 1 { 1.0 } else { -1.0 };
            let quarters = if piece.kind == Kind::Spiral { piece.p[5].max(1) as f32 } else { 1.0 };
            let length = radius * FRAC_PI_2 * quarters;
            frames(cuts(length), length, |t| {
                let angle = t * FRAC_PI_2 * quarters;
                let ahead = Vec3::new(side * angle.sin(), 0.0, -angle.cos());
                let slope = rise * 6.0 * t * (1.0 - t) / length;
                let ahead3 = (ahead + Vec3::Y * slope).normalize();
                // Lean into the turn, easing in and out so both ends lie flat.
                let lean = bank * smooth(t.min(1.0 - t) * 3.5 * quarters);
                let right = Quat::from_axis_angle(ahead3, side * lean) * ahead.cross(Vec3::Y).normalize();
                // The inner edge stays put and the outside rises.
                let lift = piece.m(1) * 0.5 * lean.sin();
                (Vec3::new(side * radius * (1.0 - angle.cos()), rise * smooth(t) + lift, -radius * angle.sin()), right, right.cross(ahead3))
            })
        }
        Kind::Loop => {
            let (radius, shift) = (piece.m(0), piece.m(2));
            let length = radius * TAU;
            frames(cuts(length * 1.5), length, |t| {
                let a = t * TAU;
                (Vec3::new(shift * smooth(t), radius * (1.0 - a.cos()), -radius * a.sin()), Vec3::X, Vec3::new(0.0, a.cos(), a.sin()))
            })
        }
        Kind::Corkscrew => {
            let (radius, length, side) = (piece.m(0), piece.m(2), if piece.p[3] == 1 { 1.0 } else { -1.0 });
            let whole = length.hypot(radius * TAU);
            frames(cuts(whole * 1.6), whole, |t| {
                let a = smooth(t) * TAU;
                let up = Vec3::new(-side * a.sin(), a.cos(), 0.0);
                let ahead = Vec3::new(side * a.cos(), a.sin(), 0.0) * radius * TAU * 6.0 * t * (1.0 - t) + Vec3::NEG_Z * length;
                (Vec3::new(side * radius * a.sin(), radius * (1.0 - a.cos()), -length * t), ahead.cross(up).normalize(), up)
            })
        }
        Kind::Kicker => {
            let (radius, angle) = (piece.m(0), (piece.p[2] as f32).to_radians());
            let length = radius * angle;
            frames(cuts(length * 1.5), length, |t| {
                let a = t * angle;
                (Vec3::new(0.0, radius * (1.0 - a.cos()), -radius * a.sin()), Vec3::X, Vec3::new(0.0, a.cos(), a.sin()))
            })
        }
        Kind::Rails => {
            let (length, rise, aside) = (piece.m(0), piece.m(1), piece.m(2));
            let mut out = frames(cuts(length), length.hypot(rise).hypot(aside), |t| {
                let k = 6.0 * t * (1.0 - t);
                (Vec3::new(aside * smooth(t), rise * smooth(t), -length * t), Vec3::X, Vec3::new(0.0, length, rise * k).normalize())
            });
            out.iter_mut().for_each(|f| f.lift = Vec3::Y);
            out
        }
        _ => Vec::new(),
    }
}

pub fn round(patch: &mut Patch, rings: &[(f32, f32, Vec2)], cap: Option<f32>) {
    const N: usize = 48;
    let at = |r: f32, y: f32, i: usize| {
        let a = i as f32 / N as f32 * TAU;
        (Vec3::new(a.cos() * r, y, -a.sin() * r), Vec3::new(a.cos(), 0.0, -a.sin()))
    };
    for pair in rings.windows(2) {
        let ((r0, y0, n0), (r1, y1, n1)) = (pair[0], pair[1]);
        for i in 0..N {
            let corner = |r: f32, y: f32, n: Vec2, i: usize| {
                let (p, out) = at(r, y, i);
                let uv = if n.y > 0.5 { Vec2::new(p.x, p.z) } else { Vec2::new(i as f32 / N as f32 * (TAU * r).round(), -y) };
                (p, out * n.x + Vec3::Y * n.y, uv * 0.5)
            };
            patch.quad([corner(r0, y0, n0, i), corner(r0, y0, n0, i + 1), corner(r1, y1, n1, i + 1), corner(r1, y1, n1, i)]);
        }
    }
    if let Some(y) = cap {
        let r = rings.last().map_or(0.0, |r| r.0);
        let centre = patch.vertex(Vec3::Y * y, Vec3::Y, Vec2::ZERO);
        let first = patch.positions.len() as u32;
        for i in 0..N {
            let p = at(r, y, i).0;
            patch.vertex(p, Vec3::Y, Vec2::new(p.x, p.z) * 0.5);
        }
        for i in 0..N as u32 {
            patch.indices.extend([centre, first + i, first + (i + 1) % N as u32]);
        }
    }
}

/// A solid block of a moving piece about its middle, with glowing edges round the top.
pub fn block(size: Vec3, skin: Skin, tint: u8) -> [Patch; 2] {
    let mut body = Patch::new(skin);
    let mut trim = Patch::new(Skin::Trim);
    body.cuboid(Vec3::ZERO, size * 0.5);
    let y = size.y * 0.5 - 0.13;
    for side in [-1.0, 1.0] {
        trim.cuboid(Vec3::new(side * size.x * 0.5, y, 0.0), Vec3::new(0.05, 0.06, size.z * 0.5));
        trim.cuboid(Vec3::new(0.0, y, side * size.z * 0.5), Vec3::new(size.x * 0.5, 0.06, 0.05));
    }
    (body.tint, trim.tint) = (tint, tint);
    [body, trim]
}

/// The fixed, solid part of a piece in the level's space (empty for gadgets), and its glowing edges.
pub fn build(piece: &Piece) -> Vec<Patch> {
    let mut body = Patch::new(piece.skin);
    let mut trim = Patch::new(Skin::Trim);
    const T: f32 = 0.05;
    match piece.kind {
        Kind::Box => {
            let (w, h, l) = (piece.m(0), piece.m(1), piece.m(2));
            body.cuboid(Vec3::Y * (-h * 0.5), Vec3::new(w, h, l) * 0.5);
            if w.min(l) >= 1.0 {
                for side in [-1.0, 1.0] {
                    trim.cuboid(Vec3::new(side * (w * 0.5), -0.13, 0.0), Vec3::new(T, 0.06, l * 0.5));
                    trim.cuboid(Vec3::new(0.0, -0.13, side * (l * 0.5)), Vec3::new(w * 0.5, 0.06, T));
                }
            }
        }
        Kind::Ramp | Kind::Hill | Kind::Wave | Kind::Bend | Kind::Spiral | Kind::Loop | Kind::Kicker => {
            let width = piece.m(if matches!(piece.kind, Kind::Bend | Kind::Spiral | Kind::Loop | Kind::Kicker) { 1 } else { 0 });
            let path = path_of(piece);
            sweep(&mut body, &path, &slab(width));
            slab_ends(&mut body, &path, width);
            for side in [-1.0, 1.0] {
                let x = side * width * 0.5;
                let v = Vec2::new;
                sweep(&mut trim, &path, &[
                    strip(v(x - T, -0.07), v(x + T, -0.07), Vec2::Y),
                    strip(v(x + T, -0.19), v(x - T, -0.19), Vec2::NEG_Y),
                    strip(v(x + T, -0.07), v(x + T, -0.19), Vec2::X),
                    strip(v(x - T, -0.19), v(x - T, -0.07), Vec2::NEG_X),
                ]);
            }
        }
        Kind::Corkscrew => {
            // A trough: its sides turn the marble round with it.
            let path = path_of(piece);
            let (w, wide, high) = (piece.m(1) * 0.5, piece.m(1) * 0.5 + 0.25, 0.45);
            let v = Vec2::new;
            sweep(&mut body, &path, &[
                strip(v(-w, 0.0), v(w, 0.0), Vec2::Y),
                strip(v(wide, -SLAB), v(-wide, -SLAB), Vec2::NEG_Y),
                strip(v(w, 0.0), v(w, high), Vec2::NEG_X),
                strip(v(w, high), v(wide, high), Vec2::Y),
                strip(v(wide, high), v(wide, -SLAB), Vec2::X),
                strip(v(-w, high), v(-w, 0.0), Vec2::X),
                strip(v(-wide, high), v(-w, high), Vec2::Y),
                strip(v(-wide, -SLAB), v(-wide, high), Vec2::NEG_X),
            ]);
            for (f, side) in [(path.first(), 1.0), (path.last(), -1.0)] {
                let Some(f) = f else { continue };
                let n = f.right.cross(f.lift) * side;
                for (x0, x1, y1) in [(-w, w, 0.0), (w, wide, high), (-wide, -w, high)] {
                    let c = |x: f32, y: f32| (f.point(v(x * side, y)), n, v(x, -y) * 0.5);
                    body.quad([c(x0, -SLAB), c(x1, -SLAB), c(x1, y1), c(x0, y1)]);
                }
            }
            for side in [-1.0, 1.0] {
                let x = side * (w + 0.125);
                sweep(&mut trim, &path, &[strip(v(x - 0.07, high + 0.02), v(x + 0.07, high + 0.02), Vec2::Y)]);
            }
        }
        Kind::Stairs => {
            let (w, rise, l, steps) = (piece.m(0), piece.m(1), piece.m(2), piece.p[3].max(2) as i32);
            for i in 0..steps {
                // Going down the first step is already one lower; going up it is one higher.
                let k = (i + 1) as f32 / steps as f32;
                let (y, z) = (rise * k, -l * (i as f32 + 0.5) / steps as f32);
                let deep = SLAB + (rise / steps as f32).abs();
                body.cuboid(Vec3::new(0.0, y - deep * 0.5, z), Vec3::new(w, deep, l / steps as f32) * 0.5);
                trim.cuboid(Vec3::new(0.0, y - 0.13, z + l / steps as f32 * 0.5 * -rise.signum()), Vec3::new(w * 0.5, 0.05, 0.03));
            }
        }
        Kind::Ring => {
            // A hoop standing on the ground, made of short straight lengths.
            let (r, thick) = (piece.m(0), piece.m(1) * 0.5);
            const N: usize = 40;
            const M: usize = 10;
            let at = |i: usize, j: usize| {
                let (a, b) = (i as f32 / N as f32 * TAU, j as f32 / M as f32 * TAU);
                let out = Vec3::new(a.cos(), a.sin(), 0.0);
                let n = out * b.cos() + Vec3::Z * b.sin();
                (out * r + Vec3::Y * r + n * thick, n, Vec2::new(i as f32 * 0.5, j as f32 * 0.1))
            };
            for i in 0..N {
                for j in 0..M {
                    body.quad([at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)]);
                }
            }
        }
        Kind::Belt => {
            let (w, l) = (piece.m(0), piece.m(1));
            body.cuboid(Vec3::Y * -0.25, Vec3::new(w, 0.5, l) * 0.5);
            for side in [-1.0, 1.0] {
                trim.cuboid(Vec3::new(side * (w * 0.5), -0.1, 0.0), Vec3::new(T, 0.09, l * 0.5));
            }
        }
        Kind::Bowl => {
            let (r, h) = (piece.m(0), piece.m(1).min(piece.m(0)));
            let big = (r * r + h * h) / (2.0 * h);
            let edge = (r / big).min(1.0).asin();
            let rings: Vec<_> = (0..=20)
                .map(|i| {
                    let a = edge * (1.0 - i as f32 / 20.0);
                    (big * a.sin(), big - h - big * a.cos(), Vec2::new(-a.sin(), a.cos()))
                })
                .collect();
            round(&mut body, &rings, None);
            let base = -h - 0.5;
            round(&mut body, &[(0.0, base, Vec2::NEG_Y), (r + 0.25, base, Vec2::NEG_Y)], None);
            round(&mut body, &[(r + 0.25, base, Vec2::X), (r + 0.25, 0.0, Vec2::X)], None);
            round(&mut body, &[(r + 0.25, 0.0, Vec2::Y), (r, 0.0, Vec2::Y)], None);
            round(&mut trim, &[(r + 0.25 + T, -0.19, Vec2::X), (r + 0.25 + T, -0.07, Vec2::X)], None);
        }
        Kind::Tube => {
            let radius = piece.m(0);
            let path = path_of(piece);
            const N: usize = 32;
            let dir = |i: usize| {
                let a = TAU * i as f32 / N as f32;
                Vec2::new(a.sin(), -a.cos())
            };
            let centre = Vec2::Y * radius;
            let mut strips = Vec::new();
            for i in 0..N {
                let (a, b) = (dir(i), dir(i + 1));
                strips.push(Strip { a: centre + a * radius, b: centre + b * radius, na: -a, nb: -b });
                strips.push(Strip { a: centre + b * (radius + SLAB), b: centre + a * (radius + SLAB), na: b, nb: a });
            }
            sweep(&mut body, &path, &strips);
            for (f, side) in [(path.first(), 1.0), (path.last(), -1.0)] {
                let Some(f) = f else { continue };
                let n = f.right.cross(f.lift) * side;
                for i in 0..N {
                    let (a, b) = if side > 0.0 { (dir(i), dir(i + 1)) } else { (dir(i + 1), dir(i)) };
                    let c = |d: Vec2, r: f32, out: f32| (f.point(centre + d * r) + n * out, n, (centre + d * r) * 0.5);
                    body.quad([c(a, radius + SLAB, 0.0), c(b, radius + SLAB, 0.0), c(b, radius, 0.0), c(a, radius, 0.0)]);
                    trim.quad([c(a, radius + 0.35, 0.02), c(b, radius + 0.35, 0.02), c(b, radius + 0.15, 0.02), c(a, radius + 0.15, 0.02)]);
                }
            }
        }
        Kind::Pipe | Kind::PipeBend => {
            let radius = piece.m((piece.kind == Kind::PipeBend) as usize);
            let path = path_of(piece);
            const N: usize = 20;
            let reach = 80f32.to_radians();
            let dir = |i: usize| {
                let a = -reach + 2.0 * reach * i as f32 / N as f32;
                Vec2::new(a.sin(), -a.cos())
            };
            let centre = Vec2::Y * radius;
            let mut strips = Vec::new();
            for i in 0..N {
                let (a, b) = (dir(i), dir(i + 1));
                strips.push(Strip { a: centre + a * radius, b: centre + b * radius, na: -a, nb: -b });
                strips.push(Strip { a: centre + b * (radius + SLAB), b: centre + a * (radius + SLAB), na: b, nb: a });
            }
            for (i, flip) in [(0, false), (N, true)] {
                let d = dir(i);
                let (inner, outer) = (centre + d * radius, centre + d * (radius + SLAB));
                strips.push(if flip { strip(inner, outer, Vec2::Y) } else { strip(outer, inner, Vec2::Y) });
                let mut lip = |a: Vec2, b: Vec2| sweep(&mut trim, &path, &[strip(a + Vec2::Y * 0.03, b + Vec2::Y * 0.03, Vec2::Y)]);
                let middle = inner.lerp(outer, 0.5);
                lip(middle - Vec2::X * 0.09, middle + Vec2::X * 0.09);
            }
            sweep(&mut body, &path, &strips);
            for (f, side) in [(path.first(), 1.0), (path.last(), -1.0)] {
                let Some(f) = f else { continue };
                let n = f.right.cross(f.lift) * side;
                for i in 0..N {
                    let (a, b) = if side > 0.0 { (dir(i), dir(i + 1)) } else { (dir(i + 1), dir(i)) };
                    let c = |d: Vec2, r: f32| (f.point(centre + d * r), n, (centre + d * r) * 0.5);
                    body.quad([c(a, radius + SLAB), c(b, radius + SLAB), c(b, radius), c(a, radius)]);
                }
            }
        }
        Kind::Funnel => {
            let (r, h, hole) = (piece.m(0), piece.m(1), piece.m(2).min(piece.m(0) - 0.5));
            const STEEP: f32 = 2.2;
            let ring = |i: i32| {
                let u = i as f32 / 24.0;
                let slope = h * STEEP * u.powf(STEEP - 1.0) / (r - hole);
                (r + (hole - r) * u, -h * u.powf(STEEP), Vec2::new(-slope, 1.0).normalize())
            };
            let inside: Vec<_> = (0..=24).map(ring).collect();
            let outside: Vec<_> = (0..=24).rev().map(|i| { let (x, y, n) = ring(i); (x, y - SLAB, -n) }).collect();
            round(&mut body, &inside, None);
            round(&mut body, &outside, None);
            round(&mut body, &[(hole, -h, Vec2::NEG_X), (hole, -h - SLAB, Vec2::NEG_X)], None);
            round(&mut body, &[(r + 0.25, 0.0, Vec2::Y), (r, 0.0, Vec2::Y)], None);
            round(&mut body, &[(r, -SLAB, Vec2::NEG_Y), (r + 0.25, -SLAB, Vec2::NEG_Y)], None);
            round(&mut body, &[(r + 0.25, -SLAB, Vec2::X), (r + 0.25, 0.0, Vec2::X)], None);
            round(&mut trim, &[(r + 0.25 + T, -0.19, Vec2::X), (r + 0.25 + T, -0.07, Vec2::X)], None);
            round(&mut trim, &[(hole - T, -h - 0.07, Vec2::NEG_X), (hole - T, -h - 0.19, Vec2::NEG_X)], None);
        }
        Kind::Rails => {
            let path = path_of(piece);
            const N: usize = 10;
            for side in [-1.0, 1.0] {
                let centre = Vec2::new(side * 0.33, -0.12);
                let dir = |i: usize| Vec2::from_angle(-(i as f32) / N as f32 * TAU);
                let strips: Vec<_> = (0..N).map(|i| { let (a, b) = (dir(i), dir(i + 1)); Strip { a: centre + a * 0.12, b: centre + b * 0.12, na: a, nb: b } }).collect();
                sweep(&mut body, &path, &strips);
                for (f, way) in [(path.first(), 1.0), (path.last(), -1.0)] {
                    let Some(f) = f else { continue };
                    let n = f.right.cross(f.lift) * way;
                    trim.cuboid(f.point(centre) + n * 0.02, Vec3::new(0.10, 0.10, 0.02));
                }
            }
            // Sleepers, well below a rolling marble.
            for f in path.iter().step_by(4) {
                trim.cuboid(f.point(Vec2::new(0.0, -0.34)), Vec3::new(0.52, 0.05, 0.07));
            }
        }
        Kind::Disc | Kind::Turntable => {
            let (r, h) = (piece.m(0), piece.m(1));
            round(&mut body, &[(0.0, -h, Vec2::NEG_Y), (r, -h, Vec2::NEG_Y)], None);
            round(&mut body, &[(r, -h, Vec2::X), (r, 0.0, Vec2::X)], Some(0.0));
            round(&mut trim, &[(r + T, -0.19, Vec2::X), (r + T, -0.07, Vec2::X)], None);
            round(&mut trim, &[(r + T, -0.07, Vec2::Y), (r, -0.07, Vec2::Y)], None);
        }
        Kind::Dome => {
            let (r, h) = (piece.m(0), piece.m(1).min(piece.m(0)));
            let big = (r * r + h * h) / (2.0 * h);
            let edge = (r / big).min(1.0).asin();
            let rings: Vec<_> = (0..=16)
                .map(|i| {
                    let a = edge * (1.0 - i as f32 / 16.0);
                    (big * a.sin(), big * a.cos() - (big - h), Vec2::new(a.sin(), a.cos()))
                })
                .collect();
            round(&mut body, &rings, None);
        }
        _ => return Vec::new(),
    }
    // Rings that close to a point leave empty triangles.
    let tidy = |mut patch: Patch| {
        let keep: Vec<u32> = patch.indices.chunks(3).filter(|t| area(&patch, t) > 1e-6).flatten().copied().collect();
        patch.indices = keep;
        patch.tint = piece.tint;
        patch.moved(piece.transform())
    };
    [body, trim].into_iter().map(tidy).filter(|p| !p.indices.is_empty()).collect()
}

fn area(patch: &Patch, t: &[u32]) -> f32 {
    let [a, b, c] = [0, 1, 2].map(|i| patch.positions[t[i] as usize]);
    (b - a).cross(c - a).length()
}

/// Where a piece leads: its far end and the way you leave it, for chaining pieces in the editor.
pub fn exit(piece: &Piece) -> (IVec3, u8) {
    let p = &piece.p;
    let (local, turned) = match piece.kind {
        Kind::Ramp | Kind::Hill => (IVec3::new(0, p[1] as i32, -p[2] as i32), 0),
        Kind::Stairs | Kind::Wave => (IVec3::new(0, p[1] as i32, -p[2] as i32), 0),
        Kind::Pipe | Kind::Tube | Kind::Drum => (IVec3::new(0, p[2] as i32, -p[1] as i32), 0),
        Kind::Bend | Kind::Spiral | Kind::PipeBend => {
            let pipe = piece.kind == Kind::PipeBend;
            let right = p[if pipe { 3 } else { 4 }] == 1;
            let quarters = if piece.kind == Kind::Spiral { p[5] as i32 } else { 1 };
            // Round the circle a quarter at a time, always the same way.
            let r = p[0] as i32;
            let mut at = IVec3::new(0, p[if pipe { 2 } else { 3 }] as i32, 0);
            let way = if right { 3 } else { 1 };
            for q in 0..quarters {
                at += spin(IVec3::new(if right { r } else { -r }, 0, -r), (q * way % 4) as u8);
            }
            (at, (quarters * way % 4) as u8)
        }
        Kind::Loop => (IVec3::new(p[2] as i32, 0, 0), 0),
        Kind::Corkscrew => (IVec3::new(0, 0, -p[2] as i32), 0),
        Kind::Rails => (IVec3::new(p[2] as i32, p[1] as i32, -p[0] as i32), 0),
        Kind::Piano => (IVec3::new(0, 0, -p[1] as i32), 0),
        Kind::Box => (IVec3::new(0, 0, -(p[2] as i32) / 2), 0),
        Kind::Mover | Kind::Pillar | Kind::Crumble | Kind::Blinker | Kind::Belt | Kind::Lift | Kind::Flipper | Kind::Swing | Kind::Trampoline => (IVec3::new(0, 0, -(p[1] as i32) / 2), 0),
        _ => (IVec3::ZERO, 0),
    };
    (piece.at + spin(local, piece.rot), (piece.rot + turned) % 4)
}

/// Quarter turns on the grid.
pub fn spin(v: IVec3, rot: u8) -> IVec3 {
    match rot % 4 {
        0 => v,
        1 => IVec3::new(v.z, v.y, -v.x),
        2 => IVec3::new(-v.x, v.y, -v.z),
        _ => IVec3::new(-v.z, v.y, v.x),
    }
}

/// Rough outline of a piece (for the editor and the map's extent): its middle and half size.
pub fn bounds(piece: &Piece) -> (Vec3, Vec3) {
    if crate::twist::twists(piece.kind) {
        let (r, m) = (piece.m(0), |i| piece.m(i));
        let (centre, half) = if piece.kind == Kind::Drum { (Vec3::new(0.0, r + m(2) * 0.5, -m(1) * 0.5), Vec3::new(r + SLAB, r + SLAB + m(2).abs() * 0.5, m(1) * 0.5)) } else { (Vec3::Y * m(1) * 0.5, Vec3::new(r, m(1) * 0.5 + 0.4, r)) };
        return (piece.transform() * centre, (piece.turn() * half).abs());
    }
    let patches = build(piece);
    let points = patches.iter().flat_map(|p| p.positions.iter());
    let (mut lo, mut hi) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
    for p in points {
        lo = lo.min(*p);
        hi = hi.max(*p);
    }
    if !lo.is_finite() {
        let half = match piece.kind {
            Kind::Mover | Kind::Crumble | Kind::Blinker | Kind::Boost | Kind::Lift | Kind::Flipper | Kind::Swing | Kind::Trampoline => Vec3::new(piece.m(0) * 0.5, 0.25, piece.m(1) * 0.5),
            Kind::Crusher => Vec3::new(piece.m(0) * 0.5, (piece.m(1) + piece.m(3)) * 0.5, piece.m(2) * 0.5),
            Kind::Hammer => Vec3::new(piece.m(0) * 0.8, piece.m(0) * 0.6, piece.m(1) * 0.5),
            Kind::Wheel => Vec3::new(piece.m(1) * 0.5, piece.m(0) + 0.3, piece.m(0) + piece.m(2) * 0.5),
            Kind::Carousel => Vec3::new(piece.m(0) + piece.m(1) * 0.5, 0.4, piece.m(0) + piece.m(2) * 0.5),
            Kind::Pusher => Vec3::new(piece.m(0) * 0.5, piece.m(1) * 0.5, piece.m(2)),
            Kind::Pillar => Vec3::new(piece.m(0), piece.m(2) + 0.3, piece.m(1)) * 0.5,
            Kind::Piano => Vec3::new(piece.m(0) * 0.5, piece.m(3) * 0.5, piece.m(1)),
            Kind::Roller if piece.p[3] == 1 => Vec3::new(piece.m(1) * 0.5, piece.m(0), piece.m(0)),
            Kind::Roller => Vec3::new(piece.m(0), piece.m(0), piece.m(1) * 0.5),
            Kind::Smash if piece.p[3] == 1 => Vec3::new(piece.m(0) * 0.5, 0.2, piece.m(1) * 0.5),
            Kind::Saw => Vec3::new(0.3, piece.m(0), piece.m(1) + piece.m(0)),
            Kind::Gravity | Kind::Slow => Vec3::new(piece.m(0), piece.m(2), piece.m(1)) * 0.5,
            Kind::Hoop => Vec3::new(piece.m(0), piece.m(0), 0.3),
            Kind::Laser => Vec3::new(piece.m(0) * 0.5, 0.3 + piece.m(1) * 0.5, 0.2),
            Kind::Decor => Vec3::new(0.35, 0.5, 0.35) * piece.m(1),
            Kind::Cannon => Vec3::splat(1.0),
            Kind::Spinner => Vec3::new(piece.m(0), 0.6, piece.m(0)),
            Kind::Fan if piece.p[4] == 0 => Vec3::new(piece.m(0) * 0.5, piece.m(2) * 0.5, piece.m(1) * 0.5),
            Kind::Gate | Kind::Door | Kind::Smash => Vec3::new(piece.m(0) * 0.5, piece.m(1) * 0.5, 0.3),
            Kind::Check | Kind::Goal => Vec3::new(piece.m(0) * 0.5, 1.5, 0.4),
            _ => Vec3::splat(0.7),
        };
        let half = (piece.turn() * half).abs();
        let standing = !matches!(piece.kind, Kind::Mover | Kind::Crumble | Kind::Blinker | Kind::Boost | Kind::Spinner | Kind::Lift | Kind::Flipper | Kind::Swing | Kind::Trampoline | Kind::Carousel | Kind::Roller);
        return (piece.pos() + if standing { Vec3::Y * half.y } else { Vec3::ZERO }, half);
    }
    ((lo + hi) * 0.5, (hi - lo) * 0.5)
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn faces_point_outwards_with_their_normals() {
        for kind in Kind::ALL {
            for rot in 0..4 {
                let mut piece = Piece::new(kind, IVec3::new(3, 4, 5));
                piece.rot = rot;
                for patch in build(&piece) {
                    for t in patch.indices.chunks(3) {
                        let [a, b, c] = [0, 1, 2].map(|i| patch.positions[t[i] as usize]);
                        let face = (b - a).cross(c - a).normalize();
                        for i in t {
                            let n = patch.normals[*i as usize];
                            assert!(face.dot(n) > 0.7, "{kind:?} {:?}: face {face} normal {n}", patch.skin);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn pieces_end_where_exit_says() {
        for kind in [Kind::Corkscrew, Kind::Rails, Kind::Ramp, Kind::Hill, Kind::Wave, Kind::Bend, Kind::Spiral, Kind::PipeBend, Kind::Loop, Kind::Pipe, Kind::Tube] {
            for rot in 0..4 {
                for right in 0..2 {
                    let mut piece = Piece::new(kind, IVec3::new(2, 6, -4));
                    piece.rot = rot;
                    if kind == Kind::Bend {
                        piece.p = [16, 8, 30, 4, right, 0, 0];
                    }
                    if kind == Kind::Spiral {
                        piece.p = [16, 8, 30, 14, right, 7, 0];
                    }
                    if kind == Kind::PipeBend {
                        piece.p = [24, 8, 6, right, 0, 0, 0];
                    }
                    let last = *path_of(&piece).last().unwrap();
                    let end = piece.transform() * last.at;
                    let (at, way) = exit(&piece);
                    assert!(end.distance(at.as_vec3() * 0.5) < 1e-3, "{kind:?} rot {rot}: {end} vs {at}");
                    let ahead = piece.turn() * last.right.cross(last.lift) * -1.0;
                    assert!((turn_dir(way) - ahead).length() < 1e-3 || (turn_dir(way) + ahead).length() < 1e-3);
                }
            }
        }
    }

    fn turn_dir(rot: u8) -> Vec3 {
        crate::level::turn(rot) * Vec3::NEG_Z
    }
}
