//! Every sound and all the music, worked out from sines and noise when the game starts.

use oz_core::rng::Rng;
use std::f32::consts::TAU;

pub const RATE: f32 = 32_000.0;

/// What the speakers can play.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Clip {
    Tick, Press, Back, Refuse, Snap, Pop, Ratchet, Spray, Wire, Knock, Crash, Splash, Clunk, Hook, Rocket, Punch, Win, Fall, Bell, Unlock, Beep, Go, Grind, Shatter, Boom, Shot, Zap, Whoosh, Whistle,
    /// Goes round and round; played faster and slower.
    Motor,
}

impl Clip {
    pub const ALL: [Clip; 30] = [
        Clip::Tick, Clip::Press, Clip::Back, Clip::Refuse, Clip::Snap, Clip::Pop, Clip::Ratchet, Clip::Spray, Clip::Wire, Clip::Knock, Clip::Crash, Clip::Splash, Clip::Clunk, Clip::Hook, Clip::Rocket,
        Clip::Punch, Clip::Win, Clip::Fall, Clip::Bell, Clip::Unlock, Clip::Beep, Clip::Go, Clip::Motor, Clip::Grind, Clip::Shatter, Clip::Boom, Clip::Shot, Clip::Zap, Clip::Whoosh, Clip::Whistle,
    ];
}

/// The pieces of music.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Song {
    Title,
    Bench,
    /// Driving somewhere bright.
    Sunny,
    /// Driving somewhere dim: garage, attic, moon.
    Dusk,
    Party,
    /// Machines breaking each other.
    Battle,
    /// Round and round, flat out.
    Race,
}

impl Song {
    pub const ALL: [Song; 7] = [Song::Title, Song::Bench, Song::Sunny, Song::Dusk, Song::Party, Song::Battle, Song::Race];
}

struct Tape(Vec<f32>);

impl Tape {
    fn new(seconds: f32) -> Self {
        Self(vec![0.0; (seconds * RATE) as usize])
    }

    /// Adds `f(t)` from `at` on, for `long` seconds. What runs over the end is lost.
    fn add(&mut self, at: f32, long: f32, mut f: impl FnMut(f32) -> f32) -> &mut Self {
        let from = (at * RATE) as usize;
        for i in 0..(long * RATE) as usize {
            let Some(s) = self.0.get_mut(from + i) else { break };
            *s += f(i as f32 / RATE);
        }
        self
    }

    /// The click of hard plastic: a few ringing tones that die at once, and a breath of noise.
    fn click(&mut self, at: f32, pitch: f32, loud: f32, seed: u64) -> &mut Self {
        let mut r = Rng::new(seed);
        for (f, a, d) in [(1.0, 0.5, 0.012), (1.63, 0.35, 0.009), (2.41, 0.3, 0.006), (3.9, 0.2, 0.004)] {
            let f = f * pitch;
            self.add(at, d * 7.0, |t| (t * f * TAU).sin() * (-t / d).exp() * a * loud);
        }
        self.add(at, 0.01, |t| r.range(-1.0, 1.0) * (-t / 0.002).exp() * 0.35 * loud)
    }

    fn bell(&mut self, at: f32, f: f32, loud: f32, long: f32) -> &mut Self {
        for (m, a, d) in [(1.0, 0.6, 1.0), (2.76, 0.22, 0.5), (5.4, 0.10, 0.25)] {
            self.add(at, long, |t| (t * f * m * TAU).sin() * (-t / (long * 0.28 * d)).exp() * a * loud * (t * 400.0).min(1.0));
        }
        self
    }

    /// Noise let through around `f(t)` hertz.
    fn hiss(&mut self, at: f32, long: f32, seed: u64, f: impl Fn(f32) -> f32, loud: impl Fn(f32) -> f32) -> &mut Self {
        let mut r = Rng::new(seed);
        let (mut low, mut band) = (0.0_f32, 0.0_f32);
        self.add(at, long, |t| {
            let k = 2.0 * (std::f32::consts::PI * f(t).min(RATE * 0.16) / RATE).sin();
            low += k * band;
            let high = r.range(-1.0, 1.0) - low - 0.9 * band;
            band += k * high;
            band * loud(t)
        })
    }

    /// No louder than 1, and no click at either end.
    fn done(mut self) -> Vec<f32> {
        let top = self.0.iter().fold(0.001_f32, |a, b| a.max(b.abs()));
        let n = self.0.len();
        for (i, s) in self.0.iter_mut().enumerate() { *s *= 0.9 / top.max(0.6) * ((n - i) as f32 / 300.0).min(1.0) }
        self.0
    }
}

pub fn clip(c: Clip) -> Vec<f32> {
    let mut t = Tape::new(match c { Clip::Win => 2.6, Clip::Unlock => 1.8, Clip::Rocket => 1.3, Clip::Splash | Clip::Bell => 0.9, Clip::Fall | Clip::Go => 0.6, Clip::Whoosh | Clip::Whistle => 0.75, Clip::Crash => 0.5, Clip::Motor => 1.0, Clip::Boom => 1.4, Clip::Shatter => 0.8, Clip::Shot | Clip::Zap => 0.45, _ => 0.3 });
    let slide = |from: f32, to: f32, long: f32| move |t: f32| { let k = (to / from).ln() / long; (from * ((k * t).exp() - 1.0) / k * TAU).sin() };
    match c {
        Clip::Tick => { t.click(0.0, 2600.0, 0.35, 1); }
        Clip::Press => { t.click(0.0, 1500.0, 0.8, 2); }
        Clip::Back => { t.click(0.0, 1000.0, 0.8, 3); }
        Clip::Refuse => for (at, f) in [(0.0, 196.0), (0.1, 156.0)] { t.add(at, 0.09, |t| ((t * f * TAU).sin() + 0.4 * (t * f * 3.0 * TAU).sin()) * (t * 300.0).min(1.0) * (1.0 - t / 0.09) * 0.7); },
        // The stud goes in, then the brick sits down.
        Clip::Snap => { t.click(0.0, 2100.0, 0.55, 4).click(0.026, 1350.0, 1.0, 5).add(0.026, 0.07, |t| (t * 210.0 * TAU).sin() * (-t / 0.014).exp() * 0.7); }
        Clip::Pop => { t.click(0.0, 1200.0, 0.6, 6).add(0.0, 0.08, |x| slide(300.0, 900.0, 0.07)(x) * (-x / 0.02).exp() * 0.8); }
        Clip::Ratchet => for i in 0..3 { t.click(i as f32 * 0.028, 1900.0 + i as f32 * 160.0, 0.6, 7 + i); },
        Clip::Spray => { t.hiss(0.0, 0.26, 10, |t| 3500.0 + 4000.0 * t, |t| (t * 40.0).min(1.0) * (1.0 - t / 0.26)); }
        Clip::Wire => { t.click(0.0, 2400.0, 0.5, 11).add(0.01, 0.2, |x| slide(520.0, 1040.0, 0.08)(x.min(0.08)) * (-x / 0.05).exp() * 0.5); }
        Clip::Knock => { t.click(0.0, 760.0, 0.9, 12).add(0.0, 0.16, |x| slide(170.0, 75.0, 0.12)(x) * (-x / 0.035).exp()); }
        Clip::Crash => {
            t.add(0.0, 0.4, |x| slide(130.0, 42.0, 0.3)(x) * (-x / 0.09).exp()).hiss(0.0, 0.3, 13, |t| 1800.0 - 3000.0 * t, |t| (-t / 0.05).exp() * 0.7);
            for i in 0..6 { t.click(0.02 + i as f32 * 0.043, 900.0 + (i * 379 % 700) as f32, 0.55 - i as f32 * 0.07, 14 + i); }
        }
        Clip::Splash => {
            t.hiss(0.0, 0.7, 20, |t| 900.0 + 1500.0 * (-t * 5.0).exp(), |t| (t * 90.0).min(1.0) * (-t / 0.16).exp());
            for i in 0..7 { let f = 420.0 + (i * 271 % 600) as f32; t.add(0.12 + i as f32 * 0.07, 0.06, |x| slide(f, f * 1.8, 0.05)(x) * (-x / 0.016).exp() * 0.35); }
        }
        Clip::Clunk => { t.click(0.0, 540.0, 1.0, 21).click(0.05, 380.0, 0.7, 22); }
        Clip::Hook => { t.bell(0.0, 1480.0, 0.6, 0.28).click(0.0, 2000.0, 0.8, 23); }
        Clip::Rocket => { t.hiss(0.0, 1.3, 24, |t| 500.0 + 900.0 * (-t * 3.0).exp(), |t| (t * 30.0).min(1.0) * (1.0 - t / 1.3).powi(2)); }
        Clip::Punch => { t.add(0.0, 0.2, |x| slide(240.0, 60.0, 0.12)(x) * (-x / 0.05).exp()).hiss(0.0, 0.08, 25, |_| 2500.0, |t| (-t / 0.02).exp() * 0.8); }
        Clip::Win => {
            for (i, n) in [0, 4, 7, 12, 7, 12, 16].into_iter().enumerate() { t.bell(i as f32 * 0.105, note(n), 0.75, 0.9); }
            for n in [0, 4, 7, 12, 16] { t.bell(0.84, note(n), 0.5, 1.7); }
        }
        Clip::Fall => { t.add(0.0, 0.55, |x| slide(620.0, 150.0, 0.55)(x) * (1.0 - x / 0.55) * (1.0 + 0.3 * (x * 11.0 * TAU).sin()) * 0.7); }
        Clip::Bell => { t.bell(0.0, note(12), 0.9, 0.9); }
        Clip::Unlock => for (i, n) in [0, 7, 12, 14, 19, 24].into_iter().enumerate() { t.bell(i as f32 * 0.07, note(n), 0.6, 1.2); },
        Clip::Beep => { t.add(0.0, 0.16, |x| (x * 523.25 * TAU).sin() * (x * 400.0).min(1.0) * (1.0 - x / 0.16)); }
        Clip::Go => { t.add(0.0, 0.5, |x| ((x * 1046.5 * TAU).sin() + 0.3 * (x * 2093.0 * TAU).sin()) * (x * 400.0).min(1.0) * (1.0 - x / 0.5) * 0.8); }
        // Air going past, faster and faster.
        Clip::Whoosh => { t.hiss(0.0, 0.7, 40, |t| 500.0 + 3200.0 * (t / 0.7), |t| (t * 9.0).min(1.0) * (1.0 - t / 0.7) * 0.9).add(0.0, 0.5, |x| slide(150.0, 620.0, 0.5)(x) * (x * 20.0).min(1.0) * (1.0 - x / 0.5) * 0.35); }
        // A pea rattling in a referee's whistle, twice.
        Clip::Whistle => for (at, long) in [(0.0, 0.16), (0.22, 0.5)] { t.add(at, long, |x| { let wobble = 0.55 + 0.45 * (x * 34.0 * TAU).sin(); ((x * 2350.0 * TAU).sin() + 0.5 * (x * 2480.0 * TAU).sin()) * wobble * (x * 120.0).min(1.0) * ((long - x) * 40.0).min(1.0) * 0.4 }); },
        // Steel on steel: high noise that flickers.
        Clip::Grind => { t.hiss(0.0, 0.26, 30, |t| 4200.0 - 3000.0 * t, |t| (t * 200.0).min(1.0) * (-t / 0.09).exp() * (0.6 + 0.4 * (t * 90.0 * TAU).sin())).add(0.0, 0.22, |x| ((x * 1740.0 * TAU).sin() + 0.6 * (x * 2630.0 * TAU).sin()) * (-x / 0.05).exp() * 0.3); }
        Clip::Shatter => {
            t.add(0.0, 0.3, |x| slide(260.0, 70.0, 0.2)(x) * (-x / 0.06).exp()).hiss(0.0, 0.3, 31, |t| 3200.0 - 5000.0 * t, |t| (-t / 0.05).exp() * 0.8);
            for i in 0..11 { t.click(0.04 + (i as f32 * 0.05) + (i * i % 5) as f32 * 0.011, 1100.0 + (i * 467 % 1300) as f32, 0.7 - i as f32 * 0.055, 32 + i); }
        }
        Clip::Boom => { t.add(0.0, 1.2, |x| slide(110.0, 28.0, 0.7)(x.min(0.7)) * (-x / 0.28).exp() * 1.2).hiss(0.0, 1.3, 45, |t| 300.0 + 1500.0 * (-t * 5.0).exp(), |t| (t * 200.0).min(1.0) * (-t / 0.3).exp()); }
        Clip::Shot => { t.add(0.0, 0.25, |x| slide(420.0, 80.0, 0.12)(x.min(0.12)) * (-x / 0.05).exp()).hiss(0.0, 0.2, 46, |_| 3000.0, |t| (-t / 0.018).exp()); }
        Clip::Zap => { t.add(0.0, 0.4, |x| { let f = 900.0 + 500.0 * (x * 37.0 * TAU).sin(); ((x * f * TAU).sin() + 0.5 * (x * f * 2.02 * TAU).sin()) * (x * 300.0).min(1.0) * (1.0 - x / 0.4) * 0.6 }).hiss(0.0, 0.35, 47, |_| 4500.0, |t| (1.0 - t / 0.35) * 0.4 * (0.5 + 0.5 * (t * 60.0 * TAU).sin())); }
        Clip::Motor => {
            // Whole numbers of turns in one second, so it joins up with itself.
            for (f, a) in [(88.0, 0.5), (176.0, 0.34), (264.0, 0.2), (440.0, 0.16), (616.0, 0.10), (1232.0, 0.05)] { t.add(0.0, 1.0, |x| (x * f * TAU + (x * 8.0 * TAU).sin() * 0.25).sin() * a * (1.0 + 0.25 * (x * 22.0 * TAU).sin())); }
            return t.0.iter().map(|s| s * 0.55).collect();
        }
    }
    t.done()
}

/// Semitones above middle C.
fn note(n: i32) -> f32 {
    261.63 * 2.0_f32.powf(n as f32 / 12.0)
}

/// How a song goes; the tune itself is made up from the seed, over these chords.
struct Score {
    bpm: f32,
    key: i32,
    /// Eight bars of chords, as steps of the scale.
    chords: [i32; 8],
    minor: bool,
    /// How full the drums are, 0 to 1.
    beat: f32,
    /// Chance of a tune note on a half beat.
    busy: f32,
    seed: u64,
}

fn score(s: Song) -> Score {
    match s {
        Song::Title => Score { bpm: 100.0, key: 0, chords: [0, 4, 5, 3, 0, 4, 3, 4], minor: false, beat: 0.6, busy: 0.45, seed: 11 },
        Song::Bench => Score { bpm: 84.0, key: 5, chords: [0, 5, 3, 4, 0, 2, 3, 4], minor: false, beat: 0.25, busy: 0.25, seed: 23 },
        Song::Sunny => Score { bpm: 122.0, key: 7, chords: [0, 3, 4, 3, 0, 5, 3, 4], minor: false, beat: 1.0, busy: 0.5, seed: 37 },
        Song::Dusk => Score { bpm: 104.0, key: -3, chords: [0, 5, 2, 6, 0, 3, 5, 4], minor: true, beat: 0.7, busy: 0.35, seed: 51 },
        Song::Party => Score { bpm: 128.0, key: 2, chords: [0, 4, 5, 3, 3, 0, 1, 4], minor: false, beat: 1.0, busy: 0.6, seed: 67 },
        Song::Battle => Score { bpm: 138.0, key: -5, chords: [0, 0, 5, 6, 0, 3, 5, 6], minor: true, beat: 1.0, busy: 0.65, seed: 83 },
        Song::Race => Score { bpm: 146.0, key: 4, chords: [0, 0, 3, 4, 5, 3, 0, 4], minor: false, beat: 1.0, busy: 0.7, seed: 101 },
    }
}

/// Left and right, sixteen bars, joining up with itself.
pub fn song(which: Song) -> [Vec<f32>; 2] {
    let s = score(which);
    let beat = 60.0 / s.bpm;
    let bars = 16;
    let n = (beat * 4.0 * bars as f32 * RATE) as usize;
    let mut out = [vec![0.0_f32; n], vec![0.0_f32; n]];
    let mut wet = vec![0.0_f32; n];
    let mut r = Rng::new(s.seed);
    let steps = if s.minor { [0, 2, 3, 5, 7, 8, 10] } else { [0, 2, 4, 5, 7, 9, 11] };
    let pitch = |step: i32| s.key + steps[step.rem_euclid(7) as usize] + 12 * step.div_euclid(7);
    // Notes that ring past the end come round to the beginning.
    let mut put = |at: f32, long: f32, pan: f32, send: f32, f: &mut dyn FnMut(f32) -> f32| {
        let from = (at.max(0.0) * RATE) as usize;
        for i in 0..(long * RATE) as usize {
            let v = f(i as f32 / RATE);
            let k = (from + i) % n;
            out[0][k] += v * (1.0 - pan).min(1.0);
            out[1][k] += v * (1.0 + pan).min(1.0);
            wet[k] += v * send;
        }
    };
    let mallet = |f: f32, loud: f32| move |t: f32| ((t * f * TAU).sin() * (-t * 5.0).exp() + 0.28 * (t * f * 3.93 * TAU).sin() * (-t * 16.0).exp() + 0.1 * (t * f * 9.2 * TAU).sin() * (-t * 40.0).exp()) * loud * (t * 500.0).min(1.0);
    // A tune of two bars, said again with another ending: a a' b a'.
    let tune = |r: &mut Rng| -> Vec<(f32, i32)> {
        let mut at = 2 + r.below(3) as i32;
        (0..16).filter_map(|i| {
            let strong = i % 4 == 0;
            if !(strong && r.unit() < 0.85 || r.unit() < s.busy) { return None }
            at = (at + r.below(5) as i32 - 2).clamp(-1, 7);
            Some((i as f32 * 0.5, at))
        }).collect()
    };
    let (a, b) = (tune(&mut r), tune(&mut r));
    let mut end = a.clone();
    end.retain(|x| x.0 < 5.0);
    end.push((6.0, 0));
    let near = |step: i32, chord: i32| (0..3).map(|k| chord + k * 2).flat_map(|c| [c - 7, c, c + 7]).min_by_key(|c| (c - step).abs()).unwrap_or(step);
    for bar in 0..bars {
        let t0 = bar as f32 * 4.0 * beat;
        let chord = s.chords[bar % 8];
        // The first time round the tune waits for the second half, so it does not tire.
        let quiet = bar < 4;
        for (i, x) in [0.0, 1.5, 2.0, 3.5].into_iter().enumerate() {
            let f = note(pitch(chord + if i == 3 { 4 } else { 0 }) - 24);
            put(t0 + x * beat, 0.5, 0.0, 0.0, &mut |t| ((t * f * TAU).sin() + 0.35 * (t * f * 2.0 * TAU).sin()) * (-t * 6.0).exp() * (t * 200.0).min(1.0) * 0.30);
        }
        for i in 0..8 {
            // Picked chords, off the beat a little louder: like a small guitar.
            let k = [0, 2, 4, 7, 4, 2, 4, 2][i];
            let f = note(pitch(chord + k));
            let swing = if i % 2 == 1 { 0.03 } else { 0.0 };
            let mut string: Vec<f32> = { let mut q = Rng::new(s.seed ^ (i as u64) << 8); (0..(RATE / f) as usize).map(|_| q.range(-1.0, 1.0)).collect() };
            let (mut at, len) = (0, string.len());
            let loud = if i % 2 == 1 { 0.13 } else { 0.10 };
            put(t0 + (i as f32 * 0.5 + swing) * beat, 0.9, -0.35, 0.25, &mut |t| {
                let v = string[at];
                string[at] = (v + string[(at + 1) % len]) * 0.497;
                at = (at + 1) % len;
                v * loud * (1.0 - t / 0.9)
            });
        }
        if s.beat < 0.8 || bar % 8 >= 4 {
            for k in 0..3 {
                let f = note(pitch(chord + k * 2) - 12);
                let long = 4.0 * beat + 0.4;
                put(t0, long, 0.3 * (k as f32 - 1.0), 0.4, &mut |t| ((t * f * TAU).sin() + (t * f * 1.004 * TAU).sin() + 0.2 * (t * f * 2.0 * TAU).sin()) * (t / 0.5).min(1.0) * ((long - t) / 0.5).min(1.0) * 0.035);
            }
        }
        if !quiet && bar % 2 == 0 {
            let line = match bar / 2 % 4 { 0 => &a, 2 => &b, _ => &end };
            for (x, step) in line {
                let c = s.chords[(bar + (*x >= 4.0) as usize) % 8];
                let step = if x.fract() == 0.0 { near(*step, c) } else { *step };
                let f = note(pitch(step + 7));
                put(t0 + (x + if x.fract() > 0.0 { 0.05 } else { 0.0 }) * beat, 1.1, 0.25, 0.5, &mut mallet(f, 0.21));
            }
        }
        if s.beat > 0.0 {
            for x in [0.0, 2.0] { put(t0 + x * beat, 0.25, 0.0, 0.0, &mut |t| ((42.0 * t + 5.0 * (1.0 - (-t * 30.0).exp())) * TAU).sin() * (-t * 14.0).exp() * 0.42 * s.beat); }
            for x in [1.0, 3.0] {
                let mut q = Rng::new(bar as u64 * 7 + x as u64);
                let mut last = 0.0;
                put(t0 + x * beat, 0.14, 0.1, 0.35, &mut |t| { let v = q.range(-1.0, 1.0); let d = v - last; last = v; d * (-t * 38.0).exp() * 0.13 * s.beat });
            }
            for i in 0..8 {
                let mut q = Rng::new(bar as u64 * 31 + i);
                let (mut last, loud) = (0.0, if i % 2 == 1 { 0.05 } else { 0.028 });
                put(t0 + i as f32 * 0.5 * beat, 0.05, -0.2, 0.1, &mut |t| { let v = q.range(-1.0, 1.0); let d = v - last; last = v; d * (-t * 90.0).exp() * loud * (0.4 + s.beat) });
            }
        }
    }
    room(&wet, &mut out);
    for side in &mut out { for v in side.iter_mut() { *v = (*v * 1.15).tanh() } }
    out
}

/// A small room around it. Goes round twice, so the end echoes into the beginning.
fn room(wet: &[f32], out: &mut [Vec<f32>; 2]) {
    for (side, lens) in [[1117, 1361, 1559, 1693], [1151, 1319, 1601, 1741]].into_iter().enumerate() {
        for len in lens {
            let (mut line, mut soft, mut at) = (vec![0.0_f32; len], 0.0_f32, 0);
            for round in 0..2 {
                for (i, w) in wet.iter().enumerate() {
                    let v = line[at];
                    soft += (v - soft) * 0.45;
                    line[at] = w + soft * 0.74;
                    at = (at + 1) % len;
                    if round == 1 { out[side][i] += v * 0.13 }
                }
            }
        }
    }
}

/// A WAV file of one or more channels.
pub fn wav(sides: &[&[f32]]) -> Vec<u8> {
    let (n, len) = (sides.len() as u32, sides.first().map_or(0, |s| s.len()) as u32);
    let mut out = Vec::with_capacity(44 + (n * len * 2) as usize);
    out.extend(b"RIFF");
    out.extend((36 + n * len * 2).to_le_bytes());
    out.extend(b"WAVEfmt \x10\0\0\0\x01\0");
    out.extend((n as u16).to_le_bytes());
    out.extend((RATE as u32).to_le_bytes());
    out.extend((RATE as u32 * n * 2).to_le_bytes());
    out.extend((n as u16 * 2).to_le_bytes());
    out.extend(16_u16.to_le_bytes());
    out.extend(b"data");
    out.extend((n * len * 2).to_le_bytes());
    for i in 0..len as usize { for s in sides { out.extend(((s[i].clamp(-1.0, 1.0) * 32_000.0) as i16).to_le_bytes()) } }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sound_can_be_heard_and_none_is_too_loud() {
        for c in Clip::ALL {
            let s = clip(c);
            let top = s.iter().fold(0.0_f32, |a, b| a.max(b.abs()));
            assert!(s.iter().all(|v| v.is_finite()) && top > 0.1 && top <= 1.0, "{c:?}: {top}");
        }
        let m = clip(Clip::Motor);
        assert!((m[0] - m[m.len() - 1]).abs() < 0.12, "the motor loop joins up");
    }

    #[test]
    fn songs_are_long_steady_and_join_up() {
        std::thread::scope(|t| for s in Song::ALL {
            t.spawn(move || {
                let [l, r] = song(s);
                assert!(l.len() as f32 / RATE > 25.0 && l.len() == r.len());
                let loud = |v: &[f32]| (v.iter().map(|x| x * x).sum::<f32>() / v.len() as f32).sqrt();
                let parts: Vec<f32> = l.chunks(l.len() / 8).filter(|c| c.len() > 1000).map(loud).collect();
                assert!(parts.iter().all(|p| *p > 0.02 && *p < 0.35), "{s:?}: {parts:?}");
                assert!((l[0] - l[l.len() - 1]).abs() < 0.2, "{s:?} jumps where it starts again");
            });
        });
        // For listening to: GAPWORKS_TUNES=folder cargo test songs
        if let Ok(to) = std::env::var("GAPWORKS_TUNES") {
            for s in Song::ALL { let [l, r] = song(s); std::fs::write(format!("{to}/{s:?}.wav"), wav(&[&l, &r])).unwrap() }
            for c in Clip::ALL { std::fs::write(format!("{to}/{c:?}.wav"), wav(&[&clip(c)])).unwrap() }
        }
    }
}
