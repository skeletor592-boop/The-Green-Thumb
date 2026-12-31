//! Every word on the screen, by where it stands.

use super::Says;
use crate::{
    books::{Reading, SHOWN},
    game::{Company, Game, NAME_OF_GAME},
    house::Room,
    keys::Do,
    menu::{Page, Why},
    plants::{PotKind, Species},
    play::{SPEEDS, Tool, bright, damp},
    shelves::ShelfKind,
    stock::Item,
};
use bevy::prelude::GamepadButton;
use oz_input::actions::Action;

/// The name of a kind between its neighbours.
fn beside(names: &[&str], at: usize) -> String {
    let n = names.len();
    format!("{}  <  {}  >  {}", names[(at + n - 1) % n], names[at], names[(at + 1) % n])
}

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
            let place = Room::at(p.feet).map_or("", Room::name);
            if p.still {
                format!("{place}  TIME IS PAUSED")
            } else if p.speed == 0 { place.into() } else { format!("{place}  TIME X{}", SPEEDS[p.speed]) }
        }
        Says::News => p.news.0.clone(),
        // While something is chosen, only that is spoken of.
        Says::Hint | Says::Kinds | Says::Likes if g.chooser.is_some() => String::new(),
        Says::OfferName => g.chooser.map_or(String::new(), |c| c.says(p).0),
        Says::OfferSays => g.chooser.map_or(String::new(), |c| c.says(p).1),
        Says::Hint => {
            let plant = pot.and_then(|x| x.plant.as_ref());
            let key = match plant {
                Some(x) if x.dead => Do::Remove,
                Some(x) if x.age >= 1.0 && x.species.def().harvest.is_some() => Do::Harvest,
                _ if pot.is_some() || p.thing.is_some() || p.aim_shelf.is_some() && p.tool == Tool::Hands || p.ghost.is_some_and(|x| x.fits) || p.shelf_ghost.is_some_and(|x| x.fits) => Do::Use,
                _ => return p.hint.clone(),
            };
            format!("[{}]  {}", g.prompt(key), p.hint)
        }
        Says::Kinds if p.carried.is_some() => String::new(),
        Says::Kinds => match p.tool {
            Tool::Pots => beside(&PotKind::ALL.map(|k| k.def().name), p.pot_kind),
            Tool::Shelves => beside(&ShelfKind::ALL.map(|k| k.def().name), p.shelf_kind),
            Tool::Seeds => beside(&Species::ALL.map(|s| s.def().name), p.seed_kind),
            _ => String::new(),
        },
        Says::Likes if p.tool == Tool::Seeds && p.carried.is_none() => {
            let s = Species::ALL[p.seed_kind].def();
            format!("{}.  ABOUT {} DAYS", s.likes, s.days)
        }
        Says::Likes if p.tool == Tool::Shelves && p.carried.is_none() => ShelfKind::ALL[p.shelf_kind].def().about.into(),
        Says::Likes => String::new(),
        Says::CardName => pot.map_or(String::new(), |x| x.plant.as_ref().map_or(x.kind.def().name, |p| p.species.def().name).into()),
        Says::CardStage => pot.map_or(String::new(), |x| match &x.plant {
            Some(p) if p.dead => "WITHERED".into(),
            Some(p) => format!("{}, {}", p.species.stage(p.age), x.mood()),
            None => format!("SOIL {:.0}%, {}", x.soil * 100.0, x.mood()),
        }),
        Says::CardWater => pot.map_or(String::new(), |x| damp(x.wet).into()),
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
            let name = match p.tool {
                _ if p.carried.is_some() => "CARRYING A POT".into(),
                Tool::Pots => left(PotKind::ALL[p.pot_kind].def().name.into(), Item::Pot(PotKind::ALL[p.pot_kind])),
                Tool::Seeds => left(format!("{} SEEDS", Species::ALL[p.seed_kind].def().name), Item::Seeds(Species::ALL[p.seed_kind])),
                Tool::Shelves => left(ShelfKind::ALL[p.shelf_kind].def().name.into(), Item::Shelf(ShelfKind::ALL[p.shelf_kind])),
                Tool::Soil => format!("SOIL, {:.0} L", p.stock.soil),
                Tool::Water => format!("WATERING CAN {:.0}%", p.can * 100.0),
                tool => tool.name().to_string(),
            };
            format!("[{}]  {name}", g.prompt(Do::Choose))
        }
        Says::FilmTitle => if g.film.as_ref().is_some_and(|f| f.title()) { NAME_OF_GAME } else { "" }.into(),
        Says::LessonStep => g.lesson.as_ref().map_or(String::new(), |l| format!("TUTORIAL  {} OF {}", l.number().0, l.number().1)),
        Says::LessonTitle => g.lesson.as_ref().map_or("", |l| if l.praised() { "WELL DONE" } else { l.step().title() }).into(),
        Says::LessonSays => g.lesson.as_ref().filter(|l| !l.praised()).map_or(String::new(), |l| l.step().says(|what| g.prompt(what), g.pad)),
        Says::FilmSays => g.film.as_ref().map_or("", |f| f.says()).into(),
        Says::MenuTitle => g.page.title().into(),
        Says::MenuRow(i) => g.rows().get(i).map_or(String::new(), |r| r.title(g)),
        Says::MenuValue(i) => g.rows().get(i).map_or(String::new(), |r| r.value(g)),
        Says::MenuPad(i) => g.rows().get(i).filter(|_| g.page == Page::Controls).map_or(String::new(), |r| r.pad_value(g)),
        Says::MenuArrow(i) => if g.rows().get(i).is_some_and(|r| g.picks(*r).is_some()) { "v" } else { "" }.into(),
        Says::Pick(i) => g.drop.and_then(|(row, _)| g.picks(row)?.0.get(i).cloned()).unwrap_or_default(),
        Says::MenuHelp if g.typing.is_some() => if g.pad { "D-PAD UP DOWN TO CHOOSE A LETTER, RIGHT FOR THE NEXT, LEFT TO TAKE ONE BACK" } else { "TYPE IT, OR CTRL V TO PASTE. ENTER WHEN DONE, ESC TO LEAVE IT" }.into(),
        Says::MenuHelp if g.drop.is_some() => "UP DOWN TO CHOOSE, ENTER OR CLICK TO TAKE IT, ESC TO CLOSE".into(),
        Says::MenuHelp => match (g.listening, g.page) {
            (Some(what), _) => format!("PRESS THE NEW KEY OR BUTTON FOR {}, OR ESC TO LEAVE IT", what.title()),
            (None, Page::Controls) => "PRESS A ROW, THEN THE NEW KEY OR CONTROLLER BUTTON FOR IT. ONE THAT IS IN USE SWAPS PLACES".into(),
            (None, Page::Main) => "UP DOWN TO CHOOSE, ENTER TO PRESS, OR USE THE MOUSE".into(),
            (None, Page::Graphics) => "ENTER OR CLICK OPENS A LIST. ESC TO GO BACK".into(),
            (None, Page::Sound) => "DRAG A SLIDER, OR LEFT RIGHT. ESC TO GO BACK".into(),
            (None, Page::Coop | Page::Files(_)) => "ENTER OR CLICK TO CHOOSE. ESC TO GO BACK".into(),
        },
        Says::MenuNote if !g.said.is_empty() => g.said.clone(),
        Says::MenuNote if g.page != Page::Main => match g.page {
            Page::Files(Why::New) => "WHERE SHOULD THE NEW GAME BE SAVED? THE ONE YOU PLAY NOW IS KEPT, UNLESS YOU OVERWRITE IT",
            Page::Files(Why::Save) => "FROM THEN ON, THE GAME KEEPS SAVING BY ITSELF IN THE FILE YOU CHOOSE",
            Page::Files(Why::Load) => "WHICH GAME DO YOU WANT TO GO ON WITH? THE ONE YOU PLAY NOW IS SAVED FIRST",
            Page::Graphics => "LOWER RESOLUTION AND SHADOWS FIRST IF IT RUNS SLOWLY",
            Page::Sound => "HOW LOUD EVERYTHING IS",
            Page::Coop if g.coop.says.is_empty() && g.coop.state == Company::Alone => "ONE HOUSE FOR UP TO FOUR. GAMES ON YOUR NETWORK SHOW UP HERE BY THEMSELVES",
            Page::Coop => &g.coop.says,
            _ => "KEYBOARD AND MOUSE IN WHITE, CONTROLLER IN GREEN. THE WHEEL PICKS KINDS TOO",
        }.into(),
        Says::MenuNote if g.lesson.is_some() => "A HOUSE TO PRACTISE IN. YOUR OWN IS WAITING FOR YOU".into(),
        Says::MenuNote if g.begun || g.coop.together() => {
            let n = p.pots.iter().filter(|x| x.plant.as_ref().is_some_and(|x| !x.dead)).count();
            format!("DAY {}.  PLANTS GROWING: {n}.  HARVESTS: {}.", p.time.floor(), p.harvests)
        }
        Says::MenuNote => "NEW HERE? THE TUTORIAL SHOWS YOU HOW EVERYTHING IS DONE.".into(),
        Says::Keys => {
            if g.chooser.is_some() {
                let point = if g.pad { "STICK" } else { "MOUSE OR WHEEL" };
                let (take, back) = if g.pad { (g.family.label(GamepadButton::South), g.family.label(GamepadButton::East)) } else { ("CLICK", "RIGHT CLICK") };
                return format!("{point} TO CHOOSE   {take} TAKE   {back} BACK");
            }
            let tools = format!("{} CHOOSE", g.prompt(Do::Choose));
            // What is carried is turned with what chooses kinds at other times.
            let kind = if p.carried.is_some() { "TURN THE POT" } else { "KIND" };
            let kinds = if g.pad { format!("{} {} {kind}", g.prompt(Do::LastKind), g.prompt(Do::NextKind)) } else { format!("WHEEL {kind}") };
            let others = [(Do::Guide, "PLANT GUIDE"), (Do::Harvest, "HARVEST"), (Do::Remove, "REMOVE"), (Do::Undo, "UNDO"), (Do::Snap, if g.settings.snap { "SNAP ON" } else { "SNAP OFF" }), (Do::Lamp, "LAMP"), (Do::Faster, "TIME"), (Do::Sleep, "SLEEP")].map(|(what, word)| format!("{} {word}", g.prompt(what)));
            format!("{tools}   {kinds}   {}   {} MENU", others.join("   "), if g.pad { "START" } else { "ESC" })
        }
        _ => g.book.as_ref().map_or(String::new(), |b| of_book(says, g, b)),
    }
}

/// What stands on the page of an open book.
fn of_book(says: Says, g: &Game, b: &Reading) -> String {
    let (p, cart) = (&g.play, &g.cart);
    let line = |i: usize| b.lines(p, cart).get(b.top + i).map(|l| b.says(*l, p, cart)).unwrap_or_default();
    let label = |button: GamepadButton| g.family.label(button);
    match says {
        Says::BookTitle => b.book.title().into(),
        Says::BookMoney => format!("{}   ${}", say(Says::Clock, g), p.stock.money),
        Says::BookLast => if g.pad { label(GamepadButton::LeftTrigger) } else { "Q" }.into(),
        Says::BookNext => if g.pad { label(GamepadButton::RightTrigger) } else { "E" }.into(),
        Says::BookTab(i) => b.book.tabs().get(i).map_or(String::new(), |t| t.name(cart)),
        Says::BookLine(i) => line(i).0,
        Says::BookPrice(i) => line(i).1,
        Says::BookMore => {
            let (many, last) = (b.lines(p, cart).len(), b.top + SHOWN);
            if many <= SHOWN { String::new() } else { format!("{} TO {} OF {many}", b.top + 1, last.min(many)) }
        }
        Says::BookName => b.card(p, cart).title,
        Says::BookUnder => b.card(p, cart).under,
        Says::BookText => b.card(p, cart).text,
        Says::BookDoes => {
            let does = b.card(p, cart).does;
            if does.is_empty() { does } else { format!("[{}]  {does}", if g.pad { label(GamepadButton::South) } else { "ENTER" }) }
        }
        Says::BookLess => "ONE LESS".into(),
        Says::BookSaid => b.said.clone(),
        Says::BookHelp => {
            let count = if b.can_count(p, cart) { "LEFT RIGHT HOW MANY   " } else { "" };
            let back = if g.pad { label(GamepadButton::East) } else { "ESC OR RIGHT CLICK" };
            format!("UP DOWN CHOOSE   {count}{back} CLOSE")
        }
        _ => String::new(),
    }
}
