//! Every word on the screen, by where it stands.

use super::Says;
use crate::{
    bag::{self, Bag},
    cans::CanKind,
    ails::Cure,
    foods::Food,
    soils::Earth,
    books::{Book, Line, Reading, SHOWN, Tab},
    game::{Company, Game},
    house::called,
    keys::Do,
    young::Gear,
    menu::{Page, Row, Why},
    plants::{PotKind, Species},
    play::{Tool, chevrons, bright, damp},
    shelves::ShelfKind,
    stock::Item,
};
use bevy::prelude::GamepadButton;
use oz_input::actions::Action;


pub fn say(says: Says, g: &Game) -> String {
    let p = &g.play;
    let pot = p.aimed();
    match says {
        Says::Clock => {
            format!("DAY {}  {}", p.time.floor(), p.clock.at(p.hour()))
        }
        Says::Money => p.purse(),
        Says::Weather => p.weather().kind.def().name.into(),
        Says::Place => {
            let place = called(p.feet);
            if p.still {
                format!("{place}  TIME IS PAUSED")
            } else if p.up_all_night() && !p.asleep() {
                "TIME STOPS UNTIL YOU SLEEP".into()
            } else if p.speed == 0 { place.into() } else { format!("{place}  {}", chevrons(p.speed)) }
        }
        // (A change of speed is a sign, and larger.)
        Says::News => if p.news.0.starts_with('>') { String::new() } else { p.news.0.clone() },
        Says::Chevrons => if p.news.0.starts_with('>') { p.news.0.clone() } else { String::new() },
        // While something is chosen, only that is spoken of.
        Says::Hint | Says::Likes if g.bag.is_some() => String::new(),
        Says::Hint => {
            let plant = pot.and_then(|x| x.plant.as_ref());
            let key = match plant {
                Some(x) if x.dead => Do::Remove,
                Some(x) if x.age >= 1.0 && x.species.def().harvest.is_some() && !matches!(p.tool, Tool::Gear) && !pot.is_some_and(|pot| p.tool == Tool::Care && pot.takes_cure(Cure::ALL[p.cure_kind]).is_ok() || p.tool == Tool::Soil && pot.soggy()) => Do::Harvest,
                _ if pot.is_some() || p.thing.is_some() || p.aim_shelf.is_some() && p.tool == Tool::Hands || p.tool == Tool::Water && p.aimed_system().is_some() || p.ghost.is_some_and(|x| x.fits) || p.shelf_ghost.is_some_and(|x| x.fits) => Do::Use,
                _ => return p.hint.clone(),
            };
            format!("[{}]  {}", g.prompt(key), p.hint)
        }
        // What helps against what the plant has comes first.
        Says::Likes if p.carried.is_none() && let Some(sick) = pot.and_then(|x| x.plant.as_ref()).filter(|x| !x.dead).and_then(|x| x.sick) => {
            let picking = if sick.can_pick() { format!(". OR PICK OFF SICK LEAVES: {}", g.prompt(Do::Harvest)) } else { String::new() };
            format!("{}: {}{picking}", sick.ail.def().name, sick.ail.def().fix)
        }
        Says::Likes if p.can_cook(p.thing) => format!("[{}]  COOK WHAT YOU HAVE PICKED", g.prompt(Do::Harvest)),
        Says::Likes if p.carried.is_none() && pot.and_then(|x| x.plant.as_ref()).is_some_and(|x| x.blooms()) => format!("[{}]  IN BLOOM: POLLINATE THE FLOWERS", g.prompt(Do::Harvest)),
        Says::Likes if p.has_dug() => format!("[{}]  PUT IT BACK", g.prompt(Do::Remove)),
        Says::Likes if p.tool == Tool::Gear && pot.is_none() => Gear::ALL[p.gear_kind].about().into(),
        Says::Likes if p.tool == Tool::Cuttings && p.carried.is_none() => if Species::ALL[p.cutting_kind].roots_in_water() { "ROOTS IN WATER OR IN DAMP SOIL" } else { "ROOTS IN DAMP SOIL ONLY" }.into(),
        Says::Likes if p.carried.as_ref().is_some_and(|c| c.pot.outgrown()) => "TOO LARGE FOR A POT NOW: PLANT IT IN A BED OR IN THE LAWN".into(),
        Says::Likes if p.tool == Tool::Seeds && p.carried.is_none() => {
            let s = Species::ALL[p.seed_kind].def();
            format!("{}.  ABOUT {} DAYS", s.likes, s.days)
        }
        Says::Likes if p.tool == Tool::Shelves && p.carried.is_none() => ShelfKind::ALL[p.shelf_kind].def().about.into(),
        Says::Likes if p.tool == Tool::Soil && p.carried.is_none() => Earth::ALL[p.soil_kind].def().about.into(),
        Says::Likes if p.tool == Tool::Food && p.carried.is_none() => Food::ALL[p.food_kind].def().about.into(),
        Says::Likes if p.tool == Tool::Care && p.carried.is_none() => Cure::ALL[p.cure_kind].def().about.into(),
        Says::Likes => String::new(),
        Says::CardName => pot.map_or(String::new(), |x| x.plant.as_ref().map_or(x.kind.def().name, |p| p.species.def().name).into()),
        // What it stands in, a line for each soil. What was added has lines and colours of its own.
        Says::CardSoil => pot.map_or(String::new(), |x| {
            let all = match x.kind {
                PotKind::RootingJar => vec!["WATER".into()],
                PotKind::CultureJar => vec!["CLEAN JELLY WITH PLANT FOOD".into()],
                PotKind::Cup => vec![p.aimed_system().map_or("WATER".into(), |s| format!("WATER, TANK {:.0}% FULL", s.tank * 100.0))],
                _ if x.kind.rooted() => vec!["GARDEN SOIL".into()],
                _ if x.soil <= 0.0 => vec!["EMPTY".into()],
                _ if x.soil < 1.0 => x.mix.lines().into_iter().chain([format!("{:.0}% FULL", x.soil * 100.0)]).collect(),
                _ => x.mix.lines(),
            };
            let all: Vec<String> = all.into_iter().chain(p.is_moist(x).then(|| "IN THE GREENHOUSE: WARM AND MOIST".into())).collect();
            all.join("\n")
        }),
        Says::CardFood => pot.and_then(|x| x.fed).map_or("", |f| f.food.def().name).into(),
        Says::CardCure => pot.and_then(|x| x.plant.as_ref()?.guard).map_or("", |g| g.cure.def().name).into(),
        Says::CardStage => pot.map_or(String::new(), |x| match &x.plant {
            Some(plant) if plant.dead => "WITHERED".into(),
            _ => x.mood(p.light_on(x)).into(),
        }),
        Says::CardGrowth => pot.and_then(|x| x.plant.as_ref()).map_or(String::new(), |x| x.young.filter(|_| !x.dead).map_or_else(|| x.species.stage(x.age).into(), |y| y.says(x.species))),
        Says::CardHealth => pot.and_then(|x| x.plant.as_ref()).map_or(String::new(), |x| format!("{:.0}%", x.health * 100.0)),
        Says::CardWater => pot.map_or("", |x| damp(x.wet)).into(),
        Says::CardLight => pot.map_or("", |x| bright(p.light_on(x))).into(),
        Says::CardWrong => pot.map_or(String::new(), |x| p.wrong_with(x).join("\n")),
        Says::ChoreTitle | Says::ChoreScore | Says::ChoreSays => p.chore.as_ref().map_or(String::new(), |c| super::chore::says(says, c, &g.prompt(Do::Use), &if g.pad { "LEFT STICK".into() } else { format!("{} {}", g.prompt(Do::Left), g.prompt(Do::Right)) }, if g.pad { g.family.label(GamepadButton::East) } else { "ESC" })),
        Says::ToolName => {
            let left = |name: String, item: Item| if p.creative() { name } else { format!("{name} X{}", p.stock.count(item)) };
            match p.tool {
                _ if p.has_dug() => format!("CARRYING THE {}", p.carried.as_ref().and_then(|c| c.pot.plant.as_ref()).map_or("PLANT", |x| x.species.def().name)),
                _ if p.carried.is_some() => "CARRYING A POT".into(),
                Tool::Gear => Gear::ALL[p.gear_kind].name().into(),
                Tool::Cuttings => left(Item::Cutting(Species::ALL[p.cutting_kind]).name(), Item::Cutting(Species::ALL[p.cutting_kind])),
                Tool::Pots => left(PotKind::ALL[p.pot_kind].def().name.into(), Item::Pot(PotKind::ALL[p.pot_kind])),
                Tool::Seeds => left(format!("{} SEEDS", Species::ALL[p.seed_kind].def().name), Item::Seeds(Species::ALL[p.seed_kind])),
                Tool::Food => left(Food::ALL[p.food_kind].def().name.into(), Item::Food(Food::ALL[p.food_kind])),
                Tool::Care => left(Cure::ALL[p.cure_kind].def().name.into(), Item::Cure(Cure::ALL[p.cure_kind])),
                Tool::Shelves => left(ShelfKind::ALL[p.shelf_kind].def().name.into(), Item::Shelf(ShelfKind::ALL[p.shelf_kind])),
                Tool::Soil => format!("{}, {}", Earth::ALL[p.soil_kind].def().name, p.units.soil_in_short(p.stock.litres(Earth::ALL[p.soil_kind]))),
                Tool::Water if p.hosing() => CanKind::Hose.def().name.into(),
                Tool::Water => format!("{} {:.0}%", CanKind::ALL[p.can_kind].def().name, p.can * 100.0),
                tool => tool.name().to_string(),
            }
        }
        Says::AsksTitle => g.asks.as_ref().map_or(String::new(), |a| a.title.clone()),
        Says::AsksText => g.asks.as_ref().map_or("", |a| a.text).into(),
        Says::Answer(which) => g.asks.as_ref().map_or("", |a| a.label(which)).into(),
        Says::FilmTitle => g.film.as_ref().map_or("", |f| f.title()).into(),
        Says::LessonStep => g.lesson.as_ref().map_or(String::new(), |l| format!("TUTORIAL  {} OF {}", l.number().0, l.number().1)),
        Says::LessonTitle => g.lesson.as_ref().map_or("", |l| if l.praised() { "WELL DONE" } else { l.step().title() }).into(),
        Says::LessonSays => g.lesson.as_ref().filter(|l| !l.praised()).map_or(String::new(), |l| l.step().says(|what| g.prompt(what), g.pad)),
        Says::FilmSays => g.film.as_ref().map_or("", |f| f.says()).into(),
        Says::MenuTitle if g.page == Page::Main && g.title.is_none() => if g.waits() { "PAUSED" } else { "MENU" }.into(),
        Says::MenuTitle => g.page.title().into(),
        Says::MenuRow(i) => g.rows().get(i).map_or(String::new(), |r| r.title(g)),
        Says::MenuValue(i) => g.rows().get(i).map_or(String::new(), |r| r.value(g)),
        Says::BoardName(i) => g.rows().get(i).map_or(String::new(), |r| r.title(g)),
        Says::BoardKey(i) => g.rows().get(i).map_or(String::new(), |r| super::board::value(*r, g)),
        Says::MenuArrow(i) => if g.rows().get(i).is_some_and(|r| g.picks(*r).is_some()) { "v" } else { "" }.into(),
        Says::Pick(i) => g.drop.and_then(|(row, _)| g.picks(row)?.0.get(i).cloned()).unwrap_or_default(),
        Says::MenuListens => g.listening.map_or(String::new(), |what| format!("PRESS THE NEW KEY OR BUTTON FOR {}, OR ESC TO LEAVE IT", what.title())),
        Says::MenuBuild if g.page == Page::Main => concat!("BUILD ", env!("BUILD_NUMBER")).into(),
        Says::MenuBuild => String::new(),
        Says::MenuNote if g.page.pictured() => String::new(),
        Says::MenuNote if !g.said.is_empty() => g.said.clone(),
        Says::Chapter => p.tale.chapter().title.into(),
        Says::Goal => p.tale.says(),
        Says::MenuNote if g.page != Page::Main => match g.page {
            Page::Character => "FRIENDS SEE YOU LIKE THIS IN CO-OP",
            Page::Modes => match g.rows().get(g.row) {
                Some(Row::Begin(mode)) => mode.about(),
                _ => "",
            },
            Page::Files(Why::New) => "CHOOSE WHERE THE NEW GAME IS SAVED. YOU ARE ASKED BEFORE ONE IS REPLACED",
            Page::Files(Why::Save) => "CHOOSE A FILE. YOU ARE ASKED BEFORE ONE IS REPLACED, AND THE GAME SAVES ITSELF THERE FROM THEN ON",
            Page::Files(Why::Load) => "CHOOSE A GAME. THE ONE YOU PLAY NOW IS SAVED FIRST",
            Page::Names(_) => "CHOOSE ONE AND TYPE: UP TO 16 LETTERS. LEAVE IT EMPTY FOR NO NAME",
            Page::Delete(_) => if g.saves.is_empty() { "THERE ARE NO SAVES LEFT" } else { "CHOOSE THE ONE TO DELETE. YOU ARE ASKED FIRST" },
            Page::Interface => match g.rows().get(g.row) {
                Some(Row::UiSize) => "HOW LARGE THE WRITING AND BOXES ARE WHILE YOU PLAY. FULL PAGES ONLY GET SMALLER",
                Some(Row::Toasts) => "WHAT COMES UP AT THE TOP RIGHT. URGENT IS WHAT CANNOT WAIT, LIKE A THIRSTY PLANT",
                Some(Row::Bell) => "THE BELL AT THE TOP RIGHT, WITH HOW MANY NOTIFICATIONS YOU HAVE NOT READ. FADE AWAY SHOWS IT WHEN ONE COMES",
                Some(Row::Tips) => "WHAT YOU CAN DO WITH THE THING BEFORE YOU, OVER THE BOXES AT THE BOTTOM",
                Some(Row::Games) => "TRIMMING, REMEDIES, FLOWERS AND COOKING AS SMALL GAMES. OFF DOES THEM AT ONCE",
                Some(Row::KeysListed) => "THE LIST OF KEYS AT THE LEFT SIDE OF THE SCREEN",
                Some(Row::Clock) => "HOW THE TIME OF DAY IS TOLD",
                Some(Row::Units) => "FOR SOIL, WATER AND SIZES",
                _ => "",
            },
            Page::Graphics if g.rows().get(g.row) == Some(&Row::Corners) => "SOFT SHADE WHERE THINGS MEET: IN CORNERS, UNDER POTS AND BETWEEN LEAVES",
            Page::Graphics => "LOWER RESOLUTION AND SHADOWS FIRST IF IT RUNS SLOWLY",
            Page::Sound => "HOW LOUD EVERYTHING IS. MP3 FILES IN THE GAME'S MUSIC FOLDER PLAY INSTEAD OF ITS OWN",
            Page::Coop if g.coop.says.is_empty() && g.coop.state == Company::Alone => "ONE HOUSE FOR UP TO FOUR. GAMES ON YOUR NETWORK SHOW UP HERE BY THEMSELVES",
            Page::Coop => &g.coop.says,
            Page::Stats if g.coop.state == Company::Visiting => "THE HOUSE OF YOUR FRIEND. WHAT WAS DONE IN ALL IS COUNTED IN THEIR GAME",
            Page::Stats => "THIS GAME, FROM THE FIRST DAY UNTIL NOW",
            // (Above the pictures of the controls there is no room for one.)
            Page::Main | Page::Controls | Page::Pad => "",
        }.into(),
        Says::MenuNote if g.lesson.is_some() => "A HOUSE TO PRACTISE IN. YOUR OWN IS WAITING FOR YOU".into(),
        Says::MenuNote if g.begun || g.coop.together() => {
            let p = if g.title.is_some() { g.own() } else { p };
            let n = p.pots.iter().filter(|x| x.plant.as_ref().is_some_and(|x| !x.dead)).count();
            let name = if p.name.is_empty() { String::new() } else { format!("{}   ", p.name) };
            format!("{name}DAY {}   PLANTS GROWING: {n}   HARVESTS: {}", p.time.floor(), p.harvests)
        }
        Says::MenuNote => "NEW HERE? THE TUTORIAL SHOWS YOU HOW EVERYTHING IS DONE.".into(),
        Says::Keys => {
            let mut all: Vec<(String, &str)> = Vec::new();
            all.push((g.prompt(Do::Choose), "BAG"));
            // What is carried is turned with what goes along the boxes at other times.
            let along = if g.pad { format!("{} {}", g.prompt(Do::LastKind), g.prompt(Do::NextKind)) } else { "WHEEL".into() };
            all.push((along, if p.has_dug() { "TURN THE PLANT" } else if p.carried.is_some() { "TURN THE POT" } else { "NEXT BOX" }));
            if p.places() {
                all.push((g.prompt(Do::Rotate), "ROTATE"));
            }
            let others = [(Do::Jump, "JUMP"), (Do::Guide, "PLANT GUIDE"), (Do::Notices, "NOTIFICATIONS"), (Do::Harvest, "HARVEST"), (Do::Remove, "REMOVE"), (Do::Undo, "UNDO"), (Do::Snap, if g.settings.snap { "SNAP IS ON" } else { "SNAP IS OFF" }), (Do::Lamp, "LAMP"), (Do::Faster, "TIME")];
            all.extend(others.into_iter().filter(|x| !g.pad || g.settings.binds.pad(x.0).is_some()).map(|(what, word)| (g.prompt(what), word)));
            if g.coop.together() {
                let friends = [(Do::Chat, "CHAT"), (Do::Ping, "PING")];
                all.extend(friends.into_iter().filter(|x| !g.pad || g.settings.binds.pad(x.0).is_some()).map(|(what, word)| (g.prompt(what), word)));
            }
            all.push((if g.pad { "START" } else { "ESC" }.into(), "MENU"));
            // (All letters are equally wide: what they do stands in a column of its own.)
            let wide = all.iter().map(|x| x.0.chars().count()).max().unwrap_or(0);
            all.iter().map(|(key, does)| format!("{key:<wide$}  {does}")).collect::<Vec<_>>().join("\n")
        }
        Says::BookLast => if g.pad { g.family.label(GamepadButton::LeftTrigger) } else { "Q" }.into(),
        Says::BookNext => if g.pad { g.family.label(GamepadButton::RightTrigger) } else { "E" }.into(),
        Says::BellCount => p.notices.unread().to_string(),
        Says::BellKey => g.prompt(Do::Notices),
        Says::BagTitle => "BAG".into(),
        Says::BagMoney => format!("{}   {}", say(Says::Clock, g), p.purse()),
        Says::BagTab(i) => bag::TABS[i].map_or("ALL", |t| t.name()).into(),
        Says::BagFind | Says::BagFilter | Says::BagTrait(_) | Says::BagValue(..) | Says::BagFits | Says::BagClear | Says::BagMany(_) | Says::BagMore | Says::BagName | Says::BagSort | Says::BagLeft | Says::BagAbout | Says::BagSorts | Says::BagOrder(_) => g.bag.as_ref().map_or(String::new(), |b| of_bag(says, g, b)),
        _ => g.book.as_ref().map_or(String::new(), |b| of_book(says, g, b)),
    }
}

/// What opens the field that is searched by.
fn search_key(g: &Game) -> &'static str {
    if g.pad { g.family.label(GamepadButton::North) } else { "F" }
}

/// What stands in the open bag.
fn of_bag(says: Says, g: &Game, b: &Bag) -> String {
    let p = &g.play;
    let about = |i: usize| b.says(p)[i].clone();
    match says {
        Says::BagFind => b.search.says(search_key(g)),
        Says::BagFilter => {
            let key = if g.pad { g.family.label(GamepadButton::RightTrigger2) } else { "X" };
            match b.sieved() {
                0 => format!("[{key}]  FILTER"),
                n => format!("[{key}]  FILTER: {n} ON"),
            }
        }
        Says::BagTrait(t) => t.name().into(),
        Says::BagValue(t, i) => t.values().get(i).copied().unwrap_or_default().into(),
        Says::BagClear => "CLEAR".into(),
        Says::BagFits => {
            let many = b.things(p).len();
            format!("{many} {} HERE", if many == 1 { "THING" } else { "THINGS" })
        }
        Says::BagMany(i) => b.things(p).get(b.top * bag::ACROSS + i).map_or(String::new(), |item| super::bar::many(g, *item)),
        Says::BagMore => {
            let (many, first) = (b.things(p).len(), b.top * bag::ACROSS);
            let seen = bag::ACROSS * bag::ROWS;
            if b.search.on() && many <= seen { format!("{many} FOUND") } else if many <= seen { String::new() } else { format!("{} TO {} OF {many}", first + 1, (first + seen).min(many)) }
        }
        Says::BagName => about(0),
        Says::BagSorts => format!("[{}]  SORT BY", if g.pad { g.family.label(GamepadButton::LeftTrigger2) } else { "R" }),
        Says::BagOrder(by) => b.sort.says(by).into(),
        Says::BagSort => about(1),
        Says::BagLeft => about(2),
        Says::BagAbout => about(3),
        _ => String::new(),
    }
}

/// What stands on the page of an open book.
fn of_book(says: Says, g: &Game, b: &Reading) -> String {
    let (p, cart) = (&g.play, &g.cart);
    let line_at = |i: usize| b.lines(p, cart).get(b.top + i).copied();
    let line = |i: usize| line_at(i).map(|l| b.says(l, p, cart)).unwrap_or_default();
    let label = |button: GamepadButton| g.family.label(button);
    match says {
        Says::BookFind => b.search.says(search_key(g)),
        // (The page is said by its tab: with that beside it, the line would be too long for the clock.)
        Says::BookTitle if b.book == Book::Notices && p.notices.unread() > 0 => format!("{}  {} NEW", b.book.title(), p.notices.unread()),
        Says::BookTitle => b.book.title().into(),
        Says::BookMoney => format!("{}   {}", say(Says::Clock, g), p.purse()),
        Says::BookTab(i) => b.book.tabs().get(i).map_or(String::new(), |t| t.name(p, cart)),
        Says::BookLine(i) => line(i).0,
        Says::BookPrice(i) => line(i).1,
        Says::BookMore => {
            let (many, last) = (b.lines(p, cart).len(), b.top + SHOWN);
            // The encyclopedia says how many there are of each sort, whether they all fit or not.
            if b.book == Book::Guide && !b.search.on() {
                let what = if b.now() == Tab::Ails { "PESTS AND DISEASES" } else { "PLANTS" };
                let seen = if many > SHOWN { format!("   ({} TO {} ARE SHOWN)", b.top + 1, last.min(many)) } else { String::new() };
                return format!("{many} {what} IN ALL{seen}");
            }
            if b.search.on() && many <= SHOWN && !matches!(line_at(0), Some(Line::Empty(_))) { format!("{many} FOUND") } else if many <= SHOWN { String::new() } else { format!("{} TO {} OF {many}", b.top + 1, last.min(many)) }
        }
        Says::BookName => b.card(p, cart).title,
        Says::BookUnder => b.card(p, cart).under,
        Says::BookText => b.card(p, cart).text,
        Says::BookDoes => b.card(p, cart).does,
        Says::BookLess => "-".into(),
        Says::BookMoreOf => "+".into(),
        Says::BookWant(i) => line_at(i).filter(|l| !matches!(l, Line::Item(item) if item.once())).and_then(|l| b.steps(l, p, cart)).map_or(String::new(), |n| n.to_string()),
        Says::BookSaid => b.said.clone(),
        Says::BookSellAll => b.for_all(p).map_or(String::new(), |does| format!("[{}]  {does}", if g.pad { label(GamepadButton::West) } else { "R" })),
        Says::BookSorts => format!("[{}]  SORT", if g.pad { label(GamepadButton::West) } else { "R" }),
        Says::BookSort(by) => b.sort.says(by).into(),
        _ => String::new(),
    }
}
