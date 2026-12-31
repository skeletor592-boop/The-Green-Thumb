//! Weapons to break the other machine with, and armour against theirs. Off the arena they are
//! only odd-shaped bricks; what they do there is in `sim/battle.rs`.

use super::*;
use std::f32::consts::PI;

const IRON: [u8; 3] = [112, 120, 130];
const HOT: [u8; 3] = [214, 60, 36];
const NIGHT: [u8; 3] = [44, 46, 56];
const UP: Quat = Quat::from_xyzw(0.0, 0.0, std::f32::consts::FRAC_1_SQRT_2, std::f32::consts::FRAC_1_SQRT_2);

impl PartDef {
    fn hurts(mut self, bite: f32, cut: f32) -> Self {
        (self.bite, self.cut) = (bite, cut);
        self
    }
    fn tough(mut self, times: f32) -> Self {
        self.tough = times;
        self
    }
}

/// Something round that goes on a shaft, its cells in the plane of the wheel.
fn blade(id: &'static str, name: &'static str, blurb: &'static str, unlock: u8, r: f32, wide: i32, colour: [u8; 3]) -> PartDef {
    let reach = (r - 0.5).ceil() as i32;
    let mut p = new(id, name, blurb, Family::Weapons, unlock, colour);
    for x in 0..wide {
        for y in -reach..=reach {
            for z in -reach..=reach {
                if vec3(0.0, (y.abs() as f32 - 0.5).max(0.0), (z.abs() as f32 - 0.5).max(0.0)).length() < r - 0.15 { p = p.cell(ivec3(x, y, z), 0) }
            }
        }
    }
    p.socket(IVec3::ZERO, &[IVec3::NEG_X], 0).socket(ivec3(wide - 1, 0, 0), &[IVec3::X], 0)
}

fn saw(id: &'static str, name: &'static str, blurb: &'static str, unlock: u8, r: f32, teeth: u8, cut: f32) -> PartDef {
    blade(id, name, blurb, unlock, r, 1, IRON).hit(0, Solid::Disc(r, 0.5), Vec3::ZERO, 0.7).grip(0.35)
        .look(0, Prim::Gear(r - 0.14, 0.24, teeth), Vec3::ZERO, Tint::Metal).look(0, Prim::Disc(r * 0.55, 0.32), Vec3::ZERO, Tint::Main).look(0, Prim::Disc(0.28, 1.0), Vec3::ZERO, Tint::Dark)
        .weighs(0.6).hurts(2.0, cut).tough(3.0)
}

/// A plate with studs on top, made of the hard stuff.
fn plate(id: &'static str, name: &'static str, blurb: &'static str, unlock: u8, x: i32, z: i32) -> PartDef {
    let mid = vec3((x - 1) as f32 * 0.5, 0.0, (z - 1) as f32 * 0.5);
    let (sx, sz) = (x as f32, z as f32);
    let mut p = new(id, name, blurb, Family::Armour, unlock, IRON).solid(IVec3::ZERO, ivec3(x - 1, 0, z - 1), 0, 0.8)
        .look(0, Prim::Block(vec3(sx, 0.98, sz)), mid, Tint::Main).look(0, Prim::Studs(x, z), mid, Tint::Metal)
        .look(0, Prim::Block(vec3(sx + 0.04, 0.3, sz + 0.04)), mid, Tint::Shade);
    for cx in [0, x - 1] { for cz in [0, z - 1] { p = p.look(0, Prim::Ball(0.14), vec3(cx as f32 + if cx == 0 { -0.32 } else { 0.32 }, 0.24, cz as f32 + if cz == 0 { -0.5 } else { 0.5 }), Tint::Metal) } }
    p.weighs(0.5).tough(3.2)
}

/// A handle that swings a head about z when it is told to.
fn swinger(id: &'static str, name: &'static str, blurb: &'static str, unlock: u8, long: i32, device: Device) -> PartDef {
    let mut p = new(id, name, blurb, Family::Weapons, unlock, HOT).solid(IVec3::ZERO, IVec3::ZERO, 0, 1.0).face(IVec3::ZERO, IVec3::X, None)
        .look(0, Prim::Block(vec3(0.9, 0.98, 0.98)), vec3(-0.05, 0.0, 0.0), Tint::Main).look(0, Prim::Disc(0.42, 1.04), vec3(0.3, 0.0, 0.0), Tint::Dark).turned(Quat::from_rotation_y(FRAC_PI_2));
    for x in 1..=long { p = p.cell(ivec3(x, 0, 0), 1) }
    p.joint(0, 1, vec3(0.3, 0.0, 0.0), Vec3::Z, JointKind::Swing { min: -2.2, max: 2.2 }).device(device).weighs(0.4)
}

/// The cells of something round, `r` wide, that turns on the front of `p`.
fn round(mut p: PartDef, r: f32) -> PartDef {
    let reach = (r - 0.5).ceil() as i32;
    for y in -reach..=reach {
        for z in -reach..=reach {
            if vec3(0.0, (y.abs() as f32 - 0.5).max(0.0), (z.abs() as f32 - 0.5).max(0.0)).length() < r - 0.15 { p = p.cell(ivec3(1, y, z), 1) }
        }
    }
    p
}

pub fn make() -> Vec<PartDef> {
    use Device as D;
    use JointKind as J;
    let o = IVec3::ZERO;
    let i = ivec3;
    let v = vec3;
    let sideways = Quat::from_rotation_y(FRAC_PI_2);
    vec![
        // ---------------------------------------------------------------- things that spin
        saw("saw_s", "Small Saw", "Put it on a fast motor and lean on somebody.", 6, 1.5, 24, 4.0),
        saw("saw_l", "Big Saw", "Reaches further and bites deeper. Give it a strong motor.", 24, 2.5, 40, 5.5),
        saw("saw_xl", "Sawmill Blade", "Seven studs across. Everyone will hear it coming.", 63, 3.5, 56, 6.5),
        blade("spin_bar", "Spinning Bar", "A heavy bar for a shaft. Let it wind up, then touch something once.", 15, 2.5, 1, HOT)
            .hit(0, Solid::Block(v(0.8, 5.0, 0.9)), Vec3::ZERO, 1.0).look(0, Prim::Block(v(0.8, 5.0, 0.9)), Vec3::ZERO, Tint::Main).look(0, Prim::Block(v(0.86, 0.9, 1.1)), v(0.0, 2.1, 0.0), Tint::Metal).look(0, Prim::Block(v(0.86, 0.9, 1.1)), v(0.0, -2.1, 0.0), Tint::Metal)
            .look(0, Prim::Disc(0.6, 0.98), Vec3::ZERO, Tint::Dark).weighs(1.3).hurts(3.4, 1.0).tough(4.0),
        blade("spin_drum", "Tooth Drum", "A steel drum with teeth. Throws whatever it catches upwards.", 34, 1.5, 3, NIGHT)
            .hit(0, Solid::Disc(1.45, 2.9), v(1.0, 0.0, 0.0), 0.9).look(0, Prim::Disc(1.2, 2.9), v(1.0, 0.0, 0.0), Tint::Main)
            .look(0, Prim::Block(v(0.7, 2.95, 0.6)), v(0.1, 0.0, 0.0), Tint::Metal).look(0, Prim::Block(v(0.7, 0.6, 2.95)), v(1.0, 0.0, 0.0), Tint::Metal).look(0, Prim::Block(v(0.7, 2.95, 0.6)), v(1.9, 0.0, 0.0), Tint::Metal)
            .look(0, Prim::Disc(0.28, 3.1), v(1.0, 0.0, 0.0), Tint::Dark).weighs(0.9).hurts(3.0, 1.6).tough(4.0),
        {
            let mut p = blade("spin_star", "Spinning Star", "Five spikes on a shaft.", 42, 2.5, 1, YELLOW).hit(0, Solid::Disc(2.3, 0.6), Vec3::ZERO, 0.6).look(0, Prim::Disc(1.0, 0.8), Vec3::ZERO, Tint::Main);
            for k in 0..5 { p = p.look(0, Prim::Cone(0.55, 1.7), Quat::from_rotation_x(k as f32 * PI * 0.4) * Vec3::Y * 0.8, Tint::Metal).turned(Quat::from_rotation_x(k as f32 * PI * 0.4) * UP) }
            p.weighs(0.8).hurts(3.2, 2.6).tough(3.0)
        },
        {
            let mut p = blade("spin_ring", "Shell Ring", "Wide and heavy. Lay it flat and the whole machine is a weapon.", 71, 3.5, 1, HOT).hit(0, Solid::Disc(3.45, 0.8), Vec3::ZERO, 0.5).look(0, Prim::Disc(3.2, 0.7), Vec3::ZERO, Tint::Main).look(0, Prim::Disc(1.4, 0.9), Vec3::ZERO, Tint::Dark);
            for k in 0..4 { p = p.look(0, Prim::Block(v(0.8, 1.0, 0.8)), Quat::from_rotation_x(k as f32 * FRAC_PI_2) * v(0.0, 3.05, 0.0), Tint::Metal).turned(Quat::from_rotation_x(k as f32 * FRAC_PI_2)) }
            p.weighs(0.9).hurts(3.4, 1.2).tough(4.0)
        },
        {
            // Its own motor, so it only needs a wire.
            let mut p = new("drill", "Drill", "Turns by itself when powered. Push it in and hold.", Family::Weapons, 29, YELLOW).solid(i(-1, 0, 0), o, 0, 1.0).face(o, IVec3::X, None)
                .cell(i(1, 0, 0), 1).cell(i(2, 0, 0), 1).joint(0, 1, v(0.5, 0.0, 0.0), Vec3::X, J::Spin { drag: 0.0 })
                .hit(1, Solid::Disc(0.42, 1.0), v(1.0, 0.0, 0.0), 1.0).grip(0.4).hit(1, Solid::Disc(0.24, 1.1), v(2.0, 0.0, 0.0), 1.0).grip(0.4)
                .look(0, Prim::Block(v(1.9, 0.98, 0.98)), v(-0.5, 0.0, 0.0), Tint::Main).look(0, Prim::Disc(0.46, 0.2), v(0.44, 0.0, 0.0), Tint::Dark).look(1, Prim::Cone(0.46, 2.1), v(0.5, 0.0, 0.0), Tint::Metal);
            for k in 0..5 { p = p.look(1, Prim::Disc(0.46 - k as f32 * 0.08, 0.12), v(0.75 + k as f32 * 0.36, 0.0, 0.0), Tint::Shade).turned(Quat::from_rotation_z(0.22)) }
            p.device(D::Motor { torque: 260.0, speed: 40.0 }).weighs(0.5).hurts(2.2, 14.0).tough(2.4)
        },
        motor("motor_weapon", "Weapon Motor", "Winds a heavy blade up to a terrible speed. Eats two batteries.", 33, HOT, 3, 1, D::Motor { torque: 620.0, speed: 38.0 }).tough(2.0),
        motor("motor_battle", "Battle Motor", "Twice as strong as the ordinary one, for machines that carry armour.", 37, IRON, 2, 1, D::Motor { torque: 950.0, speed: 13.0 }).tough(2.4),

        // ---------------------------------------------------------------- things that swing
        swinger("hammer", "Hammer", "Swings over when you press. Wire it to a button and time it.", 19, 5, D::Servo { torque: 3400.0, range: 1.75, speed: 13.0 })
            .cell(i(5, 1, 0), 1).cell(i(5, -1, 0), 1).hit(1, Solid::Block(v(4.0, 0.5, 0.5)), v(2.5, 0.0, 0.0), 1.0).hit(1, Solid::Block(v(1.0, 2.9, 0.98)), v(5.0, 0.0, 0.0), 2.6)
            .look(1, Prim::Block(v(4.4, 0.44, 0.44)), v(2.5, 0.0, 0.0), Tint::Shade).look(1, Prim::Block(v(1.0, 2.5, 0.98)), v(5.0, 0.0, 0.0), Tint::Metal).look(1, Prim::Block(v(1.06, 0.4, 1.04)), v(5.0, 1.26, 0.0), Tint::Dark).look(1, Prim::Block(v(1.06, 0.4, 1.04)), v(5.0, -1.26, 0.0), Tint::Dark)
            .hurts(3.0, 0.0).tough(3.0),
        swinger("axe", "Axe", "A hammer with an edge. Less weight, more bite.", 38, 5, D::Servo { torque: 2600.0, range: 1.75, speed: 16.0 })
            .cell(i(5, -1, 0), 1).cell(i(4, -1, 0), 1).hit(1, Solid::Block(v(4.6, 0.5, 0.5)), v(2.8, 0.0, 0.0), 1.0).hit(1, Solid::Block(v(1.9, 1.4, 0.4)), v(4.5, -0.7, 0.0), 2.2)
            .look(1, Prim::Block(v(4.9, 0.44, 0.44)), v(2.7, 0.0, 0.0), Tint::Shade).look(1, Prim::Block(v(1.4, 1.0, 0.4)), v(4.5, -0.5, 0.0), Tint::Metal).look(1, Prim::Block(v(2.1, 0.5, 0.16)), v(4.5, -1.2, 0.0), Tint::Metal)
            .hurts(4.4, 1.0).tough(2.6),
        {
            let mut p = swinger("flipper", "Flipper", "Get under them, press, and over they go.", 11, 3, D::Servo { torque: 5200.0, range: 1.0, speed: 14.0 });
            for x in 1..=3 { for z in -1..=1 { p = p.cell(i(x, -1, z), 1) } }
            p.hit(1, Solid::Block(v(2.9, 0.34, 2.9)), v(2.1, -1.05, 0.0), 1.2).grip(0.5).look(1, Prim::Block(v(2.4, 0.3, 2.9)), v(1.8, -1.05, 0.0), Tint::Main).look(1, Prim::Ramp(v(0.9, 0.3, 2.9)), v(3.4, -1.05, 0.0), Tint::Metal)
                .look(1, Prim::Block(v(2.6, 0.4, 0.5)), v(1.6, -0.45, 0.0), Tint::Dark).turned(Quat::from_rotation_z(-0.4)).tough(3.0).hurts(1.4, 0.0)
        },
        {
            let mut p = swinger("flipper_big", "Big Flipper", "Throws a heavy machine right over the wall.", 58, 5, D::Servo { torque: 13000.0, range: 0.95, speed: 14.0 });
            for x in 1..=5 { for z in -2..=2 { p = p.cell(i(x, -1, z), 1) } }
            p.hit(1, Solid::Block(v(4.9, 0.4, 4.9)), v(3.1, -1.0, 0.0), 1.0).grip(0.5).look(1, Prim::Block(v(4.2, 0.36, 4.9)), v(2.7, -1.0, 0.0), Tint::Main).look(1, Prim::Ramp(v(1.2, 0.36, 4.9)), v(5.3, -1.0, 0.0), Tint::Metal)
                .look(1, Prim::Block(v(3.8, 0.4, 0.5)), v(2.0, -0.4, 1.2), Tint::Dark).turned(Quat::from_rotation_z(-0.28)).look(1, Prim::Block(v(3.8, 0.4, 0.5)), v(2.0, -0.4, -1.2), Tint::Dark).turned(Quat::from_rotation_z(-0.28)).tough(3.2).hurts(1.4, 0.0)
        },
        swinger("jaw", "Crusher Jaw", "Mount two facing each other. Closes slowly and does not stop.", 48, 3, D::Servo { torque: 9000.0, range: 0.9, speed: 3.0 })
            .hit(1, Solid::Block(v(2.8, 0.8, 0.8)), v(2.0, 0.0, 0.0), 1.2).look(1, Prim::Block(v(2.4, 0.8, 0.8)), v(1.8, 0.0, 0.0), Tint::Main)
            .look(1, Prim::Cone(0.36, 1.2), v(3.0, 0.2, 0.0), Tint::Metal).turned(Quat::from_rotation_z(-FRAC_PI_2)).look(1, Prim::Cone(0.3, 1.0), v(2.0, 0.2, 0.0), Tint::Metal).turned(Quat::from_rotation_z(-FRAC_PI_2))
            .hurts(6.0, 1.0).tough(3.4),

        // ---------------------------------------------------------------- things that are sharp
        gadget("spike", "Spike", "Points at them. Drive.", Family::Weapons, 3, IRON).look(0, Prim::Cone(0.42, 1.2), v(0.2, 0.0, 0.0), Tint::Metal).weighs(0.6).hurts(2.6, 0.6).tough(2.4),
        new("spike_long", "Lance", "Reaches them before they reach you.", Family::Weapons, 22, IRON).solid(o, o, 0, 1.0).face(o, IVec3::X, None).cell(i(1, 0, 0), 0).cell(i(2, 0, 0), 0).cell(i(3, 0, 0), 0)
            .hit(0, Solid::Block(v(3.2, 0.5, 0.5)), v(2.0, 0.0, 0.0), 1.0).look(0, Prim::Block(v(0.9, 0.98, 0.98)), v(-0.05, 0.0, 0.0), Tint::Main).look(0, Prim::Cone(0.4, 3.3), v(0.4, 0.0, 0.0), Tint::Metal).weighs(0.7).hurts(3.4, 0.6).tough(2.6),
        {
            let mut p = new("spike_strip", "Spike Strip", "Four spikes in a row. Nobody leans on this side.", Family::Weapons, 14, IRON).solid(o, i(0, 0, 3), 0, 1.0);
            for z in 0..4 { p = p.face(i(0, 0, z), IVec3::X, None).look(0, Prim::Cone(0.4, 1.0), v(0.3, 0.0, z as f32), Tint::Metal) }
            p.look(0, Prim::Block(v(0.86, 0.98, 3.98)), v(-0.07, 0.0, 1.5), Tint::Main).weighs(0.6).hurts(2.4, 0.6).tough(3.0)
        },
        new("ram", "Ram", "A solid lump of steel for the front. The faster you are, the more it hurts.", Family::Weapons, 9, NIGHT).solid(o, i(1, 0, 2), 0, 1.0).look(0, Prim::Block(v(1.3, 0.98, 2.98)), v(0.15, 0.0, 1.0), Tint::Main)
            .look(0, Prim::Block(v(0.6, 0.8, 2.6)), v(1.15, 0.0, 1.0), Tint::Metal).look(0, Prim::Block(v(1.34, 0.24, 3.02)), v(0.15, 0.0, 1.0), Tint::Hex(0xe8b83c)).weighs(1.5).hurts(2.6, 0.0).tough(5.0),
        {
            let mut p = new("chomper", "Teeth", "A row of teeth for the front of a deck.", Family::Weapons, 52, WHITE).solid(o, i(0, 0, 5), 0, 1.0);
            for z in 0..6 { p = p.look(0, Prim::Cone(0.42, 0.9), v(0.4, -0.05, z as f32), Tint::Main) }
            p.look(0, Prim::Block(v(0.9, 0.98, 5.98)), v(0.0, 0.0, 2.5), Tint::Hex(0xc2404a)).weighs(0.5).hurts(2.8, 0.8).tough(3.0)
        },
        new("flail", "Flail Ball", "Tie it to a rope or a chain and spin around.", Family::Weapons, 27, NIGHT).cell(o, 0).socket(o, &crate::grid::DIRS, 0).hit(0, Solid::Ball(0.72), Vec3::ZERO, 1.0).look(0, Prim::Ball(0.62), Vec3::ZERO, Tint::Main)
            .look(0, Prim::Cone(0.22, 0.44), v(0.5, 0.0, 0.0), Tint::Metal).look(0, Prim::Cone(0.22, 0.44), v(-0.5, 0.0, 0.0), Tint::Metal).turned(Quat::from_rotation_y(PI)).look(0, Prim::Cone(0.22, 0.44), v(0.0, 0.5, 0.0), Tint::Metal).turned(UP)
            .look(0, Prim::Cone(0.22, 0.44), v(0.0, 0.0, 0.5), Tint::Metal).turned(Quat::from_rotation_y(-FRAC_PI_2)).look(0, Prim::Cone(0.22, 0.44), v(0.0, 0.0, -0.5), Tint::Metal).turned(sideways).tied(Vec3::ZERO).weighs(3.2).hurts(3.2, 0.8).tough(5.0),

        // ---------------------------------------------------------------- things that go bang
        gadget("torch", "Flame Thrower", "Cooks whatever is right in front of it. Three studs of reach.", Family::Weapons, 31, HOT).look(0, Prim::Disc(0.3, 0.5), v(0.4, 0.0, 0.0), Tint::Dark).look(0, Prim::Disc(0.2, 0.2), v(0.7, 0.0, 0.0), Tint::Glow(0xff8030))
            .look(0, Prim::Disc(0.24, 0.7), v(-0.1, 0.52, 0.0), Tint::Hex(0xe8b83c)).device(D::Torch { heat: 75.0, reach: 4.5 }).tough(2.0),
        new("cannon", "Pea Cannon", "One dried pea every second and a half. Kicks back.", Family::Weapons, 25, TEAL).solid(o, i(1, 0, 0), 0, 0.9).face(i(1, 0, 0), IVec3::X, None).look(0, Prim::Block(v(1.2, 0.98, 0.98)), v(-0.1, 0.0, 0.0), Tint::Main)
            .look(0, Prim::Disc(0.34, 1.3), v(1.0, 0.1, 0.0), Tint::Dark).look(0, Prim::Tyre(0.42, 0.24, 0), v(1.55, 0.1, 0.0), Tint::Metal).device(D::Cannon { force: 30.0, reach: 60.0, reload: 1.5 }).weighs(0.5).tough(1.8),
        new("cannon_big", "Marble Cannon", "Slow to load. Worth the wait.", Family::Weapons, 66, NIGHT).solid(o, i(2, 1, 1), 0, 0.8).face(i(2, 0, 0), IVec3::X, None).face(i(2, 1, 0), IVec3::X, None).face(i(2, 0, 1), IVec3::X, None).face(i(2, 1, 1), IVec3::X, None)
            .look(0, Prim::Block(v(1.8, 1.96, 1.96)), v(0.4, 0.5, 0.5), Tint::Main).look(0, Prim::Disc(0.72, 1.9), v(1.8, 0.5, 0.5), Tint::Dark).look(0, Prim::Tyre(0.86, 0.36, 0), v(2.5, 0.5, 0.5), Tint::Metal).look(0, Prim::Block(v(0.5, 0.2, 1.0)), v(0.1, 1.55, 0.5), Tint::Glow(0xff5030))
            .device(D::Cannon { force: 120.0, reach: 80.0, reload: 4.0 }).weighs(0.7).tough(2.4),
        gadget("jammer", "Jammer", "A bolt that switches their power off for two seconds. Eight seconds to load.", Family::Weapons, 45, PURPLE).look(0, Prim::Coil(0.32, 0.8), v(0.6, 0.0, 0.0), Tint::Metal).turned(Quat::from_rotation_z(-FRAC_PI_2)).look(0, Prim::Ball(0.22), v(1.05, 0.0, 0.0), Tint::Glow(0xa080ff))
            .device(D::Jammer { reach: 9.0, time: 2.0 }).tough(2.0),

        gadget("popgun", "Popgun", "Tiny, light and quick: two corks a second. Put on a few.", Family::Weapons, 12, ORANGE).look(0, Prim::Disc(0.2, 0.9), v(0.6, 0.0, 0.0), Tint::Dark).look(0, Prim::Tyre(0.28, 0.2, 0), v(1.0, 0.0, 0.0), Tint::Metal).look(0, Prim::Block(v(0.3, 0.3, 0.3)), v(-0.2, 0.6, 0.0), Tint::Metal)
            .device(D::Cannon { force: 9.0, reach: 40.0, reload: 0.5 }).tough(1.6),
        new("cannon_twin", "Twin Cannon", "Two barrels, one trigger.", Family::Weapons, 49, GREEN).solid(o, i(1, 0, 1), 0, 0.9).face(i(1, 0, 0), IVec3::X, None).face(i(1, 0, 1), IVec3::X, None).look(0, Prim::Block(v(1.2, 0.98, 1.98)), v(-0.1, 0.0, 0.5), Tint::Main)
            .look(0, Prim::Disc(0.32, 1.5), v(1.1, 0.0, 0.0), Tint::Dark).look(0, Prim::Disc(0.32, 1.5), v(1.1, 0.0, 1.0), Tint::Dark).look(0, Prim::Tyre(0.42, 0.26, 0), v(1.75, 0.0, 0.0), Tint::Metal).look(0, Prim::Tyre(0.42, 0.26, 0), v(1.75, 0.0, 1.0), Tint::Metal)
            .device(D::Cannon { force: 48.0, reach: 60.0, reload: 1.8 }).weighs(0.5).tough(2.0),
        new("blunderbuss", "Blunderbuss", "A mouthful of gravel. Only works when you can smell them.", Family::Weapons, 57, [150, 92, 48]).solid(o, i(2, 0, 0), 0, 0.9).face(i(2, 0, 0), IVec3::X, None).look(0, Prim::Block(v(1.6, 0.98, 0.9)), v(0.1, 0.0, 0.0), Tint::Main)
            .look(0, Prim::Disc(0.3, 1.6), v(1.4, 0.1, 0.0), Tint::Hex(0xc99a3c)).look(0, Prim::Cone(0.62, 1.1), v(2.75, 0.1, 0.0), Tint::Hex(0xc99a3c)).turned(Quat::from_rotation_y(PI)).look(0, Prim::Disc(0.5, 0.08), v(2.72, 0.1, 0.0), Tint::Dark)
            .device(D::Cannon { force: 85.0, reach: 9.0, reload: 2.4 }).weighs(0.6).tough(2.2),
        {
            let mut p = new("gatling", "Pea Shooter", "Six barrels and a big bag of peas. Never stops.", Family::Weapons, 74, NIGHT).solid(o, i(2, 0, 0), 0, 0.9).face(i(2, 0, 0), IVec3::X, None).look(0, Prim::Block(v(1.5, 0.98, 0.98)), v(0.25, 0.0, 0.0), Tint::Main).look(0, Prim::Ball(0.5), v(0.2, 0.6, 0.0), Tint::Hex(0x58b050));
            for k in 0..6 { let t = k as f32 * PI / 3.0; p = p.look(0, Prim::Disc(0.12, 2.0), v(1.9, t.cos() * 0.3, t.sin() * 0.3), Tint::Metal) }
            p.look(0, Prim::Disc(0.46, 0.2), v(2.5, 0.0, 0.0), Tint::Dark).device(D::Cannon { force: 6.0, reach: 45.0, reload: 0.2 }).weighs(0.6).tough(2.0)
        },

        // ---------------------------------------------------------------- saws with a motor of their own
        {
            let mut p = new("saw_arm", "Saw Arm", "A saw on an arm, motor and all. Wire it, and that is it.", Family::Weapons, 21, ORANGE).solid(o, i(0, 0, 3), 0, 0.8).face(o, IVec3::X, None).face(i(0, 0, 1), IVec3::X, None)
                .look(0, Prim::Block(v(0.8, 0.8, 3.9)), v(0.0, 0.0, 1.5), Tint::Main).look(0, Prim::Disc(0.62, 0.98), v(0.0, 0.0, 0.0), Tint::Dark).look(0, Prim::Block(v(0.98, 0.98, 1.0)), v(0.0, 0.0, 3.0), Tint::Dark);
            p.symmetric = 1;
            round(p, 1.5).joint(0, 1, v(0.5, 0.0, 0.0), Vec3::X, J::Spin { drag: 0.0 }).hit(1, Solid::Disc(1.5, 0.5), v(1.0, 0.0, 0.0), 0.7).grip(0.35)
                .look(1, Prim::Gear(1.36, 0.24, 24), v(1.0, 0.0, 0.0), Tint::Metal).look(1, Prim::Disc(0.8, 0.32), v(1.0, 0.0, 0.0), Tint::Main).look(1, Prim::Disc(0.24, 1.0), v(0.9, 0.0, 0.0), Tint::Dark)
                .device(D::Motor { torque: 240.0, speed: 34.0 }).weighs(0.5).hurts(2.0, 4.0).tough(2.6)
        },
        {
            let p = new("mower", "Mower Deck", "A motor with a long bar. Tip it over and it cuts grass, ankles and axles.", Family::Weapons, 47, RED).solid(i(0, -1, -1), i(0, 1, 1), 0, 0.7).face(o, IVec3::X, None)
                .look(0, Prim::Disc(1.45, 0.8), v(-0.05, 0.0, 0.0), Tint::Main).look(0, Prim::Disc(0.7, 0.98), Vec3::ZERO, Tint::Dark);
            round(p, 2.5).joint(0, 1, v(0.5, 0.0, 0.0), Vec3::X, J::Spin { drag: 0.0 }).hit(1, Solid::Block(v(0.6, 4.9, 0.8)), v(1.0, 0.0, 0.0), 1.0).grip(0.4)
                .look(1, Prim::Block(v(0.3, 4.9, 0.8)), v(1.0, 0.0, 0.0), Tint::Metal).look(1, Prim::Block(v(0.5, 0.7, 0.9)), v(1.0, 2.1, 0.0), Tint::Hex(0xe8b83c)).look(1, Prim::Block(v(0.5, 0.7, 0.9)), v(1.0, -2.1, 0.0), Tint::Hex(0xe8b83c)).look(1, Prim::Disc(0.4, 0.9), v(0.95, 0.0, 0.0), Tint::Dark)
                .device(D::Motor { torque: 520.0, speed: 26.0 }).weighs(0.6).hurts(3.0, 1.4).tough(3.0)
        },

        // ---------------------------------------------------------------- things that push
        {
            let mut p = piston("pusher", "Pusher", "A plate on a piston. Out of the arena with you.", 16, 3, 3.0, 5200.0, 13.0, false);
            for y in -1..=1 { for z in -1..=1 { if (y, z) != (0, 0) { p = p.cell(i(3, y, z), 1) } } }
            p.family = Family::Weapons;
            p.hit(1, Solid::Block(v(0.6, 2.9, 2.9)), v(3.15, 0.0, 0.0), 0.8).look(1, Prim::Block(v(0.5, 2.9, 2.9)), v(3.2, 0.0, 0.0), Tint::Main).look(1, Prim::Block(v(0.54, 0.4, 2.94)), v(3.2, 0.9, 0.0), Tint::Hex(0xe8b83c)).look(1, Prim::Block(v(0.54, 0.4, 2.94)), v(3.2, -0.9, 0.0), Tint::Hex(0xe8b83c)).hurts(1.6, 0.0).tough(3.2)
        },
        {
            let mut p = piston("glove", "Boxing Glove", "On a spring. Knock, knock.", 28, 2, 3.4, 5600.0, 46.0, true);
            for y in 0..=1 { for z in -1..=1 { if (y, z) != (0, 0) { p = p.cell(i(2, y, z), 1) } } }
            p.family = Family::Weapons;
            p.hit(1, Solid::Ball(1.05), v(2.9, 0.2, 0.0), 1.0).look(1, Prim::Ball(1.05), v(2.9, 0.2, 0.0), Tint::Main).look(1, Prim::Ball(0.5), v(2.8, 0.4, 0.95), Tint::Main).look(1, Prim::Disc(0.66, 0.5), v(1.95, 0.05, 0.0), Tint::Hex(0xf4f2ec)).hurts(2.2, 0.0).tough(3.4)
        },
        {
            let mut p = piston("harpoon", "Stabber", "A spike that shoots out three studs and comes back for more.", 41, 3, 3.0, 5000.0, 44.0, true);
            p.family = Family::Weapons;
            p.cell(i(4, 0, 0), 1).hit(1, Solid::Block(v(1.9, 0.44, 0.44)), v(4.0, 0.0, 0.0), 1.0).look(1, Prim::Cone(0.44, 1.8), v(3.4, 0.0, 0.0), Tint::Metal).hurts(4.2, 0.6).tough(3.0)
        },
        {
            let mut p = piston("shover", "Wall Shover", "Seven studs wide and very sure of itself.", 64, 4, 4.0, 14000.0, 8.0, false);
            for z in -3..=3 { for y in 0..=1 { if (y, z) != (0, 0) { p = p.cell(i(4, y, z), 1) } } }
            p.family = Family::Weapons;
            p = p.hit(1, Solid::Block(v(0.8, 1.9, 6.9)), v(4.1, 0.5, 0.0), 0.7).look(1, Prim::Block(v(0.6, 1.9, 6.9)), v(4.15, 0.5, 0.0), Tint::Main);
            for z in 0..4 { p = p.look(1, Prim::Block(v(0.64, 1.92, 0.5)), v(4.16, 0.5, z as f32 * 1.8 - 2.7), Tint::Hex(0xe8b83c)) }
            p.hurts(1.6, 0.0).tough(3.6)
        },

        // ---------------------------------------------------------------- things that throw
        {
            // Faces the front with the spoon behind it, so that it comes over the top.
            let mut p = swinger("catapult", "Catapult", "A spoon on a strong arm. Whatever lies in it goes for a flight.", 30, 5, D::Servo { torque: 5200.0, range: 1.9, speed: 19.0 });
            for z in [-1, 1] { for x in 4..=5 { p = p.cell(i(x, 0, z), 1) } }
            p.hit(1, Solid::Block(v(3.0, 0.4, 0.5)), v(2.0, -0.2, 0.0), 1.0).hit(1, Solid::Block(v(2.0, 0.3, 2.8)), v(4.5, -0.3, 0.0), 0.8).hit(1, Solid::Block(v(0.3, 0.7, 2.8)), v(5.4, 0.1, 0.0), 0.8)
                .look(1, Prim::Block(v(3.4, 0.4, 0.5)), v(2.1, -0.2, 0.0), Tint::Hex(0x9a6a3c)).look(1, Prim::Block(v(2.0, 0.3, 2.8)), v(4.5, -0.3, 0.0), Tint::Main).look(1, Prim::Block(v(0.3, 0.7, 2.8)), v(5.35, 0.1, 0.0), Tint::Main)
                .look(1, Prim::Block(v(2.0, 0.6, 0.24)), v(4.5, 0.0, 1.3), Tint::Shade).look(1, Prim::Block(v(2.0, 0.6, 0.24)), v(4.5, 0.0, -1.3), Tint::Shade).hurts(1.4, 0.0).tough(2.6)
        },
        {
            let mut p = swinger("pitchfork", "Pitchfork", "Low prongs that slide under, then toss.", 39, 5, D::Servo { torque: 9000.0, range: 1.25, speed: 15.0 });
            for z in -2..=2 { if z != 0 { p = p.cell(i(2, 0, z), 1) } }
            for z in [-2, 0, 2] { for x in 2..=5 { p = p.cell(i(x, -1, z), 1) } p = p.hit(1, Solid::Block(v(3.6, 0.3, 0.4)), v(3.8, -1.05, z as f32), 1.0).grip(0.4).look(1, Prim::Cone(0.24, 3.8), v(1.9, -1.05, z as f32), Tint::Metal).look(1, Prim::Block(v(0.4, 1.0, 0.4)), v(2.0, -0.6, z as f32), Tint::Shade) }
            p.hit(1, Solid::Block(v(0.6, 0.6, 4.6)), v(2.0, 0.0, 0.0), 0.8).look(1, Prim::Block(v(0.6, 0.6, 4.7)), v(2.0, 0.0, 0.0), Tint::Main).look(1, Prim::Block(v(1.4, 0.44, 0.5)), v(1.1, 0.0, 0.0), Tint::Dark).hurts(2.4, 0.4).tough(3.2)
        },
        {
            let mut p = swinger("stinger", "Scorpion Tail", "Comes down from above with a point on it.", 62, 4, D::Servo { torque: 3600.0, range: 1.9, speed: 18.0 });
            for k in 0..4 { p = p.look(1, Prim::Ball(0.52 - k as f32 * 0.05), v(1.0 + k as f32 * 0.85, 0.0, 0.0), if k % 2 == 0 { Tint::Main } else { Tint::Dark }) }
            p.cell(i(4, -1, 0), 1).hit(1, Solid::Block(v(3.4, 0.6, 0.6)), v(2.3, 0.0, 0.0), 1.0).hit(1, Solid::Block(v(0.5, 1.5, 0.5)), v(4.0, -0.8, 0.0), 1.6)
                .look(1, Prim::Cone(0.42, 1.8), v(4.0, 0.2, 0.0), Tint::Metal).turned(Quat::from_rotation_z(-FRAC_PI_2)).hurts(4.6, 0.6).tough(2.8)
        },

        // ---------------------------------------------------------------- more points
        {
            let mut p = new("spike_mat", "Spiked Plate", "For the roof. Nobody flips you twice.", Family::Weapons, 18, IRON).solid(o, i(1, 0, 1), 0, 0.8);
            for x in 0..2 { for z in 0..2 { p = p.face(i(x, 0, z), IVec3::Y, None).look(0, Prim::Cone(0.36, 0.9), v(x as f32, 0.2, z as f32), Tint::Metal).turned(UP) } }
            p.hit(0, Solid::Block(v(1.2, 0.6, 1.2)), v(0.5, 0.7, 0.5), 0.3).look(0, Prim::Block(v(1.98, 0.7, 1.98)), v(0.5, -0.14, 0.5), Tint::Main).weighs(0.5).hurts(2.6, 0.6).tough(3.0)
        },
        {
            let mut p = new("horns", "Bull Horns", "Lower your head and charge.", Family::Weapons, 35, [150, 92, 48]).solid(o, i(0, 0, 3), 0, 1.0).cell(i(1, 0, 0), 0).cell(i(1, 0, 3), 0).cell(i(2, 0, 0), 0).cell(i(2, 0, 3), 0);
            for (z, t) in [(0.0, -0.2), (3.0, 0.2)] { p = p.face(i(0, 0, z as i32), IVec3::X, None).hit(0, Solid::Block(v(2.2, 0.5, 0.5)), v(1.5, 0.1, z), 1.0).look(0, Prim::Cone(0.42, 2.6), v(0.3, 0.0, z - t), Tint::Hex(0xf0e6cc)).turned(Quat::from_rotation_y(-t * 0.5) * Quat::from_rotation_z(0.1)) }
            p.look(0, Prim::Block(v(0.9, 0.98, 3.98)), v(0.0, 0.0, 1.5), Tint::Main).look(0, Prim::Ball(0.16), v(0.46, 0.2, 1.0), Tint::Glow(0xff4030)).look(0, Prim::Ball(0.16), v(0.46, 0.2, 2.0), Tint::Glow(0xff4030)).weighs(0.8).hurts(3.4, 0.6).tough(3.2)
        },
        new("hub_spike", "Hub Spike", "Goes on the end of an axle, outside the wheel. Ask any chariot.", Family::Weapons, 26, IRON).cell(o, 0).cell(i(1, 0, 0), 0).socket(o, &[IVec3::NEG_X], 0).hit(0, Solid::Disc(0.4, 1.0), Vec3::ZERO, 1.0).grip(0.4).hit(0, Solid::Disc(0.22, 1.2), v(1.1, 0.0, 0.0), 1.0).grip(0.4)
            .look(0, Prim::Gear(0.52, 0.4, 8), v(-0.28, 0.0, 0.0), Tint::Main).look(0, Prim::Cone(0.4, 1.8), v(-0.1, 0.0, 0.0), Tint::Metal).weighs(0.7).hurts(3.0, 5.0).tough(3.0),
        {
            let mut p = new("urchin", "Sea Urchin", "Spikes on every side. Build with it carefully.", Family::Weapons, 53, PURPLE).cell(o, 0).socket(o, &crate::grid::DIRS, 0).hit(0, Solid::Ball(0.8), Vec3::ZERO, 1.0).look(0, Prim::Ball(0.52), Vec3::ZERO, Tint::Main);
            for k in 0..14 { let y = 1.0 - (k as f32 + 0.5) / 7.0; let t = k as f32 * 2.4; let d = v(t.cos() * (1.0 - y * y).sqrt(), y, t.sin() * (1.0 - y * y).sqrt()); p = p.look(0, Prim::Cone(0.16, 0.6), d * 0.4, Tint::Metal).turned(along(d)) }
            p.weighs(1.0).hurts(3.2, 1.0).tough(3.4)
        },

        // ---------------------------------------------------------------- armour
        plate("plate22", "Armour 2x2", "Three times as tough as a brick, and heavier.", 5, 2, 2),
        plate("plate24", "Armour 2x4", "Goes round whatever you would like to keep.", 10, 2, 4),
        plate("plate14", "Armour 1x4", "A strip for the sides.", 8, 1, 4),
        plate("plate44", "Armour 4x4", "A whole roof of it.", 23, 4, 4),
        plate("plate66", "Armour 6x6", "Heavy. Nothing gets through in a hurry.", 55, 6, 6),
        {
            let mut p = new("wedge", "Steel Wedge", "Low in front. They drive up it and lose their grip.", Family::Armour, 7, IRON);
            for x in 0..3 { for z in 0..4 { p = p.cell(i(x, -1, z), 0); if x == 0 { p = p.cell(i(0, 0, z), 0).socket(i(0, 0, z), &[IVec3::NEG_X, IVec3::Y], 0) } } }
            // It hangs down in front, a finger's width above the ground a small wheel rolls on.
            p.hit(0, Solid::Ramp(v(3.0, 1.8, 4.0)), v(1.0, -0.4, 1.5), 0.45).grip(0.3).look(0, Prim::Ramp(v(3.0, 1.8, 4.0)), v(1.0, -0.4, 1.5), Tint::Main).look(0, Prim::Block(v(0.2, 1.84, 4.04)), v(-0.38, -0.4, 1.5), Tint::Metal).weighs(0.6).hurts(1.3, 0.0).tough(3.4)
        },
        {
            let mut p = new("wedge_wide", "Plough", "Six studs wide. Shovels them towards the edge.", Family::Armour, 36, IRON);
            for x in 0..3 { for y in 0..2 { for z in 0..6 { if x + y < 3 { p = p.cell(i(x, y - 1, z), 0); if x == 0 { p = p.socket(i(x, y - 1, z), &[IVec3::NEG_X], 0) } } } } }
            p.hit(0, Solid::Ramp(v(3.0, 1.8, 6.0)), v(1.0, -0.4, 2.5), 0.45).grip(0.3).look(0, Prim::Ramp(v(3.0, 1.8, 6.0)), v(1.0, -0.4, 2.5), Tint::Main).look(0, Prim::Block(v(0.2, 1.84, 6.04)), v(-0.38, -0.4, 2.5), Tint::Hex(0xe8b83c)).weighs(0.6).hurts(1.3, 0.0).tough(3.6)
        },
        new("bumper_bar", "Rubber Bumper", "Swallows blows and pushes back.", Family::Armour, 13, DARK).solid(o, i(0, 0, 3), 0, 0.9).face(o, IVec3::X, None).face(i(0, 0, 1), IVec3::X, None).face(i(0, 0, 2), IVec3::X, None).face(i(0, 0, 3), IVec3::X, None)
            .look(0, Prim::Block(v(0.5, 0.7, 3.98)), v(-0.24, 0.0, 1.5), Tint::Main).look(0, Prim::Disc(0.48, 3.98), v(0.1, 0.0, 1.5), Tint::Tyre).turned(sideways).weighs(0.35).bounces(0.7).tough(4.5),
        new("shield", "Round Shield", "Stand behind it.", Family::Armour, 40, BLUE).cell(o, 0).cell(i(0, 1, 0), 0).cell(i(0, -1, 0), 0).cell(i(0, 0, 1), 0).cell(i(0, 0, -1), 0).socket(o, &[IVec3::NEG_X], 0).hit(0, Solid::Disc(1.7, 0.6), v(0.1, 0.0, 0.0), 0.8)
            .look(0, Prim::Disc(1.7, 0.4), v(0.1, 0.0, 0.0), Tint::Metal).look(0, Prim::Disc(1.45, 0.5), v(0.12, 0.0, 0.0), Tint::Main).look(0, Prim::Ball(0.5), v(0.25, 0.0, 0.0), Tint::Metal).look(0, Prim::Disc(0.3, 0.8), v(-0.2, 0.0, 0.0), Tint::Dark).weighs(0.7).tough(6.0),
        {
            let mut p = new("cage", "Roll Cage", "Bars over the top. Light, and something to land on.", Family::Armour, 20, YELLOW);
            for z in 0..3 { for y in 0..3 { if y == 2 || z != 1 { p = p.cell(i(0, y, z), 0) } } }
            for z in [0, 2] { p = p.socket(i(0, 0, z), &[IVec3::NEG_Y, IVec3::X, IVec3::NEG_X], 0) }
            for z in 0..3 { p = p.socket(i(0, 2, z), &[IVec3::X, IVec3::NEG_X, IVec3::Y], 0) }
            p.hit(0, Solid::Block(v(0.7, 3.0, 0.7)), v(0.0, 1.0, 0.0), 0.6).hit(0, Solid::Block(v(0.7, 3.0, 0.7)), v(0.0, 1.0, 2.0), 0.6).hit(0, Solid::Block(v(0.7, 0.7, 1.4)), v(0.0, 2.1, 1.0), 0.6)
                .look(0, Prim::Disc(0.34, 2.8), v(0.0, 0.9, 0.0), Tint::Main).turned(UP).look(0, Prim::Disc(0.34, 2.8), v(0.0, 0.9, 2.0), Tint::Main).turned(UP).look(0, Prim::Disc(0.34, 2.68), v(0.0, 2.16, 1.0), Tint::Main).turned(sideways).weighs(0.4).tough(3.4)
        },
        {
            let mut p = new("receiver_tank", "Armoured Receiver", "A receiver in a steel box. Big and heavy, and twice as hard to break.", Family::Armour, 50, NIGHT).solid(o, i(1, 1, 1), 0, 0.8);
            p = p.look(0, Prim::Block(v(1.98, 1.98, 1.98)), v(0.5, 0.5, 0.5), Tint::Main).look(0, Prim::Block(v(2.02, 0.4, 2.02)), v(0.5, 0.1, 0.5), Tint::Hex(0xe8b83c)).look(0, Prim::Disc(0.08, 1.4), v(0.0, 2.1, 0.0), Tint::Metal).turned(UP).look(0, Prim::Ball(0.18), v(0.0, 2.85, 0.0), Tint::Glow(0xff4030)).look(0, Prim::Studs(2, 2), v(0.5, 1.0, 0.5), Tint::Metal);
            p.device(D::Receiver).weighs(0.8).tough(5.0)
        },
        new("battery_tank", "Armoured Battery", "Power that does not fall off.", Family::Armour, 43, NIGHT).solid(o, i(2, 0, 1), 0, 0.8).look(0, Prim::Block(v(2.98, 0.98, 1.98)), v(1.0, 0.0, 0.5), Tint::Main).look(0, Prim::Block(v(0.6, 1.02, 2.02)), v(0.2, 0.0, 0.5), Tint::Hex(0xe8b83c)).look(0, Prim::Block(v(0.7, 0.1, 0.5)), v(1.7, 0.5, 0.5), Tint::Glow(0x60ff80))
            .device(D::Battery { power: 14.0 }).weighs(0.9).tough(3.4),
        gadget("mender", "Repair Kit", "While powered it patches up the worst of the damage, slowly.", Family::Armour, 60, WHITE).look(0, Prim::Block(v(0.1, 0.7, 0.24)), v(0.34, 0.0, 0.0), Tint::Glow(0xff4040)).look(0, Prim::Block(v(0.1, 0.24, 0.7)), v(0.34, 0.0, 0.0), Tint::Glow(0xff4040)).device(D::Mender { rate: 9.0 }).tough(1.6),

        // ---------------------------------------------------------------- wheels and boats
        wheel("wheel_tank", "Battle Wheel", "Solid rubber on a steel rim. Very hard to lose.", 17, Wheel { r: 1.5, w: 1, grip: 1.05, heft: 1.4, tread: 6 }, IRON).tough(4.5),
        wheel("wheel_tank_l", "Big Battle Wheel", "The same, five studs tall.", 46, Wheel { r: 2.5, w: 1, grip: 1.05, heft: 1.2, tread: 8 }, IRON).tough(4.5),
        {
            let mut p = blade("paddle", "Paddle Wheel", "Rolls on land, rows on water.", 86, 2.5, 1, RED).hit(0, Solid::Disc(2.45, 0.9), Vec3::ZERO, 0.4).grip(1.3).look(0, Prim::Disc(1.5, 0.3), Vec3::ZERO, Tint::Main);
            for k in 0..8 { p = p.look(0, Prim::Block(v(0.94, 1.1, 0.24)), Quat::from_rotation_x(k as f32 * FRAC_PI_4) * v(0.0, 1.9, 0.0), Tint::Metal).turned(Quat::from_rotation_x(k as f32 * FRAC_PI_4)) }
            p.family = Family::Wheels;
            p.weighs(0.12)
        },
        {
            let mut p = new("pontoon", "Pontoon", "Eight studs of air with a nose at each end. Holds up a lot of machine.", Family::Weights, 88, WHITE).solid(o, i(7, 0, 1), 0, 1.0);
            p = p.look(0, Prim::Block(v(6.6, 0.98, 1.98)), v(3.5, 0.0, 0.5), Tint::Main).look(0, Prim::Ramp(v(0.8, 0.98, 1.98)), v(7.1, 0.0, 0.5), Tint::Shade).look(0, Prim::Ramp(v(0.8, 0.98, 1.98)), v(-0.1, 0.0, 0.5), Tint::Shade).turned(Quat::from_rotation_y(PI)).look(0, Prim::Block(v(6.6, 0.2, 2.02)), v(3.5, 0.1, 0.5), Tint::Hex(0xc4453a));
            p.weighs(0.03)
        },
        new("outboard", "Outboard Motor", "Hang it off the back with its screw under water.", Family::Motors, 91, RED).solid(i(0, 1, 0), i(0, 2, 0), 0, 0.8).cell(o, 0).hit(0, Solid::Block(v(0.4, 1.0, 0.6)), Vec3::ZERO, 0.8).look(0, Prim::Block(v(0.98, 1.4, 0.98)), v(0.0, 1.7, 0.0), Tint::Main)
            .look(0, Prim::Block(v(0.5, 1.6, 0.4)), v(0.0, 0.3, 0.0), Tint::Dark).look(0, Prim::Block(v(0.16, 1.1, 0.3)), v(-0.4, 0.0, 0.0), Tint::Metal).turned(Quat::from_rotation_x(0.8)).look(0, Prim::Block(v(0.16, 1.1, 0.3)), v(-0.4, 0.0, 0.0), Tint::Metal).turned(Quat::from_rotation_x(-0.8))
            .device(D::Fan { force: 420.0, water: true }).weighs(0.3),
        new("ring_float", "Swim Ring", "It has a duck's face. Floats anything small.", Family::Weights, 93, [250, 190, 60]).solid(i(-1, 0, -1), i(1, 0, 1), 0, 1.0).look(0, Prim::Tyre(1.48, 0.96, 0), Vec3::ZERO, Tint::Main).turned(UP).look(0, Prim::Disc(0.6, 1.0), Vec3::ZERO, Tint::Hex(0xf4f2ec)).turned(UP)
            .look(0, Prim::Ball(0.55), v(1.5, 0.8, 0.0), Tint::Main).look(0, Prim::Cone(0.25, 0.5), v(1.95, 0.75, 0.0), Tint::Hex(0xf08020)).weighs(0.03),
        new("rake", "Garden Rake", "Combs leaves, gravel and paint.", Family::Weapons, 97, GREEN).solid(o, i(0, 0, 4), 0, 0.8).look(0, Prim::Block(v(0.7, 0.8, 4.98)), v(-0.1, 0.0, 2.0), Tint::Main)
            .look(0, Prim::Cone(0.16, 0.9), v(0.2, -0.2, 0.0), Tint::Metal).look(0, Prim::Cone(0.16, 0.9), v(0.2, -0.2, 1.0), Tint::Metal).look(0, Prim::Cone(0.16, 0.9), v(0.2, -0.2, 2.0), Tint::Metal).look(0, Prim::Cone(0.16, 0.9), v(0.2, -0.2, 3.0), Tint::Metal).look(0, Prim::Cone(0.16, 0.9), v(0.2, -0.2, 4.0), Tint::Metal).weighs(0.4).hurts(2.2, 1.8).tough(2.0),
        new("sweeper", "Brush Roller", "A soft roller for a shaft. Tickles, mostly.", Family::Wheels, 98, PURPLE).cell(o, 0).cell(i(1, 0, 0), 0).cell(i(2, 0, 0), 0).cell(i(3, 0, 0), 0).socket(o, &[IVec3::NEG_X], 0).socket(i(3, 0, 0), &[IVec3::X], 0).hit(0, Solid::Disc(0.8, 3.9), v(1.5, 0.0, 0.0), 0.5).grip(2.0)
            .look(0, Prim::Gear(0.82, 3.8, 14), v(1.5, 0.0, 0.0), Tint::Main).look(0, Prim::Disc(0.3, 4.0), v(1.5, 0.0, 0.0), Tint::Metal).weighs(0.12),
    ]
}

impl PartDef {
    fn tied(mut self, at: Vec3) -> Self {
        self.tie = Some(at);
        self
    }
    fn bounces(mut self, bounce: f32) -> Self {
        self.bounce = bounce;
        self
    }
}
