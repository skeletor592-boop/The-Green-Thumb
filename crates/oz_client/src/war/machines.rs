//! What vehicles and mounted guns look like, piece by piece.
//!
//! A vehicle is a list of [`Piece`]s: the hull and what is bolted to it, and everything that
//! moves on its own - wheels, track links, turret, gun, the barrel that slides in it, hatches,
//! lamps, aerials. `war::move_parts` moves them. Everything is laid out in the space of what it is
//! mounted on; for the hull that is the middle of its foot, ahead being -Z.

use bevy::math::{Quat, Vec2, Vec3};
use oz_core::model::{BlockModel, Paint, Shape};
use oz_sim::war::vehicle::Kind;
use std::f32::consts::{PI, TAU};

/// What a piece is mounted on, and so moves with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mount {
    Hull,
    Turret,
    /// What rises and falls with the big gun.
    Gun,
    /// The same for the gun on a tank's roof.
    Roof,
}

/// How a piece moves on its mount.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Role {
    Fixed,
    Turret,
    Gun,
    Roof,
    /// Slides back by this much of the recoil.
    Barrel(f32),
    /// Rolls as the ground goes by; `steer` of the lock turns it; `sprung`: it rides up and down.
    Wheel { radius: f32, steer: f32, sprung: bool },
    /// Track links sliding along (this far for one link) or round an end (this much).
    Run(Vec3),
    Arc(f32),
    /// The driver's steering wheel (its axis is its own Y).
    Steering,
    /// Swings by `open` radians about its own X as somebody gets in or out of `seats` (a bit each).
    Hatch { open: f32, seats: u8 },
    /// Tips over about one of its long edges, `wide` out from the middle, away from whoever gets
    /// into this seat.
    Canopy { wide: f32, open: f32, seat: usize },
    /// Swings down on this side for whoever climbs in there.
    Ladder { side: f32, seat: usize },
    /// Whips about as the vehicle moves.
    Aerial,
    /// On while someone drives, or while they brake.
    HeadLamp,
    /// On and off while the engine runs.
    Beacon,
    /// Goes round at `rate` radians a second with the engine up: about Y, or a tail's about X.
    Rotor { rate: f32, tail: bool },
    /// A jet's nozzle: down to hang on, back to fly.
    Nozzle,
    /// A leg that folds up by this much once it is flying.
    Leg(f32),
    /// Follows the stick.
    Flap { roll: f32, pitch: f32 },
    /// Fire behind it, at full power.
    Flame,
    BrakeLamp,
}

pub struct Piece {
    pub role: Role,
    pub on: Mount,
    pub at: Vec3,
    pub rot: Quat,
    pub model: BlockModel,
}

/// Turns a model about its middle.
pub(super) fn turn(m: &mut BlockModel, by: Quat) {
    m.parts.iter_mut().for_each(|p| (p.pos, p.rot) = (by * p.pos, by * p.rot));
    m.hulls.iter_mut().for_each(|h| h.points.iter_mut().for_each(|p| *p = by * *p));
}

/// Shifts a model, so that what was at `by` is in the middle.
pub(super) fn from(mut m: BlockModel, by: Vec3) -> BlockModel {
    m.parts.iter_mut().for_each(|p| p.pos -= by);
    m.hulls.iter_mut().for_each(|h| h.points.iter_mut().for_each(|p| *p -= by));
    m
}

pub(super) fn piece(role: Role, on: Mount, at: [f32; 3], model: BlockModel) -> Piece {
    Piece { role, on, at: at.into(), rot: Quat::IDENTITY, model }
}

/// The side's colour, for bands and roundels; and the coat its vehicles wear.
pub(super) fn mark(team: u8) -> Paint {
    crate::avatar::team_paint(team)
}

pub(super) fn coat(team: u8) -> Paint {
    if team == 1 { Paint::ArmourSand } else { Paint::Armour }
}

/// Everything of one vehicle.
pub fn pieces(kind: Kind, team: u8) -> Vec<Piece> {
    match kind {
        Kind::Jeep => jeep(team),
        Kind::Tank => tank(team),
        Kind::Carrier => carrier(team),
        Kind::Nest => nest(),
        Kind::FieldGun => field_gun(team),
        Kind::Scout => super::aircraft::scout(team),
        Kind::Gunship => super::aircraft::gunship(team),
        Kind::Transport => super::aircraft::transport(team),
        Kind::Jet => super::aircraft::jet(team),
    }
}

/// Burnt out: the same shapes in soot and rust, tyres gone to the rims.
pub fn charred(mut model: BlockModel) -> BlockModel {
    let paint = |p: Paint| if matches!(p, Paint::Rubber | Paint::Glass) { Paint::Polymer } else { Paint::Burnt };
    for part in &mut model.parts {
        part.paint = paint(part.paint);
    }
    for hull in &mut model.hulls {
        hull.paint = paint(hull.paint);
    }
    model
}

// ---------------------------------------------------------------------------------------------
// Shapes.

/// Ways to lay parts down that a vehicle needs over and over.
pub(super) trait Shop: Sized {
    /// A round bar from `a` to `b`.
    fn tube(self, paint: Paint, a: [f32; 3], b: [f32; 3], wide: f32) -> Self;
    /// A round bar along X, Z.
    fn axle(self, paint: Paint, at: [f32; 3], long: f32, wide: f32) -> Self;
    fn bore(self, paint: Paint, at: [f32; 3], long: f32, wide: f32) -> Self;
    /// A side view (`[y, z]` corners, convex) given width from `x0` to `x1`.
    fn slab(self, paint: Paint, x0: f32, x1: f32, side: &[[f32; 2]]) -> Self;
    /// A solid through these points and their mirror images across X = 0.
    fn shell(self, paint: Paint, points: &[[f32; 3]]) -> Self;
    /// A round of revolution about X with its edges taken off: a tyre, a road wheel.
    fn tyre(self, paint: Paint, at: [f32; 3], radius: f32, wide: f32, soft: f32) -> Self;
    /// A box turned by degrees about X, then Y, then Z.
    fn slant(self, paint: Paint, at: [f32; 3], size: [f32; 3], turned: [f32; 3]) -> Self;
    /// Figures painted on a flat side: `right` and `up` lie in it.
    fn figures(self, text: &str, at: Vec3, right: Vec3, up: Vec3, tall: f32) -> Self;
    /// A disc in the side's colour with a pale rim.
    fn roundel(self, team: u8, at: Vec3, out: Vec3, wide: f32) -> Self;
    /// A row of small bolts from `a` to `b`.
    fn bolts(self, a: [f32; 3], b: [f32; 3], n: usize) -> Self;
    /// A fuel can standing at `at` (its middle), its broad sides facing ±X.
    fn jerrycan(self, paint: Paint, at: [f32; 3]) -> Self;
    /// A rolled tarpaulin with straps, along X or Z.
    fn roll(self, at: [f32; 3], long: f32, wide: f32, along_x: bool) -> Self;
}

impl Shop for BlockModel {
    fn tube(mut self, paint: Paint, a: [f32; 3], b: [f32; 3], wide: f32) -> Self {
        let (a, b) = (Vec3::from(a), Vec3::from(b));
        let span = b - a;
        self = self.part(Shape::Cylinder, paint, ((a + b) * 0.5).to_array(), [wide, span.length(), wide]);
        self.parts.last_mut().expect("just added").rot = Quat::from_rotation_arc(Vec3::Y, span.normalize_or(Vec3::Y));
        self
    }

    fn axle(self, paint: Paint, at: [f32; 3], long: f32, wide: f32) -> Self {
        self.cylinder(paint, at, [wide, long, wide]).rotated([0.0, 0.0, 90.0])
    }

    fn bore(self, paint: Paint, at: [f32; 3], long: f32, wide: f32) -> Self {
        self.cylinder(paint, at, [wide, long, wide]).rotated([90.0, 0.0, 0.0])
    }

    fn slab(self, paint: Paint, x0: f32, x1: f32, side: &[[f32; 2]]) -> Self {
        let points: Vec<[f32; 3]> = side.iter().flat_map(|[y, z]| [[x0, *y, *z], [x1, *y, *z]]).collect();
        self.hull_points(paint, &points)
    }

    fn shell(self, paint: Paint, points: &[[f32; 3]]) -> Self {
        let both: Vec<[f32; 3]> = points.iter().flat_map(|[x, y, z]| [[*x, *y, *z], [-x, *y, *z]]).collect();
        self.hull_points(paint, &both)
    }

    fn tyre(self, paint: Paint, at: [f32; 3], radius: f32, wide: f32, soft: f32) -> Self {
        let n = 18;
        let points: Vec<[f32; 3]> = (0..n)
            .flat_map(|k| {
                let (s, c) = (k as f32 / n as f32 * TAU).sin_cos();
                [(-0.5, radius - soft), (-0.5 + soft / wide, radius), (0.5 - soft / wide, radius), (0.5, radius - soft)].map(|(x, r)| [at[0] + x * wide, at[1] + s * r, at[2] + c * r])
            })
            .collect();
        self.hull_points(paint, &points)
    }

    fn slant(self, paint: Paint, at: [f32; 3], size: [f32; 3], turned: [f32; 3]) -> Self {
        self.cube(paint, at, size).rotated(turned)
    }

    fn figures(mut self, text: &str, at: Vec3, right: Vec3, up: Vec3, tall: f32) -> Self {
        // Seven strokes: top, upper left and right, middle, lower left and right, bottom.
        const STROKES: [u8; 10] = [0b1110111, 0b0100100, 0b1011101, 0b1101101, 0b0101110, 0b1101011, 0b1111011, 0b0100101, 0b1111111, 0b1101111];
        let (right, up) = (right.normalize(), up.normalize());
        let rot = Quat::from_mat3(&bevy::math::Mat3::from_cols(right, up, right.cross(up)));
        let (w, line) = (tall * 0.5, tall * 0.15);
        let n = text.len() as f32;
        for (i, digit) in text.bytes().filter_map(|b| b.is_ascii_digit().then_some(usize::from(b - b'0'))).enumerate() {
            let middle = (i as f32 - (n - 1.0) * 0.5) * w * 1.5;
            let half = tall * 0.5 - line * 0.5;
            let side = w * 0.5 - line * 0.5;
            let bars = [(0.0, half, true), (-side, half * 0.5, false), (side, half * 0.5, false), (0.0, 0.0, true), (-side, -half * 0.5, false), (side, -half * 0.5, false), (0.0, -half, true)];
            for (k, (x, y, flat)) in bars.into_iter().enumerate() {
                if STROKES[digit] >> k & 1 == 1 {
                    let size = if flat { [w, line, 0.012] } else { [line, half + line, 0.012] };
                    self = self.cube(Paint::Cream, (at + right * (middle + x) + up * y).to_array(), size);
                    self.parts.last_mut().expect("just added").rot = rot;
                }
            }
        }
        self
    }

    fn roundel(mut self, team: u8, at: Vec3, out: Vec3, wide: f32) -> Self {
        let rot = Quat::from_rotation_arc(Vec3::Y, out.normalize());
        for (paint, size, lift) in [(Paint::Cream, wide, 0.012), (mark(team), wide * 0.78, 0.018)] {
            self = self.cylinder(paint, at.to_array(), [size, lift, size]);
            self.parts.last_mut().expect("just added").rot = rot;
        }
        self
    }

    fn bolts(mut self, a: [f32; 3], b: [f32; 3], n: usize) -> Self {
        let (a, b) = (Vec3::from(a), Vec3::from(b));
        for k in 0..n {
            self = self.cube(Paint::Iron, a.lerp(b, k as f32 / (n - 1).max(1) as f32).to_array(), [0.03, 0.03, 0.03]);
        }
        self
    }

    fn jerrycan(self, paint: Paint, [x, y, z]: [f32; 3]) -> Self {
        self.cube(paint, [x, y, z], [0.15, 0.4, 0.32])
            .slant(paint, [x, y, z], [0.165, 0.36, 0.045], [36.0, 0.0, 0.0])
            .slant(paint, [x, y, z], [0.165, 0.36, 0.045], [-36.0, 0.0, 0.0])
            .cube(paint, [x, y + 0.24, z + 0.03], [0.05, 0.035, 0.2])
            .cube(paint, [x, y + 0.22, z + 0.11], [0.05, 0.05, 0.03])
            .cylinder(Paint::Dark, [x, y + 0.22, z - 0.11], [0.07, 0.06, 0.07])
            .cube(Paint::Rubber, [x, y + 0.05, z], [0.18, 0.035, 0.34])
    }

    fn roll(mut self, at: [f32; 3], long: f32, wide: f32, along_x: bool) -> Self {
        self = if along_x { self.axle(Paint::Canvas, at, long, wide) } else { self.bore(Paint::Canvas, at, long, wide) };
        for k in [-0.3, 0.3] {
            let spot = if along_x { [at[0] + k * long, at[1], at[2]] } else { [at[0], at[1], at[2] + k * long] };
            self = if along_x { self.axle(Paint::Walnut, spot, 0.05, wide * 1.07) } else { self.bore(Paint::Walnut, spot, 0.05, wide * 1.07) };
        }
        self
    }
}

/// An aerial on its spring, standing at the origin.
pub(super) fn aerial(tall: f32) -> BlockModel {
    BlockModel::new()
        .cylinder(Paint::Rubber, [0.0, 0.05, 0.0], [0.07, 0.1, 0.07])
        .cylinder(Paint::Iron, [0.0, 0.15, 0.0], [0.045, 0.12, 0.045])
        .cylinder(Paint::Polymer, [0.0, 0.2 + tall * 0.3, 0.0], [0.022, tall * 0.6, 0.022])
        .cylinder(Paint::Polymer, [0.0, 0.2 + tall * 0.78, 0.0], [0.014, tall * 0.44, 0.014])
}

/// A road wheel on its axle: a tyre with blocks of tread, a dished rim, hub and nuts on the
/// outside (`right`: that is +X).
fn wheel(radius: f32, wide: f32, coat: Paint, right: bool) -> BlockModel {
    let out = if right { 1.0 } else { -1.0 };
    let mut m = BlockModel::new().tyre(Paint::Rubber, [0.0; 3], radius - 0.018, wide, radius * 0.13);
    let blocks = (radius * 44.0) as usize;
    for k in 0..blocks {
        let a = k as f32 / blocks as f32 * TAU;
        let side = if k % 2 == 0 { 0.2 } else { -0.2 };
        m = m.slant(Paint::Rubber, [side * wide, a.sin() * (radius - 0.018), a.cos() * (radius - 0.018)], [wide * 0.5, 0.036, radius * 0.115], [90.0 - a.to_degrees(), 0.0, 0.0]);
    }
    // The rim's lip, the dark dish in it, the disc, the hub.
    let face = out * wide * 0.5;
    m = m
        .axle(coat, [face - out * 0.02, 0.0, 0.0], 0.05, radius * 1.24)
        .axle(Paint::Polymer, [face - out * 0.012, 0.0, 0.0], 0.05, radius * 1.06)
        .axle(coat, [face - out * 0.004, 0.0, 0.0], 0.05, radius * 0.84)
        .axle(coat, [face + out * 0.03, 0.0, 0.0], 0.06, radius * 0.36)
        .axle(Paint::Iron, [face + out * 0.065, 0.0, 0.0], 0.03, radius * 0.2)
        .axle(Paint::Polymer, [-face + out * 0.02, 0.0, 0.0], 0.05, radius * 1.1);
    for k in 0..6 {
        let a = k as f32 / 6.0 * TAU;
        m = m
            .axle(Paint::Iron, [face + out * 0.03, a.sin() * radius * 0.27, a.cos() * radius * 0.27], 0.035, 0.045)
            .axle(Paint::Polymer, [face + out * 0.024, (a + 0.5).sin() * radius * 0.36, (a + 0.5).cos() * radius * 0.36], 0.008, radius * 0.11);
    }
    m
}

// ---------------------------------------------------------------------------------------------
// The jeep.

fn jeep(team: u8) -> Vec<Piece> {
    let (body, dark, steel) = (coat(team), Paint::Polymer, Paint::Gunmetal);
    let mut m = BlockModel::new()
        // Frame, sump, gearbox and shafts.
        .cube(dark, [0.4, 0.4, 0.0], [0.09, 0.12, 3.5])
        .cube(dark, [-0.4, 0.4, 0.0], [0.09, 0.12, 3.5])
        .cube(steel, [0.0, 0.42, -1.0], [0.4, 0.22, 0.7])
        .bore(steel, [0.0, 0.4, 0.3], 1.9, 0.09)
        .axle(steel, [0.0, 0.39, -1.28], 1.5, 0.11)
        .axle(steel, [0.0, 0.39, 1.28], 1.5, 0.11)
        .part(Shape::Shard, steel, [0.12, 0.39, -1.28], [0.17, 0.17, 0.17])
        .part(Shape::Shard, steel, [0.0, 0.39, 1.28], [0.17, 0.17, 0.17])
        .tube(Paint::Rust, [0.52, 0.42, -0.5], [0.52, 0.42, 1.2], 0.06)
        .bore(Paint::Rust, [0.52, 0.42, 0.5], 0.6, 0.14)
        .tube(Paint::Rust, [0.52, 0.42, 1.2], [0.58, 0.44, 1.98], 0.06)
        // The tub: floor with ribs, sides cut low where you climb in, tail.
        .cube(body, [0.0, 0.52, 0.55], [1.46, 0.07, 2.7])
        .slab(body, 0.7, 0.76, &[[0.5, -0.72], [0.66, -0.72], [0.68, 0.18], [0.5, 0.18]])
        .slab(body, -0.76, -0.7, &[[0.5, -0.72], [0.66, -0.72], [0.68, 0.18], [0.5, 0.18]])
        .slab(body, 0.7, 0.76, &[[0.5, 0.16], [0.68, 0.16], [0.99, 0.42], [1.0, 1.92], [0.5, 1.92]])
        .slab(body, -0.76, -0.7, &[[0.5, 0.16], [0.68, 0.16], [0.99, 0.42], [1.0, 1.92], [0.5, 1.92]])
        .cube(body, [0.0, 0.75, 1.9], [1.5, 0.5, 0.06])
        .cube(body, [0.73, 1.005, 1.18], [0.11, 0.035, 1.5])
        .cube(body, [-0.73, 1.005, 1.18], [0.11, 0.035, 1.5])
        // Cowl and dashboard.
        .slab(body, -0.76, 0.76, &[[0.5, -0.78], [1.03, -0.78], [1.03, -0.62], [0.5, -0.68]])
        .slab(dark, -0.68, 0.68, &[[0.84, -0.6], [1.03, -0.62], [1.0, -0.52], [0.86, -0.5]])
        // Bonnet: narrower and lower in front, with a seam down the middle and louvres.
        .shell(body, &[[0.42, 0.56, -1.84], [0.42, 0.94, -1.84], [0.38, 0.99, -1.8], [0.55, 0.56, -0.78], [0.55, 0.99, -0.78], [0.49, 1.05, -0.78]])
        .slant(dark, [0.0, 1.021, -1.29], [0.018, 0.02, 1.02], [3.3, 0.0, 0.0])
        // The grille: seven slots between two big lamps, behind a brush guard.
        .slab(body, -0.6, 0.6, &[[0.5, -1.9], [0.93, -1.9], [0.97, -1.84], [0.5, -1.84]])
        .cube(dark, [0.0, 0.44, -1.94], [1.72, 0.17, 0.11])
        .slant(dark, [0.9, 0.46, -1.87], [0.22, 0.17, 0.1], [0.0, -32.0, 0.0])
        .slant(dark, [-0.9, 0.46, -1.87], [0.22, 0.17, 0.1], [0.0, 32.0, 0.0])
        .tube(dark, [0.3, 0.5, -1.97], [0.3, 0.92, -1.95], 0.035)
        .tube(dark, [-0.3, 0.5, -1.97], [-0.3, 0.92, -1.95], 0.035)
        .tube(dark, [-0.62, 0.9, -1.95], [0.62, 0.9, -1.95], 0.035)
        // A winch and its hook.
        .axle(Paint::Iron, [0.0, 0.57, -1.98], 0.34, 0.13)
        .axle(Paint::Oak, [0.0, 0.57, -1.98], 0.26, 0.15)
        .cube(steel, [0.2, 0.57, -1.98], [0.06, 0.17, 0.16])
        .cube(steel, [-0.2, 0.57, -1.98], [0.06, 0.17, 0.16])
        .tube(Paint::Mustard, [0.05, 0.54, -2.04], [0.05, 0.44, -2.03], 0.04)
        // Windscreen frame with its struts, wipers parked.
        .tube(dark, [0.7, 1.03, -0.72], [0.67, 1.52, -0.5], 0.05)
        .tube(dark, [-0.7, 1.03, -0.72], [-0.67, 1.52, -0.5], 0.05)
        .tube(dark, [-0.67, 1.52, -0.5], [0.67, 1.52, -0.5], 0.05)
        .tube(dark, [0.0, 1.04, -0.72], [0.0, 1.52, -0.5], 0.035)
        .tube(dark, [-0.7, 1.05, -0.71], [0.7, 1.05, -0.71], 0.04)
        .tube(dark, [0.69, 1.32, -0.59], [0.72, 1.0, -0.32], 0.03)
        .tube(dark, [-0.69, 1.32, -0.59], [-0.72, 1.0, -0.32], 0.03)
        .tube(Paint::Iron, [0.36, 1.08, -0.73], [0.6, 1.2, -0.68], 0.014)
        .tube(Paint::Iron, [-0.36, 1.08, -0.73], [-0.12, 1.2, -0.68], 0.014)
        // Mirrors.
        .tube(dark, [0.76, 1.0, -0.66], [0.93, 1.16, -0.6], 0.022)
        .tube(dark, [-0.76, 1.0, -0.66], [-0.93, 1.16, -0.6], 0.022)
        .cube(dark, [0.93, 1.2, -0.59], [0.16, 0.1, 0.03])
        .cube(dark, [-0.93, 1.2, -0.59], [0.16, 0.1, 0.03])
        .cube(Paint::Haze, [0.93, 1.2, -0.572], [0.13, 0.075, 0.01])
        .cube(Paint::Haze, [-0.93, 1.2, -0.572], [0.13, 0.075, 0.01])
        // Between the seats: levers, a radio.
        .tube(steel, [0.0, 0.55, -0.3], [-0.05, 0.86, -0.22], 0.025)
        .part(Shape::Shard, Paint::Polymer, [-0.05, 0.88, -0.22], [0.035, 0.035, 0.035])
        .tube(steel, [0.08, 0.55, -0.24], [0.08, 0.78, -0.12], 0.022)
        .cube(Paint::Olive, [0.0, 0.67, 0.12], [0.2, 0.24, 0.34])
        .cube(Paint::Glow, [0.05, 0.74, -0.052], [0.04, 0.025, 0.01])
        .cylinder(Paint::Polymer, [-0.05, 0.8, 0.02], [0.05, 0.03, 0.05])
        // The gun's post: a foot plate, three braces and the ring it swings on.
        .cube(steel, [0.0, 0.565, 0.95], [0.5, 0.03, 0.5])
        .cylinder(steel, [0.0, 1.24, 0.95], [0.11, 1.36, 0.11])
        .tube(steel, [0.0, 1.05, 0.95], [0.3, 0.57, 0.72], 0.05)
        .tube(steel, [0.0, 1.05, 0.95], [-0.3, 0.57, 0.72], 0.05)
        .tube(steel, [0.0, 1.05, 0.95], [0.0, 0.57, 1.32], 0.05)
        .cylinder(Paint::Iron, [0.0, 1.9, 0.95], [0.2, 0.09, 0.2])
        // A bar over the seats' backs.
        .tube(dark, [0.69, 0.98, 0.44], [0.64, 1.46, 0.44], 0.055)
        .tube(dark, [-0.69, 0.98, 0.44], [-0.64, 1.46, 0.44], 0.055)
        .tube(dark, [-0.65, 1.46, 0.44], [0.65, 1.46, 0.44], 0.055)
        // Ammunition along the sides of the bed.
        .cube(Paint::Olive, [0.56, 0.67, 1.45], [0.2, 0.22, 0.42])
        .cube(Paint::Mustard, [0.56, 0.72, 1.45], [0.205, 0.035, 0.2])
        .cube(Paint::Olive, [-0.56, 0.67, 1.5], [0.2, 0.22, 0.42])
        .cube(Paint::Mustard, [-0.56, 0.72, 1.5], [0.205, 0.035, 0.2])
        .cube(Paint::Olive, [-0.56, 0.88, 1.46], [0.18, 0.19, 0.36])
        .cube(Paint::Canvas, [0.54, 0.86, 1.4], [0.26, 0.17, 0.4])
        // On the tail: a spare wheel, a can in its rack, tow hook, plate.
        .cube(dark, [0.45, 0.62, 2.0], [0.24, 0.04, 0.2])
        .cube(dark, [0.45, 0.84, 2.08], [0.24, 0.04, 0.03])
        .cube(dark, [0.0, 0.44, 1.97], [1.5, 0.14, 0.1])
        .tube(steel, [0.0, 0.44, 2.0], [0.0, 0.44, 2.1], 0.09)
        .cube(Paint::Cream, [-0.62, 0.62, 1.94], [0.22, 0.09, 0.012])
        // Tools strapped to the side.
        .tube(Paint::Oak, [-0.79, 0.62, 0.42], [-0.79, 0.74, 1.62], 0.04)
        .cube(steel, [-0.79, 0.755, 1.76], [0.025, 0.2, 0.26])
        .tube(Paint::Oak, [0.79, 0.62, 1.7], [0.79, 0.7, 0.75], 0.035)
        .cube(Paint::Iron, [0.79, 0.68, 0.66], [0.04, 0.24, 0.1])
        .cube(Paint::Walnut, [-0.79, 0.69, 0.9], [0.05, 0.12, 0.04])
        .cube(Paint::Walnut, [0.79, 0.67, 1.2], [0.05, 0.12, 0.04])
        .roll([0.55, 0.96, -1.28], 0.8, 0.2, false)
        // Whose it is.
        .slant(mark(team), [0.0, 1.034, -1.02], [0.9, 0.012, 0.16], [3.3, 0.0, 0.0])
        .cube(mark(team), [0.0, 0.45, -2.0], [0.34, 0.12, 0.012])
        .roundel(team, Vec3::new(0.765, 0.83, 1.02), Vec3::X, 0.26)
        .roundel(team, Vec3::new(-0.765, 0.85, 1.3), Vec3::NEG_X, 0.2)
        .figures("41", Vec3::new(0.77, 0.84, 1.55), Vec3::NEG_Z, Vec3::Y, 0.17)
        .figures("41", Vec3::new(-0.765, 0.88, 0.75), Vec3::Z, Vec3::Y, 0.14);
    for k in 0..7 {
        m = m.cube(Paint::Polymer, [(k as f32 - 3.0) * 0.085, 0.74, -1.905], [0.042, 0.3, 0.02]);
    }
    for k in 0..3 {
        m = m.bore(Paint::Cream, [-0.52 + k as f32 * 0.13, 0.95, -0.508], 0.012, 0.085).cube(Paint::Coral, [-0.52 + k as f32 * 0.13, 0.955, -0.5], [0.008, 0.03, 0.006]);
    }
    for k in 0..5 {
        m = m.cube(body, [0.0, 0.565, 0.55 + k as f32 * 0.28], [1.34, 0.02, 0.06]);
    }
    for s in [-1.0f32, 1.0] {
        for k in 0..4 {
            m = m.slant(Paint::Polymer, [s * 0.5, 0.8, -1.5 + k as f32 * 0.15], [0.06, 0.16, 0.025], [14.0, s * 5.0, 0.0]);
        }
        // Lamps with their rims, blackout lamp, bonnet catch, step.
        m = m
            .bore(dark, [s * 0.46, 0.77, -1.9], 0.05, 0.2)
            .bore(Paint::Glass, [s * 0.46, 0.77, -1.915], 0.04, 0.165)
            .cube(Paint::Iron, [s * 0.5, 0.97, -1.7], [0.03, 0.08, 0.05])
            .tube(dark, [s * 0.8, 0.44, -0.5], [s * 0.8, 0.44, 0.3], 0.05)
            .cube(Paint::Rose, [s * 0.66, 0.84, 1.94], [0.12, 0.08, 0.03])
            .cube(Paint::Ochre, [s * 0.66, 0.76, 1.94], [0.12, 0.05, 0.03]);
        // A wing over each front wheel, folded down at both ends; mudguards behind.
        let (inner, outer) = (s * 0.5, s * 0.99);
        m = m
            .slab(body, inner, outer, &[[0.86, -1.66], [0.9, -1.64], [0.9, -0.84], [0.86, -0.84]])
            .slab(body, inner, outer, &[[0.68, -1.9], [0.72, -1.92], [0.9, -1.64], [0.86, -1.63]])
            .slab(body, inner, outer, &[[0.86, -0.86], [0.9, -0.84], [0.56, -0.66], [0.55, -0.7]])
            .cube(body, [s * 0.87, 0.9, 1.28], [0.24, 0.035, 0.86])
            .slant(body, [s * 0.87, 0.82, 1.76], [0.24, 0.2, 0.03], [-24.0, 0.0, 0.0])
            .slant(body, [s * 0.87, 0.83, 0.8], [0.24, 0.18, 0.03], [24.0, 0.0, 0.0])
            .slant(Paint::Rubber, [s * 0.87, 0.55, 1.86], [0.24, 0.34, 0.02], [-6.0, 0.0, 0.0]);
        // Springs over the axles.
        for z in [-1.28, 1.28] {
            m = m.cube(dark, [s * 0.52, 0.47, z], [0.07, 0.05, 0.8]).cube(dark, [s * 0.52, 0.51, z], [0.07, 0.03, 0.5]).tube(steel, [s * 0.6, 0.4, z + 0.06], [s * 0.56, 0.78, z + 0.06], 0.06);
        }
        // Seats: a tube frame, a cushion, a back.
        let x = s * 0.4;
        m = m
            .cube(dark, [x, 0.6, 0.05], [0.44, 0.1, 0.4])
            .slab(Paint::Canvas, x - 0.24, x + 0.24, &[[0.65, -0.2], [0.76, -0.2], [0.8, -0.14], [0.75, 0.24], [0.65, 0.24]])
            .slab(Paint::Canvas, x - 0.23, x + 0.23, &[[0.76, 0.2], [1.24, 0.3], [1.24, 0.37], [0.76, 0.3]])
            .tube(dark, [x - 0.24, 0.62, 0.26], [x - 0.24, 1.26, 0.38], 0.03)
            .tube(dark, [x + 0.24, 0.62, 0.26], [x + 0.24, 1.26, 0.38], 0.03)
            .tube(dark, [x - 0.24, 1.26, 0.38], [x + 0.24, 1.26, 0.38], 0.03);
    }
    m = m.jerrycan(Paint::Olive, [0.45, 0.84, 1.98]);
    let mut out = vec![piece(Role::Fixed, Mount::Hull, [0.0; 3], m)];
    // The spare is a wheel like the rest, face out.
    let mut spare = piece(Role::Fixed, Mount::Hull, [-0.08, 0.86, 2.03], wheel(0.36, 0.19, body, true));
    spare.rot = Quat::from_rotation_y(-PI / 2.0);
    out.push(spare);
    for (x, z) in [(-0.84, -1.28), (0.84, -1.28), (-0.84, 1.28), (0.84, 1.28)] {
        out.push(piece(Role::Wheel { radius: 0.39, steer: if z < 0.0 { 1.0 } else { 0.0 }, sprung: true }, Mount::Hull, [x, 0.39, z], wheel(0.39, 0.27, body, x > 0.0)));
    }
    let mut hands = BlockModel::new().cylinder(Paint::Polymer, [0.0, 0.0, 0.0], [0.09, 0.05, 0.09]).cylinder(dark, [0.0, -0.16, 0.0], [0.045, 0.3, 0.045]);
    for k in 0..14 {
        let (a, b) = (k as f32 / 14.0 * TAU, (k + 1) as f32 / 14.0 * TAU);
        hands = hands.tube(Paint::Polymer, [a.cos() * 0.19, 0.0, a.sin() * 0.19], [b.cos() * 0.19, 0.0, b.sin() * 0.19], 0.032);
    }
    for a in [0.5f32, 2.64, 4.71] {
        hands = hands.tube(Paint::Iron, [0.0; 3], [a.cos() * 0.19, 0.0, a.sin() * 0.19], 0.022);
    }
    let mut steering = piece(Role::Steering, Mount::Hull, STEERING, hands);
    steering.rot = Quat::from_rotation_x(RAKE);
    out.push(steering);
    let lamp = |s: f32| BlockModel::new().bore(Paint::Glow, [s * 0.46, 0.77, -1.93], 0.03, 0.14);
    out.push(piece(Role::HeadLamp, Mount::Hull, [0.0; 3], lamp(1.0).merged(&lamp(-1.0), [0.0; 3])));
    out.push(piece(Role::BrakeLamp, Mount::Hull, [0.0; 3], BlockModel::new().cube(Paint::Red, [0.66, 0.84, 1.95], [0.13, 0.085, 0.03]).cube(Paint::Red, [-0.66, 0.84, 1.95], [0.13, 0.085, 0.03])));
    out.push(piece(Role::Aerial, Mount::Hull, [-0.73, 1.02, 1.8], aerial(1.7)));
    out.extend(machine_gun(Role::Gun, Mount::Hull, Kind::Jeep.spec().seats[1].pivot));
    out
}

/// The hub of the jeep's steering wheel, and its radius: where the driver's hands go.
pub const STEERING: [f32; 3] = [-0.4, 1.09, -0.4];
/// ...and how far back it leans.
pub const RAKE: f32 = 0.95;

// ---------------------------------------------------------------------------------------------
// Heavy machine guns.

/// A heavy machine gun on its cradle, trunnions at the origin: what tilts, and what kicks in it.
pub(super) fn machine_gun(role: Role, on: Mount, at: Vec3) -> Vec<Piece> {
    let steel = Paint::Gunmetal;
    let mount = if role == Role::Roof { Mount::Roof } else { Mount::Gun };
    let mut cradle = BlockModel::new()
        .cube(Paint::Iron, [0.085, -0.02, 0.0], [0.03, 0.16, 0.3])
        .cube(Paint::Iron, [-0.085, -0.02, 0.0], [0.03, 0.16, 0.3])
        .cube(Paint::Iron, [0.0, -0.09, 0.0], [0.2, 0.03, 0.34])
        // The ammunition box on its bracket, the belt climbing out of it.
        .cube(Paint::Olive, [-0.27, -0.03, 0.02], [0.2, 0.26, 0.32])
        .cube(Paint::Olive, [-0.27, 0.11, 0.02], [0.21, 0.025, 0.33])
        .cube(Paint::Mustard, [-0.372, 0.0, 0.02], [0.012, 0.05, 0.2])
        .cube(Paint::Iron, [-0.13, -0.05, 0.02], [0.1, 0.03, 0.1]);
    if role == Role::Gun {
        // Shields either side, low enough to see over.
        for s in [-1.0f32, 1.0] {
            cradle = cradle
                .slab(Paint::Olive, s * 0.1, s * 0.46, &[[-0.32, -0.25], [-0.32, -0.28], [0.12, -0.31], [0.12, -0.28]])
                .bolts([s * 0.15, 0.08, -0.31], [s * 0.41, 0.08, -0.31], 3)
                .bolts([s * 0.15, -0.26, -0.285], [s * 0.41, -0.26, -0.285], 3)
                .tube(Paint::Iron, [s * 0.09, -0.06, -0.08], [s * 0.3, -0.06, -0.27], 0.03);
        }
    }
    let mut gun = BlockModel::new()
        .cube(steel, [0.0, 0.05, 0.08], [0.115, 0.165, 0.58])
        .cube(Paint::Polymer, [0.0, 0.142, 0.02], [0.105, 0.035, 0.34])
        .cube(steel, [0.0, 0.055, -0.24], [0.09, 0.12, 0.08])
        .bore(steel, [0.0, 0.05, -0.8], 1.1, 0.045)
        .bore(steel, [0.0, 0.05, -0.55], 0.6, 0.085)
        .bore(Paint::Polymer, [0.0, 0.05, -1.31], 0.13, 0.066)
        .bore(Paint::Dark, [0.0, 0.05, -1.378], 0.012, 0.03)
        // Spade grips and the trigger between them.
        .cube(steel, [0.0, 0.05, 0.38], [0.2, 0.05, 0.03])
        .cube(steel, [0.0, -0.05, 0.4], [0.2, 0.03, 0.03])
        .tube(Paint::Walnut, [0.09, 0.15, 0.41], [0.09, -0.06, 0.43], 0.035)
        .tube(Paint::Walnut, [-0.09, 0.15, 0.41], [-0.09, -0.06, 0.43], 0.035)
        .cube(Paint::Iron, [0.0, 0.05, 0.42], [0.06, 0.04, 0.02])
        .tube(Paint::Iron, [0.07, 0.03, 0.12], [0.14, 0.03, 0.12], 0.025)
        // Sights.
        .cube(steel, [0.0, 0.17, 0.12], [0.06, 0.02, 0.02])
        .cube(steel, [0.026, 0.205, 0.12], [0.009, 0.06, 0.016])
        .cube(steel, [-0.026, 0.205, 0.12], [0.009, 0.06, 0.016])
        .cube(steel, [0.0, 0.17, -0.52], [0.012, 0.13, 0.02])
        .cube(Paint::Glow, [0.0, 0.232, -0.52], [0.012, 0.012, 0.022]);
    for k in 0..5 {
        gun = gun.bore(Paint::Polymer, [0.0, 0.05, -0.34 - k as f32 * 0.1], 0.03, 0.094);
    }
    for k in 0..7 {
        let f = k as f32 / 6.0;
        cradle = cradle.slant(Paint::Copper, [-0.2 + 0.14 * f, 0.13 + 0.05 * (f * PI).sin(), 0.02], [0.026, 0.022, 0.12], [0.0, 0.0, 0.0]).cube(Paint::Iron, [-0.2 + 0.14 * f, 0.13 + 0.05 * (f * PI).sin(), 0.05], [0.03, 0.026, 0.02]);
    }
    vec![Piece { role, on, at, rot: Quat::IDENTITY, model: cradle }, piece(Role::Barrel(0.06), mount, [0.0; 3], gun)]
}

fn nest() -> Vec<Piece> {
    let steel = Paint::Gunmetal;
    let mut m = BlockModel::new()
        .cylinder(steel, [0.0, 0.92, -0.25], [0.1, 0.62, 0.1])
        .cylinder(Paint::Iron, [0.0, 1.2, -0.25], [0.18, 0.1, 0.18])
        .cylinder(Paint::Iron, [0.0, 0.66, -0.25], [0.17, 0.12, 0.17]);
    for a in [0.55f32, -0.55, PI] {
        let foot = [a.sin() * 0.58, 0.03, -0.25 - a.cos() * 0.58];
        m = m.tube(steel, [0.0, 0.7, -0.25], foot, 0.065).cube(Paint::Iron, foot, [0.16, 0.05, 0.16]).tube(steel, [0.0, 0.5, -0.25], [foot[0] * 0.62, 0.28, -0.25 + (foot[2] + 0.25) * 0.62], 0.03);
    }
    // Spare boxes, one open, and spent cases about the floor.
    m = m
        .cube(Paint::Olive, [0.52, 0.14, 0.12], [0.2, 0.26, 0.36])
        .cube(Paint::Mustard, [0.52, 0.18, 0.12], [0.206, 0.045, 0.2])
        .cube(Paint::Olive, [0.56, 0.38, 0.1], [0.18, 0.22, 0.34])
        .cube(Paint::Olive, [-0.54, 0.12, 0.2], [0.22, 0.22, 0.36])
        .slant(Paint::Olive, [-0.67, 0.3, 0.2], [0.02, 0.2, 0.36], [0.0, 0.0, 12.0]);
    for k in 0..9 {
        let a = k as f32 * 2.4;
        m = m.slant(Paint::Copper, [a.sin() * (0.2 + 0.05 * k as f32), 0.025, 0.1 + a.cos() * 0.3], [0.025, 0.025, 0.09], [0.0, a.to_degrees(), 0.0]);
        if k < 6 {
            m = m.cube(Paint::Copper, [-0.6 + k as f32 * 0.025, 0.235, 0.2], [0.018, 0.02, 0.3]);
        }
    }
    let mut out = vec![piece(Role::Fixed, Mount::Hull, [0.0; 3], m)];
    out.extend(machine_gun(Role::Gun, Mount::Hull, Kind::Nest.spec().seats[0].pivot));
    out
}

// ---------------------------------------------------------------------------------------------
// The tank.

/// Metres of track to a link.
pub const LINK: f32 = 0.17;

/// One side's track, laid round the idler in front, the road wheels and the sprocket behind,
/// as runs of links that each slide on by one link and start over.
fn track(x: f32, idler: Vec2, sprocket: Vec2, ground: [f32; 2]) -> Vec<Piece> {
    // (Points are (z, y); the track goes forward along the top and back along the ground.)
    const R: f32 = 0.385;
    let low = 0.055;
    let touch = |c: Vec2, g: Vec2, side: f32| {
        let v = g - c;
        c + Vec2::from_angle(side * (R / v.length()).acos()).rotate(v.normalize()) * R
    };
    let (front, back) = (Vec2::new(ground[0], low), Vec2::new(ground[1], low));
    let (a, b) = (touch(idler, front, -1.0), touch(sprocket, back, 1.0));
    let link = |m: BlockModel, at: Vec2, go: Vec2, pitch: f32| {
        let turned = [go.y.atan2(-go.x).to_degrees(), 0.0, 0.0];
        let out = Vec2::new(go.y, -go.x);
        let p = |across: f32, up: f32| [across, at.y + out.y * up, at.x + out.x * up];
        m.slant(Paint::Rubber, p(0.0, 0.0), [0.46, 0.05, pitch * 0.8], turned)
            .slant(Paint::Iron, p(0.255, 0.0), [0.06, 0.06, pitch * 0.62], turned)
            .slant(Paint::Iron, p(-0.255, 0.0), [0.06, 0.06, pitch * 0.62], turned)
            .slant(Paint::Gunmetal, p(0.0, 0.032), [0.4, 0.022, pitch * 0.2], turned)
            .slant(Paint::Iron, p(0.0, -0.05), [0.05, 0.07, pitch * 0.45], turned)
    };
    let mut out = Vec::new();
    let mut run = |from: Vec2, to: Vec2| {
        let span = to - from;
        let n = (span.length() / LINK).round().max(1.0);
        let step = span / n;
        let m = (0..n as usize).fold(BlockModel::new(), |m, k| link(m, from + step * k as f32, step.normalize(), step.length()));
        out.push(piece(Role::Run(Vec3::new(0.0, step.y, step.x)), Mount::Hull, [x, 0.0, 0.0], m));
    };
    run(Vec2::new(sprocket.x, sprocket.y + R), Vec2::new(idler.x, idler.y + R));
    run(a, front);
    run(front, back);
    run(back, b);
    // Round the ends: from the top of the idler forward and down, and up behind the sprocket.
    for (c, from, to) in [(idler, Vec2::Y, a - idler), (sprocket, b - sprocket, Vec2::Y)] {
        let sweep = from.angle_to(to).rem_euclid(TAU);
        let n = (sweep * R / LINK).round().max(1.0);
        let step = sweep / n;
        let m = (0..n as usize).fold(BlockModel::new(), |m, k| {
            let arm = Vec2::from_angle(step * k as f32).rotate(from.normalize());
            link(m, arm * R, arm.perp(), LINK)
        });
        // (Turning from +y towards -z, seen along X, is a turn the other way about +X.)
        out.push(piece(Role::Arc(-step), Mount::Hull, [x, c.y, c.x], m));
    }
    out
}

fn tank(team: u8) -> Vec<Piece> {
    let (body, dark, steel) = (coat(team), Paint::Polymer, Paint::Gunmetal);
    let glacis = -31.0;
    let mut m = BlockModel::new()
        // The hull: a boat between the tracks, a wedge in front, sponsons over the tracks.
        .slab(body, -1.0, 1.0, &[[0.42, -2.55], [0.76, -3.02], [1.42, -1.78], [1.42, 2.84], [0.95, 3.0], [0.46, 2.62]])
        .shell(body, &[[1.0, 1.13, -2.25], [1.58, 1.13, -2.25], [1.0, 1.42, -1.72], [1.52, 1.42, -1.72], [1.0, 1.13, 2.86], [1.58, 1.13, 2.86], [1.0, 1.42, 2.86], [1.52, 1.42, 2.86]])
        // The engine deck: two grilles in frames, access plates with handles.
        .cube(dark, [0.0, 1.425, 2.1], [1.86, 0.03, 1.2])
        .cube(body, [0.0, 1.45, 1.38], [1.7, 0.05, 0.16])
        .cube(body, [0.0, 1.45, 2.74], [1.9, 0.05, 0.12])
        .cube(body, [0.0, 1.45, 2.06], [0.14, 0.05, 1.24])
        .cube(body, [0.93, 1.45, 2.06], [0.1, 0.05, 1.24])
        .cube(body, [-0.93, 1.45, 2.06], [0.1, 0.05, 1.24])
        // Tail: exhausts in their boxes, a tow bar, a log to dig itself out with.
        .cube(dark, [0.55, 1.14, 2.98], [0.5, 0.22, 0.1])
        .cube(dark, [-0.55, 1.14, 2.98], [0.5, 0.22, 0.1])
        .axle(Paint::Walnut, [0.0, 0.84, 3.02], 1.9, 0.2)
        .cube(Paint::Iron, [0.6, 0.84, 3.02], [0.05, 0.23, 0.23])
        .cube(Paint::Iron, [-0.6, 0.84, 3.02], [0.05, 0.23, 0.23])
        .cube(steel, [0.0, 0.6, 2.78], [0.3, 0.16, 0.2])
        // The driver's hatch and his three periscopes, let into the top of the wedge.
        .cylinder(steel, [0.0, 1.43, -1.42], [0.66, 0.05, 0.66])
        .cylinder(body, [0.0, 1.46, -1.42], [0.56, 0.05, 0.56])
        .tube(Paint::Iron, [-0.1, 1.5, -1.3], [0.1, 1.5, -1.3], 0.03)
        // Tow hooks and a cable along the flank.
        .cube(Paint::Iron, [0.7, 0.72, -2.99], [0.1, 0.17, 0.2])
        .cube(Paint::Iron, [-0.7, 0.72, -2.99], [0.1, 0.17, 0.2])
        .axle(Paint::Mustard, [0.7, 0.7, -3.08], 0.16, 0.08)
        .axle(Paint::Mustard, [-0.7, 0.7, -3.08], 0.16, 0.08);
    // Blocks of reactive armour up the glacis (tilted with it), a gap for the driver to see out.
    for row in 0..3 {
        for k in 0..6 {
            let x = (k as f32 - 2.5) * 0.32;
            let up = 0.24 + row as f32 * 0.38;
            if row == 2 && (k == 2 || k == 3) {
                continue;
            }
            let (y, z) = (0.76 + up * 0.47 + 0.05, -3.02 + up * 0.882 - 0.03);
            m = m.slant(body, [x, y, z], [0.29, 0.11, 0.34], [glacis + 3.0, 0.0, 0.0]).slant(steel, [x, y + 0.055, z - 0.032], [0.05, 0.015, 0.05], [glacis + 3.0, 0.0, 0.0]);
        }
    }
    for k in 0..3 {
        m = m.slant(dark, [(k as f32 - 1.0) * 0.2, 1.46, -1.78], [0.15, 0.09, 0.1], [0.0, (1.0 - k as f32) * 18.0, 0.0]).slant(Paint::Glass, [(k as f32 - 1.0) * 0.2 * 1.02, 1.47, -1.832], [0.12, 0.05, 0.01], [0.0, (1.0 - k as f32) * 18.0, 0.0]);
    }
    for k in 0..9 {
        for s in [-1.0, 1.0] {
            m = m.slant(steel, [s * 0.48, 1.445, 1.52 + k as f32 * 0.135], [0.76, 0.035, 0.07], [28.0, 0.0, 0.0]);
        }
    }
    for k in 0..4 {
        for s in [-1.0, 1.0] {
            m = m.cube(Paint::Rust, [s * 0.55, 1.065 + k as f32 * 0.05, 3.03], [0.44, 0.022, 0.05]);
        }
    }
    let mut out = Vec::new();
    for s in [-1.0f32, 1.0] {
        let x = s * 1.33;
        // Mudguards at both ends, lamps in cages in front of them.
        m = m
            .slab(body, s * 1.02, s * 1.64, &[[1.13, -2.3], [1.17, -2.3], [0.98, -2.98], [0.94, -2.97]])
            .slab(Paint::Rubber, s * 1.04, s * 1.62, &[[0.95, -2.97], [0.98, -2.99], [0.66, -3.05], [0.66, -3.03]])
            .slab(body, s * 1.02, s * 1.64, &[[1.13, 2.84], [1.17, 2.84], [1.0, 3.08], [0.97, 3.06]])
            .cube(body, [s * 1.33, 1.15, 0.3], [0.62, 0.035, 5.2])
            .bore(dark, [s * 0.82, 1.3, -2.24], 0.12, 0.2)
            .bore(Paint::Glass, [s * 0.82, 1.3, -2.305], 0.02, 0.165)
            .tube(dark, [s * 0.68, 1.12, -2.36], [s * 0.68, 1.42, -2.36], 0.022)
            .tube(dark, [s * 0.96, 1.12, -2.36], [s * 0.96, 1.42, -2.36], 0.022)
            .tube(dark, [s * 0.68, 1.42, -2.36], [s * 0.96, 1.42, -2.36], 0.022)
            .tube(dark, [s * 0.68, 1.42, -2.36], [s * 0.72, 1.4, -2.02], 0.022)
            .tube(dark, [s * 0.96, 1.42, -2.36], [s * 0.92, 1.4, -2.02], 0.022)
            .cube(Paint::Rose, [s * 1.3, 1.24, 2.88], [0.18, 0.09, 0.05])
            // Stowage along the top: lockers with catches, a roll, a tow cable.
            .cube(body, [s * 1.32, 1.53, 0.15], [0.34, 0.2, 1.0])
            .cube(body, [s * 1.32, 1.645, 0.15], [0.37, 0.03, 1.03])
            .cube(Paint::Iron, [s * 1.495, 1.56, -0.12], [0.02, 0.07, 0.06])
            .cube(Paint::Iron, [s * 1.495, 1.56, 0.42], [0.02, 0.07, 0.06])
            .tube(Paint::Oak, [s * 1.62, 1.33, -1.2], [s * 1.62, 1.33, 0.2], 0.04)
            .cube(Paint::Iron, [s * 1.62, 1.33, -1.3], [0.05, 0.12, 0.24])
            .tube(Paint::Iron, [s * 1.2, 1.46, -1.5], [s * 1.14, 1.46, 1.1], 0.04)
            .tube(Paint::Iron, [s * 1.14, 1.46, 1.1], [s * 1.24, 1.46, 2.2], 0.04)
            .tube(Paint::Iron, [s * 1.2, 1.46, -1.5], [s * 1.36, 1.46, -1.62], 0.04)
            // Behind the wheels: the hull's flank, axle arms, return rollers.
            .cube(dark, [s * 1.03, 0.62, 0.1], [0.12, 0.6, 5.2]);
        m = if s > 0.0 { m.roll([s * 1.34, 1.54, 1.35], 0.9, 0.26, false).jerrycan(Paint::Olive, [s * 1.3, 1.62, 2.2]).jerrycan(Paint::Olive, [s * 1.3, 1.62, 2.56]) } else { m.cube(Paint::Olive, [s * 1.33, 1.54, 1.3], [0.36, 0.22, 0.62]).cube(Paint::Mustard, [s * 1.33, 1.58, 1.3], [0.365, 0.04, 0.3]).roll([s * 1.34, 1.54, 2.2], 0.9, 0.24, false) };
        for k in 0..3 {
            m = m.axle(steel, [x, 0.98, -1.5 + k as f32 * 1.55], 0.3, 0.17);
        }
        // Side plates hung on a rail, the front ones thick; the mark and number on them.
        for k in 0..6 {
            let z = -2.12 + k as f32 * 0.92;
            let thick = if k < 2 { 0.1 } else { 0.045 };
            m = m.slab(body, s * 1.6, s * (1.6 + thick), &[[0.78, z - 0.42], [0.72, z - 0.36], [0.72, z + 0.36], [0.78, z + 0.42], [1.16, z + 0.43], [1.16, z - 0.43]]).bolts([s * (1.6 + thick), 1.1, z - 0.32], [s * (1.6 + thick), 1.1, z + 0.32], 3);
            if k < 2 {
                m = m.cube(steel, [s * 1.71, 0.93, z], [0.02, 0.05, 0.62]);
            }
        }
        m = m.roundel(team, Vec3::new(s * 1.65, 0.93, 0.64), Vec3::X * s, 0.32).figures("207", Vec3::new(s * 1.65, 0.94, 1.56), Vec3::NEG_Z * s, Vec3::Y, 0.24);
        // Running gear. (The track's inner face is 0.03 above its middle line.)
        let (idler, sprocket) = (Vec2::new(-2.5, 0.68), Vec2::new(2.56, 0.7));
        out.extend(track(x, idler, sprocket, [-1.86, 1.96]));
        for k in 0..6 {
            let z = -1.86 + k as f32 * 0.764;
            let mut road = BlockModel::new();
            for side in [-0.145f32, 0.145] {
                road = road.tyre(Paint::Rubber, [side, 0.0, 0.0], 0.355, 0.17, 0.02).axle(body, [side * 1.05, 0.0, 0.0], 0.178, 0.57);
            }
            road = road.axle(dark, [s * 0.235, 0.0, 0.0], 0.02, 0.44).axle(body, [s * 0.245, 0.0, 0.0], 0.04, 0.27).axle(Paint::Iron, [s * 0.27, 0.0, 0.0], 0.03, 0.12);
            for q in 0..8 {
                let a = q as f32 / 8.0 * TAU;
                road = road.axle(if q % 2 == 0 { steel } else { body }, [s * 0.248, a.sin() * 0.185, a.cos() * 0.185], 0.02, 0.08);
            }
            out.push(piece(Role::Wheel { radius: 0.36, steer: 0.0, sprung: false }, Mount::Hull, [x, 0.44, z], road));
        }
        for (c, teeth) in [(idler, 0usize), (sprocket, 12)] {
            let mut end = BlockModel::new();
            for side in [-0.15f32, 0.15] {
                end = end.axle(if teeth > 0 { steel } else { body }, [side, 0.0, 0.0], 0.07, 0.66);
                for q in 0..teeth {
                    let a = q as f32 / teeth as f32 * TAU;
                    end = end.slant(steel, [side, a.sin() * 0.345, a.cos() * 0.345], [0.06, 0.1, 0.07], [90.0 - a.to_degrees(), 0.0, 0.0]);
                }
            }
            end = end.axle(dark, [0.0; 3], 0.4, 0.3).axle(body, [s * 0.215, 0.0, 0.0], 0.05, 0.3).axle(Paint::Iron, [s * 0.245, 0.0, 0.0], 0.03, 0.14);
            for q in 0..6 {
                let a = q as f32 / 6.0 * TAU;
                end = end.axle(dark, [s * 0.187, a.sin() * 0.23, a.cos() * 0.23], 0.02, 0.12).axle(Paint::Iron, [s * 0.245, a.sin() * 0.11, a.cos() * 0.11], 0.02, 0.035);
            }
            out.push(piece(Role::Wheel { radius: 0.36, steer: 0.0, sprung: false }, Mount::Hull, [x, c.y, c.x], end));
        }
    }
    let glow = |s: f32| BlockModel::new().bore(Paint::Glow, [s * 0.82, 1.3, -2.315], 0.02, 0.14);
    out.push(piece(Role::HeadLamp, Mount::Hull, [0.0; 3], glow(1.0).merged(&glow(-1.0), [0.0; 3])));
    out.push(piece(Role::BrakeLamp, Mount::Hull, [0.0; 3], BlockModel::new().cube(Paint::Red, [1.3, 1.24, 2.89], [0.19, 0.095, 0.05]).cube(Paint::Red, [-1.3, 1.24, 2.89], [0.19, 0.095, 0.05])));
    out.push(piece(Role::Fixed, Mount::Hull, [0.0; 3], m));

    // The turret: a flat wedge with a long bustle, a basket round the back of it.
    let mut t = BlockModel::new()
        .cylinder(steel, [0.0, -0.64, 0.0], [2.06, 0.12, 2.06])
        .shell(body, &[[0.36, -0.58, -1.52], [0.36, 0.1, -1.36], [1.06, -0.58, -0.86], [0.92, 0.2, -0.62], [1.2, -0.58, 0.1], [1.0, 0.27, 0.1], [1.12, -0.5, 1.3], [0.92, 0.27, 1.25], [0.6, 0.27, -0.55]])
        .shell(body, &[[1.0, -0.34, 1.2], [0.9, 0.26, 1.2], [0.92, -0.26, 1.78], [0.86, 0.22, 1.74]])
        // Wedge armour on the cheeks, standing off them.
        .shell(steel, &[[0.42, -0.5, -1.5], [0.42, 0.04, -1.4], [0.44, -0.5, -1.42], [0.44, 0.04, -1.32]])
        // The rack behind, with what a crew carries.
        .tube(dark, [0.95, -0.22, 1.72], [0.95, -0.22, 2.2], 0.03)
        .tube(dark, [-0.95, -0.22, 1.72], [-0.95, -0.22, 2.2], 0.03)
        .tube(dark, [-0.95, -0.22, 2.2], [0.95, -0.22, 2.2], 0.03)
        .tube(dark, [-0.95, 0.0, 2.2], [0.95, 0.0, 2.2], 0.03)
        .tube(dark, [-0.95, 0.2, 2.2], [0.95, 0.2, 2.2], 0.03)
        .tube(dark, [0.95, 0.2, 1.72], [0.95, 0.2, 2.2], 0.03)
        .tube(dark, [-0.95, 0.2, 1.72], [-0.95, 0.2, 2.2], 0.03)
        .cube(Paint::Canvas, [0.5, -0.02, 1.98], [0.62, 0.34, 0.34])
        .cube(Paint::Walnut, [0.36, -0.02, 1.98], [0.04, 0.35, 0.36])
        .cube(Paint::Walnut, [0.64, -0.02, 1.98], [0.04, 0.35, 0.36])
        .cube(Paint::Olive, [-0.14, -0.06, 1.98], [0.42, 0.26, 0.3])
        .roll([-0.1, 0.17, 1.98], 0.9, 0.2, true)
        .cube(Paint::Canvas, [-0.65, 0.0, 1.97], [0.42, 0.36, 0.34])
        // The commander's cupola, vision blocks all round; the loader's hatch ring.
        .cylinder(body, [0.45, 0.33, 0.4], [0.86, 0.14, 0.86])
        .cylinder(steel, [0.45, 0.42, 0.4], [0.7, 0.06, 0.7])
        .cylinder(steel, [-0.45, 0.29, 0.35], [0.7, 0.07, 0.7])
        // The gunner's sight in its armoured box, and a round one that looks about.
        .slab(body, -0.62, -0.26, &[[0.2, -0.52], [0.46, -0.44], [0.46, -0.1], [0.2, -0.06]])
        .slant(Paint::Glass, [-0.44, 0.36, -0.487], [0.26, 0.16, 0.02], [-17.0, 0.0, 0.0])
        .cylinder(body, [-0.05, 0.34, 0.95], [0.26, 0.16, 0.26])
        .cylinder(dark, [-0.05, 0.5, 0.95], [0.22, 0.18, 0.22])
        .cube(Paint::Glass, [-0.05, 0.5, 0.845], [0.13, 0.1, 0.03])
        .tube(Paint::Iron, [0.05, 0.27, 1.4], [0.05, 0.72, 1.4], 0.03)
        .cylinder(Paint::Iron, [0.05, 0.74, 1.4], [0.09, 0.05, 0.09])
        // The mount for the gun on the roof.
        .cylinder(steel, [0.55, 0.5, 0.4], [0.24, 0.12, 0.24])
        .cylinder(steel, [0.55, 0.66, 0.4], [0.12, 0.3, 0.12])
        .cube(dark, [0.7, 0.72, 0.42], [0.14, 0.18, 0.2])
        .cube(Paint::Glass, [0.7, 0.74, 0.316], [0.09, 0.07, 0.01])
        // Whose it is.
        .roundel(team, Vec3::new(0.0, 0.272, 0.55), Vec3::Y, 0.42)
        .cube(mark(team), [0.0, 0.03, 2.225], [0.5, 0.2, 0.012]);
    for k in 0..7 {
        let a = -PI * 0.62 + k as f32 / 6.0 * PI * 1.24;
        let (s, c) = a.sin_cos();
        t = t.slant(dark, [0.45 + s * 0.4, 0.4, 0.4 - c * 0.4], [0.17, 0.09, 0.09], [0.0, -a.to_degrees(), 0.0]).slant(Paint::Glass, [0.45 + s * 0.447, 0.41, 0.4 - c * 0.447], [0.12, 0.045, 0.01], [0.0, -a.to_degrees(), 0.0]);
    }
    for s in [-1.0f32, 1.0] {
        // Smoke dischargers, a row of blocks along the side, lifting eyes, a grab rail.
        for k in 0..4 {
            let (y, z) = (-0.12 + 0.14 * (k / 2) as f32, -0.62 + 0.15 * (k % 2) as f32);
            t = t.tube(dark, [s * 1.04, y, z], [s * 1.2, y + 0.1, z - 0.14], 0.095).tube(Paint::Coral, [s * 1.2, y + 0.1, z - 0.14], [s * 1.205, y + 0.103, z - 0.145], 0.075);
        }
        for k in 0..3 {
            let z = 0.08 + k as f32 * 0.36;
            t = t.slant(body, [s * 1.12, -0.2, z], [0.1, 0.44, 0.33], [0.0, 0.0, s * 13.0]).slant(steel, [s * 1.175, -0.08, z], [0.02, 0.05, 0.05], [0.0, 0.0, s * 13.0]);
        }
        t = t
            .tube(Paint::Iron, [s * 0.8, 0.27, -0.42], [s * 0.8, 0.33, -0.3], 0.03)
            .tube(Paint::Iron, [s * 0.94, 0.32, 0.7], [s * 0.94, 0.32, 1.15], 0.025)
            .figures("207", Vec3::new(s * 1.035, 0.0, 1.47), Vec3::new(-0.09, 0.0, -1.0) * s, Vec3::new(-0.17 * s, 1.0, 0.0), 0.27);
    }
    out.push(piece(Role::Turret, Mount::Hull, Kind::Tank.spec().seats[0].pivot.to_array(), t));

    // Hatches: the commander's behind his cupola, the loader's; each hinged at its back edge.
    let lid = |wide: f32| BlockModel::new().cylinder(body, [0.0, 0.03, -wide * 0.5], [wide, 0.06, wide]).cylinder(steel, [0.0, 0.065, -wide * 0.5], [wide * 0.55, 0.02, wide * 0.55]).tube(Paint::Iron, [-0.1, 0.09, -wide * 0.8], [0.1, 0.09, -wide * 0.8], 0.025).cube(steel, [0.0, 0.02, 0.0], [0.3, 0.07, 0.08]);
    out.push(piece(Role::Hatch { open: 1.75, seats: 0b01 }, Mount::Turret, [-0.45, 0.32, 0.64], lid(0.58)));
    out.push(piece(Role::Hatch { open: 1.75, seats: 0b10 }, Mount::Turret, [0.45, 0.45, 0.68], lid(0.56)));
    for (x, tall) in [(-0.8, 2.1), (0.82, 1.6)] {
        out.push(piece(Role::Aerial, Mount::Turret, [x, 0.24, 1.55], aerial(tall)));
    }

    // The gun: a mantlet that tilts, and the barrel that slides in it.
    out.push(piece(
        Role::Gun,
        Mount::Hull,
        Kind::Tank.spec().seats[0].pivot.to_array(),
        BlockModel::new()
            .shell(body, &[[0.34, -0.36, -1.3], [0.34, 0.2, -1.2], [0.26, -0.28, -1.74], [0.26, 0.12, -1.7]])
            .bore(steel, [0.0, -0.06, -1.82], 0.24, 0.42)
            .bore(dark, [0.21, 0.0, -1.76], 0.1, 0.07)
            .cube(steel, [-0.2, 0.17, -1.62], [0.1, 0.08, 0.26]),
    ));
    let mut barrel = BlockModel::new()
        .bore(body, [0.0, 0.0, -2.3], 1.2, 0.26)
        .bore(body, [0.0, 0.0, -3.7], 1.7, 0.2)
        .bore(body, [0.0, 0.0, -3.05], 0.62, 0.33)
        .bore(steel, [0.0, 0.0, -2.73], 0.05, 0.35)
        .bore(steel, [0.0, 0.0, -3.37], 0.05, 0.35)
        // The muzzle brake: two baffles with slots between them.
        .cube(steel, [0.0, 0.0, -4.45], [0.34, 0.24, 0.1])
        .cube(steel, [0.0, 0.0, -4.63], [0.32, 0.23, 0.08])
        .cube(steel, [0.0, 0.11, -4.54], [0.2, 0.03, 0.24])
        .cube(steel, [0.0, -0.11, -4.54], [0.2, 0.03, 0.24])
        .cube(Paint::Dark, [0.0, 0.0, -4.54], [0.24, 0.16, 0.12])
        .bore(Paint::Dark, [0.0, 0.0, -4.675], 0.012, 0.13)
        .cube(steel, [0.0, 0.14, -4.3], [0.05, 0.05, 0.08]);
    for z in [-2.05, -2.5, -3.75, -4.1] {
        barrel = barrel.bore(Paint::Rubber, [0.0, 0.0, z], 0.03, if z > -2.6 { 0.272 } else { 0.21 });
    }
    // Rings for what it has knocked out.
    for k in 0..3 {
        barrel = barrel.bore(Paint::Cream, [0.0, 0.0, -3.52 - k as f32 * 0.07], 0.03, 0.206);
    }
    barrel = barrel.bore(mark(team), [0.0, 0.0, -3.9], 0.09, 0.207);
    out.push(piece(Role::Barrel(0.55), Mount::Gun, [0.0; 3], barrel));
    let pivots = Kind::Tank.spec().seats;
    out.extend(machine_gun(Role::Roof, Mount::Turret, pivots[1].pivot - pivots[0].pivot));
    out
}

// ---------------------------------------------------------------------------------------------
// The troop carrier.

fn carrier(team: u8) -> Vec<Piece> {
    let (body, dark, steel) = (coat(team), Paint::Polymer, Paint::Gunmetal);
    let mut m = BlockModel::new()
        // A boat's bottom between the wheels, and a hull leaning in above them. (It stops short
        // of the tail, where the troops sit.)
        .slab(body, -0.92, 0.92, &[[0.6, -2.2], [1.12, -2.98], [1.2, -2.6], [1.2, 2.1], [0.6, 2.1]])
        .shell(body, &[[1.36, 1.16, -2.0], [0.98, 1.1, -2.98], [0.96, 1.2, -2.98], [1.4, 1.3, -1.9], [1.12, 1.98, -1.36], [1.36, 1.16, 2.1], [1.4, 1.3, 2.1], [1.16, 2.02, 2.1]])
        // The tail: walls, a roof and a floor round a hollow, lit red inside, a bench each side.
        .slab(body, 1.0, 1.02, &[[0.7, 2.05], [2.0, 2.05], [2.0, 2.1], [0.7, 2.1]])
        .shell(body, &[[1.36, 1.16, 2.08], [1.36, 1.16, 2.92], [1.4, 1.3, 2.08], [1.4, 1.3, 2.92]])
        .cube(body, [0.0, 2.0, 2.5], [2.3, 0.08, 0.86])
        .cube(dark, [0.0, 0.66, 2.5], [1.84, 0.1, 0.86])
        .cube(dark, [0.0, 1.35, 2.12], [2.1, 1.3, 0.04])
        .cube(Paint::Red, [0.0, 1.9, 2.3], [0.3, 0.03, 0.1])
        // Edges and ribs.
        .cube(body, [0.0, 1.99, 0.4], [2.2, 0.06, 3.3])
        .tube(steel, [1.4, 1.27, -1.9], [1.4, 1.27, 2.9], 0.035)
        .tube(steel, [-1.4, 1.27, -1.9], [-1.4, 1.27, 2.9], 0.035)
        // A plate folded back on the nose for swimming, a winch behind the bumper.
        .slant(body, [0.0, 1.45, -2.4], [1.7, 0.04, 0.72], [-32.0, 0.0, 0.0])
        .slant(steel, [0.45, 1.475, -2.415], [0.05, 0.04, 0.72], [-32.0, 0.0, 0.0])
        .slant(steel, [-0.45, 1.475, -2.415], [0.05, 0.04, 0.72], [-32.0, 0.0, 0.0])
        .cube(dark, [0.0, 0.86, -2.78], [1.5, 0.16, 0.12])
        .axle(Paint::Oak, [0.0, 0.72, -2.62], 0.4, 0.16)
        .cube(Paint::Iron, [0.62, 0.86, -2.88], [0.09, 0.16, 0.14])
        .cube(Paint::Iron, [-0.62, 0.86, -2.88], [0.09, 0.16, 0.14])
        // The driver's hatch with its periscopes, the engine's grille beside it.
        .cylinder(steel, [-0.58, 2.0, -0.98], [0.62, 0.05, 0.62])
        .cube(dark, [0.55, 2.0, -0.85], [0.78, 0.04, 0.8])
        // The exhaust along the shoulder in its shield.
        .tube(dark, [1.2, 1.9, -1.0], [1.24, 1.86, 0.2], 0.17)
        .tube(Paint::Rust, [1.24, 1.86, 0.18], [1.36, 1.98, 0.42], 0.1)
        .tube(Paint::Iron, [1.21, 1.89, -0.8], [1.212, 1.888, -0.76], 0.18)
        .tube(Paint::Iron, [1.235, 1.865, 0.02], [1.237, 1.863, 0.06], 0.18)
        // Two windows with their shutters up, a light bar of vision blocks between them.
        .slant(dark, [0.52, 1.83, -1.66], [0.62, 0.24, 0.05], [-57.0, 0.0, 0.0])
        .slant(dark, [-0.52, 1.83, -1.66], [0.62, 0.24, 0.05], [-57.0, 0.0, 0.0])
        .slant(Paint::Glass, [0.52, 1.848, -1.675], [0.52, 0.16, 0.05], [-57.0, 0.0, 0.0])
        .slant(Paint::Glass, [-0.52, 1.848, -1.675], [0.52, 0.16, 0.05], [-57.0, 0.0, 0.0])
        .slant(body, [0.52, 1.99, -1.52], [0.6, 0.03, 0.24], [-8.0, 0.0, 0.0])
        .slant(body, [-0.52, 1.99, -1.52], [0.6, 0.03, 0.24], [-8.0, 0.0, 0.0])
        .slant(dark, [0.0, 1.86, -1.7], [0.2, 0.12, 0.14], [-32.0, 0.0, 0.0])
        .slant(Paint::Iron, [0.8, 1.3, -2.7], [0.06, 0.05, 0.12], [-32.0, 0.0, 0.0])
        .slant(Paint::Iron, [-0.8, 1.3, -2.7], [0.06, 0.05, 0.12], [-32.0, 0.0, 0.0])
        .slant(Paint::Oak, [0.0, 1.62, -2.13], [1.2, 0.03, 0.04], [-32.0, 0.0, 0.0])
        // On the roof: a spare wheel, packs, a net in a roll.
        .roll([-0.62, 2.14, 1.9], 0.8, 0.24, true)
        .cube(Paint::Canvas, [0.62, 2.14, 1.5], [0.5, 0.22, 0.38])
        .cube(Paint::Walnut, [0.62, 2.14, 1.5], [0.05, 0.23, 0.39])
        .cube(Paint::Olive, [0.66, 2.13, 2.0], [0.4, 0.2, 0.46])
        .cube(Paint::Mustard, [0.66, 2.17, 2.0], [0.405, 0.04, 0.24])
        .tube(dark, [-0.98, 2.03, 1.2], [-0.98, 2.24, 1.2], 0.03)
        .tube(dark, [-0.98, 2.24, 1.2], [-0.98, 2.24, 2.7], 0.03)
        .tube(dark, [0.98, 2.24, 1.2], [0.98, 2.24, 2.7], 0.03)
        .tube(dark, [0.98, 2.03, 1.2], [0.98, 2.24, 1.2], 0.03)
        .tube(dark, [0.98, 2.03, 2.7], [0.98, 2.24, 2.7], 0.03)
        .tube(dark, [-0.98, 2.03, 2.7], [-0.98, 2.24, 2.7], 0.03)
        // Whose it is.
        .roundel(team, Vec3::new(0.0, 2.024, 2.45), Vec3::Y, 0.5)
        .cube(mark(team), [0.0, 0.86, -2.85], [0.5, 0.13, 0.012]);
    for k in 0..6 {
        m = m.slant(steel, [0.55, 2.02, -1.16 + k as f32 * 0.125], [0.72, 0.035, 0.07], [26.0, 0.0, 0.0]);
    }
    for k in 0..3 {
        let a = (k as f32 - 1.0) * 34.0f32;
        let (s, c) = a.to_radians().sin_cos();
        m = m.slant(dark, [-0.58 + s * 0.4, 2.03, -0.98 - c * 0.4], [0.19, 0.1, 0.09], [0.0, -a, 0.0]).slant(Paint::Glass, [-0.58 + s * 0.448, 2.04, -0.98 - c * 0.448], [0.14, 0.05, 0.01], [0.0, -a, 0.0]);
    }
    for s in [-1.0f32, 1.0] {
        // The flank leans in: this is how far out it is at a height.
        let lean = (0.24f32 / 0.72).atan().to_degrees();
        let wall = |y: f32| s * (1.4 - (y - 1.3).max(0.0) * 0.333);
        m = m
            // Dark wells behind the wheels, and a lip over each pair.
            .cube(dark, [s * 0.95, 0.86, -0.05], [0.1, 0.56, 4.4])
            .slab(body, s * 0.92, s * 1.4, &[[1.12, -2.75], [1.2, -2.8], [1.2, 2.9], [1.14, 2.9]])
            .slant(Paint::Rubber, [s * 1.22, 0.98, -2.78], [0.34, 0.34, 0.03], [14.0, 0.0, 0.0])
            .slant(Paint::Rubber, [s * 1.22, 0.96, 2.84], [0.34, 0.4, 0.03], [-6.0, 0.0, 0.0])
            // The tail's flank above the bench, leaning like the rest.
            .shell_side(body, s, &[[1.4, 1.3, 2.08], [1.4, 1.3, 2.92], [1.16, 2.02, 2.08], [1.16, 2.02, 2.92], [1.3, 1.3, 2.08], [1.3, 1.3, 2.92], [1.06, 2.02, 2.08], [1.06, 2.02, 2.92]])
            .cube(body, [s * 1.0, 0.96, 2.5], [0.14, 0.5, 0.84])
            .cube(Paint::Canvas, [s * 0.72, 1.06, 2.5], [0.42, 0.08, 0.8])
            .cube(Paint::Canvas, [s * 1.0, 1.42, 2.5], [0.06, 0.5, 0.8])
            // Lamps in cages, mirrors on long arms.
            .cube(dark, [s * 0.98, 1.3, -2.52], [0.3, 0.18, 0.16])
            .bore(Paint::Glass, [s * 1.04, 1.3, -2.605], 0.02, 0.15)
            .bore(Paint::Glass, [s * 0.91, 1.3, -2.605], 0.02, 0.09)
            .tube(dark, [s * 0.84, 1.42, -2.68], [s * 1.12, 1.42, -2.68], 0.022)
            .tube(dark, [s * 0.84, 1.2, -2.68], [s * 1.12, 1.2, -2.68], 0.022)
            .tube(dark, [s * 0.98, 1.2, -2.68], [s * 0.98, 1.42, -2.68], 0.022)
            .tube(dark, [s * 1.2, 1.7, -1.6], [s * 1.46, 1.98, -1.8], 0.025)
            .slant(dark, [s * 1.46, 1.94, -1.8], [0.2, 0.28, 0.04], [0.0, s * -8.0, 0.0])
            .slant(Paint::Haze, [s * 1.46, 1.94, -1.776], [0.16, 0.23, 0.01], [0.0, s * -8.0, 0.0])
            .cube(Paint::Rose, [s * 1.2, 1.46, 2.935], [0.12, 0.16, 0.03])
            .cube(Paint::Ochre, [s * 1.2, 1.32, 2.935], [0.12, 0.08, 0.03])
            // A door between the middle wheels, a step under it, firing ports.
            .slant(dark, [wall(1.6) + s * 0.008, 1.6, 0.02], [0.02, 0.6, 0.72], [0.0, 0.0, s * lean])
            .slant(body, [wall(1.6) + s * 0.022, 1.6, 0.02], [0.03, 0.55, 0.67], [0.0, 0.0, s * lean])
            .slant(Paint::Iron, [wall(1.62) + s * 0.055, 1.62, 0.26], [0.03, 0.04, 0.14], [0.0, 0.0, s * lean])
            .cube(dark, [s * 1.4, 0.82, 0.02], [0.14, 0.04, 0.5])
            .tube(dark, [s * 1.36, 0.82, -0.2], [s * 1.36, 1.14, -0.2], 0.025)
            .tube(dark, [s * 1.36, 0.82, 0.24], [s * 1.36, 1.14, 0.24], 0.025)
            .roundel(team, Vec3::new(wall(1.62) + s * 0.004, 1.62, -0.86), Vec3::new(1.0 * s, 0.333, 0.0), 0.36)
            .figures("63", Vec3::new(wall(1.62) + s * 0.006, 1.62, -1.32), Vec3::NEG_Z * s, Vec3::new(-0.333 * s, 1.0, 0.0), 0.26);
        // A cage of bars round the troops, to set rockets off early.
        let cage = |y: f32| wall(y) + s * 0.13;
        for k in 0..6 {
            let y = 1.34 + k as f32 * 0.125;
            m = m.tube(steel, [cage(y), y, 0.5], [cage(y), y, 2.86], 0.028);
        }
        for z in [0.52, 1.3, 2.08, 2.84] {
            m = m.tube(steel, [cage(1.3), 1.3, z], [cage(2.0), 2.0, z], 0.04).tube(steel, [wall(1.9), 1.9, z], [cage(1.9), 1.9, z], 0.03).tube(steel, [wall(1.36), 1.36, z], [cage(1.36), 1.36, z], 0.03);
        }
    }
    let mut out = Vec::new();
    for s in [-1.0f32, 1.0] {
        for (k, z) in [-2.05, -0.7, 0.75, 2.1].into_iter().enumerate() {
            m = m.tube(dark, [0.0, 0.6, z], [s * 1.1, 0.53, z], 0.13).tube(steel, [s * 0.84, 0.95, z + 0.2], [s * 0.98, 0.56, z + 0.1], 0.09);
            out.push(piece(Role::Wheel { radius: 0.53, steer: [1.0, 0.55, 0.0, 0.0][k], sprung: true }, Mount::Hull, [s * 1.22, 0.53, z], wheel(0.53, 0.38, body, s > 0.0)));
        }
    }
    out.push(piece(Role::Fixed, Mount::Hull, [0.0; 3], m));
    let mut lamps = BlockModel::new();
    let mut brakes = BlockModel::new();
    for s in [-1.0, 1.0] {
        lamps = lamps.bore(Paint::Glow, [s * 1.04, 1.3, -2.615], 0.02, 0.13);
        brakes = brakes.cube(Paint::Red, [s * 1.2, 1.46, 2.945], [0.125, 0.165, 0.03]);
    }
    out.push(piece(Role::HeadLamp, Mount::Hull, [0.0; 3], lamps));
    out.push(piece(Role::BrakeLamp, Mount::Hull, [0.0; 3], brakes));
    // The ramp at the back, hinged along its bottom edge: it drops for the troops.
    let mut ramp = BlockModel::new()
        .slab(body, -0.92, 0.92, &[[0.0, 0.0], [1.3, 0.0], [1.3, -0.07], [0.0, -0.07]])
        .cube(body, [0.0, 0.66, 0.02], [1.5, 1.0, 0.04])
        .cube(dark, [0.0, 0.7, 0.045], [0.66, 0.86, 0.012])
        .cube(body, [0.0, 0.7, 0.055], [0.6, 0.8, 0.02])
        .cube(Paint::Iron, [0.2, 0.7, 0.08], [0.05, 0.2, 0.04])
        .cube(Paint::Glass, [-0.05, 0.98, 0.07], [0.2, 0.09, 0.012])
        .axle(steel, [0.0, 0.0, -0.02], 1.9, 0.09)
        .figures("63", Vec3::new(0.6, 0.98, 0.045), Vec3::X, Vec3::Y, 0.2);
    for k in 0..6 {
        ramp = ramp.cube(steel, [0.0, 0.16 + k as f32 * 0.19, -0.08], [1.6, 0.05, 0.03]);
    }
    out.push(piece(Role::Hatch { open: 1.95, seats: 0b111100 }, Mount::Hull, [0.0, 0.68, 2.98], ramp));
    let lid = BlockModel::new().cylinder(body, [0.0, 0.03, -0.27], [0.54, 0.06, 0.54]).tube(Paint::Iron, [-0.1, 0.08, -0.4], [0.1, 0.08, -0.4], 0.025).cube(steel, [0.0, 0.02, 0.0], [0.26, 0.06, 0.07]);
    out.push(piece(Role::Hatch { open: 1.8, seats: 0b01 }, Mount::Hull, [-0.58, 2.02, -0.7], lid.clone()));
    out.push(piece(Role::Aerial, Mount::Hull, [-1.0, 2.02, 0.7], aerial(2.0)));
    out.push(piece(Role::Aerial, Mount::Hull, [1.0, 2.02, 2.8], aerial(1.5)));

    // A small turret for an autocannon.
    let mut t = BlockModel::new()
        .cylinder(steel, [0.0, -0.46, 0.0], [1.24, 0.1, 1.24])
        .shell(body, &[[0.3, -0.42, -0.74], [0.24, 0.1, -0.56], [0.56, -0.42, -0.36], [0.44, 0.17, -0.22], [0.6, -0.42, 0.4], [0.46, 0.2, 0.4], [0.42, -0.42, 0.78], [0.34, 0.17, 0.68]])
        .cylinder(steel, [0.16, 0.21, 0.2], [0.54, 0.05, 0.54])
        // Sights in armoured boxes, one with a hood.
        .slab(body, -0.42, -0.14, &[[0.12, -0.36], [0.42, -0.3], [0.42, 0.02], [0.12, 0.06]])
        .slant(Paint::Glass, [-0.28, 0.3, -0.345], [0.2, 0.15, 0.02], [-11.0, 0.0, 0.0])
        .cylinder(dark, [-0.28, 0.46, -0.12], [0.14, 0.08, 0.14])
        .cube(Paint::Canvas, [0.0, -0.1, 0.86], [0.7, 0.3, 0.22])
        .tube(dark, [-0.44, -0.24, 0.98], [0.44, -0.24, 0.98], 0.025)
        .tube(dark, [-0.44, 0.0, 0.98], [0.44, 0.0, 0.98], 0.025)
        .cube(mark(team), [0.0, 0.19, 0.55], [0.5, 0.02, 0.12]);
    for s in [-1.0f32, 1.0] {
        for k in 0..3 {
            t = t.tube(dark, [s * 0.52, -0.16, -0.3 + k as f32 * 0.14], [s * 0.7, -0.04, -0.4 + k as f32 * 0.14], 0.085).tube(Paint::Coral, [s * 0.7, -0.04, -0.4 + k as f32 * 0.14], [s * 0.704, -0.037, -0.403 + k as f32 * 0.14], 0.065);
        }
        t = t.figures("63", Vec3::new(s * 0.545, -0.1, 0.3), Vec3::NEG_Z * s, Vec3::new(-0.21 * s, 1.0, 0.0), 0.2);
    }
    let pivot = Kind::Carrier.spec().seats[1].pivot.to_array();
    out.push(piece(Role::Turret, Mount::Hull, pivot, t));
    out.push(piece(Role::Hatch { open: 1.8, seats: 0b10 }, Mount::Turret, [0.16, 0.22, 0.46], lid));
    out.push(piece(Role::Gun, Mount::Hull, pivot, BlockModel::new().shell(body, &[[0.17, -0.2, -0.56], [0.17, 0.12, -0.5], [0.13, -0.16, -0.86], [0.13, 0.08, -0.84]]).bore(dark, [0.1, 0.03, -0.88], 0.14, 0.05).cube(steel, [0.0, 0.14, -0.66], [0.1, 0.05, 0.22])));
    let mut barrel = BlockModel::new().bore(steel, [0.0, -0.03, -1.05], 0.5, 0.12).bore(steel, [0.0, -0.03, -1.5], 0.7, 0.075).cube(steel, [0.0, -0.03, -1.86], [0.12, 0.1, 0.14]).cube(Paint::Dark, [0.0, -0.03, -1.86], [0.125, 0.05, 0.05]).bore(Paint::Dark, [0.0, -0.03, -1.935], 0.01, 0.05);
    for k in 0..5 {
        barrel = barrel.bore(Paint::Polymer, [0.0, -0.03, -0.9 - k as f32 * 0.085], 0.025, 0.135);
    }
    out.push(piece(Role::Barrel(0.14), Mount::Gun, [0.0; 3], barrel));
    out
}

// ---------------------------------------------------------------------------------------------
// The field gun.

fn field_gun(team: u8) -> Vec<Piece> {
    let (body, dark, steel) = (coat(team), Paint::Polymer, Paint::Gunmetal);
    let mut m = BlockModel::new()
        // The axle and cradle, split trails with spades dug in, a seat for the layer.
        .axle(steel, [0.0, 0.5, 0.05], 1.7, 0.13)
        .cube(body, [0.0, 0.62, 0.05], [0.62, 0.22, 0.4])
        .cylinder(steel, [0.0, 0.78, 0.05], [0.44, 0.12, 0.44])
        .cube(body, [0.17, 0.92, 0.05], [0.08, 0.36, 0.34])
        .cube(body, [-0.17, 0.92, 0.05], [0.08, 0.36, 0.34]);
    for s in [-1.0f32, 1.0] {
        m = m
            .segment(body, [s * 0.24, 0.52, 0.2], [s * 0.95, 0.13, 2.1], 0.14)
            .segment(body, [s * 0.26, 0.6, 0.24], [s * 0.6, 0.4, 1.2], 0.08)
            .slant(Paint::Iron, [s * 0.98, 0.12, 2.16], [0.42, 0.36, 0.05], [-18.0, s * -20.0, 0.0])
            .tube(steel, [s * 0.84, 0.3, 1.7], [s * 1.02, 0.36, 1.78], 0.04)
            .cube(Paint::Iron, [s * 0.6, 0.35, 1.12], [0.19, 0.05, 0.12]);
    }
    // Shells ready to hand, spent cases thrown aside.
    m = m.cube(Paint::Oak, [-0.95, 0.12, 1.2], [0.5, 0.2, 0.8]).cube(Paint::Oak, [-0.95, 0.24, 0.84], [0.5, 0.05, 0.06]).cube(Paint::Oak, [-0.95, 0.24, 1.56], [0.5, 0.05, 0.06]);
    for k in 0..4 {
        let x = -1.12 + k as f32 * 0.115;
        m = m.bore(Paint::Copper, [x, 0.27, 1.32], 0.42, 0.1).cone(Paint::Gunmetal, [x, 0.27, 1.0], [0.095, 0.24, 0.095]).rotated([-90.0, 0.0, 0.0]);
    }
    m = m.slant(Paint::Copper, [0.86, 0.05, 1.3], [0.1, 0.1, 0.44], [0.0, 34.0, 0.0]).slant(Paint::Copper, [0.66, 0.05, 1.72], [0.1, 0.1, 0.44], [0.0, -52.0, 0.0]);
    let mut out = vec![piece(Role::Fixed, Mount::Hull, [0.0; 3], m)];
    for s in [-1.0f32, 1.0] {
        out.push(piece(Role::Fixed, Mount::Hull, [s * 0.94, 0.5, 0.05], wheel(0.5, 0.2, body, s > 0.0)));
    }
    // The shield: two leaves raked back, a slot for the barrel, a flap along the bottom.
    let mut t = BlockModel::new().cube(body, [0.0, -0.36, -0.3], [0.56, 0.26, 0.05]).slab(body, -0.24, 0.24, &[[0.34, -0.3], [0.34, -0.34], [0.62, -0.22], [0.62, -0.18]]);
    for s in [-1.0f32, 1.0] {
        t = t
            .shell_side(body, s, &[[0.17, -0.42, -0.36], [0.17, -0.42, -0.32], [0.2, 0.62, -0.18], [0.2, 0.62, -0.22], [0.84, -0.42, -0.14], [0.84, -0.42, -0.1], [0.72, 0.62, -0.02], [0.72, 0.62, -0.06], [0.88, 0.2, -0.02], [0.88, 0.2, -0.06]])
            .bolts([s * 0.26, 0.5, -0.24], [s * 0.66, 0.5, -0.1], 4)
            .bolts([s * 0.26, -0.32, -0.34], [s * 0.76, -0.32, -0.17], 4)
            .tube(steel, [s * 0.5, 0.2, -0.14], [s * 0.16, -0.05, 0.12], 0.04)
            // Handwheels to lay it with.
            .tube(steel, [s * 0.2, -0.12, 0.2], [s * 0.36, -0.12, 0.36], 0.03);
        for k in 0..10 {
            let (a, b) = (k as f32 / 10.0 * TAU, (k + 1) as f32 / 10.0 * TAU);
            t = t.tube(Paint::Iron, [s * 0.37, a.sin() * 0.12 - 0.12, 0.37 + a.cos() * 0.12], [s * 0.37, b.sin() * 0.12 - 0.12, 0.37 + b.cos() * 0.12], 0.024);
        }
    }
    t = t.roundel(team, Vec3::new(0.52, 0.12, -0.215), Vec3::new(0.33, 0.1, -1.0), 0.3).figures("3", Vec3::new(-0.52, 0.12, -0.215), Vec3::new(-1.0, 0.0, -0.33), Vec3::new(0.0, 1.0, 0.13), 0.26).cube(dark, [-0.26, 0.24, 0.02], [0.1, 0.12, 0.26]).cube(Paint::Glass, [-0.26, 0.24, 0.155], [0.07, 0.07, 0.01]);
    let pivot = Kind::FieldGun.spec().seats[0].pivot.to_array();
    out.push(piece(Role::Turret, Mount::Hull, pivot, t));
    out.push(piece(
        Role::Gun,
        Mount::Hull,
        pivot,
        BlockModel::new().cube(steel, [0.0, -0.15, -0.3], [0.2, 0.12, 1.4]).bore(body, [0.0, -0.2, -0.7], 1.3, 0.13).bore(body, [0.0, 0.16, -0.5], 0.9, 0.1).axle(steel, [0.0; 3], 0.34, 0.16),
    ));
    let mut barrel = BlockModel::new()
        .cube(steel, [0.0, 0.0, 0.42], [0.27, 0.27, 0.32])
        .cube(Paint::Iron, [0.0, 0.03, 0.6], [0.2, 0.2, 0.06])
        .tube(Paint::Iron, [0.13, 0.05, 0.5], [0.24, 0.16, 0.56], 0.03)
        .bore(body, [0.0, 0.0, -0.55], 1.7, 0.2)
        .bore(body, [0.0, 0.0, -1.9], 1.4, 0.145)
        .cube(steel, [0.0, 0.0, -2.62], [0.28, 0.17, 0.09])
        .cube(steel, [0.0, 0.0, -2.82], [0.26, 0.16, 0.08])
        .cube(steel, [0.0, 0.0, -2.72], [0.12, 0.15, 0.24])
        .bore(Paint::Dark, [0.0, 0.0, -2.865], 0.012, 0.09)
        .bore(mark(team), [0.0, 0.0, -2.2], 0.08, 0.15);
    for k in 0..2 {
        barrel = barrel.bore(Paint::Cream, [0.0, 0.0, -2.05 - k as f32 * 0.05], 0.022, 0.149);
    }
    out.push(piece(Role::Barrel(0.55), Mount::Gun, [0.0; 3], barrel));
    out
}

/// Half of a [`Shop::shell`]: the points as given on the side `s` is on.
trait Side {
    fn shell_side(self, paint: Paint, s: f32, points: &[[f32; 3]]) -> Self;
}

impl Side for BlockModel {
    fn shell_side(self, paint: Paint, s: f32, points: &[[f32; 3]]) -> Self {
        let points: Vec<[f32; 3]> = points.iter().map(|[x, y, z]| [s * x, *y, *z]).collect();
        self.hull_points(paint, &points)
    }
}

/// All of it put together at rest, for what only needs a picture (or its size).
#[cfg(test)]
fn assembled(kind: Kind, team: u8) -> Vec<Vec3> {
    let all = pieces(kind, team);
    let find = |role: Role| all.iter().find(|p| p.role == role).map_or(Vec3::ZERO, |p| p.at);
    let (turret, gun) = (find(Role::Turret), find(Role::Gun));
    all.iter()
        .filter(|p| p.role != Role::Aerial)
        .flat_map(|p| {
            let base = match p.on {
                Mount::Hull => Vec3::ZERO,
                Mount::Turret => turret,
                Mount::Gun => gun,
                Mount::Roof => turret + find(Role::Roof),
            };
            let points = p.model.parts.iter().flat_map(oz_core::model::part_points).chain(p.model.hulls.iter().flat_map(|h| h.points.clone())).collect::<Vec<_>>();
            points.into_iter().map(move |q| base + p.at + p.rot * q)
        })
        .collect()
}

/// One convex lump of a vehicle, as the planes round it.
#[cfg(test)]
pub(super) struct Solid {
    planes: Vec<(Vec3, f32)>,
    pub middle: Vec3,
}

#[cfg(test)]
impl Solid {
    fn round(points: &[Vec3]) -> Option<Self> {
        let middle = points.iter().sum::<Vec3>() / points.len().max(1) as f32;
        let mut planes: Vec<(Vec3, f32)> = Vec::new();
        for (i, a) in points.iter().enumerate() {
            for (j, b) in points.iter().enumerate().skip(i + 1) {
                for c in &points[j + 1..] {
                    let Some(n) = (*b - *a).cross(*c - *a).try_normalize() else { continue };
                    let n = if n.dot(middle - *a) > 0.0 { -n } else { n };
                    let d = n.dot(*a);
                    if points.iter().all(|p| n.dot(*p) < d + 0.004) && !planes.iter().any(|(m, e)| m.dot(n) > 0.9995 && (e - d).abs() < 0.01) {
                        planes.push((n, d));
                    }
                }
            }
        }
        (planes.len() > 3).then_some(Self { planes, middle })
    }

    /// How deep in it this is (outside: less than nothing).
    pub fn depth(&self, p: Vec3) -> f32 {
        -self.planes.iter().map(|(n, d)| n.dot(p) - d).fold(f32::MIN, f32::max)
    }
}

/// Everything solid about one of these, at rest and with its hatches out of the way.
#[cfg(test)]
pub(super) fn solids(kind: Kind) -> Vec<Solid> {
    let all = pieces(kind, 0);
    let find = |role: Role| all.iter().find(|p| p.role == role).map_or(Vec3::ZERO, |p| p.at);
    let (turret, gun) = (find(Role::Turret), find(Role::Gun));
    let mut out = Vec::new();
    for p in &all {
        if !matches!(p.role, Role::Fixed | Role::Turret | Role::Gun | Role::Roof | Role::Barrel(_) | Role::Wheel { .. }) {
            continue;
        }
        let base = p.at + match p.on {
            Mount::Hull => Vec3::ZERO,
            Mount::Turret => turret,
            Mount::Gun => gun,
            Mount::Roof => turret + find(Role::Roof),
        };
        let lumps = p.model.parts.iter().map(oz_core::model::part_points).chain(p.model.hulls.iter().map(|h| h.points.clone()));
        for points in lumps {
            let points: Vec<Vec3> = points.into_iter().map(|q| base + p.rot * q).collect();
            let (lo, hi) = points.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), q| (lo.min(*q), hi.max(*q)));
            // (Rods, handles, bolts: nobody minds those.)
            let mut size = (hi - lo).to_array();
            size.sort_by(f32::total_cmp);
            if size[1] > 0.12 {
                out.extend(Solid::round(&points));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vehicles_fill_their_boxes() {
        for kind in [Kind::Jeep, Kind::Tank, Kind::Carrier, Kind::Scout, Kind::Gunship, Kind::Transport, Kind::Jet] {
            // The hull, not the barrel sticking out in front.
            let hull: Vec<Vec3> = pieces(kind, 0).iter().filter(|p| p.role == Role::Fixed && p.on == Mount::Hull && p.at == Vec3::ZERO).flat_map(|p| p.model.parts.iter().flat_map(oz_core::model::part_points).chain(p.model.hulls.iter().flat_map(|h| h.points.clone())).collect::<Vec<_>>()).collect();
            let (lo, hi) = hull.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
            let half = kind.spec().half;
            // (Wings are not solid: you can walk under them.)
            let wide = if matches!(kind, Kind::Jet | Kind::Gunship) { half.x } else { (hi.x - lo.x) * 0.5 };
            for (drawn, solid) in [(wide, half.x), ((hi.z - lo.z) * 0.5, half.z)] {
                assert!((drawn - solid).abs() < 0.3, "{kind:?}: drawn {drawn:.2}, solid {solid:.2}");
            }
            let all = assembled(kind, 1);
            let low = all.iter().map(|p| p.y).fold(f32::MAX, f32::min);
            assert!((-0.03..0.06).contains(&low), "{kind:?} does not stand on the ground: {low}");
        }
    }

    #[test]
    fn a_track_goes_round_in_one_loop() {
        // Each run ends where the next begins, once moved on by a link.
        let runs = track(1.0, Vec2::new(-2.5, 0.68), Vec2::new(2.56, 0.7), [-1.86, 1.96]);
        assert_eq!(runs.len(), 6);
        let links: usize = runs.iter().map(|r| r.model.parts.len() / 5).sum();
        assert!((60..90).contains(&links), "{links} links");
        for run in &runs {
            for part in &run.model.parts {
                let at = run.at + part.pos;
                assert!(at.y > 0.0 && at.y < 1.2 && at.z.abs() < 3.1, "a link at {at}");
            }
        }
    }

    #[test]
    fn everything_turns_to_soot() {
        for kind in [Kind::Jeep, Kind::Tank, Kind::Carrier, Kind::Scout, Kind::Gunship, Kind::Transport, Kind::Jet] {
            for p in pieces(kind, 0) {
                assert!(charred(p.model).parts.iter().all(|p| !p.paint.unlit()));
            }
        }
    }
}
