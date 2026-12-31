//! What flies: three helicopters and a jump jet, piece by piece (see [`super::machines`]).

use super::machines::{Mount, Piece, Role, Shop, coat, machine_gun, mark, piece};
use bevy::math::{Quat, Vec3};
use oz_core::model::{BlockModel, Paint};
use oz_sim::war::vehicle::Kind;
use std::f32::consts::{PI, TAU};

/// Where a pilot's hands go: the lever beside the seat and the stick between the knees, from
/// the seat.
pub const LEVER: Vec3 = Vec3::new(-0.27, 0.62, -0.12);
pub const STICK: Vec3 = Vec3::new(0.03, 0.74, -0.42);

/// A rounded body through rings of `[z, middle height, half width, half height]`; `square` from
/// 1 (round) down towards 0 (boxy).
fn body(mut m: BlockModel, paint: Paint, square: f32, rings: &[[f32; 4]]) -> BlockModel {
    const N: usize = 14;
    let ring = |[z, y, w, h]: [f32; 4]| {
        (0..N).map(move |k| {
            let (s, c) = ((k as f32 + 0.5) / N as f32 * TAU).sin_cos();
            [c.signum() * c.abs().powf(square) * w, y + s.signum() * s.abs().powf(square) * h, z]
        })
    };
    for pair in rings.windows(2) {
        let points: Vec<[f32; 3]> = ring(pair[0]).chain(ring(pair[1])).collect();
        m = m.hull_points(paint, &points);
    }
    m
}

/// Something flat (a wing, a fin): a top view (or side view) with a thickness.
fn wing(m: BlockModel, paint: Paint, corners: &[[f32; 3]], out: Vec3, thick: f32) -> BlockModel {
    let points: Vec<[f32; 3]> = corners.iter().flat_map(|c| [Vec3::from(*c) + out * thick * 0.5, Vec3::from(*c) - out * thick * 0.5]).map(|p| p.to_array()).collect();
    m.hull_points(paint, &points)
}

/// A rotor about Y (or, `tail`, about X): hub, grips and blades that droop a little.
fn rotor(blades: usize, long: f32, wide: f32, tail: bool) -> BlockModel {
    let mut m = BlockModel::new();
    let up = if tail { Vec3::X } else { Vec3::Y };
    m = if tail { m.axle(Paint::Gunmetal, [0.0; 3], 0.14, wide * 1.6) } else { m.cylinder(Paint::Gunmetal, [0.0, 0.0, 0.0], [wide * 1.5, 0.16, wide * 1.5]).cylinder(Paint::Iron, [0.0, 0.12, 0.0], [wide * 0.8, 0.1, wide * 0.8]) };
    for k in 0..blades {
        let a = k as f32 / blades as f32 * TAU;
        let out = if tail { Vec3::new(0.0, a.sin(), a.cos()) } else { Vec3::new(a.sin(), 0.0, a.cos()) };
        let side = up.cross(out);
        let at = |d: f32| out * d - up * (d / long).powi(2) * long * if tail { 0.0 } else { 0.035 };
        m = m.tube(Paint::Iron, at(0.05).to_array(), at(long * 0.17).to_array(), wide * 0.32);
        // The blade in two lengths, a hair of pitch on it, its tip painted.
        for (from, to, paint) in [(0.14, 0.55, Paint::Polymer), (0.549, 0.93, Paint::Polymer), (0.93, 1.0, Paint::Mustard)] {
            let points: Vec<[f32; 3]> = [from, to]
                .into_iter()
                .flat_map(|f| {
                    let c = at(f * long);
                    let pitch = up * wide * 0.07;
                    [c + side * wide * 0.5 + pitch, c - side * wide * 0.5 - pitch, c + side * wide * 0.15 + pitch * 0.4 + up * wide * 0.1, c - side * wide * 0.3 - pitch * 0.6 - up * wide * 0.04]
                })
                .map(|p| p.to_array())
                .collect();
            m = m.hull_points(paint, &points);
        }
    }
    m
}

/// The swashplate and links under a main rotor.
fn mast(m: BlockModel, from: f32, to: f32, wide: f32) -> BlockModel {
    let mid = (from + to) * 0.5;
    let mut m = m.cylinder(Paint::Gunmetal, [0.0, mid, 0.0], [wide, to - from, wide]).cylinder(Paint::Iron, [0.0, mid, 0.0], [wide * 2.6, 0.05, wide * 2.6]);
    for k in 0..4 {
        let (s, c) = (k as f32 * TAU / 4.0 + 0.4).sin_cos();
        m = m.tube(Paint::Iron, [s * wide * 1.1, mid, c * wide * 1.1], [s * wide * 0.9, to, c * wide * 0.9], 0.03);
    }
    m
}

/// A seat like the jeep's, its floor at `at`.
fn chair(m: BlockModel, [x, y, z]: [f32; 3]) -> BlockModel {
    m.cube(Paint::Polymer, [x, y + 0.2, z + 0.12], [0.4, 0.24, 0.36])
        .slab(Paint::Canvas, x - 0.22, x + 0.22, &[[y + 0.3, z - 0.12], [y + 0.36, z - 0.14], [y + 0.36, z + 0.3], [y + 0.3, z + 0.3]])
        .slab(Paint::Canvas, x - 0.22, x + 0.22, &[[y + 0.36, z + 0.24], [y + 1.02, z + 0.36], [y + 1.02, z + 0.44], [y + 0.36, z + 0.34]])
        .cube(Paint::Rubber, [x, y + 1.12, z + 0.42], [0.22, 0.18, 0.08])
}

/// Its levers: one beside the seat, one between the knees.
fn levers(m: BlockModel, at: Vec3) -> BlockModel {
    let (l, s) = (at + LEVER, at + STICK);
    m.tube(Paint::Gunmetal, [l.x, at.y + 0.12, l.z + 0.4], l.to_array(), 0.035)
        .tube(Paint::Rubber, (l + Vec3::new(0.0, -0.035, 0.07)).to_array(), (l + Vec3::new(0.0, 0.02, -0.04)).to_array(), 0.05)
        .tube(Paint::Gunmetal, [s.x, at.y + 0.02, s.z - 0.04], s.to_array(), 0.03)
        .tube(Paint::Rubber, (s - Vec3::Y * 0.08).to_array(), (s + Vec3::Y * 0.04).to_array(), 0.05)
}

/// Red to port, green to starboard: lit while somebody is at the controls. And a red beacon.
fn lights(out: &mut Vec<Piece>, wide: f32, high: f32, z: f32, beacon: [f32; 3]) {
    out.push(piece(Role::HeadLamp, Mount::Hull, [0.0; 3], BlockModel::new().cube(Paint::Red, [-wide, high, z], [0.07, 0.07, 0.12]).cube(Paint::Green, [wide, high, z], [0.07, 0.07, 0.12])));
    out.push(piece(Role::Beacon, Mount::Hull, beacon, BlockModel::new().cylinder(Paint::Red, [0.0; 3], [0.11, 0.1, 0.11])));
}

pub(super) fn scout(team: u8) -> Vec<Piece> {
    let (skin, dark, steel) = (coat(team), Paint::Polymer, Paint::Gunmetal);
    let spec = Kind::Scout.spec();
    let mut m = BlockModel::new();
    // Glass under your feet in front, a floor, the back of an egg behind the seats.
    m = body(m, Paint::Glass, 0.8, &[[-1.99, 0.78, 0.18, 0.12], [-1.84, 0.78, 0.4, 0.26], [-1.5, 0.76, 0.58, 0.34], [-1.2, 0.72, 0.64, 0.3]]);
    m = m.shell(skin, &[[0.64, 0.4, -1.2], [0.64, 0.56, -1.2], [0.66, 0.4, 0.5], [0.66, 0.56, 0.5], [0.4, 0.32, -1.1], [0.4, 0.32, 0.5]]);
    m = body(m, skin, 0.72, &[[0.4, 1.18, 0.68, 0.84], [0.8, 1.2, 0.68, 0.82], [1.3, 1.34, 0.5, 0.62], [1.7, 1.46, 0.32, 0.4], [2.0, 1.5, 0.2, 0.24]]);
    m = body(m, skin, 0.75, &[[-1.0, 2.02, 0.5, 0.05], [-0.7, 2.05, 0.62, 0.1], [0.4, 2.08, 0.62, 0.12], [0.9, 2.02, 0.5, 0.12]]);
    // The gearbox hump with its intake, and the exhaust.
    m = body(m, skin, 0.7, &[[-0.45, 2.2, 0.16, 0.08], [-0.15, 2.26, 0.27, 0.16], [0.6, 2.24, 0.28, 0.18], [1.35, 2.0, 0.2, 0.16]]);
    m = m.bore(dark, [0.0, 2.27, -0.42], 0.1, 0.2).tube(Paint::Rust, [0.0, 1.72, 1.5], [0.0, 1.86, 1.92], 0.2).tube(Paint::Dark, [0.0, 1.862, 1.93], [0.0, 1.866, 1.94], 0.16);
    m = mast(m, 2.3, 2.62, 0.09);
    // Frames of the windscreen and the doorways.
    for s in [-1.0f32, 1.0] {
        m = m
            .tube(skin, [s * 0.5, 0.98, -1.56], [s * 0.42, 1.98, -0.96], 0.05)
            .tube(skin, [s * 0.63, 0.55, -1.16], [s * 0.6, 1.98, -0.74], 0.06)
            .tube(skin, [s * 0.64, 0.5, 0.42], [s * 0.6, 2.0, 0.38], 0.08)
            // The benches, a step under each, guns slung below their front ends.
            .cube(dark, [s * 0.92, 0.58, 0.32], [0.42, 0.05, 1.5])
            .cube(Paint::Canvas, [s * 0.92, 0.615, 0.32], [0.38, 0.03, 1.42])
            .tube(steel, [s * 0.6, 0.42, -0.3], [s * 1.02, 0.55, -0.3], 0.05)
            .tube(steel, [s * 0.6, 0.42, 0.9], [s * 1.02, 0.55, 0.9], 0.05)
            .tube(steel, [s * 0.6, 0.52, -0.62], [s * 0.98, 0.48, -0.62], 0.07)
            .cube(steel, [s * 0.95, 0.45, -0.62], [0.17, 0.2, 0.5])
            .cube(Paint::Olive, [s * 0.76, 0.42, -0.5], [0.2, 0.24, 0.3])
            .bore(steel, [s * 0.95, 0.45, -1.02], 0.3, 0.17)
            .bore(Paint::Iron, [s * 0.95, 0.45, -1.62], 0.04, 0.15)
            .bore(Paint::Iron, [s * 0.95, 0.45, -1.3], 0.04, 0.15)
            // Skids on bent legs.
            .tube(dark, [s * 0.84, 0.05, -1.5], [s * 0.84, 0.05, 1.35], 0.09)
            .tube(dark, [s * 0.84, 0.05, -1.48], [s * 0.82, 0.24, -1.74], 0.085)
            .tube(skin, [s * 0.4, 0.42, -0.75], [s * 0.84, 0.08, -0.85], 0.075)
            .tube(skin, [s * 0.4, 0.42, 0.62], [s * 0.84, 0.08, 0.72], 0.075)
            .tube(dark, [s * 0.86, 0.2, -0.75], [s * 0.86, 0.2, 0.75], 0.04)
            .roundel(team, Vec3::new(s * 0.68, 1.28, 0.66), Vec3::X * s, 0.36)
            .figures("27", Vec3::new(s * 0.645, 1.36, 1.02), Vec3::new(-0.36, 0.0, -1.0) * s, Vec3::Y, 0.2);
        for k in 0..6 {
            let (a, b) = (k as f32 * TAU / 6.0).sin_cos();
            m = m.bore(Paint::Gunmetal, [s * 0.95 + a * 0.048, 0.45 + b * 0.048, -1.52], 0.86, 0.034);
        }
    }
    // A bar across the windscreen, the dials on their stalk, seats, sticks.
    m = m
        .tube(skin, [0.0, 1.06, -1.66], [0.0, 1.99, -1.0], 0.04)
        .tube(skin, [-0.44, 1.98, -0.97], [0.44, 1.98, -0.97], 0.05)
        .slab(dark, -0.14, 0.14, &[[0.5, -1.36], [1.12, -1.3], [1.14, -1.12], [0.5, -1.08]])
        .cube(Paint::Screen, [0.0, 1.03, -1.1], [0.2, 0.12, 0.02])
        .cube(Paint::Glow, [0.05, 0.92, -1.1], [0.05, 0.02, 0.02])
        .cube(mark(team), [0.0, 2.185, 0.75], [0.5, 0.02, 0.16])
        .tube(dark, [0.18, 2.12, -0.6], [0.18, 2.36, -0.56], 0.016);
    for seat in &spec.seats[..2] {
        m = levers(chair(m, seat.at.to_array()), seat.at);
    }
    let mut out = vec![piece(Role::Fixed, Mount::Hull, [0.0; 3], m)];
    // The tail: a thin boom, fins above and below it, a plane across.
    let mut t = body(BlockModel::new(), skin, 0.9, &[[-0.15, 0.0, 0.2, 0.22], [0.5, 0.03, 0.13, 0.14], [2.55, 0.14, 0.08, 0.08]]);
    t = wing(t, skin, &[[0.03, 0.15, 2.15], [0.03, 0.15, 2.6], [0.03, 1.02, 2.92], [0.03, 1.02, 2.62]], Vec3::X, 0.06);
    t = wing(t, skin, &[[0.03, 0.12, 2.2], [0.03, 0.12, 2.62], [0.03, -0.55, 2.86], [0.03, -0.55, 2.62]], Vec3::X, 0.05);
    t = wing(t, skin, &[[-0.95, 0.99, 2.62], [-0.95, 0.99, 2.92], [0.95, 0.99, 2.92], [0.95, 0.99, 2.62]], Vec3::Y, 0.05);
    for s in [-1.0f32, 1.0] {
        t = t.cube(mark(team), [s * 0.94, 0.99, 2.77], [0.05, 0.3, 0.34]).cube(mark(team), [s * 0.09, 0.09, 1.62], [0.025, 0.12, 0.34]);
    }
    t = t.tube(steel, [-0.02, 0.14, 2.5], [-0.17, 0.14, 2.5], 0.09).tube(dark, [0.0, -0.5, 2.8], [0.0, -0.66, 2.98], 0.03);
    out.push(piece(Role::Fixed, Mount::Hull, [0.0, 1.5, 2.0], t));
    out.push(piece(Role::Rotor { rate: 30.0, tail: false }, Mount::Hull, [0.0, 2.68, 0.0], rotor(5, 4.15, 0.2, false)));
    out.push(piece(Role::Rotor { rate: 58.0, tail: true }, Mount::Hull, [-0.2, 1.64, 4.5], rotor(4, 0.62, 0.1, true)));
    lights(&mut out, 0.72, 1.6, 0.62, [0.0, 1.8, 1.15]);
    out
}

pub(super) fn gunship(team: u8) -> Vec<Piece> {
    let (skin, dark, steel) = (coat(team), Paint::Polymer, Paint::Gunmetal);
    let spec = Kind::Gunship.spec();
    let mut m = BlockModel::new();
    // Narrow as they come: nose, two cockpits one above the other, engines on its shoulders.
    m = body(m, skin, 0.62, &[[-2.98, 1.12, 0.2, 0.2], [-2.7, 1.12, 0.36, 0.34], [-2.0, 1.2, 0.46, 0.46], [-1.0, 1.3, 0.5, 0.6], [0.5, 1.45, 0.56, 0.8], [2.0, 1.6, 0.5, 0.68], [3.0, 1.74, 0.3, 0.4]]);
    let glass = |m: BlockModel, z: [f32; 4], low: f32, top: f32, w: f32| {
        let m = m.shell(Paint::Glass, &[[w, low, z[0]], [w * 0.8, top, z[1]], [w * 0.8, top, z[2]], [w, low, z[3]], [w, low - 0.1, z[0]], [w, low - 0.1, z[3]]]);
        let mut m = m;
        for s in [-1.0f32, 1.0] {
            for (a, b) in [([w, low, z[0]], [w * 0.8, top, z[1]]), ([w * 0.8, top, z[1]], [w * 0.8, top, z[2]]), ([w * 0.8, top, z[2]], [w, low, z[3]]), ([w, low, z[0]], [w, low, z[3]]), ([w, low, (z[1] + z[2]) * 0.5], [w * 0.8, top, (z[1] + z[2]) * 0.5])] {
                m = m.tube(skin, [s * a[0], a[1], a[2]], [s * b[0], b[1], b[2]], 0.05);
            }
        }
        m.tube(skin, [-w * 0.8, top, z[1]], [w * 0.8, top, z[1]], 0.05).tube(skin, [-w * 0.8, top, z[2]], [w * 0.8, top, z[2]], 0.05).tube(skin, [-w, low, z[0]], [w, low, z[0]], 0.05)
    };
    // Each cockpit has its own canopy; under it a dark tub, the back of a seat, a panel.
    let canopies = [glass(BlockModel::new(), [-1.0, -0.62, 0.2, 0.62], 1.92, 2.48, 0.46), glass(BlockModel::new(), [-2.35, -1.85, -1.1, -0.75], 1.52, 2.02, 0.44)];
    for (y, z, long) in [(1.925, -0.16, 1.2), (1.525, -1.5, 1.2)] {
        m = m
            .cube(Paint::Dark, [0.0, y - 0.03, z], [0.78, 0.06, long])
            .cube(dark, [0.0, y + 0.13, z + 0.4], [0.4, 0.3, 0.09])
            .cube(Paint::Olive, [0.0, y + 0.32, z + 0.42], [0.22, 0.12, 0.08])
            .slant(dark, [0.0, y + 0.08, z - long * 0.42], [0.5, 0.18, 0.12], [24.0, 0.0, 0.0])
            .slant(Paint::Screen, [0.0, y + 0.1, z - long * 0.42 + 0.066], [0.36, 0.1, 0.01], [24.0, 0.0, 0.0]);
        for s in [-1.0f32, 1.0] {
            m = m.cube(skin, [s * 0.42, y - 0.02, z], [0.07, 0.1, long]);
        }
    }
    // Steps up its sides, and rails to hold on to.
    for s in [-1.0f32, 1.0] {
        for (x, y, z) in [(0.6, 0.7, -0.33), (0.6, 1.28, -0.07), (0.6, 0.98, -0.98), (0.54, 0.62, -1.63)] {
            m = m.cube(steel, [s * x, y - 0.02, z], [0.24, 0.035, 0.24]).cube(dark, [s * (x - 0.06), y - 0.09, z], [0.1, 0.1, 0.05]);
        }
        m = m.tube(steel, [s * 0.5, 1.84, -0.7], [s * 0.5, 1.84, 0.3], 0.03);
    }
    // Sights in a ball on the nose.
    m = m
        .cylinder(steel, [0.0, 1.38, -2.72], [0.44, 0.2, 0.44])
        .cylinder(dark, [0.0, 1.5, -2.72], [0.4, 0.16, 0.4])
        .cube(Paint::Glass, [0.09, 1.5, -2.915], [0.14, 0.11, 0.03])
        .cube(Paint::Glass, [-0.1, 1.5, -2.915], [0.1, 0.11, 0.03])
        .slant(dark, [0.0, 1.62, -2.42], [0.02, 0.05, 0.3], [-10.0, 0.0, 0.0]);
    m = body(m, skin, 0.6, &[[0.4, 2.3, 0.3, 0.2], [0.9, 2.4, 0.4, 0.32], [2.0, 2.3, 0.34, 0.3], [2.8, 2.02, 0.2, 0.2]]);
    m = mast(m, 2.6, 3.42, 0.13);
    for s in [-1.0f32, 1.0] {
        // An engine: intake with a dust filter, cowling, a cooled exhaust turned out.
        let mut e = body(BlockModel::new(), skin, 0.6, &[[0.25, 2.12, 0.2, 0.22], [0.45, 2.12, 0.29, 0.3], [1.7, 2.1, 0.29, 0.3], [2.1, 2.08, 0.22, 0.24]]);
        for h in &mut e.hulls {
            h.points.iter_mut().for_each(|p| p.x += s * 0.68);
        }
        m.hulls.append(&mut e.hulls);
        m = m
            .bore(dark, [s * 0.68, 2.12, 0.23], 0.06, 0.34)
            .bore(Paint::Dark, [s * 0.68, 2.12, 0.2], 0.03, 0.26)
            .tube(Paint::Rust, [s * 0.7, 2.08, 2.0], [s * 0.86, 2.14, 2.42], 0.34)
            .tube(Paint::Dark, [s * 0.861, 2.141, 2.424], [s * 0.864, 2.142, 2.43], 0.27)
            .bolts([s * 0.975, 2.2, 0.6], [s * 0.975, 2.2, 1.6], 6)
            // Stub wing: a pod of nineteen rockets, a rail of missiles, a decoy box.
            .shell_box(skin, s, [0.5, 1.75], [1.36, 1.28], [0.3, 1.15], 0.09)
            .cube(steel, [s * 1.4, 1.2, 0.7], [0.08, 0.14, 0.5])
            .bore(Paint::Olive, [s * 1.4, 0.98, 0.7], 1.5, 0.42)
            .bore(steel, [s * 1.4, 0.98, -0.02], 0.08, 0.43)
            .bore(Paint::Dark, [s * 1.4, 0.98, -0.066], 0.02, 0.37)
            .bore(Paint::Dark, [s * 1.4, 0.98, 1.46], 0.02, 0.34)
            .cube(steel, [s * 1.78, 1.24, 0.7], [0.05, 0.3, 0.9])
            // Wheels on trailing legs.
            .tube(skin, [s * 0.5, 0.95, -1.35], [s * 0.88, 0.34, -0.9], 0.12)
            .tube(steel, [s * 0.52, 1.1, -0.7], [s * 0.86, 0.42, -0.88], 0.07)
            .tyre(Paint::Rubber, [s * 0.94, 0.3, -0.9], 0.3, 0.17, 0.05)
            .axle(skin, [s * 1.0, 0.3, -0.9], 0.08, 0.3)
            .axle(Paint::Iron, [s * 1.03, 0.3, -0.9], 0.05, 0.1)
            // Armour beside the cockpits, a step, whose it is.
            .slant(skin, [s * 0.565, 1.72, -0.2], [0.05, 0.42, 1.05], [0.0, 0.0, s * 4.0])
            .cube(dark, [s * 0.55, 1.05, -1.5], [0.12, 0.04, 0.2])
            .roundel(team, Vec3::new(s * 0.565, 1.5, 1.35), Vec3::X * s, 0.46)
            .figures("88", Vec3::new(s * 0.555, 1.5, 0.75), Vec3::NEG_Z * s, Vec3::Y, 0.3)
            .cube(mark(team), [s * 1.13, 1.375, 0.72], [0.16, 0.02, 0.7]);
        for (dy, dz) in [(0.12, 0.0), (-0.12, 0.05)] {
            m = m.bore(Paint::Tan, [s * 1.9, 1.24 + dy, 0.66 + dz], 1.15, 0.13).part(oz_core::model::Shape::Shard, Paint::Glass, [s * 1.9, 1.24 + dy, 0.08 + dz], [0.12, 0.12, 0.16]).cube(Paint::Tan, [s * 1.9, 1.24 + dy, 1.12 + dz], [0.3, 0.02, 0.16]).cube(Paint::Tan, [s * 1.9, 1.24 + dy, 1.12 + dz], [0.02, 0.3, 0.16]);
        }
        for k in 0..7 {
            let (a, b) = if k == 0 { (0.0, 0.0) } else { (k as f32 * TAU / 6.0).sin_cos() };
            m = m.bore(Paint::Coral, [s * 1.4 + a * 0.12, 0.98 + b * 0.12, -0.08], 0.03, 0.085);
        }
    }
    let _ = spec;
    let mut out = vec![piece(Role::Fixed, Mount::Hull, [0.0; 3], m)];
    // The boom, a swept fin, a plane at its foot, the tail wheel.
    let mut t = body(BlockModel::new(), skin, 0.75, &[[-0.2, 0.0, 0.32, 0.4], [0.8, 0.06, 0.2, 0.25], [2.9, 0.16, 0.13, 0.17], [3.2, 0.2, 0.1, 0.16]]);
    t = wing(t, skin, &[[0.0, 0.2, 2.35], [0.0, 0.2, 3.25], [0.0, 1.75, 3.95], [0.0, 1.75, 3.45]], Vec3::X, 0.14);
    t = wing(t, skin, &[[-1.35, 0.22, 2.75], [-1.35, 0.22, 3.15], [1.35, 0.22, 3.15], [1.35, 0.22, 2.65]], Vec3::Y, 0.07);
    t = t.tube(skin, [0.0, 0.0, 2.7], [0.0, -1.3, 2.95], 0.1).tyre(Paint::Rubber, [0.0, -1.51, 2.98], 0.23, 0.13, 0.04).axle(skin, [0.0, -1.51, 2.98], 0.16, 0.2).tube(steel, [0.05, 1.5, 3.6], [0.24, 1.5, 3.6], 0.12).tube(dark, [0.0, 0.3, 0.9], [0.0, 0.62, 1.0], 0.02);
    for s in [-1.0f32, 1.0] {
        t = t.cube(mark(team), [s * 1.2, 0.22, 2.93], [0.24, 0.085, 0.42]).figures("88", Vec3::new(s * 0.075, 0.95, 3.25), Vec3::NEG_Z * s, Vec3::Y, 0.34).slant(mark(team), [s * 0.073, 1.62, 3.66], [0.02, 0.12, 0.46], [0.0, 0.0, 0.0]);
    }
    out.push(piece(Role::Fixed, Mount::Hull, [0.0, 1.74, 3.0], t));
    out.push(piece(Role::Rotor { rate: 24.0, tail: false }, Mount::Hull, [0.0, 3.5, 0.0], rotor(4, 5.5, 0.32, false)));
    out.push(piece(Role::Rotor { rate: 46.0, tail: true }, Mount::Hull, [0.28, 3.24, 6.6], rotor(4, 0.95, 0.15, true)));
    // The lids of both cockpits tip over.
    for (seat, (lid, (y, z, wide))) in canopies.into_iter().zip([(1.92, -0.19, 0.46), (1.52, -1.55, 0.44)]).enumerate() {
        out.push(piece(Role::Canopy { wide, open: 1.65, seat }, Mount::Hull, [0.0, y, z], super::machines::from(lid, Vec3::new(0.0, y, z))));
    }
    // The gun under the chin.
    let pivot = Kind::Gunship.spec().seats[1].pivot.to_array();
    out.push(piece(Role::Turret, Mount::Hull, pivot, BlockModel::new().cylinder(steel, [0.0, 0.12, 0.0], [0.42, 0.16, 0.42]).cube(dark, [0.15, -0.02, 0.0], [0.06, 0.22, 0.26]).cube(dark, [-0.15, -0.02, 0.0], [0.06, 0.22, 0.26])));
    out.push(piece(Role::Gun, Mount::Hull, pivot, BlockModel::new().cube(steel, [0.0, -0.02, 0.02], [0.2, 0.18, 0.62]).axle(Paint::Iron, [0.0, -0.02, 0.0], 0.34, 0.1).cube(Paint::Olive, [0.0, 0.03, 0.26], [0.16, 0.14, 0.2])));
    let mut barrel = BlockModel::new().bore(steel, [0.0, -0.02, -0.72], 0.95, 0.07).bore(steel, [0.0, -0.02, -0.42], 0.26, 0.12).bore(dark, [0.0, -0.02, -1.22], 0.16, 0.11).bore(Paint::Dark, [0.0, -0.02, -1.305], 0.012, 0.05);
    for k in 0..4 {
        barrel = barrel.bore(dark, [0.0, -0.02, -0.58 - k as f32 * 0.07], 0.025, 0.11);
    }
    out.push(piece(Role::Barrel(0.1), Mount::Gun, [0.0; 3], barrel));
    lights(&mut out, 1.79, 1.42, 0.7, [0.0, 2.75, 1.3]);
    out
}

pub(super) fn transport(team: u8) -> Vec<Piece> {
    let (skin, dark, steel) = (coat(team), Paint::Polymer, Paint::Gunmetal);
    let spec = Kind::Transport.spec();
    let mut m = BlockModel::new();
    // A nose with windows all over it.
    m = body(m, skin, 0.55, &[[-3.92, 1.0, 0.5, 0.3], [-3.6, 1.06, 0.94, 0.52], [-3.0, 1.14, 1.2, 0.68], [-1.75, 1.18, 1.3, 0.7]]);
    m = m.shell(skin, &[[1.3, 1.8, -1.75], [1.22, 1.72, -2.6], [1.08, 2.58, -1.75], [0.96, 2.52, -2.35], [0.86, 2.72, -1.75], [0.7, 2.64, -2.35]]);
    m = m.shell(Paint::Glass, &[[1.1, 1.55, -3.2], [0.94, 2.5, -2.36], [1.21, 1.6, -2.3], [1.05, 2.5, -2.2], [0.9, 1.4, -3.5], [0.7, 2.6, -2.36]]);
    // The deck under the cabin, the roof over it, open sides between.
    m = m
        .slab(skin, -1.3, 1.3, &[[0.5, -1.76], [0.72, -1.76], [0.72, 1.7], [0.5, 1.7]])
        .cube(Paint::Iron, [0.0, 0.725, 0.0], [2.4, 0.015, 3.3])
        .shell(skin, &[[1.12, 2.55, -1.8], [0.8, 2.8, -1.8], [1.12, 2.55, 1.75], [0.8, 2.8, 1.75], [1.12, 2.48, -1.8], [1.12, 2.48, 1.75]])
        .cube(dark, [0.0, 1.62, -1.74], [2.1, 1.75, 0.05])
        .cube(dark, [0.0, 1.62, 1.72], [2.1, 1.75, 0.05])
        .cube(Paint::Canvas, [0.0, 1.62, 1.68], [1.9, 1.5, 0.03])
        .cube(Paint::Red, [0.0, 2.46, 0.4], [0.24, 0.03, 0.12]);
    // Behind it: tanks, bays, narrowing to the boom.
    m = body(m, skin, 0.55, &[[1.74, 1.64, 1.3, 1.14], [2.4, 1.68, 1.18, 1.06], [3.3, 1.86, 0.7, 0.76], [3.92, 1.98, 0.42, 0.5]]);
    // The engine deck: gearbox, two engines, a cooler.
    m = body(m, skin, 0.6, &[[-1.5, 2.88, 0.3, 0.1], [-0.9, 3.0, 0.5, 0.26], [0.6, 3.02, 0.55, 0.3], [2.2, 2.86, 0.4, 0.24], [2.9, 2.66, 0.2, 0.16]]);
    m = mast(m, 3.25, 3.72, 0.16);
    for s in [-1.0f32, 1.0] {
        let mut e = body(BlockModel::new(), skin, 0.6, &[[-0.55, 2.98, 0.2, 0.2], [-0.35, 2.98, 0.27, 0.27], [1.3, 2.96, 0.27, 0.27], [1.75, 2.94, 0.2, 0.21]]);
        for h in &mut e.hulls {
            h.points.iter_mut().for_each(|p| p.x += s * 0.72);
        }
        m.hulls.append(&mut e.hulls);
        m = m
            .bore(dark, [s * 0.72, 2.98, -0.57], 0.05, 0.32)
            .bore(Paint::Dark, [s * 0.72, 2.98, -0.6], 0.03, 0.24)
            .tube(Paint::Rust, [s * 0.74, 2.94, 1.68], [s * 0.94, 2.98, 2.1], 0.32)
            .tube(Paint::Dark, [s * 0.942, 2.981, 2.105], [s * 0.945, 2.982, 2.11], 0.25)
            // Posts of the doorway; the door slid back along its rail; a grab rope.
            .tube(skin, [s * 1.28, 0.7, -1.74], [s * 1.12, 2.54, -1.74], 0.1)
            .tube(skin, [s * 1.28, 0.7, 1.7], [s * 1.12, 2.54, 1.7], 0.1)
            .tube(steel, [s * 1.16, 2.5, -1.7], [s * 1.16, 2.5, 3.0], 0.045)
            .slant(skin, [s * 1.36, 1.64, 2.42], [0.06, 1.5, 1.35], [0.0, s * -2.0, s * 7.0])
            .slant(Paint::Glass, [s * 1.375, 1.95, 2.42], [0.06, 0.5, 0.42], [0.0, s * -2.0, s * 7.0])
            .slant(Paint::Iron, [s * 1.4, 1.6, 1.86], [0.05, 0.16, 0.04], [0.0, 0.0, s * 7.0])
            .tube(Paint::Canvas, [s * 1.1, 2.44, -0.4], [s * 1.12, 2.1, 0.65], 0.03)
            .tube(Paint::Canvas, [s * 1.12, 2.1, 0.65], [s * 1.1, 2.44, 1.5], 0.03)
            // The gun's bracket, out of the door on an arm; ammunition by the gunner's feet.
            .tube(steel, [s * 1.2, 0.72, -1.05], [s * 1.38, 1.5, -1.05], 0.08)
            .tube(steel, [s * 1.24, 0.74, -1.4], [s * 1.37, 1.36, -1.07], 0.05)
            .cylinder(Paint::Iron, [s * 1.38, 1.58, -1.05], [0.13, 0.2, 0.13])
            .cube(Paint::Olive, [s * 1.02, 0.86, -1.5], [0.32, 0.28, 0.3])
            .cube(Paint::Mustard, [s * 1.02, 0.9, -1.5], [0.325, 0.05, 0.2])
            // Wheels.
            .tube(skin, [s * 1.0, 0.66, -2.05], [s * 1.34, 0.4, -1.95], 0.14)
            .tube(steel, [s * 1.2, 1.1, -1.95], [s * 1.38, 0.42, -1.95], 0.09)
            .tyre(Paint::Rubber, [s * 1.46, 0.34, -1.95], 0.34, 0.2, 0.06)
            .axle(skin, [s * 1.53, 0.34, -1.95], 0.08, 0.32)
            .axle(Paint::Iron, [s * 1.57, 0.34, -1.95], 0.04, 0.12)
            // A window for the pilot's knees, steps, wipers, whose it is.
            .slant(Paint::Glass, [s * 0.62, 0.98, -3.62], [0.5, 0.36, 0.1], [-24.0, s * 24.0, 0.0])
            .cube(dark, [s * 1.3, 0.62, -2.5], [0.16, 0.04, 0.34])
            .tube(skin, [s * 0.98, 1.5, -3.32], [s * 0.83, 2.56, -2.36], 0.07)
            .tube(skin, [s * 0.05, 1.42, -3.52], [s * 0.05, 2.62, -2.36], 0.05)
            .tube(skin, [s * 1.2, 1.56, -2.72], [s * 1.0, 2.52, -2.28], 0.07)
            .tube(dark, [s * 0.2, 1.52, -3.44], [s * 0.6, 1.8, -3.16], 0.025)
            .roundel(team, Vec3::new(s * 1.19, 1.6, 3.0), Vec3::new(s, 0.0, 0.52), 0.6)
            .hull_points(Paint::Dark, &[[s * 1.1, 0.76, -2.78], [s * 1.1, 0.76, -2.04], [s * 1.262, 1.3, -2.78], [s * 1.262, 1.3, -2.04], [s * 1.06, 2.3, -2.36], [s * 1.06, 2.3, -2.04], [s * 1.24, 1.6, -2.74], [s * 1.24, 1.6, -2.04]])
            .slab(mark(team), s * 1.28, s * 1.31, &[[0.52, -1.7], [0.7, -1.7], [0.7, 1.66], [0.52, 1.66]]);
        // Seats in the cabin's middle, back to back, for whoever is not in the doorway.
        for z in [0.25, 1.05] {
            m = m.cube(Paint::Canvas, [s * 0.86, 0.755, z], [0.5, 0.05, 0.56]);
        }
        m = m.cube(Paint::Canvas, [s * 0.24, 1.12, 0.62], [0.4, 0.06, 1.5]).tube(steel, [s * 0.42, 0.74, -0.1], [s * 0.42, 1.1, -0.1], 0.03).tube(steel, [s * 0.42, 0.74, 1.35], [s * 0.42, 1.1, 1.35], 0.03);
    }
    m = m.cube(Paint::Canvas, [0.0, 1.5, 0.62], [0.06, 0.7, 1.5]).tube(dark, [0.0, 0.62, -3.8], [0.0, 0.5, -4.3], 0.05).cube(mark(team), [0.0, 2.83, -1.62], [1.1, 0.02, 0.24]);
    let _ = spec;
    let mut out = vec![piece(Role::Fixed, Mount::Hull, [0.0; 3], m)];
    // The pilots' doors, hinged at the front; behind each it is dark.
    for (s, seats) in [(-1.0f32, 0b1), (1.0, 0b1000_0000)] {
        let hinge = Vec3::new(s * 1.2, 0.0, -2.86);
        let door = BlockModel::new()
            .hull_points(skin, &[[s * 1.23, 0.72, -2.86], [s * 1.25, 0.72, -1.98], [s * 1.285, 1.3, -2.86], [s * 1.33, 1.3, -1.98], [s * 1.25, 1.62, -2.8], [s * 1.28, 1.7, -1.98], [s * 1.17, 0.72, -2.86], [s * 1.19, 0.72, -1.98], [s * 1.2, 1.6, -2.8], [s * 1.22, 1.68, -1.98]])
            .hull_points(Paint::Glass, &[[s * 1.25, 1.64, -2.76], [s * 1.28, 1.72, -2.02], [s * 1.06, 2.36, -2.34], [s * 1.12, 2.4, -2.02], [s * 1.22, 1.64, -2.76], [s * 1.25, 1.7, -2.02], [s * 1.03, 2.35, -2.34], [s * 1.09, 2.39, -2.02]])
            .tube(skin, [s * 1.255, 1.64, -2.78], [s * 1.07, 2.42, -2.34], 0.055)
            .tube(skin, [s * 1.285, 1.7, -1.99], [s * 1.12, 2.44, -1.99], 0.055)
            .tube(skin, [s * 1.07, 2.41, -2.36], [s * 1.12, 2.43, -1.98], 0.055)
            .tube(skin, [s * 1.255, 1.64, -2.78], [s * 1.285, 1.7, -1.99], 0.055)
            .slant(Paint::Iron, [s * 1.33, 1.42, -2.12], [0.04, 0.05, 0.18], [0.0; 3])
            .figures("12", Vec3::new(s * 1.31, 1.12, -2.42), Vec3::NEG_Z * s, Vec3::Y, 0.36);
        let mut hung = piece(Role::Hatch { open: 1.75, seats }, Mount::Hull, hinge.to_array(), super::machines::from(door, hinge));
        // (Hatches turn about their own X: stood on end.)
        hung.rot = Quat::from_rotation_z(s * PI * 0.5);
        super::machines::turn(&mut hung.model, hung.rot.inverse());
        out.push(hung);
    }
    let mut t = body(BlockModel::new(), skin, 0.7, &[[-0.15, 0.0, 0.42, 0.5], [1.4, 0.1, 0.27, 0.34], [3.5, 0.24, 0.18, 0.24], [3.9, 0.3, 0.14, 0.24]]);
    t = wing(t, skin, &[[0.0, 0.24, 2.9], [0.0, 0.24, 3.95], [0.0, 2.1, 4.75], [0.0, 2.1, 4.15]], Vec3::X, 0.18);
    t = wing(t, skin, &[[-1.7, 0.34, 3.35], [-1.7, 0.34, 3.85], [1.7, 0.34, 3.85], [1.7, 0.34, 3.2]], Vec3::Y, 0.08);
    t = t.tube(skin, [0.0, 0.0, 3.0], [0.0, -1.5, 3.3], 0.12).tyre(Paint::Rubber, [0.0, -1.7, 3.34], 0.26, 0.15, 0.05).axle(skin, [0.0, -1.7, 3.34], 0.18, 0.22).tube(steel, [0.06, 1.85, 4.32], [0.3, 1.85, 4.32], 0.15);
    for s in [-1.0f32, 1.0] {
        t = t.cube(mark(team), [s * 1.5, 0.34, 3.6], [0.34, 0.095, 0.5]).figures("12", Vec3::new(s * 0.095, 1.15, 3.9), Vec3::NEG_Z * s, Vec3::Y, 0.42).cube(mark(team), [s * 0.23, 0.2, 2.2], [0.03, 0.2, 0.5]);
    }
    out.push(piece(Role::Fixed, Mount::Hull, [0.0, 1.98, 3.9], t));
    out.push(piece(Role::Rotor { rate: 21.0, tail: false }, Mount::Hull, [0.0, 3.8, 0.0], rotor(4, 6.5, 0.4, false)));
    out.push(piece(Role::Rotor { rate: 38.0, tail: true }, Mount::Hull, [0.34, 3.83, 8.22], rotor(4, 1.2, 0.18, true)));
    out.extend(machine_gun(Role::Gun, Mount::Hull, spec.seats[1].pivot));
    out.extend(machine_gun(Role::Roof, Mount::Hull, spec.seats[2].pivot));
    out.push(piece(Role::Aerial, Mount::Hull, [0.0, 2.44, 5.0], super::machines::aerial(0.7)));
    lights(&mut out, 1.37, 1.0, -0.2, [0.0, 3.36, 0.9]);
    out
}

pub(super) fn jet(team: u8) -> Vec<Piece> {
    let (skin, dark, steel) = (coat(team), Paint::Polymer, Paint::Gunmetal);
    let mut m = BlockModel::new();
    m = body(m, skin, 0.8, &[[-4.98, 1.06, 0.05, 0.05], [-4.5, 1.08, 0.2, 0.19], [-3.6, 1.16, 0.38, 0.38], [-2.4, 1.28, 0.5, 0.52], [-1.2, 1.34, 0.56, 0.56], [1.4, 1.34, 0.58, 0.54], [3.2, 1.42, 0.42, 0.42], [4.6, 1.52, 0.28, 0.27], [4.98, 1.56, 0.12, 0.14]]);
    // Canopy: one bubble in its frame.
    let mut canopy = body(BlockModel::new(), Paint::Glass, 0.85, &[[-3.5, 1.52, 0.16, 0.05], [-3.1, 1.64, 0.34, 0.2], [-2.5, 1.72, 0.38, 0.3], [-1.9, 1.72, 0.36, 0.26], [-1.55, 1.66, 0.26, 0.18]]);
    // Under it a dark tub with a seat that throws you out, and a panel full of dials.
    m = m
        .cube(Paint::Dark, [0.0, 1.62, -2.5], [0.6, 0.05, 1.5])
        .slant(dark, [0.0, 1.74, -2.06], [0.36, 0.34, 0.1], [-12.0, 0.0, 0.0])
        .slant(Paint::Red, [0.0, 1.86, -2.12], [0.3, 0.06, 0.05], [-12.0, 0.0, 0.0])
        .slant(dark, [0.0, 1.66, -3.08], [0.4, 0.16, 0.1], [24.0, 0.0, 0.0])
        .slant(Paint::Screen, [0.0, 1.68, -3.02], [0.28, 0.09, 0.02], [24.0, 0.0, 0.0]);
    m = body(m, skin, 0.8, &[[-1.62, 1.6, 0.32, 0.3], [-0.6, 1.62, 0.42, 0.34], [1.6, 1.62, 0.34, 0.26], [3.4, 1.62, 0.16, 0.16]]);
    m = m.tube(dark, [0.0, 1.06, -4.96], [0.0, 1.06, -5.4], 0.03).cube(dark, [0.0, 1.98, -1.35], [0.03, 0.18, 0.3]);
    for k in 0..7 {
        // The canopy's hoop.
        let (a, b) = (k as f32 / 7.0 * PI, (k + 1) as f32 / 7.0 * PI);
        let at = |a: f32| [a.cos() * 0.375, 1.6 + a.sin() * 0.385, -2.72];
        canopy = canopy.tube(skin, at(a), at(b), 0.045);
    }
    for s in [-1.0f32, 1.0] {
        // Big round intakes, and the shoulders the lift air goes through.
        let mut e = body(BlockModel::new(), skin, 0.75, &[[-1.95, 1.3, 0.3, 0.5], [-1.4, 1.3, 0.4, 0.54], [-0.4, 1.28, 0.42, 0.5], [1.0, 1.26, 0.34, 0.42], [2.0, 1.3, 0.14, 0.24]]);
        let mut hole = body(BlockModel::new(), Paint::Dark, 0.75, &[[-1.975, 1.3, 0.25, 0.44], [-1.9, 1.3, 0.25, 0.44]]);
        for h in e.hulls.iter_mut().chain(&mut hole.hulls) {
            h.points.iter_mut().for_each(|p| p.x += s * 0.66);
        }
        m.hulls.append(&mut e.hulls);
        m.hulls.append(&mut hole.hulls);
        for k in 0..5 {
            m = m.slant(steel, [s * 0.66, 1.3, -1.98], [0.44, 0.025, 0.02], [0.0, 0.0, k as f32 * 36.0]);
        }
        // Wings swept back and drooping, their edges, tanks and what hangs under them.
        let droop = |x: f32| 1.74 - (x - 0.5) * 0.105;
        m = wing(m, skin, &[[s * 0.5, droop(0.5), -1.0], [s * 4.3, droop(4.3), 1.35], [s * 4.3, droop(4.3), 2.05], [s * 0.5, droop(0.5), 2.1]], Vec3::Y, 0.13);
        m = m
            .tube(steel, [s * 0.52, droop(0.52), -1.02], [s * 4.28, droop(4.28), 1.32], 0.1)
            .cube(steel, [s * 2.0, 1.44, 0.85], [0.08, 0.24, 0.9])
            .cube(steel, [s * 3.0, 1.34, 1.1], [0.07, 0.22, 0.7])
            .bore(Paint::Olive, [s * 2.0, 1.16, 0.75], 1.5, 0.36)
            .part(oz_core::model::Shape::Shard, Paint::Olive, [s * 2.0, 1.16, 0.0], [0.34, 0.34, 0.5])
            .bore(Paint::Mustard, [s * 2.0, 1.16, 0.2], 0.05, 0.37)
            .slant(Paint::Olive, [s * 2.0, 1.16, 1.5], [0.5, 0.03, 0.3], [0.0, 0.0, 45.0])
            .slant(Paint::Olive, [s * 2.0, 1.16, 1.5], [0.03, 0.5, 0.3], [0.0, 0.0, 45.0])
            .bore(Paint::Cream, [s * 3.0, 1.18, 0.95], 1.5, 0.12)
            .part(oz_core::model::Shape::Shard, Paint::Dark, [s * 3.0, 1.18, 0.16], [0.11, 0.11, 0.2])
            .cube(Paint::Cream, [s * 3.0, 1.18, 1.6], [0.32, 0.02, 0.16])
            .cube(Paint::Cream, [s * 3.0, 1.18, 1.6], [0.02, 0.32, 0.16])
            // Gun pods under the belly.
            .bore(steel, [s * 0.36, 0.76, -0.7], 1.5, 0.22)
            .bore(Paint::Iron, [s * 0.36, 0.76, -1.6], 0.5, 0.07)
            .roundel(team, Vec3::new(s * 3.3, droop(3.3) + 0.075, 1.35), Vec3::new(s * 0.105, 1.0, 0.0), 0.62)
            .roundel(team, Vec3::new(s * 0.565, 1.4, 1.95), Vec3::X * s, 0.4)
            .figures("05", Vec3::new(s * 0.47, 1.22, -3.1), Vec3::new(-0.1 * s, 0.0, -1.0) * s, Vec3::Y, 0.32)
            .cube(mark(team), [s * 4.3, droop(4.3), 1.72], [0.1, 0.15, 0.64]);
        // The plane at the back droops more.
        m = wing(m, skin, &[[s * 0.2, 1.52, 3.7], [s * 1.75, 1.2, 4.5], [s * 1.75, 1.2, 4.95], [s * 0.2, 1.52, 4.8]], Vec3::Y, 0.08);
    }
    m = wing(m, skin, &[[0.0, 1.65, 2.9], [0.0, 1.65, 4.5], [0.0, 3.05, 4.9], [0.0, 3.05, 4.3]], Vec3::X, 0.1);
    for s in [-1.0f32, 1.0] {
        m = m.figures("05", Vec3::new(s * 0.055, 2.15, 4.1), Vec3::NEG_Z * s, Vec3::Y, 0.36).slant(mark(team), [s * 0.053, 2.86, 4.58], [0.012, 0.22, 0.5], [0.0, 0.0, 0.0]);
    }
    let mut out = vec![piece(Role::Fixed, Mount::Hull, [0.0; 3], m)];
    for s in [-1.0f32, 1.0] {
        // Nozzles, two a side: down to hang, back to fly.
        for z in [-0.75, 1.15] {
            let nozzle = BlockModel::new().axle(steel, [0.0; 3], 0.2, 0.62).slab(Paint::Rust, -0.1 + s * 0.1, 0.1 + s * 0.1, &[[0.27, -0.12], [-0.27, -0.12], [-0.24, 0.42], [0.24, 0.42]]).cube(Paint::Dark, [s * 0.1, 0.0, 0.425], [0.17, 0.4, 0.012]);
            out.push(piece(Role::Nozzle, Mount::Hull, [s * 1.06, 1.12, z], nozzle));
        }
        // Outriggers: they fold back under the wing tips.
        out.push(piece(Role::Leg(1.45), Mount::Hull, [s * 3.75, 1.36, 1.7], BlockModel::new().tube(skin, [0.0, 0.02, 0.0], [0.0, -1.0, 0.06], 0.08).tube(steel, [0.0, -0.7, 0.04], [0.0, -1.16, 0.08], 0.055).tyre(Paint::Rubber, [0.0, -1.2, 0.1], 0.16, 0.1, 0.03)));
        // The ends of the wings answer the stick.
        let flap = wing(BlockModel::new(), skin, &[[-0.75, 0.0, 0.0], [0.75, -s * 0.157 * 0.5, 0.0], [0.75, -s * 0.157 * 0.5, 0.34], [-0.75, 0.0, 0.34]], Vec3::Y, 0.06);
        out.push(piece(Role::Flap { roll: s, pitch: 0.0 }, Mount::Hull, [s * 3.3, 1.47, 2.06], flap));
        let tail = wing(BlockModel::new(), dark, &[[-0.55, s * 0.09, 0.0], [0.55, -s * 0.12, 0.05], [0.55, -s * 0.12, 0.25], [-0.55, s * 0.09, 0.25]], Vec3::Y, 0.05);
        out.push(piece(Role::Flap { roll: 0.0, pitch: 1.0 }, Mount::Hull, [s * 1.1, 1.33, 4.87], tail));
    }
    // Nose and main legs, their doors, and the wheels on them.
    let leg = |wheels: &[f32]| {
        let mut l = BlockModel::new().tube(steel, [0.0, 0.1, 0.0], [0.0, -0.62, 0.0], 0.12).tube(Paint::Iron, [0.0, -0.1, 0.0], [0.0, -0.4, 0.3], 0.06).cube(skin, [0.18, -0.1, 0.0], [0.03, 0.4, 0.5]).cube(skin, [-0.18, -0.1, 0.0], [0.03, 0.4, 0.5]).axle(steel, [0.0, -0.62, 0.0], 0.3, 0.09);
        for x in wheels {
            l = l.tyre(Paint::Rubber, [*x, -0.62, 0.0], 0.24, 0.13, 0.05).axle(skin, [*x, -0.62, 0.0], 0.15, 0.2);
        }
        l
    };
    out.push(piece(Role::Leg(-1.5), Mount::Hull, [0.0, 0.86, -2.9], leg(&[0.0])));
    out.push(piece(Role::Leg(1.5), Mount::Hull, [0.0, 0.86, 1.95], leg(&[-0.13, 0.13])));
    // Fire out of the back nozzles at full power.
    let mut flame = BlockModel::new();
    for s in [-1.0f32, 1.0] {
        for (z, paint, wide, long) in [(0.4, Paint::White, 0.22, 0.5), (0.7, Paint::Spark, 0.27, 0.9)] {
            flame = flame.hull_points(paint, &[[s * 1.16 - wide * 0.4, -wide, 0.0], [s * 1.16 + wide * 0.4, -wide, 0.0], [s * 1.16 - wide * 0.4, wide, 0.0], [s * 1.16 + wide * 0.4, wide, 0.0], [s * 1.16, 0.0, z + long]]);
        }
    }
    out.push(piece(Role::Flame, Mount::Hull, [0.0, 1.12, 1.58], flame));
    // The canopy lifts from the front, about its back edge.
    out.push(piece(Role::Hatch { open: 0.95, seats: 0b1 }, Mount::Hull, [0.0, 1.62, -1.6], super::machines::from(canopy, Vec3::new(0.0, 1.62, -1.6))));
    // A ladder folds down on the side the pilot climbs.
    for s in [-1.0f32, 1.0] {
        let mut ladder = BlockModel::new();
        for z in [-0.17, 0.17] {
            ladder = ladder.tube(steel, [0.0, 0.0, z], [s * 0.14, -1.36, z], 0.035).tube(steel, [0.0, 0.0, z], [-s * 0.16, 0.1, z], 0.035);
        }
        for k in 0..5 {
            let y = -0.14 - k as f32 * 0.27;
            ladder = ladder.tube(Paint::Iron, [-s * y * 0.1, y, -0.17], [-s * y * 0.1, y, 0.17], 0.032);
        }
        out.push(piece(Role::Ladder { side: s, seat: 0 }, Mount::Hull, [s * 0.52, 1.58, -2.72], ladder));
    }
    lights(&mut out, 4.33, 1.34, 1.36, [0.0, 0.76, 0.6]);
    out
}

/// A stub wing: across from `x[0]` to `x[1]`, at `y[0]` and `y[1]` there, from `z[0]` to `z[1]`.
trait Stub {
    fn shell_box(self, paint: Paint, s: f32, x: [f32; 2], y: [f32; 2], z: [f32; 2], thick: f32) -> Self;
}

impl Stub for BlockModel {
    fn shell_box(self, paint: Paint, s: f32, x: [f32; 2], y: [f32; 2], z: [f32; 2], thick: f32) -> Self {
        wing(self, paint, &[[s * x[0], y[0], z[0]], [s * x[0], y[0], z[1]], [s * x[1], y[1], z[0] + 0.15], [s * x[1], y[1], z[1]]], Vec3::Y, thick)
    }
}

/// How far round a pilot sits: the benches and doorways face outwards.
pub fn facing(kind: Kind, seat: usize) -> Quat {
    let Some(s) = kind.spec().seats.get(seat) else { return Quat::IDENTITY };
    let out = matches!((kind, seat), (Kind::Scout, 2 | 3) | (Kind::Transport, 3..=6));
    if out { Quat::from_rotation_y(-s.at.x.signum() * PI * 0.5) } else { Quat::IDENTITY }
}
