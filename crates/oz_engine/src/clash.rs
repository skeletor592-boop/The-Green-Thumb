//! What lies in what: outlines on the ground that must not overlap, such as stones of a path, steps and beds.
//! [`clashes`] finds those that do, for a test or a warning at the start, and [`lay`] puts stones along a way so
//! that none ever does.

use bevy::math::Vec2;

/// Something that takes up room: its outline seen from above, and from how low to how high it goes.
#[derive(Clone, Debug)]
pub struct Piece {
    /// What it is called when it is in the way.
    pub name: &'static str,
    pub rim: Vec<Vec2>,
    pub low: f32,
    pub high: f32,
}

impl Piece {
    /// A box along the axes.
    pub fn slab(name: &'static str, lo: Vec2, hi: Vec2, low: f32, high: f32) -> Self {
        Self { name, rim: vec![lo, Vec2::new(hi.x, lo.y), hi, Vec2::new(lo.x, hi.y)], low, high }
    }

    /// Something round.
    pub fn round(name: &'static str, at: Vec2, r: f32, low: f32, high: f32) -> Self {
        const CORNERS: usize = 24;
        let rim = (0..CORNERS).map(|i| at + Vec2::from_angle(i as f32 / CORNERS as f32 * std::f32::consts::TAU) * r).collect();
        Self { name, rim, low, high }
    }

    /// How deep it is in another: metres that one would have to be moved for them to be clear.
    pub fn sinks_in(&self, other: &Self) -> f32 {
        if self.low >= other.high || other.low >= self.high { 0.0 } else { deep(&self.rim, &other.rim).max(0.0) }
    }

    fn box_of(&self) -> (Vec2, Vec2) {
        self.rim.iter().fold((Vec2::MAX, Vec2::MIN), |(lo, hi), p| (lo.min(*p), hi.max(*p)))
    }
}

/// Two that overlap: their places in the list, and how deep.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clash {
    pub one: usize,
    pub other: usize,
    pub deep: f32,
}

/// All pairs that overlap by more than `slack` metres.
pub fn clashes(all: &[Piece], slack: f32) -> Vec<Clash> {
    // Along x, so that only neighbours are compared.
    let boxes: Vec<(Vec2, Vec2)> = all.iter().map(Piece::box_of).collect();
    let mut order: Vec<usize> = (0..all.len()).collect();
    order.sort_by(|a, b| boxes[*a].0.x.total_cmp(&boxes[*b].0.x));
    let mut found = Vec::new();
    for (k, &i) in order.iter().enumerate() {
        for &j in order[k + 1..].iter().take_while(|j| boxes[**j].0.x < boxes[i].1.x) {
            let deep = all[i].sinks_in(&all[j]);
            if deep > slack {
                found.push(Clash { one: i.min(j), other: i.max(j), deep });
            }
        }
    }
    found.sort_by_key(|c| (c.one, c.other));
    found
}

/// The same in words, one line for each.
pub fn report(all: &[Piece], slack: f32) -> Vec<String> {
    let middle = |p: &Piece| p.rim.iter().sum::<Vec2>() / p.rim.len().max(1) as f32;
    clashes(all, slack).into_iter().map(|c| {
        let (a, b) = (&all[c.one], &all[c.other]);
        format!("{} at {:.2} is {:.3} m into {} at {:.2}", a.name, middle(a), c.deep, b.name, middle(b))
    }).collect()
}

/// How deep two outlines are in one another, or, less than nothing, at least how far apart they are. Each is taken
/// as if it had no dents.
pub fn deep(a: &[Vec2], b: &[Vec2]) -> f32 {
    let (a, b) = (hull(a), hull(b));
    if a.is_empty() || b.is_empty() {
        return f32::NEG_INFINITY;
    }
    let along = |all: &[Vec2], way: Vec2| all.iter().map(|p| p.dot(way)).fold((f32::MAX, f32::MIN), |(lo, hi), x| (lo.min(x), hi.max(x)));
    let sides = |all: &[Vec2]| -> Vec<Vec2> { (0..all.len()).map(|i| (all[(i + 1) % all.len()] - all[i]).perp().normalize_or(Vec2::X)).collect() };
    sides(&a).into_iter().chain(sides(&b)).map(|way| {
        let ((a0, a1), (b0, b1)) = (along(&a, way), along(&b, way));
        (a1 - b0).min(b1 - a0)
    }).fold(f32::INFINITY, f32::min)
}

/// The outline around points, without dents.
fn hull(points: &[Vec2]) -> Vec<Vec2> {
    let mut all = points.to_vec();
    all.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    if all.len() < 3 {
        return all;
    }
    let half = |points: &mut dyn Iterator<Item = Vec2>| {
        let mut out: Vec<Vec2> = Vec::new();
        for p in points {
            while out.len() > 1 && (out[out.len() - 1] - out[out.len() - 2]).perp_dot(p - out[out.len() - 1]) <= 0.0 {
                out.pop();
            }
            out.push(p);
        }
        out.pop();
        out
    };
    let mut out = half(&mut all.iter().copied());
    out.extend(half(&mut all.iter().rev().copied()));
    out
}

/// Lays stones from the beginning of a way to its end, as many as there is room for, with at least `gap` metres
/// between any two. `next` makes the outline of one around nothing. What is left over goes evenly between them.
pub fn lay(way: &[Vec2], gap: f32, mut next: impl FnMut() -> Vec<Vec2>) -> Vec<Vec<Vec2>> {
    /// Metres that one is moved on until it is clear.
    const INCH: f32 = 0.01;
    let long: f32 = way.windows(2).map(|w| w[0].distance(w[1])).sum();
    let at = |mut far: f32| {
        for w in way.windows(2) {
            let piece = w[0].distance(w[1]);
            if far <= piece {
                return w[0].lerp(w[1], far / piece.max(1e-6));
            }
            far -= piece;
        }
        way.last().copied().unwrap_or_default()
    };
    let put = |rim: &[Vec2], far: f32| -> Vec<Vec2> { rim.iter().map(|p| *p + at(far)).collect() };
    let (mut stones, mut far): (Vec<(Vec<Vec2>, f32)>, f32) = (Vec::new(), 0.0);
    while far <= long && !way.is_empty() {
        let rim = next();
        if let Some((last, from)) = stones.last() {
            let last = put(last, *from);
            while far <= long && deep(&last, &put(&rim, far)) > -gap {
                far += INCH;
            }
        }
        if far <= long {
            stones.push((rim, far));
            far += INCH;
        }
    }
    let left = long - stones.last().map_or(0.0, |s| s.1);
    let many = stones.len();
    // A single one lies in the middle.
    let spread = |i: usize| if many > 1 { left * i as f32 / (many - 1) as f32 } else { left * 0.5 };
    let spaced: Vec<Vec<Vec2>> = stones.iter().enumerate().map(|(i, (rim, far))| put(rim, far + spread(i))).collect();
    // (Round a sharp bend they could come nearer by that.)
    if spaced.windows(2).all(|w| deep(&w[0], &w[1]) <= -gap * 0.5) { spaced } else { stones.iter().map(|(rim, far)| put(rim, *far)).collect() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square(x: f32, y: f32) -> Piece {
        Piece::slab("square", Vec2::new(x, y), Vec2::new(x + 1.0, y + 1.0), 0.0, 1.0)
    }

    #[test]
    fn what_overlaps_is_found_and_what_touches_is_not() {
        let mut all = vec![square(0.0, 0.0), square(1.0, 0.0), square(1.8, 0.1), square(0.0, 3.0), Piece::round("round", Vec2::new(0.5, 4.3), 0.5, 0.0, 1.0)];
        let found = clashes(&all, 0.01);
        assert_eq!(found.iter().map(|c| (c.one, c.other)).collect::<Vec<_>>(), [(1, 2), (3, 4)]);
        assert!((found[0].deep - 0.2).abs() < 0.001 && (found[1].deep - 0.2).abs() < 0.02, "{found:?}");
        assert!(report(&all, 0.01)[0].contains("square"));
        // One over the other is no clash.
        (all[2].low, all[2].high) = (1.0, 2.0);
        assert_eq!(clashes(&all, 0.01).len(), 1);
        // The corner of a box that only comes near something round.
        assert!(square(0.0, 0.0).sinks_in(&Piece::round("round", Vec2::new(1.4, 1.4), 0.5, 0.0, 1.0)) == 0.0);
    }

    #[test]
    fn stones_along_a_way_never_overlap() {
        let way: Vec<Vec2> = (0..=20).map(|i| i as f32 / 20.0).map(|t| Vec2::new(t * t * 1.6, t * 3.0)).collect();
        let mut turn = 0.0;
        let stones = lay(&way, 0.05, || {
            turn += 1.0;
            (0..7).map(|i| Vec2::from_angle(turn + i as f32 * 0.9) * Vec2::new(0.37, 0.29)).collect()
        });
        assert!((4..=6).contains(&stones.len()), "{}", stones.len());
        for (i, a) in stones.iter().enumerate() {
            assert!(stones[i + 1..].iter().all(|b| deep(a, b) < -0.02));
        }
        assert_eq!(lay(&[Vec2::ZERO, Vec2::new(0.0, 0.3)], 0.05, || square(0.0, 0.0).rim).len(), 1, "no room for two");
        assert!(lay(&[], 0.05, Vec::new).is_empty());
    }
}
