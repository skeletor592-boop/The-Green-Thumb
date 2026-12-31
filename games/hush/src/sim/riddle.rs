//! Small locks with no key: bells to be rung in the order a verse gives, and candles that
//! have to be burning all at once. Quicker with friends, and never past one alone.

use super::{
    game::{Fx, Game, STEP, Snd},
    map::{Prop, toward, turn},
    menu::Then,
};
use crate::data::{arms::Element, boons, leaves, riddles::{self, RIDDLES}};
use oz_core::rng::Rng;

/// The orders three bells can be rung in; what is left of a casket's number is candles.
const ORDERS: [[u8; 3]; 6] = [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];
pub const CANDLES: u8 = 6;
/// Figures that all have to be looking at the box.
pub const WATCHERS: u8 = 7;
pub const CASKETS: u8 = 8;
/// Seconds one of the candles burns.
pub const BURNS: f32 = 42.0;
pub const TAPERS: usize = 3;
/// How far round one of the figures goes at a time, and how nearly it has to look at the box.
pub const QUARTER: f32 = std::f32::consts::FRAC_PI_2;
const NEARLY: f32 = QUARTER * 0.52;

const FIRST: [&str; 3] = ["THE LOW ONE WAKES HER.", "THE MIDDLE ONE WAKES HER.", "THE HIGH ONE WAKES HER."];
const THEN: [&str; 3] = ["THE LOW ONE CALLS HER DOWN.", "THE MIDDLE ONE CALLS HER DOWN.", "THE HIGH ONE CALLS HER DOWN."];
const LAST: [&str; 3] = ["AND THE LOW ONE SENDS HER BACK TO BED.", "AND THE MIDDLE ONE SENDS HER BACK TO BED.", "AND THE HIGH ONE SENDS HER BACK TO BED."];

/// What is going on with the riddle of this floor. Only the host's counts.
#[derive(Clone, Debug, Default)]
pub struct Riddle {
    rung: Vec<u8>,
    /// Which candles are lit, and how long they have left.
    pub(super) lit: Vec<(usize, f32)>,
}

/// Whether a figure standing there, turned that way, has its eyes on the box.
pub fn watches(from: glam::Vec2, yaw: f32, casket: glam::Vec2) -> bool {
    turn(yaw, toward(casket - from)).abs() <= NEARLY
}

pub fn verse(casket: u8) -> Vec<String> {
    if casket == WATCHERS {
        return vec![
            "HANDS HOLD THE LID DOWN. THEY ARE COLD, AND QUITE STRONG.".into(),
            "UNDER THE FINGERS: SHE WILL NOT SLEEP UNLESS SOMEBODY IS WATCHING HER. ALL THREE OF THEM PROMISED. ALL THREE OF THEM LOOKED AWAY.".into(),
        ];
    }
    if casket >= CANDLES {
        return vec![
            "HANDS HOLD THE LID DOWN. THEY ARE COLD, AND QUITE STRONG.".into(),
            "UNDER THE FINGERS: SHE WILL NOT SLEEP WHILE IT IS DARK. LIGHT ALL THREE, AND BE QUICK. THEY ARE SHORT, AND SO IS SHE.".into(),
        ];
    }
    let [a, b, c] = ORDERS[usize::from(casket)].map(usize::from);
    vec!["HANDS HOLD THE LID DOWN. THEY ARE COLD, AND QUITE STRONG.".into(), format!("UNDER THE FINGERS: {} {} {}", FIRST[a], THEN[b], LAST[c])]
}

impl Game {
    fn casket(&self) -> Option<(usize, u8)> {
        self.floor.props.iter().enumerate().find_map(|(i, p)| if let Prop::Casket(n) = p.prop { (!p.used).then_some((i, n)) } else { None })
    }

    pub(super) fn ring_chime(&mut self, i: usize, note: u8) {
        let at = self.floor.props[i].at;
        self.sound_at([Snd::LowBell, Snd::MidBell, Snd::HighBell][usize::from(note) % 3], at);
        self.fx.push(Fx::Wave { at, radius: 2.5 + f32::from(2 - note.min(2)) * 1.5, element: Element::Toll });
        let Some((_, order)) = self.casket().filter(|(_, n)| *n < CANDLES) else { return };
        let order = ORDERS[usize::from(order)];
        self.riddle.rung.push(note);
        let n = self.riddle.rung.len();
        if self.riddle.rung[..] != order[..n] {
            self.riddle.rung.clear();
            self.note("NOT LIKE THAT. SOMETHING ELSE HEARD IT.");
            for foe in &mut self.foes {
                if foe.at.distance(at) < 16.0 && !foe.kind.is_lord() && !foe.hidden {
                    foe.wake();
                }
            }
        } else if n == order.len() {
            self.riddle.rung.clear();
            self.let_go();
        } else {
            self.note(if n == 1 { "SOMETHING TURNS OVER." } else { "SOMETHING COMES DOWN THE STAIRS." });
        }
    }

    pub(super) fn light_taper(&mut self, i: usize) {
        let at = self.floor.props[i].at;
        self.floor.props[i].used = true;
        self.fx.push(Fx::Changed);
        self.sound_at(Snd::Fire, at);
        self.riddle.lit.push((i, BURNS));
        let all = self.floor.props.iter().filter(|p| p.prop == Prop::Taper).count();
        let lit = self.riddle.lit.len();
        if lit >= all {
            // They stay lit now.
            self.riddle.lit.clear();
            if self.casket().is_some_and(|(_, n)| n == CANDLES) {
                self.let_go();
            }
        } else {
            self.note(format!("{lit} OF {all}. IT IS ALREADY GUTTERING."));
        }
    }

    pub(super) fn turn_watcher(&mut self, i: usize) {
        let at = self.floor.props[i].at;
        self.floor.props[i].yaw = turn(0.0, self.floor.props[i].yaw + QUARTER);
        self.fx.push(Fx::Changed);
        self.sound_at(Snd::Lever, at);
        let Some((casket, _)) = self.casket().filter(|(_, n)| *n == WATCHERS) else { return };
        let to = self.floor.props[casket].at;
        let watching = |p: &super::map::Placed| watches(p.at, p.yaw, to);
        let all = self.floor.props.iter().filter(|p| p.prop == Prop::Watcher);
        let (many, looking) = (all.clone().count(), all.filter(|p| watching(p)).count());
        if looking == many {
            for p in self.floor.props.iter_mut().filter(|p| p.prop == Prop::Watcher) {
                p.used = true;
            }
            self.let_go();
        } else if watching(&self.floor.props[i]) {
            self.note(format!("IT SEES HER. {looking} OF {many}."));
        } else {
            self.note("IT LOOKS AT NOTHING.");
        }
    }

    // ---- mouths, hands and leaves ------------------------------------------------------

    /// The answers in no order that says anything.
    pub(super) fn shuffled(&self, riddle: u8) -> [u8; 4] {
        let mut order = [0, 1, 2, 3];
        let mut rng = Rng::new(self.save.seed ^ u64::from(riddle) << 32 ^ u64::from(self.floor.number) << 8 ^ u64::from(self.save.nights));
        for i in (1..order.len()).rev() {
            order.swap(i, rng.below(i + 1));
        }
        order
    }

    /// What was said to the mouth: which of the answers, as they are written down.
    pub(super) fn answer(&mut self, riddle: u8, prop: usize, answer: u8) {
        let Some(p) = self.floor.props.get_mut(prop).filter(|p| !p.used && p.prop == Prop::Mouth(riddle)) else {
            return self.note("IT HAS NOTHING MORE TO ASK.");
        };
        let at = p.at;
        if answer == 0 {
            p.used = true;
            self.save.answered += 1;
            self.sound_at(Snd::Secret, at);
            self.fx.push(Fx::Chips { at, high: 1.2, element: Element::Light, many: 30, from: glam::Vec2::ZERO });
            let to = at.lerp(self.body.at, 0.5);
            self.drop_find(to, 6);
            self.drop_loot(to, super::game::Loot::Gold((30.0 + 14.0 * self.level()) as u32));
            let lesson = 60.0 * self.level();
            self.teach(lesson);
            self.banner("", "YES, IT SAYS. YES. OH, IT HAS BEEN SO LONG.");
            self.check_errands();
        } else {
            // It thinks of another.
            p.prop = Prop::Mouth((riddle + 11) % RIDDLES.len() as u8);
            self.body.life = (self.body.life - self.body.max_life * riddles::BITE).max(1.0);
            self.sound_at(Snd::Slam, at);
            self.fx.push(Fx::Bleed(0.8));
            self.fx.push(Fx::Shake(0.5));
            self.note("NO. IT BITES. IT WILL ASK YOU SOMETHING ELSE, IF YOU LIKE.");
        }
        self.fx.push(Fx::Changed);
    }

    /// Whether they have taken what the hand on this floor held out.
    pub fn has_been_given(&self) -> bool {
        self.save.boons.iter().any(|(floor, _)| *floor == self.floor.number)
    }

    /// The same three for as long as they do not go down anew.
    pub(super) fn held_out(&self) -> [u8; boons::HELD_OUT] {
        let carried: Vec<u8> = self.save.boons.iter().map(|b| b.1).collect();
        let who = self.save.name.bytes().fold(u64::from(self.save.calling), |n, b| n.wrapping_mul(31) + u64::from(b));
        let mut rng = Rng::new(self.save.seed ^ u64::from(self.save.dive) << 20 ^ u64::from(self.floor.number) << 52 ^ who.wrapping_mul(0x9E37_79B9));
        boons::held_out(&carried, &mut rng)
    }

    pub(super) fn take_boon(&mut self, boon: u8) {
        if self.has_been_given() {
            return self.sound(Snd::Deny);
        }
        self.save.boons.push((self.floor.number, boon));
        self.save.most_boons = self.save.most_boons.max(self.save.boons.len() as u16);
        let (life, spirit) = (self.body.max_life, self.body.max_spirit);
        self.tally();
        // What it adds is there at once.
        self.body.life += (self.body.max_life - life).max(0.0);
        self.body.spirit += (self.body.max_spirit - spirit).max(0.0);
        self.sound(Snd::Level);
        self.fx.push(Fx::Rumble(0.4, 0.4, 0.3));
        self.fx.push(Fx::Banner(boons::BOONS[usize::from(boon) % boons::BOONS.len()].name.into(), format!("THE HAND CLOSES. YOU CARRY {} OF THEM NOW.", self.save.boons.len())));
        self.fx.push(Fx::Changed);
        self.fx.push(Fx::Saved);
        if !self.away {
            self.check_errands();
        }
    }

    /// From the town, and not to where they were: nothing of last time comes along.
    pub(super) fn go_down_anew(&mut self) {
        self.save.dive = self.save.dive.wrapping_add(1 + self.rng.below(1 << 30) as u32);
        self.everyone(Self::shed_boons);
    }

    pub(super) fn shed_boons(&mut self) {
        if self.save.let_go_of_old_boons() {
            self.tally();
        }
    }

    pub(super) fn read_leaf(&mut self, leaf: u8) {
        self.sound(Snd::Find);
        let (book, n) = leaves::place(leaf);
        let facts = &leaves::BOOKS[book];
        if !self.save.leaves.contains(&leaf) {
            self.save.leaves.push(leaf);
            let lesson = 25.0 * self.level();
            self.teach(lesson);
        }
        let has = (0..leaves::LEAVES).filter(|l| self.save.leaves.contains(&((book * leaves::LEAVES + l) as u8))).count();
        self.say_text(facts.name, vec![facts.leaves[n].into(), format!("LEAF {} OF {}. YOU HAVE {has}.", n + 1, leaves::LEAVES)], Then::Nothing);
        if has == leaves::LEAVES {
            self.everyone(|g| g.save.points += 1);
            self.banner(facts.name, format!("{}. IT IS WHOLE AGAIN. ONE SKILL POINT.", facts.by));
            self.check_errands();
        }
        self.fx.push(Fx::Saved);
    }

    /// Candles burn down.
    pub(super) fn riddle_step(&mut self) {
        let mut out = Vec::new();
        self.riddle.lit.retain_mut(|(i, left)| {
            *left -= STEP;
            if *left <= 0.0 {
                out.push(*i);
            }
            *left > 0.0
        });
        for i in out {
            if let Some(p) = self.floor.props.get_mut(i) {
                p.used = false;
                let at = p.at;
                self.sound_at(Snd::LampOut, at);
                self.fx.push(Fx::Changed);
                self.note("ONE OF THE CANDLES GOES OUT.");
            }
        }
    }

    fn let_go(&mut self) {
        let Some((i, _)) = self.casket() else { return };
        let at = self.floor.props[i].at;
        self.banner("", "THE HANDS LET GO.");
        self.sound_at(Snd::Secret, at);
        let lesson = 40.0 * self.level();
        self.teach(lesson);
        self.open_casket(i);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_verse_tells_the_three_apart() {
        let all: Vec<_> = (0..CASKETS).map(|n| verse(n).pop()).collect();
        assert!(all.iter().enumerate().all(|(i, a)| all[..i].iter().all(|b| a != b)));
    }

    fn floor_with(want: impl Fn(u8) -> bool) -> Game {
        (0..60).find_map(|seed| {
            let mut game = Game::new(super::super::save::Save::new("A", 0, 0, seed));
            game.enter(2);
            game.casket().is_some_and(|(_, n)| want(n)).then_some(game)
        }).expect("most floors have a box")
    }

    fn all(game: &Game, want: impl Fn(Prop) -> bool) -> Vec<usize> {
        (0..game.floor.props.len()).filter(|i| want(game.floor.props[*i].prop)).collect()
    }

    #[test]
    fn the_watchers_open_the_box_once_all_of_them_see_it() {
        let mut game = floor_with(|n| n == WATCHERS);
        let (casket, _) = game.casket().unwrap();
        let to = game.floor.props[casket].at;
        let watchers = all(&game, |p| p == Prop::Watcher);
        assert!(watchers.len() >= 2);
        for i in watchers {
            assert!(!game.floor.props[casket].used);
            assert!(!watches(game.floor.props[i].at, game.floor.props[i].yaw, to), "one of them sees it from the start");
            let turns = (0..4).find(|_| {
                game.turn_watcher(i);
                watches(game.floor.props[i].at, game.floor.props[i].yaw, to)
            });
            assert!(turns.is_some(), "it can never see it");
        }
        assert!(game.floor.props[casket].used);
    }

    #[test]
    fn a_mouth_pays_for_the_answer_and_bites_for_any_other() {
        let mut game = (0..60).find_map(|seed| {
            let mut game = Game::new(super::super::save::Save::new("A", 0, 0, seed));
            game.enter(4);
            game.floor.find(|p| matches!(p, Prop::Mouth(_))).is_some().then_some(game)
        }).expect("most floors have one");
        let at = game.floor.find(|p| matches!(p, Prop::Mouth(_))).unwrap();
        let asks = |g: &Game| if let Prop::Mouth(riddle) = g.floor.props[at].prop { riddle } else { unreachable!() };
        let first = asks(&game);
        let mut order = game.shuffled(first);
        order.sort_unstable();
        assert_eq!(order, [0, 1, 2, 3]);
        let life = game.body.life;
        game.answer(first, at, 2);
        assert!(game.body.life < life && !game.floor.props[at].used);
        assert_ne!(asks(&game), first);
        // What was asked before is not answered now.
        game.answer(first, at, 0);
        assert_eq!(game.save.answered, 0);
        game.answer(asks(&game), at, 0);
        assert_eq!(game.save.answered, 1);
        assert!(game.floor.props[at].used);
    }

    #[test]
    fn a_hand_gives_once_to_a_floor_and_all_of_it_goes_on_going_down_anew() {
        let mut game = Game::new(super::super::save::Save::new("A", 0, 0, 5));
        for floor in 1..8 {
            game.enter(floor);
            if game.floor.hall.is_none() {
                assert!(game.floor.find(|p| p == Prop::Hand).is_some(), "none on floor {floor}");
            }
            let out = game.held_out();
            assert_eq!(out, game.held_out(), "it changes its mind");
            assert!(out[0] != out[1] && out[1] != out[2] && out[0] != out[2]);
            game.take_boon(out[1]);
            game.take_boon(out[0]);
            assert_eq!(game.save.boons.len(), usize::from(floor));
            assert!(game.has_been_given());
        }
        assert_eq!(game.save.most_boons, 7);
        game.go_down_anew();
        assert!(game.save.boons.is_empty());
    }

    #[test]
    fn a_book_is_whole_with_all_its_leaves_and_pays_once() {
        let mut game = Game::new(super::super::save::Save::new("A", 0, 0, 5));
        let points = game.save.points;
        let level = game.save.level;
        for leaf in 0..leaves::LEAVES as u8 {
            assert!(!game.save.has_book(0));
            game.read_leaf(leaf);
            game.pages.clear();
        }
        assert!(game.save.has_book(0));
        assert_eq!(game.save.points, points + 1 + (game.save.level - level));
    }

    #[test]
    fn a_box_opens_to_the_right_order_and_to_no_other() {
        let mut game = floor_with(|n| n < CANDLES);
        let (casket, n) = game.casket().unwrap();
        let bells = all(&game, |p| matches!(p, Prop::Chime(_)));
        assert_eq!(bells.len(), 3);
        for order in ORDERS.iter().filter(|o| **o != ORDERS[usize::from(n)]) {
            for note in order {
                let i = *bells.iter().find(|i| game.floor.props[**i].prop == Prop::Chime(*note)).unwrap();
                game.ring_chime(i, *note);
            }
            assert!(!game.floor.props[casket].used);
            // Whatever was half right is forgotten.
            game.riddle.rung.clear();
        }
        for note in ORDERS[usize::from(n)] {
            let i = *bells.iter().find(|i| game.floor.props[**i].prop == Prop::Chime(note)).unwrap();
            game.ring_chime(i, note);
        }
        assert!(game.floor.props[casket].used);
        assert!(game.drops.len() >= 3);
    }

    #[test]
    fn candles_burn_down_and_can_be_lit_in_time_on_foot() {
        let mut game = floor_with(|n| n == CANDLES);
        let (casket, _) = game.casket().unwrap();
        let tapers = all(&game, |p| p == Prop::Taper);
        game.light_taper(tapers[0]);
        for _ in 0..(BURNS / STEP) as usize + 2 {
            game.riddle_step();
        }
        assert!(!game.floor.props[tapers[0]].used, "it should have gone out");
        for i in &tapers {
            game.light_taper(*i);
        }
        assert!(game.floor.props[casket].used);

        // From any one to the others, the long way about, at a walk.
        for seed in 0..12 {
            for number in [2, 5, 8, 11, 14, 17, 20, 23, 26] {
                let mut game = Game::new(super::super::save::Save::new("A", 0, 0, seed));
                game.enter(number);
                let at: Vec<_> = all(&game, |p| p == Prop::Taper).into_iter().map(|i| super::super::map::Floor::cell(game.floor.props[i].at)).collect();
                if at.is_empty() {
                    continue;
                }
                let leg = |a: glam::IVec2, b: glam::IVec2| f32::from(game.floor.distances(a, |t| t.walks() || t == super::super::map::Tile::Door)[game.floor.index(b).unwrap()]);
                let [a, b, c] = [at[0], at[1], at[2]];
                let best = (leg(a, b) + leg(b, c)).min(leg(b, a) + leg(a, c)).min(leg(a, c) + leg(c, b));
                let secs = best * super::super::map::CELL / 4.0;
                assert!(secs < BURNS - 5.0, "floor {number} seed {seed}: {secs:.0} s on foot");
            }
        }
    }

    #[test]
    fn the_old_ones_are_there_and_leave_something() {
        for number in [2, 7, 13, 25] {
            let mut game = Game::new(super::super::save::Save::new("A", 0, 0, 3));
            game.enter(number);
            let i = game.foes.iter().position(|f| f.great).expect("there is one on every floor");
            assert!(game.foes[i].name().len() > game.foes[i].kind.facts().name.len());
            game.foe_dies(i, true, false);
            assert!(game.drops.iter().filter(|d| matches!(d.loot, super::super::game::Loot::Thing(..))).count() >= 2);
        }
    }

    #[test]
    fn a_door_is_not_shut_on_anyone() {
        use super::super::{game::Target, map::{Floor, Tile}};
        let mut game = Game::new(super::super::save::Save::new("A", 0, 0, 3));
        game.enter(2);
        game.foes.clear();
        let id = game.join(super::super::save::Save::new("B", 1, 0, 4)).unwrap();
        let i = game.floor.tiles.iter().position(|t| *t == Tile::Door).expect("a door");
        let cell = glam::IVec2::new(i as i32 % game.floor.w, i as i32 / game.floor.w);
        game.act_on(Target::Tile(cell));
        assert_eq!(game.floor.tile(cell), Tile::Open);
        let friend = game.others.iter_mut().find(|o| o.id == id).unwrap();
        let was = std::mem::replace(&mut friend.body.at, Floor::middle(cell));
        game.act_on(Target::Tile(cell));
        assert_eq!(game.floor.tile(cell), Tile::Open, "it shut on them");
        game.others[0].body.at = was;
        game.act_on(Target::Tile(cell));
        assert_eq!(game.floor.tile(cell), Tile::Door);
    }
}
