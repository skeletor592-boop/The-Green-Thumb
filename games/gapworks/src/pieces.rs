//! Ready-made pieces: an axle with its motors, a whole rolling frame, an arm. One click puts one
//! on the machine, wires and all. Players keep pieces of their own next to them.

use oz_brick::{
    build::Build,
    designs::{AUX, DRIVE, Rover, STEER, along_z, chassis, driven_axle, facing, free_axle},
    grid::Orient,
};
use bevy::math::IVec3;

pub struct Piece {
    pub name: &'static str,
    pub say: &'static str,
    pub make: fn() -> Build,
}

const O: Orient = Orient(0);

fn frame(len: i32, axles: &[i32], batteries: i32) -> Build {
    Rover { len, axles: axles.iter().map(|x| (*x, "wheel_m", Some("motor"))).collect(), receiver: len / 2 - 1, weights: vec![], batteries }.build(41)
}

pub const ALL: [Piece; 14] = [
    Piece { name: "Small car", say: "Four driven wheels and a brain. Drives at once.", make: || frame(8, &[1, 6], 0) },
    Piece { name: "Long car", say: "Six driven wheels for wide gaps.", make: || frame(16, &[2, 8, 14], 1) },
    Piece { name: "Motor axle", say: "Two motors, two wheels. Fits on the end of a beam.", make: || { let mut b = chassis("", 2, 41); driven_axle(&mut b, 0, 0, "motor", "wheel_m"); b } },
    Piece { name: "Free axle", say: "Two wheels that just roll.", make: || { let mut b = chassis("", 2, 41); free_axle(&mut b, 0, 0, "wheel_m"); b } },
    Piece { name: "Big axle", say: "Large wheels climb high steps.", make: || { let mut b = chassis("", 4, 41); driven_axle(&mut b, 1, 0, "motor", "wheel_l"); b } },
    Piece { name: "Track base", say: "A short tank without a brain.", make: || {
        let mut b = chassis("", 10, 41);
        for side in [1, -1] { let t = b.add("tread10", [0, 0, side], O); b.wire(DRIVE, t, 1.0); b.wire(STEER, t, -side as f32); }
        b
    } },
    Piece { name: "Steered front", say: "Wheels on servos: steers like a real car.", make: || {
        let mut b = chassis("", 4, 41);
        for z in [0, 1, -1] { b.add("beam1", [2, 1, z], O); }
        for side in [1, -1] {
            let s = b.add("servo", [2, 1, side * 2], facing(IVec3::NEG_Y));
            b.add("beam1", [2, 0, side * 2], O);
            b.add("hub", [2, 0, side * 3], along_z(side > 0));
            b.add("wheel_m", [2, 0, side * 4], along_z(side > 0));
            b.wire(STEER, s, 1.0);
        }
        b
    } },
    Piece { name: "Arm", say: "A strong hinge with a beam on it. Lifts and reaches.", make: || {
        let mut b = chassis("", 0, 41);
        let s = b.add("servo_arm", [0, 0, 0], O);
        b.add("beam6", [2, 0, 0], O);
        b.wire(AUX, s, 1.0);
        b
    } },
    Piece { name: "Pusher", say: "Two studs of push for the front.", make: || {
        let mut b = chassis("", 0, 41);
        let s = b.add("piston2", [0, 0, 0], O);
        b.add("beam3", [4, 0, -1], along_z(true));
        b.wire(AUX, s, 1.0);
        b
    } },
    Piece { name: "Magnet nose", say: "Holds on to anything made of steel.", make: || {
        let mut b = chassis("", 0, 41);
        b.add("beam3", [0, 0, -1], along_z(true));
        for z in -1..2 { let m = b.add("magnet", [1, 0, z], O); b.wire(AUX, m, 1.0); }
        b
    } },
    Piece { name: "Fan drive", say: "Pushes without touching the ground.", make: || {
        let mut b = chassis("", 0, 41);
        b.add("beam3", [0, 0, 0], O.pointing(IVec3::X, IVec3::Y));
        let f = b.add("fan", [0, 3, 0], O);
        b.wire(DRIVE, f, 1.0);
        b
    } },
    Piece { name: "Power tower", say: "Two batteries, one on top of the other.", make: || {
        let mut b = chassis("", 0, 41);
        for y in 0..2 { b.add("battery", [0, y, 0], O); }
        b
    } },
    Piece { name: "Saw nose", say: "For battles: a saw on its own motor.", make: || {
        let mut b = chassis("", 0, 41);
        b.add("beam2", [0, 0, 0], O);
        let m = b.add("motor", [2, 0, 0], O.pointing(IVec3::X, IVec3::Y));
        b.add("saw_s", [2, 1, 0], O.pointing(IVec3::X, IVec3::Y));
        b.wire(AUX, m, 1.0);
        b
    } },
    Piece { name: "Cannon mount", say: "Up high, so it shoots over your own wheels.", make: || {
        let mut b = chassis("", 0, 41);
        b.add("beam2", [0, 0, 0], O.pointing(IVec3::X, IVec3::Y));
        let c = b.add("cannon", [0, 2, 0], O);
        b.wire(AUX, c, 1.0);
        b
    } },
];

/// The story level that hands over the last part it needs.
pub fn unlock(b: &Build) -> u8 {
    b.parts.iter().map(|p| p.def().unlock).max().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bench::{Bench, Hit, Note, Tool};
    use oz_brick::{control::{Ctl, Pad}, designs::attempt, levels};

    #[allow(clippy::field_reassign_with_default)]
    fn bench() -> Bench {
        let mut b = Bench::default();
        b.owned = 100;
        b
    }

    #[test]
    fn every_piece_holds_together_and_lands_on_the_mat() {
        for p in &ALL {
            let b = (p.make)();
            let s = b.skeleton();
            let whole = b.assemblies(&s);
            assert!(whole.iter().all(|w| *w == whole[0]), "{} falls apart", p.name);
            assert!(s.locked.is_empty(), "{} is jammed", p.name);
            let mut m = bench();
            assert_eq!(m.take(&b), Note::Clicked);
            m.point(Some(Hit { part: None, cell: IVec3::new(0, -1, 0), dir: IVec3::Y }));
            assert_eq!(m.click(false, false), Note::Placed, "{}", p.name);
            assert_eq!((m.build.parts.len(), m.build.wires.len()), (b.parts.len(), b.wires.len()), "{}", p.name);
        }
    }

    #[test]
    fn a_car_in_three_clicks_crosses_the_first_gap() {
        // An axle onto each end of a beam, and a brain on top.
        let mut m = bench();
        m.pick(oz_brick::catalog::kind("beam8"));
        m.point(Some(Hit { part: None, cell: IVec3::new(0, -1, 0), dir: IVec3::Y }));
        assert_eq!(m.click(false, false), Note::Placed);
        let spine = m.build.parts[0].clone();
        let xs: Vec<i32> = spine.cells().map(|c| c.0.x).collect();
        for (x, dir) in [(*xs.iter().max().unwrap(), IVec3::X), (*xs.iter().min().unwrap(), IVec3::NEG_X)] {
            m.take(&(ALL[2].make)());
            m.point(Some(Hit { part: Some(spine.id), cell: IVec3::new(x, spine.at.y, 0), dir }));
            assert_eq!(m.click(false, false), Note::Placed);
        }
        m.pick(oz_brick::catalog::kind("receiver"));
        m.point(Some(Hit { part: Some(spine.id), cell: spine.at, dir: IVec3::Y }));
        assert_eq!(m.click(false, false), Note::Placed);
        assert_eq!(m.build.wires.len(), 8);
        let out = attempt(&levels::all()[0], &m.build, 15.0, |_| Pad::default().with(Ctl::LUp, 1.0));
        assert!(out.time.is_some(), "it came to x = {}", out.reach);
    }

    #[test]
    fn a_kept_piece_is_the_selection_and_no_more() {
        let mut m = bench();
        m.open((ALL[0].make)());
        m.use_tool(Tool::Select);
        assert!(m.piece("none").is_none());
        m.selected = m.build.parts.iter().filter(|p| p.at.z > 0).map(|p| p.id).collect();
        let n = m.selected.len();
        let p = m.piece("side").unwrap();
        assert_eq!((p.parts.len(), p.wires.len()), (n, 4));
        assert_eq!(m.take(&p), Note::Clicked);
    }
}
