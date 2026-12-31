//! Interiors: lined walls, ceilings and floors that read apart, and rooms furnished by what they
//! are for - living rooms, kitchens, bedrooms, bathrooms, offices, shops and stores.
//!
//! The rules from `shapes` hold: what you could hide behind (a sofa, a counter, a bed, a
//! wardrobe, shelving) is a solid block, marked as furniture so [`World::clear_doorways`] can take
//! it out of a doorway's way; everything small on or around it - cushions, books, a lamp, the
//! tap, the rug - is dressing laid on that furniture, and goes with it. Rugs are flat decals with
//! no collision.
//!
//! A [`Layout`] knows a room's doors and windows and what already stands in it, so a wardrobe
//! never covers a window, nothing blocks a door, and things are placed as people place them: the
//! sofa faces the fire or the television, the dining table has room for its chairs.

use super::{Block, DOOR_KEEP_SIDE, World};
use crate::{collide::Aabb, model::{Paint, Shape}, rng::Rng};
use glam::{Quat, Vec2, Vec3};

/// The least [`Paint::contrast`] between a room's floor and its walls.
pub(crate) const FLOOR_CONTRAST: f32 = 85.0;
/// Height of the panelling round the foot of a lined wall.
const DADO: f32 = 0.98;
/// Free floor kept between big pieces standing out in a room, wide enough to walk.
const AISLE: f32 = 0.85;

/// What a room is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RoomKind {
    Living,
    Kitchen,
    Bedroom,
    Bathroom,
    Office,
    Shop,
    Store,
}

/// A room's clear floor between its walls' inner faces, at floor level `y`, `h` high.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Room {
    pub x0: f32,
    pub x1: f32,
    pub z0: f32,
    pub z1: f32,
    pub y: f32,
    pub h: f32,
}

impl Room {
    fn w(&self) -> f32 {
        self.x1 - self.x0
    }
    fn d(&self) -> f32 {
        self.z1 - self.z0
    }
    fn centre(&self) -> Vec2 {
        Vec2::new((self.x0 + self.x1) * 0.5, (self.z0 + self.z1) * 0.5)
    }
    /// The length of wall `side` (south, west, east, north).
    fn wall_len(&self, side: usize) -> f32 {
        if side == 0 || side == 3 { self.w() } else { self.d() }
    }
    /// How far the room reaches out from wall `side`.
    fn reach(&self, side: usize) -> f32 {
        self.wall_len(if side == 0 || side == 3 { 1 } else { 0 })
    }
    /// The spot `t` metres along wall `side`, facing into the room.
    fn at_wall(&self, side: usize, t: f32) -> Spot {
        let (p, face) = match side {
            0 => (Vec2::new(self.x0 + t, self.z0), Vec2::Y),
            1 => (Vec2::new(self.x0, self.z0 + t), Vec2::X),
            2 => (Vec2::new(self.x1, self.z0 + t), Vec2::NEG_X),
            _ => (Vec2::new(self.x0 + t, self.z1), Vec2::NEG_Y),
        };
        Spot { p, face, y: self.y }
    }
}

/// Where a piece stands: the middle of its back, on the floor, and the way it faces.
#[derive(Clone, Copy, Debug)]
struct Spot {
    p: Vec2,
    face: Vec2,
    y: f32,
}

impl Spot {
    /// `side` metres across, `up` above the floor, `out` from the back.
    fn at(&self, side: f32, up: f32, out: f32) -> Vec3 {
        let q = self.p + self.face * out + across(self.face) * side;
        Vec3::new(q.x, self.y + up, q.y)
    }
    /// The size of something `w` across, `h` tall and `d` deep, in the world's axes.
    fn size(&self, w: f32, h: f32, d: f32) -> Vec3 {
        let f = footprint(self.face, w, d);
        Vec3::new(f.x * 2.0, h, f.y * 2.0)
    }
    fn moved(&self, side: f32, out: f32) -> Spot {
        Spot { p: self.p + self.face * out + across(self.face) * side, ..*self }
    }
    fn turned(&self) -> Spot {
        Spot { face: -self.face, ..*self }
    }
    /// The ground a piece `w` by `d` covers.
    fn rect(&self, w: f32, d: f32) -> (Vec2, Vec2) {
        let (c, h) = (self.p + self.face * d * 0.5, footprint(self.face, w, d));
        (c - h, c + h)
    }
}

/// Half extents on the ground of something `width` wide along the wall and `depth` deep, facing `face`.
fn footprint(face: Vec2, width: f32, depth: f32) -> Vec2 {
    if face.x.abs() > 0.5 { Vec2::new(depth * 0.5, width * 0.5) } else { Vec2::new(width * 0.5, depth * 0.5) }
}

/// Across `face` (along the wall), as a unit vector.
fn across(face: Vec2) -> Vec2 {
    Vec2::new(-face.y, face.x)
}

fn overlap(a: (Vec2, Vec2), b: (Vec2, Vec2), gap: f32) -> bool {
    a.0.x < b.1.x + gap && a.1.x > b.0.x - gap && a.0.y < b.1.y + gap && a.1.y > b.0.y - gap
}

/// A room being furnished: what must stay clear and what already stands where.
struct Layout {
    room: Room,
    /// Walls something may stand against, the longest first.
    walls: Vec<usize>,
    doors: Vec<(Vec2, Vec2)>,
    /// Windows and doors along each wall, metres from its start.
    windows: [Vec<(f32, f32)>; 4],
    openings: [Vec<(f32, f32)>; 4],
    /// Runs of each wall with something tall in front.
    tall: [Vec<(f32, f32)>; 4],
    taken: Vec<(Vec2, Vec2)>,
}

impl Layout {
    fn inside(&self, r: (Vec2, Vec2)) -> bool {
        r.0.x > self.room.x0 - 0.01 && r.1.x < self.room.x1 + 0.01 && r.0.y > self.room.z0 - 0.01 && r.1.y < self.room.z1 + 0.01
    }
    fn free(&self, r: (Vec2, Vec2), gap: f32) -> bool {
        self.inside(r) && !self.doors.iter().any(|d| overlap(r, *d, 0.0)) && !self.taken.iter().any(|t| overlap(r, *t, gap))
    }

    /// A free stretch of wall `side` for a piece `w` by `d` with `clear` metres of floor in
    /// front of it, nearest to `want` (0..1 along the wall). Tall pieces keep off the windows.
    fn against(&mut self, side: usize, w: f32, d: f32, tall: bool, want: f32, clear: f32) -> Option<Spot> {
        let len = self.room.wall_len(side);
        if len < w + 0.1 {
            return None;
        }
        let (lo, hi) = (w * 0.5 + 0.05, len - w * 0.5 - 0.05);
        let ideal = (want * len).clamp(lo, hi);
        for step in 0..400 {
            // Outward from the ideal, both ways in turn.
            let t = ideal + if step % 2 == 0 { 1.0 } else { -1.0 } * (step as f32 * 0.5).ceil() * 0.12;
            if t < lo || t > hi {
                continue;
            }
            let (a, b) = (t - w * 0.5, t + w * 0.5);
            let blocked = self.openings[side].iter().any(|o| a < o.1 + 0.05 && b > o.0 - 0.05) || tall && self.windows[side].iter().any(|o| a < o.1 && b > o.0);
            let spot = self.room.at_wall(side, t);
            if blocked || !self.free(spot.rect(w, d), 0.04) || !self.free(spot.rect(w, d + clear), 0.0) {
                continue;
            }
            self.taken.push(spot.rect(w, d));
            if tall {
                self.tall[side].push((a, b));
            }
            return Some(spot);
        }
        None
    }

    /// [`Self::against`] whichever wall takes it first.
    fn anywhere(&mut self, w: f32, d: f32, tall: bool, want: f32, clear: f32) -> Option<Spot> {
        self.walls.clone().into_iter().find_map(|side| self.against(side, w, d, tall, want, clear))
    }

    /// A free patch of floor out in the room for something `w` (x) by `d` (z), with an aisle round it.
    fn floor(&mut self, w: f32, d: f32, gap: f32) -> Option<Vec2> {
        let half = Vec2::new(w, d) * 0.5;
        let c = self.room.centre();
        let mut best: Option<(f32, Vec2)> = None;
        let (nx, nz) = ((self.room.w() / 0.3) as i32, (self.room.d() / 0.3) as i32);
        for i in 0..=nx {
            for j in 0..=nz {
                let p = Vec2::new(self.room.x0 + i as f32 * 0.3, self.room.z0 + j as f32 * 0.3);
                let score = p.distance_squared(c);
                if best.is_none_or(|b| score < b.0) && self.free((p - half, p + half), gap) {
                    best = Some((score, p));
                }
            }
        }
        let (_, p) = best?;
        self.taken.push((p - half, p + half));
        Some(p)
    }

    /// A bare stretch of wall at least `w` wide to hang something on: (side, metres along).
    fn bare(&mut self, w: f32) -> Option<(usize, f32)> {
        for side in self.walls.clone() {
            let len = self.room.wall_len(side);
            let mut t = w * 0.5 + 0.3;
            while t < len - w * 0.5 - 0.3 {
                let (a, b) = (t - w * 0.5 - 0.1, t + w * 0.5 + 0.1);
                let hit = |list: &[(f32, f32)]| list.iter().any(|o| a < o.1 && b > o.0);
                if !hit(&self.openings[side]) && !hit(&self.windows[side]) && !hit(&self.tall[side]) {
                    self.tall[side].push((a - 0.5, b + 0.5));
                    return Some((side, t));
                }
                t += 0.2;
            }
        }
        None
    }
}

/// The finish on the inside of a building's walls: paper or paint over panelling.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Lining {
    pub upper: Paint,
    pub dado: Paint,
    pub rail: Paint,
}

impl Lining {
    pub(crate) fn pick(rng: &mut Rng, home: bool) -> Self {
        let (upper, dado, rail) = if home {
            *rng.pick(&[
                (Paint::Ivory, Paint::Sage, Paint::Porcelain),
                (Paint::Sage, Paint::Ivory, Paint::Porcelain),
                (Paint::Haze, Paint::Ivory, Paint::Porcelain),
                (Paint::Blush, Paint::Ivory, Paint::Porcelain),
                (Paint::Ivory, Paint::Walnut, Paint::Walnut),
                (Paint::Ivory, Paint::Haze, Paint::Porcelain),
            ]).unwrap_or(&(Paint::Ivory, Paint::Sage, Paint::Porcelain))
        } else {
            *rng.pick(&[(Paint::Ivory, Paint::Haze, Paint::Oak), (Paint::Ivory, Paint::Sage, Paint::Oak), (Paint::Haze, Paint::Ivory, Paint::Walnut)]).unwrap_or(&(Paint::Ivory, Paint::Haze, Paint::Oak))
        };
        Self { upper, dado, rail }
    }
}

impl World {
    /// The floor finish for a room walled in `walls`: `wanted`, unless that is too close to the
    /// walls to tell apart, then the first of the others that is not.
    pub(crate) fn floor_finish(wanted: Paint, walls: &[Paint]) -> Paint {
        let ok = |f: Paint| walls.iter().all(|w| f.contrast(*w) >= FLOOR_CONTRAST);
        let options = [wanted, Paint::Planks, Paint::Wood, Paint::Tile, Paint::Carpet, Paint::Lino, Paint::Slate, Paint::Cream];
        options.into_iter().find(|f| ok(*f)).unwrap_or_else(|| {
            options.into_iter().max_by(|a, b| {
                let worst = |f: Paint| walls.iter().map(|w| f.contrast(*w)).fold(f32::MAX, f32::min);
                worst(*a).total_cmp(&worst(*b))
            }).unwrap_or(wanted)
        })
    }

    /// Records a room's floor and walls (see [`World::rooms`]).
    pub(crate) fn note_room(&mut self, floor: Paint, walls: Paint) {
        self.rooms.push((floor, walls));
    }

    /// Lines one face of a wall built by [`World::wall`]: panelling below a rail, paper above, a
    /// moulding along the ceiling. `plane` is where the face stands and `into` (+1 or -1) the way
    /// it looks; the rest is as given to the wall, `clip` its visible stretch.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn line_wall(&mut self, along_x: bool, plane: f32, into: f32, start: f32, length: f32, clip: (f32, f32), base: f32, height: f32, openings: &[(f32, f32, f32, f32)], lining: Lining) {
        let mut panel = |a: f32, b: f32, y0: f32, y1: f32, thick: f32, paint: Paint| {
            let (a, b) = ((start + a).max(clip.0), (start + b).min(clip.1));
            if b - a < 0.02 || y1 - y0 < 0.02 {
                return;
            }
            let (p, q) = (plane, plane + into * thick);
            let (lo, hi) = if along_x { (Vec3::new(a, base + y0, p.min(q)), Vec3::new(b, base + y1, p.max(q))) } else { (Vec3::new(p.min(q), base + y0, a), Vec3::new(p.max(q), base + y1, b)) };
            self.trim(lo, hi, paint);
        };
        for (u0, u1, y0, y1) in super::wall_pieces(openings, length, height) {
            panel(u0, u1, y0, y1.min(DADO), 0.012, lining.dado);
            panel(u0, u1, y0.max(DADO), y1, 0.012, lining.upper);
            if y0 < DADO - 0.05 && y1 > DADO + 0.05 {
                panel(u0, u1, DADO - 0.035, DADO + 0.035, 0.03, lining.rail);
            }
        }
        panel(0.0, length, height - 0.09, height, 0.05, lining.rail);
    }

    // --- The makings of a piece -------------------------------------------------------------

    /// A solid block of furniture, marked as such, down to the floor. One raised on legs is seen
    /// from `ys.0` up: nothing hides under it, and nobody crawls through its legs.
    fn body(&mut self, s: &Spot, side: f32, out: f32, w: f32, d: f32, ys: (f32, f32), paint: Paint, hidden: bool) {
        let raised = ys.0 > 0.0;
        if raised && !hidden {
            self.put(s, (side, (ys.0 + ys.1) * 0.5, out), (w, ys.1 - ys.0, d), paint);
        }
        let from = self.blocks.len();
        let (c, h) = (s.at(side, 0.0, out), s.size(w, 0.0, d) * 0.5);
        self.blocks.push(Block { aabb: Aabb::span(Vec3::new(c.x - h.x, s.y, c.z - h.z), Vec3::new(c.x + h.x, s.y + ys.1, c.z + h.z)), paint, solid: true, hidden: hidden || raised });
        self.mark_furniture(from);
    }

    /// Dressing on a piece: a box `size` (across, up, out) centred at `at` (same axes).
    fn put(&mut self, s: &Spot, at: (f32, f32, f32), size: (f32, f32, f32), paint: Paint) {
        self.put_shape(s, Shape::Cube, at, size, paint);
    }

    fn put_shape(&mut self, s: &Spot, shape: Shape, at: (f32, f32, f32), size: (f32, f32, f32), paint: Paint) {
        let from = self.dressing.len();
        self.trim_part(shape, paint, s.at(at.0, at.1, at.2), s.size(size.0, size.1, size.2), Quat::IDENTITY);
        self.mark_furniture_dressing(from);
    }

    /// Four legs under something `w` by `d`, `h` high.
    fn legs(&mut self, s: &Spot, side: f32, out: f32, w: f32, d: f32, h: f32, paint: Paint) {
        for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            self.put(s, (side + a * (w * 0.5 - 0.04), h * 0.5, out + b * (d * 0.5 - 0.04)), (0.06, h, 0.06), paint);
        }
    }

    /// A rug: a flat decal with a border, no collision.
    pub(crate) fn rug(&mut self, c: Vec2, half: Vec2, y: f32, field: Paint, border: Paint) {
        self.trim_at(Vec3::new(c.x, y + 0.017, c.y), Vec3::new(half.x, 0.005, half.y), border);
        self.trim_at(Vec3::new(c.x, y + 0.024, c.y), Vec3::new(half.x - 0.09, 0.004, half.y - 0.09), field);
        self.trim_at(Vec3::new(c.x, y + 0.029, c.y), Vec3::new(half.x - 0.2, 0.003, half.y - 0.2), border);
        self.trim_at(Vec3::new(c.x, y + 0.034, c.y), Vec3::new(half.x - 0.24, 0.003, half.y - 0.24), field);
        // A row of diamonds down the middle.
        let along_x = half.x >= half.y;
        let long = half.x.max(half.y) - 0.5;
        let n = (long / 0.45).floor() as i32;
        for k in -n..=n {
            let o = k as f32 * 0.45;
            let at = Vec3::new(c.x + if along_x { o } else { 0.0 }, y + 0.038, c.y + if along_x { 0.0 } else { o });
            self.trim_part(Shape::Cube, border, at, Vec3::new(0.16, 0.005, 0.16), Quat::from_rotation_y(std::f32::consts::FRAC_PI_4));
        }
    }

    /// A tiled patch of floor.
    fn tiles(&mut self, lo: Vec2, hi: Vec2, y: f32, paint: Paint) {
        self.trim(Vec3::new(lo.x, y + 0.02, lo.y), Vec3::new(hi.x, y + 0.028, hi.y), paint);
    }

    // --- Pieces ---------------------------------------------------------------------------

    /// A sofa (or, narrow, an armchair): a plump seat and back on short legs, arms, a cushion.
    fn sofa(&mut self, rng: &mut Rng, s: &Spot, w: f32, cloth: Paint) {
        self.body(s, 0.0, 0.5, w, 0.78, (0.1, 0.42), cloth, false);
        self.body(s, 0.0, 0.16, w - 0.02, 0.26, (0.1, 0.86), cloth, false);
        self.legs(s, 0.0, 0.46, w - 0.1, 0.8, 0.1, Paint::Walnut);
        for a in [-1.0, 1.0] {
            self.put(s, (a * (w * 0.5 - 0.09), 0.38, 0.47), (0.2, 0.52, 0.86), cloth);
            self.put(s, (a * (w * 0.5 - 0.09), 0.65, 0.47), (0.23, 0.05, 0.88), cloth);
        }
        let seat = w - 0.38;
        let n = (seat / 0.62).round().max(1.0) as usize;
        for i in 0..n {
            let at = ((i as f32 + 0.5) / n as f32 - 0.5) * seat;
            self.put(s, (at, 0.47, 0.56), (seat / n as f32 - 0.03, 0.12, 0.66), cloth);
            self.put(s, (at, 0.71, 0.33), (seat / n as f32 - 0.05, 0.36, 0.14), cloth);
        }
        let accent = *rng.pick(&[Paint::Ochre, Paint::Linen, Paint::Rose, Paint::Petrol]).unwrap_or(&Paint::Linen);
        self.put(s, (seat * 0.5 - 0.2, 0.68, 0.46), (0.36, 0.32, 0.12), accent);
        if n > 1 {
            self.put(s, (-seat * 0.5 + 0.2, 0.68, 0.46), (0.36, 0.32, 0.12), accent);
            // A throw over one arm.
            self.put(s, (-w * 0.5 + 0.09, 0.6, 0.5), (0.25, 0.2, 0.4), accent);
        }
    }

    /// A table on legs with its top `h` high; the top is solid.
    fn table(&mut self, s: &Spot, w: f32, d: f32, h: f32, top: Paint, legs: Paint) {
        self.body(s, 0.0, 0.0, w, d, (h - 0.06, h), top, false);
        self.put(s, (0.0, h - 0.1, 0.0), (w - 0.14, 0.09, d - 0.14), legs);
        self.legs(s, 0.0, 0.0, w - 0.06, d - 0.06, h - 0.06, legs);
    }

    /// A low table with a book, a mug and a plant on it.
    fn coffee_table(&mut self, s: &Spot) {
        self.table(s, 1.15, 0.6, 0.42, Paint::Oak, Paint::Walnut);
        self.put(s, (0.0, 0.16, 0.0), (1.0, 0.03, 0.46), Paint::Oak);
        self.put(s, (-0.25, 0.19, 0.0), (0.34, 0.05, 0.26), Paint::Navy);
        self.put(s, (-0.3, 0.44, 0.06), (0.3, 0.035, 0.22), Paint::Coral);
        self.put(s, (-0.28, 0.47, 0.05), (0.26, 0.03, 0.19), Paint::Linen);
        self.put_shape(s, Shape::Cylinder, (0.12, 0.47, -0.12), (0.08, 0.1, 0.08), Paint::Porcelain);
        self.put_shape(s, Shape::Cylinder, (0.38, 0.48, 0.05), (0.16, 0.12, 0.16), Paint::Porcelain);
        self.put_shape(s, Shape::Shard, (0.38, 0.6, 0.05), (0.19, 0.2, 0.19), Paint::LeafLight);
    }

    /// A television on a low stand.
    fn tv(&mut self, s: &Spot) {
        self.body(s, 0.0, 0.23, 1.7, 0.4, (0.08, 0.5), Paint::Walnut, false);
        self.put(s, (0.0, 0.51, 0.23), (1.76, 0.03, 0.44), Paint::Oak);
        self.legs(s, 0.0, 0.23, 1.6, 0.36, 0.08, Paint::Dark);
        for k in [-0.56, 0.0, 0.56] {
            self.put(s, (k, 0.29, 0.435), (0.52, 0.34, 0.012), Paint::Oak);
            self.put(s, (k, 0.4, 0.447), (0.14, 0.02, 0.02), Paint::Gold);
        }
        self.put(s, (0.0, 0.94, 0.16), (1.24, 0.72, 0.05), Paint::Dark);
        self.put(s, (0.0, 0.95, 0.188), (1.16, 0.62, 0.008), Paint::Screen);
        self.put(s, (0.0, 0.55, 0.18), (0.4, 0.05, 0.2), Paint::Dark);
        for a in [-0.75, 0.75] {
            self.put(s, (a, 0.72, 0.2), (0.16, 0.36, 0.2), Paint::Dark);
        }
    }

    /// A fireplace: a brick breast up to the ceiling, a hearth, a mantel and a fire in the grate.
    fn fireplace(&mut self, s: &Spot, h: f32) {
        self.body(s, 0.0, 0.2, 1.6, 0.4, (0.0, h - 0.02), Paint::Brick, false);
        self.put(s, (0.0, 0.05, 0.65), (1.7, 0.08, 0.5), Paint::Slate);
        self.put(s, (0.0, 0.46, 0.402), (0.86, 0.76, 0.02), Paint::Dark);
        for a in [-0.55, 0.55] {
            self.put(s, (a, 0.55, 0.43), (0.18, 1.1, 0.08), Paint::Porcelain);
        }
        self.put(s, (0.0, 1.0, 0.43), (1.28, 0.18, 0.08), Paint::Porcelain);
        self.put(s, (0.0, 1.16, 0.46), (1.6, 0.07, 0.3), Paint::Oak);
        for (a, w) in [(-0.16, 0.5), (0.1, 0.42)] {
            self.put(s, (a, 0.17, 0.47), (w, 0.1, 0.1), Paint::Wood);
        }
        for (a, k) in [(-0.16, 0.3), (0.04, 0.42), (0.2, 0.26)] {
            self.put_shape(s, Shape::Cone, (a, 0.2 + k * 0.5, 0.45), (0.16, k, 0.08), if k > 0.35 { Paint::Glow } else { Paint::Spark });
        }
        // On the mantel: a clock, candles, and a picture over it.
        self.put_shape(s, Shape::Shard, (-0.55, 1.33, 0.46), (0.14, 0.26, 0.14), Paint::Copper);
        self.put(s, (0.0, 1.31, 0.46), (0.22, 0.24, 0.1), Paint::Walnut);
        self.put(s, (0.0, 1.32, 0.515), (0.15, 0.15, 0.01), Paint::Porcelain);
        for a in [0.5, 0.62] {
            self.put(s, (a, 1.28, 0.46), (0.04, 0.17, 0.04), Paint::Porcelain);
            self.put_shape(s, Shape::Shard, (a, 1.4, 0.46), (0.03, 0.06, 0.03), Paint::Glow);
        }
        self.picture(&s.moved(0.0, 0.4), 1.95, 0.8, 0.6, 3);
        self.lights.push(super::MapLight { at: s.at(0.0, 0.7, 0.9), paint: Paint::Glow, intensity: 9_000.0, range: 6.0, flicker: crate::lighting::Flicker::Fire, ..Default::default() });
    }

    /// A framed picture hung on the wall, `up` to its middle: a landscape, a still life, colours.
    fn picture(&mut self, s: &Spot, up: f32, w: f32, h: f32, kind: usize) {
        self.put(s, (0.0, up, 0.03), (w, h, 0.03), if kind.is_multiple_of(2) { Paint::Walnut } else { Paint::Gold });
        self.put(s, (0.0, up, 0.047), (w - 0.07, h - 0.07, 0.012), Paint::Porcelain);
        let (w, h) = (w - 0.17, h - 0.17);
        let mut dab = |a: f32, b: f32, dw: f32, dh: f32, paint: Paint| self.put(s, (a * w, up + b * h, 0.055), (dw * w, dh * h, 0.008), paint);
        match kind % 4 {
            0 => {
                dab(0.0, 0.2, 1.0, 0.6, Paint::Haze);
                dab(0.0, -0.3, 1.0, 0.4, Paint::Leaf);
                dab(-0.2, -0.05, 0.5, 0.2, Paint::Shell);
                dab(0.28, 0.3, 0.14, 0.14, Paint::Mustard);
            }
            1 => {
                dab(0.0, 0.0, 1.0, 1.0, Paint::Navy);
                dab(0.0, -0.32, 1.0, 0.36, Paint::Wood);
                dab(-0.1, 0.0, 0.2, 0.4, Paint::Coral);
                dab(0.2, -0.05, 0.16, 0.24, Paint::Mustard);
            }
            2 => {
                dab(-0.25, 0.0, 0.5, 1.0, Paint::Coral);
                dab(0.25, 0.25, 0.5, 0.5, Paint::Mustard);
                dab(0.25, -0.25, 0.5, 0.5, Paint::Teal);
            }
            _ => {
                dab(0.0, 0.25, 1.0, 0.5, Paint::Blush);
                dab(0.0, -0.25, 1.0, 0.5, Paint::Teal);
                dab(0.1, 0.02, 0.18, 0.3, Paint::Ivory);
                dab(0.1, -0.16, 0.34, 0.08, Paint::Walnut);
            }
        }
    }

    /// A bookcase: open shelves of books and the odd ornament.
    fn bookcase(&mut self, rng: &mut Rng, s: &Spot, w: f32) {
        const H: f32 = 1.95;
        self.body(s, 0.0, 0.18, w, 0.36, (0.0, H), Paint::Walnut, true);
        self.put(s, (0.0, H * 0.5, 0.02), (w, H, 0.03), Paint::Walnut);
        for a in [-1.0, 1.0] {
            self.put(s, (a * (w * 0.5 - 0.02), H * 0.5, 0.18), (0.04, H, 0.36), Paint::Oak);
        }
        for shelf in 0..6 {
            let up = 0.05 + shelf as f32 * 0.38;
            self.put(s, (0.0, up, 0.18), (w - 0.06, 0.035, 0.35), Paint::Oak);
            if shelf == 5 {
                break;
            }
            let mut t = -w * 0.5 + 0.06;
            while t < w * 0.5 - 0.14 {
                if rng.chance(0.12) {
                    self.put_shape(s, Shape::Shard, (t + 0.09, up + 0.13, 0.22), (0.13, 0.2, 0.13), *rng.pick(&[Paint::Copper, Paint::Teal, Paint::Porcelain]).unwrap_or(&Paint::Copper));
                    t += 0.2;
                    continue;
                }
                // Books stand in runs of one height and colour.
                let run = rng.range(0.1, 0.24).min(w * 0.5 - 0.05 - t);
                let paint = *rng.pick(&[Paint::Brick, Paint::Navy, Paint::Mustard, Paint::Lino, Paint::Linen, Paint::Carpet, Paint::Teal]).unwrap_or(&Paint::Navy);
                let h = rng.range(0.2, 0.3);
                self.put(s, (t + run * 0.5, up + 0.018 + h * 0.5, 0.2), (run, h, 0.22), paint);
                self.put(s, (t + run * 0.5, up + 0.018 + h * 0.72, 0.312), (run, 0.02, 0.006), Paint::Gold);
                t += run + 0.012;
            }
        }
    }

    /// A lamp on a stand (`stand` metres up to its shade's foot).
    fn shaded_lamp(&mut self, s: &Spot, side: f32, up: f32, out: f32, stand: f32, wide: f32) {
        self.put_shape(s, Shape::Cylinder, (side, up + 0.02, out), (wide * 0.6, 0.04, wide * 0.6), Paint::Dark);
        self.put(s, (side, up + stand * 0.5, out), (0.03, stand, 0.03), Paint::Copper);
        self.put_shape(s, Shape::Cone, (side, up + stand + wide * 0.35, out), (wide, wide * 0.8, wide), Paint::Linen);
        self.put_shape(s, Shape::Cylinder, (side, up + stand - 0.02, out), (wide * 0.4, 0.03, wide * 0.4), Paint::Glow);
    }

    /// A plant in a pot on the floor.
    fn plant(&mut self, rng: &mut Rng, s: &Spot) {
        self.put_shape(s, Shape::Cylinder, (0.0, 0.18, 0.24), (0.34, 0.36, 0.34), *rng.pick(&[Paint::Porcelain, Paint::Coral, Paint::Slate, Paint::Copper]).unwrap_or(&Paint::Coral));
        self.put(s, (0.0, 0.5, 0.24), (0.05, 0.4, 0.05), Paint::Wood);
        for k in 0..5 {
            let a = Vec2::from_angle(k as f32 * 2.4 + rng.range(0.0, 0.8)) * 0.13;
            let size = rng.range(0.26, 0.4);
            self.put_shape(s, Shape::Shard, (a.x, 0.66 + k as f32 * 0.13, 0.24 + a.y * 0.8), (size, size * 0.9, size), if k % 2 == 0 { Paint::Leaf } else { Paint::LeafLight });
        }
    }

    /// A sideboard: drawers and doors, with a lamp and a bowl on it.
    fn sideboard(&mut self, s: &Spot, w: f32) {
        self.body(s, 0.0, 0.22, w, 0.42, (0.1, 0.82), Paint::Oak, false);
        self.put(s, (0.0, 0.84, 0.22), (w + 0.05, 0.04, 0.46), Paint::Walnut);
        self.legs(s, 0.0, 0.22, w - 0.1, 0.36, 0.1, Paint::Walnut);
        let n = (w / 0.5).round().max(2.0) as usize;
        for i in 0..n {
            let a = ((i as f32 + 0.5) / n as f32 - 0.5) * w;
            self.put(s, (a, 0.7, 0.437), (w / n as f32 - 0.05, 0.16, 0.014), Paint::Walnut);
            self.put(s, (a, 0.35, 0.437), (w / n as f32 - 0.05, 0.44, 0.014), Paint::Walnut);
            self.put(s, (a, 0.7, 0.452), (0.1, 0.02, 0.02), Paint::Gold);
            self.put(s, (a, 0.5, 0.452), (0.02, 0.1, 0.02), Paint::Gold);
        }
        self.shaded_lamp(s, -w * 0.5 + 0.22, 0.86, 0.22, 0.26, 0.26);
        self.put_shape(s, Shape::Cylinder, (w * 0.5 - 0.28, 0.9, 0.22), (0.28, 0.08, 0.28), Paint::Copper);
    }

    /// A bed with its head to the wall, made up, with a nightstand and lamp either side.
    fn bed(&mut self, rng: &mut Rng, s: &Spot, double: bool) {
        let w = if double { 1.6 } else { 1.0 };
        const L: f32 = 2.05;
        self.body(s, 0.0, L * 0.5, w, L, (0.12, 0.46), Paint::Oak, false);
        self.body(s, 0.0, 0.05, w + 0.12, 0.1, (0.0, 1.08), Paint::Walnut, false);
        self.legs(s, 0.0, L * 0.5, w - 0.05, L - 0.05, 0.12, Paint::Walnut);
        for a in [-1.0, 0.0, 1.0] {
            self.put(s, (a * w * 0.32, 0.76, 0.107), (w * 0.28, 0.42, 0.02), Paint::Oak);
        }
        self.put(s, (0.0, 0.52, L * 0.5 + 0.04), (w - 0.04, 0.16, L - 0.12), Paint::Porcelain);
        let quilt = *rng.pick(&[Paint::Navy, Paint::Petrol, Paint::Rose, Paint::Ochre, Paint::Carpet]).unwrap_or(&Paint::Navy);
        self.put(s, (0.0, 0.53, 1.33), (w + 0.05, 0.2, 1.42), quilt);
        self.put(s, (0.0, 0.64, 1.75), (w + 0.07, 0.03, 0.45), Paint::Linen);
        self.put(s, (0.0, 0.645, 0.7), (w + 0.06, 0.04, 0.2), Paint::Linen);
        for a in if double { vec![-0.38, 0.38] } else { vec![0.0] } {
            self.put(s, (a, 0.67, 0.34), (0.64, 0.16, 0.36), Paint::Porcelain);
            self.put(s, (a, 0.72, 0.5), (0.4, 0.2, 0.14), quilt);
        }
    }

    fn nightstand(&mut self, s: &Spot) {
        self.body(s, 0.0, 0.22, 0.44, 0.4, (0.08, 0.52), Paint::Oak, false);
        self.legs(s, 0.0, 0.22, 0.42, 0.38, 0.08, Paint::Walnut);
        self.put(s, (0.0, 0.36, 0.427), (0.36, 0.18, 0.014), Paint::Walnut);
        self.put(s, (0.0, 0.36, 0.44), (0.1, 0.02, 0.02), Paint::Gold);
        self.shaded_lamp(s, 0.0, 0.52, 0.2, 0.2, 0.24);
    }

    /// A wardrobe: panelled doors, a cornice and a plinth, a suitcase on top.
    fn wardrobe(&mut self, rng: &mut Rng, s: &Spot, w: f32) {
        let (case, panel) = if rng.chance(0.5) { (Paint::Oak, Paint::Walnut) } else { (Paint::Ivory, Paint::Porcelain) };
        self.body(s, 0.0, 0.3, w, 0.58, (0.0, 2.05), case, false);
        self.put(s, (0.0, 2.07, 0.3), (w + 0.08, 0.06, 0.66), panel);
        self.put(s, (0.0, 0.05, 0.6), (w, 0.1, 0.02), panel);
        for a in [-0.25, 0.25] {
            self.put(s, (a * w, 1.45, 0.597), (w * 0.42, 0.95, 0.014), panel);
            self.put(s, (a * w, 0.55, 0.597), (w * 0.42, 0.7, 0.014), panel);
            self.put(s, (a * 0.25, 1.05, 0.612), (0.025, 0.2, 0.025), Paint::Gold);
        }
        self.put(s, (0.0, 1.05, 0.592), (0.014, 1.9, 0.01), Paint::Dark);
        self.put(s, (-w * 0.12, 2.21, 0.3), (0.62, 0.22, 0.4), Paint::Brick);
        self.put(s, (-w * 0.12, 2.21, 0.505), (0.12, 0.04, 0.02), Paint::Gold);
    }

    /// A chest of drawers with a mirror over it.
    fn dresser(&mut self, s: &Spot) {
        self.body(s, 0.0, 0.23, 1.05, 0.44, (0.06, 0.82), Paint::Oak, false);
        self.put(s, (0.0, 0.84, 0.23), (1.1, 0.04, 0.48), Paint::Walnut);
        self.legs(s, 0.0, 0.23, 1.0, 0.4, 0.06, Paint::Walnut);
        for k in 0..3 {
            for a in [-0.26, 0.26] {
                self.put(s, (a, 0.2 + k as f32 * 0.245, 0.457), (0.48, 0.2, 0.014), Paint::Walnut);
                self.put(s, (a, 0.2 + k as f32 * 0.245, 0.472), (0.12, 0.02, 0.02), Paint::Gold);
            }
        }
        self.put(s, (0.0, 1.38, 0.05), (0.74, 0.84, 0.05), Paint::Walnut);
        self.put(s, (0.0, 1.38, 0.08), (0.64, 0.74, 0.01), Paint::Haze);
        self.put_shape(s, Shape::Cylinder, (-0.36, 0.93, 0.22), (0.1, 0.14, 0.1), Paint::Blush);
        self.put(s, (0.3, 0.9, 0.24), (0.22, 0.08, 0.16), Paint::Copper);
    }

    /// A run of kitchen units `w` long: cupboards under a worktop with a sink and a cooker set in
    /// it, a splashback, wall cupboards where no window is in the way, a fridge at the end.
    fn kitchen_run(&mut self, rng: &mut Rng, s: &Spot, w: f32, windows: &[(f32, f32)]) {
        let front = *rng.pick(&[Paint::Sage, Paint::Haze, Paint::Porcelain, Paint::Navy, Paint::Oak]).unwrap_or(&Paint::Sage);
        let top = if matches!(front, Paint::Navy | Paint::Porcelain) { Paint::Oak } else { Paint::Slate };
        let run = w - 0.76;
        let mid = -0.38;
        self.body(s, mid, 0.3, run, 0.58, (0.0, 0.88), Paint::Ivory, false);
        self.put(s, (mid, 0.9, 0.32), (run + 0.02, 0.045, 0.66), top);
        self.put(s, (mid, 0.06, 0.585), (run, 0.12, 0.02), Paint::Dark);
        self.put(s, (mid, 1.12, 0.022), (run, 0.4, 0.02), Paint::Tile);
        let n = (run / 0.58).round().max(2.0) as usize;
        let unit = run / n as f32;
        let (sink, cook) = (n / 3, (n * 2 / 3).max(n / 3 + 1).min(n - 1));
        for i in 0..n {
            let a = mid + ((i as f32 + 0.5) / n as f32 - 0.5) * run;
            let over_window = windows.iter().any(|w| a - unit * 0.5 < w.1 && a + unit * 0.5 > w.0);
            if i == cook {
                // The cooker: hob, pans, a glass oven door, a hood.
                self.put(s, (a, 0.93, 0.31), (unit - 0.04, 0.02, 0.52), Paint::Dark);
                for (b, c) in [(-0.13, 0.2), (0.13, 0.2), (-0.13, 0.43), (0.13, 0.43)] {
                    self.put_shape(s, Shape::Cylinder, (a + b, 0.945, c), (0.17, 0.014, 0.17), Paint::Iron);
                }
                self.put_shape(s, Shape::Cylinder, (a - 0.13, 1.02, 0.2), (0.2, 0.14, 0.2), Paint::Copper);
                self.put(s, (a, 0.45, 0.597), (unit - 0.04, 0.6, 0.02), Paint::Dark);
                self.put(s, (a, 0.42, 0.609), (unit - 0.16, 0.34, 0.01), Paint::Screen);
                self.put(s, (a, 0.68, 0.63), (unit - 0.14, 0.025, 0.03), Paint::Metal);
                if !over_window {
                    self.put(s, (a, 1.72, 0.24), (unit, 0.12, 0.46), Paint::Metal);
                    self.put(s, (a, 2.1, 0.16), (0.24, 0.7, 0.24), Paint::Metal);
                }
                continue;
            }
            // Doors, or drawers.
            if i % 3 == 0 && i != sink {
                for k in 0..3 {
                    self.put(s, (a, 0.27 + k as f32 * 0.245, 0.597), (unit - 0.03, 0.22, 0.02), front);
                    self.put(s, (a, 0.32 + k as f32 * 0.245, 0.615), (0.16, 0.02, 0.02), Paint::Metal);
                }
            } else {
                self.put(s, (a, 0.495, 0.597), (unit - 0.03, 0.7, 0.02), front);
                self.put(s, (a + unit * 0.36, 0.7, 0.615), (0.02, 0.16, 0.02), Paint::Metal);
            }
            if i == sink {
                self.put(s, (a, 0.925, 0.33), (unit - 0.06, 0.012, 0.42), Paint::Metal);
                self.put(s, (a, 0.932, 0.34), (unit - 0.18, 0.008, 0.3), Paint::Dark);
                self.put(s, (a, 1.06, 0.1), (0.035, 0.28, 0.035), Paint::Metal);
                self.put(s, (a, 1.19, 0.19), (0.03, 0.03, 0.2), Paint::Metal);
            } else {
                // Something out on the worktop.
                match rng.below(4) {
                    0 => self.put(s, (a, 1.05, 0.14), (0.26, 0.26, 0.2), Paint::Coral),
                    1 => {
                        for k in 0..3 {
                            self.put_shape(s, Shape::Cylinder, (a - 0.14 + k as f32 * 0.13, 1.0 - k as f32 * 0.015, 0.14), (0.1, 0.17 - k as f32 * 0.03, 0.1), Paint::Porcelain);
                        }
                    }
                    2 => {
                        self.put_shape(s, Shape::Cylinder, (a, 0.96, 0.28), (0.3, 0.07, 0.3), Paint::Oak);
                        for k in 0..3 {
                            let o = Vec2::from_angle(k as f32 * 2.1) * 0.07;
                            self.put_shape(s, Shape::Shard, (a + o.x, 1.01, 0.28 + o.y), (0.1, 0.1, 0.1), *rng.pick(&[Paint::Coral, Paint::Mustard, Paint::LeafLight]).unwrap_or(&Paint::Coral));
                        }
                    }
                    _ => self.put(s, (a, 0.935, 0.3), (0.34, 0.025, 0.24), Paint::Walnut),
                }
            }
            if !over_window {
                self.put(s, (a, 1.92, 0.18), (unit - 0.004, 0.72, 0.34), Paint::Ivory);
                self.put(s, (a, 1.92, 0.36), (unit - 0.03, 0.69, 0.02), front);
                self.put(s, (a + unit * 0.36, 1.66, 0.377), (0.02, 0.12, 0.02), Paint::Metal);
            }
        }
        // The fridge, with a note or two on its door.
        let f = w * 0.5 - 0.37;
        self.body(s, f, 0.34, 0.7, 0.66, (0.0, 1.86), Paint::Porcelain, false);
        self.put(s, (f, 1.25, 0.672), (0.69, 0.02, 0.012), Paint::Dark);
        for (up, h) in [(1.45, 0.24), (0.95, 0.36)] {
            self.put(s, (f - 0.28, up, 0.69), (0.03, h, 0.03), Paint::Metal);
        }
        self.put(s, (f + 0.12, 1.55, 0.675), (0.14, 0.18, 0.006), Paint::Mustard);
        self.put(s, (f + 0.05, 1.1, 0.675), (0.1, 0.12, 0.006), Paint::Haze);
    }

    /// A dining table with chairs drawn up, laid for a meal. `s` is its middle; its long side runs across.
    fn dining(&mut self, rng: &mut Rng, s: &Spot, w: f32) {
        self.table(s, w, 0.9, 0.76, Paint::Oak, Paint::Walnut);
        self.put(s, (0.0, 0.765, 0.0), (w - 0.1, 0.008, 0.26), Paint::Linen);
        self.put_shape(s, Shape::Cylinder, (0.0, 0.85, 0.0), (0.13, 0.17, 0.13), Paint::Haze);
        for k in 0..4 {
            let o = Vec2::from_angle(k as f32 * 1.7) * 0.07;
            self.put_shape(s, Shape::Shard, (o.x, 1.02 + (k % 2) as f32 * 0.06, o.y), (0.12, 0.14, 0.12), if k % 2 == 0 { Paint::Coral } else { Paint::LeafLight });
        }
        let n = if w > 1.5 { 2 } else { 1 };
        for i in 0..n {
            let a = if n == 1 { 0.0 } else { (i as f32 - 0.5) * w * 0.5 };
            for front in [-1.0, 1.0] {
                self.put_shape(s, Shape::Cylinder, (a, 0.775, front * 0.27), (0.24, 0.014, 0.24), Paint::Porcelain);
                self.put_shape(s, Shape::Cylinder, (a + 0.19, 0.82, front * 0.18), (0.06, 0.1, 0.06), Paint::Haze);
                // Pulled out a little, not quite alike.
                let seat = s.moved(a + rng.range(-0.05, 0.05), front * rng.range(0.62, 0.72));
                self.chair(&if front > 0.0 { seat.turned() } else { seat }, Paint::Oak);
            }
        }
    }

    /// A dining chair; `s` is the middle of its seat, facing the table.
    fn chair(&mut self, s: &Spot, paint: Paint) {
        self.body(s, 0.0, 0.0, 0.42, 0.42, (0.42, 0.47), paint, false);
        self.put(s, (0.0, 0.485, 0.0), (0.38, 0.03, 0.38), Paint::Linen);
        self.legs(s, 0.0, 0.0, 0.42, 0.42, 0.42, paint);
        for a in [-0.18, 0.18] {
            self.put(s, (a, 0.7, -0.19), (0.04, 0.5, 0.04), paint);
        }
        for up in [0.66, 0.78, 0.9] {
            self.put(s, (0.0, up, -0.19), (0.36, 0.07, 0.025), paint);
        }
    }

    fn bath(&mut self, s: &Spot) {
        self.body(s, 0.0, 0.38, 1.7, 0.74, (0.0, 0.5), Paint::Porcelain, false);
        for (side, out, w, d) in [(0.0, 0.05, 1.74, 0.1), (0.0, 0.71, 1.74, 0.1), (-0.82, 0.38, 0.1, 0.76), (0.82, 0.38, 0.1, 0.76)] {
            self.put(s, (side, 0.54, out), (w, 0.1, d), Paint::Porcelain);
        }
        self.put(s, (0.0, 0.52, 0.38), (1.56, 0.02, 0.58), Paint::Haze);
        self.put(s, (-0.7, 0.68, 0.07), (0.05, 0.2, 0.05), Paint::Metal);
        self.put(s, (-0.7, 0.76, 0.15), (0.04, 0.04, 0.18), Paint::Metal);
        // Shower rail, its head and a curtain drawn half way.
        self.put(s, (-0.8, 1.5, 0.05), (0.03, 1.5, 0.03), Paint::Metal);
        self.put(s, (-0.8, 2.2, 0.2), (0.2, 0.03, 0.2), Paint::Metal);
        self.put(s, (0.0, 2.1, 0.74), (1.75, 0.03, 0.03), Paint::Metal);
        for k in 0..5 {
            self.put(s, (-0.8 + k as f32 * 0.11, 1.35, 0.74 + (k % 2) as f32 * 0.04), (0.11, 1.5, 0.02), if k % 2 == 0 { Paint::Haze } else { Paint::Porcelain });
        }
    }

    fn basin(&mut self, s: &Spot) {
        self.body(s, 0.0, 0.24, 0.7, 0.44, (0.0, 0.76), Paint::Oak, false);
        self.put(s, (0.0, 0.81, 0.25), (0.76, 0.1, 0.5), Paint::Porcelain);
        self.put(s, (0.0, 0.862, 0.27), (0.5, 0.01, 0.3), Paint::Haze);
        self.put(s, (0.0, 0.94, 0.07), (0.04, 0.16, 0.04), Paint::Metal);
        self.put(s, (0.0, 1.01, 0.13), (0.03, 0.03, 0.15), Paint::Metal);
        for a in [-0.17, 0.17] {
            self.put(s, (a, 0.4, 0.467), (0.32, 0.6, 0.014), Paint::Ivory);
        }
        self.put(s, (0.0, 1.55, 0.03), (0.66, 0.8, 0.03), Paint::Metal);
        self.put(s, (0.0, 1.55, 0.05), (0.6, 0.74, 0.01), Paint::Haze);
        self.put(s, (0.0, 2.02, 0.07), (0.5, 0.06, 0.08), Paint::Glow);
        self.put_shape(s, Shape::Cylinder, (0.28, 0.92, 0.12), (0.07, 0.12, 0.07), Paint::Coral);
    }

    fn toilet(&mut self, s: &Spot) {
        self.body(s, 0.0, 0.32, 0.4, 0.62, (0.0, 0.4), Paint::Porcelain, true);
        self.put(s, (0.0, 0.64, 0.1), (0.42, 0.42, 0.18), Paint::Porcelain);
        self.put(s, (0.0, 0.86, 0.1), (0.45, 0.03, 0.21), Paint::Porcelain);
        self.put(s, (0.0, 0.89, 0.1), (0.07, 0.02, 0.07), Paint::Metal);
        self.put(s, (0.0, 0.16, 0.34), (0.22, 0.32, 0.36), Paint::Porcelain);
        self.put_shape(s, Shape::Cylinder, (0.0, 0.34, 0.4), (0.4, 0.14, 0.5), Paint::Porcelain);
        self.put_shape(s, Shape::Cylinder, (0.0, 0.42, 0.4), (0.41, 0.03, 0.51), Paint::Oak);
        self.put(s, (0.36, 0.7, 0.05), (0.13, 0.12, 0.1), Paint::Porcelain);
    }

    /// A washing machine and a laundry basket.
    fn washer(&mut self, s: &Spot) {
        self.body(s, 0.0, 0.31, 0.62, 0.6, (0.0, 0.86), Paint::Porcelain, false);
        self.put(s, (0.0, 0.76, 0.615), (0.58, 0.12, 0.012), Paint::Haze);
        self.put(s, (0.0, 0.4, 0.62), (0.42, 0.42, 0.025), Paint::Metal);
        self.put(s, (0.0, 0.4, 0.635), (0.3, 0.3, 0.015), Paint::Screen);
        self.put_shape(s, Shape::Cylinder, (0.0, 0.98, 0.3), (0.4, 0.24, 0.4), Paint::Linen);
        self.put(s, (0.04, 1.12, 0.3), (0.24, 0.1, 0.22), Paint::Coral);
    }

    /// Shop shelving `length` long, stocked on both sides (or one, against a wall). `s` is its middle.
    fn gondola(&mut self, rng: &mut Rng, s: &Spot, length: f32, both: bool, h: f32) {
        self.body(s, 0.0, 0.0, length, 0.6, (0.0, h), Paint::Steel, true);
        self.put(s, (0.0, 0.07, 0.0), (length, 0.14, 0.62), Paint::Slate);
        self.put(s, (0.0, h * 0.5, if both { 0.0 } else { -0.26 }), (length, h, 0.05), Paint::Ivory);
        for a in [-1.0, 1.0] {
            self.put(s, (a * (length * 0.5 - 0.02), h * 0.5, 0.0), (0.04, h, 0.58), Paint::Iron);
        }
        let shelves = ((h - 0.1) / 0.42).floor() as usize;
        for shelf in 0..shelves {
            let up = 0.16 + shelf as f32 * 0.42;
            self.put(s, (0.0, up, 0.0), (length - 0.05, 0.03, 0.58), Paint::Porcelain);
            for front in if both { vec![-1.0, 1.0] } else { vec![1.0] } {
                self.put(s, (0.0, up, front * 0.297), (length - 0.05, 0.05, 0.012), Paint::Mustard);
                let mut t = -length * 0.5 + 0.08;
                while t < length * 0.5 - 0.2 {
                    // A facing: a run of the same thing.
                    let run = rng.range(0.28, 0.6).min(length * 0.5 - 0.06 - t);
                    let paint = *rng.pick(&[Paint::Brick, Paint::Mustard, Paint::Linen, Paint::Teal, Paint::Coral, Paint::Navy, Paint::LeafLight, Paint::Haze]).unwrap_or(&Paint::Coral);
                    let tall = rng.range(0.16, 0.3);
                    if rng.chance(0.4) {
                        let n = (run / 0.12).floor().max(1.0) as usize;
                        for i in 0..n {
                            self.put_shape(s, Shape::Cylinder, (t + (i as f32 + 0.5) * run / n as f32, up + 0.015 + tall * 0.5, front * 0.19), (0.1, tall, 0.1), paint);
                        }
                    } else {
                        self.put(s, (t + run * 0.5, up + 0.015 + tall * 0.5, front * 0.17), (run - 0.02, tall, 0.2), paint);
                        self.put(s, (t + run * 0.5, up + 0.015 + tall * 0.55, front * 0.273), (run * 0.6, tall * 0.4, 0.008), Paint::Porcelain);
                    }
                    t += run + 0.03;
                }
            }
        }
    }

    /// A shop counter with a till, a card reader and a rack of sweets.
    fn till(&mut self, s: &Spot) {
        self.body(s, 0.0, 0.3, 1.9, 0.6, (0.0, 0.98), Paint::Oak, false);
        self.put(s, (0.0, 1.0, 0.3), (2.0, 0.05, 0.7), Paint::Slate);
        self.put(s, (0.0, 0.5, 0.612), (1.7, 0.7, 0.02), Paint::Walnut);
        self.put(s, (-0.5, 1.1, 0.26), (0.36, 0.14, 0.34), Paint::Dark);
        self.put(s, (-0.5, 1.28, 0.2), (0.32, 0.24, 0.05), Paint::Dark);
        self.put(s, (-0.5, 1.29, 0.17), (0.28, 0.19, 0.01), Paint::Blue);
        for k in 0..4 {
            self.put(s, (0.3 + k as f32 * 0.13, 1.1, 0.48), (0.1, 0.15, 0.12), [Paint::Coral, Paint::Mustard, Paint::Teal, Paint::Blush][k]);
        }
    }

    /// A drinks cooler: a lit cabinet behind glass doors.
    fn cooler(&mut self, rng: &mut Rng, s: &Spot, w: f32) {
        self.body(s, 0.0, 0.34, w, 0.66, (0.0, 2.05), Paint::Porcelain, true);
        self.put(s, (0.0, 1.02, 0.05), (w, 2.04, 0.1), Paint::Dark);
        for a in [-1.0, 1.0] {
            self.put(s, (a * (w * 0.5 - 0.03), 1.02, 0.34), (0.06, 2.04, 0.66), Paint::Dark);
        }
        self.put(s, (0.0, 1.95, 0.35), (w, 0.2, 0.68), Paint::Teal);
        self.put(s, (0.0, 1.95, 0.7), (w * 0.7, 0.09, 0.01), Paint::White);
        self.put(s, (0.0, 0.12, 0.35), (w, 0.24, 0.66), Paint::Dark);
        self.put(s, (0.0, 1.82, 0.4), (w - 0.14, 0.03, 0.1), Paint::White);
        for shelf in 0..4 {
            let up = 0.27 + shelf as f32 * 0.38;
            self.put(s, (0.0, up, 0.36), (w - 0.12, 0.02, 0.56), Paint::Metal);
            let n = ((w - 0.2) / 0.11) as usize;
            let mut paint = Paint::Coral;
            for i in 0..n {
                if i % 3 == 0 {
                    paint = *rng.pick(&[Paint::Coral, Paint::LeafLight, Paint::Mustard, Paint::Haze, Paint::Navy]).unwrap_or(&Paint::Coral);
                }
                self.put_shape(s, Shape::Cylinder, (-w * 0.5 + 0.15 + i as f32 * 0.11, up + 0.14, 0.5), (0.08, 0.25, 0.08), paint);
            }
        }
        for a in [-0.06, 0.06] {
            self.put(s, (a, 1.05, 0.69), (0.03, 0.4, 0.03), Paint::Metal);
        }
    }

    /// Steel racking stacked with boxes.
    fn racking(&mut self, rng: &mut Rng, s: &Spot, w: f32) {
        const H: f32 = 1.95;
        self.body(s, 0.0, 0.3, w, 0.58, (0.0, H), Paint::Steel, true);
        for a in [-1.0, 1.0] {
            for out in [0.04, 0.56] {
                self.put(s, (a * (w * 0.5 - 0.03), H * 0.5, out), (0.05, H, 0.05), Paint::Iron);
            }
        }
        for shelf in 0..4 {
            let up = 0.12 + shelf as f32 * 0.58;
            self.put(s, (0.0, up, 0.3), (w, 0.04, 0.58), Paint::Copper);
            let mut t = -w * 0.5 + 0.08;
            while shelf < 3 && t < w * 0.5 - 0.3 {
                let bw = rng.range(0.26, 0.5).min(w * 0.5 - 0.06 - t);
                let bh = rng.range(0.22, 0.44);
                if rng.chance(0.85) {
                    let paint = *rng.pick(&[Paint::Oak, Paint::Oak, Paint::Linen, Paint::Haze, Paint::Brick]).unwrap_or(&Paint::Oak);
                    self.put(s, (t + bw * 0.5, up + 0.02 + bh * 0.5, 0.31), (bw - 0.03, bh, 0.42), paint);
                    self.put(s, (t + bw * 0.5, up + 0.02 + bh * 0.5, 0.31), (0.06, bh + 0.006, 0.426), Paint::Ivory);
                }
                t += bw + 0.02;
            }
        }
    }

    /// A work desk against the wall: drawers, a screen, a lamp, papers, and a chair.
    fn workstation(&mut self, rng: &mut Rng, s: &Spot) {
        self.body(s, 0.0, 0.38, 1.5, 0.7, (0.7, 0.75), Paint::Oak, false);
        self.legs(s, 0.0, 0.38, 1.46, 0.66, 0.7, Paint::Iron);
        self.body(s, 0.5, 0.38, 0.4, 0.6, (0.0, 0.66), Paint::Ivory, false);
        for k in 0..3 {
            self.put(s, (0.5, 0.14 + k as f32 * 0.21, 0.688), (0.36, 0.18, 0.014), Paint::Haze);
            self.put(s, (0.5, 0.18 + k as f32 * 0.21, 0.7), (0.12, 0.02, 0.02), Paint::Metal);
        }
        self.put(s, (-0.1, 1.06, 0.18), (0.62, 0.38, 0.035), Paint::Dark);
        self.put(s, (-0.1, 1.07, 0.202), (0.57, 0.32, 0.006), if rng.chance(0.6) { Paint::Blue } else { Paint::Screen });
        self.put(s, (-0.1, 0.81, 0.17), (0.06, 0.12, 0.05), Paint::Dark);
        self.put(s, (-0.1, 0.758, 0.19), (0.24, 0.012, 0.16), Paint::Dark);
        self.put(s, (-0.1, 0.762, 0.5), (0.42, 0.018, 0.14), Paint::Slate);
        self.put(s, (0.2, 0.762, 0.5), (0.06, 0.02, 0.1), Paint::Slate);
        self.put(s, (0.5, 0.77, 0.4), (0.22, 0.03 + rng.range(0.0, 0.06), 0.3), Paint::Porcelain);
        self.put_shape(s, Shape::Cylinder, (-0.55, 0.8, 0.34), (0.08, 0.1, 0.08), Paint::Coral);
        // A swivel chair, pushed back.
        let c = s.moved(-0.1, 1.12);
        self.body(&c, 0.0, 0.0, 0.48, 0.48, (0.4, 0.48), Paint::Slate, false);
        self.put_shape(&c, Shape::Cylinder, (0.0, 0.05, 0.0), (0.5, 0.05, 0.5), Paint::Dark);
        self.put(&c, (0.0, 0.22, 0.0), (0.06, 0.36, 0.06), Paint::Metal);
        self.put(&c, (0.0, 0.5, 0.0), (0.44, 0.05, 0.44), Paint::Navy);
        self.put(&c, (0.0, 0.82, 0.22), (0.42, 0.5, 0.06), Paint::Navy);
    }

    fn cabinets(&mut self, s: &Spot, n: usize) {
        let w = 0.5 * n as f32;
        self.body(s, 0.0, 0.3, w, 0.58, (0.0, 1.3), Paint::Haze, false);
        for i in 0..n {
            let a = (i as f32 + 0.5) * 0.5 - w * 0.5;
            for k in 0..4 {
                self.put(s, (a, 0.2 + k as f32 * 0.31, 0.597), (0.46, 0.28, 0.014), Paint::Ivory);
                self.put(s, (a, 0.26 + k as f32 * 0.31, 0.612), (0.14, 0.02, 0.02), Paint::Metal);
            }
        }
        self.put(s, (0.0, 1.38, 0.3), (0.3, 0.16, 0.24), Paint::Oak);
    }

    fn whiteboard(&mut self, s: &Spot) {
        self.put(s, (0.0, 1.55, 0.03), (1.6, 0.95, 0.03), Paint::Metal);
        self.put(s, (0.0, 1.55, 0.047), (1.52, 0.87, 0.01), Paint::Porcelain);
        for (a, up, w, paint) in [(-0.45, 1.8, 0.4, Paint::Navy), (-0.4, 1.7, 0.5, Paint::Navy), (-0.5, 1.6, 0.3, Paint::Navy), (0.35, 1.75, 0.5, Paint::Coral), (0.35, 1.45, 0.5, Paint::Teal)] {
            self.put(s, (a, up, 0.055), (w, 0.02, 0.006), paint);
        }
        self.put(s, (0.0, 1.06, 0.08), (0.8, 0.03, 0.08), Paint::Metal);
    }

    /// A lamp hung from the ceiling over `p`, and the light it throws.
    fn pendant(&mut self, p: Vec2, room: &Room, kind: RoomKind) {
        let top = room.y + room.h;
        if matches!(kind, RoomKind::Office | RoomKind::Shop | RoomKind::Store) {
            let long = room.w() >= room.d();
            let size = if long { Vec3::new(1.5, 0.07, 0.26) } else { Vec3::new(0.26, 0.07, 1.5) };
            self.trim_part(Shape::Cube, Paint::Metal, Vec3::new(p.x, top - 0.05, p.y), size, Quat::IDENTITY);
            self.trim_part(Shape::Cube, Paint::White, Vec3::new(p.x, top - 0.09, p.y), size * Vec3::new(0.94, 0.4, 0.94), Quat::IDENTITY);
        } else {
            self.trim_rod(Vec3::new(p.x, top, p.y), Vec3::new(p.x, top - 0.45, p.y), 0.012, Paint::Dark);
            self.trim_part(Shape::Cone, Paint::Linen, Vec3::new(p.x, top - 0.52, p.y), Vec3::new(0.5, 0.26, 0.5), Quat::IDENTITY);
            self.trim_part(Shape::Cylinder, Paint::Glow, Vec3::new(p.x, top - 0.655, p.y), Vec3::new(0.24, 0.03, 0.24), Quat::IDENTITY);
        }
        let big = room.w().min(room.d()) > 4.5;
        let paint = if matches!(kind, RoomKind::Living | RoomKind::Bedroom) { Paint::Spark } else { Paint::Cream };
        self.lights.push(super::MapLight { at: Vec3::new(p.x, top - 0.8, p.y), paint, intensity: if big { 75_000.0 } else { 48_000.0 }, range: if big { 11.0 } else { 9.0 }, ..Default::default() });
    }

    /// What hangs at a window: drawn-back curtains at home, a blind elsewhere; a radiator under it.
    fn dress_window(&mut self, s: &Spot, w: f32, home: bool, cloth: Paint) {
        if home {
            self.put(s, (0.0, 2.44, 0.08), (w + 0.6, 0.03, 0.03), Paint::Walnut);
            for a in [-1.0, 1.0] {
                for k in 0..3 {
                    self.put(s, (a * (w * 0.5 + 0.02 + k as f32 * 0.09), 1.75, 0.06 + (k % 2) as f32 * 0.03), (0.09, 1.34, 0.04), cloth);
                }
            }
        } else {
            self.put(s, (0.0, 2.36, 0.05), (w + 0.06, 0.07, 0.07), Paint::Ivory);
            for k in 0..5 {
                self.put(s, (0.0, 2.29 - k as f32 * 0.07, 0.05), (w, 0.012, 0.05), Paint::Ivory);
            }
        }
    }

    // --- Rooms ----------------------------------------------------------------------------

    fn layout(&self, room: Room, skip: [bool; 4]) -> Layout {
        let mut walls: Vec<usize> = (0..4).filter(|s| !skip[*s]).collect();
        walls.sort_by(|a, b| room.wall_len(*b).total_cmp(&room.wall_len(*a)));
        let mut layout = Layout { room, walls, doors: Vec::new(), windows: Default::default(), openings: Default::default(), tall: Default::default(), taken: Vec::new() };
        // Which wall an opening is in, and where along it.
        let find = |at: Vec3, along_x: bool| -> Option<(usize, f32)> {
            let near = |a: f32, b: f32| (a - b).abs() < 0.45;
            let (t, len) = if along_x { (at.x - room.x0, room.w()) } else { (at.z - room.z0, room.d()) };
            if !(-0.8..len + 0.8).contains(&t) {
                return None;
            }
            let side = match along_x {
                true if near(at.z, room.z0) => 0,
                true if near(at.z, room.z1) => 3,
                false if near(at.x, room.x0) => 1,
                false if near(at.x, room.x1) => 2,
                _ => return None,
            };
            Some((side, t))
        };
        for d in self.doors.iter().filter(|d| (d.center.y - room.y).abs() < 0.6) {
            if let Some((side, t)) = find(d.center, d.along_x) {
                layout.openings[side].push((t - d.width * 0.5, t + d.width * 0.5));
                layout.doors.push(room.at_wall(side, t).rect(d.width + 2.0 * DOOR_KEEP_SIDE + 0.1, 1.55));
            }
        }
        for w in self.windows.iter().filter(|w| w.center.y > room.y + 0.3 && w.center.y < room.y + 2.6) {
            if let Some((side, t)) = find(w.center, w.along_x) {
                layout.windows[side].push((t - w.width * 0.5, t + w.width * 0.5));
            }
        }
        layout
    }

    /// Furnishes a room for what it is for. `skip` marks walls (south, west, east, north) to keep
    /// clear: a stairway along them, or an open side.
    pub(crate) fn furnish_room(&mut self, kind: RoomKind, room: Room, skip: [bool; 4]) {
        if room.w() < 2.2 || room.d() < 2.2 {
            return;
        }
        let mut rng = self.detail_rng(room.centre(), 0xf0 + kind as u64);
        let mut plan = self.layout(room, skip);
        let home = matches!(kind, RoomKind::Living | RoomKind::Kitchen | RoomKind::Bedroom | RoomKind::Bathroom);
        let cloth = *rng.pick(&[Paint::Linen, Paint::Petrol, Paint::Rose, Paint::Navy, Paint::Ochre]).unwrap_or(&Paint::Linen);
        for side in plan.walls.clone() {
            for (a, b) in plan.windows[side].clone() {
                self.dress_window(&room.at_wall(side, (a + b) * 0.5), b - a, home, cloth);
            }
        }
        self.pendant(room.centre(), &room, kind);
        match kind {
            RoomKind::Living => self.living_room(&mut rng, &mut plan),
            RoomKind::Kitchen => self.kitchen(&mut rng, &mut plan),
            RoomKind::Bedroom => self.bedroom(&mut rng, &mut plan),
            RoomKind::Bathroom => {
                self.tiles(Vec2::new(room.x0, room.z0), Vec2::new(room.x1, room.z1), room.y, Paint::Tile);
                if let Some(s) = plan.anywhere(1.76, 0.8, true, 0.1, 0.7) {
                    self.bath(&s);
                    let mat = s.moved(0.1, 1.15).p;
                    self.rug(mat, footprint(s.face, 0.9, 0.55), room.y + 0.016, Paint::Petrol, Paint::Linen);
                }
                if let Some(s) = plan.anywhere(0.78, 0.52, true, 0.5, 0.7) {
                    self.basin(&s);
                }
                if let Some(s) = plan.anywhere(0.8, 0.68, true, 0.9, 0.6) {
                    self.toilet(&s);
                }
                if let Some(s) = plan.anywhere(0.66, 0.64, false, 0.9, 0.6) {
                    self.washer(&s);
                }
                if let Some((side, t)) = plan.bare(0.7) {
                    let s = room.at_wall(side, t);
                    self.put(&s, (0.0, 1.3, 0.07), (0.7, 0.03, 0.03), Paint::Metal);
                    self.put(&s, (0.0, 1.0, 0.075), (0.5, 0.6, 0.04), cloth);
                }
            }
            RoomKind::Office => self.office(&mut rng, &mut plan),
            RoomKind::Shop => self.shop(&mut rng, &mut plan),
            RoomKind::Store => {
                for want in [0.2, 0.8, 0.5, 0.2] {
                    if let Some(s) = plan.anywhere(1.7, 0.62, true, want, AISLE) {
                        self.racking(&mut rng, &s, 1.7);
                    }
                }
                // A pallet of sacks and boxes out on the floor.
                if let Some(p) = plan.floor(1.25, 1.05, AISLE) {
                    let s = Spot { p, face: Vec2::Y, y: room.y };
                    self.body(&s, 0.0, 0.0, 1.2, 1.0, (0.0, 0.14), Paint::Oak, false);
                    self.body(&s, -0.2, 0.0, 0.7, 0.8, (0.14, 0.95), Paint::Oak, false);
                    self.put(&s, (-0.2, 0.55, 0.0), (0.08, 0.82, 0.81), Paint::Ivory);
                    self.body(&s, 0.38, -0.1, 0.4, 0.6, (0.14, 0.6), Paint::Linen, false);
                    self.put(&s, (0.36, 0.72, -0.1), (0.34, 0.22, 0.5), Paint::Linen);
                }
                if let Some(s) = plan.anywhere(0.6, 0.6, false, 1.0, 0.5) {
                    self.body(&s, 0.0, 0.3, 0.52, 0.52, (0.0, 0.88), Paint::Teal, true);
                    self.put_shape(&s, Shape::Cylinder, (0.0, 0.44, 0.3), (0.56, 0.88, 0.56), Paint::Teal);
                    for up in [0.3, 0.6] {
                        self.put_shape(&s, Shape::Cylinder, (0.0, up, 0.3), (0.59, 0.04, 0.59), Paint::Iron);
                    }
                }
            }
        }
        // Whatever wall is still bare gets a picture or two (not in the stores and bathrooms).
        if !matches!(kind, RoomKind::Store | RoomKind::Bathroom) {
            for _ in 0..if kind == RoomKind::Shop { 1 } else { 3 } {
                let w = rng.range(0.55, 1.0);
                if let Some((side, t)) = plan.bare(w) {
                    let which = rng.below(4);
                    self.picture(&room.at_wall(side, t), 1.68, w, w * rng.range(0.65, 0.95), which);
                }
            }
        }
    }

    fn living_room(&mut self, rng: &mut Rng, plan: &mut Layout) {
        let room = plan.room;
        // What the room looks at: a fire or the television, with space for a sofa in front.
        let fire = rng.chance(0.45);
        let focus = plan.walls.clone().into_iter().find_map(|side| {
            let s = if fire { plan.against(side, 1.72, 0.45, true, 0.5, 2.6) } else { plan.against(side, 1.8, 0.46, true, 0.5, 2.6) };
            s.map(|s| (s, side))
        });
        let cloth = *rng.pick(&[Paint::Petrol, Paint::Navy, Paint::Rose, Paint::Ochre, Paint::Linen]).unwrap_or(&Paint::Navy);
        if let Some((s, side)) = focus {
            if fire { self.fireplace(&s, room.h) } else { self.tv(&s) }
            // The sofa faces it: close enough to watch, its back to the wall if that is near.
            let reach = room.reach(side);
            let out = if reach < 4.6 { reach - 0.02 } else { 3.75 };
            for w in [2.1, 1.6] {
                let sofa = s.moved(0.0, out).turned();
                if plan.free(sofa.rect(w, 0.95), 0.0) {
                    plan.taken.push(sofa.rect(w, 0.95));
                    self.sofa(rng, &sofa, w, cloth);
                    let gap = out - 0.95 - 0.46;
                    let mid = s.moved(0.0, 0.46 + gap * 0.52);
                    let field = *rng.pick(&[Paint::Carpet, Paint::Navy, Paint::Rose, Paint::Petrol, Paint::Ochre]).unwrap_or(&Paint::Carpet);
                    self.rug(mid.p, footprint(s.face, w + 0.8, gap.clamp(1.4, 2.2)), room.y, field, Paint::Linen);
                    let table = mid.moved(0.0, 0.1);
                    if gap > 1.7 {
                        self.coffee_table(&table);
                        plan.taken.push(table.moved(0.0, -0.3).rect(1.15, 0.6));
                    }
                    // Armchairs across the corners of the rug, turned to the table.
                    for a in [-1.0f32, 1.0] {
                        let p = mid.moved(a * (w * 0.5 + 0.95), 0.0);
                        let chair = Spot { p: p.p, face: -across(s.face) * a, y: room.y };
                        if plan.free(chair.rect(0.95, 0.95), 0.3) {
                            plan.taken.push(chair.rect(0.95, 0.95));
                            self.sofa(rng, &chair, 0.95, cloth);
                            break;
                        }
                    }
                    let beside = sofa.moved(w * 0.5 + 0.28, 0.0);
                    if plan.free(beside.rect(0.44, 0.44), 0.02) {
                        plan.taken.push(beside.rect(0.44, 0.44));
                        self.shaded_lamp(&beside, 0.0, 0.0, 0.24, 1.35, 0.44);
                    }
                    break;
                }
            }
        } else if let Some(s) = plan.anywhere(1.7, 0.95, false, 0.5, 0.8) {
            self.sofa(rng, &s, 1.7, cloth);
        }
        if let Some(s) = plan.anywhere(1.1, 0.38, true, 0.85, 0.8) {
            self.bookcase(rng, &s, 1.1);
        }
        // Space left over takes a dining table; then a sideboard and something green.
        let along_x = room.w() >= room.d();
        let size = if along_x { Vec2::new(1.7, 2.3) } else { Vec2::new(2.3, 1.7) };
        if let Some(p) = plan.floor(size.x, size.y, 0.5) {
            self.dining(rng, &Spot { p, face: if along_x { Vec2::Y } else { Vec2::X }, y: room.y }, 1.6);
        }
        if let Some(s) = plan.anywhere(1.5, 0.46, false, 0.15, 0.8) {
            self.sideboard(&s, 1.5);
        }
        for want in [0.02, 0.98] {
            if let Some(s) = plan.anywhere(0.5, 0.5, false, want, 0.3) {
                self.plant(rng, &s);
            }
        }
    }

    fn kitchen(&mut self, rng: &mut Rng, plan: &mut Layout) {
        let room = plan.room;
        // The longest run of units that fits along one wall. Its fridge is too tall for a window.
        'run: for w in [4.8, 4.2, 3.6, 3.0, 2.5] {
            for side in plan.walls.clone() {
                for want in [0.5, 0.1, 0.9] {
                    let Some(s) = plan.against(side, w, 0.7, false, want, AISLE) else { continue };
                    // Windows in the run's own measure: across from its middle.
                    let t = if side == 0 || side == 3 { s.p.x - room.x0 } else { s.p.y - room.z0 };
                    let flip = if (room.at_wall(side, 1.0).p - room.at_wall(side, 0.0).p).dot(across(s.face)) > 0.0 { 1.0 } else { -1.0 };
                    let windows: Vec<(f32, f32)> = plan.windows[side].iter().map(|o| ((o.0 - t) * flip, (o.1 - t) * flip)).map(|(a, b)| (a.min(b), a.max(b))).collect();
                    let fridge = (w * 0.5 - 0.74, w * 0.5);
                    if windows.iter().any(|o| o.0 < fridge.1 && o.1 > fridge.0) {
                        plan.taken.pop();
                        continue;
                    }
                    self.kitchen_run(rng, &s, w, &windows);
                    plan.tall[side].push((t - w * 0.5, t + w * 0.5));
                    let c = s.moved(0.0, 1.5).p;
                    let h = footprint(s.face, w, 1.6);
                    self.tiles((c - h).max(Vec2::new(room.x0, room.z0)), (c + h).min(Vec2::new(room.x1, room.z1)), room.y, Paint::Tile);
                    break 'run;
                }
            }
        }
        let along_x = room.w() >= room.d();
        for (w, wide) in [(1.6, 1.7), (1.1, 1.2)] {
            let size = if along_x { Vec2::new(wide, 2.2) } else { Vec2::new(2.2, wide) };
            let turned = Vec2::new(size.y, size.x);
            let (p, face) = match plan.floor(size.x, size.y, 0.3) {
                Some(p) => (p, if along_x { Vec2::Y } else { Vec2::X }),
                None => match plan.floor(turned.x, turned.y, 0.3) {
                    Some(p) => (p, if along_x { Vec2::X } else { Vec2::Y }),
                    None => continue,
                },
            };
            self.dining(rng, &Spot { p, face, y: room.y }, w);
            break;
        }
        if let Some(s) = plan.anywhere(1.2, 0.46, false, 0.9, 0.7) {
            self.sideboard(&s, 1.2);
        }
        // A pedal bin and a plant.
        if let Some(s) = plan.anywhere(0.4, 0.4, false, 1.0, 0.3) {
            self.put_shape(&s, Shape::Cylinder, (0.0, 0.32, 0.2), (0.34, 0.64, 0.34), Paint::Metal);
            self.put_shape(&s, Shape::Cylinder, (0.0, 0.66, 0.2), (0.36, 0.05, 0.36), Paint::Dark);
        }
        if let Some(s) = plan.anywhere(0.5, 0.5, false, 0.0, 0.3) {
            self.plant(rng, &s);
        }
    }

    fn bedroom(&mut self, rng: &mut Rng, plan: &mut Layout) {
        let room = plan.room;
        for double in [true, false] {
            let w = if double { 1.72 } else { 1.12 };
            let Some(s) = plan.anywhere(w + 1.0, 2.1, false, 0.5, 0.7).or_else(|| plan.anywhere(w, 2.1, false, 0.1, 0.6)) else { continue };
            let field = *rng.pick(&[Paint::Petrol, Paint::Ochre, Paint::Rose, Paint::Navy]).unwrap_or(&Paint::Haze);
            self.rug(s.moved(0.0, 1.55).p, footprint(s.face, w + 1.3, 1.9), room.y, field, Paint::Linen);
            self.bed(rng, &s, double);
            for a in [-1.0, 1.0] {
                let n = s.moved(a * (w * 0.5 + 0.27), 0.0);
                if plan.inside(n.rect(0.44, 0.42)) && !plan.doors.iter().any(|d| overlap(n.rect(0.44, 0.42), *d, 0.0)) {
                    self.nightstand(&n);
                }
            }
            break;
        }
        if let Some(s) = plan.anywhere(1.3, 0.62, true, 0.9, 0.8) {
            self.wardrobe(rng, &s, 1.3);
        }
        if let Some(s) = plan.anywhere(1.12, 0.48, true, 0.1, 0.8) {
            self.dresser(&s);
        } else if let Some(s) = plan.anywhere(1.2, 0.46, false, 0.1, 0.8) {
            self.sideboard(&s, 1.2);
        }
        if let Some(s) = plan.anywhere(1.5, 1.4, false, 0.8, 0.3) {
            self.workstation(rng, &s);
        }
        if let Some(s) = plan.anywhere(0.95, 0.95, false, 0.9, 0.5) {
            let cloth = *rng.pick(&[Paint::Petrol, Paint::Rose, Paint::Ochre]).unwrap_or(&Paint::Sage);
            self.sofa(rng, &s, 0.95, cloth);
        }
        for want in [0.0, 1.0] {
            if let Some(s) = plan.anywhere(0.5, 0.5, false, want, 0.3) {
                self.plant(rng, &s);
            }
        }
        // A big room takes a bench and a second rug out in the middle.
        if room.w().min(room.d()) > 3.6
            && let Some(p) = plan.floor(2.4, 1.8, 0.4)
        {
            self.rug(p, Vec2::new(1.2, 0.9), room.y, Paint::Linen, Paint::Rose);
            let s = Spot { p, face: Vec2::Y, y: room.y };
            self.table(&s, 1.2, 0.45, 0.45, Paint::Rose, Paint::Walnut);
        }
    }

    fn office(&mut self, rng: &mut Rng, plan: &mut Layout) {
        let room = plan.room;
        let desks = ((room.w() * room.d()) / 9.0).clamp(1.0, 5.0) as usize;
        for i in 0..desks {
            if let Some(s) = plan.anywhere(1.6, 1.45, false, [0.15, 0.6, 0.95, 0.4, 0.8][i], 0.35) {
                self.workstation(rng, &s);
            }
        }
        if let Some((side, t)) = plan.bare(1.7) {
            self.whiteboard(&room.at_wall(side, t));
        }
        if let Some(s) = plan.anywhere(1.5, 0.6, false, 0.95, 0.7) {
            self.cabinets(&s, 3);
        }
        if let Some(s) = plan.anywhere(1.0, 0.38, true, 0.1, 0.7) {
            self.bookcase(rng, &s, 1.0);
        }
        let along_x = room.w() >= room.d();
        let size = if along_x { Vec2::new(1.8, 2.2) } else { Vec2::new(2.2, 1.8) };
        if let Some(p) = plan.floor(size.x, size.y, 0.4) {
            let s = Spot { p, face: if along_x { Vec2::Y } else { Vec2::X }, y: room.y };
            self.table(&s, 1.7, 0.9, 0.76, Paint::Walnut, Paint::Iron);
            self.put(&s, (-0.3, 0.77, 0.1), (0.3, 0.02, 0.22), Paint::Porcelain);
            self.put(&s, (0.4, 0.79, -0.1), (0.24, 0.06, 0.32), Paint::Navy);
            for (a, front) in [(-0.42, -1.0), (0.42, -1.0), (-0.42, 1.0), (0.42, 1.0)] {
                let c = s.moved(a, front * 0.68);
                self.chair(&if front > 0.0 { c.turned() } else { c }, Paint::Iron);
            }
        }
        // A water cooler and a plant.
        if let Some(s) = plan.anywhere(0.42, 0.42, false, 0.5, 0.4) {
            self.body(&s, 0.0, 0.2, 0.34, 0.34, (0.0, 0.95), Paint::Porcelain, false);
            self.put_shape(&s, Shape::Cylinder, (0.0, 1.17, 0.2), (0.28, 0.42, 0.28), Paint::Haze);
            self.put(&s, (0.0, 0.78, 0.38), (0.2, 0.1, 0.02), Paint::Dark);
        }
        for want in [0.0, 1.0] {
            if let Some(s) = plan.anywhere(0.5, 0.5, false, want, 0.3) {
                self.plant(rng, &s);
            }
        }
    }

    fn shop(&mut self, rng: &mut Rng, plan: &mut Layout) {
        let room = plan.room;
        // The counter stands out from a wall, with room behind it to serve.
        for side in plan.walls.clone() {
            if let Some(s) = plan.against(side, 2.1, 1.6, false, 0.85, 0.9) {
                self.till(&s.moved(0.0, 0.95));
                self.put(&s, (0.0, 1.5, 0.12), (1.8, 0.035, 0.24), Paint::Oak);
                for k in 0..6 {
                    self.put_shape(&s, Shape::Cylinder, (-0.75 + k as f32 * 0.3, 1.64, 0.12), (0.12, 0.24, 0.12), [Paint::Coral, Paint::Mustard, Paint::Porcelain, Paint::Teal, Paint::Blush, Paint::Copper][k]);
                }
                break;
            }
        }
        if let Some(s) = plan.anywhere(1.3, 0.7, true, 0.1, AISLE) {
            self.cooler(rng, &s, 1.3);
        }
        for want in [0.5, 0.1, 0.9] {
            if let Some(s) = plan.anywhere(1.8, 0.62, true, want, AISLE) {
                self.gondola(rng, &s.moved(0.0, 0.31), 1.8, false, 1.9);
            }
        }
        let along_x = room.w() >= room.d();
        for _ in 0..3 {
            let length = if room.w().max(room.d()) > 7.0 { 2.6 } else { 1.8 };
            let size = if along_x { Vec2::new(length, 0.65) } else { Vec2::new(0.65, length) };
            if let Some(p) = plan.floor(size.x, size.y, 1.0) {
                self.gondola(rng, &Spot { p, face: if along_x { Vec2::Y } else { Vec2::X }, y: room.y }, length, true, 1.35);
            }
        }
        if let Some(p) = plan.floor(1.0, 1.0, 0.8) {
            // A bin of fruit.
            let s = Spot { p, face: Vec2::Y, y: room.y };
            self.body(&s, 0.0, 0.0, 0.95, 0.95, (0.0, 0.7), Paint::Oak, false);
            for i in 0..16 {
                let (a, b) = ((i % 4) as f32 * 0.21 - 0.32, (i / 4) as f32 * 0.21 - 0.32);
                self.put_shape(&s, Shape::Shard, (a, 0.74, b), (0.2, 0.2, 0.2), if i % 8 < 4 { Paint::Coral } else { Paint::LeafLight });
            }
        }
    }
}
