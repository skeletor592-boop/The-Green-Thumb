//! The trailer: short shots of the game that it takes of itself, a picture for every frame. Nothing happens
//! unless `SILL_TRAILER=folder` says where they go. (`SILL_TRAILER_ONLY=dawn,seed` takes only these, and
//! `SILL_TRAILER_EACH=15` only every fifteenth frame, to look at.) `games/sill/trailer` cuts them, and adds words and music.

use crate::{
    ails::{Ail, Cure, Guard, Sick},
    books::{Book, Reading},
    cans::CanKind,
    coop::Person,
    gallery::Gallery,
    game::{Game, Home},
    house::{CABIN, LOW, Room, Site, garden::beds},
    plants::{PotKind, Species},
    play::{Body, Deed, Plant, Play, Pours, Sprinklers, Tool},
    shape::{mix, smooth},
    shelves::{Shelf, ShelfKind},
    soils::Earth,
    stock::{Item, Parcel, Stock},
};
use bevy::{prelude::*, render::view::screenshot::Screenshot, time::TimeUpdateStrategy};
use oz_shell::curtain::Curtain;
use std::{f32::consts::PI, time::Duration};

const FRAMES_A_SECOND: u32 = 30;
/// The music has two beats in a second, and every cut is on one.
const FRAMES_A_BEAT: u32 = 15;
/// Frames until everything has been drawn once, and until a shot has settled before it is taken.
const FIRST: u32 = 30;
const SETTLES: u32 = 10;

/// One shot: how long it is, how it is set up, and what happens at a time (in seconds, and from 0 to 1).
struct Shot {
    name: &'static str,
    beats: u32,
    set: fn(&mut Game, &Home),
    goes: fn(&mut Game, f32, f32),
}

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// A place in the cabin, from its corner.
const fn c(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(CABIN.x + x, CABIN.y + y, CABIN.z + z)
}

/// The table under the cabin's south window, and a place in the sun on the deck.
const TABLE: Vec3 = c(1.45, 0.8, 5.5);
const DECK: Vec3 = v(2.8, 0.0, 11.7);

/// Those that are shown one after the other: in what, and how tall and far away they want to be looked at.
const PARADE: [(Species, PotKind, f32, f32); 8] = [
    (Species::Rose, PotKind::White, 0.55, 1.5),
    (Species::Cactus, PotKind::Terracotta, 0.3, 0.95),
    (Species::Hydrangea, PotKind::Blue, 0.5, 1.5),
    (Species::Lemon, PotKind::Barrel, 0.9, 2.5),
    (Species::Tulip, PotKind::Sunny, 0.35, 1.0),
    (Species::Monstera, PotKind::Stone, 0.65, 2.0),
    (Species::Echeveria, PotKind::Bowl, 0.18, 0.7),
    (Species::Sunflower, PotKind::LargeTerracotta, 0.95, 2.2),
];

/// What grows in the beds, and what stands about in the rooms besides what is in the main menu.
const FLOWERS: [Species; 12] = [Species::Daisy, Species::Lavender, Species::Tulip, Species::Hydrangea, Species::Daffodil, Species::Rose, Species::BlueFescue, Species::Azalea, Species::Hyacinth, Species::Sunflower, Species::FountainGrass, Species::Amaryllis];
const MORE: [(PotKind, Species, Vec3); 12] = [
    (PotKind::Barrel, Species::Monstera, v(3.9, 0.0, 9.0)),
    (PotKind::Stone, Species::Palm, v(1.0, 0.0, 9.3)),
    (PotKind::Tall, Species::FountainGrass, v(4.6, 0.0, 9.3)),
    (PotKind::LargeTerracotta, Species::Caladium, v(3.2, 0.0, 9.2)),
    (PotKind::White, Species::Fern, v(3.0, 0.0, 8.7)),
    (PotKind::Copper, Species::Hydrangea, v(0.9, 0.0, 8.5)),
    (PotKind::Barrel, Species::Lemon, v(11.7, 0.0, 1.2)),
    (PotKind::Stone, Species::Monstera, v(8.6, 0.0, 2.5)),
    (PotKind::LargeTerracotta, Species::Sunflower, v(11.2, 0.0, 1.0)),
    (PotKind::Tall, Species::Bamboo, v(8.5, 0.0, 0.8)),
    (PotKind::White, Species::Azalea, v(9.0, 0.0, 0.9)),
    (PotKind::Copper, Species::Caladium, v(12.2, 0.0, 1.5)),
];

const SHOTS: [Shot; 20] = [
    Shot { name: "dawn", beats: 8, set: |g, _| g.play.arrive(Site::Cabin), goes: |g, _, k| {
        fly(g, [c(-2.6, 2.3, 14.2), c(0.4, 1.5, 12.4)], [c(5.0, 2.6, 2.0), c(4.6, 1.9, 4.0)], k);
        hour(g, mix(6.1, 7.9, k));
    } },
    Shot { name: "seed", beats: 8, set: |g, home| pot(g, home, PotKind::LargeTerracotta, TABLE, None, v(0.3, 0.0, -1.0)), goes: |g, t, k| {
        fly(g, [c(1.75, 1.75, 4.65), c(1.62, 1.28, 4.72)], [TABLE + Vec3::Y * 0.28, TABLE + Vec3::Y * 0.36], k);
        hour(g, 10.3);
        grows(g, Species::Sunflower, ((t - 0.9) / 3.1).clamp(0.0, 1.0) * 0.42);
    } },
    Shot { name: "burst_room", beats: 6, set: |g, home| jungle(g, home), goes: |g, t, k| {
        fly(g, [v(6.6, 1.6, 5.3), v(4.7, 1.5, 6.9)], [v(1.5, 0.95, 7.6), v(1.0, 1.0, 7.6)], k);
        hour(g, mix(14.8, 15.8, k));
        spring(g, t, 1.4);
    } },
    Shot { name: "burst_sun", beats: 4, set: |g, home| jungle(g, home), goes: |g, t, k| {
        fly(g, [v(12.6, 1.65, 3.7), v(11.6, 1.5, 3.2)], [v(9.2, 0.85, 0.3), v(9.6, 0.95, 0.3)], k);
        hour(g, mix(9.6, 10.6, k));
        spring(g, t, 1.0);
    } },
    Shot { name: "burst_yard", beats: 6, set: |g, home| jungle(g, home), goes: |g, t, k| {
        fly(g, [v(7.4, LOW + 1.9, 17.6), v(4.4, LOW + 1.2, 16.4)], [v(2.2, 0.2, 13.2), v(2.0, 0.3, 13.4)], k);
        hour(g, mix(11.0, 15.5, k));
        spring(g, t, 1.4);
    } },
    Shot { name: "soil", beats: 3, set: |g, home| pot(g, home, PotKind::LargeTerracotta, TABLE, None, v(0.3, 0.0, -1.0)), goes: |g, _, k| {
        by_hand(g, k);
        (g.play.tool, g.play.pours) = (Tool::Soil, Pours::Soil);
        g.play.pots[0].soil = k;
    } },
    Shot { name: "water", beats: 5, set: |g, home| pot(g, home, PotKind::LargeTerracotta, TABLE, Some((Species::Tomato, 0.15)), v(0.3, 0.0, -1.0)), goes: |g, t, k| {
        by_hand(g, 0.5 + k * 0.5);
        (g.play.tool, g.play.can) = (Tool::Water, 1.0 - k * 0.5);
        g.play.pours = if t < 2.2 { Pours::Water } else { Pours::Nothing };
        g.play.pots[0].wet = (t / 2.0).min(1.0) * 0.8;
        grows(g, Species::Tomato, mix(0.15, 1.0, smooth(k)));
    } },
    Shot { name: "hose", beats: 8, set: |g, home| { jungle(g, home); g.play.stock.add(crate::stock::Item::Can(CanKind::Hose), 1); spring(g, 9.0, 1.0); }, goes: |g, t, k| {
        fly(g, [v(5.6, LOW + 1.65, 17.4), v(3.4, LOW + 1.6, 17.0)], [v(4.6, 0.0, 14.3), v(1.6, 0.0, 14.2)], k);
        hour(g, 16.6);
        (g.play.tool, g.play.can_kind) = (Tool::Water, CanKind::Hose as usize);
        if t > 0.25 {
            (g.play.pours, g.play.onto) = (Pours::Water, v(mix(4.6, 1.6, k), 0.05, 14.25));
        }
    } },
    Shot { name: "sprinklers", beats: 4, set: |g, home| {
        jungle(g, home);
        spring(g, 9.0, 1.0);
        g.play.water.sprinklers = [Sprinklers::On; 3];
    }, goes: |g, _, k| {
        fly(g, [v(5.6, LOW + 0.55, 16.4), v(4.7, LOW + 0.7, 16.6)], [v(1.5, 0.3, 14.0); 2], k);
        hour(g, mix(6.9, 7.3, k));
    } },
    Shot { name: "friends", beats: 8, set: |g, home| { jungle(g, home); spring(g, 9.0, 1.0); }, goes: |g, t, k| {
        fly(g, [v(12.6, 1.75, 3.6), v(12.2, 1.65, 3.3)], [v(9.5, 0.85, 1.5), v(9.7, 0.9, 1.4)], k);
        hour(g, 10.4);
        friends(g, t);
    } },
    Shot { name: "bugs", beats: 4, set: |g, home| {
        pot(g, home, PotKind::White, DECK, Some((Species::Tomato, 1.0)), v(0.0, 0.0, 1.0));
        if let Some(p) = &mut g.play.pots[0].plant { p.sick = Some(Sick { ail: Ail::Aphids, much: 0.95 }) }
    }, goes: |g, t, k| {
        fly(g, [DECK + v(0.55, 0.75, 0.9), DECK + v(0.3, 0.66, 0.72)], [DECK + v(0.0, 0.5, 0.0); 2], k);
        hour(g, 13.5);
        if t > 1.0 && let Some(p) = &mut g.play.pots[0].plant && p.sick.is_some() {
            (p.sick, p.guard) = (None, Some(Guard::new(Cure::Ladybugs)));
        }
    } },
    Shot { name: "sell", beats: 4, set: |g, home| {
        jungle(g, home);
        spring(g, 9.0, 1.0);
        (g.play.stock.money, g.play.feet, g.play.lens) = (1840, v(16.0, 0.0, 4.9), None);
        g.play.typing = true;
        g.book = Some(Reading::open(Book::Computer));
    }, goes: |g, t, _| {
        hour(g, 13.0);
        g.play.typing = true;
        if let Some(b) = &mut g.book { b.choose((t / 0.25) as usize) }
        g.play.stock.money = 1840 + (t / 0.25) as u32 * 38;
    } },
    Shot { name: "parcel", beats: 4, set: |g, _| {
        for i in 0..3 {
            g.play.parcels.push(Parcel { id: 900 + i, due: 0.0, slot: Some(i as u8), open: None, holds: vec![(Item::Soil(Earth::Potting), 1)] });
        }
        g.play.rebuild();
    }, goes: |g, t, k| {
        fly(g, [v(13.7, 1.6, 1.9), v(14.1, 1.35, 2.1)], [v(15.4, 0.15, 2.45); 2], k);
        hour(g, 11.0);
        for (i, p) in g.play.parcels.iter_mut().enumerate() {
            let since = t - 0.35 - i as f32 * 0.5;
            p.open = (since > 0.0).then_some(since.min(1.0));
        }
    } },
    Shot { name: "lights", beats: 4, set: fitted, goes: |g, t, k| {
        fly(g, [v(4.4, 1.6, 8.0), v(3.4, 1.5, 6.9)], [v(2.2, 1.05, 4.3); 2], k);
        hour(g, 20.6);
        g.play.lamps = if t > 0.5 { vec![Room::Living] } else { Vec::new() };
    } },
    Shot { name: "bag", beats: 4, set: |g, home| {
        jungle(g, home);
        spring(g, 9.0, 1.0);
        g.play.stock = Stock::plenty();
        g.book = Some(Reading::open(Book::Guide));
    }, goes: |g, t, _| {
        fly(g, [v(6.0, 1.6, 6.0); 2], [v(1.5, 0.9, 8.0); 2], 0.0);
        hour(g, 15.0);
        if let Some(b) = &mut g.book {
            let tab = (t / 0.5) as usize;
            if b.tab != tab { b.go(tab) }
            b.choose(((t % 0.5) / 0.17) as usize + 1);
        }
    } },
    Shot { name: "day", beats: 8, set: |g, home| { jungle(g, home); spring(g, 9.0, 1.0); g.play.arrive(Site::Cabin); }, goes: |g, _, k| {
        fly(g, [c(12.5, 2.4, 16.5), c(9.6, 1.6, 14.8)], [c(4.4, 1.7, 5.0), c(4.2, 1.8, 5.0)], k);
        hour(g, mix(13.0, 21.0, k));
        g.play.lamps = if g.play.hour() > 17.4 { Room::ALL.to_vec() } else { Vec::new() };
    } },
    Shot { name: "house", beats: 8, set: |g, home| { jungle(g, home); spring(g, 9.0, 1.0); }, goes: |g, _, k| {
        fly(g, [v(-0.5, LOW + 0.9, 17.2), v(1.5, 5.2, 21.5)], [v(4.5, 0.9, 11.5), v(6.0, 1.0, 9.5)], k);
        hour(g, mix(14.0, 16.0, k));
    } },
    Shot { name: "parade", beats: 8, set: |g, home| pot(g, home, PotKind::White, DECK, None, v(0.2, 0.0, 1.0)), goes: |g, t, k| {
        let which = ((t * 2.0) as usize).min(PARADE.len() - 1);
        let (species, kind, high, far) = PARADE[which];
        // (Another pot is another one, or it would go on looking like the first.)
        (g.play.pots[0].kind, g.play.pots[0].id) = (kind, 900 + which as u32);
        let since = t - which as f32 * 0.5;
        grows(g, species, mix(0.25, 1.0, smooth((since / 0.3).min(1.0))));
        let round = mix(-0.45, 0.4, k);
        let to = DECK + Vec3::Y * high;
        let eye = to + v(round.cos() * far, 0.18 * far, round.sin() * far);
        fly(g, [eye; 2], [to; 2], 0.0);
        hour(g, 13.5);
    } },
    Shot { name: "wide", beats: 4, set: |g, home| { jungle(g, home); spring(g, 9.0, 1.0); }, goes: |g, _, k| {
        fly(g, [v(5.9, 1.6, 9.2), v(5.2, 1.55, 8.7)], [v(1.0, -0.35, 5.9); 2], k);
        hour(g, 18.9);
        g.play.lamps = Room::ALL.to_vec();
    } },
    Shot { name: "end", beats: 14, set: |g, home| { jungle(g, home); spring(g, 9.0, 1.0); g.play.arrive(Site::Cabin); }, goes: |g, _, k| {
        fly(g, [c(8.4, LOW + 1.0, 12.4), c(10.6, LOW + 1.9, 16.2)], [c(5.0, 1.0, 7.0), c(4.6, 1.9, 6.0)], k);
        hour(g, mix(15.0, 16.4, k));
    } },
];

/// The eye goes from one place to another, and so does what it looks at.
fn fly(g: &mut Game, eye: [Vec3; 2], at: [Vec3; 2], k: f32) {
    // (Never quite standing still at the cuts: that is what makes them go through.)
    let k = mix(k, smooth(k), 0.5);
    let eye = eye[0].lerp(eye[1], k);
    let way = (at[0].lerp(at[1], k) - eye).normalize_or(Vec3::NEG_Z);
    let p = &mut g.play;
    (p.lens, p.feet) = (Some(eye), eye.with_y(0.0));
    (p.yaw, p.pitch) = ((-way.x).atan2(-way.z), way.y.asin());
}

fn hour(g: &mut Game, hour: f32) {
    g.play.time = 1.0 + hour / 24.0;
}

/// Before the table, as somebody who works there sees it.
fn by_hand(g: &mut Game, k: f32) {
    fly(g, [c(1.95, 1.62, 4.45), c(1.72, 1.6, 4.5)], [TABLE + Vec3::Y * 0.22, TABLE + Vec3::Y * 0.3], k);
    hour(g, 10.4);
    g.play.aim = Some(g.play.pots[0].id);
}

/// Nothing but one pot, turned to the eye.
fn pot(g: &mut Game, home: &Home, kind: PotKind, at: Vec3, plant: Option<(Species, f32)>, toward: Vec3) {
    let p = &mut g.play;
    p.pots.clear();
    let mut pot = p.fresh(kind, at);
    (pot.soil, pot.wet, pot.plant) = (1.0, 0.7, plant.map(|(s, age)| Plant::new(s, age, 8)));
    p.stand(pot, &home.house, &home.light);
    p.pots[0].toward = toward.normalize_or(Vec3::Z);
}

fn grows(g: &mut Game, species: Species, age: f32) {
    let pot = &mut g.play.pots[0];
    match &mut pot.plant {
        Some(p) if p.species == species => p.age = age,
        // (Nothing is seen of a seed that is not sown yet.)
        plant => *plant = (age > 0.0).then(|| Plant::new(species, age, 8)),
    }
}

/// Both houses as they could be, full of plants, which wait to come up.
fn jungle(g: &mut Game, home: &Home) {
    let own = std::mem::replace(&mut g.play, Play::bare());
    g.play = Gallery::open(own, &home.house, &home.light).1;
    let mut seed = 40;
    let mut put = |kind, species, at| {
        seed += 11;
        let mut pot = g.play.fresh(kind, at);
        (pot.soil, pot.wet, pot.plant) = (1.0, 0.7, Some(Plant::new(species, 1.0, seed)));
        g.play.stand(pot, &home.house, &home.light);
    };
    for (kind, species, at) in MORE {
        put(kind, species, at);
    }
    // The beds that are looked at are full, in two rows. (All of them would be too much for the memory.)
    /// Metres between two plants, and how far a row is from the middle, as a part of the bed.
    const APART: f32 = 0.7;
    /// The middles of the gardens before the two houses, and metres around them.
    const BEFORE: [Vec3; 2] = [v(3.0, 0.0, 13.5), c(5.0, 0.0, 9.0)];
    const NEAR: f32 = 7.5;
    const ASIDE: f32 = 0.42;
    let mut n = 0;
    for (kind, at, turn) in Site::ALL.into_iter().flat_map(beds) {
        let bed = Shelf { id: 0, kind, at, turn, tank: 0.0 };
        let Some(soil) = bed.soil() else { continue };
        let (lo, hi) = (soil.lo.xz(), soil.hi.xz());
        let (middle, half) = ((lo + hi) * 0.5, (hi - lo) * 0.5);
        if BEFORE.iter().all(|b| b.xz().distance(middle) > NEAR) { continue }
        let along = if half.x > half.y { Vec2::X * half.x } else { Vec2::Y * half.y };
        let across = along.perp().normalize_or(Vec2::X) * half.min_element() * ASIDE;
        let many = (along.length() * 2.0 / APART).round().max(1.0) as usize;
        for (i, side) in (0..many).flat_map(|i| [(i, -1.0), (i, 1.0)]) {
            let p = middle + along * ((i as f32 + 0.5) / many as f32 * 2.0 - 1.0) + across * side;
            n += 1;
            put(PotKind::Ground, FLOWERS[(n * 5 + n / 7) % FLOWERS.len()], v(p.x, soil.hi.y, p.y));
        }
    }
}

/// All plants come up in a wave that goes out from the eye, over so many seconds.
fn spring(g: &mut Game, t: f32, over: f32) {
    /// Seconds that one of them takes, and metres that the wave goes.
    const ONE: f32 = 0.6;
    const FAR: f32 = 9.0;
    let eye = g.play.eye();
    for pot in &mut g.play.pots {
        let far = pot.at.distance(eye);
        // (What is far away is there from the start.)
        let after = if far > FAR { -ONE } else { far / FAR } * (over - ONE).max(0.0);
        let x = ((t - after) / ONE).clamp(0.0, 1.0);
        if let Some(p) = &mut pot.plant {
            p.age = mix(0.04, 1.0, 1.0 - (1.0 - x).powi(3));
        }
    }
}

/// Three friends at work in the sunroom: one waters, one walks through with a plant, one sows.
fn friends(g: &mut Game, t: f32) {
    let still = Body { feet: Vec3::ZERO, yaw: PI, pitch: -0.3, crouched: false, tool: Tool::Hands, can: 0.6, pours: Pours::Nothing, typing: false, sits: false, deed: Deed::Nothing, deeds: 0, ..g.play.body() };
    let waters = Body { feet: v(10.6, 0.0, 1.95), yaw: 0.0, tool: Tool::Water, pours: if (0.3..3.4).contains(&t) { Pours::Water } else { Pours::Nothing }, onto: v(10.65, 0.5, 1.15), ..still };
    let along = mix(3.6, 1.9, smooth((t / 2.6).min(1.0)));
    let carries = Body { feet: v(9.75, 0.0, along), yaw: 0.2, pitch: -0.1, ..still };
    let reaches = Body { feet: v(8.95, 0.0, 1.55), yaw: PI * 0.5, tool: Tool::Seeds, deed: Deed::Sow, deeds: 1 + (t / 0.9) as u8, onto: v(8.3, 1.4, 1.4), ..still };
    let mut held = g.play.pots.iter().find(|p| p.kind == PotKind::Copper).cloned();
    if let Some(p) = &mut held {
        p.id = 990;
    }
    g.play.others = [("ROBIN", waters, None), ("SAM", carries, held), ("ALEX", reaches, None)].into_iter().zip(1..).map(|((name, body, holds), seat)| Person { seat, name: name.into(), body, holds }).collect();
}

/// Some of everything that can be put up, on the living room's north wall.
fn fitted(g: &mut Game, home: &Home) {
    jungle(g, home);
    spring(g, 9.0, 1.0);
    let p = &mut g.play;
    p.pots.retain(|pot| !(pot.at.z > 3.9 && pot.at.z < 5.0 && pot.at.x > 0.6 && pot.at.x < 4.5));
    let put = [(ShelfKind::Rack, v(1.0, 0.0, 4.21)), (ShelfKind::LongWall, v(3.0, 1.2, 4.21)), (ShelfKind::LampStrip, v(3.0, 1.95, 4.21)), (ShelfKind::Stand, v(2.0, 0.0, 4.21))];
    for (i, (kind, at)) in put.into_iter().enumerate() {
        p.shelves.push(Shelf { id: 800 + i as u32, kind, at, turn: 0, tank: 0.0 });
    }
    p.rebuild();
    let pots = [(PotKind::White, v(2.6, 1.2, 4.37), Species::Basil), (PotKind::Blue, v(3.0, 1.2, 4.37), Species::Azalea), (PotKind::White, v(3.4, 1.2, 4.37), Species::Lavender), (PotKind::Terracotta, v(0.8, 0.52, 4.41), Species::Strawberry), (PotKind::Terracotta, v(1.2, 0.94, 4.41), Species::Jade), (PotKind::LargeTerracotta, v(2.0, 0.6, 4.42), Species::Hydrangea)];
    for (i, (kind, at, species)) in pots.into_iter().enumerate() {
        let mut pot = p.fresh(kind, at);
        (pot.soil, pot.wet, pot.plant) = (1.0, 0.7, Some(Plant::new(species, 1.0, i as u32 + 3)));
        p.stand(pot, &home.house, &home.light);
    }
}

/// Where the camera team is.
#[derive(Default)]
pub struct Reel {
    folder: Option<String>,
    shots: Vec<&'static Shot>,
    each: u32,
    begun: bool,
    waits: u32,
    shot: usize,
    frame: u32,
}

/// Takes one shot after the other, in place of a player.
pub fn direct(mut commands: Commands, home: Res<Home>, curtain: Res<Curtain>, mut game: ResMut<Game>, mut reel: Local<Reel>, mut exit: MessageWriter<AppExit>) {
    let said = |name: &str| std::env::var(name).ok();
    if !reel.begun {
        reel.begun = true;
        reel.folder = said("SILL_TRAILER");
        if reel.folder.is_some() {
            let only = said("SILL_TRAILER_ONLY");
            reel.shots = SHOTS.iter().filter(|s| only.as_ref().is_none_or(|o| o.split(',').any(|o| o == s.name))).collect();
            reel.each = said("SILL_TRAILER_EACH").and_then(|n| n.parse().ok()).unwrap_or(1).max(1);
            commands.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs(1) / FRAMES_A_SECOND));
            game.leave_stage();
            (game.full, game.begun, game.filmed, game.settings.picture.smooth) = (false, true, true, false);
        }
    }
    let Some(folder) = reel.folder.clone() else { return };
    if !curtain.open() {
        return;
    }
    reel.waits += 1;
    if reel.waits < FIRST {
        return;
    }
    let Some(shot) = reel.shots.get(reel.shot).copied() else {
        // (The last pictures are still being written.)
        if reel.waits > FIRST + SETTLES {
            exit.write(AppExit::Success);
        }
        return;
    };
    let game = &mut *game;
    if reel.frame == 0 {
        (game.play, game.fresh, game.paused) = (Play::garden_house(&home.house, &home.light), true, false);
        (game.book, game.bag, game.asks) = (None, None, None);
        (shot.set)(game, &home);
    }
    let frames = shot.beats * FRAMES_A_BEAT;
    let now = reel.frame.saturating_sub(SETTLES);
    (game.play.pours, game.play.tool) = (Pours::Nothing, Tool::Hands);
    (shot.goes)(game, now as f32 / FRAMES_A_SECOND as f32, now as f32 / frames as f32);
    if reel.frame >= SETTLES && now.is_multiple_of(reel.each) {
        commands.spawn(Screenshot::primary_window()).observe(oz_engine::capture::save_ppm(format!("{folder}/{}_{now:04}.png", shot.name)));
    }
    reel.frame += 1;
    if now + 1 >= frames {
        (reel.shot, reel.frame, reel.waits) = (reel.shot + 1, 0, FIRST - 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::home;

    #[test]
    fn the_eye_is_never_in_a_wall() {
        let home = home();
        for shot in &SHOTS {
            let mut game = Game::open(home);
            game.leave_stage();
            game.play = Play::garden_house(&home.house, &home.light);
            (shot.set)(&mut game, home);
            for i in 0..=20 {
                let k = i as f32 / 20.0;
                (shot.goes)(&mut game, k * (shot.beats * FRAMES_A_BEAT) as f32 / FRAMES_A_SECOND as f32, k);
                let eye = game.play.eye();
                assert!(!home.house.solids.iter().any(|s| eye.cmpgt(s.lo).all() && eye.cmplt(s.hi).all()), "{} at {k}", shot.name);
            }
        }
    }
}
