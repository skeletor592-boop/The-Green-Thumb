//! The ten journeys: courses several times as long as any other, through several rooms, with
//! checkpoints on the way and gold studs to find. One opens after every tenth level.

use super::*;
use crate::level::{Check, Wind};

const ICE: u32 = 0xcfe8f4;
const SNOW: u32 = 0xf2f6fa;
const DUST: u32 = 0xb4b4bc;
const MINT: u32 = 0xa9d8c8;
const NAVY: u32 = 0x2e4468;
const TILE: u32 = 0xd8d3c8;

/// A course laid down piece after piece: every piece starts where the last one ended.
struct Trip {
    l: Level,
    x: f32,
    y: f32,
    low: f32,
    ground: Ground,
    colour: u32,
}

impl Trip {
    fn new(name: &'static str, place: Place, blurb: &'static str, tip: &'static str, ground: Ground, colour: u32) -> Self {
        let mut l = Level::new(name, place, blurb, tip);
        l.start.x = -19.0;
        Self { l, x: -37.0, y: 0.0, low: 0.0, ground, colour }.road(37.0)
    }

    fn block(mut self, b: Block) -> Self {
        self.l.blocks.push(b);
        self
    }

    fn mover(mut self, block: Block, by: Vec3, time: f32, button: Option<usize>, spin: Vec3, swing: Vec3) -> Self {
        self.l.movers.push(Mover { block, by, time, button, spin, swing });
        self
    }

    /// What the road is made of from here on.
    fn of(mut self, ground: Ground, colour: u32) -> Self {
        (self.ground, self.colour) = (ground, colour);
        self
    }

    /// From here on it is another room.
    fn into(mut self, place: Place) -> Self {
        self.l.rooms.push((self.x, place));
        self
    }

    fn road(self, len: f32) -> Self {
        let (g, c) = (self.ground, self.colour);
        self.paved(len, g, c)
    }

    fn paved(mut self, len: f32, ground: Ground, colour: u32) -> Self {
        let (x, y) = (self.x, self.y);
        self.x += len;
        self.block(Block::span(vec3(x, y - 1.6, -WIDE), vec3(x + len, y, WIDE), ground, colour))
    }

    fn gap(mut self, len: f32) -> Self {
        self.x += len;
        self
    }

    fn up(mut self, by: f32) -> Self {
        self.y += by;
        self.low = self.low.min(self.y);
        self
    }

    fn slope(mut self, run: f32, rise: f32, ground: Ground, colour: u32) -> Self {
        let (x, y) = (self.x, self.y);
        let rot = Quat::from_rotation_z(rise.atan2(run));
        self.x += run;
        self = self.up(rise);
        self.block(Block { at: vec3(x + run * 0.5, y + rise * 0.5, 0.0) - rot * Vec3::Y * 0.6, size: vec3(run.hypot(rise) + 0.2, 1.2, WIDE * 2.0), rot, ..Block::span(Vec3::ZERO, Vec3::ONE, ground, colour) })
    }

    /// Up in `n` steps of `high`, each `deep` long.
    fn stairs(mut self, n: usize, high: f32, deep: f32) -> Self {
        for _ in 0..n { self = self.up(high).road(deep) }
        self
    }

    /// Round things across the road, sticking out by `high`.
    fn bumps(mut self, n: usize, high: f32, every: f32, ground: Ground, colour: u32) -> Self {
        let (x0, y) = (self.x, self.y);
        let r = high.max(1.0) * 1.3;
        for i in 0..n {
            self = self.block(Block { at: vec3(x0 + (i as f32 + 0.5) * every, y + high - r, 0.0), size: vec3(r * 2.0, WIDE * 2.0 - 1.0, r * 2.0), rot: Quat::from_rotation_x(std::f32::consts::FRAC_PI_2), form: Form::Drum, ..Block::span(Vec3::ZERO, Vec3::ONE, ground, colour) });
        }
        self.road(n as f32 * every)
    }

    /// Half-buried stones, all over the road.
    fn rocks(mut self, len: f32, high: f32, ground: Ground, colour: u32) -> Self {
        let (x0, y) = (self.x, self.y);
        for i in 0..(len / 3.4) as usize {
            let r = high * (2.2 + (i % 3) as f32 * 0.7);
            let h = high * (0.7 + 0.3 * ((i * 7) % 4) as f32 / 3.0);
            self = self.block(Block { at: vec3(x0 + 3.0 + i as f32 * 3.4, y + h - r, [-7.0, 1.5, 8.0, -2.5, 5.0][i % 5]), size: Vec3::splat(r * 2.0), form: Form::Ball, ..Block::span(Vec3::ZERO, Vec3::ONE, ground, colour) });
        }
        self.road(len + 4.0)
    }

    /// Loose blocks lying about.
    fn litter(mut self, len: f32, size: f32, colours: &[u32]) -> Self {
        let (x0, y) = (self.x, self.y);
        for i in 0..(len / 2.6) as usize {
            let s = size * (0.8 + (i % 3) as f32 * 0.25);
            let (x, z) = (x0 + 3.0 + i as f32 * 2.6, [-8.0, 2.0, 7.0, -3.0, 9.5, -10.0, 0.0][i % 7]);
            self.l.props.push(Prop { block: Block::span(vec3(x, y + 0.03, z), vec3(x + s, y + s, z + s), Ground::Wood, colours[i % colours.len()]), density: 0.1, cargo: false });
        }
        self.road(len + 4.0)
    }

    fn belt(self, len: f32, speed: f32) -> Self {
        let (x, y) = (self.x, self.y);
        let mut m = self.block(Block::span(vec3(x, y - 1.6, -WIDE), vec3(x + len, y, WIDE), Ground::Rubber, DARK).flowing(speed));
        m.x += len;
        m
    }

    fn planks(mut self, n: usize, half: f32, colours: [u32; 2]) -> Self {
        let (x0, y, first) = (self.x, self.y, self.l.props.len());
        for i in 0..n {
            let x = x0 + 0.2 + i as f32 * 3.2;
            self.l.props.push(Prop { block: Block::span(vec3(x, y - 0.7, -half), vec3(x + 3.0, y - 0.1, half), Ground::Wood, colours[i % 2]), density: 0.5, cargo: false });
            self.l.pins.push(Pin { a: i.checked_sub(1).map(|k| first + k), b: first + i, at: vec3(x - 0.1, y - 0.4, 0.0), axis: Vec3::Z });
        }
        self.l.pins.push(Pin { a: None, b: first + n - 1, at: vec3(x0 + 0.1 + n as f32 * 3.2, y - 0.4, 0.0), axis: Vec3::Z });
        self.gap(n as f32 * 3.2 + 0.2)
    }

    /// Something to duck under.
    fn low(self, len: f32, high: f32, colour: u32) -> Self {
        let (x, y) = (self.x, self.y);
        self.road(len).block(Block::span(vec3(x + 4.0, y + high, -WIDE), vec3(x + len - 4.0, y + high + 2.4, WIDE), Ground::Wood, colour))
            .block(Block::span(vec3(x + 4.0, y, -WIDE), vec3(x + len - 4.0, y + high, -WIDE + 1.0), Ground::Wood, colour)).block(Block::span(vec3(x + 4.0, y, WIDE - 1.0), vec3(x + len - 4.0, y + high, WIDE), Ground::Wood, colour))
    }

    fn gate(mut self, colour: u32) -> Self {
        let (x, y, n) = (self.x, self.y, self.l.buttons.len());
        self.l.buttons.push(Button { at: vec3(x + 8.0, y + 0.2, 0.0), size: 7.0, latch: true, ..Button::PLATE });
        self.road(34.0).mover(Block::span(vec3(x + 26.0, y + 0.1, -WIDE), vec3(x + 27.0, y + 11.0, WIDE), Ground::Metal, colour), Vec3::Y * 11.5, 1.2, Some(n), Vec3::ZERO, Vec3::ZERO)
    }

    fn press(self, time: f32, colour: u32) -> Self {
        let (x, y) = (self.x, self.y);
        self.road(26.0).mover(Block::span(vec3(x + 12.0, y + 1.2, -10.0), vec3(x + 15.0, y + 7.0, 10.0), Ground::Metal, colour), Vec3::Y * 11.0, time, None, Vec3::ZERO, Vec3::ZERO)
    }

    /// A ball on a rope, swinging across.
    fn hammer(self, time: f32, colour: u32) -> Self {
        let (x, y) = (self.x, self.y);
        self.road(24.0).mover(Block { at: vec3(x + 12.0, y + 4.2, 0.0), size: Vec3::splat(6.0), form: Form::Ball, ..Block::span(Vec3::ZERO, Vec3::ONE, Ground::Metal, colour) }, Vec3::ZERO, time, None, Vec3::X * 0.8, Vec3::Y * 24.0)
    }

    fn rollers(self, n: usize, speed: f32) -> Self {
        let mut m = self;
        for i in 0..n {
            let at = vec3(m.x + 3.6 + i as f32 * 7.2, m.y - 3.5, 0.0);
            m = m.mover(Block { at, size: vec3(7.0, WIDE * 2.0 - 2.0, 7.0), rot: Quat::from_rotation_x(std::f32::consts::FRAC_PI_2), form: Form::Drum, ..Block::span(Vec3::ZERO, Vec3::ONE, Ground::Rubber, STEEL) }, Vec3::ZERO, 1.0, None, vec3(0.0, 0.0, -speed), Vec3::ZERO);
        }
        m.gap(n as f32 * 7.2)
    }

    fn windy(mut self, len: f32, blow: f32) -> Self {
        let (x, y) = (self.x, self.y);
        self.l.winds.push(Wind { zone: Zone::new([x, y, -WIDE], [x + len, y + 16.0, WIDE]), blow: Vec3::Z * blow });
        self.road(len)
    }

    /// A stretch of road with an arch in the middle, long enough to be put back on.
    fn check(mut self) -> Self {
        self.l.checks.push(Check { at: vec3(self.x + 18.0, self.y, 0.0), wide: WIDE * 2.0 });
        self.road(36.0)
    }

    /// Gold studs: how far back from here, how high, how far to the side.
    fn coins(mut self, all: &[[f32; 3]]) -> Self {
        let at = vec3(self.x, self.y, 0.0);
        self.l.coins.extend(all.iter().map(|c| at + vec3(-c[0], c[1], c[2])));
        self
    }

    fn flag(mut self, parts: usize, time: f32) -> Level {
        self = self.road(40.0);
        let (x, y) = (self.x, self.y);
        self.l.goal = Zone::new([x - 28.0, y - 0.5, -WIDE], [x - 2.0, y + 24.0, WIDE]);
        self.l.floor = self.low - 14.0;
        (self.l.par_parts, self.l.par_time) = (parts, time);
        self.l
    }
}

pub(super) fn make() -> Vec<Level> {
    use Ground as G;
    use Place as P;
    let toys = [RED, BLUE, GREEN, YELLOW];
    vec![
        Trip::new("House Tour", P::Bedroom, "Out of the bedroom, along the kitchen counter and into the living room.", "Something long and steady with every wheel driven. There are checkpoints, so nothing is lost by trying.", G::Wood, OAK)
            .gap(4.0).road(30.0).coins(&[[31.0, 2.5, 0.0], [12.0, 2.0, 7.0]]).up(-1.0).of(G::Wood, PINE).road(26.0).bumps(4, 0.5, 6.0, G::Plastic, RED).check()
            .slope(20.0, 5.0, G::Wood, YELLOW).road(20.0).gap(3.0).into(P::Kitchen).of(G::Tile, WHITE).road(34.0).coins(&[[17.0, 2.0, -8.0]]).up(-1.5).paved(24.0, G::Slippery, ICE).road(18.0).check()
            .stairs(2, 0.8, 14.0).coins(&[[7.0, 2.0, 8.0]]).road(16.0).gap(5.0).road(30.0).slope(24.0, -4.0, G::Wood, PINE).check()
            .into(P::LivingRoom).of(G::Carpet, 0x8a5a66).bumps(3, 0.8, 9.0, G::Fabric, 0xd98b6a).litter(24.0, 1.0, &toys).coins(&[[10.0, 2.0, 0.0]]).road(12.0).gap(4.0).flag(19, 30.0),
        Trip::new("The Long Shift", P::Garage, "One end of the garage to the other, over everything the mechanic left lying about.", "Grip for the ramps, length for the gaps. Weight at the back helps with one and hurts with the other.", G::Metal, STEEL)
            .bumps(5, 0.7, 5.0, G::Metal, CHROME).road(10.0).gap(6.0).coins(&[[3.0, 2.5, 0.0]]).road(30.0).slope(26.0, 9.0, G::Metal, CHROME).of(G::Concrete, STONE).check()
            .gap(5.0).up(-2.0).road(34.0).coins(&[[20.0, 2.0, 8.0], [14.0, 2.0, 8.0]]).gate(YELLOW).slope(24.0, -7.0, G::Metal, CHROME).road(14.0).check()
            .into(P::Workshop).of(G::Wood, WALNUT).planks(6, 9.0, [PINE, OAK]).road(20.0).stairs(3, 0.9, 10.0).coins(&[[25.0, 2.0, -8.0]]).road(14.0).litter(26.0, 1.3, &[OAK, PINE, WALNUT]).check()
            .low(34.0, 9.0, OAK).gap(6.5).road(30.0).belt(26.0, -5.0).coins(&[[13.0, 2.0, 0.0]]).road(8.0).flag(25, 35.0),
        Trip::new("Late Night Shopping", P::Mall, "Every escalator, every belt and the freshly mopped part.", "Belts that run against you want grip and a strong motor. Everything else wants speed.", G::Tile, TILE)
            .belt(30.0, 9.0).road(14.0).gap(7.0).coins(&[[3.5, 3.0, 0.0]]).road(32.0).stairs(4, 1.0, 5.0).road(12.0).check()
            .belt(34.0, -6.0).road(12.0).coins(&[[30.0, 2.0, -7.0], [6.0, 2.0, 7.0]]).slope(20.0, -4.0, G::Slippery, ICE).paved(24.0, G::Slippery, ICE).road(16.0).gate(BLUE).check()
            .gap(8.0).road(36.0).low(34.0, 9.0, NAVY).coins(&[[17.0, 2.0, 0.0]]).planks(7, 9.0, [0x8e8a83, TILE]).road(24.0).check()
            .stairs(5, 0.8, 6.0).road(10.0).belt(26.0, 8.0).gap(6.0).coins(&[[3.0, 2.5, 0.0], [20.0, 2.0, 8.0]]).road(26.0).slope(26.0, -5.0, G::Rubber, DARK).flag(21, 35.0),
        Trip::new("The Other End of the Garden", P::Backyard, "Past the pond, under the bench, over the compost. It was only a short walk for the gardener.", "Big wheels or springs. Stones throw small wheels about.", G::Grass, GRASS)
            .rocks(34.0, 0.8, G::Dirt, DIRT).coins(&[[20.0, 3.0, 0.0]]).slope(24.0, 6.0, G::Dirt, DIRT).road(14.0).gap(7.0).up(-2.0).road(34.0).check()
            .bumps(3, 1.2, 12.0, G::Rubber, GREEN).coins(&[[18.0, 3.4, 0.0]]).planks(8, 8.0, [PINE, OAK]).of(G::Stone, STONE).road(26.0).stairs(3, 1.1, 12.0).check()
            .low(36.0, 9.5, WALNUT).coins(&[[18.0, 2.0, 6.0]]).slope(26.0, -7.0, G::Grass, GRASS).of(G::Dirt, DIRT).rocks(30.0, 1.0, G::Stone, STONE).gap(8.0).road(34.0).check()
            .windy(36.0, 12.0).coins(&[[10.0, 2.0, 8.0], [26.0, 2.0, 8.0]]).of(G::Grass, GRASS).slope(24.0, 8.0, G::Grass, GRASS).road(16.0).gap(6.0).up(-3.0).flag(20, 45.0),
        Trip::new("Site Inspection", P::Site, "The whole building site before the concrete is dry.", "Wait for the press, then do not dawdle.", G::Concrete, STONE)
            .gap(7.0).road(34.0).slope(28.0, 10.0, G::Metal, 0xa8552f).coins(&[[14.0, 3.0, 8.0]]).road(20.0).planks(8, 8.0, [PINE, OAK]).road(20.0).check()
            .press(2.4, YELLOW).road(10.0).gap(9.0).coins(&[[4.5, 3.0, 0.0]]).up(-2.0).road(36.0).bumps(6, 0.9, 5.0, G::Metal, CHROME).check()
            .rocks(40.0, 1.0, G::Dirt, DIRT).coins(&[[22.0, 3.0, 0.0]]).stairs(4, 1.0, 8.0).road(14.0).gate(RED).gap(7.0).road(26.0).check()
            .windy(40.0, -14.0).coins(&[[20.0, 2.0, -8.0]]).slope(30.0, -9.0, G::Metal, STEEL).litter(30.0, 1.6, &[0xb5533c, 0xa04832]).road(10.0).gap(8.0).coins(&[[4.0, 3.0, 0.0]]).flag(25, 50.0),
        Trip::new("First Bell", P::Classroom, "Across the desks, through the washroom and back before the bell.", "The washroom floor is as smooth as it looks. Keep the wheels straight.", G::Wood, PINE)
            .gap(5.0).road(26.0).gap(7.0).road(26.0).gap(9.0).coins(&[[4.5, 3.0, 0.0], [40.0, 3.0, 0.0]]).road(36.0).stairs(3, 1.1, 9.0).check()
            .hammer(3.6, RED).road(10.0).slope(24.0, -3.3, G::Paper, BLUE).road(18.0).into(P::Bathroom).of(G::Tile, WHITE).paved(40.0, G::Slippery, ICE).coins(&[[20.0, 2.0, 7.0]]).check()
            .bumps(4, 1.0, 8.0, G::Plastic, MINT).gap(8.0).road(34.0).belt(26.0, -6.0).coins(&[[13.0, 2.0, 0.0]]).road(14.0).slope(26.0, 7.0, G::Tile, WHITE).check()
            .into(P::Classroom).of(G::Wood, PINE).gap(9.0).up(-3.0).road(36.0).low(34.0, 9.5, WALNUT).coins(&[[17.0, 2.0, -6.0]]).planks(9, 8.0, [YELLOW, PINE]).road(24.0).gap(8.0).flag(19, 25.0),
        Trip::new("The Ice Road", P::Winter, "Snow, wind, ice, and then more of all three.", "Spikes. Or a lot of weight. Or a lot of patience.", G::Fabric, SNOW)
            .paved(36.0, G::Slippery, ICE).coins(&[[18.0, 2.0, -7.0]]).road(12.0).slope(26.0, 5.0, G::Fabric, SNOW).road(16.0).gap(8.0).road(34.0).check()
            .windy(44.0, 16.0).coins(&[[22.0, 2.0, 8.0]]).rocks(34.0, 1.1, G::Fabric, 0xdfe8f0).gap(9.0).coins(&[[4.5, 3.0, 0.0]]).up(-2.0).road(36.0).check()
            .slope(30.0, 6.0, G::Slippery, ICE).road(20.0).planks(9, 8.0, [WALNUT, OAK]).road(22.0).bumps(5, 1.1, 7.0, G::Wood, WALNUT).coins(&[[17.0, 3.5, 0.0]]).check()
            .paved(20.0, G::Slippery, ICE).gap(7.0).road(34.0).windy(36.0, -16.0).slope(28.0, -8.0, G::Slippery, ICE).coins(&[[14.0, 2.5, 0.0]]).road(20.0).stairs(4, 1.1, 9.0).flag(14, 35.0),
        Trip::new("Moonwalk", P::Moon, "Gaps that would be madness at home. Here everything comes down slowly.", "Take a run at the gaps and keep the nose up. Too fast over a bump and you are gone.", G::Dirt, DUST)
            .gap(11.0).coins(&[[5.5, 4.5, 0.0]]).road(40.0).rocks(34.0, 1.1, G::Stone, 0x8e8e96).slope(26.0, 7.0, G::Dirt, DUST).road(18.0).gap(12.0).up(-3.0).road(40.0).check()
            .bumps(4, 1.3, 11.0, G::Stone, 0x8e8e96).coins(&[[16.0, 4.0, 0.0]]).gate(BLUE).stairs(3, 1.4, 12.0).road(12.0).gap(12.0).road(40.0).check()
            .press(3.0, RED).slope(30.0, -7.0, G::Dirt, DUST).road(20.0).planks(10, 9.0, [CHROME, STEEL]).coins(&[[16.0, 2.0, 0.0]]).road(26.0).gap(13.0).up(-2.0).coins(&[[6.5, 5.0, 0.0]]).road(40.0).check()
            .rocks(44.0, 1.3, G::Stone, 0x8e8e96).slope(28.0, 10.0, G::Metal, CHROME).road(20.0).gap(12.0).up(-4.0).road(20.0).coins(&[[10.0, 2.0, 8.0]]).flag(25, 65.0),
        Trip::new("All the Way Across the Lake", P::Lake, "Jetties, logs, planks and stepping stones. Nobody said there was a bridge.", "What is loose moves under you. Long machines notice less of it.", G::Wood, PINE)
            .planks(10, 10.0, [OAK, WALNUT]).coins(&[[16.0, 2.0, 0.0]]).road(24.0).gap(8.0).road(26.0).gap(9.0).coins(&[[4.5, 3.0, 0.0]]).road(36.0).check()
            .bumps(6, 1.2, 6.5, G::Wood, WALNUT).of(G::Stone, STONE).rocks(38.0, 1.2, G::Stone, 0x86806f).coins(&[[20.0, 3.4, 0.0]]).slope(24.0, 6.0, G::Wood, OAK).road(18.0).check()
            .of(G::Wood, PINE).windy(40.0, 11.0).gap(8.0).up(-2.0).road(36.0).rollers(4, 1.6).coins(&[[14.0, 3.0, 0.0]]).road(30.0).planks(10, 8.0, [OAK, PINE]).road(24.0).check()
            .stairs(4, 1.0, 10.0).hammer(4.0, STONE).road(16.0).gap(8.0).coins(&[[4.0, 3.0, 0.0]]).up(-3.0).road(36.0).rocks(30.0, 1.0, G::Stone, STONE).coins(&[[16.0, 3.0, 0.0]]).road(10.0).gap(8.0).flag(30, 50.0),
        Trip::new("The Grand Tour", P::Bedroom, "Where it all began, and then every room there is. Bring sandwiches.", "By now you know everything there is to know. Use all of it.", G::Wood, OAK)
            .gap(6.0).road(34.0).stairs(3, 1.1, 10.0).coins(&[[15.0, 2.0, 8.0]]).road(10.0).gap(8.0).road(36.0).check()
            .slope(26.0, -3.3, G::Paper, RED).bumps(5, 1.0, 7.0, G::Plastic, BLUE).coins(&[[17.0, 3.4, 0.0]]).road(12.0).into(P::Kitchen).of(G::Tile, WHITE).paved(36.0, G::Slippery, ICE).belt(26.0, -7.0).road(16.0).gap(8.0).coins(&[[4.0, 3.0, 0.0]]).road(30.0).check()
            .low(36.0, 9.5, 0x6f8f8a).press(3.0, RED).slope(26.0, 7.0, G::Wood, PINE).road(16.0).planks(8, 8.0, [PINE, OAK]).coins(&[[12.0, 2.0, 0.0]]).road(24.0).check()
            .into(P::LivingRoom).of(G::Carpet, 0x8a5a66).bumps(4, 1.2, 9.0, G::Fabric, 0x7fa37a).litter(34.0, 1.2, &toys).gap(9.0).coins(&[[4.5, 3.0, 0.0]]).up(-3.0).road(36.0).gate(YELLOW).check()
            .into(P::Party).of(G::Fabric, 0xe58aa8).stairs(5, 1.0, 7.0).coins(&[[17.0, 2.0, -8.0]]).road(10.0).hammer(4.4, 0x7c5aa6).belt(30.0, 10.0).road(14.0).gap(8.0).up(-2.0).road(38.0).check()
            .into(P::Mall).of(G::Tile, TILE).windy(40.0, 11.0).rocks(34.0, 0.9, G::Glass, 0xa8c8d0).coins(&[[18.0, 3.0, 0.0]]).slope(28.0, 9.0, G::Rubber, DARK).road(20.0).gap(8.0).up(-4.0).road(20.0).coins(&[[10.0, 2.0, 0.0], [16.0, 2.0, 0.0]]).flag(18, 95.0),
    ]
}
