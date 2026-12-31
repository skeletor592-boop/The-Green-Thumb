//! Making sound out of nothing: noise, strings, struck things, and throats. Everything the
//! game plays is drawn here, a sample at a time, onto a [`Tape`]. There are no recordings.

use std::f32::consts::{PI, TAU};

pub const RATE: u32 = 32_000;
const R: f32 = RATE as f32;

/// Small, quick chance; the same seed makes the same sound.
#[derive(Clone)]
pub struct Dice(u32);

impl Dice {
    pub fn new(seed: u32) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9) ^ 0x5bd1_e995 | 1)
    }
    pub fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / 16_777_216.0
    }
    pub fn both(&mut self) -> f32 {
        self.unit() * 2.0 - 1.0
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }
}

/// A filter that gives low, band and high at once, and can be swept.
#[derive(Clone, Copy, Default)]
pub struct Filter {
    a: f32,
    b: f32,
}

impl Filter {
    pub fn run(&mut self, x: f32, hz: f32, q: f32) -> (f32, f32, f32) {
        let g = (PI * (hz / R).clamp(0.0002, 0.47)).tan();
        let k = 1.0 / q.max(0.3);
        let h = 1.0 / (1.0 + g * (g + k));
        let v3 = x - self.b;
        let v1 = h * (self.a + g * v3);
        let v2 = self.b + g * v1;
        self.a = 2.0 * v1 - self.a;
        self.b = 2.0 * v2 - self.b;
        (v2, v1 * k, x - k * v1 - v2)
    }
}

/// A saw without the edge that folds back.
pub fn saw(p: f32, step: f32) -> f32 {
    let blep = if p < step {
        let t = p / step;
        t + t - t * t - 1.0
    } else if p > 1.0 - step {
        let t = (p - 1.0) / step;
        t * t + t + t + 1.0
    } else {
        0.0
    };
    2.0 * p - 1.0 - blep
}

/// Up in `a` seconds, and away by half every `half`.
pub fn pluck(t: f32, a: f32, half: f32) -> f32 {
    (t / a.max(1e-4)).min(1.0) * 0.5f32.powf((t - a).max(0.0) / half)
}
/// Up, held, and down again.
pub fn swell(t: f32, long: f32, up: f32, down: f32) -> f32 {
    let s = |x: f32| { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) };
    s(t / up.max(1e-4)) * s((long - t) / down.max(1e-4))
}
/// From one to the other as the ear counts it.
pub fn slide(a: f32, b: f32, k: f32) -> f32 {
    a * (b / a).powf(k.clamp(0.0, 1.0))
}
/// Reads a line drawn through points.
pub fn along(line: &[(f32, f32)], t: f32) -> f32 {
    let Some(i) = line.iter().position(|p| p.0 > t) else { return line.last().map_or(0.0, |p| p.1) };
    if i == 0 {
        return line[0].1;
    }
    let (a, b) = (line[i - 1], line[i]);
    let k = (t - a.0) / (b.0 - a.0).max(1e-5);
    a.1 + (b.1 - a.1) * k * k * (3.0 - 2.0 * k)
}

/// Where the mouth is: the first three of its hollows, in hertz.
pub type Mouth = [f32; 3];
pub const AH: Mouth = [730.0, 1090.0, 2440.0];
pub const OH: Mouth = [500.0, 860.0, 2410.0];
pub const OO: Mouth = [310.0, 870.0, 2240.0];
pub const EE: Mouth = [290.0, 2290.0, 3010.0];
pub const EH: Mouth = [540.0, 1840.0, 2480.0];
pub const UR: Mouth = [470.0, 1190.0, 1520.0];

pub struct Throat<'a> {
    /// Hertz, by seconds.
    pub pitch: &'a [(f32, f32)],
    pub mouths: &'a [(f32, Mouth)],
    /// How large the head is: 1 is someone; more is worse.
    pub size: f32,
    /// How torn it is, how much of it is air, and how it shakes.
    pub rough: f32,
    pub air: f32,
    pub shake: (f32, f32),
}

/// What sound is put down on.
#[derive(Clone)]
pub struct Tape {
    pub s: Vec<f32>,
    pub dice: Dice,
}

impl Tape {
    pub fn new(secs: f32, seed: u32) -> Self {
        Self { s: vec![0.0; (secs * R) as usize], dice: Dice::new(seed) }
    }

    fn span(&self, at: f32, long: f32) -> std::ops::Range<usize> {
        let from = ((at.max(0.0) * R) as usize).min(self.s.len());
        from..((from as f32 + long * R) as usize).min(self.s.len())
    }

    /// Anything at all, by seconds since it began.
    pub fn put(&mut self, at: f32, long: f32, mut f: impl FnMut(f32, &mut Dice) -> f32) -> &mut Self {
        let span = self.span(at, long);
        for (n, i) in span.enumerate() {
            self.s[i] += f(n as f32 / R, &mut self.dice);
        }
        self
    }

    /// Air: noise heard through a gap that moves from one pitch to another.
    pub fn air(&mut self, at: f32, long: f32, hz: (f32, f32), q: f32, up: f32, half: f32, gain: f32) -> &mut Self {
        let mut f = Filter::default();
        self.put(at, long, |t, d| f.run(d.both(), slide(hz.0, hz.1, t / long), q).1 * pluck(t, up, half) * swell(t, long, 1e-3, 0.02) * gain * 1.6)
    }

    /// A swell of air: up to the middle, and past.
    pub fn whoosh(&mut self, at: f32, long: f32, hz: (f32, f32, f32), q: f32, peak: f32, gain: f32) -> &mut Self {
        let (mut f, mut g) = (Filter::default(), Filter::default());
        self.put(at, long, |t, d| {
            let k = t / long;
            let c = if k < peak { slide(hz.0, hz.1, k / peak) } else { slide(hz.1, hz.2, (k - peak) / (1.0 - peak)) };
            let e = if k < peak { (k / peak).powi(3) } else { (1.0 - (k - peak) / (1.0 - peak)).powi(2) };
            let x = d.both();
            (f.run(x, c, q).1 + g.run(x, c * 2.7, q * 1.4).1 * 0.35) * e * gain * 1.8
        })
    }

    /// A low blow: a sine that falls.
    pub fn thump(&mut self, at: f32, hz: (f32, f32), fall: f32, half: f32, gain: f32) -> &mut Self {
        let mut p = 0.0f32;
        let long = half * 9.0;
        self.put(at, long, |t, _| {
            let f = hz.1 + (hz.0 - hz.1) * (-t / fall).exp();
            p = (p + f / R).fract();
            (p * TAU).sin() * pluck(t, 0.0015, half) * swell(t, long, 1e-4, 0.03) * gain
        })
    }

    /// Something struck that rings: how high each part is, how loud, and how long to halve.
    pub fn ring(&mut self, at: f32, hz: f32, parts: &[(f32, f32, f32)], gain: f32) -> &mut Self {
        for &(ratio, loud, half) in parts {
            let f = hz * ratio;
            if f > R * 0.46 {
                continue;
            }
            let start = self.dice.unit() * 0.4;
            let long = (half * 9.0).min(9.0);
            // Two turning things made one, without asking for a sine each time.
            let w = TAU * f / R;
            let (mut y1, mut y2, c) = ((start * TAU - w).sin(), (start * TAU - 2.0 * w).sin(), 2.0 * w.cos());
            let fade = 0.5f32.powf(1.0 / (half * R));
            let mut e = loud * gain;
            let span = self.span(at, long);
            for (n, i) in span.enumerate() {
                let y = c * y1 - y2;
                (y2, y1) = (y1, y);
                self.s[i] += y * e * (n as f32 / 24.0).min(1.0);
                e *= fade;
            }
        }
        self
    }

    /// Many small breakings: embers, gristle, gravel, rain.
    pub fn grains(&mut self, at: f32, long: f32, many: u32, hz: (f32, f32), half: (f32, f32), gain: f32) -> &mut Self {
        for _ in 0..many {
            let k = self.dice.unit();
            let (f, h) = (slide(hz.0, hz.1, self.dice.unit()), self.dice.range(half.0, half.1));
            let g = self.dice.unit().powi(2) * gain;
            let mut s = Filter::default();
            self.put(at + k * long, h * 7.0, |t, d| s.run(if t < 0.0012 { 1.0 } else { d.both() * 0.6 }, f, 3.0).1 * pluck(t, 0.0003, h) * g * 1.8);
        }
        self
    }

    /// A saw or a few, through a filter: brass, engines, a drone.
    pub fn growl(&mut self, at: f32, long: f32, hz: (f32, f32), cut: (f32, f32), wide: f32, env: (f32, f32), gain: f32) -> &mut Self {
        let mut p = [0.0f32, 0.31, 0.67];
        let mut f = Filter::default();
        self.put(at, long, |t, _| {
            let k = t / long;
            let base = slide(hz.0, hz.1, k);
            let mut x = 0.0;
            for (i, p) in p.iter_mut().enumerate() {
                let step = base * (1.0 + (i as f32 - 1.0) * wide) / R;
                *p = (*p + step).fract();
                x += saw(*p, step);
            }
            f.run(x * 0.4, slide(cut.0, cut.1, k), 0.9).0 * swell(t, long, env.0, env.1) * gain
        })
    }

    /// Something with a mouth.
    pub fn throat(&mut self, at: f32, long: f32, v: &Throat, up: f32, down: f32, gain: f32) -> &mut Self {
        let mut hollows = [Filter::default(); 4];
        let (mut p, mut odd, mut wander, mut wob) = (0.0f32, false, 0.0f32, self.dice.unit());
        let start = self.dice.unit();
        self.put(at, long, |t, d| {
            wander += (d.both() - wander) * 0.012;
            wob = (wob + v.shake.0 / R).fract();
            let hz = along(v.pitch, t) * (1.0 + wander * v.rough * 3.2 + (wob * TAU).sin() * v.shake.1);
            let step = hz / R;
            p += step;
            if p >= 1.0 {
                p -= 1.0;
                odd = !odd;
            }
            // The cords: open, shut hard. Torn ones only shut properly every other time.
            let open = if p < 0.62 { (p / 0.62 * PI).sin().powi(2) } else { 0.0 };
            let cords = (open - 0.32 + saw(p, step) * 0.30) * if odd { 1.0 - v.rough * 0.75 } else { 1.0 };
            let hiss = d.both() * v.air * (0.35 + open * 0.65);
            let x = cords * (1.0 - v.air * 0.7) + hiss;
            let m = |i: usize| {
                let k = v.mouths.iter().position(|m| m.0 > t).unwrap_or(v.mouths.len());
                let (a, b) = (v.mouths[k.saturating_sub(1)], v.mouths[k.min(v.mouths.len() - 1)]);
                let u = ((t - a.0) / (b.0 - a.0).max(1e-4)).clamp(0.0, 1.0);
                (a.1[i] + (b.1[i] - a.1[i]) * u) / v.size
            };
            let y = hollows[0].run(x, m(0), 7.0).1 + hollows[1].run(x, m(1), 9.0).1 * 0.75 + hollows[2].run(x, m(2), 11.0).1 * 0.45 + hollows[3].run(x, 3500.0 / v.size, 9.0).1 * 0.26 + x * 0.05;
            let y = (y * (1.6 + v.rough * 3.0)).tanh() * 0.72;
            y * swell(t, long, up, down) * gain * (1.0 - 0.10 * start)
        })
    }

    // ---- what is done to all of it ---

    pub fn low(&mut self, hz: f32) -> &mut Self {
        let mut f = Filter::default();
        self.s.iter_mut().for_each(|x| *x = f.run(*x, hz, 0.7).0);
        self
    }
    pub fn high(&mut self, hz: f32) -> &mut Self {
        let mut f = Filter::default();
        self.s.iter_mut().for_each(|x| *x = f.run(*x, hz, 0.7).2);
        self
    }
    /// Lifts what is near this pitch.
    pub fn lift(&mut self, hz: f32, q: f32, by: f32) -> &mut Self {
        let mut f = Filter::default();
        self.s.iter_mut().for_each(|x| *x += f.run(*x, hz, q).1 * by);
        self
    }
    pub fn drive(&mut self, k: f32) -> &mut Self {
        self.s.iter_mut().for_each(|x| *x = (*x * k).tanh());
        self
    }
    /// A few near walls.
    pub fn room(&mut self, secs: f32, wet: f32) -> &mut Self {
        let dry = self.s.clone();
        for (k, ms) in [23.1f32, 31.7, 41.3, 47.9].into_iter().enumerate() {
            let n = (ms * 0.001 * R * (0.6 + secs * 0.6)) as usize;
            let back = 0.001f32.powf(n as f32 / R / secs);
            let mut line = vec![0.0f32; n];
            let mut low = 0.0;
            for (i, x) in dry.iter().enumerate() {
                let y = line[i % n];
                low += (y - low) * 0.45;
                line[i % n] = x + low * back;
                self.s[i] += y * wet * if k % 2 == 0 { 0.5 } else { -0.5 };
            }
        }
        self
    }
    pub fn turned(&mut self) -> &mut Self {
        self.s.reverse();
        self
    }
    pub fn mix(&mut self, other: &Tape, at: f32, gain: f32) -> &mut Self {
        let from = (at * R) as usize;
        for (i, x) in other.s.iter().enumerate() {
            if let Some(y) = self.s.get_mut(from + i) {
                *y += x * gain;
            }
        }
        self
    }

    /// The end laid over the beginning, so that it can go round without a seam.
    pub fn looped(mut self, over: f32) -> Self {
        let n = (over * R) as usize;
        let keep = self.s.len() - n;
        for i in 0..n {
            let k = i as f32 / n as f32;
            self.s[i] = self.s[i] * k.sqrt() + self.s[keep + i] * (1.0 - k).sqrt();
        }
        self.s.truncate(keep);
        self
    }

    /// As loud as this at its loudest, with nothing left at the ends.
    pub fn done(&mut self, peak: f32) -> Vec<i16> {
        self.level(peak);
        while self.s.len() > 64 && self.s.last().is_some_and(|x| x.abs() < 0.0012) {
            self.s.pop();
        }
        let n = self.s.len();
        for i in 0..n.min(160) {
            self.s[n - 1 - i] *= i as f32 / 160.0;
        }
        self.ink()
    }
    pub fn level(&mut self, peak: f32) -> &mut Self {
        let middle = self.s.iter().sum::<f32>() / self.s.len().max(1) as f32;
        let most = self.s.iter().fold(1e-6f32, |m, x| m.max((x - middle).abs()));
        self.s.iter_mut().for_each(|x| *x = (*x - middle) * peak / most);
        self
    }
    pub fn ink(&self) -> Vec<i16> {
        self.s.iter().map(|x| (x.clamp(-1.0, 1.0) * 32_767.0) as i16).collect()
    }
}

/// Hertz of a note, where 69 is the A everyone tunes to.
pub fn hertz(note: f32) -> f32 {
    440.0 * 2f32.powf((note - 69.0) / 12.0)
}
