//! The second box of parts: bigger, odder and later in the story than those in `catalog.rs`.

use super::*;
use std::f32::consts::PI;

const UP: Quat = Quat::from_xyzw(0.0, 0.0, std::f32::consts::FRAC_1_SQRT_2, std::f32::consts::FRAC_1_SQRT_2);
const PINK: [u8; 3] = [236, 120, 170];
const LIME: [u8; 3] = [150, 200, 50];
const BROWN: [u8; 3] = [124, 82, 52];

/// Cells in a list, sockets on every outside face, colliders and beams along them.
fn frame(id: &'static str, name: &'static str, blurb: &'static str, unlock: u8, runs: &[(IVec3, IVec3)]) -> PartDef {
    let mut p = new(id, name, blurb, Family::Beams, unlock, GREY);
    for (from, to) in runs {
        let step = (*to - *from).signum();
        let n = (*to - *from).abs().max_element() + 1;
        for i in 0..n {
            let c = *from + step * i;
            if !p.cells.iter().any(|k| k.at == c) {
                p = p.cell(c, 0).socket(c, &crate::grid::DIRS, 0);
            }
        }
        let (lo, hi) = (from.min(*to).as_vec3(), from.max(*to).as_vec3());
        p = p.hit(0, Solid::Block(hi - lo + 1.0), (lo + hi) * 0.5, 0.8)
            .look(0, Prim::Holed(n as f32), (lo + hi) * 0.5, Tint::Main).turned(along(step.as_vec3()));
    }
    p.without_inner()
}

/// Several heights of solid brick.
fn tall(id: &'static str, name: &'static str, blurb: &'static str, unlock: u8, colour: [u8; 3], size: IVec3, heft: f32) -> PartDef {
    let s = size.as_vec3();
    let mid = (s - 1.0) * 0.5;
    new(id, name, blurb, Family::Plates, unlock, colour).solid(IVec3::ZERO, size - 1, 0, heft)
        .look(0, Prim::Block(s), mid, Tint::Main)
        .look(0, Prim::Studs(size.x, size.z), vec3(mid.x, s.y - 1.0, mid.z), Tint::Main)
}

/// A wheel-like part whose shape is spokes, not a disc.
fn spokes(id: &'static str, name: &'static str, blurb: &'static str, unlock: u8, legs: usize, r: f32, colour: [u8; 3]) -> PartDef {
    let reach = (r - 0.5).ceil() as i32;
    let mut p = new(id, name, blurb, Family::Wheels, unlock, colour);
    for y in -reach..=reach {
        for z in -reach..=reach {
            if vec3(0.0, (y.abs() as f32 - 0.5).max(0.0), (z.abs() as f32 - 0.5).max(0.0)).length() < r - 0.15 {
                p = p.cell(ivec3(0, y, z), 0);
            }
        }
    }
    p = p.socket(IVec3::ZERO, &[IVec3::NEG_X, IVec3::X], 0).hit(0, Solid::Disc(r * 0.4, 0.88), Vec3::ZERO, 0.8).grip(1.4)
        .look(0, Prim::Disc(r * 0.4, 0.9), Vec3::ZERO, Tint::Main).look(0, Prim::Disc(0.28, 1.0), Vec3::ZERO, Tint::Metal);
    for i in 0..legs {
        let a = i as f32 / legs as f32 * PI * 2.0;
        let out = vec3(0.0, a.cos(), a.sin());
        let foot = r * 0.2;
        p = p.hit(0, Solid::Disc(foot, 0.88), out * (r - foot), 0.8).grip(1.7)
            .look(0, Prim::Block(vec3(0.7, r - foot, foot * 1.3)), out * (r - foot) * 0.5, Tint::Main).turned(Quat::from_rotation_x(a))
            .look(0, Prim::Disc(foot, 0.86), out * (r - foot), Tint::Tyre);
    }
    p.weighs(0.3)
}

/// A gearbox in a straight line: `times` turns in at -x for one turn out at +x.
fn inline_box(id: &'static str, name: &'static str, blurb: &'static str, unlock: u8, colour: [u8; 3], ratio: &'static [(usize, f32)]) -> PartDef {
    let mut p = new(id, name, blurb, Family::Drive, unlock, colour)
        .solid(IVec3::ZERO, IVec3::X, 0, 1.0).face(IVec3::ZERO, IVec3::NEG_X, Some(1)).face(IVec3::X, IVec3::X, Some(2))
        .joint(0, 1, Vec3::ZERO, Vec3::X, JointKind::Spin { drag: 0.8 }).joint(0, 2, Vec3::X, Vec3::X, JointKind::Spin { drag: 0.8 })
        .look(0, Prim::Block(vec3(1.7, 0.98, 0.98)), vec3(0.5, 0.0, 0.0), Tint::Main).look(0, Prim::Disc(0.52, 0.5), vec3(0.5, 0.0, 0.0), Tint::Dark)
        .stub(1, Vec3::ZERO, Vec3::NEG_X).stub(2, Vec3::X, Vec3::X).weighs(0.35);
    p.gearing.push(Gearing(ratio));
    p
}

pub fn make() -> Vec<PartDef> {
    use Device as D;
    use JointKind as J;
    let o = IVec3::ZERO;
    let i = ivec3;
    let v = vec3;
    let (x, y, z) = (IVec3::X, IVec3::Y, IVec3::Z);
    let mut parts = vec![
        // ---------------------------------------------------------------- beams
        beam("beam5", "Beam 5", 5, 4),
        beam("beam10", "Beam 10", 10, 7),
        beam("beam20", "Beam 20", 20, 18),
        beam("beam24", "Beam 24", 24, 33),
        frame("cross", "Cross", "Five studs each way, stiff in both.", 9, &[(i(-2, 0, 0), i(2, 0, 0)), (i(0, 0, -2), i(0, 0, 2))]),
        frame("window", "Frame 5x3", "An open rectangle. Light, and it does not fold.", 13, &[(o, i(4, 0, 0)), (i(0, 2, 0), i(4, 2, 0)), (y, y), (i(4, 1, 0), i(4, 1, 0))]),
        frame("chassis", "Car Frame 8x3", "A ready-made floor with holes to save weight.", 17, &[(o, i(7, 0, 0)), (i(0, 0, 2), i(7, 0, 2)), (z, z), (i(7, 0, 1), i(7, 0, 1))]),
        frame("tripod", "Three-way Corner", "Up, along and across, all from one stud.", 23, &[(o, i(2, 0, 0)), (o, i(0, 2, 0)), (i(0, 0, -1), i(0, 0, 1))]),
        frame("arch", "Arch 5x3", "Step over things, or hang things under it.", 28, &[(i(0, 2, 0), i(4, 2, 0)), (o, y), (i(4, 0, 0), i(4, 1, 0))]),
        // ---------------------------------------------------------------- bricks
        tall("block222", "Cube 2x2x2", "Two bricks high.", 6, RED, i(2, 2, 2), 0.7),
        tall("wall413", "Wall 4x1x3", "A side for a truck or a shield for a nose.", 10, WHITE, i(4, 3, 1), 0.6),
        tall("wall813", "Wall 8x1x3", "A long side panel.", 24, BLUE, i(8, 3, 1), 0.55),
        tall("tower114", "Column 1x1x4", "Four bricks up, one across.", 14, YELLOW, i(1, 4, 1), 0.8),
        brick("brick23", "Brick 2x3", 2, 3, 5, GREEN),
        brick("brick24", "Brick 2x4", 2, 4, 6, ORANGE),
        brick("deck66", "Deck 6x6", 6, 6, 19, GREEN),
        brick("deck88", "Deck 8x8", 8, 8, 46, GREY),
        slope("slope3", "Slope 3x1", 3, 1, 9),
        slope("slope34", "Slope 3x4", 3, 4, 19),
        slope("slope64", "Plough 6x4", 6, 4, 32),
        {
            let mut p = new("tray", "Cargo Tray", "A box without a lid. For carrying what must not fall out.", Family::Plates, 24, BROWN).solid(o, i(5, 0, 3), 0, 0.4)
                .look(0, Prim::Block(v(5.98, 0.98, 3.98)), v(2.5, 0.0, 1.5), Tint::Main);
            for c in 0..6 { for d in 0..4 { if c == 0 || c == 5 || d == 0 || d == 3 { p = p.cell(i(c, 1, d), 0); } } }
            for (at, size) in [(v(2.5, 1.0, 0.0), v(5.98, 1.0, 0.3)), (v(2.5, 1.0, 3.0), v(5.98, 1.0, 0.3)), (v(0.0, 1.0, 1.5), v(0.3, 1.0, 3.98)), (v(5.0, 1.0, 1.5), v(0.3, 1.0, 3.98))] {
                let at = at + v((at.x - 2.5).signum() * if at.x == 2.5 { 0.0 } else { 0.35 }, 0.0, (at.z - 1.5).signum() * if at.z == 1.5 { 0.0 } else { 0.35 });
                p = p.hit(0, Solid::Block(size), at, 0.5).look(0, Prim::Block(size), at, Tint::Shade);
            }
            p.sockets.retain(|s| s.dir != y);
            p
        },
        new("round11", "Round Brick", "Like a brick, but it rolls off a table.", Family::Plates, 3, YELLOW).solid(o, o, 0, 0.7)
            .look(0, Prim::Disc(0.49, 0.98), Vec3::ZERO, Tint::Main).turned(UP).look(0, Prim::Studs(1, 1), Vec3::ZERO, Tint::Main),
        {
            let mut p = new("nose", "Nose Cone", "Pushes water and rubble aside.", Family::Plates, 15, RED);
            for b in 0..2 { for c in 0..2 { p = p.cell(i(0, b, c), 0).socket(i(0, b, c), &[-x], 0); } }
            p.cell(x, 0).cell(i(1, 0, 1), 0).hit(0, Solid::Disc(0.98, 0.9), v(0.0, 0.5, 0.5), 0.5).grip(0.3).hit(0, Solid::Ball(0.7), v(0.6, 0.5, 0.5), 0.3).grip(0.3)
                .look(0, Prim::Disc(0.98, 0.3), v(-0.35, 0.5, 0.5), Tint::Shade).look(0, Prim::Cone(0.97, 1.6), v(-0.2, 0.5, 0.5), Tint::Main)
        },
        // ---------------------------------------------------------------- wheels
        wheel("wheel_sw", "Small Wide", "A little roller skate wheel, two studs wide.", 7, Wheel { r: 1.0, w: 2, grip: 1.35, heft: 0.65, tread: 10 }, RED),
        wheel("balloon_tyre", "Balloon Tyre", "Enormously wide and full of air. Rides on sand, mud and even water.", 27, Wheel { r: 2.5, w: 3, grip: 1.45, heft: 0.16, tread: 12 }, ORANGE),
        wheel("wheel_xxl", "Giant Wheel", "Nine studs tall. The gap is not the problem any more.", 58, Wheel { r: 4.5, w: 2, grip: 1.5, heft: 0.22, tread: 28 }, YELLOW),
        wheel("thin", "Bicycle Wheel", "Tall, thin and light as anything.", 31, Wheel { r: 2.5, w: 1, grip: 1.25, heft: 0.18, tread: 0 }, WHITE),
        wheel("steel_wheel", "Iron Wheel", "A wheel and a weight in one.", 22, Wheel { r: 1.5, w: 1, grip: 0.6, heft: 4.0, tread: 0 }, DARK),
        wheel("spiked_xl", "Ice Breaker", "Seven studs of teeth.", 44, Wheel { r: 3.5, w: 2, grip: 3.2, heft: 0.35, tread: 16 }, TEAL),
        wheel("sticky_wheel", "Gum Wheel", "The softest rubber there is. Grips anything dry.", 41, Wheel { r: 1.5, w: 2, grip: 2.4, heft: 0.5, tread: 0 }, PINK),
        spokes("tri_leg", "Three-legged Wheel", "Not round at all, which is why it climbs stairs.", 30, 3, 2.5, LIME),
        spokes("star_wheel", "Star Wheel", "Five feet that step up kerbs.", 38, 5, 2.5, PURPLE),
        {
            let mut p = new("cam", "Cam", "A wheel with its axle off centre. Makes things hop, wobble and walk.", Family::Wheels, 20, PINK);
            for b in -1..=2 { for c in -1..=1 { p = p.cell(i(0, b, c), 0); } }
            p.socket(o, &[x, -x], 0).hit(0, Solid::Disc(1.45, 0.86), v(0.0, 0.5, 0.0), 0.6).grip(1.3)
                .look(0, Prim::Tyre(1.45, 0.86, 0), v(0.0, 0.5, 0.0), Tint::Tyre).look(0, Prim::Disc(1.1, 0.9), v(0.0, 0.5, 0.0), Tint::Main).look(0, Prim::Disc(0.28, 1.0), Vec3::ZERO, Tint::Metal).weighs(0.3)
        },
        tread("tread14", "Tank Track", 14, 900.0, 34),
        // ---------------------------------------------------------------- gears
        rod("rod8", "Axle 8", 8, 16),
        rod("rod12", "Axle 12", 12, 32),
        gear("gear56", "Gear 56", 56, 37, BLUE),
        pulley("pulley_xl", "Giant Pulley", 2.5, 23),
        inline_box("reducer", "Reducer 3:1", "Three times stronger, three times slower, in a straight line. Turn it round for the opposite.", 21, YELLOW, &[(0, 1.0), (1, -3.0)]),
        inline_box("reducer5", "Reducer 5:1", "Five times stronger. Moves mountains, slowly.", 42, RED, &[(0, 1.0), (1, -5.0)]),
        inline_box("reverser", "Reverser", "What goes in one way comes out the other.", 25, WHITE, &[(0, 1.0), (1, 1.0)]),
        {
            let mut p = new("tee_box", "T Gearbox", "One shaft in, both wheels out, always at the same speed.", Family::Drive, 26, TEAL)
                .solid(o, o, 0, 1.0).face(o, -x, Some(1)).face(o, z, Some(2)).face(o, -z, Some(2))
                .joint(0, 1, Vec3::ZERO, Vec3::X, J::Spin { drag: 0.8 }).joint(0, 2, Vec3::ZERO, Vec3::Z, J::Spin { drag: 0.8 })
                .look(0, Prim::Block(v(0.84, 0.98, 0.7)), v(0.07, 0.0, 0.0), Tint::Main).look(0, Prim::Disc(0.4, 0.8), Vec3::ZERO, Tint::Dark)
                .stub(1, Vec3::ZERO, Vec3::NEG_X).stub(2, Vec3::ZERO, Vec3::Z).stub(2, Vec3::ZERO, Vec3::NEG_Z).weighs(0.35);
            p.gearing.push(Gearing(&[(0, 1.0), (1, -1.0)]));
            p
        },
        // ---------------------------------------------------------------- motors
        motor("motor_micro", "Micro Motor", "One stud small. Good for gadgets and light feet.", 9, WHITE, 1, 1, D::Motor { torque: 170.0, speed: 14.0 }),
        motor("motor_race", "Racing Motor", "Fast and strong, and it eats batteries.", 35, RED, 3, 1, D::Motor { torque: 420.0, speed: 26.0 }),
        motor("motor_huge", "Giant Motor", "Turns anything. Weighs like it.", 52, DARK, 4, 3, D::Motor { torque: 4200.0, speed: 6.0 }),
        motor("servo_big", "Big Servo", "Steers heavy machines.", 28, BLUE, 2, 2, D::Servo { torque: 3200.0, range: 0.8, speed: 3.0 }),
        piston("piston6", "Extra Long Piston", "Six studs of reach.", 39, 7, 6.0, 1000.0, 6.0, false),
        piston("press", "Power Piston", "One slow stud and a half with the force of a car jack.", 43, 2, 1.5, 7000.0, 1.5, false),
        {
            let mut p = new("turret", "Powered Turntable", "Spins a whole crane top. Mind your head.", Family::Motors, 33, ORANGE)
                .solid(i(0, -1, -1), i(0, 1, 1), 0, 0.5).solid(i(1, -1, -1), i(1, 1, 1), 1, 0.4).without_inner()
                .joint(0, 1, v(0.5, 0.0, 0.0), Vec3::X, J::Spin { drag: 0.0 })
                .look(0, Prim::Block(v(0.94, 2.98, 2.98)), Vec3::ZERO, Tint::Main).look(1, Prim::Gear(1.44, 0.6, 24), v(0.9, 0.0, 0.0), Tint::Dark).look(1, Prim::Disc(1.3, 0.3), v(1.33, 0.0, 0.0), Tint::Shade)
                .device(D::Motor { torque: 1400.0, speed: 2.5 }).weighs(0.3);
            p.symmetric = 2;
            p
        },
        new("fan_big", "Big Fan", "An airboat's worth of wind.", Family::Motors, 34, WHITE).solid(i(0, -1, -1), i(0, 1, 1), 0, 0.5).face(o, x, None)
            .look(0, Prim::Disc(1.46, 0.8), Vec3::ZERO, Tint::Main).look(0, Prim::Disc(1.3, 0.84), Vec3::ZERO, Tint::Dark)
            .look(0, Prim::Block(v(0.1, 2.5, 0.34)), v(0.45, 0.0, 0.0), Tint::Shade).look(0, Prim::Block(v(0.1, 0.34, 2.5)), v(0.45, 0.0, 0.0), Tint::Shade).look(0, Prim::Cone(0.3, 0.4), v(0.42, 0.0, 0.0), Tint::Metal)
            .device(D::Fan { force: 560.0, water: false }).weighs(0.2),
        new("rocket_big", "Big Rocket", "Four seconds. Tell your friends to stand back.", Family::Motors, 60, WHITE).solid(i(-2, 0, 0), i(1, 1, 1), 0, 0.6).face(x, x, None)
            .look(0, Prim::Disc(0.9, 3.0), v(-0.9, 0.5, 0.5), Tint::Main).look(0, Prim::Cone(0.9, 1.1), v(0.6, 0.5, 0.5), Tint::Hex(0xc8382e)).look(0, Prim::Disc(0.7, 0.3), v(-2.45, 0.5, 0.5), Tint::Glow(0xffa040))
            .look(0, Prim::Block(v(0.9, 1.96, 0.14)), v(-2.0, 0.5, 0.5), Tint::Hex(0xc8382e)).look(0, Prim::Block(v(0.9, 0.14, 1.96)), v(-2.0, 0.5, 0.5), Tint::Hex(0xc8382e))
            .device(D::Rocket { force: 2600.0, burn: 4.0 }).weighs(0.3),
        new("gyro_big", "Big Gyro", "Nothing tips this over. Almost nothing.", Family::Motors, 56, PURPLE).solid(o, i(1, 1, 1), 0, 0.6)
            .look(0, Prim::Block(v(1.98, 0.4, 1.98)), v(0.5, -0.28, 0.5), Tint::Main).look(0, Prim::Ball(0.86), v(0.5, 0.6, 0.5), Tint::Metal).look(0, Prim::Disc(0.98, 0.16), v(0.5, 0.6, 0.5), Tint::Glow(0x80c0ff)).turned(UP)
            .device(D::Gyro { torque: 3000.0 }).weighs(0.6),
        // ---------------------------------------------------------------- joints
        elbow("hinge_short", "Stop Hinge", "Folds a little, then stops. For flaps and tailgates.", Family::Joints, 12, YELLOW, Vec3::Z, J::Swing { min: -0.5, max: 0.5 }),
        elbow("hinge_up", "Knee", "Folds one way only, like your own.", Family::Joints, 18, GREEN, Vec3::Z, J::Swing { min: 0.0, max: 2.1 }),
        shock("shock_firm", "Heavy Spring", "For machines that weigh more than your bag.", 31, BLUE, 3200.0, 120.0),
        {
            let mut p = new("slider_long", "Long Slider", "Nine studs of rail.", Family::Joints, 27, GREY).solid(o, i(8, 0, 0), 0, 0.7);
            for c in 0..9 { p = p.face(i(c, 0, 0), y, None); }
            p.solid(y, i(1, 1, 0), 1, 0.7).face(y, -y, None).face(i(1, 1, 0), -y, None)
                .joint(0, 1, Vec3::Y, Vec3::X, J::Slide { min: 0.0, max: 7.0 })
                .look(0, Prim::Block(v(9.0, 0.7, 0.98)), v(4.0, -0.14, 0.0), Tint::Main).look(0, Prim::Block(v(9.0, 0.3, 0.4)), v(4.0, 0.35, 0.0), Tint::Metal).look(1, Prim::Block(v(1.98, 0.96, 0.98)), v(0.5, 1.0, 0.0), Tint::Shade).weighs(0.3)
        },
        {
            let mut p = new("flap", "Wide Hinge", "Three studs wide: ramps, scoops and drawbridges.", Family::Joints, 16, TEAL)
                .solid(o, i(0, 0, 2), 0, 0.8).solid(x, i(1, 0, 2), 1, 0.8)
                .joint(0, 1, v(0.5, 0.0, 1.0), Vec3::Z, J::Swing { min: -1.9, max: 1.9 })
                .look(0, Prim::Block(v(0.7, 0.98, 2.98)), v(-0.15, 0.0, 1.0), Tint::Main).look(1, Prim::Block(v(0.7, 0.98, 2.98)), v(1.15, 0.0, 1.0), Tint::Shade).look(0, Prim::Disc(0.3, 3.0), v(0.5, 0.0, 1.0), Tint::Metal).turned(along(Vec3::Z)).weighs(0.3);
            for c in 0..3 { p = p.face(i(0, 0, c), x, None).face(i(1, 0, c), -x, None); }
            p
        },
        // ---------------------------------------------------------------- ropes and grip
        {
            let mut p = new("hook", "Hook", "Tie a rope to it and catch something.", Family::Ropes, 18, YELLOW).solid(o, o, 0, 0.6).face(o, x, None).cell(x, 0).cell(i(2, 0, 0), 0).cell(i(2, 1, 0), 0)
                .hit(0, Solid::Block(v(2.0, 0.4, 0.4)), v(1.4, 0.0, 0.0), 1.0).hit(0, Solid::Block(v(0.4, 1.1, 0.4)), v(2.2, 0.7, 0.0), 1.0)
                .look(0, Prim::Block(v(0.9, 0.98, 0.98)), v(-0.05, 0.0, 0.0), Tint::Main).look(0, Prim::Disc(0.2, 2.0), v(1.4, 0.0, 0.0), Tint::Metal).look(0, Prim::Ball(0.24), v(2.3, 0.0, 0.0), Tint::Metal).look(0, Prim::Cone(0.22, 1.3), v(2.3, 0.0, 0.0), Tint::Metal).turned(UP).weighs(0.4);
            p.tie = Some(v(-0.5, 0.0, 0.0));
            p
        },
        {
            let mut p = new("winch_big", "Big Winch", "Slower, and lifts a whole machine.", Family::Ropes, 40, TEAL).solid(o, i(0, 1, 1), 0, 0.8).face(o, x, None)
                .look(0, Prim::Block(v(0.8, 1.98, 1.98)), v(-0.1, 0.5, 0.5), Tint::Main).look(0, Prim::Pulley(0.7, 1.4), v(0.35, 0.5, 0.5), Tint::Dark).turned(Quat::from_rotation_y(FRAC_PI_2)).device(D::Winch { force: 5000.0, speed: 3.5 }).weighs(0.4);
            p.tie = Some(v(0.6, 0.5, 0.5));
            p
        },
        new("magnet_big", "Big Magnet", "Holds a machine on a steel ceiling.", Family::Ropes, 37, RED).solid(o, i(0, 1, 1), 0, 0.8).face(o, x, None).face(y, x, None).face(z, x, None).face(i(0, 1, 1), x, None)
            .look(0, Prim::Block(v(0.7, 1.98, 1.98)), v(-0.15, 0.5, 0.5), Tint::Main).look(0, Prim::Disc(0.9, 0.3), v(0.3, 0.5, 0.5), Tint::Metal).device(D::Magnet { force: 4200.0, reach: 5.0 }).weighs(0.45),
        // ---------------------------------------------------------------- control
        new("battery_small", "Button Cell", "Half the power of a battery in half the space.", Family::Control, 11, GREY).solid(o, o, 0, 0.6).look(0, Prim::Disc(0.48, 0.7), v(0.0, -0.1, 0.0), Tint::Metal).turned(UP).look(0, Prim::Disc(0.3, 0.2), v(0.0, 0.32, 0.0), Tint::Glow(0xffe060)).turned(UP).device(D::Battery { power: 3.0 }).weighs(1.1),
        new("battery_big", "Power Pack", "Runs twenty motors and warms your hands.", Family::Control, 59, YELLOW).solid(o, i(3, 1, 1), 0, 0.8)
            .look(0, Prim::Block(v(3.98, 1.98, 1.98)), v(1.5, 0.5, 0.5), Tint::Main).look(0, Prim::Block(v(4.0, 0.4, 2.0)), v(1.5, 0.5, 0.5), Tint::Dark).look(0, Prim::Disc(0.3, 0.3), v(0.3, 1.5, 0.5), Tint::Metal).turned(UP).look(0, Prim::Disc(0.3, 0.3), v(2.7, 1.5, 0.5), Tint::Glow(0xff6050)).turned(UP)
            .device(D::Battery { power: 24.0 }).weighs(0.6),
        // ---------------------------------------------------------------- weight and air
        new("slab_weight", "Steel Plate 6x2", "Weight that lies flat and keeps things low.", Family::Weights, 29, DARK).solid(o, i(5, 0, 1), 0, 1.0).look(0, Prim::Block(v(5.98, 0.98, 1.98)), v(2.5, 0.0, 0.5), Tint::Metal).look(0, Prim::Block(v(0.4, 1.02, 2.0)), v(1.0, 0.0, 0.5), Tint::Main).look(0, Prim::Block(v(0.4, 1.02, 2.0)), v(4.0, 0.0, 0.5), Tint::Main).weighs(2.0),
        new("barrel", "Barrel", "A float with a past.", Family::Weights, 36, BLUE).solid(o, i(3, 1, 1), 0, 0.8)
            .look(0, Prim::Disc(0.98, 3.96), v(1.5, 0.5, 0.5), Tint::Main).look(0, Prim::Disc(1.0, 0.2), v(0.5, 0.5, 0.5), Tint::Shade).look(0, Prim::Disc(1.0, 0.2), v(2.5, 0.5, 0.5), Tint::Shade).weighs(0.04),
        {
            let mut p = new("wing_big", "Glider Wing", "Ten studs across. Jump first, then trust it.", Family::Weights, 49, WHITE).solid(o, i(2, 0, 9), 0, 1.0);
            p.sail = 34.0;
            p.look(0, Prim::Block(v(2.9, 0.34, 9.96)), v(1.0, 0.0, 4.5), Tint::Main).look(0, Prim::Block(v(0.6, 0.6, 9.9)), v(2.2, 0.0, 4.5), Tint::Shade).weighs(0.035)
        },
        {
            let mut p = new("parachute", "Parachute", "Falls slowly, so you can.", Family::Weights, 63, ORANGE).cell(o, 0).socket(o, &[-y], 0);
            for c in -2..=2 { for d in -2..=2 { p = p.cell(i(c, 3, d), 0); } }
            p.drag = 30.0;
            p = p.hit(0, Solid::Block(v(4.8, 0.7, 4.8)), v(0.0, 3.0, 0.0), 1.0).hit(0, Solid::Ball(0.4), Vec3::ZERO, 1.0).look(0, Prim::Disc(2.45, 0.4), v(0.0, 2.9, 0.0), Tint::Main).turned(UP).look(0, Prim::Disc(1.6, 0.5), v(0.0, 3.1, 0.0), Tint::Hex(0xf4f0e4)).turned(UP).look(0, Prim::Disc(0.7, 0.6), v(0.0, 3.2, 0.0), Tint::Main).turned(UP).weighs(0.02);
            for (a, b) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
                let end = v(a * 1.6, 2.8, b * 1.6);
                p = p.look(0, Prim::Disc(0.05, end.length()), end * 0.5, Tint::Dark).turned(along(end.normalize()));
            }
            p
        },
        // ---------------------------------------------------------------- show
        show("seat", "Seat", "For the driver. Very comfortable.", 7, BROWN).look(0, Prim::Block(v(0.9, 0.35, 0.9)), v(0.0, -0.3, 0.0), Tint::Main).look(0, Prim::Block(v(0.25, 1.0, 0.9)), v(-0.33, 0.1, 0.0), Tint::Main).turned(Quat::from_rotation_z(0.15)),
        show("robot", "Robot Passenger", "Takes notes.", 21, GREY).cell(y, 0).look(0, Prim::Block(v(0.6, 0.7, 0.8)), v(0.0, -0.15, 0.0), Tint::Main).look(0, Prim::Block(v(0.6, 0.55, 0.7)), v(0.0, 0.55, 0.0), Tint::Metal).look(0, Prim::Ball(0.1), v(0.3, 0.6, 0.17), Tint::Glow(0x60e0ff)).look(0, Prim::Ball(0.1), v(0.3, 0.6, -0.17), Tint::Glow(0x60e0ff)).look(0, Prim::Disc(0.04, 0.5), v(0.0, 1.0, 0.0), Tint::Dark).turned(UP),
        show("duck", "Rubber Duck", "Quality inspector.", 41, YELLOW).cell(y, 0).look(0, Prim::Ball(0.5), v(-0.05, 0.0, 0.0), Tint::Main).look(0, Prim::Cone(0.3, 0.6), v(-0.35, 0.15, 0.0), Tint::Main).turned(Quat::from_rotation_z(2.6)).look(0, Prim::Ball(0.34), v(0.2, 0.62, 0.0), Tint::Main).look(0, Prim::Cone(0.14, 0.32), v(0.48, 0.56, 0.0), Tint::Hex(0xf08020)).look(0, Prim::Ball(0.06), v(0.44, 0.74, 0.16), Tint::Hex(0x101010)).look(0, Prim::Ball(0.06), v(0.44, 0.74, -0.16), Tint::Hex(0x101010)),
        show("cactus", "Cactus", "Needs very little watering.", 15, GREEN).cell(y, 0).look(0, Prim::Disc(0.4, 0.5), v(0.0, -0.25, 0.0), Tint::Hex(0xb5603a)).turned(UP).look(0, Prim::Disc(0.24, 1.4), v(0.0, 0.6, 0.0), Tint::Main).turned(UP).look(0, Prim::Ball(0.24), v(0.0, 1.3, 0.0), Tint::Main).look(0, Prim::Disc(0.13, 0.5), v(0.0, 0.6, 0.35), Tint::Main).turned(along(Vec3::Z)).look(0, Prim::Disc(0.13, 0.5), v(0.0, 0.8, 0.55), Tint::Main).turned(UP).look(0, Prim::Ball(0.1), v(0.0, 1.55, 0.0), Tint::Hex(0xe870a8)),
        show("trophy", "Trophy", "Because you deserve it.", 69, YELLOW).cell(y, 0).look(0, Prim::Block(v(0.8, 0.3, 0.8)), v(0.0, -0.35, 0.0), Tint::Dark).look(0, Prim::Disc(0.1, 0.6), v(0.0, 0.0, 0.0), Tint::Metal).turned(UP).look(0, Prim::Cone(0.45, 1.3), v(0.0, 1.1, 0.0), Tint::Main).turned(Quat::from_rotation_z(-FRAC_PI_2)).look(0, Prim::Disc(0.48, 0.14), v(0.0, 1.05, 0.0), Tint::Main).turned(UP),
        show("pirate", "Pirate Flag", "Arr.", 53, DARK).cell(y, 0).look(0, Prim::Disc(0.07, 2.4), v(0.0, 0.7, 0.0), Tint::Metal).turned(UP).look(0, Prim::Block(v(1.2, 0.8, 0.06)), v(-0.62, 1.45, 0.0), Tint::Main).look(0, Prim::Ball(0.2), v(-0.62, 1.5, 0.0), Tint::Hex(0xf2f0e8)).look(0, Prim::Block(v(0.7, 0.1, 0.1)), v(-0.62, 1.22, 0.0), Tint::Hex(0xf2f0e8)),
        gadget("siren", "Blue Light", "Out of the way! Wire it to a timer.", Family::Show, 19, WHITE).look(0, Prim::Disc(0.4, 0.3), v(0.4, 0.0, 0.0), Tint::Glow(0x3080ff)).device(D::Light),
        new("neon", "Neon Strip", "Four studs of glow.", Family::Show, 26, DARK).solid(o, i(3, 0, 0), 0, 0.4).face(o, y, None).look(0, Prim::Block(v(3.98, 0.6, 0.98)), v(1.5, -0.19, 0.0), Tint::Main).look(0, Prim::Disc(0.24, 3.7), v(1.5, 0.22, 0.0), Tint::Glow(0xff40c0)).device(D::Light).weighs(0.1),
        new("bullbar", "Bull Bar", "Looks tough. Is tough.", Family::Show, 17, GREY).solid(o, i(0, 0, 3), 0, 0.5).face(o, x, None)
            .look(0, Prim::Block(v(0.5, 0.4, 3.96)), v(-0.2, -0.2, 1.5), Tint::Main).look(0, Prim::Disc(0.12, 3.9), v(0.3, 0.35, 1.5), Tint::Metal).turned(along(Vec3::Z)).look(0, Prim::Disc(0.12, 3.9), v(0.3, -0.05, 1.5), Tint::Metal).turned(along(Vec3::Z)).weighs(0.4),
        show("fin", "Tail Fin", "Adds nothing but speed. In spirit.", 11, RED).look(0, Prim::Ramp(v(0.98, 0.98, 0.2)), Vec3::ZERO, Tint::Main),
        show("palm", "Palm Tree", "Take the beach with you.", 51, GREEN).cell(y, 0).look(0, Prim::Disc(0.12, 1.7), v(0.0, 0.4, 0.0), Tint::Hex(0x8a6038)).turned(UP)
            .look(0, Prim::Block(v(1.0, 0.06, 0.26)), v(0.4, 1.2, 0.0), Tint::Main).turned(Quat::from_rotation_z(-0.35)).look(0, Prim::Block(v(1.0, 0.06, 0.26)), v(-0.4, 1.2, 0.0), Tint::Main).turned(Quat::from_rotation_z(0.35))
            .look(0, Prim::Block(v(0.26, 0.06, 1.0)), v(0.0, 1.2, 0.4), Tint::Main).turned(Quat::from_rotation_x(0.35)).look(0, Prim::Block(v(0.26, 0.06, 1.0)), v(0.0, 1.2, -0.4), Tint::Main).turned(Quat::from_rotation_x(-0.35)),
        show("snowman", "Snowman", "Do not park him by the oven.", 57, WHITE).cell(y, 0).look(0, Prim::Ball(0.46), v(0.0, -0.05, 0.0), Tint::Main).look(0, Prim::Ball(0.33), v(0.0, 0.6, 0.0), Tint::Main).look(0, Prim::Ball(0.24), v(0.0, 1.08, 0.0), Tint::Main).look(0, Prim::Cone(0.06, 0.3), v(0.2, 1.08, 0.0), Tint::Hex(0xf08020)).look(0, Prim::Disc(0.17, 0.3), v(0.0, 1.4, 0.0), Tint::Hex(0x202428)).turned(UP),
        show("cone", "Traffic Cone", "Under construction.", 61, ORANGE).look(0, Prim::Block(v(0.9, 0.12, 0.9)), v(0.0, -0.44, 0.0), Tint::Main).look(0, Prim::Cone(0.36, 1.1), v(0.0, -0.4, 0.0), Tint::Main).turned(UP).look(0, Prim::Disc(0.25, 0.16), v(0.0, -0.02, 0.0), Tint::Hex(0xf6f4ee)).turned(UP),
        show("dino", "Tiny Dinosaur", "Sixty-five million years old and still curious.", 66, LIME).cell(y, 0).look(0, Prim::Ball(0.4), v(-0.05, -0.05, 0.0), Tint::Main).look(0, Prim::Cone(0.24, 0.8), v(-0.3, 0.0, 0.0), Tint::Main).turned(Quat::from_rotation_z(2.9)).look(0, Prim::Disc(0.13, 0.9), v(0.25, 0.45, 0.0), Tint::Main).turned(Quat::from_rotation_z(1.2)).look(0, Prim::Ball(0.22), v(0.44, 0.92, 0.0), Tint::Main).look(0, Prim::Ball(0.05), v(0.58, 1.0, 0.13), Tint::Hex(0x101010)).look(0, Prim::Ball(0.05), v(0.58, 1.0, -0.13), Tint::Hex(0x101010)),
    ];
    let mut screen = tall("screen", "Windscreen", "Clear. Keeps the wind out of the driver's eyes.", 13, WHITE, i(1, 2, 3), 0.3);
    screen.family = Family::Show;
    screen.looks = vec![
        Look { node: 0, prim: Prim::Block(v(0.3, 0.3, 2.98)), at: v(0.0, -0.33, 1.0), rot: Quat::IDENTITY, tint: Tint::Main },
        Look { node: 0, prim: Prim::Block(v(0.14, 2.0, 2.7)), at: v(-0.1, 0.55, 1.0), rot: Quat::from_rotation_z(0.22), tint: Tint::Hex(0xa8d8ea) },
    ];
    parts.push(screen);
    parts
}
