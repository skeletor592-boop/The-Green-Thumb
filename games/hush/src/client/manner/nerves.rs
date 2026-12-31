//! What a body does without being asked: it drifts, it breathes harder for having run, it is
//! thrown about by its own weight, it favours what has been hurt, and it scratches.

use super::*;

/// Never the same twice, and never sudden: about -1..1.
fn drift(now: f32, k: f32) -> f32 {
    ((now * 0.83 + k * 2.1).sin() + (now * 1.37 + k * 4.7).sin() * 0.6 + (now * 2.71 + k * 1.3).sin() * 0.3) * 0.55
}

/// Something it does while it has nothing better to do.
#[derive(Default)]
pub struct Tic {
    which: u32,
    from: f32,
    long: f32,
    next: f32,
    side: f32,
}

pub fn live(p: &mut Pose, foe: &Foe, m: &mut Mind, doll: &mut Puppet, s: &Seen, now: f32, pace: f32, run: f32) {
    let body = foe.kind.facts().body;
    let upright = matches!(body, Body::Man | Body::Robe | Body::Hole | Body::Child);
    let seed = foe.id as f32 * 1.37;
    let own = |k: i32| hash3(foe.id as i32, k, 61) * 2.0 - 1.0;
    let busy = matches!(foe.state, State::Wind { .. } | State::Reel { .. } | State::Rise { .. } | State::Dead { .. });
    let heavy = foe.weight().max(0.5).sqrt();

    // Out of breath: quickly, and it takes a while to get it back.
    let working = if busy { 1.0 } else { run };
    m.tired += (working - m.tired) * (1.0 - (-s.dt * if working > m.tired { 0.9 } else { 0.22 }).exp());
    m.breath += s.dt * (1.5 + m.tired * 4.2);
    let air = (m.breath + seed).sin();
    let deep = 0.02 + m.tired * 0.055;
    p.add(CHEST, air * deep, 0.0, 0.0);
    p.add(WAIST, -air * deep * 0.5, 0.0, 0.0);
    p.add(HEAD, -air * deep * 0.6, 0.0, 0.0);
    p.turn[JAW].x -= m.tired * (0.10 + air.max(0.0) * 0.14);
    if upright {
        p.turn[ARM[0]].z -= air * deep * 0.7;
        p.turn[ARM[1]].z += air * deep * 0.7;
    }

    // Nothing alive holds quite still, and what is farther out wanders more.
    let calm = if busy { 0.35 } else { 1.0 };
    for (j, much) in [(HIPS, 0.022), (WAIST, 0.030), (CHEST, 0.035), (NECK, 0.05), (HEAD, 0.06), (6, 0.05), (7, 0.08), (8, 0.13), (9, 0.05), (10, 0.08), (11, 0.13), (TAIL, 0.10), (TAIL2, 0.18)] {
        let k = seed + j as f32;
        let much = much * calm;
        p.add(j, drift(now, k) * much, drift(now * 0.9, k + 9.0) * much, drift(now * 0.8, k + 17.0) * much * 0.8);
    }

    // No two were put together alike.
    if upright {
        p.add(CHEST, own(1).min(0.3) * 0.10, own(2) * 0.10, own(3) * 0.09);
        p.add(HIPS, 0.0, -own(2) * 0.07, -own(3) * 0.05);
        p.add(NECK, own(4) * 0.06, 0.0, own(5) * 0.12);
        for (i, side) in [(0, -1.0f32), (1, 1.0)] {
            p.turn[LEG[i]].y += side * (0.10 + own(6 + i as i32) * 0.16);
            p.turn[ARM[i]].x += own(8 + i as i32) * 0.10;
            p.turn[ARM[i] + 1].x += own(10 + i as i32).max(0.0) * 0.22;
        }
    } else {
        p.add(HEAD, own(4) * 0.05, 0.0, own(5) * 0.14);
    }

    // Its own weight throws it about: into a turn, on starting, and on stopping.
    let gain = ((m.speed - m.was) / s.dt.max(1e-3)).clamp(-14.0, 14.0);
    m.was = m.speed;
    m.gain += (gain - m.gain) * (1.0 - (-7.0 * s.dt).exp());
    let (spin, gain) = (m.spin, m.gain);
    p.tip.y += (spin * m.speed * 0.011).clamp(-0.20, 0.20);
    p.tip.x -= (gain * 0.012).clamp(-0.12, 0.10);
    p.add(CHEST, 0.0, -spin * 0.035, 0.0);
    p.add(HEAD, 0.0, spin * 0.05, spin * 0.012);
    if upright {
        // Arms are the last to hear of it.
        let fling = (spin.abs() * 0.05).min(0.35);
        p.turn[ARM[0]].z -= fling;
        p.turn[ARM[1]].z += fling;
        for a in ARM {
            p.turn[a].x -= (gain * 0.035).clamp(-0.35, 0.35);
        }
    }
    p.add(TAIL, 0.0, -spin * 0.09, 0.0);
    p.add(TAIL2, 0.0, -spin * 0.13, 0.0);

    // Every footfall goes up through the rest of it.
    let step = (m.phase / PI).floor();
    if step != m.step && pace > 0.25 && !matches!(body, Body::Moth | Body::Wisp) {
        let side = if step.rem_euclid(2.0) < 1.0 { 1.0 } else { -1.0 };
        let k = (0.5 + run * 0.8) * heavy.min(2.2);
        doll.kick(HEAD, Vec3::new(-1.5, 0.0, side * 0.9) * k);
        doll.kick(CHEST, Vec3::new(-0.6, 0.0, -side * 0.5) * k);
        doll.kick(JAW, Vec3::new(-1.6, 0.0, 0.0) * k);
        for a in ARM.into_iter().filter(|_| upright) {
            doll.kick(a + 1, Vec3::new(-1.0, 0.0, 0.0) * k);
            doll.kick(a + 2, Vec3::new(-2.2, 0.0, side) * k);
        }
        doll.kick(TAIL, Vec3::new(1.2, side, 0.0) * k);
    }
    m.step = step;

    // Badly hurt, and it shows.
    let hurt = smooth((0.5 - foe.life / foe.max.max(1.0)) / 0.38);
    if hurt > 0.0 && !busy {
        let hurt = hurt * if foe.kind.is_lord() { 0.6 } else { 1.0 };
        let bad = usize::from(own(20) > 0.0);
        let limp = (m.phase + bad as f32 * PI).sin().max(0.0) * pace;
        if upright {
            let side = if bad == 0 { -1.0 } else { 1.0 };
            p.add(WAIST, -0.20 * hurt, 0.0, side * 0.12 * hurt);
            p.add(CHEST, -0.12 * hurt, side * 0.12 * hurt, side * 0.10 * hurt + limp * side * 0.10 * hurt);
            // A hand to where it went in; the other still means it.
            if gait(foe.kind) != Gait::Creep {
                let k = hurt * 0.85;
                for (j, to) in [(ARM[0], Vec3::new(0.18, -0.95, -0.04)), (ARM[0] + 1, Vec3::new(1.25 + air * 0.06, 0.0, 0.0)), (ARM[0] + 2, Vec3::new(0.25, 0.0, 0.0))] {
                    p.turn[j] = p.turn[j].lerp(to, k);
                }
            }
            p.turn[LEG[bad] + 1].x *= 1.0 - 0.35 * hurt * pace;
            p.turn[LEG[bad]].z += side * 0.08 * hurt;
        } else if matches!(body, Body::Beast | Body::Stag) {
            // One foot that it will not put down.
            p.turn[ARM[bad]].x += 0.35 * hurt;
            p.turn[ARM[bad] + 1].x -= 0.75 * hurt;
            p.add(NECK, -0.22 * hurt, 0.0, 0.0);
            p.add(CHEST, 0.0, 0.0, limp * 0.12 * hurt);
            p.add(TAIL, -0.45 * hurt, 0.0, 0.0);
        } else if matches!(body, Body::Moth | Body::Wisp) {
            p.tip.y += drift(now * 2.3, seed) * 0.28 * hurt;
            p.shift.y -= 0.14 * hurt * (1.0 + drift(now * 2.9, seed + 3.0));
        } else if body == Body::Crab {
            p.tip.y += (if bad == 0 { 0.13 } else { -0.13 }) * hurt;
            p.turn[LEG[bad] + 1].z *= 0.3;
        }
    }

    if busy || matches!(foe.state, State::Rest { .. } | State::Flinch { .. }) {
        m.tic.long = 0.0;
        return;
    }
    tic(p, foe, m, s, body, upright, pace);
}

fn tic(p: &mut Pose, foe: &Foe, m: &mut Mind, s: &Seen, body: Body, upright: bool, pace: f32) {
    let roll = |k: i32| hash3((s.now * 20.0) as i32, foe.id as i32, k);
    if s.now > m.tic.next {
        let awake = foe.awake();
        let which = if !upright { (roll(91) * 4.0) as u32 } else if awake { [1, 4, 8, 9][(roll(91) * 4.0) as usize % 4] } else { (roll(91) * 8.0) as u32 };
        let long = 0.9 + roll(92) * 0.9 + if which == 2 || which == 5 { 0.8 } else { 0.0 };
        let wait = if m.tic.next == 0.0 { roll(93) * 4.0 } else { long + if awake { 1.6 } else { 2.2 } + roll(93) * 5.0 };
        m.tic = Tic { which, from: s.now, long: if m.tic.next == 0.0 { 0.0 } else { long }, next: s.now + wait, side: if roll(94) > 0.5 { 1.0 } else { -1.0 } };
    }
    let t = s.now - m.tic.from;
    let (long, side) = (m.tic.long, m.tic.side);
    if t >= long {
        return;
    }
    let k = smooth(t / 0.28) * smooth((long - t) / 0.35);
    let far = t / long;
    let shake = |fast: f32, late: f32| (t * fast - late).sin() * k;
    // Moves a joint towards something, by as much as this is under way.
    let go = |p: &mut Pose, j: usize, x: f32, y: f32, z: f32, much: f32| p.turn[j] = p.turn[j].lerp(Vec3::new(x, y, z), k * much);
    if upright {
        let a = ARM[usize::from(side > 0.0)];
        match m.tic.which {
            // Was that behind it?
            0 => {
                p.add(CHEST, 0.0, side * 0.35 * k, 0.0);
                p.add(NECK, 0.0, side * 0.45 * k, 0.0);
                p.add(HEAD, 0.05 * k, side * (0.55 + (far * 9.0).sin() * 0.12) * k, 0.0);
            }
            // Its neck, one way and then the other, until it goes.
            1 => {
                let over = side * (far * PI * 2.0).sin();
                p.add(NECK, 0.06 * k, 0.0, over * 0.45 * k);
                p.add(HEAD, 0.0, over * 0.20 * k, over * 0.50 * k);
                p.add(CHEST, 0.0, 0.0, -over * 0.14 * k);
            }
            // There is something in its hair.
            2 => {
                go(p, a, 1.75, 0.0, side * 0.45, 1.0);
                go(p, a + 1, 2.25, 0.0, 0.0, 1.0);
                p.turn[a + 1].x += shake(26.0, 0.0) * 0.14;
                p.turn[a + 2].x = 0.5 * k + shake(26.0, 0.9) * 0.45;
                p.add(HEAD, -0.10 * k, side * 0.25 * k, side * 0.34 * k + shake(26.0, 0.4) * 0.04);
            }
            // It has the smell of something.
            3 => {
                p.add(NECK, 0.22 * k, side * 0.2 * (far * 5.0).sin() * k, 0.0);
                p.add(HEAD, (0.26 + (t * 17.0).sin().max(0.0) * 0.10) * k, side * 0.35 * (far * 5.0 - 0.5).sin() * k, 0.0);
                p.add(CHEST, 0.12 * k, 0.0, 0.0);
            }
            // A shudder, from the feet up.
            4 => {
                let die = 1.0 - far;
                for (n, j) in [HIPS, WAIST, CHEST, NECK, HEAD].into_iter().enumerate() {
                    p.add(j, 0.0, shake(34.0, n as f32 * 0.9) * 0.09 * die, shake(31.0, n as f32 * 0.9) * 0.07 * die);
                }
                for b in ARM {
                    p.turn[b].z += shake(33.0, b as f32) * 0.10 * die;
                    p.turn[b + 2].x += shake(37.0, b as f32) * 0.35 * die;
                }
            }
            // Its own hand. It does not seem to know it.
            5 => {
                go(p, a, 0.75, -side * 0.35, 0.0, 1.0);
                go(p, a + 1, 1.65, 0.0, 0.0, 1.0);
                p.turn[a + 2] = p.turn[a + 2].lerp(Vec3::new(0.2 + (t * 3.1).sin() * 0.35, side * (t * 1.9).sin() * 0.9, 0.0), k);
                p.add(NECK, -0.22 * k, side * 0.14 * k, 0.0);
                p.add(HEAD, -0.32 * k, side * 0.22 * k, side * (t * 1.9 - 0.6).sin() * 0.2 * k);
            }
            // Something is on its way up.
            6 => {
                let heave = (t * 6.5).sin().max(0.0).powi(2) * k;
                p.add(WAIST, -0.32 * k - heave * 0.16, 0.0, 0.0);
                p.add(CHEST, -0.24 * k - heave * 0.20, 0.0, 0.0);
                p.add(HEAD, -0.18 * k + heave * 0.35, 0.0, 0.0);
                p.turn[JAW].x -= 0.25 * k + heave * 0.55;
                for (i, b) in ARM.into_iter().enumerate() {
                    go(p, b, 0.35, if i == 0 { -0.9 } else { 0.9 }, 0.0, 0.8);
                    go(p, b + 1, 1.2, 0.0, 0.0, 0.8);
                }
            }
            // It stretches, and all of it can be heard.
            7 => {
                p.add(WAIST, 0.18 * k, 0.0, 0.0);
                p.add(CHEST, 0.30 * k, 0.0, side * 0.10 * k);
                p.add(HEAD, 0.35 * k, 0.0, 0.0);
                p.turn[JAW].x -= 0.6 * k;
                for (i, b) in ARM.into_iter().enumerate() {
                    let m = if i == 0 { -1.0 } else { 1.0 };
                    go(p, b, -0.45, 0.0, m * 0.75, 1.0);
                    go(p, b + 1, 0.25, 0.0, 0.0, 1.0);
                    go(p, b + 2, -0.5, 0.0, 0.0, 1.0);
                }
            }
            // At you, with its whole face.
            8 => {
                let rage = shake(41.0, 0.0);
                p.add(WAIST, -0.14 * k, 0.0, 0.0);
                p.add(CHEST, -0.10 * k, rage * 0.04, 0.0);
                p.add(HEAD, 0.16 * k, rage * 0.07, rage * 0.05);
                p.turn[JAW].x -= 0.8 * k;
                if pace < 0.6 {
                    for (i, b) in ARM.into_iter().enumerate() {
                        let m = if i == 0 { -1.0 } else { 1.0 };
                        go(p, b, 0.35, 0.0, m * 0.70, 0.8);
                        go(p, b + 1, 0.80, 0.0, 0.0, 0.8);
                        go(p, b + 2, -0.45 + rage * 0.15, 0.0, 0.0, 0.8);
                    }
                }
            }
            // Thinking which way to come.
            _ => {
                let over = side * (far * PI * 2.0).sin() * k;
                p.add(HIPS, 0.0, 0.0, over * 0.10);
                p.add(WAIST, -0.08 * k, 0.0, -over * 0.16);
                p.add(CHEST, 0.0, over * 0.14, -over * 0.06);
                p.add(HEAD, 0.0, 0.0, over * 0.18);
                p.shift.x += over * 0.10;
            }
        }
        return;
    }
    match (body, m.tic.which) {
        (Body::Beast | Body::Stag, 0) => {
            // As a dog does, coming out of water. The head goes first and the tail last.
            for (n, j) in [HEAD, NECK, CHEST, WAIST, HIPS, TAIL, TAIL2].into_iter().enumerate() {
                p.add(j, 0.0, 0.0, shake(30.0, n as f32 * 0.75) * if n < 2 { 0.42 } else { 0.20 });
            }
        }
        (Body::Beast | Body::Stag, 1) => {
            // Along the floor, where you have been.
            p.add(NECK, -0.62 * k, side * (t * 2.6).sin() * 0.35 * k, 0.0);
            p.add(HEAD, (0.20 + (t * 19.0).sin().max(0.0) * 0.09) * k, side * (t * 2.6 - 0.5).sin() * 0.25 * k, 0.0);
        }
        (Body::Beast | Body::Stag, 2) => {
            // It lifts its head and says so.
            p.add(NECK, 0.62 * k, 0.0, 0.0);
            p.add(HEAD, 0.45 * k, shake(9.0, 0.0) * 0.05, 0.0);
            p.turn[JAW].x -= (0.55 + (t * 23.0).sin() * 0.06) * k;
            p.add(CHEST, 0.12 * k, 0.0, 0.0);
        }
        (Body::Beast | Body::Stag, _) => {
            // Ground that has done nothing to it.
            let a = ARM[usize::from(side > 0.0)];
            let paw = (t * 7.5).sin() * k * (1.0 - pace);
            p.turn[a].x += 0.35 * k * (1.0 - pace) + paw * 0.45;
            p.turn[a + 1].x -= (0.45 + paw.min(0.0).abs() * 0.5) * k * (1.0 - pace);
            p.add(NECK, -0.28 * k, 0.0, 0.0);
            p.add(CHEST, 0.0, 0.0, side * 0.08 * k);
        }
        (Body::Moth | Body::Wisp, n) => {
            // It falls a little, and thinks better of it.
            let dip = (far * PI).sin() * k;
            p.shift.y -= if n < 2 { 0.26 } else { -0.18 } * dip;
            p.tip.y += side * (far * PI * 2.0).sin() * 0.55 * k;
            p.add(HIPS, 0.25 * dip, side * dip * 0.5, 0.0);
            p.add(TAIL, 0.4 * dip, 0.0, 0.0);
            p.add(TAIL2, 0.5 * dip, side * dip * 0.5, 0.0);
        }
        (Body::Crab, 0 | 1) => {
            // One claw and then the other, to see that they still shut.
            for (i, m) in [(0, -1.0f32), (1, 1.0)] {
                let snap = (t * 15.0 + i as f32 * PI).sin().max(0.0) * k;
                p.turn[ARM[i]] += Vec3::new(0.35 * k, m * -0.25 * k, 0.0);
                p.turn[ARM[i] + 2].x += snap * 0.55;
            }
            p.tip.x += 0.14 * k;
        }
        (Body::Crab, _) => {
            // It cleans its mouth.
            for (i, m) in [(0, -1.0f32), (1, 1.0)] {
                p.turn[ARM[i]] += Vec3::new(-0.15 * k, m * (-0.55 + (t * 11.0 + i as f32 * 2.0).sin() * 0.18) * k, 0.0);
                p.turn[ARM[i] + 1].x += (0.5 + (t * 11.0).sin() * 0.15) * k;
            }
        }
        (Body::Chest, _) if !foe.hidden => {
            p.add(HEAD, 0.25 * k + shake(18.0, 0.0) * 0.14, 0.0, 0.0);
            p.add(TAIL, 0.3 * k, side * (far * PI * 2.0).sin() * 0.8 * k, 0.0);
            p.add(TAIL2, 0.2 * k, side * (far * PI * 2.0 - 0.8).sin() * 0.9 * k, 0.0);
        }
        _ => {}
    }
}
