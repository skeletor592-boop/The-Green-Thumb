//! What field works look like (vehicles and guns are in `machines`).

use oz_core::model::{BlockModel, Paint};
use oz_sim::war::WorkKind;

/// The side's colour on a vehicle: a band and a panel, never the whole hull.
fn mark(team: u8) -> Paint {
    crate::avatar::team_paint(team)
}

/// A row of sandbags along X, `n` long, its middle at (x, y, z).
fn bags(mut m: BlockModel, x: f32, y: f32, z: f32, n: usize, off: bool, turned: f32) -> BlockModel {
    let (sin, cos) = turned.to_radians().sin_cos();
    for k in 0..n {
        let along = (k as f32 - (n as f32 - 1.0) * 0.5) * 0.52 + if off { 0.2 } else { 0.0 };
        let puff = 0.02 * ((k * 7 + usize::from(off) * 3) % 5) as f32;
        let paint = if (k + usize::from(off)).is_multiple_of(3) { Paint::Sand } else { Paint::Tan };
        // A bag: a fat middle and a thinner, longer body, so its ends look tied.
        m = m
            .cube(paint, [x + cos * along, y, z - sin * along], [0.42, 0.2 + puff, 0.36 + puff])
            .rotated([0.0, turned + puff * 80.0, 0.0])
            .cube(paint, [x + cos * along, y - 0.01, z - sin * along], [0.54, 0.13, 0.28])
            .rotated([0.0, turned + puff * 80.0, 0.0]);
    }
    m
}

fn bag_wall(mut m: BlockModel, x: f32, z: f32, n: usize, rows: usize, turned: f32) -> BlockModel {
    // (Two rows go into the ground, so nothing floats on a slope.)
    for row in 0..rows + 2 {
        m = bags(m, x, -0.29 + row as f32 * 0.2, z, n - (row % 2) * usize::from(n > 2), row % 2 == 1 && n <= 2, turned);
    }
    m
}

/// A finished work, facing -Z, standing on the origin.
pub fn work(kind: WorkKind, team: u8) -> BlockModel {
    let def = kind.def();
    let half = def.foot;
    let across = ((half.x * 2.0) / 0.52).floor() as usize;
    match kind {
        WorkKind::Sandbags => bag_wall(bag_wall(BlockModel::new(), 0.0, 0.0, across, 5, 0.0), 0.0, 0.26, across.saturating_sub(1), 2, 0.0),
        WorkKind::Wall => {
            let m = bag_wall(BlockModel::new(), 0.0, 0.0, across, 9, 0.0);
            // Planks and posts holding the back up.
            let mut m = bag_wall(m, 0.0, 0.3, across.saturating_sub(1), 3, 0.0);
            for x in [-half.x * 0.7, 0.0, half.x * 0.7] {
                m = m.segment(Paint::Wood, [x, 0.0, 0.62], [x, 1.7, 0.24], 0.1);
            }
            m.cube(Paint::Oak, [0.0, 1.25, 0.31], [half.x * 1.9, 0.18, 0.05])
        }
        WorkKind::Wire => {
            // Crossed pickets and coils of wire between them.
            let mut m = BlockModel::new();
            let n = 4;
            for k in 0..=n {
                let x = -half.x + half.x * 2.0 * k as f32 / n as f32;
                m = m.segment(Paint::Wood, [x, 0.0, -0.4], [x, 0.95, 0.35], 0.07).segment(Paint::Wood, [x, 0.0, 0.4], [x, 0.95, -0.35], 0.07);
            }
            for row in 0..2 {
                let turns = (half.x * 2.0 / 0.17) as usize;
                let mut last = None;
                for k in 0..=turns {
                    let a = k as f32 * 0.95 + row as f32 * 1.5;
                    let p = [-half.x + k as f32 * 0.17, 0.42 + row as f32 * 0.2 + a.sin() * 0.36, a.cos() * 0.4];
                    if let Some(from) = last {
                        m = m.segment(Paint::Iron, from, p, 0.018);
                    }
                    if k % 2 == 0 {
                        m = m.cube(Paint::Steel, p, [0.05, 0.05, 0.05]).rotated([45.0, a * 40.0, 0.0]);
                    }
                    last = Some(p);
                }
            }
            m.segment(Paint::Iron, [-half.x, 0.92, 0.0], [half.x, 0.92, 0.0], 0.02)
        }
        WorkKind::TankTrap => {
            // A Czech hedgehog: three girders crossed.
            let mut m = BlockModel::new();
            let r = 0.92;
            for (from, to) in [([-r, 0.02, -0.55], [r * 0.75, 1.5, 0.5]), ([r, 0.02, -0.5], [-r * 0.7, 1.5, 0.45]), ([0.05, 0.02, r], [-0.05, 1.5, -r * 0.8])] {
                let up = |p: [f32; 3], y: f32| [p[0], p[1] + y, p[2]];
                m = m.segment(Paint::Rust, up(from, 0.07), up(to, 0.07), 0.05).segment(Paint::Rust, up(from, -0.07), up(to, -0.07), 0.05).segment(Paint::Iron, from, to, 0.1);
            }
            m.cylinder(Paint::Iron, [0.0, 0.76, 0.0], [0.4, 0.4, 0.4])
        }
        WorkKind::Crate => {
            let mut m = BlockModel::new()
                .cube(Paint::Oak, [0.0, 0.07, 0.0], [1.25, 0.1, 0.9])
                .cube(Paint::Olive, [0.0, 0.42, 0.0], [1.15, 0.6, 0.8])
                .cube(Paint::Olive, [0.0, 0.76, 0.0], [1.2, 0.08, 0.84])
                .cube(Paint::Cream, [0.0, 0.45, -0.405], [0.36, 0.36, 0.01])
                .cube(Paint::Coral, [0.0, 0.45, -0.413], [0.27, 0.09, 0.01])
                .cube(Paint::Coral, [0.0, 0.45, -0.413], [0.09, 0.27, 0.01])
                .cube(mark(team), [0.0, 0.805, 0.0], [0.5, 0.012, 0.82])
                .cube(Paint::Olive, [0.2, 0.9, 0.12], [0.5, 0.18, 0.3])
                .cube(Paint::Mustard, [0.2, 0.9, 0.12], [0.51, 0.05, 0.1]);
            for x in [-0.52, 0.52] {
                m = m.cube(Paint::Iron, [x, 0.42, 0.0], [0.06, 0.64, 0.84]);
            }
            m
        }
        WorkKind::Nest => {
            // Bags on three sides, the gun in the gap at the front.
            let m = bag_wall(BlockModel::new(), 0.0, -half.y * 0.72, (half.x * 2.0 / 0.52) as usize, 4, 0.0);
            let m = bag_wall(m, half.x * 0.82, 0.1, (half.y * 1.4 / 0.52) as usize, 4, 90.0);
            bag_wall(m, -half.x * 0.82, 0.1, (half.y * 1.4 / 0.52) as usize, 4, 90.0).cube(Paint::Oak, [0.0, 0.03, 0.1], [half.x * 1.3, 0.06, half.y * 1.2])
        }
        WorkKind::FieldGun => {
            let m = bag_wall(BlockModel::new(), half.x * 0.8, -half.y * 0.55, 2, 3, 18.0);
            let m = bag_wall(m, -half.x * 0.8, -half.y * 0.55, 2, 3, -18.0);
            // Shells ready to hand.
            let mut m = m.cube(Paint::Oak, [-half.x * 0.72, 0.16, half.y * 0.4], [0.5, 0.3, 0.8]);
            for k in 0..3 {
                m = m.cylinder(Paint::Copper, [-half.x * 0.72 - 0.15 + k as f32 * 0.15, 0.37, half.y * 0.4], [0.12, 0.6, 0.12]).rotated([90.0, 0.0, 0.0]);
            }
            m
        }
        WorkKind::Bunker | WorkKind::Garrison => built_of_parts(kind, team),
    }
}

/// The big ones: their solid boxes dressed up, so what stops you is what you see.
fn built_of_parts(kind: WorkKind, team: u8) -> BlockModel {
    let def = kind.def();
    let bunker = kind == WorkKind::Bunker;
    let mut m = BlockModel::new();
    let top = def.parts.iter().map(|(c, h)| c.y + h.y).fold(0.0, f32::max);
    for (c, h) in def.parts {
        let roof = h.y < 0.25 && c.y > 1.2;
        let paint = if bunker { Paint::Concrete } else if roof { Paint::Olive } else { Paint::Tan };
        m = m.cube(paint, [c.x, c.y, c.z], [h.x * 2.0, h.y * 2.0, h.z * 2.0]);
        if roof {
            // A layer of bags (or netting on poles) along its edges.
            m = m.cube(if bunker { Paint::Leaf } else { Paint::LeafLight }, [c.x, c.y + h.y + 0.03, c.z], [h.x * 1.84, 0.07, h.z * 1.84]);
            let n = (h.x * 2.0 / 0.52) as usize;
            m = bags(m, c.x, c.y + h.y + 0.1, c.z - h.z + 0.2, n, false, 0.0);
        } else if bunker {
            // Shutter-board lines in the concrete.
            let n = (h.y * 2.0 / 0.4) as i32;
            for k in 1..n {
                let y = c.y - h.y + k as f32 * 0.4;
                m = m.cube(Paint::Slate, [c.x, y, c.z], [h.x * 2.0 + 0.008, 0.015, h.z * 2.0 + 0.008]);
            }
        } else if h.y > 0.3 {
            // Walls of bags: a skin of them on both faces.
            let along_x = h.x > h.z;
            let n = (h.x.max(h.z) * 2.0 / 0.52) as usize;
            let rows = (h.y * 2.0 / 0.2) as usize;
            for row in 0..rows {
                let y = c.y - h.y + 0.11 + row as f32 * 0.2;
                m = bags(m, c.x, y, c.z, n.max(1), false, if along_x { 0.0 } else { 90.0 });
            }
        }
    }
    if bunker {
        m.cube(mark(team), [0.0, top + 0.11, def.foot.y * 0.4], [0.9, 0.03, 0.9])
    } else {
        // A garrison flies its side's flag and has a radio, a table and bedrolls inside.
        let (x, z) = (def.foot.x - 0.18, def.foot.y - 0.18);
        m.cylinder(Paint::Metal, [x, 1.9, z], [0.07, 3.8, 0.07])
            .cube(mark(team), [x - 0.5, 3.45, z], [0.95, 0.6, 0.03])
            .cube(Paint::Cream, [x - 0.5, 3.45, z], [0.97, 0.12, 0.034])
            .cube(Paint::Oak, [-def.foot.x * 0.45, 0.4, 0.2], [0.8, 0.06, 0.5])
            .cube(Paint::Dark, [-def.foot.x * 0.45, 0.2, 0.2], [0.6, 0.36, 0.3])
            .cube(Paint::Gunmetal, [-def.foot.x * 0.45, 0.55, 0.2], [0.44, 0.24, 0.28])
            .cube(Paint::Green, [-def.foot.x * 0.45 - 0.1, 0.6, 0.055], [0.06, 0.04, 0.01])
            .segment(Paint::Dark, [-def.foot.x * 0.45 + 0.18, 0.66, 0.3], [-def.foot.x * 0.45 + 0.2, 1.5, 0.3], 0.02)
            .cylinder(Paint::Olive, [def.foot.x * 0.4, 0.16, 0.4], [0.26, 0.9, 0.26])
            .rotated([0.0, 0.0, 90.0])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is drawn is about as big as what is solid: nobody is stopped by thin air, and
    /// nobody pokes a gun through a hull.
    #[test]
    fn works_fill_their_boxes() {
        for def in &oz_sim::war::WORKS {
            let (lo, hi) = work(def.kind, 0).bounds().unwrap();
            assert!(lo.y > -0.8 && hi.x < def.foot.x + 0.45 && lo.x > -def.foot.x - 0.45 && hi.z < def.foot.y + 0.45 && lo.z > -def.foot.y - 0.45, "{} is drawn from {lo} to {hi}, its foot is {}", def.name, def.foot);
            let top = def.parts.iter().map(|(c, h)| c.y + h.y).fold(0.0, f32::max);
            assert!(def.kind == WorkKind::Garrison || (hi.y - top).abs() < 0.45 || top == 0.0, "{}: drawn {:.2} tall, solid {top:.2}", def.name, hi.y);
        }
    }
}
