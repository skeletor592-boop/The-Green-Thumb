//! The east wing: the hall with the front door, the office with the computer, the storage room, and the
//! porch where parcels are left.

use super::*;

/// Where parcels stand before the front door: the middles of their feet.
pub(super) const PARCELS: [Vec3; 3] = [Vec3::new(15.1, 0.0, 3.62), Vec3::new(15.1, 0.0, 3.16), Vec3::new(15.1, 0.0, 2.7)];

const FRONT_DOOR: u32 = 0x2f5a45;
const IRON: u32 = 0x35383a;
const SLATE: u32 = 0x8d8a84;

impl House {
    pub(super) fn wing(&mut self) {
        self.wing_shell();
        self.hall();
        self.office();
        self.storage();
        self.porch();
    }

    fn wing_shell(&mut self) {
        self.wall(Runs::East, 4.0, 13.1, 19.1, &[Hole { outside: true, ..door(13.7, 14.7) }, window(16.2, 18.2, 0.95, 2.25, 1.0)]);
        self.wall(Runs::South, 19.0, 4.1, 9.9, &[window(4.8, 6.2, 0.95, 2.25, -1.0), window(8.0, 9.2, 1.5, 2.2, -1.0)]);
        self.wall(Runs::South, 15.5, 4.1, 9.9, &[door(5.0, 5.9), door(7.9, 8.8)]);
        self.wall(Runs::East, 7.0, 15.6, 18.9, &[]);
        self.slab(v(13.0, -0.12, 4.0), v(15.5, 0.0, 10.0), 0xcfc9bd, Look::Tiles);
        self.slab(v(15.5, -0.12, 4.0), v(19.0, 0.0, 7.0), FLOOR, Look::Boards);
        self.slab(v(15.5, -0.12, 7.0), v(19.0, 0.0, 10.0), 0xb9b4aa, Look::Stone);
        self.slab(v(13.1, HIGH, 3.9), v(19.1, HIGH + 0.2, 10.1), CEILING, Look::Plaster);
    }

    fn hall(&mut self) {
        // The front door stands open, against nothing, and out of the way.
        let (x, n, s) = (13.61, 4.12, 5.1);
        self.put(v(x, 0.01, n), v(x + 0.045, 2.06, s), FRONT_DOOR, Look::Paint, Is::Slight);
        for (low, high) in [(0.14, 0.9), (1.02, 1.5)] {
            for (a, b) in [(n + 0.12, (n + s) * 0.5 - 0.05), ((n + s) * 0.5 + 0.05, s - 0.12)] {
                self.put(v(x + 0.045, low, a), v(x + 0.053, high, b), 0x3a6b53, Look::Paint, Is::Air);
            }
        }
        self.put(v(x + 0.045, 1.62, n + 0.12), v(x + 0.05, 1.94, s - 0.12), 0xaec3c4, Look::Glaze, Is::Air);
        self.of(Look::Metal).ball(v(x + 0.085, 1.0, s - 0.07), 0.028, hex(BRASS), 16, 1.0);
        self.put(v(13.8, 0.0, 4.2), v(14.6, 0.014, 4.72), 0x6a5a44, Look::Cloth, Is::Flat);
        // A runner down the hall, a bench under the window, and a narrow table with a mirror.
        self.put(v(13.95, 0.0, 5.5), v(14.75, 0.012, 9.1), 0xffffff, Look::Rug, Is::Flat);
        self.put(v(13.65, 0.4, 9.42), v(14.95, 0.45, 9.84), OAK, Look::Wood, Is::Slight);
        for x in [13.7, 14.84] {
            self.put(v(x, 0.0, 9.45), v(x + 0.06, 0.4, 9.81), OAK, Look::Wood, Is::Slight);
        }
        for (x, c) in [(13.8, 0x3b4a44), (14.06, 0x3b4a44), (14.45, 0x9a6a45), (14.68, 0x9a6a45)] {
            self.cushion(v(x, 0.0, 9.5), v(x + 0.1, 0.09, 9.77), c, Look::Cloth, 0.03, Is::Air);
            self.cushion(v(x, 0.05, 9.66), v(x + 0.1, 0.24, 9.77), c, Look::Cloth, 0.03, Is::Air);
        }
        self.table(15.1, 6.25, 15.38, 7.5, 0.82, WALNUT, 0.03, 0.035);
        self.of(Look::Glaze).lathe(v(15.24, 0.82, 6.45), &[(0.0, 0.004), (0.05, 0.004), (0.085, 0.035), (0.09, 0.035), (0.055, 0.0), (0.0, 0.0)], hex(MUG), 28);
        self.put(v(15.376, 1.15, 6.4), v(15.4, 1.95, 7.35), WALNUT, Look::Wood, Is::Air);
        self.put(v(15.37, 1.19, 6.44), v(15.377, 1.91, 7.31), 0xdde4e6, Look::Metal, Is::Air);
        // Pegs with a coat and a hat, beside the way to the kitchen.
        self.put(v(13.1, 1.66, 7.7), v(13.12, 1.76, 8.9), OAK, Look::Wood, Is::Air);
        for i in 0..5 {
            let z = 7.82 + i as f32 * 0.24;
            self.of(Look::Metal).tube(&[v(13.12, 1.7, z), v(13.18, 1.7, z), v(13.19, 1.73, z)], 8, None, |_| 0.007, |_| hex(BRASS));
        }
        self.cushion(v(13.125, 0.82, 7.93), v(13.27, 1.68, 8.19), 0x4d6350, Look::Cloth, 0.06, Is::Air);
        self.of(Look::Cloth).lathe(v(13.2, 1.68, 8.54), &[(0.0, 0.1), (0.07, 0.095), (0.09, 0.02), (0.17, 0.005), (0.17, 0.0), (0.0, 0.0)], hex(0xcdb27c), 28);
        self.picture(v(13.1, 1.55, 4.75), FRAC_PI_2, 0.5, 0.66, 0x7c9484, 0x2f4a3a);
    }

    fn office(&mut self) {
        self.put(v(16.0, 0.0, 4.75), v(18.2, 0.013, 6.15), 0xffffff, Look::Rug, Is::Flat);
        self.desk();
        // A low cabinet under the window: there is room for plants here, too.
        self.put(v(16.3, 0.08, 4.14), v(18.1, 0.6, 4.52), OAK, Look::Wood, Is::Solid);
        for i in 0..3 {
            let x = 16.33 + i as f32 * 0.585;
            self.put(v(x, 0.11, 4.515), v(x + 0.565, 0.57, 4.535), OAK, Look::Wood, Is::Slight);
        }
        self.picture(v(17.4, 1.72, 6.9), PI, 0.7, 0.45, 0x5d7b86, 0xc98a4b);
        self.picture(v(15.6, 1.55, 6.45), FRAC_PI_2, 0.45, 0.6, 0xb08a4a, 0x2f4a3a);
    }

    /// The desk with the computer, and the chair before it.
    pub(super) fn desk(&mut self) {
        const TOP: f32 = 0.74;
        self.table(16.45, 6.22, 18.35, 6.88, TOP, WALNUT, 0.035, 0.05);
        // Drawers under one end.
        self.put(v(17.85, 0.06, 6.27), v(18.28, TOP - 0.06, 6.86), WALNUT, Look::Wood, Is::Slight);
        for i in 0..3 {
            let y = 0.09 + i as f32 * 0.195;
            self.put(v(17.87, y, 6.258), v(18.26, y + 0.18, 6.27), 0x7a5438, Look::Wood, Is::Air);
            self.of(Look::Metal).ball(v(18.065, y + 0.09, 6.25), 0.012, hex(BRASS), 10, 1.0);
        }
        // The computer: a screen on a foot, a case, a keyboard and a mouse on its pad.
        self.put(v(17.06, 0.87, 6.62), v(17.76, 1.28, 6.65), BLACK, Look::Paint, Is::Slight);
        self.put(v(17.38, TOP, 6.65), v(17.44, 1.05, 6.675), IRON, Look::Metal, Is::Air);
        self.put(v(17.27, TOP, 6.55), v(17.55, TOP + 0.012, 6.75), IRON, Look::Metal, Is::Slight);
        let mut screen = Shape::default();
        screen.block(v(17.075, 0.89, 6.614), v(17.745, 1.265, 6.6195), Vec3::ONE, 0.0, false);
        self.screens.push(screen);
        self.put(v(17.16, TOP, 6.31), v(17.62, TOP + 0.018, 6.45), 0xd9d6ce, Look::Paint, Is::Air);
        for row in 0..4 {
            for key in 0..14 {
                let at = v(17.172 + key as f32 * 0.0317, TOP + 0.018, 6.32 + row as f32 * 0.031);
                self.put(at, at + v(0.026, 0.006, 0.026), if key % 13 == 0 { 0x9cb39f } else { 0xf0eee8 }, Look::Paint, Is::Air);
            }
        }
        self.put(v(16.86, TOP, 6.29), v(17.1, TOP + 0.003, 6.49), 0x3f5449, Look::Cloth, Is::Air);
        self.cushion(v(16.95, TOP + 0.003, 6.34), v(17.01, TOP + 0.035, 6.44), 0xf0eee8, Look::Paint, 0.014, Is::Air);
        self.put(v(16.5, TOP, 6.42), v(16.7, TOP + 0.42, 6.84), 0xd9d6ce, Look::Paint, Is::Slight);
        self.put(v(16.53, TOP + 0.32, 6.415), v(16.67, TOP + 0.35, 6.421), IRON, Look::Paint, Is::Air);
        self.of(Look::Glaze).lathe(v(17.98, TOP, 6.4), &[(0.0, 0.006), (0.03, 0.006), (0.036, 0.09), (0.04, 0.09), (0.035, 0.0), (0.0, 0.0)], hex(CUSHION), 24);
        self.computers.push((v(16.95, TOP - 0.06, 6.26), v(17.8, 1.3, 6.7)));
        // A chair on five feet, pushed back.
        let seat = v(17.35, 0.0, 5.72);
        for i in 0..5 {
            let (sin, cos) = (i as f32 * TAU / 5.0 + 0.3).sin_cos();
            self.of(Look::Metal).tube(&[seat + v(0.0, 0.09, 0.0), seat + v(cos * 0.24, 0.05, sin * 0.24)], 8, None, |_| 0.014, |_| hex(IRON));
            self.of(Look::Paint).ball(seat + v(cos * 0.24, 0.025, sin * 0.24), 0.025, hex(BLACK), 10, 1.0);
        }
        self.of(Look::Metal).tube(&[seat + v(0.0, 0.08, 0.0), seat + v(0.0, 0.42, 0.0)], 12, None, |_| 0.022, |_| hex(IRON));
        self.cushion(v(17.12, 0.41, 5.5), v(17.58, 0.49, 5.94), SOFA, Look::Cloth, 0.035, Is::Slight);
        self.cushion(v(17.14, 0.58, 5.45), v(17.56, 0.98, 5.51), SOFA, Look::Cloth, 0.028, Is::Slight);
        self.put(v(17.33, 0.44, 5.455), v(17.37, 0.62, 5.475), IRON, Look::Metal, Is::Air);
    }

    fn storage(&mut self) {
        self.racks([[16.5, 7.12, 18.4, 7.52], [18.46, 7.7, 18.88, 9.7]], [16.5, 9.2]);
        // A broom in the corner.
        let wood = self.of(Look::Wood);
        wood.tube(&[v(15.72, 0.12, 9.72), v(15.68, 1.42, 9.84)], 10, None, |_| 0.012, |_| hex(OAK));
        wood.block(v(15.62, 0.09, 9.66), v(15.84, 0.13, 9.75), hex(OAK), 0.01, false);
        self.of(Look::Cloth).block(v(15.63, 0.0, 9.665), v(15.83, 0.09, 9.745), hex(0xb39a5c), 0.01, false);
    }

    /// A high rack along x, a lower one along z, and the pallet, by its corner. What lies on them is drawn by
    /// how much there is (`scene/stores.rs`).
    pub(super) fn racks(&mut self, [first, second]: [[f32; 4]; 2], [x, z]: [f32; 2]) {
        for ([w, n, e, s], high, many) in [(first, 1.95, 4), (second, 1.4, 3)] {
            self.shelves(w, n, e, s, high, many, PINE);
            // Full, so that nothing can be put in between.
            self.solid(v(w, 0.05, n), v(e, high, s), PINE, Is::Slight);
            self.racks.push((v(w, 0.0, n), v(e, high, s)));
        }
        for i in 0..5 {
            let z = z + 0.02 + i as f32 * 0.132;
            self.put(v(x, 0.09, z), v(x + 1.4, 0.11, z + 0.1), PINE, Look::Wood, Is::Slight);
        }
        for x in [x, x + 0.65, x + 1.3] {
            self.put(v(x, 0.0, z + 0.02), v(x + 0.1, 0.09, z + 0.65), PINE, Look::Wood, Is::Slight);
        }
        self.racks.push((v(x, 0.0, z), v(x + 1.4, 0.6, z + 0.67)));
    }

    fn porch(&mut self) {
        const RAIL: f32 = 0.94;
        self.slab(v(13.1, -0.12, 1.8), v(15.6, 0.0, 3.9), SLATE, Look::Stone);
        self.put(v(13.75, 0.0, 3.1), v(14.65, 0.016, 3.72), 0x54483a, Look::Cloth, Is::Flat);
        // Railings, and a gate at the head of the steps.
        let fence = |h: &mut Self, lo: Vec2, hi: Vec2| {
            let (wide, deep) = (hi.x - lo.x, hi.y - lo.y);
            for y in [0.1, RAIL - 0.05] {
                h.put(v(lo.x, y, lo.y), v(hi.x, y + 0.05, hi.y), TRIM, Look::Paint, Is::Air);
            }
            let many = (wide.max(deep) / 0.115) as usize;
            for i in 0..many {
                let t = (i as f32 + 0.5) / many as f32;
                let at = Vec2::new(if wide > deep { lo.x + wide * t } else { (lo.x + hi.x) * 0.5 }, if wide > deep { (lo.y + hi.y) * 0.5 } else { lo.y + deep * t });
                h.put(v(at.x - 0.012, 0.12, at.y - 0.012), v(at.x + 0.012, RAIL - 0.03, at.y + 0.012), TRIM, Look::Paint, Is::Air);
            }
            h.solid(v(lo.x, 0.0, lo.y), v(hi.x, RAIL, hi.y), TRIM, Is::Slight);
        };
        fence(self, Vec2::new(13.1, 1.86), Vec2::new(13.66, 1.91));
        // The gate stands open, out over the step.
        fence(self, Vec2::new(13.68, 0.96), Vec2::new(13.72, 1.84));
        self.doorways.push(Doorway { lo: Vec2::new(13.75, 1.2), hi: Vec2::new(14.65, 2.6) });
        fence(self, Vec2::new(14.74, 1.86), Vec2::new(15.5, 1.91));
        fence(self, Vec2::new(15.5, 1.91), Vec2::new(15.55, 3.9));
        for (x, z) in [(13.7, 1.885), (14.7, 1.885), (15.525, 1.885)] {
            self.put(v(x - 0.045, 0.0, z - 0.045), v(x + 0.045, RAIL + 0.07, z + 0.045), TRIM, Look::Paint, Is::Slight);
            self.of(Look::Paint).ball(v(x, RAIL + 0.1, z), 0.045, hex(TRIM), 14, 1.0);
        }
        // A little roof over the door, on brackets.
        self.put(v(13.35, 2.42, 3.0), v(15.05, 2.47, 3.9), TRIM, Look::Paint, Is::Air);
        self.put(v(13.31, 2.47, 2.96), v(15.09, 2.5, 3.9), IRON, Look::Metal, Is::Air);
        for x in [13.45, 14.95] {
            self.of(Look::Paint).tube(&[v(x, 1.95, 3.9), v(x, 2.12, 3.6), v(x, 2.42, 3.2)], 8, None, |_| 0.02, |_| hex(TRIM));
        }
        // The letter box, and the number of the house in brass.
        self.put(v(15.02, 1.18, 3.78), v(15.36, 1.42, 3.9), FRONT_DOOR, Look::Paint, Is::Air);
        self.put(v(15.05, 1.36, 3.772), v(15.33, 1.38, 3.781), BRASS, Look::Metal, Is::Air);
        for (lo, hi) in [(v(13.4, 1.5, 3.885), v(13.416, 1.64, 3.9)), (v(13.46, 1.5, 3.885), v(13.54, 1.514, 3.9)), (v(13.46, 1.565, 3.885), v(13.54, 1.579, 3.9)), (v(13.46, 1.626, 3.885), v(13.54, 1.64, 3.9)), (v(13.526, 1.565, 3.885), v(13.54, 1.64, 3.9)), (v(13.46, 1.5, 3.885), v(13.474, 1.579, 3.9))] {
            self.put(lo, hi, BRASS, Look::Metal, Is::Air);
        }
    }
}
