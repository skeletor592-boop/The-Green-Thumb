//! Racetracks. Each is a handful of points that a smooth line goes through; the road, the
//! fences, the bridges and the start all follow from it.

use super::*;
use crate::level::{Boost, Road};

/// Number of the first track.
pub const FIRST: usize = 221;

static TRACKS: LazyLock<Vec<Level>> = LazyLock::new(make);

pub fn all() -> &'static [Level] {
    &TRACKS
}

/// How far from the middle a track may reach.
const FAR: Vec3 = vec3(95.0, 0.0, 62.0);

struct Track(Level);

impl Track {
    /// `points` are (along, across, up); the finishing line is at the first, going to the second.
    fn new(name: &'static str, place: Place, blurb: &'static str, y: f32, wide: f32, points: &[[f32; 3]]) -> Self {
        let mut l = Level::new(name, place, blurb, "Slow in, fast out. Off the road does not count.");
        l.sport = Sport::Laps;
        l.start = vec3(0.0, y, 0.0);
        l.ring = 64.6;
        l.floor = y - 5.0;
        l.goal = Zone::new([-FAR.x, y - 60.0, -FAR.z], [FAR.x, y + 90.0, FAR.z]);
        l.room = vec3(16.0, 14.0, 13.0);
        l.bell = 240.0;
        (l.par_parts, l.par_time) = (60, 60.0);
        l.road = Road { line: smooth(points, y), wide, laps: 3 };
        Self(l)
    }

    fn block(mut self, lo: [f32; 3], hi: [f32; 3], ground: Ground, colour: u32) -> Self {
        let up = Vec3::Y * self.0.start.y;
        self.0.blocks.push(Block::span(Vec3::from_array(lo) + up, Vec3::from_array(hi) + up, ground, colour));
        self
    }

    /// What the track lies on.
    fn floor(self, thick: f32, ground: Ground, colour: u32) -> Self {
        self.block([-FAR.x, -thick, -FAR.z], [FAR.x, 0.0, FAR.z], ground, colour)
    }

    /// Four legs to the ground of the room.
    fn legs(mut self, thick: f32, ground: Ground, colour: u32) -> Self {
        for x in [-FAR.x + 1.0, FAR.x - 7.0] { for z in [-FAR.z + 1.0, FAR.z - 7.0] {
            let low = BELOW - self.0.start.y;
            self = self.block([x, low, z], [x + 6.0, -thick, z + 6.0], ground, colour);
        } }
        self
    }

    /// How far two bits of road are apart when they are not the same bit.
    fn clear(&self, at: Vec3, own: i32) -> bool {
        let r = &self.0.road;
        let n = r.line.len() as i32;
        (0..n).filter(|k| { let d = (k - own).rem_euclid(n); d.min(n - d) > 10 }).all(|k| { let d = r.at(k) - at; d.y.abs() > 5.0 || vec3(d.x, 0.0, d.z).length() > r.wide * 0.5 + 1.0 })
    }

    /// Low walls of bricks along both edges, or only along the outside of the loop.
    fn fence(mut self, both: bool, high: f32, ground: Ground, colours: [u32; 2]) -> Self {
        let r = self.0.road.clone();
        let mid = r.line.iter().sum::<Vec3>() / r.line.len() as f32;
        for (k, i) in (0..r.line.len() as i32).step_by(2).enumerate() {
            for side in [-1.0, 1.0] {
                let edge = |j: i32| { let w = r.way(j); r.at(j) + vec3(-w.z, 0.0, w.x) * side * (r.wide * 0.5 + 0.6) };
                let (a, b) = (edge(i), edge(i + 2));
                let at = (a + b) * 0.5;
                if !both && at.distance(mid) < r.at(i + 1).distance(mid) { continue }
                if !self.clear(at, i) || at.x.abs() > FAR.x - 0.4 || at.z.abs() > FAR.z - 0.4 { continue }
                let long = (b - a).length() + 0.3;
                self.0.blocks.push(Block { at: at + Vec3::Y * (high * 0.5 - 0.1), size: vec3(long, high + 0.2, 1.2), rot: turn(b - a), slick: true, ..Block::span(Vec3::ZERO, Vec3::ONE, ground, colours[k % 2]) });
            }
        }
        self
    }

    /// A road on stilts wherever the line leaves the ground.
    fn bridge(mut self, ground: Ground, colour: u32) -> Self {
        let r = self.0.road.clone();
        let y = self.0.start.y;
        for i in (0..r.line.len() as i32).step_by(2) {
            let (a, b) = (r.at(i), r.at(i + 2));
            if a.y.max(b.y) < y + 0.1 { continue }
            let rot = turn(b - a);
            self.0.blocks.push(Block { at: (a + b) * 0.5 - rot * Vec3::Y * 0.5, size: vec3((b - a).length() + 0.5, 1.0, r.wide + 2.4), rot, ..Block::span(Vec3::ZERO, Vec3::ONE, ground, colour) });
            if i % 12 == 0 && a.y > y + 2.0 {
                let w = r.way(i);
                for side in [-1.0, 1.0] {
                    let at = a + vec3(-w.z, 0.0, w.x) * side * (r.wide * 0.5 + 0.2);
                    let mut foot = at;
                    foot.y = y;
                    if self.clear(foot, i) { self.0.blocks.push(Block::span(vec3(at.x - 0.7, y, at.z - 0.7), vec3(at.x + 0.7, a.y - 0.8, at.z + 0.7), ground, colour)) }
                }
            }
        }
        self
    }

    /// Where a share of the way round is.
    fn spot(&self, share: f32) -> i32 {
        (share * self.0.road.line.len() as f32) as i32
    }

    fn boost(mut self, share: f32) -> Self {
        let i = self.spot(share);
        self.0.boosts.push(Boost { at: self.0.road.at(i), way: self.0.road.way(i) });
        self
    }

    /// Something to fly from.
    fn jump(self, share: f32, high: f32, ground: Ground, colour: u32) -> Self {
        let long = high * 3.6;
        let wide = self.0.road.wide - 1.0;
        self.lay(share, 0.0, vec3(long, high, wide), Form::Ramp, ground, colour)
    }

    /// A thing on the road: a share of the way round, and studs to the right of the middle.
    fn lay(mut self, share: f32, right: f32, size: Vec3, form: Form, ground: Ground, colour: u32) -> Self {
        let i = self.spot(share);
        let (at, way) = (self.0.road.at(i), self.0.road.way(i));
        self.0.blocks.push(Block { at: at + vec3(-way.z, 0.0, way.x) * right + Vec3::Y * size.y * 0.5, size, rot: turn(way), form, ..Block::span(Vec3::ZERO, Vec3::ONE, ground, colour) });
        self
    }

    /// Low ridges across the road.
    fn bumps(mut self, share: f32, many: i32, ground: Ground, colour: u32) -> Self {
        let i = self.spot(share);
        for k in 0..many {
            let (at, way) = (self.0.road.at(i + k * 3), self.0.road.way(i + k * 3));
            self.0.blocks.push(Block { at: at - Vec3::Y * 0.35, size: vec3(1.4, 1.4, self.0.road.wide - 0.5), rot: turn(way) * Quat::from_rotation_z(std::f32::consts::FRAC_PI_4), ..Block::span(Vec3::ZERO, Vec3::ONE, ground, colour) });
        }
        self
    }

    fn with(mut self, f: impl FnOnce(&mut Level)) -> Self {
        f(&mut self.0);
        self
    }
}

/// Turns x along `way`, leaning with it.
fn turn(way: Vec3) -> Quat {
    let flat = vec3(way.x, 0.0, way.z);
    Quat::from_rotation_y((-way.z).atan2(way.x)) * Quat::from_rotation_z(way.y.atan2(flat.length()))
}

/// A closed curve through all points, a point every [`Road::STEP`] studs.
fn smooth(points: &[[f32; 3]], y: f32) -> Vec<Vec3> {
    let n = points.len();
    let p = |i: usize| { let a = points[i % n]; vec3(a[0], a[2] + y, a[1]) };
    let mut fine = Vec::new();
    for i in 0..n {
        let (a, b, c, d) = (p(i + n - 1), p(i), p(i + 1), p(i + 2));
        // Tangents as long as the stretch they belong to: no loops where points are close.
        let far = b.distance(c);
        let t1 = (c - a) / (a.distance(b) + far) * far;
        let t2 = (d - b) / (far + c.distance(d)) * far;
        for k in 0..64 {
            let t = k as f32 / 64.0;
            let (t_2, t_3) = (t * t, t * t * t);
            let mut at = b * (2.0 * t_3 - 3.0 * t_2 + 1.0) + t1 * (t_3 - 2.0 * t_2 + t) + c * (3.0 * t_2 - 2.0 * t_3) + t2 * (t_3 - t_2);
            // Up and down goes evenly, so that flat stays flat.
            at.y = b.y + (c.y - b.y) * (3.0 * t_2 - 2.0 * t_3);
            fine.push(at);
        }
    }
    fine.push(fine[0]);
    let all: f32 = fine.windows(2).map(|w| w[0].distance(w[1])).sum();
    let many = (all / Road::STEP).round() as usize;
    let step = all / many as f32;
    let (mut out, mut gone) = (Vec::with_capacity(many), 0.0);
    for w in fine.windows(2) {
        let far = w[0].distance(w[1]);
        while out.len() < many && out.len() as f32 * step <= gone + far { out.push(w[0].lerp(w[1], ((out.len() as f32 * step - gone) / far.max(1e-6)).clamp(0.0, 1.0))) }
        gone += far;
    }
    out
}

fn make() -> Vec<Level> {
    use Ground as G;
    use Place as P;
    const F: f32 = 0.0;
    vec![
        Track::new("Carpet Circuit", P::Floor, "Once round the rug. Wide, friendly, and fenced in with bricks.", arenas::LOW + 0.8, 20.0,
            &[[0.0, 46.0, F], [50.0, 46.0, F], [78.0, 24.0, F], [70.0, -8.0, F], [38.0, -14.0, F], [22.0, -38.0, F], [-10.0, -46.0, F], [-56.0, -42.0, F], [-80.0, -10.0, F], [-68.0, 34.0, F], [-40.0, 46.0, F]])
            .floor(1.8, G::Carpet, 0x4f7391).fence(true, 1.8, G::Plastic, [RED, WHITE]).boost(0.03),
        Track::new("Pavement Prix", P::FrontYard, "Chalk on warm concrete, and a hairpin round the flower bed.", arenas::LOW + 0.8, 19.0,
            &[[-10.0, 48.0, F], [46.0, 48.0, F], [82.0, 38.0, F], [80.0, 8.0, F], [46.0, 10.0, F], [4.0, 14.0, F], [-14.0, -4.0, F], [8.0, -22.0, F], [42.0, -19.0, F], [58.0, -26.0, F], [58.0, -42.0, F], [40.0, -50.0, F], [0.0, -50.0, F], [-60.0, -46.0, F], [-80.0, -14.0, F], [-76.0, 30.0, F], [-50.0, 48.0, F]])
            .floor(1.8, G::Concrete, 0xb9b2a4).fence(true, 1.8, G::Plastic, [YELLOW, BLUE]).boost(0.02).boost(0.62),
        Track::new("Kitchen Table 500", P::Kitchen, "Round the edge of the table. There is no fence in the corners.", 0.0, 20.0,
            &[[0.0, 47.0, F], [54.0, 47.0, F], [80.0, 28.0, F], [80.0, -28.0, F], [54.0, -47.0, F], [22.0, -45.0, F], [0.0, -34.0, F], [-22.0, -45.0, F], [-54.0, -47.0, F], [-80.0, -28.0, F], [-80.0, 28.0, F], [-54.0, 47.0, F]])
            .floor(1.8, G::Wood, PINE).legs(1.8, G::Wood, OAK).fence(true, 1.6, G::Paper, [0xf4f2ec, 0x4aa3a0])
            .with(|l| l.blocks.retain(|b| b.size.z != 1.2 || (b.at.x.abs() < 62.0 || b.at.z.abs() < 30.0) || b.at.length() < 82.0)).boost(0.04).boost(0.54),
        Track::new("Garage Eight", P::Garage, "It crosses itself. Look out from the bridge.", 0.0, 19.0,
            &[[-24.0, 46.0, F], [2.0, 36.0, F], [18.0, 14.0, F], [40.0, -20.0, F], [62.0, -40.0, F], [82.0, -20.0, F], [82.0, 24.0, F], [58.0, 44.0, 0.0], [38.0, 24.0, 5.0], [8.0, -8.0, 9.5], [-14.0, -30.0, 5.0], [-38.0, -46.0, 0.0], [-68.0, -44.0, F], [-82.0, -14.0, F], [-80.0, 26.0, F], [-60.0, 46.0, F]])
            .floor(1.6, G::Concrete, 0x767d85).legs(1.6, G::Metal, DARK).bridge(G::Metal, STEEL).fence(true, 1.9, G::Rubber, [0x24272c, YELLOW]).boost(0.38),
        Track::new("Sandcastle Speedway", P::Beach, "Three dunes to fly from, and sand that lets go.", 0.0, 21.0,
            &[[0.0, 46.0, F], [48.0, 47.0, F], [80.0, 26.0, F], [72.0, -8.0, F], [80.0, -36.0, F], [50.0, -48.0, F], [0.0, -40.0, F], [-46.0, -48.0, F], [-80.0, -32.0, F], [-66.0, 0.0, F], [-80.0, 30.0, F], [-50.0, 47.0, F]])
            .floor(1.6, G::Sand, SAND).legs(1.6, G::Wood, OAK).fence(true, 2.2, G::Plastic, [BLUE, YELLOW]).jump(0.12, 2.2, G::Wood, 0xc0703a).jump(0.47, 2.6, G::Wood, 0xc0703a).jump(0.85, 1.8, G::Wood, 0xc0703a),
        Track::new("Ice Ring", P::Winter, "Every bend is frozen. Steer before you need to.", 0.0, 22.0,
            &[[0.0, 44.0, F], [48.0, 44.0, F], [78.0, 18.0, F], [70.0, -28.0, F], [34.0, -44.0, F], [4.0, -20.0, F], [-26.0, -8.0, F], [-48.0, -38.0, F], [-78.0, -26.0, F], [-80.0, 16.0, F], [-48.0, 44.0, F]])
            .floor(1.6, G::Fabric, 0xeaf2f8).legs(1.6, G::Wood, WALNUT).fence(true, 2.0, G::Fabric, [0xffffff, 0x7fb6d8])
            .block([58.0, 0.0, 10.0], [90.0, 0.13, 40.0], G::Slippery, 0xa9d8ee).block([40.0, 0.0, -56.0], [88.0, 0.13, -20.0], G::Slippery, 0xa9d8ee).block([-92.0, 0.0, -40.0], [-60.0, 0.13, 4.0], G::Slippery, 0xa9d8ee),
        Track::new("Icing Rally", P::Party, "Sugar bumps, candle gates and four ways to go faster.", 0.0, 20.0,
            &[[4.0, 46.0, F], [40.0, 46.0, F], [60.0, 26.0, F], [82.5, 12.0, F], [80.0, -28.0, F], [50.0, -46.0, F], [16.0, -30.0, F], [-12.0, -14.0, F], [-34.0, -36.0, F], [-66.0, -46.0, F], [-82.0, -18.0, F], [-73.0, 7.0, F], [-75.0, 28.0, F], [-46.0, 46.0, F]])
            .floor(1.8, G::Fabric, 0xf6ead2).legs(1.8, G::Wood, WALNUT).fence(true, 1.8, G::Plastic, [0xe86a9a, 0x7fd0c0]).bumps(0.3, 3, G::Plastic, 0xffffff).bumps(0.7, 3, G::Plastic, 0xffffff).boost(0.02).boost(0.25).boost(0.52).boost(0.93),
        Track::new("Sea of Speed", P::Moon, "Little weight and less grip. Go easy on the throttle.", 0.0, 22.0,
            &[[0.0, 45.0, F], [54.0, 46.0, F], [79.0, 20.0, F], [79.0, -20.0, F], [48.0, -46.0, F], [-6.0, -46.0, F], [-56.0, -44.0, F], [-82.0, -18.0, F], [-73.0, 10.0, F], [-77.0, 32.0, F], [-46.0, 46.0, F]])
            .floor(1.6, G::Stone, 0xa4a199).legs(1.6, G::Metal, DARK).fence(true, 4.0, G::Stone, [0x85827c, 0x94918a]).jump(0.45, 0.9, G::Metal, 0xe87a1e).boost(0.4)
            .with(|l| l.gravity = 0.6),
        Track::new("Scaffold Scramble", P::Site, "Up to the first floor, along the planks, and down again.", 0.0, 20.0,
            &[[0.0, 46.0, F], [40.0, 46.0, F], [68.0, 41.0, 0.0], [82.0, 12.0, 4.0], [78.0, -24.0, 7.0], [50.0, -46.0, 7.0], [10.0, -46.0, 7.0], [-30.0, -46.0, 3.5], [-66.0, -44.0, 0.0], [-82.0, -14.0, F], [-69.0, 5.0, F], [-78.0, 30.0, F], [-50.0, 46.0, F]])
            .floor(1.6, G::Concrete, 0xa69f92).legs(1.6, G::Concrete, STONE).bridge(G::Wood, 0xc79a5c).fence(true, 2.0, G::Metal, [0xe87a1e, WHITE]).boost(0.24),
        Track::new("Toy Box Oval", P::Bedroom, "Two straights, two bends. Nothing to do but go.", 0.0, 24.0,
            &[[0.0, 40.0, F], [40.0, 40.0, F], [72.0, 26.0, F], [80.0, 0.0, F], [72.0, -26.0, F], [40.0, -40.0, F], [-40.0, -40.0, F], [-72.0, -26.0, F], [-80.0, 0.0, F], [-72.0, 26.0, F], [-40.0, 40.0, F]])
            .floor(1.6, G::Plastic, 0x5fae6e).legs(1.6, G::Wood, PINE).fence(true, 2.0, G::Plastic, [RED, YELLOW]).boost(0.06).boost(0.55).with(|l| l.road.laps = 4),
    ].into_iter().map(|t| t.0).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_close_and_stay_on_their_floor() {
        assert!(all().len() >= 8);
        for (i, l) in all().iter().enumerate() {
            assert_eq!(number(FIRST + i).name, l.name);
            let r = &l.road;
            assert!(r.length() > 300.0 && r.length() < 900.0, "{}: {}", l.name, r.length());
            for k in 0..r.line.len() as i32 {
                let (a, b) = (r.at(k), r.at(k + 1));
                assert!((a.distance(b) - Road::STEP).abs() < 0.35, "{} {k}: {}", l.name, a.distance(b));
                assert!(a.x.abs() + r.wide * 0.5 < FAR.x + 0.1 && a.z.abs() + r.wide * 0.5 < FAR.z + 0.1, "{}: the road leaves the floor at {a}", l.name);
                // No sharper than a machine can turn at speed.
                assert!(r.way(k).angle_between(r.way(k + 4)) < 1.0, "{}: too sharp at {a}", l.name);
            }
            // The grid is on a straight: eight machines have to stand there.
            assert!(r.way(-32).angle_between(r.way(0)) < 1.5, "{}: {}", l.name, r.way(-32).angle_between(r.way(0)));
        }
    }
}
