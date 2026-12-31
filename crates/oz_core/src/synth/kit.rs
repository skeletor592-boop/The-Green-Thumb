//! The workbench: filters, struck things, blasts, throats and the places sound goes.
//!
//! Every tool states its level as what is heard (noise is measured after its filters), so a
//! sound is mixed by reading its recipe.

use super::SAMPLE_RATE;
use crate::rng::Rng;
use std::f32::consts::TAU;

const RATE: f32 = SAMPLE_RATE as f32;

/// An RBJ-cookbook biquad filter at a sample rate of `R`.
#[derive(Clone, Copy)]
pub struct Filter<const R: u32> {
    b: [f32; 3],
    a: [f32; 2],
    x: [f32; 2],
    y: [f32; 2],
}

/// A filter at the rate everything but the engines runs at.
pub type Biquad = Filter<SAMPLE_RATE>;

impl<const R: u32> Filter<R> {
    fn new(kind: u8, freq: f32, q: f32) -> Self {
        let w = TAU * freq.clamp(5.0, R as f32 * 0.45) / R as f32;
        let (sin, cos) = w.sin_cos();
        let alpha = sin / (2.0 * q);
        let (b, a0, a) = match kind {
            // Low-pass.
            0 => ([(1.0 - cos) / 2.0, 1.0 - cos, (1.0 - cos) / 2.0], 1.0 + alpha, [-2.0 * cos, 1.0 - alpha]),
            // High-pass.
            1 => ([(1.0 + cos) / 2.0, -(1.0 + cos), (1.0 + cos) / 2.0], 1.0 + alpha, [-2.0 * cos, 1.0 - alpha]),
            // Band-pass (constant peak gain).
            _ => ([alpha, 0.0, -alpha], 1.0 + alpha, [-2.0 * cos, 1.0 - alpha]),
        };
        Self { b: b.map(|v| v / a0), a: a.map(|v| v / a0), x: [0.0; 2], y: [0.0; 2] }
    }

    pub fn lowpass(freq: f32) -> Self {
        Self::new(0, freq, 0.707)
    }

    pub fn highpass(freq: f32) -> Self {
        Self::new(1, freq, 0.707)
    }

    pub fn bandpass(freq: f32, q: f32) -> Self {
        Self::new(2, freq, q)
    }

    /// Moves a running filter without a click.
    pub fn tune(&mut self, to: Self) {
        (self.b, self.a) = (to.b, to.a);
    }

    pub fn run(&mut self, x: f32) -> f32 {
        let y = self.b[0] * x + self.b[1] * self.x[0] + self.b[2] * self.x[1] - self.a[0] * self.y[0] - self.a[1] * self.y[1];
        self.x = [x, self.x[0]];
        self.y = [y, self.y[0]];
        y
    }
}

pub fn low(freq: f32) -> Biquad {
    Biquad::lowpass(freq)
}

pub fn high(freq: f32) -> Biquad {
    Biquad::highpass(freq)
}

pub fn band(freq: f32, q: f32) -> Biquad {
    Biquad::bandpass(freq, q)
}

/// A way of ringing: Hz, seconds to die away (to a third), level.
pub type Mode = (f32, f32, f32);

/// A sound being made, and the dice it is made with.
pub struct Tape {
    pub s: Vec<f32>,
    pub rng: Rng,
    /// Everything pitched is multiplied by this: takes differ a little.
    pub tone: f32,
}

impl Tape {
    pub fn new(seed: u64, tone: f32) -> Self {
        Self { s: Vec::new(), rng: Rng::new(seed), tone }
    }

    /// Mixes in `f(seconds since)` from `at` for `seconds`.
    pub fn add(&mut self, at: f32, seconds: f32, mut f: impl FnMut(f32) -> f32) {
        let (from, count) = ((at.max(0.0) * RATE) as usize, (seconds * RATE) as usize);
        if self.s.len() < from + count {
            self.s.resize(from + count, 0.0);
        }
        for (i, s) in self.s[from..from + count].iter_mut().enumerate() {
            *s += f(i as f32 / RATE);
        }
    }

    /// Noise through `filters`, as loud as `gain` says whatever they leave of it.
    fn noise(&mut self, seconds: f32, filters: &[Biquad]) -> Vec<f32> {
        let mut chain = filters.to_vec();
        // (Run in first, so that it starts at its full level.)
        let settle = 600;
        let mut out: Vec<f32> = (0..(seconds * RATE) as usize + settle)
            .map(|_| {
                let x = self.rng.range(-1.0, 1.0);
                chain.iter_mut().fold(x, |x, f| f.run(x))
            })
            .collect();
        out.drain(..settle);
        let rms = (out.iter().map(|x| x * x).sum::<f32>() / out.len().max(1) as f32).sqrt().max(1e-5);
        for x in &mut out {
            *x *= 0.35 / rms;
        }
        out
    }

    /// A burst of noise: `attack` seconds up, then dying away with `tau`.
    pub fn burst(&mut self, at: f32, attack: f32, tau: f32, filters: &[Biquad], gain: f32) {
        let seconds = attack + tau * 7.0;
        // Measured over enough of it to be fair to low rumbles.
        let noise = self.noise(seconds.max(0.12), filters);
        let mut n = 0;
        self.add(at, seconds, |t| {
            n += 1;
            let envelope = if t < attack { t / attack.max(1e-5) } else { (-(t - attack) / tau).exp() };
            noise.get(n - 1).copied().unwrap_or(0.0) * envelope * gain
        });
    }

    /// Noise that swells and fades over `seconds` while its colour slides from one pitch to
    /// another: cloth, air, a thing going past. `peak`: when it is loudest, 0..1.
    pub fn swish(&mut self, at: f32, seconds: f32, freq: (f32, f32), q: f32, peak: f32, gain: f32) {
        let mut filter = band(freq.0, q);
        let mut rng = self.rng.fork();
        // What a band lets through goes with how wide it is.
        let level = gain * 0.5;
        let mut n = 0u32;
        self.add(at, seconds, |t| {
            let k = t / seconds;
            if n % 32 == 0 {
                filter.tune(band(freq.0 * (freq.1 / freq.0).powf(k), q));
            }
            n += 1;
            let wide = (q * RATE / 2.0 / (freq.0 * (freq.1 / freq.0).powf(k))).sqrt();
            let envelope = if k < peak { (k / peak).powi(2) } else { ((1.0 - k) / (1.0 - peak)).powi(2) };
            filter.run(rng.range(-1.0, 1.0)) * envelope * level * wide.min(14.0)
        });
    }

    /// A falling sine: the body of a bang.
    pub fn thump(&mut self, at: f32, from: f32, to: f32, tau: f32, gain: f32) {
        let (from, to) = (from * self.tone, to * self.tone);
        let mut phase = 0.0f32;
        self.add(at, tau * 6.0, |t| {
            phase += (to + (from - to) * (-t / (tau * 0.45)).exp()) / RATE;
            (phase * TAU).sin() * (t / 0.0015).min(1.0) * (-t / tau).exp() * gain
        });
    }

    /// A blast wave: straight up, down through nothing in `width` seconds, a softer pull after.
    pub fn blast(&mut self, at: f32, width: f32, gain: f32) {
        self.add(at, width * 9.0, |t| {
            let u = t / width;
            (1.0 - u) * (-u * 0.9).exp() * (t * RATE).min(1.0) * gain
        });
    }

    /// Something struck: it rings its `modes` (never quite in step), and the harder what hit
    /// it (`hard`, Hz), the more of the high ones.
    pub fn ring(&mut self, at: f32, modes: &[Mode], hard: f32, gain: f32) {
        for &(hz, tau, level) in modes {
            let hz = hz * self.tone * self.rng.range(0.985, 1.015);
            let level = level * gain * self.rng.range(0.75, 1.1) / (1.0 + (hz / hard).powi(2));
            if hz > RATE * 0.45 || level < 0.002 {
                continue;
            }
            // Two halves a hair apart beat, as real plates do.
            let (other, turn) = (hz * self.rng.range(1.002, 1.008), self.rng.range(0.0, TAU));
            self.add(at, tau * 6.0, |t| ((t * TAU * hz).sin() + 0.5 * (t * TAU * other + turn).sin() * (t * 900.0).min(1.0)) * (t * 4000.0).min(1.0) * (-t / tau).exp() * level * 0.7);
        }
    }

    /// Many little ticks over `spread` seconds: grit, sparks, chips, parts moving.
    pub fn grains(&mut self, at: f32, spread: f32, count: usize, freq: (f32, f32), gain: f32) {
        for _ in 0..count {
            let when = at + self.rng.unit().powf(1.4) * spread;
            let hz = freq.0 * (freq.1 / freq.0).powf(self.rng.unit());
            let (tau, level) = (self.rng.range(0.0008, 0.0035), gain * self.rng.range(0.25, 1.0));
            let (mut filter, mut rng) = (band(hz, 2.2), self.rng.fork());
            self.add(when, tau * 7.0, |t| filter.run(rng.range(-1.0, 1.0)) * (-t / tau).exp() * level * 3.0);
        }
    }

    /// A click of metal on metal, small parts: `size` 1 is a rifle's bolt, 2 half as high.
    pub fn click(&mut self, at: f32, size: f32, gain: f32) {
        self.burst(at, 0.0002, 0.0022, &[high(1800.0 / size), low(9000.0)], 0.8 * gain);
        let modes = [(1450.0, 0.011, 0.5), (2380.0, 0.014, 0.55), (3610.0, 0.010, 0.45), (5270.0, 0.007, 0.3), (7600.0, 0.004, 0.2)].map(|(hz, tau, g): Mode| (hz / size, tau * size.sqrt(), g));
        self.ring(at, &modes, 6000.0, 0.55 * gain);
        self.thump(at, 420.0 / size, 210.0 / size, 0.006, 0.4 * gain);
    }

    /// Metal sliding along metal.
    pub fn slide(&mut self, at: f32, seconds: f32, freq: f32, gain: f32) {
        self.swish(at, seconds, (freq, freq * 1.35), 1.6, 0.6, gain * 0.7);
        self.grains(at, seconds, (seconds * 160.0) as usize, (freq, freq * 2.6), gain * 0.35);
    }

    /// Something soft and heavy coming down.
    pub fn thud(&mut self, at: f32, freq: f32, tau: f32, gain: f32) {
        self.burst(at, 0.003, tau, &[low(freq * 2.6), high(freq * 0.4)], 0.8 * gain);
        self.thump(at, freq, freq * 0.55, tau, 0.7 * gain);
    }

    /// A tone made the way a mallet instrument makes it: a fundamental, its octave and a bright
    /// tick that is gone at once.
    pub fn mallet(&mut self, at: f32, hz: f32, tau: f32, gain: f32) {
        self.add(at, tau * 6.0, |t| {
            let body = (t * TAU * hz).sin() + 0.28 * (t * TAU * hz * 2.0).sin() * (-t / tau * 1.5).exp() + 0.22 * (t * TAU * hz * 3.93).sin() * (-t / 0.03).exp();
            body * (t * 700.0).min(1.0) * (-t / tau).exp() * gain * 0.7
        });
    }

    /// A bell: tones that do not agree.
    pub fn bell(&mut self, at: f32, hz: f32, tau: f32, gain: f32) {
        let modes = [(0.5, 1.2, 0.3), (1.0, 1.0, 0.8), (1.19, 0.7, 0.3), (1.5, 0.6, 0.25), (2.0, 0.55, 0.45), (2.74, 0.35, 0.25), (3.76, 0.22, 0.2), (5.4, 0.1, 0.12)];
        self.add(at, tau * 6.0, |t| modes.iter().map(|&(k, life, g): &Mode| (t * TAU * hz * k).sin() * (-t / (tau * life)).exp() * g).sum::<f32>() * (t * 1500.0).min(1.0) * gain * 0.6);
    }

    /// Brass: a stack of overtones that opens as it is blown, a few players never quite together.
    pub fn brass(&mut self, at: f32, seconds: f32, hz: f32, bright: f32, gain: f32) {
        for player in 0..3 {
            let (late, off) = (self.rng.range(0.0, 0.018), 1.0 + (player as f32 - 1.0) * 0.0035);
            let turn = self.rng.range(0.0, 1.0);
            let mut phase = turn;
            self.add(at + late, seconds, |t| {
                let blow = (t / 0.06).min(1.0) * ((seconds - t) / 0.22).clamp(0.0, 1.0);
                let push = blow * (0.75 + 0.25 * (-(t / 0.12)).exp());
                // Lipped up to the note, then a slow shake.
                let bend = 1.0 - 0.02 * (-t / 0.025).exp() + 0.003 * (t * TAU * 5.2 + turn).sin() * (t * 2.0).min(1.0);
                phase = (phase + hz * off * bend / RATE).fract();
                let open = bright * push;
                let mut x = 0.0;
                for n in 1..=9 {
                    if hz * n as f32 > 12_000.0 {
                        break;
                    }
                    x += (phase * TAU * n as f32).sin() * open.powf((n - 1) as f32 * 0.55) / (n as f32).sqrt();
                }
                x * blow * gain * 0.2
            });
        }
    }

    /// Pushes everything into its own ceiling: louder, thicker, never over 1.
    pub fn drive(&mut self, by: f32) {
        for s in &mut self.s {
            *s = (*s * by).tanh();
        }
    }

    /// Runs the whole of it through a filter.
    pub fn through(&mut self, mut filter: Biquad) {
        for s in &mut self.s {
            *s = filter.run(*s);
        }
    }
}

/// A voice box: a buzzing cord pushed through a throat.
pub struct Throat {
    pub seconds: f32,
    /// Pitch over its life (even steps).
    pub pitch: &'static [f32],
    /// How the mouth moves: the throat's three resonances over its life.
    pub mouth: &'static [[f32; 3]],
    /// Breath against voice, 0..1.
    pub breath: f32,
    /// How broken the cord is: it skips, growls and wavers.
    pub rasp: f32,
    pub attack: f32,
    pub release: f32,
}

/// A value from evenly spaced ones, `k` from 0 to 1.
fn along(points: &[f32], k: f32) -> f32 {
    let at = k.clamp(0.0, 1.0) * (points.len() - 1) as f32;
    let i = (at as usize).min(points.len().saturating_sub(2));
    let next = points[(i + 1).min(points.len() - 1)];
    points[i] + (next - points[i]) * (at - i as f32)
}

impl Tape {
    /// Speaks. The cord snaps shut once a turn, which is what a throat rings with.
    pub fn speak(&mut self, at: f32, throat: &Throat, gain: f32) {
        let tone = self.tone;
        let mut rng = self.rng.fork();
        let mut rings: Vec<[Biquad; 2]> = (0..3).map(|_| [band(500.0, 6.0); 2]).collect();
        let (mut phase, mut wobble, mut strong, mut breath, mut n) = (0.0f32, 0.0f32, 1.0f32, 0.0f32, 0u32);
        let mut top = band(3600.0, 2.0);
        self.add(at, throat.seconds, |t| {
            let k = t / throat.seconds;
            if n % 64 == 0 {
                for (i, pair) in rings.iter_mut().enumerate() {
                    let points: Vec<f32> = throat.mouth.iter().map(|m| m[i]).collect();
                    let hz = along(&points, k);
                    for f in pair {
                        f.tune(band(hz, 5.0 + i as f32 * 2.0));
                    }
                }
                wobble += (rng.range(-1.0, 1.0) - wobble) * 0.2;
            }
            n += 1;
            phase += along(throat.pitch, k) * tone * (1.0 + wobble * 0.12 * throat.rasp) / RATE;
            if phase >= 1.0 {
                phase -= 1.0;
                // Every other turn of a torn cord is weak: that is the growl in a voice.
                strong = if strong > 0.8 { 1.0 - throat.rasp * rng.range(0.3, 0.95) } else { 1.0 };
            }
            let cord = if phase < 0.6 { (phase / 0.6 * std::f32::consts::PI).sin().powi(2) } else { 0.0 } - if (0.55..0.63).contains(&phase) { 0.9 } else { 0.0 };
            breath += (rng.range(-1.0, 1.0) - breath) * 0.7;
            let source = cord * strong * (1.0 - throat.breath) + breath * throat.breath * (0.35 + 0.65 * (phase < 0.6) as u8 as f32) * 1.6;
            let voiced: f32 = rings.iter_mut().zip([1.0, 0.75, 0.45]).map(|(pair, g)| pair.iter_mut().fold(source, |x, f| f.run(x)) * g).sum::<f32>() + top.run(source) * 0.16;
            let envelope = (t / throat.attack).min(1.0) * ((throat.seconds - t) / throat.release).clamp(0.0, 1.0);
            voiced * envelope * gain * 3.0
        });
    }

    /// Everything so far, through a cheap loudspeaker in a dented box.
    pub fn speaker(&mut self, crush: f32) {
        let (mut a, mut b, mut c) = (high(260.0), low(3800.0), band(1500.0, 1.2));
        let (mut held, mut n) = (0.0f32, 0u32);
        for s in &mut self.s {
            // It only keeps up now and then.
            if n % (1 + (crush * 5.0) as u32) == 0 {
                held = *s;
            }
            n += 1;
            let x = b.run(a.run(held));
            *s = ((x + c.run(x) * 0.8) * (1.5 + crush * 2.0)).tanh() * 0.8 + *s * 0.25;
        }
    }
}

/// Where a sound goes once it is made: what comes back, and when.
pub struct Place {
    /// Seconds until the first of it is back, and until it has died away (to a thousandth).
    pub first: f32,
    pub last: f32,
    /// Where it is cut off at the start and at the end: air and grass eat the top first.
    pub bright: (f32, f32),
    /// And below: small rooms have no bottom.
    pub floor: f32,
    /// How many walls it comes off, in all.
    pub walls: usize,
    /// Straight echoes: seconds, level.
    pub slaps: &'static [(f32, f32)],
    /// How steeply it dies: above 1 it is mostly at the start.
    pub fall: f32,
}

/// Open country: a slow roll from the hills and the trees.
pub const FIELD: Place = Place { first: 0.035, last: 1.9, bright: (2600.0, 420.0), floor: 60.0, walls: 260, slaps: &[(0.21, 0.16), (0.46, 0.12), (0.83, 0.07)], fall: 0.8 };
/// Between houses: hard slaps, one after another.
pub const STREET: Place = Place { first: 0.012, last: 1.3, bright: (5200.0, 900.0), floor: 90.0, walls: 300, slaps: &[(0.048, 0.34), (0.095, 0.24), (0.17, 0.17), (0.29, 0.1)], fall: 1.0 };
/// Inside four walls.
pub const ROOM: Place = Place { first: 0.003, last: 0.62, bright: (6500.0, 1500.0), floor: 120.0, walls: 420, slaps: &[(0.007, 0.35), (0.013, 0.3), (0.021, 0.2)], fall: 1.1 };
/// A hall, for the band.
pub const HALL: Place = Place { first: 0.018, last: 2.4, bright: (4200.0, 900.0), floor: 110.0, walls: 700, slaps: &[(0.031, 0.2), (0.067, 0.15)], fall: 1.0 };
/// A long way off: nothing but what comes back.
pub const DISTANCE: Place = Place { first: 0.004, last: 2.3, bright: (1100.0, 260.0), floor: 45.0, walls: 300, slaps: &[(0.09, 0.5), (0.34, 0.3), (0.78, 0.18)], fall: 0.7 };

impl Place {
    /// What comes back of `dry`, for one ear. `by`: `dry` is only every so manyth sample (what is
    /// dull anyway is worked out at a half or a quarter of the rate).
    pub fn answer(&self, dry: &[f32], seed: u64, by: usize) -> Vec<f32> {
        let mut rng = Rng::new(seed);
        // (A filter set higher by as much comes out right at the lower rate.)
        let rate = RATE / by as f32;
        let up = by as f32;
        let count = dry.len() + (self.last * rate) as usize + 1;
        let mut out = vec![0.0f32; count];
        // The way back in stretches, each duller than the one before it.
        const STRETCHES: usize = 7;
        let each = self.walls / STRETCHES;
        for n in 0..STRETCHES {
            let share = |n: usize| self.first + (self.last - self.first) * (n as f32 / STRETCHES as f32).powi(2);
            let (from, to) = (share(n), share(n + 1));
            let k = (n as f32 + 0.5) / STRETCHES as f32;
            let cut = self.bright.0 * (self.bright.1 / self.bright.0).powf(k);
            let mut filters = [low(cut * up), low(cut * 1.4 * up), high(self.floor * up)];
            let heard: Vec<f32> = dry.iter().map(|x| filters.iter_mut().fold(*x, |x, f| f.run(x))).collect();
            for i in 0..each {
                let t = from + (to - from) * ((i as f32 + rng.unit()) / each as f32);
                // Even energy, whatever the length of the stretch.
                let level = (-6.9 * t / self.last * self.fall).exp() * ((to - from) / each as f32).sqrt() * 5.0;
                let sign = if rng.chance(0.5) { 1.0 } else { -1.0 };
                mix(&mut out, &heard, (t * rate) as usize, level * sign * rng.range(0.5, 1.0));
            }
        }
        let mut dull = low(self.bright.0 * 1.3 * up);
        let heard: Vec<f32> = dry.iter().map(|x| dull.run(*x)).collect();
        for &(t, level) in self.slaps {
            mix(&mut out, &heard, (t * rng.range(0.92, 1.08) * rate) as usize, level * rng.range(0.7, 1.0));
        }
        // It ends in silence, not at a wall.
        let fade = (0.15 * rate) as usize;
        for i in 0..fade.min(count) {
            out[count - 1 - i] *= i as f32 / fade as f32;
        }
        out
    }
}

/// Adds `what` to `to`, from sample `at`.
pub fn mix(to: &mut Vec<f32>, what: &[f32], at: usize, gain: f32) {
    if to.len() < at + what.len() {
        to.resize(at + what.len(), 0.0);
    }
    for (a, b) in to[at..].iter_mut().zip(what) {
        *a += b * gain;
    }
}

/// How loud it seems (dB): the loudest twentieth of a second, without what small speakers and
/// ears let go of.
pub fn loudness(samples: &[f32], rate: u32, channels: usize) -> f32 {
    let keep = 1.0 - (-TAU * 170.0 / rate as f32).exp();
    let window = ((rate as f32 * 0.05) as usize).max(1);
    let (mut slow, mut sum, mut most) = (0.0f32, 0.0f64, 0.0f64);
    let mut last = std::collections::VecDeque::with_capacity(window + 1);
    for frame in samples.chunks(channels) {
        let x = frame.iter().sum::<f32>() / channels as f32;
        slow += (x - slow) * keep;
        let e = f64::from((x - slow).powi(2));
        sum += e;
        last.push_back(e);
        if last.len() > window {
            sum -= last.pop_front().unwrap_or(0.0);
        }
        most = most.max(sum);
    }
    10.0 * ((most / window as f64).max(1e-12) as f32).log10()
}
