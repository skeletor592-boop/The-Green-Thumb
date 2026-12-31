//! Reference machines, and the drivers that take them through a level. They are built from
//! ordinary parts with ordinary wires: anything they can do, a player can do.

use crate::{
    build::{Build, Part, PartId},
    catalog::kind,
    control::{Channel, Ctl, Mode, Pad},
    grid::Orient,
    level::Level,
    sim::{RATE, Sim},
};
use glam::IVec3;

/// Which channel does what in every reference machine.
pub const DRIVE: u8 = 0;
pub const STEER: u8 = 1;
pub const AUX: u8 = 2;
pub const AUX2: u8 = 3;

pub fn along_z(positive: bool) -> Orient {
    Orient(0).pointing(IVec3::X, if positive { IVec3::Z } else { IVec3::NEG_Z })
}

pub fn facing(dir: IVec3) -> Orient {
    Orient(0).pointing(IVec3::X, dir)
}

/// Lengths of beam, longest first, that add up to `len` using only what is unlocked.
fn cut_list(mut len: i32, level: u8) -> Vec<i32> {
    let mut out = Vec::new();
    for n in [16, 12, 8, 6, 4, 3, 2, 1] {
        let id = format!("beam{n}");
        if crate::catalog::def(kind(&id)).unlock < level {
            while len >= n {
                out.push(n);
                len -= n;
            }
        }
    }
    out
}

/// Starts a build with a spine along x at y = 0, z = 0 and the standard channels mapped.
pub fn chassis(name: &str, len: i32, level: u8) -> Build {
    let mut b = Build { name: name.into(), ..Build::default() };
    b.channels[DRIVE as usize] = Channel::new("Drive", &[Ctl::LUp, Ctl::RT], &[Ctl::LDown, Ctl::LT]);
    b.channels[STEER as usize] = Channel::new("Steer", &[Ctl::LRight], &[Ctl::LLeft]);
    b.channels[AUX as usize] = Channel::new("Arm", &[Ctl::RUp, Ctl::A], &[Ctl::RDown, Ctl::B]);
    b.channels[AUX as usize].mode = Mode::Hold;
    b.channels[AUX2 as usize] = Channel::new("Extra", &[Ctl::X], &[Ctl::Y]);
    let mut x = 0;
    for n in cut_list(len, level) {
        b.add(&format!("beam{n}"), [x, 0, 0], Orient(0));
        x += n;
    }
    b
}

/// A motor on each side of the spine with a wheel on it, skid-steered.
pub fn driven_axle(b: &mut Build, x: i32, y: i32, motor: &str, wheel: &str) -> [PartId; 2] {
    let long = if matches!(motor, "motor_big" | "motor_race") { 3 } else { 2 };
    [1, -1].map(|side| {
        let rot = along_z(side > 0);
        // The big motor is two cells tall and wide; keep its body level with the spine.
        let m = b.add(motor, [x, y, side * long], rot);
        b.add(wheel, [x, y, side * (long + 1)], rot);
        b.wire(DRIVE, m, -side as f32);
        b.wire(STEER, m, 1.0);
        m
    })
}

/// Wheels that only roll.
pub fn free_axle(b: &mut Build, x: i32, y: i32, wheel: &str) {
    for side in [1, -1] {
        let rot = along_z(side > 0);
        b.add("hub", [x, y, side], rot);
        b.add(wheel, [x, y, side * 2], rot);
    }
}

/// The everyday machine: a spine, some axles, a receiver, weights.
#[derive(Clone, Debug)]
pub struct Rover {
    pub len: i32,
    /// Position along the spine, wheel, and motor (None: free wheels).
    pub axles: Vec<(i32, &'static str, Option<&'static str>)>,
    pub receiver: i32,
    pub weights: Vec<i32>,
    pub batteries: i32,
}

impl Rover {
    pub fn build(&self, level: u8) -> Build {
        let mut b = chassis("Rover", self.len, level);
        for (x, wheel, motor) in &self.axles {
            match motor {
                Some(m) => { driven_axle(&mut b, *x, 0, m, wheel); }
                None => free_axle(&mut b, *x, 0, wheel),
            }
        }
        b.add("receiver", [self.receiver, 1, 0], Orient(0));
        let mut top = |id: &str, w: i32| {
            for y in 1..6 {
                for x in (0..=self.len - w).rev().map(|x| if self.receiver > self.len / 2 { x } else { self.len - w - x }) {
                    if b.place(Part::new(kind(id), IVec3::new(x, y, 0), Orient(0)), None).is_some() {
                        return;
                    }
                }
            }
            panic!("no room for {id}");
        };
        for _ in 0..self.batteries {
            top("battery", 2);
        }
        for x in &self.weights {
            let mut y = 1;
            while b.place(Part::new(kind("weight"), IVec3::new(*x, y, 0), Orient(0)), None).is_none() {
                y += 1;
            }
        }
        b
    }
}

/// Steers towards the middle line and holds the throttle: what any player does.
pub fn pilot(sim: &Sim, machine: usize, throttle: f32) -> Pad {
    let at = sim.receiver_at(machine).unwrap_or_default();
    let nose = sim.body_poses(machine).next().map_or(glam::Vec3::X, |p| p.rot * glam::Vec3::X);
    let line = sim.level.goal.lo.lerp(sim.level.goal.hi, 0.5).z;
    // Aim at a point ahead on the line.
    let want = ((line - at.z) / 14.0).clamp(-0.6, 0.6);
    let steer = ((want - nose.z) * 1.6).clamp(-0.7, 0.7);
    let mut pad = Pad::default();
    pad.set(if throttle >= 0.0 { Ctl::LUp } else { Ctl::LDown }, throttle.abs());
    pad.set(if steer > 0.0 { Ctl::LRight } else { Ctl::LLeft }, steer.abs());
    pad
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Outcome {
    pub time: Option<f32>,
    /// Furthest the receiver got.
    pub reach: f32,
}

/// How often an autopilot may be put back at a checkpoint before it has failed.
pub const LAPSES: u32 = 5;

/// Drives one build through a level with `drive` choosing the buttons every tick.
pub fn attempt(level: &Level, build: &Build, limit: f32, mut drive: impl FnMut(&Sim) -> Pad) -> Outcome {
    let mut sim = Sim::new(level.clone());
    let m = sim.add_machine(build.clone(), 0.0);
    let mut reach = f32::MIN;
    for tick in 0..(limit * RATE) as usize {
        // Let it settle first.
        sim.machines[m].pad = if tick < 20 { Pad::default() } else { drive(&sim) };
        sim.step();
        sim.events.clear();
        reach = reach.max(sim.receiver_at(m).map_or(f32::MIN, |p| p.x));
        if let Some(time) = sim.machines[m].finished {
            return Outcome { time: Some(time), reach };
        }
        if sim.machines[m].fell || sim.machines[m].rescues > LAPSES {
            break;
        }
    }
    Outcome { time: None, reach }
}

/// How the driver behaves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Style {
    /// Holds this much throttle all the way.
    Steady(f32),
    /// Waits for moving platforms and gates to be out of the way.
    Patient(f32),
}

/// Sample machine families the prover (and the tests) draw from.
#[derive(Clone, Debug)]
pub enum Design {
    Rover(Rover),
    /// Tracks either side of a spine.
    Crawler { long: bool, weights: i32 },
    /// A rover on floats, paddling with its wheels and pushed by propellers if it has any.
    Boat { len: i32, wheel: &'static str, propellers: i32, foam: bool },
    /// A rover whose wheels are driven through 8:24 gears.
    Geared { len: i32, wheel: &'static str },
    /// A rover that hooks the far side and reels itself in.
    Hooker { len: i32, wheel: &'static str },
    /// A rover with magnets reaching down between the wheels.
    Magnetic { wheel: &'static str, magnets: i32 },
}

impl Design {
    pub fn name(&self) -> String {
        match self {
            Design::Rover(r) => format!("rover {} {}x{} {}", r.len, r.axles.len(), r.axles[0].1, r.axles[0].2.unwrap_or("free")),
            Design::Crawler { long, .. } => format!("crawler {}", if *long { "long" } else { "short" }),
            Design::Boat { wheel, propellers, foam, .. } => format!("boat {wheel} {propellers} propellers{}", if *foam { " foam" } else { "" }),
            Design::Geared { wheel, .. } => format!("geared {wheel}"),
            Design::Hooker { wheel, .. } => format!("grappler {wheel}"),
            Design::Magnetic { wheel, .. } => format!("magnetic {wheel}"),
        }
    }

    pub fn build(&self, level: u8) -> Build {
        let level = crate::levels::means(level);
        match self {
            Design::Rover(r) => r.build(level),
            Design::Crawler { long, weights } => {
                let n = if *long { 10 } else { 6 };
                let mut b = chassis("Crawler", n, level);
                for side in [1, -1] {
                    let t = b.add(if *long { "tread10" } else { "tread6" }, [0, 0, side], Orient(0));
                    b.wire(DRIVE, t, 1.0);
                    b.wire(STEER, t, -(side as f32));
                }
                b.add("beam2", [n / 2 - 1, 1, 0], Orient(0));
                b.add("receiver", [n / 2 - 1, 2, 0], Orient(0));
                for i in 0..*weights {
                    b.add("weight", [n / 2 + 1 + i, 2, 0], Orient(0));
                    b.add("beam1", [n / 2 + 1 + i, 1, 0], Orient(0));
                }
                b
            }
            Design::Boat { len, wheel, propellers, foam } => {
                let r = Rover { len: *len, axles: vec![(2, wheel, Some("motor")), (len - 3, wheel, Some("motor"))], receiver: len / 2 - 1, weights: vec![], batteries: (level > 5) as i32 };
                let mut b = r.build(level);
                b.name = "Boat".into();
                for x in [5, len / 2 - 1] {
                    for z in [1, -2] {
                        let id = if *foam { "brick22" } else { "float" };
                        let at = IVec3::new(if *foam { x } else { (len - 4) / 2 }, 0, z);
                        if let Some(id) = b.place(Part::new(kind(id), at, Orient(0)), None) {
                            b.get_mut(id).unwrap().material = crate::part::Material::Foam;
                        }
                    }
                }
                for p in &mut b.parts {
                    if p.def().family == crate::part::Family::Beams { p.material = crate::part::Material::Foam; }
                }
                for i in 0..*propellers {
                    // Under the stern: the front face takes no neighbour.
                    let p = b.add("propeller", [i, -1, 0], Orient(0));
                    b.wire(DRIVE, p, 1.0);
                }
                b
            }
            Design::Geared { len, wheel } => {
                let mut b = chassis("Geared", *len, level);
                for x in [2, len - 3] {
                    b.add("beam1", [x, 1, 0], Orient(0));
                    b.add("beam1", [x, 2, 0], Orient(0));
                    for side in [1, -1] {
                        let rot = along_z(side > 0);
                        // Motor on top turning a small gear; the big gear shares the wheel's axle below.
                        let m = b.add("motor", [x, 2, side * 2], rot);
                        b.add("gear8", [x, 2, side * 3], rot);
                        b.add("hub", [x, 0, side], rot);
                        b.add("rod1", [x, 0, side * 2], rot);
                        b.add("gear24", [x, 0, side * 3], rot);
                        b.add(wheel, [x, 0, side * 4], rot);
                        b.wire(DRIVE, m, side as f32);
                        b.wire(STEER, m, -1.0);
                    }
                }
                b.add("receiver", [len / 2 - 1, 1, 0], Orient(0));
                b
            }
            Design::Hooker { len, wheel } => {
                let r = Rover { len: *len, axles: vec![(2, wheel, Some("motor")), (len - 3, wheel, Some("motor"))], receiver: len / 2, weights: vec![], batteries: 1 };
                let mut b = r.build(level);
                b.name = "Grappler".into();
                let g = b.add("grapple", [len - 2, 1, 0], Orient(0));
                b.wire(AUX, g, 1.0);
                b
            }
            Design::Magnetic { wheel, magnets } => {
                let r = Rover { len: 12, axles: vec![(1, wheel, Some("motor")), (10, wheel, Some("motor"))], receiver: 6, weights: vec![], batteries: 1 };
                let mut b = r.build(level);
                b.name = "Magnet Car".into();
                for i in 0..*magnets {
                    let m = b.add("magnet", [4 + i, -1, 0], facing(IVec3::NEG_Y));
                    b.wire(AUX, m, 1.0);
                }
                b
            }
        }
    }

    /// Parts of the design that the story has not handed out at `level`.
    pub fn legal(&self, level: u8) -> bool {
        self.build(level).parts.iter().all(|p| p.def().unlock < crate::levels::means(level))
    }

    pub fn pad(&self, style: Style, sim: &Sim, m: usize) -> Pad {
        let throttle = match style {
            Style::Steady(t) => t,
            Style::Patient(t) => if clear_ahead(sim, m) { t } else { 0.0 },
        };
        let mut pad = pilot(sim, m, throttle);
        match self {
            Design::Hooker { .. } => pad.set(Ctl::A, 1.0),
            Design::Magnetic { .. } => pad.set(Ctl::A, 1.0),
            _ => {}
        }
        pad
    }
}

/// Would driving on now hit (or miss) something that moves? Players do this by eye.
fn clear_ahead(sim: &Sim, m: usize) -> bool {
    let machine = &sim.machines[m];
    let Some((lo, hi)) = machine.build.bounds() else { return true };
    let Some(pose) = sim.body_poses(m).next() else { return true };
    let (tail, nose) = (pose.at.x + lo.x as f32 - 1.0, pose.at.x + hi.x as f32 + 1.5);
    let top = pose.at.y + hi.y as f32 + 1.5;
    for (mover, now) in sim.level.movers.iter().zip(sim.mover_poses()) {
        let (x0, x1) = (now.at.x - mover.block.size.x * 0.5, now.at.x + mover.block.size.x * 0.5);
        let (under, over) = (now.at.y - mover.block.size.y * 0.5, now.at.y + mover.block.size.y * 0.5);
        if mover.swing != glam::Vec3::ZERO {
            // A hammer: go when it is well to one side and still on its way out.
            let (side, was) = (now.at.z - mover.block.at.z, (sim.time * std::f32::consts::TAU / mover.time).cos());
            let out = side.abs() > 4.0 && (side > 0.0) == (was * mover.spin.x * mover.swing.y < 0.0);
            if nose > x0 - 3.0 && nose < x0 + 0.5 && !out { return false }
            continue;
        }
        if mover.block.size.x > 12.0 {
            // A platform: board when level, ride until it is level with the far side.
            let ground = sim.level.start.y;
            let aboard = tail > x0 - 1.0 && nose < x1 + 2.5;
            let boarding = nose > x0 - 1.5 && !aboard && tail < x0;
            if boarding && nose < x0 + 2.0 && (over - ground).abs() > 0.5 {
                return false;
            }
            if aboard && (over - (sim.level.goal.lo.y + 0.5)).abs() > 0.45 && nose > x1 - 0.5 {
                return false;
            }
        } else if mover.button.is_none() {
            // A press: stop short unless it is high and rising, or we are already under it.
            let near = nose > x0 - 3.0 && nose < x0 + 0.5;
            let rising = under > top + 1.0 && under < top + 5.0 && {
                let phase = now.at.y - mover.block.at.y;
                phase < mover.by.y * 0.75
            };
            if near && !(rising && sim.time % 0.1 >= 0.0 && going_up(sim, mover)) {
                return false;
            }
        } else if nose > x0 - 2.0 && nose < x0 + 0.5 && under < top {
            return false;
        }
    }
    true
}

fn going_up(sim: &Sim, mover: &crate::level::Mover) -> bool {
    (sim.time / (mover.time * 2.0)).fract() < 0.5
}
