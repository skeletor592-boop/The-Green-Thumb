//! Levels 71 to 85: the birthday table, the haunted attic and the moon. Bouncing, wind, things
//! that turn, and very little gravity.

use super::*;
use crate::level::Wind;

const CREAM: u32 = 0xf6ead2;
const SPONGE: u32 = 0xd9a566;
const PINK: u32 = 0xe58aa8;
const CHERRY: u32 = 0xc22f4a;
const LIME: u32 = 0x8fcf5a;
const VIOLET: u32 = 0x8b63b8;
const OLD: u32 = 0x6e5138;
const DUST: u32 = 0x8b7a63;
const BRASS: u32 = 0xb08a3c;
const REGOLITH: u32 = 0xb4b1aa;
const CRUST: u32 = 0x85827c;
const FOIL: u32 = 0xd8b04a;

impl Make {
    pub(super) fn wind(mut self, x0: f32, x1: f32, y: f32, blow: Vec3) -> Self {
        self.0.winds.push(Wind { zone: Zone::new([x0, y - 6.0, -WIDE], [x1, y + 20.0, WIDE]), blow });
        self
    }

    /// Something that turns for ever about its middle.
    fn turning(mut self, block: Block, spin: Vec3) -> Self {
        self.0.movers.push(Mover { block, by: Vec3::ZERO, time: 1.0, button: None, spin, swing: Vec3::ZERO });
        self
    }

    fn gravity(mut self, g: f32) -> Self {
        self.0.gravity = g;
        self
    }

    fn rock(self, x: f32, y: f32, z: f32, r: f32) -> Self {
        self.block(Block { at: vec3(x, y, z), size: Vec3::splat(r * 2.0), form: Form::Ball, ..Block::span(Vec3::ZERO, Vec3::ONE, Ground::Stone, CRUST) })
    }
}

fn upright(x: f32, z: f32, y0: f32, y1: f32, wide: f32, ground: Ground, colour: u32) -> Block {
    Block { form: Form::Drum, ..Block::span(vec3(x - wide * 0.5, y0, z - wide * 0.5), vec3(x + wide * 0.5, y1, z + wide * 0.5), ground, colour) }
}

pub(super) fn make() -> Vec<Level> {
    use Ground as G;
    use Place as P;
    let party = |name, blurb, tip| Make::new(name, P::Party, blurb, tip).cabinet(-37.0, 0.0, 0.0, G::Fabric, CREAM, PINK);
    let attic = |name, blurb, tip| Make::new(name, P::Attic, blurb, tip).table(-37.0, 0.0, 0.0, G::Wood, OLD);
    let moon = |name, blurb, tip| Make::new(name, P::Moon, blurb, tip).cabinet(-37.0, 0.0, 0.0, G::Sand, REGOLITH, CRUST).gravity(0.3);

    vec![
        // ---------------------------------------------------------------- 71-75 party
        (0..3).fold(party("Jelly Landing", "Three jellies. They wobble back.", "Whatever drops onto jelly is thrown off again. Roll on gently, or be too heavy to throw."), |m, i| m.slab(4.0 + i as f32 * 13.0, 13.0 + i as f32 * 13.0, 1.0, 1.0, G::Jelly, [CHERRY, LIME, VIOLET][i]))
            .slab(0.0, 90.0, 0.0, 2.0, G::Fabric, CREAM).goal(54.0, 88.0, 0.0).par(18, 8.0),
        {
            let mut m = party("Candle Row", "Eight candles. Somebody is turning eight.", "They are only stuck in icing. Push slowly, or weave.").slab(0.0, 90.0, 0.0, 2.0, G::Fabric, CREAM);
            for i in 0..8 {
                let (x, z) = (9.0 + i as f32 * 4.5, [-7.0, 0.0, 7.0][i % 3]);
                m = m.prop(upright(x, z, 0.05, 7.0, 1.6, G::Plastic, [CHERRY, BLUE, YELLOW, LIME][i % 4]), 0.18, false);
            }
            m.goal(56.0, 88.0, 0.0).par(18, 8.0)
        },
        (0..4).fold(party("Cake Layers", "Four layers, each with a soft edge.", "The steps are two studs. Half of a wheel must stand above a step for it to climb."), |m, i| m.slab(5.0 + i as f32 * 10.0, 92.0, 2.0 * (i + 1) as f32, 2.0, G::Fabric, [SPONGE, CREAM, SPONGE, PINK][i]))
            .slab(0.0, 92.0, 0.0, 2.0, G::Fabric, CREAM).goal(52.0, 90.0, 8.0).par(20, 9.0),
        party("Balloon Breeze", "Nine studs of gap and a fan blowing across it.", "The wind pushes you off sideways. Low, heavy and aimed a little into it.")
            .cabinet(9.0, 78.0, 0.0, G::Fabric, CREAM, PINK).wind(-6.0, 34.0, 0.0, vec3(0.0, 0.0, 16.0)).goal(50.0, 76.0, 0.0).par(20, 7.0),
        party("Lazy Susan", "The cake stand turns. It does not stop for you.", "It carries you sideways while you cross. Be quick, or steer against it.")
            .turning(upright(14.0, 0.0, -1.2, 0.0, 26.0, G::Glass, 0xbfe3ea), vec3(0.0, 0.45, 0.0)).cabinet(28.0, 76.0, 0.0, G::Fabric, CREAM, PINK).goal(44.0, 74.0, 0.0).par(20, 7.0),
        // ---------------------------------------------------------------- 76-80 attic
        attic("Loose Boards", "Every board up here is only lying there.", "Slow lets each board tip. A long machine always stands on three of them.")
            .planks(0.0, 14, G::Wood, [OLD, DUST], 9.0).table(45.2, 86.0, 0.0, G::Wood, OLD).goal(56.0, 84.0, 0.0).par(20, 8.0),
        attic("The Draught", "One beam, and a window that will not shut.", "Seven studs is not much with the wind pushing. Narrow, low, and quick.")
            .block(Block::span(vec3(-1.0, -1.4, -4.5), vec3(35.0, 0.0, 4.5), G::Wood, DUST)).wind(4.0, 30.0, 0.0, vec3(0.0, 0.0, -11.0)).table(34.0, 78.0, 0.0, G::Wood, OLD).goal(46.0, 76.0, 0.0).par(20, 7.0),
        {
            let mut m = attic("Clockwork", "The old clock came apart. The pieces still turn.", "Two of the rollers help you along. The third one does not.").table(26.0, 74.0, 0.0, G::Wood, OLD);
            for (i, spin) in [-2.0, -2.0, 1.0].into_iter().enumerate() {
                m = m.turning(Block { at: vec3(4.4 + i as f32 * 8.4, -3.8, 0.0), size: vec3(7.6, WIDE * 2.0 - 2.0, 7.6), rot: Quat::from_rotation_x(std::f32::consts::FRAC_PI_2), form: Form::Drum, ..Block::span(Vec3::ZERO, Vec3::ONE, G::Metal, BRASS) }, vec3(0.0, 0.0, spin));
            }
            m.goal(42.0, 72.0, 0.0).par(20, 7.0)
        },
        {
            let mut m = attic("Trunk Stairs", "Suitcases, stacked by somebody in a hurry.", "They slide if you shove them. Climb, do not ram.").slab(0.0, 90.0, 0.0, 1.6, G::Wood, OLD).table(42.0, 90.0, 6.0, G::Wood, OLD);
            for i in 0..4 {
                let (x, h) = (6.0 + i as f32 * 9.0, 1.5 * (i + 1) as f32);
                m = m.prop(Block::span(vec3(x, 0.05, -WIDE + 1.0), vec3(x + 8.8, h, WIDE - 1.0), G::Fabric, [0x7b3f2e, 0x3f5a4a, 0x8a6a3a, 0x4a4664][i]), 0.6, false);
            }
            m.goal(54.0, 88.0, 6.0).par(20, 9.0)
        },
        attic("The Fan", "It was never switched off.", "It blows straight at you and only the heavy get past. Weight, grip, and a small front.")
            .slab(0.0, 90.0, 0.0, 1.6, G::Wood, OLD).wind(6.0, 46.0, 0.0, vec3(-30.0, 0.0, 0.0)).goal(58.0, 88.0, 0.0).par(20, 10.0),
        // ---------------------------------------------------------------- 81-85 moon
        moon("One Small Step", "Everything weighs less than a third. Grip too.", "Twenty studs of nothing, and here you can simply jump it. Get up to speed first.")
            .ramp(-0.1, 0.0, 6.0, 1.2, G::Metal, FOIL).cabinet(22.0, 84.0, -1.0, G::Sand, REGOLITH, CRUST).goal(48.0, 82.0, -1.0).par(20, 7.0),
        moon("The Crater", "Down is easy.", "The far wall is steep and you hardly weigh anything. Teeth and patience.")
            .ramp(0.0, 0.0, 16.0, -8.0, G::Sand, REGOLITH).slab(15.8, 26.0, -8.0, 1.6, G::Sand, REGOLITH).ramp(25.8, -8.0, 18.0, 8.5, G::Sand, REGOLITH).cabinet(43.6, 86.0, 0.5, G::Sand, REGOLITH, CRUST).goal(56.0, 84.0, 0.5).par(18, 9.0),
        (0..14).fold(moon("Boulder Field", "Nobody has tidied here for four thousand million years.", "Every bump throws you. Long, low and slow stays down."), |m, i| {
            let r = 3.0 + (i * 7 % 4) as f32 * 0.6;
            m.rock(8.0 + i as f32 * 3.0, -r * 0.55, [-7.0, 4.0, 9.0, -2.0, -10.0][i % 5], r)
        }).slab(0.0, 90.0, 0.0, 2.0, G::Sand, REGOLITH).goal(58.0, 88.0, 0.0).par(18, 9.0),
        moon("Low Orbit", "A dish that turns, over a hole with no bottom.", "Two gaps with a spinning landing between them. Do not stay long.")
            .turning(upright(20.0, 0.0, -1.6, -0.4, 24.0, G::Metal, FOIL), vec3(0.0, -0.6, 0.0)).cabinet(38.0, 88.0, -1.0, G::Sand, REGOLITH, CRUST).goal(56.0, 86.0, -1.0).par(20, 8.0),
        moon("Lift Off", "A gap, a gate, a climb, and a launch ramp. The last flag there is.", "You have crossed desks, seas and snow for this. Take everything you like and go.")
            .cabinet(10.0, 46.0, 0.0, G::Sand, REGOLITH, CRUST).gate(18.0, 32.0, 0.0, CHERRY).ramp(45.9, 0.0, 22.0, 8.0, G::Metal, FOIL).cabinet(80.0, 140.0, 6.0, G::Sand, REGOLITH, CRUST).goal(112.0, 138.0, 6.0).par(22, 10.0),
    ]
}
