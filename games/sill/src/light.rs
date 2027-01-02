//! How light gets about the house. Points half a metre apart look round once with a few dozen
//! rays; what each of them sees is then lit again and again, so that light which came in at a
//! window reaches the far corners by way of the walls. Done for a whole day at once: it says how
//! bright a spot is, for the plants and for the picture.

use crate::house::{House, Room, Site, cast};
use glam::Vec3;

/// Where the first point is, seen from the corner of a house, and how far apart they are. No wall is nearer
/// to one than a quarter of a metre, so that light does not leak through any.
const FIRST: Vec3 = Vec3::new(-0.25, 0.225, -0.25);
const APART: Vec3 = Vec3::new(0.5, 0.45, 0.5);
const RAYS: usize = 80;
/// How often light is passed on from wall to wall.
const BOUNCES: usize = 4;
/// Hours of the day that count.
const HOURS: [f32; 6] = [7.0, 9.0, 11.0, 13.0, 15.0, 17.0];
const GRASS: Vec3 = Vec3::new(0.1, 0.17, 0.05);

/// The sun and the sky at an hour, 0 to 24.
#[derive(Clone, Copy, Debug)]
pub struct Sky {
    /// Where the light comes from: the sun, or at night the moon.
    pub sun: Vec3,
    pub sunlight: Vec3,
    pub zenith: Vec3,
    pub horizon: Vec3,
    /// 1 by day, 0 at night.
    pub day: f32,
    /// How red it is around sunrise and sunset, 0 to 1.
    pub dusk: f32,
}

impl Sky {
    pub fn at(hour: f32) -> Self {
        use crate::shape::smooth;
        let (sin, cos) = ((hour - 6.0) / 12.0 * std::f32::consts::PI).sin_cos();
        // It rises in the east, stands in the south at noon, and sets in the west.
        let way = Vec3::new(cos, sin * 0.72, sin.abs() * 0.62 + 0.12).normalize_or(Vec3::Y);
        let day = smooth((way.y + 0.09) / 0.34);
        let up = smooth((way.y + 0.01) / 0.14);
        let dusk = day * (1.0 - smooth(way.y / 0.4));
        let zenith = Vec3::new(0.2, 0.46, 1.15).lerp(Vec3::new(0.2, 0.26, 0.5), dusk) * 1.45 * day + Vec3::new(0.0035, 0.006, 0.015);
        let horizon = Vec3::new(0.82, 0.98, 1.14).lerp(Vec3::new(1.15, 0.55, 0.3), dusk * 0.85) * 1.3 * day + Vec3::new(0.007, 0.011, 0.02);
        if up > 0.0 {
            let colour = Vec3::new(1.0, 0.42, 0.14).lerp(Vec3::new(1.0, 0.92, 0.8), smooth(way.y / 0.42));
            return Self { sun: way, sunlight: colour * 6.2 * up, zenith, horizon, day, dusk };
        }
        let moon = Vec3::new(-way.x * 0.6, 0.7, 0.5).normalize_or(Vec3::Y);
        Self { sun: moon, sunlight: Vec3::new(0.05, 0.075, 0.13) * smooth((-way.y - 0.02) / 0.1), zenith, horizon, day, dusk }
    }

    fn around(&self) -> Vec3 {
        (self.zenith + self.horizon) * 0.5
    }

    fn look(&self, way: Vec3) -> Vec3 {
        self.horizon.lerp(self.zenith, way.y.max(0.0).sqrt())
    }
}

#[derive(Clone, Copy)]
enum Sees {
    Sky,
    Grass,
    Wall { at: Vec3, normal: Vec3, colour: Vec3, near: usize },
}

/// Light at a point: how much there is, and how much more of it comes from each way.
#[derive(Clone, Copy, Default)]
struct Glow {
    all: Vec3,
    way: [Vec3; 3],
}

impl Glow {
    /// What falls on a surface that faces `n`.
    fn on(&self, n: Vec3) -> Vec3 {
        let one = |c: usize| {
            let all = self.all[c].max(1e-6);
            let way = Vec3::new(self.way[0][c], self.way[1][c], self.way[2][c]);
            let t = (way.length() / all).min(0.97);
            let q = 0.5 * (1.0 + n.dot(way.normalize_or(n)));
            let (p, a) = (1.0 + 2.0 * t, (1.0 - t) / (1.0 + t));
            all * (a + (1.0 - a) * (p + 1.0) * q.max(0.0).powf(p))
        };
        Vec3::new(one(0), one(1), one(2))
    }

    fn plus(self, o: Glow, by: f32) -> Glow {
        Glow { all: self.all + o.all * by, way: [0, 1, 2].map(|k| self.way[k] + o.way[k] * by) }
    }
}

impl Site {
    /// Points along each axis that are needed for all of its rooms.
    fn points(self) -> [usize; 3] {
        match self {
            Site::Cabin => [20, 6, 20],
            Site::House => [40, 6, 29],
            Site::Apartment => [25, 6, 22],
        }
    }
}

/// The points in one house, and the light at them on an average day.
struct Grid {
    first: Vec3,
    many: [usize; 3],
    day: Vec<Glow>,
}

impl Grid {
    fn new(site: Site) -> Self {
        Self { first: site.origin() + FIRST, many: site.points(), day: Vec::new() }
    }

    fn last(&self) -> Vec3 {
        self.first + APART * Vec3::from_array(self.many.map(|m| m as f32 - 1.0))
    }

    /// How far out in the open a place is: 0 in and by the house, 1 a few steps away from it.
    fn out(&self, p: Vec3) -> f32 {
        /// Metres over which the light by the house goes over into that of the yard.
        const OVER: f32 = 1.5;
        let last = self.last();
        let past = |x: f32, lo: f32, hi: f32| (lo - x).max(x - hi).max(0.0);
        crate::shape::smooth(past(p.x, self.first.x, last.x).max(past(p.z, self.first.z, last.z)) / OVER)
    }

    fn index(&self, p: Vec3) -> usize {
        let q = [0, 1, 2].map(|k| (((p[k] - self.first[k]) / APART[k]).round().max(0.0) as usize).min(self.many[k] - 1));
        q[0] + self.many[0] * (q[1] + self.many[1] * q[2])
    }

    fn place(&self, i: usize) -> Vec3 {
        let [wide, high, _] = self.many;
        self.first + APART * Vec3::new((i % wide) as f32, (i / wide % high) as f32, (i / (wide * high)) as f32)
    }
}

pub struct Light {
    /// In the order of [`Site::ALL`].
    grids: Vec<Grid>,
    /// An average day under the open sky, away from the houses.
    open: Glow,
}

/// How much of the sun gets to a point, as far as walls and windows go: 0 or 1.
pub fn sunlit(h: &House, p: Vec3, sun: Vec3) -> f32 {
    if sun.y <= 0.0 {
        return 0.0;
    }
    let under = Site::at(p).roofed().iter().any(|[w, n, e, s]| p.x > w - 0.05 && p.x < e + 0.05 && p.z > n - 0.05 && p.z < s + 0.05);
    if p.y >= 2.85 || !under {
        return 1.0;
    }
    let through = h.openings.iter().any(|o| {
        let t = (o.at[o.axis] - p[o.axis]) / sun[o.axis];
        let q = p + sun * t;
        t.is_finite() && t > 0.0 && (0..3).all(|k| k == o.axis || (q[k] - o.at[k]).abs() < o.half[k])
    });
    // Through a window of this room, not of one two walls away.
    if through && cast(&h.solids, p, sun, 30.0).is_none_or(|hit| !h.solids[hit.which].shades) { 1.0 } else { 0.0 }
}

impl Light {
    pub fn bake(h: &House) -> Self {
        let rays: Vec<Vec3> = (0..RAYS).map(|i| {
            let y = 1.0 - 2.0 * (i as f32 + 0.5) / RAYS as f32;
            let (sin, cos) = (i as f32 * 2.399_96).sin_cos();
            Vec3::new(cos, 0.0, sin) * (1.0 - y * y).sqrt() + Vec3::Y * y
        }).collect();
        // Each house on a thread of its own.
        let grids = std::thread::scope(|threads| {
            let busy = Site::ALL.map(|site| (site, threads.spawn({ let rays = &rays; move || Grid::bake(h, site, rays) })));
            busy.into_iter().map(|(site, t)| t.join().unwrap_or_else(|_| { let g = Grid::new(site); Grid { day: vec![Glow::default(); g.many.iter().product()], ..g } })).collect()
        });
        let mut open = Glow::default();
        for hour in HOURS {
            let sky = Sky::at(hour);
            let grass = GRASS * (sky.sunlight * sky.sun.y.max(0.0) + sky.around());
            for way in &rays {
                let c = if way.y < 0.0 { grass } else { sky.look(*way) } / (RAYS * HOURS.len()) as f32;
                open.all += c;
                for k in 0..3 {
                    open.way[k] += c * way[k];
                }
            }
        }
        Self { grids, open }
    }
}

impl Grid {
    fn bake(h: &House, site: Site, rays: &[Vec3]) -> Self {
        let grid = Self::new(site);
        let many = grid.many.iter().product();
        let walls: Vec<_> = h.solids.iter().filter(|s| s.shades && Site::at(s.lo) == site).copied().collect();
        // Nothing is seen from inside a wall.
        let sees: Vec<Option<Vec<Sees>>> = (0..many).map(|i| {
            let p = grid.place(i);
            if walls.iter().any(|s| p.cmpgt(s.lo).all() && p.cmplt(s.hi).all()) {
                return None;
            }
            Some(rays.iter().map(|way| match cast(&walls, p, *way, 60.0) {
                Some(hit) => {
                    // Paler than it is: colours would else mix to brown on their way.
                    let c = walls[hit.which].colour;
                    let grey = c.dot(Vec3::new(0.3, 0.6, 0.1));
                    Sees::Wall { at: hit.at + hit.normal * 0.02, normal: hit.normal, colour: c.lerp(Vec3::splat(grey), 0.45).min(Vec3::splat(0.88)), near: grid.index(hit.at + hit.normal * 0.22) }
                }
                None if way.y < -0.02 => Sees::Grass,
                None => Sees::Sky,
            }).collect())
        }).collect();
        let mut day = vec![Glow::default(); many];
        let mut now = day.clone();
        for hour in HOURS {
            let sky = Sky::at(hour);
            // The sun on what is seen is the same at every bounce.
            let sun: Vec<Vec<f32>> = sees.iter().map(|s| s.iter().flatten().map(|s| match s {
                Sees::Wall { at, normal, .. } if normal.dot(sky.sun) > 0.0 => normal.dot(sky.sun) * sunlit(h, *at, sky.sun),
                _ => 0.0,
            }).collect()).collect();
            let grass = GRASS * (sky.sunlight * sky.sun.y.max(0.0) + sky.around());
            for _ in 0..BOUNCES {
                let mut next: Vec<Glow> = sees.iter().zip(&sun).map(|(sees, sun)| {
                    let mut g = Glow::default();
                    for ((way, s), sun) in rays.iter().zip(sees.iter().flatten()).zip(sun) {
                        let c = match s {
                            Sees::Sky => sky.look(*way),
                            Sees::Grass => grass,
                            Sees::Wall { normal, colour, near, .. } => *colour * (now[*near].on(*normal) + sky.sunlight * *sun),
                        } / RAYS as f32;
                        g.all += c;
                        for k in 0..3 {
                            g.way[k] += c * way[k];
                        }
                    }
                    g
                }).collect();
                grid.settle(&mut next, &sees);
                now = next;
            }
            for (d, n) in day.iter_mut().zip(&now) {
                *d = d.plus(*n, 1.0 / HOURS.len() as f32);
            }
        }
        Self { day, ..grid }
    }
}

impl Light {
    fn grid(&self, p: Vec3) -> &Grid {
        &self.grids[Site::at(p) as usize]
    }

    /// What falls on a surface on an average day; about 1 out of doors.
    pub fn falls(&self, p: Vec3, n: Vec3) -> Vec3 {
        // Off the wall it belongs to, and out of the walls beside it.
        let mut p = p + n * 0.2;
        if let Some(room) = Room::at(p - n * 0.1).or(Room::at(p)) {
            let [w, north, e, s] = room.bounds();
            (p.x, p.z) = (p.x.clamp(w + 0.25, e - 0.25), p.z.clamp(north + 0.25, s - 0.25));
        }
        let grid = self.grid(p);
        let q = ((p - grid.first) / APART).clamp(Vec3::ZERO, Vec3::from_array(grid.many.map(|m| m as f32 - 1.001)));
        let (low, part) = (q.floor(), q - q.floor());
        let mut g = Glow::default();
        for corner in 0..8 {
            let up = Vec3::new((corner & 1) as f32, (corner >> 1 & 1) as f32, (corner >> 2) as f32);
            let share = (up * part + (Vec3::ONE - up) * (Vec3::ONE - part)).to_array().iter().product::<f32>();
            let at = low + up;
            g = g.plus(grid.day[at.x as usize + grid.many[0] * (at.y as usize + grid.many[1] * at.z as usize)], share);
        }
        let out = grid.out(p);
        Glow::default().plus(g, 1.0 - out).plus(self.open, out).on(n)
    }

    /// How bright it is there for a plant over the day, from 0, dark, to 1, full sun.
    pub fn daily(&self, h: &House, p: Vec3) -> f32 {
        const SUN: [f32; 5] = [8.0, 10.0, 12.0, 14.0, 16.0];
        // In the yard the house throws its shadow.
        let shone_on = |sun: Vec3| if House::indoors(p) { sunlit(h, p, sun) } else if cast(&h.solids, p + Vec3::Y * 0.1, sun, 30.0).is_none_or(|hit| !h.solids[hit.which].shades) { 1.0 } else { 0.0 };
        let sun = SUN.iter().map(|hour| shone_on(Sky::at(*hour).sun)).sum::<f32>() / SUN.len() as f32;
        let grid = self.grid(p);
        let around = grid.day[grid.index(p)].all.lerp(self.open.all, grid.out(p)).dot(Vec3::new(0.3, 0.55, 0.15));
        ((around * 0.62 + sun * 0.5).sqrt() * 1.05).clamp(0.0, 1.0)
    }

    /// Which way most of it comes from, level.
    pub fn toward(&self, p: Vec3) -> Vec3 {
        let grid = self.grid(p);
        let g = &grid.day[grid.index(p)];
        let sum = |k: usize| g.way[k].dot(Vec3::ONE);
        Vec3::new(sum(0), 0.0, sum(2)).normalize_or(Vec3::Z)
    }
}

impl Grid {
    /// Fills in the points inside furniture from those beside them, and evens out neighbours in one room.
    fn settle(&self, g: &mut [Glow], sees: &[Option<Vec<Sees>>]) {
        let steps = [1, self.many[0], self.many[0] * self.many[1]];
        let beside = |i: usize, k: usize| {
            let c = i / steps[k] % self.many[k];
            [(c > 0).then(|| i - steps[k]), (c + 1 < self.many[k]).then(|| i + steps[k])]
        };
        let was = g.to_vec();
        for (i, own) in sees.iter().enumerate() {
            if own.is_none() {
                let near: Vec<usize> = (0..3).flat_map(|k| beside(i, k)).flatten().filter(|j| sees[*j].is_some()).collect();
                g[i] = near.iter().fold(Glow::default(), |sum, j| sum.plus(was[*j], 1.0 / near.len() as f32));
            }
        }
        let rooms: Vec<Option<Room>> = (0..g.len()).map(|i| Room::at(self.place(i))).collect();
        for k in [0, 2] {
            let was = g.to_vec();
            for i in 0..g.len() {
                let near: Vec<usize> = beside(i, k).into_iter().flatten().filter(|j| rooms[*j] == rooms[i]).collect();
                let share = 1.0 / (2.0 + near.len() as f32);
                g[i] = near.iter().fold(Glow::default().plus(was[i], 2.0 * share), |sum, j| sum.plus(was[*j], share));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_brighter_by_the_window() {
        let h = House::new();
        let l = Light::bake(&h);
        let at = |x, y, z| l.daily(&h, Vec3::new(x, y, z));
        let (deck, sunroom, sill, corner) = (at(5.0, 0.5, 11.5), at(10.0, 1.0, 2.0), at(0.4, 0.8, 7.0), at(2.5, 0.8, 3.5));
        println!("deck {deck:.2} sunroom {sunroom:.2} sill {sill:.2} corner {corner:.2}");
        assert!(deck > 0.9 && sunroom > corner && sill > corner && corner > 0.1 && corner < 0.5);
        // The wing has windows of its own.
        assert!(at(17.0, 1.0, 4.6) > at(17.0, 1.0, 6.6) && at(17.0, 1.0, 8.5) > 0.03);
        // Out in the yard, and in the shadow north of the house.
        let (lawn, north) = (at(12.0, 0.0, 17.0), at(9.0, 0.0, -0.6));
        println!("lawn {lawn:.2} north {north:.2}");
        assert!(lawn > 0.9 && north < lawn - 0.1 && north > 0.3);
        // The cabin: bright by its windows, and darker where the stove is.
        let c = |x, y, z| at(crate::house::CABIN.x + x, y, z);
        let (chest, table, stove, nook, porch, meadow) = (c(0.4, 0.8, 3.4), c(1.4, 0.95, 5.5), c(1.0, 0.8, 1.0), c(6.5, 0.8, 1.2), c(6.0, 0.6, 7.4), c(12.0, 0.0, 12.0));
        println!("chest {chest:.2} table {table:.2} stove {stove:.2} nook {nook:.2} porch {porch:.2} meadow {meadow:.2}");
        assert!(porch > 0.85 && meadow > 0.9 && chest > stove && table > stove && table > 0.55 && nook > 0.1);
        // Plants by the west window lean west.
        assert!(l.toward(Vec3::new(0.6, 1.0, 7.0)).x < -0.5);
        assert!(l.falls(Vec3::new(3.0, 0.0, 9.0), Vec3::Y).min_element() > 0.0);
    }

    #[test]
    fn the_sun_goes_round() {
        assert!(Sky::at(7.0).sun.x > 0.5 && Sky::at(17.0).sun.x < -0.5);
        assert!(Sky::at(12.0).sun.z > 0.0 && Sky::at(12.0).day > 0.99);
        assert!(Sky::at(0.0).day < 0.01 && Sky::at(0.0).sunlight.length() < 0.3);
    }
}
