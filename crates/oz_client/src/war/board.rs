//! Getting in and out: over the side, up the ladder, down the hatch.
//!
//! A way in is a list of moments: where the hips, the feet and the hands are, on the vehicle
//! itself. In between, the hips go by smoothly, a foot or a hand lets go, travels and takes
//! hold again, and the limbs are worked out from there. Getting out runs the same way back.
//! Before (or after) that comes the walk round the vehicle to where one climbs in.
//!
//! Only ever something to look at: the host puts people in their seats at once.

use super::*;

/// How high hips stand, and how far a stretched leg reaches from them to the sole.
const TALL: f32 = 0.9;
const STRIDE: f32 = 0.84;

/// One moment of it, from the middle of the vehicle's foot: hips, soles and palms (left, right),
/// which way the body is turned and how far it leans forward.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Hold {
    secs: f32,
    /// Which of its way this is.
    pub step: usize,
    pub hips: Vec3,
    pub yaw: f32,
    pub lean: f32,
    pub feet: [Vec3; 2],
    pub hands: [Vec3; 2],
    /// How far the knees point out to the sides, off whatever is climbed.
    pub splay: f32,
}

/// Somebody on their way into a seat, or out of it.
#[derive(Clone, Debug)]
pub(crate) struct Boarding {
    pub vehicle: u16,
    pub seat: usize,
    pub into: bool,
    /// How long they have been at it.
    pub t: f32,
    walk: Vec<Vec3>,
    walking: f32,
    way: Vec<Hold>,
    climbing: f32,
    /// Where the last steps start from, when they never got as far as climbing.
    from: Option<Vec3>,
    /// From one seat to another, all of it aboard.
    pub shift: bool,
    /// Moving over by way of the hatches, out of this seat's.
    hatches: Option<usize>,
}

/// Where that has got them.
pub(crate) enum Stage {
    /// On foot: here (from the vehicle), going this way.
    Walk(Vec3, Vec3),
    /// Hands and feet; and how much of it is seat (0 stood beside it, 1 sat in it).
    Climb(Hold, f32),
    /// The last steps to wherever they really are by now: this much is left of the way there.
    Off(Vec3, f32),
}

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// Standing at `at`, hands down.
fn stand(at: Vec3, yaw: f32) -> Hold {
    let turn = Quat::from_rotation_y(yaw);
    let hold = |x: f32, y: f32, z: f32| at + turn * v(x, y, z);
    Hold { secs: 0.0, step: 0, hips: hold(0.0, TALL, 0.0), yaw, lean: 0.0, feet: [hold(-0.13, 0.0, -0.05), hold(0.13, 0.0, 0.07)], hands: [hold(-0.34, 0.92, -0.2), hold(0.34, 0.92, -0.2)], splay: 0.0 }
}

const IN: f32 = -PI * 0.5;

/// Up the left side by its footholds (`[x, y]`, the last one its roof or sill), facing it, then
/// feet first into a hole of this radius in the roof, turning to face `yaw`.
fn climb(z: f32, out: f32, footholds: &[[f32; 2]], hole: Vec3, wide: f32, yaw: f32) -> Vec<Hold> {
    let mut way = vec![stand(v(out, 0.0, z), IN)];
    let mut under = [out, 0.0];
    let top = hole.y;
    let mut feet = way[0].feet;
    for (i, step) in footholds.iter().enumerate() {
        let foot = i % 2;
        let last = i + 1 == footholds.len();
        let along = |side: usize, by: f32| z + (side as f32 * 2.0 - 1.0) * by;
        feet[foot] = v(step[0], step[1], along(foot, 0.13));
        // Off the side, so that the knees have room beside them.
        let hips = v((step[0] - 0.34).max(under[0] - 0.12), under[1] + STRIDE - 0.06, z);
        // Hands on the highest thing in reach, never lower than the hips.
        let grip = footholds[i..].iter().rev().find(|h| h[1] < hips.y + 0.95).unwrap_or(step);
        let grip = if last || grip[1] < hips.y - 0.1 { [(step[0] + 0.45).min(hole.x - wide), top] } else { [grip[0], grip[1]] };
        let hands = [0, 1].map(|side| v(grip[0] + 0.04, grip[1].max(hips.y - 0.05) + 0.03, along(side, 0.24)));
        way.push(Hold { step: 0, secs: 0.29, hips: hips - Vec3::X * 0.1 * f32::from(u8::from(last)), yaw: IN, lean: 0.3 + 0.12 * f32::from(u8::from(last)), feet, hands, splay: if last { 1.6 } else { 1.25 } });
        under = *step;
    }
    // Up on the roof with both feet, bent over the way in, if there is any roof to cross.
    let mut foot = footholds.len() % 2;
    while hole.x - wide - under[0] > 0.15 {
        let x = (under[0] + 0.62).min(hole.x - wide - 0.04);
        let z = z.lerp(hole.z, 0.7);
        feet[foot] = v(x, top, z + (foot as f32 * 2.0 - 1.0) * 0.14);
        let hands = [-0.3, 0.3].map(|side| v((x + 0.25).min(hole.x - wide), top + 0.12, z + side));
        way.push(Hold { step: 0, secs: 0.26 + 0.13 * under[1].max(0.0).mul_add(-1.0, top).min(1.2), hips: v((under[0] + x) * 0.5 - 0.02, top + 0.76, z), yaw: IN * 0.85 + yaw * 0.15, lean: 0.5, feet, hands, splay: 1.5 });
        under = [x, top];
        foot = 1 - foot;
    }
    way.extend(sink(hole, wide, IN, yaw));
    way
}

/// The same into a cockpit, which is only so deep: they sit down in it with their legs out ahead.
fn settle(hole: Vec3, wide: f32, from: f32, yaw: f32, depth: f32) -> [Hold; 3] {
    let [over, low, deep] = sink(hole, wide, from, yaw);
    let turn = Quat::from_rotation_y(yaw);
    let around = |x: f32, y: f32, z: f32| hole + turn * v(x, y, z);
    [
        Hold { feet: over.feet.map(|f| f.with_y(f.y.max(hole.y - depth))), ..over },
        Hold { hips: around(0.0, (0.76 - depth).clamp(-0.3, 0.02), 0.06), lean: 0.12, feet: [around(-0.12, -depth, -0.24), around(0.12, -depth, -0.24)], splay: 0.2, ..low },
        Hold { secs: 0.3, hips: around(0.0, -0.55, 0.1), lean: -0.05, feet: [around(-0.12, -depth, -0.46), around(0.12, -depth, -0.46)], hands: [around(-0.2, -0.22, -0.32), around(0.2, -0.22, -0.32)], ..deep },
    ]
}

/// How deep a cockpit is, from its rim to the floor.
fn depth(kind: Kind, seat: usize) -> f32 {
    match (kind, seat) {
        (Kind::Gunship, 0) => 1.14,
        (Kind::Gunship, _) => 0.72,
        _ => 0.78,
    }
}

/// The way out over the side of one, and into it: a climb with somewhere to sit at the end of it.
fn cockpit(mut way: Vec<Hold>, kind: Kind, seat: usize, hole: Vec3, wide: f32) -> Vec<Hold> {
    way.truncate(way.len() - 3);
    way.extend(settle(hole, wide, IN, 0.0, depth(kind, seat)));
    way
}

/// Over a hole of this radius, coming from where `from` faces, legs in, then down facing `yaw`
/// with the hands on its rim.
fn sink(hole: Vec3, wide: f32, from: f32, yaw: f32) -> [Hold; 3] {
    let half = from + ((yaw - from + PI).rem_euclid(TAU) - PI) * 0.5;
    let turn = Quat::from_rotation_y(half);
    let around = |x: f32, y: f32| hole + turn * v(x, y, 0.0);
    let over = Hold { step: 0, secs: 0.42, hips: hole + turn * v(0.0, 0.28, 0.1), yaw: half, lean: if hole.y > 2.2 { 0.05 } else { 0.3 }, feet: [around(-0.1, -0.22), around(0.1, -0.18)], hands: [around(-wide, 0.1), around(wide, 0.1)], splay: 0.5 };
    let turn = Quat::from_rotation_y(yaw);
    let around = |x: f32, y: f32, z: f32| hole + turn * v(x, y, z);
    [
        over,
        Hold { step: 0, secs: 0.3, hips: around(0.0, -0.3, 0.0), yaw, lean: 0.05, feet: [around(-0.1, -1.1, -0.05), around(0.1, -1.1, -0.05)], hands: [around(-wide, 0.04, 0.0), around(wide, 0.04, 0.0)], splay: 0.15 },
        Hold { step: 0, secs: 0.24, hips: around(0.0, -1.0, 0.0), yaw, lean: 0.0, feet: [around(-0.1, -1.7, -0.2), around(0.1, -1.7, -0.2)], hands: [around(-0.2, -0.3, -0.2), around(0.2, -0.3, -0.2)], splay: 0.0 },
    ]
}

/// Turned round beside a bench or a doorway's edge on the left, and sat back onto it.
fn perch(at: Vec3) -> Vec<Hold> {
    let out = PI * 0.5;
    let start = stand(v(at.x - 0.42, 0.0, at.z), out);
    // (Facing out the left hand is towards the tail.)
    let back = [v(at.x - 0.02, at.y + 0.42, at.z + 0.3), v(at.x - 0.02, at.y + 0.42, at.z - 0.3)];
    let lift = (at.y + 0.44).max(TALL - 0.12);
    vec![start, Hold { secs: 0.26, hips: v(at.x - 0.24, lift, at.z), lean: 0.42, hands: back, ..start }, Hold { secs: 0.2, hips: v(at.x - 0.08, lift.max(at.y + 0.5), at.z), lean: 0.3, hands: back, feet: start.feet.map(|f| f + v(-0.05, (at.y * 0.6).max(0.05), 0.0)), ..start }]
}

/// The way into a seat from its left side, up to the moment before sitting in it. `ring`: how
/// far the turret is turned from ahead (for hatches on it).
fn way(kind: Kind, seat: usize, side: f32, ring: f32) -> Vec<Hold> {
    let spec = &kind.spec().seats[seat];
    let at = spec.at * v(-side, 1.0, 1.0);
    // A hatch on the turret, wherever that is turned (all of it as seen from the left).
    let hatch = |x: f32, y: f32, z: f32| {
        let p = Quat::from_rotation_y(ring) * v(x, y, z) + kind.spec().seats[kind.spec().turret].pivot.with_y(0.0);
        p * v(-side, 1.0, 1.0)
    };
    match (kind, seat) {
        // The gunner of a jeep: a foot on the tyre, over the side of the bed.
        (Kind::Jeep, 1) => {
            let rail = [v(-0.73, 1.03, 1.3), v(-0.73, 1.03, 1.85)];
            let start = stand(v(-1.35, 0.0, 1.55), IN);
            vec![
                start,
                Hold { secs: 0.26, hips: v(-1.18, 0.94, 1.52), lean: 0.25, feet: [v(-0.98, 0.77, 1.34), start.feet[1]], hands: rail, ..start },
                Hold { secs: 0.3, hips: v(-0.92, 1.56, 1.52), lean: 0.6, feet: [v(-0.94, 0.77, 1.34), v(-0.74, 1.04, 1.72)], hands: rail, ..start },
                Hold { secs: 0.28, hips: v(-0.36, 1.62, 1.6), yaw: -0.9, lean: 0.2, feet: [v(-0.62, 1.12, 1.5), v(-0.08, 0.72, 1.68)], hands: [v(-0.06, 1.85, 1.0), v(0.1, 1.8, 1.2)], ..start },
            ]
        }
        // Over the low side: inside foot first, hands on the windscreen's strut and the bar.
        (Kind::Jeep, _) => {
            let (strut, bar) = (v(-0.69, 1.4, -0.56), v(-0.67, 1.3, 0.44));
            let start = stand(v(-1.26, 0.0, -0.06), -0.45);
            vec![
                start,
                Hold { secs: 0.26, hips: v(-1.04, 0.92, -0.04), yaw: -0.3, lean: 0.12, feet: [v(-1.18, 0.0, 0.0), v(-0.76, 0.76, -0.3)], hands: [strut, bar], ..start },
                Hold { secs: 0.26, hips: v(-0.72, 1.14, 0.0), yaw: -0.2, lean: 0.32, feet: [v(-1.02, 0.42, 0.1), v(-0.34, 0.56, -0.42)], hands: [strut, bar], ..start },
                Hold { secs: 0.26, hips: v(-0.46, 1.0, 0.0), yaw: -0.05, lean: 0.16, feet: [v(-0.76, 0.86, -0.34), v(-0.3, 0.56, -0.58)], hands: [strut, v(-0.2, 0.98, 0.3)], ..start },
            ]
        }
        (Kind::Tank, _) => {
            let hole = if seat == 0 { hatch(-0.45, 2.44, 0.35) } else { hatch(0.38, 2.57, 0.79) };
            climb(0.3, -2.05, &[[-1.7, 0.62], [-1.42, 1.43], [-0.97, 2.44]], hole, 0.3, 0.0)
        }
        (Kind::Carrier, 0) => climb(-0.98, -1.95, &[[-1.52, 0.78], [-1.4, 1.32], [-1.16, 2.04]], v(at.x.signum() * 0.58, 2.04, -0.98), 0.3, 0.0),
        (Kind::Carrier, 1) => climb(0.3, -1.95, &[[-1.52, 0.78], [-1.4, 1.32], [-1.0, 2.03], [-0.4, 2.7]], hatch(0.16, 2.72, 0.2), 0.28, 0.0),
        // Up the ramp, head down.
        (Kind::Carrier, _) => {
            let x = at.x * 0.45;
            let start = stand(v(x, 0.0, 4.75), 0.0);
            let step = |secs: f32, y: f32, z: f32, lean: f32, feet: [Vec3; 2]| Hold { step: 0, secs, hips: v(x, y, z), yaw: 0.0, lean, feet, hands: [v(x - 0.34, y - 0.02, z - 0.5), v(x + 0.34, y + 0.1, z - 0.42)], splay: 0.0 };
            let foot = |side: f32, y: f32, z: f32| v(x + side * 0.12, y, z);
            vec![
                start,
                step(0.24, 0.94, 4.4, 0.25, [foot(-1.0, 0.24, 4.15), foot(1.0, 0.0, 4.72)]),
                step(0.24, 1.08, 3.85, 0.45, [foot(-1.0, 0.24, 4.15), foot(1.0, 0.5, 3.5)]),
                step(0.24, 1.18, 3.35, 0.85, [foot(-1.0, 0.71, 2.95), foot(1.0, 0.5, 3.5)]),
                step(0.24, 1.18, 2.8, 0.95, [foot(-1.0, 0.71, 2.95), foot(1.0, 0.71, 2.5)]),
                Hold { yaw: at.x.signum() * PI * 0.5, ..step(0.3, 1.12, 2.52, 0.6, [v(x - 0.1, 0.71, 2.6), v(x + 0.1, 0.71, 2.45)]) },
            ]
        }
        // Over the gun pod, by the frames of the doorway.
        (Kind::Scout, 0 | 1) => {
            let start = stand(v(-1.45, 0.0, -0.74), IN);
            let (front, top) = (v(-0.62, 1.36, -0.96), v(-0.6, 1.96, -0.3));
            vec![
                start,
                Hold { secs: 0.28, hips: v(-1.24, 0.93, -0.74), lean: 0.2, feet: [v(-0.97, 0.56, -0.86), start.feet[1]], hands: [front, v(-0.66, 1.3, -0.4)], ..start },
                Hold { secs: 0.3, hips: v(-1.0, 1.28, -0.6), lean: 0.66, splay: 0.5, feet: [v(-0.97, 0.56, -0.84), v(-0.5, 0.57, -0.52)], hands: [front, top], ..start },
                Hold { secs: 0.28, hips: v(-0.56, 1.1, -0.6), yaw: -0.8, lean: 0.86, splay: 0.3, feet: [v(-0.78, 0.74, -0.98), v(-0.3, 0.57, -0.95)], hands: [front, top], ..start },
            ]
        }
        (Kind::Scout, _) | (Kind::Transport, 3..=6) => perch(at),
        // Into the cabin by its big door, a hand on the gun's bracket.
        (Kind::Transport, 1 | 2) => {
            let start = stand(v(-1.95, 0.0, -0.5), IN);
            let (arm, rope) = (v(-1.32, 1.42, -1.0), v(-1.1, 2.12, 0.1));
            vec![
                start,
                Hold { secs: 0.28, hips: v(-1.6, 0.94, -0.5), lean: 0.25, feet: [start.feet[0], v(-1.16, 0.73, -0.34)], hands: [arm, v(-1.22, 1.3, -0.1)], ..start },
                Hold { secs: 0.3, hips: v(-1.12, 1.5, -0.5), lean: 0.5, feet: [v(-1.3, 0.5, -0.66), v(-1.0, 0.73, -0.34)], hands: [arm, rope], ..start },
                Hold { secs: 0.28, hips: v(-0.78, 1.6, -0.75), yaw: -0.4, lean: 0.25, feet: [v(-0.86, 0.75, -0.95), v(-0.66, 0.75, -0.55)], hands: [arm, rope], ..start },
            ]
        }
        // The cockpit's own door, up a step.
        (Kind::Transport, _) => {
            let start = stand(v(-1.95, 0.0, -2.36), IN);
            let (door, post) = (v(-1.22, 1.6, -2.86), v(-1.16, 1.7, -2.0));
            vec![
                start,
                Hold { secs: 0.28, hips: v(-1.66, 0.94, -2.4), lean: 0.2, feet: [v(-1.34, 0.64, -2.5), start.feet[1]], hands: [door, post], ..start },
                Hold { secs: 0.3, hips: v(-1.26, 1.45, -2.42), lean: 0.5, feet: [v(-1.34, 0.64, -2.5), v(-0.9, 0.9, -2.3)], hands: [door, post], ..start },
                Hold { secs: 0.28, hips: v(-0.8, 1.42, -2.45), yaw: -0.7, lean: 0.3, feet: [v(-0.9, 1.0, -2.7), v(-0.6, 0.9, -2.6)], hands: [v(-0.95, 1.7, -2.8), v(-0.5, 1.4, -2.9)], ..start },
                Hold { secs: 0.26, hips: v(-0.5, 1.28, -2.42), yaw: 0.0, lean: 0.05, feet: [v(-0.62, 0.88, -2.95), v(-0.38, 0.88, -2.95)], hands: [v(-0.7, 1.4, -2.8), v(-0.4, 1.4, -2.85)], ..start },
            ]
        }
        (Kind::Gunship, 0) => cockpit(climb(-0.2, -1.35, &[[-0.66, 0.7], [-0.62, 1.28], [-0.44, 1.92]], v(0.0, 1.92, -0.12), 0.34, 0.0), kind, seat, v(0.0, 1.92, -0.12), 0.34),
        (Kind::Gunship, _) => cockpit(climb(-1.5, -1.3, &[[-0.6, 0.62], [-0.44, 1.52]], v(0.0, 1.52, -1.45), 0.34, 0.0), kind, seat, v(0.0, 1.52, -1.45), 0.34),
        (Kind::Jet, _) => cockpit(climb(-2.72, -1.35, &[[-0.62, 0.46], [-0.6, 0.98], [-0.36, 1.62]], v(0.0, 1.62, -2.6), 0.3, 0.0), kind, seat, v(0.0, 1.62, -2.6), 0.3),
        // Guns on the ground: you just step up to them.
        (Kind::Nest | Kind::FieldGun, _) => Vec::new(),
    }
}

/// One bent-over step after another along a floor, through these spots (their y is the floor's).
fn stoop(spots: &[(Vec3, f32)], mut feet: [Vec3; 2], tall: f32, lean: f32) -> Vec<Hold> {
    let mut out = Vec::new();
    for (i, (at, yaw)) in spots.iter().enumerate() {
        let turn = Quat::from_rotation_y(*yaw);
        let foot = |side: f32, ahead: f32| *at + turn * v(side * 0.13, 0.0, ahead);
        // (The foot with the further to go.)
        let (l, r) = (foot(-1.0, -0.04), foot(1.0, -0.04));
        let last = i + 1 == spots.len();
        if feet[0].distance(l) > feet[1].distance(r) || last {
            feet[0] = l;
        }
        if feet[1].distance(r) >= feet[0].distance(l) && feet[1].distance(r) > 0.3 || last {
            feet[1] = r;
        }
        let hold = |x: f32| *at + turn * v(x, tall + 0.22, -0.34);
        out.push(Hold { secs: 0.24, step: 0, hips: *at + v(0.0, tall, 0.0) + turn * v(0.0, 0.0, 0.08), yaw: *yaw, lean, feet, hands: [hold(-0.26), hold(0.26)], splay: 0.25 });
    }
    out
}

/// From one seat to another without getting out, from sat in the one to sat in the other. The
/// first moment is where it starts. (None: out of sight all the way.)
fn across(kind: Kind, a: usize, b: usize, ring: f32) -> Option<Vec<Hold>> {
    let seats = kind.spec().seats;
    let blank = stand(Vec3::ZERO, 0.0);
    let sat = |seat: usize| {
        let h = seated(kind, seat, blank);
        let grip = |s: f32| h.hips + Quat::from_rotation_y(h.yaw) * v(s * 0.24, 0.3, -0.42);
        Hold { hands: [grip(-1.0), grip(1.0)], ..h }
    };
    let backwards = |mut way: Vec<Hold>| {
        // (How long it took to get to each is how long it takes to leave it.)
        let secs: Vec<f32> = way.iter().map(|h| h.secs).collect();
        way.reverse();
        let count = way.len();
        for i in 1..count {
            way[i].secs = secs[count - i];
        }
        way
    };
    // Out of one hatch (after a moment for it to open), over what is between, down the other.
    let hatches = |out: [Hold; 3], between: &[Hold], down: [Hold; 3]| {
        let [over, low, deep] = out;
        let mut way = vec![deep, Hold { secs: 0.16, ..deep }, Hold { secs: 0.24, ..low }, Hold { secs: 0.3, ..over }];
        way.extend_from_slice(between);
        way.extend(down);
        way
    };
    let on_turret = |x: f32, y: f32, z: f32| Quat::from_rotation_y(ring) * v(x, y, z) + seats[kind.spec().turret].pivot.with_y(0.0);
    let facing = |from: Vec3, to: Vec3| (from.x - to.x).atan2(from.z - to.z);
    let way = match kind {
        // A big step over the turret's roof.
        Kind::Tank => {
            let hole = |seat: usize| if seat == 0 { on_turret(-0.45, 2.44, 0.35) } else { on_turret(0.38, 2.57, 0.79) };
            let (from, to) = (hole(a), hole(b));
            let yaw = facing(from, to);
            let turn = Quat::from_rotation_y(yaw);
            let middle = from.lerp(to, 0.5).with_y(2.46);
            let foot = |side: f32, ahead: f32| middle + turn * v(side * 0.15, 0.0, ahead);
            let rim = |side: f32| to + turn * v(side * 0.26, 0.05, 0.12);
            let step = Hold { step: 0, secs: 0.36, hips: middle + v(0.0, 0.7, 0.0), yaw, lean: 0.55, feet: [foot(-1.0, 0.08), foot(1.0, -0.06)], hands: [rim(-1.0), rim(1.0)], splay: 0.9 };
            hatches(sink(from, 0.3, yaw, 0.0), &[step], sink(to, 0.3, yaw, 0.0))
        }
        // Back along the roof and up on the turret.
        Kind::Carrier if a.max(b) == 1 => {
            if a == 1 {
                return Some(backwards(across(kind, b, a, ring)?));
            }
            let (from, to) = (v(seats[0].at.x.signum() * 0.58, 2.04, -0.98), on_turret(0.16, 2.72, 0.2));
            let (near, roof) = (v(-0.86, 2.04, -0.42), v(-0.88, 2.04, 0.44));
            let yaw = facing(roof, to);
            let turn = Quat::from_rotation_y(yaw);
            let edge = to + turn * v(0.0, 0.0, 0.46);
            let rim = |side: f32| to + turn * v(side * 0.26, 0.05, 0.16);
            let along = facing(near, roof);
            let steps = [
                Hold { step: 0, secs: 0.32, hips: near + v(0.0, 0.78, 0.0), yaw: along, lean: 0.4, feet: [near + v(0.1, 0.0, -0.16), near + v(-0.1, 0.0, 0.16)], hands: [near + v(0.3, 0.6, 0.45), near + v(-0.24, 0.6, 0.45)], splay: 0.4 },
                Hold { step: 0, secs: 0.32, hips: roof + v(0.04, 0.8, -0.04), yaw: along + ((yaw - along + PI).rem_euclid(TAU) - PI) * 0.7, lean: 0.4, feet: [roof + v(0.1, 0.0, -0.14), roof + v(0.02, 0.0, 0.14)], hands: [rim(-1.0).lerp(roof + v(0.5, 0.8, 0.0), 0.4), rim(1.0).lerp(roof + v(0.5, 0.8, 0.0), 0.4)], splay: 0.6 },
                Hold { step: 0, secs: 0.32, hips: roof.lerp(edge, 0.44).with_y(3.02), yaw, lean: 0.55, feet: [edge + turn * v(-0.1, 0.0, 0.0), roof + v(0.1, 0.0, 0.1)], hands: [rim(-1.0), rim(1.0)], splay: 0.9 },
            ];
            hatches(sink(from, 0.3, facing(from, near), 0.0), &steps, sink(to, 0.28, yaw, 0.0))
        }
        // Out over the side, a step along it by the rail, and in again.
        Kind::Gunship => {
            if a == 1 {
                return Some(backwards(across(kind, b, a, ring)?));
            }
            let (from, to) = (v(0.0, 1.92, -0.12), v(0.0, 1.52, -1.45));
            let side = Hold { step: 0, secs: 0.32, hips: v(-0.94, 2.06, -0.2), yaw: IN, lean: 0.45, feet: [v(-0.62, 1.28, -0.07), v(-0.44, 1.92, -0.3)], hands: [v(-0.46, 1.95, 0.04), v(-0.46, 1.95, -0.44)], splay: 1.5 };
            let steps = [
                side,
                Hold { hips: v(-0.99, 1.76, -0.56), lean: 0.3, feet: [v(-0.62, 1.28, -0.16), v(-0.62, 0.98, -0.94)], hands: [v(-0.5, 1.86, -0.26), v(-0.5, 1.86, -0.66)], splay: 1.25, ..side },
                Hold { hips: v(-0.86, 1.68, -1.26), lean: 0.42, feet: [v(-0.62, 0.98, -0.98), v(-0.44, 1.52, -1.5)], hands: [v(-0.44, 1.58, -1.14), v(-0.44, 1.58, -1.7)], splay: 1.5, ..side },
            ];
            hatches(settle(from, 0.34, IN, 0.0, depth(kind, 0)), &steps, settle(to, 0.34, IN, 0.0, depth(kind, 1)))
        }
        Kind::Jeep => match (a, b) {
            // Up, and over sideways, holding on to the windscreen.
            (0, 2) => {
                let (from, to) = (sat(0), sat(2));
                let screen = |x: f32| v(x, 1.38, -0.58);
                vec![
                    from,
                    Hold { secs: 0.28, hips: v(-0.3, 1.16, -0.04), lean: 0.42, feet: [from.feet[0], v(0.06, 0.62, -0.42)], hands: [screen(-0.5), screen(0.1)], ..from },
                    Hold { secs: 0.3, hips: v(0.14, 1.2, -0.04), lean: 0.42, feet: [v(-0.06, 0.62, -0.42), to.feet[1]], hands: [screen(-0.1), screen(0.5)], ..from },
                    Hold { secs: 0.32, ..to },
                ]
            }
            (2, 0) => return Some(backwards(across(kind, 0, 2, ring)?)),
            // Up on the seat, a leg over its back, and down in the bed behind the gun.
            (0, 1) => {
                let (from, to) = (sat(0), sat(1));
                let top = |x: f32| v(x, 1.24, 0.4);
                vec![
                    from,
                    Hold { secs: 0.3, hips: v(-0.42, 1.28, -0.02), yaw: 1.4, lean: 0.3, feet: [v(-0.3, 0.5, -0.3), v(-0.42, 0.88, -0.02)], hands: [top(-0.55), top(-0.12)], splay: 0.4, ..from },
                    Hold { secs: 0.3, hips: v(-0.5, 1.56, 0.36), yaw: 2.4, lean: 0.5, feet: [v(-0.16, 0.92, 0.72), v(-0.42, 0.88, -0.02)], hands: [top(-0.5), top(-0.05)], splay: 0.5, ..from },
                    Hold { secs: 0.3, hips: v(-0.5, 1.5, 1.1), yaw: 2.2, lean: 0.2, feet: [v(-0.3, 0.72, 1.36), v(-0.5, 0.74, 0.86)], hands: [v(-0.73, 1.2, 1.5), v(-0.7, 1.2, 0.95)], splay: 0.3, ..from },
                    Hold { secs: 0.24, hips: v(-0.24, 1.6, 1.58), yaw: 0.9, lean: 0.12, feet: [v(-0.3, 0.72, 1.5), v(-0.1, 0.72, 1.74)], hands: [v(-0.4, 1.5, 1.2), v(0.0, 1.75, 1.3)], splay: 0.1, ..from },
                    Hold { secs: 0.3, yaw: 0.0, ..to },
                ]
            }
            (1, 0) => return Some(backwards(across(kind, 0, 1, ring)?)),
            (2, 1) => return Some(across(kind, 0, 1, ring)?.into_iter().map(mirror).collect()),
            (1, 2) => return Some(across(kind, 1, 0, ring)?.into_iter().map(mirror).collect()),
            _ => return None,
        },
        Kind::Scout => match (a, b) {
            (0, 1) => {
                let (from, to) = (sat(0), sat(1));
                let dash = |x: f32| v(x, 1.3, -1.2);
                vec![
                    from,
                    Hold { secs: 0.3, hips: v(-0.18, 1.08, -0.7), lean: 0.36, feet: [v(-0.4, 0.57, -1.14), v(0.06, 0.6, -1.16)], hands: [dash(-0.4), dash(0.1)], ..from },
                    Hold { secs: 0.3, hips: v(0.18, 1.08, -0.7), lean: 0.36, feet: [v(-0.06, 0.6, -1.16), v(0.4, 0.57, -1.14)], hands: [dash(-0.1), dash(0.4)], ..from },
                    Hold { secs: 0.3, ..to },
                ]
            }
            (1, 0) => return Some(backwards(across(kind, 0, 1, ring)?)),
            // Out of the doorway and along the side to the bench.
            (2, 0) => {
                let from = sat(2);
                let door = way(kind, 0, -1.0, 0.0);
                let frame = [v(-0.64, 1.75, -0.3), v(-0.7, 1.6, 0.0)];
                let mut path = vec![
                    from,
                    Hold { secs: 0.32, hips: v(-1.2, 1.16, 0.1), yaw: 0.7, lean: 0.25, feet: [v(-1.04, 0.26, -0.02), v(-1.0, 0.26, 0.4)], hands: [frame[0], frame[1]], splay: 0.3, ..from },
                    Hold { secs: 0.32, hips: v(-1.2, 1.18, -0.34), yaw: -0.8, lean: 0.25, feet: [v(-0.97, 0.56, -0.76), v(-1.04, 0.26, -0.02)], hands: [v(-0.62, 1.36, -0.96), frame[0]], splay: 0.5, ..from },
                ];
                path.extend_from_slice(&door[2..]);
                path.push(Hold { secs: 0.26, ..sat(0) });
                path
            }
            (0, 2) => return Some(backwards(across(kind, 2, 0, ring)?)),
            (3, 1) => return Some(across(kind, 2, 0, ring)?.into_iter().map(mirror).collect()),
            (1, 3) => return Some(across(kind, 0, 2, ring)?.into_iter().map(mirror).collect()),
            // The long way: through the cabin.
            _ => {
                let (near, far) = if a == 2 { (0, 1) } else if a == 3 { (1, 0) } else if a == 0 { (1, 1) } else { (0, 0) };
                let mut path = across(kind, a, near, ring)?;
                for (from, to) in [(near, far), (far, b)] {
                    if from != to {
                        path.pop();
                        path.extend(across(kind, from, to, ring)?.into_iter().skip(1));
                    }
                }
                path
            }
        },
        // Bent double through the cabin.
        Kind::Transport => {
            const FLOOR: f32 = 0.76;
            let cockpit = |seat: usize| matches!(seat, 0 | 7);
            // (Behind the windscreen nobody sees them change over.)
            if cockpit(a) && cockpit(b) {
                return None;
            }
            if cockpit(b) {
                return Some(backwards(across(kind, b, a, ring)?));
            }
            let inner = |seat: usize| {
                let at = seats[seat].at;
                if cockpit(seat) { v(at.x * 0.3, FLOOR, -1.62) } else if matches!(seat, 1 | 2) { v(at.x * 0.4, FLOOR, -0.85) } else { v(at.x.signum() * 0.58, FLOOR, at.z) }
            };
            let (one, two) = (inner(a), inner(b));
            // Nobody turns right round for one step.
            let along = if two.z > one.z + 0.1 { PI } else if two.z < one.z - 0.1 { 0.0 } else { -(two.x - one.x).signum() * PI * 0.5 };
            let from = if cockpit(a) { stoop(&[(one, PI)], blank.feet.map(|f| f + one), 0.7, 0.62)[0] } else { sat(a) };
            let to = sat(b);
            let mut path = vec![from];
            // (Round the seats back to back in the middle of the cabin, not over them.)
            let mut corners = vec![one];
            if one.x * two.x < 0.0 {
                const FREE: f32 = -0.62;
                corners.extend([one, two].iter().filter(|p| p.z > FREE + 0.1).map(|p| v(p.x * 0.8, FLOOR, FREE)));
            }
            corners.push(two);
            let mut spots: Vec<(Vec3, f32)> = vec![(one, along)];
            for leg in corners.windows(2) {
                let way = leg[1] - leg[0];
                let steps = (way.length() / 0.55).ceil().max(1.0) as usize;
                let yaw = if way.length() < 0.1 { along } else { (-way.x).atan2(-way.z) };
                spots.extend((1..=steps).map(|i| (leg[0].lerp(leg[1], i as f32 / steps as f32), yaw)));
            }
            // Turned round to sit down (or to the gun).
            if let Some(last) = spots.last_mut() {
                last.1 = to.yaw;
            }
            if cockpit(a) {
                spots.remove(0);
            }
            path.extend(stoop(&spots, [one, one], 0.7, 0.62));
            path.push(Hold { secs: 0.32, ..to });
            path
        }
        _ => return None,
    };
    Some(way)
}

/// Everything about one of these as seen from the other side.
fn mirror(h: Hold) -> Hold {
    let flip = |p: Vec3| p * v(-1.0, 1.0, 1.0);
    Hold { hips: flip(h.hips), yaw: -h.yaw, feet: [flip(h.feet[1]), flip(h.feet[0])], hands: [flip(h.hands[1]), flip(h.hands[0])], ..h }
}

/// On foot from `a` to `b` without going through a box this big.
fn around(half: Vec3, a: Vec3, b: Vec3) -> Vec<Vec3> {
    let inside = |p: Vec3| p.x.abs() < half.x + 0.2 && p.z.abs() < half.z + 0.2;
    let clear = |a: Vec3, b: Vec3| (1..12).all(|i| !inside(a.lerp(b, i as f32 / 12.0)));
    if clear(a, b) {
        return vec![a, b];
    }
    let corner = |x: f32, z: f32| v(x * (half.x + 0.45), 0.0, z * (half.z + 0.45));
    let mut best = (f32::MAX, vec![a, b]);
    let corners = [corner(-1.0, -1.0), corner(1.0, -1.0), corner(1.0, 1.0), corner(-1.0, 1.0)];
    let long = |path: &[Vec3]| path.windows(2).map(|p| p[0].distance(p[1])).sum::<f32>();
    for i in 0..4 {
        for path in [vec![a, corners[i], b], vec![a, corners[i], corners[(i + 1) % 4], b], vec![a, corners[(i + 1) % 4], corners[i], b]] {
            let far = long(&path);
            // (Its ends may be right against the side: only what lies between has to be clear.)
            if far < best.0 && path[1..].windows(2).all(|p| clear(p[0], p[1])) && (inside(a) || clear(a, path[1])) {
                best = (far, path);
            }
        }
    }
    best.1
}

pub(crate) fn ease(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

impl Boarding {
    /// `feet`: where they stand (or will), from the vehicle; `ring`: how far its turret is turned.
    pub fn new(vehicle: u16, kind: Kind, seat: usize, ring: f32, feet: Vec3, into: bool) -> Self {
        let spec = kind.spec();
        let own = if spec.seats[seat].at.x > 0.0 { 1.0 } else { -1.0 };
        // Some seats are got into from either side, whichever is nearer (but nobody clambers over
        // the guns on a roof to get to the far hatch).
        let either = matches!((kind, seat), (Kind::Gunship | Kind::Jet, _) | (Kind::Carrier, 1) | (Kind::Jeep, 1));
        let side = if either && feet.x.abs() > spec.half.x * 0.7 { feet.x.signum() } else { own };
        let mut way = way(kind, seat, side, ring);
        if side > 0.0 {
            way.iter_mut().for_each(|h| *h = mirror(*h));
        }
        if !spec.seats[seat].shut && !way.is_empty() {
            way.push(seated(kind, seat, *way.last().expect("not empty")));
        }
        let beside = way.first().map_or(spec.seats[seat].at, |h| h.hips.with_y(0.0));
        let walk = if into { around(spec.half, feet.with_y(0.0), beside) } else { Vec::new() };
        let far: f32 = walk.windows(2).map(|p| p[0].distance(p[1])).sum();
        // The last stretch before the climb begins is short; right round it takes a run.
        let walking = if into { (far / 4.6).min(0.35 + far / 9.0).min(1.15) } else { 0.3 };
        let climbing = way.iter().map(|h| h.secs).sum::<f32>() / if into { 1.0 } else { 1.25 };
        Self { vehicle, seat, into, t: 0.0, walk, walking, way, climbing, from: None, shift: false, hatches: None }
    }

    /// Moving over to another seat of the same vehicle; nothing to see where it is all inside.
    pub fn shift(vehicle: u16, kind: Kind, a: usize, b: usize, ring: f32) -> Option<Self> {
        let way = across(kind, a, b, ring)?;
        let climbing = way.iter().skip(1).map(|h| h.secs).sum::<f32>();
        Some(Self { vehicle, seat: b, into: true, t: 0.0, walk: Vec::new(), walking: 0.0, way, climbing, from: None, shift: true, hatches: matches!(kind, Kind::Tank | Kind::Carrier | Kind::Gunship).then_some(a) })
    }

    /// Moving over (or getting out) begins while still on the way from one seat to another: from
    /// just where they are, not from the seat they never reached.
    pub fn from_midway(mut self, before: &Self) -> Self {
        if !before.shift || before.vehicle != self.vehicle || before.t >= before.climbing {
            return self;
        }
        let now = before.at(before.t);
        if self.shift && self.hatches.is_some() && self.hatches == Some(before.seat) && before.hatches == Some(self.seat) {
            // Straight back again: the same way, from as far along it.
            let off = |t: f32| self.at(t).hips.distance(now.hips);
            let count = (self.climbing * 60.0) as usize;
            self.t = (0..=count).map(|k| k as f32 / 60.0).min_by(|a, b| off(*a).total_cmp(&off(*b))).unwrap_or(0.0);
            return self;
        }
        let end = if self.into { self.way.first_mut() } else { self.way.last_mut() };
        if let Some(end) = end {
            *end = Hold { secs: end.secs, ..now };
        }
        self
    }

    /// Changed their mind halfway: back the way they came, from just where they are.
    /// (`feet`: where they really stand, from the vehicle.)
    pub fn back(mut self, shut: bool, feet: Vec3) -> Option<Self> {
        if self.way.is_empty() {
            return None;
        }
        if self.into {
            if self.t < self.walking {
                let Stage::Walk(at, _) = self.stage(shut) else { return None };
                (self.from, self.climbing, self.walking) = (Some(at), 0.0, 0.3);
                self.into = false;
                self.t = if shut { 0.22 } else { 0.0 };
                return Some(self);
            }
            let up = self.t - self.walking;
            self.climbing /= 1.25;
            (self.into, self.walking) = (false, 0.3);
            self.t = self.wait(shut) + (self.climbing - up / 1.25).max(0.0);
            return Some(self);
        }
        let down = (self.t - self.wait(shut)).max(0.0);
        if self.way.is_empty() || down >= self.climbing || self.from.is_some() {
            // Already on their own two feet: they set off again from there.
            let Stage::Off(beside, left) = self.stage(shut) else { return None };
            let at = feet.lerp(beside, left);
            let first = self.way.first()?.hips.with_y(0.0);
            if self.from.is_some() {
                self.climbing = self.way.iter().map(|h| h.secs).sum::<f32>() / 1.25;
            }
            self.walk = vec![at.with_y(0.0), first];
            self.walking = (at.distance(first) / 4.0).max(0.05);
            (self.t, self.climbing) = (0.0, self.climbing * 1.25);
        } else {
            self.t = (self.climbing - down) * 1.25;
            (self.walking, self.climbing) = (0.0, self.climbing * 1.25);
        }
        (self.into, self.from) = (true, None);
        Some(self)
    }

    /// Where their eyes are, while they climb (from the vehicle).
    pub fn eyes(&self, shut: bool) -> Option<Vec3> {
        let Stage::Climb(h, _) = self.stage(shut) else { return None };
        Some(h.hips + Vec3::Y * 0.06 + Quat::from_rotation_y(h.yaw) * Quat::from_rotation_x(-h.lean) * v(0.0, 0.72, -0.05))
    }

    /// Is all their weight on it (and are they still climbing)?
    pub fn aboard(&self, shut: bool) -> bool {
        matches!(self.stage(shut), Stage::Climb(..))
    }

    /// The hatch comes open before anyone comes out of it.
    fn wait(&self, shut: bool) -> f32 {
        if !self.into && shut { 0.22 } else { 0.0 }
    }

    pub fn secs(&self, shut: bool) -> f32 {
        self.wait(shut) + self.walking + self.climbing
    }

    /// Which side of it they climb: -1 left, 1 right.
    pub fn side(&self) -> f32 {
        self.way.first().map_or(-1.0, |h| if h.hips.x > 0.0 { 1.0 } else { -1.0 })
    }

    /// Does its hatch (its canopy, its ramp) have to be open now?
    pub fn open(&self, shut: bool) -> bool {
        if self.shift {
            self.hatches.is_some() && self.t > self.climbing - 1.5 && self.t < self.climbing - 0.1
        } else if self.into { self.t > self.walking - 0.3 && self.t < self.secs(shut) - 0.1 } else { self.t < self.wait(shut) + self.climbing - 0.3 }
    }

    /// Whose hatch they are climbing out of, on their way to another.
    pub fn leaves_open(&self) -> Option<usize> {
        self.hatches.filter(|_| self.t < 1.1)
    }

    pub fn stage(&self, shut: bool) -> Stage {
        let Self { t, walking, climbing, .. } = *self;
        if self.into {
            if t < walking {
                let far: f32 = self.walk.windows(2).map(|p| p[0].distance(p[1])).sum();
                let mut left = far * (t / walking);
                for p in self.walk.windows(2) {
                    let long = p[0].distance(p[1]);
                    if left <= long {
                        let way = (p[1] - p[0]).normalize_or_zero();
                        return Stage::Walk(p[0] + way * left, way * (far / walking));
                    }
                    left -= long;
                }
                return Stage::Walk(*self.walk.last().expect("it has ends"), Vec3::ZERO);
            }
            return if self.way.is_empty() { Stage::Off(Vec3::ZERO, 0.0) } else { Stage::Climb(self.at((t - walking).min(climbing)), ease((t - walking) / climbing.max(0.01))) };
        }
        let t = (t - self.wait(shut)).max(0.0);
        if t < climbing {
            let left = climbing - t;
            return Stage::Climb(self.at(left * 1.25), ease(left / climbing));
        }
        let beside = self.from.or(self.way.first().map(|h| h.hips.with_y(0.0))).unwrap_or(Vec3::ZERO);
        let left = if self.way.is_empty() { 0.0 } else { 1.0 - ease((t - climbing) / walking) };
        Stage::Off(beside, left)
    }

    /// The moment `t` seconds up the way in.
    fn at(&self, mut t: f32) -> Hold {
        let way = &self.way;
        let mut i = 1;
        while i + 1 < way.len() && t > way[i].secs {
            t -= way[i].secs;
            i += 1;
        }
        let (a, b) = (way[i - 1], way[i.min(way.len() - 1)]);
        let k = (t / b.secs.max(0.01)).clamp(0.0, 1.0);
        // The hips never stop on the way, so neither does the body.
        let (before, after) = (way[i.saturating_sub(2)].hips, way[(i + 1).min(way.len() - 1)].hips);
        let (m0, m1) = ((b.hips - before) * 0.5, (after - a.hips) * 0.5);
        let (k2, k3) = (k * k, k * k * k);
        let hips = a.hips * (2.0 * k3 - 3.0 * k2 + 1.0) + m0 * (k3 - 2.0 * k2 + k) + b.hips * (3.0 * k2 - 2.0 * k3) + m1 * (k3 - k2);
        // One after the other: hands before feet, and what holds on stays where it is.
        let reach = |from: Vec3, to: Vec3, start: f32, end: f32, lift: f32| {
            let k = ease((k - start) / (end - start));
            from.lerp(to, k) + Vec3::Y * (k * PI).sin() * (from.distance(to) * lift).min(0.2)
        };
        // (The foot with the furthest to go sets off first; the other one carries.)
        let first = usize::from(a.feet[1].distance(b.feet[1]) > a.feet[0].distance(b.feet[0]));
        let feet = [0, 1].map(|i| if i == first { reach(a.feet[i], b.feet[i], 0.0, 0.8, 0.35) } else { reach(a.feet[i], b.feet[i], 0.2, 1.0, 0.35) });
        let hands = [reach(a.hands[0], b.hands[0], 0.0, 0.7, 0.2), reach(a.hands[1], b.hands[1], 0.15, 0.85, 0.2)];
        let round = (b.yaw - a.yaw + PI).rem_euclid(TAU) - PI;
        Hold { secs: 0.0, step: i, hips, yaw: a.yaw + round * ease(k), lean: a.lean + (b.lean - a.lean) * ease(k), feet, hands, splay: a.splay + (b.splay - a.splay) * ease(k) }
    }
}

/// Sat (or stood at the gun): about how the crew's own pose has them, to come to rest in.
fn seated(kind: Kind, seat: usize, last: Hold) -> Hold {
    let spec = &kind.spec().seats[seat];
    let facing = aircraft::facing(kind, seat);
    let yaw = facing.to_euler(EulerRot::YXZ).0;
    let sat = |x: f32, y: f32, z: f32| spec.at + facing * v(x, y, z);
    if sits(kind, seat) {
        let under = sole(kind, seat).unwrap_or(-0.05);
        Hold { step: 0, secs: 0.26, hips: sat(SAT.x, SAT.y, SAT.z), yaw, lean: 0.05, feet: [sat(-0.14, under, -0.46), sat(0.14, under, -0.46)], hands: [sat(-0.24, 0.72, -0.42), sat(0.24, 0.72, -0.42)], splay: 0.0 }
    } else {
        Hold { step: 0, secs: 0.26, hips: sat(0.0, TALL, 0.0), yaw, lean: 0.2, feet: [sat(-0.13, 0.0, -0.05), sat(0.13, 0.0, 0.07)], hands: last.hands, splay: 0.0 }
    }
}

/// How far over (or under) the seat's own foot their boots are when they sit in it: on the floor
/// of a cab; on the skid or in the air from a bench.
pub(crate) fn sole(kind: Kind, seat: usize) -> Option<f32> {
    match (kind, seat) {
        (Kind::Jeep, 0 | 2) => Some(0.15),
        (Kind::Scout, 0 | 1) => Some(0.04),
        _ => None,
    }
}

/// Under a roof with no room for a robot's antennae.
pub(crate) fn low(kind: Kind, seat: usize) -> bool {
    matches!((kind, seat), (Kind::Scout, 0 | 1) | (Kind::Transport, _))
}

/// Hips of somebody sitting, from their feet.
pub(crate) const SAT: Vec3 = Vec3::new(0.0, 0.44, 0.06);
pub(crate) const STOOD: Vec3 = Vec3::new(0.0, TALL, 0.0);

/// Is this seat one to sit in (or on)?
pub(crate) fn sits(kind: Kind, seat: usize) -> bool {
    matches!((kind, seat), (Kind::Jeep, 0 | 2) | (Kind::Scout, _) | (Kind::Transport, 3..=6))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Kind; 9] = [Kind::Jeep, Kind::Tank, Kind::Carrier, Kind::Nest, Kind::FieldGun, Kind::Scout, Kind::Gunship, Kind::Transport, Kind::Jet];

    fn every(look: impl FnMut(Kind, usize, bool, &Boarding)) {
        turned(0.7, look);
    }

    /// The same with the turret turned this far.
    fn turned(ring: f32, mut look: impl FnMut(Kind, usize, bool, &Boarding)) {
        for kind in ALL {
            for seat in 0..kind.spec().seats.len() {
                for into in [true, false] {
                    for feet in [v(-kind.spec().half.x - 0.9, 0.0, 0.4), v(kind.spec().half.x + 0.9, 0.0, -0.6), v(0.3, 0.0, kind.spec().half.z + 1.0)] {
                        look(kind, seat, kind.spec().seats[seat].shut, &Boarding::new(1, kind, seat, ring, feet, into));
                    }
                }
                for to in (0..kind.spec().seats.len()).filter(|to| *to != seat) {
                    if let Some(b) = Boarding::shift(1, kind, seat, to, ring) {
                        look(kind, to, kind.spec().seats[to].shut, &b);
                    }
                }
            }
        }
    }

    /// Quick enough to watch, and never a jump: not the hips, not a hand, not a foot.
    #[test]
    fn everyone_climbs_in_smoothly() {
        every(|kind, seat, shut, b| {
            assert!(b.secs(shut) < 3.4, "{kind:?} {seat}: {:.1} s", b.secs(shut));
            let mut b = b.clone();
            let mut last: Option<[Vec3; 5]> = None;
            while b.t < b.secs(shut) {
                let now = match b.stage(shut) {
                    Stage::Climb(h, _) => Some([h.hips, h.feet[0], h.feet[1], h.hands[0], h.hands[1]]),
                    _ => None,
                };
                if let (Some(a), Some(c)) = (last, now) {
                    for i in 0..5 {
                        assert!(a[i].distance(c[i]) < 20.0 / 120.0, "{kind:?} {seat} into {}: part {i} jumps {:.2} m at {:.2} s ({:?})", b.into, a[i].distance(c[i]), b.t, b.way.iter().map(|h| h.feet).collect::<Vec<_>>());
                    }
                }
                last = now;
                b.t += 1.0 / 120.0;
            }
        });
    }

    /// Legs and arms are never asked to stretch much further than they go.
    #[test]
    fn holds_are_within_reach() {
        every(|kind, seat, shut, b| {
            let mut b = b.clone();
            while b.t < b.secs(shut) {
                if let Stage::Climb(h, _) = b.stage(shut) {
                    for i in 0..2 {
                        let leg = h.hips.distance(h.feet[i]);
                        let arm = (h.hips + Vec3::Y * 0.5).distance(h.hands[i]);
                        assert!(leg < 1.12 && arm < 1.32, "{kind:?} {seat} at {:.2}: leg {i} {leg:.2}, arm {arm:.2} ({h:?})", b.t);
                    }
                }
                b.t += 0.03;
            }
        });
    }

    /// Whoever turns back halfway does so from where they are.
    #[test]
    fn they_can_change_their_mind() {
        every(|kind, seat, shut, b| {
            if b.shift {
                return;
            }
            let at = |b: &Boarding, feet: Vec3| match b.stage(shut) {
                Stage::Walk(p, _) => p + Vec3::Y * TALL,
                Stage::Climb(h, _) => h.hips,
                Stage::Off(p, left) => feet.lerp(p, left) + Vec3::Y * TALL,
            };
            let feet = v(-kind.spec().half.x - 1.2, 0.0, 0.3);
            for part in [0.1, 0.35, 0.6, 0.8, 0.97] {
                let mut b = b.clone();
                b.t = b.secs(shut) * part;
                let was = at(&b, feet);
                let Some(b) = b.back(shut, feet) else { continue };
                let now = at(&b, feet);
                assert!(was.distance(now) < 0.06, "{kind:?} {seat} at {part}, now into {}: {was} to {now}", b.into);
                assert!(b.t <= b.secs(shut) && b.secs(shut) < 4.2, "{kind:?} {seat} at {part}: {} of {}", b.t, b.secs(shut));
            }
        });
    }

    /// How deep the body of somebody holding on like this is in what: (how deep, which part of
    /// them, where).
    fn sunk(h: &Hold, solids: &[machines::Solid], holes: &[(Vec3, Vec3)]) -> (f32, usize, Vec3, Vec3) {
        let frame = Quat::from_rotation_y(h.yaw);
        let chest = frame * Quat::from_rotation_x(-h.lean);
        let base = h.hips + Vec3::Y * 0.06;
        let mut body = vec![(h.hips, 0.13), (base + chest * v(0.0, 0.26, 0.0), 0.17), (base + chest * v(-0.17, 0.3, 0.0), 0.1), (base + chest * v(0.17, 0.3, 0.0), 0.1), (base + chest * v(0.0, 0.74, 0.0), 0.16)];
        for side in 0..2 {
            let joint = h.hips + frame * v(if side == 0 { -0.12 } else { 0.12 }, -0.02, 0.0);
            let ankle = h.feet[side] + Vec3::Y * 0.08;
            let knee = crate::avatar::knee(joint, ankle, frame, if side == 0 { h.splay } else { -h.splay });
            body.extend([(joint.lerp(knee, 0.6), 0.06), (knee, 0.06), (knee.lerp(ankle, 0.5), 0.05)]);
        }
        let mut worst = (f32::MIN, 0, Vec3::ZERO, Vec3::ZERO);
        // Whoever is in the opening already may be anywhere inside.
        let through = |p: Vec3, by: f32| holes.iter().any(|(lo, hi)| (p + by).cmpge(*lo).all() && (p - by).cmple(*hi).all());
        let within = through(h.hips, 0.0);
        for (i, (at, round)) in body.into_iter().enumerate() {
            for solid in solids {
                let deep = solid.depth(at) + round;
                if deep > worst.0 && !through(at, 0.0) && !(within && deep > round * 2.0) {
                    worst = (deep, i, at, solid.middle);
                }
            }
        }
        worst
    }

    /// Nobody climbs through the armour: arms and legs go round it, heads stay out of it.
    #[test]
    fn nobody_clips_into_it() {
        const BODY: [&str; 11] = ["hips", "chest", "left ribs", "right ribs", "head", "left thigh", "left knee", "left shin", "right thigh", "right knee", "right shin"];
        let solid: Vec<Vec<machines::Solid>> = ALL.iter().map(|k| machines::solids(*k)).collect();
        let mut bad = Vec::new();
        turned(0.0, |kind, seat, shut, b| {
            let solids = &solid[ALL.iter().position(|k| *k == kind).expect("known")];
            // The way in: round the hatch, down to the bottom; or the doorway.
            let hole = |x: f32, z: f32, wide: f32, rim: f32| (v(x - wide, 0.4, z - wide), v(x + wide, rim + 0.4, z + wide));
            let holes = |seat: usize| -> Vec<(Vec3, Vec3)> { match (kind, seat) {
                (Kind::Tank, 0) => vec![hole(-0.45, 0.35, 0.42, 2.44)],
                (Kind::Tank, _) => vec![hole(0.38, 0.79, 0.42, 2.57)],
                (Kind::Carrier, 0) => vec![hole(-0.58, -0.98, 0.42, 2.04), hole(0.58, -0.98, 0.42, 2.04)],
                (Kind::Carrier, 1) => vec![hole(0.16, 0.2, 0.42, 2.72)],
                (Kind::Gunship, 0) => vec![(v(-0.46, 0.72, -0.95), v(0.46, 3.0, 0.5))],
                (Kind::Gunship, _) => vec![(v(-0.46, 0.76, -2.0), v(0.46, 3.0, -0.95))],
                (Kind::Jet, _) => vec![(v(-0.42, 0.8, -3.3), v(0.42, 3.0, -2.0))],
                (Kind::Carrier, _) => vec![(v(-0.75, 0.6, 1.4), v(0.75, 1.72, 3.2))],
                (Kind::Transport, 0 | 7) => vec![(v(-1.5, 0.72, -2.9), v(1.5, 2.4, -1.9))],
                _ => Vec::new(),
            } };
            let holes: Vec<(Vec3, Vec3)> = [seat].into_iter().chain(b.hatches).flat_map(holes).collect();
            let mut b = b.clone();
            let mut worst: HashMap<(usize, usize), (f32, f32, Vec3, Vec3)> = default();
            while b.t < b.secs(shut) {
                if let Stage::Climb(h, _) = b.stage(shut) {
                    // Boots stay on the floor of a cockpit, not out through the belly.
                    if matches!(kind, Kind::Gunship | Kind::Jet) && let Some((lo, _)) = holes.iter().find(|(lo, hi)| h.hips.cmpge(*lo).all() && h.hips.cmple(*hi).all()) {
                        for f in h.feet.iter().filter(|f| f.x.abs() < 0.45 && f.y < lo.y - 0.001) {
                            bad.push(format!("{kind:?} {seat}: a boot under the floor at {f:.2}"));
                        }
                    }
                    let (deep, part, at, what) = sunk(&h, solids, &holes);
                    let slot = worst.entry((h.step, part)).or_insert((f32::MIN, 0.0, at, what));
                    if deep > slot.0 {
                        *slot = (deep, b.t - b.walking, at, what);
                    }
                }
                b.t += 1.0 / 60.0;
            }
            for ((step, part), (deep, t, at, what)) in worst {
                if deep > 0.14 {
                    bad.push(format!("{kind:?} {seat} {} step {step} {:.2}s: {} {deep:.2} m into {what:.2} at {at:.2}", if b.shift { "over" } else if b.into { "in" } else { "out" }, t, BODY[part]));
                }
            }
        });
        bad.sort();
        bad.dedup();
        assert!(bad.is_empty(), "\n{}", bad.join("\n"));
    }

    /// Another seat, or out, before they have reached the first: on from just where they are.
    #[test]
    fn they_can_move_on_from_halfway() {
        for kind in ALL {
            let seats = 0..kind.spec().seats.len();
            for (a, b) in seats.clone().flat_map(|a| seats.clone().map(move |b| (a, b))).filter(|(a, b)| a != b) {
                let Some(one) = Boarding::shift(1, kind, a, b, 0.0) else { continue };
                for part in [0.1, 0.4, 0.75, 0.95] {
                    let mut one = one.clone();
                    one.t = one.climbing * part;
                    let was = one.at(one.t).hips;
                    for c in seats.clone().filter(|c| *c != b) {
                        let Some(next) = Boarding::shift(1, kind, b, c, 0.0) else { continue };
                        let Stage::Climb(now, _) = next.from_midway(&one).stage(false) else { panic!("not climbing") };
                        assert!(now.hips.distance(was) < 0.25, "{kind:?} {a} to {b} at {part}, on to {c}: {was} to {}", now.hips);
                    }
                    let mut out = Boarding::new(1, kind, b, 0.0, v(-3.0, 0.0, 0.0), false).from_midway(&one);
                    out.t = out.wait(kind.spec().seats[b].shut);
                    let Stage::Climb(now, _) = out.stage(kind.spec().seats[b].shut) else { panic!("not climbing") };
                    assert!(now.hips.distance(was) < 0.05, "{kind:?} {a} to {b} at {part}, out: {was} to {}", now.hips);
                }
            }
        }
    }

    /// Nobody walks through the vehicle to get to its other side.
    #[test]
    fn they_walk_round_it() {
        let half = Kind::Tank.spec().half;
        let path = around(half, v(-2.4, 0.0, 0.0), v(2.4, 0.0, 0.5));
        assert!(path.len() == 4, "{path:?}");
        assert!(around(half, v(-2.4, 0.0, 1.0), v(-2.1, 0.0, 0.0)).len() == 2);
    }
}
