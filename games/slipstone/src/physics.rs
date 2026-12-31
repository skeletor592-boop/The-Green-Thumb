//! The marble and the course it rolls on. No Bevy app, no rendering: a [`Course`] is built once
//! from a level, a [`World`] holds what changes, and every [`Runner`] steps through it 120 times
//! a second. The same input always gives the same run.
//!
//! The marble is a real solid ball. Steering turns it, friction turns turning into motion, and
//! so ice, grip, spin off a wall and rolling round the inside of a loop all follow from one rule.

use crate::{
    geometry,
    level::{Kind, Level, Piece, Skin},
    twist,
};
use bevy::prelude::*;
use std::{
    collections::HashMap,
    f32::consts::TAU,
};

pub const HZ: u32 = 120;
pub const DT: f32 = 1.0 / HZ as f32;
pub const RADIUS: f32 = 0.5;
const GRAVITY: f32 = 22.0;
/// The speed steering alone can reach. Slopes, boosts and jumps go past it.
pub const ROLL_SPEED: f32 = 16.0;
const ROLL_FORCE: f32 = 17.0;
const AIR_FORCE: f32 = 7.0;
const JUMP: f32 = 9.2;
const LEAP: f32 = 17.0;
const TOP_SPEED: f32 = 60.0;
/// Ticks after rolling off an edge, or before landing, in which a jump still counts.
const COYOTE: u32 = 10;
const BUFFER: u32 = 13;
/// How long a gate takes to open, and crumbled tiles to come back.
pub const GATE_SECONDS: f32 = 0.5;
pub const CRUMBLE_BACK: f32 = 5.0;
pub const POWER_BACK: f32 = 6.0;

/// A closed triangle of the course.
struct Tri {
    p: [Vec3; 3],
    n: [Vec3; 3],
    face: Vec3,
    skin: Skin,
    /// How the surface itself runs: conveyors and turntables.
    run: Run,
}

#[derive(Clone, Copy)]
enum Run {
    Still,
    Along(Vec3),
    /// Round this point, radians a second.
    Round(Vec3, f32),
}

impl Run {
    fn of(p: &Piece) -> Self {
        match p.kind {
            Kind::Belt => Run::Along(p.forward() * p.p[2] as f32),
            Kind::Turntable => Run::Round(p.pos(), TAU / p.s(2).max(0.5) * if p.p[3] == 1 { -1.0 } else { 1.0 }),
            _ => Run::Still,
        }
    }

    fn at(self, point: Vec3) -> Vec3 {
        match self {
            Run::Still => Vec3::ZERO,
            Run::Along(v) => v,
            Run::Round(centre, rate) => (Vec3::Y * rate).cross(point - centre),
        }
    }
}

/// Something solid that moves or goes away. All are boxes or round posts.
pub struct Moving {
    pub piece: Piece,
    pub index: usize,
}

const CELL: f32 = 4.0;

pub struct Course {
    pub level: Level,
    tris: Vec<Tri>,
    /// The scenery, worked out when a marble first rolls.
    lumps: std::sync::OnceLock<Vec<crate::scenery::Lump>>,
    grid: HashMap<IVec3, Vec<u32>>,
    pub moving: Vec<Moving>,
    /// Indices into `level.pieces`.
    pub triggers: Vec<usize>,
    pub gems: usize,
    pub start: (Vec3, u8),
    pub floor: f32,
    pub centre: Vec3,
    pub reach: f32,
}

/// What everyone on the course shares.
#[derive(Clone, Default)]
pub struct World {
    pub tick: u32,
    /// By piece index: when a tile was first touched, or a pick-up taken.
    pub touched: HashMap<usize, u32>,
    /// By channel: (when it opened, when it closes again).
    pub open: [Option<(u32, u32)>; 10],
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Drive {
    /// Where to go, on the ground plane (x, z), length up to 1.
    pub dir: Vec2,
    pub jump: bool,
    pub power: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Power {
    Surge,
    Leap,
    Feather,
    /// A short hop through space, straight ahead.
    Blink,
    /// Slams down, breaks what is under it, bounces back up.
    Stomp,
    /// Rolls up walls and along ceilings for a while.
    Climb,
    /// A few moments of thrust.
    Jet,
}

impl Power {
    pub const ALL: [Power; 7] = [Power::Surge, Power::Leap, Power::Feather, Power::Blink, Power::Stomp, Power::Climb, Power::Jet];

    pub fn from(n: i16) -> Self {
        Self::ALL[n.clamp(0, 6) as usize]
    }
    pub fn title(self) -> &'static str {
        ["SURGE", "LEAP", "FEATHER", "BLINK", "STOMP", "CLIMB", "JET"][self as usize]
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Jump,
    /// Hit something this hard (m/s).
    Knock(f32, Vec3),
    Gem(usize),
    AllGems,
    Check { piece: usize, ms: u32 },
    Finish { ms: u32 },
    Fall,
    Boost,
    Spring,
    Cannon,
    Zapped,
    Bumper(Vec3),
    Took(Power),
    Used(Power),
    Switch(usize),
    /// Picked up a key of this color.
    Key(i16),
    Door(Vec3),
    Smash(Vec3),
    /// Came down from a stomp.
    Stomp,
    Warp,
    Relic,
    Clock(u32),
    /// Rolled into the goal with gems still out there.
    Locked,
}

#[derive(Clone)]
pub struct Runner {
    pub pos: Vec3,
    pub vel: Vec3,
    pub spin: Vec3,
    pub rot: Quat,
    /// The way the camera should face after a (re)spawn, quarter turns.
    pub facing: u8,
    /// Where it began, to come back to before the first checkpoint: the floor there, and which way.
    pub home: (Vec3, u8),
    /// Counts spawns and warps, so the camera and trails know to cut.
    pub cuts: u32,
    pub normal: Vec3,
    pub on_ground: bool,
    pub skin: Skin,
    since_ground: u32,
    want_jump: u32,
    held_jump: bool,
    held_power: bool,
    in_boost: bool,
    pub ticks: u32,
    pub bonus: u32,
    pub gems: Vec<bool>,
    pub relic: bool,
    pub clocks: Vec<usize>,
    pub check: Option<usize>,
    /// (checkpoint piece, milliseconds)
    pub splits: Vec<(usize, u32)>,
    /// What this marble is like, and the seconds until its own power is back.
    pub nature: crate::natures::Nature,
    pub own_wait: f32,
    pub power: Option<Power>,
    pub feather: f32,
    /// Seconds of climbing and of thrust left.
    pub climb: f32,
    pub jet: f32,
    pub stomping: bool,
    /// Keys in hand, a bit for each color.
    pub keys: u16,
    /// Where it is being steered.
    lean: Vec3,
    /// On something that moves.
    riding: bool,
    pub finished: Option<u32>,
    pub falls: u32,
    warp_wait: u32,
    lock_wait: u32,
    /// Gravity right here, 1 = normal.
    pub weight: f32,
    zapped: bool,
}

struct Contact {
    depth: f32,
    normal: Vec3,
    velocity: Vec3,
    skin: Skin,
    /// Index into `Course::moving`.
    moving: Option<usize>,
}

impl Course {
    pub fn new(level: &Level) -> Self {
        let mut course = Self {
            level: level.clone(),
            tris: Vec::new(),
            lumps: Default::default(),
            grid: HashMap::new(),
            moving: Vec::new(),
            triggers: Vec::new(),
            gems: 0,
            start: level.start(),
            floor: 0.0,
            centre: Vec3::ZERO,
            reach: 10.0,
        };
        let (mut lo, mut hi) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
        for (index, piece) in level.pieces.iter().enumerate() {
            let (c, h) = geometry::bounds(piece);
            lo = lo.min(c - h);
            hi = hi.max(c + h);
            match piece.kind {
                kind if kind.moving() => {
                    if matches!(kind, Kind::Mover | Kind::Lift) {
                        let far = c + piece.turn() * mover_reach(piece);
                        lo = lo.min(far - h);
                        hi = hi.max(far + h);
                    }
                    course.moving.push(Moving { piece: *piece, index });
                }
                Kind::Start | Kind::Decor | Kind::Light => {}
                kind if !kind.solid() => {
                    if matches!(kind, Kind::Check | Kind::Goal) {
                        // The frame of a gate is as solid as it looks.
                        let (w, h) = (piece.m(0) * 0.5, if kind == Kind::Goal { 3.6 } else { 2.7 });
                        let mut frame = geometry::Patch::new(Skin::Metal);
                        for side in [-1.0, 1.0] {
                            frame.cuboid(Vec3::new(side * (w + 0.12), h * 0.5, 0.0), Vec3::new(0.175, h * 0.5, 0.225));
                        }
                        frame.cuboid(Vec3::new(0.0, h, 0.0), Vec3::new(w + 0.3, 0.2, 0.25));
                        let at = piece.transform();
                        for t in frame.indices.chunks(3) {
                            let p = [t[0], t[1], t[2]].map(|i| at.transform_point(frame.positions[i as usize]));
                            let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize();
                            course.add(Tri { p, n: [n; 3], face: n, skin: Skin::Metal, run: Run::of(piece) });
                        }
                    }
                    course.gems += (kind == Kind::Gem) as usize;
                    course.triggers.push(index);
                }
                _ => {
                    if piece.kind == Kind::Corkscrew {
                        course.triggers.push(index);
                    }
                    for patch in geometry::build(piece).iter().filter(|p| p.skin != Skin::Trim) {
                        for t in patch.indices.chunks(3) {
                            let [i, j, k] = [t[0] as usize, t[1] as usize, t[2] as usize];
                            let p = [patch.positions[i], patch.positions[j], patch.positions[k]];
                            course.add(Tri { p, n: [patch.normals[i], patch.normals[j], patch.normals[k]], face: (p[1] - p[0]).cross(p[2] - p[0]).normalize(), skin: patch.skin, run: Run::of(piece) });
                        }
                    }
                }
            }
        }
        if lo.is_finite() {
            course.floor = lo.y - 14.0;
            course.centre = (lo + hi) * 0.5;
            course.reach = (hi - lo).length() * 0.5;
        }
        course
    }

    fn add(&mut self, tri: Tri) {
        let lo = tri.p[0].min(tri.p[1]).min(tri.p[2]) - RADIUS;
        let hi = tri.p[0].max(tri.p[1]).max(tri.p[2]) + RADIUS;
        let (a, b) = ((lo / CELL).floor().as_ivec3(), (hi / CELL).floor().as_ivec3());
        let index = self.tris.len() as u32;
        for x in a.x..=b.x {
            for y in a.y..=b.y {
                for z in a.z..=b.z {
                    self.grid.entry(IVec3::new(x, y, z)).or_default().push(index);
                }
            }
        }
        self.tris.push(tri);
    }

    fn contacts(&self, at: Vec3, world: &World, out: &mut Vec<Contact>) {
        out.clear();
        for index in self.grid.get(&(at / CELL).floor().as_ivec3()).into_iter().flatten() {
            let tri = &self.tris[*index as usize];
            let height = (at - tri.p[0]).dot(tri.face);
            // One-sided: a marble under a floor is not pulled up through it.
            if !(-0.25..RADIUS).contains(&height) {
                continue;
            }
            let (near, weights, inside) = closest(at, &tri.p);
            let gap = at - near;
            let distance = gap.length();
            if distance >= RADIUS {
                continue;
            }
            if inside || distance < 1e-4 {
                // Curves are smooth to roll on: use the surface's own normal, not the facet's.
                let normal = (tri.n[0] * weights.x + tri.n[1] * weights.y + tri.n[2] * weights.z).normalize_or(tri.face);
                out.push(Contact { depth: RADIUS - height, normal, velocity: tri.run.at(near), skin: tri.skin, moving: None });
            } else if height > 0.0 {
                out.push(Contact { depth: RADIUS - distance, normal: gap / distance, velocity: tri.run.at(near), skin: tri.skin, moving: None });
            }
        }
        for lump in self.lumps.get_or_init(|| crate::scenery::lumps(self)) {
            if at.cmplt(lump.low - RADIUS).any() || at.cmpgt(lump.high + RADIUS).any() {
                continue;
            }
            for (p, face, skin) in &lump.tris {
                let height = (at - p[0]).dot(*face);
                if !(-0.25..RADIUS).contains(&height) {
                    continue;
                }
                let (near, _, inside) = closest(at, p);
                let gap = at - near;
                let distance = gap.length();
                if distance < RADIUS && (inside || height > 0.0) {
                    let (normal, depth) = if inside || distance < 1e-4 { (*face, RADIUS - height) } else { (gap / distance, RADIUS - distance) };
                    out.push(Contact { depth, normal, velocity: Vec3::ZERO, skin: *skin, moving: None });
                }
            }
        }
        let time = world.time();
        for (i, m) in self.moving.iter().enumerate() {
            let p = &m.piece;
            let reach = match p.kind {
                Kind::Mover | Kind::Lift => mover_reach(p).length() + 30.0,
                Kind::Carousel => p.m(0) + 12.0,
                Kind::Pillar => p.m(0).max(p.m(1)) + p.m(2) + p.m(3) + 12.0,
                Kind::Wheel => p.m(0) * 2.0 + 12.0,
                Kind::Drum => p.m(0) * 2.0 + p.m(1) + p.m(2).abs() + 2.0,
                Kind::Sieve => p.m(0) + p.m(1) + 2.0,
                _ => 45.0,
            };
            if p.pos().distance_squared(at) > reach * reach {
                continue;
            }
            if twist::twists(p.kind) {
                let skin = p.skin;
                twist::touches(p, at, time, |t| out.push(Contact { depth: t.depth, normal: t.normal, velocity: t.velocity, skin, moving: Some(i) }));
                continue;
            }
            if p.kind == Kind::Bumper {
                let (r, local) = (p.m(0), at - p.pos());
                let flat = Vec3::new(local.x, 0.0, local.z);
                if local.y > -RADIUS && local.y < BUMPER_HEIGHT + RADIUS && flat.length() < r + RADIUS {
                    let depth = r + RADIUS - flat.length();
                    out.push(Contact { depth, normal: flat.normalize_or(Vec3::X), velocity: Vec3::ZERO, skin: Skin::Wall, moving: Some(i) });
                }
                continue;
            }
            if p.kind == Kind::Roller {
                let (r, half) = (p.m(0), p.m(1) * 0.5);
                let axis = if p.p[3] == 1 { Vec3::X } else { Vec3::Z };
                let local = p.turn().inverse() * (at - p.pos()) + Vec3::Y * r;
                let along = local.dot(axis);
                let out_from = local - axis * along;
                let near = axis * along.clamp(-half, half) + out_from.clamp_length_max(r);
                let gap = local - near;
                let distance = gap.length();
                if distance < RADIUS && distance > 1e-4 {
                    let normal = gap / distance;
                    // Turning so that its top runs right (or ahead).
                    let spin = -axis * p.p[2] as f32 / r;
                    out.push(Contact { depth: RADIUS - distance, normal: p.turn() * normal, velocity: p.turn() * spin.cross(near - axis * along.clamp(-half, half)), skin: p.skin, moving: Some(i) });
                }
                continue;
            }
            for (half, pose) in m.boxes(world, time) {
                let local = pose.rotation.inverse() * (at - pose.translation);
                let near = local.clamp(-half, half);
                let gap = local - near;
                let distance = gap.length();
                if distance >= RADIUS {
                    continue;
                }
                let (normal, depth) = if distance > 1e-4 {
                    (gap / distance, RADIUS - distance)
                } else {
                    // Inside: out through the nearest side.
                    let out_by = half - local.abs();
                    let axis = if out_by.y <= out_by.x && out_by.y <= out_by.z { Vec3::Y } else if out_by.x < out_by.z { Vec3::X } else { Vec3::Z };
                    (axis * local.dot(axis).signum(), out_by.dot(axis) + RADIUS)
                };
                // How fast that point of it moves: where it will be a moment from now.
                let point = pose.translation + pose.rotation * near;
                let velocity = m.boxes(world, time + DT).get(boxes_index(m, world, time, &pose)).map_or(Vec3::ZERO, |(_, next)| (*next * (pose.compute_affine().inverse().transform_point3(point)) - point) / DT);
                let skin = match p.kind {
                    _ if p.kind.skinned() => p.skin,
                    Kind::Crumble => Skin::Accent,
                    _ => Skin::Wall,
                };
                out.push(Contact { depth, normal: pose.rotation * normal, velocity, skin, moving: Some(i) });
            }
        }
    }

    /// The same for what moves and is big enough to hide the marble.
    pub fn ray_moving(&self, world: &World, time: f32, from: Vec3, dir: Vec3, far: f32) -> Option<f32> {
        let mut best = far;
        for m in &self.moving {
            let p = &m.piece;
            if p.kind == Kind::Drum {
                best = twist::Drum::new(p).ray(from, dir).map_or(best, |t| best.min(t));
                continue;
            }
            if !matches!(p.kind, Kind::Pillar | Kind::Piano | Kind::Gate | Kind::Door | Kind::Lift | Kind::Mover) {
                continue;
            }
            let reach = far + p.m(0).max(p.m(1)) + if matches!(p.kind, Kind::Mover | Kind::Lift) { mover_reach(p).length() } else { p.m(2) + p.m(3) };
            if p.pos().distance_squared(from) > reach * reach {
                continue;
            }
            for (half, pose) in m.boxes(world, time) {
                let back = pose.rotation.inverse();
                let (o, d) = (back * (from - pose.translation), back * dir);
                let slow = 1.0 / d.map(|c| if c.abs() < 1e-6 { 1e-6 } else { c });
                let (a, b) = ((-half - o) * slow, (half - o) * slow);
                let (enter, leave) = (a.min(b).max_element(), a.max(b).min_element());
                // (From inside there is nothing to see anyway.)
                if enter > 0.0 && enter < leave && enter < best {
                    best = enter;
                }
            }
        }
        (best < far).then_some(best)
    }

    /// The first solid thing along a ray, for the camera: distance, if any within `far`.
    pub fn ray(&self, from: Vec3, dir: Vec3, far: f32) -> Option<f32> {
        let mut best = far;
        let mut last = None;
        // Walk the grid in half-cell steps; close enough for a camera.
        for step in 0..=(far / (CELL * 0.5)) as i32 + 1 {
            let cell = ((from + dir * step as f32 * CELL * 0.5) / CELL).floor().as_ivec3();
            if last == Some(cell) {
                continue;
            }
            last = Some(cell);
            for index in self.grid.get(&cell).into_iter().flatten() {
                let tri = &self.tris[*index as usize];
                let slope = dir.dot(tri.face);
                if slope.abs() < 1e-5 {
                    continue;
                }
                let t = (tri.p[0] - from).dot(tri.face) / slope;
                if t > 0.0 && t < best && closest(from + dir * t, &tri.p).2 {
                    best = t;
                }
            }
        }
        (best < far).then_some(best)
    }

    /// Inside a shaft of trapdoor floors.
    pub fn in_shaft(&self, at: Vec3) -> bool {
        self.moving.iter().any(|m| m.piece.kind == Kind::Sieve && twist::Sieve::new(&m.piece).holds(at))
    }

    pub fn piece(&self, index: usize) -> &Piece {
        &self.level.pieces[index]
    }
}

/// Which box of a moving piece has this pose (spinners have several).
fn boxes_index(m: &Moving, world: &World, time: f32, pose: &Transform) -> usize {
    if !matches!(m.piece.kind, Kind::Spinner | Kind::Wheel | Kind::Carousel | Kind::Piano) {
        return 0;
    }
    m.boxes(world, time).iter().position(|(_, p)| p == pose).unwrap_or(0)
}

pub const BUMPER_HEIGHT: f32 = 1.2;

fn mover_reach(p: &Piece) -> Vec3 {
    if p.kind == Kind::Lift {
        return Vec3::Y * p.m(2);
    }
    Vec3::new(p.m(2), p.m(3), -p.m(4))
}

impl Moving {
    /// Its solid boxes at `time`: half size and pose. Empty while it is out of the way.
    pub fn boxes(&self, world: &World, time: f32) -> Vec<(Vec3, Transform)> {
        let p = &self.piece;
        let base = p.transform();
        let at = |offset: Vec3| Transform { translation: base * offset, ..base };
        match p.kind {
            Kind::Mover => {
                let k = 0.5 - 0.5 * ((time + p.s(6)) / p.s(5) * TAU).cos();
                vec![(Vec3::new(p.m(0), 0.5, p.m(1)) * 0.5, at(mover_reach(p) * k - Vec3::Y * 0.25))]
            }
            Kind::Pillar => {
                let k = 0.5 - 0.5 * ((time + p.s(5)) / p.s(4) * TAU).cos();
                vec![(Vec3::new(p.m(0), p.m(3), p.m(1)) * 0.5, at(Vec3::Y * (p.m(2) * k - p.m(3) * 0.5)))]
            }
            Kind::Drum | Kind::Sieve => vec![(Vec3::ZERO, twist::pose(p, time))],
            Kind::Spinner => {
                let (arm, arms) = (p.m(0), p.p[2].max(1));
                let way = if p.p[3] == 1 { -1.0 } else { 1.0 };
                (0..arms)
                    .map(|i| {
                        let turned = base.rotation * Quat::from_rotation_y(way * time / p.s(1) * TAU + i as f32 * TAU / arms as f32);
                        (Vec3::new(0.3, 0.3, arm * 0.5), Transform { translation: base.translation + turned * Vec3::new(0.0, 0.5, -arm * 0.5), rotation: turned, scale: Vec3::ONE })
                    })
                    .collect()
            }
            Kind::Crumble => match self.crumbled(world, time) {
                Some(t) if t > 0.0 => vec![],
                _ => vec![(Vec3::new(p.m(0), 0.4, p.m(1)) * 0.5, at(Vec3::Y * -0.2))],
            },
            Kind::Gate => {
                let h = p.m(1);
                let sunk = world.opened(p.p[2] as usize, time) * (h + 0.6);
                if sunk > h { vec![] } else { vec![(Vec3::new(p.m(0), h, 0.5) * 0.5, at(Vec3::Y * (h * 0.5 - sunk)))] }
            }
            Kind::Door => {
                let h = p.m(1);
                let sunk = self.since(world, time).map_or(0.0, |t| (t / GATE_SECONDS).clamp(0.0, 1.0)) * (h + 0.6);
                if sunk > h { vec![] } else { vec![(Vec3::new(p.m(0), h, 0.5) * 0.5, at(Vec3::Y * (h * 0.5 - sunk)))] }
            }
            Kind::Smash => match self.since(world, time) {
                Some(_) => vec![],
                None if p.p[3] == 1 => vec![(Vec3::new(p.m(0), 0.3, p.m(1)) * 0.5, at(Vec3::Y * -0.15))],
                None => vec![(Vec3::new(p.m(0), p.m(1), 0.3) * 0.5, at(Vec3::Y * p.m(1) * 0.5))],
            },
            Kind::Lift => vec![(Vec3::new(p.m(0), 0.5, p.m(1)) * 0.5, at(Vec3::Y * (p.m(2) * self.lifted(world, time) - 0.25)))],
            Kind::Carousel => {
                let (r, count) = (p.m(0), p.p[3].max(1));
                let way = if p.p[5] == 1 { -1.0 } else { 1.0 };
                (0..count)
                    .map(|i| {
                        let a = way * time / p.s(4) * TAU + i as f32 * TAU / count as f32;
                        (Vec3::new(p.m(1), 0.4, p.m(2)) * 0.5, at(Vec3::new(r * a.sin(), -0.2, r * a.cos())))
                    })
                    .collect()
            }
            Kind::Flipper => {
                const SWIFT: f32 = 0.45;
                let every = p.s(2).max(SWIFT + 0.2);
                let t = (time + p.s(3)) / every;
                let k = ((t.fract() * every - (every - SWIFT)) / SWIFT).clamp(0.0, 1.0);
                let angle = (t.floor() % 2.0 + k * k * (3.0 - 2.0 * k)) * TAU * 0.5;
                vec![(Vec3::new(p.m(0), 0.4, p.m(1)) * 0.5, Transform { translation: base * (Vec3::Y * -0.2), rotation: base.rotation * Quat::from_rotation_z(angle), scale: Vec3::ONE })]
            }
            Kind::Swing => {
                let (rope, turned) = swing(p, time);
                vec![(Vec3::new(p.m(0), 0.4, p.m(1)) * 0.5, Transform { translation: base * (Vec3::Y * rope + turned * (Vec3::NEG_Y * (rope + 0.2))), rotation: base.rotation * turned, scale: Vec3::ONE })]
            }
            Kind::Pusher => {
                let out = 1.0 - crusher_height(((time + p.s(4)) / p.s(3)).fract());
                let half = Vec3::new(p.m(0), p.m(1), 1.0) * 0.5;
                vec![(half, at(Vec3::new(0.0, half.y + 0.05, 0.5 - p.m(2) * out)))]
            }
            Kind::Piano => {
                let tiles = p.p[2].max(2);
                let deep = p.m(1) / tiles as f32;
                (0..tiles)
                    .map(|i| {
                        let wave = 0.5 - 0.5 * ((time / p.s(4) - i as f32 / tiles as f32) * TAU).cos();
                        // As deep as it rises, so nothing rolls in under it.
                        let tall = 0.5 + p.m(3);
                        (Vec3::new(p.m(0), tall, deep) * 0.5, at(Vec3::new(0.0, p.m(3) * wave - tall * 0.5, -deep * (i as f32 + 0.5))))
                    })
                    .collect()
            }
            Kind::Blinker => {
                if self.blink(time) > 0.0 { vec![(Vec3::new(p.m(0), 0.4, p.m(1)) * 0.5, at(Vec3::Y * -0.2))] } else { vec![] }
            }
            Kind::Crusher => {
                let half = Vec3::new(p.m(0), p.m(1), p.m(2)) * 0.5;
                vec![(half, at(Vec3::Y * (half.y + 0.05 + p.m(3) * crusher_height(((time + p.s(5)) / p.s(4)).fract()))))]
            }
            Kind::Hammer => {
                let (arm, half) = (p.m(0), p.m(1) * 0.5);
                let angle = (p.p[2] as f32).to_radians() * ((time + p.s(4)) / p.s(3) * TAU).sin();
                let turned = base.rotation * Quat::from_rotation_z(angle);
                let pivot = base.translation + Vec3::Y * (arm + half + 0.1);
                vec![(Vec3::new(half * 1.4, half, half), Transform { translation: pivot + turned * (Vec3::NEG_Y * arm), rotation: turned, scale: Vec3::ONE })]
            }
            Kind::Wheel => {
                let (r, count) = (p.m(0), p.p[3].max(1));
                let way = if p.p[5] == 1 { -1.0 } else { 1.0 };
                (0..count)
                    .map(|i| {
                        let a = way * time / p.s(4) * TAU + i as f32 * TAU / count as f32;
                        (Vec3::new(p.m(1), 0.4, p.m(2)) * 0.5, at(Vec3::new(0.0, r + r * a.sin(), -r * a.cos())))
                    })
                    .collect()
            }
            _ => vec![],
        }
    }

    /// Seconds since a door opened or a wall broke.
    pub fn since(&self, world: &World, time: f32) -> Option<f32> {
        Some(time - *world.touched.get(&self.index)? as f32 * DT)
    }

    /// How far up a lift is, 0..1.
    fn lifted(&self, world: &World, time: f32) -> f32 {
        let p = &self.piece;
        let (travel, wait) = (p.s(3).max(0.1), p.s(4));
        let k = if p.p[5] > 0 {
            world.opened_over(p.p[5] as usize, time, travel)
        } else {
            let t = self.since(world, time).unwrap_or(-1.0) - LIFT_PAUSE;
            (t / travel).min((travel * 2.0 + wait - t) / travel)
        };
        let k = k.clamp(0.0, 1.0);
        k * k * (3.0 - 2.0 * k)
    }

    /// How much of its time a blinking tile has left (seconds; below zero: until it is back).
    pub fn blink(&self, time: f32) -> f32 {
        let (there, gone) = (self.piece.s(2), self.piece.s(3));
        let t = (time + self.piece.s(4)).rem_euclid(there + gone);
        if t < there { there - t } else { t - there - gone }
    }

    /// Seconds since a crumbling tile gave way (negative while it still shakes).
    pub fn crumbled(&self, world: &World, time: f32) -> Option<f32> {
        let since = time - *world.touched.get(&self.index)? as f32 * DT - self.piece.s(2);
        (since < CRUMBLE_BACK).then_some(since)
    }
}

/// How long a lift waits once someone is on it.
const LIFT_PAUSE: f32 = 0.35;

/// A swing's rope and the way it hangs.
pub fn swing(p: &Piece, time: f32) -> (f32, Quat) {
    let angle = (p.p[3] as f32).to_radians() * ((time + p.s(5)) / p.s(4) * TAU).sin();
    (p.m(2), if p.p[6] == 1 { Quat::from_rotation_z(angle) } else { Quat::from_rotation_x(angle) })
}

/// Where the middle of a saw is, in its own frame.
pub fn saw_at(p: &Piece, time: f32) -> Vec3 {
    let k = 0.5 - 0.5 * ((time + p.s(3)) / p.s(2) * TAU).cos();
    Vec3::new(0.0, 0.15, p.m(1) * (0.5 - k))
}

/// A press: hangs, slams, rests, rises. 0 = down, 1 = up.
fn crusher_height(t: f32) -> f32 {
    match t {
        t if t < 0.45 => 1.0,
        t if t < 0.52 => 1.0 - ((t - 0.45) / 0.07).powi(2),
        t if t < 0.68 => 0.0,
        t => {
            let k = (t - 0.68) / 0.32;
            k * k * (3.0 - 2.0 * k)
        }
    }
}

/// A laser is on. Always, if it has no off time.
pub fn laser_on(p: &Piece, time: f32) -> bool {
    let (on, off) = (p.s(2), p.s(3));
    off <= 0.0 || (time + p.s(4)).rem_euclid(on + off) < on
}

impl World {
    pub fn time(&self) -> f32 {
        self.tick as f32 * DT
    }

    /// 0 = shut, 1 = open.
    pub fn opened(&self, channel: usize, time: f32) -> f32 {
        self.opened_over(channel, time, GATE_SECONDS)
    }

    fn opened_over(&self, channel: usize, time: f32, seconds: f32) -> f32 {
        let Some((from, until)) = self.open[channel.min(9)] else { return 0.0 };
        let (from, until) = (from as f32 * DT, until as f32 * DT);
        ((time - from) / seconds).min((until - time) / seconds).clamp(0.0, 1.0)
    }

    /// A pick-up that comes back is there now.
    pub fn there(&self, index: usize, seconds: f32) -> bool {
        self.touched.get(&index).is_none_or(|at| (self.tick - at.min(&self.tick)) as f32 * DT >= seconds)
    }

    /// Call once per tick, after every runner has stepped.
    pub fn advance(&mut self) {
        self.tick += 1;
    }
}

/// The nearest point of a triangle, its weights, and whether it lies inside rather than on an edge.
fn closest(p: Vec3, t: &[Vec3; 3]) -> (Vec3, Vec3, bool) {
    // (Ericson, Real-Time Collision Detection, 5.1.5)
    let [a, b, c] = *t;
    let (ab, ac, ap) = (b - a, c - a, p - a);
    let (d1, d2) = (ab.dot(ap), ac.dot(ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return (a, Vec3::X, false);
    }
    let bp = p - b;
    let (d3, d4) = (ab.dot(bp), ac.dot(bp));
    if d3 >= 0.0 && d4 <= d3 {
        return (b, Vec3::Y, false);
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let v = d1 / (d1 - d3);
        return (a + ab * v, Vec3::new(1.0 - v, v, 0.0), false);
    }
    let cp = p - c;
    let (d5, d6) = (ab.dot(cp), ac.dot(cp));
    if d6 >= 0.0 && d5 <= d6 {
        return (c, Vec3::Z, false);
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let w = d2 / (d2 - d6);
        return (a + ac * w, Vec3::new(1.0 - w, 0.0, w), false);
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return (b + (c - b) * w, Vec3::new(0.0, 1.0 - w, w), false);
    }
    let d = 1.0 / (va + vb + vc);
    let (v, w) = (vb * d, vc * d);
    (a + ab * v + ac * w, Vec3::new(1.0 - v - w, v, w), true)
}

impl Runner {
    pub fn new(course: &Course) -> Self {
        let (at, facing) = course.start;
        Self {
            pos: at + Vec3::Y * RADIUS,
            vel: Vec3::ZERO,
            spin: Vec3::ZERO,
            rot: Quat::IDENTITY,
            facing,
            home: course.start,
            cuts: 0,
            normal: Vec3::Y,
            on_ground: true,
            skin: Skin::Track,
            since_ground: 0,
            want_jump: u32::MAX,
            held_jump: false,
            held_power: false,
            in_boost: false,
            ticks: 0,
            bonus: 0,
            gems: vec![false; course.level.pieces.len()],
            relic: false,
            clocks: Vec::new(),
            check: None,
            splits: Vec::new(),
            power: None,
            nature: crate::natures::PLAIN,
            own_wait: 0.0,
            feather: 0.0,
            climb: 0.0,
            jet: 0.0,
            stomping: false,
            keys: 0,
            lean: Vec3::ZERO,
            riding: false,
            finished: None,
            falls: 0,
            warp_wait: 0,
            lock_wait: 0,
            weight: 1.0,
            zapped: false,
        }
    }

    pub fn gems_taken(&self) -> usize {
        self.gems.iter().filter(|g| **g).count()
    }

    /// The clock as shown, in milliseconds.
    pub fn ms(&self) -> u32 {
        self.finished.unwrap_or_else(|| self.clock(0.0))
    }

    fn clock(&self, part: f32) -> u32 {
        (((self.ticks as f32 as f64 + part as f64) * 1000.0 / HZ as f64) as u32).saturating_sub(self.bonus)
    }

    /// Where a restart from the last checkpoint puts the marble.
    pub fn respawn(&mut self, course: &Course) {
        let (at, facing) = self.check.map_or(self.home, |i| {
            let p = course.piece(i);
            (p.pos(), p.rot)
        });
        self.pos = at + Vec3::Y * (RADIUS + 0.4);
        self.vel = Vec3::ZERO;
        self.spin = Vec3::ZERO;
        self.facing = facing;
        self.cuts += 1;
        (self.feather, self.climb, self.jet, self.stomping) = (0.0, 0.0, 0.0, false);
        self.power = None;
    }

    pub fn step(&mut self, course: &Course, world: &mut World, drive: Drive, events: &mut Vec<Event>) {
        let before = self.pos;
        let grounded = self.on_ground;
        // Steering: push along the surface we are on.
        let mut dir = Vec3::new(drive.dir.x, 0.0, drive.dir.y).clamp_length_max(1.0);
        if self.finished.is_some() {
            // Home: it rolls out before the floor does.
            dir = Vec3::ZERO;
            let k = (-6.0 * DT).exp();
            self.vel *= Vec3::new(k, 1.0, k);
            self.spin *= k;
        }
        let push = dir.length();
        if grounded {
            self.since_ground = 0;
            let axis = if push > 0.01 { self.normal.cross(self.along(dir)).normalize_or_zero() } else { Vec3::ZERO };
            let slick = !self.nature.sure && self.skin.feel().0 < 0.5;
            // Turn the ball toward the spin that would roll it that way at full speed. Rolling
            // faster than that already is left alone: speed earned is kept.
            let laws = course.level.laws;
            let want = axis * push * ROLL_SPEED * laws.speed as f32 * 0.01 * self.nature.top / RADIUS;
            let now = self.spin - self.normal * self.spin.dot(self.normal);
            let mut change = want - now;
            let ahead = change.dot(axis);
            if push > 0.01 && ahead < 0.0 {
                change -= axis * ahead;
            }
            let brakes = push > 0.01 && now.dot(axis) < 0.0;
            let force = if push < 0.01 { if self.riding { 14.0f32.max(3.0 * self.nature.stop) } else { 3.0 * self.nature.stop } } else if brakes { ROLL_FORCE * 1.35 } else { ROLL_FORCE } * if slick { 1.6 } else { 1.0 } * if push < 0.01 { 1.0 } else { self.nature.push };
            // (3.5 = a solid ball's 1 + 2/5 over 2/5.)
            self.spin += change.clamp_length_max(force * 3.5 / RADIUS * DT);
            // Spinning on the spot like a top dies away.
            self.spin -= self.normal * self.spin.dot(self.normal) * 4.0 * DT;
        } else {
            self.since_ground += 1;
            if push > 0.01 {
                let along = dir / push;
                let speed = self.vel.dot(along);
                let room = (ROLL_SPEED - speed).max(0.0);
                self.vel += along * (AIR_FORCE * self.nature.air * push * DT).min(room);
                // Steering against the way it flies always works.
                let flat = Vec3::new(self.vel.x, 0.0, self.vel.z);
                let aside = flat - along * flat.dot(along);
                self.vel -= aside.clamp_length_max(AIR_FORCE * self.nature.air * 0.5 * push * DT);
            }
        }
        // Jumping: a press just before landing or just after an edge still counts.
        self.want_jump = if drive.jump && !self.held_jump { 0 } else { self.want_jump.saturating_add(1) };
        self.held_jump = drive.jump;
        if self.want_jump <= BUFFER && self.since_ground <= COYOTE && self.finished.is_none() {
            self.want_jump = u32::MAX;
            self.since_ground = COYOTE + 1;
            self.on_ground = false;
            // Off slopes and walls mostly upward, a little away from them.
            let n = if self.normal.y < -0.5 { self.normal } else { (self.normal + Vec3::Y).normalize_or(Vec3::Y) };
            let into = self.vel.dot(n).min(0.0);
            let jump = JUMP * course.level.laws.jump as f32 * 0.01 * self.nature.jump;
            self.vel += n * (jump - into);
            if n.y > 0.9 {
                self.vel.y = self.vel.y.max(jump);
            }
            events.push(Event::Jump);
        }
        if drive.power && !self.held_power && self.finished.is_none() {
            self.use_power(course, world, dir, events);
        }
        self.held_power = drive.power;
        self.own_wait = (self.own_wait - DT).max(0.0);
        self.feather = (self.feather - DT).max(0.0);
        self.climb = (self.climb - DT).max(0.0);
        self.lean = dir;
        if self.jet > 0.0 {
            self.jet -= DT;
            self.vel.y += (13.0 - self.vel.y).clamp(0.0, 62.0 * DT);
        }
        // Held to honey, or to anything while climbing: the surface pulls instead of the ground.
        let stuck = self.on_ground && (self.climb > 0.0 || self.skin == Skin::Honey);
        if self.on_ground {
            let keep = (-self.skin.drag() * DT).exp();
            self.vel *= keep;
            self.spin *= keep;
        }

        self.weight = course.level.laws.gravity as f32 * 0.01;
        self.fields(course, world, events);

        // Move in steps short enough that nothing is ever jumped over.
        let steps = ((self.vel.length() * DT / (RADIUS * 0.3)).ceil() as u32).clamp(1, 8);
        let dt = DT / steps as f32;
        let gravity = GRAVITY * self.weight * self.nature.weight * if self.feather > 0.0 && self.vel.y < 0.0 { 0.22 } else if self.feather > 0.0 { 0.6 } else { 1.0 };
        let mut contacts = Vec::new();
        self.on_ground = false;
        let mut hardest = (0.0f32, Vec3::ZERO);
        for _ in 0..steps {
            self.vel -= if stuck { self.normal * 45.0 } else { Vec3::Y * gravity } * dt;
            self.vel = self.vel.clamp_length_max(TOP_SPEED);
            self.pos += self.vel * dt;
            for _ in 0..5 {
                course.contacts(self.pos, world, &mut contacts);
                let Some(hit) = contacts.iter().max_by(|a, b| a.depth.total_cmp(&b.depth)).filter(|c| c.depth > 1e-5) else { break };
                self.touch(hit, course, world, events, &mut hardest);
            }
        }
        if hardest.0 > 2.0 {
            events.push(Event::Knock(hardest.0, hardest.1));
        }
        self.rot = (Quat::from_scaled_axis(self.spin * DT) * self.rot).normalize();
        if self.finished.is_none() {
            self.ticks += 1;
        }
        self.pickups(course, world, before, events);
        let sky = course.floor + course.reach * 2.0 + 150.0;
        self.zapped &= !self.nature.proof;
        if self.pos.y < course.floor || self.pos.y > sky || self.zapped || !self.pos.is_finite() {
            if self.finished.is_some() {
                // (Nothing left to lose: it just stays there.)
                (self.zapped, self.vel, self.spin) = (false, Vec3::ZERO, Vec3::ZERO);
                self.pos = if before.is_finite() { before } else { course.start.0 };
                return;
            }
            if std::mem::take(&mut self.zapped) {
                events.push(Event::Zapped);
            }
            self.falls += 1;
            events.push(Event::Fall);
            self.respawn(course);
        }
    }

    /// `dir` laid along the surface under the marble; up a loop's wall "forward" becomes "up".
    fn along(&self, dir: Vec3) -> Vec3 {
        if self.normal.y > 0.95 {
            return dir - self.normal * dir.dot(self.normal);
        }
        if self.normal.y < -0.85 {
            // Upside down: forward is simply onward.
            let onward = (self.vel - self.normal * self.vel.dot(self.normal)).normalize_or_zero();
            return onward * dir.length();
        }
        Quat::from_rotation_arc(Vec3::Y, self.normal) * dir
    }

    fn touch(&mut self, hit: &Contact, course: &Course, world: &mut World, events: &mut Vec<Event>, hardest: &mut (f32, Vec3)) {
        let n = hit.normal;
        if let Some(m) = hit.moving.map(|i| &course.moving[i]) {
            let hard = -self.vel.dot(n);
            if m.piece.kind == Kind::Smash && (hard >= m.piece.p[2] as f32 * self.nature.smash || self.stomping && n.y > 0.5) {
                // Straight through, hardly slowed.
                world.touched.insert(m.index, world.tick);
                self.vel *= 0.94;
                events.push(Event::Smash(self.pos));
                return;
            }
        }
        self.pos += n * hit.depth;
        if self.stomping && n.y > 0.5 {
            self.stomping = false;
            self.vel.y = 12.5;
            events.push(Event::Stomp);
            return;
        }
        if let Some(m) = hit.moving.map(|i| &course.moving[i]) {
            if m.piece.kind == Kind::Bumper {
                let out = m.piece.p[1] as f32;
                let along = self.vel - n * self.vel.dot(n);
                self.vel = along * 0.8 + n * out + Vec3::Y * 1.5;
                events.push(Event::Bumper(m.piece.pos()));
                return;
            }
            if m.piece.kind == Kind::Sieve && n.y > 0.5 {
                let s = twist::Sieve::new(&m.piece);
                self.zapped |= s.slices[s.slice(self.pos, world.time())] == twist::Slice::Hot;
            }
            if m.piece.kind == Kind::Crumble && n.y > 0.5 && m.crumbled(world, world.time()).is_none() {
                world.touched.insert(m.index, world.tick);
            }
            if m.piece.kind == Kind::Lift && m.piece.p[5] == 0 && n.y > 0.5 {
                // Back down and ridden again: up it goes again.
                let round = LIFT_PAUSE + m.piece.s(3) * 2.0 + m.piece.s(4);
                if m.since(world, world.time()).is_none_or(|t| t > round) {
                    world.touched.insert(m.index, world.tick);
                }
            }
        }
        let (friction, bounce) = hit.skin.feel();
        let bounce = ((bounce + self.nature.bounce) * course.level.laws.bounce as f32 * 0.01).min(if self.nature.bounce > 0.0 { bounce.max(0.85) } else { 1.1 });
        let friction = if self.nature.sure { friction.max(1.0) } else { friction } * self.nature.grip;
        let into = (self.vel - hit.velocity).dot(n);
        let mut press = 0.0;
        if into < 0.0 {
            // Little knocks (a seam, a curve) do not bounce; real ones do.
            let e = if -into > 2.6 && (-into > self.vel.length() * 0.42 || hit.skin == Skin::Bouncy) { bounce } else { 0.0 };
            press = -into * (1.0 + e);
            self.vel += n * press;
            if -into > hardest.0 {
                *hardest = (-into, n);
            }
        }
        // Friction at the point of contact: what is left of motion and spin there.
        let slide = self.vel - hit.velocity + self.spin.cross(-n * RADIUS);
        let slide = slide - n * slide.dot(n);
        let speed = slide.length();
        if speed > 1e-4 {
            let pull = -slide / speed * (speed * 2.0 / 7.0).min(friction * press);
            self.vel += pull;
            self.spin += (-n * RADIUS).cross(pull) / (0.4 * RADIUS * RADIUS);
        }
        // Ground is anything we could roll on; keep the flattest if there are several.
        let steep = n.y < 0.3;
        let holds = self.climb > 0.0 || hit.skin == Skin::Honey;
        if !steep || holds || self.vel.length() > 7.0 && hit.skin != Skin::Wall {
            // Climbing: steering into a wall starts up it.
            if !self.on_ground || n.y > self.normal.y && !(holds && self.lean.dot(self.normal) < -0.3) || holds && self.lean.dot(n) < -0.3 {
                self.normal = n;
                self.skin = hit.skin;
                self.riding = hit.moving.is_some();
            }
            self.on_ground = true;
        }
    }

    fn use_power(&mut self, course: &Course, world: &World, dir: Vec3, events: &mut Vec<Event>) {
        let power = match (self.power.take(), self.nature.own) {
            (Some(p), _) => p,
            // Its own, if it has come back.
            (None, Some((p, wait))) if self.own_wait <= 0.0 => {
                self.own_wait = wait;
                p
            }
            _ => return,
        };
        match power {
            Power::Surge => {
                let flat = Vec3::new(self.vel.x, 0.0, self.vel.z);
                let way = if dir.length() > 0.2 { self.along(dir) } else { flat }.normalize_or(turn_forward(self.facing));
                self.vel += way * 17.0;
                self.spin += self.normal.cross(way) * 17.0 / RADIUS;
            }
            Power::Leap => self.vel.y = self.vel.y.max(0.0) * 0.3 + LEAP,
            Power::Feather => self.feather = 4.0,
            Power::Blink => {
                let flat = Vec3::new(self.vel.x, 0.0, self.vel.z);
                let way = if dir.length() > 0.2 { dir } else { flat }.normalize_or(turn_forward(self.facing));
                let mut contacts = Vec::new();
                for _ in 0..36 {
                    let next = self.pos + way * 0.25;
                    course.contacts(next, world, &mut contacts);
                    if contacts.iter().any(|c| c.normal.dot(way) < -0.5) {
                        break;
                    }
                    self.pos = next;
                }
                self.vel.y = self.vel.y.max(1.0);
            }
            Power::Stomp => {
                self.vel = Vec3::new(self.vel.x * 0.35, -40.0, self.vel.z * 0.35);
                self.stomping = true;
            }
            Power::Climb => self.climb = 6.0,
            Power::Jet => self.jet = 1.3,
        }
        events.push(Event::Used(power));
    }

    /// Boost pads and wind.
    fn fields(&mut self, course: &Course, world: &World, events: &mut Vec<Event>) {
        let mut boosting = false;
        for index in &course.triggers {
            let p = course.piece(*index);
            let local = p.turn().inverse() * (self.pos - p.pos());
            let inside = local.x.abs() < p.m(0) * 0.5 && local.z.abs() < p.m(1) * 0.5;
            let deep = inside && (-0.3..p.m(2)).contains(&local.y);
            match p.kind {
                Kind::Gravity if deep => self.weight = p.p[3] as f32 * 0.01,
                Kind::Slow if deep => {
                    let keep = (-(p.p[3] as f32) * 0.8 * DT).exp();
                    self.vel *= keep;
                    self.spin *= keep;
                }
                Kind::Magnet => {
                    let gap = p.pos() + Vec3::Y * 0.8 - self.pos;
                    let distance = gap.length();
                    if distance < p.m(0) {
                        self.vel += gap / distance.max(0.4) * p.p[1] as f32 * (1.0 - distance / p.m(0)).sqrt() * DT;
                    }
                }
                Kind::Hoop => {
                    let r = p.m(0);
                    if Vec2::new(local.x, local.y - r).length() < r && local.z.abs() < 0.8 {
                        boosting = true;
                        let ahead = p.forward();
                        self.vel += ahead * (p.p[1] as f32 - self.vel.dot(ahead)).clamp(0.0, 200.0 * DT);
                    }
                }
                Kind::Laser if laser_on(p, world.time()) => {
                    let high = 0.35 + p.m(1);
                    if local.x.abs() < p.m(0) * 0.5 + 0.2 && local.z.abs() < RADIUS + 0.08 && (local.y - high).abs() < RADIUS + 0.08 {
                        self.zapped = true;
                    }
                }
                // A corkscrew leads the marble round; how far it gets is still a matter of speed.
                Kind::Corkscrew => {
                    let (r, length, side) = (p.m(0), p.m(2), if p.p[3] == 1 { 1.0 } else { -1.0 });
                    let t = -local.z / length;
                    if (0.0..1.0).contains(&t) {
                        let a = t * t * (3.0 - 2.0 * t) * TAU;
                        let swirl = (r - RADIUS) * TAU * 6.0 * t * (1.0 - t);
                        let ahead = p.turn() * Vec3::new(side * a.cos() * swirl, a.sin() * swirl, -length).normalize();
                        let speed = self.vel.length();
                        let off = Vec3::new(side * (r - RADIUS) * a.sin() - local.x, r - (r - RADIUS) * a.cos() - local.y, 0.0);
                        // Fast enough and it holds you to its floor even where that is the ceiling.
                        let held = speed > 11.0 && off.length() < 1.6;
                        if (held || self.on_ground && off.length() < r) && self.vel.dot(ahead).abs() > speed * 0.3 {
                            let way = ahead * self.vel.dot(ahead).signum() + if held { p.turn() * off * 0.25 } else { Vec3::ZERO };
                            self.vel = self.vel.lerp(way * speed, 0.3).normalize_or_zero() * speed;
                        }
                    }
                }
                Kind::Saw => {
                    let gap = local - saw_at(p, world.time());
                    if gap.x.abs() < RADIUS + 0.06 && Vec2::new(gap.y, gap.z).length() < p.m(0) + RADIUS - 0.12 {
                        self.zapped = true;
                    }
                }
                Kind::Trampoline if inside && (-0.4..RADIUS + 0.12).contains(&local.y) && self.vel.y < 4.0 => {
                    let power = p.p[2] as f32 * if self.held_jump { 1.25 } else { 1.0 };
                    self.vel.y = power;
                    self.stomping = false;
                    self.on_ground = false;
                    self.since_ground = COYOTE + 1;
                    events.push(Event::Spring);
                }
                Kind::Cannon if self.warp_wait == 0 && self.pos.distance_squared(p.pos() + Vec3::Y * 0.6) < 1.0 => {
                    self.warp_wait = HZ / 4;
                    let up = (p.p[1] as f32).to_radians();
                    self.pos = p.pos() + Vec3::Y * 0.9;
                    self.vel = (p.forward() * up.cos() + Vec3::Y * up.sin()) * p.p[0] as f32;
                    self.spin = Vec3::Y.cross(p.forward()) * p.p[0] as f32 * up.cos() / RADIUS;
                    events.push(Event::Cannon);
                }
                _ => {}
            }
            if p.kind == Kind::Boost && inside && (-0.2..1.3).contains(&local.y) {
                boosting = true;
                let ahead = p.forward();
                let speed = self.vel.dot(ahead);
                let gain = (p.p[2] as f32 - speed).clamp(0.0, 110.0 * DT);
                self.vel += ahead * gain;
                self.spin += Vec3::Y.cross(ahead) * gain / RADIUS;
            }
            if p.kind == Kind::Fan {
                let (reach, power) = (p.m(2), p.p[3] as f32);
                if p.p[4] == 0 && inside && (-0.5..reach).contains(&local.y) {
                    // Strongest at the bottom, holding a marble near the top; damped, so it settles.
                    let k = 1.0 - (local.y / reach).clamp(0.0, 1.0);
                    self.vel.y += (power * (0.35 + 0.9 * k) - self.vel.y * 1.4) * DT;
                } else if p.p[4] == 1 && local.x.abs() < p.m(0) * 0.5 && (-0.5..3.0).contains(&local.y) && (0.0..reach).contains(&-local.z) {
                    self.vel += p.forward() * power * DT;
                }
            }
        }
        if boosting && !self.in_boost {
            events.push(Event::Boost);
        }
        self.in_boost = boosting;
    }

    fn pickups(&mut self, course: &Course, world: &mut World, before: Vec3, events: &mut Vec<Event>) {
        self.warp_wait = self.warp_wait.saturating_sub(1);
        self.lock_wait = self.lock_wait.saturating_sub(1);
        if self.keys != 0 {
            for m in course.moving.iter().filter(|m| m.piece.kind == Kind::Door && self.keys >> m.piece.p[2] & 1 == 1) {
                if m.piece.pos().distance_squared(self.pos) < (4.5 + m.piece.m(0) * 0.5).powi(2) && !world.touched.contains_key(&m.index) {
                    world.touched.insert(m.index, world.tick);
                    events.push(Event::Door(m.piece.pos()));
                }
            }
        }
        for index in &course.triggers {
            let (index, p) = (*index, course.piece(*index));
            let centre = p.pos() + Vec3::Y * if matches!(p.kind, Kind::Spring | Kind::Switch) { 0.3 } else { 0.9 };
            let near = self.pos.distance_squared(centre) < 1.15f32.powi(2);
            // Doorways: a slab across the track, tested along the whole step.
            let inside = |at: Vec3| {
                let local = p.turn().inverse() * (at - p.pos());
                local.x.abs() < p.m(0) * 0.5 + 0.2 && local.z.abs() < 0.7 && (-0.3..4.0).contains(&local.y)
            };
            match p.kind {
                Kind::Gem if self.pos.distance_squared(centre) < (1.15 * self.nature.reach).powi(2) && !self.gems[index] => {
                    self.gems[index] = true;
                    events.push(Event::Gem(index));
                    if self.gems_taken() == course.gems {
                        events.push(Event::AllGems);
                        world.open[0].get_or_insert((world.tick, u32::MAX));
                    }
                }
                Kind::Key if near && self.keys >> p.p[0] & 1 == 0 => {
                    self.keys |= 1 << p.p[0];
                    events.push(Event::Key(p.p[0]));
                }
                Kind::Relic if near && !self.relic => {
                    self.relic = true;
                    events.push(Event::Relic);
                }
                Kind::Clock if near && !self.clocks.contains(&index) => {
                    self.clocks.push(index);
                    let off = (p.p[0] as f32 * 100.0 * self.nature.clocks) as u32;
                    self.bonus += off;
                    events.push(Event::Clock(off));
                }
                Kind::Power if near && world.there(index, POWER_BACK) => {
                    let power = Power::from(p.p[0]);
                    if self.power != Some(power) {
                        world.touched.insert(index, world.tick);
                        self.power = Some(power);
                        events.push(Event::Took(power));
                    }
                }
                Kind::Spring if near && self.vel.y < p.p[0] as f32 * 0.8 => {
                    self.vel.y = p.p[0] as f32;
                    self.on_ground = false;
                    events.push(Event::Spring);
                }
                Kind::Switch if near => {
                    let (channel, hold) = (p.p[0] as usize, p.p[1] as u32 * HZ / 10);
                    let until = if hold == 0 { u32::MAX } else { world.tick + hold };
                    let shut = world.opened(channel, world.time()) == 0.0;
                    let from = if shut { world.tick } else { world.open[channel].map_or(world.tick, |o| o.0) };
                    let fresh = world.open[channel].is_none_or(|(_, end)| end < world.tick + hold.max(60) - 30);
                    world.open[channel] = Some((from, until));
                    if fresh && self.lock_wait == 0 {
                        self.lock_wait = 40;
                        events.push(Event::Switch(index));
                    }
                }
                Kind::Warp if near && self.warp_wait == 0 => {
                    self.warp_wait = HZ;
                    let to = p.transform() * Vec3::new(p.m(0), p.m(1), -p.m(2));
                    let turned = crate::level::turn(p.p[3] as u8);
                    self.pos = to + Vec3::Y * 0.9;
                    self.vel = turned * self.vel;
                    self.spin = turned * self.spin;
                    self.facing = (p.rot + p.p[3] as u8) % 4;
                    self.cuts += 1;
                    events.push(Event::Warp);
                }
                Kind::Check if self.check != Some(index) && !self.splits.iter().any(|s| s.0 == index) && inside(self.pos) => {
                    self.check = Some(index);
                    let ms = self.clock(0.0);
                    self.splits.push((index, ms));
                    events.push(Event::Check { piece: index, ms });
                }
                Kind::Goal if self.finished.is_none() && inside(self.pos) => {
                    if self.gems_taken() < course.gems {
                        if self.lock_wait == 0 {
                            self.lock_wait = HZ;
                            events.push(Event::Locked);
                        }
                        continue;
                    }
                    // Finer than a tick: when, between the last two positions, did it cross?
                    let (mut lo, mut hi) = (0.0f32, 1.0f32);
                    for _ in 0..10 {
                        let mid = (lo + hi) * 0.5;
                        if inside(before.lerp(self.pos, mid)) { hi = mid } else { lo = mid }
                    }
                    let ms = self.clock(hi - 1.0);
                    self.finished = Some(ms);
                    events.push(Event::Finish { ms });
                }
                _ => {}
            }
        }
    }
}

fn turn_forward(rot: u8) -> Vec3 {
    crate::level::turn(rot) * Vec3::NEG_Z
}

/// Knocks `runner` off another marble. The other side works out its own share, so this is the
/// same for split screen and for a friend across the internet. Returns how hard.
pub fn bump(runner: &mut Runner, other: Vec3, other_vel: Vec3) -> f32 {
    let gap = runner.pos - other;
    let distance = gap.length();
    if !(1e-3..RADIUS * 2.0).contains(&distance) {
        return 0.0;
    }
    let n = gap / distance;
    runner.pos += n * (RADIUS * 2.0 - distance) * 0.5;
    let into = (runner.vel - other_vel).dot(n);
    if into < 0.0 {
        runner.vel -= n * into * 0.9;
    }
    -into.min(0.0)
}

/// `1:02.345`
pub fn clock(ms: u32) -> String {
    format!("{}:{:02}.{:03}", ms / 60_000, ms / 1000 % 60, ms % 1000)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::PI;

    fn course(pieces: Vec<Piece>) -> Course {
        Course::new(&Level { pieces, ..default() })
    }

    fn piece(kind: Kind, at: [i32; 3], p: &[i16]) -> Piece {
        let mut piece = Piece::new(kind, at.into());
        piece.p[..p.len()].copy_from_slice(p);
        piece
    }

    fn run(course: &Course, runner: &mut Runner, world: &mut World, seconds: f32, drive: Drive) -> Vec<Event> {
        let mut events = Vec::new();
        for _ in 0..(seconds * HZ as f32) as u32 {
            runner.step(course, world, drive, &mut events);
            world.advance();
        }
        events
    }

    const AHEAD: Drive = Drive { dir: Vec2::new(0.0, -1.0), jump: false, power: false };

    #[test]
    fn a_marble_rolls_without_slipping_and_seams_do_not_trip_it() {
        // Forty separate tiles in a row: any seam that catches would show as a hop or a knock.
        let tiles = (0..40).map(|i| piece(Kind::Box, [0, 0, -4 * i], &[8, 1, 4])).collect();
        let c = course(tiles);
        let (mut r, mut w) = (Runner::new(&c), World::default());
        let events = run(&c, &mut r, &mut w, 4.0, AHEAD);
        assert!(events.is_empty(), "{events:?}");
        assert!((r.pos.y - RADIUS).abs() < 0.01, "{}", r.pos.y);
        assert!(r.vel.z < -14.0 && r.vel.z > -ROLL_SPEED - 0.5, "{}", r.vel);
        assert!((r.spin.x * RADIUS - r.vel.z).abs() < 0.3, "spin {} matches speed {}", r.spin, r.vel);
    }

    #[test]
    fn jumps_reach_the_same_height_and_ice_is_slippery() {
        let c = course(vec![piece(Kind::Box, [0, 0, 0], &[80, 1, 80])]);
        let (mut r, mut w) = (Runner::new(&c), World::default());
        run(&c, &mut r, &mut w, 0.3, Drive::default());
        let mut top = 0.0f32;
        for i in 0..120 {
            r.step(&c, &mut w, Drive { jump: i < 5, ..default() }, &mut Vec::new());
            top = top.max(r.pos.y - RADIUS);
        }
        assert!((1.7..2.0).contains(&top), "jumped {top} m");
        let stop = |skin| {
            let mut floor = piece(Kind::Box, [0, 0, 0], &[80, 1, 80]);
            floor.skin = skin;
            let c = course(vec![floor]);
            let (mut r, mut w) = (Runner::new(&c), World::default());
            run(&c, &mut r, &mut w, 1.0, AHEAD);
            r.vel.length()
        };
        assert!(stop(Skin::Ice) < stop(Skin::Track) * 0.4, "ice {} track {}", stop(Skin::Ice), stop(Skin::Track));
    }

    #[test]
    fn a_fast_marble_goes_round_the_loop() {
        let mut start = piece(Kind::Start, [0, 0, 60], &[]);
        start.rot = 0;
        let c = course(vec![start, piece(Kind::Box, [0, 0, 34], &[8, 1, 68]), piece(Kind::Boost, [0, 0, 20], &[8, 10, 30]), piece(Kind::Loop, [0, 0, 0], &[10, 8, 10]), piece(Kind::Box, [10, 0, -30], &[8, 1, 60])]);
        let (mut r, mut w) = (Runner::new(&c), World::default());
        let mut top = 0.0f32;
        for _ in 0..HZ * 5 {
            // A light hand toward the exit lane, as a player would.
            let aim = if r.pos.z < 6.0 { (5.0 - r.pos.x) * 0.15 } else { 0.0 };
            r.step(&c, &mut w, Drive { dir: Vec2::new(aim, -1.0), ..default() }, &mut Vec::new());
            w.advance();
            top = top.max(r.pos.y);
            if r.pos.z < -15.0 {
                break;
            }
        }
        assert!(top > 9.0, "went up {top}");
        assert!(r.pos.z < -15.0 && r.falls == 0 && r.pos.y > 0.0, "came out at {}", r.pos);
    }

    #[test]
    fn platforms_carry_a_resting_marble() {
        let c = course(vec![piece(Kind::Mover, [0, 0, 0], &[8, 8, 0, 0, 20, 60])]);
        let (mut r, mut w) = (Runner::new(&c), World::default());
        run(&c, &mut r, &mut w, 3.0, Drive::default());
        assert!(r.pos.z < -8.5 && r.falls == 0, "carried to {}", r.pos);
    }

    #[test]
    fn nothing_is_fast_enough_to_go_through_a_wall() {
        for speed in [20.0, 40.0, 60.0] {
            let c = course(vec![piece(Kind::Box, [0, 0, 0], &[40, 1, 80]), piece(Kind::Box, [0, 8, -20], &[40, 8, 1])]);
            let (mut r, mut w) = (Runner::new(&c), World::default());
            r.vel = Vec3::NEG_Z * speed;
            run(&c, &mut r, &mut w, 1.0, Drive::default());
            assert!(r.pos.z > -10.0, "at {speed} it reached {}", r.pos);
        }
    }

    #[test]
    fn a_run_repeats_exactly() {
        let level = &crate::campaign::all()[2].level;
        let go = || {
            let c = Course::new(level);
            let (mut r, mut w) = (Runner::new(&c), World::default());
            for i in 0..1500u32 {
                let a = (i as f32 * 0.01).sin() * PI;
                r.step(&c, &mut w, Drive { dir: Vec2::new(a.sin(), -1.0), jump: i % 90 < 5, power: false }, &mut Vec::new());
                w.advance();
            }
            (r.pos, r.vel, r.falls)
        };
        assert_eq!(go(), go());
    }

    fn floor(skin: Skin) -> Piece {
        Piece { skin, ..piece(Kind::Box, [0, 0, 0], &[80, 1, 80]) }
    }

    fn at(course: &Course, pos: [f32; 3], vel: [f32; 3]) -> Runner {
        let mut r = Runner::new(course);
        (r.pos, r.vel) = (pos.into(), vel.into());
        r.spin = Vec3::Y.cross(r.vel) / RADIUS;
        r
    }

    #[test]
    fn corkscrews_go_right_round_and_rails_carry() {
        for (kind, p) in [(Kind::Corkscrew, vec![7, 6, 40, 1]), (Kind::Corkscrew, vec![7, 6, 40, 0]), (Kind::Rails, vec![40, -8, 0]), (Kind::Rails, vec![60, 6, 10])] {
            let track = piece(kind, [0, 0, 0], &p);
            let (exit, _) = geometry::exit(&track);
            let c = course(vec![piece(Kind::Box, [0, 0, 10], &[10, 1, 20]), track, piece(Kind::Box, [exit.x, exit.y, exit.z - 20], &[20, 1, 40])]);
            let (mut r, mut w) = (at(&c, [0.0, RADIUS, 6.0], [0.0, 0.0, -24.0]), World::default());
            let mut top = 0.0f32;
            for _ in 0..HZ * 3 {
                r.step(&c, &mut w, AHEAD, &mut Vec::new());
                w.advance();
                top = top.max(r.pos.y);
                if r.pos.z < exit.z as f32 * 0.5 - 2.0 {
                    break;
                }
            }
            assert!(r.falls == 0 && r.pos.z < exit.z as f32 * 0.5 - 1.9 && (r.pos.y - exit.y as f32 * 0.5) < 2.5, "{kind:?} {p:?}: at {} after {} falls", r.pos, r.falls);
            assert!(kind != Kind::Corkscrew || top > 6.0, "over the top: {top}");
            println!("{kind:?} {p:?} leaves at {}", r.vel);
        }
    }

    #[test]
    fn gates_and_scenery_are_solid_and_the_same_every_time() {
        // Into the post of a checkpoint, and through the middle of it.
        let gate = |x: f32| {
            let c = course(vec![piece(Kind::Box, [0, 0, 0], &[40, 1, 80]), piece(Kind::Check, [0, 0, 0], &[10])]);
            let (mut r, mut w) = (at(&c, [x, RADIUS, 6.0], [0.0; 3]), World::default());
            run(&c, &mut r, &mut w, 2.0, AHEAD);
            r.pos.z
        };
        assert!(gate(0.0) < -3.0 && gate(2.62) > 0.0, "{} {}", gate(0.0), gate(2.62));
        for world in 0..5 {
            let c = Course::new(&Level { world, pieces: vec![piece(Kind::Box, [0, 0, 0], &[40, 1, 80])], ..default() });
            let (a, b) = (crate::scenery::lumps(&c), crate::scenery::lumps(&c));
            assert!(a.len() > 5, "world {world}: {}", a.len());
            assert!(a.iter().zip(&b).all(|(a, b)| a.low == b.low && a.tris.len() == b.tris.len()));
            // Dropped from above onto each of them, something holds it up.
            let mut held = 0;
            for lump in &a {
                let mid = (lump.low + lump.high) * 0.5;
                let (mut r, mut w) = (at(&c, [mid.x, lump.high.y + 1.0, mid.z], [0.0; 3]), World::default());
                let mut events = Vec::new();
                for _ in 0..HZ * 3 {
                    r.step(&c, &mut w, Drive::default(), &mut events);
                    w.advance();
                    held += (r.on_ground && r.pos.y > c.floor) as u32;
                }
            }
            assert!(held > a.len() as u32 * 20, "world {world}: {held}");
        }
    }

    #[test]
    fn marbles_differ_and_their_own_powers_come_back() {
        use crate::natures::{NATURES, Nature, PLAIN};
        let far = |nature: Nature, drive: Drive| {
            let c = course(vec![piece(Kind::Box, [0, 0, 0], &[80, 1, 80])]);
            let (mut r, mut w) = (at(&c, [0.0, RADIUS, 18.0], [0.0; 3]), World::default());
            r.nature = nature;
            run(&c, &mut r, &mut w, 1.4, drive);
            r
        };
        assert!(far(Nature { push: 1.5, ..PLAIN }, AHEAD).pos.z < far(PLAIN, AHEAD).pos.z - 1.0);
        // Every own power works, then rests, then works again.
        for nature in NATURES.iter().filter(|n| n.own.is_some()) {
            let c = course(vec![piece(Kind::Box, [0, 0, 0], &[80, 1, 80])]);
            let (mut r, mut w) = (at(&c, [0.0, RADIUS, 0.0], [0.0; 3]), World::default());
            r.nature = *nature;
            let mut used = 0;
            let press = Drive { power: true, ..default() };
            let mut events = Vec::new();
            for tick in 0..((nature.own.unwrap().1 * 1.2 + 1.0) * HZ as f32) as u32 {
                r.pos = Vec3::new(0.0, r.pos.y, 0.0);
                r.step(&c, &mut w, if tick % 20 < 10 { press } else { Drive::default() }, &mut events);
                w.advance();
            }
            used += events.iter().filter(|e| matches!(e, Event::Used(_))).count();
            assert_eq!(used, 2, "{}", nature.role);
        }
    }

    #[test]
    fn kickers_throw_and_funnels_swallow() {
        let c = course(vec![floor(Skin::Track), piece(Kind::Kicker, [0, 0, -10], &[14, 8, 45]), piece(Kind::Funnel, [100, 0, 0], &[16, 10, 3])]);
        let (mut r, mut w) = (at(&c, [0.0, RADIUS, 0.0], [0.0, 0.0, -20.0]), World::default());
        let mut top = 0.0f32;
        for _ in 0..HZ {
            r.step(&c, &mut w, Drive::default(), &mut Vec::new());
            top = top.max(r.pos.y);
        }
        assert!(top > 5.0, "flew {top} m up");
        let mut r = at(&c, [44.0, RADIUS, 0.0], [0.0, 0.0, 6.0]);
        let mut through = false;
        for _ in 0..HZ * 12 {
            r.step(&c, &mut w, Drive::default(), &mut Vec::new());
            through |= r.pos.y < -5.5 && (r.pos.x - 50.0).hypot(r.pos.z) < 2.5;
        }
        assert!(through, "down the hole, not over the side: {}", r.pos);
    }

    #[test]
    fn lifts_carry_and_trampolines_throw() {
        let c = course(vec![piece(Kind::Lift, [0, 0, 0], &[8, 8, 20, 20, 30, 0]), piece(Kind::Trampoline, [60, 0, 0], &[8, 8, 17])]);
        let (mut r, mut w) = (at(&c, [0.0, RADIUS, 0.0], [0.0; 3]), World::default());
        run(&c, &mut r, &mut w, 3.0, Drive::default());
        assert!((r.pos.y - 10.0 - RADIUS).abs() < 0.1, "at the top: {}", r.pos);
        run(&c, &mut r, &mut w, 4.5, Drive::default());
        assert!(r.pos.y < 9.0 && r.falls == 0, "and down again: {}", r.pos);
        let high = |jump| {
            let mut r = at(&c, [30.0, 3.0, 0.0], [0.0; 3]);
            let (mut top, mut w) = (0.0f32, World::default());
            for i in 0..HZ * 2 {
                r.step(&c, &mut w, Drive { jump, ..default() }, &mut Vec::new());
                top = top.max(if i > 80 { r.pos.y } else { 0.0 });
            }
            assert_eq!(r.falls, 0);
            top
        };
        assert!(high(false) > 6.0 && high(true) > high(false) * 1.3, "{} {}", high(false), high(true));
    }

    #[test]
    fn doors_want_their_key_and_glass_wants_speed() {
        let door = piece(Kind::Door, [0, 0, -16], &[80, 12, 3]);
        let c = course(vec![floor(Skin::Track), door]);
        let (mut r, mut w) = (Runner::new(&c), World::default());
        run(&c, &mut r, &mut w, 3.0, AHEAD);
        assert!(r.pos.z > -8.0, "shut: {}", r.pos);
        let c = course(vec![floor(Skin::Track), door, piece(Kind::Key, [0, 0, -6], &[3])]);
        let (mut r, mut w) = (Runner::new(&c), World::default());
        let events = run(&c, &mut r, &mut w, 2.2, AHEAD);
        assert!(events.contains(&Event::Key(3)) && events.iter().any(|e| matches!(e, Event::Door(_))) && r.pos.z < -9.0, "{} {events:?}", r.pos);
        let c = course(vec![floor(Skin::Track), piece(Kind::Smash, [0, 0, -10], &[80, 12, 18, 0])]);
        for (speed, breaks) in [(10.0, false), (24.0, true)] {
            let (mut r, mut w) = (at(&c, [0.0, RADIUS, 0.0], [0.0, 0.0, -speed]), World::default());
            let events = run(&c, &mut r, &mut w, 0.6, Drive::default());
            assert_eq!(events.iter().any(|e| matches!(e, Event::Smash(_))), breaks, "{speed}");
            assert_eq!(r.pos.z < -6.0, breaks, "{speed}: {}", r.pos);
        }
    }

    #[test]
    fn machines_push_carry_and_cut() {
        // A log turning to the right rolls a marble off to the right; end on, it is a treadmill.
        let c = course(vec![piece(Kind::Roller, [0, 0, 0], &[4, 40, 8, 0])]);
        let (mut r, mut w) = (at(&c, [0.0, RADIUS, 0.0], [0.0; 3]), World::default());
        run(&c, &mut r, &mut w, 0.5, Drive::default());
        assert!(r.pos.x > 0.3, "{}", r.pos);
        let c = course(vec![piece(Kind::Roller, [0, 0, 0], &[4, 40, 8, 1])]);
        let (mut r, mut w) = (at(&c, [0.0, RADIUS, 0.0], [0.0; 3]), World::default());
        run(&c, &mut r, &mut w, 0.5, Drive::default());
        assert!(r.pos.z < -0.3, "{}", r.pos);
        // Riders stay on.
        for (kind, start) in [(Kind::Carousel, [0.0, RADIUS, 7.0]), (Kind::Piano, [0.0, RADIUS, -1.2])] {
            let c = course(vec![piece(kind, [0, 0, 0], &[])]);
            let (mut r, mut w) = (at(&c, start, [0.0; 3]), World::default());
            run(&c, &mut r, &mut w, 2.0, Drive::default());
            assert!(r.falls == 0 && r.pos.y > 0.0, "{kind:?}: {}", r.pos);
            assert!(r.pos.distance(start.into()) > 0.5, "{kind:?} moved it: {}", r.pos);
        }
        for (kind, p) in [(Kind::Flipper, vec![8, 8, 10, 0]), (Kind::Swing, vec![7, 7, 16, 60, 30, 0, 0])] {
            let c = course(vec![piece(kind, [0, 0, 0], &p)]);
            let (mut r, mut w) = (at(&c, [0.5, RADIUS, 0.0], [0.0; 3]), World::default());
            run(&c, &mut r, &mut w, 4.0, Drive::default());
            assert!(r.pos.is_finite());
        }
        let c = course(vec![floor(Skin::Track), piece(Kind::Pusher, [0, 0, 6], &[8, 5, 14, 20, 0])]);
        let (mut r, mut w) = (Runner::new(&c), World::default());
        run(&c, &mut r, &mut w, 1.5, Drive::default());
        assert!(r.pos.z < -4.0, "punched: {}", r.pos);
        let c = course(vec![floor(Skin::Track), piece(Kind::Saw, [0, 0, 0], &[2, 20, 20, 0])]);
        let (mut r, mut w) = (Runner::new(&c), World::default());
        assert!(run(&c, &mut r, &mut w, 2.0, Drive::default()).contains(&Event::Zapped));
    }

    #[test]
    fn honey_climbs_walls_and_sand_drags() {
        for (skin, power) in [(Skin::Honey, false), (Skin::Track, false), (Skin::Track, true)] {
            let mut wall = piece(Kind::Box, [0, 30, -14], &[80, 32, 2]);
            wall.skin = skin;
            let c = course(vec![floor(Skin::Track), wall]);
            let (mut r, mut w) = (Runner::new(&c), World::default());
            r.power = power.then_some(Power::Climb);
            r.step(&c, &mut w, Drive { power, ..AHEAD }, &mut Vec::new());
            run(&c, &mut r, &mut w, 3.0, AHEAD);
            assert_eq!(r.pos.y > 3.0, skin == Skin::Honey || power, "{skin:?} {power}: {}", r.pos);
        }
        let far = |skin| {
            let c = course(vec![floor(skin)]);
            let (mut r, mut w) = (Runner::new(&c), World::default());
            run(&c, &mut r, &mut w, 1.4, AHEAD);
            -r.pos.z
        };
        assert!(far(Skin::Sand) < far(Skin::Track) * 0.8, "{} {}", far(Skin::Sand), far(Skin::Track));
    }

    #[test]
    fn powers_do_what_they_say() {
        let glass = piece(Kind::Smash, [0, 16, 0], &[20, 20, 40, 1]);
        let c = course(vec![floor(Skin::Track), glass, piece(Kind::Gate, [0, 0, -12], &[80, 10, 1])]);
        let using = |power, from: [f32; 3], seconds| {
            let (mut r, mut w) = (at(&c, from, [0.0; 3]), World::default());
            r.power = Some(power);
            let mut events = Vec::new();
            r.step(&c, &mut w, Drive { power: true, ..AHEAD }, &mut events);
            events.extend(run(&c, &mut r, &mut w, seconds, Drive::default()));
            (r, events)
        };
        let (r, _) = using(Power::Blink, [0.0, RADIUS, 12.0], 0.0);
        assert!((r.pos.z - 3.0).abs() < 0.2, "nine metres on: {}", r.pos);
        let (r, _) = using(Power::Blink, [0.0, RADIUS, -3.0], 0.1);
        assert!(r.pos.z > -6.0, "never through a gate: {}", r.pos);
        let (r, events) = using(Power::Stomp, [0.0, 12.0, 0.0], 0.6);
        assert!(events.contains(&Event::Stomp) && events.iter().any(|e| matches!(e, Event::Smash(_))) && r.pos.y < 8.0, "{} {events:?}", r.pos);
        let (r, _) = using(Power::Jet, [15.0, RADIUS, 12.0], 1.2);
        assert!(r.pos.y > 8.0, "{}", r.pos);
    }
}
