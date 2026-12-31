//! The hundred levels of the story, twenty places of five, and ten big journeys after them. The
//! first forty are here.
//!
//! Every one is won by at least two different reference machines using only parts unlocked by
//! then: see `tests/winnable.rs`.

pub mod arenas;
pub mod fields;
pub mod puzzles;
pub mod tracks;
pub mod custom;
mod journeys;
mod low;
mod more;
mod odd;

use crate::level::{Block, Button, Form, Ground, Level, Mover, Pin, Place, Prop, Sport, Zone};
use glam::{Quat, Vec3, vec3};
use std::sync::LazyLock;

static ALL: LazyLock<Vec<Level>> = LazyLock::new(make);

/// The story, in order. Level numbers shown to players are index + 1.
pub fn all() -> &'static [Level] {
    &ALL
}

/// Parts available when playing story level `number` (1-based).
pub fn unlocked(number: u8) -> impl Iterator<Item = u16> {
    crate::catalog::all().iter().enumerate().filter(move |(_, p)| p.unlock < number.max(1)).map(|(i, _)| i as u16)
}

/// Levels that hand out parts. Those after them are the journeys: long, with checkpoints.
pub const STORY: usize = 100;

/// Which story level one has to have finished before this one opens.
pub fn after(number: usize) -> usize {
    if (STORY + 1..=ALL.len()).contains(&number) { (number - STORY) * 10 } else { number.saturating_sub(1) }
}

/// The story level whose parts are there when this one is played. Journeys open on the way, so
/// they have to be winnable with less than their number suggests.
pub fn means(number: u8) -> u8 {
    if (101..=110).contains(&number) { (number - 100) * 10 + 1 } else { number }
}

/// Numbers of all the places made for a game. Crossings are the story and the journeys.
pub fn places(sport: Sport) -> Vec<usize> {
    match sport {
        Sport::Cross => (1..=ALL.len()).collect(),
        Sport::Battle => (arenas::FIRST..arenas::FIRST + arenas::all().len()).collect(),
        Sport::Laps => (tracks::FIRST..tracks::FIRST + tracks::all().len()).collect(),
        _ => fields::all().iter().enumerate().filter(|(_, l)| l.sport == sport).map(|(i, _)| fields::FIRST + i).collect(),
    }
}

static YARD: LazyLock<Level> = LazyLock::new(test_yard);

/// Level 0: a flat floor with one of everything, for trying things out.
pub fn yard() -> &'static Level {
    &YARD
}

/// Level by the number players see; 0 is the test yard, arenas follow far behind the story.
pub fn number(n: usize) -> &'static Level {
    if let Some(l) = n.checked_sub(arenas::FIRST).and_then(|i| arenas::all().get(i)) { return l }
    if let Some(l) = n.checked_sub(tracks::FIRST).and_then(|i| tracks::all().get(i)) { return l }
    if let Some(l) = n.checked_sub(fields::FIRST).and_then(|i| fields::all().get(i)) { return l }
    if let Some(l) = n.checked_sub(puzzles::FIRST).and_then(|i| puzzles::all().get(i)) { return l }
    n.checked_sub(1).and_then(|i| ALL.get(i)).unwrap_or(&YARD)
}

fn test_yard() -> Level {
    use Ground as G;
    let mut m = Make::new("Test Yard", Place::Workshop, "A bit of everything and nothing to lose.", "There is no wrong way to use the yard.")
        .slab(-60.0, 120.0, 0.0, 2.0, G::Wood, PINE)
        .slab(8.0, 20.0, 0.8, 0.8, G::Paper, RED)
        .ramp(30.0, 0.0, 14.0, 5.0, G::Metal, CHROME).slab(43.9, 54.0, 5.0, 5.0, G::Metal, STEEL).ramp(54.0, 5.0, 14.0, -5.0, G::Slippery, 0xbfe0ea);
    for i in 0..5 {
        m = m.drum(76.0 + i as f32 * 4.0, -0.3, 1.2, G::Metal, [CHROME, 0xb8733c][i % 2]);
    }
    for i in 0..6 {
        m = m.prop(Block::span(vec3(-6.0 + i as f32 * 2.4, 0.05, 9.0), vec3(-4.2 + i as f32 * 2.4, 1.8, 10.8), G::Wood, [RED, BLUE, GREEN, YELLOW][i % 4]), 0.12, false);
    }
    m.goal(104.0, 118.0, 0.0).par(20, 12.0)
}

const OAK: u32 = 0xb98552;
const PINE: u32 = 0xd9b27c;
const WALNUT: u32 = 0x7a4e32;
const STEEL: u32 = 0x9aa3ad;
const CHROME: u32 = 0xc9d0d6;
const WHITE: u32 = 0xe9e6df;
const RED: u32 = 0xc4453a;
const BLUE: u32 = 0x3f6fae;
const GREEN: u32 = 0x5b9150;
const YELLOW: u32 = 0xe0b13c;
const STONE: u32 = 0x9b958a;
const GRASS: u32 = 0x5f9a45;
const DIRT: u32 = 0x8a6442;
const SAND: u32 = 0xe0c78c;
const DARK: u32 = 0x3d434c;

/// Far enough down that falling off reads as falling off.
const BELOW: f32 = -46.0;
const WIDE: f32 = 13.0;

struct Make(Level);

impl Make {
    fn new(name: &'static str, place: Place, blurb: &'static str, tip: &'static str) -> Self {
        let mut l = Level::new(name, place, blurb, tip);
        l.start = vec3(-18.0, 0.0, 0.0);
        l.floor = -14.0;
        Self(l)
    }

    fn block(mut self, b: Block) -> Self {
        self.0.blocks.push(b);
        self
    }

    /// Surface from x0 to x1 with its top at y, across the whole lane, `thick` deep.
    fn slab(self, x0: f32, x1: f32, y: f32, thick: f32, ground: Ground, colour: u32) -> Self {
        self.block(Block::span(vec3(x0, y - thick, -WIDE), vec3(x1, y, WIDE), ground, colour))
    }

    /// Furniture: a top with four legs down to the floor of the room.
    fn table(self, x0: f32, x1: f32, y: f32, ground: Ground, colour: u32) -> Self {
        let mut m = self.slab(x0, x1, y, 1.6, ground, colour);
        for x in [x0 + 2.0, x1 - 2.0] {
            for z in [-WIDE + 2.0, WIDE - 2.0] {
                m = m.block(Block::span(vec3(x - 1.0, BELOW, z - 1.0), vec3(x + 1.0, y - 1.6, z + 1.0), ground, colour));
            }
        }
        m
    }

    /// A cabinet or plinth: solid to the floor.
    fn cabinet(self, x0: f32, x1: f32, y: f32, ground: Ground, top: u32, body: u32) -> Self {
        let stuff = match self.0.place {
            Place::Backyard | Place::Winter | Place::FrontYard => Ground::Brick,
            Place::Floor => Ground::Paper,
            Place::Beach => Ground::Sand,
            Place::Mall | Place::Playground | Place::Site | Place::Museum => Ground::Concrete,
            Place::Garage => Ground::Metal,
            _ => Ground::Wood,
        };
        self.slab(x0, x1, y, 1.2, ground, top).block(Block::span(vec3(x0 + 0.6, BELOW, -WIDE + 0.6), vec3(x1 - 0.6, y - 1.2, WIDE - 0.6), stuff, body))
    }

    /// A slope starting at (x, y) and rising `rise` over `run`.
    fn ramp(self, x: f32, y: f32, run: f32, rise: f32, ground: Ground, colour: u32) -> Self {
        let angle = rise.atan2(run);
        let len = (rise * rise + run * run).sqrt();
        let mid = vec3(x + run * 0.5, y + rise * 0.5, 0.0) - Quat::from_rotation_z(angle) * Vec3::Y * 0.6;
        self.block(Block { at: mid, size: vec3(len + 0.1, 1.2, WIDE * 2.0), rot: Quat::from_rotation_z(angle), ..Block::span(Vec3::ZERO, Vec3::ONE, ground, colour) })
    }

    fn drum(self, x: f32, y: f32, r: f32, ground: Ground, colour: u32) -> Self {
        self.block(Block { at: vec3(x, y, 0.0), size: vec3(r * 2.0, WIDE * 2.0 - 1.0, r * 2.0), rot: Quat::from_rotation_x(std::f32::consts::FRAC_PI_2), form: Form::Drum, ..Block::span(Vec3::ZERO, Vec3::ONE, ground, colour) })
    }

    fn prop(mut self, block: Block, density: f32, cargo: bool) -> Self {
        self.0.props.push(Prop { block, density, cargo });
        self
    }

    fn goal(mut self, x0: f32, x1: f32, y: f32) -> Self {
        self.0.goal = Zone::new([x0, y - 0.5, -WIDE], [x1, y + 24.0, WIDE]);
        self
    }

    fn par(mut self, parts: usize, time: f32) -> Level {
        (self.0.par_parts, self.0.par_time) = (parts, time);
        self.0
    }
}

fn make() -> Vec<Level> {
    use Ground as G;
    use Place as P;
    let desk = |name, blurb, tip| Make::new(name, P::Bedroom, blurb, tip).table(-37.0, 0.0, 0.0, G::Wood, OAK);
    let counter = |name, blurb, tip| Make::new(name, P::Kitchen, blurb, tip).cabinet(-37.0, 0.0, 0.0, G::Tile, WHITE, 0x6f8f8a);
    let bench = |name, blurb, tip| Make::new(name, P::Garage, blurb, tip).table(-37.0, 0.0, 0.0, G::Metal, STEEL);
    let lounge = |name, blurb, tip| Make::new(name, P::LivingRoom, blurb, tip).cabinet(-37.0, 0.0, 0.0, G::Carpet, 0x8a5a66, WALNUT);
    let mall = |name, blurb, tip| Make::new(name, P::Mall, blurb, tip).cabinet(-37.0, 0.0, 0.0, G::Tile, 0xd8d3c8, 0x8e8a83);
    let yard = |name, blurb, tip| Make::new(name, P::Backyard, blurb, tip).cabinet(-37.0, 0.0, 0.0, G::Grass, GRASS, DIRT);
    let park = |name, blurb, tip| Make::new(name, P::Playground, blurb, tip).cabinet(-37.0, 0.0, 0.0, G::Rubber, 0xb5533c, 0x6b6f76);
    let shop = |name, blurb, tip| Make::new(name, P::Workshop, blurb, tip).table(-37.0, 0.0, 0.0, G::Wood, WALNUT);

    let mut all = vec![
        // ---------------------------------------------------------------- 1-5 bedroom
        desk("First Gap", "Two desks, one small gap. Build something with wheels, wire its motors, and cross.", "Wheels on both ends of a long beam. When the front hangs over the gap, the back must still hold it up.")
            .table(3.0, 40.0, 0.0, G::Wood, PINE).goal(14.0, 38.0, 0.0).par(13, 4.0),
        desk("Mind the Gap", "The same idea, but wider.", "Longer machines cross wider gaps. Put the weight at the back so the nose reaches over.")
            .table(6.0, 44.0, 0.0, G::Wood, PINE).goal(17.0, 42.0, 0.0).par(18, 4.5),
        desk("Textbook", "A maths book is in the way. As usual.", "A wheel climbs a step lower than its middle. Bigger wheels, or drive on the front ones.")
            .slab(0.0, 50.0, 0.0, 1.6, G::Wood, OAK).slab(6.0, 20.0, 1.1, 1.1, G::Paper, RED).goal(28.0, 48.0, 0.0).par(13, 6.0),
        desk("Ruler Bridge", "A ruler joins the desks. It is not very wide.", "Drive slowly, or build narrow. You can wire steering to a second stick axis.")
            .block(Block::span(vec3(-1.0, 0.0, -5.0), vec3(27.0, 0.35, 5.0), G::Plastic, YELLOW)).table(26.0, 60.0, 0.0, G::Wood, PINE).goal(36.0, 58.0, 0.0).par(17, 6.0),
        desk("Long Reach", "This gap swallows ordinary cars.", "Three or more pairs of wheels keep the machine level while one pair is in the air. Or put a heavy weight at the back.")
            .table(10.0, 48.0, 0.0, G::Wood, PINE).goal(22.0, 46.0, 0.0).par(20, 8.0),
        // ---------------------------------------------------------------- 6-10 kitchen
        counter("Chopping Board", "Up the board to the high counter.", "Drive all the wheels: on a slope the back ones carry the weight.")
            .ramp(0.0, 0.0, 26.0, 10.0, G::Wood, PINE).cabinet(25.8, 60.0, 10.0, G::Tile, WHITE, 0x6f8f8a).goal(36.0, 58.0, 10.0).par(14, 5.5),
        counter("Wet Counter", "Someone left the tap on.", "Speed carries you over slippery patches. Weight over the driven wheels helps too.")
            .slab(0.0, 24.0, 0.0, 1.2, G::Slippery, 0xbfe0ea).ramp(24.0, 0.0, 14.0, 1.8, G::Slippery, 0xbfe0ea).cabinet(38.0, 70.0, 1.8, G::Tile, WHITE, 0x6f8f8a).goal(46.0, 68.0, 1.8).par(14, 5.5),
        counter("Down to the Table", "A gap and a drop. Land on your wheels.", "Springs or fat wheels soak up a landing. Going slowly helps the nose reach first.")
            .table(8.0, 48.0, -3.0, G::Wood, OAK).goal(20.0, 46.0, -3.0).par(15, 4.0),
        counter("Under the Shelf", "Low bridge. Mind your head.", "Keep everything under six studs. The receiver can sit between the wheels.")
            .slab(0.0, 60.0, 0.0, 1.2, G::Tile, WHITE).block(Block::span(vec3(8.0, 5.6, -WIDE), vec3(34.0, 8.0, WIDE), G::Wood, WALNUT)).goal(40.0, 58.0, 0.0).par(16, 6.0),
        counter("Stack of Plates", "Three steps, each taller than it looks.", "Gears make a motor stronger. So do bigger wheels at the front.")
            .slab(0.0, 60.0, 0.0, 1.2, G::Tile, WHITE).slab(4.0, 60.0, 1.2, 1.2, G::Tile, BLUE).slab(14.0, 60.0, 2.4, 1.2, G::Tile, WHITE).slab(24.0, 60.0, 3.6, 1.2, G::Tile, BLUE).goal(36.0, 58.0, 3.6).par(15, 7.5),
        // ---------------------------------------------------------------- 11-15 garage
        bench("Loading Ramp", "Steel ramp, thirty degrees.", "A long wheelbase will not tip over backwards. Put the heavy things at the front.")
            .ramp(0.0, 0.0, 26.0, 15.0, G::Metal, CHROME).cabinet(25.8, 60.0, 15.0, G::Concrete, STONE, DARK).goal(36.0, 58.0, 15.0).par(19, 5.0),
        bench("Toolbox", "Over the toolbox lid.", "Large wheels climb what small ones only push against.")
            .slab(0.0, 60.0, 0.0, 1.6, G::Metal, STEEL).slab(8.0, 24.0, 2.0, 2.0, G::Metal, RED).goal(34.0, 58.0, 0.0).par(15, 7.0),
        (0..7).fold(bench("Pipe Run", "Seven pipes, no way round.", "Tracks do not care about gaps between things. Long wheelbases help."), |m, i| m.drum(6.0 + i as f32 * 4.5, -0.1, 1.1, G::Metal, [CHROME, 0xb8733c][i % 2]))
            .slab(0.0, 70.0, 0.0, 1.6, G::Concrete, STONE).goal(46.0, 68.0, 0.0).par(19, 8.5),
        bench("Oil Slick", "A slope with something shiny on it.", "Spikes grip where rubber cannot. Or winch yourself up. Or take a run at it.")
            .slab(0.0, 10.0, 0.0, 1.6, G::Metal, STEEL).ramp(10.0, 0.0, 26.0, 7.0, G::Slippery, 0x2c3038).cabinet(35.8, 70.0, 7.0, G::Concrete, STONE, DARK).goal(44.0, 68.0, 7.0).par(14, 6.0),
        bench("Inspection Pit", "Fourteen studs of nothing.", "More than twice as long as the gap, with the weight at the back while the front crosses.")
            .cabinet(14.0, 56.0, 0.0, G::Concrete, STONE, DARK).goal(30.0, 54.0, 0.0).par(19, 5.5),
        // ---------------------------------------------------------------- 16-20 living room
        {
            let mut m = lounge("Cushions", "Soft hills, one after another.", "Springs keep all the wheels on the ground.").slab(0.0, 80.0, 0.0, 1.6, G::Fabric, 0x5c7f9e);
            for i in 0..4 {
                m = m.drum(9.0 + i as f32 * 10.0, -3.4 + (i % 2) as f32 * 0.5, 5.0, G::Fabric, [0xd98b6a, 0x7fa37a][i % 2]);
            }
            m.goal(54.0, 78.0, 0.0).par(28, 8.5)
        },
        lounge("Sofa Climb", "The arm of the sofa is steeper than it looked.", "Low and long. If the front lifts, move weight forwards.")
            .ramp(0.0, 0.0, 22.0, 17.2, G::Fabric, 0x7a8f6a).cabinet(21.8, 60.0, 17.2, G::Fabric, 0x7a8f6a, WALNUT).goal(32.0, 58.0, 17.2).par(16, 5.5),
        {
            let mut m = lounge("Toy Box", "Nobody tidied up.", "Push through with weight, or roll over the top.").slab(0.0, 80.0, 0.0, 1.6, G::Carpet, 0x8a5a66);
            for i in 0..18 {
                let (x, z) = (8.0 + (i % 6) as f32 * 5.0, -8.0 + (i / 6) as f32 * 8.0 + (i % 2) as f32 * 1.5);
                let s = 1.6 + (i % 3) as f32 * 0.5;
                m = m.prop(Block::span(vec3(x, 0.05, z - s * 0.5), vec3(x + s, s, z + s * 0.5), G::Wood, [RED, BLUE, GREEN, YELLOW][i % 4]), 0.12, false);
            }
            m.goal(50.0, 78.0, 0.0).par(8, 6.0)
        },
        {
            let mut m = lounge("Doorbell", "The gate opens when somebody stands on the plate.", "Drive over the plate. It stays pressed.").slab(0.0, 80.0, 0.0, 1.6, G::Carpet, 0x8a5a66)
                .block(Block::span(vec3(30.0, 0.0, -WIDE), vec3(32.0, 14.0, -9.0), G::Wood, WALNUT)).block(Block::span(vec3(30.0, 0.0, 9.0), vec3(32.0, 14.0, WIDE), G::Wood, WALNUT));
            m.0.buttons.push(Button { at: vec3(14.0, 0.2, 0.0), size: 7.0, latch: true, ..Button::PLATE });
            m.0.movers.push(Mover { block: Block::span(vec3(30.5, 0.05, -9.0), vec3(31.5, 11.0, 9.0), G::Wood, RED), by: vec3(0.0, 10.5, 0.0), time: 1.6, button: Some(0), spin: Vec3::ZERO, swing: Vec3::ZERO });
            m.goal(42.0, 78.0, 0.0).par(15, 5.0)
        },
        {
            let mut m = lounge("Dumb Waiter", "A tray goes up and down between the sideboard and the shelf.", "Wait at the edge. Drive on when it is level, off when it is at the top.");
            m.0.movers.push(Mover { block: Block::span(vec3(0.6, -1.0, -WIDE), vec3(33.4, -0.0, WIDE), G::Metal, CHROME), by: vec3(0.0, 12.0, 0.0), time: 5.0, button: None, spin: Vec3::ZERO, swing: Vec3::ZERO });
            m.cabinet(34.0, 72.0, 12.0, G::Wood, PINE, WALNUT).goal(46.0, 70.0, 12.0).par(10, 23.0)
        },
        // ---------------------------------------------------------------- 21-25 mall
        (0..8).fold(mall("Stopped Escalator", "Eight steps. It is out of order.", "Wheels taller than the step, or a track long enough to lie across two."), |m, i| m.slab(4.0 + i as f32 * 4.0, 90.0, 1.2 * (i + 1) as f32, 1.2, G::Metal, [STEEL, 0x7f8790][i % 2]))
            .slab(0.0, 90.0, 0.0, 1.2, G::Tile, 0xd8d3c8).goal(46.0, 88.0, 9.6).par(15, 8.0),
        mall("Just Mopped", "Shiny floor, tilted towards the drop.", "Aim uphill a little, and keep moving.")
            .block(Block { at: vec3(30.0, -0.55, 0.0), size: vec3(60.4, 1.0, WIDE * 2.0), rot: Quat::from_rotation_x(0.05), ..Block::span(Vec3::ZERO, Vec3::ONE, G::Slippery, 0xe8eef2) }).cabinet(60.0, 90.0, 0.0, G::Tile, 0xd8d3c8, 0x8e8a83).goal(68.0, 88.0, 0.0).par(8, 7.0),
        {
            let mut m = mall("Fountain", "Coins at the bottom, wet all the way across.", "Foam and floats hold you up. Wheels paddle a little; propellers push a lot.")
                .cabinet(40.0, 80.0, 0.0, G::Tile, 0xd8d3c8, 0x8e8a83).block(Block::span(vec3(-1.0, -14.0, -WIDE), vec3(41.0, -12.0, WIDE), G::Tile, BLUE)).ramp(-2.0, 0.6, 9.0, -5.0, G::Stone, STONE).ramp(33.0, -4.4, 9.0, 4.6, G::Stone, STONE);
            m.0.water.push(Zone::new([-1.0, -12.0, -WIDE], [41.0, -1.4, WIDE]));
            m.goal(48.0, 78.0, 0.0).par(15, 9.0)
        },
        {
            let mut m = mall("Special Delivery", "Get the parcel to the flag as well as yourself.", "Push it, scoop it, or tow it. A wide flat nose keeps it straight.").slab(0.0, 90.0, 0.0, 1.2, G::Tile, 0xd8d3c8);
            for z in [-WIDE, WIDE - 1.0] {
                m = m.block(Block::span(vec3(0.0, 0.0, z), vec3(90.0, 1.5, z + 1.0), G::Glass, 0xa8c8d0));
            }
            m.prop(Block::span(vec3(6.0, 0.05, -2.0), vec3(10.0, 4.0, 2.0), G::Paper, 0xc89a62), 0.1, true).goal(46.0, 88.0, 0.0).par(8, 7.0)
        },
        mall("Atrium", "Seventeen studs, three floors down.", "Long, light at the front, heavy at the back. Or fire a grapple. Or grow wings.")
            .cabinet(17.0, 64.0, 0.0, G::Tile, 0xd8d3c8, 0x8e8a83).goal(36.0, 62.0, 0.0).par(22, 5.0),
        // ---------------------------------------------------------------- 26-30 backyard
        {
            let mut m = yard("Molehills", "The lawn has seen better days.", "Big wheels, or springs, or both.").slab(0.0, 90.0, 0.0, 2.0, G::Grass, GRASS);
            for i in 0..14 {
                let (x, z, r) = (8.0 + i as f32 * 3.4, [-7.0, 1.0, 7.0, -2.0][i % 4], 3.0 + (i % 3) as f32 * 0.7);
                m = m.block(Block { at: vec3(x, -r * 0.55, z), size: Vec3::splat(r * 2.0), form: Form::Ball, ..Block::span(Vec3::ZERO, Vec3::ONE, G::Dirt, DIRT) });
            }
            m.goal(62.0, 88.0, 0.0).par(15, 8.5)
        },
        (0..3).fold(yard("Garden Hose", "Thick pipes across the path, and a kerb at the end.", "Drive every wheel you have."), |m, i| m.drum(10.0 + i as f32 * 11.0, 0.2, 1.7, G::Rubber, GREEN))
            .slab(0.0, 90.0, 0.0, 2.0, G::Stone, STONE).slab(44.0, 90.0, 1.8, 1.8, G::Stone, STONE).goal(56.0, 88.0, 1.8).par(15, 9.5),
        {
            let mut m = yard("Duck Pond", "Wide water and a muddy bank.", "You need grip for the bank as well as something that floats.")
                .cabinet(50.0, 90.0, 1.0, G::Grass, GRASS, DIRT).block(Block::span(vec3(-1.0, -14.0, -WIDE), vec3(51.0, -12.0, WIDE), G::Sand, SAND)).ramp(-2.0, 0.6, 10.0, -5.5, G::Dirt, DIRT).ramp(38.0, -5.4, 14.0, 6.6, G::Dirt, DIRT);
            m.0.water.push(Zone::new([-1.0, -12.0, -WIDE], [51.0, -1.4, WIDE]));
            for (x, z) in [(14.0, -8.0), (24.0, 7.0), (31.0, -6.0)] {
                m = m.prop(Block { form: Form::Drum, ..Block::span(vec3(x, -1.4, z - 2.5), vec3(x + 5.0, -1.0, z + 2.5), G::Grass, 0x4c8a3c) }, 0.08, false);
            }
            m.goal(60.0, 88.0, 1.0).par(15, 10.5)
        },
        (0..4).fold(yard("Garden Steps", "Four stone steps, knee high to a machine.", "Geared-down big wheels, front and back."), |m, i| m.slab(6.0 + i as f32 * 9.0, 90.0, 1.6 * (i + 1) as f32, 1.6, G::Stone, [STONE, 0x8a857c][i % 2]))
            .slab(0.0, 90.0, 0.0, 2.0, G::Grass, GRASS).goal(48.0, 88.0, 6.4).par(15, 8.0),
        yard("Low Wall", "Taller than most wheels, straight up.", "Monster wheels can do it. So can a servo arm that lifts the nose, or a grapple.")
            .slab(0.0, 80.0, 0.0, 2.0, G::Grass, GRASS).slab(12.0, 22.0, 2.6, 2.6, G::Brick, 0xa4553f).goal(34.0, 78.0, 0.0).par(15, 5.0),
        // ---------------------------------------------------------------- 31-35 playground
        {
            let mut m = park("Seesaw", "It tips when you pass the middle.", "Keep going gently and let it come down.");
            m = m.prop(Block::span(vec3(1.0, -0.9, -8.0), vec3(37.0, -0.1, 8.0), G::Wood, YELLOW), 0.35, false).block(Block::span(vec3(17.5, BELOW, -5.0), vec3(20.5, -1.6, 5.0), G::Metal, BLUE));
            m.0.pins.push(Pin { a: None, b: 0, at: vec3(19.4, -0.5, 0.0), axis: Vec3::Z });
            m.block(Block::span(vec3(1.0, -7.0, -9.0), vec3(5.0, -1.2, 9.0), G::Metal, BLUE)).block(Block::span(vec3(33.0, -7.5, -9.0), vec3(37.0, -3.4, 9.0), G::Metal, BLUE))
                .cabinet(38.0, 80.0, -2.6, G::Rubber, 0x3c7a8a, 0x6b6f76).goal(48.0, 78.0, -2.6).par(16, 6.0)
        },
        {
            let mut m = park("Plank Bridge", "It sways. It is probably fine.", "Light machines with a long wheelbase upset it least.");
            const N: usize = 10;
            for i in 0..N {
                let x = 0.2 + i as f32 * 3.2;
                m = m.prop(Block::span(vec3(x, -0.7, -8.0), vec3(x + 3.0, -0.1, 8.0), G::Wood, [OAK, PINE][i % 2]), 0.5, false);
                m.0.pins.push(Pin { a: i.checked_sub(1), b: i, at: vec3(x - 0.1, -0.4, 0.0), axis: Vec3::Z });
            }
            m.0.pins.push(Pin { a: None, b: N - 1, at: vec3(0.2 + N as f32 * 3.2 - 0.1, -0.4, 0.0), axis: Vec3::Z });
            m.cabinet(32.4, 76.0, 0.0, G::Rubber, 0x3c7a8a, 0x6b6f76).goal(44.0, 74.0, 0.0).par(25, 4.5)
        },
        park("Up the Slide", "Everyone knows you are not supposed to.", "Spikes, and weight at the front. A gyro helps the brave.")
            .ramp(0.0, 0.0, 24.0, 17.0, G::Slippery, RED).cabinet(23.8, 64.0, 17.0, G::Rubber, 0x3c7a8a, 0x6b6f76).goal(34.0, 62.0, 17.0).par(14, 7.0),
        {
            let mut m = park("Sandpit", "Dunes, and a buried bucket or two.", "Wide wheels, or tracks.").slab(0.0, 90.0, 0.0, 2.0, G::Sand, SAND);
            for i in 0..5 {
                let x = 6.0 + i as f32 * 10.0;
                let h = 2.4 + (i % 3) as f32 * 0.9;
                m = m.ramp(x, 0.0, 5.0, h, G::Sand, SAND).ramp(x + 5.0, h, 5.0, -h, G::Sand, SAND);
            }
            m.goal(64.0, 88.0, 0.0).par(14, 8.5)
        },
        park("Monkey Gap", "Twenty studs. The bars are for hands, not wheels.", "The longest machine you can fit, or a grapple, or a jump with wings.")
            .cabinet(20.0, 74.0, -1.0, G::Rubber, 0x3c7a8a, 0x6b6f76).goal(42.0, 72.0, -1.0).par(19, 5.5),
        // ---------------------------------------------------------------- 36-40 workshop
        shop("Wrong Way Belt", "The conveyor runs towards you.", "You need to be faster than the belt. Bigger wheels or a faster motor.")
            .block(Block::span(vec3(0.0, -1.6, -WIDE), vec3(44.0, 0.0, WIDE), G::Rubber, DARK).flowing(-9.0)).table(44.0, 80.0, 0.0, G::Wood, OAK).goal(54.0, 78.0, 0.0).par(8, 4.5),
        {
            let mut m = shop("Stamping Press", "Three presses, up and down for ever.", "Watch the rhythm. Go when it lifts, stop when it falls.").slab(0.0, 90.0, 0.0, 1.6, G::Metal, STEEL);
            for i in 0..3 {
                let x = 10.0 + i as f32 * 17.0;
                m.0.movers.push(Mover { block: Block::span(vec3(x, 1.2, -10.0), vec3(x + 3.0, 7.0, 10.0), G::Metal, [RED, YELLOW, BLUE][i]), by: vec3(0.0, 11.0, 0.0), time: 2.2 + i as f32 * 0.3, button: None, spin: Vec3::ZERO, swing: Vec3::ZERO });
            }
            m.goal(60.0, 88.0, 0.0).par(8, 14.5)
        },
        shop("Crawl Space", "Up the ramp, under the pipes.", "Low, long, and strong.")
            .slab(0.0, 90.0, 0.0, 1.6, G::Wood, WALNUT).ramp(4.0, 0.0, 20.0, 5.0, G::Metal, CHROME).slab(23.9, 90.0, 5.0, 1.6, G::Metal, STEEL)
            .block(Block::span(vec3(30.0, 10.8, -WIDE), vec3(48.0, 13.0, WIDE), G::Metal, 0xb8733c)).slab(38.0, 40.0, 5.7, 0.7, G::Metal, YELLOW).goal(56.0, 88.0, 5.0).par(19, 7.0),
        shop("Steel Hill", "Fifty degrees of polished plate.", "Magnets hold on to steel. Spikes bite. Weight forwards, always.")
            .ramp(0.0, 0.0, 18.0, 19.0, G::Metal, CHROME).table(17.8, 60.0, 19.0, G::Wood, OAK).goal(28.0, 58.0, 19.0).par(14, 5.5),
        {
            let mut m = shop("The Whole Bench", "A gap, a step, a slope, a gate and a landing. Everything you know.", "Nothing new here. That is what makes it hard.")
                .table(10.0, 40.0, 0.0, G::Wood, OAK).slab(24.0, 40.0, 1.4, 1.4, G::Paper, RED).ramp(39.9, 1.4, 20.0, 9.0, G::Metal, CHROME).cabinet(59.8, 110.0, 10.4, G::Concrete, STONE, DARK);
            m.0.buttons.push(Button { at: vec3(66.0, 10.6, 0.0), size: 7.0, latch: true, ..Button::PLATE });
            m.0.movers.push(Mover { block: Block::span(vec3(80.0, 10.5, -WIDE), vec3(81.0, 22.0, WIDE), G::Metal, YELLOW), by: vec3(0.0, 11.0, 0.0), time: 1.2, button: Some(0), spin: Vec3::ZERO, swing: Vec3::ZERO });
            m.goal(90.0, 108.0, 10.4).par(19, 12.0)
        },
    ];
    all.extend(more::make());
    all.extend(odd::make());
    all.extend(low::make());
    all.extend(journeys::make());
    // A lip-free start: every level begins on the same mat.
    for l in &mut all {
        l.start.x = -19.0;
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_five_to_a_place() {
        assert_eq!(all().len(), STORY + 10);
        for (i, l) in all()[..STORY].iter().enumerate() {
            assert_eq!(l.place, Place::ALL[i / 5], "{}", l.name);
            assert!(l.goal.lo.x > l.start.x + 20.0 && !l.tip.is_empty());
            assert!(l.blocks.iter().all(|b| b.size.min_element() > 0.0), "{}", l.name);
        }
    }

    #[test]
    fn journeys_are_long_and_can_be_put_back_on() {
        let mut last = 0.0;
        for (i, l) in all().iter().enumerate().skip(STORY) {
            println!("{} {:.0}", l.name, l.length());
            assert!(l.length() > last && l.length() > 280.0 && l.goal.hi.x < 1200.0, "{} is {:.0} long", l.name, l.length());
            last = l.length() * 0.9;
            assert!(l.checks.len() >= 3 && l.coins.len() >= 5 && after(i + 1) == (i - STORY + 1) * 10, "{}", l.name);
            // Every machine that may start fits on the road at every checkpoint, and nothing stands there.
            for c in &l.checks {
                let half = l.room.x * 0.5 + 1.0;
                let road = l.blocks.iter().find(|b| (b.at.y + b.size.y * 0.5 - c.at.y).abs() < 1e-3 && b.at.x - b.size.x * 0.5 <= c.at.x - half && b.at.x + b.size.x * 0.5 >= c.at.x + half);
                assert!(road.is_some_and(|b| b.rot == Quat::IDENTITY), "{}: no road at {}", l.name, c.at);
            }
            assert!(l.rooms.windows(2).all(|w| w[1].0 - w[0].0 > 180.0), "{}: rooms too small {:?}", l.name, l.rooms);
        }
    }

    #[test]
    fn every_part_is_handed_out_by_the_story() {
        assert_eq!(unlocked(100).count(), crate::catalog::all().len(), "something is never usable");
        let start = unlocked(1).count();
        // Every level but the last hands something over or follows one that did.
        for n in 1..=68u8 {
            assert!((n..n + 4).any(|k| crate::catalog::all().iter().any(|p| p.unlock == k)), "nothing new for a while after level {n}");
        }
        assert!((12..=24).contains(&start), "{start} parts on day one");
        for n in 1..69 {
            assert!(unlocked(n + 1).count() >= unlocked(n).count());
        }
    }
}
