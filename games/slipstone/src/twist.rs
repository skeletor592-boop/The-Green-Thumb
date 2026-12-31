//! Round things that turn: a tube with holes in its wall, and floors with gaps stacked in a
//! glass shaft. Both are cut into panels, some of them missing, and are touched as the curved
//! things they are, so a marble rolls on them without a bump.

use crate::{
    geometry::{Patch, SLAB},
    level::{Kind, Piece, Skin},
    physics::RADIUS,
};
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

/// A shaft's floor is cut into this many slices.
pub const SLICES: i32 = 16;
/// The post up the middle of a shaft.
pub const POST: f32 = 0.55;
const FLOOR: f32 = 0.4;

fn wrap(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}

/// The same number for the same place, every time and on every machine.
fn dice(seed: i16, a: i32, b: i32) -> u32 {
    let mut h = (seed as u32).wrapping_mul(0x9E37_79B1) ^ (a as u32).wrapping_mul(0x85EB_CA6B) ^ (b as u32).wrapping_mul(0xC2B2_AE35);
    h = (h ^ h >> 15).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ h >> 12).wrapping_mul(0x297A_2D39);
    h ^ h >> 15
}

fn rate(tenths: i16, backwards: i16) -> f32 {
    if tenths == 0 { 0.0 } else { TAU / (tenths as f32 * 0.1) * if backwards == 1 { -1.0 } else { 1.0 } }
}

/// A place on a turning thing that a marble touches: how deep, which way out, how fast it goes.
pub struct Touch {
    pub depth: f32,
    pub normal: Vec3,
    pub velocity: Vec3,
}

/// Pushes a ball at `at` out of the point `near` of something, or out along `out` if inside it.
fn touch(at: Vec3, near: Vec3, out: (Vec3, f32)) -> Option<(Vec3, f32)> {
    let gap = at - near;
    let distance = gap.length();
    if distance >= RADIUS {
        None
    } else if distance > 1e-4 {
        Some((gap / distance, RADIUS - distance))
    } else {
        Some((out.0, out.1 + RADIUS))
    }
}

// ---- The tube -----------------------------------------------------------------------------

/// A [`Kind::Drum`]. In its own frame it starts at the origin and runs along -Z.
#[derive(Clone, Copy)]
pub struct Drum {
    pub radius: f32,
    pub length: f32,
    pub rings: i32,
    pub sides: i32,
    pub rate: f32,
    home: Transform,
    holes: u32,
    seed: i16,
}

impl Drum {
    pub fn new(p: &Piece) -> Self {
        let (radius, length, rise) = (p.m(0), p.m(1), p.m(2));
        let along = Vec3::new(0.0, rise, -length);
        let base = p.transform();
        Self {
            radius,
            length: along.length(),
            rings: (along.length() / 2.5).round().max(1.0) as i32,
            sides: (TAU * radius / 2.2).round().clamp(8.0, 40.0) as i32,
            rate: rate(p.p[3], p.p[6]),
            home: Transform { translation: base * (Vec3::Y * radius), rotation: base.rotation * Quat::from_rotation_x(rise.atan2(length)), scale: Vec3::ONE },
            holes: p.p[4] as u32,
            seed: p.p[5],
        }
    }

    pub fn pose(&self, time: f32) -> Transform {
        Transform { rotation: self.home.rotation * Quat::from_rotation_z(self.rate * time), ..self.home }
    }

    /// No panel there. Never at the ends, and never two side by side.
    pub fn gone(&self, ring: i32, side: i32) -> bool {
        if ring < 1 || ring >= self.rings - 1 || self.holes == 0 {
            return false;
        }
        let of = |r: i32, s: i32| dice(self.seed, r, s.rem_euclid(self.sides));
        let me = of(ring, side);
        me % 1000 < self.holes * 55 && [(0, 1), (0, -1), (1, 0), (-1, 0)].iter().all(|(r, s)| {
            let other = of(ring + r, side + s);
            other % 1000 > me % 1000 || other % 1000 == me % 1000 && other > me
        })
    }

    /// (How far along, the way round from the bottom at rest, how far from the middle.)
    fn polar(local: Vec3) -> (f32, f32, f32) {
        (-local.z, local.x.atan2(-local.y), local.x.hypot(local.y))
    }

    fn point(along: f32, a: f32, r: f32) -> Vec3 {
        Vec3::new(a.sin() * r, -a.cos() * r, -along)
    }

    fn cell(&self, along: f32, a: f32) -> (i32, i32) {
        ((along / self.length * self.rings as f32).floor() as i32, (a.rem_euclid(TAU) / TAU * self.sides as f32).floor() as i32 % self.sides)
    }

    /// Whether there is nothing to roll on `along` it, `round` from the lowest line, at `time`.
    pub fn open(&self, along: f32, round: f32, time: f32) -> bool {
        let (ring, side) = self.cell(along, round - self.rate * time);
        self.gone(ring, side)
    }

    /// How far along it a point is, and how far round from its lowest line.
    pub fn place(&self, at: Vec3) -> (f32, f32, f32) {
        Self::polar(self.home.rotation.inverse() * (at - self.home.translation))
    }

    pub fn touches(&self, at: Vec3, time: f32, mut out: impl FnMut(Touch)) {
        let (along, _, r) = self.place(at);
        if along < -RADIUS || along > self.length + RADIUS || r < self.radius - RADIUS || r > self.radius + SLAB + RADIUS {
            return;
        }
        let pose = self.pose(time);
        let local = pose.rotation.inverse() * (at - pose.translation);
        let (along, a, r) = Self::polar(local);
        let (ring, side) = self.cell(along.clamp(0.0, self.length - 1e-3), a);
        let (long, wide) = (self.length / self.rings as f32, TAU / self.sides as f32);
        for dr in -1..=1 {
            for ds in -1..=1 {
                let (i, j) = (ring + dr, side + ds);
                if i < 0 || i >= self.rings || self.gone(i, j) {
                    continue;
                }
                let middle = (j as f32 + 0.5) * wide;
                let near_a = middle + wrap(a - middle).clamp(-wide * 0.5, wide * 0.5);
                let near = Self::point(along.clamp(i as f32 * long, (i + 1) as f32 * long), near_a, r.clamp(self.radius, self.radius + SLAB));
                let inward = Self::point(0.0, a, -1.0);
                let (inside, outside) = (r - self.radius, self.radius + SLAB - r);
                if let Some((normal, depth)) = touch(local, near, if inside < outside { (inward, inside) } else { (-inward, outside) }) {
                    out(Touch { depth, normal: pose.rotation * normal, velocity: pose.rotation * (Vec3::Z * self.rate).cross(near) });
                }
            }
        }
    }

    /// Where a ray from inside meets the wall, as if it had no holes: a camera should not
    /// jump out through every one that passes.
    pub fn ray(&self, from: Vec3, dir: Vec3) -> Option<f32> {
        let back = self.home.rotation.inverse();
        let (o, d) = (back * (from - self.home.translation), back * dir);
        let (a, b, c) = (d.xy().length_squared(), o.xy().dot(d.xy()), o.xy().length_squared() - self.radius * self.radius);
        if c > 0.0 || a < 1e-6 {
            return None;
        }
        let t = (-b + (b * b - a * c).sqrt()) / a;
        (0.0..self.length).contains(&-(o.z + d.z * t)).then_some(t)
    }

    /// Two kinds of panel, turn about, and the rims of the holes.
    pub fn build(&self, skin: Skin, tint: u8) -> [Patch; 3] {
        let mut out = [Patch::new(skin), Patch::new(Skin::Accent), Patch::new(Skin::Trim)];
        out[0].tint = tint;
        out[1].tint = tint;
        let (long, wide) = (self.length / self.rings as f32, TAU / self.sides as f32);
        const CUTS: i32 = 2;
        for ring in 0..self.rings {
            for side in 0..self.sides {
                if self.gone(ring, side) {
                    continue;
                }
                let (z0, z1) = (ring as f32 * long, (ring + 1) as f32 * long);
                let body = &mut out[((ring + side) % 2) as usize];
                let (r0, r1) = (self.radius, self.radius + SLAB);
                for k in 0..CUTS {
                    let (a0, a1) = ((side as f32 + k as f32 / CUTS as f32) * wide, (side as f32 + (k + 1) as f32 / CUTS as f32) * wide);
                    let c = |z: f32, a: f32, r: f32, way: f32| (Self::point(z, a, r), Self::point(0.0, a, way), Vec2::new(a * self.radius, z) * 0.5);
                    body.quad([c(z0, a0, r0, -1.0), c(z0, a1, r0, -1.0), c(z1, a1, r0, -1.0), c(z1, a0, r0, -1.0)]);
                    // (The outside is only seen from far away.)
                    if k == 0 {
                        let a1 = (side + 1) as f32 * wide;
                        body.quad([c(z0, a1, r1, 1.0), c(z0, a0, r1, 1.0), c(z1, a0, r1, 1.0), c(z1, a1, r1, 1.0)]);
                    }
                }
                // The cut sides, where one shows.
                let rim = &mut out[2];
                for (open, z, n) in [(ring == 0 || self.gone(ring - 1, side), z0, Vec3::Z), (ring == self.rings - 1 || self.gone(ring + 1, side), z1, Vec3::NEG_Z)] {
                    if !open {
                        continue;
                    }
                    for k in 0..CUTS {
                        let (a0, a1) = ((side as f32 + k as f32 / CUTS as f32) * wide, (side as f32 + (k + 1) as f32 / CUTS as f32) * wide);
                        let c = |a: f32, r: f32| (Self::point(z, a, r), n, Vec2::new(a, r));
                        rim.quad(if n.z > 0.0 { [c(a0, r1), c(a1, r1), c(a1, r0), c(a0, r0)] } else { [c(a1, r1), c(a0, r1), c(a0, r0), c(a1, r0)] });
                    }
                }
                for (open, a, s) in [(self.gone(ring, side - 1), side as f32 * wide, -1.0), (self.gone(ring, side + 1), (side + 1) as f32 * wide, 1.0)] {
                    if !open {
                        continue;
                    }
                    let n = Vec3::new(a.cos(), a.sin(), 0.0) * s;
                    let c = |z: f32, r: f32| (Self::point(z, a, r), n, Vec2::new(z, r));
                    rim.quad(if s > 0.0 { [c(z0, r0), c(z0, r1), c(z1, r1), c(z1, r0)] } else { [c(z0, r1), c(z0, r0), c(z1, r0), c(z1, r1)] });
                }
            }
        }
        out
    }
}

// ---- The shaft ----------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slice {
    Floor,
    Gap,
    /// Do not touch.
    Hot,
}

/// A [`Kind::Sieve`]: a round floor with gaps, and the glass round the room above it.
#[derive(Clone, Copy)]
pub struct Sieve {
    pub radius: f32,
    pub wall: f32,
    pub rate: f32,
    pub at: Vec3,
    pub slices: [Slice; SLICES as usize],
}

impl Sieve {
    pub fn new(p: &Piece) -> Self {
        let mut slices = [Slice::Floor; SLICES as usize];
        let (gaps, hot) = (p.p[3].max(1) as i32, p.p[4] as i32);
        let first = (dice(p.p[5], 0, 0) % SLICES as u32) as i32;
        for g in 0..gaps {
            let at = first + g * SLICES / gaps;
            for k in 0..2 {
                slices[(at + k).rem_euclid(SLICES) as usize] = Slice::Gap;
            }
        }
        // Hot ones only on one side of a gap, so there is always a cool way to it.
        for h in 0..hot.min(gaps * 2) {
            let at = first + (h % gaps) * SLICES / gaps + 2 + h / gaps;
            let slot = &mut slices[at.rem_euclid(SLICES) as usize];
            let after = (at + 1).rem_euclid(SLICES) as usize;
            if *slot == Slice::Floor && after as i32 != first {
                *slot = Slice::Hot;
            }
        }
        Self { radius: p.m(0), wall: p.m(1), rate: rate(p.p[2], p.p[6]), at: p.pos(), slices }
    }

    pub fn pose(&self, time: f32) -> Transform {
        Transform::from_translation(self.at).with_rotation(Quat::from_rotation_y(self.rate * time))
    }

    /// (The way round, how far out.)
    fn polar(local: Vec3) -> (f32, f32) {
        (local.x.atan2(-local.z), local.x.hypot(local.z))
    }

    pub fn point(a: f32, r: f32, y: f32) -> Vec3 {
        Vec3::new(a.sin() * r, y, -a.cos() * r)
    }

    /// Which slice is under (or over) `at`.
    pub fn slice(&self, at: Vec3, time: f32) -> usize {
        // (Turning about +Y takes the way round backwards.)
        let a = Self::polar(at - self.at).0 + self.rate * time;
        (a.rem_euclid(TAU) / TAU * SLICES as f32) as usize % SLICES as usize
    }

    /// The way round of the middle of a slice, as the world sees it.
    pub fn middle(&self, slice: usize, time: f32) -> f32 {
        (slice as f32 + 0.5) / SLICES as f32 * TAU - self.rate * time
    }

    pub fn holds(&self, at: Vec3) -> bool {
        let local = at - self.at;
        (-1.0..self.wall + 0.5).contains(&local.y) && local.xz().length() < self.radius
    }

    pub fn touches(&self, at: Vec3, time: f32, mut out: impl FnMut(Touch)) {
        let local = at - self.at;
        let (a, r) = Self::polar(local);
        if r > self.radius + RADIUS + 0.2 || local.y < -FLOOR - RADIUS || local.y > self.wall + RADIUS {
            return;
        }
        let away = Self::point(a, 1.0, 0.0);
        if (0.0..self.wall).contains(&local.y) {
            // The glass, from either side, and the post.
            let gap = r - self.radius;
            if gap.abs() < RADIUS {
                out(Touch { depth: RADIUS - gap.abs(), normal: if gap < 0.0 { -away } else { away }, velocity: Vec3::ZERO });
            }
            if r < POST + RADIUS {
                out(Touch { depth: POST + RADIUS - r, normal: if r > 1e-3 { away } else { Vec3::X }, velocity: Vec3::ZERO });
            }
        }
        let wide = TAU / SLICES as f32;
        let mine = self.slice(at, time) as i32;
        for ds in -1..=1 {
            let j = (mine + ds).rem_euclid(SLICES) as usize;
            if self.slices[j] == Slice::Gap {
                continue;
            }
            let middle = self.middle(j, time);
            let near_a = middle + wrap(a - middle).clamp(-wide * 0.5, wide * 0.5);
            let near = Self::point(near_a, r.min(self.radius), local.y.clamp(-FLOOR, 0.0));
            if let Some((normal, depth)) = touch(local, near, if local.y > -FLOOR * 0.5 { (Vec3::Y, -local.y) } else { (Vec3::NEG_Y, local.y + FLOOR) }) {
                out(Touch { depth, normal, velocity: (Vec3::Y * self.rate).cross(near) });
            }
        }
    }

    /// Cool slices of two colors, hot ones, and the rims of the gaps.
    pub fn build(&self, skin: Skin, tint: u8) -> [Patch; 4] {
        let mut out = [Patch::new(skin), Patch::new(Skin::Accent), Patch::new(Skin::Trim), Patch::new(Skin::Trim)];
        out[0].tint = tint;
        out[1].tint = tint;
        let wide = TAU / SLICES as f32;
        const CUTS: usize = 3;
        for (j, slice) in self.slices.iter().enumerate() {
            let body = match slice {
                Slice::Gap => continue,
                Slice::Hot => 2,
                Slice::Floor => j % 2,
            };
            for k in 0..CUTS {
                let (a0, a1) = ((j as f32 + k as f32 / CUTS as f32) * wide, (j as f32 + (k + 1) as f32 / CUTS as f32) * wide);
                let c = |a: f32, r: f32, y: f32, n: Vec3| (Self::point(a, r, y), n, Self::point(a, r, 0.0).xz() * 0.5);
                let (r0, r1) = (0.05, self.radius - 0.03);
                out[body].quad([c(a0, r0, 0.0, Vec3::Y), c(a1, r0, 0.0, Vec3::Y), c(a1, r1, 0.0, Vec3::Y), c(a0, r1, 0.0, Vec3::Y)]);
                out[body].quad([c(a1, r0, -FLOOR, Vec3::NEG_Y), c(a0, r0, -FLOOR, Vec3::NEG_Y), c(a0, r1, -FLOOR, Vec3::NEG_Y), c(a1, r1, -FLOOR, Vec3::NEG_Y)]);
                let e = |a: f32, y: f32| (Self::point(a, r1, y), Self::point(a, 1.0, 0.0), Vec2::new(a * r1, y) * 0.5);
                out[body].quad([e(a1, -FLOOR), e(a0, -FLOOR), e(a0, 0.0), e(a1, 0.0)]);
            }
            for (step, a, s) in [(SLICES as usize - 1, j as f32 * wide, -1.0), (1, (j + 1) as f32 * wide, 1.0)] {
                if self.slices[(j + step) % SLICES as usize] != Slice::Gap {
                    continue;
                }
                let n = Vec3::new(a.cos(), 0.0, a.sin()) * s;
                let c = |r: f32, y: f32| (Self::point(a, r, y), n, Vec2::new(r, y));
                let (r0, r1) = (0.05, self.radius - 0.03);
                out[3].quad(if s > 0.0 { [c(r0, -FLOOR), c(r1, -FLOOR), c(r1, 0.0), c(r0, 0.0)] } else { [c(r1, -FLOOR), c(r0, -FLOOR), c(r0, 0.0), c(r1, 0.0)] });
            }
        }
        out
    }

    /// The glass. (Its paint shows from both sides.)
    pub fn glass(&self) -> Patch {
        let mut out = Patch::new(Skin::Trim);
        const N: usize = 32;
        for k in 0..N {
            let (a0, a1) = (k as f32 / N as f32 * TAU, (k + 1) as f32 / N as f32 * TAU);
            let c = |a: f32, y: f32, s: f32| (Self::point(a, self.radius, y), Self::point(a, s, 0.0), Vec2::new(a, y));
            let h = self.wall;
            out.quad([c(a1, 0.0, 1.0), c(a0, 0.0, 1.0), c(a0, h, 1.0), c(a1, h, 1.0)]);
        }
        out
    }
}

/// Whether [`crate::physics`] should ask this module about a piece.
pub fn twists(kind: Kind) -> bool {
    matches!(kind, Kind::Drum | Kind::Sieve)
}

/// Where it stands, for drawing.
pub fn pose(p: &Piece, time: f32) -> Transform {
    if p.kind == Kind::Drum { Drum::new(p).pose(time) } else { Sieve::new(p).pose(time) }
}

pub fn touches(p: &Piece, at: Vec3, time: f32, out: impl FnMut(Touch)) {
    if p.kind == Kind::Drum { Drum::new(p).touches(at, time, out) } else { Sieve::new(p).touches(at, time, out) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn faces(patch: &Patch) {
        for t in patch.indices.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|i| patch.positions[t[i] as usize]);
            let face = (b - a).cross(c - a).normalize();
            for i in t {
                assert!(face.dot(patch.normals[*i as usize]) > 0.7, "{:?}: face {face} normal {}", patch.skin, patch.normals[*i as usize]);
            }
        }
    }

    #[test]
    fn panels_face_outwards_and_holes_keep_apart() {
        for seed in 0..12 {
            let mut p = Piece::new(Kind::Drum, IVec3::ZERO);
            (p.p[4], p.p[5]) = (9, seed);
            let d = Drum::new(&p);
            d.build(Skin::Track, 0).iter().for_each(faces);
            let mut holes = 0;
            for ring in 0..d.rings {
                for side in 0..d.sides {
                    if d.gone(ring, side) {
                        holes += 1;
                        assert!(![(0, 1), (1, 0), (0, -1), (-1, 0)].iter().any(|(r, s)| d.gone(ring + r, side + s)));
                    }
                }
            }
            assert!(holes > 5, "{holes}");
            let mut p = Piece::new(Kind::Sieve, IVec3::ZERO);
            p.p[5] = seed;
            for gaps in 1..=4 {
                for hot in 0..=6 {
                    (p.p[3], p.p[4]) = (gaps, hot);
                    let s = Sieve::new(&p);
                    s.build(Skin::Track, 0).iter().for_each(faces);
                    faces(&s.glass());
                    // Every cool slice has a cool way round to a gap.
                    for from in 0..SLICES as usize {
                        let way = |step: usize| (1..SLICES as usize).map(|k| s.slices[(from + k * step) % SLICES as usize]).find(|s| *s != Slice::Floor);
                        assert!(s.slices[from] != Slice::Floor || way(1) == Some(Slice::Gap) || way(SLICES as usize - 1) == Some(Slice::Gap), "{gaps} {hot} {:?}", s.slices);
                    }
                }
            }
        }
    }
}
