//! What is opened to read or to press while the house goes on: the computer, to sell and to buy; the
//! list of what is in storage; and the encyclopedia. This is what stands in them and what happens;
//! `face/books.rs` says how it looks.

use crate::young::Gear;
use crate::{play::orders::{LEVELS, Wants, hard}, 
    cans::CanKind,
    ails::{Ail, Cure},
    foods::Food,
    soils::Earth,
    coop::Act,
    house::Site,
    notices::{Kind, Notices},
    plants::{Chapter, PotKind, Species},
    play::{LITRES_A_DOLLAR, Pick, Play, Sprinklers, Tool, bright},
    shelves::{Family, ShelfKind},
    search::Search,
    stock::{Item, List, MOST_ORDERED, cost},
    units::{Clock, Units},
};
use glam::Vec3;
use oz_input::nav::UiNav;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Book {
    Computer,
    Storage,
    Guide,
    /// All notifications.
    Notices,
}

/// One part of a book.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    Sell,
    /// What people want to have grown for them.
    Orders,
    /// The houses: to buy, and to go to.
    Homes,
    Shop(Goods),
    Cart,
    Have(Goods),
    Harvest,
    Parcels,
    Plants(Chapter),
    /// Bugs and diseases.
    Ails,
    News(Topic),
}

/// Which notifications are listed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Topic {
    All,
    Plants,
    Money,
    House,
}

impl Topic {
    fn name(self) -> &'static str {
        match self {
            Topic::All => "ALL",
            Topic::Plants => "PLANTS",
            Topic::Money => "MONEY & ORDERS",
            Topic::House => "HOUSE & FRIENDS",
        }
    }

    /// How many of them nobody has read yet, if there are any.
    fn unread(self, all: &Notices) -> Option<usize> {
        Some(all.list.iter().filter(|n| !n.read && self.has(n.kind)).count()).filter(|n| *n > 0)
    }

    fn has(self, kind: Kind) -> bool {
        match self {
            Topic::All => true,
            Topic::Plants => kind.of_plants(),
            Topic::Money => matches!(kind, Kind::Money | Kind::Parcel | Kind::Order),
            Topic::House => matches!(kind, Kind::House | Kind::People | Kind::Sleep | Kind::Story),
        }
    }
}

/// Things of a sort.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Goods {
    Seeds,
    Pots,
    Soils,
    Foods,
    /// Remedies against bugs and diseases.
    Cures,
    Cans,
    Shelves,
    Hooks,
    Lights,
    Beds,
    Hydro,
    /// Against too much sun.
    Shades,
    /// The greenhouse, and what belongs in it.
    Glass,
    /// Pieces of plants, which are not for sale.
    Cuttings,
    /// What one always has.
    Tools,
}

impl Item {
    /// Whether it is among what is looked for: by its name, or by what sort of thing it is.
    pub fn fits(self, search: &Search) -> bool {
        let kind = if let Item::Seeds(s) = self { s.entry().chapter.whole_name() } else { "" };
        search.fits(&[&self.name(), Goods::of(self).name(), kind])
    }
}

impl Goods {
    pub fn name(self) -> &'static str {
        match self {
            Goods::Seeds => "SEEDS",
            Goods::Pots => "POTS",
            Goods::Soils => "SOIL",
            Goods::Foods => "FERTILIZER",
            Goods::Cures => "REMEDIES",
            Goods::Cans => "WATER",
            Goods::Shelves => "SHELVES",
            Goods::Hooks => "HOOKS",
            Goods::Lights => "LIGHTS",
            Goods::Beds => "BEDS",
            Goods::Hydro => "HYDRO",
            Goods::Shades => "SHADES",
            Goods::Glass => "GREENHOUSE",
            Goods::Cuttings => "CUTTINGS",
            Goods::Tools => "TOOLS",
        }
    }

    /// On a tab, where there is room for a short word.
    fn in_short(self) -> &'static str {
        match self {
            Goods::Foods => "FOOD",
            Goods::Glass => "GLASS",
            other => other.name(),
        }
    }

    pub fn of(item: Item) -> Self {
        match item {
            Item::Seeds(_) => Goods::Seeds,
            Item::Pot(_) => Goods::Pots,
            Item::Soil(_) => Goods::Soils,
            Item::Food(_) => Goods::Foods,
            Item::Cure(_) => Goods::Cures,
            Item::Can(_) => Goods::Cans,
            Item::Cutting(_) => Goods::Cuttings,
            Item::Gear(_) => Goods::Tools,
            Item::Shelf(k) => match k.def().family {
                Family::Shelves => Goods::Shelves,
                Family::Hooks => Goods::Hooks,
                Family::Lights => Goods::Lights,
                Family::Beds => Goods::Beds,
                Family::Hydro => Goods::Hydro,
                Family::Shades => Goods::Shades,
                Family::Glass => Goods::Glass,
            },
        }
    }

    pub fn all(self) -> impl Iterator<Item = Item> {
        Item::known().filter(move |i| Goods::of(*i) == self)
    }
}

/// What the things in the shop can be put in order by.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum By {
    /// What sort of plant it is.
    Kind,
    Name,
    Price,
    Have,
    /// How long it takes to grow.
    Days,
    /// How much light it likes.
    Light,
    /// How large a pot is.
    Size,
    /// Whether a pot stands, or hangs on a wall or from a ceiling.
    Place,
}

impl By {
    pub const ALL: [By; 8] = [By::Kind, By::Name, By::Price, By::Have, By::Days, By::Light, By::Size, By::Place];

    /// Some orders only make sense for seeds, and some for pots. (Nothing stands for things of every sort.)
    pub fn suits(self, goods: Option<Goods>) -> bool {
        match self {
            By::Kind | By::Days | By::Light => goods.is_none_or(|g| g == Goods::Seeds),
            // (Where something hangs is for pots alone. Size as well: there is no more room in the row of the rest.)
            By::Size | By::Place => goods == Some(Goods::Pots),
            By::Name | By::Price | By::Have => true,
        }
    }
}

/// The order they are in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sort {
    /// Seeds by what sort of plant they are, this sort first, and everything else as it is made.
    Kind(Chapter),
    Name,
    Cheapest,
    Dearest,
    Most,
    Fewest,
    Fastest,
    Slowest,
    Shadiest,
    Sunniest,
    Smallest,
    Largest,
    /// On a wall, from a ceiling or on the ground: whichever comes first.
    WallFirst,
    CeilingFirst,
    FloorFirst,
}

impl Default for Sort {
    fn default() -> Self {
        Sort::Kind(Chapter::ALL[0])
    }
}

impl Sort {
    /// All but those by what sort of plant it is.
    pub const OTHERS: [Sort; 14] = [Sort::Name, Sort::Cheapest, Sort::Dearest, Sort::Most, Sort::Fewest, Sort::Fastest, Sort::Slowest, Sort::Shadiest, Sort::Sunniest,
        Sort::Smallest, Sort::Largest, Sort::WallFirst, Sort::CeilingFirst, Sort::FloorFirst];

    pub fn by(self) -> By {
        match self {
            Sort::Kind(_) => By::Kind,
            Sort::Fastest | Sort::Slowest => By::Days,
            Sort::Shadiest | Sort::Sunniest => By::Light,
            Sort::Smallest | Sort::Largest => By::Size,
            Sort::WallFirst | Sort::CeilingFirst | Sort::FloorFirst => By::Place,
            Sort::Name => By::Name,
            Sort::Cheapest | Sort::Dearest => By::Price,
            Sort::Most | Sort::Fewest => By::Have,
        }
    }

    /// What a button says: the one that is in use, also which way round.
    pub fn says(self, by: By) -> &'static str {
        match (by, self) {
            (By::Kind, Sort::Kind(first)) => first.first(),
            (By::Kind, _) => "TYPE",
            (By::Days, Sort::Fastest) => "FASTEST",
            (By::Days, Sort::Slowest) => "SLOWEST",
            (By::Days, _) => "DAYS",
            (By::Light, Sort::Shadiest) => "SHADE FIRST",
            (By::Light, Sort::Sunniest) => "SUN FIRST",
            (By::Light, _) => "LIGHT",
            (By::Size, Sort::Smallest) => "SMALLEST",
            (By::Size, Sort::Largest) => "LARGEST",
            (By::Size, _) => "SIZE",
            (By::Place, Sort::WallFirst) => "WALL FIRST",
            (By::Place, Sort::CeilingFirst) => "CEILING FIRST",
            (By::Place, Sort::FloorFirst) => "FLOOR FIRST",
            (By::Place, _) => "HANGS",
            (By::Name, _) => "A TO Z",
            (By::Price, Sort::Cheapest) => "CHEAPEST",
            (By::Price, Sort::Dearest) => "DEAREST",
            (By::Price, _) => "PRICE",
            (By::Have, Sort::Most) => "MOST",
            (By::Have, Sort::Fewest) => "FEWEST",
            (By::Have, _) => "ON HAND",
        }
    }

    /// After a button was pressed. The one that is in use turns the order round, or puts the next sort of plant first.
    pub fn pressed(self, by: By) -> Self {
        match (by, self) {
            (By::Kind, Sort::Kind(first)) => Sort::Kind(Chapter::ALL[(first as usize + 1) % Chapter::ALL.len()]),
            (By::Kind, _) => Sort::default(),
            (By::Days, Sort::Fastest) => Sort::Slowest,
            (By::Days, _) => Sort::Fastest,
            (By::Light, Sort::Shadiest) => Sort::Sunniest,
            (By::Light, _) => Sort::Shadiest,
            (By::Size, Sort::Smallest) => Sort::Largest,
            (By::Size, _) => Sort::Smallest,
            (By::Place, Sort::WallFirst) => Sort::CeilingFirst,
            (By::Place, Sort::CeilingFirst) => Sort::FloorFirst,
            (By::Place, _) => Sort::WallFirst,
            (By::Name, _) => Sort::Name,
            (By::Price, Sort::Cheapest) => Sort::Dearest,
            (By::Price, _) => Sort::Cheapest,
            (By::Have, Sort::Most) => Sort::Fewest,
            (By::Have, _) => Sort::Most,
        }
    }

    /// The next of them all that makes sense, for a key.
    pub fn next(self, goods: Option<Goods>) -> Self {
        let all: Vec<Self> = Chapter::ALL.map(Sort::Kind).into_iter().chain(Self::OTHERS).collect();
        let now = all.iter().position(|s| *s == self).unwrap_or(0);
        (1..=all.len()).map(|n| all[(now + n) % all.len()]).find(|s| s.by().suits(goods)).unwrap_or(self)
    }

    pub fn order(self, items: &mut [Item], p: &Play) {
        // What is alike stays in the order of the names.
        items.sort_by_cached_key(|i| {
            let seed = if let Item::Seeds(s) = i { Some(*s) } else { None };
            let tenths = |s: Species| (s.def().days * 10.0) as i64;
            let pot = if let Item::Pot(k) = i { Some(*k) } else { None };
            if !self.by().suits(Some(Goods::of(*i))) {
                return (i64::MAX, String::new());
            }
            let size = pot.map_or(0, |k| (k.litres() * 100.0) as i64);
            /// Places in the order that the button goes through them.
            const WALL: i64 = 0;
            const CEILING: i64 = 1;
            const FLOOR: i64 = 2;
            let place = pot.map_or(0, |k| if k.on_wall() { WALL } else if k.hangs() { CEILING } else { FLOOR });
            let from = |first: i64| (place - first).rem_euclid(FLOOR + 1);
            let first = match self {
                Sort::Kind(first) => seed.map_or(0, |s| (s.entry().chapter as i64 - first as i64).rem_euclid(Chapter::ALL.len() as i64)),
                Sort::Fastest => seed.map_or(0, tenths),
                Sort::Slowest => -seed.map_or(0, tenths),
                Sort::Shadiest => seed.map_or(0, |s| s.sunny() as i64),
                Sort::Sunniest => -seed.map_or(0, |s| s.sunny() as i64),
                Sort::Name => 0,
                Sort::Smallest => size,
                Sort::Largest => -size,
                Sort::WallFirst => from(WALL),
                Sort::CeilingFirst => from(CEILING),
                Sort::FloorFirst => from(FLOOR),
                Sort::Cheapest => i.price() as i64,
                Sort::Dearest => -(i.price() as i64),
                Sort::Most => -(p.stock.count(*i) as i64),
                Sort::Fewest => p.stock.count(*i) as i64,
            };
            (first, i.name())
        });
    }
}

impl Book {
    pub fn tabs(self) -> &'static [Tab] {
        match self {
            Book::Computer => &[
                Tab::Sell, Tab::Orders, Tab::Shop(Goods::Seeds), Tab::Shop(Goods::Pots), Tab::Shop(Goods::Soils), Tab::Shop(Goods::Foods), Tab::Shop(Goods::Cures), Tab::Shop(Goods::Cans), Tab::Shop(Goods::Shelves), Tab::Shop(Goods::Hooks), Tab::Shop(Goods::Lights), Tab::Shop(Goods::Beds), Tab::Shop(Goods::Hydro), Tab::Shop(Goods::Shades), Tab::Shop(Goods::Glass), Tab::Homes, Tab::Cart,
            ],
            Book::Storage => &[
                Tab::Have(Goods::Seeds), Tab::Have(Goods::Pots), Tab::Have(Goods::Soils), Tab::Have(Goods::Foods), Tab::Have(Goods::Cures), Tab::Have(Goods::Cans), Tab::Have(Goods::Shelves), Tab::Have(Goods::Hooks), Tab::Have(Goods::Lights), Tab::Have(Goods::Beds), Tab::Have(Goods::Hydro), Tab::Have(Goods::Shades), Tab::Have(Goods::Glass), Tab::Harvest, Tab::Parcels,
            ],
            Book::Guide => &[
                Tab::Plants(Chapter::Trees), Tab::Plants(Chapter::Shrubs), Tab::Plants(Chapter::Herbs), Tab::Plants(Chapter::Climbers), Tab::Plants(Chapter::Grasses), Tab::Plants(Chapter::Succulents), Tab::Plants(Chapter::Bulbs), Tab::Plants(Chapter::Vegetables), Tab::Plants(Chapter::Flowers), Tab::Plants(Chapter::Ferns), Tab::Plants(Chapter::Exotic), Tab::Ails,
            ],
            Book::Notices => &[Tab::News(Topic::All), Tab::News(Topic::Plants), Tab::News(Topic::Money), Tab::News(Topic::House)],
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Book::Computer => "GREEN MARKET",
            Book::Storage => "STORAGE ROOM",
            Book::Guide => "PLANT ENCYCLOPEDIA",
            Book::Notices => "NOTIFICATIONS",
        }
    }
}

impl Tab {
    pub fn name(self, p: &Play, cart: &List) -> String {
        match self {
            // How many of them are new.
            Tab::News(topic) if let Some(new) = topic.unread(&p.notices) => format!("{} ({new})", topic.name()),
            Tab::News(topic) => topic.name().into(),
            Tab::Sell => "SELL".into(),
            // How many of them can be sent off.
            Tab::Orders => match p.desk.orders.iter().filter(|o| o.taken && p.ready_for(o) >= o.many as u32).count() {
                0 => "ORDERS".into(),
                n => format!("ORDERS {n}"),
            },
            Tab::Homes => "HOUSES".into(),
            Tab::Shop(goods) | Tab::Have(goods) => goods.in_short().into(),
            Tab::Cart => match cart.iter().map(|x| x.1 as u32).sum::<u32>() {
                0 => "CART".into(),
                n => format!("CART {n}"),
            },
            Tab::Harvest => "HARVEST".into(),
            Tab::Parcels => "ON THE WAY".into(),
            Tab::Plants(chapter) => chapter.name().into(),
            Tab::Ails => "AILMENTS".into(),
        }
    }
}

/// A line that can be chosen.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Line {
    /// The plant in a pot, by the pot's number.
    Plant(u32),
    Harvest(Species),
    SellAll,
    /// What people think of the shop.
    Fame,
    /// What somebody ordered, by its number.
    Order(u32),
    Item(Item),
    Parcel(u32),
    Species(Species),
    Ail(Ail),
    Home(Site),
    /// Automatic watering for a house.
    Sprinklers(Site),
    /// A notification, by its place in the list.
    Notice(usize),
    /// There is nothing here, and what to do about it.
    Empty(&'static str),
}

/// What is shown of what is chosen.
pub struct Card {
    pub title: String,
    pub under: String,
    pub text: String,
    /// What a press does.
    pub does: String,
}

/// An open book.
#[derive(Clone, PartialEq, Debug)]
pub struct Reading {
    pub book: Book,
    pub tab: usize,
    pub row: usize,
    /// The first line that is shown.
    pub top: usize,
    /// The order of the shop.
    pub sort: Sort,
    /// While anything is looked for, all that fits is shown, from every part.
    pub search: Search,
    /// What came of the last press.
    pub said: String,
    /// The button that sells everything, or clears the list, was pressed once, and says what it will do.
    pub sure: bool,
    /// Seconds that the chosen notification was looked at, and how many had come by then.
    pub(crate) looked: f32,
    pub(crate) came: u32,
}

const AUTOMATIC: &str = "SPRINKLERS";

/// Automatic watering, for each house that is theirs.
fn sprinklers(p: &Play) -> impl Iterator<Item = Line> {
    Site::ALL.into_iter().filter(|s| p.owns(*s)).map(Line::Sprinklers)
}

/// As much of a text as goes in one line beside the time. (The rest is beside the list.)
fn cut(text: &str) -> String {
    const LETTERS: usize = 41;
    if text.chars().count() <= LETTERS { text.into() } else { format!("{}..", text.chars().take(LETTERS - 2).collect::<String>().trim_end()) }
}

/// A time of a day, in words.
fn when(time: f32, clock: Clock) -> String {
    format!("DAY {} {}", time.floor(), clock.at(time.fract() * 24.0))
}

/// The same as short as it can be told: the hour if it was today, and else the day.
fn when_in_short(time: f32, now: f32, clock: Clock) -> String {
    if time.floor() == now.floor() { clock.at(time.fract() * 24.0) } else { format!("DAY {}", time.floor()) }
}

/// Lines that fit under one another.
pub const SHOWN: usize = 12;

/// Changes how many of a thing are wanted.
fn want(cart: &mut List, p: &Play, item: Item, by: i32) {
    let most = if has_one(p, item) { 0 } else if item.once() { 1 } else { MOST_ORDERED as i32 };
    let i = cart.iter().position(|x| x.0 == item).unwrap_or_else(|| {
        cart.push((item, 0));
        cart.len() - 1
    });
    cart[i].1 = (cart[i].1 as i32 + by).clamp(0, most) as u8;
    cart.retain(|x| x.1 > 0);
}

/// Whether it is something of which one is enough, and that is there or on its way.
fn has_one(p: &Play, item: Item) -> bool {
    item.once() && (p.stock.count(item) > 0 || p.parcels.iter().any(|x| x.open.is_none() && x.holds.iter().any(|h| h.0 == item)))
}

fn wanted(cart: &List, item: Item) -> u8 {
    cart.iter().find(|x| x.0 == item).map_or(0, |x| x.1)
}

/// What something is called in a list: on the page of the beds nobody has to be told that each is one, nor on that of the seeds.
fn short(item: Item, page: Option<Goods>) -> String {
    let name = item.name();
    match page {
        Some(Goods::Beds) => name.replace(" BED,", ",").trim_end_matches(" HIGH").into(),
        Some(Goods::Seeds) => name.trim_end_matches(" SEEDS").into(),
        _ => name,
    }
}

impl Reading {
    pub fn open(book: Book) -> Self {
        Self { book, tab: 0, row: 0, top: 0, sort: Sort::Name, search: Search::default(), said: String::new(), sure: false, looked: 0.0, came: 0 }
    }

    /// The encyclopedia, at a plant.
    pub fn about(species: Species) -> Self {
        let mut r = Self::open(Book::Guide);
        let chapter = species.entry().chapter;
        r.tab = Chapter::ALL.iter().position(|c| *c == chapter).unwrap_or(0);
        r.choose(chapter.plants().iter().position(|s| *s == species).unwrap_or(0));
        r
    }

    pub fn now(&self) -> Tab {
        self.book.tabs()[self.tab.min(self.book.tabs().len() - 1)]
    }

    pub fn lines(&self, p: &Play, cart: &List) -> Vec<Line> {
        let or = |lines: Vec<Line>, else_: &'static str| if lines.is_empty() { vec![Line::Empty(else_)] } else { lines };
        if self.search.on() {
            let stock = || Item::all().filter(|i| i.fits(&self.search));
            let known = |s: &Species| self.search.fits(&[s.def().name, s.entry().latin, s.entry().chapter.whole_name()]);
            let found = match self.book {
                // (Only what is for sale: nothing is sold by mistake here.)
                Book::Computer => {
                    let mut items: Vec<Item> = stock().collect();
                    self.sort.order(&mut items, p);
                    let homes = Site::LADDER.into_iter().filter(|s| self.search.fits(&[s.name(), "HOUSES"])).map(Line::Home);
                    let sprinklers = sprinklers(p).filter(|_| self.search.fits(&[AUTOMATIC, "SPRINKLERS"]));
                    sprinklers.chain(items.into_iter().map(Line::Item)).chain(homes).collect()
                }
                Book::Storage => {
                    let picked = Species::ALL.into_iter().zip(p.stock.goods).filter(|(s, n)| *n > 0 && self.search.fits(&[s.def().harvest.map_or("", |h| h.0), s.def().name, "HARVEST"]));
                    stock().filter(|i| p.stock.count(*i) > 0).map(Line::Item).chain(picked.map(|x| Line::Harvest(x.0))).collect()
                }
                Book::Guide => {
                    let ails = Ail::ALL.into_iter().filter(|a| self.search.fits(&[a.def().name, if a.def().bug { "BUGS" } else { "DISEASES" }]));
                    Species::ALL.into_iter().filter(known).map(Line::Species).chain(ails.map(Line::Ail)).collect()
                }
                Book::Notices => p.notices.list.iter().enumerate().filter(|(_, n)| self.search.fits(&[&n.text, n.kind.name()])).map(|(i, _)| Line::Notice(i)).collect(),
            };
            return or(found, "NOTHING FOUND");
        }
        match self.now() {
            Tab::Sell => {
                let grown = p.pots.iter().filter(|x| Play::worth(x).is_some()).map(|x| Line::Plant(x.id));
                let picked = Species::ALL.into_iter().zip(p.stock.goods).filter(|x| x.1 > 0).map(|x| Line::Harvest(x.0));
                let mut lines: Vec<Line> = picked.chain(grown).collect();
                if lines.iter().filter(|l| matches!(l, Line::Harvest(_))).count() > 1 {
                    lines.push(Line::SellAll);
                }
                or(lines, "NOTHING IS READY TO SELL YET")
            }
            Tab::Orders if !p.takes_orders() => vec![Line::Empty(if p.creative() { "NOBODY ORDERS IN CREATIVE" } else { "NOBODY ORDERS HERE" })],
            Tab::Orders => {
                // (Those that one has taken come first, the most urgent on top.)
                let mut all: Vec<_> = p.desk.orders.iter().collect();
                all.sort_by(|a, b| b.taken.cmp(&a.taken).then(a.until.total_cmp(&b.until)));
                let lines = all.into_iter().map(|o| Line::Order(o.id));
                let none = p.desk.orders.is_empty().then_some(Line::Empty("NO ORDERS JUST NOW"));
                [Line::Fame].into_iter().chain(lines).chain(none).collect()
            }
            Tab::Shop(goods) => {
                let mut items: Vec<Item> = goods.all().collect();
                self.sort.order(&mut items, p);
                let first = sprinklers(p).filter(|_| goods == Goods::Cans);
                first.chain(items.into_iter().map(Line::Item)).collect()
            }
            Tab::Cart => {
                or(cart.iter().map(|x| Line::Item(x.0)).collect(), "THE CART IS EMPTY")
            }
            Tab::Have(goods) => or(goods.all().filter(|i| p.stock.count(*i) > 0).map(Line::Item).collect(), "NONE LEFT"),
            Tab::Harvest => or(Species::ALL.into_iter().zip(p.stock.goods).filter(|x| x.1 > 0).map(|x| Line::Harvest(x.0)).collect(), "NOTHING PICKED YET"),
            Tab::Parcels => or(p.parcels.iter().filter(|x| x.open.is_none()).map(|x| Line::Parcel(x.id)).collect(), "NO PARCELS ON THE WAY"),
            Tab::Plants(chapter) => chapter.plants().into_iter().map(Line::Species).collect(),
            Tab::Homes => Site::LADDER.into_iter().map(Line::Home).collect(),
            Tab::Ails => Ail::ALL.into_iter().map(Line::Ail).collect(),
            Tab::News(topic) => or(p.notices.list.iter().enumerate().filter(|(_, n)| topic.has(n.kind)).map(|(i, _)| Line::Notice(i)).collect(), "NOTHING HAS HAPPENED YET"),
        }
    }

    pub fn chosen(&self, p: &Play, cart: &List) -> Line {
        let lines = self.lines(p, cart);
        lines[self.row.min(lines.len() - 1)]
    }

    /// What stands in a line, on the left and on the right.
    pub fn says(&self, line: Line, p: &Play, cart: &List) -> (String, String) {
        match line {
            Line::Plant(id) => p.pot(id).map_or_else(Default::default, |pot| {
                let name = pot.plant.as_ref().map_or("", |x| x.species.def().name);
                let place = crate::house::called(pot.at);
                (format!("{name}, {place}"), format!("${}", Play::worth(pot).unwrap_or(0)))
            }),
            Line::Harvest(s) => {
                let n = p.stock.goods[Species::ALL.iter().position(|x| *x == s).unwrap_or(0)] as u32;
                let what = s.def().harvest.map_or("", |h| h.0);
                (format!("{n} X {what}"), if self.book == Book::Computer { format!("${}", n * s.def().harvest_sells) } else { String::new() })
            }
            Line::SellAll => ("SELL ALL HARVESTS".into(), format!("${}", Species::ALL.iter().zip(p.stock.goods).map(|(s, n)| s.def().harvest_sells * n as u32).sum::<u32>())),
            Line::Fame => ("REPUTATION".into(), p.desk.called().into()),
            Line::Order(id) => p.desk.order(id).map_or_else(Default::default, |o| {
                let state = if !o.taken { "NEW".into() } else { match p.ready_for(o) { n if n >= o.many as u32 => "READY".into(), n => format!("{n} OF {}", o.many) } };
                (o.what(), format!("{state}  {:>4}", format!("${}", o.pays)))
            }),
            // How many there are already, and what one costs; in the cart, what all of them do.
            Line::Item(item) if self.book == Book::Computer && has_one(p, item) => (item.name(), if p.stock.count(item) > 0 { "YOURS" } else { "ON ITS WAY" }.into()),
            Line::Item(item) if self.book == Book::Computer && item.once() => (item.name(), format!("${}", item.price())),
            Line::Item(item) if self.book == Book::Computer => {
                let dollars = item.price() * if self.now() == Tab::Cart && !self.search.on() { wanted(cart, item) as u32 } else { 1 };
                // (What there is none of says nothing: a column of zeros is only in the way.)
                let have = if p.stock.count(item) > 0 { format!("HAVE {}", p.stock.amount(item, p.units)) } else { String::new() };
                (short(item, self.goods()), format!("{have}  {:>4}", format!("${dollars}")))
            }
            // (On a page of nothing but seeds that need not be said of each.)
            Line::Item(Item::Seeds(s)) if self.goods() == Some(Goods::Seeds) => (s.def().name.into(), p.stock.amount(Item::Seeds(s), p.units)),
            Line::Item(item) => (item.name(), p.stock.amount(item, p.units)),
            Line::Parcel(id) => p.parcels.iter().find(|x| x.id == id).map_or_else(Default::default, |x| {
                let many: u32 = x.holds.iter().map(|h| h.1 as u32).sum();
                (format!("PARCEL, {many} THING{}", if many == 1 { "" } else { "S" }), if x.slot.is_some() { "AT THE DOOR".into() } else { due(x.due - p.time) })
            }),
            Line::Species(s) => (s.def().name.into(), String::new()),
            Line::Ail(a) => (a.def().name.into(), if a.def().bug { "BUG" } else { "DISEASE" }.into()),
            Line::Home(site) => (site.name().into(), if site == p.site() { "YOU ARE HERE".into() } else if p.owns(site) { String::new() } else { format!("${}", site.price()) }),
            Line::Sprinklers(site) => (format!("{AUTOMATIC}: {}", site.name()), match p.sprinklers(site) {
                Sprinklers::Missing => format!("${}", Sprinklers::PRICE),
                Sprinklers::Off => "OFF".into(),
                Sprinklers::On => "ON".into(),
            }),
            Line::Notice(i) => p.notices.list.get(i).map_or_else(Default::default, |n| (cut(&n.text), when_in_short(n.time, p.time, p.clock))),
            Line::Empty(why) => (why.into(), String::new()),
        }
    }

    /// Everything about what is chosen.
    pub fn card(&self, p: &Play, cart: &List) -> Card {
        let line = self.chosen(p, cart);
        let shop = self.book == Book::Computer;
        // In the cart, the button is always for the order, whatever is chosen there.
        if self.in_cart() {
            let (all, money) = (cost(cart), p.stock.money);
            let text = if cart.is_empty() {
                "CHOOSE SEEDS, POTS OR SHELVES IN THE OTHER TABS.".into()
            } else if all > money {
                format!("THAT IS ${} MORE THAN THERE IS. SELL SOMETHING FIRST, OR TAKE SOMETHING OUT.", all - money)
            } else {
                format!("A PARCEL COMES TO THE FRONT DOOR IN HALF AN HOUR. ${} WILL BE LEFT.", money - all)
            };
            return Card { title: "YOUR ORDER".into(), under: format!("${all} IN ALL"), text, does: "PLACE THE ORDER".into() };
        }
        let card = |title: &str, under: String, text: String, does: &str| Card { title: title.into(), under, text, does: does.into() };
        match line {
            Line::Plant(id) => match p.pot(id).and_then(|pot| Some((pot, pot.plant.as_ref()?))) {
                Some((pot, plant)) => {
                    let d = plant.species.def();
                    let again = if d.harvest.is_some() { "IT COULD ALSO BE HARVESTED, AND GROW BACK." } else { "" };
                    card(d.name, format!("FULLY GROWN, HEALTH {:.0}%", plant.health * 100.0), format!("SOMEBODY PAYS ${} FOR IT. THE POT AND ITS SOIL STAY WHERE THEY ARE. {again}", Play::worth(pot).unwrap_or(0)), "SELL THIS PLANT")
                }
                None => card("", String::new(), String::new(), ""),
            },
            Line::Harvest(s) => card(s.def().harvest.map_or("", |h| h.0), format!("${} EACH", s.def().harvest_sells), format!("PICKED FROM {}.", s.def().name), if shop { "SELL THESE" } else { "" }),
            Line::Fame => {
                let more = match p.desk.ahead() {
                    Some((name, points)) => format!("{points} MORE POINT{} UNTIL IT IS {name}.", if points == 1 { "" } else { "S" }),
                    None => "NO SHOP HAS A BETTER NAME.".into(),
                };
                let text = format!("{more}\n\nPEOPLE ORDER WHAT THEY WANT GROWN. TAKE AN ORDER, GROW IT, AND SEND IT FROM HERE. THE HARDER A PLANT IS, THE MORE IT PAYS AND THE MORE POINTS IT BRINGS.\n\nTHE BETTER YOUR REPUTATION, THE HARDER THE PLANTS PEOPLE TRUST YOU WITH. WHOEVER WAITS IN VAIN COSTS YOU POINTS.\n\nORDERS SENT: {}", p.desk.sent);
                card(&format!("YOUR SHOP IS {}", p.desk.called()), format!("LEVEL {} OF {LEVELS}", p.desk.level()), text, "")
            }
            Line::Order(id) => match p.desk.order(id) {
                Some(o) => {
                    let (hard, ready) = (hard(o.species), p.ready_for(o));
                    let d = o.species.def();
                    let left = o.until - p.time;
                    let asks = match o.wants {
                        Wants::Plants => "FULLY GROWN, HEALTHY PLANTS. YOU KEEP THE POTS.",
                        Wants::Harvest => "FRESHLY PICKED, OUT OF STORAGE.",
                    };
                    let (time, does) = if !o.taken { (format!("YOU HAVE {} DAYS FROM WHEN YOU TAKE IT. THE OFFER ENDS IN {}.", o.days(), span(left)), "TAKE THE ORDER") } else { (format!("IT HAS TO BE SENT WITHIN {}.", span(left)), if ready >= o.many as u32 { "SEND IT" } else { "" }) };
                    let places = p.places_for(o);
                    let from = if o.taken && !places.is_empty() { format!("\nFROM: {}", places.join(", ")) } else { String::new() };
                    card(&o.what(), format!("FOR {}.  PAYS ${}", o.from(), o.pays), format!("{asks}\n\n{time}\n\nREADY: {ready} OF {}{from}\nDIFFICULTY: {hard} OF {LEVELS}\nREPUTATION: +{hard}\nGROWN IN: ABOUT {} DAYS{}", o.many, d.days, if o.species.is_tree() { ", OUT IN THE YARD" } else { "" }), does)
                }
                None => card("THIS ORDER IS GONE", String::new(), String::new(), ""),
            },
            Line::SellAll => card("EVERYTHING PICKED", String::new(), "ALL HARVESTS AT ONCE. PLANTS IN THEIR POTS ARE SOLD ONE BY ONE.".into(), "SELL ALL HARVESTS"),
            Line::Item(item) => {
                let (under, text) = describe(item, p.units, p.clock);
                let have = p.stock.amount(item, p.units);
                let under = if shop && item.once() {
                    if has_one(p, item) { "YOURS FOR GOOD".into() } else { format!("${}.  BOUGHT ONCE, YOURS FOR GOOD", item.price()) }
                } else if shop && item.uses() > 1 {
                    format!("${} FOR {} {}.  YOU HAVE {have}", item.price(), item.uses(), if matches!(item, Item::Seeds(_)) { "SEEDS" } else { "USES" })
                } else if shop { format!("${} EACH.  YOU HAVE {have}", item.price()) } else { format!("IN STORAGE: {have}.  {under}") };
                if !shop {
                    return card(&item.name(), under, text, "TAKE IT IN HAND");
                }
                // (It always says what the button is about to order.)
                let (all, many) = (cost(cart), cart.iter().map(|x| x.1 as u32).sum::<u32>());
                let sum = match many {
                    0 if p.stock.count(item) > 0 && item.once() => "YOU HAVE IT. IT NEVER WEARS OUT.".into(),
                    0 if has_one(p, item) => "IT IS ON ITS WAY TO THE FRONT DOOR.".into(),
                    0 => "NOTHING IS IN THE CART YET. PRESS + TO PUT THIS IN.".into(),
                    _ if all > p.stock.money => format!("IN THE CART: ${all}. THAT IS ${} MORE THAN THERE IS.", all - p.stock.money),
                    1 => format!("IN THE CART: 1 THING FOR ${all}."),
                    _ => format!("IN THE CART: {many} THINGS FOR ${all}."),
                };
                card(&item.name(), under, format!("{text}\n\n{sum}"), "PLACE THE ORDER")
            }
            Line::Parcel(id) => match p.parcels.iter().find(|x| x.id == id) {
                Some(x) => {
                    let holds: Vec<String> = x.holds.iter().map(|(item, n)| format!("{n} X {}", item.name())).collect();
                    let where_ = if x.slot.is_some() { "IT WAITS AT THE FRONT DOOR. OPEN IT THERE.".into() } else { due(x.due - p.time) };
                    card("PARCEL", where_, holds.join("\n"), "")
                }
                None => card("PARCEL", String::new(), String::new(), ""),
            },
            Line::Species(s) => {
                let (d, e) = (s.def(), s.entry());
                let harvest = d.harvest.map_or("NOTHING TO PICK, BUT IT SELLS".to_string(), |h| format!("{}, ${} EACH TIME", h.0, d.harvest_sells));
                let water = match d.drinks {
                    x if x < 0.5 => "VERY LITTLE",
                    x if x < 1.15 => "SOME",
                    _ => "A LOT",
                };
                let light = if d.light.1 < 0.95 { format!("{} AND UP, NOT FULL SUN", bright(d.light.0)) } else { format!("{} AND UP", bright(d.light.0)) };
                card(d.name, format!("{}.  FROM {}", e.latin, e.home), format!("{}\n\nTYPE: {}\nLIGHT: {light}\nWATER: {water}\nGROWN IN: ABOUT {} DAYS\nHARVEST: {harvest}\nMORE OF THEM: {}\nSEEDS ${}, GROWN PLANT ${}\n\n{}", e.about, e.chapter.whole_name(), d.days, s.how_to_propagate(), d.seed_price, d.sells, if s.is_tree() { format!("{} IN A POT IT STAYS A SAPLING: PLANT IT OUTSIDE.", e.tip) } else if s.likes_water() { format!("{} GROWS IN WATER SYSTEMS TOO.", e.tip) } else { e.tip.into() }), "")
            }
            Line::Ail(a) => {
                let d = a.def();
                let cures: Vec<&str> = a.cures().map(|c| c.def().name).collect();
                card(d.name, if d.bug { "A BUG" } else { "A DISEASE" }.into(), format!("{}\n\nWHY: {}\n\nREMEDIES: {}\n\nFOR FREE: {}\n\n{}", d.looks, d.from, cures.join(", "), a.for_free(), if d.spreads > 0.0 { "KEEP IT AWAY FROM OTHER PLANTS: IT SPREADS." } else { "IT DOES NOT SPREAD." }), "")
            }
            Line::Home(site) => {
                let (price, money) = (site.price(), p.stock.money);
                let (under, more, does) = if site == p.site() {
                    ("YOU ARE HERE".into(), String::new(), "")
                } else if p.owns(site) {
                    (String::new(), "\n\nWHAT GROWS HERE GOES ON GROWING WHILE YOU ARE THERE. STORAGE AND PARCELS ARE THE SAME IN ALL OF THEM.".into(), "GO THERE")
                } else if let Some(first) = p.bought.next().filter(|first| *first != site) {
                    (format!("${price}"), format!("\n\nIT CAN BE BOUGHT ONCE THE {} IS YOURS.", first.name()), "")
                } else if price > money {
                    (format!("${price}"), format!("\n\nTHAT IS ${} MORE THAN THERE IS. SELL WHAT YOU GROW TO SAVE FOR IT.", price - money), "")
                } else {
                    (format!("${price}"), format!("\n\nYOU KEEP WHAT YOU HAVE, AND CAN GO FROM ONE TO THE OTHER ON THE COMPUTER. ${} WILL BE LEFT.", money - price), "BUY THIS HOUSE")
                };
                card(site.name(), under, format!("{}{more}", site.about()), does)
            }
            Line::Sprinklers(site) => {
                let (price, money) = (Sprinklers::PRICE, p.stock.money);
                let what = format!("SPRINKLERS FOR THE BEDS AND A DRIPPER FOR EVERY POT OF THE {}, INDOORS AND OUT. THEY WATER AT 6 EVERY MORNING, AND GIVE LITTLE TO PLANTS THAT LIKE IT DRY.", site.name());
                let costs = format!("WATER COSTS $1 FOR {}, FROM A CAN AND A HOSE AS WELL. {} SINCE THE LAST BILL.", p.units.water(LITRES_A_DOLLAR), p.units.water(p.water.meter));
                let (under, more, does) = match p.sprinklers(site) {
                    Sprinklers::Missing if price > money => (format!("${price}"), format!("THAT IS ${} MORE THAN THERE IS.", price - money), ""),
                    Sprinklers::Missing => (format!("${price}, ONCE"), costs, "BUY IT"),
                    Sprinklers::Off => ("YOURS. IT IS OFF".into(), costs, "TURN IT ON"),
                    Sprinklers::On => ("YOURS. IT IS ON".into(), costs, "TURN IT OFF"),
                };
                card(AUTOMATIC, under, format!("{what}\n\n{more}"), does)
            }
            Line::Notice(i) => p.notices.list.get(i).map_or_else(|| card("", String::new(), String::new(), ""), |n| card(n.kind.name(), when(n.time, p.clock), n.text.clone(), if n.about.is_some() { "SHOW ME WHERE" } else { "" })),
            Line::Empty(why) => {
                let what = match self.now() {
                    _ if self.search.on() => "TRY FEWER LETTERS, OR A SORT OF THING: HERBS, POTS, LIGHTS.",
                    Tab::News(_) => "WHAT HAPPENS IN THE HOUSE IS LISTED HERE: THIRSTY, SICK AND GROWN PLANTS, BILLS, PARCELS AND FRIENDS.",
                    Tab::Sell => "PLANTS CAN BE SOLD ONCE THEY ARE FULLY GROWN, AND SO CAN WHATEVER IS HARVESTED.",
                    Tab::Harvest => "WHAT IS PICKED FROM GROWN PLANTS IS KEPT HERE UNTIL IT IS SOLD.",
                    Tab::Orders if !p.takes_orders() => "HERE YOU GROW WHAT YOU LIKE.",
                    Tab::Orders => "PEOPLE WRITE EVERY DAY OR SO. YOU ARE TOLD WHEN SOMEBODY DOES.",
                    _ => "ORDER SOME ON THE COMPUTER. PARCELS COME TO THE FRONT DOOR.",
                };
                card(why, String::new(), what.into(), "")
            }
        }
    }

    /// What all that can be sold would bring, and how many plants go with it. Nothing on any other page.
    pub fn sells_all(&self, p: &Play) -> Option<(u32, usize)> {
        if self.book != Book::Computer || self.search.on() || self.now() != Tab::Sell {
            return None;
        }
        let grown: Vec<u32> = p.pots.iter().filter_map(Play::worth).collect();
        let picked: u32 = Species::ALL.iter().zip(p.stock.goods).map(|(s, n)| s.def().harvest_sells * n as u32).sum();
        let all = grown.iter().sum::<u32>() + picked;
        (all > 0).then_some((all, grown.len()))
    }

    /// The button that sells everything. It has to be pressed twice if plants go with it.
    pub fn sell_all(&mut self, p: &mut Play) {
        let Some((dollars, plants)) = self.sells_all(p) else { return };
        if plants > 0 && !self.sure {
            self.said = format!("THAT SELLS {plants} GROWN {} TOO. PRESS IT AGAIN IF YOU ARE SURE", if plants == 1 { "PLANT" } else { "PLANTS" });
            self.sure = true;
            p.heard.push(crate::play::Heard::Choose);
            return;
        }
        let quiet = p.heard.len();
        let grown: Vec<u32> = p.pots.iter().filter(|x| Play::worth(x).is_some()).map(|x| x.id).collect();
        for id in grown {
            p.trade(Act::Sell { id });
        }
        for (s, n) in Species::ALL.into_iter().zip(p.stock.goods) {
            if n > 0 {
                p.trade(Act::SellGoods(s));
            }
        }
        // (One till rings for all of it.)
        p.heard.truncate(quiet + 1);
        (self.row, self.top, self.sure) = (0, 0, false);
        self.said = format!("ALL SOLD FOR ${dollars}");
    }

    /// What is chosen, as a thing to be looked at.
    pub fn shows(&self, p: &Play, cart: &List) -> Option<Item> {
        match self.chosen(p, cart) {
            Line::Item(item) => Some(item),
            Line::Harvest(s) | Line::Species(s) => Some(Item::Seeds(s)),
            Line::Ail(a) => a.cures().next().map(Item::Cure),
            Line::Plant(id) => p.pot(id)?.plant.as_ref().map(|x| Item::Seeds(x.species)),
            Line::Order(id) => Some(Item::Seeds(p.desk.order(id)?.species)),
            Line::Sprinklers(_) => Some(Item::Can(CanKind::Hose)),
            Line::Notice(i) => Some(match p.notices.list.get(i)?.kind {
                Kind::Thirst => Item::Can(CanKind::Classic),
                Kind::Sick => Item::Cure(Cure::Soap),
                // (The plant that it is about, if it can be made out.)
                _ => Item::Seeds(Species::ALL.into_iter().filter(|s| p.notices.list[i].text.contains(s.def().name)).max_by_key(|s| s.def().name.len())?),
            }),
            _ => None,
        }
    }

    /// The house that is chosen, to be looked at.
    pub fn shows_home(&self, p: &Play, cart: &List) -> Option<Site> {
        if let Line::Home(site) = self.chosen(p, cart) { Some(site) } else { None }
    }

    pub fn go(&mut self, tab: usize) {
        (self.tab, self.row, self.top, self.sure, self.looked) = (tab, 0, 0, false, 0.0);
        self.search.stop();
        self.said.clear();
    }

    /// Whether something else is looked for than before: then the first that fits is chosen.
    pub fn looked_for(&mut self, before: &str) {
        if self.search.find != before {
            (self.row, self.top) = (0, 0);
            self.said.clear();
        }
    }

    /// Goes back to the part that was open before. False if nothing was looked for.
    pub fn stop_searching(&mut self) -> bool {
        let was = self.search.stop();
        if was {
            (self.row, self.top) = (0, 0);
            self.said.clear();
        }
        was
    }

    /// Whether the cart is open.
    fn in_cart(&self) -> bool {
        self.now() == Tab::Cart && !self.search.on()
    }

    /// Whether what is open can be put in another order.
    pub fn sorts(&self) -> bool {
        if self.search.on() { self.book == Book::Computer } else { matches!(self.now(), Tab::Shop(_)) }
    }

    /// What sort of things can be put in order. Nothing while every sort is searched.
    fn goods(&self) -> Option<Goods> {
        if let (false, Tab::Shop(goods)) = (self.search.on(), self.now()) { Some(goods) } else { None }
    }

    /// Whether what is open can be in the order of that.
    pub fn offers(&self, by: By) -> bool {
        self.sorts() && by.suits(self.goods())
    }

    /// Puts the shop in another order: that of a button, or the next.
    pub fn sort_by(&mut self, by: Option<By>) {
        self.sort = by.map_or(self.sort.next(self.goods()), |by| self.sort.pressed(by));
        (self.row, self.top) = (0, 0);
        self.said.clear();
    }

    /// The notification a line of the page is about, if it is one.
    pub fn notice<'a>(&self, line: usize, p: &'a Play, lines: &[Line]) -> Option<&'a crate::notices::Notice> {
        if let Some(Line::Notice(i)) = lines.get(line) { p.notices.list.get(*i) } else { None }
    }

    /// Lets a little time go by over the notifications: the one that is looked at for a moment has been read.
    pub fn dwell(&mut self, p: &mut Play, dt: f32) {
        /// Seconds that it takes to read one. (Less, and all that the pointer only brushes over would count as read.)
        const READS: f32 = 0.9;
        if self.book != Book::Notices {
            return;
        }
        let lines = self.lines(p, &List::new());
        // New ones come in at the top: what was being read moves down with its line.
        let new = p.notices.came.wrapping_sub(std::mem::replace(&mut self.came, p.notices.came)) as usize;
        if self.looked > 0.0 && new > 0 {
            let above = lines.iter().filter(|l| matches!(l, Line::Notice(i) if *i < new)).count();
            if self.row > 0 {
                let looked = self.looked;
                self.choose((self.row + above).min(lines.len() - 1));
                self.looked = looked;
            } else {
                self.looked = 0.0;
            }
        }
        self.looked += dt;
        if self.looked >= READS && let Some(Line::Notice(i)) = lines.get(self.row) && let Some(n) = p.notices.list.get_mut(*i) {
            n.read = true;
        }
    }

    /// A notification was pressed: it has been read, and the plant it is about is pointed out. False if that closes
    /// the book.
    fn follow(&mut self, notice: usize, p: &mut Play) -> bool {
        p.heard.push(crate::play::Heard::Choose);
        let Some(n) = p.notices.list.get_mut(notice) else { return true };
        n.read = true;
        match n.about.map(|plant| p.point_out(plant)) {
            Some(Ok(())) => return false,
            Some(Err(why)) => self.said = why,
            None => self.said.clear(),
        }
        true
    }

    /// The pointer is on a line: if that is a notification, it has been read.
    pub fn hovers(&self, line: usize, p: &mut Play, cart: &List) {
        if let Some(Line::Notice(i)) = self.lines(p, cart).get(line) && let Some(n) = p.notices.list.get_mut(*i) {
            n.read = true;
        }
    }

    /// What the button under the list does to all that is in it, if there is one.
    pub fn for_all(&self, p: &Play) -> Option<String> {
        if self.book == Book::Notices && !p.notices.list.is_empty() {
            return Some(if p.notices.unread() > 0 { "MARK ALL AS READ" } else if self.sure { "YES, CLEAR THE LIST" } else { "CLEAR THE LIST" }.into());
        }
        self.sells_all(p).map(|(dollars, _)| format!("{} FOR ${dollars}", if self.sure { "YES, SELL ALL" } else { "SELL ALL" }))
    }

    /// Presses it.
    pub fn do_for_all(&mut self, p: &mut Play) {
        if self.book == Book::Notices {
            p.heard.push(crate::play::Heard::Choose);
            self.tidy_up(&mut p.notices);
        } else {
            self.sell_all(p);
        }
    }

    /// Marks all notifications as read, and then clears the list, if that is pressed twice.
    fn tidy_up(&mut self, all: &mut Notices) {
        if all.unread() > 0 {
            all.read_all();
            self.said = "ALL OF THEM ARE READ".into();
        } else if !self.sure {
            self.sure = true;
            self.said = "THAT REMOVES ALL OF THEM. PRESS IT AGAIN IF YOU ARE SURE".into();
        } else {
            all.list.clear();
            self.go(self.tab);
        }
    }

    /// Chooses a line, and keeps it in sight.
    pub fn choose(&mut self, row: usize) {
        if row != self.row {
            self.looked = 0.0;
        }
        self.sure &= row == self.row;
        self.row = row;
        self.top = self.top.clamp((row + 1).saturating_sub(SHOWN), row);
    }

    /// One frame of being read. False once it is closed.
    pub fn turn(&mut self, nav: &UiNav, p: &mut Play, cart: &mut List) -> bool {
        if nav.back || nav.alt {
            // One thing at a time: first what was looked for, then the book.
            return self.stop_searching();
        }
        let tabs = self.book.tabs().len();
        if nav.tab_next != nav.tab_prev {
            self.go((self.tab + if nav.tab_next { 1 } else { tabs - 1 }) % tabs);
            p.heard.push(crate::play::Heard::Choose);
        }
        // (The list may have grown shorter since.)
        let many = self.lines(p, cart).len();
        self.choose(self.row.min(many - 1));
        if nav.down != nav.up {
            self.choose((self.row + if nav.down { 1 } else { many - 1 }) % many);
            self.said.clear();
            p.heard.push(crate::play::Heard::Choose);
        }
        if nav.left != nav.right && let (Book::Computer, Line::Item(item)) = (self.book, self.chosen(p, cart)) {
            self.put(item, if nav.right { 1 } else { -1 }, p, cart);
        }
        if nav.accept && let Line::Notice(i) = self.chosen(p, cart) {
            return self.follow(i, p);
        }
        !nav.accept || self.press(p, cart)
    }

    /// One more or one less in the cart, and says so.
    fn put(&mut self, item: Item, by: i32, p: &mut Play, cart: &mut List) {
        let before = wanted(cart, item);
        want(cart, p, item, by);
        let now = wanted(cart, item);
        p.heard.push(if now == before { crate::play::Heard::Refuse } else { crate::play::Heard::Choose });
        self.said = if by > 0 && has_one(p, item) { "ONE IS ENOUGH, AND YOU HAVE IT OR IT IS ON ITS WAY".into() } else { format!("{now} X {} IN THE CART", item.name()) };
    }

    /// Whether the button for what is chosen has anything to do yet: an order needs something in the cart.
    pub fn ready(&self, p: &Play, cart: &List) -> bool {
        self.book == Book::Notices || !cart.is_empty() || !self.in_cart() && !self.sells(self.chosen(p, cart))
    }

    /// How many are wanted of what a line is about, if that can be changed there.
    pub fn steps(&self, line: Line, p: &Play, cart: &List) -> Option<u8> {
        match line {
            Line::Item(item) if self.book == Book::Computer && !has_one(p, item) => Some(wanted(cart, item)),
            _ => None,
        }
    }

    /// Whether a line can have one less in the cart, and one more. What is bought once is either in it or not.
    pub fn less_or_more(&self, line: Line, p: &Play, cart: &List) -> [bool; 2] {
        match (line, self.steps(line, p, cart)) {
            (Line::Item(item), Some(n)) => [n > 0 || !item.once(), n == 0 || !item.once()],
            _ => [false; 2],
        }
    }

    /// Whether a click on a line only chooses it, and only the button does something: things to buy.
    pub fn sells(&self, line: Line) -> bool {
        self.book == Book::Computer && matches!(line, Line::Item(_))
    }

    /// Scrolls so that the list begins at a share of the way, 0 to 1. What is chosen stays in sight.
    pub fn scroll_to(&mut self, share: f32, many: usize) {
        let most = many.saturating_sub(SHOWN);
        self.top = (share.clamp(0.0, 1.0) * most as f32).round() as usize;
        self.row = self.row.clamp(self.top, (self.top + SHOWN - 1).min(many.max(1) - 1));
    }

    /// Scrolls by so many lines.
    pub fn scroll(&mut self, by: i32, many: usize) {
        let most = many.saturating_sub(SHOWN) as i32;
        if most > 0 {
            self.scroll_to((self.top as i32 + by).clamp(0, most) as f32 / most as f32, many);
        }
    }

    /// Does what the chosen line is for. False if that closes the book.
    fn press(&mut self, p: &mut Play, cart: &mut List) -> bool {
        let shops = self.book == Book::Computer && matches!(self.chosen(p, cart), Line::Item(_));
        if self.in_cart() || shops {
            if cart.is_empty() {
                p.heard.push(crate::play::Heard::Refuse);
                self.said = "PUT SOMETHING IN THE CART FIRST".into();
                return true;
            }
            let before = p.parcels.len();
            self.said = p.trade(Act::Buy(cart.clone()));
            if p.parcels.len() > before {
                cart.clear();
                if !shops {
                    (self.row, self.top) = (0, 0);
                }
            }
            return true;
        }
        self.said = match self.chosen(p, cart) {
            Line::Plant(id) => p.trade(Act::Sell { id }),
            Line::Harvest(s) if self.book == Book::Computer => p.trade(Act::SellGoods(s)),
            Line::SellAll => {
                let before = p.stock.money;
                for (s, n) in Species::ALL.into_iter().zip(p.stock.goods) {
                    if n > 0 {
                        p.trade(Act::SellGoods(s));
                    }
                }
                format!("SOLD FOR ${}", p.stock.money.saturating_sub(before))
            }
            Line::Order(id) => match p.desk.order(id) {
                Some(o) if o.taken => p.trade(Act::SendOrder(id)),
                _ => p.trade(Act::TakeOrder(id)),
            },
            Line::Home(site) if !p.owns(site) => p.trade(Act::BuyHome(site)),
            Line::Sprinklers(site) => p.trade(match p.sprinklers(site) {
                Sprinklers::Missing => Act::BuySprinklers(site),
                now => Act::Sprinklers(site, now == Sprinklers::Off),
            }),
            // On the way there the book is closed.
            Line::Home(site) => return !p.travel(site),
            Line::Item(item) => {
                if p.carried.is_some() {
                    return true;
                }
                p.take(in_hand(item));
                p.heard.push(crate::play::Heard::Lift);
                return false;
            }
            _ => return true,
        };
        true
    }
}

/// So much time in words, from days.
fn span(days: f32) -> String {
    let hours = (days * 24.0).max(0.0).ceil() as u32;
    match hours {
        0 | 1 => "AN HOUR".into(),
        2..=47 => format!("{hours} HOURS"),
        _ => format!("{} DAYS", hours / 24),
    }
}

/// What to choose to have a thing in the hand.
pub fn in_hand(item: Item) -> Pick {
    match item {
        Item::Seeds(s) => Pick { tool: Tool::Seeds, kind: Species::ALL.iter().position(|x| *x == s) },
        Item::Pot(k) => Pick { tool: Tool::Pots, kind: PotKind::ALL.iter().position(|x| *x == k) },
        Item::Soil(e) => Pick { tool: Tool::Soil, kind: Earth::ALL.iter().position(|x| *x == e) },
        Item::Can(k) => Pick { tool: Tool::Water, kind: CanKind::ALL.iter().position(|x| *x == k) },
        Item::Cure(c) => Pick { tool: Tool::Care, kind: Cure::ALL.iter().position(|x| *x == c) },
        Item::Food(f) => Pick { tool: Tool::Food, kind: Food::ALL.iter().position(|x| *x == f) },
        Item::Gear(g) => Pick { tool: Tool::Gear, kind: Gear::ALL.iter().position(|x| *x == g) },
        Item::Cutting(s) => Pick { tool: Tool::Cuttings, kind: Species::ALL.iter().position(|x| *x == s) },
        Item::Shelf(k) => Pick { tool: Tool::Shelves, kind: ShelfKind::ALL.iter().position(|x| *x == k) },
    }
}

fn due(days: f32) -> String {
    let minutes = (days * crate::play::MINUTES).ceil().max(1.0);
    format!("COMES IN {minutes:.0} MINUTES")
}

/// A thing in a few words, and in a few more.
pub fn describe(item: Item, units: Units, clock: Clock) -> (String, String) {
    match item {
        Item::Seeds(s) => {
            let d = s.def();
            if s.is_tree() {
                return (format!("{}. ${} ONCE GROWN", s.entry().chapter.whole_name(), d.sells), format!("LIKES {}. IN A POT IT GETS NO LARGER THAN A SAPLING: PLANT THAT OUTSIDE. GROWN IN ABOUT {} DAYS.", d.likes, d.days));
            }
            (format!("{}. ${} ONCE GROWN", s.entry().chapter.whole_name(), d.sells), format!("LIKES {}. GROWN IN ABOUT {} DAYS, AND THEN WORTH ${}.", d.likes, d.days, d.sells))
        }
        Item::Pot(PotKind::RootingJar) => ("FOR CUTTINGS".into(), "HOLDS WATER. CUTTINGS GET ROOTS IN IT, AND THEN MOVE INTO SOIL WITH THE SHOVEL. KEEP IT FILLED.".into()),
        Item::Pot(PotKind::CultureJar) => ("FOR TISSUE CULTURE".into(), format!("A CUTTING IN IT BECOMES {} PLANTLETS. POT THEM WITH THE SHOVEL, AND KEEP THEM IN A GREENHOUSE OR A PROPAGATOR, OUT OF THE SUN, AT FIRST.", crate::young::PLANTLETS)),
        Item::Pot(k) => (units.soil(k.litres()), format!("HOLDS {} OF SOIL. {} {}.", units.soil(k.litres()), if k.hangs() { "HANGS FROM A HOOK, OR FROM THE CEILING ITSELF." } else if k.on_wall() { "HANGS ON A WALL." } else if k.def().radius > 0.12 { "LARGE POTS STAY DAMP FOR LONGER." } else { "FITS ON ANY SHELF." }, units.size(Vec3::new(k.def().radius * 2.0, k.def().height, k.def().radius * 2.0)))),
        Item::Soil(e) => (format!("{} IN A BAG", units.soil(crate::stock::BAG)), format!("{} A BAG FILLS {:.0} TERRACOTTA POTS.", e.def().more, crate::stock::BAG / PotKind::Terracotta.litres())),
        Item::Can(CanKind::Hose) => ("FOR THE SPIGOTS IN THE YARD".into(), format!("{}. IT HANGS ON EVERY SPIGOT OUTSIDE, AND FILLS CANS THERE.", CanKind::Hose.def().about)),
        Item::Can(k) => (format!("HOLDS {:.1} TIMES THE FIRST ONE", k.def().holds), format!("{}. ONE IS ENOUGH FOR EVERYBODY IN THE HOUSE.", k.def().about)),
        Item::Cure(c) => (format!("KEEPS THEM AWAY FOR {:.0} DAYS", c.def().days), format!("{} KEEPS THEM AWAY FOR {:.0} DAYS. ONE PACKAGE IS FOR ONE POT.", c.def().more, c.def().days)),
        Item::Food(f) => (format!("WORKS FOR {:.0} DAYS", f.def().days), format!("{} WORKS FOR {:.0} DAYS. ONE PACKAGE FEEDS ONE POT.", f.def().more, f.def().days)),
        Item::Gear(g) => ("ALWAYS AT HAND".into(), format!("{}.", g.about())),
        Item::Cutting(s) => ("FROM A PLANT OF YOUR OWN".into(), format!("{} IN A CULTURE JAR IT BECOMES {} PLANTS.", if s.roots_in_water() { "PUT IT IN A ROOTING JAR OR IN DAMP SOIL." } else { "PUT IT IN DAMP SOIL. WATER ALONE MAKES IT ROT." }, crate::young::PLANTLETS)),
        Item::Shelf(k) => {
            let d = k.def();
            let lit = format!(" ON A TIMER FROM {} TO {}: PLANTS UNDER IT GROW AS IF THEY STOOD IN THE SUN.", clock.at(6.0), clock.at(22.0));
            let more = if d.tank > 0.0 { " FOR HERBS, GREENS AND SMALL FRUIT. KEEP THE TANK FULL: THEY GROW MUCH FASTER." } else if d.family == Family::Beds { " STANDS IN THE YARD OR ON THE DECK. SOW STRAIGHT INTO ITS SOIL." } else if d.family == Family::Lights { &lit } else if d.family == Family::Shades { " IT KEEPS OUT ABOUT HALF THE SUN, FOR PLANTS THAT HAVE TOO MUCH." } else { "" };
            (d.family.name().into(), format!("{}.{more}\n\n{}.", d.about.trim_end_matches('.'), units.size(d.size)))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{game::Home, play::{Plant, Wish}, testing::home};

    fn accept() -> UiNav {
        UiNav { accept: true, ..Default::default() }
    }

    /// What was looked at for a moment is read, and nothing else; and the button sees to all at once.
    #[test]
    fn notifications_are_read_one_by_one() {
        let Home { house, light } = home();
        let (mut p, mut cart) = (Play::garden_house(house, light), List::new());
        for text in ["ONE", "TWO", "THREE"] {
            p.note(Kind::House, text);
        }
        let mut r = Reading::open(Book::Notices);
        let read = |p: &Play| p.notices.list.iter().filter(|n| n.read).map(|n| n.text.clone()).collect::<Vec<_>>();
        r.dwell(&mut p, 0.1);
        r.turn(&UiNav { down: true, ..Default::default() }, &mut p, &mut cart);
        assert!(read(&p).is_empty(), "a glance is not enough");
        r.dwell(&mut p, 0.5);
        // While TWO is being read another one comes in over it.
        p.note(Kind::Money, "FOUR");
        r.dwell(&mut p, 0.5);
        assert_eq!((read(&p), r.row), (vec!["TWO".to_string()], 2));
        assert_eq!(Tab::News(Topic::Money).name(&p, &cart), "MONEY & ORDERS (1)");
        // To press one that is about nothing in the yard only reads it.
        assert!(r.turn(&accept(), &mut p, &mut cart) && p.notices.unread() == 3 && p.marks.is_empty());
        r.do_for_all(&mut p);
        assert_eq!((p.notices.unread(), p.notices.list.len(), Tab::News(Topic::All).name(&p, &cart)), (0, 4, "ALL".to_string()));
        r.do_for_all(&mut p);
        assert_eq!(p.notices.list.len(), 4, "it asks first");
        r.do_for_all(&mut p);
        assert!(p.notices.list.is_empty() && r.for_all(&p).is_none());
        r.dwell(&mut p, 2.0);
    }

    /// A notification about a plant leads to it, and the pointer reads what it is on.
    #[test]
    fn a_notification_shows_its_plant() {
        let Home { house, light } = home();
        let (mut p, mut cart) = (Play::garden_house(house, light), List::new());
        p.pots[0].plant = Some(Plant::new(Species::Tomato, 1.0, 77));
        p.announce(crate::notices::News::on(77, Kind::Thirst, "THE TOMATO IS THIRSTY"));
        p.announce(crate::notices::News::on(78, Kind::Thirst, "SOMETHING THAT IS GONE"));
        let mut r = Reading::open(Book::Notices);
        r.hovers(0, &mut p, &cart);
        assert_eq!(p.notices.unread(), 1);
        // The one that is gone is not pointed out, and the book stays open.
        assert!(r.turn(&accept(), &mut p, &mut cart) && !r.said.is_empty() && p.marks.is_empty());
        r.choose(1);
        assert_eq!(r.card(&p, &cart).does, "SHOW ME WHERE");
        assert!(!r.turn(&accept(), &mut p, &mut cart));
        assert!(p.marks.len() == 1 && p.notices.unread() == 0);
        let at = p.marked_at(&p.marks[0]).expect("it is there");
        assert!(at.y > p.pots[0].at.y && at.with_y(0.0).distance(p.pots[0].at.with_y(0.0)) < 0.3);
        for _ in 0..200 {
            p.step(&Wish::default(), house, light, 0.05);
        }
        assert!(p.marks.is_empty(), "for a few seconds only");
    }

    #[test]
    fn a_grown_plant_becomes_seeds_at_the_door() {
        let Home { house, light } = home();
        let (mut p, mut cart) = (Play::garden_house(house, light), List::new());
        let mut r = Reading::open(Book::Computer);
        assert!(matches!(r.chosen(&p, &cart), Line::Empty(_)));
        let pot = p.pots[0].id;
        p.pots[0].plant = Some(Plant::new(Species::Tomato, 1.0, 1));
        let before = p.stock.money;
        assert_eq!(r.chosen(&p, &cart), Line::Plant(pot));
        assert!(r.turn(&accept(), &mut p, &mut cart));
        assert_eq!(p.stock.money, before + Species::Tomato.def().sells);
        assert!(p.pot(pot).is_some_and(|x| x.plant.is_none()) && p.acts == [Act::Sell { id: pot }]);
        // Two packets of basil, and in the cart a press places the order.
        r.go(2);
        r.choose(r.lines(&p, &cart).iter().position(|l| *l == Line::Item(Item::Seeds(Species::Basil))).expect("it is sold"));
        r.turn(&UiNav { right: true, ..Default::default() }, &mut p, &mut cart);
        r.turn(&UiNav { right: true, ..Default::default() }, &mut p, &mut cart);
        assert_eq!(cart, [(Item::Seeds(Species::Basil), 2)]);
        r.turn(&UiNav { tab_prev: true, ..Default::default() }, &mut p, &mut cart);
        r.turn(&UiNav { tab_prev: true, ..Default::default() }, &mut p, &mut cart);
        r.turn(&UiNav { tab_prev: true, ..Default::default() }, &mut p, &mut cart);
        assert_eq!((r.now(), r.chosen(&p, &cart)), (Tab::Cart, Line::Item(Item::Seeds(Species::Basil))));
        assert_eq!(r.card(&p, &cart).does, "PLACE THE ORDER");
        let had = p.stock.count(Item::Seeds(Species::Basil));
        r.turn(&accept(), &mut p, &mut cart);
        assert!(cart.is_empty() && p.parcels.len() == 1 && p.parcels[0].slot.is_none(), "{}", r.said);
        // Half a minute later it is at the door, and has to be opened there.
        for _ in 0..31 * 20 {
            p.step(&Wish::default(), house, light, 0.05);
        }
        let at = p.parcels[0].at(Site::House).expect("it has come");
        assert_eq!(p.stock.count(Item::Seeds(Species::Basil)), had);
        crate::testing::look_from(&mut p, at - glam::Vec3::new(0.9, 0.0, 0.0), at + glam::Vec3::Y * 0.17);
        p.step(&Wish { using: true, used: true, ..Default::default() }, house, light, 0.05);
        assert_eq!(p.stock.count(Item::Seeds(Species::Basil)), had + 2 * crate::stock::USES as u32, "{}", p.hint);
    }

    #[test]
    fn one_can_is_enough_and_the_shop_says_what_there_is() {
        let Home { house, light } = home();
        let (mut p, mut cart) = (Play::garden_house(house, light), List::new());
        let mut r = Reading::open(Book::Computer);
        let show = |r: &mut Reading, item: Item| {
            r.go(r.book.tabs().iter().position(|t| *t == Tab::Shop(Goods::of(item))).expect("a page for it"));
            r.choose(r.lines(&Play::bare(), &List::new()).iter().position(|l| *l == Line::Item(item)).expect("it is sold"));
        };
        assert!(r.says(Line::Item(Item::Soil(Earth::Potting)), &p, &cart).1.contains("HAVE 50L"));
        for (can, most) in [(CanKind::Classic, 0), (CanKind::Copper, 1)] {
            show(&mut r, Item::Can(can));
            for _ in 0..3 {
                r.turn(&UiNav { right: true, ..Default::default() }, &mut p, &mut cart);
            }
            // (Bought once, and so without a number.)
            assert!(wanted(&cart, Item::Can(can)) == most);
        }
        assert_eq!([CanKind::Classic, CanKind::Copper].map(|k| r.says(Line::Item(Item::Can(k)), &p, &cart).1), ["YOURS".to_string(), format!("${}", CanKind::Copper.def().price)]);
        show(&mut r, Item::Soil(Earth::Compost));
        for _ in 0..2 {
            r.turn(&UiNav { right: true, ..Default::default() }, &mut p, &mut cart);
        }
        r.turn(&UiNav { left: true, ..Default::default() }, &mut p, &mut cart);
        assert_eq!(r.steps(r.chosen(&p, &cart), &p, &cart), Some(1));
    }

    #[test]
    fn a_long_list_scrolls_and_keeps_its_line_in_sight() {
        let (p, cart) = (Play::bare(), List::new());
        let mut r = Reading { tab: 2, ..Reading::open(Book::Computer) };
        let many = r.lines(&p, &cart).len();
        assert!(many > SHOWN);
        for (to, top) in [(1.0, many - SHOWN), (7.0, many - SHOWN), (0.0, 0), (-1.0, 0)] {
            r.scroll_to(to, many);
            assert!(r.top == top && (r.top..r.top + SHOWN).contains(&r.row));
        }
        r.scroll(5, many);
        assert!(r.top == 5 && (5..5 + SHOWN).contains(&r.row));
        r.scroll(-99, many);
        assert_eq!(r.top, 0);
        r.scroll_to(1.0, 3);
        assert!(r.top == 0 && r.row < 3);
    }

    #[test]
    fn the_shop_can_be_put_in_order() {
        let mut p = Play::bare();
        p.stock.add(Item::Seeds(Species::Rose), 30);
        let mut r = Reading { tab: 2, ..Reading::open(Book::Computer) };
        let items = |r: &Reading, p: &Play| r.lines(p, &List::new()).into_iter().map(|l| if let Line::Item(i) = l { i } else { panic!("{l:?}") }).collect::<Vec<_>>();
        assert!(items(&r, &p).iter().map(|i| i.name()).is_sorted());
        r.sort_by(Some(By::Price));
        assert!(items(&r, &p).iter().map(|i| i.price()).is_sorted());
        r.sort_by(Some(By::Price));
        assert!(items(&r, &p).iter().rev().map(|i| i.price()).is_sorted());
        r.sort_by(Some(By::Have));
        assert_eq!(items(&r, &p)[0], Item::Seeds(Species::Rose));
        r.sort_by(Some(By::Have));
        assert!(items(&r, &p).iter().map(|i| p.stock.count(*i)).is_sorted());
        // With one key all of them can be come to.
        let mut met = Vec::new();
        for _ in 0..Sort::OTHERS.len() + Chapter::ALL.len() {
            r.sort_by(None);
            met.push(r.sort);
        }
        assert!(Sort::OTHERS.iter().chain(&Chapter::ALL.map(Sort::Kind)).filter(|s| s.by().suits(Some(Goods::Seeds))).all(|s| met.contains(s)));
        r.sort_by(Some(By::Name));
        // From what is happy in a dim corner to what wants the full sun, and the other way round.
        let likes = |r: &Reading| items(r, &p).iter().map(|i| if let Item::Seeds(s) = i { s.def().likes } else { "" }).collect::<Vec<_>>();
        r.sort_by(Some(By::Light));
        let all = likes(&r);
        assert!(all[0].starts_with("LOW LIGHT") && all[all.len() - 1].starts_with("FULL SUN"), "{all:?}");
        r.sort_by(Some(By::Light));
        assert!(likes(&r)[0].starts_with("FULL SUN"));
        // (Pots have no days to grow.)
        r.go(3);
        assert!(r.offers(By::Price) && !r.offers(By::Days) && !r.offers(By::Light) && !r.offers(By::Kind));
        assert!(r.sorts() && !Reading::open(Book::Storage).sorts());
    }

    fn look_for(r: &mut Reading, find: &str) {
        let was = std::mem::replace(&mut r.search.find, find.into());
        r.looked_for(&was);
    }

    #[test]
    fn what_is_looked_for_is_found_in_every_part() {
        let mut p = Play::bare();
        let mut cart = List::new();
        // In the shop, from the page of the cart: what it costs, and into the cart with it.
        let mut r = Reading { tab: Book::Computer.tabs().len() - 1, ..Reading::open(Book::Computer) };
        assert!(!r.sorts());
        look_for(&mut r, "LEMON TREE");
        let lemon = Line::Item(Item::Seeds(Species::Lemon));
        assert_eq!((r.lines(&p, &cart), r.sorts()), (vec![lemon], true));
        assert!(r.says(lemon, &p, &cart).1.contains(&format!("${}", Species::Lemon.def().seed_price)));
        assert!(r.turn(&UiNav { right: true, ..Default::default() }, &mut p, &mut cart));
        assert_eq!(cart, [(Item::Seeds(Species::Lemon), 1)]);
        look_for(&mut r, "REMEDIES");
        assert_eq!(r.lines(&p, &cart).len(), Cure::ALL.len());
        r.sort_by(Some(By::Price));
        assert!(r.lines(&p, &cart).iter().map(|l| if let Line::Item(i) = l { i.price() } else { 0 }).is_sorted());
        look_for(&mut r, "XYZ");
        assert!(r.turn(&accept(), &mut p, &mut cart) && cart.len() == 1);
        assert_eq!(r.lines(&p, &cart), [Line::Empty("NOTHING FOUND")]);
        // Back once for the cart that was open, and once more to get up.
        let back = UiNav { back: true, ..Default::default() };
        assert!(r.turn(&back, &mut p, &mut cart) && r.now() == Tab::Cart && r.lines(&p, &cart)[0] == Line::Item(Item::Seeds(Species::Lemon)));
        assert!(!r.turn(&back, &mut p, &mut cart));
        // In the storage room only what there is, and what was picked.
        let mut r = Reading::open(Book::Storage);
        p.stock = crate::stock::Stock::EMPTY;
        look_for(&mut r, "TOMATO");
        assert_eq!(r.lines(&p, &cart), [Line::Empty("NOTHING FOUND")]);
        p.stock.add(Item::Seeds(Species::Tomato), 1);
        p.stock.goods[Species::ALL.iter().position(|s| *s == Species::Tomato).expect("it")] = 2;
        assert_eq!(r.lines(&p, &cart), [Line::Item(Item::Seeds(Species::Tomato)), Line::Harvest(Species::Tomato)]);
        // In the encyclopedia plants, and what ails them. Another part ends it.
        let mut r = Reading::open(Book::Guide);
        look_for(&mut r, "MILDEW");
        assert_eq!(r.lines(&p, &cart), [Line::Ail(Ail::Mildew)]);
        r.turn(&UiNav { tab_next: true, ..Default::default() }, &mut p, &mut cart);
        assert!(!r.search.on() && r.tab == 1);
    }

    /// Every thing in the shop has the button that orders it, with what is in the cart already.
    #[test]
    fn whatever_is_looked_at_can_be_ordered_at_once() {
        let Home { house, light } = home();
        let (mut p, mut cart) = (Play::garden_house(house, light), List::new());
        p.stock.money = 500;
        let mut r = Reading::open(Book::Computer);
        for (tab, what) in r.book.tabs().iter().enumerate().filter(|(_, t)| matches!(t, Tab::Shop(_))) {
            r.go(tab);
            for row in 0..r.lines(&p, &cart).len() {
                r.choose(row);
                if let Line::Item(item) = r.chosen(&p, &cart) {
                    assert!(r.card(&p, &cart).does == "PLACE THE ORDER" && !r.ready(&p, &cart), "{what:?} {item:?}");
                }
            }
        }
        r.go(2);
        let Line::Item(first) = r.chosen(&p, &cart) else { panic!("something to buy") };
        // It is gray until something is in the cart.
        r.turn(&accept(), &mut p, &mut cart);
        assert!(p.parcels.is_empty() && r.said.contains("FIRST"), "{}", r.said);
        r.turn(&UiNav { right: true, ..Default::default() }, &mut p, &mut cart);
        assert!(r.ready(&p, &cart));
        r.turn(&accept(), &mut p, &mut cart);
        assert_eq!(p.parcels[0].holds, [(first, 1)]);
        // What is counted already is not ordered once more, and the rest of the cart comes along.
        cart = vec![(Item::Soil(Earth::Potting), 2), (first, 3)];
        r.turn(&accept(), &mut p, &mut cart);
        assert!(cart.is_empty() && p.parcels[1].holds == [(Item::Soil(Earth::Potting), 2), (first, 3)]);
        // A second one of what is enough for everybody is not sold.
        r.search.find = "WATERING CAN".into();
        r.turn(&UiNav { right: true, ..Default::default() }, &mut p, &mut cart);
        assert!(p.parcels.len() == 2 && r.said.contains("ENOUGH"), "{}", r.said);
    }

    #[test]
    fn what_cannot_be_paid_is_not_ordered() {
        let Home { house, light } = home();
        let (mut p, mut cart) = (Play::garden_house(house, light), vec![(Item::Shelf(ShelfKind::LampBar), 20)]);
        let mut r = Reading { tab: Book::Computer.tabs().len() - 1, ..Reading::open(Book::Computer) };
        r.turn(&accept(), &mut p, &mut cart);
        assert!(p.parcels.is_empty() && cart.len() == 1 && r.said.contains("NOT ENOUGH"));
    }

    #[test]
    fn every_line_says_something_and_can_be_left() {
        let Home { house, light } = home();
        let mut p = Play::garden_house(house, light);
        p.stock = crate::stock::Stock::plenty();
        p.stock.goods = Species::ALL.map(|s| if s.def().harvest.is_some() { 2 } else { 0 });
        for book in [Book::Computer, Book::Storage, Book::Guide] {
            for tab in 0..book.tabs().len() {
                let cart = vec![(Item::Soil(Earth::Potting), 1)];
                let mut r = Reading { tab, ..Reading::open(book) };
                for row in 0..r.lines(&p, &cart).len() {
                    r.choose(row);
                    assert!(row >= r.top && row < r.top + SHOWN);
                    assert!(!r.says(r.chosen(&p, &cart), &p, &cart).0.is_empty());
                    let card = r.card(&p, &cart);
                    assert!(!card.title.is_empty() && card.text.len() < 520, "{}: {}", card.title, card.text.len());
                }
                assert!(!r.turn(&UiNav { back: true, ..Default::default() }, &mut p, &mut cart.clone()));
            }
        }
        for s in Species::ALL {
            assert_eq!(Reading::about(s).chosen(&p, &List::new()), Line::Species(s));
        }
    }

    /// One button sells all there is, and asks again if plants go with it.
    #[test]
    fn everything_is_sold_at_once() {
        let mut p = Play::bare();
        let mut r = Reading::open(Book::Computer);
        r.tab = r.book.tabs().iter().position(|t| *t == Tab::Sell).expect("it");
        assert_eq!(r.sells_all(&p), None);
        p.stock.goods = Species::ALL.map(|s| if s.def().harvest.is_some() { 2 } else { 0 });
        let (money, all) = (p.stock.money, r.sells_all(&p).expect("something").0);
        r.sell_all(&mut p);
        assert!(p.stock.money == money + all && p.stock.goods.iter().all(|n| *n == 0) && r.sells_all(&p).is_none());
        for i in 0..3 {
            let mut pot = p.fresh(PotKind::Terracotta, Vec3::new(1.0 + i as f32, 0.0, 6.0));
            (pot.soil, pot.plant) = (1.0, Some(crate::play::Plant::new(Species::Basil, if i == 0 { 0.4 } else { 1.0 }, i)));
            p.pots.push(pot);
        }
        let (money, (all, plants)) = (p.stock.money, r.sells_all(&p).expect("plants"));
        r.sell_all(&mut p);
        assert!(plants == 2 && p.stock.money == money && r.sure && r.said.contains("2 GROWN PLANTS"), "{}", r.said);
        r.choose(1);
        assert!(!r.sure, "something else came between");
        r.sell_all(&mut p);
        r.sell_all(&mut p);
        assert!(p.stock.money == money + all && p.pots.iter().filter(|x| x.plant.is_some()).count() == 1, "{}", r.said);
    }

    /// Name and price of everything that is for sale fit beside each other in a line of the list.
    #[test]
    fn no_line_of_the_shop_is_too_long() {
        /// Letters that are beside the buttons for more and fewer.
        const ROOM: usize = 38;
        let home = crate::testing::home();
        let mut p = Play::new(&home.house, &home.light);
        let cart = List::default();
        for item in Item::all() {
            p.stock.unpack(item, 12);
        }
        let mut wrong = Vec::new();
        for (i, tab) in Book::Computer.tabs().iter().enumerate().filter(|t| matches!(t.1, Tab::Shop(_))) {
            let mut r = Reading::open(Book::Computer);
            r.go(i);
            for line in r.lines(&p, &cart) {
                let (name, price) = r.says(line, &p, &cart);
                if name.len() + price.trim_start().len() + 1 > ROOM {
                    wrong.push(format!("{tab:?}: {name} {price}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
}
