//! Meshes made in code, without any graphics: softened boxes, turned pots, stems and leaves.
//! Lengths are metres, and so are texture coordinates; a [`Look`] says what it is covered with.

use std::collections::{HashMap, HashSet};
use glam::{Vec2, Vec3, Vec4};
use std::f32::consts::{PI, TAU};

/// What a surface is made of. Each has a texture of its own in `grain.rs`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub enum Look {
    Paint,
    Boards,
    Wood,
    Plaster,
    Terracotta,
    Glaze,
    Soil,
    Leaf,
    Stem,
    Petal,
    Cloth,
    Rug,
    Metal,
    Tiles,
    Grass,
    Stone,
    Fruit,
    /// Panes that are seen through.
    Glass,
}

impl Look {
    pub const ALL: [Look; 18] = [
        Look::Paint, Look::Boards, Look::Wood, Look::Plaster, Look::Terracotta, Look::Glaze, Look::Soil, Look::Leaf, Look::Stem,
        Look::Petal, Look::Cloth, Look::Rug, Look::Metal, Look::Tiles, Look::Grass, Look::Stone, Look::Fruit, Look::Glass,
    ];
}

/// A place and a way to stand: what is drawn about the origin is put there.
#[derive(Clone, Copy, Debug)]
pub struct Stand {
    pub x: Vec3,
    pub y: Vec3,
    pub z: Vec3,
    pub at: Vec3,
}

impl Stand {
    pub const HERE: Stand = Stand { x: Vec3::X, y: Vec3::Y, z: Vec3::Z, at: Vec3::ZERO };

    /// At a place, turned about the vertical and then leaning back about its own x.
    pub fn turned(at: Vec3, turn: f32, lean: f32) -> Self {
        let (s, c) = turn.sin_cos();
        let (x, z) = (Vec3::new(c, 0.0, -s), Vec3::new(s, 0.0, c));
        let (ls, lc) = lean.sin_cos();
        Self { x, y: Vec3::Y * lc + z * ls, z: z * lc - Vec3::Y * ls, at }
    }

    /// With its own y pointing this way.
    pub fn along(at: Vec3, y: Vec3) -> Self {
        let y = y.normalize_or(Vec3::Y);
        let side = if y.x.abs() < 0.9 { Vec3::X } else { Vec3::Z };
        let z = side.cross(y).normalize_or(Vec3::Z);
        Self { x: y.cross(z), y, z, at }
    }

    pub fn way(&self, v: Vec3) -> Vec3 {
        self.x * v.x + self.y * v.y + self.z * v.z
    }

    pub fn point(&self, v: Vec3) -> Vec3 {
        self.at + self.way(v)
    }

    /// Where something stands that stands so in this.
    pub fn and(&self, inner: &Stand) -> Stand {
        Stand { x: self.way(inner.x), y: self.way(inner.y), z: self.way(inner.z), at: self.point(inner.at) }
    }
}

/// A smooth way through some points, with so many steps from each to the next.
pub fn curve(points: &[Vec3], steps: usize) -> Vec<Vec3> {
    let at = |i: isize| points[i.clamp(0, points.len() as isize - 1) as usize];
    let mut out = Vec::new();
    for i in 0..points.len() as isize - 1 {
        let [a, b, c, d] = [at(i - 1), at(i), at(i + 1), at(i + 2)];
        for k in 0..steps {
            let t = k as f32 / steps as f32;
            out.push((b * 2.0 + (c - a) * t + (a * 2.0 - b * 5.0 + c * 4.0 - d) * (t * t) + (b * 3.0 - a - c * 3.0 + d) * (t * t * t)) * 0.5);
        }
    }
    out.extend(points.last());
    out
}

/// A part of a shape that hangs together: its corners, how large its triangles are, which way they face in all, and how many.
#[derive(Default)]
struct Piece {
    corners: Vec<u32>,
    faces: Vec3,
    area: f32,
    many: usize,
}

/// A mesh being made.
#[derive(Clone)]
pub struct Shape {
    pub pos: Vec<[f32; 3]>,
    pub nor: Vec<[f32; 3]>,
    pub uv: Vec<[f32; 2]>,
    /// Which way u runs, and on which side v is.
    pub tan: Vec<[f32; 4]>,
    pub col: Vec<[f32; 4]>,
    pub idx: Vec<u32>,
    pub stand: Stand,
}

impl Default for Shape {
    fn default() -> Self {
        Self { pos: Vec::new(), nor: Vec::new(), uv: Vec::new(), tan: Vec::new(), col: Vec::new(), idx: Vec::new(), stand: Stand::HERE }
    }
}

/// An sRGB colour as light: `0xb5653f`.
pub fn hex(h: u32) -> Vec3 {
    let part = |shift: u32| (((h >> shift) & 255) as f32 / 255.0).powf(2.2);
    Vec3::new(part(16), part(8), part(0))
}

pub fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// How a leaf or a petal is cut and hangs.
#[derive(Clone, Copy)]
pub struct Cut {
    /// Half its width at `t` along it, 0 to 1, as a part of the greatest.
    pub outline: fn(f32) -> f32,
    /// Radians it bends down from its foot to its tip.
    pub droop: f32,
    /// How far its halves are folded up.
    pub fold: f32,
    pub pieces: usize,
    /// Its edges lie this much further out than its middle.
    pub sweep: f32,
    pub wave: f32,
    pub roll: f32,
}

impl Cut {
    pub fn new(outline: fn(f32) -> f32) -> Self {
        Self { outline, droop: 0.6, fold: 0.25, pieces: 7, sweep: 0.0, wave: 0.0, roll: 0.0 }
    }
}

/// Points across a leaf.
const ACROSS: usize = 5;
/// Large plain faces are cut into squares about so long, so that light can differ over them.
const PATCH: f32 = 0.45;

impl Shape {
    /// The same for whoever looks from further off, where a point of the screen is about a third of `cell` metres. A leaf, a
    /// petal or a berry becomes a card as large and of the same colour: merely thinned out, flowers would fade as one goes
    /// away. In what is larger, corners that share a cell and face the same way become one. None if that saves too little.
    pub fn coarser(&self, cell: f32) -> Option<Shape> {
        /// A shape with fewer corners costs next to nothing as it is.
        const WORTH_IT: usize = 300;
        /// At most this part of the triangles may be left.
        const SAVES: f32 = 0.7;
        /// How many cells long a leaf may be and still be a card.
        const CARD: f32 = 4.0;
        if self.pos.len() < WORTH_IT {
            return None;
        }
        let triangles = self.idx.as_chunks::<3>().0;
        let mut out = Shape { stand: self.stand, ..Shape::default() };
        // What hangs together, by the first corner of each.
        let mut first: Vec<u32> = (0..self.pos.len() as u32).collect();
        fn root(first: &mut [u32], mut i: u32) -> u32 {
            while first[i as usize] != i {
                first[i as usize] = first[first[i as usize] as usize];
                i = first[i as usize];
            }
            i
        }
        for t in triangles {
            let [a, b, c] = t.map(|i| root(&mut first, i));
            let least = a.min(b).min(c);
            for i in [a, b, c] {
                first[i as usize] = least;
            }
        }
        let mut pieces: HashMap<u32, Piece> = HashMap::new();
        let mut order = Vec::new();
        for i in 0..self.pos.len() as u32 {
            let r = root(&mut first, i);
            pieces.entry(r).or_insert_with(|| { order.push(r); Piece::default() }).corners.push(i);
        }
        for t in triangles {
            let piece = pieces.entry(root(&mut first, t[0])).or_default();
            let [a, b, c] = t.map(|i| Vec3::from_array(self.pos[i as usize]));
            let area = (b - a).cross(c - a) * 0.5;
            (piece.faces, piece.area, piece.many) = (piece.faces + area, piece.area + area.length(), piece.many + 1);
        }
        let mut carded = vec![false; self.pos.len()];
        for r in order {
            let piece = &pieces[&r];
            if self.card(piece, cell * CARD, &mut out) {
                piece.corners.iter().for_each(|i| carded[*i as usize] = true);
            }
        }
        let mut find: HashMap<([i32; 3], u8), u32> = HashMap::new();
        let mut all: Vec<(Vec3, Vec3, Vec4, f32, usize)> = Vec::new();
        let begin = out.pos.len() as u32;
        let to: Vec<u32> = (0..self.pos.len()).map(|i| {
            if carded[i] {
                return 0;
            }
            let (p, n) = (Vec3::from_array(self.pos[i]), Vec3::from_array(self.nor[i]));
            let faces = (n.x > 0.0) as u8 | ((n.y > 0.0) as u8) << 1 | ((n.z > 0.0) as u8) << 2;
            let k = *find.entry(((p / cell).floor().as_ivec3().to_array(), faces)).or_insert_with(|| {
                all.push((Vec3::ZERO, Vec3::ZERO, Vec4::ZERO, 0.0, i));
                all.len() as u32 - 1
            });
            let one = &mut all[k as usize];
            *one = (one.0 + p, one.1 + n, one.2 + Vec4::from_array(self.col[i]), one.3 + 1.0, one.4);
            begin + k
        }).collect();
        for x in &all {
            out.pos.push((x.0 / x.3).to_array());
            out.nor.push(x.1.normalize_or(Vec3::from_array(self.nor[x.4])).to_array());
            out.col.push((x.2 / x.3).to_array());
            out.uv.push(self.uv[x.4]);
            out.tan.push(self.tan[x.4]);
        }
        let mut seen: HashSet<[u32; 3]> = HashSet::new();
        for t in triangles.iter().filter(|t| !carded[t[0] as usize]) {
            let t = t.map(|i| to[i as usize]);
            let mut key = t;
            key.sort_unstable();
            if key[0] != key[1] && key[1] != key[2] && seen.insert(key) {
                out.idx.extend(t);
            }
        }
        (!out.idx.is_empty() && out.idx.len() as f32 <= self.idx.len() as f32 * SAVES).then_some(out)
    }

    /// Adds a piece as a diamond from one end of it to the other, as wide as it has to be to cover as much; or two of them
    /// crosswise if it is round. False if it is longer than that, or not worth it.
    fn card(&self, piece: &Piece, longest: f32, out: &mut Shape) -> bool {
        /// Of a sheet, so much of its area faces the same way at least.
        const SHEET: f32 = 0.4;
        /// What is round covers a quarter of its surface.
        const COVERS: f32 = 0.25;
        let at = |i: &u32| Vec3::from_array(self.pos[*i as usize]);
        let furthest = |from: Vec3| piece.corners.iter().map(at).max_by(|a, b| a.distance_squared(from).total_cmp(&b.distance_squared(from))).unwrap_or(from);
        let sheet = piece.faces.length() > piece.area * SHEET;
        if piece.many <= if sheet { 2 } else { 8 } || piece.area <= 0.0 {
            return false;
        }
        let a = furthest(at(&piece.corners[0]));
        let b = furthest(a);
        let long = a.distance(b);
        if long > longest || long <= 0.0 {
            return false;
        }
        let n = piece.corners.len() as f32;
        let middle = piece.corners.iter().map(at).sum::<Vec3>() / n;
        let colour = piece.corners.iter().map(|i| Vec4::from_array(self.col[*i as usize])).sum::<Vec4>() / n;
        let like = piece.corners[piece.corners.len() / 2] as usize;
        let shone_on = piece.corners.iter().map(|i| Vec3::from_array(self.nor[*i as usize])).sum::<Vec3>().normalize_or(Vec3::Y);
        let way = (b - a) / long;
        let face = if sheet { piece.faces.normalize_or(Vec3::Y) } else { way.any_orthonormal_vector() };
        let wide = 2.0 * piece.area * if sheet { 1.0 } else { COVERS } / long;
        let mut diamond = |face: Vec3| {
            let side = face.cross(way).normalize_or(way.any_orthonormal_vector()) * wide * 0.5;
            let begin = out.pos.len() as u32;
            for p in [a, middle + side, b, middle - side] {
                out.pos.push(p.to_array());
                out.nor.push(if sheet { shone_on } else { (p - middle).normalize_or(Vec3::Y) }.to_array());
                out.col.push(colour.to_array());
                out.uv.push(self.uv[like]);
                out.tan.push(way.extend(1.0).to_array());
            }
            let corners = [0, 2, 1, 0, 3, 2].map(|i| begin + i);
            out.idx.extend(corners);
            if !sheet {
                // (What is round is only seen from outside otherwise.)
                out.idx.extend(corners.iter().rev());
            }
        };
        diamond(face);
        if !sheet {
            diamond(face.cross(way));
        }
        true
    }

    /// Adds another shape to it.
    pub fn join(&mut self, other: Shape) {
        let first = self.pos.len() as u32;
        self.pos.extend(other.pos);
        self.nor.extend(other.nor);
        self.uv.extend(other.uv);
        self.tan.extend(other.tan);
        self.col.extend(other.col);
        self.idx.extend(other.idx.iter().map(|i| i + first));
    }

    pub fn is_empty(&self) -> bool {
        self.idx.is_empty()
    }

    pub fn point(&mut self, p: Vec3, n: Vec3, uv: Vec2, along: Vec3, colour: Vec3) -> u32 {
        let n = self.stand.way(n).normalize_or(Vec3::Y);
        let along = self.stand.way(along);
        let t = (along - n * along.dot(n)).normalize_or(n.any_orthonormal_vector());
        self.pos.push(self.stand.point(p).to_array());
        self.nor.push(n.to_array());
        self.uv.push(uv.to_array());
        self.tan.push([t.x, t.y, t.z, 1.0]);
        self.col.push([colour.x, colour.y, colour.z, 1.0]);
        self.pos.len() as u32 - 1
    }

    /// Faces the way its corners' normals do.
    pub fn tri(&mut self, a: u32, b: u32, c: u32) {
        let p = |i: u32| Vec3::from_array(self.pos[i as usize]);
        let n = |i: u32| Vec3::from_array(self.nor[i as usize]);
        if (p(b) - p(a)).cross(p(c) - p(a)).dot(n(a) + n(b) + n(c)) >= 0.0 { self.idx.extend([a, b, c]) } else { self.idx.extend([a, c, b]) }
    }

    pub fn quad(&mut self, a: u32, b: u32, c: u32, d: u32) {
        self.tri(a, b, c);
        self.tri(a, c, d);
    }

    /// A board that may lie aslant: from one point to another along its edge, so far down and so thick. All its
    /// sides are there to be seen.
    pub fn plank(&mut self, [a, b]: [Vec3; 2], down: Vec3, thick: Vec3, colour: Vec3) {
        let long = b - a;
        let middle = a + (long + down + thick) * 0.5;
        for (to, by, off) in [(long, down, thick), (long, thick, down), (down, thick, long)] {
            for from in [a, a + off] {
                let face = from + (to + by) * 0.5;
                let n = to.cross(by).normalize_or(Vec3::Y);
                let n = if n.dot(face - middle) < 0.0 { -n } else { n };
                let size = Vec2::new(to.length(), by.length());
                let at = [(from, Vec2::ZERO), (from + to, Vec2::new(size.x, 0.0)), (from + to + by, size), (from + by, Vec2::new(0.0, size.y))].map(|(p, uv)| self.point(p, n, uv, to, colour));
                self.quad(at[0], at[1], at[2], at[3]);
            }
        }
    }

    /// A box from corner to corner. `round` is how far its edges are rounded off; soft things
    /// have a `soft` rounding of several steps. Wood grain runs along its longest side.
    pub fn block(&mut self, lo: Vec3, hi: Vec3, colour: Vec3, round: f32, soft: bool) -> &mut Self {
        let (mid, half) = ((lo + hi) * 0.5, (hi - lo) * 0.5);
        let r = round.min(half.min_element() * 0.98);
        let long = if half.x >= half.y && half.x >= half.z { 0 } else if half.y >= half.z { 1 } else { 2 };
        // Where the grid lines of a side lie, from edge to edge.
        let lines = |h: f32| -> Vec<f32> {
            let steps: &[f32] = if soft { &[0.0, 0.25, 0.58, 1.0] } else if r > 0.0 { &[0.0, 1.0] } else { &[0.0] };
            let mut l: Vec<f32> = steps.iter().map(|s| -h + r * s).collect();
            let n = ((h * 2.0 / PATCH).ceil() as usize).max(1);
            l.extend((1..n).map(|i| -h + 2.0 * h * i as f32 / n as f32).filter(|x| x.abs() < h - r - 0.001));
            l.extend(steps.iter().rev().map(|s| h - r * s));
            l
        };
        let axis = [Vec3::X, Vec3::Y, Vec3::Z];
        for f in 0..3 {
            let (mut u, mut v) = ((f + 1) % 3, (f + 2) % 3);
            if v == long {
                (u, v) = (v, u);
            }
            let (us, vs) = (lines(half[u]), lines(half[v]));
            for side in [-1.0_f32, 1.0] {
                let first = self.pos.len() as u32;
                for b in &vs {
                    for a in &us {
                        let p = axis[f] * (half[f] * side) + axis[u] * *a + axis[v] * *b;
                        let core = p.clamp(-half + Vec3::splat(r), half - Vec3::splat(r));
                        let n = if r <= 0.0 { axis[f] * side } else { (p - core).normalize_or(axis[f] * side) };
                        let at = mid + if r <= 0.0 { p } else { core + n * r };
                        self.point(at, n, Vec2::new(at[u], at[v]), axis[u], colour);
                    }
                }
                let wide = us.len() as u32;
                for j in 0..vs.len() as u32 - 1 {
                    for i in 0..wide - 1 {
                        let a = first + j * wide + i;
                        self.quad(a, a + 1, a + wide + 1, a + wide);
                    }
                }
            }
        }
        self
    }

    /// Turns a profile of (radius, height) about the vertical. Sharp corners stay sharp.
    pub fn lathe(&mut self, at: Vec3, profile: &[(f32, f32)], colour: Vec3, sides: usize) -> &mut Self {
        const SHARP: f32 = 0.72;
        let normals: Vec<Vec2> = profile.windows(2).map(|w| Vec2::new(w[1].1 - w[0].1, w[0].0 - w[1].0).normalize_or_zero()).collect();
        let mut run = 0.0;
        for (i, w) in profile.windows(2).enumerate() {
            let own = normals[i];
            let soft = |j: Option<usize>| j.and_then(|j| normals.get(j)).filter(|n| n.dot(own) > SHARP).map_or(own, |n| (*n + own).normalize_or_zero());
            let ends = [(w[0], soft(i.checked_sub(1)), run), (w[1], soft(Some(i + 1)), run + Vec2::new(w[1].0 - w[0].0, w[1].1 - w[0].1).length())];
            run = ends[1].2;
            let first = self.pos.len() as u32;
            for ((radius, high), n, along) in ends {
                for s in 0..=sides {
                    let a = s as f32 / sides as f32 * TAU;
                    let (sin, cos) = a.sin_cos();
                    self.point(at + Vec3::new(radius * cos, high, radius * sin), Vec3::new(n.x * cos, n.y, n.x * sin), Vec2::new(a * 0.12, along), Vec3::new(-sin, 0.0, cos), colour);
                }
            }
            let ring = sides as u32 + 1;
            for s in 0..sides as u32 {
                self.quad(first + s, first + s + 1, first + ring + s + 1, first + ring + s);
            }
        }
        self
    }

    pub fn ball(&mut self, at: Vec3, r: f32, colour: Vec3, sides: usize, squash: f32) -> &mut Self {
        let (first, rows, ring) = (self.pos.len() as u32, (sides / 2).max(4) as u32, sides as u32 + 1);
        for j in 0..=rows {
            for i in 0..ring {
                let (t, a) = (j as f32 / rows as f32 * PI, i as f32 / sides as f32 * TAU);
                let n = Vec3::new(t.sin() * a.cos(), t.cos(), t.sin() * a.sin());
                self.point(at + n * Vec3::new(r, r * squash, r), n, Vec2::new(a * r, t * r), Vec3::new(-a.sin(), 0.0, a.cos()), colour);
            }
        }
        for j in 0..rows {
            for i in 0..ring - 1 {
                let a = first + j * ring + i;
                self.quad(a, a + 1, a + ring + 1, a + ring);
            }
        }
        self
    }

    /// A stem, a wire or a chair leg through `points`. `flat` below 1 makes it a thick blade,
    /// lying across `up`.
    pub fn tube(&mut self, points: &[Vec3], sides: usize, flat: Option<f32>, radius: impl Fn(f32) -> f32, colour: impl Fn(f32) -> Vec3) -> &mut Self {
        let (first, n, ring) = (self.pos.len() as u32, points.len(), sides as u32 + 1);
        if n < 2 {
            return self;
        }
        let mut side: Option<Vec3> = None;
        let mut run = 0.0;
        for i in 0..n {
            let way = (points[(i + 1).min(n - 1)] - points[i.saturating_sub(1)]).normalize_or(Vec3::Y);
            let across = match (flat, side) {
                (Some(_), _) => Vec3::Y.cross(way).normalize_or(Vec3::X),
                (None, Some(s)) => (s - way * s.dot(way)).normalize_or(way.any_orthonormal_vector()),
                (None, None) => way.any_orthonormal_vector(),
            };
            side = Some(across);
            let up = way.cross(across);
            let t = i as f32 / (n - 1) as f32;
            let (r, c, thin) = (radius(t), colour(t), flat.unwrap_or(1.0));
            if i > 0 {
                run += points[i].distance(points[i - 1]);
            }
            for s in 0..=sides {
                let a = s as f32 / sides as f32 * TAU;
                let (sin, cos) = a.sin_cos();
                let normal = (across * cos * thin + up * sin).normalize_or(up);
                self.point(points[i] + across * (cos * r) + up * (sin * r * thin), normal, Vec2::new(run, a * r), way, c);
            }
        }
        for i in 0..n as u32 - 1 {
            for s in 0..sides as u32 {
                let a = first + i * ring + s;
                self.quad(a, a + 1, a + ring + 1, a + ring);
            }
        }
        self
    }

    /// One leaf or petal from its foot, pointing `yaw` round and `pitch` up. Its texture runs
    /// 0 to 1 along it and across it, for the veins.
    pub fn leaf(&mut self, foot: Vec3, yaw: f32, pitch: f32, long: f32, wide: f32, cut: Cut, colour: impl Fn(f32, f32) -> Vec3) {
        let (first, round) = (self.pos.len() as u32, Vec3::new(yaw.cos(), 0.0, yaw.sin()));
        let mut at = foot;
        for i in 0..=cut.pieces {
            let t = i as f32 / cut.pieces as f32;
            let (sin, cos) = (pitch - cut.droop * t.powf(1.25)).sin_cos();
            let way = round * cos + Vec3::Y * sin;
            let side = Vec3::new(-round.z, 0.0, round.x);
            let face = side.cross(way);
            let (rs, rc) = cut.roll.sin_cos();
            let (side, face) = (side * rc + face * rs, face * rc - side * rs);
            let w = wide * (cut.outline)(t);
            for j in 0..ACROSS {
                let s = j as f32 / 2.0 - 1.0;
                let far = s.abs();
                let ripple = (t * 17.0 + s * 3.0).sin() * cut.wave * far * wide;
                let p = at + side * (s * w) + face * (far * far * w * cut.fold + ripple) + way * (cut.sweep * far * far * long);
                self.point(p, face - side * (s * cut.fold * 1.6), Vec2::new(t, s * 0.5 + 0.5), way, colour(t, s));
            }
            at += way * (long / cut.pieces as f32);
        }
        for i in 0..cut.pieces as u32 {
            for j in 0..ACROSS as u32 - 1 {
                let a = first + i * ACROSS as u32 + j;
                self.quad(a, a + 1, a + ACROSS as u32 + 1, a + ACROSS as u32);
            }
        }
    }

    /// Multiplies every point's colour by what `light` says of where it is and how it faces.
    pub fn lit(&mut self, light: impl Fn(Vec3, Vec3) -> Vec3) {
        for ((p, n), c) in self.pos.iter().zip(&self.nor).zip(&mut self.col) {
            let l = light(Vec3::from_array(*p), Vec3::from_array(*n));
            *c = [c[0] * l.x, c[1] * l.y, c[2] * l.z, c[3]];
        }
    }
}

/// Small and repeatable chance.
pub struct Dice(u32);

impl Dice {
    pub fn new(seed: u32) -> Self {
        Self(seed.wrapping_mul(2_654_435_761).max(1))
    }

    /// 0 to 1.
    pub fn roll(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / 16_777_216.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Many leaves from further off: as much of them, of the same colour, and lit from the same side.
    #[test]
    fn leaves_far_off_are_cards_that_look_alike() {
        let mut shape = Shape::default();
        let cut = Cut::new(|t| (PI * t).sin());
        for i in 0..40 {
            shape.leaf(Vec3::new(i as f32 * 0.1, 0.0, 0.0), i as f32, 0.3, 0.03, 0.01, cut, |_, _| Vec3::new(0.8, 0.2, 0.1));
        }
        let less = shape.coarser(0.014).expect("less");
        assert_eq!(less.idx.len(), 40 * 2 * 3);
        // What is turned to whoever looks, and how that goes with the side that is lit.
        let sums = |s: &Shape| s.idx.as_chunks::<3>().0.iter().fold((0.0, 0.0), |sum, t| {
            let [a, b, c] = t.map(|i| Vec3::from_array(s.pos[i as usize]));
            let area = (b - a).cross(c - a) * 0.5;
            (sum.0 + area.length(), sum.1 + area.dot(Vec3::from_array(s.nor[t[0] as usize])))
        });
        let (was, is) = (sums(&shape), sums(&less));
        assert!((is.0 / was.0 - 1.0).abs() < 0.02, "{was:?} {is:?}");
        assert!((is.1 / was.1 - 1.0).abs() < 0.2, "{was:?} {is:?}");
        assert!(less.col.iter().all(|c| (c[0] - 0.8).abs() < 1e-3 && (c[1] - 0.2).abs() < 1e-3));
    }
}
