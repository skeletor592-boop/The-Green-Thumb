//! What the game itself says: menus, points, warnings, and the horns of a match.
//!
//! One family: soft mallets and small switches for the menus, bells for what you have earned,
//! brass for what happens to everybody. All of it in and around D minor, so that nothing clashes
//! when it lands on top of something else.

use super::kit::{Tape, band, high, low};
use std::f32::consts::TAU;

const D3: f32 = 146.83;
const F3: f32 = 174.61;
const A3: f32 = 220.0;
const C4: f32 = 261.63;
const D4: f32 = 293.66;
const F4: f32 = 349.23;
const G4: f32 = 392.0;
const A4: f32 = 440.0;
const C5: f32 = 523.25;
const D5: f32 = 587.33;
const A5: f32 = 880.0;
const D6: f32 = 1174.66;
const A6: f32 = 1760.0;

/// A small switch under a finger.
fn tap(t: &mut Tape, at: f32, hz: f32, gain: f32) {
    t.burst(at, 0.0003, 0.0022, &[band(hz * 2.4, 0.9)], 0.7 * gain);
    t.ring(at, &[(hz, 0.009, 0.7), (hz * 1.9, 0.006, 0.35)], 6000.0, gain);
}

pub fn moved(t: &mut Tape) {
    tap(t, 0.0, 1050.0, 0.8);
}

pub fn accept(t: &mut Tape) {
    tap(t, 0.0, 720.0, 0.9);
    t.mallet(0.004, D5, 0.05, 0.45);
    t.mallet(0.055, A5, 0.09, 0.5);
}

pub fn deny(t: &mut Tape) {
    for at in [0.0, 0.1] {
        t.burst(at, 0.001, 0.008, &[band(420.0, 0.9)], 0.6);
        t.mallet(at, 155.6, 0.05, 0.8);
        t.mallet(at, 164.8, 0.05, 0.6);
    }
}

pub fn buy(t: &mut Tape) {
    // Off the rack, and paid for.
    t.click(0.0, 1.5, 0.8);
    t.slide(0.01, 0.06, 1500.0, 0.5);
    t.click(0.08, 1.8, 0.9);
    t.mallet(0.09, D5, 0.12, 0.35);
    t.mallet(0.15, A5, 0.2, 0.4);
    t.bell(0.15, D6, 0.16, 0.16);
}

pub fn hit(t: &mut Tape) {
    tap(t, 0.0, 1900.0, 0.8);
}

pub fn kill(t: &mut Tape) {
    t.thud(0.0, 120.0, 0.03, 0.7);
    t.mallet(0.0, D5, 0.09, 0.4);
    t.mallet(0.07, A5, 0.14, 0.45);
}

/// You got them: something you feel, then a clean fifth.
pub fn kill_confirm(t: &mut Tape) {
    t.thump(0.0, 180.0, 58.0, 0.06, 1.0);
    t.burst(0.0, 0.0005, 0.014, &[band(700.0, 0.6)], 0.9);
    t.click(0.004, 1.9, 0.6);
    t.drive(1.5);
    t.mallet(0.045, D5, 0.14, 0.4);
    t.mallet(0.1, A5, 0.24, 0.42);
    t.bell(0.1, D6, 0.2, 0.12);
}

pub fn kill_headshot(t: &mut Tape) {
    t.thump(0.0, 200.0, 62.0, 0.055, 0.95);
    t.burst(0.0, 0.0003, 0.007, &[band(2600.0, 0.7)], 1.2);
    t.drive(1.5);
    t.ring(0.0, &[(2090.0, 0.05, 0.3), (3410.0, 0.04, 0.3)], 9000.0, 0.6);
    t.bell(0.03, A6, 0.34, 0.42);
    t.mallet(0.03, D5, 0.2, 0.26);
    t.mallet(0.1, D6, 0.26, 0.26);
}

pub fn headshot(t: &mut Tape) {
    t.burst(0.0, 0.0002, 0.003, &[high(3500.0)], 0.7);
    t.bell(0.0, A6, 0.22, 0.6);
    t.ring(0.0, &[(2790.0, 0.05, 0.25)], 9000.0, 0.6);
}

pub fn medal(t: &mut Tape) {
    t.bell(0.0, A5, 0.24, 0.4);
    t.bell(0.085, D6, 0.4, 0.5);
}

/// A streak: the band stands up.
pub fn streak(t: &mut Tape) {
    t.thud(0.0, 74.0, 0.12, 0.8);
    for (at, long, note) in [(0.0, 0.16, D4), (0.13, 0.16, F4), (0.26, 0.95, A4)] {
        t.brass(at, long, note, 0.85, 0.5);
        t.brass(at, long, note * 0.5, 0.8, 0.45);
    }
    t.brass(0.26, 0.95, D5, 0.8, 0.4);
    t.thud(0.26, 82.0, 0.14, 0.9);
    t.bell(0.28, D6, 0.4, 0.16);
}

/// A ship's horn over the town: it begins.
pub fn horn(t: &mut Tape) {
    for (note, level) in [(D3 * 0.5, 0.9), (A3 * 0.5, 0.65), (D3, 0.6), (F3, 0.3)] {
        t.brass(0.0, 2.1, note, 0.93, 0.55 * level);
    }
    t.burst(0.0, 0.25, 0.7, &[band(240.0, 0.6)], 0.3);
    t.drive(1.7);
}

/// Won, or morning: it opens out into the major.
pub fn dawn(t: &mut Tape) {
    const FS: f32 = 369.99;
    for (at, long, notes) in [(0.0, 0.32, [D4, A3, D3]), (0.28, 0.32, [G4, D4, 196.0]), (0.56, 1.7, [A4, FS, D3])] {
        for note in notes {
            t.brass(at, long, note, 0.76, 0.42);
        }
        t.thud(at, 78.0, 0.12, 0.6);
    }
    t.brass(0.56, 1.7, D5, 0.72, 0.4);
    for (k, note) in [D5, FS * 2.0, A5, D6].into_iter().enumerate() {
        t.bell(0.6 + 0.09 * k as f32, note, 0.7, 0.14);
    }
}

/// Lost: the same band, going down.
pub fn dusk(t: &mut Tape) {
    for (at, long, notes) in [(0.0, 0.42, [A3, F3, D3]), (0.4, 0.42, [G4 * 0.5, 155.56, D3 * 0.793]), (0.8, 1.8, [F3, D3, D3 * 0.5])] {
        for note in notes {
            t.brass(at, long, note, 0.66, 0.5);
        }
    }
    t.thud(0.8, 58.0, 0.3, 0.9);
    t.burst(0.8, 0.1, 0.7, &[low(160.0), high(30.0)], 0.35);
}

/// A klaxon: a disc with holes in it, spun up against the air.
pub fn alarm(t: &mut Tape) {
    let (mut horn, mut nose, mut hull) = (band(900.0, 2.0), band(1750.0, 2.6), band(480.0, 1.6));
    let mut phase = 0.0f32;
    for k in 0..3 {
        let at = k as f32 * 0.36;
        t.add(at, 0.31, |x| {
            let up = 1.0 - (-x / 0.05).exp();
            phase = (phase + (190.0 + 275.0 * up) / super::SAMPLE_RATE as f32).fract();
            let buzz = (phase * 2.0 - 1.0) + if phase < 0.25 { 0.6 } else { -0.2 };
            let y = horn.run(buzz) * 1.2 + nose.run(buzz) * 1.0 + hull.run(buzz) * 0.7;
            y * (x * 120.0).min(1.0) * ((0.31 - x) * 22.0).min(1.0) * 0.8
        });
    }
    t.drive(1.6);
}

/// The set comes on, and sweeps.
pub fn radar(t: &mut Tape) {
    t.click(0.0, 1.4, 0.4);
    for k in 0..3 {
        let at = 0.03 + k as f32 * 0.3;
        let level = 1.0 - 0.25 * k as f32;
        t.mallet(at, D6, 0.16, 0.5 * level);
        t.mallet(at + 0.11, D6, 0.12, 0.16 * level);
        t.mallet(at + 0.19, D6, 0.1, 0.07 * level);
    }
    t.swish(0.0, 0.9, (1400.0, 2600.0), 2.0, 0.4, 0.1);
}

pub fn ore(t: &mut Tape) {
    t.mallet(0.0, A5, 0.06, 0.4);
    t.mallet(0.035, D6, 0.09, 0.45);
}

pub fn dizzy(t: &mut Tape) {
    for k in 0..7 {
        let hz = [2350.0, 2790.0, 2090.0, 3130.0][k % 4] * t.rng.range(0.96, 1.04);
        let at = k as f32 * 0.105;
        t.add(at, 0.085, |x| {
            let u = x / 0.085;
            (x * TAU * hz * (1.0 + 0.25 * u + 0.02 * (x * TAU * 55.0).sin())).sin() * (u * std::f32::consts::PI).sin().powi(2) * 0.4
        });
    }
}

/// After a flash: the ears' own note.
pub fn ringing(t: &mut Tape) {
    t.add(0.0, 3.6, |x| {
        let fade = (x * 14.0).min(1.0) * (-x / 1.1).exp() * (1.0 - x / 3.6);
        ((x * TAU * 3480.0).sin() * 0.6 + (x * TAU * 3507.0).sin() * 0.4 + (x * TAU * 5230.0).sin() * 0.15) * fade * 0.4
    });
    t.burst(0.0, 0.03, 0.4, &[low(240.0)], 0.35);
}

// ---- What a lock-on says ------------------------------------------------------------------

fn tone(t: &mut Tape, at: f32, seconds: f32, hz: f32, gain: f32) {
    t.add(at, seconds, |x| {
        let edge = (x * 260.0).min(1.0) * ((seconds - x) * 160.0).clamp(0.0, 1.0);
        ((x * TAU * hz).sin() + 0.3 * (x * TAU * hz * 2.0).sin() + 0.12 * (x * TAU * hz * 3.0).sin()) * edge * gain
    });
}

pub fn seeker_tick(t: &mut Tape) {
    tone(t, 0.0, 0.035, D6, 0.4);
}

pub fn seeker_lock(t: &mut Tape) {
    tone(t, 0.0, 0.215, A6, 0.34);
}

pub fn lock_warning(t: &mut Tape) {
    tone(t, 0.0, 0.105, 987.77, 0.42);
    tone(t, 0.12, 0.105, 739.99, 0.42);
}

/// The menu's own air: a slow swell of low strings and a far bell, round and round. Four
/// chords, 24 s, stereo.
pub fn theme() -> Vec<f32> {
    const BARS: [[f32; 5]; 4] = [[D3 * 0.5, A3 * 0.5, D3, F3, A3], [116.54 * 0.5, F3 * 0.5, 116.54, D3, F3], [98.0 * 0.5, D3 * 0.5, 98.0, 116.54, D3], [A3 * 0.25, A3 * 0.5, C4 * 0.5, 164.81, A3]];
    const BAR: f32 = 6.0;
    let rate = super::SAMPLE_RATE as f32;
    let count = (BAR * 4.0 * rate) as usize;
    let mut out = vec![0.0f32; count * 2];
    let mut dice = crate::rng::Rng::new(7);
    for (n, chord) in BARS.iter().enumerate() {
        for (voice, hz) in chord.iter().enumerate() {
            // Each note is several players, spread from left to right.
            for player in 0..3 {
                let hz = hz * (1.0 + (player as f32 - 1.0) * 0.0028 + dice.range(-0.0005, 0.0005));
                let side = (0.5 + 0.36 * (player as f32 - 1.0) * if voice % 2 == 0 { 1.0 } else { -1.0 }) * std::f32::consts::FRAC_PI_2;
                let (right, left) = side.sin_cos();
                let long = BAR + 2.4;
                let mut phase = dice.unit();
                let from = (n as f32 * BAR * rate) as usize;
                let level = [0.32, 0.22, 0.2, 0.15, 0.12][voice] * 0.22;
                for i in 0..(long * rate) as usize {
                    let x = i as f32 / rate;
                    phase = (phase + hz / rate).fract();
                    let bow = (x / 2.2).min(1.0).powi(2) * ((long - x) / 2.6).clamp(0.0, 1.0);
                    let open = 0.52 + 0.14 * (x / long * std::f32::consts::PI).sin();
                    let mut y = 0.0;
                    let mut g = 1.0;
                    for k in 1..=5 {
                        y += (phase * TAU * k as f32).sin() * g;
                        g *= open;
                    }
                    let at = (from + i) % count;
                    out[at * 2] += y * bow * level * left;
                    out[at * 2 + 1] += y * bow * level * right;
                }
            }
        }
    }
    // A few notes over it, far away.
    let mut far = Tape::new(3, 1.0);
    for (at, note) in [(1.5, A4), (4.4, D5), (7.6, F4), (10.4, C5), (13.5, D5), (15.0, A4), (19.4, C5), (21.8, 329.63)] {
        far.bell(at, note, 1.1, 0.1);
    }
    let place = super::kit::Place { last: 3.2, ..super::kit::FIELD };
    for ear in 0..2 {
        let heard = place.answer(&far.s, 21 + ear as u64, 1);
        for (i, y) in heard.iter().enumerate() {
            out[(i % count) * 2 + ear] += y * 0.7;
        }
        for (i, y) in far.s.iter().enumerate() {
            out[(i % count) * 2 + ear] += y * 0.35;
        }
    }
    out
}

