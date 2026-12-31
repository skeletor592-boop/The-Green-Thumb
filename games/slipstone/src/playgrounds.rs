//! Open maps: skateparks, big floors, towers, pillars. No track to follow, so each lays its
//! pieces round a middle, and the pilot's route is only one way of many.

use super::*;

type At = [i32; 3];

/// A map with nothing but its start, facing ahead. Everything is placed from there:
/// right, up, ahead.
fn yard(name: &'static str, hint: &'static str) -> Track {
    let mut t = Track::new(name, hint);
    // (No starting pad: these begin on a floor.)
    t.pieces.pop();
    t.route.clear();
    t.at = IVec3::ZERO;
    t
}

impl Track {
    /// A piece turned `rot` quarters to the left.
    fn turned(&mut self, kind: Kind, at: At, rot: u8, p: &[i32]) -> &mut Self {
        let before = std::mem::replace(&mut self.rot, 0);
        self.put(kind, at, p);
        self.pieces.last_mut().unwrap().rot = rot;
        self.rot = before;
        self
    }

    /// A block by its top: from one corner to the other, right and ahead.
    fn slab(&mut self, [x0, x1]: [i32; 2], top: i32, [z0, z1]: [i32; 2], tall: i32) -> &mut Self {
        // (No piece is longer than eighty.)
        let cut = |a: i32, b: i32| {
            let parts = (b - a + 79) / 80;
            (0..parts).map(move |i| (a + (b - a) * i / parts / 2 * 2, if i + 1 == parts { b } else { a + (b - a) * (i + 1) / parts / 2 * 2 }))
        };
        for (xa, xb) in cut(x0, x1) {
            for (za, zb) in cut(z0, z1) {
                self.put(Kind::Box, [(xa + xb) / 2, top, (za + zb) / 2], &[xb - xa, tall, zb - za]);
            }
        }
        self
    }

    fn gems(&mut self, at: &[At]) -> &mut Self {
        for g in at {
            self.gem(*g);
        }
        self
    }

    fn go(&mut self, speed: f32, act: Act, at: &[At]) -> &mut Self {
        self.speed = speed;
        for a in at {
            self.way_at(*a, act);
        }
        self
    }

    /// The line, and the way through it.
    fn line(&mut self, at: At, rot: u8, wide: i32) -> &mut Self {
        self.turned(Kind::Goal, at, rot, &[wide]);
        self
    }

    fn done(&mut self, world: u8) -> Entry {
        let level = Level { name: self.name.into(), author: "OPNIX".into(), world, hint: self.hint.into(), par: 0, laws: Default::default(), pieces: std::mem::take(&mut self.pieces) };
        Entry { level, route: std::mem::take(&mut self.route) }
    }
}

/// A street park: quarter-pipes all round, things to roll over in the middle.
pub fn plaza() -> Entry {
    let mut t = yard("THE PLAZA", "A skatepark. Ten gems, any order. Use the walls to turn round.");
    t.skin = Skin::Stone;
    t.slab([-60, 60], 0, [-10, 110], 1);
    t.skin = Skin::Accent;
    for x in [-40, 0, 40] {
        t.turned(Kind::Kicker, [x, 0, 100], 0, &[10, 40, 88]);
    }
    for z in [10, 50, 90] {
        t.turned(Kind::Kicker, [50, 0, z], 3, &[10, 40, 88]);
        t.turned(Kind::Kicker, [-50, 0, z], 1, &[10, 40, 88]);
    }
    t.skin = Skin::Wall;
    t.slab([-68, 68], 10, [110, 118], 11).slab([60, 68], 10, [-10, 110], 11).slab([-68, -60], 10, [-10, 110], 11).slab([-60, 60], 3, [-12, -10], 4);
    // The box in the middle: up one side, down the other.
    t.skin = Skin::Wood;
    t.turned(Kind::Ramp, [0, 0, 34], 0, &[20, 5, 12]).slab([-10, 10], 5, [46, 58], 5).turned(Kind::Ramp, [0, 0, 70], 2, &[20, 5, 12]);
    t.put(Kind::Dome, [30, 0, 30], &[12, 4]);
    t.put(Kind::Dome, [-30, 0, 30], &[12, 4]);
    t.put(Kind::Wave, [-30, 0, 56], &[16, 0, 36, 3, 3]);
    t.put(Kind::Disc, [30, 1, 74], &[13, 1]);
    t.put(Kind::Disc, [30, 2, 74], &[8, 1]);
    t.put(Kind::Rails, [17, 2, 40], &[24, 0, 0]);
    t.put(Kind::Rails, [-17, 2, 40], &[24, 0, 0]);
    t.relic([-17, 3, 52]);
    t.gems(&[[30, 4, 30], [-30, 4, 30], [0, 5, 52], [57, 3, 52], [-57, 3, 52], [30, 2, 74], [44, 0, 92], [-44, 0, 92], [0, 3, 107], [-30, 3, 62]]);
    t.line([0, 0, 86], 0, 12);
    t.go(12.0, Act::Roll, &[[30, 4, 30], [48, 0, 47]]).go(12.0, Act::Fly, &[[57, 3, 52]]).go(10.0, Act::Roll, &[[44, 0, 62], [30, 2, 74], [44, 0, 92], [12, 0, 98]]);
    t.go(12.0, Act::Fly, &[[0, 3, 107]]).go(11.0, Act::Roll, &[[-20, 0, 94], [-44, 0, 92], [-30, 0, 94], [-30, 3, 62], [-46, 0, 54]]);
    t.go(12.0, Act::Fly, &[[-57, 3, 52]]).go(11.0, Act::Roll, &[[-40, 0, 40], [-30, 4, 30], [-10, 0, 24], [0, 0, 30], [0, 5, 52], [0, 0, 72], [0, 0, 86], [0, 0, 94]]);
    t.done(0)
}

/// Six empty pools, lip to lip.
pub fn deep_end() -> Entry {
    let mut t = yard("DEEP END", "Six empty pools. The way out of each is the speed you came in with.");
    t.skin = Skin::Track;
    t.slab([-7, 7], 0, [-10, 6], 1);
    let pools = [[0, 0, 26], [0, 0, 76], [50, 0, 76], [50, 0, 26], [100, 0, 26], [100, 0, 76]];
    for (n, at) in pools.into_iter().enumerate() {
        t.skin = if n % 2 == 0 { Skin::Accent } else { Skin::Track };
        t.put(Kind::Bowl, at, &[20, 8]);
        t.gem([at[0], -8, at[2]]);
    }
    t.skin = Skin::Wall;
    for at in [[0, 0, 51], [50, 0, 51], [100, 0, 51]] {
        t.put(Kind::Box, at, &[14, 1, 10]);
    }
    for at in [[25, 0, 76], [75, 0, 26], [25, 0, 26], [75, 0, 76]] {
        t.put(Kind::Box, at, &[10, 1, 14]);
    }
    // A high road over the middle, for the relic.
    t.put(Kind::Box, [50, 3, 51], &[6, 3, 6]);
    t.relic([50, 3, 51]);
    t.skin = Skin::Accent;
    t.slab([90, 110], 0, [96, 116], 1);
    t.line([100, 0, 106], 0, 12);
    t.go(14.0, Act::Roll, &[[0, 0, 6], [0, -8, 26], [0, 0, 46], [0, 0, 56]]);
    t.go(9.0, Act::Roll, &[[0, -8, 76]]).go(15.0, Act::Roll, &[[20, 0, 76], [30, 0, 76]]).go(9.0, Act::Roll, &[[50, -8, 76]]).go(15.0, Act::Roll, &[[50, 0, 56], [50, 0, 46]]);
    t.go(9.0, Act::Roll, &[[50, -8, 26]]).go(15.0, Act::Roll, &[[70, 0, 26], [80, 0, 26]]).go(9.0, Act::Roll, &[[100, -8, 26]]).go(15.0, Act::Roll, &[[100, 0, 46], [100, 0, 56], [100, -8, 76], [100, 0, 96], [100, 0, 116]]);
    t.done(2)
}

/// Columns going up and down, as far as you can see.
pub fn pillar_forest() -> Entry {
    let mut t = yard("PILLAR FOREST", "They all rise and fall. Hop when the next one is level with you.");
    t.skin = Skin::Accent;
    t.slab([-12, 12], 0, [-12, 6], 1);
    let spot = |i: i32, j: i32| [(i - 3) * 14, 0, 14 + j * 14];
    let mut which = [[0; 7]; 7];
    for j in 0..7 {
        for i in 0..7 {
            if (i, j) == (3, 2) {
                // One that stands still, to come back to.
                t.skin = Skin::Accent;
                t.put(Kind::Box, spot(i, j), &[12, 60, 12]);
                which[j as usize][i as usize] = t.last();
                t.turned(Kind::Check, spot(i, j), 3, &[10]);
                continue;
            }
            t.skin = [Skin::Stone, Skin::Track, Skin::Wall][((i + j) % 3) as usize];
            let rise = 3 + (i * 5 + j * 3) % 4;
            t.put(Kind::Pillar, spot(i, j), &[12, 12, rise, 60, 44 + (i * 7 + j * 11) % 5 * 6, (i * 13 + j * 17) % 40]);
            which[j as usize][i as usize] = t.last();
        }
    }
    // Gems float where a pillar lifts you to them.
    let path = [(3, 0), (2, 0), (1, 0), (1, 1), (1, 2), (2, 2), (3, 2), (4, 2), (5, 2), (5, 3), (5, 4), (4, 4), (3, 4), (2, 4), (1, 4), (1, 5), (1, 6), (2, 6), (3, 6)];
    for (i, j) in [(1, 0), (1, 2), (5, 2), (5, 4), (3, 4), (1, 4), (1, 6)] {
        let [x, _, z] = spot(i, j);
        t.gem([x, 2, z]);
    }
    let [x, _, z] = spot(6, 0);
    t.relic([x, 3, z]);
    t.skin = Skin::Accent;
    t.slab([-12, 12], 2, [106, 132], 1);
    t.line([0, 2, 122], 0, 12);
    t.go(2.5, Act::Step(which[0][3]), &[[0, 0, 3]]);
    for (n, (i, j)) in path.into_iter().enumerate() {
        let act = path.get(n + 1).map_or(Act::Roll, |(i, j)| Act::Step(which[*j as usize][*i as usize]));
        t.go(2.5, act, &[spot(i, j)]);
    }
    t.act(Act::Jump);
    t.go(8.0, Act::Roll, &[[0, 2, 112]]).go(16.0, Act::Roll, &[[0, 2, 122], [0, 2, 130]]);
    t.done(4)
}

/// Three floors, ramps between them, and a lift for those who find it.
pub fn car_park() -> Entry {
    let mut t = yard("CAR PARK", "Three floors, three gems on each. The ramps are outside; the lift is at the back.");
    t.skin = Skin::Metal;
    for (n, y) in [0, 14, 28].into_iter().enumerate() {
        t.slab([-30, 30], y, [-10, 60], 1);
        // Kerbs, open where the ramps come in.
        t.skin = Skin::Wall;
        t.slab([-30, 30], y + 2, [-11, -10], 3);
        t.slab([-30, -6], y + 2, [60, 61], 3).slab([6, 30], y + 2, [60, 61], 3);
        if n < 2 {
            for (x, z) in [(-20, 8), (20, 8), (-20, 44), (20, 44)] {
                t.put(Kind::Box, [x, y + 13, z], &[3, 13, 3]);
            }
        }
        t.skin = Skin::Metal;
    }
    t.skin = Skin::Accent;
    t.turned(Kind::Hill, [37, 0, 8], 0, &[14, 14, 34]).slab([30, 44], 14, [42, 56], 1).slab([30, 44], 0, [-8, 8], 1);
    t.turned(Kind::Hill, [-37, 14, 46], 2, &[14, 14, 34]).slab([-44, -30], 28, [-2, 12], 1).slab([-44, -30], 14, [46, 60], 1);
    t.put(Kind::Lift, [0, 0, 67], &[12, 12, 28, 40, 15, 0]);
    // Parked: crates to weave between, and a car crusher minding one of them.
    t.skin = Skin::Wood;
    for (x, y, z) in [(-8, 0, 20), (10, 0, 30), (-12, 0, 40), (8, 14, 14), (-6, 14, 30), (10, 14, 40), (-12, 28, 34), (12, 28, 20)] {
        t.put(Kind::Box, [x, y + 4, z], &[8, 4, 6]);
    }
    t.put(Kind::Spinner, [0, 14, 50], &[12, 50, 2, 0]);
    t.gems(&[[-24, 0, 50], [0, 0, 32], [24, 0, 20], [24, 14, 52], [0, 14, 22], [-24, 14, 10], [-24, 28, 24], [0, 28, 40], [24, 28, 50]]);
    t.relic([-8, 4, 20]);
    t.line([0, 28, 6], 2, 12);
    t.go(11.0, Act::Roll, &[[-20, 0, 26], [-24, 0, 50], [0, 0, 42], [0, 0, 32], [24, 0, 20], [28, 0, 0], [37, 0, 2]]).go(14.0, Act::Roll, &[[37, 14, 46]]);
    t.go(10.0, Act::Roll, &[[24, 14, 52], [20, 14, 26], [0, 14, 22], [-24, 14, 10], [-24, 14, 40], [-28, 14, 54], [-37, 14, 52]]).go(14.0, Act::Roll, &[[-37, 28, 6]]);
    t.go(11.0, Act::Roll, &[[-24, 28, 10], [-24, 28, 24], [-24, 28, 40], [0, 28, 40], [24, 28, 50], [22, 28, 32], [0, 28, 24], [0, 28, 6], [0, 28, -2]]);
    t.done(1)
}

/// Three great half-pipes side by side.
pub fn vert() -> Entry {
    let mut t = yard("VERT", "Three half-pipes. Carve up one wall, then the other, and never stop.");
    t.skin = Skin::Stone;
    t.slab([-22, 110], 0, [-24, 0], 1).slab([-22, 110], 0, [80, 104], 1);
    for (n, x) in [0, 44, 88].into_iter().enumerate() {
        t.skin = if n == 1 { Skin::Accent } else { Skin::Track };
        t.put(Kind::Pipe, [x, 0, 0], &[20, 80, 0]);
    }
    t.skin = Skin::Wall;
    for x in [-22, 22, 66, 110] {
        t.slab([x - 2, x + 2], 17, [0, 80], 2);
    }
    t.slab([-22, 110], 6, [104, 106], 7).slab([-22, 110], 6, [-26, -24], 7);
    t.relic([22, 17, 40]);
    // Up one wall and then the other.
    let carve = |x: i32, side: i32, z: i32| [x + side * 13, 5, z];
    let gems = [carve(0, 1, 20), carve(0, -1, 42), carve(0, 1, 64), carve(44, 1, 60), carve(44, -1, 38), carve(44, 1, 16), carve(88, 1, 20), carve(88, -1, 42), carve(88, 1, 64)];
    t.gems(&gems);
    t.line([88, 0, 94], 0, 14);
    t.go(13.0, Act::Roll, &[[0, 0, 2]]).go(13.0, Act::Fly, &gems[..3]).go(12.0, Act::Roll, &[[6, 0, 86], [40, 0, 90], [44, 0, 78]]);
    t.go(13.0, Act::Fly, &gems[3..6]).go(12.0, Act::Roll, &[[50, 0, -6], [84, 0, -10], [88, 0, 2]]).go(13.0, Act::Fly, &gems[6..]).go(14.0, Act::Roll, &[[88, 0, 84], [88, 0, 94], [88, 0, 102]]);
    t.done(3)
}

/// A table the size of a football field.
pub fn pinball() -> Entry {
    let mut t = yard("FULL TILT", "You are the ball. Eight gems on the table, and everything on it bites.");
    t.skin = Skin::Track;
    t.slab([-40, 40], 0, [-10, 110], 1);
    t.skin = Skin::Wall;
    t.slab([-42, -40], 5, [-10, 110], 6).slab([40, 42], 5, [-10, 110], 6).slab([-42, 42], 5, [110, 112], 6).slab([-42, 42], 5, [-12, -10], 6);
    for (x, z) in [(-12, 34), (12, 34), (0, 46), (-26, 62), (26, 62)] {
        t.put(Kind::Bumper, [x, 0, z], &[4, 22]);
    }
    for (x, z) in [(-32, 24), (32, 24), (-34, 84), (34, 84)] {
        t.put(Kind::Bumper, [x, 0, z], &[2, 28]);
    }
    t.put(Kind::Spinner, [0, 0, 74], &[16, 36, 3, 0]);
    t.put(Kind::Spinner, [-20, 0, 98], &[9, 24, 2, 1]);
    t.put(Kind::Spinner, [20, 0, 98], &[9, 24, 2, 0]);
    t.turned(Kind::Boost, [-37, 0, 50], 0, &[5, 12, 30]).turned(Kind::Boost, [37, 0, 50], 2, &[5, 12, 30]);
    t.put(Kind::Spring, [0, 0, 20], &[14]);
    t.gems(&[[-24, 0, 16], [24, 0, 16], [0, 0, 36], [-14, 0, 52], [14, 0, 52], [-37, 0, 70], [37, 0, 70], [0, 0, 94]]);
    t.relic([0, 8, 20]);
    t.line([0, 0, 104], 0, 12);
    t.go(11.0, Act::Roll, &[[-24, 0, 16], [-8, 0, 10], [8, 0, 10], [24, 0, 16], [22, 0, 26], [22, 0, 42], [14, 0, 52]]);
    t.go(8.0, Act::Roll, &[[8, 0, 40], [0, 0, 36], [-8, 0, 40], [-14, 0, 52], [-20, 0, 50], [-32, 0, 52], [-36, 0, 60], [-37, 0, 70]]);
    t.go(9.0, Act::Roll, &[[-26, 0, 78], [-22, 0, 84], [0, 0, 94], [22, 0, 84], [28, 0, 76], [37, 0, 70], [28, 0, 76], [22, 0, 84], [4, 0, 94], [0, 0, 104], [0, 0, 109]]);
    t.done(1)
}

/// Terraces round a deep pit. Down is quick, up is not.
pub fn quarry() -> Entry {
    let mut t = yard("THE QUARRY", "Down is quick, up is not. Clear each terrace before you drop.");
    let c = 50;
    let rings = [(60, 44, 0), (44, 30, -6), (30, 16, -12)];
    for (n, (out, inn, y)) in rings.into_iter().enumerate() {
        t.skin = [Skin::Grass, Skin::Stone, Skin::Wall][n];
        t.slab([-out, out], y, [c - out, c - inn], 7).slab([-out, out], y, [c + inn, c + out], 7).slab([-out, -inn], y, [c - inn, c + inn], 7).slab([inn, out], y, [c - inn, c + inn], 7);
    }
    t.skin = Skin::Accent;
    t.slab([-16, 16], -18, [c - 16, c + 16], 2);
    // Ways back up for whoever dropped too soon.
    t.skin = Skin::Wood;
    t.turned(Kind::Ramp, [-39, -6, c - 12], 0, &[10, 6, 24]).turned(Kind::Ramp, [25, -12, c + 12], 2, &[10, 6, 24]).turned(Kind::Ramp, [-12, -18, c - 11], 3, &[10, 6, 24]);
    t.slab([-44, -34], 0, [c + 12, c + 20], 6).slab([20, 30], -6, [c - 20, c - 12], 6).slab([12, 16], -12, [c - 16, c - 6], 6);
    t.put(Kind::Boost, [52, 0, c], &[8, 8, 26]);
    t.put(Kind::Hammer, [0, 0, c + 52], &[14, 4, 60, 32, 0]);
    t.gems(&[[52, 0, c - 20], [40, 0, c + 52], [-40, 0, c + 52], [-37, -6, c + 30], [37, -6, c + 20], [22, -12, c - 24], [-23, -12, c + 10]]);
    t.relic([-52, 0, 0]);
    t.put(Kind::Check, [0, -18, c], &[10]);
    t.line([0, -18, c + 8], 0, 12);
    t.go(15.0, Act::Roll, &[[40, 0, -2], [52, 0, 12], [52, 0, c - 20], [52, 0, c + 34], [40, 0, c + 52], [12, 0, c + 53]]).go(16.0, Act::Roll, &[[-20, 0, c + 53], [-40, 0, c + 52], [-46, 0, c + 42]]);
    t.go(10.0, Act::Roll, &[[-37, -6, c + 30], [-24, -6, c + 37], [24, -6, c + 37], [37, -6, c + 20], [36, -6, c - 20], [33, -6, c - 30], [24, -12, c - 27], [10, -12, c - 23], [-22, -12, c - 22], [-23, -12, c + 10], [-14, -18, c + 2], [0, -18, c], [0, -18, c + 8], [0, -18, c + 15]]);
    t.done(0)
}

/// Pillars like the steps of a stair round a tower, each on its own time.
pub fn clock_tower() -> Entry {
    let mut t = yard("CLOCK TOWER", "The stairs keep their own time. Round and round, all the way up.");
    let c = 30;
    t.skin = Skin::Accent;
    t.slab([-30, 14], 0, [-18, 2], 1);
    t.skin = Skin::Wall;
    t.slab([-12, 12], 43, [c - 12, c + 12], 80);
    // Three to a side, twelve to a turn.
    let ring = [(-7, -21), (7, -21), (21, -21), (21, -7), (21, 7), (21, 21), (7, 21), (-7, 21), (-21, 21), (-21, 7), (-21, -7), (-21, -21)];
    let mut steps = Vec::new();
    for n in 0..15 {
        let (x, z) = ring[n % 12];
        t.skin = if n % 2 == 0 { Skin::Stone } else { Skin::Metal };
        let y = n as i32 * 3 - if n > 7 { 3 } else { 0 };
        let at = [x, y, c + z];
        if n == 7 {
            t.skin = Skin::Accent;
            t.put(Kind::Box, at, &[12, 6, 12]);
            steps.push((t.last(), at));
            t.turned(Kind::Check, at, 1, &[10]);
        } else {
            t.put(Kind::Pillar, at, &[12, 12, 4, 6, 44, n as i32 % 2 * 22]);
            steps.push((t.last(), at));
        }
    }
    t.gems(&[[21, 14, c + 7], [-21, 26, c + 7], [-21, 32, c - 21]]);
    t.relic([-26, 0, -14]);
    t.skin = Skin::Accent;
    t.slab([12, 28], 42, [c - 14, c + 6], 1);
    t.line([0, 43, c], 1, 12);
    t.go(2.5, Act::Step(steps[0].0), &[[-7, 0, -1]]);
    for (n, (_, at)) in steps.iter().enumerate() {
        t.go(2.5, steps.get(n + 1).map_or(Act::Jump, |s| Act::Step(s.0)), &[*at]);
    }
    t.go(8.0, Act::Roll, &[[21, 42, c - 6], [16, 42, c], [2, 43, c], [-6, 43, c]]);
    t.done(4)
}

/// One enormous hill, three jumps, one field to land on.
pub fn big_air() -> Entry {
    let mut t = yard("BIG AIR", "One hill, three jumps. Pick yours on the way down and hold on.");
    t.skin = Skin::Ice;
    t.slab([-40, 40], 0, [-20, 10], 1);
    t.put(Kind::Hill, [0, 0, 10], &[80, -44, 80]);
    t.slab([-40, 40], -44, [90, 110], 1);
    t.skin = Skin::Accent;
    t.put(Kind::Kicker, [0, -44, 110], &[36, 22, 32]);
    t.put(Kind::Kicker, [-28, -44, 110], &[36, 22, 20]);
    t.put(Kind::Kicker, [28, -44, 110], &[36, 22, 45]);
    t.skin = Skin::Track;
    t.put(Kind::Hill, [0, -44, 150], &[80, -20, 80]);
    t.slab([-40, 40], -64, [230, 350], 1);
    // The field: things to dodge, or to use.
    t.skin = Skin::Wood;
    for (x, z) in [(-22, 260), (22, 260), (0, 284), (-26, 306), (26, 306)] {
        t.put(Kind::Dome, [x, -64, z], &[9, 3]);
    }
    t.put(Kind::Hoop, [0, -28, 142], &[8, 34]);
    t.clock([28, -22, 140], 20).clock([-28, -40, 140], 5).relic([28, -20, 146]);
    t.skin = Skin::Wall;
    t.slab([-42, -40], -61, [230, 350], 4).slab([40, 42], -61, [230, 350], 4);
    t.put(Kind::Check, [0, -64, 238], &[40]);
    t.line([0, -64, 330], 0, 30);
    t.go(40.0, Act::Roll, &[[0, 0, 10], [0, -44, 90], [0, -44, 110]]).go(40.0, Act::Fly, &[[0, -54, 200], [0, -64, 240]]).go(40.0, Act::Roll, &[[10, -64, 284], [2, -64, 330], [0, -64, 345]]);
    t.done(2)
}

/// A garden maze, a new corner every time you look up.
pub fn maze() -> Entry {
    let mut t = yard("LOST PROPERTY", "A maze. Six gems in its corners. Can you see over the walls from up there?");
    const N: usize = 7;
    const CELL: i32 = 12;
    let mid = |x: usize, z: usize| [(x as i32 - 3) * CELL, 0, 6 + z as i32 * CELL];
    // Carve it: always the same one.
    let (mut open, mut seen) = ([[[false; 2]; N]; N], [[false; N]; N]);
    let mut dice = 77u32;
    let mut trail = vec![(3usize, 0usize)];
    seen[0][3] = true;
    while let Some(&(x, z)) = trail.last() {
        let ways: Vec<(usize, usize)> = [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)].iter().map(|(a, b)| ((x as i32 + a) as usize, (z as i32 + b) as usize)).filter(|(a, b)| *a < N && *b < N && !seen[*b][*a]).collect();
        if ways.is_empty() {
            trail.pop();
            continue;
        }
        dice = dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let (a, b) = ways[(dice >> 16) as usize % ways.len()];
        open[z.min(b)][x.min(a)][(a == x) as usize] = true;
        seen[b][a] = true;
        trail.push((a, b));
    }
    // A few more openings, so there is more than one way.
    for (x, z, up) in [(1, 1, 0), (4, 2, 1), (2, 4, 0), (5, 4, 1), (3, 5, 0)] {
        open[z][x][up] = true;
    }
    t.skin = Skin::Metal;
    t.slab([-42, 42], 0, [-16, 84], 1).slab([-10, 10], 0, [84, 104], 1);
    t.skin = Skin::Wall;
    let tall = 5;
    t.slab([-43, -42], tall, [0, 84], tall + 1).slab([42, 43], tall, [0, 84], tall + 1);
    t.slab([-42, -6], tall, [-1, 0], tall).slab([6, 42], tall, [-1, 0], tall).slab([-42, -6], tall, [84, 85], tall).slab([6, 42], tall, [84, 85], tall);
    for z in 0..N {
        for x in 0..N {
            let [cx, _, cz] = mid(x, z);
            if x + 1 < N && !open[z][x][0] {
                t.put(Kind::Box, [cx + 6, tall, cz], &[1, tall, CELL + 1]);
            }
            if z + 1 < N && !open[z][x][1] {
                t.put(Kind::Box, [cx, tall, cz + 6], &[CELL + 1, tall, 1]);
            }
        }
    }
    let passes = |a: (usize, usize), b: (usize, usize)| open[a.1.min(b.1)][a.0.min(b.0)][(a.0 == b.0) as usize];
    let walk = |from: (usize, usize), to: (usize, usize)| {
        let mut back = [[None; N]; N];
        let mut line = std::collections::VecDeque::from([from]);
        while let Some(at) = line.pop_front() {
            for (a, b) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                let next = ((at.0 as i32 + a) as usize, (at.1 as i32 + b) as usize);
                if next.0 < N && next.1 < N && next != from && back[next.1][next.0].is_none() && passes(at, next) {
                    back[next.1][next.0] = Some(at);
                    line.push_back(next);
                }
            }
        }
        let mut out = vec![to];
        while let Some(at) = back[out.last().unwrap().1][out.last().unwrap().0] {
            out.push(at);
        }
        out.reverse();
        out
    };
    t.go(10.0, Act::Roll, &[mid(3, 0)]);
    let mut here = (3, 0);
    for stop in [(0, 0), (0, 3), (0, 6), (6, 6), (6, 3), (6, 0), (3, 6)] {
        for cell in &walk(here, stop)[1..] {
            t.go(9.0, Act::Roll, &[mid(cell.0, cell.1)]);
        }
        if stop != (3, 6) {
            t.gem(mid(stop.0, stop.1));
        }
        here = stop;
    }
    let [x, _, z] = mid(3, 3);
    t.relic([x, 0, z]);
    t.put(Kind::Spring, mid(2, 2), &[17]);
    t.put(Kind::Spring, mid(4, 5), &[17]);
    t.line([0, 0, 94], 0, 12);
    t.go(14.0, Act::Roll, &[[0, 0, 94], [0, 0, 102]]);
    t.done(3)
}
