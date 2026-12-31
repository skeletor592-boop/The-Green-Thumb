//! The room around a level: walls, furniture and big everyday things, never inside the lane the
//! machines drive in. All of it is solid, so what falls off the course lands on the furniture and
//! the floor, and small things there get knocked about. One stud is about a centimetre and a half, the
//! floor is 46 studs below the desk tops, and the camera mostly looks from +z towards -z.

use bevy::math::{Quat, Vec3, vec3};
use oz_brick::{
    level::{Ground, Level, Place, Sport},
    part::Prim,
    sim::{Pose, Sim, Thing},
};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

/// The floor of every room.
pub const FLOOR: f32 = -46.0;
/// Nothing solid comes closer to the middle of the lane than this.
pub const CLEAR: f32 = 16.0;

#[derive(Clone, Copy, Debug)]
pub struct Bit {
    pub prim: Prim,
    pub at: Vec3,
    pub rot: Quat,
    pub ground: Ground,
    pub colour: u32,
    /// Shines by itself, this strongly.
    pub glow: f32,
    /// Bubbles, falling snow and clouds are not.
    pub solid: bool,
}

/// Everything a place needs besides the level itself.
#[derive(Clone, Debug, Default)]
pub struct Set {
    pub bits: Vec<Bit>,
    /// Posts and trestles under parts of the level that would otherwise hang in the air.
    pub supports: Vec<Bit>,
    /// Walls and floor: they catch shadows, and let the sun in from outside.
    pub shell: Vec<Bit>,
    /// Things that are not fixed to anything, each made of a few bits.
    pub loose: Vec<Vec<Bit>>,
    /// Lamps: where, colour, brightness, reach.
    pub lamps: Vec<(Vec3, u32, f32, f32)>,
    seed: u32,
    /// Another room follows on the left or the right: no wall there, and the room ends here.
    open: [Option<f32>; 2],
    /// Only what fills the space between here and there: the ground, fences and hills are up.
    fill: Option<(f32, f32)>,
}

/// Light and air of a place.
#[derive(Clone, Copy, Debug)]
pub struct Mood {
    /// Colour and strength (lux) of the sun, moon or big window, and where it shines towards.
    pub sun: u32,
    pub lux: f32,
    pub towards: Vec3,
    /// Light from above, from the sides and from below.
    pub sky: u32,
    pub side: u32,
    pub below: u32,
    pub fill: f32,
    /// What is seen past the edge of the set, and how far one sees.
    pub air: u32,
    pub far: f32,
    pub indoors: bool,
}

pub fn mood(place: Place) -> Mood {
    let room = Mood { sun: 0xffe6c4, lux: 9000.0, towards: vec3(0.45, -1.0, -0.62), sky: 0xfff4e6, side: 0xd8cfc4, below: 0x8a7a68, fill: 520.0, air: 0xb9aa98, far: 900.0, indoors: true };
    let open = Mood { sun: 0xfff1d6, lux: 14000.0, towards: vec3(0.5, -1.0, -0.55), sky: 0x9cc8f4, side: 0xcfe2ee, below: 0x7c8a5c, fill: 640.0, air: 0xa9d0ee, far: 1300.0, indoors: false };
    match place {
        Place::Bedroom => room,
        Place::Kitchen => Mood { sun: 0xfff2dc, lux: 11000.0, sky: 0xffffff, side: 0xe4e2dc, fill: 600.0, air: 0xcfd2cc, ..room },
        Place::Garage => Mood { sun: 0xf4f0e6, lux: 6500.0, sky: 0xd8e4ee, side: 0xa8a8a4, below: 0x5c5a56, fill: 430.0, air: 0x8a8d8e, ..room },
        Place::LivingRoom => Mood { sun: 0xffc890, lux: 8000.0, towards: vec3(0.8, -0.8, -0.5), sky: 0xffe2c0, side: 0xc8a888, below: 0x6a4c38, fill: 420.0, air: 0xa88468, ..room },
        Place::Mall => Mood { sun: 0xe4ecff, lux: 7000.0, sky: 0xe8eeff, side: 0xb8b8d0, below: 0x8c8880, fill: 520.0, air: 0x8e90a8, far: 1100.0, ..room },
        Place::Backyard => open,
        Place::Playground => Mood { towards: vec3(-0.4, -1.0, -0.6), ..open },
        Place::Workshop => Mood { sun: 0x9fb8ff, lux: 1800.0, sky: 0x3a4a78, side: 0x2c3048, below: 0x1c1a20, fill: 420.0, air: 0x151a2c, far: 700.0, ..room },
        Place::Bathroom => Mood { sun: 0xf6fbff, lux: 10000.0, sky: 0xf4fbff, side: 0xd4e6e4, below: 0x9cb4b0, fill: 640.0, air: 0xc4dcd8, ..room },
        Place::Classroom => Mood { sun: 0xfff4d8, lux: 11000.0, sky: 0xfdf8ea, side: 0xdcd8c4, below: 0x8a7c60, fill: 560.0, air: 0xc8c6b0, ..room },
        Place::Beach => Mood { sun: 0xfff0cc, lux: 17000.0, sky: 0x86c4f2, side: 0xd8ecf4, below: 0xd4bc84, fill: 720.0, air: 0xb4dcf2, ..open },
        Place::Winter => Mood { sun: 0xffeedd, lux: 10000.0, towards: vec3(0.8, -0.7, -0.5), sky: 0xa8c4e6, side: 0xdce8f4, below: 0xc8d8e8, fill: 720.0, air: 0xcfdeec, far: 900.0, ..open },
        Place::Site => Mood { sun: 0xffdcae, lux: 12000.0, towards: vec3(0.8, -0.8, -0.45), sky: 0xa4c0da, side: 0xe0ccb0, below: 0x8a7050, fill: 560.0, air: 0xd8c8b0, ..open },
        Place::Party => Mood { sun: 0xffe0c8, lux: 9500.0, sky: 0xfff0f4, side: 0xf0d4dc, below: 0xa88890, fill: 560.0, air: 0xe8c4cc, ..room },
        Place::Attic => Mood { sun: 0xb8c4ff, lux: 3200.0, towards: vec3(0.7, -0.9, -0.4), sky: 0x5a5c84, side: 0x4a4050, below: 0x2c2220, fill: 430.0, air: 0x282434, far: 700.0, ..room },
        Place::Lake => Mood { sun: 0xffe8c0, lux: 14000.0, towards: vec3(0.6, -0.85, -0.5), sky: 0x8cc0ee, side: 0xd4e6ea, below: 0x6a8a7c, fill: 660.0, air: 0xb8d8e8, ..open },
        Place::FrontYard => Mood { sun: 0xffeccc, lux: 14500.0, towards: vec3(-0.45, -0.9, -0.55), ..open },
        Place::Floor => Mood { sun: 0xffd8a4, lux: 9500.0, towards: vec3(0.7, -0.85, -0.45), sky: 0xfff0dc, side: 0xd4c4b0, below: 0x8a6a4c, fill: 500.0, air: 0xb49c84, ..room },
        Place::Moon => Mood { sun: 0xffffff, lux: 15000.0, towards: vec3(0.9, -0.7, -0.4), sky: 0x20243c, side: 0x34364c, below: 0x585860, fill: 360.0, air: 0x06070f, far: 1600.0, ..open },
        Place::Museum => Mood { sun: 0xa8c0ff, lux: 2600.0, sky: 0x4a5680, side: 0x3a3a50, below: 0x2a2420, fill: 430.0, air: 0x1a1c2c, far: 900.0, ..room },
    }
}

const OAK: u32 = 0xb98552;
const PINE: u32 = 0xd9b27c;
const WALNUT: u32 = 0x6e4830;
const STEEL: u32 = 0x9aa3ad;
const DARK: u32 = 0x33383f;
const WHITE: u32 = 0xf0ede6;
const RED: u32 = 0xc4453a;
const BLUE: u32 = 0x3f6fae;
const GREEN: u32 = 0x5b9150;
const YELLOW: u32 = 0xe8b83c;
const ORANGE: u32 = 0xe07a2c;
const TEAL: u32 = 0x3c9a98;
const PURPLE: u32 = 0x7c5aa6;
const PINK: u32 = 0xe58aa8;
const CREAM: u32 = 0xf1e4c8;
const LEAF: u32 = 0x4e8a3c;
const BARK: u32 = 0x6b4c34;
const BRASS: u32 = 0xc9a24a;
const BRIGHTS: [u32; 8] = [RED, BLUE, GREEN, YELLOW, ORANGE, TEAL, PURPLE, CREAM];
const UP: Quat = Quat::from_xyzw(0.0, 0.0, std::f32::consts::FRAC_1_SQRT_2, std::f32::consts::FRAC_1_SQRT_2);

fn thing(b: &Bit, from: Vec3) -> Thing {
    Thing { prim: b.prim, at: b.at - from, rot: b.rot, ground: b.ground }
}

/// Where a loose thing is held: the middle of what it is made of.
pub fn middle(bits: &[Bit]) -> Vec3 {
    bits.iter().map(|b| b.at).sum::<Vec3>() / bits.len().max(1) as f32
}

/// The foot of the flag at the finish.
pub fn flag_pole(goal: Vec3) -> Vec3 {
    vec3(goal.x + 1.0, goal.y + 0.5, goal.z - 1.6)
}

impl Set {
    /// Hands everything here to the physics.
    pub fn solidify(&self, sim: &mut Sim) {
        let goal = sim.level.goal;
        let pole = Thing { prim: Prim::Disc(0.35, 24.0), at: flag_pole(goal.lo) + Vec3::Y * 12.0, rot: UP, ground: Ground::Metal };
        let pole = (sim.level.ring == 0.0).then_some(pole);
        let still = self.bits.iter().chain(&self.supports).chain(&self.shell).filter(|b| b.solid).map(|b| thing(b, Vec3::ZERO));
        sim.surround(still.chain(pole), self.loose.iter().map(|bits| {
            let at = middle(bits);
            (Pose { at, rot: Quat::IDENTITY }, bits.iter().map(|b| thing(b, at)).collect())
        }));
    }

    /// What `make` adds is one thing that can be pushed around.
    fn loose(&mut self, make: impl FnOnce(&mut Self)) {
        let kept = self.bits.len();
        make(self);
        let bits = self.bits.split_off(kept);
        if !bits.is_empty() { self.loose.push(bits) }
    }

    fn roll(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / 16_777_216.0
    }

    fn between(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.roll()
    }

    fn pick(&mut self, from: &[u32]) -> u32 {
        from[(self.roll() * from.len() as f32) as usize % from.len()]
    }

    fn put(&mut self, prim: Prim, at: Vec3, ground: Ground, colour: u32) -> &mut Bit {
        self.bits.push(Bit { prim, at, rot: Quat::IDENTITY, ground, colour, glow: 0.0, solid: true });
        self.bits.last_mut().unwrap()
    }

    /// A box by two corners.
    fn span(&mut self, lo: [f32; 3], hi: [f32; 3], ground: Ground, colour: u32) -> &mut Bit {
        let (lo, hi) = (Vec3::from_array(lo), Vec3::from_array(hi));
        self.put(Prim::Block(hi - lo), (lo + hi) * 0.5, ground, colour)
    }

    /// An upright cylinder standing at `at`.
    fn can(&mut self, at: Vec3, r: f32, high: f32, ground: Ground, colour: u32) -> &mut Bit {
        let b = self.put(Prim::Disc(r, high), at + Vec3::Y * high * 0.5, ground, colour);
        b.rot = UP;
        b
    }

    /// A round stick from a to b.
    fn stick(&mut self, a: Vec3, b: Vec3, r: f32, ground: Ground, colour: u32) -> &mut Bit {
        let bit = self.put(Prim::Disc(r, a.distance(b)), (a + b) * 0.5, ground, colour);
        bit.rot = Quat::from_rotation_arc(Vec3::X, (b - a).normalize());
        bit
    }

    fn ball(&mut self, at: Vec3, r: f32, ground: Ground, colour: u32) -> &mut Bit {
        self.put(Prim::Ball(r), at, ground, colour)
    }

    fn cone(&mut self, at: Vec3, r: f32, high: f32, ground: Ground, colour: u32) -> &mut Bit {
        let b = self.put(Prim::Cone(r, high), at, ground, colour);
        b.rot = UP;
        b
    }

    // -------------------------------------------------------------------- rooms

    /// Floor, three walls with skirting, and a far wall behind the camera.
    fn room(&mut self, x0: f32, x1: f32, back: f32, high: f32, floor: (Ground, u32), wall: (Ground, u32), trim: u32) {
        let kept = self.bits.len();
        let [left, right] = self.open;
        let (x0, x1) = (left.unwrap_or(x0), right.unwrap_or(x1));
        self.span([x0, FLOOR - 3.0, back], [x1, FLOOR, 190.0], floor.0, floor.1);
        self.span([x0, FLOOR, back - 3.0], [x1, high, back], wall.0, wall.1);
        if left.is_none() { self.span([x0 - 3.0, FLOOR, back], [x0, high, 190.0], wall.0, wall.1); }
        if right.is_some() {
            // A doorway wide enough for the course and for whoever is watching.
            self.span([x1 - 2.0, FLOOR, back - 2.0], [x1 + 2.0, high, -44.0], wall.0, wall.1);
            self.span([x1 - 2.6, FLOOR, -44.0], [x1 + 2.6, high, -40.0], Ground::Wood, trim);
            self.span([x1 - 2.0, high - 16.0, -40.0], [x1 + 2.0, high, 190.0], wall.0, wall.1);
        } else {
            self.span([x1, FLOOR, back], [x1 + 3.0, high, 190.0], wall.0, wall.1);
        }
        self.span([x0, FLOOR, 190.0], [x1, high, 193.0], wall.0, wall.1);
        self.span([x0, FLOOR, back], [x1, FLOOR + 7.0, back + 1.2], Ground::Wood, trim);
        if right.is_none() { self.span([x1 - 1.2, FLOOR, back], [x1, FLOOR + 7.0, 190.0], Ground::Wood, trim); }
        self.span([x0, high - 4.0, back], [x1, high, back + 2.0], Ground::Wood, trim);
        self.shell = self.bits.split_off(kept);
    }

    /// A window in the back wall with daylight behind it.
    fn window(&mut self, x: f32, y: f32, z: f32, wide: f32, high: f32, light: u32, glow: f32) {
        let (a, b) = (x - wide * 0.5, x + wide * 0.5);
        self.span([a, y, z], [b, y + high, z + 0.4], Ground::Glass, light).glow = glow;
        for (lo, hi) in [([a - 2.5, y - 2.5, z], [b + 2.5, y, z + 3.0]), ([a - 2.5, y + high, z], [b + 2.5, y + high + 2.5, z + 3.0]), ([a - 2.5, y, z], [a, y + high, z + 3.0]), ([b, y, z], [b + 2.5, y + high, z + 3.0]), ([x - 0.8, y, z], [x + 0.8, y + high, z + 2.0]), ([a, y + high * 0.55, z], [b, y + high * 0.55 + 1.6, z + 2.0])] {
            self.span(lo, hi, Ground::Plastic, WHITE);
        }
        self.span([a - 5.0, y - 4.0, z], [b + 5.0, y - 2.5, z + 6.0], Ground::Plastic, WHITE);
    }

    fn curtains(&mut self, x: f32, y: f32, z: f32, wide: f32, high: f32, colour: u32) {
        self.stick(vec3(x - wide * 0.5 - 12.0, y + high, z + 5.0), vec3(x + wide * 0.5 + 12.0, y + high, z + 5.0), 0.8, Ground::Metal, BRASS);
        for side in [-1.0, 1.0] {
            for i in 0..5 {
                self.can(vec3(x + side * (wide * 0.5 - 1.0 + i as f32 * 2.6), y - 14.0, z + 4.6 + (i % 2) as f32), 1.9, high + 13.0, Ground::Fabric, colour);
            }
        }
    }

    fn picture(&mut self, x: f32, y: f32, z: f32, wide: f32, high: f32, frame: u32) {
        self.span([x - wide * 0.5, y, z], [x + wide * 0.5, y + high, z + 1.4], Ground::Wood, frame);
        self.span([x - wide * 0.5 + 2.0, y + 2.0, z], [x + wide * 0.5 - 2.0, y + high - 2.0, z + 1.7], Ground::Paper, CREAM);
        // A little landscape: sky, sun and two hills.
        let (sky, hill) = (self.pick(&[0x9cc4dc, 0xe8b078, 0x7a90b8]), self.pick(&[GREEN, TEAL, PURPLE]));
        self.span([x - wide * 0.5 + 4.0, y + 4.0, z], [x + wide * 0.5 - 4.0, y + high - 4.0, z + 1.9], Ground::Paper, sky);
        self.put(Prim::Disc(high * 0.11, 0.3), vec3(x + wide * 0.2, y + high * 0.68, z + 2.0), Ground::Paper, 0xf8e080).rot = Quat::from_rotation_y(FRAC_PI_2);
        self.span([x - wide * 0.5 + 4.0, y + 4.0, z], [x + wide * 0.5 - 4.0, y + high * 0.36, z + 2.1], Ground::Paper, hill);
        self.span([x - wide * 0.5 + 4.0, y + 4.0, z], [x + wide * 0.06, y + high * 0.46, z + 2.05], Ground::Paper, WALNUT);
    }

    fn door(&mut self, x: f32, z: f32, colour: u32) {
        self.span([x - 29.0, FLOOR, z], [x + 29.0, FLOOR + 132.0, z + 2.0], Ground::Wood, WHITE);
        self.span([x - 25.0, FLOOR, z], [x + 25.0, FLOOR + 128.0, z + 3.0], Ground::Wood, colour);
        for (a, b) in [(12.0, 56.0), (68.0, 118.0)] {
            for side in [-12.0, 12.0] {
                self.span([x + side - 8.5, FLOOR + a, z], [x + side + 8.5, FLOOR + b, z + 3.8], Ground::Wood, colour);
            }
        }
        self.ball(vec3(x + 21.0, FLOOR + 62.0, z + 5.5), 2.2, Ground::Metal, BRASS);
    }

    fn rug(&mut self, lo: [f32; 2], hi: [f32; 2], colour: u32, edge: u32) {
        self.span([lo[0], FLOOR, lo[1]], [hi[0], FLOOR + 0.8, hi[1]], Ground::Carpet, edge);
        self.span([lo[0] + 5.0, FLOOR, lo[1] + 5.0], [hi[0] - 5.0, FLOOR + 1.0, hi[1] - 5.0], Ground::Carpet, colour);
    }

    // -------------------------------------------------------------------- furniture

    /// Four legs and a top.
    fn table(&mut self, lo: [f32; 2], hi: [f32; 2], top: f32, ground: Ground, colour: u32) {
        self.span([lo[0], top - 1.8, lo[1]], [hi[0], top, hi[1]], ground, colour);
        self.span([lo[0] + 2.0, top - 6.0, lo[1] + 2.0], [hi[0] - 2.0, top - 1.8, hi[1] - 2.0], ground, colour);
        for x in [lo[0] + 2.5, hi[0] - 2.5] {
            for z in [lo[1] + 2.5, hi[1] - 2.5] {
                self.span([x - 1.5, FLOOR, z - 1.5], [x + 1.5, top - 1.8, z + 1.5], ground, colour);
            }
        }
    }

    /// Doors or drawers along the front (+z) of a cupboard.
    fn cupboard(&mut self, lo: [f32; 3], hi: [f32; 3], doors: usize, colour: u32, knob: u32) {
        self.span(lo, hi, Ground::Wood, colour);
        let w = (hi[0] - lo[0]) / doors as f32;
        for i in 0..doors {
            let x = lo[0] + i as f32 * w;
            self.span([x + 0.8, lo[1] + 2.5, hi[2]], [x + w - 0.8, hi[1] - 1.5, hi[2] + 0.9], Ground::Wood, colour);
            self.ball(vec3(if i % 2 == 0 { x + w - 3.5 } else { x + 3.5 }, hi[1] - 6.0, hi[2] + 1.9), 1.0, Ground::Metal, knob);
        }
    }

    /// A row of upright books starting at x, their spines towards +z.
    fn books(&mut self, x: f32, to: f32, y: f32, z: f32, tall: f32) {
        let mut x = x;
        loop {
            let (w, h) = (self.between(1.4, 3.6), self.between(tall * 0.7, tall));
            if x + w > to { break }
            let c = self.pick(&[0x9e3a34, 0x2f5684, 0x44743e, 0xc99a34, 0x7a4a72, 0x3a7a78, 0xd8cfb8, 0x3a3f48, 0xb8602e]);
            let d = self.between(10.0, 12.5);
            self.span([x, y, z - d], [x + w - 0.12, y + h, z], Ground::Paper, c);
            self.span([x - 0.0, y + h * 0.72, z - 0.5], [x + w - 0.1, y + h * 0.8, z + 0.08], Ground::Paper, CREAM);
            x += w;
            if self.roll() < 0.07 { x += self.between(2.0, 6.0) }
        }
    }

    /// Books lying on each other.
    fn stack(&mut self, at: Vec3, n: usize) {
        let mut y = at.y;
        for _ in 0..n {
            let (w, d, h) = (self.between(15.0, 19.0), self.between(11.0, 14.0), self.between(1.6, 3.4));
            let (c, turn) = (self.pick(&BRIGHTS), self.between(-0.25, 0.25));
            let mid = vec3(at.x, y + h * 0.5, at.z);
            self.loose(|s| for (size, colour) in [(vec3(w, h, d), c), (vec3(w - 0.7, h - 0.7, d + 0.12), WHITE)] {
                s.put(Prim::Block(size), mid, Ground::Paper, colour).rot = Quat::from_rotation_y(turn);
            });
            y += h;
        }
    }

    fn shelves(&mut self, x0: f32, x1: f32, back: f32, high: f32, rows: usize, colour: u32) {
        let front = back + 16.0;
        self.span([x0, FLOOR, back], [x1, high, back + 1.0], Ground::Wood, colour);
        for x in [x0, x1 - 1.6] {
            self.span([x, FLOOR, back], [x + 1.6, high, front], Ground::Wood, colour);
        }
        let step = (high - FLOOR) / rows as f32;
        for r in 0..=rows {
            let y = FLOOR + r as f32 * step;
            self.span([x0, y - if r == rows { 1.6 } else { 0.0 }, back], [x1, y + if r == rows { 0.0 } else { 1.6 }, front], Ground::Wood, colour);
            if r == rows { break }
            match (self.roll() * 4.0) as i32 {
                0 => {
                    let mid = (x0 + x1) * 0.5;
                    self.books(x0 + 2.0, mid, y + 1.6, front - 2.0, step * 0.8);
                    self.pot(vec3(mid + (x1 - mid) * 0.5, y + 1.6, back + 8.0), step * 0.16);
                }
                1 => {
                    self.books(x0 + 14.0, x1 - 2.0, y + 1.6, front - 2.0, step * 0.8);
                    let c = self.pick(&BRIGHTS);
                    self.ball(vec3(x0 + 7.5, y + 1.6 + step * 0.2, back + 9.0), step * 0.2, Ground::Rubber, c);
                }
                _ => self.books(x0 + 2.0, x1 - 2.0, y + 1.6, front - 2.0, step * 0.82),
            }
        }
    }

    fn chair(&mut self, x: f32, z: f32, turn: f32, colour: u32, ground: Ground) {
        self.loose(|s| {
            let q = Quat::from_rotation_y(turn);
            let base = vec3(x, FLOOR, z);
            let part = |s: &mut Self, at: Vec3, size: Vec3| { s.put(Prim::Block(size), base + q * at, ground, colour).rot = q };
            part(s, vec3(0.0, 28.0, 0.0), vec3(26.0, 2.0, 26.0));
            for (a, b) in [(-11.0, -11.0), (11.0, -11.0), (-11.0, 11.0), (11.0, 11.0)] {
                part(s, vec3(a, 13.5, b), vec3(2.2, 27.0, 2.2));
            }
            for a in [-11.0, 11.0] { part(s, vec3(a, 43.0, -12.0), vec3(2.2, 30.0, 2.0)) }
            for y in [38.0, 46.0, 54.0] { part(s, vec3(0.0, y, -12.0), vec3(22.0, 4.0, 1.4)) }
        });
    }

    fn sofa(&mut self, x: f32, z: f32, wide: f32, colour: u32, cushion: u32) {
        let (a, b) = (x - wide * 0.5, x + wide * 0.5);
        self.span([a, FLOOR + 5.0, z - 24.0], [b, FLOOR + 22.0, z + 24.0], Ground::Fabric, colour);
        self.span([a, FLOOR + 20.0, z - 26.0], [b, FLOOR + 50.0, z - 13.0], Ground::Fabric, colour);
        for e in [a - 5.0, b - 5.0] { self.span([e, FLOOR + 3.0, z - 26.0], [e + 10.0, FLOOR + 34.0, z + 25.0], Ground::Fabric, colour); }
        let n = (wide / 42.0).round().max(1.0) as usize;
        let w = (wide - 12.0) / n as f32;
        for i in 0..n {
            let c = a + 6.0 + i as f32 * w;
            self.span([c + 0.4, FLOOR + 21.0, z - 13.0], [c + w - 0.4, FLOOR + 29.0, z + 25.0], Ground::Fabric, colour);
            let t = self.between(-0.4, 0.4);
            self.put(Prim::Block(vec3(16.0, 15.0, 5.0)), vec3(c + w * 0.5 + self_shift(i), FLOOR + 37.0, z - 8.0), Ground::Fabric, if i % 2 == 0 { cushion } else { CREAM }).rot = Quat::from_euler(bevy::math::EulerRot::ZXY, t, -0.35, 0.0);
        }
    }

    fn bed(&mut self, x0: f32, x1: f32, z0: f32, z1: f32, cover: u32) {
        self.span([x0, FLOOR + 6.0, z0], [x1, FLOOR + 18.0, z1], Ground::Wood, OAK);
        self.span([x0 + 1.0, FLOOR + 18.0, z0 + 1.0], [x1 - 1.0, FLOOR + 30.0, z1 - 1.0], Ground::Fabric, WHITE);
        self.span([x0 + 34.0, FLOOR + 20.0, z0 - 0.6], [x1 + 0.5, FLOOR + 32.5, z1 + 0.6], Ground::Fabric, cover);
        self.span([x0 + 34.0, FLOOR + 31.0, z0 - 0.9], [x0 + 46.0, FLOOR + 33.6, z1 + 0.9], Ground::Fabric, WHITE);
        self.span([x0 - 3.0, FLOOR, z0 - 2.0], [x0, FLOOR + 58.0, z1 + 2.0], Ground::Wood, OAK);
        for z in [z0 + (z1 - z0) * 0.28, z0 + (z1 - z0) * 0.72] {
            self.put(Prim::Block(vec3(22.0, 8.0, (z1 - z0) * 0.38)), vec3(x0 + 15.0, FLOOR + 35.0, z), Ground::Fabric, CREAM).rot = Quat::from_rotation_z(-0.2);
        }
    }

    // -------------------------------------------------------------------- things on tables

    fn mug(&mut self, at: Vec3, colour: u32) {
        self.loose(|s| {
            s.can(at, 3.0, 6.6, Ground::Plastic, colour);
            s.can(at + Vec3::Y * 6.3, 2.6, 0.34, Ground::Plastic, 0x3a2418);
            for i in 0..6 {
                let a = |i: usize| -FRAC_PI_2 + i as f32 / 6.0 * PI;
                let p = |i: usize| at + vec3(2.8 + a(i).cos() * 2.1, 3.4 + a(i).sin() * 2.0, 0.0);
                s.stick(p(i), p(i + 1), 0.42, Ground::Plastic, colour);
            }
        });
    }

    fn pencil(&mut self, a: Vec3, b: Vec3, colour: u32) {
        let d = (b - a).normalize();
        self.stick(a, b, 0.42, Ground::Wood, colour);
        self.stick(a - d * 0.8, a, 0.43, Ground::Rubber, PINK);
        let tip = self.put(Prim::Cone(0.42, 1.4), b, Ground::Wood, CREAM);
        tip.rot = Quat::from_rotation_arc(Vec3::X, d);
    }

    fn pencil_cup(&mut self, at: Vec3, colour: u32) {
        self.loose(|s| {
            s.can(at, 3.0, 7.0, Ground::Metal, colour);
            for i in 0..5 {
                let a = i as f32 * 1.3;
                let out = vec3(a.cos(), 0.0, a.sin());
                let c = s.pick(&BRIGHTS);
                s.pencil(at + vec3(0.0, 1.0, 0.0) + out * 0.6, at + Vec3::Y * (11.0 + (i % 3) as f32 * 1.3) + out * 2.8, c);
            }
        });
    }

    fn pot(&mut self, at: Vec3, big: f32) {
        self.loose(|s| {
            s.can(at, big * 0.9, big * 1.5, Ground::Brick, 0xb8653e);
            s.can(at + Vec3::Y * big * 1.4, big * 1.05, big * 0.35, Ground::Brick, 0xc4714a);
            for i in 0..9 {
                let a = i as f32 * 2.4;
                let r = big * (0.25 + 0.1 * (i % 4) as f32);
                let c = s.pick(&[LEAF, 0x3e7a3a, 0x6aa04a]);
                s.ball(at + vec3(a.cos() * big * 0.75, big * (2.1 + 0.28 * (i % 5) as f32), a.sin() * big * 0.75), r + big * 0.3, Ground::Grass, c);
            }
        });
    }

    /// A tall plant with big leaves, on the floor.
    fn palm(&mut self, at: Vec3, high: f32) {
        self.can(at, 10.0, 16.0, Ground::Plastic, WHITE);
        self.can(at + Vec3::Y * 15.4, 9.0, 0.9, Ground::Dirt, 0x4a3526);
        for i in 0..11 {
            let a = i as f32 * 2.399;
            let out = vec3(a.cos(), 0.0, a.sin());
            let lean = 0.35 + (i % 4) as f32 * 0.22;
            let top = at + Vec3::Y * (high * (0.62 + 0.38 * ((i * 7) % 5) as f32 / 4.0)) + out * high * 0.28 * lean;
            self.stick(at + Vec3::Y * 15.0, top, 0.5, Ground::Wood, 0x5a7a3a);
            let c = self.pick(&[LEAF, 0x3e7a3a, 0x5f9a48]);
            let leaf = self.put(Prim::Block(vec3(high * 0.26, 0.35, high * 0.11)), top + out * high * 0.08 - Vec3::Y * high * 0.02, Ground::Grass, c);
            leaf.rot = Quat::from_rotation_y(-a) * Quat::from_rotation_z(-0.45 * lean);
        }
    }

    /// An arm lamp standing on a table, its light on.
    fn desk_lamp(&mut self, at: Vec3, reach: f32, colour: u32) {
        let (elbow, head) = (at + vec3(-6.0, 22.0, 0.0), at + vec3(2.0, 38.0, reach));
        self.can(at, 6.0, 1.6, Ground::Metal, colour);
        self.stick(at, elbow, 0.6, Ground::Metal, STEEL);
        self.stick(elbow, head, 0.6, Ground::Metal, STEEL);
        self.ball(elbow, 1.2, Ground::Metal, colour);
        self.can(head - Vec3::Y * 5.0, 5.0, 3.0, Ground::Metal, colour);
        self.can(head - Vec3::Y * 2.2, 3.4, 3.4, Ground::Metal, colour);
        self.ball(head - Vec3::Y * 5.0, 3.0, Ground::Glass, 0xffe8b8).glow = 9.0;
        self.lamps.push((head - Vec3::Y * 9.0, 0xffdca0, 1.0, 110.0));
    }

    fn screen(&mut self, x: f32, y: f32, z: f32, wide: f32, picture: u32) {
        let high = wide * 0.58;
        self.span([x - 9.0, y, z - 5.0], [x + 9.0, y + 1.0, z + 5.0], Ground::Plastic, DARK);
        self.span([x - 1.5, y, z - 2.0], [x + 1.5, y + 8.0, z], Ground::Plastic, DARK);
        self.span([x - wide * 0.5, y + 6.0, z - 1.0], [x + wide * 0.5, y + 6.0 + high, z + 1.0], Ground::Plastic, DARK);
        self.span([x - wide * 0.5 + 1.0, y + 7.2, z], [x + wide * 0.5 - 1.0, y + 5.0 + high, z + 1.2], Ground::Glass, picture).glow = 1.6;
        for i in 0..6 {
            let w = self.between(wide * 0.2, wide * 0.7);
            let c = self.pick(&[0x9ae0ff, 0xffd080, 0xb0f0a0, 0xffffff]);
            self.span([x - wide * 0.42, y + high - 1.0 - i as f32 * 3.0, z], [x - wide * 0.42 + w, y + high - i as f32 * 3.0, z + 1.35], Ground::Glass, c).glow = 2.0;
        }
    }

    /// Two-colour building blocks lying about.
    fn blocks(&mut self, at: Vec3, n: usize, size: f32) {
        for i in 0..n {
            let a = i as f32 * 2.399;
            let r = size * 1.1 * (i as f32).sqrt();
            let (c, t) = (self.pick(&BRIGHTS), self.between(0.0, 1.5));
            self.loose(|s| s.put(Prim::Block(Vec3::splat(size)), at + vec3(a.cos() * r, size * 0.5, a.sin() * r), Ground::Wood, c).rot = Quat::from_rotation_y(t));
        }
    }

    fn crate_box(&mut self, at: Vec3, size: Vec3, colour: u32) {
        self.loose(|s| {
            s.put(Prim::Block(size), at + Vec3::Y * size.y * 0.5, Ground::Paper, colour);
            s.put(Prim::Block(vec3(size.x + 0.2, size.y + 0.2, size.z * 0.14)), at + Vec3::Y * size.y * 0.5, Ground::Plastic, 0xd9c49a);
        });
    }

    fn pendant(&mut self, at: Vec3, ceiling: f32, colour: u32, light: u32) {
        self.stick(at + Vec3::Y * 4.0, vec3(at.x, ceiling, at.z), 0.3, Ground::Rubber, DARK);
        self.can(at, 9.0, 4.0, Ground::Metal, colour);
        self.can(at + Vec3::Y * 4.0, 5.0, 4.0, Ground::Metal, colour);
        self.ball(at + Vec3::Y * 0.4, 4.4, Ground::Glass, light).glow = 8.0;
        self.lamps.push((at - Vec3::Y * 6.0, light, 1.2, 170.0));
    }

    fn tube_light(&mut self, x: f32, y: f32, z: f32, long: f32) {
        self.span([x - long * 0.5, y, z - 5.0], [x + long * 0.5, y + 3.0, z + 5.0], Ground::Metal, WHITE);
        for side in [-2.2, 2.2] {
            self.stick(vec3(x - long * 0.47, y - 0.8, z + side), vec3(x + long * 0.47, y - 0.8, z + side), 1.1, Ground::Glass, 0xf0f6ff).glow = 10.0;
        }
        self.lamps.push((vec3(x, y - 8.0, z), 0xe8f0ff, 1.0, 190.0));
    }

    // -------------------------------------------------------------------- outdoors

    fn tree(&mut self, at: Vec3, high: f32, leaves: &[u32]) {
        if self.away(at.x) { return }
        let r = high * 0.055;
        self.can(at, r, high * 0.6, Ground::Wood, BARK);
        for i in 0..4 {
            let a = i as f32 * 1.7 + at.x;
            self.stick(at + Vec3::Y * high * (0.36 + 0.06 * i as f32), at + vec3(a.cos() * high * 0.2, high * 0.66, a.sin() * high * 0.2), r * 0.42, Ground::Wood, BARK);
        }
        for i in 0..14 {
            let a = i as f32 * 2.399;
            let t = i as f32 / 13.0;
            let out = high * 0.25 * (1.0 - t * t).sqrt();
            let size = high * (0.15 + 0.045 * ((i * 5) % 3) as f32);
            let c = self.pick(leaves);
            self.ball(at + vec3(a.cos() * out, high * (0.6 + 0.32 * t), a.sin() * out), size, Ground::Grass, c);
        }
    }

    fn fir(&mut self, at: Vec3, high: f32, snow: bool) {
        if self.away(at.x) { return }
        self.can(at, high * 0.04, high * 0.2, Ground::Wood, BARK);
        for i in 0..5 {
            let t = i as f32 / 5.0;
            let c = self.pick(&[0x2f5f3c, 0x386a42, 0x2a5638]);
            let r = high * 0.27 * (1.0 - t * 0.78);
            self.cone(at + Vec3::Y * high * (0.12 + t * 0.7), r, high * 0.32, Ground::Grass, c);
            if snow { self.cone(at + Vec3::Y * high * (0.21 + t * 0.7), r * 0.72, high * 0.235, Ground::Fabric, 0xf2f7fb); }
        }
    }

    fn bush(&mut self, at: Vec3, r: f32, colour: u32) {
        if self.away(at.x) { return }
        for i in 0..6 {
            let a = i as f32 * 1.1 + at.x;
            self.ball(at + vec3(a.cos() * r * 0.8, r * (0.4 + 0.15 * (i % 3) as f32), a.sin() * r * 0.5), r * 0.72, Ground::Grass, colour);
        }
    }

    fn fence(&mut self, x0: f32, x1: f32, z: f32, high: f32, colour: u32) {
        if self.fill.is_some() { return }
        let mut x = x0;
        while x < x1 {
            let h = high + self.between(-0.6, 0.6);
            self.span([x, FLOOR, z], [x + 8.2, FLOOR + h, z + 1.4], Ground::Wood, colour);
            self.put(Prim::Block(vec3(5.8, 5.8, 1.35)), vec3(x + 4.1, FLOOR + h, z + 0.7), Ground::Wood, colour).rot = Quat::from_rotation_z(PI * 0.25);
            x += 9.4;
        }
        for y in [high * 0.25, high * 0.75] {
            self.span([x0, FLOOR + y, z - 1.4], [x1, FLOOR + y + 4.0, z], Ground::Wood, colour);
        }
    }

    fn house(&mut self, x0: f32, x1: f32, z: f32, wall: (Ground, u32), roof: u32) {
        if self.fill.is_some() { return }
        let high = FLOOR + 170.0;
        self.span([x0, FLOOR, z - 90.0], [x1, high, z], wall.0, wall.1);
        self.span([x0 - 8.0, high, z - 98.0], [x1 + 8.0, high + 6.0, z + 10.0], Ground::Wood, WHITE);
        let (wide, deep) = (x1 - x0 + 16.0, 62.0);
        for (dz, t) in [(-18.0, 0.62), (-70.0, -0.62)] {
            self.put(Prim::Block(vec3(wide, 4.0, deep)), vec3((x0 + x1) * 0.5, high + 22.0, z + dz), Ground::Brick, roof).rot = Quat::from_rotation_x(t);
        }
        let n = ((x1 - x0) / 80.0).floor().max(1.0) as usize;
        for i in 0..n {
            let x = x0 + (i as f32 + 0.5) * (x1 - x0) / n as f32;
            self.window(x, FLOOR + 62.0, z, 38.0, 52.0, 0xbfe0f2, 0.9);
        }
    }

    fn grass(&mut self, x0: f32, x1: f32, ground: Ground, colour: u32) {
        if self.fill.is_some() { return }
        self.span([x0, FLOOR - 4.0, -900.0], [x1, FLOOR, 700.0], ground, colour);
    }

    fn tufts(&mut self, n: usize, x0: f32, x1: f32, colours: &[u32]) {
        for i in 0..n {
            let (x, side) = (self.between(x0, x1), if i % 3 == 0 { 1.0 } else { -1.0 });
            let z = side * self.between(24.0, 90.0);
            let c = self.pick(colours);
            for k in 0..4 {
                let a = k as f32 * 1.6;
                let b = self.put(Prim::Cone(0.7, 9.0), vec3(x + a.cos(), FLOOR, z + a.sin()), Ground::Grass, LEAF);
                b.rot = Quat::from_rotation_arc(Vec3::X, vec3(a.cos() * 0.35, 1.0, a.sin() * 0.35).normalize());
            }
            if i % 2 == 0 {
                self.stick(vec3(x, FLOOR, z), vec3(x, FLOOR + 11.0, z), 0.3, Ground::Grass, LEAF);
                for k in 0..6 {
                    let a = k as f32 * PI / 3.0;
                    self.ball(vec3(x + a.cos() * 1.5, FLOOR + 11.5, z + a.sin() * 1.5), 0.95, Ground::Paper, c);
                }
                self.ball(vec3(x, FLOOR + 11.9, z), 1.0, Ground::Paper, 0xf6d860);
            }
        }
    }

    fn cloud(&mut self, at: Vec3, s: f32) {
        if self.away(at.x) { return }
        for i in 0..7 {
            let t = i as f32 / 6.0 - 0.5;
            let b = self.ball(at + vec3(t * s * 3.6, (0.25 - t * t) * s * 1.6, ((i * 3) % 4) as f32 * s * 0.18), s * (0.95 - t.abs()), Ground::Paper, 0xffffff);
            (b.glow, b.solid) = (0.35, false);
        }
    }
}

fn self_shift(i: usize) -> f32 {
    [-4.0, 5.0, 2.0][i % 3]
}

/// Radius of a fan.
pub const FAN: f32 = 6.0;

/// A fan for every stretch of wind, beside the lane on the side it blows from: where, and which
/// way it blows.
pub fn fans(level: &Level) -> Vec<(Vec3, Vec3)> {
    let mut out = Vec::new();
    for w in &level.winds {
        let away = w.blow.normalize_or(Vec3::Z);
        let y = w.zone.lo.y + 9.0;
        if away.z.abs() > 0.5 {
            let n = ((w.zone.hi.x - w.zone.lo.x) / 15.0).round().clamp(1.0, 6.0);
            for i in 0..n as usize {
                out.push((vec3(w.zone.lo.x + (w.zone.hi.x - w.zone.lo.x) * (i as f32 + 0.5) / n, y, -away.z.signum() * 21.0), away));
            }
        } else {
            let x = if away.x > 0.0 { w.zone.lo.x } else { w.zone.hi.x };
            for z in [-21.0, 21.0] { out.push((vec3(x, y, z), (away * 2.0 - vec3(0.0, 0.0, z.signum()) * 0.7).normalize())) }
        }
    }
    out
}

/// Where the ground of a place is. Some are seen from close to it.
pub fn ground(place: Place) -> f32 {
    match place { Place::Lake => -12.0, Place::FrontYard | Place::Floor => -10.0, _ => FLOOR }
}

/// How far the level reaches.
pub fn ends(level: &Level) -> (f32, f32) {
    // Rooms are furnished for something longer than an arena.
    if level.ring > 0.0 { return (-37.0, 92.0) }
    let xs = level.blocks.iter().map(|b| (b.at.x - b.size.x * 0.5, b.at.x + b.size.x * 0.5));
    xs.fold((-37.0, level.goal.hi.x), |(a, z), (lo, hi)| (a.min(lo), z.max(hi)))
}

/// Places that can be next door to each other.
pub fn joins(a: Place, b: Place) -> bool {
    [a, b].into_iter().all(|p| mood(p).indoors && ground(p) == FLOOR)
}

/// How long a room is that is furnished from one end to the other.
const ROOM: f32 = 290.0;

/// The rooms a course runs through: from where to where, and what each is.
pub fn rooms(level: &Level) -> Vec<(f32, f32, Place)> {
    let (a, z) = ends(level);
    let (x0, x1) = (a - 75.0, z + 85.0);
    let mut all = vec![(x0, x1, level.place)];
    if level.ring > 0.0 { return all }
    for (x, place) in &level.rooms {
        let last = all.last_mut().unwrap();
        // Too small to turn round in, or no door between the two.
        if x - last.0 < 200.0 || x1 - x < 200.0 || !joins(level.place, *place) { continue }
        last.1 = *x;
        all.push((*x, x1, *place));
    }
    all.into_iter().flat_map(|(a, z, place)| {
        let n = if z - a < 345.0 { 1.0 } else { ((z - a) / ROOM).round().max(2.0) };
        (0..n as usize).map(move |i| { let w = (z - a) / n; (a + i as f32 * w, a + (i + 1) as f32 * w, place) })
    }).collect()
}

/// Everything around a level. A long one goes through several rooms, or past several yards.
pub fn around(level: &Level, seed: u32) -> Set {
    let rooms = rooms(level);
    let start = |k: usize| Set { seed: seed.wrapping_add(k as u32 * 977).wrapping_mul(0x9E37_79B9) ^ 0x5bd1_e995, ..Set::default() };
    let mut s = if rooms.len() == 1 { furnish(level, start(0)) } else {
        let indoors = mood(level.place).indoors;
        let mut whole = if indoors { Set::default() } else { furnish(level, start(0)) };
        for (k, (a, z, place)) in rooms.iter().enumerate() {
            // Outdoors the first and the last stretch are there already.
            if !indoors && (k == 0 || k + 1 == rooms.len()) { continue }
            let mut one = Level::new("", *place, "", "");
            one.goal.hi.x = z - a - 197.0;
            let mut set = start(k);
            // Counted from where a room of its own begins.
            let (x0, x1) = (-112.0, z - a - 112.0);
            if indoors { set.open = [(k > 0).then_some(x0), (k + 1 < rooms.len()).then_some(x1)] } else { set.fill = Some((x0, x1)) }
            let mut set = furnish(&one, set);
            let by = Vec3::X * (a + 112.0);
            if !indoors { set.bits.retain(|b| b.at.x > x0 && b.at.x < x1 && b.at.z.abs() < 270.0 && b.prim.long() < 120.0) }
            set.loose.retain(|t| { let x = middle(t).x; x > x0 && x < x1 });
            for b in set.bits.iter_mut().chain(&mut set.shell).chain(set.loose.iter_mut().flatten()) { b.at += by }
            for l in &mut set.lamps { l.0 += by }
            whole.bits.append(&mut set.bits);
            whole.shell.append(&mut set.shell);
            whole.loose.append(&mut set.loose);
            whole.lamps.append(&mut set.lamps);
        }
        whole
    };
    s.settle(level);
    s.hold_up(level);
    s
}

/// Only what holds the course up.
pub fn supports(level: &Level) -> Set {
    let mut s = Set::default();
    s.hold_up(level);
    s
}

/// How long a thing is, roughly.
trait Long { fn long(&self) -> f32; }
impl Long for Prim {
    fn long(&self) -> f32 {
        match self { Prim::Block(s) | Prim::Ramp(s) => s.max_element(), Prim::Ball(r) => r * 2.0, Prim::Disc(r, w) => w.max(r * 2.0), Prim::Cone(r, l) => l.max(r * 2.0), _ => 0.0 }
    }
}

/// One place with everything that belongs there.
fn furnish(level: &Level, mut s: Set) -> Set {
    use Ground as G;
    let (a, z) = ends(level);
    let (x0, x1) = (a - 75.0, z + 85.0);
    let v = vec3;
    match level.place {
        Place::Bedroom => {
            s.room(x0, x1, -78.0, 118.0, (G::Wood, OAK), (G::Plaster, 0x8fb3c4), WHITE);
            s.window(24.0, 18.0, -78.0, 62.0, 66.0, 0xe4f2ff, 3.0);
            s.curtains(24.0, 18.0, -78.0, 62.0, 70.0, 0xd98a4e);
            // A second desk along the wall, and everything that lives on one.
            s.table([-46.0, -58.0], [76.0, -24.0], -3.0, G::Wood, PINE);
            s.screen(6.0, -3.0, -48.0, 36.0, 0x16304a);
            s.span([-8.0, -3.0, -38.0], [16.0, -2.0, -30.0], G::Plastic, DARK);
            for r in 0..4 { for k in 0..12 { s.span([-7.0 + k as f32 * 1.9, -2.2, -37.0 + r as f32 * 1.8], [-5.5 + k as f32 * 1.9, -1.6, -35.6 + r as f32 * 1.8], G::Plastic, if (r + k) % 7 == 0 { ORANGE } else { 0x5a616b }); } }
            s.mug(v(24.0, -3.0, -34.0), RED);
            s.pencil_cup(v(33.0, -3.0, -46.0), BLUE);
            s.stack(v(48.0, -3.0, -44.0), 5);
            s.desk_lamp(v(-34.0, -3.0, -42.0), 14.0, YELLOW);
            s.pencil(v(-26.0, -2.5, -30.0), v(-15.0, -2.5, -33.0), GREEN);
            s.ball(v(67.0, 6.0, -44.0), 8.0, G::Plastic, 0x4a90c8);
            for (p, r) in [(v(63.5, 10.0, -39.5), 3.2), (v(71.5, 5.0, -39.0), 3.4), (v(66.0, 1.5, -38.2), 2.4)] { s.ball(p, r, G::Grass, GREEN); }
            s.can(v(67.0, -3.0, -44.0), 5.0, 1.4, G::Wood, WALNUT);
            s.shelves(84.0, 140.0, -78.0, 70.0, 6, PINE);
            s.bed(x0 + 6.0, x0 + 118.0, 58.0, 118.0, 0x3f6fae);
            s.rug([-10.0, 26.0], [90.0, 88.0], 0xc4574a, CREAM);
            s.blocks(v(42.0, FLOOR + 1.0, 46.0), 9, 7.0);
            s.chair(24.0, 46.0, 2.7, PINE, G::Wood);
            s.picture(-34.0, 48.0, -78.0, 34.0, 26.0, WALNUT);
            s.pot(v(62.0, 15.0 - 1.0, -74.0), 3.4);
            s.door(x1 - 40.0, -78.0, 0xe8dcc6);
            // A paper rocket and planets on strings.
            for (i, c) in [ORANGE, YELLOW, PURPLE, TEAL].into_iter().enumerate() {
                let p = v(56.0 + i as f32 * 12.0, 66.0 + (i % 2) as f32 * 9.0, -36.0 + i as f32 * 3.0);
                s.ball(p, 3.0 + (i % 3) as f32, G::Paper, c);
                s.stick(p, v(p.x, 118.0, p.z), 0.12, G::Fabric, WHITE);
            }
        }
        Place::Kitchen => {
            s.room(x0, x1, -72.0, 124.0, (G::Tile, 0xc9b79c), (G::Plaster, 0xf0e6cf), WHITE);
            s.span([x0, 0.0, -72.0], [x1, 38.0, -71.0], G::Tile, 0xa9c8c0);
            // The counter along the wall.
            let mut x = x0 + 6.0;
            while x < x1 - 60.0 {
                s.cupboard([x, FLOOR + 5.0, -70.0], [x + 48.0, -5.0, -27.0], 2, 0x6f8f8a, BRASS);
                s.cupboard([x, 44.0, -72.0], [x + 48.0, 92.0, -50.0], 2, 0x6f8f8a, BRASS);
                x += 48.6;
            }
            s.span([x0 + 6.0, -5.0, -71.0], [x, -2.0, -25.0], G::Wood, OAK);
            // Toaster, jars, a bowl of fruit, a kettle, a knife block, a chopping board.
            s.span([-30.0, -2.0, -56.0], [-10.0, 13.0, -42.0], G::Metal, RED);
            s.span([-27.0, 12.6, -53.0], [-13.0, 13.3, -51.0], G::Metal, DARK);
            s.span([-27.0, 12.6, -48.0], [-13.0, 13.3, -46.0], G::Metal, DARK);
            for zz in [-52.0, -47.0] { s.span([-26.0, 8.0, zz - 0.8], [-14.0, 18.0, zz + 0.8], G::Fabric, 0xc48a4c); }
            for (i, c) in [0xd8b070, 0x7a4a2c, 0xe8e0d0].into_iter().enumerate() {
                let p = v(2.0 + i as f32 * 12.0, -2.0, -56.0);
                s.loose(|s| { s.can(p, 4.8, 13.0 - i as f32 * 1.5, G::Paper, c); s.can(p + Vec3::Y * (13.0 - i as f32 * 1.5), 5.0, 2.0, G::Wood, PINE); });
            }
            s.can(v(48.0, -2.0, -46.0), 5.0, 2.0, G::Wood, WALNUT);
            s.can(v(48.0, 0.0, -46.0), 12.0, 3.4, G::Wood, WALNUT);
            for i in 0..7 { let t = i as f32 * 0.9; s.ball(v(48.0 + t.cos() * 6.5, 6.0 + (i % 3) as f32 * 2.6, -46.0 + t.sin() * 6.0), 4.0, G::Rubber, [0xd8442e, 0xe88a24, 0x8ab83c][i % 3]); }
            s.can(v(76.0, -2.0, -50.0), 7.5, 12.0, G::Metal, STEEL);
            s.can(v(76.0, 10.0, -50.0), 5.0, 3.0, G::Metal, STEEL);
            s.ball(v(76.0, 14.0, -50.0), 1.6, G::Plastic, DARK);
            s.stick(v(82.0, 2.0, -50.0), v(90.0, 11.0, -50.0), 1.3, G::Metal, STEEL);
            s.span([98.0, -2.0, -40.0], [124.0, -0.4, -30.0], G::Wood, PINE);
            for i in 0..4 { s.can(v(102.0 + i as f32 * 5.0, -0.4, -35.0), 2.0, 0.8, G::Paper, 0xf0a040); }
            for i in 0..3 { let x = 20.0 + i as f32 * 46.0; s.pendant(v(x, 68.0, 4.0 + (i % 2) as f32 * 6.0), 124.0, 0x2f5f5a, 0xffe2b0); }
            s.window(-52.0, 6.0, -71.0, 40.0, 34.0, 0xeef8ff, 3.0);
            s.pot(v(-52.0, 3.5, -65.0), 3.0);
            // Fridge at the end, table and chairs in front.
            s.span([x1 - 58.0, FLOOR, -70.0], [x1 - 8.0, 66.0, -22.0], G::Metal, 0xe6e8ea);
            s.span([x1 - 57.0, 22.0, -22.0], [x1 - 9.0, 65.0, -20.6], G::Metal, WHITE);
            s.span([x1 - 57.0, FLOOR + 3.0, -22.0], [x1 - 9.0, 20.5, -20.6], G::Metal, WHITE);
            for (lo, hi) in [(28.0, 52.0), (-20.0, 14.0)] { s.span([x1 - 53.0, lo, -20.0], [x1 - 50.5, hi, -17.6], G::Metal, STEEL); }
            for i in 0..5 { let c = s.pick(&BRIGHTS); s.span([x1 - 44.0 + i as f32 * 6.0, 40.0 + (i % 3) as f32 * 6.0, -20.7], [x1 - 40.0 + i as f32 * 6.0, 44.0 + (i % 3) as f32 * 6.0, -20.0], G::Plastic, c); }
            s.chair(10.0, 52.0, 0.4, RED, G::Wood);
            s.chair(80.0, 56.0, -0.3, YELLOW, G::Wood);
            s.rug([-60.0, 24.0], [0.0, 60.0], 0x5a8a86, CREAM);
        }
        Place::Garage => {
            s.room(x0, x1, -92.0, 128.0, (G::Concrete, 0x9a9890), (G::Brick, 0xa8a49a), DARK);
            // A pegboard full of tools.
            s.span([-40.0, 8.0, -92.0], [62.0, 66.0, -90.5], G::Wood, 0xc9a26c);
            for i in 0..7 {
                let x = -32.0 + i as f32 * 13.0;
                let c = [RED, YELLOW, BLUE, ORANGE][i % 4];
                match i % 3 {
                    0 => { s.stick(v(x, 24.0, -89.0), v(x, 46.0, -89.0), 1.2, G::Wood, PINE); s.span([x - 5.0, 45.0, -91.0], [x + 5.0, 50.0, -87.0], G::Metal, STEEL); }
                    1 => { s.stick(v(x, 26.0, -89.0), v(x, 36.0, -89.0), 1.6, G::Plastic, c); s.stick(v(x, 36.0, -89.0), v(x, 56.0, -89.0), 0.6, G::Metal, STEEL); }
                    _ => { s.stick(v(x, 22.0, -89.0), v(x, 48.0, -89.0), 1.1, G::Metal, STEEL); s.ball(v(x, 50.0, -89.0), 3.0, G::Metal, STEEL); s.ball(v(x, 21.0, -89.0), 2.4, G::Metal, STEEL); }
                }
            }
            // The workbench under it.
            s.table([-46.0, -88.0], [70.0, -52.0], -2.0, G::Wood, WALNUT);
            s.span([-40.0, -2.0, -78.0], [-14.0, 10.0, -62.0], G::Metal, RED);
            s.span([-38.0, 10.0, -72.0], [-16.0, 12.0, -68.0], G::Metal, DARK);
            for i in 0..4 { let c = s.pick(&BRIGHTS); let p = v(0.0 + i as f32 * 9.5, -2.0, -72.0); s.loose(|s| { s.can(p, 4.2, 10.0, G::Metal, STEEL); s.can(p + Vec3::Y * 2.0, 4.3, 5.5, G::Paper, c); }); }
            s.span([46.0, -2.0, -76.0], [60.0, 3.0, -62.0], G::Metal, STEEL);
            s.span([48.0, 3.0, -74.0], [52.0, 12.0, -64.0], G::Metal, BLUE);
            s.span([55.0, 3.0, -74.0], [59.0, 12.0, -64.0], G::Metal, BLUE);
            // Half a car.
            s.car(v(118.0, FLOOR, -52.0), 1.0, 0xb83a32);
            // Tyres, cans, boxes, ladder.
            for i in 0..4 { s.loose(|s| s.put(Prim::Tyre(16.0, 9.0, 0), v(-70.0, FLOOR + 4.6 + i as f32 * 9.2, -58.0), G::Rubber, 0x2a2c30).rot = UP); }
            s.crate_box(v(20.0, FLOOR, -66.0), v(30.0, 22.0, 24.0), 0xb08a5a);
            s.crate_box(v(18.0, FLOOR + 22.0, -66.0), v(22.0, 16.0, 20.0), 0xc09a68);
            for sx in [-7.0, 7.0] { s.stick(v(84.0 + sx, FLOOR, -76.0), v(84.0 + sx, 88.0, -90.0), 1.3, G::Metal, YELLOW); }
            for i in 0..9 { let t = i as f32 / 9.0; let y = FLOOR + 12.0 + t * 120.0; let zz = -76.0 - 14.0 * (y - FLOOR) / 134.0; s.stick(v(77.0, y, zz), v(91.0, y, zz), 1.0, G::Metal, STEEL); }
            s.span([-60.0, FLOOR, 36.0], [-20.0, FLOOR + 0.2, 70.0], G::Rubber, 0x47443e);
            s.loose(|s| { s.can(v(40.0, FLOOR, 48.0), 11.0, 26.0, G::Metal, BLUE); });
            s.loose(|s| { s.can(v(68.0, FLOOR, 56.0), 9.0, 16.0, G::Metal, RED); });
            for x in [0.0, 110.0] { s.tube_light(x, 104.0, 6.0, 74.0); }
            s.window(-78.0, 30.0, -91.8, 34.0, 26.0, 0xdcecf4, 2.4);
        }
        Place::LivingRoom => {
            s.room(x0, x1, -96.0, 122.0, (G::Wood, WALNUT), (G::Plaster, 0xb58a72), CREAM);
            s.window(-30.0, 0.0, -96.0, 56.0, 80.0, 0xffd9a4, 3.2);
            s.curtains(-30.0, 0.0, -96.0, 56.0, 84.0, 0x7a3a3c);
            s.sofa(62.0, -58.0, 122.0, 0x4d6f78, YELLOW);
            for i in 0..3 { let (w, h) = ([30.0, 22.0, 34.0][i], [24.0, 30.0, 26.0][i]); s.picture(26.0 + i as f32 * 38.0, 46.0 + (i % 2) as f32 * 4.0, -96.0, w, h, [WALNUT, BRASS, DARK][i]); }
            s.shelves(140.0, 204.0, -96.0, 82.0, 6, WALNUT);
            // Reading lamp.
            s.can(v(-12.0, FLOOR, -66.0), 9.0, 1.6, G::Metal, BRASS);
            s.stick(v(-12.0, FLOOR, -66.0), v(-12.0, 48.0, -66.0), 0.8, G::Metal, BRASS);
            s.can(v(-12.0, 42.0, -66.0), 12.0, 14.0, G::Fabric, 0xffe4b4).glow = 2.2;
            s.lamps.push((v(-12.0, 36.0, -58.0), 0xffc880, 1.2, 150.0));
            s.palm(v(-64.0, FLOOR, -60.0), 96.0);
            s.rug([-30.0, 24.0], [120.0, 104.0], 0x8a3a40, 0xe0c890);
            // Side table with tea and a record player.
            s.can(v(-40.0, FLOOR, -46.0), 1.8, 34.0, G::Wood, OAK);
            s.can(v(-40.0, FLOOR + 34.0, -46.0), 15.0, 2.0, G::Wood, OAK);
            s.mug(v(-44.0, FLOOR + 36.0, -44.0), CREAM);
            s.stack(v(-35.0, FLOOR + 36.0, -50.0), 2);
            s.chair(150.0, 48.0, -0.8, OAK, G::Wood);
            // A cat, asleep in the sun.
            let cat = v(20.0, FLOOR + 1.0, 44.0);
            s.put(Prim::Ball(9.0), cat + v(0.0, 7.0, 0.0), G::Fabric, 0xd98a40);
            s.put(Prim::Ball(7.4), cat + v(8.0, 6.0, 1.0), G::Fabric, 0xd98a40);
            s.ball(cat + v(16.0, 7.0, 3.0), 5.4, G::Fabric, 0xe09a50);
            for e in [-3.0, 3.0] { s.cone(cat + v(16.5, 10.5, 3.0 + e), 2.0, 5.0, G::Fabric, 0xc87830); }
            for i in 0..6 { let t = |i: usize| 2.6 + i as f32 * 0.42; let p = |i: usize| cat + v(t(i).cos() * 13.0, 3.0, t(i).sin() * 11.0 + 3.0); s.stick(p(i), p(i + 1), 1.7, G::Fabric, if i % 2 == 0 { 0xd98a40 } else { 0xf0d0a0 }); }
            s.pendant(v(70.0, 80.0, -6.0), 122.0, BRASS, 0xffd8a0);
        }
        Place::Mall => {
            s.room(x0, x1, -112.0, 170.0, (G::Tile, 0xd8d2c8), (G::Plaster, 0xc9c6d4), 0x8a86a0);
            // Shop fronts, all lit.
            let mut x = x0 + 8.0;
            let mut i = 0;
            while x + 78.0 < x1 {
                let c = [PINK, TEAL, YELLOW, PURPLE, ORANGE][i % 5];
                let light = [0xfff0d8, 0xe0f4ff, 0xffe8f0][i % 3];
                s.span([x, FLOOR, -112.0], [x + 78.0, 62.0, -108.0], G::Stone, 0x5a5668);
                s.span([x + 4.0, FLOOR + 6.0, -109.0], [x + 74.0, 30.0, -107.2], G::Glass, light).glow = 1.5;
                s.span([x + 2.0, 34.0, -112.0], [x + 76.0, 52.0, -103.0], G::Plastic, c).glow = 0.8;
                for k in 0..5 { let w = 5.0 + ((k * 3 + i) % 4) as f32 * 1.6; s.span([x + 12.0 + k as f32 * 11.0, 39.0, -103.0], [x + 12.0 + k as f32 * 11.0 + w, 47.0, -102.4], G::Plastic, 0xffffff).glow = 5.0; }
                for k in 0..7 { s.put(Prim::Block(v(11.0, 1.0, 14.0)), v(x + 6.0 + k as f32 * 11.0, 30.0, -100.0), G::Fabric, if k % 2 == 0 { c } else { 0xffffff }).rot = Quat::from_rotation_x(0.45); }
                // What is in the window.
                match i % 4 {
                    0 => for k in 0..3 { let p = v(x + 18.0 + k as f32 * 20.0, FLOOR + 6.0, -104.0); let c = s.pick(&BRIGHTS); s.stick(p, p + Vec3::Y * 22.0, 0.8, G::Metal, STEEL); s.cone(p + Vec3::Y * 16.0, 8.0, 26.0, G::Fabric, c); s.ball(p + Vec3::Y * 46.0, 4.0, G::Plastic, WHITE); },
                    1 => for k in 0..6 { let c = s.pick(&BRIGHTS); s.crate_box(v(x + 14.0 + (k % 3) as f32 * 22.0, FLOOR + 6.0 + (k / 3) as f32 * 14.0, -103.0), v(18.0, 14.0, 6.0), c); },
                    2 => for k in 0..3 { s.screen(x + 18.0 + k as f32 * 21.0, FLOOR + 14.0, -104.0, 18.0, [0x2060a0, 0xa03060, 0x207050][k]); },
                    _ => for k in 0..8 { let c = s.pick(&BRIGHTS); s.ball(v(x + 12.0 + k as f32 * 8.0, FLOOR + 11.0 + ((k * 5) % 3) as f32 * 9.0, -103.0), 4.4, G::Rubber, c); },
                }
                s.lamps.push((v(x + 39.0, 0.0, -86.0), light, 0.9, 130.0));
                x += 86.0;
                i += 1;
            }
            // Upper gallery.
            s.span([x0, 66.0, -112.0], [x1, 72.0, -78.0], G::Concrete, WHITE);
            s.span([x0, 72.0, -79.5], [x1, 92.0, -79.0], G::Glass, 0xb8d4e4);
            s.stick(v(x0, 93.0, -79.2), v(x1, 93.0, -79.2), 1.2, G::Metal, STEEL);
            for k in 0..5 { let x = x0 + 40.0 + k as f32 * (x1 - x0 - 80.0) / 4.0; s.can(v(x, FLOOR, -76.0), 5.0, 112.0, G::Stone, WHITE); }
            // Benches, planters, a fountain of lights, balloons.
            for x in [-40.0, 60.0] { s.span([x, FLOOR + 14.0, -52.0], [x + 46.0, FLOOR + 17.0, -36.0], G::Wood, OAK); for e in [6.0, 38.0] { s.span([x + e, FLOOR, -50.0], [x + e + 3.0, FLOOR + 14.0, -38.0], G::Metal, DARK); } }
            for x in [16.0, 122.0] { s.palm(v(x, FLOOR, -58.0), 84.0); }
            for i in 0..5 { let p = v(108.0 + (i % 3) as f32 * 7.0, 20.0 + i as f32 * 9.0, -40.0 - (i % 2) as f32 * 7.0); let c = s.pick(&BRIGHTS); s.ball(p, 6.0, G::Rubber, c); s.stick(v(112.0, FLOOR, -44.0), p - Vec3::Y * 6.0, 0.15, G::Fabric, WHITE); }
            // A trolley.
            let t = v(6.0, FLOOR, 50.0);
            for (dx, dz) in [(-14.0, -9.0), (14.0, -9.0), (-14.0, 9.0), (14.0, 9.0)] { s.put(Prim::Disc(3.0, 2.0), t + v(dx, 3.0, dz), G::Rubber, DARK).rot = Quat::from_rotation_y(FRAC_PI_2); }
            for y in [16.0, 22.0, 28.0, 34.0] { let g = (y - 16.0) * 0.16; for dz in [-9.0 - g, 9.0 + g] { s.stick(t + v(-16.0 - g, y, dz), t + v(16.0 + g, y, dz), 0.5, G::Metal, STEEL); } for dx in [-16.0 - g, 16.0 + g] { s.stick(t + v(dx, y, -9.0 - g), t + v(dx, y, 9.0 + g), 0.5, G::Metal, STEEL); } }
            for k in 0..8 { let x = -16.0 + k as f32 * 4.6; for dz in [-1.0, 1.0] { s.stick(t + v(x, 16.0, 9.0 * dz), t + v(x * 1.18, 34.0, 12.0 * dz), 0.35, G::Metal, STEEL); } }
            s.stick(t + v(-20.0, 38.0, -12.0), t + v(-20.0, 38.0, 12.0), 1.0, G::Plastic, RED);
            for x in [0.0, 90.0, 180.0] { if x < x1 - 40.0 { s.tube_light(x, 140.0, 10.0, 60.0); } }
        }
        Place::Backyard => {
            s.grass(x0 - 500.0, x1 + 600.0, G::Grass, 0x6aa348);
            s.fence(x0 - 60.0, x1 + 140.0, -150.0, 104.0, 0xc08a58);
            s.house(x0 - 190.0, x0 + 60.0, -170.0, (G::Brick, 0xc4785a), 0x6a4a44);
            s.tree(v(96.0, FLOOR, -96.0), 190.0, &[LEAF, 0x5f9a44, 0x76ac50]);
            s.tree(v(x1 + 60.0, FLOOR, -230.0), 260.0, &[LEAF, 0x4a8040]);
            s.tree(v(20.0, FLOOR, -250.0), 240.0, &[0x5f9a44, 0x76ac50]);
            s.tufts(36, x0, x1 + 40.0, &[0xffffff, PINK, YELLOW, PURPLE]);
            for i in 0..9 { let x = x0 + i as f32 * 36.0; let c = s.pick(&[LEAF, 0x3e7a3a, 0x6aa04a]); s.bush(v(x, FLOOR, -136.0), 13.0 + (i % 3) as f32 * 3.0, c); }
            // A garden table, a watering can, flower pots, a ball, a hose, a spade.
            for i in 0..4 { s.pot(v(-46.0 + i as f32 * 17.0, FLOOR, -34.0), 6.0 + (i % 2) as f32 * 1.5); }
            let w = v(44.0, FLOOR, -38.0);
            s.can(w, 9.0, 17.0, G::Metal, TEAL);
            s.stick(w + v(7.0, 5.0, 0.0), w + v(24.0, 21.0, 0.0), 1.6, G::Metal, TEAL);
            s.put(Prim::Cone(4.0, 5.0), w + v(27.0, 24.0, 0.0), G::Metal, TEAL).rot = Quat::from_rotation_z(FRAC_PI_2 + 2.4);
            for i in 0..6 { let p = |i: usize| { let t = 0.2 + i as f32 / 6.0 * 2.7; w + v(-4.0 + t.cos() * 9.0, 14.0 + t.sin() * 11.0, 0.0) }; s.stick(p(i), p(i + 1), 0.9, G::Metal, TEAL); }
            s.loose(|s| {
                s.ball(v(72.0, FLOOR + 11.0, 44.0), 11.0, G::Rubber, 0xe8e4da);
                for i in 0..5 { let t = i as f32 * 1.26; s.ball(v(72.0, FLOOR + 11.0, 44.0) + v(t.cos() * 8.6, t.sin() * 6.0 + 2.0, 3.4), 3.2, G::Rubber, DARK); }
            });
            for i in 0..14 { let p = |i: usize| { let t = i as f32 * 0.45; v(-6.0 + t.cos() * (18.0 - i as f32 * 0.4), FLOOR + 1.0 + i as f32 * 0.12, 48.0 + t.sin() * (14.0 - i as f32 * 0.3)) }; s.stick(p(i), p(i + 1), 1.0, G::Rubber, 0x3f9a50); }
            s.stick(v(118.0, FLOOR - 1.0, -44.0), v(124.0, FLOOR + 62.0, -50.0), 1.3, G::Wood, PINE);
            s.put(Prim::Block(v(14.0, 18.0, 1.4)), v(117.5, FLOOR + 5.0, -43.0), G::Metal, STEEL).rot = Quat::from_rotation_z(-0.1);
            s.washing(x0 + 90.0, x0 + 230.0, -112.0);
            s.horizon(x1 + 90.0, &[LEAF, 0x5f9a44, 0x76ac50], 0x86b860);
            for i in 0..4 { s.cloud(v(-160.0 + i as f32 * 170.0, 330.0 + (i % 2) as f32 * 50.0, -640.0), 52.0); }
        }
        Place::Playground => {
            s.grass(x0 - 500.0, x1 + 600.0, G::Grass, 0x74ac50);
            s.span([x0, FLOOR, -120.0], [x1, FLOOR + 0.6, 84.0], G::Rubber, 0xb8644a);
            // Slide.
            let p = v(-20.0, FLOOR, -72.0);
            for (dx, dz) in [(-12.0, -12.0), (12.0, -12.0), (-12.0, 12.0), (12.0, 12.0)] { s.stick(p + v(dx, 0.0, dz), p + v(dx, 104.0, dz), 1.8, G::Metal, BLUE); }
            s.span([p.x - 14.0, FLOOR + 62.0, p.z - 14.0], [p.x + 14.0, FLOOR + 65.0, p.z + 14.0], G::Wood, YELLOW);
            s.put(Prim::Cone(24.0, 26.0), p + Vec3::Y * 102.0, G::Plastic, RED).rot = UP;
            let slope = Quat::from_rotation_z(-0.72);
            for (dy, dz, h, w) in [(0.0, 0.0, 1.6, 20.0), (3.0, 10.0, 6.0, 1.6), (3.0, -10.0, 6.0, 1.6)] { s.put(Prim::Block(v(86.0, h, w)), p + v(46.0, 33.0, 0.0) + slope * v(0.0, dy, dz), G::Plastic, ORANGE).rot = slope; }
            // Swings.
            let q = v(94.0, FLOOR, -78.0);
            for e in [-40.0, 40.0] { for d in [-20.0, 20.0] { s.stick(q + v(e, 0.0, d), q + v(e, 108.0, 0.0), 2.0, G::Metal, GREEN); } }
            s.stick(q + v(-42.0, 108.0, 0.0), q + v(42.0, 108.0, 0.0), 2.2, G::Metal, GREEN);
            for (e, sw) in [(-18.0, 10.0), (18.0, -16.0)] { for d in [-7.0, 7.0] { s.stick(q + v(e + d, 108.0, 0.0), q + v(e + d, 30.0, sw), 0.4, G::Metal, STEEL); } s.put(Prim::Block(v(17.0, 1.8, 8.0)), q + v(e, 29.0, sw), G::Rubber, DARK).rot = Quat::from_rotation_x(-sw * 0.012); }
            // Climbing dome, seesaw, roundabout.
            let d = v(168.0, FLOOR, -76.0);
            for i in 0..8 { let t = i as f32 * PI / 4.0; let r = |k: f32| { let f = k * FRAC_PI_2; v(t.cos() * f.cos() * 34.0, f.sin() * 44.0, t.sin() * f.cos() * 34.0) }; for k in 0..4 { s.stick(d + r(k as f32 / 4.0), d + r((k + 1) as f32 / 4.0), 1.1, G::Metal, [RED, BLUE, YELLOW][i % 3]); } let u = t + PI / 4.0; for k in 1..4 { let f = k as f32 / 4.0 * FRAC_PI_2; s.stick(d + v(t.cos() * f.cos() * 34.0, f.sin() * 44.0, t.sin() * f.cos() * 34.0), d + v(u.cos() * f.cos() * 34.0, f.sin() * 44.0, u.sin() * f.cos() * 34.0), 1.0, G::Metal, WHITE); } }
            s.put(Prim::Ramp(v(12.0, 16.0, 10.0)), v(30.0, FLOOR + 8.0, 52.0), G::Metal, DARK);
            s.put(Prim::Block(v(96.0, 3.0, 9.0)), v(26.0, FLOOR + 17.0, 52.0), G::Wood, YELLOW).rot = Quat::from_rotation_z(0.2);
            // Sandpit with a bucket and castles.
            s.span([-86.0, FLOOR, 30.0], [-26.0, FLOOR + 6.0, 78.0], G::Wood, OAK);
            s.span([-83.0, FLOOR, 33.0], [-29.0, FLOOR + 6.4, 75.0], G::Sand, 0xe8d09a);
            for i in 0..3 { let c = v(-70.0 + i as f32 * 12.0, FLOOR + 6.4, 50.0 + (i % 2) as f32 * 8.0); s.can(c, 4.0, 7.0, G::Sand, 0xd8bc80); s.cone(c + Vec3::Y * 7.0, 4.2, 5.0, G::Sand, 0xd8bc80); }
            s.loose(|s| { s.can(v(-40.0, FLOOR + 6.4, 44.0), 5.0, 9.0, G::Plastic, RED); });
            for i in 0..7 { let x = x0 - 60.0 + i as f32 * 80.0; s.tree(v(x, FLOOR, -210.0 - (i % 3) as f32 * 40.0), 190.0 + (i % 2) as f32 * 50.0, &[LEAF, 0x5f9a44, 0x86b050]); }
            s.fence(x0 - 60.0, x1 + 160.0, -150.0, 46.0, WHITE);
            s.horizon(x1 + 110.0, &[LEAF, 0x5f9a44, 0x86b050], 0x8cc068);
            for i in 0..4 { s.cloud(v(-120.0 + i as f32 * 180.0, 340.0 + (i % 2) as f32 * 40.0, -660.0), 56.0); }
        }
        Place::Workshop => {
            s.room(x0, x1, -84.0, 120.0, (G::Wood, 0x5c4030), (G::Brick, 0x7a4a3e), DARK);
            s.window(40.0, 14.0, -84.0, 54.0, 60.0, 0x4a68b0, 1.6);
            s.ball(v(52.0, 58.0, -83.0), 5.0, G::Paper, 0xf4f4e0).glow = 5.0;
            s.table([-50.0, -76.0], [150.0, -34.0], -2.0, G::Wood, WALNUT);
            for (x, c) in [(-30.0, RED), (64.0, TEAL), (134.0, YELLOW)] { s.desk_lamp(v(x, -2.0, -54.0), 24.0, c); }
            // Half-built inventions.
            for (i, x) in [-8.0, 26.0, 98.0].into_iter().enumerate() {
                let p = v(x, -2.0, -52.0);
                match i {
                    0 => { s.put(Prim::Gear(9.0, 3.0, 24), p + v(0.0, 10.0, 0.0), G::Metal, BRASS).rot = Quat::from_rotation_y(FRAC_PI_2); s.put(Prim::Gear(5.0, 3.0, 14), p + v(13.6, 13.0, 0.0), G::Metal, STEEL).rot = Quat::from_rotation_y(FRAC_PI_2); s.span([x - 10.0, -2.0, -58.0], [x + 20.0, 0.5, -48.0], G::Wood, OAK); s.span([x - 1.5, 0.0, -57.0], [x + 1.5, 10.0, -54.5], G::Wood, OAK); s.span([x + 12.0, 0.0, -57.0], [x + 15.0, 13.0, -54.5], G::Wood, OAK); }
                    1 => { s.span([x - 7.0, 4.0, -58.0], [x + 7.0, 18.0, -46.0], G::Metal, STEEL); s.span([x - 5.0, 18.0, -57.0], [x + 5.0, 28.0, -47.0], G::Metal, STEEL); for e in [-2.4, 2.4] { s.ball(v(x + e, 24.0, -46.6), 1.6, G::Glass, 0x60f0ff).glow = 7.0; } for e in [-3.5, 3.5] { s.can(v(x + e, -2.0, -52.0), 1.6, 6.0, G::Metal, DARK); s.stick(v(x + e * 2.2, 15.0, -52.0), v(x + e * 3.6, 5.0, -46.0), 1.0, G::Metal, DARK); } s.stick(v(x, 28.0, -52.0), v(x, 34.0, -52.0), 0.3, G::Metal, DARK); s.ball(v(x, 34.6, -52.0), 1.1, G::Glass, RED).glow = 6.0; }
                    _ => { s.can(p, 6.0, 26.0, G::Metal, RED); s.cone(p + Vec3::Y * 26.0, 6.0, 12.0, G::Metal, WHITE); for k in 0..3 { let t = k as f32 * 2.09; s.put(Prim::Block(v(8.0, 11.0, 0.8)), p + v(t.cos() * 8.0, 4.5, t.sin() * 8.0), G::Metal, WHITE).rot = Quat::from_rotation_y(-t); } s.ball(p + v(0.0, 17.0, 5.6), 2.0, G::Glass, 0xa0e0ff).glow = 2.0; }
                }
            }
            // Blueprints and shelves.
            for (i, x) in [-44.0, -8.0, 100.0].into_iter().enumerate() { s.span([x, 24.0, -84.0], [x + 30.0, 48.0, -83.4], G::Paper, 0x2a5a9a); for k in 0..4 { s.span([x + 4.0, 29.0 + k as f32 * 4.6, -83.4], [x + 14.0 + ((k * 5 + i * 3) % 12) as f32, 29.5 + k as f32 * 4.6, -83.2], G::Paper, 0xd8ecff); } s.put(Prim::Gear(4.0, 0.3, 14), v(x + 22.0, 38.0, -83.2), G::Paper, 0xd8ecff).rot = Quat::from_rotation_y(FRAC_PI_2); }
            s.shelves(158.0, 220.0, -84.0, 76.0, 6, 0x5a3e2c);
            for i in 0..3 { s.pendant(v(10.0 + i as f32 * 58.0, 78.0, 2.0), 120.0, DARK, 0xffc070); }
            // String lights.
            for i in 0..26 { let t = i as f32 / 25.0; let x = x0 + 20.0 + t * (x1 - x0 - 40.0); let y = 96.0 - ((t * 5.0).fract() * PI).sin() * 10.0; s.ball(v(x, y, -78.0), 1.2, G::Glass, [0xffb050, 0xff6060, 0x60c0ff, 0x80ff90][i % 4]).glow = 7.0; }
            s.chair(50.0, 46.0, 2.6, OAK, G::Wood);
            s.crate_box(v(-40.0, FLOOR, 48.0), v(34.0, 24.0, 28.0), 0xa88050);
            s.rug([-10.0, 26.0], [110.0, 84.0], 0x38506e, 0xb08a50);
            for i in 0..3 { let b = s.put(Prim::Gear(14.0 - i as f32 * 3.0, 3.0, 24), v(-66.0, FLOOR + 1.6 + i as f32 * 3.1, -50.0), G::Metal, [BRASS, STEEL, 0xa8623a][i]); b.rot = UP; }
        }
        Place::Bathroom => {
            s.room(x0, x1, -76.0, 118.0, (G::Tile, 0xdfe6e4), (G::Tile, 0xbfe0dc), WHITE);
            s.span([x0, 26.0, -76.0], [x1, 30.0, -75.4], G::Tile, 0x3a8a88);
            // Bath with foam, taps and a duck.
            s.span([18.0, FLOOR, -72.0], [138.0, -8.0, -24.0], G::Plastic, WHITE);
            s.span([15.0, -9.0, -75.0], [141.0, -5.0, -21.0], G::Plastic, WHITE);
            for _ in 0..34 { let (x, zz, r) = (s.between(26.0, 130.0), s.between(-66.0, -30.0), s.between(3.0, 7.0)); s.ball(v(x, -6.0 + r * 0.2, zz), r, G::Paper, 0xf8fcff); }
            s.duck(v(66.0, 1.0, -34.0), 1.0);
            s.duck(v(94.0, 0.0, -44.0), 0.6);
            s.stick(v(130.0, -5.0, -58.0), v(130.0, 12.0, -58.0), 1.6, G::Metal, 0xd8dde2);
            s.stick(v(130.0, 12.0, -58.0), v(116.0, 10.0, -58.0), 1.6, G::Metal, 0xd8dde2);
            for (e, c) in [(-7.0, RED), (7.0, BLUE)] { s.stick(v(130.0, -5.0, -58.0 + e), v(130.0, 3.0, -58.0 + e), 1.2, G::Metal, 0xd8dde2); s.ball(v(130.0, 4.0, -58.0 + e), 2.0, G::Plastic, c); }
            // Basin with a mirror.
            s.cupboard([-62.0, FLOOR, -74.0], [4.0, -8.0, -34.0], 2, 0x3a8a88, BRASS);
            s.span([-64.0, -8.0, -75.0], [6.0, -3.0, -31.0], G::Stone, WHITE);
            s.can(v(-28.0, -3.0, -52.0), 15.0, 4.0, G::Plastic, WHITE);
            s.can(v(-28.0, 0.9, -52.0), 13.0, 0.2, G::Glass, 0x9ad0e4);
            s.stick(v(-28.0, -3.0, -69.0), v(-28.0, 14.0, -69.0), 1.4, G::Metal, 0xd8dde2);
            s.stick(v(-28.0, 14.0, -69.0), v(-28.0, 12.0, -56.0), 1.4, G::Metal, 0xd8dde2);
            s.span([-58.0, 34.0, -76.0], [2.0, 86.0, -74.0], G::Wood, WHITE);
            s.span([-55.0, 37.0, -74.0], [-1.0, 83.0, -73.7], G::Metal, 0xeef6fa);
            for x in [-52.0, -28.0, -4.0] { s.ball(v(x, 93.0, -70.0), 4.6, G::Glass, 0xfff2dc).glow = 7.0; }
            s.lamps.push((v(-28.0, 88.0, -58.0), 0xfff2dc, 1.0, 150.0));
            // Bottles, soap, brushes.
            for (i, c) in [PINK, 0x8ad0e8, YELLOW, PURPLE].into_iter().enumerate() { let p = v(-60.0 + i as f32 * 8.0, -3.0, -40.0 - (i % 2) as f32 * 6.0); let h = 10.0 + (i % 3) as f32 * 3.0; s.can(p, 2.8, h, G::Plastic, c); s.can(p + Vec3::Y * h, 1.2, 3.0, G::Plastic, WHITE); }
            s.can(v(-4.0, -3.0, -42.0), 3.4, 8.0, G::Glass, 0xd0ecf0);
            for (i, c) in [RED, BLUE, GREEN].into_iter().enumerate() { let t = i as f32 * 2.0; let b = v(-4.0 + t.cos() * 4.0, 13.0, -42.0 + t.sin() * 4.0); s.stick(v(-4.0, -2.0, -42.0), b, 0.6, G::Plastic, c); s.put(Prim::Block(v(1.6, 4.0, 1.6)), b + Vec3::Y, G::Plastic, WHITE); }
            // Towels, loo rolls, a mat, a round window.
            for (i, c) in [PINK, CREAM, 0x8ad0c8].into_iter().enumerate() { s.span([148.0, 14.0 - i as f32 * 7.0 + 14.0, -76.0], [184.0, 20.0 - i as f32 * 7.0 + 14.0, -58.0], G::Fabric, c); }
            s.span([146.0, 12.0, -76.0], [186.0, 14.0, -57.0], G::Glass, 0xc8e4e8);
            for i in 0..5 { s.loose(|s| { s.can(v(154.0 + (i % 3) as f32 * 11.0 + (i / 3) as f32 * 5.5, FLOOR + (i / 3) as f32 * 10.0, -58.0), 5.4, 9.6, G::Paper, WHITE); }); }
            s.rug([-30.0, 24.0], [50.0, 66.0], 0x8ad0c8, WHITE);
            s.window(94.0, 40.0, -75.6, 44.0, 40.0, 0xf4fbff, 3.0);
            for _ in 0..16 { let (x, y, zz, r) = (s.between(10.0, 140.0), s.between(6.0, 60.0), s.between(-60.0, -24.0), s.between(0.8, 2.6)); let b = s.ball(v(x, y, zz), r, G::Glass, 0xe8f8ff); (b.glow, b.solid) = (0.4, false); }
        }
        Place::Classroom => {
            s.room(x0, x1, -110.0, 132.0, (G::Wood, 0xc89a62), (G::Plaster, 0xe9dfb4), 0x7a9a6a);
            // Blackboard with sums and a drawing.
            s.span([-44.0, 2.0, -110.0], [100.0, 72.0, -108.0], G::Wood, OAK);
            s.span([-40.0, 6.0, -108.0], [96.0, 68.0, -107.6], G::Paper, 0x2c5444);
            s.span([-44.0, 0.0, -108.0], [100.0, 2.4, -102.0], G::Wood, OAK);
            for i in 0..5 { let c = s.pick(&[WHITE, YELLOW, PINK, 0x9ad0e8]); s.stick(v(-30.0 + i as f32 * 9.0, 3.2, -105.0), v(-25.0 + i as f32 * 9.0, 3.2, -104.6), 0.7, G::Paper, c); }
            let chalk = |s: &mut Set, pts: &[(f32, f32)], c: u32| for w in pts.windows(2) { s.stick(v(w[0].0, w[0].1, -107.4), v(w[1].0, w[1].1, -107.4), 0.35, G::Paper, c); };
            chalk(&mut s, &[(-34.0, 28.0), (-10.0, 28.0)], WHITE);
            chalk(&mut s, &[(2.0, 28.0), (24.0, 28.0)], WHITE);
            chalk(&mut s, &[(-10.0, 28.0), (-10.0, 16.0)], WHITE);
            chalk(&mut s, &[(2.0, 28.0), (2.0, 16.0)], WHITE);
            chalk(&mut s, &(0..13).map(|i| { let t = i as f32 / 12.0; (-14.0 + t * 20.0, 34.0 + (t * PI).sin() * 16.0) }).collect::<Vec<_>>(), YELLOW);
            for c in [-24.0, -18.0] { chalk(&mut s, &(0..13).map(|i| { let t = i as f32 / 12.0 * PI * 2.0; (c + t.cos() * 2.4, 30.6 + t.sin() * 2.4) }).collect::<Vec<_>>(), 0x9ad0e8); }
            for (r, y) in [(0, 56.0), (1, 46.0), (2, 36.0), (3, 26.0)] { for k in 0..5 { let x = 42.0 + k as f32 * 9.0; if (k + r) % 5 == 4 { continue } chalk(&mut s, &[(x, y), (x + 4.0, y), (x + if (k + r) % 2 == 0 { 4.0 } else { 0.0 }, y - 3.0), (x + 4.0, y - 6.0), (x, y - 6.0)], WHITE); } }
            // Rows of desks.
            for (i, x) in [-50.0, 14.0, 78.0, 142.0].into_iter().enumerate() { for zz in [-74.0, 34.0] { if x + 48.0 > x1 - 8.0 { continue }
                s.table([x, zz], [x + 46.0, zz + 26.0], if zz > 0.0 { -14.0 } else { -4.0 }, G::Wood, PINE);
                let top = if zz > 0.0 { -14.0 } else { -4.0 };
                if zz > 0.0 { s.span([x + 8.0, top, zz + 6.0], [x + 24.0, top + 1.0, zz + 18.0], G::Paper, WHITE); continue }
                match i { 0 => s.stack(v(x + 16.0, top, zz + 14.0), 4), 1 => { s.globe(v(x + 22.0, top, zz + 13.0)); } 2 => s.pencil_cup(v(x + 12.0, top, zz + 14.0), RED), _ => { s.ball(v(x + 14.0, top + 4.0, zz + 14.0), 4.0, G::Rubber, RED); s.stick(v(x + 14.0, top + 7.0, zz + 14.0), v(x + 15.0, top + 10.0, zz + 14.0), 0.4, G::Wood, BARK); } }
                let c = s.pick(&BRIGHTS); s.span([x + 28.0, top, zz + 6.0], [x + 42.0, top + 1.4, zz + 18.0], G::Paper, c);
            } }
            for x in [-30.0, 40.0, 104.0] { s.chair(x, -40.0, 3.3, BLUE, G::Plastic); }
            // Alphabet frieze, clock, windows, map, bookcase.
            for i in 0..13 { let c = BRIGHTS[i % 8]; s.span([-44.0 + i as f32 * 11.4, 84.0, -110.0], [-34.4 + i as f32 * 11.4, 96.0, -109.4], G::Paper, c); s.span([-41.0 + i as f32 * 11.4, 87.0, -109.4], [-37.4 + i as f32 * 11.4, 93.0, -109.0], G::Paper, WHITE); }
            s.put(Prim::Disc(11.0, 2.0), v(118.0, 86.0, -109.0), G::Plastic, DARK).rot = Quat::from_rotation_y(FRAC_PI_2);
            s.put(Prim::Disc(9.8, 2.2), v(118.0, 86.0, -108.8), G::Paper, WHITE).rot = Quat::from_rotation_y(FRAC_PI_2);
            s.stick(v(118.0, 86.0, -107.4), v(118.0, 93.0, -107.4), 0.4, G::Metal, DARK);
            s.stick(v(118.0, 86.0, -107.4), v(122.6, 84.0, -107.4), 0.5, G::Metal, DARK);
            s.window(154.0, 14.0, -110.0, 46.0, 62.0, 0xf2f8ff, 3.0);
            s.window(x0 + 22.0, 14.0, -110.0, 30.0, 62.0, 0xf2f8ff, 3.0);
            for x in [10.0, 110.0] { s.tube_light(x, 112.0, 0.0, 70.0); }
        }
        Place::Beach => {
            s.span([x0 - 700.0, FLOOR - 4.0, -230.0], [x1 + 800.0, FLOOR, 700.0], G::Sand, 0xeed9a4);
            s.span([x0 - 1400.0, FLOOR - 4.0, -1900.0], [x1 + 1600.0, FLOOR - 1.0, -228.0], G::Slippery, 0x2f9ac0);
            for (i, zz) in [-234.0, -262.0, -310.0, -390.0].into_iter().enumerate() { let mut x = x0 - 500.0; while x < x1 + 600.0 { let w = s.between(40.0, 110.0); s.stick(v(x, FLOOR - 0.6, zz + s.bits.len() as f32 % 7.0), v(x + w, FLOOR - 0.6, zz + (s.bits.len() % 5) as f32), 2.4 - i as f32 * 0.4, G::Paper, 0xf8feff); x += w + if i == 0 { -4.0 } else { 40.0 }; } }
            for (x, c) in [(-34.0, RED), (72.0, TEAL), (184.0, YELLOW)] { s.parasol(v(x, FLOOR, -74.0), c); }
            for (x, c) in [(-8.0, BLUE), (102.0, PINK)] { s.span([x, FLOOR, -86.0], [x + 34.0, FLOOR + 1.0, -52.0], G::Fabric, c); for k in 0..3 { s.span([x + 4.0 + k as f32 * 10.0, FLOOR, -86.2], [x + 8.0 + k as f32 * 10.0, FLOOR + 1.2, -51.8], G::Fabric, WHITE); } }
            // Bucket, spade, ball, shells, starfish.
            s.loose(|s| { s.can(v(40.0, FLOOR, -40.0), 9.0, 17.0, G::Plastic, YELLOW); s.can(v(40.0, FLOOR + 16.0, -40.0), 9.8, 1.8, G::Plastic, RED); });
            s.stick(v(56.0, FLOOR + 1.0, -36.0), v(66.0, FLOOR + 30.0, -44.0), 1.0, G::Plastic, BLUE);
            s.loose(|s| {
                s.ball(v(20.0, FLOOR + 13.0, 46.0), 13.0, G::Rubber, WHITE);
                for i in 0..3 { let t = i as f32 * 2.09; s.ball(v(20.0, FLOOR + 13.0, 46.0) + v(t.cos() * 4.0, 3.0, t.sin() * 4.0), 10.2, G::Rubber, [RED, BLUE, YELLOW][i]); }
            });
            for i in 0..12 { let (x, zz) = (s.between(x0, x1), if i % 2 == 0 { s.between(24.0, 80.0) } else { s.between(-110.0, -30.0) }); let c = s.pick(&[0xf0c8a8, 0xe8a088, WHITE, 0xd8a8c0]); if i % 3 == 0 { for k in 0..5 { let t = k as f32 * PI * 0.4; let b = s.put(Prim::Cone(2.0, 6.0), v(x, FLOOR + 1.0, zz), G::Sand, ORANGE); b.rot = Quat::from_rotation_y(t); } } else { let b = s.put(Prim::Cone(2.8, 6.0), v(x, FLOOR + 1.8, zz), G::Plastic, c); b.rot = Quat::from_rotation_y(i as f32); } }
            // Palms, a lighthouse, a boat, gulls.
            for (x, zz, h) in [(-90.0, -120.0, 190.0), (132.0, -170.0, 220.0), (x1 + 70.0, -90.0, 180.0), (x1 + 130.0, 30.0, 210.0)] { s.coconut(v(x, FLOOR, zz), h); }
            let l = v(x1 + 260.0, FLOOR, -520.0);
            for i in 0..6 { s.can(l + Vec3::Y * i as f32 * 42.0, 32.0 - i as f32 * 2.4, 42.0, G::Plaster, if i % 2 == 0 { WHITE } else { RED }); }
            s.can(l + Vec3::Y * 252.0, 15.0, 22.0, G::Glass, 0xfff0b0).glow = 3.0;
            s.cone(l + Vec3::Y * 274.0, 20.0, 24.0, G::Metal, RED);
            let b = v(60.0, FLOOR, -560.0);
            s.put(Prim::Block(v(110.0, 16.0, 34.0)), b + Vec3::Y * 7.0, G::Wood, 0x3a5a7a);
            s.stick(b, b + Vec3::Y * 130.0, 2.0, G::Wood, PINE);
            s.put(Prim::Ramp(v(56.0, 104.0, 1.2)), b + v(31.0, 74.0, 0.0), G::Fabric, WHITE);
            s.put(Prim::Ramp(v(34.0, 80.0, 1.2)), b + v(-20.0, 62.0, 0.0), G::Fabric, RED).rot = Quat::from_rotation_y(PI);
            for i in 0..7 { let r = s.between(60.0, 110.0); s.ball(v(x1 + 260.0 + (i % 2) as f32 * 70.0, FLOOR - r * 0.62, -190.0 + i as f32 * 90.0), r, G::Sand, 0xe8d29a); }
            for _ in 0..24 { let (x, zz) = (s.between(x1 + 50.0, x1 + 240.0), s.between(-150.0, 180.0)); for k in 0..4 { let t = k as f32 * 1.6; s.stick(v(x, FLOOR, zz), v(x + t.cos() * 7.0, FLOOR + 17.0, zz + t.sin() * 7.0), 0.5, G::Grass, 0x9aa860); } }
            for i in 0..5 { s.cloud(v(-300.0 + i as f32 * 210.0, 330.0 + (i % 2) as f32 * 60.0, -900.0), 60.0); }
        }
        Place::Winter => {
            s.grass(x0 - 600.0, x1 + 700.0, G::Fabric, 0xeaf1f7);
            for i in 0..13 { let x = x0 - 80.0 + i as f32 * 42.0; s.fir(v(x, FLOOR, -150.0 - ((i * 5) % 4) as f32 * 38.0), 150.0 + ((i * 7) % 5) as f32 * 26.0, true); }
            for i in 0..14 { let (x, r) = (x0 - 60.0 + i as f32 * 34.0, 16.0 + (i % 3) as f32 * 7.0); s.ball(v(x, FLOOR - r * 0.5, if i % 3 == 0 { 62.0 } else { -92.0 }), r, G::Fabric, 0xf4f8fc); }
            for i in 0..9 { let (x, zz) = (s.between(x1 + 60.0, x1 + 260.0), -160.0 + i as f32 * 44.0); let h = s.between(130.0, 230.0); s.fir(v(x, FLOOR, zz), h, true); }
            for i in 0..5 { s.ball(v(x1 + 520.0, FLOOR - 120.0, -260.0 + i as f32 * 160.0), 210.0 + (i % 2) as f32 * 40.0, G::Fabric, 0xe4edf4); }
            s.house(x0 + 180.0, x0 + 330.0, -260.0, (G::Wood, 0x8a4a38), 0xf4f8fc);
            // A snowman.
            let p = v(26.0, FLOOR, -56.0);
            for (y, r) in [(15.0, 17.0), (40.0, 12.5), (58.0, 9.0)] { s.ball(p + Vec3::Y * y, r, G::Fabric, 0xf8fbfe); }
            s.can(p + Vec3::Y * 65.0, 12.0, 1.4, G::Fabric, DARK);
            s.can(p + Vec3::Y * 66.0, 8.0, 12.0, G::Fabric, DARK);
            s.can(p + Vec3::Y * 66.5, 8.3, 2.6, G::Fabric, RED);
            s.put(Prim::Cone(1.8, 11.0), p + v(3.0, 58.0, 7.0), G::Paper, ORANGE).rot = Quat::from_rotation_arc(Vec3::X, v(0.4, 0.0, 1.0).normalize());
            for e in [-3.0, 4.5] { s.ball(p + v(e, 61.5, 7.8), 1.2, G::Stone, DARK); }
            for y in [36.0, 42.0, 48.0] { s.ball(p + v(1.0, y, 12.0 - (y - 42.0).abs() * 0.18), 1.3, G::Stone, DARK); }
            for i in 0..9 { let t = i as f32 / 8.0 * PI * 2.0; s.ball(p + v(t.cos() * 8.4, 50.0, t.sin() * 8.4), 3.2, G::Fabric, RED); }
            s.stick(p + v(-10.0, 42.0, 0.0), p + v(-30.0, 56.0, 4.0), 0.9, G::Wood, BARK);
            s.stick(p + v(10.0, 42.0, 0.0), p + v(30.0, 54.0, 6.0), 0.9, G::Wood, BARK);
            // A sledge, presents, a lit lantern, skis.
            let q = v(84.0, FLOOR, -48.0);
            for dz in [-8.0, 8.0] { s.span([q.x - 24.0, FLOOR + 1.0, q.z + dz - 1.0], [q.x + 20.0, FLOOR + 3.0, q.z + dz + 1.0], G::Metal, STEEL); for dx in [-16.0, 0.0, 16.0] { s.stick(q + v(dx, 2.0, dz), q + v(dx, 12.0, dz * 0.8), 0.9, G::Wood, OAK); } s.stick(q + v(20.0, 2.0, dz), q + v(29.0, 13.0, dz), 1.0, G::Metal, STEEL); }
            for k in 0..4 { s.span([q.x - 24.0, FLOOR + 12.0, q.z - 9.0 + k as f32 * 4.8], [q.x + 24.0, FLOOR + 13.4, q.z - 5.2 + k as f32 * 4.8], G::Wood, RED); }
            for i in 0..4 { let (c, w) = (s.pick(&BRIGHTS), 9.0 + (i % 3) as f32 * 3.0); let p = v(q.x - 14.0 + i as f32 * 9.0, FLOOR + 13.4 + if i == 3 { 9.0 } else { 0.0 }, q.z); s.put(Prim::Block(v(w, 9.0, w)), p + Vec3::Y * 4.5, G::Paper, c); s.put(Prim::Block(v(w + 0.2, 9.2, 1.8)), p + Vec3::Y * 4.5, G::Paper, YELLOW); s.put(Prim::Block(v(1.8, 9.2, w + 0.2)), p + Vec3::Y * 4.5, G::Paper, YELLOW); }
            for x in [-44.0, 132.0] { let p = v(x, FLOOR, -58.0); s.can(p, 4.0, 3.0, G::Metal, DARK); s.can(p, 1.6, 92.0, G::Metal, DARK); s.can(p + Vec3::Y * 92.0, 6.0, 13.0, G::Glass, 0xffd890).glow = 6.0; s.cone(p + Vec3::Y * 105.0, 8.5, 8.0, G::Metal, DARK); s.ball(p + Vec3::Y * 108.0, 4.5, G::Fabric, 0xf8fbfe); s.lamps.push((p + v(0.0, 98.0, 10.0), 0xffc870, 1.0, 140.0)); }
            s.fence(x0 - 60.0, x1 + 140.0, -112.0, 34.0, 0x9a7a5c);
            // Snow in the air.
            for _ in 0..150 { let p = v(s.between(x0, x1), s.between(-20.0, 120.0), if s.roll() < 0.35 { s.between(20.0, 90.0) } else { s.between(-140.0, -20.0) }); let b = s.ball(p, 0.7, G::Paper, 0xffffff); (b.glow, b.solid) = (0.8, false); }
        }
        Place::Site => {
            s.grass(x0 - 600.0, x1 + 700.0, G::Dirt, 0xb08a60);
            // A half-built block with floors and columns.
            for f in 0..4 { let y = FLOOR + 58.0 + f as f32 * 62.0; s.span([20.0, y, -250.0], [250.0, y + 6.0, -140.0], G::Concrete, 0xb4aea2); for k in 0..5 { for zz in [-240.0, -150.0] { let x = 30.0 + k as f32 * 52.0; s.span([x, y - 58.0, zz - 5.0], [x + 10.0, y, zz + 5.0], G::Concrete, 0xa8a296); } } }
            for k in 0..8 { let x = 34.0 + k as f32 * 28.0; s.stick(v(x, FLOOR + 250.0, -150.0), v(x, FLOOR + 276.0, -150.0), 1.0, G::Metal, 0xa8552f); }
            // Scaffolding in front of it.
            for k in 0..6 { let x = 24.0 + k as f32 * 38.0; s.stick(v(x, FLOOR, -126.0), v(x, FLOOR + 190.0, -126.0), 1.2, G::Metal, STEEL); }
            for f in 0..3 { let y = FLOOR + 52.0 + f as f32 * 58.0; s.span([20.0, y, -132.0], [218.0, y + 1.6, -120.0], G::Wood, PINE); s.stick(v(20.0, y + 18.0, -119.5), v(218.0, y + 18.0, -119.5), 0.9, G::Metal, YELLOW); }
            // A crane.
            let c = v(-70.0, FLOOR, -210.0);
            for i in 0..12 { let y = i as f32 * 26.0; for (dx, dz) in [(-9.0, -9.0), (9.0, -9.0), (9.0, 9.0), (-9.0, 9.0)] { s.stick(c + v(dx, y, dz), c + v(dx, y + 26.0, dz), 1.4, G::Metal, YELLOW); } let f = if i % 2 == 0 { 9.0 } else { -9.0 }; s.stick(c + v(-f, y, 9.0), c + v(f, y + 26.0, 9.0), 0.9, G::Metal, YELLOW); s.stick(c + v(9.0, y, f), c + v(9.0, y + 26.0, -f), 0.9, G::Metal, YELLOW); }
            for i in 0..12 { let x = -70.0 + i as f32 * 24.0; for (dy, dz) in [(0.0, -6.0), (0.0, 6.0), (13.0, 0.0)] { s.stick(c + v(x, 312.0 + dy, dz), c + v(x + 24.0, 312.0 + dy, dz), 1.1, G::Metal, YELLOW); } s.stick(c + v(x, 312.0, 6.0), c + v(x + 12.0, 325.0, 0.0), 0.7, G::Metal, YELLOW); s.stick(c + v(x + 12.0, 325.0, 0.0), c + v(x + 24.0, 312.0, 6.0), 0.7, G::Metal, YELLOW); }
            s.span([c.x - 74.0, c.y + 292.0, c.z - 9.0], [c.x - 46.0, c.y + 312.0, c.z + 9.0], G::Concrete, 0x8a857a);
            s.stick(c + v(150.0, 312.0, 0.0), c + v(150.0, 210.0, 0.0), 0.5, G::Metal, DARK);
            s.span([c.x + 120.0, c.y + 200.0, c.z - 4.0], [c.x + 180.0, c.y + 206.0, c.z + 4.0], G::Metal, 0xa8552f);
            // A digger.
            s.digger(v(-26.0, FLOOR, -70.0));
            // Pipes, cones, barriers, a cement mixer, sand and brick piles.
            for (i, (y, zz)) in [(9.0, -58.0), (9.0, -40.0), (24.6, -49.0)].into_iter().enumerate() { s.stick(v(58.0, FLOOR + y, zz), v(112.0, FLOOR + y, zz), 9.0, G::Concrete, 0xc0b8a8); let _ = i; for x in [57.6, 112.4] { s.stick(v(x - 0.2, FLOOR + y, zz), v(x + 0.2, FLOOR + y, zz), 6.8, G::Rubber, 0x3a3630); } }
            for (x, zz) in [(-50.0, 34.0), (-20.0, 40.0), (12.0, 36.0), (130.0, -34.0), (44.0, -32.0)] { let p = v(x, FLOOR, zz); s.loose(|s| { s.put(Prim::Block(v(14.0, 1.6, 14.0)), p + Vec3::Y * 0.8, G::Rubber, ORANGE); s.cone(p + Vec3::Y * 1.0, 5.4, 23.0, G::Plastic, ORANGE); s.can(p + Vec3::Y * 9.0, 3.9, 4.0, G::Plastic, WHITE); }); }
            for x in [126.0, 170.0] { s.span([x, FLOOR + 18.0, -56.0], [x + 38.0, FLOOR + 28.0, -54.0], G::Plastic, WHITE); for k in 0..4 { s.put(Prim::Block(v(5.0, 10.0, 2.2)), v(x + 5.0 + k as f32 * 10.0, FLOOR + 23.0, -55.0), G::Plastic, RED); } for e in [4.0, 34.0] { s.span([x + e - 1.0, FLOOR, -59.0], [x + e + 1.0, FLOOR + 30.0, -51.0], G::Plastic, WHITE); } }
            s.ball(v(x1 + 10.0, FLOOR - 12.0, -80.0), 46.0, G::Sand, 0xd8b878);
            for l in 0..4 { for k in 0..4 { let c = s.pick(&[0xa8482f, 0xb9583c, 0x9c4028]); s.loose(|s| { s.span([40.0 + k as f32 * 9.4, FLOOR + l as f32 * 5.0, 40.0], [48.8 + k as f32 * 9.4, FLOOR + 4.8 + l as f32 * 5.0, 58.0], G::Brick, c); }); } }
            // Hoarding, a site hut and a lorry at the far end.
            for i in 0..11 { let zz = -150.0 + i as f32 * 34.0; s.span([x1 + 120.0, FLOOR, zz], [x1 + 122.0, FLOOR + 74.0, zz + 33.2], G::Wood, if i % 2 == 0 { 0x3a6a9a } else { 0xe8e4da }); }
            s.span([x1 + 40.0, FLOOR + 6.0, -96.0], [x1 + 104.0, FLOOR + 58.0, -50.0], G::Metal, 0x5a9a6a);
            s.span([x1 + 38.0, FLOOR + 58.0, -98.0], [x1 + 106.0, FLOOR + 61.0, -48.0], G::Metal, WHITE);
            s.span([x1 + 50.0, FLOOR + 26.0, -50.2], [x1 + 72.0, FLOOR + 46.0, -49.4], G::Glass, 0xfff0c0).glow = 1.0;
            s.span([x1 + 82.0, FLOOR + 6.0, -50.4], [x1 + 97.0, FLOOR + 48.0, -49.2], G::Wood, WHITE);
            s.car(v(x1 + 74.0, FLOOR, 34.0), 1.3, 0xd8842c);
            for i in 0..3 { s.cloud(v(-140.0 + i as f32 * 230.0, 360.0, -760.0), 56.0); }
        }
        Place::Party => {
            s.room(x0, x1, -88.0, 124.0, (G::Wood, PINE), (G::Plaster, 0xf0b8c4), WHITE);
            s.window(-36.0, 10.0, -88.0, 50.0, 62.0, 0xfff4e8, 2.8);
            s.curtains(-36.0, 10.0, -88.0, 50.0, 66.0, TEAL);
            // The big table with the cake and the presents.
            s.table([-20.0, -78.0], [150.0, -32.0], -4.0, G::Wood, WHITE);
            for (k, (r, h, c)) in [(17.0, 11.0, 0xf6d8e0), (12.0, 10.0, CREAM), (7.5, 8.0, 0xf6d8e0)].into_iter().enumerate() {
                let y = -4.0 + [0.0, 11.0, 21.0][k];
                s.can(v(24.0, y, -56.0), r, h, G::Plastic, c);
                for i in 0..(r as usize) { let t = i as f32 / r.floor() * PI * 2.0; s.ball(v(24.0 + t.cos() * r, y + h, -56.0 + t.sin() * r), 1.5, G::Plastic, WHITE); }
            }
            for i in 0..5 { let t = i as f32 * PI * 0.4; let p = v(24.0 + t.cos() * 5.0, 25.0, -56.0 + t.sin() * 5.0); let c = s.pick(&BRIGHTS); s.can(p, 0.6, 7.0, G::Paper, c); s.ball(p + Vec3::Y * 8.2, 0.9, G::Glass, 0xffc040).glow = 9.0; }
            s.lamps.push((v(24.0, 40.0, -50.0), 0xffc070, 0.9, 90.0));
            for (i, x) in [66.0, 92.0, 118.0, 138.0].into_iter().enumerate() {
                let (w, h) = (12.0 + (i % 3) as f32 * 4.0, 10.0 + (i % 2) as f32 * 6.0);
                let (c, t) = (s.pick(&BRIGHTS), s.pick(&[WHITE, YELLOW, CREAM]));
                s.loose(|s| { let p = v(x, -4.0 + h * 0.5, -56.0); s.put(Prim::Block(v(w, h, w)), p, G::Paper, c); s.put(Prim::Block(v(w + 0.3, h + 0.3, 2.4)), p, G::Fabric, t); s.put(Prim::Block(v(2.4, h + 0.3, w + 0.3)), p, G::Fabric, t); });
            }
            for x in [-8.0, 50.0, 80.0, 106.0] { let c = s.pick(&BRIGHTS); s.loose(|s| { s.can(v(x, -4.0, -37.0), 2.4, 6.0, G::Paper, c); }); }
            // Balloons on the ceiling and tied to chairs, bunting along the wall.
            for i in 0..14 { let p = v(x0 + 20.0 + i as f32 * 22.0, 104.0 + (i % 3) as f32 * 5.0, -50.0 + ((i * 7) % 5) as f32 * 9.0); if p.x > x1 - 10.0 { continue } let c = s.pick(&BRIGHTS); s.ball(p, 8.0, G::Rubber, c); s.stick(p - Vec3::Y * 8.0, p - v(2.0, 46.0, 0.0), 0.2, G::Fabric, WHITE).solid = false; }
            let mut x = x0 + 10.0;
            while x < x1 - 12.0 { let c = s.pick(&BRIGHTS); let y = 84.0 - ((x - x0) / 46.0 * PI).sin().abs() * 9.0; s.put(Prim::Cone(4.6, 10.0), v(x, y, -86.0), G::Fabric, c).rot = Quat::from_rotation_z(-FRAC_PI_2); x += 10.0; }
            for (i, x) in [-30.0, 36.0, 96.0].into_iter().enumerate() { s.chair(x, 48.0, 3.0 + i as f32 * 0.3, [YELLOW, TEAL, PURPLE][i], G::Wood); }
            s.rug([-40.0, 24.0], [120.0, 92.0], PURPLE, CREAM);
            for _ in 0..26 { let (x, zz, c) = (s.between(x0 + 20.0, x1 - 20.0), s.between(24.0, 90.0), s.pick(&BRIGHTS)); s.span([x, FLOOR + 1.0, zz], [x + 1.6, FLOOR + 1.2, zz + 1.6], G::Paper, c); }
            s.pendant(v(60.0, 78.0, -4.0), 124.0, PINK, 0xffe4d0);
            s.door(x1 - 44.0, -88.0, WHITE);
        }
        Place::Attic => {
            s.room(x0, x1, -80.0, 120.0, (G::Wood, 0x6a4c38), (G::Wood, 0x5a4232), 0x3e2c22);
            // Rafters, a round window with the moon in it, dust sheets.
            let mut x = x0 + 12.0;
            while x < x1 { s.stick(v(x, 40.0, -79.0), v(x, 116.0, 10.0), 2.4, G::Wood, 0x4a3424); x += 34.0; }
            s.span([x0, 100.0, -20.0], [x1, 105.0, -14.0], G::Wood, 0x4a3424);
            s.put(Prim::Disc(20.0, 1.0), v(52.0, 34.0, -79.0), G::Glass, 0x8aa4f0).rot = Quat::from_rotation_y(FRAC_PI_2);
            s.bits.last_mut().unwrap().glow = 1.6;
            s.ball(v(58.0, 40.0, -79.0), 5.0, G::Paper, 0xf4f4e0).glow = 5.0;
            for (a, b) in [(v(32.0, 34.0, -78.0), v(72.0, 34.0, -78.0)), (v(52.0, 14.0, -78.0), v(52.0, 54.0, -78.0))] { s.stick(a, b, 0.9, G::Wood, 0x3e2c22); }
            for i in 0..12 { let p = |i: usize| { let t = i as f32 / 12.0 * PI * 2.0; v(52.0 + t.cos() * 20.5, 34.0 + t.sin() * 20.5, -78.0) }; s.stick(p(i), p(i + 1), 1.8, G::Wood, 0x3e2c22); }
            for (i, x) in [-34.0, 8.0, 104.0].into_iter().enumerate() {
                // Trunks with brass bands.
                s.span([x, FLOOR, -70.0], [x + 34.0, FLOOR + 18.0, -46.0], G::Wood, [0x7a3e2c, 0x3e5a4a, 0x4a4470][i]);
                s.put(Prim::Disc(12.0, 34.0), v(x + 17.0, FLOOR + 18.0, -58.0), G::Wood, [0x7a3e2c, 0x3e5a4a, 0x4a4470][i]);
                for e in [4.0, 27.0] { s.span([x + e, FLOOR, -70.4], [x + e + 3.0, FLOOR + 18.0, -45.6], G::Metal, BRASS); s.put(Prim::Disc(12.4, 3.0), v(x + e + 1.5, FLOOR + 18.0, -58.0), G::Metal, BRASS); }
            }
            // A sheeted ghost of a wardrobe, with eyes.
            s.span([146.0, FLOOR, -74.0], [178.0, 40.0, -50.0], G::Fabric, 0xdcdce4);
            s.ball(v(162.0, 40.0, -62.0), 16.0, G::Fabric, 0xdcdce4);
            for e in [-5.0, 5.0] { s.ball(v(162.0 + e, 38.0, -47.0), 1.8, G::Plastic, 0xa0ffc0).glow = 4.0; }
            s.table([60.0, -72.0], [96.0, -40.0], -10.0, G::Wood, WALNUT);
            s.globe(v(70.0, -10.0, -56.0));
            s.can(v(86.0, -10.0, -52.0), 2.0, 6.0, G::Paper, CREAM);
            s.ball(v(86.0, -2.6, -52.0), 1.1, G::Glass, 0xffb040).glow = 10.0;
            s.lamps.push((v(86.0, 4.0, -46.0), 0xffa850, 1.1, 130.0));
            for i in 0..7 { let c = s.pick(&[0xb08a5a, 0xa07a4a, 0xc09a68]); s.crate_box(v(-54.0 + i as f32 * 26.0, FLOOR, 40.0 + (i % 3) as f32 * 9.0), v(18.0 + (i % 2) as f32 * 5.0, 15.0, 17.0), c); }
            s.stack(v(-46.0, FLOOR, -36.0), 7);
            s.chair(126.0, -44.0, 0.9, WALNUT, G::Wood);
            s.picture(4.0, 20.0, -80.0, 28.0, 36.0, BRASS);
            for x in [-20.0, 90.0] { s.pendant(v(x, 84.0, 4.0), 120.0, DARK, 0xffb868); }
        }
        Place::Lake => {
            // The bed, and banks all round it. The water itself belongs to the level.
            s.span([x0 - 900.0, FLOOR - 4.0, -1100.0], [x1 + 1000.0, FLOOR, 800.0], G::Plastic, 0x2c8f9c);
            let bank = 0x74a64c;
            // The far shore keeps its distance, however long the way over.
            let far = (z + 300.0).max(560.0);
            s.span([-1300.0, FLOOR, -1100.0], [far + 940.0, FLOOR + 14.0, -300.0], G::Grass, bank);
            s.span([-1300.0, FLOOR, -302.0], [far + 940.0, FLOOR + 11.0, -292.0], G::Sand, 0xd9c48c);
            s.span([-1300.0, FLOOR, 260.0], [far + 940.0, FLOOR + 14.0, 800.0], G::Grass, bank);
            s.span([-1300.0, FLOOR, -300.0], [-420.0, FLOOR + 14.0, 260.0], G::Grass, bank);
            s.span([far, FLOOR, -300.0], [far + 940.0, FLOOR + 14.0, 260.0], G::Grass, bank);
            let top = FLOOR + 9.5;
            // Reeds and rushes, in clumps on both sides.
            for i in 0..26 {
                // Nobody wants to watch a fight from behind the reeds.
                if level.ring > 0.0 && i % 3 == 0 { continue }
                let (x, zz) = (s.between(x0 - 60.0, x1 + 90.0), if i % 3 == 0 { s.between(30.0, 90.0) } else { s.between(-190.0, -34.0) });
                for k in 0..7 {
                    let (dx, dz, h) = (s.between(-7.0, 7.0), s.between(-5.0, 5.0), s.between(20.0, 44.0));
                    let (p, q) = (v(x + dx, FLOOR, zz + dz), v(x + dx * 1.35, FLOOR + h, zz + dz * 1.2));
                    let c = s.pick(&[0x7a9a44, 0x5f8a3c, 0x93a852]);
                    s.stick(p, q, 0.45, G::Grass, c);
                    if k % 3 == 0 { s.stick(q, q + v(0.4, 6.5, 0.0), 1.1, G::Wood, 0x6b4426); }
                }
            }
            // Lily pads, some of them in flower.
            for i in 0..34 {
                let (x, zz, r) = (s.between(x0 - 20.0, x1 + 40.0), if i % 2 == 0 { s.between(26.0, 100.0) } else { s.between(-120.0, -28.0) }, s.between(4.0, 8.5));
                let c = s.pick(&[0x4e8a3c, 0x5f9a44, 0x3f7a40]);
                s.can(v(x, top - 0.1, zz), r, 0.35, G::Grass, c);
                if i % 4 == 0 { for k in 0..7 { let t = k as f32 * PI * 2.0 / 7.0; let b = s.put(Prim::Cone(1.1, 3.6), v(x + t.cos() * 0.8, top + 0.6, zz + t.sin() * 0.8), G::Paper, [0xf6b8d0, 0xffffff][i / 4 % 2]); b.rot = Quat::from_rotation_arc(Vec3::X, v(t.cos() * 0.8, 1.0, t.sin() * 0.8).normalize()); } s.ball(v(x, top + 1.6, zz), 1.0, G::Paper, YELLOW); }
            }
            // A family of ducks, a rowing boat, a float, somebody's fishing rod.
            s.duck(v(26.0, top - 2.0, -44.0), 1.5);
            for i in 0..4 { s.duck(v(8.0 - i as f32 * 11.0, top - 1.0, -46.0 - (i % 2) as f32 * 4.0), 0.7); }
            s.duck(v(84.0, top - 2.0, 52.0), 1.3);
            let b = v(104.0, top, -96.0);
            s.put(Prim::Block(v(74.0, 3.0, 26.0)), b - Vec3::Y * 1.0, G::Wood, 0x7a5232);
            for e in [-13.0, 13.0] { let p = s.put(Prim::Block(v(76.0, 12.0, 2.0)), b + v(0.0, 5.0, e), G::Wood, 0xd8e4e8); p.rot = Quat::from_rotation_x(e.signum() * 0.22); let p = s.put(Prim::Block(v(77.0, 1.6, 2.6)), b + v(0.0, 11.0, e * 1.1), G::Wood, RED); p.rot = Quat::from_rotation_x(e.signum() * 0.22); }
            for (x, w) in [(-38.0, 0.0), (38.0, 0.0)] { s.span([b.x + x - 1.5, b.y - 1.0, b.z - 13.0 + w], [b.x + x + 1.5, b.y + 12.0, b.z + 13.0], G::Wood, 0xd8e4e8); }
            for x in [-16.0, 14.0] { s.span([b.x + x - 4.0, b.y + 7.0, b.z - 14.0], [b.x + x + 4.0, b.y + 8.4, b.z + 14.0], G::Wood, PINE); }
            s.stick(b + v(-4.0, 11.0, 10.0), b + v(18.0, 1.0, 46.0), 0.9, G::Wood, PINE);
            // A jetty of its own with a boat house, and posts to tie things to.
            s.span([-84.0, top + 7.0, -290.0], [-52.0, top + 9.0, -66.0], G::Wood, 0x9a7650);
            for i in 0..8 { for x in [-83.0, -53.0] { s.can(v(x, FLOOR, -70.0 - i as f32 * 28.0), 2.0, 26.0, G::Wood, 0x6e5236); } }
            for i in 0..24 { s.span([-85.0, top + 9.0, -68.0 - i as f32 * 9.0], [-51.0, top + 9.8, -60.6 - i as f32 * 9.0], G::Wood, [0xa8845c, 0x9a7650, 0xb08c62][i % 3]); }
            s.house(-190.0, -20.0, -330.0, (G::Wood, 0xa84a3c), 0x4a4a50);
            for (x, zz, h) in [(40.0, -350.0, 230.0), (130.0, -420.0, 260.0), (230.0, -340.0, 210.0), (330.0, -400.0, 270.0), (-300.0, -380.0, 250.0), (430.0, -350.0, 220.0), (-420.0, -330.0, 210.0), (600.0, -160.0, 240.0), (620.0, 40.0, 210.0)] { s.tree(v(x, FLOOR + 14.0, zz), h, &[LEAF, 0x5f9a44, 0x76ac50, 0x3f7a40]); }
            for i in 0..14 { let (r, x) = (s.between(6.0, 15.0), s.between(-420.0, 560.0)); s.ball(v(x, FLOOR + 9.0, -296.0 + (i % 3) as f32 * 5.0), r, G::Stone, 0x8d9094); }
            for i in 0..12 { let (r, x, zz) = (s.between(3.0, 8.0), s.between(x0, x1), if i % 2 == 0 { s.between(26.0, 70.0) } else { s.between(-80.0, -28.0) }); s.ball(v(x, FLOOR + r * 0.5, zz), r, G::Stone, [0x7d8084, 0x8c8a80][i % 2]); }
            for i in 0..7 { let r = s.between(240.0, 380.0); s.ball(v(-700.0 + i as f32 * 280.0, FLOOR - r * 0.5, -960.0), r, G::Grass, [0x5f8a52, 0x6f9a5c][i % 2]); }
            for i in 0..5 { s.cloud(v(-260.0 + i as f32 * 190.0, 320.0 + (i % 2) as f32 * 60.0, -800.0), 56.0); }
        }
        Place::FrontYard => {
            s.grass(x0 - 600.0, x1 + 700.0, G::Grass, 0x6fae46);
            // The house, its door and steps, and the path that goes there.
            s.house(-150.0, 230.0, -190.0, (G::Wood, 0xe6dcc0), 0x5a6474);
            s.span([4.0, FLOOR, -190.0], [76.0, FLOOR + 12.0, -152.0], G::Stone, 0xb0aaa0);
            s.span([12.0, FLOOR, -152.0], [68.0, FLOOR + 6.0, -138.0], G::Stone, 0xb8b2a8);
            s.span([18.0, FLOOR + 12.0, -191.0], [62.0, FLOOR + 110.0, -187.0], G::Wood, 0x2f6a5c);
            s.span([24.0, FLOOR + 72.0, -188.0], [56.0, FLOOR + 102.0, -186.0], G::Glass, 0xffe4a8).glow = 1.2;
            s.ball(v(56.0, FLOOR + 58.0, -185.0), 2.4, G::Metal, BRASS);
            for x in [6.0, 74.0] { s.can(v(x, FLOOR + 12.0, -156.0), 3.0, 116.0, G::Wood, WHITE); }
            s.span([-4.0, FLOOR + 128.0, -192.0], [84.0, FLOOR + 134.0, -148.0], G::Wood, 0x5a6474);
            for i in 0..6 { let zz = -132.0 + i as f32 * 18.0; s.span([20.0 + (i % 2) as f32 * 3.0, FLOOR, zz], [60.0, FLOOR + 0.8, zz + 14.5], G::Stone, [0xb4a898, 0xa89c8c][i % 2]); }
            // Flower beds under the windows.
            for x in [-120.0, 100.0] {
                s.span([x, FLOOR, -186.0], [x + 88.0, FLOOR + 5.0, -166.0], G::Dirt, 0x5a4030);
                for i in 0..11 { let (q, c) = (v(x + 5.0 + i as f32 * 7.8, FLOOR + 5.0, -176.0 + (i % 3) as f32 * 5.0 - 5.0), [RED, YELLOW, PINK, PURPLE, 0xffffff][i % 5]); s.stick(q, q + Vec3::Y * 13.0, 0.5, G::Grass, LEAF); for k in 0..6 { let t = k as f32 * PI / 3.0; s.ball(q + v(t.cos() * 2.6, 13.6, t.sin() * 2.6), 1.8, G::Paper, c); } s.ball(q + Vec3::Y * 14.4, 1.7, G::Paper, 0xf6d860); }
            }
            // A white fence with a letter box, and the car in the drive.
            s.fence(x0 - 60.0, x1 + 140.0, 118.0, 46.0, 0xf2f0ea);
            s.span([x1 + 6.0, FLOOR, -190.0], [x1 + 110.0, FLOOR + 1.0, 140.0], G::Concrete, 0x9a9a9c);
            s.car(v(x1 + 58.0, FLOOR + 1.0, -90.0), 2.2, BLUE);
            let m = v(-64.0, FLOOR, 72.0);
            s.can(m, 1.8, 40.0, G::Wood, WHITE);
            s.put(Prim::Block(v(22.0, 9.0, 11.0)), m + Vec3::Y * 44.0, G::Metal, RED);
            s.stick(m + v(-11.0, 48.5, 0.0), m + v(11.0, 48.5, 0.0), 5.5, G::Metal, RED);
            s.span([m.x + 5.0, m.y + 46.0, m.z + 5.6], [m.x + 6.0, m.y + 62.0, m.z + 6.4], G::Metal, YELLOW);
            // A gnome, a flamingo, a sprinkler, the hose, a ball and a skateboard.
            let q = v(-20.0, FLOOR, -40.0);
            s.loose(|s| { s.can(q, 5.4, 9.0, G::Plaster, BLUE); s.ball(q + Vec3::Y * 9.0, 5.4, G::Plaster, BLUE); s.ball(q + Vec3::Y * 15.0, 4.0, G::Plaster, 0xf0c8a0); s.cone(q + v(0.0, 7.0, 3.0), 3.6, 8.0, G::Plaster, WHITE).rot = Quat::from_rotation_z(-FRAC_PI_2); s.cone(q + Vec3::Y * 17.0, 4.4, 12.0, G::Plaster, RED); s.ball(q + v(0.0, 14.6, 4.0), 1.0, G::Plaster, 0xe8a888); });
            let f = v(88.0, FLOOR, -52.0);
            for e in [-1.5, 1.5] { s.stick(f + v(0.0, 0.0, e), f + v(0.0, 24.0, e), 0.4, G::Metal, STEEL); }
            s.put(Prim::Ball(8.0), f + Vec3::Y * 29.0, G::Plastic, PINK);
            s.cone(f + v(-6.0, 30.0, 0.0), 5.0, 12.0, G::Plastic, PINK).rot = Quat::from_rotation_z(2.7);
            for i in 0..8 { let p = |i: usize| { let t = i as f32 / 8.0; f + v(7.0 + (t * PI).sin() * 6.0, 31.0 + t * 24.0, 0.0) }; s.stick(p(i), p(i + 1), 1.4, G::Plastic, PINK); }
            s.ball(f + v(7.5, 56.0, 0.0), 2.8, G::Plastic, PINK);
            s.cone(f + v(9.5, 56.0, 0.0), 1.3, 5.0, G::Plastic, DARK).rot = Quat::from_rotation_z(-0.7);
            let w = v(52.0, FLOOR, -42.0);
            s.stick(w + v(-9.0, 1.0, 0.0), w + v(9.0, 1.0, 0.0), 1.2, G::Plastic, YELLOW);
            s.can(w, 1.2, 9.0, G::Metal, STEEL);
            for i in 0..16 { let t = i as f32 * PI / 8.0; for k in 1..5 { let d = k as f32 * 4.5; let b = s.ball(w + v(t.cos() * d, 9.0 + d * 0.9 - d * d * 0.05, t.sin() * d * 0.8), 0.5, G::Glass, 0xd8f0ff); (b.solid, b.glow) = (false, 0.3); } }
            for i in 0..22 { let p = |i: usize| { let t = i as f32 * 0.5; v(8.0 + t.cos() * (20.0 - i as f32 * 0.5), FLOOR + 1.0 + i as f32 * 0.12, 52.0 + t.sin() * (17.0 - i as f32 * 0.4)) }; s.stick(p(i), p(i + 1), 1.0, G::Rubber, 0x3f9a50); }
            s.loose(|s| { let c = v(70.0, FLOOR + 12.0, 46.0); s.ball(c, 12.0, G::Rubber, ORANGE); for t in [0.0, FRAC_PI_2] { s.put(Prim::Disc(12.1, 0.7), c, G::Rubber, DARK).rot = Quat::from_rotation_y(t); } });
            s.loose(|s| { let c = v(110.0, FLOOR + 5.0, 50.0); s.put(Prim::Block(v(50.0, 1.4, 13.0)), c, G::Wood, TEAL); for (x, e) in [(-17.0, -5.0), (17.0, -5.0), (-17.0, 5.0), (17.0, 5.0)] { s.put(Prim::Disc(2.6, 2.2), c + v(x, -2.3, e), G::Plastic, YELLOW).rot = Quat::from_rotation_y(FRAC_PI_2); } });
            s.tree(v(-96.0, FLOOR, -80.0), 200.0, &[LEAF, 0x5f9a44, 0x76ac50]);
            s.tree(v(x1 + 170.0, FLOOR, -150.0), 230.0, &[0xb8803a, 0xc99a34, 0xa85a34]);
            s.tufts(44, x0, x1 + 30.0, &[0xffffff, YELLOW, PINK]);
            for i in 0..8 { let c = s.pick(&[LEAF, 0x3e7a3a]); s.bush(v(x0 - 40.0, FLOOR, -150.0 + i as f32 * 34.0), 16.0, c); }
            // Over the road.
            s.span([x0 - 700.0, FLOOR, 180.0], [x1 + 800.0, FLOOR + 0.6, 330.0], G::Concrete, 0x55585e);
            s.house(-330.0, -190.0, -260.0, (G::Brick, 0xb8705a), 0x4a3a38);
            s.horizon(x1 + 190.0, &[LEAF, 0x5f9a44, 0x76ac50], 0x86b860);
            for i in 0..4 { s.cloud(v(-160.0 + i as f32 * 170.0, 330.0 + (i % 2) as f32 * 50.0, -640.0), 52.0); }
        }
        Place::Floor => {
            s.room(x0 - 30.0, x1 + 30.0, -128.0, 150.0, (G::Wood, 0xb07c4c), (G::Plaster, 0x9cb4a4), CREAM);
            s.window(-10.0, 0.0, -128.0, 64.0, 86.0, 0xffeccc, 3.0);
            s.curtains(-10.0, 0.0, -128.0, 64.0, 90.0, 0xd8803c);
            s.sofa(116.0, -92.0, 130.0, 0x3f6f78, ORANGE);
            s.picture(96.0, 46.0, -128.0, 40.0, 30.0, WALNUT);
            s.picture(146.0, 50.0, -128.0, 28.0, 34.0, BRASS);
            s.shelves(-104.0, -54.0, -128.0, 78.0, 6, OAK);
            // Woven into the floor, so that it does not lift what comes down on it.
            s.span([-60.0, FLOOR - 1.0, -70.0], [130.0, FLOOR + 0.06, 84.0], G::Carpet, 0xe0c890);
            s.span([-55.0, FLOOR - 1.0, -65.0], [125.0, FLOOR + 0.12, 79.0], G::Carpet, 0x5a7f9e);
            // From down here the furniture is mostly legs.
            s.table([-20.0, 40.0], [70.0, 92.0], FLOOR + 38.0, G::Wood, WALNUT);
            s.mug(v(4.0, FLOOR + 38.0, 60.0), RED);
            s.stack(v(40.0, FLOOR + 38.0, 66.0), 3);
            s.chair(98.0, 58.0, 2.5, OAK, G::Wood);
            s.palm(v(38.0, FLOOR, -112.0), 92.0);
            s.pendant(v(40.0, 92.0, -20.0), 150.0, BRASS, 0xffd8a0);
            // The dog, asleep with one ear up.
            let d = v(-44.0, FLOOR + 1.0, -44.0);
            for (x, r) in [(-9.0, 9.5), (0.0, 10.0), (9.0, 9.0)] { s.ball(d + v(x, r * 0.85, 0.0), r, G::Fabric, 0xb07840); }
            s.ball(d + v(20.0, 8.0, 5.0), 7.0, G::Fabric, 0xb88450);
            s.ball(d + v(27.0, 5.6, 7.0), 4.2, G::Fabric, 0xe8d0a8);
            s.ball(d + v(31.0, 6.6, 7.6), 1.5, G::Rubber, DARK);
            for (e, y) in [(-4.0, 13.0), (9.0, 15.0)] { s.put(Prim::Block(v(5.0, 7.0, 2.0)), d + v(18.0, y, 2.0 + e * 0.8), G::Fabric, 0x7a4c28).rot = Quat::from_rotation_z(0.4); }
            for (x, e) in [(14.0, 12.0), (-10.0, 13.0)] { s.stick(d + v(x, 2.6, 4.0), d + v(x + 12.0, 2.6, e), 2.6, G::Fabric, 0xb07840); }
            for i in 0..5 { let p = |i: usize| d + v(-17.0 - i as f32 * 3.4, 4.0 + (i as f32 * 0.8).sin() * 2.0, -4.0 + i as f32 * 2.0); s.stick(p(i), p(i + 1), 1.8, G::Fabric, 0xb07840); }
            // Toys: big blocks, a railway in a ring, marbles, a drum, a shape tower, slippers.
            s.blocks(v(20.0, FLOOR + 1.0, -56.0), 10, 8.0);
            s.blocks(v(84.0, FLOOR + 1.0, 34.0), 7, 7.0);
            let r = v(66.0, FLOOR + 1.0, -48.0);
            for i in 0..36 { let t = i as f32 * PI / 18.0; let c = r + v(t.cos() * 26.0, 0.5, t.sin() * 18.0); s.put(Prim::Block(v(8.0, 1.0, 2.0)), c, G::Wood, 0x7a5232).rot = Quat::from_rotation_y(-t); }
            for k in [23.6, 28.4] { for i in 0..36 { let p = |i: usize| { let t = i as f32 * PI / 18.0; r + v(t.cos() * k, 1.5, t.sin() * (k - 8.0)) }; s.stick(p(i), p(i + 1), 0.5, G::Metal, STEEL); } }
            let l = r + v(0.0, 2.0, 18.0);
            s.loose(|s| { s.put(Prim::Block(v(17.0, 5.0, 7.0)), l + Vec3::Y * 4.0, G::Metal, RED); s.stick(l + v(-2.0, 9.0, 0.0), l + v(8.0, 9.0, 0.0), 3.2, G::Metal, GREEN); s.put(Prim::Block(v(6.0, 9.0, 7.4)), l + v(-5.5, 10.0, 0.0), G::Metal, RED); s.put(Prim::Block(v(8.0, 1.2, 9.0)), l + v(-5.5, 15.0, 0.0), G::Metal, YELLOW); s.can(l + v(6.0, 11.0, 0.0), 1.3, 5.0, G::Metal, DARK); for x in [-5.0, 1.0, 6.0] { for e in [-3.8, 3.8] { s.put(Prim::Disc(2.2, 1.0), l + v(x, 1.6, e), G::Metal, DARK).rot = Quat::from_rotation_y(FRAC_PI_2); } } });
            for i in 0..14 { let (x, zz, k) = (s.between(-40.0, 110.0), if i % 2 == 0 { s.between(20.0, 38.0) } else { s.between(-70.0, -24.0) }, s.between(1.3, 2.6)); let c = s.pick(&BRIGHTS); s.loose(|s| { s.ball(v(x, FLOOR + 1.0 + k, zz), k, G::Glass, c); }); }
            for (i, w) in [12.0, 10.0, 8.0, 6.0, 4.0].into_iter().enumerate() { s.can(v(-74.0, FLOOR + 1.0 + i as f32 * 4.2, 28.0), w, 4.0, G::Plastic, BRIGHTS[i]); }
            for e in [0.0, 17.0] { let p = v(-86.0 + e, FLOOR, -20.0 - e * 0.4); s.put(Prim::Block(v(13.0, 2.4, 30.0)), p + Vec3::Y * 1.2, G::Fabric, 0x7a3a5a); s.ball(p + v(0.0, 3.0, 8.0), 7.2, G::Fabric, 0x9a4a72); }
            // A television with the game still on.
            s.cupboard([148.0, FLOOR, -60.0], [168.0, FLOOR + 26.0, 30.0], 1, WALNUT, BRASS);
            s.span([157.0, FLOOR + 30.0, -54.0], [160.0, FLOOR + 82.0, 24.0], G::Plastic, DARK);
            s.span([156.4, FLOOR + 32.0, -52.0], [157.2, FLOOR + 80.0, 22.0], G::Glass, 0x3f8ad0).glow = 1.4;
            for i in 0..5 { s.span([156.2, FLOOR + 32.0, -46.0 + i as f32 * 14.0], [157.0, FLOOR + 40.0 + (i * 7 % 4) as f32 * 7.0, -36.0 + i as f32 * 14.0], G::Glass, BRIGHTS[(i + 2) % 8]).glow = 1.4; }
            s.door(x1 - 10.0, -128.0, 0xe8dcc6);
        }
        Place::Moon => {
            s.span([x0 - 900.0, FLOOR - 4.0, -1100.0], [x1 + 1000.0, FLOOR, 700.0], G::Dirt, 0xa8a8b0);
            // Craters: a ring of rubble around a dark patch.
            for i in 0..9 {
                let (x, zz, r) = (s.between(x0, x1), if i % 3 == 0 { s.between(44.0, 90.0) } else { s.between(-190.0, -50.0) }, s.between(14.0, 26.0));
                s.can(v(x, FLOOR, zz), r * 0.9, 0.3, G::Dirt, 0x78787f);
                for k in 0..18 { let t = k as f32 / 18.0 * PI * 2.0; s.ball(v(x + t.cos() * r, FLOOR - r * 0.08, zz + t.sin() * r), r * 0.26, G::Dirt, 0xb4b4bc); }
            }
            for i in 0..16 { let (x, zz, r) = (s.between(x0, x1), if i % 3 == 0 { s.between(24.0, 70.0) } else { s.between(-90.0, -28.0) }, s.between(2.5, 6.0)); s.loose(|s| { s.ball(v(x, FLOOR + r, zz), r, G::Stone, 0x8c8c94); }); }
            for i in 0..8 { let r = s.between(120.0, 220.0); s.ball(v(x0 - 200.0 + i as f32 * 130.0, FLOOR - r * 0.7, -640.0), r, G::Dirt, 0x94949c); }
            // Home, and a sky full of stars.
            s.ball(v(180.0, 300.0, -900.0), 74.0, G::Plastic, 0x3a78c8).glow = 0.7;
            for (dx, dy, r) in [(-20.0, 22.0, 60.0), (24.0, -14.0, 58.0), (-6.0, -40.0, 52.0)] { s.ball(v(180.0 + dx, 300.0 + dy, -884.0), r, G::Plastic, 0x4c9a58).glow = 0.6; }
            for _ in 0..140 { let p = v(s.between(x0 - 700.0, x1 + 700.0), s.between(60.0, 700.0), -1000.0); let r = s.between(0.8, 2.4); let b = s.ball(p, r, G::Paper, 0xffffff); (b.glow, b.solid) = (6.0, false); }
            // A lander, a flag, a dome with a plant inside, a dish.
            let l = v(12.0, FLOOR, -84.0);
            for k in 0..4 { let t = k as f32 * FRAC_PI_2 + 0.78; let foot = l + v(t.cos() * 30.0, 1.0, t.sin() * 30.0); s.stick(foot, l + v(t.cos() * 12.0, 30.0, t.sin() * 12.0), 1.4, G::Metal, BRASS); s.can(foot - Vec3::Y, 5.0, 1.4, G::Metal, BRASS); }
            s.can(l + Vec3::Y * 20.0, 18.0, 20.0, G::Metal, BRASS);
            s.can(l + Vec3::Y * 40.0, 14.0, 18.0, G::Metal, 0xd8dce2);
            s.ball(l + Vec3::Y * 60.0, 12.0, G::Metal, 0xd8dce2);
            s.can(l + v(0.0, 48.0, 12.0), 4.0, 5.0, G::Glass, 0xffe8a0).glow = 2.0;
            s.stick(v(56.0, FLOOR, -50.0), v(56.0, FLOOR + 46.0, -50.0), 0.7, G::Metal, WHITE);
            s.span([56.0, FLOOR + 30.0, -50.3], [80.0, FLOOR + 45.0, -49.7], G::Fabric, ORANGE);
            let d = v(118.0, FLOOR, -80.0);
            s.can(d, 30.0, 4.0, G::Metal, 0xd8dce2);
            s.ball(d + Vec3::Y * 2.0, 27.0, G::Plastic, 0x9ad8c8).glow = 0.4;
            for k in 0..6 { let t = k as f32 * PI / 6.0; for i in 0..8 { let p = |i: usize| { let a = i as f32 / 8.0 * PI; d + v(t.cos() * a.cos() * 27.4, 2.0 + a.sin() * 27.4, t.sin() * a.cos() * 27.4) }; s.stick(p(i), p(i + 1), 0.7, G::Metal, WHITE); } }
            let q = v(172.0, FLOOR, -64.0);
            s.stick(q, q + Vec3::Y * 34.0, 1.8, G::Metal, STEEL);
            s.put(Prim::Cone(18.0, 9.0), q + v(0.0, 42.0, 5.0), G::Metal, WHITE).rot = Quat::from_rotation_arc(Vec3::X, v(-0.3, -0.7, -0.5).normalize());
        }
        Place::Museum => {
            s.room(x0, x1, -118.0, 176.0, (G::Tile, 0x8a7a70), (G::Plaster, 0x4a3a4c), BRASS);
            // Columns.
            let mut x = x0 + 30.0;
            while x < x1 - 10.0 { s.span([x - 9.0, FLOOR, -112.0], [x + 9.0, FLOOR + 8.0, -94.0], G::Stone, 0xd8d2c4); s.can(v(x, FLOOR + 8.0, -103.0), 7.0, 150.0, G::Stone, 0xe4dfd2); s.span([x - 10.0, FLOOR + 158.0, -113.0], [x + 10.0, FLOOR + 166.0, -93.0], G::Stone, 0xd8d2c4); x += 74.0; }
            s.span([x0, FLOOR + 166.0, -118.0], [x1, FLOOR + 180.0, -92.0], G::Stone, 0xd8d2c4);
            // A long-necked dinosaur's bones, on a plinth.
            let d = v(56.0, FLOOR, -62.0);
            s.span([d.x - 66.0, FLOOR, d.z - 18.0], [d.x + 62.0, FLOOR + 10.0, d.z + 18.0], G::Stone, 0x3a3440);
            let bone = 0xeee2c4;
            let spine = |t: f32| d + v(-60.0 + t * 128.0, 52.0 + (t * PI).sin() * 14.0 + ((t - 0.66).max(0.0) * 3.0).powi(2) * 58.0 - ((0.3 - t).max(0.0) * 3.0).powi(2) * 34.0, 0.0);
            for i in 0..30 { let t = i as f32 / 29.0; let r = 1.4 + (t * PI).sin() * 2.4; s.ball(spine(t), r, G::Stone, bone); if i < 29 { s.stick(spine(t), spine(t + 1.0 / 29.0), r * 0.5, G::Stone, bone); } s.stick(spine(t), spine(t) + Vec3::Y * (2.0 + r * 1.6), 0.6, G::Stone, bone); }
            for i in 0..9 { let p = spine(0.32 + i as f32 * 0.035); for side in [-1.0, 1.0] { let q = |k: usize| { let f = k as f32 / 5.0; p + v(0.0, -(f * f) * 27.0, side * (f * PI * 0.92).sin() * 12.0) }; for k in 0..5 { s.stick(q(k), q(k + 1), 0.75, G::Stone, bone); } } }
            for (t, h) in [(0.3, 0.0), (0.62, 0.0)] { for side in [-1.0, 1.0] { let hip = spine(t) + v(0.0, -4.0, side * 7.0); let knee = v(hip.x + 5.0 * side + h, FLOOR + 33.0, hip.z + side * 3.0); let foot = v(hip.x - 2.0 * side, FLOOR + 11.0, knee.z); s.stick(hip, knee, 1.9, G::Stone, bone); s.stick(knee, foot, 1.5, G::Stone, bone); s.ball(knee, 2.6, G::Stone, bone); s.put(Prim::Block(v(9.0, 2.0, 6.0)), foot + v(2.0, 0.0, 0.0), G::Stone, bone); } }
            let head = spine(1.0);
            s.put(Prim::Block(v(15.0, 6.0, 7.0)), head + v(7.0, 1.0, 0.0), G::Stone, bone);
            s.put(Prim::Block(v(12.0, 2.0, 6.0)), head + v(7.0, -4.0, 0.0), G::Stone, bone).rot = Quat::from_rotation_z(-0.18);
            for e in [-3.6, 3.6] { s.ball(head + v(4.0, 2.0, e), 1.6, G::Stone, DARK); }
            s.lamps.push((d + v(0.0, 118.0, 26.0), 0xffe0b0, 1.6, 200.0));
            // Vases and gems under glass, a knight, paintings.
            for (i, x) in [-46.0, -14.0, 134.0, 164.0].into_iter().enumerate() {
                let p = v(x, FLOOR, -50.0);
                s.span([x - 11.0, FLOOR, -61.0], [x + 11.0, FLOOR + 34.0, -39.0], G::Stone, 0x3a3440);
                let q = p + Vec3::Y * 34.0;
                match i % 4 {
                    0 => { s.can(q, 3.0, 2.0, G::Plastic, BLUE); s.ball(q + Vec3::Y * 8.0, 6.6, G::Plastic, 0xe8e6e0); s.can(q + Vec3::Y * 13.0, 2.4, 6.0, G::Plastic, 0xe8e6e0); s.can(q + Vec3::Y * 18.0, 3.8, 1.2, G::Plastic, BLUE); s.can(q + Vec3::Y * 7.0, 6.8, 1.6, G::Plastic, BLUE); }
                    1 => { s.cone(q + Vec3::Y * 7.0, 5.0, 8.0, G::Glass, 0x60d8ff).glow = 1.2; s.put(Prim::Cone(5.0, 7.0), q + Vec3::Y * 7.0, G::Glass, 0x60d8ff).rot = Quat::from_rotation_z(-FRAC_PI_2); s.lamps.push((q + Vec3::Y * 20.0, 0x80e0ff, 0.5, 60.0)); }
                    2 => { s.can(q, 5.0, 1.4, G::Metal, BRASS); s.cone(q + Vec3::Y * 1.0, 1.4, 6.0, G::Metal, BRASS); s.can(q + Vec3::Y * 6.0, 6.0, 5.0, G::Metal, BRASS); for k in 0..6 { let t = k as f32 * PI / 3.0; s.cone(q + v(t.cos() * 5.4, 11.0, t.sin() * 5.4), 1.2, 4.6, G::Metal, BRASS); } }
                    _ => { s.can(q, 4.6, 10.0, G::Stone, 0xd8c49a); s.ball(q + Vec3::Y * 14.0, 5.2, G::Stone, 0xd8c49a); s.span([q.x - 6.6, q.y + 9.0, q.z - 4.0], [q.x + 6.6, q.y + 18.0, q.z - 1.0], G::Paper, BLUE); }
                }
                s.lamps.push((q + v(0.0, 40.0, 14.0), 0xffe4bc, 0.7, 80.0));
            }
            for (i, x) in [x0 + 68.0, 4.0, 96.0, 176.0].into_iter().enumerate() { if x < x1 - 40.0 { s.picture(x, 30.0, -118.0, 50.0, [40.0, 52.0, 44.0][i % 3], BRASS); s.lamps.push((v(x, 86.0, -96.0), 0xffdca8, 0.7, 90.0)); } }
            // Ropes on brass posts, and a tall moonlit window at the end.
            for i in 0..9 { let x = -48.0 + i as f32 * 28.0; let p = v(x, FLOOR, -30.0); s.can(p, 4.0, 1.4, G::Metal, BRASS); s.can(p, 0.9, 30.0, G::Metal, BRASS); s.ball(p + Vec3::Y * 31.0, 1.9, G::Metal, BRASS); if i < 8 { for k in 0..6 { let q = |k: usize| { let t = k as f32 / 6.0; p + v(t * 28.0, 27.0 - (t * PI).sin() * 7.0, 0.0) }; s.stick(q(k), q(k + 1), 0.9, G::Fabric, 0x9a2c38); } } }
            s.span([x1 - 0.6, 0.0, -70.0], [x1 + 0.2, 120.0, -20.0], G::Glass, 0x7a98e0).glow = 1.4;
            s.span([-70.0, FLOOR, 22.0], [x1 - 30.0, FLOOR + 0.8, 62.0], G::Carpet, 0x8a2a36);
        }
    }
    s
}

impl Set {
    /// Not on this stretch: something as a whole is there or is not.
    fn away(&self, x: f32) -> bool {
        self.fill.is_some_and(|(a, z)| x < a || x > z)
    }

    /// Trees and low hills past the far end, so that the lawn does not run on for ever.
    fn horizon(&mut self, x: f32, leaves: &[u32], hill: u32) {
        if self.fill.is_some() { return }
        for i in 0..6 {
            let r = self.between(230.0, 330.0);
            self.ball(vec3(x + 480.0, FLOOR - r * 0.68, -420.0 + i as f32 * 190.0), r, Ground::Grass, hill);
        }
        for i in 0..8 {
            let (dx, high) = (self.between(0.0, 160.0), self.between(130.0, 230.0));
            self.tree(vec3(x + dx, FLOOR, -200.0 + i as f32 * 62.0), high, leaves);
        }
        for i in 0..7 {
            let c = self.pick(leaves);
            self.bush(vec3(x - 24.0 + (i % 2) as f32 * 12.0, FLOOR, -120.0 + i as f32 * 38.0), 15.0, c);
        }
    }

    /// Moves everything to where the ground is here, and away from an arena, which is wider
    /// than the lane the room was furnished around.
    fn settle(&mut self, level: &Level) {
        let up = Vec3::Y * (ground(level.place) - FLOOR);
        let wide = level.blocks.iter().map(|b| b.at.z.abs() + if level.sport == Sport::Battle { b.size.z.max(b.size.x) } else { (b.rot * Vec3::X * b.size.x).z.abs() + (b.rot * Vec3::Z * b.size.z).z.abs() } * 0.5).fold(0.0, f32::max);
        let out = if level.ring > 0.0 || wide > 22.0 { (wide + if level.road.line.is_empty() { 5.0 } else { 13.0 } - CLEAR).max(0.0) } else { 0.0 };
        let aside = |z: f32| if z < 0.0 { -out } else { out };
        // Floors and walls get longer instead, so that no gap opens.
        let shift = |b: &mut Bit, by: f32| match &mut b.prim {
            Prim::Block(s) if b.rot == Quat::IDENTITY && s.z > 70.0 => s.z += out * 2.0,
            _ => b.at.z += by,
        };
        for b in self.bits.iter_mut().chain(&mut self.shell) { b.at += up; let by = aside(b.at.z); shift(b, by) }
        for l in &mut self.lamps { l.0 += up + Vec3::Z * aside(l.0.z) }
        for thing in &mut self.loose {
            let by = up + Vec3::Z * aside(middle(thing).z);
            for b in thing { b.at += by }
        }
    }

    /// Trestles under every long flat piece that has nothing below it.
    fn hold_up(&mut self, level: &Level) {
        let floor = ground(level.place);
        let kept = self.bits.len();
        for b in level.hung.iter().filter_map(|i| level.blocks.get(*i)) {
            let (half, top) = (b.size * 0.5 - 0.8, b.at.y + b.size.y * 0.5);
            for x in [-half.x, half.x] { for z in [-half.z, half.z] { self.stick(vec3(b.at.x + x, top, b.at.z + z), vec3(b.at.x + x, top + 70.0, b.at.z + z), 0.3, Ground::Metal, STEEL); } }
        }
        let flat: Vec<_> = level.blocks.iter().enumerate().filter(|(i, _)| !level.hung.contains(i)).map(|(_, b)| b).filter(|b| b.rot == Quat::IDENTITY && b.form == oz_brick::level::Form::Box && b.size.z > 20.0 && b.size.y < 10.0 && b.size.x > 5.0).collect();
        let (ground, colour) = if mood(level.place).indoors { (Ground::Wood, WALNUT) } else { (Ground::Wood, 0x8a6444) };
        for b in &flat {
            let (x0, x1, low) = (b.at.x - b.size.x * 0.5, b.at.x + b.size.x * 0.5, b.at.y - b.size.y * 0.5);
            let n = (b.size.x / 30.0).ceil().max(1.0) as usize;
            for i in 0..=n {
                let x = x0 + 1.6 + (x1 - x0 - 3.2) * i as f32 / n as f32;
                let under = level.blocks.iter().any(|o| {
                    let (lo, hi) = (o.at - o.size * 0.5, o.at + o.size * 0.5);
                    o.rot == Quat::IDENTITY && (x - o.at.x).abs() < o.size.x * 0.5 + 3.5 && lo.y < low - 0.2 && hi.y <= low + 0.3
                });
                if under || low < floor + 8.0 { continue }
                for z in [-10.5, 10.5] {
                    self.span([x - 1.3, floor, z - 1.3], [x + 1.3, low, z + 1.3], ground, colour);
                }
                self.span([x - 1.0, low - 2.6, -12.0], [x + 1.0, low, 12.0], ground, colour);
                self.stick(vec3(x, floor + 6.0, -10.5), vec3(x, low - 4.0, 10.5), 0.8, ground, colour);
            }
        }
        for (at, away) in fans(level) {
            // A ring on a pole, with a cage; the blades are drawn by the scene.
            let turn = Quat::from_rotation_arc(Vec3::X, away);
            self.put(Prim::Tyre(FAN, 1.6, 0), at, Ground::Metal, 0xdfe5ea).rot = turn;
            self.put(Prim::Disc(1.0, 2.2), at - away * 0.4, Ground::Metal, DARK).rot = turn;
            for k in 0..4 { self.put(Prim::Block(vec3(0.2, FAN * 2.0, 0.2)), at - away * 0.9, Ground::Metal, STEEL).rot = turn * Quat::from_rotation_x(k as f32 * FRAC_PI_4); }
            self.stick(vec3(at.x, floor, at.z), at - Vec3::Y * FAN, 0.8, Ground::Metal, DARK);
            self.can(vec3(at.x, floor, at.z), 5.0, 1.2, Ground::Metal, DARK);
        }
        self.supports = self.bits.split_off(kept);
    }

    fn car(&mut self, at: Vec3, s: f32, colour: u32) {
        if self.away(at.x) { return }
        let v = |x: f32, y: f32, z: f32| at + vec3(x, y, z) * s;
        self.put(Prim::Block(vec3(112.0, 20.0, 48.0) * s), v(0.0, 24.0, 0.0), Ground::Metal, colour);
        self.put(Prim::Block(vec3(116.0, 7.0, 46.0) * s), v(0.0, 13.0, 0.0), Ground::Metal, DARK);
        self.put(Prim::Block(vec3(56.0, 18.0, 42.0) * s), v(-6.0, 42.0, 0.0), Ground::Metal, colour);
        self.put(Prim::Block(vec3(50.0, 12.0, 42.6) * s), v(-6.0, 42.0, 0.0), Ground::Glass, 0x30404e);
        self.put(Prim::Block(vec3(56.6, 11.0, 36.0) * s), v(-6.0, 42.0, 0.0), Ground::Glass, 0x30404e);
        self.put(Prim::Block(vec3(3.0, 18.0, 43.0) * s), v(-8.0, 42.0, 0.0), Ground::Metal, colour);
        for x in [-34.0, 34.0] {
            for z in [-22.0, 22.0] {
                self.put(Prim::Tyre(12.0 * s, 8.0 * s, 0), v(x, 12.0, z), Ground::Rubber, 0x2a2c30).rot = Quat::from_rotation_y(FRAC_PI_2);
                self.put(Prim::Disc(7.4 * s, 8.4 * s), v(x, 12.0, z), Ground::Metal, STEEL).rot = Quat::from_rotation_y(FRAC_PI_2);
            }
        }
        for z in [-17.0, 17.0] {
            self.put(Prim::Disc(4.0 * s, 2.0 * s), v(-56.0, 26.0, z), Ground::Glass, 0xfff4d8).glow = 1.5;
            self.put(Prim::Block(vec3(2.0, 5.0, 8.0) * s), v(56.0, 27.0, z), Ground::Glass, 0xff4030).glow = 1.0;
        }
    }

    fn duck(&mut self, at: Vec3, s: f32) {
        self.ball(at, 6.0 * s, Ground::Rubber, 0xf8c830);
        self.ball(at + vec3(-3.5, 0.5, 0.0) * s, 5.0 * s, Ground::Rubber, 0xf8c830);
        self.ball(at + vec3(3.0, 7.5, 0.0) * s, 4.0 * s, Ground::Rubber, 0xf8c830);
        self.put(Prim::Cone(1.8 * s, 4.0 * s), at + vec3(6.2, 7.0, 0.0) * s, Ground::Rubber, 0xf08020);
        for z in [-1.8, 1.8] { self.ball(at + vec3(5.9, 8.8, z) * s, 0.7 * s, Ground::Plastic, 0x101010); }
    }

    fn globe(&mut self, at: Vec3) {
        self.loose(|s| {
            s.can(at, 6.0, 1.4, Ground::Wood, WALNUT);
            s.can(at, 0.9, 5.0, Ground::Metal, BRASS);
            let c = at + Vec3::Y * 14.0;
            s.ball(c, 9.0, Ground::Plastic, 0x3f86c0);
            for (i, r) in [4.4, 3.6, 5.0, 3.0, 4.0, 3.4].into_iter().enumerate() {
                let (a, b) = (i as f32 * 1.7, (i as f32 * 2.3).sin() * 0.8);
                s.ball(c + vec3(a.cos() * b.cos(), b.sin(), a.sin() * b.cos()) * (9.35 - r), r, Ground::Grass, if i % 2 == 0 { GREEN } else { 0xc8a860 });
            }
            for i in 0..10 {
                let p = |i: usize| { let t = -FRAC_PI_2 + i as f32 / 10.0 * PI; c + vec3(-t.cos() * 10.0, t.sin() * 10.0, 0.0) };
                s.stick(p(i), p(i + 1), 0.5, Ground::Metal, BRASS);
            }
        });
    }

    fn parasol(&mut self, at: Vec3, colour: u32) {
        self.stick(at, at + vec3(5.0, 88.0, 0.0), 1.2, Ground::Metal, WHITE);
        let top = at + vec3(5.0, 72.0, 0.0);
        for i in 0..12 {
            let a = i as f32 * PI / 6.0;
            let b = self.put(Prim::Block(vec3(44.0, 0.7, 20.0)), top + vec3(a.cos() * 20.0, 6.0, a.sin() * 20.0), Ground::Fabric, if i % 2 == 0 { colour } else { WHITE });
            b.rot = Quat::from_rotation_y(-a) * Quat::from_rotation_z(-0.42);
        }
        self.ball(at + vec3(5.0, 89.0, 0.0), 2.0, Ground::Plastic, colour);
    }

    fn coconut(&mut self, at: Vec3, high: f32) {
        if self.away(at.x) { return }
        let p = |i: usize| { let t = i as f32 / 9.0; at + vec3(t * t * high * 0.18, t * high, 0.0) };
        for i in 0..9 { self.stick(p(i), p(i + 1) + Vec3::Y * 1.5, high * (0.036 - i as f32 * 0.0018), Ground::Wood, if i % 2 == 0 { 0x9a7650 } else { 0x8a6844 }); }
        let top = p(9);
        for i in 0..9 {
            let a = i as f32 * PI * 2.0 / 9.0;
            let out = vec3(a.cos(), 0.0, a.sin());
            let c = self.pick(&[LEAF, 0x5f9a44, 0x74a848]);
            for (k, (d, y, t)) in [(0.13, 0.03, 0.25), (0.34, -0.03, -0.35), (0.51, -0.14, -0.85)].into_iter().enumerate() {
                let b = self.put(Prim::Block(vec3(high * 0.22, 0.6, high * (0.085 - k as f32 * 0.018))), top + out * high * d + Vec3::Y * high * y, Ground::Grass, c);
                b.rot = Quat::from_rotation_y(-a) * Quat::from_rotation_z(t);
            }
        }
        for i in 0..3 { let a = i as f32 * 2.1; self.ball(top + vec3(a.cos() * 5.0, -5.0, a.sin() * 5.0), 4.2, Ground::Wood, 0x6a4a30); }
    }

    fn digger(&mut self, at: Vec3) {
        let v = |x: f32, y: f32, z: f32| at + vec3(x, y, z);
        for z in [-16.0, 16.0] {
            self.put(Prim::Block(vec3(52.0, 14.0, 10.0)), v(0.0, 8.0, z), Ground::Rubber, 0x2c2e32);
            for x in [-24.0, 24.0] { self.put(Prim::Tyre(7.6, 10.0, 12), v(x, 8.0, z), Ground::Rubber, 0x2c2e32).rot = Quat::from_rotation_y(FRAC_PI_2); }
        }
        self.can(v(0.0, 14.0, 0.0), 13.0, 5.0, Ground::Metal, DARK);
        self.put(Prim::Block(vec3(48.0, 18.0, 34.0)), v(-6.0, 28.0, 0.0), Ground::Metal, YELLOW);
        self.put(Prim::Block(vec3(20.0, 22.0, 16.0)), v(8.0, 46.0, 8.0), Ground::Metal, YELLOW);
        self.put(Prim::Block(vec3(20.6, 14.0, 13.0)), v(8.0, 47.0, 8.0), Ground::Glass, 0x40586a);
        self.put(Prim::Block(vec3(16.0, 14.0, 16.6)), v(8.0, 47.0, 8.0), Ground::Glass, 0x40586a);
        let (a, b, c) = (v(16.0, 30.0, -6.0), v(46.0, 78.0, -6.0), v(76.0, 40.0, -6.0));
        for (p, q, w) in [(a, b, 6.0), (b, c, 4.6)] {
            let bit = self.put(Prim::Block(vec3(p.distance(q) + 6.0, w, 6.0)), (p + q) * 0.5, Ground::Metal, YELLOW);
            bit.rot = Quat::from_rotation_arc(Vec3::X, (q - p).normalize());
        }
        self.stick(v(20.0, 34.0, -6.0), v(38.0, 58.0, -6.0), 1.4, Ground::Metal, STEEL);
        self.put(Prim::Ramp(vec3(16.0, 14.0, 20.0)), c - Vec3::Y * 8.0, Ground::Metal, DARK).rot = Quat::from_rotation_y(PI);
        self.can(v(-22.0, 37.0, -10.0), 1.6, 14.0, Ground::Metal, DARK);
    }

    fn washing(&mut self, x0: f32, x1: f32, z: f32) {
        for x in [x0, x1] { self.can(vec3(x, FLOOR, z), 1.8, 108.0, Ground::Wood, PINE); }
        self.stick(vec3(x0, FLOOR + 104.0, z), vec3(x1, FLOOR + 104.0, z), 0.35, Ground::Fabric, WHITE);
        let mut x = x0 + 8.0;
        while x < x1 - 34.0 {
            let (w, h) = (self.between(20.0, 32.0), self.between(24.0, 46.0));
            let (c, sway) = (self.pick(&BRIGHTS), self.between(-0.12, 0.12));
            self.put(Prim::Block(vec3(w, h, 0.5)), vec3(x + w * 0.5, FLOOR + 104.0 - h * 0.5, z + sway * h * 0.5), Ground::Fabric, c).rot = Quat::from_rotation_x(-sway);
            for e in [2.0, w - 2.0] { self.span([x + e - 0.6, FLOOR + 101.0, z - 0.9], [x + e + 0.6, FLOOR + 106.0, z + 0.9], Ground::Wood, PINE); }
            x += w + self.between(3.0, 8.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reach(p: Prim) -> Vec3 {
        match p {
            Prim::Block(s) | Prim::Ramp(s) => s * 0.5,
            Prim::Disc(r, w) | Prim::Tyre(r, w, _) | Prim::Gear(r, w, _) | Prim::Pulley(r, w) => vec3(w * 0.5, r, r),
            Prim::Cone(r, l) => vec3(l, r, r),
            Prim::Ball(r) => Vec3::splat(r),
            _ => Vec3::splat(1.0),
        }
    }

    /// Scenery is no part of the course, so none of it may stand where the machines drive.
    #[test]
    fn nothing_stands_in_the_lane() {
        let mut bad = Vec::new();
        for (i, level) in oz_brick::levels::all().iter().chain(oz_brick::levels::arenas::all()).chain(oz_brick::levels::tracks::all()).chain(oz_brick::levels::fields::all()).chain(oz_brick::levels::puzzles::all()).enumerate() {
            let floor = ground(level.place);
            // An arena is as wide as its widest piece, a track as far as its floor goes.
            let edge = |way: Vec3| level.blocks.iter().map(|b| (b.at * way).element_sum().abs() + ((b.rot * Vec3::X * b.size.x * way).element_sum().abs() + (b.rot * Vec3::Z * b.size.z * way).element_sum().abs()) * 0.5).fold(0.0, f32::max);
            let wide = match level.sport { Sport::Cross => CLEAR, Sport::Battle => level.ring / 0.68 + 1.0, _ => edge(Vec3::Z) };
            let (near, end) = match level.sport { Sport::Cross => ends(level), Sport::Battle => (-wide, wide), _ => (-edge(Vec3::X), edge(Vec3::X)) };
            let set = around(level, i as u32);
            assert!(set.bits.len() + set.loose.len() > 80, "{} is bare: {}", level.name, set.bits.len());
            assert!(set.bits.len() < 1500 * rooms(level).len() && set.lamps.len() <= 16 * rooms(level).len(), "{} is too much: {} bits, {} lamps", level.name, set.bits.len(), set.lamps.len());
            let (a, z) = (near, end);
            for b in set.bits.iter().chain(set.loose.iter().flatten()) {
                assert!(b.at.is_finite() && b.rot.is_normalized() && reach(b.prim).min_element() > 0.0, "{}: {b:?}", level.name);
                // Long slanted things a stretch at a time: their box is mostly air.
                let half = reach(b.prim);
                let long = if half.x > 12.0 { 8 } else { 1 };
                let clear = (0..long).all(|k| {
                    let part = half.x / long as f32;
                    let at = b.at + b.rot * Vec3::X * (part * (2 * k + 1 - long) as f32);
                    let half = bevy::math::Mat3::from_quat(b.rot).abs() * vec3(part, half.y, half.z);
                    let (lo, hi) = (at - half, at + half);
                    hi.z < -wide || lo.z > wide || hi.x < a - 4.0 || lo.x > z + 4.0 || lo.y > 60.0 || hi.y < floor + 3.0
                });
                if !clear { bad.push(format!("{}: {:?} at {} is in the way", level.name, b.prim, b.at)) }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    #[test]
    fn a_set_is_the_same_every_time() {
        for (i, l) in oz_brick::levels::all().iter().enumerate().step_by(5) {
            assert_eq!(format!("{:?}", around(l, i as u32)), format!("{:?}", around(l, i as u32)));
        }
    }

    fn solid(n: usize) -> Sim {
        let level = oz_brick::levels::number(n);
        let mut sim = Sim::new(level.clone());
        around(level, n as u32).solidify(&mut sim);
        sim
    }

    /// Pushed off the course anywhere, to either side, a machine lands on something and stays
    /// out of the furniture, and nothing ends up under the floor.
    #[test]
    fn what_falls_lands_in_the_room() {
        let bad: Vec<String> = std::thread::scope(|t| {
            let all: Vec<_> = (0..4).map(|k| t.spawn(move || {
                let mut bad = Vec::new();
                for n in (1..=oz_brick::levels::all().len()).skip(k).step_by(4) {
                    let (a, z) = ends(oz_brick::levels::number(n));
                    let floor = ground(oz_brick::levels::number(n).place);
                    let mut sim = solid(n);
                    sim.set_bump(false);
                    let build = oz_brick::proven::all()[0].1.build(1);
                    let mut from = Vec::new();
                    for i in 0..5 { for side in [-24.0, 0.0, 24.0] { from.push(vec3(a + 8.0 + (z - a - 16.0) * i as f32 / 4.0, 6.0, side)) } }
                    for at in &from {
                        let m = sim.add_machine(build.clone(), 0.0);
                        let by = *at - sim.level.start;
                        sim.teleport(m, by);
                    }
                    for _ in 0..60 * 5 {
                        sim.step();
                        for m in 0..sim.machines.len() {
                            for p in &build.parts {
                                let at = sim.point_on(m, p.id, 0, Vec3::ZERO);
                                if !at.is_finite() || at.y < floor { bad.push(format!("level {n}: {} went through to {at}", from[m])); break }
                            }
                        }
                        if !bad.is_empty() { return bad }
                    }
                    if let Some(p) = sim.prop_poses().skip(sim.level.props.len()).find(|p| !p.at.is_finite() || p.at.y < floor - 2.0) { bad.push(format!("level {n}: a loose thing fell through at {}", p.at)) }
                }
                bad
            })).collect();
            all.into_iter().flat_map(|h| h.join().unwrap()).collect()
        });
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// Nothing moves until it is touched, and then it does.
    #[test]
    fn loose_things_wait_and_then_give_way() {
        let mut sim = solid(1);
        let own = sim.level.props.len();
        let was: Vec<_> = sim.prop_poses().collect();
        assert!(was.len() - own > 15);
        sim.run(1.0);
        assert!((own..was.len()).all(|i| !sim.prop_moved(i)));
        let m = sim.add_machine(oz_brick::proven::all()[0].1.build(1), 0.0);
        // Over the toy blocks on the carpet.
        let by = vec3(42.0, -20.0, 46.0) - sim.level.start;
        sim.teleport(m, by);
        sim.run(3.0);
        let moved = sim.prop_poses().zip(&was).skip(own).filter(|(a, b)| a.at.distance(b.at) > 0.5).count();
        assert!(moved > 0 && moved < 15, "{moved} moved");
    }

    #[test]
    fn puzzles_can_be_solved_in_the_room() {
        use oz_brick::levels::puzzles;
        let mut lost = Vec::new();
        for a in puzzles::answers() {
            let mut sim = solid(puzzles::FIRST + a.puzzle);
            let m = sim.add_machine((a.build)(), 0.0);
            for i in 0..60 * 60 {
                if sim.machines[m].finished.is_some() || sim.machines[m].fell { break }
                sim.machines[m].pad = if i < 20 { Default::default() } else { (a.drive)(&sim, m) };
                sim.step();
            }
            if sim.machines[m].finished.is_none() { lost.push(format!("{}: {} at {:.0?}", sim.level.name, a.name, sim.receiver_at(m))) }
        }
        assert!(lost.is_empty(), "{lost:#?}");
    }

    /// A solid room changes nothing for a machine that stays on the course.
    #[test]
    fn winners_still_win_in_the_room() {
        let results: Vec<(u8, Option<String>)> = std::thread::scope(|t| {
            let all: Vec<_> = (0..4).map(|k| t.spawn(move || {
                let mut results = Vec::new();
                for (n, d, style) in oz_brick::proven::all().into_iter().skip(k).step_by(4) {
                    let mut sim = solid(n as usize);
                    let long = n as usize > oz_brick::levels::STORY;
                    let m = sim.add_machine(d.build(n), 0.0);
                    let (mut reach, mut since) = (f32::MIN, 0);
                    for i in 0..(60.0 * (45.0 + if long { sim.level.length() * 0.25 } else { 0.0 })) as usize {
                        if sim.machines[m].finished.is_some() || sim.machines[m].fell || sim.machines[m].rescues > oz_brick::designs::LAPSES { break }
                        // Stuck on a journey: anybody would press the button that puts it back.
                        let x = sim.receiver_at(m).map_or(0.0, |p| p.x);
                        if x > reach + 0.5 { (reach, since) = (x, i) }
                        if long && i - since > 60 * 12 { sim.rescue(m); (reach, since) = (f32::MIN, i) }
                        sim.machines[m].pad = if i < 20 { Default::default() } else { d.pad(style, &sim, m) };
                        sim.step();
                    }
                    results.push((n, sim.machines[m].finished.is_none().then(|| format!("level {n}: {} gave up at {:.0?} after {:.0} s", d.name(), sim.receiver_at(m), sim.time))));
                }
                results
            })).collect();
            all.into_iter().flat_map(|h| h.join().unwrap()).collect()
        });
        // A journey is long enough for luck: there it has to be two machines, as promised.
        let lost: Vec<&str> = results.iter().filter(|(n, _)| (*n as usize) <= oz_brick::levels::STORY || results.iter().filter(|r| r.0 == *n && r.1.is_none()).count() < 2).filter_map(|r| r.1.as_deref()).collect();
        assert!(lost.is_empty(), "{}", lost.join("\n"));
    }
}
