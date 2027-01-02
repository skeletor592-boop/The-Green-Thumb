//! Closed forms made of triangles, and what can be done to them: turned on a lathe, cut out of a
//! sheet, drawn as a tube, rounded, bent, painted, and cut into one another.
//!
//! A [`Net`] is worked on as plain data, so this needs no window and no renderer; [`Net::mesh`]
//! hands it over when it is done.

use bevy::{asset::RenderAssetUsages, mesh::{Indices, PrimitiveTopology}, prelude::*};
use std::{collections::HashMap, f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU}};

/// Two faces that meet at less than this angle look like one round one, in radians.
const ROUND: f32 = 0.70;
/// Nearer than this is the same place, in metres.
const SAME: f32 = 1e-5;
/// Triangles are never made so fine that there are more of them than this.
const MOST: usize = 90_000;

/// Triangles with a color at every corner. They are wound so that they look outward.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Net {
    /// The corners, in metres.
    pub at: Vec<Vec3>,
    /// Which way each corner faces.
    pub normal: Vec<Vec3>,
    /// The color at each corner.
    pub color: Vec<Vec3>,
    /// Which three corners belong together.
    pub index: Vec<[u32; 3]>,
}

impl Net {
    fn add(&mut self, at: Vec3, normal: Vec3) -> u32 {
        self.at.push(at);
        self.normal.push(normal);
        self.color.push(Vec3::ONE);
        self.at.len() as u32 - 1
    }
    /// A triangle, unless it is only a line.
    fn tri(&mut self, t: [u32; 3]) {
        let [a, b, c] = t.map(|i| self.at[i as usize]);
        if (b - a).cross(c - a).length_squared() > 1e-16 {
            self.index.push(t);
        }
    }
    /// A sheet of rows by columns. Across crossed with up looks outward.
    fn sheet(&mut self, across: usize, up: usize, f: impl Fn(usize, usize) -> (Vec3, Vec3)) {
        let first = self.at.len() as u32;
        for j in 0..=up {
            for i in 0..=across {
                let (p, n) = f(i, j);
                self.add(p, n);
            }
        }
        let wide = across as u32 + 1;
        for j in 0..up as u32 {
            for i in 0..across as u32 {
                let a = first + j * wide + i;
                self.tri([a, a + 1, a + wide + 1]);
                self.tri([a, a + wide + 1, a + wide]);
            }
        }
    }
    /// A flat face of any number of corners that is not dented.
    fn face(&mut self, corners: &[Vec3]) {
        let n = corners.len();
        // (Some may have fallen together: the widest corner knows which way it looks.)
        let normal = (0..n).map(|k| (corners[(k + 1) % n] - corners[k]).cross(corners[(k + 2) % n] - corners[k])).max_by(|a, b| a.length_squared().total_cmp(&b.length_squared())).unwrap_or(Vec3::Y).normalize_or(Vec3::Y);
        let first = self.at.len() as u32;
        corners.iter().for_each(|c| { self.add(*c, normal); });
        (1..n as u32 - 1).for_each(|k| self.tri([first, first + k, first + k + 1]));
    }

    // ---- Forms ----------------------------------------------------------------------------------

    /// A skin of clay as it came from the fire.
    pub fn of(skin: &crate::sculpt::Skin) -> Self {
        let (at, normal, color, index) = skin.triangles();
        Self { at, normal, color, index }
    }
    /// Of flat faces, each with its corners the way round that looks outward.
    pub fn solid(faces: &[Vec<Vec3>]) -> Self {
        let mut net = Self::default();
        faces.iter().for_each(|f| net.face(f));
        net
    }
    /// A block of these measures; `round` is how far in from its edges it is rounded off, in metres.
    pub fn block(size: Vec3, round: f32) -> Self {
        /// Steps from the flat of a side to the middle of a rounded edge.
        const STEPS: usize = 3;
        let half = size.abs() * 0.5;
        let r = round.min(half.min_element() * 0.999);
        let mut net = Self::default();
        for axis in 0..3 {
            for side in [1.0f32, -1.0] {
                let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
                // (Across crossed with up has to look outward.)
                let (u, v) = if side > 0.0 { (u, v) } else { (v, u) };
                let line = |h: f32| -> Vec<f32> {
                    if r <= SAME {
                        return vec![-h, h];
                    }
                    let edge = |i: usize| (h - r) + r * (i as f32 / STEPS as f32 * FRAC_PI_4).tan();
                    (0..=STEPS).rev().map(|i| -edge(i)).chain((0..=STEPS).map(edge)).collect()
                };
                let (a, b) = (line(half[u]), line(half[v]));
                net.sheet(a.len() - 1, b.len() - 1, |i, j| {
                    let mut p = Vec3::ZERO;
                    (p[axis], p[u], p[v]) = (half[axis] * side, a[i], b[j]);
                    let mut flat = Vec3::ZERO;
                    flat[axis] = side;
                    if r <= SAME {
                        return (p, flat);
                    }
                    let core = p.clamp(-(half - r), half - r);
                    let n = (p - core).normalize_or(flat);
                    (core + n * r, n)
                });
            }
        }
        net
    }
    /// Turned on a lathe: a line of (how far from the middle, how high), spun around the upright
    /// axis in so many steps. Where it does not end in the middle it is closed.
    pub fn spun(line: &[Vec2], sides: usize) -> Self {
        let mut line: Vec<Vec2> = line.iter().map(|p| p.with_x(p.x.max(0.0))).collect();
        line.dedup_by(|a, b| a.distance(*b) < SAME);
        if line.len() < 2 {
            return Self::default();
        }
        // From the foot up, whichever way it was drawn.
        let area: f32 = line.windows(2).map(|w| (w[0].x + w[1].x) * (w[1].y - w[0].y)).sum();
        if area < 0.0 {
            line.reverse();
        }
        for (at_end, i) in [(true, line.len() - 1), (false, 0)] {
            let p = line[i];
            if p.x > SAME {
                if at_end { line.push(Vec2::new(0.0, p.y)) } else { line.insert(0, Vec2::new(0.0, p.y)) }
            }
        }
        let sides = sides.max(3);
        let out: Vec<Vec2> = line.windows(2).map(|w| { let d = w[1] - w[0]; Vec2::new(d.y, -d.x).normalize_or(Vec2::X) }).collect();
        let mut net = Self::default();
        for (i, w) in line.windows(2).enumerate() {
            let soft = |other: Option<&Vec2>| other.filter(|o| o.angle_to(out[i]).abs() < ROUND).map_or(out[i], |o| (*o + out[i]).normalize_or(out[i]));
            let ends = [soft(i.checked_sub(1).and_then(|k| out.get(k))), soft(out.get(i + 1))];
            net.sheet(sides, 1, |a, k| {
                let (s, c) = ((a % sides) as f32 / sides as f32 * TAU).sin_cos();
                let place = |v: Vec2| Vec3::new(v.x * s, v.y, v.x * c);
                (place(w[k]), place(ends[k]).normalize_or(Vec3::Y))
            });
        }
        net
    }
    /// An egg inside a box of these measures.
    pub fn ball(size: Vec3) -> Self {
        /// Steps from the foot to the top, and around.
        const STEPS: (usize, usize) = (16, 28);
        let line: Vec<Vec2> = (0..=STEPS.0).map(|i| { let a = i as f32 / STEPS.0 as f32 * PI; Vec2::new(if i == STEPS.0 { 0.0 } else { a.sin() }, -a.cos()) * 0.5 }).collect();
        let mut net = Self::spun(&line, STEPS.1);
        for i in 0..net.at.len() {
            net.normal[i] = net.at[i].normalize_or(Vec3::Y);
        }
        net.scaled(size)
    }
    /// A ring lying in a box of these measures, as thick as the box is high.
    pub fn ring(size: Vec3) -> Self {
        /// Steps around the whole, and around what is held in the hand.
        const STEPS: (usize, usize) = (48, 14);
        let thick = (size.y / size.x.abs().max(1e-3) * 0.5).clamp(0.01, 0.24);
        let far = 0.5 - thick;
        let mut net = Self::default();
        net.sheet(STEPS.0, STEPS.1, |i, j| {
            let (s, c) = ((i % STEPS.0) as f32 / STEPS.0 as f32 * TAU).sin_cos();
            let (up, out) = ((j % STEPS.1) as f32 / STEPS.1 as f32 * TAU).sin_cos();
            let way = Vec3::new(s, 0.0, c);
            (way * (far + out * thick) + Vec3::Y * up * thick, way * out + Vec3::Y * up)
        });
        net.scaled(Vec3::new(size.x, size.x, size.z))
    }
    /// Cut out of a sheet: a closed outline, so thick, with its edges broken by `bevel` metres.
    pub fn pushed(outline: &[Vec2], thick: f32, bevel: f32) -> Self {
        let mut line: Vec<Vec2> = outline.to_vec();
        line.dedup_by(|a, b| a.distance(*b) < SAME);
        while line.len() > 1 && line[0].distance(line[line.len() - 1]) < SAME {
            line.pop();
        }
        if line.len() < 3 {
            return Self::default();
        }
        if area(&line) < 0.0 {
            line.reverse();
        }
        let n = line.len();
        let out: Vec<Vec2> = (0..n).map(|i| { let d = line[(i + 1) % n] - line[i]; Vec2::new(d.y, -d.x).normalize_or(Vec2::X) }).collect();
        let half = thick.abs().max(1e-4) * 0.5;
        let bevel = bevel.clamp(0.0, half * 0.95);
        // Each corner goes in along the middle between its two sides, but not further than is wise.
        let inner: Vec<Vec2> = (0..n).map(|i| {
            let (a, b) = (out[(i + n - 1) % n], out[i]);
            let mid = (a + b).normalize_or(b);
            line[i] - mid * bevel / mid.dot(b).max(0.45)
        }).collect();
        let mut net = Self::default();
        let caps = ears(&inner);
        for side in [1.0f32, -1.0] {
            let first = net.at.len() as u32;
            inner.iter().for_each(|p| { net.add(p.extend(half * side), Vec3::Z * side); });
            for t in &caps {
                let [a, b, c] = t.map(|i| first + i as u32);
                net.tri(if side > 0.0 { [a, b, c] } else { [a, c, b] });
            }
        }
        for i in 0..n {
            let k = (i + 1) % n;
            let soft = |o: Vec2| if o.angle_to(out[i]).abs() < ROUND { (o + out[i]).normalize_or(out[i]) } else { out[i] };
            let ends = [soft(out[(i + n - 1) % n]), soft(out[k])];
            let z = half - bevel;
            let (p, q) = ([line[i], line[k]], [inner[i], inner[k]]);
            net.sheet(1, 1, |a, b| (p[a].extend(if b == 0 { -z } else { z }), ends[a].extend(0.0)));
            if bevel > SAME {
                net.sheet(1, 1, |a, b| (if b == 0 { p[a].extend(z) } else { q[a].extend(half) }, ends[a].extend(1.0).normalize()));
                net.sheet(1, 1, |a, b| (if b == 0 { q[a].extend(-half) } else { p[a].extend(-z) }, ends[a].extend(-1.0).normalize()));
            }
        }
        net
    }
    /// A tube through these places, so thick (from its middle) at each, with round ends.
    pub fn tube(path: &[(Vec3, f32)], sides: usize) -> Self {
        /// Steps from the last place to the tip of a round end.
        const CAP: usize = 4;
        let mut path: Vec<(Vec3, f32)> = path.to_vec();
        path.dedup_by(|a, b| a.0.distance(b.0) < SAME);
        if path.is_empty() {
            return Self::default();
        }
        if path.len() == 1 {
            let (at, r) = path[0];
            return Self::ball(Vec3::splat(r * 2.0)).moved(Quat::IDENTITY, at);
        }
        let n = path.len();
        let way: Vec<Vec3> = (0..n).map(|i| (path[(i + 1).min(n - 1)].0 - path[i.saturating_sub(1)].0).normalize_or(Vec3::Y)).collect();
        // Rings: where, how wide, and which way is along; the round ends are rings too.
        let mut rings: Vec<(Vec3, f32, f32, usize)> = Vec::new();
        for k in (1..=CAP).rev() {
            let (s, c) = (k as f32 / CAP as f32 * FRAC_PI_2).sin_cos();
            rings.push((path[0].0 - way[0] * path[0].1 * s, path[0].1 * if k == CAP { 0.0 } else { c }, -s, 0));
        }
        rings.extend((0..n).map(|i| (path[i].0, path[i].1, 0.0, i)));
        for k in 1..=CAP {
            let (s, c) = (k as f32 / CAP as f32 * FRAC_PI_2).sin_cos();
            rings.push((path[n - 1].0 + way[n - 1] * path[n - 1].1 * s, path[n - 1].1 * if k == CAP { 0.0 } else { c }, s, n - 1));
        }
        // Which way is sideways, carried along so that nothing is wrung.
        let mut side = vec![way[0].any_orthonormal_vector()];
        for i in 1..n {
            let s: Vec3 = side[i - 1];
            side.push((s - way[i] * s.dot(way[i])).normalize_or(way[i].any_orthonormal_vector()));
        }
        let sides = sides.max(3);
        let mut net = Self::default();
        net.sheet(sides, rings.len() - 1, |a, j| {
            let (at, r, lean, i) = rings[j];
            let (s, c) = ((a % sides) as f32 / sides as f32 * TAU).sin_cos();
            let out = side[i] * c + way[i].cross(side[i]) * s;
            (at + out * r, (out * (1.0 - lean * lean).sqrt() + way[i] * lean).normalize_or(out))
        });
        net
    }

    // ---- What can be done to them ---------------------------------------------------------------

    /// All of one color.
    pub fn painted(mut self, color: Vec3) -> Self {
        self.color.fill(color);
        self
    }
    /// Turned, then moved.
    pub fn moved(mut self, turn: Quat, by: Vec3) -> Self {
        self.at.iter_mut().for_each(|p| *p = turn * *p + by);
        self.normal.iter_mut().for_each(|n| *n = turn * *n);
        self
    }
    /// Each corner turned and moved by what is said of its place: a skin over bones.
    pub fn bend(&mut self, by: impl Fn(Vec3) -> Mat4) {
        for (p, n) in self.at.iter_mut().zip(&mut self.normal) {
            let m = by(*p);
            (*p, *n) = (m.transform_point3(*p), m.transform_vector3(*n).normalize_or(*n));
        }
    }
    /// Made larger along each axis.
    pub fn scaled(mut self, by: Vec3) -> Self {
        self.at.iter_mut().for_each(|p| *p *= by);
        self.normal.iter_mut().for_each(|n| *n = (*n / by).normalize_or(Vec3::Y));
        // Inside out, it is wound the other way.
        if by.x * by.y * by.z < 0.0 {
            self.index.iter_mut().for_each(|t| t.swap(1, 2));
        }
        self
    }
    /// With another one.
    pub fn join(&mut self, other: &Net) {
        let first = self.at.len() as u32;
        self.at.extend(&other.at);
        self.normal.extend(&other.normal);
        self.color.extend(&other.color);
        self.index.extend(other.index.iter().map(|t| t.map(|i| i + first)));
    }
    /// Pushed into another form: `f` says where each place goes. Faces turn with it.
    pub fn shaped(mut self, f: impl Fn(Vec3) -> Vec3) -> Self {
        /// How far aside it is felt which way a face turns, in metres.
        const STEP: f32 = 1e-3;
        for (p, n) in self.at.iter_mut().zip(&mut self.normal) {
            let (here, a) = (f(*p), n.any_orthonormal_vector());
            let b = n.cross(a);
            let along = |d: Vec3| f(*p + d * STEP) - f(*p - d * STEP);
            *n = along(a).cross(along(b)).normalize_or(*n);
            *p = here;
        }
        self
    }
    /// Cut finer: `want` says how long an edge between two places may be.
    pub fn finer(mut self, want: impl Fn(Vec3, Vec3) -> f32) -> Self {
        for _ in 0..8 {
            let mut mid: HashMap<(u32, u32), u32> = HashMap::new();
            let mut new = Vec::with_capacity(self.index.len());
            let was = std::mem::take(&mut self.index);
            let many = was.len();
            for t in &was {
                let long = [0, 1, 2].map(|k| {
                    let (a, b) = (t[k], t[(k + 1) % 3]);
                    let (p, q) = (self.at[a as usize], self.at[b as usize]);
                    (p.distance(q) > want(p, q)).then(|| *mid.entry((a.min(b), a.max(b))).or_insert_with(|| {
                        let (a, b) = (a as usize, b as usize);
                        self.at.push((p + q) * 0.5);
                        self.normal.push((self.normal[a] + self.normal[b]).normalize_or(self.normal[a]));
                        self.color.push((self.color[a] + self.color[b]) * 0.5);
                        self.at.len() as u32 - 1
                    }))
                });
                // Edges are cut or not whatever triangle they are seen from: no gaps.
                let many = long.iter().flatten().count();
                match many {
                    0 => new.push(*t),
                    3 => {
                        let [x, y, z] = long.map(Option::unwrap_or_default);
                        new.extend([[t[0], x, z], [x, t[1], y], [z, y, t[2]], [x, y, z]]);
                    }
                    _ => {
                        // Turned so that the first edge is cut, and the last is not.
                        let k = (0..3).find(|k| long[*k].is_some() && long[(k + 2) % 3].is_none()).unwrap_or(0);
                        let (a, b, c) = (t[k], t[(k + 1) % 3], t[(k + 2) % 3]);
                        match (long[k], long[(k + 1) % 3]) {
                            (Some(x), Some(y)) => new.extend([[a, x, c], [x, y, c], [x, b, y]]),
                            (Some(x), None) => new.extend([[a, x, c], [x, b, c]]),
                            _ => new.push(*t),
                        }
                    }
                }
            }
            self.index = new;
            if self.index.len() == many || self.index.len() > MOST {
                break;
            }
        }
        self
    }
    /// The lowest and the highest corner of the box around it.
    pub fn bounds(&self) -> (Vec3, Vec3) {
        self.at.iter().fold((Vec3::MAX, Vec3::MIN), |b, p| (b.0.min(*p), b.1.max(*p)))
    }
    /// How far along a ray it is met first from outside, and which way it faces there.
    pub fn hit(&self, from: Vec3, way: Vec3) -> Option<(f32, Vec3)> {
        self.crossings(from, way).filter(|c| c.1.dot(way) < 0.0).min_by(|a, b| a.0.total_cmp(&b.0))
    }
    fn crossings(&self, from: Vec3, way: Vec3) -> impl Iterator<Item = (f32, Vec3)> + '_ {
        self.index.iter().filter_map(move |t| {
            let [a, b, c] = t.map(|i| self.at[i as usize]);
            let (e, f) = (b - a, c - a);
            let h = way.cross(f);
            let k = e.dot(h);
            if k.abs() < 1e-12 {
                return None;
            }
            let s = from - a;
            let u = s.dot(h) / k;
            let q = s.cross(e);
            let v = way.dot(q) / k;
            let far = f.dot(q) / k;
            (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && far > 1e-6).then(|| (far, e.cross(f).normalize_or(Vec3::Y)))
        })
    }
    /// Whether a place is inside.
    pub fn holds(&self, p: Vec3) -> bool {
        // (A way no edge is likely to lie along.)
        self.crossings(p, Vec3::new(0.3217, 0.7871, 0.5263)).count() % 2 == 1
    }
    /// Takes away what is inside of another. The new walls have the color of what cut them.
    pub fn carve(&mut self, by: &Net) {
        if self.index.is_empty() || by.index.is_empty() {
            return;
        }
        let (a, b) = (self.bounds(), by.bounds());
        if a.0.cmpgt(b.1).any() || a.1.cmplt(b.0).any() {
            return;
        }
        let (mine, other) = (faces(self), faces(by));
        let (inside, outside) = (Tree::of(&mine), Tree::of(&other));
        let mut out = Net::default();
        for f in &mine {
            outside.sift(f, false, &mut out);
        }
        for f in &other {
            inside.sift(f, true, &mut out);
        }
        *self = out;
    }
    /// As the renderer takes it.
    pub fn mesh(&self) -> Mesh {
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.at.iter().map(Vec3::to_array).collect::<Vec<_>>())
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normal.iter().map(Vec3::to_array).collect::<Vec<_>>())
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.color.iter().map(|c| [c.x, c.y, c.z, 1.0]).collect::<Vec<_>>())
            .with_inserted_indices(Indices::U32(self.index.iter().flatten().copied().collect()))
    }
}

// ---- Cutting one out of another ---------------------------------------------------------------

/// A corner on its way through the knife: where, facing, color.
type Corner = (Vec3, Vec3, Vec3);

#[derive(Clone)]
struct Face {
    corners: Vec<Corner>,
    normal: Vec3,
    far: f32,
}

fn faces(net: &Net) -> Vec<Face> {
    net.index.iter().filter_map(|t| {
        let corners: Vec<Corner> = t.iter().map(|i| { let i = *i as usize; (net.at[i], net.normal[i], net.color[i]) }).collect();
        let normal = (corners[1].0 - corners[0].0).cross(corners[2].0 - corners[0].0).normalize_or_zero();
        (normal != Vec3::ZERO).then(|| Face { far: normal.dot(corners[0].0), normal, corners })
    }).collect()
}

struct Knot {
    normal: Vec3,
    far: f32,
    front: Option<usize>,
    back: Option<usize>,
}

/// Space cut in two by the plane of a face, each half again, and so on: what is behind all of them
/// is inside.
struct Tree(Vec<Knot>);

/// A face cut by a plane: what is in front, and what is behind.
fn split(f: &Face, normal: Vec3, far: f32) -> (Option<Face>, Option<Face>) {
    let d: Vec<f32> = f.corners.iter().map(|c| normal.dot(c.0) - far).collect();
    if d.iter().all(|d| *d > -SAME) {
        return (Some(f.clone()), None);
    }
    if d.iter().all(|d| *d < SAME) {
        return (None, Some(f.clone()));
    }
    let (mut front, mut back) = (Vec::new(), Vec::new());
    for i in 0..d.len() {
        let k = (i + 1) % d.len();
        let (a, b) = (f.corners[i], f.corners[k]);
        if d[i] > -SAME {
            front.push(a);
        }
        if d[i] < SAME {
            back.push(a);
        }
        if (d[i] > SAME && d[k] < -SAME) || (d[i] < -SAME && d[k] > SAME) {
            let t = d[i] / (d[i] - d[k]);
            let mid = (a.0.lerp(b.0, t), a.1.lerp(b.1, t).normalize_or(a.1), a.2.lerp(b.2, t));
            front.push(mid);
            back.push(mid);
        }
    }
    let made = |corners: Vec<Corner>| (corners.len() > 2).then_some(Face { corners, ..*f });
    (made(front), made(back))
}

impl Tree {
    fn of(faces: &[Face]) -> Self {
        let mut knots: Vec<Knot> = Vec::new();
        let mut todo: Vec<(Vec<Face>, Option<(usize, bool)>)> = vec![(faces.to_vec(), None)];
        while let Some((faces, from)) = todo.pop() {
            // (Not the first one: neighbors in the list lie side by side and make a long thin tree.)
            let Some(first) = faces.get(faces.len() / 2) else { continue };
            let (normal, far) = (first.normal, first.far);
            let me = knots.len();
            knots.push(Knot { normal, far, front: None, back: None });
            match from {
                Some((k, true)) => knots[k].front = Some(me),
                Some((k, false)) => knots[k].back = Some(me),
                None => {}
            }
            let (mut front, mut back) = (Vec::new(), Vec::new());
            for f in &faces {
                if f.corners.iter().all(|c| (normal.dot(c.0) - far).abs() < SAME * 2.0) {
                    continue;
                }
                let (a, b) = split(f, normal, far);
                front.extend(a);
                back.extend(b);
            }
            todo.push((front, Some((me, true))));
            todo.push((back, Some((me, false))));
        }
        Self(knots)
    }
    /// Adds what is outside of it to `out`; or what is inside, turned round.
    fn sift(&self, f: &Face, inside: bool, out: &mut Net) {
        let (mut kept, mut lost) = (Vec::new(), false);
        let mut todo = vec![(f.clone(), 0usize)];
        while let Some((f, at)) = todo.pop() {
            let k = &self.0[at];
            let level = f.corners.iter().all(|c| (k.normal.dot(c.0) - k.far).abs() < SAME * 2.0);
            // A wall that lies in the other's wall: gone if both look the same way, and never twice.
            let (front, back) = if level { if inside || f.normal.dot(k.normal) < 0.0 { (Some(f), None) } else { (None, Some(f)) } } else { split(&f, k.normal, k.far) };
            for (part, next, is_in) in [(front, k.front, false), (back, k.back, true)] {
                let Some(part) = part else { continue };
                match next {
                    Some(n) => todo.push((part, n)),
                    None if is_in == inside => kept.push(part),
                    None => lost = true,
                }
            }
        }
        // (Cut up on the way, but nothing was lost: then it is better whole.)
        if !lost {
            kept = vec![f.clone()];
        }
        for part in kept {
            let first = out.at.len() as u32;
            for (p, n, c) in &part.corners {
                out.at.push(*p);
                out.normal.push(if inside { -*n } else { *n });
                out.color.push(*c);
            }
            for i in 1..part.corners.len() as u32 - 1 {
                out.tri(if inside { [first, first + i + 1, first + i] } else { [first, first + i, first + i + 1] });
            }
        }
    }
}

// ---- Lines ------------------------------------------------------------------------------------

/// Twice how much is inside of an outline; below zero if it goes round clockwise.
pub fn area(line: &[Vec2]) -> f32 {
    (0..line.len()).map(|i| line[i].perp_dot(line[(i + 1) % line.len()])).sum()
}

/// An outline as triangles, by its corners' numbers. It may have dents, but must not cross itself.
pub fn ears(line: &[Vec2]) -> Vec<[usize; 3]> {
    let mut left: Vec<usize> = (0..line.len()).collect();
    if area(line) < 0.0 {
        left.reverse();
    }
    let mut out = Vec::new();
    while left.len() > 3 {
        let n = left.len();
        let ear = (0..n).find(|i| {
            let [a, b, c] = [left[(i + n - 1) % n], left[*i], left[(i + 1) % n]].map(|k| line[k]);
            (b - a).perp_dot(c - b) > 1e-12 && left.iter().map(|k| line[*k]).filter(|p| *p != a && *p != b && *p != c).all(|p| (b - a).perp_dot(p - a) < 0.0 || (c - b).perp_dot(p - b) < 0.0 || (a - c).perp_dot(p - c) < 0.0)
        });
        // (None: it crosses itself, or what is left is a line. Something is better than nothing.)
        let i = ear.unwrap_or_else(|| (0..n).max_by(|i, k| {
            let bend = |i: usize| { let [a, b, c] = [left[(i + n - 1) % n], left[i], left[(i + 1) % n]].map(|k| line[k]); (b - a).perp_dot(c - b) };
            bend(*i).total_cmp(&bend(*k))
        }).unwrap_or(0));
        out.push([left[(i + n - 1) % n], left[i], left[(i + 1) % n]]);
        left.remove(i);
    }
    if left.len() == 3 {
        out.push([left[0], left[1], left[2]]);
    }
    out
}

/// A soft line through all of these places, with so many steps from one to the next. A closed one
/// comes back to where it began (that place is not there twice).
pub fn curve(points: &[Vec3], closed: bool, steps: usize) -> Vec<Vec3> {
    let n = points.len();
    if n < 3 || steps < 2 {
        return points.to_vec();
    }
    let at = |i: isize| if closed { points[i.rem_euclid(n as isize) as usize] } else { points[i.clamp(0, n as isize - 1) as usize] };
    let mut out = Vec::new();
    for i in 0..if closed { n } else { n - 1 } as isize {
        let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        out.extend((0..steps).map(|k| {
            let t = k as f32 / steps as f32;
            0.5 * (b * 2.0 + (c - a) * t + (a * 2.0 - b * 5.0 + c * 4.0 - d) * t * t + (b * 3.0 - a - c * 3.0 + d) * t * t * t)
        }));
    }
    if !closed {
        out.push(points[n - 1]);
    }
    out
}

/// A line drawn by hand with only the places that matter: none of those left out was further than
/// `off` from what is left.
pub fn simple(points: &[Vec3], off: f32) -> Vec<Vec3> {
    if points.len() < 3 {
        return points.to_vec();
    }
    let mut keep = vec![false; points.len()];
    (keep[0], keep[points.len() - 1]) = (true, true);
    let mut todo = vec![(0, points.len() - 1)];
    while let Some((a, b)) = todo.pop() {
        let far = |i: usize| {
            let d = points[b] - points[a];
            let t = ((points[i] - points[a]).dot(d) / d.length_squared().max(1e-12)).clamp(0.0, 1.0);
            points[i].distance(points[a] + d * t)
        };
        if let Some(i) = (a + 1..b).max_by(|i, k| far(*i).total_cmp(&far(*k))).filter(|i| far(*i) > off) {
            keep[i] = true;
            todo.extend([(a, i), (i, b)]);
        }
    }
    points.iter().zip(keep).filter(|p| p.1).map(|p| *p.0).collect()
}

/// How far a place is from an outline; below zero inside of it.
pub fn beside(line: &[Vec2], p: Vec2) -> f32 {
    let (mut near, mut inside) = (f32::MAX, false);
    for i in 0..line.len() {
        let (a, b) = (line[i], line[(i + 1) % line.len()]);
        let d = b - a;
        near = near.min(p.distance_squared(a + d * ((p - a).dot(d) / d.length_squared().max(1e-12)).clamp(0.0, 1.0)));
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * d.x {
            inside = !inside;
        }
    }
    near.sqrt() * if inside { -1.0 } else { 1.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How much is inside, by its triangles; right only if it is closed and looks outward.
    fn holds(net: &Net) -> f32 {
        net.index.iter().map(|t| { let [a, b, c] = t.map(|i| net.at[i as usize]); a.dot(b.cross(c)) / 6.0 }).sum()
    }
    fn near(a: f32, b: f32) {
        assert!((a - b).abs() < b.abs() * 0.04 + 1e-4, "{a} is not {b}");
    }
    /// Faces look the way their corners say.
    fn agrees(net: &Net) {
        for t in &net.index {
            let [a, b, c] = t.map(|i| net.at[i as usize]);
            let n = (b - a).cross(c - a).normalize_or_zero();
            assert!(n.dot(net.normal[t[0] as usize] + net.normal[t[1] as usize] + net.normal[t[2] as usize]) > -0.05, "{a} {n}");
        }
    }

    #[test]
    fn forms_hold_what_they_should() {
        for (net, much) in [
            (Net::block(Vec3::new(1.0, 2.0, 3.0), 0.0), 6.0),
            (Net::block(Vec3::ONE, 0.5), PI / 6.0),
            (Net::ball(Vec3::new(1.0, 2.0, 1.0)), PI / 3.0),
            (Net::spun(&[Vec2::new(0.5, -0.5), Vec2::new(0.5, 0.5)], 48), PI / 4.0),
            // Drawn from the top down it is the same.
            (Net::spun(&[Vec2::new(0.0, 0.5), Vec2::new(0.5, -0.5)], 48), PI / 12.0),
            (Net::ring(Vec3::new(1.0, 0.2, 1.0)), 2.0 * PI * PI * 0.4 * 0.01),
            (Net::pushed(&[Vec2::ZERO, Vec2::X * 2.0, Vec2::new(2.0, 2.0), Vec2::new(1.0, 0.5), Vec2::Y * 2.0], 0.5, 0.0), 1.25),
            (Net::tube(&[(Vec3::ZERO, 0.1), (Vec3::X * 2.0, 0.1)], 24), PI * 0.01 * 2.0 + PI * 4.0 / 3.0 * 0.001),
        ] {
            near(holds(&net), much);
            agrees(&net);
        }
        agrees(&Net::pushed(&[Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y], 0.5, 0.1));
        // Nothing to make, and nothing goes wrong.
        assert_eq!(Net::spun(&[], 12).index.len() + Net::pushed(&[Vec2::X], 1.0, 0.0).index.len() + Net::tube(&[], 5).index.len(), 0);
    }

    #[test]
    fn a_hole_takes_away_what_it_should() {
        let mut wall = Net::block(Vec3::new(4.0, 3.0, 0.2), 0.0);
        wall.carve(&Net::block(Vec3::new(1.0, 1.0, 1.0), 0.0).painted(Vec3::X));
        near(holds(&wall), 2.4 - 0.2);
        assert!(wall.hit(Vec3::Z * 5.0, Vec3::NEG_Z).is_none() && wall.hit(Vec3::new(1.0, 0.0, 5.0), Vec3::NEG_Z).is_some());
        assert!(wall.color.contains(&Vec3::X));
        // Flush with a side, no skin is left over it.
        let mut block = Net::block(Vec3::ONE, 0.0);
        block.carve(&Net::block(Vec3::new(0.5, 0.5, 0.5), 0.0).moved(Quat::IDENTITY, Vec3::Y * 0.25));
        near(holds(&block), 1.0 - 0.125);
        assert!(block.hit(Vec3::Y * 5.0, Vec3::NEG_Y).is_some_and(|h| (h.0 - 5.0).abs() < 1e-3));
        // Round out of round.
        let mut ball = Net::ball(Vec3::ONE);
        ball.carve(&Net::ball(Vec3::ONE).moved(Quat::IDENTITY, Vec3::X * 0.5));
        near(holds(&ball), PI / 6.0 * (1.0 - 0.3125));
        // What does not reach it changes nothing.
        let was = ball.clone();
        ball.carve(&Net::ball(Vec3::ONE).moved(Quat::IDENTITY, Vec3::X * 5.0));
        assert_eq!(was, ball);
    }

    #[test]
    fn finer_is_the_same_form() {
        let block = Net::block(Vec3::ONE, 0.0).finer(|_, _| 0.2);
        near(holds(&block), 1.0);
        assert!(block.index.len() > 300);
        let bent = block.shaped(|p| Vec3::new(p.x + p.y * p.y, p.y, p.z));
        near(holds(&bent), 1.0);
        agrees(&bent);
        assert!(bent.holds(Vec3::new(0.2, 0.45, 0.0)) && !bent.holds(Vec3::new(-0.4, 0.45, 0.0)));
    }

    #[test]
    fn lines_are_softened_and_made_simple() {
        let square = [Vec3::ZERO, Vec3::X, Vec3::ONE, Vec3::Y];
        assert_eq!(curve(&square, true, 5).len(), 20);
        assert_eq!(curve(&square, false, 5).len(), 16);
        let line: Vec<Vec3> = (0..50).map(|i| Vec3::X * i as f32).chain((0..50).map(|i| Vec3::new(49.0, i as f32, 0.0))).collect();
        assert_eq!(simple(&line, 0.01).len(), 3);
        let flat: Vec<Vec2> = square.iter().map(|p| p.truncate()).collect();
        assert!((beside(&flat, Vec2::splat(0.5)) + 0.5).abs() < 1e-6 && beside(&flat, Vec2::new(2.0, 0.5)) > 0.99);
    }
}
