//! Levels 41 to 70: bathroom, classroom, beach, snow, building site and museum.

use super::*;

const ICE: u32 = 0xcfe8f4;
const SNOW: u32 = 0xf2f6fa;
const PINK: u32 = 0xe58aa8;
const MINT: u32 = 0xa9d8c8;
const MARBLE: u32 = 0xe4dfd6;
const RUST: u32 = 0xa8552f;
const NAVY: u32 = 0x2e4468;
const ORANGE: u32 = 0xe07a2c;

impl Make {
    /// Water from x0 to x1 with a floor under it and a bank at each end.
    pub(super) fn pool(mut self, x0: f32, x1: f32, ground: Ground, colour: u32) -> Self {
        self.0.water.push(Zone::new([x0 - 1.0, -12.0, -WIDE], [x1 + 1.0, -1.4, WIDE]));
        self.block(Block::span(vec3(x0 - 1.0, -14.0, -WIDE), vec3(x1 + 1.0, -12.0, WIDE), Ground::Tile, colour))
            .ramp(x0 - 2.0, 0.6, 9.0, -5.0, ground, colour).ramp(x1 - 7.0, -4.4, 9.0, 4.6, ground, colour)
    }

    pub(super) fn lift(mut self, x0: f32, x1: f32, y: f32, rise: f32, time: f32) -> Self {
        self.0.movers.push(Mover { block: Block::span(vec3(x0, y - 1.0, -WIDE), vec3(x1, y, WIDE), Ground::Metal, YELLOW), by: vec3(0.0, rise, 0.0), time, button: None, spin: Vec3::ZERO, swing: Vec3::ZERO });
        self
    }

    pub(super) fn gate(mut self, plate: f32, at: f32, y: f32, colour: u32) -> Self {
        let button = self.0.buttons.len();
        self.0.buttons.push(Button { at: vec3(plate, y + 0.2, 0.0), size: 7.0, latch: true, ..Button::PLATE });
        self.0.movers.push(Mover { block: Block::span(vec3(at, y + 0.1, -WIDE), vec3(at + 1.0, y + 11.0, WIDE), Ground::Metal, colour), by: vec3(0.0, 11.0, 0.0), time: 1.3, button: Some(button), spin: Vec3::ZERO, swing: Vec3::ZERO });
        self
    }

    /// Planks pinned end to end from x0.
    pub(super) fn planks(mut self, x0: f32, n: usize, ground: Ground, colours: [u32; 2], half: f32) -> Self {
        let first = self.0.props.len();
        for i in 0..n {
            let x = x0 + 0.2 + i as f32 * 3.2;
            self = self.prop(Block::span(vec3(x, -0.7, -half), vec3(x + 3.0, -0.1, half), ground, colours[i % 2]), 0.5, false);
            self.0.pins.push(Pin { a: i.checked_sub(1).map(|k| first + k), b: first + i, at: vec3(x - 0.1, -0.4, 0.0), axis: Vec3::Z });
        }
        self.0.pins.push(Pin { a: None, b: first + n - 1, at: vec3(x0 + 0.1 + n as f32 * 3.2, -0.4, 0.0), axis: Vec3::Z });
        self
    }
}

pub(super) fn make() -> Vec<Level> {
    use Ground as G;
    use Place as P;
    let bath = |name, blurb, tip| Make::new(name, P::Bathroom, blurb, tip).cabinet(-37.0, 0.0, 0.0, G::Tile, WHITE, MINT);
    let desk = |name, blurb, tip| Make::new(name, P::Classroom, blurb, tip).table(-37.0, 0.0, 0.0, G::Wood, PINE);
    let sand = |name, blurb, tip| Make::new(name, P::Beach, blurb, tip).cabinet(-37.0, 0.0, 0.0, G::Sand, SAND, 0xc9a86a);
    let snow = |name, blurb, tip| Make::new(name, P::Winter, blurb, tip).cabinet(-37.0, 0.0, 0.0, G::Fabric, SNOW, 0x9fb4c4);
    let site = |name, blurb, tip| Make::new(name, P::Site, blurb, tip).cabinet(-37.0, 0.0, 0.0, G::Concrete, STONE, 0x7d776c);
    let hall = |name, blurb, tip| Make::new(name, P::Museum, blurb, tip).cabinet(-37.0, 0.0, 0.0, G::Stone, MARBLE, NAVY);

    vec![
        // ---------------------------------------------------------------- 41-45 bathroom
        bath("Splash Zone", "From the washstand to the tub, and the tub is wet.", "Land straight and let the back wheels do the pushing. They are the last to get wet.")
            .cabinet(9.0, 26.0, 0.0, G::Slippery, ICE, MINT).cabinet(25.9, 64.0, 0.0, G::Tile, WHITE, MINT).goal(38.0, 62.0, 0.0).par(20, 6.0),
        {
            let mut m = bath("Bubble Bath", "Forty studs of warm water, and it is not empty.", "Floats low and wide. The ducks move if you do.").pool(0.0, 42.0, G::Rubber, PINK).cabinet(43.0, 84.0, 0.6, G::Tile, WHITE, MINT);
            for (x, z) in [(12.0, 6.0), (20.0, -7.0), (29.0, 5.0)] {
                m = m.prop(Block { form: Form::Ball, ..Block::span(vec3(x, -2.6, z), vec3(x + 3.0, 0.4, z + 3.0), G::Plastic, YELLOW) }, 0.08, false);
            }
            m.goal(54.0, 82.0, 0.6).par(18, 10.0)
        },
        bath("Toothbrush Bridge", "Two handles, side by side, over the basin.", "One wheel on each. Measure them: they are three studs wide and six apart.")
            .block(Block::span(vec3(-1.0, 0.0, -6.0), vec3(29.0, 0.4, -2.2), G::Plastic, BLUE)).block(Block::span(vec3(-1.0, 0.0, 2.2), vec3(29.0, 0.4, 6.0), G::Plastic, PINK))
            .cabinet(28.0, 66.0, 0.0, G::Tile, WHITE, MINT).goal(38.0, 64.0, 0.0).par(20, 7.0),
        bath("Soap Slope", "Somebody dropped the soap. All of it.", "Teeth, gum, or a rope. Rubber alone just polishes it.")
            .ramp(0.0, 0.0, 26.0, 9.0, G::Slippery, PINK).cabinet(25.8, 64.0, 9.0, G::Tile, WHITE, MINT).goal(36.0, 62.0, 9.0).par(18, 7.0),
        (0..6).fold(bath("Towel Rails", "Six rails and a long way down.", "Something must always be touching the next rail before the last one lets go."), |m, i| m.drum(4.0 + i as f32 * 5.0, -1.5, 1.5, G::Metal, CHROME))
            .cabinet(32.0, 72.0, 0.0, G::Tile, WHITE, MINT).goal(42.0, 70.0, 0.0).par(20, 7.0),
        // ---------------------------------------------------------------- 46-50 classroom
        desk("Front Row", "Three desks, two gaps, one lesson.", "Whatever crosses the first gap crosses the second. If it is still pointing straight.")
            .table(8.0, 32.0, 0.0, G::Wood, OAK).table(40.0, 76.0, 0.0, G::Wood, PINE).goal(50.0, 74.0, 0.0).par(20, 7.0),
        (0..5).fold(desk("Homework", "Five books. All of them due tomorrow.", "Legs climb what wheels only lean on."), |m, i| m.slab(4.0 + i as f32 * 8.0, 90.0, 1.4 * (i + 1) as f32, 1.4, G::Paper, [RED, BLUE, GREEN, YELLOW, NAVY][i]))
            .slab(0.0, 90.0, 0.0, 1.6, G::Wood, PINE).goal(48.0, 88.0, 7.0).par(18, 8.0),
        {
            let mut m = desk("Pencil Case", "It burst. They roll.", "Heavy machines hold the pencils still. Tracks turn them into a conveyor.").slab(0.0, 86.0, 0.0, 1.6, G::Wood, PINE);
            for i in 0..9 {
                let x = 6.0 + i as f32 * 3.4;
                m = m.prop(Block { rot: Quat::from_rotation_x(std::f32::consts::FRAC_PI_2), form: Form::Drum, ..Block::span(vec3(x, 0.05 - 8.4, -0.6), vec3(x + 1.2, 0.05 + 9.6, 0.6), G::Wood, [YELLOW, RED, GREEN][i % 3]) }, 0.15, false);
            }
            m.goal(52.0, 84.0, 0.0).par(18, 8.0)
        },
        desk("Ring Binder", "Down into it, up out of it.", "Long machines ground themselves in the middle. Big wheels do not.")
            .ramp(0.0, 0.0, 16.0, -7.0, G::Plastic, NAVY).slab(15.8, 28.0, -7.0, 1.4, G::Paper, WHITE).ramp(27.8, -7.0, 16.0, 8.0, G::Plastic, NAVY).table(43.6, 82.0, 1.0, G::Wood, OAK).goal(54.0, 80.0, 1.0).par(18, 7.0),
        desk("The Globe", "Over the top of the world.", "It rises five studs and it is round. Do not stop on the way down.")
            .slab(0.0, 80.0, 0.0, 1.6, G::Wood, PINE).drum(24.0, -11.0, 16.0, G::Plastic, BLUE).goal(50.0, 78.0, 0.0).par(18, 7.0),
        // ---------------------------------------------------------------- 51-55 beach
        {
            let mut m = sand("Sandcastle", "It took all morning. Sorry.", "Mass wins. So does a plough.").slab(0.0, 86.0, 0.0, 2.0, G::Sand, SAND);
            for i in 0..8 {
                for y in 0..2 {
                    let z = -10.0 + i as f32 * 2.5 + y as f32 * 1.2;
                    m = m.prop(Block::span(vec3(16.0, 0.05 + y as f32 * 2.0, z), vec3(18.4, 2.0 + y as f32 * 2.0, z + 2.4), G::Sand, 0xd4b26e), 0.12, false);
                }
            }
            m.goal(46.0, 84.0, 0.0).par(18, 7.0)
        },
        sand("Tide Pool", "Low tide. Mostly.", "Short and steep-sided. You need grip on the way out more than speed on the way in.")
            .pool(0.0, 26.0, G::Stone, 0xb09a78).cabinet(27.0, 72.0, 0.6, G::Sand, SAND, 0xc9a86a).goal(38.0, 70.0, 0.6).par(18, 9.0),
        (0..8).fold(sand("Boardwalk", "Every other board went for firewood.", "Three-stud gaps swallow small wheels whole."), |m, i| m.slab(3.0 + i as f32 * 6.0, 6.2 + i as f32 * 6.0, 0.0, 1.0, G::Wood, [0xa88a62, 0x967850][i % 2]))
            .cabinet(51.0, 90.0, 0.0, G::Sand, SAND, 0xc9a86a).goal(60.0, 88.0, 0.0).par(20, 8.0),
        sand("Big Dune", "Up one side, down the other, all of it moving.", "Wide and light. Keep the wheels turning.")
            .slab(0.0, 90.0, 0.0, 2.0, G::Sand, SAND).ramp(4.0, 0.0, 18.0, 9.0, G::Sand, SAND).slab(21.9, 28.0, 9.0, 9.0, G::Sand, SAND).ramp(28.0, 9.0, 18.0, -9.0, G::Sand, SAND).goal(58.0, 88.0, 0.0).par(18, 8.0),
        sand("Pier's End", "Eighteen studs to the next pier, three down.", "Half of the machine must reach before the other half leaves. Or take a run and glide.")
            .cabinet(18.0, 74.0, -3.0, G::Wood, 0xa88a62, 0x6a5038).goal(40.0, 72.0, -3.0).par(22, 6.0),
        // ---------------------------------------------------------------- 56-60 winter
        snow("Frozen Pond", "The ice leans a little to one side.", "Aim uphill. Correct early, never late.")
            .block(Block { at: vec3(28.0, -0.55, 0.0), size: vec3(56.4, 1.0, WIDE * 2.0), rot: Quat::from_rotation_x(-0.05), ..Block::span(Vec3::ZERO, Vec3::ONE, G::Slippery, ICE) }).cabinet(56.0, 90.0, 0.0, G::Fabric, SNOW, 0x9fb4c4).goal(66.0, 88.0, 0.0).par(18, 7.0),
        {
            let mut m = snow("Snowballs", "Three days of snowball fights, frozen solid.", "Springs, big wheels, patience.").slab(0.0, 90.0, 0.0, 2.0, G::Fabric, SNOW);
            for i in 0..15 {
                let (x, z, r) = (8.0 + i as f32 * 3.2, [-6.0, 3.0, 8.0, -1.0, -9.0][i % 5], 3.2 + (i % 4) as f32 * 0.6);
                m = m.block(Block { at: vec3(x, -r * 0.5, z), size: Vec3::splat(r * 2.0), form: Form::Ball, ..Block::span(Vec3::ZERO, Vec3::ONE, G::Fabric, 0xe2ebf2) });
            }
            m.goal(64.0, 88.0, 0.0).par(18, 9.0)
        },
        snow("Icy Footbridge", "It sways and it is frozen.", "Straight, slow and light.")
            .planks(0.0, 10, G::Slippery, [ICE, 0xb6d4e6], 8.0).cabinet(32.4, 76.0, 0.0, G::Fabric, SNOW, 0x9fb4c4).goal(44.0, 74.0, 0.0).par(20, 7.0),
        snow("Sledge Hill", "Everybody else is going down.", "Spikes were made for this. Four of them, all driven.")
            .ramp(0.0, 0.0, 30.0, 14.0, G::Slippery, ICE).cabinet(29.8, 70.0, 14.0, G::Fabric, SNOW, 0x9fb4c4).goal(40.0, 68.0, 14.0).par(18, 8.0),
        (0..4).fold(snow("Buried Steps", "There are stairs under there somewhere.", "Tall wheels at the front pull; the ones at the back push."), |m, i| m.slab(6.0 + i as f32 * 9.0, 92.0, 1.7 * (i + 1) as f32, 1.7, G::Fabric, [SNOW, 0xdde7ef][i % 2]))
            .slab(0.0, 92.0, 0.0, 2.0, G::Fabric, SNOW).goal(50.0, 90.0, 6.8).par(18, 8.0),
        // ---------------------------------------------------------------- 61-65 building site
        site("Scaffolding", "A gap, then a deck you cannot stand up in.", "Long for the gap, low for the deck: under six studs.")
            .table(9.0, 48.0, 0.0, G::Wood, PINE).block(Block::span(vec3(16.0, 6.4, -WIDE), vec3(40.0, 7.4, WIDE), G::Wood, PINE)).cabinet(47.9, 80.0, 0.0, G::Concrete, STONE, 0x7d776c).goal(56.0, 78.0, 0.0).par(20, 7.0),
        site("Girder", "Seven studs wide and thirty long.", "Narrow machines have room to be wrong.")
            .block(Block::span(vec3(-1.0, -1.0, -3.5), vec3(31.0, 0.0, 3.5), G::Metal, RUST)).cabinet(30.0, 70.0, 0.0, G::Concrete, STONE, 0x7d776c).goal(40.0, 68.0, 0.0).par(20, 7.0),
        {
            let mut m = site("Brick Pile", "Delivered this morning. In the way.", "Over or through, both work.").slab(0.0, 90.0, 0.0, 2.0, G::Dirt, DIRT);
            for i in 0..24 {
                let (row, col) = (i / 6, i % 6);
                let (x, z) = (12.0 + row as f32 * 5.0, -10.5 + col as f32 * 3.6 + (row % 2) as f32 * 1.2);
                m = m.prop(Block::span(vec3(x, 0.05, z), vec3(x + 2.0, 1.25, z + 3.0), G::Brick, [0xa8482f, 0xb9583c][i % 2]), 0.3, false);
            }
            m.goal(52.0, 88.0, 0.0).par(18, 8.0)
        },
        site("Hoist", "Goods only. You are goods.", "Wait at the edge. It comes down every ten seconds.")
            .lift(0.6, 33.4, 0.0, 16.0, 5.0).cabinet(34.0, 76.0, 16.0, G::Concrete, STONE, 0x7d776c).goal(46.0, 74.0, 16.0).par(18, 24.0),
        site("Foundations", "Seventeen studs of hole and a kerb on the far side.", "The nose has to land on top of the kerb. Tip it up a little.")
            .cabinet(17.0, 72.0, -0.6, G::Concrete, STONE, 0x7d776c).slab(40.0, 72.0, 0.8, 1.4, G::Wood, PINE).goal(50.0, 70.0, 0.8).par(22, 7.0),
        // ---------------------------------------------------------------- 66-70 museum
        hall("Night Watch", "Two gates, two plates.", "Drive over each plate. They stay down.")
            .slab(0.0, 96.0, 0.0, 1.6, G::Stone, MARBLE).gate(12.0, 26.0, 0.0, RED).gate(38.0, 52.0, 0.0, BLUE).goal(66.0, 94.0, 0.0).par(18, 8.0),
        (0..7).fold(hall("Dinosaur Spine", "Please do not drive on the exhibits.", "Seven bones, no two the same height."), |m, i| m.drum(4.0 + i as f32 * 5.0, [-1.7, -1.2, -0.8, -0.6, -0.9, -1.3, -1.7][i], 1.7, G::Stone, 0xe8dcc0))
            .cabinet(37.0, 80.0, 0.0, G::Stone, MARBLE, NAVY).goal(48.0, 78.0, 0.0).par(20, 8.0),
        {
            let mut m = hall("Cannonballs", "Somebody opened the case.", "They roll. Push through or ride over.").slab(0.0, 92.0, 0.0, 1.6, G::Stone, MARBLE);
            for i in 0..20 {
                let (x, z) = (10.0 + (i / 5) as f32 * 6.0, -9.0 + (i % 5) as f32 * 4.4);
                m = m.prop(Block { form: Form::Ball, ..Block::span(vec3(x, 0.05, z), vec3(x + 1.8, 1.85, z + 1.8), G::Metal, 0x30343a) }, 0.4, false);
            }
            m.goal(54.0, 90.0, 0.0).par(18, 8.0)
        },
        (0..10).fold(hall("Marble Stairs", "Ten steps to the main hall.", "A steady climb: every wheel driven, weight low."), |m, i| m.slab(4.0 + i as f32 * 3.6, 100.0, 1.2 * (i + 1) as f32, 1.2, G::Stone, [MARBLE, 0xd2ccc0][i % 2]))
            .slab(0.0, 100.0, 0.0, 1.6, G::Stone, MARBLE).goal(54.0, 98.0, 12.0).par(18, 9.0),
        hall("Grand Tour", "A gap, a spine, a stair, a slope and a gate. The whole museum before sunrise.", "You have built all of this before. Build it once more, all together.")
            .cabinet(9.0, 24.0, 0.0, G::Stone, MARBLE, NAVY).drum(26.5, -1.4, 1.6, G::Stone, 0xe8dcc0).drum(31.0, -1.4, 1.6, G::Stone, 0xe8dcc0)
            .cabinet(34.0, 54.0, 0.0, G::Stone, MARBLE, NAVY).slab(42.0, 54.0, 1.3, 1.3, G::Paper, RED).ramp(53.9, 1.3, 20.0, 8.0, G::Metal, ORANGE).cabinet(73.7, 126.0, 9.3, G::Stone, MARBLE, NAVY)
            .gate(82.0, 96.0, 9.3, YELLOW).goal(106.0, 124.0, 9.3).par(20, 14.0),
    ]
}
