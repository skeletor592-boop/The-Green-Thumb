//! What a place sounds like when nothing is happening: loops, in stereo where they surround you.

use super::{SAMPLE_RATE, kit::{Biquad, Tape, band, high, low}};
use crate::rng::Rng;
use std::f32::consts::TAU;

const RATE: f32 = SAMPLE_RATE as f32;

/// Makes `seconds` of a loop: what runs over the end is folded into the start.
fn round(seconds: f32, mut make: impl FnMut(f32) -> f32) -> Vec<f32> {
    let (count, fade) = ((seconds * RATE) as usize, RATE as usize / 2);
    let mut out: Vec<f32> = (0..count + fade).map(|i| make(i as f32 / RATE)).collect();
    for i in 0..fade {
        let (a, b) = (i as f32 / fade as f32 * std::f32::consts::FRAC_PI_2).sin_cos();
        out[i] = out[i] * a + out[count + i] * b;
    }
    out.truncate(count);
    out
}

/// Two ears' worth of the same place.
fn both(make: impl Fn(u64) -> Vec<f32>) -> Vec<f32> {
    let (l, r) = (make(11), make(47));
    l.into_iter().zip(r).flat_map(|(l, r)| [l, r]).collect()
}

/// Puts short sounds down here and there in a loop.
fn strew(to: &mut [f32], rng: &mut Rng, count: usize, long: f32, mut make: impl FnMut(&mut Rng) -> Box<dyn FnMut(f32) -> f32>) {
    let n = to.len();
    for _ in 0..count {
        let at = rng.below(n);
        let mut f = make(rng);
        for i in 0..(long * RATE) as usize {
            to[(at + i) % n] += f(i as f32 / RATE);
        }
    }
}

/// Slow, never twice the same, but whole over the loop: sines that fit.
fn drift(k: f32, seed: u64) -> f32 {
    let s = seed as f32;
    0.5 * (k * TAU * 2.0 + s).sin() + 0.3 * (k * TAU * 3.0 + s * 1.7).sin() + 0.2 * (k * TAU * 7.0 + s * 2.3).sin()
}

const LOOP: f32 = 12.0;

pub fn wind() -> Vec<f32> {
    // (Gusts come slowly, and not in time.)
    const LONG: f32 = 22.0;
    both(|seed| {
        let mut rng = Rng::new(seed);
        let (mut body, mut mid, mut whistle, mut n) = (low(210.0), band(480.0, 0.8), band(900.0, 9.0), 0u32);
        round(LONG, |t| {
            let gust = 0.55 + 0.45 * drift((t / LONG).fract(), 3 + seed % 5);
            if n % 64 == 0 {
                mid.tune(band(300.0 + 420.0 * gust, 0.8));
                whistle.tune(band(620.0 + 520.0 * gust, 11.0));
            }
            n += 1;
            let x = rng.range(-1.0, 1.0);
            body.run(x) * (1.6 + 2.2 * gust) + mid.run(x) * (0.2 + 1.5 * gust * gust) + whistle.run(x) * 0.7 * gust.powi(3)
        })
    })
}

/// Rain in the open: a wide hiss made of drops, and nearer ones you can pick out.
pub fn rain() -> Vec<f32> {
    both(|seed| {
        let mut rng = Rng::new(seed);
        let (mut far, mut near) = (band(2400.0, 0.35), high(3800.0));
        let mut out = round(LOOP, |t| {
            let x = rng.range(-1.0, 1.0);
            (far.run(x) * 0.55 + near.run(x) * 0.16) * (1.0 + 0.12 * drift((t / LOOP).fract(), seed))
        });
        let mut rng = Rng::new(seed + 1);
        strew(&mut out, &mut rng, 2200, 0.012, |rng| {
            let (hz, level, tau) = (rng.range(1600.0, 7500.0), rng.unit().powi(3) * 0.55, rng.range(0.0008, 0.003));
            Box::new(move |t| (t * TAU * hz).sin() * (-t / tau).exp() * level)
        });
        // Puddles.
        strew(&mut out, &mut rng, 160, 0.05, |rng| {
            let (hz, level) = (rng.range(650.0, 1900.0), rng.unit().powi(2) * 0.2);
            Box::new(move |t| (t * TAU * hz * (1.0 + t * 8.0)).sin() * (-t / 0.01).exp() * (t * 1200.0).min(1.0) * level)
        });
        out
    })
}

/// The same rain from under a roof: drumming overhead, a gutter running.
pub fn roof() -> Vec<f32> {
    both(|seed| {
        let mut rng = Rng::new(seed + 5);
        let (mut sheet, mut air) = (band(340.0, 0.6), low(900.0));
        let mut out = round(LOOP, |t| {
            let x = rng.range(-1.0, 1.0);
            (sheet.run(x) * 0.5 + air.run(x) * 0.22) * (1.0 + 0.15 * drift((t / LOOP).fract(), seed))
        });
        let mut rng = Rng::new(seed + 6);
        strew(&mut out, &mut rng, 1500, 0.03, |rng| {
            let (hz, level, tau) = (rng.range(260.0, 1200.0), rng.unit().powi(3) * 0.4, rng.range(0.003, 0.009));
            Box::new(move |t| (t * TAU * hz).sin() * (-t / tau).exp() * (t * 2500.0).min(1.0) * level)
        });
        strew(&mut out, &mut rng, 90, 0.05, |rng| {
            let (hz, level) = (rng.range(500.0, 1300.0), rng.unit().powi(2) * 0.22);
            Box::new(move |t| (t * TAU * hz * (1.0 + t * 7.0)).sin() * (-t / 0.012).exp() * (t * 1000.0).min(1.0) * level)
        });
        out
    })
}

/// Waves: each drawn up, breaking, and running back over the stones.
pub fn surf() -> Vec<f32> {
    both(|seed| {
        let mut rng = Rng::new(seed);
        let (mut deep, mut crest, mut hiss) = (low(260.0), band(900.0, 0.4), high(2600.0));
        round(LOOP, |t| {
            let wave = |at: f32, long: f32| {
                let u = ((t - at).rem_euclid(LOOP)) / long;
                if u < 0.38 { (u / 0.38).powi(2) } else { (-(u - 0.38) * 3.2).exp() }
            };
            let (a, b) = (wave(0.0, 5.2), wave(5.7 + 0.3 * (seed % 3) as f32, 6.0));
            let swell = (a + b).min(1.3);
            let x = rng.range(-1.0, 1.0);
            deep.run(x) * (0.8 + 1.7 * swell) + crest.run(x) * (0.12 + 0.75 * swell * swell) + hiss.run(x) * (0.03 + 0.16 * swell)
        })
    })
}

/// Night: a town with the power half on. A hum out of tune with itself, and air.
pub fn night() -> Vec<f32> {
    both(|seed| {
        let mut rng = Rng::new(seed);
        let (mut air, mut deep) = (band(320.0, 0.5), low(110.0));
        let lean = (seed % 7) as f32 / 12.0;
        round(LOOP, |t| {
            let k = (t / LOOP).fract();
            // (Whole turns over the loop, so it closes.)
            let hum: f32 = [(50.0, 0.3), (50.0 + 1.0 / LOOP * 3.0, 0.22), (100.0, 0.16), (100.0 + 5.0 / LOOP, 0.1), (150.0, 0.08), (300.0, 0.03)].iter().map(|(hz, g)| (t * TAU * hz + lean).sin() * g).sum();
            let x = rng.range(-1.0, 1.0);
            hum * 0.4 * (0.75 + 0.25 * drift(k, 2)) + deep.run(x) * (1.1 + 0.7 * drift(k, 5 + seed % 3)) + air.run(x) * 0.22 * (1.0 + 0.6 * drift(k, 8))
        })
    })
}

/// A room: a tube light, a pipe, dust settling.
pub fn indoors() -> Vec<f32> {
    both(|seed| {
        let mut rng = Rng::new(seed + 2);
        let (mut deep, mut air): (Biquad, Biquad) = (low(140.0), band(700.0, 0.4));
        let mut out = round(LOOP, |t| {
            let x = rng.range(-1.0, 1.0);
            let hum = (t * TAU * 100.0).sin() * 0.1 + (t * TAU * 200.0).sin() * 0.05 + (t * TAU * 400.0).sin() * 0.02;
            deep.run(x) * 1.1 + air.run(x) * 0.12 + hum
        });
        let mut rng = Rng::new(seed + 3);
        strew(&mut out, &mut rng, 5, 0.12, |rng| {
            let (hz, level) = (rng.range(500.0, 1500.0), rng.range(0.03, 0.12));
            Box::new(move |t| ((t * TAU * hz).sin() + 0.5 * (t * TAU * hz * 2.3).sin()) * (-t / 0.02).exp() * (t * 900.0).min(1.0) * level)
        });
        out
    })
}

/// A rocket's motor going past: a tearing roar.
pub fn rocket() -> Vec<f32> {
    let mut rng = Rng::new(5);
    let (mut a, mut b, mut c) = (band(420.0, 0.6), band(1700.0, 0.4), low(150.0));
    let mut held = 0.0f32;
    let mut out = round(2.5, |_| {
        // Burning is not smooth: it crackles.
        if rng.chance(0.02) {
            held = rng.range(0.2, 1.0);
        }
        held *= 0.997;
        let x = rng.range(-1.0, 1.0);
        a.run(x) * 1.2 + b.run(x) * (0.5 + held) + c.run(x) * 2.0
    });
    for x in &mut out {
        *x = (*x * 1.5).tanh();
    }
    out
}

/// Four small rotors, never at quite the same speed.
pub fn drone() -> Vec<f32> {
    let mut rng = Rng::new(9);
    let mut air = band(2600.0, 0.6);
    // (Whole turns in the loop.)
    let motors = [186.0, 189.5, 193.0, 197.5];
    round(4.0, |t| {
        let mut y = 0.0;
        for (k, hz) in motors.iter().enumerate() {
            let phase = (t * hz + k as f32 * 0.23 + 0.12 * (t * TAU * (1.25 + k as f32 * 0.5)).sin()).fract();
            y += (phase * TAU).sin() * 0.5 + (phase * TAU * 2.0).sin() * 0.45 + (phase * TAU * 3.0).sin() * 0.24 + (phase * TAU * 6.0).sin() * 0.12;
        }
        y * 0.2 + air.run(rng.range(-1.0, 1.0)) * 0.3 * (1.0 + 0.3 * (t * TAU * 11.5).sin())
    })
}

/// A bird somewhere: one of several kinds, with something to say.
pub fn bird(t: &mut Tape, take: u32) {
    let note = |t: &mut Tape, at: f32, long: f32, from: f32, to: f32, shake: (f32, f32), gain: f32| {
        let mut phase = 0.0f32;
        t.add(at, long, |x| {
            let u = x / long;
            phase += from * (to / from).powf(u) * (1.0 + shake.1 * (x * TAU * shake.0).sin()) / RATE;
            ((phase * TAU).sin() + 0.12 * (phase * TAU * 2.0).sin()) * (u * std::f32::consts::PI).sin().powf(0.7) * gain
        });
    };
    match take % 5 {
        0 => {
            for k in 0..4 {
                note(t, k as f32 * 0.14, 0.08, 4300.0, 3300.0, (0.0, 0.0), 0.5);
            }
        }
        1 => {
            note(t, 0.0, 0.32, 3100.0, 3000.0, (32.0, 0.06), 0.45);
            note(t, 0.4, 0.13, 4200.0, 5200.0, (0.0, 0.0), 0.4);
            note(t, 0.56, 0.1, 5000.0, 3600.0, (0.0, 0.0), 0.4);
        }
        2 => {
            // A pigeon or its cousin.
            for (at, long) in [(0.0, 0.22), (0.3, 0.42), (0.86, 0.2)] {
                note(t, at, long, 560.0, 500.0, (22.0, 0.03), 0.7);
            }
        }
        3 => {
            for k in 0..7 {
                let hz = [3700.0, 4400.0, 3900.0, 4800.0, 3500.0, 4600.0, 4100.0][k];
                let late = t.rng.range(0.0, 0.02);
                note(t, k as f32 * 0.095 + late, 0.06, hz, hz * 1.14, (0.0, 0.0), 0.4);
            }
        }
        _ => {
            // Crows.
            for k in 0..3 {
                let throat = super::kit::Throat { seconds: 0.26, pitch: &[430.0, 520.0, 380.0], mouth: &[[900.0, 1500.0, 2700.0], [1100.0, 1800.0, 3000.0], [800.0, 1300.0, 2500.0]], breath: 0.25, rasp: 0.9, attack: 0.02, release: 0.08 };
                t.speak(k as f32 * 0.42, &throat, 0.6);
            }
        }
    }
}
