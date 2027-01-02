//! Everything that is written: the clock, the tools, what to do next, how a plant is, and who
//! somebody is. The menu is in `face/menu.rs`, and all the words in `face/texts.rs`.

mod asks;
mod bag;
mod bar;
mod board;
mod chat;
mod chore;
mod books;
mod fades;
mod marks;
pub mod menu;
mod texts;
mod report;
mod sheets;
mod toasts;

pub use books::PAGE;
pub use bag::PAGE as BAG_PAGE;
/// What is left free around a page that is as large as the window lets it be.
pub const AROUND: Vec2 = Vec2::new(16.0, 12.0);
pub use bar::Pictures;
pub use books::PICTURE;
pub use menu::Pressed;

use crate::{
    sieve::Trait,
    books::{Book, By, Line},
    folk,
    game::{Game, Rules},
    house::Site,
    menu::Page,
    play::{BRIMFUL, Mode},
    settings::Tips,
};
use bevy::{prelude::*, window::PrimaryWindow};
use fades::Fades;
use menu::MenuPlate;
use oz_shell::fit::{DRAWN_FOR, fit, set_scale};
use texts::say;

const CREAM: Color = Color::srgb(0.965, 0.933, 0.867);
const QUIET: Color = Color::srgb(0.80, 0.77, 0.69);
const CLAY: Color = Color::srgb(0.70, 0.33, 0.19);
const LEAF: Color = Color::srgb(0.66, 0.77, 0.42);
const PLATE: Color = Color::srgba(0.09, 0.085, 0.06, 0.80);
/// How dark the shadow under words is.
const SHADOW: f32 = 0.75;
const TROUGH: Color = Color::srgba(0.96, 0.93, 0.87, 0.18);

/// Words that change.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
#[expect(clippy::enum_variant_names, reason = "they are what each of these says")]
enum Says {
    Clock,
    Money,
    Place,
    Weather,
    News,
    /// How fast time goes, for a moment after that was changed.
    Chevrons,
    Hint,
    Likes,
    CardName,
    /// What its pot is filled with, and the fertilizer and the remedy that were added.
    CardSoil,
    CardFood,
    CardCure,
    CardStage,
    CardGrowth,
    CardHealth,
    CardWater,
    CardLight,
    /// What is wrong with the plant.
    CardWrong,
    ToolName,
    /// A small game: what it is, how it goes, and what to do.
    ChoreTitle,
    ChoreScore,
    ChoreSays,
    /// The bag: its pages, how much there is in a box, and what is chosen.
    BagTitle,
    BagMoney,
    BagFind,
    BagFilter,
    BagTrait(Trait),
    BagValue(Trait, usize),
    BagFits,
    BagClear,
    BagTab(usize),
    BagMany(usize),
    BagMore,
    BagName,
    BagSort,
    /// What its seeds can be in the order of.
    BagSorts,
    BagOrder(By),
    BagLeft,
    BagAbout,
    MenuTitle,
    MenuRow(usize),
    MenuValue(usize),
    /// A label on the picture of the controls, and the key that it leads to.
    BoardName(usize),
    BoardKey(usize),
    MenuArrow(usize),
    Pick(usize),
    MenuNote,
    /// Which build this is, at the bottom of the menu.
    MenuBuild,
    /// That a new key is waited for.
    MenuListens,
    FilmTitle,
    FilmSays,
    /// The story: where it is, and what to do next.
    Chapter,
    Goal,
    LessonStep,
    LessonTitle,
    LessonSays,
    Keys,
    BookTitle,
    BookMoney,
    BookFind,
    /// What turns to the last tab and to the next.
    BookLast,
    BookNext,
    BookTab(usize),
    BookLine(usize),
    BookPrice(usize),
    BookMore,
    BookName,
    BookUnder,
    BookText,
    BookDoes,
    BookLess,
    BookMoreOf,
    /// How many of a line are in the cart.
    BookWant(usize),
    BookSaid,
    BellCount,
    BellKey,
    /// What puts the shop in order, and its buttons.
    BookSorts,
    BookSellAll,
    BookSort(By),
    /// The box that asks, and its two buttons.
    AsksTitle,
    AsksText,
    Answer(asks::Which),
}

impl Says {
    /// Whether it is on something that is shut: the menu, or a book.
    fn is_hidden(self, g: &Game) -> bool {
        match self {
            Says::MenuTitle | Says::MenuRow(_) | Says::MenuValue(_) | Says::MenuArrow(_) | Says::MenuNote | Says::MenuBuild | Says::MenuListens => !g.paused,
            Says::BoardName(_) | Says::BoardKey(_) => !(g.paused && g.page.pictured()),
            Says::Pick(_) => g.drop.is_none(),
            Says::BagTab(_) | Says::BagMany(_) | Says::BagName | Says::BagSort | Says::BagLeft | Says::BagAbout | Says::BagMore | Says::BagTitle | Says::BagMoney | Says::BagFind | Says::BagFilter | Says::BagTrait(_) | Says::BagValue(..) | Says::BagFits | Says::BagClear | Says::BagSorts | Says::BagOrder(_) => g.bag.is_none(),
            Says::BookFind | Says::BookTab(_) | Says::BookLine(_) | Says::BookPrice(_) | Says::BookWant(_) | Says::BookName | Says::BookUnder | Says::BookText => g.book.is_none(),
            _ => false,
        }
    }
}

/// Bars that fill.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
enum Fills {
    Growth,
    Water,
    Light,
    Health,
}

/// What is there only at times.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
enum Shows {
    Playing,
    Film,
    Menu,
    MenuRow(usize),
    /// A slider, for the rows that have one.
    Slider(usize),
    /// The pages of the controls, and the two pictures.
    Board,
    Keyboard,
    Controller,
    Picks,
    Pick(usize),
    Lesson,
    Story,
    /// The clock and the keys, which the bag lies over.
    Corner,
    /// What the keys do.
    Keys,
    /// What is in the hand.
    Held,
    Boxes,
    /// What can be done with what is looked at.
    Hint,
    Bag,
    BagBox(usize),
    News,
    Card,
    Book,
    BookTab(usize),
    BookLine(usize),
    /// A notification, which has a mark before it.
    BookMark(usize),
    BookDoes,
    /// To take one out of the cart again.
    BookSteps(usize),
    BookFewer(usize),
    BookMore(usize),
    /// The bell with the number of notifications.
    Bell,
    BellCount,
    BookSort,
    BookSellAll,
    /// A button that is only there where that order makes sense.
    Order(By),
    BagSorts,
    BagOrder(By),
    /// The panel with the filters, a row of it, and what stands there otherwise.
    BagSieve,
    BagTrait(Trait),
    BagTold,
    Asks,
    Answer(asks::Which),
    /// Behind the rows of the main menu, whose pictures are to be seen beside it.
    Side,
    /// Only for a pot with a plant in it.
    Bar(bool),
    /// What is wrong with the plant, if anything is.
    Wrong,
    Food,
    Cure,
}

/// The name over somebody's head, by their place among the others.
#[derive(Component)]
struct NameOver(usize);

#[derive(Component)]
struct Dot;
/// It is dark for whoever sleeps.
#[derive(Component)]
struct Night;
/// Covers the film at its cuts.
#[derive(Component)]
struct Shade;

fn words(c: &mut ChildSpawnerCommands, says: Says, size: f32, colour: Color) {
    c.spawn((says, words_of(size, colour)));
}

/// Words to be filled in, with a shadow under them, to be read over a bright window as well.
fn words_of(size: f32, colour: Color) -> impl Bundle {
    let shadow = TextShadow { offset: Vec2::splat(1.5), color: Color::srgba(0.0, 0.0, 0.0, SHADOW) };
    (Text::new(""), TextFont::from_font_size(size), TextColor(colour), TextLayout::justify(Justify::Left), shadow)
}

/// How far the tip is over the name of what is in the hand: clearly two things.
const TIP_OVER_NAME: f32 = 50.0;

fn column(gap: f32) -> Node {
    Node { flex_direction: FlexDirection::Column, row_gap: px(gap), ..default() }
}

/// Across the whole window at a height over its lower edge, with what is in it in the middle.
fn across(bottom: f32) -> Node {
    Node { position_type: PositionType::Absolute, left: px(0.0), right: px(0.0), bottom: px(bottom), justify_content: JustifyContent::Center, ..default() }
}

fn build(mut commands: Commands) {
    let whole = Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() };
    // (Under the clock, which can be seen to go on.)
    commands.spawn((Night, GlobalZIndex(-1), whole.clone(), BackgroundColor(Color::NONE)));
    commands.spawn((Shows::Playing, whole.clone(), Visibility::Hidden)).with_children(|c| {
        c.spawn((Dot, Node { position_type: PositionType::Absolute, left: Val::Percent(50.0), top: Val::Percent(50.0), width: px(7.0), height: px(7.0), margin: UiRect { left: px(-3.5), top: px(-3.5), ..default() }, border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(CREAM)));
        // At the left, one under the other: the clock, the story, and the keys.
        c.spawn(Node { position_type: PositionType::Absolute, left: px(12.0), top: px(10.0), align_items: AlignItems::FlexStart, ..column(8.0) }).with_children(|c| {
            c.spawn((Shows::Corner, Node { padding: UiRect::axes(px(12.0), px(8.0)), border_radius: BorderRadius::all(px(10.0)), ..column(4.0) }, BackgroundColor(PLATE))).with_children(|c| {
                words(c, Says::Clock, 26.0, CREAM);
                words(c, Says::Place, 16.0, CREAM);
                words(c, Says::Weather, 14.0, CREAM);
                words(c, Says::Money, 18.0, LEAF);
            });
            c.spawn((Shows::Story, Node { padding: UiRect::axes(px(12.0), px(7.0)), border_radius: BorderRadius::all(px(10.0)), ..column(3.0) }, BackgroundColor(PLATE))).with_children(|c| {
                words(c, Says::Chapter, 14.0, LEAF);
                words(c, Says::Goal, 15.0, CREAM);
            });
            c.spawn((Shows::Keys, Node { padding: UiRect::axes(px(8.0), px(5.0)), border_radius: BorderRadius::all(px(7.0)), ..default() }, BackgroundColor(PLATE))).with_children(|c| words(c, Says::Keys, KEYS, CREAM));
        });
        c.spawn((Shows::News, Node { position_type: PositionType::Absolute, left: px(0.0), right: px(0.0), top: px(18.0), justify_content: JustifyContent::Center, ..default() })).with_children(|c| {
            c.spawn((Node { padding: UiRect::axes(px(16.0), px(9.0)), border_radius: BorderRadius::all(px(8.0)), ..default() }, BackgroundColor(PLATE))).with_children(|c| {
                words(c, Says::News, 17.0, CREAM);
                words(c, Says::Chevrons, 34.0, LEAF);
            });
        });
        // The tutorial, under where the news stands.
        c.spawn((Shows::Lesson, Node { position_type: PositionType::Absolute, left: px(0.0), right: px(0.0), top: px(68.0), justify_content: JustifyContent::Center, ..default() })).with_children(|c| {
            c.spawn((Node { width: px(620.0), padding: UiRect::axes(px(18.0), px(12.0)), border_radius: BorderRadius::all(px(10.0)), ..column(5.0) }, BackgroundColor(PLATE))).with_children(|c| {
                words(c, Says::LessonStep, 13.0, LEAF);
                words(c, Says::LessonTitle, 22.0, CREAM);
                words(c, Says::LessonSays, 16.0, CREAM);
            });
        });
        card(c);
        toasts::build(c);
        // What can be done here, on a plate: over a bright lawn it could not be read else.
        c.spawn((Shows::Hint, across(bar::OVER + TIP_OVER_NAME))).with_children(|c| {
            c.spawn((Fades::Hint, Node { align_items: AlignItems::Center, padding: UiRect::axes(px(16.0), px(6.0)), border_radius: BorderRadius::all(px(8.0)), ..column(2.0) }, BackgroundColor(PLATE))).with_children(|c| {
                words(c, Says::Hint, 18.0, CREAM);
                words(c, Says::Likes, 14.0, CREAM);
            });
        });
        c.spawn((Shows::Held, across(bar::OVER))).with_children(|c| {
            c.spawn((Fades::Held, Node { padding: UiRect::axes(px(12.0), px(3.0)), border_radius: BorderRadius::all(px(7.0)), ..default() }, BackgroundColor(PLATE))).with_children(|c| words(c, Says::ToolName, 17.0, CREAM));
        });
        bar::build(c);
        chore::build(c);
        chat::build(c);
        // What the keys do, down the left side. (Smaller than writing is elsewhere, because the owner wants
        // it out of the way: it is there to be glanced at.)
        const KEYS: f32 = 11.0;
    });
    commands.spawn(whole.clone()).with_children(report::build);
    commands.spawn((Shows::Film, GlobalZIndex(3), whole.clone())).with_children(|c| {
        c.spawn((Shade, whole.clone(), BackgroundColor(Color::BLACK)));
        const BAR: f32 = 64.0;
        let bar = Node { position_type: PositionType::Absolute, left: px(0.0), right: px(0.0), height: px(BAR), align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default() };
        c.spawn((Node { top: px(0.0), ..bar.clone() }, BackgroundColor(Color::BLACK)));
        c.spawn((Node { bottom: px(0.0), ..bar }, BackgroundColor(Color::BLACK))).with_children(|c| {
            c.spawn((Text::new("CLICK OR PRESS ANY KEY TO SKIP"), TextFont::from_font_size(14.0), TextColor(QUIET)));
        });
        c.spawn(across(BAR + 34.0)).with_children(|c| words(c, Says::FilmSays, 26.0, CREAM));
        c.spawn(across(330.0)).with_children(|c| words(c, Says::FilmTitle, 64.0, CREAM));
    });
    menu::build(&mut commands, whole);
    books::build(&mut commands);
    bag::build(&mut commands);
    asks::build(&mut commands);
    board::build(&mut commands);
}

/// Whatever is not as it should be.
/// Fertilizer, and remedies.
const FOOD: Color = Color::srgb(0.47, 0.86, 0.38);
const CURE: Color = Color::srgb(0.80, 0.62, 1.0);
/// Notifications that were read.
const READ: Color = Color::srgb(0.60, 0.575, 0.51);
/// The names of exotic plants.
const GOLD: Color = Color::srgb(1.0, 0.80, 0.28);
const WARNS: Color = Color::srgb(0.93, 0.52, 0.30);
/// What the bars of a plant are filled with, if all is well and if not: so dark that the word over it can be read.
const FULL: Color = Color::srgb(0.27, 0.42, 0.16);
const LACKS: Color = Color::srgb(0.62, 0.25, 0.10);
/// How high such a bar is.
const BAR: f32 = 19.0;

/// How the pot that is looked at is doing.
fn card(c: &mut ChildSpawnerCommands) {
    let node = Node { position_type: PositionType::Absolute, left: Val::Percent(54.0), top: Val::Percent(33.0), width: px(290.0), padding: UiRect::axes(px(16.0), px(14.0)), border_radius: BorderRadius::all(px(10.0)), ..column(7.0) };
    c.spawn((Shows::Card, node, BackgroundColor(PLATE))).with_children(|c| {
        words(c, Says::CardName, 22.0, CREAM);
        words(c, Says::CardSoil, 13.0, QUIET);
        c.spawn((Shows::Food, Node::default())).with_children(|c| words(c, Says::CardFood, 13.0, FOOD));
        c.spawn((Shows::Cure, Node::default())).with_children(|c| words(c, Says::CardCure, 13.0, CURE));
        words(c, Says::CardStage, 14.0, CREAM);
        for (what, fills, note) in [("GROWTH", Fills::Growth, Says::CardGrowth), ("WATER", Fills::Water, Says::CardWater), ("LIGHT", Fills::Light, Says::CardLight), ("HEALTH", Fills::Health, Says::CardHealth)] {
            let plant_only = matches!(fills, Fills::Growth | Fills::Health);
            c.spawn((Shows::Bar(plant_only), Node { column_gap: px(10.0), align_items: AlignItems::Center, ..default() })).with_children(|c| {
                c.spawn((Text::new(what), TextFont::from_font_size(13.0), TextColor(QUIET), Node { width: px(62.0), ..default() }));
                let bar = Node { width: px(186.0), height: px(BAR), border_radius: BorderRadius::all(px(6.0)), overflow: Overflow::clip(), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() };
                c.spawn((bar, BackgroundColor(TROUGH))).with_children(|c| {
                    c.spawn((fills, Node { position_type: PositionType::Absolute, left: px(0.0), width: Val::Percent(0.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(FULL)));
                    // In the middle of the bar, over what fills it.
                    words(c, note, 13.0, CREAM);
                });
            });
        }
        // (Nothing at all where nothing is wrong.)
        c.spawn((Shows::Wrong, Node::default())).with_children(|c| words(c, Says::CardWrong, 13.0, WARNS));
    });
}

/// The field that is searched by, in the bag and in the books: wide enough for all that can be typed.
fn field() -> Node {
    const WIDE: f32 = 260.0;
    Node { width: px(WIDE), padding: UiRect::axes(px(12.0), px(5.0)), border_radius: BorderRadius::all(px(7.0)), ..default() }
}

fn write(game: Res<Game>, mut all: Query<(&Says, &mut Text)>) {
    for (says, mut text) in &mut all {
        // What nobody sees is not made anew in every frame.
        if says.is_hidden(&game) {
            continue;
        }
        let now = say(*says, &game);
        if text.0 != now {
            text.0 = now;
        }
    }
}

/// The names of exotic plants are in gold, wherever they stand.
fn gild(game: Res<Game>, mut all: Query<(&Says, &mut TextColor)>) {
    use crate::{plants::{Chapter, Species}, stock::Item};
    let of = |line: &Line| match line {
        Line::Plant(id) => game.play.pot(*id).and_then(|p| p.plant.as_ref()).map(|p| p.species),
        Line::Harvest(s) | Line::Species(s) | Line::Item(Item::Seeds(s)) => Some(*s),
        _ => None,
    };
    let exotic = |s: Option<Species>| s.is_some_and(|s| s.entry().chapter == Chapter::Exotic);
    let lines = game.book.as_ref().map_or(Vec::new(), |b| b.lines(&game.play, &game.cart));
    let line = |i: usize| game.book.as_ref().and_then(|b| lines.get(if i == CHOSEN { b.row } else { b.top + i })).and_then(of);
    /// Stands for the line that is chosen, whichever it is.
    const CHOSEN: usize = usize::MAX;
    for (says, mut ink) in &mut all {
        let gold = match says {
            Says::CardName => exotic(game.play.aimed().and_then(|p| p.plant.as_ref()).map(|p| p.species)),
            Says::BagName => exotic(game.bag.as_ref().and_then(|b| b.held(&game.play)).and_then(|i| if let Item::Seeds(s) = i { Some(s) } else { None })),
            Says::BookLine(i) => exotic(line(*i)),
            Says::BookName => exotic(line(CHOSEN)),
            Says::BookPrice(_) | Says::BagTab(_) => false,
            _ => continue,
        };
        // (What was read already steps back.)
        let read = matches!(says, Says::BookLine(i) | Says::BookPrice(i) if game.book.as_ref().is_some_and(|b| b.row != b.top + i && b.notice(b.top + i, &game.play, &lines).is_some_and(|n| n.read)));
        // (And so does a page of the bag with nothing on it.)
        let bare = matches!(says, Says::BagTab(i) if !crate::bag::Bag::has_any(*i, &game.play));
        ink.set_if_neq(TextColor(if gold { GOLD } else if read || bare { READ } else { CREAM }));
    }
}

fn fill(game: Res<Game>, mut bars: Query<(&Fills, &mut Node, &mut BackgroundColor)>) {
    let Some(pot) = game.play.aimed() else { return };
    let plant = pot.plant.as_ref();
    for (what, mut node, mut colour) in &mut bars {
        let (share, good) = match what {
            Fills::Growth => (plant.map_or(0.0, |p| p.young.map_or(p.age, |y| y.far)), true),
            Fills::Water => (pot.wet / BRIMFUL, pot.wet >= crate::play::DRY && pot.wet <= crate::play::SWAMP),
            Fills::Light => { let l = game.play.light_on(pot); (l, plant.is_none_or(|p| l >= p.species.def().light.0 * 0.8)) }
            Fills::Health => (plant.map_or(0.0, |p| p.health), plant.is_none_or(|p| p.health > 0.6 && p.sick.is_none())),
        };
        let wide = Val::Percent((share.clamp(0.0, 1.0) * 100.0).round());
        if node.width != wide {
            node.width = wide;
        }
        colour.set_if_neq(BackgroundColor(if good { FULL } else { LACKS }));
    }
}

fn show(
    game: Res<Game>,
    mut all: Query<(&Shows, &mut Node, &mut Visibility)>,
    mut menu: Query<(&MenuPlate, &mut BackgroundColor), (Without<Dot>, Without<books::Presses>, Without<bag::Presses>)>,
    mut dot: Query<&mut BackgroundColor, (With<Dot>, Without<MenuPlate>, Without<books::Presses>, Without<bag::Presses>)>,
) {
    let p = &game.play;
    let pot = p.aimed();
    let rows = game.rows();
    let picks = game.drop.and_then(|(row, _)| game.picks(row)).map_or(0, |p| p.0.len());
    let lines = game.book.as_ref().map_or(0, |b| b.lines(p, &game.cart).len().saturating_sub(b.top));
    let first = game.reads().and_then(|b| b.lines(p, &game.cart).first().copied());
    let boxes = game.bag.as_ref().map_or(0, |b| b.things(p).len().saturating_sub(b.top * crate::bag::ACROSS));
    let does = game.book.as_ref().is_some_and(|b| !b.card(p, &game.cart).does.is_empty());
    for (what, mut node, mut seen) in &mut all {
        let yes = match what {
            // (In the dark of the night there is only the account of the day.)
            Shows::Playing => !(p.night.is_some() && p.dark() >= 1.0) && !game.paused && !game.filmed && game.film.is_none() && game.book.is_none(),
            Shows::Film => game.film.is_some(),
            Shows::Menu => game.paused,
            Shows::MenuRow(i) => *i < rows.len() && !game.page.pictured(),
            Shows::Slider(i) => rows.get(*i).is_some_and(|r| r.slides()),
            Shows::Board => game.paused && game.page.pictured(),
            Shows::Keyboard => game.page == Page::Controls,
            Shows::Controller => game.page == Page::Pad,
            Shows::Picks => game.drop.is_some(),
            Shows::Pick(i) => *i < picks,
            Shows::Lesson => game.lesson.is_some(),
            Shows::Story => p.mode == Mode::Story && game.lesson.is_none() && game.bag.is_none(),
            Shows::Asks => game.asks.is_some(),
            Shows::Answer(which) => game.asks.as_ref().is_some_and(|a| a.buttons().contains(which)),
            Shows::Side => game.paused && !game.page.pictured(),
            // (A small game needs the room.)
            Shows::Boxes => p.chore.is_none(),
            Shows::Held => game.hands_free() && p.chore.is_none(),
            Shows::Hint => game.hands_free() && !p.hint.is_empty(),
            Shows::Corner => game.bag.is_none(),
            Shows::Keys => game.bag.is_none() && p.chore.is_none() && game.settings.keys_listed,
            Shows::Bag => game.bag.is_some() && !game.paused,
            Shows::BagBox(i) => *i < boxes,
            Shows::News => p.news.1 > 0.0,
            Shows::Book => game.reads().is_some(),
            Shows::BookTab(i) => game.book.as_ref().is_some_and(|b| *i < b.book.tabs().len()),
            Shows::BookLine(i) => *i < lines,
            Shows::BookMark(_) => game.reads().is_some_and(|b| b.book == Book::Notices) && !matches!(first, Some(Line::Empty(_))),
            Shows::BookDoes => does,
            Shows::BookSteps(i) => game.reads().is_some_and(|b| b.lines(p, &game.cart).get(b.top + *i).is_some_and(|l| b.steps(*l, p, &game.cart).is_some())),
            Shows::BookFewer(i) | Shows::BookMore(i) => game.reads().is_some_and(|b| b.lines(p, &game.cart).get(b.top + *i).is_some_and(|l| b.less_or_more(*l, p, &game.cart)[matches!(what, Shows::BookMore(_)) as usize])),
            Shows::Bell => game.settings.bell != Tips::Off && game.bag.is_none(),
            Shows::BellCount => p.notices.unread() > 0,
            Shows::Order(by) => game.reads().is_some_and(|b| b.offers(*by)),
            Shows::BagSorts => game.bag.is_some(),
            Shows::BagSieve => game.bag.as_ref().is_some_and(|b| b.sifts.is_some()),
            Shows::BagTold => game.bag.as_ref().is_some_and(|b| b.sifts.is_none()),
            Shows::BagTrait(t) => game.bag.as_ref().is_some_and(|b| b.sifts_by().contains(t)),
            Shows::BagOrder(by) => game.bag.as_ref().is_some_and(|b| b.offers(*by)),
            Shows::BookSort => game.reads().is_some_and(|b| b.sorts()),
            Shows::BookSellAll => game.reads().is_some_and(|b| b.for_all(p).is_some()),
            Shows::Card => pot.is_some() && game.hands_free() && p.chore.is_none(),
            Shows::Food => pot.is_some_and(|x| x.fed.is_some()),
            Shows::Cure => pot.is_some_and(|x| x.plant.as_ref().is_some_and(|p| p.guard.is_some())),
            Shows::Wrong => pot.is_some_and(|x| !p.wrong_with(x).is_empty()),
            Shows::Bar(plant_only) => pot.is_some_and(|x| if *plant_only { x.plant.as_ref().is_some_and(|p| !p.dead) } else { true }),
        };
        // Bars that are not needed leave no gap.
        let display = if yes { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
        seen.set_if_neq(Visibility::Inherited);
    }
    for (row, mut colour) in &mut menu {
        colour.set_if_neq(BackgroundColor(if row.0 == game.row { CLAY } else { Color::NONE }));
    }
    for mut colour in &mut dot {
        colour.set_if_neq(BackgroundColor(if game.bag.is_some() || p.chore.is_some() { Color::NONE } else if pot.is_some() || p.thing.is_some() || p.aim_shelf.is_some() || p.ghost.is_some_and(|g| g.fits) || p.shelf_ghost.is_some_and(|g| g.fits) { LEAF } else { CREAM }));
    }
}

/// The film goes dark from one shot to the next.
fn shade(game: Res<Game>, mut all: Query<&mut BackgroundColor, With<Shade>>) {
    let dark = game.film.as_ref().map_or(0.0, |f| f.dark());
    for mut colour in &mut all {
        colour.set_if_neq(BackgroundColor(Color::srgba(0.0, 0.0, 0.0, dark)));
    }
}

/// It goes dark for whoever goes to bed, and light again in the morning; and between two pictures of
/// the main menu.
fn sleep(game: Res<Game>, mut all: Query<&mut BackgroundColor, With<Night>>) {
    for mut colour in &mut all {
        colour.set_if_neq(BackgroundColor(Color::srgba(0.0, 0.0, 0.0, game.title.as_ref().map_or(game.play.dark(), |t| t.dark()))));
    }
}

/// Who that is, over their heads.
fn names(
    mut commands: Commands,
    game: Res<Game>,
    eye: Query<(&Camera, &Transform), With<crate::scene::Eye>>,
    scale: Res<UiScale>,
    mut old: Query<(Entity, &NameOver, &mut Node, &mut BackgroundColor, &Children)>,
    mut words: Query<&mut Text>,
) {
    let others = if game.paused || game.film.is_some() || game.book.is_some() || game.play.asleep() { &[][..] } else { &game.play.others };
    let Ok((camera, from)) = eye.single() else { return };
    let from = &GlobalTransform::from(*from);
    const OVER: f32 = 2.0;
    const WIDE: f32 = 180.0;
    let mut there = 0;
    for (e, name, mut node, mut colour, inside) in &mut old {
        there = there.max(name.0 + 1);
        let Some(o) = others.get(name.0) else {
            commands.entity(e).despawn();
            continue;
        };
        // Through walls too, so that friends find each other; but not from one house to another.
        let at = o.body.feet + Vec3::Y * OVER;
        let seen = Site::at(o.body.feet) == game.play.site();
        match camera.world_to_viewport(from, at).ok().filter(|_| seen) {
            Some(p) => {
                let p = p / scale.0;
                (node.display, node.left, node.top) = (Display::Flex, px((p.x - WIDE / 2.0).round()), px(p.y.round()));
            }
            None => node.display = Display::None,
        }
        let c = folk::colour(o.seat);
        colour.set_if_neq(BackgroundColor(Color::linear_rgb(c.x, c.y, c.z)));
        for w in inside.iter() {
            if let Ok(mut text) = words.get_mut(w) && text.0 != o.name {
                text.0.clone_from(&o.name);
            }
        }
    }
    for i in there..others.len() {
        let node = Node { position_type: PositionType::Absolute, width: px(WIDE), justify_content: JustifyContent::Center, display: Display::None, padding: UiRect::axes(px(8.0), px(2.0)), border_radius: BorderRadius::all(px(7.0)), ..default() };
        commands.spawn((NameOver(i), node, BackgroundColor(PLATE))).with_children(|c| { c.spawn((Text::new(""), TextFont::from_font_size(15.0), TextColor(CREAM))); });
    }
}

fn scale(game: Res<Game>, windows: Query<&Window, With<PrimaryWindow>>, mut scale: ResMut<UiScale>) {
    // (Not while a slider is held: it would run away from the pointer.)
    if !game.slid && let Ok(window) = windows.single() {
        let fit = fit(window, DRAWN_FOR);
        set_scale(&mut scale, fit * game.ui_size(Vec2::new(window.width(), window.height()) / fit));
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Pressed>()
        .init_resource::<menu::Reach>()
        .init_resource::<bar::Pictures>()
        .add_systems(Startup, build)
        .add_systems(Update, (menu::point, books::point, books::scroll, bag::point, asks::point).before(Rules))
        .add_systems(Update, (scale, write, fill, show, gild, menu::scroll, menu::arrange, menu::veil, books::light, books::mark, shade, sleep, names, bar::show, bag::light, board::arrange, board::light, asks::light).after(Rules))
        .add_systems(Update, (toasts::show, toasts::ring, marks::show, fades::fade, report::show, chore::show, chat::show).after(Rules));
}
