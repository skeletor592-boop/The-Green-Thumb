//! Every word on the screen, by where it stands.

use super::Says;
use crate::{
    bag::{self, Bag},
    cans::CanKind,
    ails::Cure,
    foods::Food,
    soils::Earth,
    bar::BOXES,
    books::{Line, Reading, SHOWN, Tab},
    game::{Company, Game, NAME_OF_GAME},
    house::{Room, YARD},
    keys::Do,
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
            // (The clock is as good as its rounding: a minute that has just begun is there.)
            let minutes = (p.hour() * 60.0 + 0.01) as u32;
            format!("DAY {}  {:02}:{:02}", p.time.floor(), minutes / 60, minutes % 60)
        }
        Says::Money => format!("${}", p.stock.money),
        Says::Place => {
            let place = Room::at(p.feet).map_or(YARD, Room::name);
            if p.still {
                format!("{place}  TIME IS PAUSED")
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
                Some(x) if x.age >= 1.0 && x.species.def().harvest.is_some() && !(p.tool == Tool::Care && pot.is_some_and(|pot| pot.takes_cure(Cure::ALL[p.cure_kind]).is_ok())) => Do::Harvest,
                _ if pot.is_some() || p.thing.is_some() || p.aim_shelf.is_some() && p.tool == Tool::Hands || p.ghost.is_some_and(|x| x.fits) || p.shelf_ghost.is_some_and(|x| x.fits) => Do::Use,
                _ => return p.hint.clone(),
            };
            format!("[{}]  {}", g.prompt(key), p.hint)
        }
        // What helps against what the plant has comes first.
        Says::Likes if p.carried.is_none() && let Some(sick) = pot.and_then(|x| x.plant.as_ref()).filter(|x| !x.dead).and_then(|x| x.sick) => {
            let picking = if sick.can_pick() { format!(". OR PICK OFF SICK LEAVES: {}", g.prompt(Do::Harvest)) } else { String::new() };
            format!("{}: {}{picking}", sick.ail.def().name, sick.ail.def().fix)
        }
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
        Says::CardStage => pot.map_or(String::new(), |x| match &x.plant {
            Some(p) if p.dead => "WITHERED".into(),
            Some(p) => format!("{}, {}{}", p.species.stage(p.age), x.mood(), match (x.fed.is_some(), p.guard.is_some()) { (true, true) => ", FED, TREATED", (true, _) => ", FED", (_, true) => ", TREATED", _ => "" }),
            None if x.soil > 0.0 => format!("{} {:.0}%, {}", x.mix.name(), x.soil * 100.0, x.mood()),
            None => x.mood().into(),
        }),
        Says::CardWater => pot.map_or(String::new(), |x| match &x.plant {
            Some(p) if !p.dead && x.kind != PotKind::Ground => format!("{}, IN {}", damp(x.wet), x.mix.name()),
            _ => damp(x.wet).into(),
        }),
        Says::CardLight => pot.map_or(String::new(), |x| {
            let light = p.light_on(x);
            let wants = x.plant.as_ref().map(|p| p.species.def().light.0);
            match wants {
                Some(least) if light < least => format!("{}: WANTS MORE", bright(light)),
                _ => bright(light).into(),
            }
        }),
        Says::ToolName => {
            let left = |name: String, item: Item| format!("{name} X{}", p.stock.count(item));
            match p.tool {
                _ if p.carried.is_some() => "CARRYING A POT".into(),
                Tool::Pots => left(PotKind::ALL[p.pot_kind].def().name.into(), Item::Pot(PotKind::ALL[p.pot_kind])),
                Tool::Seeds => left(format!("{} SEEDS", Species::ALL[p.seed_kind].def().name), Item::Seeds(Species::ALL[p.seed_kind])),
                Tool::Food => left(Food::ALL[p.food_kind].def().name.into(), Item::Food(Food::ALL[p.food_kind])),
                Tool::Care => left(Cure::ALL[p.cure_kind].def().name.into(), Item::Cure(Cure::ALL[p.cure_kind])),
                Tool::Shelves => left(ShelfKind::ALL[p.shelf_kind].def().name.into(), Item::Shelf(ShelfKind::ALL[p.shelf_kind])),
                Tool::Soil => format!("{}, {}", Earth::ALL[p.soil_kind].def().name, p.stock.amount(Item::Soil(Earth::ALL[p.soil_kind]))),
                Tool::Water => format!("{} {:.0}%", CanKind::ALL[p.can_kind].def().name, p.can * 100.0),
                tool => tool.name().to_string(),
            }
        }
        Says::AsksTitle => g.asks.as_ref().map_or(String::new(), |a| a.title.clone()),
        Says::AsksText => g.asks.as_ref().map_or("", |a| a.text).into(),
        Says::Answer(which) => g.asks.as_ref().map_or("", |a| a.label(which)).into(),
        Says::AsksHelp => if g.pad { format!("LEFT RIGHT CHOOSE   {} PRESS   {} CLOSE", g.family.label(GamepadButton::South), g.family.label(GamepadButton::East)) } else { "LEFT RIGHT CHOOSE   ENTER PRESS   ESC CLOSE".into() },
        Says::FilmTitle => if g.film.as_ref().is_some_and(|f| f.title()) { NAME_OF_GAME } else { "" }.into(),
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
        Says::MenuHelp if g.typing.is_some() => if g.pad { "D-PAD UP DOWN TO CHOOSE A LETTER, RIGHT FOR THE NEXT, LEFT TO TAKE ONE BACK" } else { "TYPE IT, OR CTRL V TO PASTE. ENTER WHEN DONE, ESC TO LEAVE IT" }.into(),
        Says::MenuHelp if g.drop.is_some() => "UP DOWN TO CHOOSE, ENTER OR CLICK TO TAKE IT, ESC TO CLOSE".into(),
        Says::MenuHelp => match (g.listening, g.page) {
            (Some(what), _) => format!("PRESS THE NEW KEY OR BUTTON FOR {}, OR ESC TO LEAVE IT", what.title()),
            (None, Page::Controls | Page::Pad) => format!("PRESS A LABEL, THEN ITS NEW KEY OR BUTTON. ONE IN USE SWAPS PLACES.   {} OTHER PAGE", if g.pad { format!("{} {}", g.family.label(GamepadButton::LeftTrigger), g.family.label(GamepadButton::RightTrigger)) } else { "Q E".into() }),
            (None, Page::Main) => "UP DOWN TO CHOOSE, ENTER TO PRESS, OR USE THE MOUSE".into(),
            (None, Page::Graphics) => "ENTER OR CLICK OPENS A LIST. DRAG A SLIDER, OR LEFT RIGHT. ESC TO GO BACK".into(),
            (None, Page::Sound) => "DRAG A SLIDER, OR LEFT RIGHT. ESC TO GO BACK".into(),
            (None, Page::Names(_)) => "ENTER OR CLICK, THEN TYPE THE NAME. ESC TO GO BACK".into(),
            (None, Page::Coop | Page::Files(_)) => "ENTER OR CLICK TO CHOOSE. ESC TO GO BACK".into(),
        },
        Says::MenuNote if g.page.pictured() => String::new(),
        Says::MenuNote if !g.said.is_empty() => g.said.clone(),
        Says::MenuNote if g.page != Page::Main => match g.page {
            Page::Files(Why::New) => "WHERE SHOULD THE NEW GAME BE SAVED? THE ONE YOU PLAY NOW IS KEPT, UNLESS YOU OVERWRITE IT",
            Page::Files(Why::Save) => "FROM THEN ON, THE GAME KEEPS SAVING BY ITSELF IN THE FILE YOU CHOOSE",
            Page::Files(Why::Load) => "WHICH GAME DO YOU WANT TO GO ON WITH? THE ONE YOU PLAY NOW IS SAVED FIRST",
            Page::Names(_) => "UP TO 16 LETTERS. LEAVE IT EMPTY FOR NO NAME",
            Page::Graphics if g.rows().get(g.row) == Some(&Row::UiSize) => "HOW LARGE THE WRITING AND BOXES ARE WHILE YOU PLAY. FULL PAGES ONLY GET SMALLER",
            Page::Graphics => "LOWER RESOLUTION AND SHADOWS FIRST IF IT RUNS SLOWLY",
            Page::Sound => "HOW LOUD EVERYTHING IS. MP3 FILES IN THE GAME'S MUSIC FOLDER PLAY INSTEAD OF ITS OWN",
            Page::Coop if g.coop.says.is_empty() && g.coop.state == Company::Alone => "ONE HOUSE FOR UP TO FOUR. GAMES ON YOUR NETWORK SHOW UP HERE BY THEMSELVES",
            Page::Coop => &g.coop.says,
            // (Above the pictures of the controls there is no room for one.)
            Page::Main | Page::Controls | Page::Pad => "",
        }.into(),
        Says::MenuNote if g.lesson.is_some() => "A HOUSE TO PRACTISE IN. YOUR OWN IS WAITING FOR YOU".into(),
        Says::MenuNote if g.begun || g.coop.together() => {
            let p = if g.title.is_some() { g.own() } else { p };
            let n = p.pots.iter().filter(|x| x.plant.as_ref().is_some_and(|x| !x.dead)).count();
            let name = if p.name.is_empty() { String::new() } else { format!("{}.  ", p.name) };
            format!("{name}DAY {}.  PLANTS GROWING: {n}.  HARVESTS: {}.", p.time.floor(), p.harvests)
        }
        Says::MenuNote => "NEW HERE? THE TUTORIAL SHOWS YOU HOW EVERYTHING IS DONE.".into(),
        Says::Keys => {
            let mut all: Vec<(String, &str)> = Vec::new();
            all.push((g.prompt(Do::Choose), "BAG"));
            // What is carried is turned with what goes along the boxes at other times.
            let along = if g.pad { format!("{} {}", g.prompt(Do::LastKind), g.prompt(Do::NextKind)) } else { "WHEEL".into() };
            all.push((along, if p.carried.is_some() { "TURN THE POT" } else { "NEXT BOX" }));
            let others = [(Do::Guide, "PLANT GUIDE"), (Do::Harvest, "HARVEST"), (Do::Remove, "REMOVE"), (Do::Undo, "UNDO"), (Do::Snap, if g.settings.snap { "SNAP IS ON" } else { "SNAP IS OFF" }), (Do::Lamp, "LAMP"), (Do::Faster, "TIME")];
            all.extend(others.map(|(what, word)| (g.prompt(what), word)));
            all.push((if g.pad { "START" } else { "ESC" }.into(), "MENU"));
            // (All letters are equally wide: what they do stands in a column of its own.)
            let wide = all.iter().map(|x| x.0.chars().count()).max().unwrap_or(0);
            all.iter().map(|(key, does)| format!("{key:<wide$}  {does}")).collect::<Vec<_>>().join("\n")
        }
        Says::BookLast => if g.pad { g.family.label(GamepadButton::LeftTrigger) } else { "Q" }.into(),
        Says::BookNext => if g.pad { g.family.label(GamepadButton::RightTrigger) } else { "E" }.into(),
        Says::BagTitle => "BAG".into(),
        Says::BagMoney => format!("{}   ${}", say(Says::Clock, g), p.stock.money),
        Says::BagTab(i) => bag::TABS[i].map_or("ALL", |t| t.name()).into(),
        Says::BagFind | Says::BagMany(_) | Says::BagMore | Says::BagName | Says::BagSort | Says::BagLeft | Says::BagAbout | Says::BagHelp => g.bag.as_ref().map_or(String::new(), |b| of_bag(says, g, b)),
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
    let closes = if b.search.on() { "STOP SEARCHING" } else { "CLOSE" };
    match says {
        Says::BagFind => b.search.says(search_key(g)),
        Says::BagHelp if b.search.typing && g.pad => format!("D-PAD UP DOWN A LETTER\nRIGHT NEXT, LEFT BACK\n{} DONE\n{} STOP SEARCHING", g.family.label(GamepadButton::South), g.family.label(GamepadButton::East)),
        Says::BagHelp if b.search.typing => "TYPE WHAT YOU LOOK FOR\nARROWS CHOOSE, ENTER TAKES\nESC STOP SEARCHING".into(),
        Says::BagMany(i) => b.things(p).get(b.top * bag::ACROSS + i).copied().flatten().map_or(String::new(), |item| if p.stock.count(item) == 0 { "NONE".into() } else { super::bar::many(g, item) }),
        Says::BagMore => {
            let (many, first) = (b.things(p).len(), b.top * bag::ACROSS);
            let seen = bag::ACROSS * bag::ROWS;
            if b.search.on() && many <= seen { format!("{many} FOUND") } else if many <= seen { String::new() } else { format!("{} TO {} OF {many}{}", first + 1, (first + seen).min(many), if g.pad { "" } else { "   WHEEL FOR MORE" }) }
        }
        Says::BagName => about(0),
        Says::BagSort => about(1),
        Says::BagLeft => about(2),
        Says::BagAbout => about(3),
        Says::BagHelp if g.pad => format!("{} TAKE\n{} PUT IN THE BOX BELOW\n{} PLANT GUIDE\n{} {}", g.family.label(GamepadButton::South), g.prompt(Do::Harvest), g.prompt(Do::Guide), g.family.label(GamepadButton::East), closes).replace(&format!("{} PLANT GUIDE\n", g.family.label(GamepadButton::RightTrigger)), ""),
        Says::BagHelp => format!("CLICK TAKE\n{} TO {} PUT IN A BOX BELOW\n{} PLANT GUIDE\nRIGHT CLICK {closes}", g.prompt(Do::Box(0)), g.prompt(Do::Box(BOXES as u8 - 1)), g.prompt(Do::Guide)),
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
        Says::BookTitle if b.search.on() => b.book.title().into(),
        Says::BookTitle => match b.chapter() {
            Some(c) => format!("{}: {}", b.book.title(), c.whole_name()),
            None if b.now() == Tab::Ails => format!("{}: BUGS & DISEASES", b.book.title()),
            None => b.book.title().into(),
        },
        Says::BookMoney => format!("{}   ${}", say(Says::Clock, g), p.stock.money),
        Says::BookTab(i) => b.book.tabs().get(i).map_or(String::new(), |t| t.name(cart)),
        Says::BookLine(i) => line(i).0,
        Says::BookPrice(i) => line(i).1,
        Says::BookMore => {
            let (many, last) = (b.lines(p, cart).len(), b.top + SHOWN);
            if b.search.on() && many <= SHOWN && !matches!(line_at(0), Some(Line::Empty(_))) { format!("{many} FOUND") } else if many <= SHOWN { String::new() } else { format!("{} TO {} OF {many}", b.top + 1, last.min(many)) }
        }
        Says::BookName => b.card(p, cart).title,
        Says::BookUnder => b.card(p, cart).under,
        Says::BookText => b.card(p, cart).text,
        Says::BookDoes => {
            let does = b.card(p, cart).does;
            if does.is_empty() { does } else { format!("[{}]  {does}", if g.pad { label(GamepadButton::South) } else { "ENTER" }) }
        }
        Says::BookLess => "-".into(),
        Says::BookMoreOf => "+".into(),
        Says::BookWant(i) => line_at(i).and_then(|l| b.steps(l, cart)).map_or(String::new(), |n| n.to_string()),
        Says::BookSaid => b.said.clone(),
        Says::BookSorts => format!("[{}]  SORT BY", if g.pad { label(GamepadButton::West) } else { "R" }),
        Says::BookSort(by) => b.sort.says(by).into(),
        Says::BookHelp if b.search.typing && g.pad => format!("D-PAD UP DOWN A LETTER, RIGHT NEXT, LEFT BACK   {} DONE   {} STOP SEARCHING", label(GamepadButton::South), label(GamepadButton::East)),
        Says::BookHelp if b.search.typing => "TYPE WHAT YOU LOOK FOR   ARROWS CHOOSE   ENTER DONE   ESC STOP SEARCHING".into(),
        Says::BookHelp => {
            let count = if b.can_count(p, cart) { "LEFT RIGHT HOW MANY   " } else { "" };
            let back = if g.pad { label(GamepadButton::East) } else { "ESC OR RIGHT CLICK" };
            format!("UP DOWN CHOOSE   {count}{back} {}", if b.search.on() { "STOP SEARCHING" } else { "CLOSE" })
        }
        _ => String::new(),
    }
}
