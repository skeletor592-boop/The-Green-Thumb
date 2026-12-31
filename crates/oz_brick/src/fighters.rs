//! Ready-made robots for battles, and the drivers inside them. Ordinary parts and ordinary
//! wires again: a player can take any of them to the bench and improve it.

use crate::{
    build::{Build, Part},
    catalog::kind,
    control::{Channel, Ctl, Pad},
    designs::{AUX, DRIVE, chassis, driven_axle, facing},
    grid::Orient,
    part::Material,
    sim::Sim,
};
use glam::{IVec3, Vec3, vec3};

/// When the driver uses the weapon.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Trigger {
    /// All the time.
    Always,
    /// Again and again while somebody is this close in front.
    Near(f32),
}

pub struct Fighter {
    pub name: &'static str,
    pub blurb: &'static str,
    build: fn() -> Build,
    pub trigger: Trigger,
}

impl Fighter {
    pub fn build(&self) -> Build {
        let mut b = (self.build)();
        b.name = self.name.into();
        b
    }
}

const O: Orient = Orient(0);

/// A low spine on four driven wheels with a roof of armour, a receiver and power inside.
fn body(len: i32, wheel: &str, power: i32) -> Build {
    body_with(len, wheel, power, None)
}

/// The same with a bar across the nose, and two arms on it reaching forward so many studs,
/// for things that spin between them.
fn body_with(len: i32, wheel: &str, power: i32, arms: Option<i32>) -> Build {
    let mut b = chassis("Fighter", len, u8::MAX);
    b.channels[AUX as usize] = Channel::new("Weapon", &[Ctl::A, Ctl::RUp], &[Ctl::B, Ctl::RDown]);
    let half = if wheel.ends_with("_l") { 2 } else { 1 };
    // Close together, so that it can turn on the spot.
    let x = (len - 1 - half) / 2;
    for x in [x - half + 1, x + half + 2] { driven_axle(&mut b, x, 0, "motor_battle", wheel); }
    if let Some(long) = arms {
        b.add("beam5", [len - 1, 1, -2], facing(IVec3::Z));
        for z in [-2, 2] { b.add(["beam2", "beam3"][long as usize - 2], [len, 1, z], O); }
    }
    b.add("receiver", [len / 2 - 1, 1, 0], O);
    // Batteries on the spine, behind and in front of the receiver.
    let mut left = power;
    for x in 0..len - 1 {
        if left > 0 && b.place(Part::new(kind("battery"), IVec3::new(x, 1, 0), O), None).is_some() { left -= 1 }
    }
    for p in &mut b.parts { if p.def().material_choice() { p.material = Material::Plastic } }
    b
}

/// Armour lying on top of the batteries.
fn roof(b: &mut Build, from: i32, to: i32) {
    let y = b.parts.iter().filter(|p| ["battery", "receiver"].contains(&p.def().id)).flat_map(|p| p.cells().map(|c| c.0.y)).max().unwrap_or(1) + 1;
    let mut x = from;
    while x < to {
        b.place(Part::new(kind("plate24"), IVec3::new(x, y, -2), O), None);
        x += 2;
    }
}

fn wedge(b: &mut Build, len: i32) {
    b.add("wedge", [len, 0, -2], O);
}

fn rammer() -> Build {
    let mut b = body(10, "wheel_tank", 2);
    b.add("ram", [10, 0, -1], O);
    for z in [-1, 0, 1] { b.add("spike", [12, 0, z], O); }
    b.add("plate14", [9, 1, -2], O);
    roof(&mut b, 1, 8);
    b
}

fn twister() -> Build {
    let mut b = body_with(10, "wheel_tank", 3, Some(3));
    let m = b.add("motor_weapon", [12, 2, -1], facing(IVec3::Z));
    b.add("spin_bar", [12, 2, 0], facing(IVec3::Z));
    b.wire(AUX, m, 1.0);
    roof(&mut b, 1, 8);
    b
}

fn buzzer() -> Build {
    let mut b = body_with(10, "wheel_tank", 3, Some(3));
    let m = b.add("motor_weapon", [12, 2, -1], facing(IVec3::Z));
    b.add("saw_l", [12, 2, 0], facing(IVec3::Z));
    b.wire(AUX, m, 1.0);
    roof(&mut b, 1, 8);
    b
}

fn drummer() -> Build {
    let mut b = body_with(10, "wheel_tank", 3, Some(2));
    let m = b.add("motor_weapon", [11, 2, -2], facing(IVec3::Z));
    b.add("spin_drum", [11, 2, -1], facing(IVec3::Z));
    b.wire(AUX, m, 1.0);
    roof(&mut b, 0, 7);
    b
}

fn tipper() -> Build {
    let mut b = body(10, "wheel_tank", 2);
    let f = b.add("flipper", [10, 0, 0], O);
    b.wire(AUX, f, 1.0);
    b.add("plate14", [8, 1, -2], O);
    roof(&mut b, 1, 8);
    b
}

fn basher() -> Build {
    let mut b = chassis("Basher", 10, u8::MAX);
    b.channels[AUX as usize] = Channel::new("Weapon", &[Ctl::A, Ctl::RUp], &[Ctl::B, Ctl::RDown]);
    for x in [3, 6] { driven_axle(&mut b, x, 0, "motor_battle", "wheel_tank"); }
    let up = facing(IVec3::Y);
    let h = b.add("hammer", [8, 1, 0], up);
    // Pressing swings it forward, whichever way round it was put on.
    b.wire(AUX, h, if up.applyf(Vec3::Z).z > 0.0 { -1.0 } else { 1.0 });
    b.add("receiver", [4, 1, 0], O);
    for x in 0..7 { b.place(Part::new(kind("battery"), IVec3::new(x, 1, 0), O), None); }
    b.add("ram", [10, 0, -1], O);
    roof(&mut b, 0, 5);
    b
}

fn roaster() -> Build {
    let mut b = body(12, "wheel_tank", 2);
    wedge(&mut b, 12);
    b.add("beam3", [10, 1, -1], facing(IVec3::Z));
    for z in [-1, 1] {
        let t = b.add("torch", [11, 1, z], O);
        b.wire(AUX, t, 1.0);
    }
    roof(&mut b, 1, 10);
    b
}

fn gunner() -> Build {
    let mut b = body(12, "wheel_tank", 2);
    b.add("ram", [12, 0, -1], O);
    for z in [-1, 0, 1] {
        let c = b.add("cannon", [12, 1, z], O);
        b.wire(AUX, c, 1.0);
    }
    roof(&mut b, 1, 9);
    b
}

fn borer() -> Build {
    let mut b = chassis("Borer", 10, u8::MAX);
    b.channels[AUX as usize] = Channel::new("Weapon", &[Ctl::A, Ctl::RUp], &[Ctl::B, Ctl::RDown]);
    for side in [1, -1] {
        let t = b.add("tread10", [0, 0, side], O);
        b.wire(DRIVE, t, 1.0);
        b.wire(crate::designs::STEER, t, -side as f32);
    }
    b.add("beam8", [1, 1, 0], O);
    b.add("receiver", [4, 2, 0], O);
    b.add("battery", [1, 2, 0], O);
    b.add("battery", [6, 2, 0], O);
    b.add("beam3", [9, 1, 0], O);
    b.add("brick23", [11, 2, -1], O);
    for z in [-1, 0, 1] {
        let d = b.add("drill", [if z == 0 { 13 } else { 14 }, if z == 0 { 1 } else { 2 }, z], O);
        b.wire(AUX, d, 1.0);
    }
    b.add("plate24", [2, 3, -2], O);
    b.add("plate24", [4, 3, -2], O);
    b.add("plate24", [6, 3, -2], O);
    b
}

fn puncher() -> Build {
    let mut b = body(10, "wheel_tank", 2);
    b.add("brick23", [10, 0, -1], O);
    for z in [-1, 1] { b.add("spike", [12, 0, z], O); }
    let g = b.add("glove", [10, 1, 0], O);
    b.wire(AUX, g, 1.0);
    b.add("plate14", [9, 1, -2], O);
    roof(&mut b, 1, 8);
    b
}

fn lumberjack() -> Build {
    let mut b = body(10, "wheel_tank", 3);
    b.add("beam5", [9, 1, -2], facing(IVec3::Z));
    // Two arms with the blades out in front of the wheels, one on either side.
    for z in [-2, 1] {
        let a = b.add("saw_arm", [13, 1, z], facing(IVec3::Z));
        b.wire(AUX, a, 1.0);
    }
    roof(&mut b, 1, 6);
    b
}

fn popper() -> Build {
    let mut b = body(12, "wheel_tank", 2);
    wedge(&mut b, 12);
    b.add("beam3", [10, 1, -1], facing(IVec3::Z));
    let g = b.add("gatling", [11, 1, 0], O);
    b.wire(AUX, g, 1.0);
    for z in [-1, 1] {
        let c = b.add("popgun", [11, 1, z], O);
        b.wire(AUX, c, 1.0);
    }
    roof(&mut b, 1, 9);
    b
}

/// Every ready-made robot.
pub static ALL: [Fighter; 12] = [
    Fighter { name: "Rammer", blurb: "Three spikes on a lump of steel. Drives at people.", build: rammer, trigger: Trigger::Always },
    Fighter { name: "Twister", blurb: "Winds up a heavy bar and touches you with it once.", build: twister, trigger: Trigger::Always },
    Fighter { name: "Tipper", blurb: "Gets under you and throws you over.", build: tipper, trigger: Trigger::Near(9.0) },
    Fighter { name: "Buzzer", blurb: "A saw as big as its body.", build: buzzer, trigger: Trigger::Always },
    Fighter { name: "Basher", blurb: "A hammer from above, again and again.", build: basher, trigger: Trigger::Near(12.0) },
    Fighter { name: "Drummer", blurb: "A drum of teeth that throws you upwards.", build: drummer, trigger: Trigger::Always },
    Fighter { name: "Roaster", blurb: "Lets you drive up its nose, and lights the grill.", build: roaster, trigger: Trigger::Near(12.0) },
    Fighter { name: "Gunner", blurb: "Three cannons. Keeps its distance if you let it.", build: gunner, trigger: Trigger::Near(45.0) },
    Fighter { name: "Borer", blurb: "Three drills on tracks. Slow, and hard to stop.", build: borer, trigger: Trigger::Near(14.0) },
    Fighter { name: "Puncher", blurb: "A boxing glove on a spring, and two spikes for when you come close.", build: puncher, trigger: Trigger::Near(10.0) },
    Fighter { name: "Lumberjack", blurb: "A saw on either side of the nose.", build: lumberjack, trigger: Trigger::Always },
    Fighter { name: "Popper", blurb: "Peas and corks, and it never lets go of the trigger.", build: popper, trigger: Trigger::Near(40.0) },
];

/// Turns towards the nearest machine still in it, drives there and uses the weapon.
pub fn hunt(sim: &Sim, me: usize, trigger: Trigger) -> Pad {
    let mut pad = Pad::default();
    let Some(at) = sim.receiver_at(me) else { return pad };
    let Some(pose) = sim.body_poses(me).next() else { return pad };
    let flat = |v: Vec3| vec3(v.x, 0.0, v.z);
    let near = (0..sim.machines.len()).filter(|m| *m != me && sim.machines[*m].wounds.out.is_none()).filter_map(|m| sim.receiver_at(m)).min_by(|a, b| a.distance_squared(at).total_cmp(&b.distance_squared(at)));
    // Nobody left: go and look at the middle.
    let to = near.unwrap_or(sim.level.start);
    let (ahead, right) = (flat(pose.rot * Vec3::X).normalize_or(Vec3::X), flat(pose.rot * Vec3::Z).normalize_or(Vec3::Z));
    let over = (pose.rot * Vec3::Y).y < 0.0;
    let way = flat(to - at);
    let far = way.length();
    let off = way.dot(right).atan2(way.dot(ahead));
    let mut throttle: f32 = if off.abs() < 0.5 { 1.0 } else if off.abs() < 1.2 { 0.45 } else { 0.0 };
    let mut steer: f32 = (off * 1.3).clamp(-1.0, 1.0);
    // Shoving against something that does not give: back off and come again.
    let idle = sim.machines[me].wounds.idle;
    if idle > 2.0 && (idle * 0.8).fract() < 0.6 { (throttle, steer) = (-1.0, if (idle as i32) % 2 == 0 { 0.5 } else { -0.5 }) }
    if near.is_none() && far < 6.0 { (throttle, steer) = (0.0, 0.6) }
    // On its back the wheels push the other way.
    if over { throttle = -throttle }
    pad.set(if throttle >= 0.0 { Ctl::LUp } else { Ctl::LDown }, throttle.abs());
    pad.set(if steer > 0.0 { Ctl::LRight } else { Ctl::LLeft }, steer.abs());
    let fire = near.is_some() && match trigger {
        Trigger::Always => true,
        Trigger::Near(reach) => far < reach && off.abs() < 0.6 && (sim.time * 0.9 + me as f32 * 0.37).fract() < 0.5,
    };
    if fire { pad.set(Ctl::A, 1.0) }
    pad
}

/// Fights it out: `who[k]` starts at place k. Runs until it is over or `limit` seconds.
pub fn duel(level: &crate::level::Level, who: &[usize], limit: f32) -> Sim {
    let mut sim = Sim::new(level.clone());
    sim.allow_battle();
    for (k, f) in who.iter().enumerate() { sim.add_fighter(ALL[*f].build(), k, who.len()); }
    for t in 0..(limit * crate::sim::RATE) as usize {
        for (m, f) in who.iter().enumerate() { sim.machines[m].pad = if t < 20 { Pad::default() } else { hunt(&sim, m, ALL[*f].trigger) } }
        sim.step();
        sim.events.clear();
        if sim.ending().is_some() || !sim.is_finite() { break }
    }
    sim
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{levels::arenas, sim::*};

    #[test]
    fn every_robot_holds_together_and_drives() {
        for f in &ALL {
            let b = f.build();
            assert!(b.problems().is_empty(), "{}: {:?}", f.name, b.problems());
            let mut sim = Sim::new(arenas::all()[0].clone());
            sim.allow_battle();
            sim.add_fighter(b, 0, 2);
            let from = sim.receiver_at(0).unwrap();
            for t in 0..90 {
                sim.machines[0].pad = if t < 20 { Pad::default() } else { Pad::default().with(Ctl::LUp, 1.0) };
                sim.step();
            }
            let went = sim.receiver_at(0).unwrap() - from;
            assert!(went.x > 5.0 && went.z.abs() < 3.0, "{} went {went}", f.name);
            assert!(sim.health(0) > 0.98, "{} hurts itself", f.name);
        }
    }

    #[test]
    fn fights_do_damage_and_come_out_the_same_twice() {
        let fight = || duel(&arenas::all()[0], &[0, 5], 25.0);
        let (a, b) = (fight(), fight());
        assert!(a.is_finite());
        assert!(a.machines.iter().all(|m| m.wounds.dealt > 100.0));
        assert!(a.machines.iter().any(|m| m.wounds.broken.contains(&true)), "nothing came off");
        assert_eq!((a.time, a.health(0), a.health(1), a.scattered(0)), (b.time, b.health(0), b.health(1), b.scattered(0)));
    }

    /// All arenas, four at a time in each.
    #[test]
    fn every_arena_is_playable() {
        std::thread::scope(|s| for (i, l) in arenas::all().iter().enumerate() {
            s.spawn(move || {
                let sim = duel(l, &[i % ALL.len(), (i + 2) % ALL.len(), (i + 4) % ALL.len(), (i + 9) % ALL.len()], 20.0);
                assert!(sim.is_finite(), "{}", l.name);
                assert!(sim.machines.iter().map(|m| m.wounds.dealt).sum::<f32>() > 50.0, "{}: nobody met", l.name);
                assert!(sim.machines.iter().filter(|m| m.wounds.out.is_some_and(|o| o.0 < 1.5)).count() == 0, "{}: out before it began", l.name);
            });
        });
    }

    #[test]
    fn a_machine_loses_exactly_what_broke() {
        let mut sim = Sim::new(arenas::all()[0].clone());
        sim.allow_battle();
        sim.add_fighter(ALL[0].build(), 0, 2);
        sim.add_fighter(ALL[1].build(), 1, 2);
        for _ in 0..10 { sim.step() }
        let mass = sim.machines[0].handles.len();
        let total = |s: &Sim| s.machines[0].handles.iter().map(|h| s.world.bodies[*h].mass()).sum::<f32>();
        let before = total(&sim);
        assert!(sim.scattered(0).is_empty());
        // A wheel goes.
        let wheel = sim.machines[0].build.parts.iter().position(|p| p.def().id == "wheel_tank").unwrap();
        sim.machines[0].wounds.left[wheel] = 0.0;
        sim.break_off(0, wheel);
        assert_eq!(sim.machines[0].handles.len(), mass + 1);
        assert!(!sim.machines[0].live[wheel] && sim.machines[0].live.iter().filter(|l| !**l).count() == 1);
        assert!((total(&sim) - before).abs() < 0.3, "{} was {before}", total(&sim));
        assert!(sim.health(0) < 1.0 && sim.health(0) > 0.8);
        for _ in 0..60 { sim.step() }
        assert!(sim.is_finite());
        // The receiver goes, and that is that.
        let r = sim.machines[0].receiver.unwrap();
        sim.break_off(0, r);
        sim.step();
        assert_eq!(sim.machines[0].wounds.out.map(|o| o.1), Some(Out::Broken));
        assert_eq!(sim.ending().and_then(|e| e.winner), Some(1));
    }

    #[test]
    fn armour_is_worth_its_weight() {
        let hp = |id: &str| toughness(&Part::new(kind(id), IVec3::ZERO, O));
        assert!(hp("plate24") > 2.5 * hp("brick24"));
        assert!(hp("receiver_tank") > 1.5 * hp("receiver"));
        assert!(crate::catalog::all().iter().all(|d| d.bite > 0.0 && d.cut >= 0.0 && d.tough > 0.0));
    }

    #[test]
    fn nothing_breaks_outside_a_battle() {
        let mut sim = Sim::new(arenas::all()[0].clone());
        sim.bump = true;
        sim.add_fighter(ALL[3].build(), 0, 2);
        sim.add_fighter(ALL[1].build(), 1, 2);
        for _ in 0..240 {
            for m in 0..2 { sim.machines[m].pad = hunt(&sim, m, Trigger::Always) }
            sim.step();
        }
        assert!(sim.machines.iter().all(|m| !m.wounds.broken.contains(&true)));
    }

    /// Whoever loses their receiver flies apart, stays finite, and the other one wins.
    #[test]
    fn a_knock_out_scatters_the_loser() {
        let mut sim = duel(crate::levels::number(201), &[4, 0], 0.5);
        let r = sim.machines[0].receiver.unwrap();
        sim.break_off(0, r);
        let before = sim.machines[0].handles.len();
        for _ in 0..90 { sim.step() }
        assert!(sim.machines[0].handles.len() >= before + 4, "{} then {}", before, sim.machines[0].handles.len());
        assert_eq!(sim.ending().and_then(|e| e.winner), Some(1));
        assert!(sim.body_poses(0).all(|p| p.at.is_finite() && p.at.length() < 400.0));
    }
}
