//! Who plays the music: each instrument drawn once at a few pitches, and played from there.

use crate::tone::{AH, Dice, Mouth, OO, OH, RATE, Filter, Tape, Throat, hertz, pluck, saw, swell};
use std::{f32::consts::TAU, sync::Arc};

/// A sound that has been made, and the note it was made at.
pub struct Sample {
    pub data: Vec<i16>,
    pub note: f32,
    /// Where it goes round, for those that hold.
    pub round: Option<(usize, usize)>,
}

/// Everyone who can play. Those from `Taiko` on are struck or blown and have no note.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[rustfmt::skip]
pub enum Instrument {
    Strings, Shiver, Cello, Bass, Viol, Choir, Child, Men, Organ, Reed, Brass, Glass, Drone, Saw,
    Piano, Box, Bell, Lute, Harp, Wail,
    Taiko, Frame, Heart, Stick, Bones, Anvil, Chain, Tick, Boom, Creak, Drip,
    Rise, Breath,
}

/// How an instrument behaves.
pub struct Playing {
    /// Sounds for as long as the note is held, rather than dying away by itself.
    pub holds: bool,
    pub tuned: bool,
    /// Seconds to come in, and to let go.
    pub up: f32,
    pub down: f32,
    /// How much of it goes to the room.
    pub wet: f32,
}

const ALL: [Instrument; 33] = [
    Instrument::Strings, Instrument::Shiver, Instrument::Cello, Instrument::Bass, Instrument::Viol, Instrument::Choir, Instrument::Child, Instrument::Men, Instrument::Organ, Instrument::Reed, Instrument::Brass, Instrument::Glass, Instrument::Drone, Instrument::Saw, Instrument::Piano, Instrument::Box, Instrument::Bell, Instrument::Lute, Instrument::Harp, Instrument::Wail,
    Instrument::Taiko, Instrument::Frame, Instrument::Heart, Instrument::Stick, Instrument::Bones, Instrument::Anvil, Instrument::Chain, Instrument::Tick, Instrument::Boom, Instrument::Creak, Instrument::Drip, Instrument::Rise, Instrument::Breath,
];

impl Instrument {
    pub fn playing(self) -> Playing {
        let m = |holds, tuned, up, down, wet| Playing { holds, tuned, up, down, wet };
        match self {
            Instrument::Strings => m(true, true, 0.55, 1.1, 0.50),
            Instrument::Shiver => m(true, true, 0.20, 0.5, 0.45),
            Instrument::Cello | Instrument::Viol => m(true, true, 0.10, 0.45, 0.50),
            Instrument::Bass => m(true, true, 0.06, 0.25, 0.25),
            Instrument::Choir | Instrument::Men => m(true, true, 0.60, 1.3, 0.75),
            Instrument::Child => m(true, true, 0.14, 0.5, 0.85),
            Instrument::Organ => m(true, true, 0.05, 0.35, 0.70),
            Instrument::Reed => m(true, true, 0.12, 0.30, 0.30),
            Instrument::Brass => m(true, true, 0.07, 0.35, 0.40),
            Instrument::Glass => m(true, true, 1.2, 2.2, 0.80),
            Instrument::Drone => m(true, true, 1.6, 2.6, 0.35),
            Instrument::Saw => m(true, true, 0.02, 0.09, 0.15),
            Instrument::Piano | Instrument::Lute => m(false, true, 0.0, 0.0, 0.40),
            Instrument::Box | Instrument::Harp | Instrument::Bell | Instrument::Wail => m(false, true, 0.0, 0.0, 0.65),
            Instrument::Taiko | Instrument::Boom | Instrument::Frame => m(false, false, 0.0, 0.0, 0.30),
            Instrument::Heart => m(false, false, 0.0, 0.0, 0.08),
            _ => m(false, false, 0.0, 0.0, 0.45),
        }
    }

    /// How loud each is let be. The low ones are felt before they are heard, and hide the rest.
    /// What it is multiplied by to be as loud as the others.
    pub fn trim(self) -> f32 {
        match self {
            Instrument::Drone => 0.40,
            Instrument::Bass | Instrument::Boom => 0.72,
            Instrument::Taiko | Instrument::Heart => 0.80,
            Instrument::Saw | Instrument::Tick | Instrument::Anvil | Instrument::Frame | Instrument::Stick => 1.0,
            Instrument::Box | Instrument::Harp | Instrument::Bell => 1.35,
            _ => 1.65,
        }
    }

    /// The notes it is drawn at.
    fn notes(self) -> &'static [f32] {
        match self {
            Instrument::Strings => &[43.0, 55.0, 67.0],
            Instrument::Shiver => &[50.0, 64.0, 76.0],
            Instrument::Cello => &[40.0, 52.0],
            Instrument::Bass => &[28.0, 38.0],
            Instrument::Viol => &[62.0, 74.0],
            Instrument::Choir => &[55.0, 65.0, 74.0],
            Instrument::Child => &[67.0, 76.0],
            Instrument::Men => &[36.0, 45.0],
            Instrument::Organ => &[36.0, 50.0, 64.0],
            Instrument::Reed => &[45.0, 57.0, 69.0],
            Instrument::Brass => &[34.0, 46.0],
            Instrument::Glass => &[60.0, 72.0],
            Instrument::Drone => &[26.0, 38.0],
            Instrument::Saw => &[28.0, 40.0],
            Instrument::Piano => &[33.0, 45.0, 57.0, 69.0],
            Instrument::Box => &[72.0, 84.0],
            Instrument::Bell => &[41.0, 58.0],
            Instrument::Lute => &[43.0, 55.0, 67.0],
            Instrument::Harp => &[55.0, 69.0],
            Instrument::Wail => &[57.0, 70.0],
            // More than one of these is another way of striking it.
            Instrument::Taiko | Instrument::Frame | Instrument::Stick | Instrument::Bones | Instrument::Anvil | Instrument::Tick | Instrument::Drip | Instrument::Creak | Instrument::Chain => &[0.0, 1.0, 2.0],
            _ => &[0.0],
        }
    }
}

pub struct Band {
    /// By instrument, and then by note.
    players: Vec<Vec<Arc<Sample>>>,
}

impl Band {
    /// Draws them all, as many at once as there are hands for it.
    pub fn gather(hands: usize) -> Self {
        let jobs: Vec<(Instrument, f32)> = ALL.iter().flat_map(|i| i.notes().iter().map(|n| (*i, *n))).collect();
        let next = std::sync::atomic::AtomicUsize::new(0);
        let done = std::sync::Mutex::new(Vec::new());
        std::thread::scope(|s| {
            for _ in 0..hands.max(1) {
                s.spawn(|| while let Some((who, note)) = jobs.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                    let sample = draw(*who, *note);
                    done.lock().expect("nobody drops this").push((*who, sample));
                });
            }
        });
        let mut players: Vec<Vec<Arc<Sample>>> = ALL.iter().map(|_| Vec::new()).collect();
        for (who, sample) in done.into_inner().expect("nobody drops this") {
            players[who as usize].push(Arc::new(sample));
        }
        players.iter_mut().for_each(|p| p.sort_by(|a, b| a.note.total_cmp(&b.note)));
        Self { players }
    }

    /// The sample made nearest to this note.
    pub fn near(&self, who: Instrument, note: f32) -> Option<&Arc<Sample>> {
        self.players[who as usize].iter().min_by(|a, b| (a.note - note).abs().total_cmp(&(b.note - note).abs()))
    }

    /// Bytes of memory it takes.
    pub fn weigh(&self) -> usize {
        self.players.iter().flatten().map(|s| s.data.len() * 2).sum()
    }
}

/// Many bows, no two of them quite agreeing.
fn bows(hz: f32, many: usize, cut: f32, breath: f32, tremble: f32, seed: u32) -> Tape {
    let mut t = Tape::new(4.2, seed);
    let r = RATE as f32;
    let mut d = Dice::new(seed ^ 77);
    let mut who: Vec<(f32, f32, f32, f32, f32)> = (0..many).map(|_| (d.unit(), d.both() * 0.0065, d.range(4.4, 6.2), d.unit(), 0.0)).collect();
    let mut f = Filter::default();
    let mut g = Filter::default();
    t.put(0.0, 4.2, |t, d| {
        let mut x = 0.0;
        for (p, off, rate, phase, wander) in &mut who {
            *wander += (d.both() - *wander) * 0.0006;
            let shake = ((t * *rate + *phase) * TAU).sin() * 0.0038;
            let step = hz * (1.0 + *off + shake + *wander * 0.12) / r;
            *p = (*p + step).fract();
            // Short quick bows, each to its own arm.
            let bow = if tremble > 0.0 { 0.35 + 0.65 * ((t * (tremble + *rate * 0.6) + *phase) * TAU).sin().abs() } else { 1.0 };
            x += saw(*p, step) * bow;
        }
        x /= (many as f32).sqrt() * 1.6;
        let hair = g.run(d.both(), 2600.0, 1.0).1 * breath * (0.6 + 0.4 * x.abs());
        f.run(x + hair, cut, 0.8).0
    });
    // The wood of them.
    t.lift(280.0, 3.0, 0.5).lift(460.0, 4.0, 0.4).lift(1150.0, 3.0, 0.3).high(hz * 0.7);
    t
}

fn sing(hz: f32, many: usize, mouth: Mouth, size: f32, air: f32, seed: u32) -> Tape {
    let mut all = Tape::new(4.4, seed);
    for i in 0..many {
        let off = all.dice.both() * if many > 1 { 0.009 } else { 0.0 };
        let rate = all.dice.range(4.3, 5.8);
        let s = size * all.dice.range(0.93, 1.07);
        let mut one = Tape::new(4.4, seed * 31 + i as u32);
        one.throat(0.0, 4.4, &Throat { pitch: &[(0.0, hz * (1.0 + off)), (2.0, hz * (1.0 + off * 0.3)), (4.4, hz * (1.0 + off))], mouths: &[(0.0, mouth)], size: s, rough: 0.05, air, shake: (rate, 0.006) }, 0.01, 0.01, 1.0 / (many as f32).sqrt());
        all.mix(&one, 0.0, 1.0);
    }
    all
}

fn held(t: Tape, note: f32) -> Sample {
    let mut t = t.looped(1.1);
    t.level(0.62);
    let n = t.s.len();
    Sample { data: t.ink(), note, round: Some((0, n)) }
}

fn struck(mut t: Tape, note: f32) -> Sample {
    Sample { data: t.done(0.8), note, round: None }
}

fn draw(who: Instrument, note: f32) -> Sample {
    let hz = hertz(note);
    let seed = who as u32 * 101 + note as u32 * 7 + 3;
    match who {
        Instrument::Strings => held(bows(hz, 7, (hz * 9.0).clamp(1500.0, 4200.0), 0.05, 0.0, seed), note),
        Instrument::Shiver => held(bows(hz, 6, (hz * 8.0).clamp(2200.0, 5200.0), 0.16, 5.5, seed), note),
        Instrument::Cello => held(bows(hz, 2, (hz * 12.0).min(3600.0), 0.10, 0.0, seed), note),
        Instrument::Bass => held(bows(hz, 3, 1300.0, 0.05, 0.0, seed), note),
        Instrument::Viol => {
            // On the edge of the string: mostly the air above the note.
            let mut t = bows(hz, 2, hz * 5.0, 0.34, 0.0, seed);
            t.high(hz * 0.9).lift(hz * 3.0, 6.0, 0.7);
            held(t, note)
        }
        Instrument::Choir => held(sing(hz, 8, AH, 0.92, 0.22, seed), note),
        Instrument::Men => held(sing(hz, 7, OH, 1.22, 0.12, seed), note),
        Instrument::Child => held(sing(hz, 1, OO, 0.76, 0.30, seed), note),
        Instrument::Organ => {
            let mut t = Tape::new(4.2, seed);
            for (k, g) in [(0.5f32, 0.5f32), (1.0, 1.0), (2.0, 0.6), (3.0, 0.34), (4.0, 0.30), (6.0, 0.14), (8.0, 0.12)] {
                let off = 1.0 + t.dice.both() * 0.0016;
                let f = hz * k * off;
                t.put(0.0, 4.2, |t, _| { let w = (t * f).fract() * TAU; (w.sin() + (w * 2.0).sin() * 0.22 + (w * 3.0).sin() * 0.10) * g * (1.0 + (t * 5.1 * TAU).sin() * 0.03) });
            }
            t.air(0.0, 4.2, (hz * 4.0, hz * 4.0), 1.0, 0.01, 99.0, 0.10);
            held(t, note)
        }
        Instrument::Reed => {
            // Two rows of reeds, one of them a little out, and a bellows that leaks.
            let mut t = Tape::new(4.2, seed);
            let (mut a, mut b, mut c) = (0.0f32, 0.3f32, 0.1f32);
            let r = RATE as f32;
            t.put(0.0, 4.2, |t, _| {
                let push = 1.0 + (t * 0.9 * TAU).sin() * 0.0015;
                let mut o = 0.0;
                for (p, k, g) in [(&mut a, 1.0f32, 1.0f32), (&mut b, 1.0085, 0.8), (&mut c, 0.5, 0.45)] {
                    let step = hz * k * push / r;
                    *p = (*p + step).fract();
                    o += (saw(*p, step) - saw((*p + 0.28).fract(), step)) * g;
                }
                o
            });
            t.low((hz * 8.0).min(3000.0)).lift(620.0, 2.5, 0.6).lift(1500.0, 3.0, 0.35);
            t.air(0.0, 4.2, (900.0, 900.0), 0.7, 0.01, 99.0, 0.10);
            held(t, note)
        }
        Instrument::Brass => {
            let mut t = Tape::new(4.2, seed);
            for i in 0..4 {
                let off = 1.0 + (i as f32 - 1.5) * 0.004;
                t.growl(0.0, 4.2, (hz * off, hz * off), (hz * 10.0, hz * 10.0), 0.003, (0.002, 0.002), 0.6);
            }
            t.drive(1.6).low(2300.0).lift(420.0, 2.0, 0.5);
            held(t, note)
        }
        Instrument::Glass => {
            let mut t = Tape::new(4.6, seed);
            for k in [1.0f32, 1.0041, 2.003, 2.76, 5.41] {
                let (f, rate, ph) = (hz * k, t.dice.range(0.2, 0.9), t.dice.unit());
                t.put(0.0, 4.6, |t, _| ((t * f).fract() * TAU).sin() * (0.6 + 0.4 * ((t * rate + ph) * TAU).sin()) / (k * k).max(1.0));
            }
            t.air(0.0, 4.6, (hz * 2.0, hz * 2.0), 24.0, 0.01, 99.0, 0.30);
            held(t, note)
        }
        Instrument::Drone => {
            let mut t = Tape::new(5.0, seed);
            t.growl(0.0, 5.0, (hz, hz), (620.0, 620.0), 0.005, (0.002, 0.002), 1.0);
            t.put(0.0, 5.0, |t, _| ((t * hz).fract() * TAU).sin() * 0.7);
            t.air(0.0, 5.0, (190.0, 190.0), 2.0, 0.01, 99.0, 0.5);
            t.drive(1.3);
            held(t, note)
        }
        Instrument::Saw => {
            let mut t = Tape::new(3.0, seed);
            t.growl(0.0, 3.0, (hz, hz), (900.0, 900.0), 0.007, (0.002, 0.002), 1.0);
            t.drive(3.0).low(1300.0);
            held(t, note)
        }
        Instrument::Piano => {
            // Felt on the hammers, and it has not been tuned since.
            let mut t = Tape::new(5.0, seed);
            let parts: Vec<(f32, f32, f32)> = (1..13).flat_map(|k| {
                let k = k as f32;
                let r = k * (1.0 + 0.00045 * k * k).sqrt();
                let g = 0.9f32.powf(k * 1.2) / k;
                let h = (0.9 * (60.0 / hz).powf(0.35) / k.powf(0.7)).clamp(0.04, 1.6);
                [(r, g, h), (r * 1.0022, g * 0.6, h * 1.3)]
            }).collect();
            t.ring(0.0, hz, &parts, 1.0);
            t.air(0.0, 0.08, (420.0, 200.0), 1.0, 0.001, 0.012, 0.9);
            t.low(4200.0).lift(190.0, 1.5, 0.3);
            struck(t, note)
        }
        Instrument::Box => {
            let mut t = Tape::new(3.2, seed);
            t.ring(0.0, hz, &[(1.0, 1.0, 0.5), (1.003, 0.5, 0.6), (2.76, 0.10, 0.12), (5.40, 0.22, 0.05), (8.9, 0.10, 0.02)], 1.0);
            t.grains(0.0, 0.004, 3, (2500.0, 5000.0), (0.001, 0.003), 0.25);
            struck(t, note)
        }
        Instrument::Bell => {
            // The hum, the prime, the sad third, the fifth, the name.
            let mut t = Tape::new(8.0, seed);
            t.ring(0.0, hz, &[(0.5, 0.75, 2.4), (0.501, 0.4, 2.4), (1.0, 0.7, 1.3), (1.005, 0.35, 1.2), (1.19, 0.8, 1.0), (1.196, 0.4, 0.9), (1.5, 0.4, 0.6), (2.0, 1.0, 0.8), (2.008, 0.5, 0.7), (2.52, 0.3, 0.35), (2.67, 0.25, 0.3), (3.01, 0.3, 0.22), (4.17, 0.25, 0.12), (5.43, 0.18, 0.07), (6.8, 0.15, 0.04)], 1.0);
            t.grains(0.0, 0.006, 5, (900.0, 4000.0), (0.002, 0.008), 0.5);
            struck(t, note)
        }
        Instrument::Lute => {
            // A string is a delay that forgets.
            let mut t = Tape::new(2.6, seed);
            let n = (RATE as f32 / hz).round() as usize;
            let mut line: Vec<f32> = (0..n).map(|_| t.dice.both()).collect();
            for i in 1..n {
                line[i] = line[i] * 0.45 + line[i - 1] * 0.55;
            }
            let mut last = 0.0;
            let mut i = 0;
            t.put(0.0, 2.6, |_, _| {
                let x = line[i];
                let y = (x * 0.52 + last * 0.48) * 0.9962;
                last = x;
                line[i] = y;
                i = (i + 1) % n;
                x
            });
            t.lift(210.0, 2.0, 0.6).lift(430.0, 3.0, 0.4).low(4200.0);
            struck(t, RATE as f32 / n as f32).tuned_by(note)
        }
        Instrument::Harp => {
            let mut t = Tape::new(3.4, seed);
            let parts: Vec<(f32, f32, f32)> = (1..9).map(|k| { let k = k as f32; (k * (1.0 + 0.0002 * k * k), 1.0 / (k * k).powf(0.8), 0.55 / k.powf(0.8)) }).collect();
            t.ring(0.0, hz, &parts, 1.0);
            struck(t, note)
        }
        Instrument::Wail => {
            // Bowed iron, with water in it: nothing in it stays where it is.
            let mut t = Tape::new(5.5, seed);
            for k in [1.0f32, 1.47, 2.09, 2.56, 3.34] {
                let (rate, deep, ph) = (t.dice.range(0.3, 1.4), t.dice.range(0.01, 0.05), t.dice.unit());
                let mut p = 0.0f32;
                let r = RATE as f32;
                t.put(0.0, 5.5, |t, _| {
                    p = (p + hz * k * (1.0 + deep * ((t * rate + ph) * TAU).sin() - 0.012 * t) / r).fract();
                    (p * TAU).sin() * swell(t, 5.5, 1.4, 3.2) / k
                });
            }
            t.air(0.0, 5.5, (hz * 3.0, hz * 2.0), 18.0, 1.2, 1.4, 0.5);
            struck(t, note)
        }
        Instrument::Taiko => {
            let mut t = Tape::new(2.0, seed);
            t.thump(0.0, (150.0 - note * 14.0, 46.0 + note * 5.0), 0.035, 0.17, 1.0).ring(0.0, 92.0 + note * 6.0, &[(1.0, 0.45, 0.10), (1.59, 0.3, 0.07), (2.14, 0.2, 0.05)], 1.0);
            t.air(0.0, 0.3, (700.0, 200.0), 0.8, 0.001, 0.03, 0.7).drive(1.5).room(0.5, 0.16);
            struck(t, note)
        }
        Instrument::Frame => {
            let mut t = Tape::new(1.4, seed);
            t.thump(0.0, (210.0, 88.0 + note * 12.0), 0.016, 0.09, 0.9).air(0.0, 0.25, (1500.0, 700.0), 0.8, 0.001, 0.02, 0.6).room(0.4, 0.14);
            struck(t, note)
        }
        Instrument::Heart => {
            let mut t = Tape::new(1.0, seed);
            t.thump(0.0, (78.0, 44.0), 0.03, 0.06, 1.0).thump(0.23, (68.0, 38.0), 0.03, 0.07, 0.75).low(190.0);
            struck(t, note)
        }
        Instrument::Stick => {
            let mut t = Tape::new(0.7, seed);
            t.ring(0.0, 820.0 + note * 160.0, &[(1.0, 1.0, 0.018), (2.71, 0.5, 0.010), (0.52, 0.5, 0.022)], 1.0).air(0.0, 0.04, (3000.0, 1800.0), 1.0, 0.0005, 0.006, 0.6).room(0.35, 0.12);
            struck(t, note)
        }
        Instrument::Bones => {
            let mut t = Tape::new(0.9, seed);
            for i in 0..5 {
                let at = i as f32 * 0.03 + t.dice.unit() * 0.03;
                let f = t.dice.range(900.0, 2300.0);
                t.ring(at, f, &[(1.0, 1.0, 0.010), (1.72, 0.6, 0.007), (3.1, 0.3, 0.004)], 0.9 - i as f32 * 0.14);
            }
            t.room(0.4, 0.10);
            struck(t, note)
        }
        Instrument::Anvil => {
            let mut t = Tape::new(3.0, seed);
            t.ring(0.0, 1180.0 + note * 90.0, &[(1.0, 1.0, 0.30), (1.52, 0.6, 0.22), (2.41, 0.7, 0.18), (3.63, 0.5, 0.10), (0.41, 0.5, 0.07)], 0.8).air(0.0, 0.05, (5000.0, 2500.0), 0.8, 0.0004, 0.008, 0.9).room(0.7, 0.12);
            struck(t, note)
        }
        Instrument::Chain => {
            let mut t = Tape::new(1.8, seed);
            for _ in 0..26 {
                let (at, f, g) = (t.dice.unit().powf(1.4) * 0.9, t.dice.range(1400.0, 4600.0), t.dice.range(0.15, 0.6));
                t.ring(at, f, &[(1.0, 1.0, 0.018), (2.3, 0.6, 0.010)], g);
            }
            t.room(0.8, 0.14);
            struck(t, note)
        }
        Instrument::Tick => {
            let mut t = Tape::new(0.5, seed);
            let f = [2350.0, 1780.0, 1330.0][note as usize % 3];
            t.ring(0.0, f, &[(1.0, 1.0, 0.006), (2.4, 0.5, 0.004), (0.24, 0.6, 0.014)], 1.0).room(0.5, 0.16);
            struck(t, note)
        }
        Instrument::Boom => {
            let mut t = Tape::new(4.5, seed);
            t.thump(0.0, (120.0, 30.0), 0.09, 0.55, 1.0).growl(0.0, 2.4, (55.0, 42.0), (500.0, 80.0), 0.01, (0.003, 2.2), 0.6).air(0.0, 1.4, (420.0, 70.0), 0.7, 0.002, 0.2, 0.8).drive(1.8).room(1.6, 0.2);
            struck(t, note)
        }
        Instrument::Creak => {
            let mut t = Tape::new(2.4, seed);
            let top = 180.0 + note * 60.0;
            t.throat(0.0, 2.2, &Throat { pitch: &[(0.0, 24.0), (0.9, 46.0), (1.5, 31.0), (2.2, 60.0)], mouths: &[(0.0, [top, top * 3.1, top * 7.0]), (2.2, [top * 1.5, top * 3.6, top * 8.0])], size: 1.0, rough: 0.6, air: 0.05, shake: (3.0, 0.10) }, 0.3, 0.6, 1.0);
            t.room(1.2, 0.2);
            struck(t, note)
        }
        Instrument::Drip => {
            let mut t = Tape::new(1.6, seed);
            let f = 900.0 + note * 330.0;
            let mut p = 0.0f32;
            t.put(0.0, 0.12, |t, _| { p = (p + f * (1.0 + t * 9.0) / RATE as f32).fract(); (p * TAU).sin() * pluck(t, 0.002, 0.018) });
            t.room(1.5, 0.3);
            struck(t, note)
        }
        Instrument::Rise => {
            // A great cymbal, backwards.
            let mut t = Tape::new(3.6, seed);
            for _ in 0..34 {
                let (f, h) = (t.dice.range(300.0, 5200.0), t.dice.range(0.2, 0.6));
                t.ring(0.0, f, &[(1.0, 0.16, h)], 1.0);
            }
            t.air(0.0, 3.0, (6000.0, 900.0), 0.6, 0.002, 0.45, 0.8).turned();
            struck(t, note)
        }
        Instrument::Breath => {
            let mut t = Tape::new(3.4, seed);
            t.whoosh(0.0, 1.5, (500.0, 1300.0, 900.0), 1.6, 0.7, 0.7).whoosh(1.6, 1.8, (900.0, 640.0, 300.0), 1.4, 0.2, 1.0).lift(1000.0, 3.0, 0.5).room(1.0, 0.1);
            struck(t, note)
        }
    }
}

impl Sample {
    /// A string can only be a whole number of steps long; this says what that made it.
    fn tuned_by(mut self, wanted: f32) -> Self {
        let real = 69.0 + 12.0 * (self.note / 440.0).log2();
        self.note = if (real - wanted).abs() < 1.5 { real } else { wanted };
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How like itself a sound is, this many samples later.
    fn alike(s: &[f32], lag: f32) -> f32 {
        let n = lag as usize;
        let k = lag - n as f32;
        let (mut top, mut a, mut b) = (0.0, 0.0, 0.0);
        for i in 0..s.len() - n - 1 {
            let y = s[i + n] * (1.0 - k) + s[i + n + 1] * k;
            top += s[i] * y;
            a += s[i] * s[i];
            b += y * y;
        }
        top / (a * b).sqrt().max(1e-6)
    }

    #[test]
    fn everyone_is_in_tune() {
        let band = Band::gather(4);
        // Bells, glass and bowed iron have notes of their own, and are meant to.
        for who in ALL.into_iter().filter(|i| i.playing().tuned && !matches!(i, Instrument::Wail | Instrument::Glass | Instrument::Bell)) {
            for s in &band.players[who as usize] {
                let from = s.data.len() / 10;
                let part: Vec<f32> = s.data[from..(from + 24_000).min(s.data.len())].iter().map(|x| f32::from(*x) / 32_768.0).collect();
                // Eight turns of it, so that a little out is a lot out; the drone and the organ sound an octave lower too.
                let at = |off: f32| alike(&part, 8.0 * RATE as f32 / hertz(s.note + off));
                let best = (-12..=12).map(|i| i as f32 * 0.08).max_by(|a, b| at(*a).total_cmp(&at(*b))).unwrap_or(0.0);
                assert!(best.abs() < 0.2, "{who:?} at {} is {best} out", s.note);
            }
        }
    }
}
