//! The log cabin in the mountains, where everybody begins: one warm room with a stove and a kitchen, a
//! place to sleep, a workroom with the computer and the racks, and a porch towards the lake. It is planned
//! from its own north-west corner, and moved to where it stands (`Site::origin`) when it is done.

use super::{yard::Yard, *};
use oz_core::noise::fbm;

const LOGS: u32 = 0xc4935a;
const LOG_ENDS: u32 = 0xd6b27c;
const PLANKS: u32 = 0xa9794a;
const SHINGLES: u32 = 0x5b4a3b;
const IRON: u32 = 0x2d2f30;
const HEARTH: u32 = 0x8b867c;
const PLAID: u32 = 0x8c3b30;
const EMBERS: Vec3 = Vec3::new(1.0, 0.5, 0.22);
/// How high a log is. Doors and windows end where one does.
const LOG: f32 = HIGH / 12.0;
/// How wide and deep it is without the porch.
const WIDE: f32 = 9.0;
const DEEP: f32 = 6.0;
/// Where one steps down from the porch, and how far south that reaches.
const STEPS: [f32; 2] = [2.75, 4.05];
const PORCH: f32 = 8.5;
/// The lake: its middle, and how far it reaches.
const LAKE: Vec2 = Vec2::new(5.5, 38.0);
const LAKE_WIDE: f32 = 15.5;

impl House {
    /// The whole of it, from its own corner.
    pub(super) fn cabin() -> Self {
        let mut h = Self { roofing: Roofing { tiles: SHINGLES, ridge: 0x4c3d31, gable: (Look::Boards, LOGS), trim: 0x6b4c33 }, logs: true, ..Self::empty() };
        h.cabin_shell();
        h.warm_room();
        h.nook();
        h.workroom();
        h.cabin_porch();
        h.lamps(Site::Cabin);
        h.meadow();
        h.gable([v(-HALF - GABLE, HIGH + 2.4, DEEP * 0.5), v(WIDE + HALF + GABLE, HIGH + 2.4, DEEP * 0.5)], [v(4.5, HIGH + 0.2, -HALF), v(4.5, HIGH + 0.2, DEEP + HALF)], [0.5, 0.6], [true, true]);
        // The chimney of the stove, of stones from the lake.
        let stone = h.roof.entry(Look::Stone).or_default();
        let mut dice = Dice::new(31);
        for i in 0..11 {
            let y = HIGH + 0.3 + i as f32 * 0.22;
            let out = dice.roll() * 0.03;
            stone.block(v(0.16 - out, y, 0.24 - out), v(0.86 + out, y + 0.21, 0.92 + out), hex(HEARTH) * (0.8 + dice.roll() * 0.3), 0.02, false);
        }
        stone.block(v(0.08, HIGH + 2.72, 0.16), v(0.94, HIGH + 2.8, 1.0), hex(0x6f6b64), 0.012, false);
        h
    }

    /// Logs lying on one another, seen from both sides of a wall. Between them it is dark.
    pub(super) fn log_wall(&mut self, runs: Runs, at: f32, along: [f32; 2], up: [f32; 2]) {
        /// Steps around the half of a log that is seen, and how far it bulges.
        const ROUND: usize = 6;
        const BULGE: f32 = 0.042;
        const PATCH: f32 = 0.45;
        let ([a, b], [low, high]) = (along, up);
        let place = |t: f32, y: f32, off: f32| match runs {
            Runs::East => v(t, y, at + off),
            Runs::South => v(at + off, y, t),
        };
        let (way, across) = match runs { Runs::East => (Vec3::X, Vec3::Z), Runs::South => (Vec3::Z, Vec3::X) };
        let core = HALF - BULGE;
        let s = self.of(Look::Wood);
        let (lo, hi) = (place(a, low, -core), place(b, high, core));
        s.block(lo.min(hi), lo.max(hi), hex(LOGS) * 0.55, 0.0, false);
        let pieces = ((b - a) / PATCH).ceil().max(1.0) as usize;
        for k in (low / LOG).round() as usize..(high / LOG).round() as usize {
            let y = (k as f32 + 0.5) * LOG;
            // Each log a little otherwise, all along the wall it is in.
            let shade = 0.88 + ((k as f32 * 12.9 + at * 7.3).sin() * 43.7).rem_euclid(1.0) * 0.24;
            for side in [-1.0, 1.0] {
                let first = s.pos.len() as u32;
                for j in 0..=ROUND {
                    let (sin, cos) = ((j as f32 / ROUND as f32 * 2.0 - 1.0) * 1.4).sin_cos();
                    let dark = if j == 0 || j == ROUND { 0.42 } else { 1.0 };
                    for i in 0..=pieces {
                        let t = a + (b - a) * i as f32 / pieces as f32;
                        s.point(place(t, y + sin * LOG * 0.5 / 0.985, side * (core + cos * BULGE)), across * (side * (0.45 + cos)) + Vec3::Y * sin, Vec2::new(t + k as f32 * 0.7, y + sin * 0.13), way, hex(LOGS) * shade * dark);
                    }
                }
                let row = pieces as u32 + 1;
                for j in 0..ROUND as u32 {
                    for i in 0..pieces as u32 {
                        let c = first + j * row + i;
                        s.quad(c, c + 1, c + row + 1, c + row);
                    }
                }
            }
        }
        self.solid(lo.min(hi) - across * BULGE, hi.max(lo) + across * BULGE, LOGS, Is::Solid);
    }

    /// The ends of the logs, which stick out past one another at a corner.
    fn log_ends(&mut self, at: Vec2) {
        const OUT: f32 = 0.24;
        let west = if at.x < 1.0 { -1.0 } else { 1.0 };
        let north = if at.y < 1.0 { -1.0 } else { 1.0 };
        let s = self.of(Look::Wood);
        for k in 0..12 {
            let y = (k as f32 + 0.5) * LOG;
            for way in [v(west, 0.0, 0.0), v(0.0, 0.0, north)] {
                // From within the corner, so that no gap is left there.
                s.stand = Stand::along(v(at.x, y, at.y), way);
                s.lathe(Vec3::ZERO, &[(LOG * 0.48, 0.0), (LOG * 0.48, HALF + OUT)], hex(LOGS) * 0.92, 12);
                s.lathe(Vec3::Y * (HALF + OUT), &[(LOG * 0.48, 0.0), (0.0, 0.004)], hex(LOG_ENDS), 12);
            }
        }
        s.stand = Stand::HERE;
        let (from, to) = (v(at.x, 0.0, at.y), v(at.x + west * (HALF + OUT), HIGH, at.y + north * (HALF + OUT)));
        self.solid(from.min(to), from.max(to), LOGS, Is::Slight);
    }

    fn cabin_shell(&mut self) {
        let top = LOG * 10.0;
        let opening = |a: f32, b: f32| Hole { high: top, ..door(a, b) };
        self.wall(Runs::East, 0.0, -HALF, WIDE + HALF, &[window(2.55, 3.85, LOG * 5.0, top, 1.0), window(6.2, 7.8, LOG * 4.0, top, 1.0)]);
        self.wall(Runs::East, DEEP, -HALF, WIDE + HALF, &[window(0.4, 2.5, LOG * 4.0, top, -1.0), Hole { outside: true, ..opening(2.9, 3.9) }, window(7.5, 8.4, LOG * 4.0, top, -1.0)]);
        self.wall(Runs::South, 0.0, HALF, DEEP - HALF, &[window(2.3, 4.6, LOG * 3.0, top, 1.0)]);
        self.wall(Runs::South, WIDE, HALF, DEEP - HALF, &[window(0.9, 2.2, LOG * 4.0, top, -1.0), window(3.9, 5.3, LOG * 7.0, top, -1.0)]);
        self.wall(Runs::South, 5.0, HALF, DEEP - HALF, &[opening(1.9, 2.8), opening(4.0, 4.9)]);
        self.wall(Runs::East, 3.0, 5.0 + HALF, WIDE - HALF, &[]);
        for at in [Vec2::ZERO, Vec2::new(WIDE, 0.0), Vec2::new(0.0, DEEP), Vec2::new(WIDE, DEEP)] {
            self.log_ends(at);
        }
        self.slab(v(0.0, -0.12, 0.0), v(WIDE, 0.0, DEEP), PLANKS, Look::Boards);
        self.slab(v(-HALF, HIGH, -HALF), v(WIDE + HALF, HIGH + 0.2, DEEP + HALF), 0xd2ad78, Look::Boards);
        // Beams under the ceiling, all the way across.
        for (x, from, to) in [(1.5, HALF, DEEP - HALF), (3.2, HALF, DEEP - HALF), (7.0, HALF, 2.9), (7.0, 3.1, DEEP - HALF)] {
            let beam: Vec<Vec3> = (0..=12).map(|i| v(x, HIGH - 0.05, from + (to - from) * i as f32 / 12.0)).collect();
            self.of(Look::Wood).tube(&beam, 14, None, |_| 0.095, |_| hex(LOGS) * 0.8);
        }
    }

    /// The stove in its corner, the kitchen along the north wall, and places for plants at the windows.
    fn warm_room(&mut self) {
        // A hearth of stone, and stones up the wall behind.
        self.put(v(0.1, 0.0, 0.1), v(1.3, 0.03, 1.4), HEARTH, Look::Stone, Is::Flat);
        let mut dice = Dice::new(12);
        for row in 0..8 {
            for i in 0..5 {
                let shift = if row % 2 == 0 { 0.0 } else { 0.12 };
                let (a, y) = (0.12 + i as f32 * 0.24 + shift, 0.04 + row as f32 * 0.2);
                let shade = hex(HEARTH) * (0.75 + dice.roll() * 0.4);
                self.of(Look::Stone).block(v(a, y, 0.1), v(a + 0.23, y + 0.19, 0.13 + dice.roll() * 0.015), shade, 0.012, false);
                self.of(Look::Stone).block(v(0.1, y, a), v(0.13 + dice.roll() * 0.015, y + 0.19, a + 0.23), shade, 0.012, false);
            }
        }
        let (lo, hi) = (v(0.24, 0.17, 0.28), v(0.84, 0.82, 0.88));
        self.put(lo, hi, IRON, Look::Metal, Is::Solid);
        self.put(lo.with_y(hi.y) - v(0.03, 0.0, 0.03), hi + v(0.03, 0.03, 0.03), IRON, Look::Metal, Is::Slight);
        for x in [0.27, 0.77] {
            for z in [0.31, 0.81] {
                self.put(v(x, 0.03, z), v(x + 0.04, 0.17, z + 0.04), IRON, Look::Metal, Is::Air);
            }
        }
        // Its door towards the room, with a pane that the fire is seen through.
        self.put(v(0.32, 0.29, 0.88), v(0.76, 0.71, 0.897), 0x3a3c3d, Look::Metal, Is::Air);
        self.of(Look::Metal).ball(v(0.73, 0.5, 0.915), 0.016, hex(BRASS), 12, 1.0);
        self.put(v(0.37, 0.35, 0.892), v(0.69, 0.65, 0.899), 0x120d0a, Look::Glaze, Is::Air);
        self.of(Look::Metal).tube(&[v(0.54, 0.85, 0.52), v(0.54, HIGH, 0.52)], 18, None, |_| 0.075, |_| hex(IRON));
        self.solid(v(0.47, 0.85, 0.45), v(0.61, HIGH, 0.59), IRON, Is::Slight);
        // A basket of wood beside it.
        self.of(Look::Wood).lathe(v(0.42, 0.03, 1.18), &[(0.0, 0.0), (0.15, 0.0), (0.19, 0.24), (0.18, 0.24), (0.14, 0.02), (0.0, 0.02)], hex(0x9a7448), 24);
        for i in 0..6 {
            let (sin, cos) = (i as f32 * 1.1).sin_cos();
            let at = v(0.42 + cos * 0.08, 0.06, 1.18 + sin * 0.08);
            self.of(Look::Wood).tube(&[at, at + v(cos * 0.03, 0.36, sin * 0.03)], 9, None, |_| 0.036, |_| hex(if i % 2 == 0 { 0x7b5b3e } else { LOG_ENDS }));
        }
        self.solid(v(0.24, 0.03, 1.0), v(0.6, 0.4, 1.36), 0x9a7448, Is::Slight);

        self.kitchenette();

        // A long low chest under the west window, and a potting table under the south one.
        self.put(v(0.14, 0.06, 2.3), v(0.62, 0.6, 4.6), PINE, Look::Wood, Is::Solid);
        for i in 0..4 {
            let z = 2.33 + i as f32 * 0.57;
            self.put(v(0.615, 0.1, z), v(0.635, 0.57, z + 0.55), PINE, Look::Wood, Is::Slight);
            self.of(Look::Metal).ball(v(0.645, 0.42, z + 0.275), 0.013, hex(BRASS), 10, 1.0);
        }
        self.table(0.45, 5.18, 2.45, 5.84, 0.8, PINE, 0.045, 0.06);
        self.put(v(0.5, 0.22, 5.24), v(2.4, 0.25, 5.8), PINE, Look::Wood, Is::Slight);
        // Shelves for more of them, between the kitchen and the way to the bed.
        self.shelves(4.52, 0.16, 4.88, 1.7, 1.55, 3, PINE);

        // A rug before the stove with a chair on it, and a table to eat at.
        self.put(v(0.9, 0.0, 1.55), v(2.6, 0.013, 3.0), 0xffffff, Look::Rug, Is::Flat);
        let (x, z) = (1.25, 2.1);
        self.cushion(v(x, 0.14, z), v(x + 0.8, 0.44, z + 0.78), PLAID, Look::Cloth, 0.055, Is::Solid);
        self.cushion(v(x - 0.02, 0.14, z + 0.6), v(x + 0.82, 0.9, z + 0.84), PLAID, Look::Cloth, 0.07, Is::Solid);
        for a in [x - 0.08, x + 0.74] {
            self.cushion(v(a, 0.3, z + 0.02), v(a + 0.14, 0.6, z + 0.8), PLAID, Look::Cloth, 0.055, Is::Solid);
        }
        for a in [x + 0.02, x + 0.73] {
            for b in [z + 0.03, z + 0.72] {
                self.put(v(a, 0.0, b), v(a + 0.04, 0.15, b + 0.04), WALNUT, Look::Wood, Is::Air);
            }
        }
        self.table(2.6, 3.2, 3.6, 3.95, 0.74, OAK, 0.045, 0.065);
        self.stool(2.3, 3.58, 0.46, 0.17, PINE);
        self.stool(3.1, 4.2, 0.46, 0.17, PINE);
        self.picture(v(4.9, 1.6, 3.4), -FRAC_PI_2, 0.6, 0.46, 0x7f9aa6, 0x3f5a48);
        // The front door stands open, against nothing.
        self.put(v(2.845, 0.01, 4.96), v(2.89, LOG * 10.0 - 0.06, 5.9), 0x3f5b4b, Look::Paint, Is::Slight);
        for i in 0..5 {
            let z = 5.0 + i as f32 * 0.18;
            self.put(v(2.838, 0.06, z), v(2.846, LOG * 10.0 - 0.12, z + 0.165), 0x466553, Look::Paint, Is::Air);
        }
        self.of(Look::Metal).ball(v(2.82, 1.0, 5.03), 0.028, hex(BRASS), 16, 1.0);
        self.put(v(3.0, 0.0, 4.98), v(3.8, 0.014, 5.5), 0x6a5a44, Look::Cloth, Is::Flat);
    }

    /// What glows behind the pane of the stove while the lamp of the room is lit.
    pub(super) fn embers(&mut self, bulbs: &mut Shape) {
        let mut dice = Dice::new(6);
        for i in 0..9 {
            let (x, r) = (0.42 + i as f32 * 0.028, 0.012 + dice.roll() * 0.014);
            bulbs.ball(v(x, 0.385 + dice.roll() * 0.05, 0.9), r, EMBERS * (0.12 + dice.roll() * 0.25), 8, 0.7);
        }
        for i in 0..4 {
            let x = 0.44 + i as f32 * 0.062;
            bulbs.lathe(v(x, 0.4, 0.902), &[(0.0, 0.0), (0.02, 0.02), (0.012, 0.07), (0.0, 0.1 + dice.roll() * 0.07)], EMBERS * 0.3, 8);
        }
    }

    /// Cupboards with a basin in them, under the north window.
    fn kitchenette(&mut self) {
        const GREEN: u32 = 0x5a6b52;
        const FLOOR: f32 = 0.67;
        const SHEET: f32 = 0.006;
        let [w, n, e, s] = [2.9_f32, 0.24, 3.5, 0.65];
        let (from, to, front) = (1.55, 4.4, 0.7);
        for (lo, hi) in [
            (v(from, 0.1, 0.12), v(w, 0.86, front)),
            (v(e, 0.1, 0.12), v(to, 0.86, front)),
            (v(w, 0.1, 0.12), v(e, FLOOR - 0.01, front)),
            (v(w, FLOOR - 0.01, 0.12), v(e, 0.86, n)),
            (v(w, FLOOR - 0.01, s), v(e, 0.86, front)),
        ] {
            self.put(lo, hi, GREEN, Look::Paint, Is::Solid);
        }
        self.put(v(from, 0.0, 0.12), v(to, 0.1, front - 0.06), BLACK, Look::Paint, Is::Slight);
        for (w, n, e, s) in [(from - 0.03, 0.1, w, front + 0.05), (e, 0.1, to + 0.03, front + 0.05), (w, 0.1, e, n), (w, s, e, front + 0.05)] {
            self.put(v(w, 0.86, n), v(e, 0.9, s), OAK, Look::Wood, Is::Solid);
        }
        self.put(v(w, FLOOR, n), v(e, FLOOR + SHEET, s), WHITE, Look::Glaze, Is::Slight);
        const RIM: f32 = 0.905;
        for (lo, hi) in [(v(w, FLOOR, n), v(w + SHEET, RIM, s)), (v(e - SHEET, FLOOR, n), v(e, RIM, s)), (v(w, FLOOR, n), v(e, RIM, n + SHEET)), (v(w, FLOOR, s - SHEET), v(e, RIM, s))] {
            self.put(lo, hi, WHITE, Look::Glaze, Is::Air);
        }
        let middle = v((w + e) * 0.5, 0.0, (n + s) * 0.5);
        let spout = middle + Vec3::Y;
        self.tap(v(middle.x, 0.9, 0.17), spout, 1.062, 0.012);
        self.taps.push(Tap { lo: v(w - 0.05, FLOOR, 0.12), hi: v(e + 0.05, 1.08, front), spout, stand: middle + Vec3::Y * (FLOOR + SHEET), turn: -FRAC_PI_2, hose: false });
        for i in 0..5 {
            let x = from + 0.01 + i as f32 * 0.566;
            self.put(v(x, 0.13, front - 0.002), v(x + 0.556, 0.835, front + 0.018), GREEN, Look::Paint, Is::Slight);
            self.put(v(x + 0.2, 0.75, front + 0.02), v(x + 0.356, 0.762, front + 0.032), BRASS, Look::Metal, Is::Air);
        }
        // A board on the wall with mugs, to the west of the window.
        self.put(v(1.6, 1.5, 0.12), v(2.35, 1.53, 0.32), OAK, Look::Wood, Is::Solid);
        for i in 0..4 {
            self.of(Look::Glaze).lathe(v(1.72 + i as f32 * 0.16, 1.53, 0.22), &[(0.0, 0.0), (0.03, 0.0), (0.037, 0.01), (0.04, 0.09), (0.036, 0.09), (0.033, 0.015), (0.0, 0.012)], hex(if i % 2 == 1 { LINEN } else { PLAID }), 20);
        }
    }

    fn nook(&mut self) {
        let mut bed = Self::empty();
        bed.bed(PLAID);
        self.join(bed, v(5.2, 0.0, 0.0));
        self.table(6.25, 0.3, 6.62, 0.72, 0.5, WALNUT, 0.03, 0.035);
        self.put(v(6.0, 0.0, 1.3), v(8.8, 0.012, 2.85), 0xffffff, Look::Rug, Is::Flat);
        self.stool(5.5, 0.5, 0.5, 0.2, PINE);
        self.picture(v(7.6, 1.65, 2.9), PI, 0.7, 0.5, 0xb08a4a, 0x3f5a48);
    }

    /// The same desk as in the office of the house, and the racks.
    fn workroom(&mut self) {
        let mut desk = Self::empty();
        desk.desk();
        self.join(desk, Site::Cabin.desk() - Site::Cabin.origin());
        self.put(v(5.6, 0.0, 3.95), v(7.7, 0.013, 5.0), 0xffffff, Look::Rug, Is::Flat);
        self.racks([[6.52, 3.12, 8.42, 3.52], [8.46, 3.7, 8.88, 5.7]], [5.11, 3.12]);
    }

    fn cabin_porch(&mut self) {
        const RAIL: f32 = 0.95;
        self.slab(v(0.0, -0.12, DEEP + HALF), v(WIDE, 0.0, PORCH), 0x8f6d4a, Look::Boards);
        // Posts and rails of thin logs, open where the steps are.
        let south = PORCH - 0.08;
        let bark = hex(0x8a6540);
        let mut rail = |a: Vec2, b: Vec2| {
            let (from, to) = (v(a.x, 0.0, a.y), v(b.x, 0.0, b.y));
            for y in [0.3, RAIL] {
                self.of(Look::Wood).tube(&[from + Vec3::Y * y, to + Vec3::Y * y], 10, None, |_| 0.042, |_| bark);
            }
            let many = (a.distance(b) / 0.42).round().max(1.0) as usize;
            for i in 0..many {
                let at = from.lerp(to, (i as f32 + 0.5) / many as f32);
                self.of(Look::Wood).tube(&[at + Vec3::Y * 0.3, at + Vec3::Y * RAIL], 8, None, |_| 0.026, |_| bark * 1.1);
            }
            for p in [from, to] {
                self.of(Look::Wood).lathe(p, &[(0.07, 0.0), (0.07, RAIL + 0.1), (0.0, RAIL + 0.13)], bark, 14);
                self.solid(p - v(0.06, 0.0, 0.06), p + v(0.06, RAIL + 0.1, 0.06), 0x8a6540, Is::Slight);
            }
            let half = v(0.04, 0.0, 0.04);
            self.solid(from.min(to) - half, from.max(to) + half + Vec3::Y * RAIL, 0x8a6540, Is::Slight);
        };
        rail(Vec2::new(0.1, south), Vec2::new(STEPS[0] - 0.08, south));
        rail(Vec2::new(STEPS[1] + 0.08, south), Vec2::new(WIDE - 0.1, south));
        rail(Vec2::new(0.1, DEEP + 0.45), Vec2::new(0.1, south));
        rail(Vec2::new(WIDE - 0.1, DEEP + 0.45), Vec2::new(WIDE - 0.1, south));
        self.doorways.push(Doorway { lo: Vec2::new(STEPS[0], PORCH - 0.7), hi: Vec2::new(STEPS[1], PORCH + 0.6) });
        self.put(v(3.0, 0.0, 6.2), v(3.8, 0.016, 6.75), 0x54483a, Look::Cloth, Is::Flat);
        // A bench for pots, or to look at the lake from.
        self.put(v(6.4, 0.4, 6.24), v(8.3, 0.45, 6.68), PINE, Look::Wood, Is::Slight);
        for x in [6.5, 8.1] {
            self.put(v(x, 0.0, 6.285), v(x + 0.09, 0.4, 6.64), PINE, Look::Wood, Is::Slight);
        }
        self.table(0.5, 6.4, 2.2, 6.95, 0.7, PINE, 0.04, 0.055);
        self.stool(8.4, 7.9, 0.42, 0.2, PINE);
    }

    /// What is around it: a meadow with beds and a fence, woods, a lake, and the mountains.
    fn meadow(&mut self) {
        let mut y = Yard::plain(77);
        let [w, n, e, s] = Site::Cabin.fence();
        let (w, e) = (w - CABIN.x, e - CABIN.x);
        y.solids.push((v(w, LOW - 1.0, n), v(e, LOW, s)));
        land(&mut y.pile);
        // A fence of split rails.
        let mut dice = Dice::new(9);
        let wood = y.pile.entry(Look::Wood).or_default();
        for (a, b) in [(Vec2::new(w, s), Vec2::new(e, s)), (Vec2::new(w, n), Vec2::new(e, n)), (Vec2::new(w, n), Vec2::new(w, s)), (Vec2::new(e, n), Vec2::new(e, s))] {
            const HIGH_RAIL: f32 = 0.92;
            let posts = (a.distance(b) / 2.3).round() as usize;
            let at = |i: usize| a.lerp(b, i as f32 / posts as f32);
            for i in 0..=posts {
                let p = at(i);
                wood.lathe(v(p.x, LOW, p.y), &[(0.075, 0.0), (0.07, HIGH_RAIL + 0.28), (0.0, HIGH_RAIL + 0.32)], hex(0x7b6650) * (0.85 + dice.roll() * 0.3), 9);
            }
            for i in 0..posts {
                let (p, q) = (at(i), at(i + 1));
                for high in [0.42, HIGH_RAIL] {
                    let mut end = |p: Vec2| v(p.x, LOW + high + (dice.roll() - 0.5) * 0.09, p.y);
                    let way = [end(p), end(q)];
                    wood.tube(&way, 6, None, |_| 0.052, |_| hex(0x8a745b) * (0.8 + dice_of(i, high) * 0.35));
                }
            }
            y.solids.push((v(a.x.min(b.x) - 0.08, LOW, a.y.min(b.y) - 0.08), v(a.x.max(b.x) + 0.08, LOW + 1.25, a.y.max(b.y) + 0.08)));
        }
        // Steps down from the porch, and flat stones to a place for a fire.
        y.step(v(STEPS[0], LOW, PORCH), v(STEPS[1], LOW + 0.09, PORCH + 0.4));
        for i in 0..8 {
            let t = i as f32 / 7.0;
            y.flagstone(Vec2::new(3.4 + t * t * 1.6 + (i as f32 * 1.7).sin() * 0.1, 9.25 + t * 3.0), 0.32, i as f32);
        }
        let fire = Vec2::new(5.9, 13.8);
        y.round_paving(fire, &[0.55, 1.05, 1.6]);
        for i in 0..11 {
            let (sin, cos) = (i as f32 / 11.0 * TAU).sin_cos();
            y.pile.entry(Look::Stone).or_default().ball(v(fire.x + cos * 0.46, LOW + 0.09, fire.y + sin * 0.46), 0.13, hex(0x7d786f) * (0.8 + dice.roll() * 0.4), 10, 0.75);
        }
        for i in 0..5 {
            let (sin, cos) = (i as f32 * 1.26).sin_cos();
            y.pile.entry(Look::Wood).or_default().tube(&[v(fire.x + cos * 0.3, LOW + 0.05, fire.y + sin * 0.3), v(fire.x - cos * 0.04, LOW + 0.34, fire.y - sin * 0.04)], 8, None, |_| 0.045, |_| hex(0x3a2c22));
        }
        y.solids.push((v(fire.x - 0.5, LOW, fire.y - 0.5), v(fire.x + 0.5, LOW + 0.4, fire.y + 0.5)));
        for (x, z, long) in [(fire.x - 2.1, fire.y - 0.1, 1.5), (fire.x + 2.1, fire.y + 0.1, 1.5)] {
            let logs = y.pile.entry(Look::Wood).or_default();
            logs.stand = Stand::along(v(x, LOW + 0.2, z - long * 0.5), Vec3::Z);
            logs.lathe(Vec3::ZERO, &[(0.0, -0.004), (0.2, 0.0)], hex(LOG_ENDS), 16);
            logs.lathe(Vec3::ZERO, &[(0.2, 0.0), (0.2, long)], hex(0x6d543d), 16);
            logs.lathe(Vec3::Y * long, &[(0.2, 0.0), (0.0, 0.004)], hex(LOG_ENDS), 16);
            logs.stand = Stand::HERE;
            y.solids.push((v(x - 0.19, LOW, z - long * 0.5), v(x + 0.19, LOW + 0.4, z + long * 0.5)));
        }
        // Beds before the porch, along the east wall, and a plot for vegetables.
        for (a, b, half) in [((-0.1, 9.3), (2.0, 9.3), 0.5), ((4.8, 9.3), (9.0, 9.3), 0.5), ((9.85, 0.4), (9.85, 5.6), 0.45), ((11.2, 8.6), (11.2, 14.6), 0.6), ((13.6, 8.6), (13.6, 14.6), 0.6), ((-5.4, 1.0), (-5.4, 13.0), 0.7)] {
            y.bed(&[Vec2::from(a), Vec2::from(a).lerp(Vec2::from(b), 0.5), Vec2::from(b)], half);
        }
        // Firewood, piled up against the west wall, and a block to split it on.
        for row in 0..6 {
            for i in 0..11 {
                let (z, y_) = (2.0 + (i as f32 + if row % 2 == 0 { 0.0 } else { 0.5 }) * 0.165, LOW + 0.085 + row as f32 * 0.145);
                let logs = y.pile.entry(Look::Wood).or_default();
                logs.stand = Stand::along(v(-0.78, y_, z), Vec3::X);
                logs.lathe(Vec3::ZERO, &[(0.0, -0.003), (0.078, 0.0)], hex(LOG_ENDS) * (0.8 + dice.roll() * 0.3), 9);
                logs.lathe(Vec3::ZERO, &[(0.078, 0.0), (0.078, 0.5)], hex(0x6d543d), 9);
                logs.stand = Stand::HERE;
            }
        }
        y.solids.push((v(-0.8, LOW, 1.9), v(-0.26, LOW + 0.9, 3.95)));
        // Pines: a few within the fence, and woods around it.
        for (i, (x, z, tall)) in [(-4.6, -3.6, 9.5), (13.4, -3.2, 10.5), (13.9, 4.2, 7.5), (-3.2, 15.2, 6.5)].into_iter().enumerate() {
            y.ring(Vec2::new(x, z), 0.8);
            pine(&mut y.pile, v(x, LOW, z), tall, 40 + i as u32, 13);
            y.solids.push((v(x - 0.18, LOW, z - 0.18), v(x + 0.18, tall, z + 0.18)));
        }
        woods(&mut y.pile);
        for at in [Vec2::new(2.45, 9.1), Vec2::new(4.35, 9.1), Vec2::new(4.1, 12.6), Vec2::new(7.6, 12.6)] {
            y.lantern(at);
        }
        self.settle_into(y, Room::CabinPorch);
        self.standpipe(Vec2::new(9.75, 7.2), Vec2::new(0.0, 0.17));
    }
}

/// Something between 0 and 1 for a rail.
fn dice_of(i: usize, high: f32) -> f32 {
    ((i as f32 * 5.7 + high * 31.0).sin() * 91.7).rem_euclid(1.0)
}

/// How far out of the fence a place is.
fn beyond(p: Vec2) -> f32 {
    let [w, n, e, s] = Site::Cabin.fence();
    let q = p + Vec2::new(CABIN.x, CABIN.z);
    q.distance(q.clamp(Vec2::new(w, n), Vec2::new(e, s)))
}

/// How high the land is: level within the fence, then hills, and then the mountains; and down to the lake.
fn height(p: Vec2) -> f32 {
    let far = beyond(p);
    if far <= 0.0 {
        return LOW - 0.02;
    }
    let hills = smooth(far / 26.0) * (1.6 + fbm(5, p.x * 0.07, p.y * 0.07, 3) * 2.2);
    // Ridges, where the noise goes through nothing.
    let ridge = 1.0 - fbm(11, p.x * 0.028, p.y * 0.028, 5).abs() * 2.1;
    let peaks = smooth((far - 27.0) / 34.0) * (9.0 + ridge.max(0.0) * 31.0 + fbm(23, p.x * 0.2, p.y * 0.2, 3) * 2.4);
    let shore = p.distance(LAKE) / LAKE_WIDE;
    let sunk = 1.0 - smooth((shore - 0.8) / 0.45);
    let land = LOW - 0.02 + hills + peaks;
    land + (LOW - 1.6 - land) * sunk
}

/// The land out to the sky, and the lake in it.
fn land(pile: &mut Pile) {
    /// Pieces around, rings outwards, and how far the last one is.
    const AROUND: u32 = 180;
    const RINGS: u32 = 66;
    const REACH: f32 = 84.0;
    /// From here on it is more rock than grass.
    const ROCKS: u32 = 38;
    let middle = Vec2::new(4.5, 5.5);
    let place = |i: u32, j: u32| {
        let (sin, cos) = (i as f32 / AROUND as f32 * TAU).sin_cos();
        middle + Vec2::new(cos, sin) * REACH * (j as f32 / RINGS as f32).powf(1.25)
    };
    let colour = |p: Vec2, high: f32, steep: f32| {
        let patch = fbm(3, p.x * 0.35, p.y * 0.35, 3);
        let meadow = hex(0x6f9145).lerp(hex(0x8a9a4e), smooth(patch * 0.8 + 0.4));
        let forest = hex(0x35522f).lerp(hex(0x456238), smooth(patch + 0.5));
        let rock = hex(0x7a766f).lerp(hex(0x928c82), smooth(patch + 0.5));
        let up = high + patch * 3.0;
        let c = meadow.lerp(forest, smooth((up - 2.0) / 5.0)).lerp(rock, smooth((up - 12.0) / 6.0).max(smooth((steep - 1.1) / 0.6) * smooth((up - 5.0) / 4.0)));
        // Snow lies where it is high and not too steep.
        c.lerp(Vec3::splat(0.86), smooth((up - 19.0 - steep * 2.0) / 4.5))
    };
    for (look, from, to, scale) in [(Look::Grass, 0, ROCKS, 1.0), (Look::Stone, ROCKS, RINGS, 0.25)] {
        let s = pile.entry(look).or_default();
        let first = s.pos.len() as u32;
        for j in from..=to {
            for i in 0..=AROUND {
                let p = place(i, j);
                const NEAR: f32 = 0.6;
                let (x, z) = (height(p + Vec2::X * NEAR) - height(p - Vec2::X * NEAR), height(p + Vec2::Y * NEAR) - height(p - Vec2::Y * NEAR));
                let high = height(p);
                let slope = Vec2::new(x, z) / (NEAR * 2.0);
                s.point(v(p.x, high, p.y), v(-slope.x, 1.0, -slope.y), p * scale, Vec3::X, colour(p, high, slope.length()));
            }
        }
        let row = AROUND + 1;
        for j in 0..to - from {
            for i in 0..AROUND {
                let a = first + j * row + i;
                s.quad(a, a + 1, a + row + 1, a + row);
            }
        }
    }
    pile.entry(Look::Glaze).or_default().lathe(v(LAKE.x, LOW - 0.75, LAKE.y), &[(LAKE_WIDE * 1.12, 0.0), (0.0, 0.001)], hex(0x2f5d68), 64);
}

/// A pine: a trunk, and boughs in tiers that hang a little, darker within. `boughs` go around once.
fn pine(pile: &mut Pile, foot: Vec3, tall: f32, seed: u32, boughs: usize) {
    let mut dice = Dice::new(seed);
    let trunk = pile.entry(Look::Wood).or_default();
    trunk.tube(&[foot - Vec3::Y * 0.3, foot + Vec3::Y * tall * 0.9], 7, None, |t| tall * 0.02 * (1.0 - t * 0.85), |_| hex(0x5a4331));
    let s = pile.entry(Look::Leaf).or_default();
    let tiers = (tall * 1.25).round().max(6.0) as usize;
    let wide = tall * (0.17 + dice.roll() * 0.05);
    let tone = hex([0x2f5133, 0x365a38, 0x2a4a35, 0x3d5f36][(dice.roll() * 4.0) as usize % 4]);
    for i in 0..tiers {
        let t = i as f32 / tiers as f32;
        let y = tall * (0.14 + t * 0.82);
        let r = wide * (1.0 - t).powf(0.85) + 0.08;
        let rise = tall / tiers as f32 * 1.75;
        let turn = dice.roll() * TAU;
        let shade = tone * (0.8 + t * 0.35 + dice.roll() * 0.15);
        let top = s.point(foot + Vec3::Y * (y + rise), Vec3::Y, Vec2::new(0.0, 0.5), Vec3::X, shade * 0.55);
        let rim: Vec<u32> = (0..=boughs * 2).map(|k| {
            let k = k % (boughs * 2);
            let a = turn + k as f32 / (boughs * 2) as f32 * TAU;
            let tip = k.is_multiple_of(2);
            let far = r * if tip { 0.86 + ((k as f32 * 7.7 + turn * 9.0).sin() * 0.5 + 0.5) * 0.24 } else { 0.52 };
            let (sin, cos) = a.sin_cos();
            s.point(foot + v(cos * far, y - if tip { r * 0.26 } else { 0.0 }, sin * far), v(cos * 0.7, 0.75, sin * 0.7), Vec2::new(1.0, if tip { 0.5 } else { 0.0 }), v(cos, -0.3, sin), shade * if tip { 1.12 } else { 0.62 })
        }).collect();
        for pair in rim.windows(2) {
            s.tri(top, pair[0], pair[1]);
        }
    }
}

/// Woods around the meadow, thicker further out, and open towards the lake.
fn woods(pile: &mut Pile) {
    const TREES: u32 = 230;
    let mut dice = Dice::new(4);
    let middle = Vec2::new(4.5, 5.5);
    for i in 0..TREES {
        let (a, far) = (dice.roll() * TAU, 17.0 + dice.roll().powf(0.8) * 32.0);
        let p = middle + Vec2::new(a.cos(), a.sin()) * far;
        let (tall, out) = (6.0 + dice.roll() * 6.5, beyond(p));
        let view = p.y > 14.0 && (p.x - LAKE.x).abs() < 6.0 + (p.y - 14.0) * 0.42;
        if out < 2.4 || view || p.distance(LAKE) < LAKE_WIDE * 1.2 {
            continue;
        }
        pine(pile, v(p.x, height(p), p.y), tall, 100 + i, if out < 9.0 { 11 } else { 7 });
    }
}
