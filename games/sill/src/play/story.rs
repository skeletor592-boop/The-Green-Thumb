//! The ways to play: with a story, freely, or with everything for nothing. And the story itself: letters,
//! and under each a few things to do, one after the other, every one of them with something for it.

use super::{Play, Pot, night::Tally};
use crate::{
    ails::Cure,
    foods::Food,
    house::{Site, fittings::Fitting},
    notices::Kind,
    plants::{PotKind, Species},
    soils::Earth,
    stock::{Item, MOST_MONEY},
};

/// How a house is played. It is chosen when it is begun, and stays so.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Mode {
    Story,
    /// Without goals, but everything costs something.
    #[default]
    Free,
    /// Everything is there, and nothing goes wrong.
    Creative,
}

impl Mode {
    /// (What goes over the wire counts on it: new ones come last.)
    pub const ALL: [Mode; 3] = [Mode::Story, Mode::Free, Mode::Creative];

    pub fn name(self) -> &'static str {
        match self {
            Mode::Story => "STORY",
            Mode::Free => "FREE PLAY",
            Mode::Creative => "CREATIVE",
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Mode::Story => "LETTERS TELL OF THE CABIN AND WHO LIVED THERE, WITH THINGS TO DO AND A REWARD FOR EACH",
            Mode::Free => "BEGIN IN THE CABIN WITH A LITTLE MONEY. GROW, SELL AND BUY AS YOU LIKE",
            Mode::Creative => "BOTH HOUSES AND ENDLESS SUPPLIES. NOTHING COSTS, FALLS ILL OR DIES, AND FERTILIZER MAKES PLANTS GROW UP AT ONCE",
        }
    }

    /// What a save calls it. Never change one.
    pub(super) fn id(self) -> &'static str {
        match self {
            Mode::Story => "story",
            Mode::Free => "free",
            Mode::Creative => "creative",
        }
    }
}

/// Everything that was ever done in a house, by whomever.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Done {
    pub sown: u32,
    pub grown: u32,
    pub harvests: u32,
    pub earned: u32,
    pub opened: u32,
    pub treated: u32,
    pub fed: u32,
    pub nights: u32,
}

impl Done {
    fn list(&self) -> [u32; 8] {
        [self.sown, self.grown, self.harvests, self.earned, self.opened, self.treated, self.fed, self.nights]
    }

    fn of(n: [u32; 8]) -> Self {
        let [sown, grown, harvests, earned, opened, treated, fed, nights] = n;
        Self { sown, grown, harvests, earned, opened, treated, fed, nights }
    }

    /// What was done since.
    fn since(&self, was: &Done) -> Done {
        let (a, b) = (self.list(), was.list());
        Done::of(std::array::from_fn(|i| a[i].saturating_sub(b[i])))
    }
}

/// How far the story is.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Tale {
    /// How many of its goals are reached.
    pub step: u8,
    /// How much of the next one is done.
    pub have: u32,
    /// A letter has come that was not read yet.
    pub unread: bool,
    /// What had been done when this goal was given.
    was: Done,
}

/// What a goal asks for.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Needs {
    /// Something in the house that is on.
    On(Fitting),
    Sown(u32),
    Grown(u32),
    Harvests(u32),
    /// Dollars, from whatever was sold.
    Earned(u32),
    /// Parcels.
    Opened(u32),
    Treated(u32),
    Fed(u32),
    Nights(u32),
    /// Things on the walls, floors and ceilings that plants stand on or hang from.
    Shelves(u32),
    /// Different plants, all grown up and alive at once.
    Kinds(u32),
    /// Trees out in the yard.
    Trees(u32),
    Home(Site),
    /// Healthy plants at the house with the garden, all grown up.
    Garden(u32),
}

/// Something to do.
pub struct Goal {
    pub says: &'static str,
    needs: Needs,
    dollars: u32,
    gives: &'static [(Item, u8)],
}

/// A letter, and what it asks for.
pub struct Chapter {
    pub title: &'static str,
    pub letter: &'static str,
    goals: &'static [Goal],
}

const fn goal(says: &'static str, needs: Needs, dollars: u32, gives: &'static [(Item, u8)]) -> Goal {
    Goal { says, needs, dollars, gives }
}

pub static STORY: [Chapter; 8] = [
    Chapter {
        title: "THE COLD STOVE",
        letter: "DEAR NEIGHBOR,\n\nTHE CABIN WAS WREN'S. EVERYBODY IN THE VALLEY KNEW WREN AS THE GREEN THUMB, FOR NOTHING EVER DIED UNDER THOSE HANDS. NOW IT IS YOURS, AND IT HAS BEEN COLD AND EMPTY FOR TOO LONG.\n\nLIGHT THE STOVE FIRST. THEN PUT SOMETHING INTO THE EARTH. THE REST COMES BY ITSELF.\n\nIDA, FROM ACROSS THE LAKE",
        goals: &[
            goal("LIGHT THE WOOD STOVE", Needs::On(Fitting::WoodStove), 10, &[]),
            goal("SOW SEEDS IN POTS", Needs::Sown(3), 15, &[(Item::Pot(PotKind::Terracotta), 2)]),
            goal("LET A PLANT GROW UP", Needs::Grown(1), 25, &[(Item::Food(Food::Plain), 1)]),
        ],
    },
    Chapter {
        title: "MARKET DAY",
        letter: "WELL, LOOK AT THAT! I SAW SMOKE FROM THE CHIMNEY, AND GREEN IN THE WINDOW.\n\nWREN SOLD AT THE MARKET EVERY WEEK. NOBODY CARRIES BASKETS DOWN THE MOUNTAIN ANY MORE: THERE IS A COMPUTER IN THE WORK ROOM FOR THAT. PICK WHAT IS RIPE, SELL IT, AND ORDER WHAT YOU NEED. IT COMES TO THE FRONT DOOR.\n\nIDA",
        goals: &[
            goal("HARVEST YOUR PLANTS", Needs::Harvests(3), 20, &[]),
            goal("EARN MONEY ON THE COMPUTER", Needs::Earned(60), 20, &[(Item::Seeds(Species::Strawberry), 2)]),
            goal("ORDER SOMETHING AND OPEN THE PARCEL", Needs::Opened(1), 20, &[(Item::Soil(Earth::Potting), 1)]),
            goal("PUT UP SHELVES OR HOOKS", Needs::Shelves(2), 20, &[(Item::Shelf(crate::shelves::ShelfKind::WallHook), 2)]),
        ],
    },
    Chapter {
        title: "WREN'S NOTEBOOK",
        letter: "I FOUND THIS IN A BOOK WREN ONCE LENT ME. IT BELONGS TO YOU:\n\n\"A PLANT TELLS YOU WHAT IT WANTS, IF YOU STAND STILL LONG ENOUGH. HUNGRY ONES ARE SLOW. SICK ONES HAVE SPOTS. LOOK AFTER THEM BEFORE IT IS BAD, NOT WHEN IT IS. AND GO TO BED! THEY GROW WHILE YOU SLEEP.\"\n\nIDA",
        goals: &[
            goal("FEED PLANTS WITH FERTILIZER", Needs::Fed(2), 20, &[(Item::Food(Food::Plain), 1)]),
            goal("TREAT A PLANT WITH A REMEDY", Needs::Treated(1), 25, &[(Item::Cure(Cure::Soap), 1), (Item::Cure(Cure::Copper), 1)]),
            goal("SLEEP TILL MORNING", Needs::Nights(1), 25, &[]),
        ],
    },
    Chapter {
        title: "A FIRE BY THE LAKE",
        letter: "HALF THE VALLEY ASKS ME WHO LIVES UP THERE NOW. TOMAS FROM THE MILL SAYS HE CAN SMELL THE HERBS FROM THE ROAD.\n\nWREN HAD A RULE: NEVER TWICE THE SAME IN ONE WINDOW. AND FOR EVERY GUEST A TREE WAS PLANTED IN THE MEADOW. WHEN YOURS STANDS, LIGHT THE FIRE OUTSIDE. WE WILL SEE IT AND COME OVER.\n\nIDA",
        goals: &[
            goal("HAVE DIFFERENT PLANTS FULLY GROWN", Needs::Kinds(5), 60, &[]),
            goal("GROW A TREE OUTSIDE", Needs::Trees(1), 60, &[(Item::Seeds(Species::Lemon), 1)]),
            goal("LIGHT THE FIRE OUTSIDE", Needs::On(Fitting::FirePit), 40, &[]),
        ],
    },
    Chapter {
        title: "A GARDEN ON THE ROOF",
        letter: "WHAT AN EVENING! TOMAS SANG. I AM SORRY ABOUT THAT.\n\nMY NIECE ROSA HAS AN APARTMENT IN THE CITY, RIGHT UNDER THE SKY, AND IS MOVING OUT. WREN SPENT THE WINTERS THERE AND PLANTED THE ROOF. NOW NOTHING GROWS UP THERE BUT DUST.\n\nIT IS FOR SALE ON YOUR COMPUTER, UNDER HOUSES. THE CITY COULD DO WITH SOME GREEN.\n\nIDA",
        goals: &[
            goal("EARN MONEY FOR THE APARTMENT", Needs::Earned(250), 100, &[]),
            goal("BUY THE APARTMENT IN THE CITY", Needs::Home(Site::Apartment), 50, &[(Item::Soil(Earth::Potting), 2)]),
            goal("LIGHT THE FIRE ON THE ROOF", Needs::On(Fitting::FireBowl), 30, &[(Item::Pot(PotKind::WallTerracotta), 2)]),
        ],
    },
    Chapter {
        title: "THE HOUSE IN THE VALLEY",
        letter: "ROSA CAN SEE YOUR ROOF FROM HER NEW WINDOW. IT IS THE ONLY GREEN ONE, SHE SAYS.\n\nTHERE IS SOMETHING I DID NOT TELL YOU BY THE FIRE. WREN HAD A HOUSE DOWN IN THE VALLEY ONCE, WITH THE FINEST GARDEN FOR MILES, AND HAD TO SELL IT. IT STANDS EMPTY. IT IS FOR SALE ON YOUR COMPUTER, UNDER HOUSES.\n\nI THINK WREN WOULD LIKE TO SEE THE FOUNTAIN RUN AGAIN.\n\nIDA",
        goals: &[
            goal("EARN MONEY FOR WREN'S HOUSE", Needs::Earned(400), 150, &[]),
            goal("BUY THE HOUSE WITH THE GARDEN", Needs::Home(Site::House), 50, &[(Item::Soil(Earth::Potting), 3)]),
        ],
    },
    Chapter {
        title: "WREN'S GARDEN",
        letter: "THE NEIGHBORS SAY THERE IS LIGHT IN THE OLD HOUSE. THE KETTLE STILL WORKS, THE BATH TOO, AND THE FOUNTAIN ONLY WANTS SOMEBODY TO TURN IT ON.\n\nFILL IT WITH PLANTS, ROOM BY ROOM. YOU KNOW HOW. YOU HAVE KNOWN FOR A WHILE.\n\nIDA",
        goals: &[
            goal("PUT THE KETTLE ON: TURN ON THE STOVE", Needs::On(Fitting::Stove), 20, &[]),
            goal("TURN ON THE FOUNTAIN", Needs::On(Fitting::Fountain), 30, &[]),
            goal("HAVE HEALTHY PLANTS FULLY GROWN HERE", Needs::Garden(10), 250, &[]),
        ],
    },
    Chapter {
        title: "THE GREEN THUMB",
        letter: "THIS ONE WAS IN WREN'S DESK, WITH NO NAME ON IT. I THINK IT IS FOR YOU.\n\n\"TO WHOEVER LIVES HERE AFTER ME: THERE IS NO SUCH THING AS A GREEN THUMB. THERE IS ONLY SOMEBODY WHO COMES BACK EVERY DAY. IF YOU ARE READING THIS WITH EARTH UNDER YOUR NAILS, IT IS YOU NOW. LOOK AFTER THEM.\n\nWREN\"\n\nTHE STORY ENDS HERE. THE GARDEN DOES NOT: PLAY ON AS LONG AS YOU LIKE.",
        goals: &[],
    },
];

/// How many goals there are in all of it.
pub fn goals() -> usize {
    STORY.iter().map(|c| c.goals.len()).sum()
}

impl Tale {
    /// Which chapter it is in, and the goal of that, if there is one left.
    pub fn now(&self) -> (usize, Option<&'static Goal>) {
        let mut left = self.step as usize;
        for (i, chapter) in STORY.iter().enumerate() {
            match chapter.goals.get(left) {
                Some(goal) => return (i, Some(goal)),
                None => left -= chapter.goals.len(),
            }
        }
        (STORY.len() - 1, None)
    }

    pub fn chapter(&self) -> &'static Chapter {
        &STORY[self.now().0]
    }

    /// The goal and how far it is, in a line.
    pub fn says(&self) -> String {
        match self.now().1 {
            None => "PLAY ON AS LONG AS YOU LIKE".into(),
            Some(goal) => match goal.needs.many() {
                1 => goal.says.into(),
                many => format!("{}: {} OF {many}", goal.says, self.have.min(many)),
            },
        }
    }

    /// For saves from before there was the chapter about the apartment: whoever was past it is further on now.
    pub(super) fn make_room(&mut self) {
        const ROOF: usize = 4;
        let before: usize = STORY[..ROOF].iter().map(|c| c.goals.len()).sum();
        if self.step as usize >= before {
            self.step += STORY[ROOF].goals.len() as u8;
        }
    }

    /// As the host says it is. What was not read yet is this player's own business.
    pub fn hears(&mut self, step: u8, have: u32) {
        let was = self.now().0;
        (self.step, self.have) = (step.min(goals() as u8), have);
        self.unread |= self.now().0 > was;
    }
}

impl Needs {
    /// How much of it is enough.
    fn many(self) -> u32 {
        match self {
            Needs::Sown(n) | Needs::Grown(n) | Needs::Harvests(n) | Needs::Earned(n) | Needs::Opened(n) | Needs::Treated(n) | Needs::Fed(n) | Needs::Nights(n) | Needs::Shelves(n) | Needs::Kinds(n) | Needs::Trees(n) | Needs::Garden(n) => n,
            Needs::On(_) | Needs::Home(_) => 1,
        }
    }

    fn have(self, p: &Play) -> u32 {
        let done = p.done.since(&p.tale.was);
        let grown = |pot: &&Pot| pot.plant.as_ref().is_some_and(|x| !x.dead && x.age >= 1.0);
        match self {
            Needs::On(what) => p.on.contains(&what) as u32,
            Needs::Sown(_) => done.sown,
            Needs::Grown(_) => done.grown,
            Needs::Harvests(_) => done.harvests,
            Needs::Earned(_) => done.earned,
            Needs::Opened(_) => done.opened,
            Needs::Treated(_) => done.treated,
            Needs::Fed(_) => done.fed,
            Needs::Nights(_) => done.nights,
            // (Without the beds, for those were there.)
            Needs::Shelves(_) => p.shelves.iter().filter(|s| s.kind.def().family != crate::shelves::Family::Beds).count() as u32,
            Needs::Kinds(_) => {
                let kinds: Vec<Species> = p.pots.iter().filter(grown).filter_map(|x| Some(x.plant.as_ref()?.species)).collect();
                Species::ALL.iter().filter(|s| kinds.contains(s)).count() as u32
            }
            // (It need not be grown up: that takes long.)
            Needs::Trees(_) => p.pots.iter().filter(|x| x.kind == PotKind::Tree && x.plant.as_ref().is_some_and(|x| !x.dead)).count() as u32,
            Needs::Home(site) => p.owns(site) as u32,
            Needs::Garden(_) => p.pots.iter().filter(grown).filter(|x| Site::at(x.at) == Site::House && x.plant.as_ref().is_some_and(|x| x.health > HEALTHY)).count() as u32,
        }
    }
}

/// From there on a plant counts as healthy.
const HEALTHY: f32 = 0.6;

impl Play {
    /// Begins it in one of the ways.
    pub fn in_mode(mut self, mode: Mode) -> Self {
        self.set_mode(mode);
        self.tale = Tale { unread: mode == Mode::Story, ..Tale::default() };
        self
    }

    pub fn set_mode(&mut self, mode: Mode) {
        self.mode = mode;
        self.stock.endless = mode == Mode::Creative;
        if mode == Mode::Creative {
            self.bought = Site::House;
        }
    }

    pub fn creative(&self) -> bool {
        self.mode == Mode::Creative
    }

    /// The money, as it is shown.
    pub fn purse(&self) -> String {
        if self.creative() { self.mode.name().into() } else { format!("${}", self.stock.money) }
    }

    /// Writes down what was done: in the account of the day, and in that of the house.
    pub(super) fn sown(&mut self) {
        let Tally { sown, .. } = &mut self.tally;
        *sown += 1;
        self.done.sown += 1;
    }

    /// Goes on with the story, if something it asks for has been done. (Only where the house is.)
    pub(super) fn tell_story(&mut self) {
        if self.creative() {
            self.stock.money = MOST_MONEY;
        }
        if self.mode != Mode::Story {
            return;
        }
        let Some(goal) = self.tale.now().1 else { return };
        self.tale.have = goal.needs.have(self);
        if self.tale.have < goal.needs.many() {
            return;
        }
        let mut pay = Vec::new();
        if goal.dollars > 0 {
            self.stock.earn(goal.dollars);
            // (That was given, and not earned.)
            if let Some(counted) = &mut self.counted {
                counted.0 += goal.dollars;
            }
            pay.push(format!("${}", goal.dollars));
        }
        for (item, n) in goal.gives {
            self.stock.unpack(*item, *n as u16);
            pay.push(format!("{} {}", *n as u16 * item.uses(), item.name()));
        }
        let was = self.tale.now().0;
        self.tale = Tale { step: self.tale.step + 1, have: 0, was: self.done, unread: self.tale.unread };
        self.tale.unread |= self.tale.now().0 > was;
        self.note(Kind::Story, format!("DONE: {}. YOU GET {}", goal.says, pay.join(" AND ")));
    }

    pub(super) fn keep_story(&self) -> String {
        let t = &self.tale;
        let numbers = |d: &Done| d.list().map(|n| n.to_string()).join(",");
        let mut out = format!("mode={}\ndone={}\n", self.mode.id(), numbers(&self.done));
        if self.mode == Mode::Story {
            out += &format!("tale={},{},{}\n", t.step, t.unread as u8, numbers(&t.was));
        }
        for what in &self.on {
            out += &format!("on={}\n", what.id());
        }
        out
    }

    /// A line of a save about all that. False if it is about something else.
    pub(super) fn recall_story(&mut self, key: &str, value: &str) -> bool {
        let numbers = |text: &str| -> Vec<u32> { text.split(',').map(|n| n.trim().parse().unwrap_or(0)).collect() };
        let done = |n: &[u32]| Done::of(std::array::from_fn(|i| n.get(i).copied().unwrap_or(0)));
        match key {
            "mode" => if let Some(mode) = Mode::ALL.into_iter().find(|m| m.id() == value) { self.set_mode(mode) },
            "done" => self.done = done(&numbers(value)),
            "tale" => {
                let n = numbers(value);
                self.tale = Tale { step: n[0].min(goals() as u32) as u8, have: 0, unread: n.get(1) == Some(&1), was: done(n.get(2..).unwrap_or(&[])) };
            }
            "on" => self.on.extend(Fitting::ALL.into_iter().filter(|x| x.id() == value && !self.on.contains(x)).collect::<Vec<_>>()),
            _ => return false,
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{play::{Plant, Wish}, testing::home};
    use glam::Vec3;

    fn story() -> Play {
        Play::new(&home().house, &home().light).in_mode(Mode::Story)
    }

    /// Does what the story asks for next, in the shortest way.
    fn oblige(p: &mut Play) {
        match p.tale.now().1.expect("a goal").needs {
            Needs::On(what) => p.on.push(what),
            Needs::Sown(n) => p.done.sown += n,
            Needs::Grown(n) => p.done.grown += n,
            Needs::Harvests(n) => p.harvests += n,
            Needs::Earned(n) => p.stock.money += n,
            Needs::Opened(n) => p.done.opened += n,
            Needs::Treated(n) => p.done.treated += n,
            Needs::Fed(n) => p.done.fed += n,
            Needs::Nights(n) => p.done.nights += n,
            Needs::Shelves(n) => p.shelves = vec![crate::shelves::Shelf { id: 1, kind: crate::shelves::ShelfKind::WallHook, at: Vec3::ZERO, turn: 0, tank: 0.0 }; n as usize],
            Needs::Home(site) => p.bought = site,
            needs @ (Needs::Kinds(n) | Needs::Trees(n) | Needs::Garden(n)) => {
                let kind = if matches!(needs, Needs::Trees(_)) { PotKind::Tree } else { PotKind::Terracotta };
                for i in 0..n {
                    let mut pot = p.fresh(kind, Vec3::new(2.0, 0.0, 2.0));
                    pot.plant = Some(Plant::new(Species::ALL[i as usize], 1.0, i));
                    p.pots.push(pot);
                }
            }
        }
    }

    #[test]
    fn the_story_can_be_played_to_its_end() {
        let home = home();
        let mut p = story();
        assert!(p.tale.unread && p.tale.now().0 == 0);
        p.step(&Wish::default(), &home.house, &home.light, 0.02);
        let mut letters = 1;
        for i in 0..goals() {
            assert_eq!(p.tale.step as usize, i, "{}", p.tale.says());
            let (chapter, money) = (p.tale.now().0, p.stock.money);
            p.tale.unread = false;
            oblige(&mut p);
            for _ in 0..2 {
                p.step(&Wish::default(), &home.house, &home.light, 0.02);
            }
            // Every letter comes once, and every goal pays.
            assert!(p.tale.unread == (p.tale.now().0 > chapter) && p.stock.money > money, "{}", p.tale.says());
            letters += p.tale.unread as usize;
            assert!(p.notices.list[0].text.contains("DONE"));
            // And it goes on from a save as it was.
            let again = Play::load(&p.save(), &home.house, &home.light).expect("a save");
            assert!((again.tale.step, again.tale.unread, again.tale.was, again.done, again.mode) == (p.tale.step, p.tale.unread, p.tale.was, p.done, Mode::Story) && again.on == p.on);
        }
        assert!(letters == STORY.len() && p.tale.now() .1.is_none());
        p.step(&Wish::default(), &home.house, &home.light, 0.02);
        assert_eq!(p.tale.step as usize, goals());
    }

    #[test]
    fn what_is_given_is_not_earned() {
        let home = home();
        let mut p = story();
        p.tale.step = 4;
        for _ in 0..3 {
            p.step(&Wish::default(), &home.house, &home.light, 0.02);
        }
        assert!(p.tale.have == 0, "{}", p.tale.says());
        p.tale.step = 3;
        p.harvests += 3;
        for _ in 0..3 {
            p.step(&Wish::default(), &home.house, &home.light, 0.02);
        }
        assert!(p.tale.step == 4 && p.tale.have == 0 && p.done.earned == 0);
    }

    #[test]
    fn letters_can_be_read_and_lines_are_short() {
        /// Letters of a line beside the clock, and of a letter in its box.
        const LINE: usize = 52;
        const LETTER: usize = 520;
        for c in &STORY {
            assert!(c.letter.len() < LETTER && c.letter.is_ascii(), "{}: {}", c.title, c.letter.len());
            for g in c.goals {
                let t = format!("{}: {} OF {}", g.says, g.needs.many(), g.needs.many());
                assert!(t.len() <= LINE, "{t}");
            }
        }
    }

    #[test]
    fn nothing_runs_out_or_dies_where_one_only_creates() {
        let home = home();
        let mut p = Play::garden_house(&home.house, &home.light).in_mode(Mode::Creative);
        for item in Item::all().filter(|i| !matches!(i, Item::Soil(_))) {
            assert!((0..50).all(|_| p.stock.take(item)) && p.stock.count(item) > 0, "{item:?}");
        }
        assert!(Earth::ALL.iter().all(|e| p.stock.litres(*e) > 100.0) && Site::ALL.iter().all(|s| p.owns(*s)));
        for pot in &mut p.pots {
            pot.wet = 0.0;
        }
        let living = |p: &Play| p.pots.iter().filter(|x| x.plant.as_ref().is_some_and(|x| !x.dead && x.sick.is_none())).count();
        let before = living(&p);
        for _ in 0..300 {
            p.time += 0.1;
            p.grow(0.1);
        }
        assert!(before > 0 && living(&p) == before);
        // Food does in a moment what takes days.
        let id = p.pots[0].id;
        p.pots[0].plant = Some(Plant::new(Species::Basil, 0.1, 1));
        p.feed(id, Food::Plain);
        assert!(p.pots[0].plant.as_ref().is_some_and(|x| x.age >= 1.0) && p.pots[0].fed.is_none());
        let again = Play::load(&p.save(), &home.house, &home.light).expect("a save");
        assert!(again.creative() && again.stock.endless);
    }
}
