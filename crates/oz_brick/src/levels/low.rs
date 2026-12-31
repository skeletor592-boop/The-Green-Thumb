//! Levels 86 to 100: the lake, the front yard and the living-room floor. Seen from down there.

use super::*;

const PLANK: u32 = 0x9a7650;
const MOSS: u32 = 0x6c8a5a;
const PAVING: u32 = 0xb4a898;
const RUG: u32 = 0x8a3a40;
const ORANGE: u32 = 0xe07a2c;

impl Make {
    /// Falling is over sooner where the ground is near.
    fn low(mut self) -> Self {
        self.0.floor = -7.0;
        self
    }

    /// Slopes into the lake at x0 and out of it at x1.
    fn landing(self, x0: f32, x1: f32) -> Self {
        self.ramp(x0 - 0.2, 0.0, 9.0, -5.0, Ground::Wood, PLANK).ramp(x1 - 9.0, -5.0, 9.2, 5.0, Ground::Wood, PLANK)
    }
}

pub(super) fn make() -> Vec<Level> {
    use Ground as G;
    use Place as P;
    let jetty = |name, blurb, tip| {
        let mut m = Make::new(name, P::Lake, blurb, tip).table(-37.0, 0.0, 0.0, G::Wood, PLANK).low();
        m.0.water.push(arenas::lake());
        m
    };
    let path = |name, blurb, tip| Make::new(name, P::FrontYard, blurb, tip).cabinet(-37.0, 0.0, 0.0, G::Stone, PAVING, DIRT).low();
    let rug = |name, blurb, tip| Make::new(name, P::Floor, blurb, tip).cabinet(-37.0, 0.0, 0.0, G::Paper, BLUE, 0xf1e4c8).low();

    vec![
        // ---------------------------------------------------------------- 86-90 lake
        jetty("The Old Jetty", "Some of the boards went for a swim.", "Three gaps, none of them wide. A wheel in the middle carries the ends over.")
            .slab(3.5, 11.0, 0.0, 1.2, G::Wood, PLANK).slab(15.0, 23.0, 0.0, 1.2, G::Wood, PLANK).table(27.0, 66.0, 0.0, G::Wood, PLANK).goal(40.0, 64.0, 0.0).par(20, 7.0),
        (0..4).fold(jetty("Stepping Stones", "Four stones, a bit lower than the jetty and a bit slippery with moss.", "Long enough to stand on two at once is long enough."), |m, i| {
            m.block(Block { form: Form::Drum, ..Block::span(vec3(3.0 + i as f32 * 8.5, -12.0, -5.0 - (i % 2) as f32), vec3(13.0 + i as f32 * 8.5 - 3.0, -0.5, 5.0 + (i % 2) as f32), G::Stone, [STONE, MOSS][i % 2]) })
        }).table(36.0, 76.0, -0.5, G::Wood, PLANK).goal(48.0, 74.0, -0.5).par(20, 7.0),
        jetty("Short Swim", "The jetty goes down into the water, and comes up again over there.", "Foam and floats hold you up; paddles, propellers and even wheels push you on.")
            .landing(0.0, 38.0).table(38.0, 78.0, 0.0, G::Wood, PLANK).goal(48.0, 76.0, 0.0).par(20, 9.0),
        jetty("Log Bridge", "A string of logs, and every one of them would rather roll.", "Do not stop on it. Long and light.")
            .planks(0.0, 11, G::Wood, [WALNUT, PLANK], 9.0).table(35.6, 76.0, 0.0, G::Wood, PLANK).goal(47.0, 74.0, 0.0).par(20, 8.0),
        {
            let mut m = jetty("Regatta", "All the way across, past the buoys.", "The longer the swim, the more a proper screw is worth. Keep the weight low.").landing(0.0, 62.0).table(62.0, 104.0, 0.0, G::Wood, PLANK);
            for (i, z) in [-10.0, 10.0, -10.0, 10.0].into_iter().enumerate() {
                let x = 16.0 + i as f32 * 9.0;
                m = m.prop(Block { form: Form::Drum, ..Block::span(vec3(x - 1.2, -4.0, z - 1.2), vec3(x + 1.2, 0.0, z + 1.2), G::Plastic, [RED, WHITE][i % 2]) }, 0.12, false);
            }
            m.goal(74.0, 102.0, 0.0).par(20, 16.0)
        },
        // ---------------------------------------------------------------- 91-95 front yard
        (0..5).fold(path("Garden Path", "Paving stones, laid by somebody with a longer stride.", "Each gap is four studs. Three axles never notice."), |m, i| {
            let x = 4.0 + i as f32 * 9.0;
            m.block(Block::span(vec3(x, -9.8, -10.0), vec3(x + 5.0, [0.0, 0.3][i % 2], 10.0), G::Stone, PAVING))
        }).cabinet(49.0, 90.0, 0.0, G::Stone, PAVING, DIRT).goal(60.0, 88.0, 0.0).par(20, 8.0),
        (0..3).fold(path("Garden Hose", "Left out since Sunday. It loops across the lawn three times.", "Two studs of round rubber. Bigger wheels, or a run-up.").slab(0.0, 90.0, 0.0, 2.0, G::Grass, GRASS), |m, i| m.drum(10.0 + i as f32 * 11.0, 0.1, 1.1, G::Rubber, 0x3f9a50))
            .goal(52.0, 88.0, 0.0).par(18, 8.0),
        {
            let mut m = path("Leaf Pile", "Raked together, and nobody came to fetch it.", "Light, and there is a lot of it. Do not stop in the middle.").slab(0.0, 90.0, 0.0, 2.0, G::Grass, GRASS);
            for i in 0..40 {
                let (x, y, z) = (12.0 + (i % 8) as f32 * 3.1, 0.1 + (i / 24) as f32 * 0.7, -10.5 + ((i / 8) % 3) as f32 * 7.6 + (i % 2) as f32);
                m = m.prop(Block::span(vec3(x, y, z), vec3(x + 2.4, y + 0.5, z + 3.4), G::Paper, [ORANGE, 0xc99a34, 0x9e3a34, 0x8a6a3a][i % 4]).turned(Quat::from_rotation_y(i as f32 * 1.7)), 0.05, false);
            }
            m.goal(54.0, 88.0, 0.0).par(18, 8.0)
        },
        path("Sprinkler", "It has been on all night. The lawn is a rink, and the wind blows the water about.", "Heavy and low. Aim into it a little.")
            .slab(0.0, 90.0, 0.0, 2.0, G::Slippery, 0x7fb48a).wind(10.0, 40.0, 0.0, vec3(0.0, 0.0, 9.0)).goal(54.0, 88.0, 0.0).par(20, 8.0),
        path("The Kerb", "Down one side of the drive, over it, and up the other.", "The way up is the higher one. Drive on every wheel.")
            .slab(0.0, 90.0, -2.0, 2.0, G::Concrete, 0x8f8f92).ramp(4.0, -2.0, 9.0, 1.2, G::Concrete, STONE).slab(12.9, 24.0, -0.8, 1.2, G::Concrete, STONE).slab(40.0, 90.0, -0.8, 1.2, G::Stone, PAVING).slab(46.0, 90.0, 0.5, 1.4, G::Stone, PAVING).goal(58.0, 88.0, 0.5).par(18, 9.0),
        // ---------------------------------------------------------------- 96-100 floor
        {
            let mut m = rug("Bare Feet Beware", "Loose bricks, all over the floor. You know what those are like.", "They roll and slide. Wide wheels go over, a wedge goes through.").slab(0.0, 90.0, 0.0, 2.0, G::Carpet, RUG);
            for i in 0..36 {
                let (x, z) = (8.0 + (i % 9) as f32 * 3.6, -10.0 + (i / 9) as f32 * 6.0 + (i % 3) as f32);
                m = m.prop(Block::span(vec3(x, 0.05, z), vec3(x + [2.0, 3.0][i % 2], 1.05, z + 1.9), G::Plastic, [RED, BLUE, GREEN, YELLOW, WHITE][i % 5]).turned(Quat::from_rotation_y(i as f32)), 0.2, false);
            }
            m.goal(54.0, 88.0, 0.0).par(18, 8.0)
        },
        rug("Two Rugs", "The hall floor between them was polished yesterday.", "Take the edge straight, keep some speed for the shiny part.")
            .slab(0.0, 14.0, 0.0, 2.0, G::Carpet, RUG).slab(14.0, 40.0, -1.0, 1.0, G::Slippery, 0xc89a62).slab(40.0, 90.0, 0.0, 2.0, G::Carpet, 0x3f6f8a).goal(52.0, 88.0, 0.0).par(18, 8.0),
        (0..5).fold(rug("Cable Run", "Television, lamp, console, console, something nobody dares unplug.", "Five cables over a wooden floor, close together. Tracks, or many wheels.").slab(0.0, 90.0, 0.0, 2.0, G::Wood, OAK), |m, i| m.drum(8.0 + i as f32 * 5.0, -0.1, 0.9, G::Rubber, [DARK, WHITE][i % 2]))
            .goal(50.0, 88.0, 0.0).par(18, 8.0),
        rug("Under the Sofa", "Nine studs of headroom, a lost coin, and a gate made of a comic.", "Touch the plate and wait for it. Keep everything low.")
            .slab(0.0, 100.0, 0.0, 2.0, G::Wood, WALNUT).block(Block::span(vec3(14.0, 9.0, -WIDE), vec3(58.0, 13.0, WIDE), G::Fabric, 0x4d6f78)).gate(20.0, 40.0, 0.0, ORANGE).goal(66.0, 98.0, 0.0).par(20, 9.0),
        rug("Book Mountain", "Every book in the house, and a jump at the end of it.", "This is the hundredth. Up, along, across, down, and put your feet up.")
            .slab(0.0, 60.0, 0.0, 2.0, G::Wood, OAK).ramp(4.0, 0.0, 20.0, 6.0, G::Paper, RED).cabinet(23.9, 44.0, 6.0, G::Paper, GREEN, 0xf1e4c8).cabinet(52.0, 72.0, 5.0, G::Paper, YELLOW, 0xf1e4c8).ramp(71.9, 5.0, 18.0, -5.0, G::Paper, BLUE).slab(60.0, 132.0, 0.0, 2.0, G::Carpet, RUG)
            .goal(102.0, 130.0, 0.0).par(20, 10.0),
    ]
}
