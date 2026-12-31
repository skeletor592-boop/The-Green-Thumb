//! Lowmarch, above the stair: a square round a well, a river, a chapel, a field that does
//! not grow, and everyone who lives there. It is laid by hand and never moves, but who
//! stands in it does.

use super::{
    map::{Floor, Placed, Prop, Tile, toward},
    save::Save,
};
use crate::data::{quests::Goal, story::{Act, Ending, Who}};
use glam::{IVec2, Vec2};

const W: i32 = 64;
const H: i32 = 50;

/// Houses: corner and size, and the storeys they have.
pub const HOUSES: [(i32, i32, i32, i32, i32); 27] = [
    // Round the square: the warden's, the guild, the inn, the smith's, the ropewalk.
    (26, 13, 6, 4, 2), (36, 12, 7, 5, 2), (18, 19, 6, 5, 3), (38, 26, 6, 4, 1), (24, 32, 9, 3, 1),
    // The bakery, Vale's, the barn behind the straw.
    (19, 27, 4, 4, 1), (36, 33, 4, 3, 1), (13, 13, 5, 4, 2),
    // The lanes.
    (10, 20, 4, 3, 1), (10, 25, 4, 3, 2), (10, 30, 4, 3, 1), (5, 20, 3, 4, 1), (5, 26, 3, 4, 2), (14, 34, 5, 3, 1), (7, 35, 5, 3, 1),
    (20, 7, 4, 3, 1), (26, 6, 5, 4, 1), (33, 5, 4, 3, 1), (39, 6, 4, 3, 1), (30, 39, 4, 3, 1), (22, 38, 4, 3, 1),
    // Over the bridge: the widow's, the fisher's, and the empty ones.
    (52, 18, 4, 3, 1), (52, 26, 4, 3, 1), (57, 21, 4, 3, 1), (56, 28, 4, 3, 1), (52, 33, 5, 3, 1), (57, 13, 4, 3, 1),
];
/// The chapel, with its tower.
pub const CHAPEL: (i32, i32, i32, i32) = (51, 4, 6, 6);

fn cell(x: i32, y: i32) -> Vec2 {
    Floor::middle(IVec2::new(x, y))
}

/// Where someone stands, when they are about.
fn place(who: Who) -> (i32, i32) {
    match who {
        Who::Hesk => (31, 19),
        Who::Merrin => (29, 31),
        Who::Tavi => (35, 19),
        Who::Bram => (37, 25),
        Who::Olla => (25, 21),
        Who::Ness => (24, 28),
        Who::Vale => (35, 31),
        Who::Widow => (51, 22),
        Who::Odd => (20, 14),
        Who::Sister => (53, 11),
        Who::Gravekeeper => (46, 8),
        Who::Fisher => (50, 29),
        Who::Rook => (43, 31),
        Who::Vex => (27, 23),
        Who::Orin => (37, 18),
        Who::Mae => (33, 21),
        Who::Wren => (30, 22),
        Who::Iva => (36, 31),
    }
}

/// Who is in the town now, and whether they are awake.
pub fn people(save: &Save) -> Vec<(Who, bool)> {
    let act = save.act();
    let mut all: Vec<(Who, bool)> = [
        Who::Hesk, Who::Merrin, Who::Tavi, Who::Bram, Who::Olla, Who::Ness, Who::Vale, Who::Widow, Who::Odd, Who::Sister, Who::Gravekeeper, Who::Fisher,
    ].into_iter().map(|w| (w, true)).collect();
    // After the bell some of them never wake.
    if matches!(act, Act::Borrowed | Act::Quiet) {
        for (who, awake) in &mut all {
            if matches!(who, Who::Gravekeeper | Who::Sister) || *who == Who::Fisher && act == Act::Quiet {
                // Not before they have heard how it went.
                *awake = save.errands.iter().any(|e| !e.done && (e.quest.facts().giver == *who || save.step_of(e.quest).is_some_and(|s| s.goal == Goal::Talk(*who))));
            }
        }
    }
    all.extend([Who::Rook, Who::Vex, Who::Orin].into_iter().filter(|w| save.freed.contains(w)).map(|w| (w, true)));
    if save.mae_spared {
        all.push((Who::Mae, true));
    }
    if matches!(act, Act::After(Ending::Sing | Ending::Cut)) {
        all.push((Who::Wren, true));
    }
    all
}

pub fn build(save: &Save) -> Floor {
    let mut floor = Floor { number: 0, region: 0, w: W, h: H, tiles: vec![Tile::Floor; (W * H) as usize], props: Vec::new(), foes: Vec::new(), start: cell(31, 22), start_yaw: 0.0, hall: None, left: Vec::new() };
    let mut fill = |x: i32, y: i32, w: i32, h: i32, tile: Tile| {
        for j in y..y + h {
            for i in x..x + w {
                floor.set(IVec2::new(i, j), tile);
            }
        }
    };
    // Woods all round.
    for y in 0..H {
        for x in 0..W {
            let edge = x.min(y).min(W - 1 - x).min(H - 1 - y);
            if edge < 2 || edge < 4 && (x * 7 + y * 13) % 5 < 3 {
                fill(x, y, 1, 1, if edge == 0 { Tile::Rock } else { Tile::Tree });
            }
        }
    }
    // The river, and the bridge over it.
    for y in 0..H {
        let bend = ((y as f32 * 0.19).sin() * 1.6).round() as i32;
        fill(45 + bend, y, 4, 1, Tile::Deep);
    }
    fill(43, 23, 10, 2, Tile::Path);
    // The square, the roads, the lanes.
    fill(26, 18, 11, 10, Tile::Path);
    fill(8, 23, 36, 2, Tile::Path);
    fill(31, 10, 2, 32, Tile::Path);
    fill(15, 17, 2, 18, Tile::Path);
    fill(53, 11, 2, 26, Tile::Path);
    fill(8, 18, 1, 16, Tile::Path);
    fill(18, 11, 26, 1, Tile::Path);
    for (x, y, w, h, _) in HOUSES {
        fill(x, y, w, h, Tile::House);
    }
    fill(CHAPEL.0, CHAPEL.1, CHAPEL.2, CHAPEL.3, Tile::House);
    // Ness's field, fenced, and the graves.
    fill(17, 41, 12, 1, Tile::Fence);
    fill(41, 14, 1, 8, Tile::Fence);
    for (x, y) in [(23, 25), (39, 21), (40, 31), (12, 18), (18, 32), (28, 36), (35, 9), (24, 11), (55, 24), (59, 26), (50, 14), (42, 37), (38, 39), (12, 40), (34, 44), (46 + 5, 38), (56, 40)] {
        fill(x, y, 1, 1, Tile::Tree);
    }

    let mut put = |prop, at: Vec2, yaw: f32| floor.props.push(Placed { prop, at, yaw, used: false });
    let well = cell(31, 22) + Vec2::new(1.5, 1.5);
    put(Prop::Well, well, 0.0);
    for (x, y) in [(26, 18), (36, 18), (26, 27), (36, 27), (33, 14), (33, 31), (16, 22), (16, 30), (43, 22), (52, 22), (52, 12), (9, 22), (9, 30), (53, 30), (33, 38), (24, 17), (40, 24), (20, 12)] {
        put(Prop::Lamp, cell(x, y), 0.0);
    }
    for (who, _) in people(save) {
        let (x, y) = place(who);
        let at = cell(x, y);
        put(Prop::Person(who), at, toward(well - at));
    }
    for (x, y) in [(38, 25), (25, 28), (28, 31), (34, 18)] {
        put(Prop::Stall, cell(x, y), 0.0);
    }
    put(Prop::Bed, cell(24, 20), 0.0);
    put(Prop::Board, cell(36, 20), toward(Vec2::new(-1.0, 0.3)));
    for i in 0..9 {
        put(Prop::Grave, cell(43 + i % 3, 5 + i / 3 * 2), 0.0);
    }
    for (x, y) in [(39, 25), (39, 30), (20, 15), (23, 31), (52, 29), (30, 31)] {
        put(Prop::Barrel, cell(x, y), 0.0);
    }
    if save.straw_hits >= 100 {
        put(Prop::Hatch, cell(12, 15), 0.0);
    }
    floor.foes.push((crate::data::foes::Kind::Straw, cell(22, 16)));
    floor.start = cell(31, 25);
    floor
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everyone_in_town_can_be_walked_to() {
        for falls in 0..2 {
            let mut save = Save::new("A", 0, 0, 1);
            if falls == 1 {
                (save.heartbell, save.knows, save.mae_spared, save.straw_hits) = (true, true, true, 100);
                (save.ending, save.freed) = (Some(Ending::Sing), vec![Who::Rook, Who::Vex, Who::Orin]);
            }
            let town = build(&save);
            let steps = town.distances(Floor::cell(town.start), Tile::walks);
            let bad: Vec<_> = town.props.iter().filter(|p| !town.tile(Floor::cell(p.at)).walks()).map(|p| (p.prop, Floor::cell(p.at))).collect();
            assert!(bad.is_empty(), "{bad:?}");
            for p in &town.props {
                let c = Floor::cell(p.at);
                assert_ne!(steps[town.index(c).unwrap()], u16::MAX, "{:?}", p.prop);
            }
        }
    }
}
