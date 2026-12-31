//! Which way cables go. Hanging from jack to jack, or tidy: along the panel to its edge, down
//! the side of the rack in a bundle, over the floor and up again, tied together on the way.

use crate::{
    reach::{self, box_of},
    studio::{Id, Place, Studio},
    things::{Item, find},
};
use bevy::prelude::*;
use oz_rack::face::Spot;

/// One end of a cable: the jack's mouth, the way out of it, and what it is part of.
#[derive(Clone, Copy)]
pub struct End {
    pub at: Vec3,
    pub out: Vec3,
    /// The rack it is in, or the thing itself.
    pub holder: Id,
    stand: Transform,
    item: &'static Item,
}

/// What stands on the floor or a table with this in it: the rack of a module, or the thing itself.
pub fn holder(studio: &Studio, mut id: Id) -> Id {
    // (A cassette in a machine in a rack is as deep as it gets.)
    for _ in 0..3 {
        match studio.things.get(&id).map(|t| t.place) {
            Some(Place::Rack { rack, .. }) => id = rack,
            _ => break,
        }
    }
    id
}

pub fn end(studio: &Studio, id: Id, spot: Spot) -> Option<End> {
    let (at, out) = reach::jack(studio, id, spot)?;
    let holder = holder(studio, id);
    let item = find(&studio.things.get(&holder)?.key)?;
    Some(End { at, out, holder, stand: reach::place(studio, holder)?, item })
}

/// Hanging: longer cables leave the panel further and hang lower.
pub fn hang(a: (Vec3, Vec3), b: (Vec3, Vec3), swing: f32) -> Vec<Vec3> {
    let far = a.0.distance(b.0);
    let (p0, p3) = (a.0 + a.1 * 0.034, b.0 + b.1 * 0.034);
    let push = 0.05 + far * 0.14;
    let sag = Vec3::NEG_Y * (0.05 + far * 0.28);
    let sway = a.1.cross(Vec3::Y) * swing;
    let (p1, p2) = (p0 + a.1 * push + sag + sway, p3 + b.1 * push + sag + sway);
    let n = (14.0 + far * 10.0).min(44.0) as usize;
    (0..=n)
        .map(|k| {
            let t = k as f32 / n as f32;
            let u = 1.0 - t;
            let mut p = p0 * u * u * u + p1 * 3.0 * u * u * t + p2 * 3.0 * u * t * t + p3 * t * t * t;
            // What reaches the floor lies on it.
            p.y = p.y.max(THICK);
            p
        })
        .collect()
}

pub const THICK: f32 = 0.0042;
/// Closer than this in one rack, a cable just hangs.
const SHORT: f32 = 0.2;

/// Where in the bundle a cable lies: across, away from the wall, and how high on the floor.
fn lane(n: usize) -> Vec3 {
    const STEP: f32 = 0.0088;
    let n = n % 24;
    Vec3::new((n % 6) as f32 - 2.5, 0.0, (n / 6) as f32) * STEP
}

/// Tidy. The second list is where it is tied to its neighbours, and which way it runs there.
pub fn tidy(a: &End, b: &End, number: usize) -> (Vec<Vec3>, Vec<(Vec3, Vec3)>) {
    if a.holder == b.holder && a.at.distance(b.at) < SHORT {
        return (hang((a.at, a.out), (b.at, b.out), 0.0), vec![]);
    }
    let by = lane(number);
    let local = |e: &End| e.stand.compute_affine().inverse();
    let flat = |e: &End| e.out.y.abs() > 0.7;
    let base = |e: &End| e.stand.translation.y + box_of(e.item).0.y;
    // Along the table if both stand on one, else on the floor.
    let level = if (base(a) - base(b)).abs() < 0.05 && a.stand.translation.distance(b.stand.translation) < 2.2 { base(a) } else { 0.0 } + THICK + 0.002 + by.z;
    let way = |e: &End, other: &End| -> Vec<Vec3> {
        let to = |p: Vec3| e.stand.transform_point(p);
        let p = local(e).transform_point3(e.at + e.out * 0.052);
        let (lo, hi) = box_of(e.item);
        let there = local(e).transform_point3(other.at).x;
        if flat(e) {
            // Off the back of a machine that lies on a table.
            let x = p.x.clamp(lo.x + 0.03, hi.x - 0.03) * 0.92 + by.x;
            let (back, top) = (lo.z - 0.014 - by.z, p.y.max(hi.y + 0.012) + by.z);
            vec![to(p), to(Vec3::new(p.x, top, p.z)), to(Vec3::new(x, top, back))]
        } else {
            // To the nearer edge of the rack, or the one nearer to where it is going.
            let side = if a.holder == b.holder { if p.x + there < 0.0 { -1.0 } else { 1.0 } } else if there.abs() > hi.x { there.signum() } else { p.x.signum() };
            let front = if p.z >= (lo.z + hi.z) * 0.5 { 1.0 } else { -1.0 };
            let edge = (hi.x - 0.034).max(0.02) * side;
            vec![to(p), to(Vec3::new(edge + by.x, p.y - 0.012, p.z + by.z * front))]
        }
    };
    let (mut out, mut into) = (way(a, b), way(b, a));
    let (Some(from), Some(to)) = (out.last().copied(), into.last().copied()) else { return (vec![a.at, b.at], vec![]) };
    if a.holder != b.holder {
        // Down, across the floor along the walls, up.
        let (p, q) = (from.with_y(level), to.with_y(level));
        let corners = [Vec3::new(p.x, level, q.z), Vec3::new(q.x, level, p.z)];
        let corner = if corners[0].xz().length() > corners[1].xz().length() { corners[0] } else { corners[1] };
        out.extend([p, corner, q]);
    }
    into.reverse();
    out.extend(into);
    out.insert(0, a.at + a.out * 0.034);
    out.push(b.at + b.out * 0.034);
    out.dedup_by(|x, y| x.distance(*y) < 0.004);
    let mut ties = Vec::new();
    for w in out.windows(2).skip(1) {
        let (d, long) = ((w[1] - w[0]).normalize_or_zero(), w[0].distance(w[1]));
        // (At the same heights for everybody, so a bundle shares its ties.)
        if d.y.abs() > 0.98 && long > 0.2 {
            let (lo, hi) = (w[0].y.min(w[1].y), w[0].y.max(w[1].y));
            ties.extend((0..12).map(|k| 0.22 + k as f32 * 0.3).filter(|y| *y > lo + 0.05 && *y < hi - 0.05).map(|y| (w[0].lerp(w[1], (y - w[0].y) / (w[1].y - w[0].y)), Vec3::Y)));
        } else if long > 0.7 {
            ties.extend((1..(long / 0.5) as usize).map(|k| (w[0] + d * k as f32 * 0.5, d)));
        }
    }
    (round(&out, 0.045), ties)
}

/// Takes the corners off a line.
fn round(line: &[Vec3], r: f32) -> Vec<Vec3> {
    let mut out = vec![line[0]];
    for w in line.windows(3) {
        let (a, b) = (w[0] - w[1], w[2] - w[1]);
        let r = r.min(a.length() * 0.48).min(b.length() * 0.48);
        let (p, q) = (w[1] + a.normalize_or_zero() * r, w[1] + b.normalize_or_zero() * r);
        out.extend((0..=5).map(|k| { let t = k as f32 / 5.0; p.lerp(w[1], t).lerp(w[1].lerp(q, t), t) }));
    }
    out.push(line[line.len() - 1]);
    out.dedup_by(|a, b| a.distance(*b) < 0.0005);
    out
}

/// How close a line of sight comes to a cable: how far along the sight, and by how much it misses.
pub fn near(line: &[Vec3], from: Vec3, dir: Vec3) -> Option<(f32, f32, f32)> {
    let mut best: Option<(f32, f32, f32)> = None;
    for (n, w) in line.windows(2).enumerate() {
        let (u, d) = (w[1] - w[0], w[0] - from);
        let (uu, ud) = (u.length_squared(), u.dot(dir));
        let under = uu - ud * ud;
        let s = if under < 1e-9 { 0.0 } else { ((ud * d.dot(dir) - u.dot(d)) / under).clamp(0.0, 1.0) };
        let p = w[0] + u * s;
        let t = (p - from).dot(dir);
        let miss = p.distance(from + dir * t);
        if t > 0.05 && best.is_none_or(|b| miss < b.1) {
            best = Some((t, miss, (n as f32 + s) / (line.len() - 1) as f32));
        }
    }
    best
}

/// What a cable carries, by the name of the output it comes from: sound, notes, beats or motion.
pub fn kind(out: &str) -> usize {
    let has = |all: &[&str]| all.iter().any(|w| out.contains(w));
    if has(&["GATE", "TRIG", "CLOCK", "START", "STEP", "1/", "BEAT", "END", "RESET"]) {
        2
    } else if has(&["MIDI", "PITCH", "1V", "CV", "NOTE", "BEND"]) {
        1
    } else if has(&["ENV", "LFO", "SINE LFO", "MOD", "VEL", "RANDOM", "SMOOTH", "FOLLOW", "MOVE"]) {
        3
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::starts;

    /// Tidy cables still begin and end in their jacks, never go under the floor and have no kinks.
    #[test]
    fn tidy_cables_get_where_they_go() {
        for (name, make) in starts::ALL {
            let s = make();
            for (n, (to, c)) in s.cables.iter().enumerate() {
                let (a, b) = (end(&s, c.from.0, Spot::Out(c.from.1 as usize)).unwrap(), end(&s, to.0, Spot::In(to.1 as usize)).unwrap());
                let (line, _) = tidy(&a, &b, n);
                assert!(line[0].distance(a.at) < 0.05 && line[line.len() - 1].distance(b.at) < 0.05, "{name}: {to:?}");
                assert!(line.iter().all(|p| p.is_finite() && p.y > 0.0), "{name}: {to:?} goes through the floor");
                assert!(line.len() < 80);
            }
        }
    }
}
