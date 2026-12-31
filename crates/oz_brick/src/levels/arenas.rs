//! Places to break each other's machines in. Not part of the story: they are for battles, and
//! are numbered from [`FIRST`] on.

use super::*;

/// Number of the first arena; story levels stay far below.
pub const FIRST: usize = 201;

static ARENAS: LazyLock<Vec<Level>> = LazyLock::new(make);

pub fn all() -> &'static [Level] {
    &ARENAS
}

/// Where the ground is in places seen from close to it, and in rooms seen from a table.
pub(super) const LOW: f32 = -10.0;

pub(super) struct Ring(pub(super) Level, pub(super) f32);

impl Ring {
    /// An arena `half` studs from its middle to each side, its surface at `y`.
    pub(super) fn new(name: &'static str, place: Place, blurb: &'static str, half: f32, y: f32) -> Self {
        let mut l = Level::new(name, place, blurb, "Break their receiver, throw them out, or stop them moving for twelve seconds.");
        l.start = vec3(0.0, y, 0.0);
        l.ring = half * 0.68;
        l.sport = Sport::Battle;
        l.floor = y - 5.0;
        l.goal = Zone::new([-half - 4.0, y - 60.0, -half - 4.0], [half + 4.0, y + 90.0, half + 4.0]);
        l.room = vec3(20.0, 14.0, 20.0);
        (l.par_parts, l.par_time) = (60, 60.0);
        Self(l, half)
    }

    pub(super) fn block(mut self, lo: [f32; 3], hi: [f32; 3], ground: Ground, colour: u32) -> Self {
        let up = Vec3::Y * self.0.start.y;
        self.0.blocks.push(Block::span(Vec3::from_array(lo) + up, Vec3::from_array(hi) + up, ground, colour));
        self
    }

    pub(super) fn floor(self, thick: f32, ground: Ground, colour: u32) -> Self {
        let h = self.1;
        self.block([-h, -thick, -h], [h, 0.0, h], ground, colour)
    }

    /// All the way round, with the colours taking turns.
    pub(super) fn wall(mut self, high: f32, ground: Ground, colours: [u32; 2]) -> Self {
        let h = self.1;
        let n = (h / 4.0).round() as i32;
        let w = h / n as f32;
        for i in -n..n {
            let (a, b, c) = (i as f32 * w, (i + 1) as f32 * w - 0.06, colours[(i.rem_euclid(2)) as usize]);
            for s in [-1.0, 1.0] {
                let (near, far) = (s * h, s * (h + 1.6));
                let (lo, hi) = (near.min(far), near.max(far));
                self = self.block([a, -0.6, lo], [b, high, hi], ground, c).block([lo, -0.6, a], [hi, high, b], ground, c);
            }
        }
        self
    }

    pub(super) fn mover(mut self, block: Block, by: Vec3, time: f32, spin: Vec3) -> Self {
        self.0.movers.push(Mover { block, by, time, button: None, spin, swing: Vec3::ZERO });
        self
    }

    /// A saw blade standing up through a slot in the floor.
    pub(super) fn saw(self, x: f32, z: f32, r: f32) -> Self {
        let y = self.0.start.y;
        self.mover(Block { at: vec3(x, y - r * 0.45, z), size: vec3(r * 2.0, 0.5, r * 2.0), rot: Quat::from_rotation_x(std::f32::consts::FRAC_PI_2), form: Form::Drum, ..Block::span(Vec3::ZERO, Vec3::ONE, Ground::Metal, CHROME) }, Vec3::ZERO, 1.0, Vec3::Z * 14.0)
            .block([x - r, -0.02, z - 0.9], [x + r, 0.06, z - 0.5], Ground::Metal, YELLOW).block([x - r, -0.02, z + 0.5], [x + r, 0.06, z + 0.9], Ground::Metal, YELLOW)
    }

    /// A slope up towards the middle from one side: dir is the way up.
    pub(super) fn ramp(mut self, x: f32, z: f32, size: Vec3, turn: f32, ground: Ground, colour: u32) -> Self {
        let y = self.0.start.y;
        self.0.blocks.push(Block { at: vec3(x, y + size.y * 0.5, z), size, rot: Quat::from_rotation_y(turn), form: Form::Ramp, ..Block::span(Vec3::ZERO, Vec3::ONE, ground, colour) });
        self
    }

    pub(super) fn with(mut self, f: impl FnOnce(&mut Level)) -> Self {
        f(&mut self.0);
        self
    }
}

fn make() -> Vec<Level> {
    use Ground as G;
    use Place as P;
    use std::f32::consts::{FRAC_PI_2, PI};
    let mut all = vec![
        Ring::new("Rumble on the Rug", P::Floor, "On the carpet, fenced in with building blocks. A good place for a first fight.", 26.0, LOW)
            .floor(1.0, G::Carpet, 0x5a7f9e).block([-9.0, 0.0, -9.0], [9.0, 0.12, 9.0], G::Carpet, 0xe0c890).wall(3.2, G::Plastic, [RED, YELLOW]),
        Ring::new("Kitchen Table", P::Kitchen, "No wall at all. The floor is a long way down.", 25.0, 0.0)
            .floor(1.8, G::Wood, PINE).block([-24.0, 0.0, -24.0], [24.0, 0.1, -20.5], G::Fabric, RED).block([-24.0, 0.0, 20.5], [24.0, 0.1, 24.0], G::Fabric, RED)
            .block([-23.0, BELOW, -23.0], [-20.0, -1.8, -20.0], G::Wood, OAK).block([20.0, BELOW, -23.0], [23.0, -1.8, -20.0], G::Wood, OAK).block([-23.0, BELOW, 20.0], [-20.0, -1.8, 23.0], G::Wood, OAK).block([20.0, BELOW, 20.0], [23.0, -1.8, 23.0], G::Wood, OAK),
        Ring::new("Front Lawn", P::FrontYard, "Mown short, with two stones the mower goes round.", 28.0, LOW)
            .floor(1.0, G::Grass, 0x74b04c).wall(2.4, G::Wood, [WHITE, 0xd8d2c4]).block([-2.5, -0.5, -13.0], [2.5, 2.6, -8.0], G::Stone, STONE).block([-2.5, -0.5, 8.0], [2.5, 2.6, 13.0], G::Stone, STONE),
        Ring::new("The Raft", P::Lake, "Planks in the middle of the lake. Whoever gets wet and cannot swim is out.", 23.0, 0.0)
            .with(|l| { l.water.push(lake()); l.floor = -7.0; })
            .floor(1.2, G::Wood, DARK).block([-21.0, -9.0, -21.0], [-19.0, -1.2, -19.0], G::Wood, WALNUT).block([19.0, -9.0, 19.0], [21.0, -1.2, 21.0], G::Wood, WALNUT).block([-21.0, -9.0, 19.0], [-19.0, -1.2, 21.0], G::Wood, WALNUT).block([19.0, -9.0, -21.0], [21.0, -1.2, -19.0], G::Wood, WALNUT),
        Ring::new("Saw Pit", P::Garage, "Four blades come up through the floor. They do not care who you are.", 27.0, 0.0)
            .floor(1.6, G::Metal, 0x7f8790).wall(4.0, G::Metal, [YELLOW, DARK]).saw(-13.0, -13.0, 3.4).saw(13.0, 13.0, 3.4).saw(-13.0, 13.0, 3.4).saw(13.0, -13.0, 3.4),
        Ring::new("Frozen Pond", P::Winter, "Nobody can steer. Everybody arrives sideways.", 27.0, 0.0)
            .floor(1.6, G::Slippery, 0xcfe8f4).wall(3.0, G::Fabric, [0xf2f6fa, 0xdce8f2]),
        Ring::new("Sandpit", P::Beach, "A hill in the middle. Whoever has it can jump.", 28.0, 0.0)
            .floor(1.6, G::Sand, SAND).wall(3.0, G::Plastic, [BLUE, YELLOW]).block([-5.0, 0.0, -5.0], [5.0, 3.0, 5.0], G::Sand, 0xd4b878)
            .ramp(-9.0, 0.0, vec3(8.0, 3.0, 10.0), 0.0, G::Sand, 0xd4b878).ramp(9.0, 0.0, vec3(8.0, 3.0, 10.0), PI, G::Sand, 0xd4b878).ramp(0.0, 9.0, vec3(8.0, 3.0, 10.0), FRAC_PI_2, G::Sand, 0xd4b878).ramp(0.0, -9.0, vec3(8.0, 3.0, 10.0), -FRAC_PI_2, G::Sand, 0xd4b878),
        Ring::new("Hammer Works", P::Workshop, "Presses in two corners, up and down, up and down. Push somebody under one.", 27.0, 0.0)
            .floor(1.6, G::Metal, 0x5a626c).wall(4.0, G::Metal, [RED, 0x2c3038])
            .mover(Block::span(vec3(-19.0, 7.0, -19.0), vec3(-10.0, 13.0, -10.0), G::Metal, STEEL), vec3(0.0, -6.4, 0.0), 0.8, Vec3::ZERO)
            .mover(Block::span(vec3(10.0, 7.0, 10.0), vec3(19.0, 13.0, 19.0), G::Metal, STEEL), vec3(0.0, -6.4, 0.0), 1.1, Vec3::ZERO)
            .block([-20.0, 0.0, -20.0], [-9.0, 0.1, -9.0], G::Metal, YELLOW).block([9.0, 0.0, 9.0], [20.0, 0.1, 20.0], G::Metal, YELLOW),
        Ring::new("Cake Stand", P::Party, "The middle turns, and it is all jelly at the edge.", 25.0, 0.0)
            .floor(1.8, G::Fabric, 0xf6ead2).block([-25.0, 0.0, -25.0], [25.0, 0.5, -21.0], G::Jelly, 0xc22f4a).block([-25.0, 0.0, 21.0], [25.0, 0.5, 25.0], G::Jelly, 0x8fcf5a)
            .mover(Block { form: Form::Drum, ..Block::span(vec3(-11.0, -0.7, -11.0), vec3(11.0, 0.35, 11.0), G::Glass, 0xbfe3ea) }, Vec3::ZERO, 1.0, vec3(0.0, 0.9, 0.0)),
        Ring::new("Girders", P::Site, "A cross of steel with nothing between its arms.", 28.0, 0.0)
            .block([-28.0, -1.6, -8.0], [28.0, 0.0, 8.0], G::Concrete, STONE).block([-8.0, -1.6, -28.0], [8.0, 0.0, -8.0], G::Concrete, STONE).block([-8.0, -1.6, 8.0], [8.0, 0.0, 28.0], G::Concrete, STONE)
            .block([-28.0, 0.0, -8.0], [-10.0, 0.5, -7.4], G::Metal, YELLOW).block([10.0, 0.0, 7.4], [28.0, 0.5, 8.0], G::Metal, YELLOW),
        Ring::new("Paddling Pool", P::Backyard, "Knee-deep for a machine. Floats float, rockets still work, and motors do not mind.", 26.0, 0.0)
            .floor(1.6, G::Plastic, 0x4fa8d8).wall(3.6, G::Rubber, [0xf4f2ec, 0x3f8fd0]).with(|l| l.water.push(Zone::new([-26.0, 0.0, -26.0], [26.0, 1.7, 26.0]))),
        Ring::new("Crater", P::Moon, "A third of the weight, three times as far to fly.", 30.0, 0.0)
            .floor(1.6, G::Sand, 0xb4b1aa).wall(5.0, G::Stone, [0x85827c, 0x94918a]).with(|l| l.gravity = 0.35),
    ].into_iter().map(|r| r.0).collect::<Vec<_>>();
    // Something to throw about.
    for (i, l) in all.iter_mut().enumerate() {
        if [0, 2, 7, 10].contains(&i) {
            let y = l.start.y;
            for k in 0..6 {
                let t = k as f32 * PI / 3.0 + 0.5;
                let at = vec3(t.cos() * l.ring * 0.5, y + 1.0, t.sin() * l.ring * 0.5);
                l.props.push(Prop { block: Block::span(at - Vec3::splat(0.9), at + Vec3::splat(0.9), G::Wood, [RED, BLUE, GREEN, YELLOW][k % 4]), density: 0.12, cargo: false });
            }
        }
    }
    all
}

/// The lake is one big piece of water.
pub(super) fn lake() -> Zone {
    Zone::new([-420.0, -12.0, -300.0], [560.0, -2.5, 260.0])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arenas_have_room_for_eight() {
        assert!(all().len() >= 10);
        for (i, l) in all().iter().enumerate() {
            assert_eq!(number(FIRST + i).name, l.name);
            // Eight machines ten studs long, side by side round the ring, facing in.
            assert!(l.ring * std::f32::consts::TAU / 8.0 > 11.0, "{}", l.name);
            assert!(l.goal.holds(l.start) && l.floor < l.start.y);
        }
    }
}
