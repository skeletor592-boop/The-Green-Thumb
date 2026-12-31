//! Engines, rotors, jets and tracks, modelled on how they make their noise.
//!
//! An engine is its cylinders: each lets go a pulse of hot gas once in two turns, a little
//! differently every time, into the exhaust of its bank. The pipe sends part of every pulse back
//! up and rings with it, the silencer and the hull take the edge off, and over that come the
//! knock of the injection, the breath of the intake and the turbo. What makes an engine sound
//! like *that* engine is what does not change with its speed (pipe, hull, knock), so one sound
//! played faster and slower is never right: every engine is made at three speeds ([`Rig::rpm`]),
//! and the game blends from one to the next.

use super::{Sfx, kit::Filter, sfx_seed};
use crate::rng::Rng;
use std::f32::consts::TAU;

/// (Nothing an engine does is up where a higher one would show.)
pub const SAMPLE_RATE: u32 = 22_050;
const RATE: f32 = SAMPLE_RATE as f32;

type Biquad = Filter<SAMPLE_RATE>;

/// What an engine is.
pub struct Rig {
    /// Turns a minute of its three recordings: ticking over, working, flat out.
    pub rpm: [f32; 3],
    cylinders: usize,
    /// How unlike each other the cylinders are, and each one's bangs.
    rough: f32,
    /// How long (ms) a pulse takes up and down the pipe of each bank, and how much comes back.
    pipes: [f32; 2],
    ring: f32,
    /// Where the silencer cuts in (Hz), idling and flat out.
    silencer: [f32; 2],
    /// What the hull makes louder: Hz, sharpness, level.
    hull: [(f32, f32, f32); 3],
    /// Levels: injection knock, intake and fan, turbo.
    knock: f32,
    breath: f32,
    turbo: f32,
    /// The hiss of the gas in every pulse, and how hard it all drives the air.
    gas: f32,
    drive: f32,
}

/// The engine behind a sound.
pub fn rig(sfx: Sfx) -> Rig {
    match sfx {
        // Four cylinders and a thin silencer.
        Sfx::EngineLight => Rig { rpm: [900.0, 2200.0, 3900.0], cylinders: 4, rough: 0.22, pipes: [9.0, 9.0], ring: 0.5, silencer: [620.0, 1700.0], hull: [(118.0, 1.4, 0.9), (290.0, 1.6, 0.6), (640.0, 1.8, 0.35)], knock: 0.1, breath: 0.5, turbo: 0.0, gas: 0.35, drive: 1.6 },
        // A lorry's straight six, with a turbo.
        Sfx::EngineDiesel => Rig { rpm: [720.0, 1350.0, 2250.0], cylinders: 6, rough: 0.24, pipes: [14.5, 14.5], ring: 0.52, silencer: [700.0, 1600.0], hull: [(84.0, 1.3, 1.0), (205.0, 1.5, 0.7), (470.0, 1.6, 0.4)], knock: 0.5, breath: 0.6, turbo: 0.12, gas: 0.42, drive: 1.9 },
        // Ten big slow ones in a V, hardly silenced, in forty tons of plate.
        _ => Rig { rpm: [560.0, 950.0, 1650.0], cylinders: 10, rough: 0.34, pipes: [17.0, 21.5], ring: 0.58, silencer: [640.0, 1400.0], hull: [(62.0, 1.2, 1.3), (138.0, 1.3, 1.0), (330.0, 1.4, 0.6)], knock: 0.42, breath: 0.8, turbo: 0.12, gas: 0.5, drive: 2.4 },
    }
}

impl Rig {
    /// How its recordings make up the sound at `rpm`: how fast each plays, and how loud.
    pub fn blend(&self, rpm: f32) -> [(f32, f32); 3] {
        let [low, mid, top] = self.rpm;
        // Even steps in pitch, evenly loud between two.
        let part = |a: f32, b: f32| ((rpm / a).ln() / (b / a).ln()).clamp(0.0, 1.0);
        let (up, over) = (part(low * 1.12, mid * 0.95), part(mid * 1.08, top * 0.95));
        let turn = |k: f32| (k * std::f32::consts::FRAC_PI_2).sin_cos();
        let ((mid_in, low_out), (top_in, mid_out)) = (turn(up), turn(over));
        [(rpm / low, low_out), (rpm / mid, mid_in * mid_out), (rpm / top, top_in)].map(|(speed, gain)| (speed.clamp(0.4, 2.2), gain))
    }
}

/// The gears of something on wheels or tracks, and how fast its engine turns.
#[derive(Clone, Copy, Debug)]
pub struct Gearbox {
    pub rpm: f32,
    /// 0 coasting or idling, 1 pulling for all it is worth.
    pub load: f32,
    gear: usize,
    /// Seconds left of a change of gear: the clutch is out and the revs drop.
    shift: f32,
    clock: f32,
}

impl Gearbox {
    pub fn new(rig: &Rig) -> Self {
        Self { rpm: rig.rpm[0] * 0.5, load: 0.0, gear: 0, shift: 0.0, clock: 0.0 }
    }

    /// `k`: how fast it goes, of what it can do; `push`: how hard it speeds up, 0..=1; `turn`:
    /// how hard it turns on its tracks.
    pub fn step(&mut self, rig: &Rig, gears: usize, k: f32, push: f32, turn: f32, dt: f32) {
        let [idle, _, top] = rig.rpm;
        self.clock += dt;
        self.shift -= dt;
        // Up when it runs out of revs, down when it bogs, never to and fro.
        let share = |gear: usize| k * gears as f32 / (gear + 1) as f32;
        if self.shift <= 0.0 {
            if share(self.gear) > 1.02 && self.gear + 1 < gears {
                (self.gear, self.shift) = (self.gear + 1, 0.3);
            } else if self.gear > 0 && share(self.gear) < 0.5 {
                (self.gear, self.shift) = (self.gear - 1, 0.18);
            }
        }
        let rolling = share(self.gear).min(1.15);
        // Pulling away the engine races ahead of the wheels.
        let slip = if self.gear == 0 { push * 0.35 * (1.0 - rolling).max(0.0) } else { push * 0.06 };
        let hunt = 1.0 + 0.012 * (self.clock * 5.1).sin() + 0.009 * (self.clock * 8.7 + 1.0).sin();
        let wanted = (idle + (top - idle) * (rolling * 0.92 + slip).max(turn * 0.45)) * hunt;
        let load = if self.shift > 0.0 { 0.0 } else { (0.3 * k.min(1.0) + push * 0.8 + turn * 0.5).min(1.0) };
        let quick = if wanted > self.rpm { 4.2 } else { 3.0 };
        self.rpm += (wanted - self.rpm) * (1.0 - (-dt * quick).exp());
        self.load += (load - self.load) * (1.0 - (-dt * 9.0).exp());
    }
}

/// Runs an engine for `seconds` with `rpm` giving its speed over time. `round`: the end runs on
/// into the start.
fn run(rig: &Rig, rng: &mut Rng, seconds: f32, rpm: impl Fn(f32) -> f32, round: bool) -> Vec<f32> {
    let count = (seconds * RATE) as usize;
    let hard = |t: f32| ((rpm(t) - rig.rpm[0]) / (rig.rpm[2] - rig.rpm[0])).clamp(0.0, 1.0);
    let mut gas = [vec![0.0f32; count], vec![0.0f32; count]];
    let mut knock = vec![0.0f32; count];
    let mut beat = vec![0.0f32; count];
    // Every cylinder has its own strength, and fires a shade early or late.
    let own: Vec<(f32, f32)> = (0..rig.cylinders).map(|_| (1.0 - rng.range(0.0, rig.rough), rng.range(-0.035, 0.035) * rig.rough * 4.0)).collect();
    let put = |to: &mut Vec<f32>, at: usize, x: f32| {
        if round {
            to[at % count] += x;
        } else if at < count {
            to[at] += x;
        }
    };
    let (mut t, mut n) = (0.0f32, 0usize);
    while t < seconds - 1e-4 {
        // Two turns of the crank for all of them.
        let cycle = 120.0 / rpm(t).max(60.0);
        let gap = cycle / rig.cylinders as f32;
        let (strength, late) = own[n % rig.cylinders];
        let push = 0.55 + 0.45 * hard(t);
        let level = strength * (1.0 + rng.range(-0.5, 0.5) * rig.rough * (1.0 - 0.5 * hard(t))) * push;
        let at = ((t + gap * (late + rng.range(-0.02, 0.02)) + 0.004) * RATE) as usize;
        // The valve opens on a third of a stroke of hot gas: a steep front, then it empties.
        let wide = (cycle * 0.11).clamp(0.003, 0.02);
        let bank = &mut gas[n % 2];
        let mut hiss = 0.0f32;
        for i in 0..(wide * 5.0 * RATE) as usize {
            let u = i as f32 / RATE / wide;
            let puff = if u < 0.12 { u / 0.12 } else { (-(u - 0.12) * 1.9).exp() } - 0.22 * (-(u - 1.3).powi(2) * 2.5).exp();
            hiss += (rng.range(-1.0, 1.0) - hiss) * 0.55;
            put(bank, at + i, puff * level * (1.0 + hiss * rig.gas * 1.8));
        }
        // The charge going off knocks on the block, a little before.
        let tick = level * rng.range(0.55, 1.25);
        for i in 0..(0.012 * RATE) as usize {
            let u = i as f32 / RATE;
            put(&mut knock, at + i, rng.range(-1.0, 1.0) * tick * (-u / 0.0016).exp());
        }
        for i in 0..(gap * RATE) as usize {
            put(&mut beat, at + i, level * (-(i as f32) / (gap * RATE) * 2.0).exp());
        }
        t += gap;
        n += 1;
    }
    let noise: Vec<f32> = (0..count).map(|_| rng.range(-1.0, 1.0)).collect();
    let (idle, full) = (rig.silencer[0], rig.silencer[1]);
    let work = hard(seconds * 0.5);
    let mut cut = [Biquad::lowpass(idle + (full - idle) * work), Biquad::lowpass(1.6 * (idle + (full - idle) * work))];
    let mut hull = rig.hull.map(|(hz, q, _)| Biquad::bandpass(hz, q));
    let mut block = [(980.0, 3.0, 1.0), (1750.0, 3.5, 0.8), (3100.0, 3.0, 0.55), (5200.0, 2.0, 0.3)].map(|(hz, q, g)| (Biquad::bandpass(hz, q), g));
    let (mut intake, mut fan) = (Biquad::bandpass(420.0, 0.6), Biquad::bandpass(1500.0, 0.5));
    let mut whistle = [Biquad::bandpass(2300.0 + 3100.0 * work, 28.0), Biquad::bandpass((2300.0 + 3100.0 * work) * 1.52, 34.0)];
    let mut floor = Biquad::highpass(28.0);
    let delay = rig.pipes.map(|ms| (ms * 0.001 * RATE) as usize);
    let mut pipe = [vec![0.0f32; delay[0]], vec![0.0f32; delay[1]]];
    let (mut soft, mut last) = ([0.0f32; 2], 0.0f32);
    let mut out = vec![0.0f32; count];
    // (Round twice, so that what still rings at the end rings on into the start.)
    for pass in 0..if round { 2 } else { 1 } {
        for i in 0..count {
            let at = i + pass * count;
            let mut tail = 0.0;
            for b in 0..2 {
                let slot = at % delay[b];
                // It comes back upside down, and duller.
                soft[b] += (pipe[b][slot] - soft[b]) * 0.42;
                let y = gas[b][i] - soft[b] * rig.ring;
                pipe[b][slot] = y;
                tail += y;
            }
            // What is heard is the gas starting and stopping, not its flow: the edges, mostly.
            let edge = tail - last;
            last = tail;
            let mut x = floor.run(tail * 0.3 + edge * 11.0);
            for f in &mut cut {
                x = f.run(x);
            }
            let body: f32 = hull.iter_mut().zip(&rig.hull).map(|(f, (_, _, g))| f.run(x) * g).sum();
            let rap: f32 = block.iter_mut().map(|(f, g)| f.run(knock[i]) * *g).sum();
            let air = (intake.run(noise[i]) * 0.9 + fan.run(noise[i]) * 0.35) * (0.35 + 0.65 * beat[i].min(1.6)) * (0.35 + 0.65 * work);
            let spool = (whistle[0].run(noise[i]) + whistle[1].run(noise[i]) * 0.4) * (0.15 + 0.85 * work);
            out[i] = x * 0.5 + body + rap * rig.knock * (1.0 - 0.45 * work) * 1.5 + air * rig.breath * 0.6 + spool * rig.turbo * 1.6;
        }
    }
    let loud = (out.iter().map(|x| x * x).sum::<f32>() / count as f32).sqrt().max(1e-4);
    out.iter().map(|x| (x / loud * 0.3 * rig.drive).tanh() * 0.8).collect()
}

/// An engine at an even speed, to be looped: `take` 0 ticking over, 1 working, 2 flat out.
pub(super) fn engine(sfx: Sfx, take: u32) -> Vec<f32> {
    let rig = rig(sfx);
    let rpm = rig.rpm[take.min(2) as usize];
    let cycle = 120.0 / rpm;
    let seconds = (3.6 / cycle).round() * cycle;
    run(&rig, &mut Rng::new(sfx_seed(sfx) ^ u64::from(take) << 7), seconds, |_| rpm, true)
}

/// The starter grinds against the compression, it catches, races and settles.
pub(super) fn start(of: Sfx) -> Vec<f32> {
    let rig = rig(of);
    let mut rng = Rng::new(sfx_seed(of) ^ 0x57a7);
    let heavy = of != Sfx::EngineLight;
    let (grind, turns) = if heavy { (0.75, 5.5) } else { (0.5, 8.0) };
    let count = (grind * RATE) as usize;
    let (mut gear, mut motor) = (Biquad::bandpass(if heavy { 760.0 } else { 1150.0 }, 2.0), Biquad::bandpass(if heavy { 240.0 } else { 380.0 }, 2.5));
    let mut phase = 0.0f32;
    let mut out: Vec<f32> = (0..count)
        .map(|i| {
            let t = i as f32 / RATE;
            // It labours up to each compression and slips over it.
            let strain = 0.5 + 0.5 * (t * turns * TAU).sin();
            let up = (t / 0.05).min(1.0) * ((grind - t) / 0.05).clamp(0.0, 1.0);
            phase += (if heavy { 96.0 } else { 150.0 }) * (1.0 - 0.22 * strain) * (t / 0.12).min(1.0) / RATE;
            let teeth = (phase.fract() * 2.0 - 1.0) * 0.5 + ((phase * 7.0).fract() * 2.0 - 1.0) * 0.3;
            let hiss = rng.range(-1.0, 1.0);
            (gear.run(teeth + hiss * 0.5) * 0.9 + motor.run(teeth * 1.5 + hiss * 0.3)) * (0.55 + 0.45 * strain) * up * 0.7
        })
        .collect();
    let idle = rig.rpm[0];
    let caught = run(&rig, &mut rng, 1.7, |t| idle * (0.45 + 1.5 * (t / 0.35).min(1.0) * (-(t - 0.35).max(0.0) * 2.4).exp() + 0.55 * (1.0 - (-t * 3.0).exp())), false);
    let from = count.saturating_sub((0.08 * RATE) as usize);
    out.resize(from + caught.len(), 0.0);
    for (i, x) in caught.iter().enumerate() {
        let t = i as f32 / RATE;
        out[from + i] += x * (t / 0.1).min(1.0) * ((1.7 - t) / 0.7).clamp(0.0, 1.0);
    }
    out
}

/// Noise through a filter, with no seam where it comes round.
fn washed(noise: &[f32], mut filter: Biquad) -> Vec<f32> {
    for x in noise {
        filter.run(*x);
    }
    noise.iter().map(|x| filter.run(*x)).collect()
}

fn level(out: Vec<f32>, drive: f32) -> Vec<f32> {
    let loud = (out.iter().map(|x| x * x).sum::<f32>() / out.len() as f32).sqrt().max(1e-4);
    out.iter().map(|x| (x / loud * 0.3 * drive).tanh() * 0.8).collect()
}

/// Track links slapping down one after another over the wheels, stones under them, and the pins
/// that squeal now and then.
pub(super) fn tracks() -> Vec<f32> {
    let seconds = 5.0;
    let count = (seconds * RATE) as usize;
    let mut rng = Rng::new(sfx_seed(Sfx::Tracks));
    let noise: Vec<f32> = (0..count).map(|_| rng.range(-1.0, 1.0)).collect();
    let mut ground = vec![0.0f32; count];
    let mut out = vec![0.0f32; count];
    let links = 75;
    for n in 0..links {
        let at = ((n as f32 + rng.range(-0.12, 0.12)).max(0.0) / links as f32 * count as f32) as usize;
        let hard = rng.range(0.45, 1.0) * if n % 13 == 4 { 1.5 } else { 1.0 };
        // The plate: a dull bar with a few odd modes, held by its neighbours.
        let bend = rng.range(0.94, 1.07);
        let modes = [(218.0, 0.02, 0.5), (467.0, 0.018, 0.42), (905.0, 0.014, 0.3), (1490.0, 0.011, 0.2), (2630.0, 0.007, 0.13)];
        for i in 0..(0.12 * RATE) as usize {
            let t = i as f32 / RATE;
            let front = (t / 0.0008).min(1.0);
            let ring: f32 = modes.iter().map(|(hz, tau, g)| (t * hz * bend * TAU).sin() * (-t / tau).exp() * g).sum();
            out[(at + i) % count] += front * hard * ring * 0.8;
            ground[(at + i) % count] += front * hard * (-t / 0.03).exp();
        }
    }
    let (thud, grit) = (washed(&noise, Biquad::lowpass(170.0)), washed(&noise, Biquad::bandpass(1900.0, 0.6)));
    let squeal = [(870.0, 0.13), (1240.0, 0.42), (1010.0, 0.78)].map(|(hz, when)| (washed(&noise, Biquad::bandpass(hz, 45.0)), when));
    for i in 0..count {
        let k = i as f32 / count as f32;
        let cry: f32 = squeal.iter().map(|(s, when)| s[i] * (-((k - when) / 0.045).powi(2)).exp()).sum();
        out[i] += thud[i] * (0.5 + ground[i]) * 2.6 + grit[i] * (0.1 + 0.4 * ground[i]) + cry * 2.4;
    }
    level(out, 1.3)
}

/// Blades: each meets the wash of the one before and claps, the air rushes after it, the tail
/// rotor buzzes, and a turbine blows through it all.
pub(super) fn rotor(heavy: bool) -> Vec<f32> {
    let seconds = 4.0;
    let count = (seconds * RATE) as usize;
    let mut rng = Rng::new(sfx_seed(if heavy { Sfx::RotorHeavy } else { Sfx::RotorLight }));
    let noise: Vec<f32> = (0..count).map(|_| rng.range(-1.0, 1.0)).collect();
    // Claps a second (whole ones in the loop), how long one is, the tail rotor's blades.
    let (rate, wide, tail) = if heavy { (11.0, 0.0105, 57.0) } else { (22.0, 0.0056, 104.0) };
    let mut clap = vec![0.0f32; count];
    let mut gust = vec![0.0f32; count];
    let blades = (rate * seconds) as usize;
    for n in 0..blades {
        let at = (n as f32 / blades as f32 * count as f32) as usize;
        let hard = [1.0, 0.8, 0.93, 0.76][n % 4] * rng.range(0.9, 1.08);
        for i in 0..(RATE / rate) as usize {
            let u = i as f32 / RATE / wide;
            // Pressure up, hard down, and back: then the same off the ground.
            let wave = |u: f32| if (0.0..2.0).contains(&u) { (u * std::f32::consts::PI).sin() * (1.0 - 0.3 * u) * if u < 1.0 { 0.75 } else { 1.25 } } else { 0.0 };
            clap[(at + i) % count] += hard * (wave(u) + 0.4 * wave(u - 1.1));
            gust[(at + i) % count] += hard * (u / 0.4).min(1.0) * (-(i as f32) / RATE / (0.33 / rate)).exp();
        }
    }
    let (rush, low) = (washed(&noise, Biquad::bandpass(if heavy { 420.0 } else { 760.0 }, 0.5)), washed(&noise, Biquad::lowpass(if heavy { 150.0 } else { 240.0 })));
    let (roar, whine) = (washed(&noise, Biquad::bandpass(1900.0, 0.45)), washed(&noise, Biquad::bandpass(if heavy { 1180.0 } else { 1720.0 }, 40.0)));
    let clap = washed(&clap, Biquad::lowpass(if heavy { 900.0 } else { 1500.0 }));
    let out = (0..count)
        .map(|i| {
            let t = i as f32 / RATE;
            let saw = |hz: f32| (1..7).map(|h| (t * hz * h as f32 * TAU).sin() / h as f32).sum::<f32>();
            (clap[i] + 7.0 * (clap[i] - clap[(i + count - 1) % count])) * 1.2 + low[i] * gust[i] * 2.4 + rush[i] * (0.14 + gust[i]) * 1.0 + saw(tail) * (0.05 + 0.05 * gust[i]) + roar[i] * 0.13 + whine[i] * 0.55
        })
        .collect();
    level(out, 1.5)
}

/// A jet: air torn into a roar, tearing and crackling, with the fan's breathy whine in front.
pub(super) fn jet() -> Vec<f32> {
    let seconds = 5.0;
    let count = (seconds * RATE) as usize;
    let mut rng = Rng::new(sfx_seed(Sfx::JetEngine));
    let noise: Vec<f32> = (0..count).map(|_| rng.range(-1.0, 1.0)).collect();
    let slow = washed(&noise, Biquad::lowpass(9.0));
    let peak = slow.iter().fold(1e-4f32, |m, x| m.max(x.abs()));
    let mut crackle = vec![0.0f32; count];
    for _ in 0..(seconds * 170.0) as usize {
        let (at, hard) = (rng.range(0.0, count as f32) as usize, rng.range(0.1, 1.0f32).powi(3));
        for i in 0..(0.004 * RATE) as usize {
            let t = i as f32 / RATE;
            crackle[(at + i) % count] += hard * ((t / 0.0003).min(1.0) * (-t / 0.0009).exp() - 0.25 * (-((t - 0.002) / 0.0008).powi(2)).exp());
        }
    }
    let bands = [(95.0, 0.6, 1.5), (240.0, 0.6, 1.5), (560.0, 0.6, 1.0), (1300.0, 0.6, 0.4), (3400.0, 0.6, 0.12)].map(|(hz, q, g)| (washed(&noise, Biquad::bandpass(hz, q)), g));
    let fan = [(1840.0, 0.5), (2760.0, 0.32), (3680.0, 0.2)].map(|(hz, g)| (washed(&noise, Biquad::bandpass(hz, 60.0)), g));
    let out = (0..count)
        .map(|i| {
            let swell = 1.0 + 0.35 * slow[i] / peak;
            let roar: f32 = bands.iter().map(|(b, g)| b[i] * g).sum();
            let whine: f32 = fan.iter().map(|(b, g)| b[i] * g).sum();
            roar * swell + crackle[i] * 0.3 * swell + whine
        })
        .collect();
    level(out, 1.5)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How loud `out` is in a band.
    fn band(out: &[f32], hz: f32) -> f32 {
        let w = washed(out, Biquad::bandpass(hz, 1.4));
        (w.iter().map(|x| x * x).sum::<f32>() / w.len() as f32).sqrt()
    }

    #[test]
    fn loops_come_round_without_a_click() {
        for sfx in [Sfx::EngineLight, Sfx::EngineDiesel, Sfx::EngineTank, Sfx::Tracks, Sfx::RotorLight, Sfx::RotorHeavy, Sfx::JetEngine] {
            for take in 0..sfx.variants() {
                let out = super::super::render_in(sfx, take, super::super::Space::Open).samples;
                let steps: Vec<f32> = out.windows(2).map(|w| (w[1] - w[0]).abs()).collect();
                let worst = steps.iter().fold(0.0f32, |m, x| m.max(*x));
                let seam = (out[0] - out[out.len() - 1]).abs();
                assert!(seam <= worst, "{sfx:?} {take}: jumps {seam} at the seam, {worst} at most elsewhere");
            }
        }
    }

    #[test]
    fn a_tank_is_deeper_than_a_jeep_and_opens_up_as_it_works() {
        let (tank, jeep) = (engine(Sfx::EngineTank, 1), engine(Sfx::EngineLight, 1));
        let deep = |x: &[f32]| band(x, 55.0) / band(x, 260.0);
        assert!(deep(&tank) > deep(&jeep), "{} {}", deep(&tank), deep(&jeep));
        let (idle, full) = (engine(Sfx::EngineTank, 0), engine(Sfx::EngineTank, 2));
        assert!(band(&full, 900.0) > band(&idle, 900.0));
    }

    #[test]
    fn gears_go_up_and_down_with_the_speed() {
        let rig = rig(Sfx::EngineTank);
        let mut g = Gearbox::new(&rig);
        let (mut changes, mut was, mut top) = (0, 0, 0.0f32);
        for i in 0..1800 {
            let t = i as f32 / 60.0;
            // Off to full speed in eight seconds, along at it, and down to a stop.
            let (k, push) = if t < 8.0 { (t / 8.0, 0.8) } else if t < 18.0 { (1.0, 0.0) } else { ((1.0 - (t - 18.0) / 5.0).max(0.0), 0.0) };
            g.step(&rig, 4, k, push, 0.0, 1.0 / 60.0);
            changes += i32::from(g.gear != was);
            was = g.gear;
            top = top.max(g.rpm);
            let blend = rig.blend(g.rpm);
            let loud: f32 = blend.iter().map(|b| b.1 * b.1).sum();
            assert!((loud - 1.0).abs() < 0.02, "{loud} at {}", g.rpm);
            assert!(blend.iter().all(|(speed, gain)| *gain < 0.05 || (0.45..1.9).contains(speed)), "{blend:?} at {}", g.rpm);
        }
        assert_eq!(changes, 6, "up three and down three");
        assert!(top > rig.rpm[2] * 0.85 && g.rpm < rig.rpm[0] * 1.1, "{top} {}", g.rpm);
    }

    #[test]
    fn nothing_whistles_a_single_note() {
        // Synthesised engines give themselves away by pure tones: no narrow band above the
        // firing may stand far out of its neighbours.
        for sfx in [Sfx::EngineTank, Sfx::EngineDiesel, Sfx::JetEngine, Sfx::RotorHeavy] {
            let out = super::super::render_in(sfx, sfx.variants() - 1, super::super::Space::Open).samples;
            let narrow = |hz: f32| {
                let w = washed(&out, Biquad::bandpass(hz, 60.0));
                (w.iter().map(|x| x * x).sum::<f32>() / w.len() as f32).sqrt()
            };
            let all: Vec<f32> = (0..90).map(|i| narrow(900.0 * 1.02f32.powi(i))).collect();
            for (i, x) in all.iter().enumerate() {
                let near: Vec<f32> = all[i.saturating_sub(12)..(i + 13).min(all.len())].to_vec();
                let mean = near.iter().sum::<f32>() / near.len() as f32;
                assert!(*x < mean * 4.0, "{sfx:?}: {:.0} Hz stands out {:.1} times", 900.0 * 1.02f32.powi(i as i32), x / mean);
            }
        }
    }
}
