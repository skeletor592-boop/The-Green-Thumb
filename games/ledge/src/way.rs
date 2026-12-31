//! The way to work: roofs laid one after another from a seed, the same on every computer. Nothing
//! here knows who runs on it.

use bevy::math::{Vec2, Vec3, Vec3Swizzles};
use oz_core::rng::Rng;
use std::f32::consts::{FRAC_PI_2, TAU};

pub const DISTRICTS: [&str; 6] = ["GLASS QUARTER", "SKYBRIDGE MILE", "TRANSIT HEIGHTS", "CENTRAL STATION", "CRANE YARDS", "HEAD OFFICE ROW"];
pub const BRINGS: [&str; 6] = [
    "THE VENT: HOP IT",
    "THE CRADLE: IT RIDES UP AND DOWN",
    "THE AWNING: IT THROWS YOU OVER THE AVENUE",
    "THE LOOSE LEDGE: DO NOT STAY",
    "THE SLAB: IT SINKS UNDER YOU",
    "THE GATE: A VENT, THEN A GIRDER",
];

/// How high a vent is, how low a girder hangs, and how thick each is along the way.
pub const VENT: f32 = 0.75;
pub const UNDER: f32 = 1.05;
pub const GIRDER_TOP: f32 = 2.7;
pub const DEEP: f32 = 0.42;
/// How far an awning reaches to each side of its middle, along the way.
pub const AWNING: f32 = 1.3;
/// A loose ledge holds this long.
pub const HOLDS: f32 = 1.25;
pub const SINKS: f32 = 0.75;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Roof,
    /// Goes up and down; this far into its round at the start.
    Cradle(f32),
    Loose,
    Slab,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Vent,
    Girder,
    Awning,
    /// The office. Whoever gets here is at work.
    Door,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Roof {
    /// The middle of its top.
    pub at: Vec3,
    pub yaw: f32,
    /// Half of its width, half of its length.
    pub half: Vec2,
    pub kind: Kind,
    /// What stands across it, and where along it (0 is the middle).
    pub things: Vec<(What, f32)>,
    /// Roofs one can go on to, and where to leave from, looking which way.
    pub next: Vec<(u16, Vec2, f32)>,
    /// Metres run when its near edge is reached.
    pub s: f32,
    pub district: u8,
    pub seed: u32,
    /// The safer, longer way round.
    pub low: bool,
    /// The way turns a corner on it.
    pub corner: bool,
}

/// Which way a yaw looks, seen from above.
pub fn dir(yaw: f32) -> Vec2 {
    Vec2::new(-yaw.sin(), -yaw.cos())
}
pub fn right(yaw: f32) -> Vec2 {
    Vec2::new(yaw.cos(), -yaw.sin())
}

impl Roof {
    /// Sideways and along, from its middle.
    pub fn local(&self, p: Vec2) -> Vec2 {
        let d = p - self.at.xz();
        Vec2::new(d.dot(right(self.yaw)), d.dot(dir(self.yaw)))
    }
    pub fn world(&self, l: Vec2) -> Vec2 {
        self.at.xz() + right(self.yaw) * l.x + dir(self.yaw) * l.y
    }
    pub fn has(&self, p: Vec2, more: f32) -> bool {
        let l = self.local(p).abs();
        l.x <= self.half.x + more && l.y <= self.half.y + more
    }
    /// How high its top is, `t` seconds into the run, after being stood on for `worn` seconds.
    pub fn top(&self, t: f32, worn: f32) -> f32 {
        self.at.y
            + match self.kind {
                Kind::Roof => 0.0,
                Kind::Cradle(phase) => ((t / 4.2 + phase) * TAU).sin(),
                Kind::Loose => -((worn - HOLDS).max(0.0) * 9.0).powi(2) * 0.5,
                Kind::Slab => -worn * SINKS,
            }
    }
    /// From here, going that way, how far to its edge?
    pub fn edge(&self, p: Vec2, way: Vec2) -> f32 {
        let l = self.local(p);
        let w = Vec2::new(way.dot(right(self.yaw)), way.dot(dir(self.yaw)));
        let to = |l: f32, w: f32, half: f32| if w.abs() < 1e-4 { f32::MAX } else { (half * w.signum() - l) / w };
        to(l.x, w.x, self.half.x).min(to(l.y, w.y, self.half.y)).max(0.0)
    }
    pub fn thing(&self, what: What) -> Option<f32> {
        self.things.iter().find(|t| t.0 == what).map(|t| t.1)
    }
}

/// What a way should be like.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spec {
    pub seed: u64,
    pub from: u8,
    /// How many districts, and how long each is.
    pub count: u8,
    pub length: f32,
    /// 0 the first morning, 1 as hard as it gets.
    pub hard: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Way {
    pub roofs: Vec<Roof>,
    pub length: f32,
}

impl Way {
    /// The place so many metres along: where, which way it heads, and how high.
    pub fn at(&self, s: f32) -> (Vec2, f32, f32) {
        let Some(r) = self.roofs.iter().rev().find(|r| r.s <= s && !r.low).or(self.roofs.first()) else { return (Vec2::ZERO, 0.0, 0.0) };
        (r.world(Vec2::new(0.0, s - r.s - r.half.y)), r.yaw, r.at.y)
    }
}

struct Layer {
    rng: Rng,
    roofs: Vec<Roof>,
    /// Where the way leaves the last roof, how high, and where it heads.
    exit: Vec2,
    y: f32,
    yaw: f32,
    s: f32,
    tails: Vec<u16>,
    district: u8,
}

impl Layer {
    fn place(&mut self, gap: f32, dh: f32, half: Vec2, kind: Kind) -> usize {
        let way = dir(self.yaw);
        let near = self.exit + way * gap;
        let centre = near + way * half.y;
        self.y += dh;
        self.s += gap;
        let id = self.roofs.len();
        for t in std::mem::take(&mut self.tails) {
            self.roofs[t as usize].next.push((id as u16, self.exit, self.yaw));
        }
        self.roofs.push(Roof { at: Vec3::new(centre.x, self.y, centre.y), yaw: self.yaw, half, kind, things: Vec::new(), next: Vec::new(), s: self.s, district: self.district, seed: self.rng.next_u64() as u32, low: false, corner: false });
        self.exit = near + way * half.y * 2.0;
        self.s += half.y * 2.0;
        self.tails = vec![id as u16];
        id
    }
    /// The next roof lies this much further round, and no nearer than its corner allows.
    fn turn(&mut self, by: f32, half: f32, gap: f32) -> f32 {
        self.yaw += by;
        gap.max(by.abs().sin() * half + 0.7)
    }
}

/// How far a leap surely goes, onto something this much higher or lower, at a good trot.
pub fn reach(dh: f32) -> f32 {
    if dh > 0.0 { 5.6 - dh * 1.7 } else { 5.6 + (-dh).min(4.0) * 0.42 }
}

pub fn lay(spec: Spec) -> Way {
    let mut l = Layer { rng: Rng::new(spec.seed), roofs: Vec::new(), exit: Vec2::ZERO, y: 0.0, yaw: 0.0, s: 0.0, tails: Vec::new(), district: spec.from % 6 };
    // Home: a wide roof with room for everybody.
    l.place(0.0, 0.0, Vec2::new(7.0, 11.0), Kind::Roof);
    l.s = 8.0;
    l.roofs[0].s = -14.0;
    let end = spec.length * spec.count as f32;
    let mut plain = 0;
    while l.s < end {
        let passed = (l.s / spec.length) as u8;
        l.district = (spec.from + passed) % 6;
        let d = if passed >= 6 { 5 } else { (spec.from + passed).min(5) };
        // It gets harder on the way, and later in the week.
        let k = (spec.hard * 0.75 + (l.s / end) * 0.25 + passed as f32 * 0.03).clamp(0.0, 1.0);
        let calm = l.s < 45.0;
        let wide = l.rng.range(4.6, 6.4) - k * 1.6;
        let long = l.rng.range(6.5, 9.5) - k * 1.2;
        let mut dh = l.rng.range(-1.9, 0.75 + k * 0.25);
        // (The way does not climb to the moon or go down to the street.)
        if l.y > 14.0 {
            dh = dh.min(-0.5);
        }
        if l.y < -14.0 {
            dh = dh.max(0.2);
        }
        let most = reach(dh) * (0.62 + k * 0.32);
        let mut gap = l.rng.range(1.5 + k * 0.8, most.max(2.4 + k));
        let by = l.rng.range(-0.38, 0.38) * if calm { 0.3 } else { 1.0 };
        let by = if (l.yaw + by).abs() > 1.2 { -by } else { by };
        gap = l.turn(by, wide, gap);
        plain += 1;
        if calm || plain < 2 || l.rng.chance(0.42 - k * 0.2) {
            let id = l.place(gap, dh, Vec2::new(wide, long), Kind::Roof);
            if !calm && l.rng.chance(0.2) {
                corner(&mut l, id);
            }
            continue;
        }
        plain = 0;
        // Something is on this one. What the district brought comes up most.
        let pick = if l.rng.chance(0.42) { d } else { l.rng.below(d as usize + 1) as u8 };
        if l.rng.chance(0.16) {
            fork(&mut l, gap, dh, k);
            continue;
        }
        if l.rng.chance(0.18) {
            let id = l.place(gap, dh, Vec2::new(wide, long.max(8.0)), Kind::Roof);
            let z = l.rng.range(-1.0, 3.0);
            l.roofs[id].things.push((What::Girder, z));
            continue;
        }
        match pick {
            0 => {
                let id = l.place(gap, dh, Vec2::new(wide, long.max(7.0)), Kind::Roof);
                let z = l.rng.range(-2.5, 0.2);
                l.roofs[id].things.push((What::Vent, z));
            }
            1 => {
                // Between two roofs that do not mind how high it stands just now.
                let phase = l.rng.unit();
                let (g0, g1) = (l.rng.range(1.5, 2.6 + k), l.rng.range(1.5, 2.4 + k));
                let g0 = g0.max(by.abs().sin() * 3.0 + 0.7);
                l.place(g0, -1.2, Vec2::new(3.0, 2.6 - k * 0.5), Kind::Cradle(phase));
                l.place(g1, -1.6, Vec2::new(wide, long), Kind::Roof);
            }
            2 => {
                let id = l.place(gap, dh, Vec2::new(wide, long.max(7.0)), Kind::Roof);
                let z = l.roofs[id].half.y - AWNING;
                l.roofs[id].things.push((What::Awning, z));
                let avenue = l.rng.range(11.0, 12.4 + k);
                let down = l.rng.range(-2.4, -1.2);
                l.place(avenue, down, Vec2::new(6.0, 9.0), Kind::Roof);
            }
            3 => {
                let n = 1 + l.rng.chance(k) as usize;
                l.place(gap, dh, Vec2::new(wide * 0.8, 3.4), Kind::Loose);
                for _ in 0..n {
                    let g = l.rng.range(1.6, 3.4);
                    let dh = l.rng.range(-1.0, 0.2);
                    l.place(g, dh, Vec2::new(wide * 0.8, 3.4), Kind::Loose);
                }
                let g = l.rng.range(1.6, 3.6);
                l.place(g, -0.8, Vec2::new(wide, long), Kind::Roof);
            }
            4 => {
                l.place(gap, dh, Vec2::new(2.8, 4.2), Kind::Slab);
                let g = l.rng.range(1.8, 3.0 + k);
                l.place(g, -0.9, Vec2::new(wide, long), Kind::Roof);
            }
            _ => {
                let id = l.place(gap, dh, Vec2::new(wide, 10.5), Kind::Roof);
                let apart = 7.4 - k * 1.2;
                l.roofs[id].things.extend([(What::Vent, -3.6), (What::Girder, -3.6 + apart)]);
            }
        }
    }
    // The office stands across the way.
    l.district = (spec.from + spec.count - 1) % 6;
    let id = l.place(2.6, -0.6, Vec2::new(7.5, 11.0), Kind::Roof);
    l.roofs[id].things.push((What::Door, 8.5));
    let length = l.roofs[id].s + 19.5;
    Way { roofs: l.roofs, length }
}

/// The way leaves this roof by its side.
fn corner(l: &mut Layer, id: usize) {
    let by = if l.yaw > 0.0 { -FRAC_PI_2 } else { FRAC_PI_2 };
    if (l.yaw + by).abs() > 1.3 {
        return;
    }
    let r = &mut l.roofs[id];
    // Square, so there is room to come round.
    let more = r.half.x.max(r.half.y).max(6.5);
    let way = dir(r.yaw);
    let at = r.at.xz() + way * (more - r.half.y);
    (r.at.x, r.at.z, r.half, r.corner) = (at.x, at.y, Vec2::splat(more), true);
    l.yaw += by;
    l.exit = at + dir(l.yaw) * more;
    l.s = r.s + more * 2.0;
}

/// Two ways on: high and quick, or low with more roof under it. They meet again.
fn fork(l: &mut Layer, gap: f32, dh: f32, k: f32) {
    let wide = 9.0;
    let gap = gap.max(3.0);
    let root = l.place(gap, dh.min(0.4), Vec2::new(wide, 7.0), Kind::Roof);
    let (yaw, y, s, exit) = (l.yaw, l.y, l.s, l.exit);
    let side = if l.rng.chance(0.5) { 1.0 } else { -1.0 };
    let high = l.rng.range(3.4, 4.2) + k * 0.5;
    let step = 10.0;
    let long = high * 3.0 + step * 2.0;
    let mut ends = Vec::new();
    for low in [false, true] {
        (l.y, l.s, l.exit, l.tails) = (y, s, exit + right(yaw) * side * if low { 5.6 } else { -5.6 }, vec![root as u16]);
        if low {
            let g = 2.0;
            let half = (long - g * 3.0) * 0.25;
            for (i, dh) in [-1.8, 0.4].into_iter().enumerate() {
                let id = l.place(g, dh, Vec2::new(3.6, half), Kind::Roof);
                l.roofs[id].low = true;
                if i == 0 && k > 0.3 {
                    l.roofs[id].things.push((What::Vent, -half * 0.25));
                }
            }
        } else {
            for dh in [0.5, 0.3] {
                l.place(high, dh, Vec2::new(3.2, step * 0.5), Kind::Roof);
            }
        }
        ends.append(&mut l.tails);
    }
    // Both ways end the same distance from where they meet; the exits differ only sideways.
    (l.y, l.s, l.exit) = (y - 0.9, s + long - 2.0, exit + dir(yaw) * (long - 2.0));
    let id = l.place(2.0, 0.0, Vec2::new(wide, 7.5), Kind::Roof);
    l.tails = vec![id as u16];
    for e in ends {
        let r = &l.roofs[e as usize];
        let out = r.world(Vec2::new(0.0, r.half.y));
        l.roofs[e as usize].next.push((id as u16, out, yaw));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_seed_lays_the_same_way_and_no_gap_is_wider_than_a_leap() {
        for seed in 0..60 {
            let spec = Spec { seed, from: (seed % 6) as u8, count: 2, length: 500.0, hard: (seed % 5) as f32 / 4.0 };
            let (a, b) = (lay(spec), lay(spec));
            assert_eq!(a.roofs.iter().map(|r| r.at).collect::<Vec<_>>(), b.roofs.iter().map(|r| r.at).collect::<Vec<_>>());
            for (i, r) in a.roofs.iter().enumerate() {
                assert!(i + 1 == a.roofs.len() || !r.next.is_empty(), "{seed}: roof {i} leads nowhere");
                for (n, exit, yaw) in &r.next {
                    let to = &a.roofs[*n as usize];
                    assert!(*n as usize > i && r.has(*exit, 0.01));
                    let gap = (0..400).map(|k| k as f32 * 0.05).find(|k| to.has(*exit + dir(*yaw) * *k, 0.0)).unwrap_or(99.0);
                    let dh = to.at.y - r.at.y;
                    if r.thing(What::Awning).is_some() {
                        assert!(gap < 13.6 && dh < 0.0, "{seed}: avenue {gap}");
                    } else {
                        assert!(gap > 0.3 && gap <= reach(dh) + 0.6, "{seed}: gap {gap} up {dh} at {i}");
                    }
                }
            }
        }
    }
}
