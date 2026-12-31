//! Hands, feet and things: footsteps on what is underfoot, a gun being worked, bullets landing,
//! doors, glass and iron.

use super::kit::{Mode, Tape, band, high, low};

/// What is underfoot.
#[derive(Clone, Copy, PartialEq)]
pub enum Floor {
    Earth,
    Stone,
    Wood,
    Metal,
    Water,
}

/// A step: the heel comes down, the foot rolls, the toe pushes off, and no two alike.
pub fn step(t: &mut Tape, floor: Floor, take: u32) {
    let roll = t.rng.range(0.055, 0.085);
    let toe = t.rng.range(0.35, 0.65);
    let lean = 1.0 + 0.12 * ((take * 3 % 5) as f32 / 4.0 - 0.5);
    for (at, part) in [(0.0, 1.0), (roll, toe)] {
        match floor {
            Floor::Earth => {
                // Grass and soil give: a soft pat, then blades and crumbs.
                t.burst(at, 0.004, 0.016, &[band(210.0 * lean, 0.8)], 0.8 * part);
                t.burst(at + 0.002, 0.008, 0.024, &[band(900.0 * lean, 0.6)], 0.24 * part);
                t.grains(at, 0.08, 16, (1200.0, 5200.0), 0.13 * part);
            }
            Floor::Stone => {
                // A hard sole on something that does not give, and a little grit under it.
                t.burst(at, 0.0008, 0.007, &[band(1250.0 * lean, 0.7)], 0.62 * part);
                t.burst(at, 0.002, 0.014, &[band(330.0 * lean, 0.9)], 0.75 * part);
                t.grains(at + 0.002, 0.05, 12, (2400.0, 8000.0), 0.17 * part);
            }
            Floor::Wood => {
                // Boards over nothing: it knocks, and the floor answers.
                t.burst(at, 0.0012, 0.008, &[band(700.0 * lean, 0.8)], 0.5 * part);
                t.ring(at, &[(118.0 * lean, 0.034, 0.75), (207.0 * lean, 0.028, 0.6), (388.0 * lean, 0.018, 0.35), (640.0, 0.01, 0.2)], 1500.0, part);
                t.grains(at, 0.03, 4, (1800.0, 5000.0), 0.12 * part);
            }
            Floor::Metal => {
                // Plate and grating: a dull boom with a shiver in it.
                t.burst(at, 0.0006, 0.006, &[band(1700.0 * lean, 0.7)], 0.5 * part);
                t.ring(at, &[(168.0 * lean, 0.07, 0.6), (412.0 * lean, 0.09, 0.45), (933.0 * lean, 0.06, 0.3), (1710.0, 0.045, 0.2), (2930.0, 0.03, 0.12)], 2600.0, part);
            }
            Floor::Water => {
                t.burst(at, 0.005, 0.03, &[band(560.0 * lean, 0.6)], 0.7 * part);
                t.swish(at + 0.01, 0.2, (1400.0, 3600.0), 0.7, 0.2, 0.45 * part);
                drips(t, at + 0.04, 0.22, 7, 0.24 * part);
            }
        }
    }
    // The scuff as it leaves.
    let (hz, level) = match floor {
        Floor::Earth => (2100.0, 0.1),
        Floor::Stone => (3300.0, 0.13),
        Floor::Wood => (1700.0, 0.08),
        Floor::Metal => (2600.0, 0.07),
        Floor::Water => (2400.0, 0.12),
    };
    t.swish(roll + 0.02, 0.09, (hz, hz * 1.5), 0.8, 0.35, level);
}

/// Bubbles closing: each a tiny note going up.
fn drips(t: &mut Tape, at: f32, spread: f32, count: usize, gain: f32) {
    for _ in 0..count {
        let (when, hz, level) = (at + t.rng.range(0.0, spread), t.rng.range(700.0, 2200.0), t.rng.range(0.3, 1.0) * gain);
        t.add(when, 0.03, |x| (x * std::f32::consts::TAU * hz * (1.0 + x * 9.0)).sin() * (-x / 0.007).exp() * (x * 1500.0).min(1.0) * level);
    }
}

/// Under a sprint: the weight, and everything strapped on bouncing.
pub fn kit_bounce(t: &mut Tape) {
    t.thud(0.0, 105.0, 0.026, 0.75);
    t.swish(0.01, 0.13, (900.0, 2100.0), 0.6, 0.3, 0.32);
    for k in 0..3 {
        let at = 0.015 + k as f32 * 0.024 + t.rng.range(0.0, 0.014);
        t.click(at, 1.3, 0.13 - 0.03 * k as f32);
    }
}

pub fn step_soft(t: &mut Tape) {
    t.burst(0.0, 0.008, 0.018, &[band(240.0, 0.8)], 0.7);
    t.swish(0.01, 0.12, (1100.0, 1900.0), 0.6, 0.35, 0.3);
    t.grains(0.02, 0.08, 6, (1500.0, 4500.0), 0.1);
}

pub fn crawl(t: &mut Tape) {
    t.swish(0.0, 0.34, (600.0, 1300.0), 0.5, 0.45, 0.6);
    t.burst(0.05, 0.05, 0.05, &[band(260.0, 0.7)], 0.45);
    t.grains(0.04, 0.26, 26, (1400.0, 5200.0), 0.16);
    t.click(0.16, 1.5, 0.1);
}

pub fn land(t: &mut Tape) {
    for (at, k) in [(0.0, 1.0), (0.032, 0.7)] {
        t.thud(at, 92.0, 0.045, k);
        t.burst(at, 0.001, 0.012, &[band(900.0, 0.6)], 0.5 * k);
    }
    t.grains(0.01, 0.16, 22, (1300.0, 5500.0), 0.2);
    // Knees, straps and the gun against the chest.
    t.swish(0.03, 0.2, (700.0, 1500.0), 0.6, 0.25, 0.4);
    t.click(0.06, 1.4, 0.25);
    t.click(0.1, 1.1, 0.14);
}

pub fn jump(t: &mut Tape) {
    t.burst(0.0, 0.006, 0.024, &[band(330.0, 0.8)], 0.6);
    t.swish(0.01, 0.22, (800.0, 2300.0), 0.6, 0.3, 0.5);
    t.grains(0.0, 0.07, 9, (1500.0, 5000.0), 0.16);
    t.click(0.05, 1.3, 0.13);
}

pub fn cloth(t: &mut Tape) {
    let n = 2 + t.rng.below(2);
    for k in 0..n {
        let at = k as f32 * 0.07 + t.rng.range(0.0, 0.02);
        let hz = t.rng.range(900.0, 1900.0);
        t.swish(at, 0.14, (hz, hz * 1.7), 0.7, 0.35, 0.6);
    }
    t.grains(0.02, 0.16, 5, (1600.0, 4200.0), 0.1);
}

pub fn rustle(t: &mut Tape) {
    for k in 0..4 {
        let at = k as f32 * 0.1 + t.rng.range(0.0, 0.03);
        t.swish(at, 0.2, (3000.0, 5600.0), 0.5, 0.3, 0.5);
        t.grains(at, 0.16, 34, (2200.0, 9000.0), 0.24);
    }
    // A twig or two.
    for _ in 0..2 {
        let at = t.rng.range(0.03, 0.35);
        t.burst(at, 0.0003, 0.004, &[band(1500.0, 1.2)], 0.6);
    }
}

pub fn throw(t: &mut Tape) {
    t.swish(0.0, 0.26, (500.0, 1700.0), 0.7, 0.55, 0.9);
    t.swish(0.02, 0.18, (1500.0, 2700.0), 0.7, 0.3, 0.35);
}

// ---- Working a gun ------------------------------------------------------------------------

pub fn mag_out(t: &mut Tape) {
    // The catch, the magazine sliding down the well, and a hand taking it away.
    t.click(0.0, 0.9, 0.7);
    t.slide(0.02, 0.09, 1500.0, 0.6);
    t.burst(0.1, 0.002, 0.014, &[band(520.0, 1.2)], 0.5);
    t.click(0.105, 1.8, 0.45);
    t.swish(0.11, 0.12, (900.0, 1500.0), 0.7, 0.3, 0.25);
}

pub fn mag_in(t: &mut Tape) {
    // Found the well, up it goes, home with the flat of the hand.
    t.click(0.0, 1.5, 0.35);
    t.slide(0.01, 0.055, 1300.0, 0.4);
    t.click(0.07, 1.7, 1.0);
    t.thud(0.07, 170.0, 0.016, 0.8);
    t.burst(0.071, 0.0005, 0.007, &[band(820.0, 1.0)], 0.7);
    t.click(0.084, 0.8, 0.4);
}

pub fn bolt(t: &mut Tape) {
    // Back against the spring, and let go.
    t.click(0.0, 1.1, 0.55);
    t.slide(0.008, 0.075, 1700.0, 0.75);
    t.click(0.088, 1.4, 0.8);
    t.slide(0.12, 0.035, 2300.0, 0.5);
    t.click(0.158, 1.25, 1.1);
    t.thud(0.158, 210.0, 0.012, 0.5);
    t.ring(0.16, &[(980.0, 0.05, 0.12), (1960.0, 0.04, 0.1)], 5000.0, 0.5);
}

pub fn reload(t: &mut Tape) {
    t.swish(0.0, 0.1, (900.0, 1700.0), 0.7, 0.4, 0.4);
    t.click(0.05, 1.3, 0.8);
    t.click(0.075, 0.9, 0.5);
}

pub fn shell_insert(t: &mut Tape) {
    // Brass on the gate, in against the spring, and the gate snapping to.
    t.ring(0.0, &[(2150.0, 0.02, 0.3), (4300.0, 0.014, 0.2)], 6000.0, 0.6);
    t.slide(0.005, 0.05, 1900.0, 0.45);
    t.burst(0.055, 0.0005, 0.007, &[band(760.0, 1.0)], 0.7);
    t.click(0.06, 1.15, 0.9);
}

pub fn dry_fire(t: &mut Tape) {
    t.click(0.0, 0.85, 0.9);
    t.click(0.011, 1.4, 0.35);
}

pub fn swap(t: &mut Tape) {
    t.swish(0.0, 0.17, (700.0, 1700.0), 0.6, 0.4, 0.7);
    t.click(0.05, 1.5, 0.35);
    t.swish(0.12, 0.13, (1300.0, 2200.0), 0.7, 0.35, 0.35);
    t.click(0.17, 1.2, 0.55);
    t.burst(0.172, 0.001, 0.012, &[band(520.0, 1.0)], 0.4);
}

/// A case landing: it rings, bounces quicker and quicker, and rolls.
pub fn casing(t: &mut Tape) {
    let hz = t.rng.range(2700.0, 3500.0);
    let (mut at, mut gap, mut level) = (0.0, t.rng.range(0.085, 0.13), 1.0);
    for _ in 0..5 {
        t.ring(at, &[(hz, 0.022, 0.5), (hz * 1.51, 0.017, 0.4), (hz * 2.27, 0.011, 0.3)], 9000.0, level);
        t.burst(at, 0.0001, 0.0014, &[high(4000.0)], 0.3 * level);
        at += gap;
        gap *= t.rng.range(0.5, 0.68);
        level *= 0.62;
    }
    t.grains(at, 0.1, 7, (3000.0, 6500.0), 0.06);
}

pub fn pin(t: &mut Tape) {
    t.slide(0.0, 0.05, 2600.0, 0.4);
    t.ring(0.045, &[(3350.0, 0.06, 0.35), (5480.0, 0.045, 0.3), (7900.0, 0.025, 0.15)], 9000.0, 0.8);
    // The spoon flying off.
    t.click(0.11, 0.8, 0.8);
    t.ring(0.112, &[(1880.0, 0.05, 0.3), (2950.0, 0.045, 0.3)], 6000.0, 0.5);
}

pub fn clink(t: &mut Tape) {
    t.burst(0.0, 0.0002, 0.003, &[band(2600.0, 0.6)], 0.8);
    t.ring(0.0, &[(870.0, 0.028, 0.5), (1960.0, 0.045, 0.5), (3180.0, 0.035, 0.35), (4900.0, 0.02, 0.2)], 5000.0, 0.9);
    t.thump(0.0, 320.0, 170.0, 0.012, 0.5);
    t.grains(0.004, 0.03, 5, (2500.0, 7000.0), 0.16);
}

// ---- Bullets landing ----------------------------------------------------------------------

/// A round going past: its own little thunderclap, then the air closing after it.
pub fn whizz(t: &mut Tape) {
    t.blast(0.0, 0.00022, 1.5);
    t.burst(0.0, 0.0001, 0.0026, &[high(2600.0)], 1.1);
    let hz = t.rng.range(3000.0, 4600.0);
    t.swish(0.001, 0.19, (hz, hz * 0.32), 1.6, 0.1, 0.75);
    t.burst(0.004, 0.003, 0.016, &[band(700.0, 0.7)], 0.35);
}

pub fn impact_dirt(t: &mut Tape) {
    t.thud(0.0, 190.0, 0.016, 0.9);
    t.burst(0.0, 0.0006, 0.012, &[band(1100.0, 0.5)], 0.6);
    t.grains(0.01, 0.16, 26, (1100.0, 5000.0), 0.2);
}

pub fn impact_wood(t: &mut Tape) {
    t.burst(0.0, 0.0003, 0.007, &[band(1500.0, 0.6)], 0.9);
    t.ring(0.0, &[(285.0, 0.022, 0.8), (610.0, 0.014, 0.5), (1130.0, 0.008, 0.3)], 3000.0, 1.0);
    t.grains(0.006, 0.09, 16, (1800.0, 6000.0), 0.24);
}

pub fn impact_stone(t: &mut Tape) {
    t.burst(0.0, 0.0002, 0.004, &[high(1700.0)], 1.1);
    t.burst(0.0, 0.0006, 0.013, &[band(820.0, 0.6)], 0.8);
    // Chips and dust.
    t.burst(0.004, 0.006, 0.03, &[band(3600.0, 0.5)], 0.25);
    t.grains(0.012, 0.22, 30, (2000.0, 8000.0), 0.24);
}

/// On plate, or on a robot.
pub fn impact_metal(t: &mut Tape, take: u32) {
    let hz = [860.0, 1040.0, 720.0, 1230.0][take as usize % 4];
    t.burst(0.0, 0.0001, 0.003, &[high(2200.0)], 1.0);
    t.burst(0.0, 0.0004, 0.008, &[band(620.0, 0.8)], 0.7);
    let modes: Vec<Mode> = [(1.0, 0.05, 0.5), (1.58, 0.06, 0.5), (2.24, 0.045, 0.42), (2.92, 0.035, 0.35), (4.16, 0.022, 0.26), (5.43, 0.014, 0.18)].iter().map(|&(k, tau, g)| (hz * k, tau, g)).collect();
    t.ring(0.0, &modes, 7000.0, 0.8);
    t.grains(0.004, 0.06, 9, (3500.0, 9500.0), 0.2);
}

/// A round off a wall, tumbling: the note falls and flutters.
pub fn ricochet(t: &mut Tape) {
    t.burst(0.0, 0.0001, 0.003, &[high(2500.0)], 0.7);
    let (from, to, spin) = (t.rng.range(3300.0, 4600.0), t.rng.range(900.0, 1500.0), t.rng.range(38.0, 62.0));
    let long = t.rng.range(0.4, 0.65);
    let mut phase = 0.0f32;
    t.add(0.003, long, |x| {
        let k = x / long;
        phase += (to + (from - to) * (-k * 2.6).exp()) * (1.0 + 0.012 * (x * std::f32::consts::TAU * spin).sin()) / super::SAMPLE_RATE as f32;
        let y = (phase * std::f32::consts::TAU).sin() + 0.35 * (phase * std::f32::consts::TAU * 2.02).sin();
        y * (x * 300.0).min(1.0) * (1.0 - k).powf(1.6) * (0.65 + 0.35 * (x * std::f32::consts::TAU * spin * (1.0 - 0.4 * k)).sin()) * 0.34
    });
    t.swish(0.003, long * 0.8, (from * 1.1, to * 1.4), 2.0, 0.12, 0.35);
}

pub fn hurt(t: &mut Tape) {
    // Taken on the chest plate: felt before it is heard.
    t.thud(0.0, 125.0, 0.034, 1.0);
    t.burst(0.0, 0.0004, 0.009, &[band(1500.0, 0.6)], 0.8);
    t.ring(0.001, &[(410.0, 0.035, 0.45), (905.0, 0.03, 0.35), (1630.0, 0.018, 0.2)], 2500.0, 0.8);
    t.grains(0.008, 0.05, 6, (1500.0, 5000.0), 0.2);
}

pub fn sizzle(t: &mut Tape) {
    t.burst(0.0, 0.02, 0.05, &[band(2600.0, 0.5)], 0.4);
    t.grains(0.0, 0.2, 40, (1400.0, 7500.0), 0.4);
}

pub fn hit_tick(t: &mut Tape) {
    // Small, dry, and out of the way of the gunfire: a struck key.
    t.burst(0.0, 0.0002, 0.003, &[band(4200.0, 1.0)], 0.9);
    t.ring(0.0, &[(1720.0, 0.014, 0.6), (2790.0, 0.012, 0.5), (4510.0, 0.007, 0.3)], 9000.0, 0.9);
    t.thump(0.0, 520.0, 260.0, 0.01, 0.5);
}

// ---- Things -------------------------------------------------------------------------------

pub fn hatch(t: &mut Tape) {
    t.click(0.0, 1.8, 0.6);
    // Hinges: stick and slip.
    for k in 0..9 {
        let at = 0.05 + k as f32 * 0.021 + t.rng.range(0.0, 0.006);
        t.ring(at, &[(395.0 + k as f32 * 9.0, 0.02, 0.3), (860.0, 0.014, 0.2)], 1600.0, 0.35);
    }
    t.thud(0.27, 96.0, 0.055, 1.1);
    t.click(0.27, 2.6, 1.0);
    t.ring(0.27, &[(212.0, 0.12, 0.6), (468.0, 0.1, 0.5), (905.0, 0.07, 0.35), (1520.0, 0.05, 0.22)], 2600.0, 0.9);
    t.click(0.31, 1.6, 0.5);
}

pub fn breech(t: &mut Tape) {
    t.slide(0.0, 0.15, 900.0, 0.7);
    t.thud(0.15, 130.0, 0.03, 0.8);
    t.ring(0.15, &[(640.0, 0.05, 0.4), (1490.0, 0.045, 0.35), (2600.0, 0.03, 0.2)], 3500.0, 0.8);
    t.click(0.3, 3.0, 1.2);
    t.thud(0.3, 84.0, 0.05, 1.1);
    t.ring(0.3, &[(330.0, 0.12, 0.5), (715.0, 0.1, 0.45), (1330.0, 0.07, 0.3)], 3000.0, 0.9);
    t.click(0.37, 1.8, 0.5);
}

pub fn chute(t: &mut Tape) {
    t.swish(0.0, 0.26, (900.0, 2600.0), 0.5, 0.8, 0.9);
    t.grains(0.02, 0.22, 40, (900.0, 4500.0), 0.3);
    // It cracks open, and flutters.
    t.blast(0.25, 0.003, 1.4);
    t.burst(0.25, 0.002, 0.05, &[low(1700.0), high(120.0)], 1.2);
    t.thump(0.25, 150.0, 56.0, 0.09, 1.0);
    for k in 0..7 {
        let at = 0.33 + k as f32 * 0.085 + t.rng.range(0.0, 0.02);
        t.burst(at, 0.01, 0.024, &[band(480.0, 0.6)], 0.5 * (1.0 - k as f32 * 0.12));
    }
}

pub fn door_open(t: &mut Tape) {
    t.click(0.0, 1.7, 0.8);
    // Dry hinges.
    let mut phase = 0.0f32;
    let hz = 270.0 * t.tone;
    let mut rng = t.rng.fork();
    let (mut a, mut b, mut c) = (band(640.0, 5.0), band(1390.0, 7.0), band(2350.0, 7.0));
    t.add(0.07, 0.4, |x| {
        let k = x / 0.4;
        phase += hz * (1.0 + 0.5 * k + 0.12 * (x * 31.0).sin()) * rng.range(0.7, 1.3) / super::SAMPLE_RATE as f32;
        let slip = if phase >= 1.0 { phase -= 1.0; 1.0 } else { 0.0 };
        (a.run(slip) * 5.0 + b.run(slip) * 4.0 + c.run(slip) * 2.0) * (k * std::f32::consts::PI).sin() * 0.8
    });
    t.thud(0.46, 130.0, 0.03, 0.6);
}

pub fn door_break(t: &mut Tape) {
    t.blast(0.0, 0.003, 1.5);
    t.thud(0.0, 95.0, 0.07, 1.2);
    t.burst(0.0, 0.0008, 0.03, &[band(900.0, 0.5)], 1.2);
    // Planks letting go.
    for _ in 0..11 {
        let (at, hz, level) = (t.rng.unit().powi(2) * 0.5, t.rng.range(240.0, 900.0), t.rng.range(0.35, 0.9));
        t.burst(at, 0.0003, 0.006, &[band(hz * 3.0, 0.8)], 0.7 * level);
        t.ring(at, &[(hz, 0.02, 0.6), (hz * 1.9, 0.012, 0.35)], 3000.0, level);
    }
    t.drive(1.4);
    t.grains(0.03, 0.7, 60, (1300.0, 6500.0), 0.24);
}

pub fn shatter(t: &mut Tape) {
    t.burst(0.0, 0.0002, 0.006, &[high(2400.0)], 1.2);
    t.burst(0.0, 0.0006, 0.018, &[band(1500.0, 0.7)], 0.5);
    // A pane is a great many small bells.
    for _ in 0..42 {
        let (at, hz, level) = (t.rng.unit().powi(2) * 0.85, t.rng.range(2300.0, 9800.0), t.rng.range(0.1, 0.5));
        let tau = t.rng.range(0.008, 0.04);
        t.ring(at, &[(hz, tau, 0.6), (hz * 1.47, tau * 0.6, 0.4)], 14000.0, level);
    }
    t.grains(0.02, 0.8, 60, (4000.0, 12000.0), 0.2);
}

pub fn limb_off(t: &mut Tape) {
    // Metal parting: a shriek, a snap, wires.
    let mut rng = t.rng.fork();
    let (mut a, mut b) = (band(1650.0, 7.0), band(2870.0, 9.0));
    t.add(0.0, 0.17, |x| {
        let y = rng.range(-1.0, 1.0) * (x * std::f32::consts::TAU * 95.0).sin().abs();
        (a.run(y) * 2.6 + b.run(y) * 2.4) * (x * 60.0).min(1.0) * (1.0 - x / 0.17)
    });
    t.thud(0.02, 140.0, 0.035, 0.9);
    t.click(0.05, 2.2, 1.0);
    t.ring(0.05, &[(540.0, 0.06, 0.4), (1220.0, 0.07, 0.4), (2110.0, 0.05, 0.25)], 4000.0, 0.7);
    t.grains(0.05, 0.3, 30, (2800.0, 10000.0), 0.35);
}

pub fn body_fall(t: &mut Tape) {
    for (at, k) in [(0.0, 1.0), (0.11, 0.55)] {
        t.thud(at, 88.0, 0.055, k);
        t.burst(at, 0.001, 0.016, &[band(640.0, 0.6)], 0.6 * k);
        t.ring(at, &[(236.0, 0.07, 0.45), (521.0, 0.06, 0.4), (1140.0, 0.045, 0.28), (1890.0, 0.03, 0.18)], 2400.0, 0.8 * k);
    }
    for k in 0..5 {
        let at = 0.05 + k as f32 * 0.05 + t.rng.range(0.0, 0.03);
        t.click(at, 2.0, 0.3 - 0.04 * k as f32);
    }
}

pub fn power_down(t: &mut Tape) {
    let (mut a, mut b) = (0.0f32, 0.0f32);
    let tone = t.tone;
    t.add(0.0, 0.7, |x| {
        let hz = tone * (70.0 + 620.0 * (-x * 5.0).exp()) * (1.0 + 0.02 * (x * 170.0).sin());
        a += hz / super::SAMPLE_RATE as f32;
        b += hz * 2.01 / super::SAMPLE_RATE as f32;
        ((a * std::f32::consts::TAU).sin() + 0.6 * ((b * std::f32::consts::TAU).sin() * 1.8).tanh()) * (x * 150.0).min(1.0) * (1.0 - x / 0.7).powi(2) * 0.6
    });
    t.grains(0.02, 0.45, 30, (2200.0, 9000.0), 0.35);
    t.click(0.5, 1.6, 0.3);
}

pub fn screen_off(t: &mut Tape) {
    // The tube's whine falling away, and the picture going to a point.
    let mut phase = 0.0f32;
    t.add(0.0, 0.4, |x| {
        phase += (2600.0 + 7400.0 * (-x * 5.0).exp()) / super::SAMPLE_RATE as f32;
        (phase * std::f32::consts::TAU).sin() * (1.0 - x / 0.4).powi(2) * 0.16
    });
    t.burst(0.0, 0.001, 0.02, &[band(3000.0, 0.5)], 0.3);
    t.thump(0.3, 190.0, 70.0, 0.03, 0.8);
    t.grains(0.3, 0.12, 14, (2500.0, 9000.0), 0.4);
}

pub fn smoke(t: &mut Tape) {
    t.blast(0.0, 0.0018, 1.0);
    t.burst(0.0, 0.001, 0.02, &[band(900.0, 0.7)], 0.8);
    t.burst(0.02, 0.12, 0.95, &[band(3600.0, 0.4)], 0.55);
    t.burst(0.02, 0.08, 0.7, &[band(900.0, 0.6)], 0.3);
}

pub fn scrape(t: &mut Tape) {
    let mut rng = t.rng.fork();
    let long = 0.38;
    let (mut a, mut b, mut c) = (band(720.0, 3.0), band(1840.0, 5.0), band(3300.0, 4.0));
    let mut held = 0.0f32;
    t.add(0.0, long, |x| {
        // It catches and lets go.
        if rng.chance(0.012) {
            held = rng.range(0.3, 1.0);
        }
        held *= 0.9992;
        let y = rng.range(-1.0, 1.0) * held;
        (a.run(y) * 1.6 + b.run(y) * 2.0 + c.run(y) * 1.2) * (x / long * std::f32::consts::PI).sin()
    });
    t.grains(0.05, 0.3, 12, (1200.0, 5000.0), 0.25);
}

pub fn creak(t: &mut Tape) {
    let mut rng = t.rng.fork();
    let long = 1.5;
    let base = 34.0 * t.tone;
    let (mut a, mut b, mut c) = (band(310.0, 9.0), band(742.0, 12.0), band(1290.0, 14.0));
    let mut phase = 0.0f32;
    t.add(0.0, long, |x| {
        let k = x / long;
        phase += base * (1.0 + 1.3 * (k * std::f32::consts::PI).sin() + 0.4 * (x * 7.0).sin()) * rng.range(0.6, 1.4) / super::SAMPLE_RATE as f32;
        let slip = if phase >= 1.0 { phase -= 1.0; rng.range(0.5, 1.0) } else { 0.0 };
        (a.run(slip) * 11.0 + b.run(slip) * 11.0 + c.run(slip) * 7.0) * (k * std::f32::consts::PI).sin()
    });
}

pub fn clang(t: &mut Tape) {
    let hz = t.rng.range(170.0, 260.0);
    t.thud(0.0, 110.0, 0.05, 0.7);
    let modes: Vec<Mode> = [(1.0, 0.5, 0.5), (1.71, 0.45, 0.45), (2.43, 0.4, 0.4), (3.38, 0.28, 0.35), (4.72, 0.2, 0.3), (6.1, 0.13, 0.22), (8.3, 0.08, 0.15)].iter().map(|&(k, tau, g)| (hz * k, tau, g)).collect();
    t.ring(0.0, &modes, 3500.0, 0.8);
    let again = t.rng.range(0.22, 0.34);
    t.ring(again, &modes, 2200.0, 0.4);
    t.ring(again * 1.6, &modes, 1600.0, 0.2);
}

/// A hammer, a ratchet, and it stands.
pub fn build(t: &mut Tape) {
    for (at, k) in [(0.0, 0.8), (0.13, 1.0)] {
        t.click(at, 2.0, k);
        t.thud(at, 160.0, 0.03, 0.8 * k);
        t.ring(at, &[(610.0, 0.05, 0.4), (1420.0, 0.05, 0.35), (2510.0, 0.03, 0.2)], 4000.0, 0.7 * k);
    }
    for k in 0..4 {
        t.click(0.25 + k as f32 * 0.026, 1.0, 0.4);
    }
}

pub fn mine(t: &mut Tape) {
    t.burst(0.0, 0.0003, 0.005, &[high(1500.0)], 0.8);
    t.ring(0.0, &[(940.0, 0.03, 0.4), (2230.0, 0.035, 0.4), (3780.0, 0.02, 0.25)], 6000.0, 0.8);
    t.grains(0.005, 0.12, 18, (1100.0, 5000.0), 0.3);
}

/// Your own: felt more than heard.
pub fn heartbeat(t: &mut Tape) {
    for (at, k) in [(0.0, 1.0), (0.2, 0.72)] {
        t.thump(at, 88.0, 46.0, 0.055, k);
        t.burst(at, 0.006, 0.03, &[band(150.0, 0.8)], 0.5 * k);
    }
    t.through(low(420.0));
}
