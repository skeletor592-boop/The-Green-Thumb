//! The apartment in the city: the topmost floor of an old building, with a garden on its roof and the other
//! roofs all around. A kitchen that is open to the living room, a bedroom, a bathroom with a shower, and a study.
//! It is planned from its own north-west corner, and moved to where it stands (`Site::origin`) when it is done.

use super::{fittings::{FIRE_BOWL, FLAT_KITCHEN, SHOWER, SHOWER_HEAD}, yard::Yard, *};

/// How wide and deep it is without the deck, and how far the deck reaches: east, and south.
const WIDE: f32 = 11.0;
const DEEP: f32 = 7.6;
const DECK_EAST: f32 = 11.6;
const DECK_SOUTH: f32 = 9.9;
/// Where the street is, as seen from up here.
const STREET: f32 = -36.0;
const BRICK: u32 = 0x8f5a47;
const COPING: u32 = 0xb9b2a6;
const DARK: u32 = 0x2f3335;
const NAVY: u32 = 0x3d5163;
const MUSTARD: u32 = 0xc4923f;

/// Colours of the houses of the city.
const FRONTS: [u32; 8] = [0x8f5a47, 0xa27a5c, 0xb8a88f, 0x77695d, 0x9aa0a3, 0x6e7c86, 0xc2b59d, 0x7d4a3c];

/// The city around it: what is always seen, and the windows that are lit after dark.
#[derive(Default)]
pub struct City {
    pub houses: Pile,
    pub lit: Shape,
}

impl House {
    /// The whole of it, from its own corner.
    pub(super) fn flat() -> Self {
        let mut h = Self::empty();
        h.flat_shell();
        h.flat_kitchen();
        h.flat_living();
        h.flat_bedroom();
        h.flat_bathroom();
        h.study();
        h.flat_deck();
        h.lamps(Site::Apartment);
        h.roof_garden();
        h.city = city();
        h
    }

    fn flat_shell(&mut self) {
        self.wall(Runs::East, DEEP, -HALF, WIDE + HALF, &[window(1.0, 4.2, 1.12, 2.25, -1.0), Hole { high: 2.25, outside: true, ..door(6.7, 8.3) }, window(9.0, 10.6, 0.75, 2.25, -1.0)]);
        self.wall(Runs::East, 0.0, -HALF, WIDE + HALF, &[window(2.0, 3.4, 1.25, 2.25, 1.0), window(5.35, 6.0, 1.5, 2.15, 1.0), window(8.8, 10.2, 0.95, 2.25, 1.0)]);
        self.wall(Runs::South, 0.0, HALF, DEEP - HALF, &[window(0.9, 2.3, 0.75, 2.25, 1.0), window(4.7, 6.3, 0.75, 2.25, 1.0)]);
        self.wall(Runs::South, WIDE, HALF, DEEP - HALF, &[window(0.9, 2.1, 1.5, 2.2, -1.0), window(4.8, 6.9, 0.55, 2.35, -1.0)]);
        self.wall(Runs::East, 3.6, HALF, WIDE - HALF, &[door(0.5, 1.4), door(4.5, 5.4), door(7.0, 7.9)]);
        self.wall(Runs::South, 4.0, HALF, 3.5, &[]);
        self.wall(Runs::South, 6.4, HALF, 3.5, &[]);
        self.wall(Runs::South, 6.0, 3.7, DEEP - HALF, &[Hole { high: 2.4, ..door(4.3, 6.5) }]);
        self.slab(v(0.0, -0.12, 3.6), v(WIDE, 0.0, DEEP), 0x9a744c, Look::Boards);
        self.slab(v(0.0, -0.12, 0.0), v(4.0, 0.0, 3.6), 0x9a744c, Look::Boards);
        self.slab(v(4.0, -0.12, 0.0), v(6.4, 0.0, 3.6), 0x8f979b, Look::Tiles);
        self.slab(v(6.4, -0.12, 0.0), v(WIDE, 0.0, 3.6), 0x9a744c, Look::Boards);
        self.slab(v(-HALF, HIGH, -HALF), v(WIDE + HALF, HIGH + 0.2, DEEP + HALF), CEILING, Look::Plaster);
        // A flat roof with a dark edge, and what keeps the building cool.
        let (w, n, e, s) = (-0.24, -0.24, WIDE + 0.24, DEEP + 0.24);
        let top = HIGH + 0.2;
        let edge = self.roof.entry(Look::Paint).or_default();
        for (lo, hi) in [(v(w, top - 0.12, n), v(e, top + 0.16, n + 0.2)), (v(w, top - 0.12, s - 0.2), v(e, top + 0.16, s)), (v(w, top - 0.12, n), v(w + 0.2, top + 0.16, s)), (v(e - 0.2, top - 0.12, n), v(e, top + 0.16, s))] {
            edge.block(lo, hi, hex(DARK), 0.006, false);
        }
        edge.block(v(2.0, top, 2.0), v(3.6, top + 0.9, 3.0), hex(0xb7bbbb), 0.02, false);
        self.roof.entry(Look::Stone).or_default().block(v(w, top, n), v(e, top + 0.03, s), hex(0x8b8a86), 0.0, false);
    }

    /// The same units as in the house with the garden, and a table to eat at.
    fn flat_kitchen(&mut self) {
        let mut units = Self::empty();
        units.units();
        self.join(units, FLAT_KITCHEN);
        let mut table = Self::empty();
        table.dining();
        self.join(table, v(-7.7, 0.0, -1.45));
        self.picture(v(3.0, 1.6, 3.7), 0.0, 0.5, 0.64, 0xd9c8a4, 0x3d5163);
    }

    fn flat_living(&mut self) {
        self.put(v(8.2, 0.0, 4.5), v(10.5, 0.014, 6.4), 0xffffff, Look::Rug, Is::Flat);
        // A sofa with its back to the study.
        let (w, e, n) = (8.3, 10.5, 3.76);
        self.cushion(v(w + 0.05, 0.12, n + 0.05), v(e - 0.05, 0.3, n + 0.88), NAVY, Look::Cloth, 0.03, Is::Solid);
        self.cushion(v(w, 0.1, n), v(e, 0.76, n + 0.22), NAVY, Look::Cloth, 0.05, Is::Solid);
        for x in [w, e - 0.2] {
            self.cushion(v(x, 0.1, n), v(x + 0.2, 0.58, n + 0.9), NAVY, Look::Cloth, 0.05, Is::Solid);
        }
        let middle = (w + e) * 0.5;
        for (a, b) in [(w + 0.21, middle - 0.005), (middle + 0.005, e - 0.21)] {
            self.cushion(v(a, 0.28, n + 0.2), v(b, 0.45, n + 0.9), NAVY, Look::Cloth, 0.055, Is::Solid);
            self.cushion(v(a, 0.44, n + 0.15), v(b, 0.8, n + 0.34), NAVY, Look::Cloth, 0.07, Is::Air);
        }
        for (x, colour) in [(w + 0.42, MUSTARD), (e - 0.45, LINEN)] {
            let s = self.of(Look::Cloth);
            s.stand = Stand::turned(v(x, 0.63, n + 0.42), 0.15, -0.35);
            s.block(v(-0.2, -0.19, -0.055), v(0.2, 0.19, 0.055), hex(colour), 0.054, true);
            s.stand = Stand::HERE;
        }
        self.table(8.85, 5.15, 9.95, 5.7, 0.4, WALNUT, 0.035, 0.045);
        self.picture(v(9.4, 1.65, 3.7), 0.0, 0.95, 0.65, 0x31475a, 0xd08a4c);
        // Places for plants: a long low board under the south window, and open shelves by the kitchen.
        self.put(v(8.6, 0.46, 7.04), v(10.84, 0.5, 7.46), OAK, Look::Wood, Is::Solid);
        for x in [8.66, 9.7, 10.72] {
            self.put(v(x, 0.0, 7.08), v(x + 0.06, 0.46, 7.42), OAK, Look::Wood, Is::Slight);
        }
        self.shelves(6.12, 6.62, 6.42, 7.44, 1.5, 3, WALNUT);
    }

    fn flat_bedroom(&mut self) {
        self.bed([1.95, 3.5], 2.25, 2, NAVY);
        for w in [1.56, 3.54] {
            self.table(w, 0.28, w + 0.34, 0.66, 0.5, WALNUT, 0.03, 0.035);
        }
        // A wardrobe at the foot of the bed.
        self.put(v(2.35, 0.06, 2.98), v(3.86, 2.05, 3.47), 0xe3dccd, Look::Paint, Is::Solid);
        for (a, b) in [(2.37, 3.1), (3.11, 3.84)] {
            self.put(v(a, 0.1, 2.962), v(b, 2.01, 2.982), 0xefe9dc, Look::Paint, Is::Slight);
        }
        for x in [3.03, 3.16] {
            self.put(v(x, 0.95, 2.935), v(x + 0.014, 1.2, 2.962), BRASS, Look::Metal, Is::Air);
        }
        // A bench in the light of the west window.
        self.put(v(0.13, 0.46, 0.35), v(0.5, 0.5, 2.35), PINE, Look::Wood, Is::Solid);
        for z in [0.4, 2.24] {
            self.put(v(0.16, 0.0, z), v(0.47, 0.46, z + 0.06), PINE, Look::Wood, Is::Slight);
        }
        self.put(v(0.75, 0.0, 0.7), v(1.5, 0.012, 2.3), 0xffffff, Look::Rug, Is::Flat);
    }

    fn flat_bathroom(&mut self) {
        const TILE: u32 = 0x5f7f86;
        let mut basin = Self::empty();
        basin.basin();
        self.join(basin, v(-1.6, 0.0, 0.0));
        // The shower: a tray, tiles up the walls behind it, and a low wall towards the room.
        let [lo, hi] = SHOWER;
        self.put(lo, hi.with_y(0.05), WHITE, Look::Glaze, Is::Flat);
        self.put(v(4.1, 0.0, 0.1), v(hi.x, 2.25, 0.114), TILE, Look::Tiles, Is::Air);
        self.put(v(4.1, 0.0, 0.1), v(4.114, 2.25, hi.z), TILE, Look::Tiles, Is::Air);
        self.put(v(hi.x, 0.0, 0.1), v(hi.x + 0.08, 1.15, hi.z), TILE, Look::Tiles, Is::Solid);
        self.put(v(hi.x - 0.01, 1.15, 0.1), v(hi.x + 0.09, 1.18, hi.z + 0.01), WHITE, Look::Glaze, Is::Slight);
        self.of(Look::Metal).lathe(v(SHOWER_HEAD.x, 0.05, SHOWER_HEAD.z), &[(0.0, 0.003), (0.035, 0.003), (0.04, 0.0)], hex(STEEL), 24);
        let wall = v(4.114, 0.0, SHOWER_HEAD.z);
        let pipe = [wall + v(0.02, 1.05, 0.0), wall + v(0.02, 2.1, 0.0), wall + v(0.06, 2.16, 0.0), SHOWER_HEAD.with_y(2.16), SHOWER_HEAD + Vec3::Y * 0.02];
        self.of(Look::Metal).tube(&pipe, 12, None, |_| 0.011, |_| hex(STEEL));
        self.of(Look::Metal).lathe(SHOWER_HEAD, &[(0.0, 0.0), (0.11, 0.0), (0.112, 0.012), (0.03, 0.03), (0.0, 0.03)], hex(STEEL), 32);
        self.of(Look::Metal).lathe(wall + v(0.02, 1.0, 0.0), &[(0.0, 0.0), (0.03, 0.0), (0.03, 0.06), (0.0, 0.06)], hex(STEEL), 20);
        // A board for plants that like it damp.
        self.put(v(4.1, 1.25, 1.75), v(4.34, 1.285, 3.0), OAK, Look::Wood, Is::Solid);
        self.put(v(4.9, 0.0, 1.55), v(5.55, 0.012, 2.35), 0xb9c8c6, Look::Cloth, Is::Flat);
    }

    /// The same desk as in the office of the house, and the racks.
    fn study(&mut self) {
        let mut desk = Self::empty();
        desk.desk();
        self.join(desk, Site::Apartment.desk() - Site::Apartment.origin());
        self.put(v(8.5, 0.0, 1.5), v(10.2, 0.013, 2.7), 0xffffff, Look::Rug, Is::Flat);
        self.racks([[6.6, 0.12, 8.5, 0.52], [10.46, 0.5, 10.88, 2.5]], [8.7, 0.14]);
        self.picture(v(6.5, 1.55, 1.7), FRAC_PI_2, 0.5, 0.66, 0xb9a06a, 0x31475a);
    }

    /// A deck of boards before the door, with the lift that parcels come up in, and lights on a string over it.
    fn flat_deck(&mut self) {
        self.slab(v(0.0, -0.12, DEEP + HALF), v(DECK_EAST, 0.0, DECK_SOUTH), 0x8d7358, Look::Boards);
        self.doorways.push(Doorway { lo: Vec2::new(6.2, DECK_SOUTH - 0.7), hi: Vec2::new(8.8, DECK_SOUTH + 0.6) });
        self.put(v(6.95, 0.0, 7.85), v(8.05, 0.016, 8.45), 0x54483a, Look::Cloth, Is::Flat);
        let (lo, hi) = (v(DECK_EAST, LOW, DEEP + HALF), v(13.5, 2.75, DECK_SOUTH));
        self.slab(lo, hi, BRICK, Look::Terracotta);
        self.put(v(lo.x - 0.06, 2.75, lo.z - 0.0), v(hi.x + 0.06, 2.85, hi.z + 0.06), COPING, Look::Stone, Is::Slight);
        // Its two doors of steel, a frame around them, and a button that glows a little.
        let x = lo.x;
        for (a, b) in [(8.36, 8.795), (8.805, 9.24)] {
            self.put(v(x - 0.012, 0.01, a), v(x, 2.05, b), STEEL, Look::Metal, Is::Air);
        }
        for (low, high, a, b) in [(0.0, 2.14, 8.27, 8.355), (0.0, 2.14, 9.245, 9.33), (2.055, 2.14, 8.27, 9.33)] {
            self.put(v(x - 0.03, low, a), v(x, high, b), DARK, Look::Metal, Is::Air);
        }
        self.put(v(x - 0.014, 1.0, 9.42), v(x, 1.2, 9.5), STEEL, Look::Metal, Is::Air);
        self.of(Look::Paint).ball(v(x - 0.014, 1.1, 9.46), 0.015, hex(0xe0a94a), 12, 0.6);
        // A table and two stools for pots.
        self.table(1.0, 7.85, 2.9, 8.4, 0.72, OAK, 0.04, 0.05);
        self.stool(0.55, 9.3, 0.42, 0.2, PINE);
        self.stool(3.6, 8.1, 0.42, 0.2, PINE);
        for x in POLES {
            self.put(v(x - 0.03, 0.0, DECK_SOUTH - 0.13), v(x + 0.03, 2.62, DECK_SOUTH - 0.07), DARK, Look::Metal, Is::Slight);
        }
    }

    /// What is laid out on the roof: a lawn, a path, a round place with a bowl for a fire, and a wall around it.
    fn roof_garden(&mut self) {
        let mut y = Yard::plain(61);
        let [w, n, e, s] = Site::Apartment.fence();
        let corner = Site::Apartment.origin();
        let (w, e) = (w - corner.x, e - corner.x);
        y.solids.push((v(w, LOW - 1.0, n), v(e, LOW, s)));
        // The lawn, in pieces so that its light can vary.
        const PIECES: u32 = 22;
        let g = y.pile.entry(Look::Grass).or_default();
        for j in 0..=PIECES {
            for i in 0..=PIECES {
                let p = v(w + (e - w) * i as f32 / PIECES as f32, LOW, n + (s - n) * j as f32 / PIECES as f32);
                g.point(p, Vec3::Y, Vec2::new(p.x, p.z), Vec3::X, hex(if i % 2 == 0 { 0x6c9440 } else { 0x749c46 }));
            }
        }
        for j in 0..PIECES {
            for i in 0..PIECES {
                let a = j * (PIECES + 1) + i;
                g.quad(a, a + 1, a + PIECES + 2, a + PIECES + 1);
            }
        }
        parapet(&mut y, [w, n, e, s]);
        y.step(v(6.2, LOW, DECK_SOUTH), v(8.8, LOW + 0.09, DECK_SOUTH + 0.4));
        for i in 0..2 {
            y.flagstone(Vec2::new(7.45 + i as f32 * 0.12, 10.72 + i as f32 * 0.66), 0.34, i as f32 * 1.3);
        }
        let fire = Vec2::new(FIRE_BOWL.x, FIRE_BOWL.z);
        y.round_paving(fire, &[0.5, 1.05, 1.6, 2.1]);
        // The bowl for the fire, of iron on a foot of stone.
        let foot = v(fire.x, LOW, fire.y);
        y.pile.entry(Look::Stone).or_default().lathe(foot, &[(0.28, 0.0), (0.24, 0.05), (0.2, 0.26), (0.0, 0.26)], hex(COPING), 32);
        y.pile.entry(Look::Metal).or_default().lathe(foot, &[(0.1, 0.24), (0.34, 0.32), (0.46, 0.46), (0.44, 0.46), (0.3, 0.36), (0.0, 0.34)], hex(DARK), 40);
        let mut dice = Dice::new(9);
        for i in 0..9 {
            let (sin, cos) = (i as f32 * 2.4).sin_cos();
            let far = 0.07 + 0.022 * i as f32;
            y.pile.entry(Look::Stone).or_default().ball(foot + v(cos * far, 0.38, sin * far), 0.06, hex(0x4b4744) * (0.8 + dice.roll() * 0.4), 10, 0.75);
        }
        y.solids.push((foot - v(0.42, 0.0, 0.42), foot + v(0.42, 0.46, 0.42)));
        // Two benches that face one another over it.
        for side in [-1.0, 1.0] {
            let x = fire.x + side * 1.72;
            for k in 0..3 {
                let a = x - 0.2 + k as f32 * 0.14;
                y.pile.entry(Look::Wood).or_default().block(v(a, LOW + 0.4, fire.y - 0.8), v(a + 0.12, LOW + 0.44, fire.y + 0.8), hex(0x9a6f47), 0.006, false);
            }
            for z in [-0.6, 0.5] {
                y.pile.entry(Look::Metal).or_default().block(v(x - 0.19, LOW + 0.04, fire.y + z), v(x + 0.2, LOW + 0.4, fire.y + z + 0.06), hex(DARK), 0.004, false);
            }
            y.solids.push((v(x - 0.2, LOW, fire.y - 0.8), v(x + 0.22, LOW + 0.44, fire.y + 0.8)));
        }
        for (x, z) in [(-4.2, -2.7), (15.2, -2.7), (-4.2, 15.7), (15.2, 15.7)] {
            y.cypress(Vec2::new(x, z), 2.5);
        }
        for at in [Vec2::new(6.0, 10.4), Vec2::new(9.1, 10.4), Vec2::new(5.3, 15.4), Vec2::new(9.9, 15.4)] {
            y.lantern(at);
        }
        // The string of lights, from pole to pole, a little slack.
        for pair in POLES.windows(2) {
            const BULBS: usize = 9;
            let on = |t: f32| v(pair[0] + (pair[1] - pair[0]) * t, 2.58 - (t * PI).sin() * 0.2, DECK_SOUTH - 0.1);
            let way: Vec<Vec3> = (0..=18).map(|i| on(i as f32 / 18.0)).collect();
            y.pile.entry(Look::Paint).or_default().tube(&way, 6, None, |_| 0.006, |_| hex(BLACK));
            y.lights.extend((0..BULBS).map(|i| on((i as f32 + 0.5) / BULBS as f32) - Vec3::Y * 0.035));
        }
        self.settle_into(y, Room::FlatDeck);
        self.standpipe(Vec2::new(10.7, 10.15), Vec2::new(0.0, 0.17));
    }
}

/// Where the poles stand that the string of lights hangs from.
const POLES: [f32; 4] = [0.1, 3.85, 6.05, 11.45];

/// The wall around the roof, with a rail on it.
fn parapet(y: &mut Yard, [w, n, e, s]: [f32; 4]) {
    const THICK: f32 = 0.12;
    const WALL: f32 = 0.62;
    const RAIL: f32 = 1.02;
    for (lo, hi) in [(v(w, LOW, s - THICK), v(e, WALL, s + THICK)), (v(w, LOW, n - THICK), v(e, WALL, n + THICK)), (v(w - THICK, LOW, n - THICK), v(w + THICK, WALL, s + THICK)), (v(e - THICK, LOW, n - THICK), v(e + THICK, WALL, s + THICK))] {
        y.pile.entry(Look::Terracotta).or_default().block(lo, hi, hex(BRICK), 0.0, false);
        let over = v(0.04, 0.0, 0.04);
        y.pile.entry(Look::Stone).or_default().block(lo.with_y(WALL) - over, hi.with_y(WALL + 0.06) + over, hex(COPING), 0.008, false);
        y.solids.push((lo, hi.with_y(LOW + 1.25)));
        let (a, b) = (lo.midpoint(hi), hi - lo);
        let half = if b.x > b.z { v(b.x * 0.5, 0.0, 0.0) } else { v(0.0, 0.0, b.z * 0.5) };
        let (from, to) = ((a - half).with_y(0.0), (a + half).with_y(0.0));
        let metal = y.pile.entry(Look::Metal).or_default();
        metal.tube(&[from + Vec3::Y * RAIL, to + Vec3::Y * RAIL], 10, None, |_| 0.024, |_| hex(DARK));
        let posts = (from.distance(to) / 1.6).round() as usize;
        for i in 0..=posts {
            let p = from.lerp(to, i as f32 / posts as f32);
            metal.tube(&[p + Vec3::Y * WALL, p + Vec3::Y * RAIL], 8, None, |_| 0.014, |_| hex(DARK));
        }
    }
    // The building that all of it stands on.
    y.pile.entry(Look::Terracotta).or_default().block(v(w - THICK, STREET, n - THICK), v(e + THICK, LOW - 0.02, s + THICK), hex(BRICK), 0.0, false);
}

/// Streets with houses, lower ones close by and towers far off, as far as one sees.
fn city() -> City {
    /// From the middle of one block to the next, and how many of them there are to each side.
    const BLOCK: f32 = 14.5;
    const SIDE: i32 = 6;
    /// What is further off than that is behind the sky.
    const REACH: f32 = 82.0;
    let mut c = City::default();
    let mut dice = Dice::new(2024);
    let middle = Vec2::new(5.5, 6.5);
    c.houses.entry(Look::Stone).or_default().lathe(v(middle.x, STREET, middle.y), &[(REACH + 4.0, 0.0), (0.0, 0.001)], hex(0x4a4b4d), 64);
    for j in -SIDE..=SIDE {
        for i in -SIDE..=SIDE {
            let at = middle + Vec2::new(i as f32, j as f32) * BLOCK + Vec2::new(dice.roll() - 0.5, dice.roll() - 0.5) * 1.6;
            let half = Vec2::new(4.3 + dice.roll() * 1.5, 4.3 + dice.roll() * 1.5);
            let far = at.distance(middle);
            // (Its own building is wider than one block.)
            if far + half.length() > REACH || (i.abs() <= 1 && j.abs() <= 1 && (at - middle).abs().cmplt(half + Vec2::splat(13.5)).all()) {
                continue;
            }
            // Low roofs to look out over, and high ones behind them; fewer in the south, where the sun is.
            let open = if j > 0 && i.abs() <= j { 0.55 } else { 1.0 };
            let top = -19.0 + dice.roll() * 13.0 + smooth((far - 24.0) / 40.0) * (9.0 + dice.roll().powi(2) * 34.0) * open;
            block_of(&mut c, &mut dice, at, half, top, middle);
        }
    }
    c
}

/// One of its houses: walls, rows of windows on the sides that are seen from here, and what stands on its roof.
fn block_of(c: &mut City, dice: &mut Dice, at: Vec2, half: Vec2, top: f32, seen_from: Vec2) {
    const FLOOR: f32 = 3.1;
    /// So many windows are lit at night.
    const AWAKE: f32 = 0.34;
    /// Lower down the streets are too narrow to look into.
    const SEEN: f32 = 26.0;
    let front = hex(FRONTS[(dice.roll() * FRONTS.len() as f32) as usize % FRONTS.len()]) * (0.85 + dice.roll() * 0.25);
    let walls = if dice.roll() < 0.5 { Look::Terracotta } else { Look::Plaster };
    c.houses.entry(walls).or_default().block(v(at.x - half.x, STREET, at.y - half.y), v(at.x + half.x, top, at.y + half.y), front, 0.0, false);
    c.houses.entry(Look::Stone).or_default().block(v(at.x - half.x - 0.15, top, at.y - half.y - 0.15), v(at.x + half.x + 0.15, top + 0.5, at.y + half.y + 0.15), front * 0.8 + Vec3::splat(0.06), 0.0, false);
    let glass = hex(0x33475a) * (0.8 + dice.roll() * 0.4);
    let (wide, high) = (0.55 + dice.roll() * 0.5, 0.75 + dice.roll() * 0.35);
    let toward = seen_from - at;
    for (out, along, off, long) in [(Vec2::new(toward.x.signum(), 0.0), Vec2::Y, half.x, half.y), (Vec2::new(0.0, toward.y.signum()), Vec2::X, half.y, half.x)] {
        // (A side that is looked at from behind it has nothing to show.)
        if toward.dot(out) < off {
            continue;
        }
        let columns = (long * 2.0 / 2.1) as i32;
        for row in 0..((top - STREET).min(SEEN) / FLOOR) as i32 {
            for column in 0..columns {
                let t = (column as f32 + 0.5) / columns as f32 * 2.0 - 1.0;
                let p = at + out * (off + 0.05) + along * t * (long - 0.3);
                let foot = v(p.x, top - 1.9 - row as f32 * FLOOR, p.y);
                let side = v(along.x, 0.0, along.y) * wide;
                let corners = [foot - side - Vec3::Y * high, foot + side - Vec3::Y * high, foot + side + Vec3::Y * high, foot - side + Vec3::Y * high];
                let normal = v(out.x, 0.0, out.y);
                let pane = |s: &mut Shape, by: f32, colour: Vec3| {
                    let q = corners.map(|p| s.point(p + normal * by, normal, Vec2::new(p.x + p.z, p.y), side, colour));
s.quad(q[0], q[1], q[2], q[3]);
                };
                pane(c.houses.entry(Look::Glaze).or_default(), 0.0, glass);
                if dice.roll() < AWAKE {
                    let warm = Vec3::new(1.0, 0.68, 0.34).lerp(Vec3::new(0.75, 0.85, 1.0), if dice.roll() < 0.2 { 1.0 } else { 0.0 });
                    pane(&mut c.lit, 0.04, warm * (0.25 + dice.roll() * 0.65));
                }
            }
        }
    }
    // A tank for water on legs, or the house of a lift, and now and then a mast.
    let roof = v(at.x + (dice.roll() - 0.5) * half.x, top + 0.5, at.y + (dice.roll() - 0.5) * half.y);
    if dice.roll() < 0.4 {
        for (x, z) in [(-0.8, -0.8), (0.8, -0.8), (-0.8, 0.8), (0.8, 0.8)] {
            c.houses.entry(Look::Metal).or_default().block(roof + v(x - 0.08, 0.0, z - 0.08), roof + v(x + 0.08, 1.9, z + 0.08), hex(DARK), 0.0, false);
        }
        c.houses.entry(Look::Wood).or_default().lathe(roof, &[(0.0, 1.9), (1.25, 1.9), (1.25, 4.1), (0.0, 5.1)], hex(0x6f5540), 20);
    } else {
        c.houses.entry(Look::Plaster).or_default().block(roof - v(1.3, 0.0, 1.1), roof + v(1.3, 2.3, 1.1), front * 0.9, 0.0, false);
    }
    if top > 12.0 {
        c.houses.entry(Look::Metal).or_default().tube(&[roof, roof + Vec3::Y * 7.0], 6, None, |t| 0.12 * (1.0 - t * 0.7), |_| hex(0x8b8f92));
    }
}
