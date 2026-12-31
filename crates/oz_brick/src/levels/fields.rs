//! Places for the games that are neither a crossing, a race nor a battle: gold rush, king of
//! the hill, sumo and football.

use super::{arenas::{LOW, Ring}, *};
use std::f32::consts::{FRAC_PI_2, PI};

/// Number of the first field.
pub const FIRST: usize = 236;

static FIELDS: LazyLock<Vec<Level>> = LazyLock::new(make);

pub fn all() -> &'static [Level] {
    &FIELDS
}

fn game(ring: Ring, sport: Sport, tip: &'static str, bell: f32) -> Ring {
    ring.with(|l| { l.sport = sport; l.tip = tip.into(); l.bell = bell; })
}

/// Gold studs on a grid, wherever there is something under them and nothing in the way.
fn gold(r: Ring) -> Ring {
    let half = r.1;
    game(r, Sport::Gold, "Whoever has the most gold studs when the bell rings.", 90.0).with(|l| {
        let y = l.start.y;
        let n = ((half - 4.0) / 7.0) as i32;
        for i in -n..=n { for k in -n..=n {
            let (x, z) = (i as f32 * 7.0, k as f32 * 7.0);
            // On top of whatever lies there.
            let top = l.blocks.iter().filter(|b| !b.ghost && { let d = b.rot.inverse() * (vec3(x, b.at.y, z) - b.at); d.x.abs() < b.size.x * 0.5 + 0.8 && d.z.abs() < b.size.z * 0.5 + 0.8 }).map(|b| b.at.y + b.size.y * 0.5).fold(f32::MIN, f32::max);
            if top > y - 1.0 && top < y + 5.0 { l.coins.push(vec3(x, top + 2.2, z)) }
        } }
    })
}

/// A flat top with slopes up all four sides.
fn hill(r: Ring, high: f32, ground: Ground, colour: u32) -> Ring {
    const TOP: f32 = 8.0;
    let run = high * 3.4;
    let mut r = game(r, Sport::Hill, "Only the one closest to the middle scores. Thirty seconds win.", 120.0).block([-TOP, 0.0, -TOP], [TOP, high, TOP], ground, colour);
    for (k, (x, z)) in [(-1.0, 0.0), (0.0, 1.0), (1.0, 0.0), (0.0, -1.0)].into_iter().enumerate() {
        r = r.ramp(x * (TOP + run * 0.5), z * (TOP + run * 0.5), vec3(run, high, TOP * 2.0), k as f32 * FRAC_PI_2, ground, colour);
    }
    r.with(|l| l.hill = 9.5)
}

/// A round table with nothing around it.
fn table(name: &'static str, place: Place, blurb: &'static str, half: f32, y: f32, ground: Ground, colours: [u32; 2]) -> Ring {
    let foot = if y < -1.0 { -1.6 } else { BELOW - y };
    let high = if y < -1.0 { 6.0 } else { 0.0 };
    let disc = |r: f32, lo: f32, hi: f32, ground: Ground, colour: u32| Block { form: Form::Drum, ..Block::span(vec3(-r, y + high + lo, -r), vec3(r, y + high + hi, r), ground, colour) };
    game(Ring::new(name, place, blurb, half, y + high), Sport::Sumo, "Push the others off. Weight and grip are everything.", 75.0).with(|l| {
        l.blocks.push(disc(half, -1.6, 0.0, ground, colours[0]));
        l.blocks.push(Block { ghost: true, ..disc(half * 0.3, 0.0, 0.05, Ground::Paper, colours[1]) });
        l.blocks.push(disc(half * 0.3, foot - high, -1.6, ground, colours[1]));
        l.floor = y + high - 4.5;
        l.ring = half * 0.6;
    })
}

/// A pitch with a wall all round and a goal at either end.
fn pitch(name: &'static str, place: Place, blurb: &'static str, y: f32, ground: Ground, colour: u32, walls: [u32; 2]) -> Ring {
    // Half the length, half the width, half a goal.
    const L: f32 = 42.0;
    const W: f32 = 27.0;
    const G: f32 = 11.0;
    let mut r = game(Ring::new(name, place, blurb, L, y), Sport::Football, "Get behind the ball. Five goals win.", 150.0)
        .block([-L - 8.0, -1.4, -W - 1.6], [L + 8.0, 0.0, W + 1.6], ground, colour);
    let stuff = Ground::Plastic;
    for s in [-1.0_f32, 1.0] {
        for i in -5..5 { r = r.block([i as f32 * 8.4, -0.1, if s > 0.0 { W } else { -W - 1.6 }], [(i + 1) as f32 * 8.4 - 0.05, 5.0, if s > 0.0 { W + 1.6 } else { -W }], stuff, walls[(i + 5) as usize % 2]) }
        let (near, far) = (s * L, s * (L + 1.6));
        for (a, b) in [(-W, -G), (G, W)] { r = r.block([near.min(far), -0.1, a], [near.max(far), 5.0, b], stuff, walls[0]) }
        // The goal: two sides, a back and a bar.
        let team = if s < 0.0 { RED } else { BLUE };
        let back = s * (L + 7.0);
        for z in [-G - 0.8, G] { r = r.block([(s * (L + 1.6)).min(back), -0.1, z], [(s * (L + 1.6)).max(back), 8.4, z + 0.8], stuff, team) }
        r = r.block([back.min(back + s), -0.1, -G - 0.8], [back.max(back + s), 8.4, G + 0.8], stuff, team).block([near.min(far), 7.8, -G - 0.8], [near.max(far), 8.8, G + 0.8], stuff, team);
        // Lines.
        let x = s * (L - 11.0);
        r = r.with(|l| {
            for (lo, hi) in [([x - 0.3, 0.0, -14.0], [x + 0.3, 0.05, 14.0]), ([near.min(x), 0.0, -14.3], [near.max(x), 0.05, -13.7]), ([near.min(x), 0.0, 13.7], [near.max(x), 0.05, 14.3])] {
                l.blocks.push(Block::span(Vec3::from_array(lo) + Vec3::Y * y, Vec3::from_array(hi) + Vec3::Y * y, Ground::Paper, 0xf4f2ec).ghost());
            }
        });
        let (lo, hi) = ((s * (L + 2.6)).min(back), (s * (L + 2.6)).max(back));
        r = r.with(|l| l.nets.push(Zone::new([lo, y - 1.0, -G - 0.5], [hi, y + 9.0, G + 0.5])));
    }
    r.with(|l| {
        l.blocks.push(Block::span(vec3(-0.3, y, -W), vec3(0.3, y + 0.05, W), Ground::Paper, 0xf4f2ec).ghost());
        l.blocks.push(Block { form: Form::Drum, ..Block::span(vec3(-6.0, y - 1.0, -6.0), vec3(6.0, y + 0.03, 6.0), Ground::Paper, 0xf4f2ec) }.ghost());
        l.ring = 26.0;
        l.props.push(Prop { block: Block { form: Form::Ball, ..Block::span(vec3(-3.4, y + 0.1, -3.4), vec3(3.4, y + 6.9, 3.4), Ground::Rubber, 0xffffff) }, density: 0.03, cargo: false });
    })
}

fn make() -> Vec<Level> {
    use Ground as G;
    use Place as P;
    vec![
        gold(Ring::new("Coin Carpet", P::Floor, "Somebody has dropped their savings on the rug.", 32.0, LOW).floor(1.0, G::Carpet, 0x7a5a8e).wall(2.6, G::Plastic, [YELLOW, 0xe87a1e])
            .block([-14.0, 0.0, -3.0], [-8.0, 2.4, 3.0], G::Plastic, RED).block([8.0, 0.0, -3.0], [14.0, 2.4, 3.0], G::Plastic, BLUE).block([-3.0, 0.0, -17.0], [3.0, 2.4, -11.0], G::Plastic, GREEN).block([-3.0, 0.0, 11.0], [3.0, 2.4, 17.0], G::Plastic, YELLOW)),
        gold(Ring::new("Treasure Beach", P::Beach, "A sandbank with a plateau. The good ones are up there.", 33.0, 0.0).floor(1.6, G::Sand, SAND).wall(2.6, G::Wood, [OAK, PINE])
            .block([-11.0, 0.0, -8.0], [11.0, 3.0, 8.0], G::Sand, 0xd4b878).ramp(-16.0, 0.0, vec3(10.0, 3.0, 16.0), 0.0, G::Sand, 0xd4b878).ramp(16.0, 0.0, vec3(10.0, 3.0, 16.0), PI, G::Sand, 0xd4b878)),
        gold(Ring::new("Museum Heist", P::Museum, "Quick, before the guard comes round.", 32.0, 0.0).floor(1.6, G::Tile, 0xd8d2c4).wall(3.0, G::Stone, [0x8a8578, 0x9b958a])
            .block([-17.0, 0.0, -17.0], [-13.0, 6.0, -13.0], G::Stone, STONE).block([13.0, 0.0, -17.0], [17.0, 6.0, -13.0], G::Stone, STONE).block([-17.0, 0.0, 13.0], [-13.0, 6.0, 17.0], G::Stone, STONE).block([13.0, 0.0, 13.0], [17.0, 6.0, 17.0], G::Stone, STONE)
            .mover(Block::span(vec3(-14.0, 0.3, -0.9), vec3(14.0, 1.9, 0.9), G::Metal, YELLOW), Vec3::ZERO, 1.0, vec3(0.0, 0.7, 0.0))),
        hill(Ring::new("Lawn Mound", P::FrontYard, "A molehill, and everybody wants it.", 31.0, LOW).floor(1.0, G::Grass, 0x74b04c).wall(2.4, G::Wood, [WHITE, 0xd8d2c4]), 3.0, G::Grass, 0x5f9a45),
        hill(Ring::new("Snow Fort", P::Winter, "Up is slow. Down is quick.", 31.0, 0.0).floor(1.6, G::Fabric, 0xeaf2f8).wall(3.0, G::Fabric, [0xffffff, 0xcfe4f2]), 3.4, G::Fabric, 0xd6e8f4),
        hill(Ring::new("Top Step", P::Workshop, "A steel block with a view of the lathe.", 31.0, 0.0).floor(1.6, G::Metal, 0x5a626c).wall(3.6, G::Metal, [0xe87a1e, 0x2c3038]), 4.0, G::Metal, YELLOW),
        table("Round Table", P::Kitchen, "Polished oak, no edge, a long way down.", 24.0, 0.0, G::Wood, [OAK, WALNUT]),
        table("Hassock", P::Floor, "Soft, round and higher than it looks.", 23.0, LOW, G::Fabric, [0xb0503c, 0xe0c890]),
        table("Birthday Cake", P::Party, "Whoever is left may blow out the candles.", 25.0, 0.0, G::Fabric, [0xf4c6d4, 0xffffff])
            .with(|l| l.movers.push(Mover { block: Block::span(vec3(-9.0, 0.4, -0.8), vec3(9.0, 2.0, 0.8), Ground::Plastic, 0xe86a9a), by: Vec3::ZERO, time: 1.0, button: None, spin: vec3(0.0, 0.8, 0.0), swing: Vec3::ZERO })),
        pitch("Back Garden Cup", P::Backyard, "Two teams, one ball, somebody's lawn.", 0.0, G::Grass, 0x6aa648, [WHITE, 0xcfd8dc]),
        pitch("Carpet Cup", P::Floor, "Indoors, and nobody has moved the lamp.", LOW, G::Carpet, 0x3f7a5a, [YELLOW, 0xf4f2ec]),
        pitch("Ice Hockey, Nearly", P::Winter, "The same rules. Good luck with the turning.", 0.0, G::Slippery, 0xcfe8f4, [0xffffff, 0x3f6fae]),
    ].into_iter().map(|r| r.0).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fields_are_whole() {
        assert!(FIRST + all().len() <= 255 && tracks::FIRST + tracks::all().len() <= FIRST && arenas::FIRST + arenas::all().len() <= tracks::FIRST);
        for s in [Sport::Gold, Sport::Hill, Sport::Sumo, Sport::Football] { assert!(places(s).len() >= 3, "{s:?}") }
        for l in all() {
            assert!(l.sport != Sport::Gold || l.coins.len() > 30, "{}: {} studs", l.name, l.coins.len());
            assert!(l.sport != Sport::Football || l.nets.len() == 2 && l.props.len() == 1);
            assert!(l.goal.holds(l.start) && l.floor < l.start.y && l.ring > 0.0, "{}", l.name);
        }
    }
}
