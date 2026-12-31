//! Everything that is written: the menu, the tools, what to do next, and how a plant is.

use crate::{
    folk,
    game::{COLUMN, Company, Game, Home, MOST_PICKS, MOST_ROWS, NAME_OF_GAME, Page, Row, Rules, Why},
    house::{Room, cast},
    hands::TOOLS,
    keys::Do,
    plants::{PotKind, Species},
    play::{SPEEDS, Tool, bright, damp},
};
use bevy::{prelude::*, ui::{FocusPolicy, RelativeCursorPosition}, window::PrimaryWindow};
use oz_input::actions::Action;
use oz_shell::fit::{DRAWN_FOR, fit, set_scale};

const CREAM: Color = Color::srgb(0.965, 0.933, 0.867);
const QUIET: Color = Color::srgb(0.80, 0.77, 0.69);
const CLAY: Color = Color::srgb(0.70, 0.33, 0.19);
const LEAF: Color = Color::srgb(0.66, 0.77, 0.42);
const PLATE: Color = Color::srgba(0.09, 0.085, 0.06, 0.80);
const TROUGH: Color = Color::srgba(0.96, 0.93, 0.87, 0.18);

/// How high a row of the menu is, and the gap under it.
const ROW: f32 = 32.0;
const ROW_GAP: f32 = 4.0;
const ROW_WIDE: f32 = 540.0;
const ROW_PAD: f32 = 14.0;
/// What a list drops down from, and how high each line of it is.
const FIELD: f32 = 290.0;
const PICK: f32 = 30.0;
const PICK_PAD: f32 = 5.0;
const SLIDER: f32 = 220.0;
const KNOB: f32 = 16.0;
const BAR_HIGH: f32 = 6.0;

/// A row of the menu that was clicked, or a line of the list that is open.
#[derive(Resource, Default)]
pub struct Pressed {
    pub row: Option<Row>,
    pub pick: Option<usize>,
}

/// Words that change.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
enum Says {
    Clock,
    Place,
    News,
    Hint,
    Kinds,
    Likes,
    CardName,
    CardStage,
    CardWater,
    CardLight,
    ToolName(usize),
    MenuTitle,
    MenuRow(usize),
    MenuValue(usize),
    MenuPad(usize),
    MenuArrow(usize),
    Pick(usize),
    MenuNote,
    MenuHelp,
    FilmTitle,
    FilmSays,
    LessonStep,
    LessonTitle,
    LessonSays,
    Keys,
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
    /// The column for a controller's buttons.
    PadColumn(usize),
    Picks,
    Pick(usize),
    Lesson,
    News,
    Card,
    /// Only for a pot with a plant in it.
    Bar(bool),
}

#[derive(Component)]
struct ToolPlate(usize);
#[derive(Component)]
struct MenuPlate(usize);
/// What a row is set to: a plate of its own if it opens a list or is typed in.
#[derive(Component)]
struct Field(usize);
#[derive(Component)]
struct PickPlate(usize);
#[derive(Component)]
struct PickList;
/// A slider: where it can be pressed, how far it is full, and what is dragged.
#[derive(Component)]
struct Track(usize);
#[derive(Component)]
struct Full(usize);
#[derive(Component)]
struct Knob(usize);
/// The name over somebody's head, by their place among the others.
#[derive(Component)]
struct NameOver(usize);

#[derive(Component)]
struct Dot;
/// Covers the film at its cuts.
#[derive(Component)]
struct Shade;

fn words(c: &mut ChildSpawnerCommands, says: Says, size: f32, colour: Color) {
    c.spawn((says, Text::new(""), TextFont::from_font_size(size), TextColor(colour), TextLayout::justify(Justify::Left)));
}

fn column(gap: f32) -> Node {
    Node { flex_direction: FlexDirection::Column, row_gap: px(gap), ..default() }
}

/// Across the whole window at a height over its lower edge, with what is in it in the middle.
fn across(bottom: f32) -> Node {
    Node { position_type: PositionType::Absolute, left: px(0.0), right: px(0.0), bottom: px(bottom), justify_content: JustifyContent::Center, ..default() }
}

fn build(mut commands: Commands) {
    let whole = Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() };
    commands.spawn((Shows::Playing, whole.clone(), Visibility::Hidden)).with_children(|c| {
        c.spawn((Dot, Node { position_type: PositionType::Absolute, left: Val::Percent(50.0), top: Val::Percent(50.0), width: px(7.0), height: px(7.0), margin: UiRect { left: px(-3.5), top: px(-3.5), ..default() }, border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(CREAM)));
        c.spawn(Node { position_type: PositionType::Absolute, left: px(22.0), top: px(18.0), ..column(4.0) }).with_children(|c| {
            words(c, Says::Clock, 26.0, CREAM);
            words(c, Says::Place, 16.0, CREAM);
        });
        c.spawn((Shows::News, Node { position_type: PositionType::Absolute, left: px(0.0), right: px(0.0), top: px(18.0), justify_content: JustifyContent::Center, ..default() })).with_children(|c| {
            c.spawn((Node { padding: UiRect::axes(px(16.0), px(9.0)), border_radius: BorderRadius::all(px(8.0)), ..default() }, BackgroundColor(PLATE))).with_children(|c| words(c, Says::News, 17.0, CREAM));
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
        c.spawn(across(158.0)).with_children(|c| words(c, Says::Hint, 18.0, CREAM));
        c.spawn(across(132.0)).with_children(|c| words(c, Says::Kinds, 17.0, LEAF));
        c.spawn(across(110.0)).with_children(|c| words(c, Says::Likes, 14.0, CREAM));
        c.spawn(Node { column_gap: px(8.0), ..across(46.0) }).with_children(|c| {
            for i in 0..Tool::ALL.len() {
                c.spawn((ToolPlate(i), Node { width: px(118.0), height: px(46.0), align_items: AlignItems::Center, justify_content: JustifyContent::Center, border_radius: BorderRadius::all(px(8.0)), ..default() }, BackgroundColor(PLATE))).with_children(|c| words(c, Says::ToolName(i), 16.0, CREAM));
            }
        });
        c.spawn(across(16.0)).with_children(|c| words(c, Says::Keys, 13.0, QUIET));
    });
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
    let page = Node { padding: UiRect::axes(px(64.0), px(30.0)), row_gap: px(6.0), flex_direction: FlexDirection::Column, justify_content: JustifyContent::Center, align_items: AlignItems::FlexStart, ..whole };
    commands.spawn((Shows::Menu, GlobalZIndex(2), page, BackgroundColor(Color::srgba(0.05, 0.047, 0.03, 0.68)))).with_children(|c| {
        words(c, Says::MenuTitle, 48.0, CREAM);
        words(c, Says::MenuNote, 16.0, QUIET);
        // Rows go down, and on in another column.
        let rows = Node { height: px(COLUMN as f32 * (ROW + ROW_GAP)), margin: UiRect { top: px(14.0), bottom: px(8.0), ..default() }, flex_wrap: FlexWrap::Wrap, align_content: AlignContent::FlexStart, column_gap: px(28.0), ..column(ROW_GAP) };
        c.spawn(rows).with_children(|c| {
            for i in 0..MOST_ROWS {
                let row = Node { width: px(ROW_WIDE), height: px(ROW), padding: UiRect::axes(px(ROW_PAD), px(0.0)), column_gap: px(12.0), align_items: AlignItems::Center, justify_content: JustifyContent::SpaceBetween, border_radius: BorderRadius::all(px(8.0)), ..default() };
                c.spawn((Shows::MenuRow(i), MenuPlate(i), Interaction::None, FocusPolicy::Block, row, BackgroundColor(Color::NONE))).with_children(|c| {
                    words(c, Says::MenuRow(i), 18.0, CREAM);
                    c.spawn(Node { align_items: AlignItems::Center, column_gap: px(16.0), ..default() }).with_children(|c| {
                        slider(c, i);
                        c.spawn((Field(i), Node { align_items: AlignItems::Center, justify_content: JustifyContent::SpaceBetween, column_gap: px(10.0), border_radius: BorderRadius::all(px(6.0)), ..default() }, BackgroundColor(Color::NONE))).with_children(|c| {
                            words(c, Says::MenuValue(i), 18.0, CREAM);
                            words(c, Says::MenuArrow(i), 16.0, QUIET);
                        });
                        c.spawn((Shows::PadColumn(i), Node { width: px(126.0), ..default() })).with_children(|c| words(c, Says::MenuPad(i), 18.0, LEAF));
                    });
                });
            }
            // The list that drops down, over the other rows.
            let list = Node { position_type: PositionType::Absolute, left: px(ROW_WIDE - ROW_PAD - FIELD), width: px(FIELD), padding: UiRect::axes(px(PICK_PAD), px(PICK_PAD)), border_radius: BorderRadius::all(px(8.0)), ..column(0.0) };
            c.spawn((PickList, Shows::Picks, GlobalZIndex(4), FocusPolicy::Block, list, BackgroundColor(Color::srgb(0.13, 0.12, 0.09)))).with_children(|c| {
                for i in 0..MOST_PICKS {
                    let line = Node { height: px(PICK), padding: UiRect::axes(px(9.0), px(0.0)), align_items: AlignItems::Center, border_radius: BorderRadius::all(px(6.0)), ..default() };
                    c.spawn((Shows::Pick(i), PickPlate(i), Interaction::None, FocusPolicy::Block, line, BackgroundColor(Color::NONE))).with_children(|c| words(c, Says::Pick(i), 18.0, CREAM));
                }
            });
        });
        words(c, Says::MenuHelp, 14.0, QUIET);
    });
}

fn slider(c: &mut ChildSpawnerCommands, i: usize) {
    // Higher than it looks, so that it is easily caught.
    let track = Node { width: px(SLIDER), height: px(ROW), align_items: AlignItems::Center, ..default() };
    c.spawn((Shows::Slider(i), Track(i), Interaction::None, RelativeCursorPosition::default(), FocusPolicy::Block, track)).with_children(|c| {
        c.spawn((Node { width: Val::Percent(100.0), height: px(BAR_HIGH), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(TROUGH))).with_children(|c| {
            c.spawn((Full(i), Node { width: Val::Percent(0.0), height: Val::Percent(100.0), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(LEAF)));
            let knob = Node { position_type: PositionType::Absolute, left: Val::Percent(0.0), top: px((BAR_HIGH - KNOB) / 2.0), width: px(KNOB), height: px(KNOB), margin: UiRect { left: px(-KNOB / 2.0), ..default() }, border_radius: BorderRadius::MAX, ..default() };
            c.spawn((Knob(i), knob, BackgroundColor(CREAM)));
        });
    });
}

/// How the pot that is looked at is doing.
fn card(c: &mut ChildSpawnerCommands) {
    let node = Node { position_type: PositionType::Absolute, left: Val::Percent(54.0), top: Val::Percent(33.0), width: px(290.0), padding: UiRect::axes(px(16.0), px(14.0)), border_radius: BorderRadius::all(px(10.0)), ..column(7.0) };
    c.spawn((Shows::Card, node, BackgroundColor(PLATE))).with_children(|c| {
        words(c, Says::CardName, 22.0, CREAM);
        words(c, Says::CardStage, 14.0, QUIET);
        for (what, fills, note) in [("GROWTH", Fills::Growth, None), ("WATER", Fills::Water, Some(Says::CardWater)), ("LIGHT", Fills::Light, Some(Says::CardLight)), ("HEALTH", Fills::Health, None)] {
            let plant_only = matches!(fills, Fills::Growth | Fills::Health);
            c.spawn((Shows::Bar(plant_only), Node { column_gap: px(10.0), align_items: AlignItems::Center, ..default() })).with_children(|c| {
                c.spawn((Text::new(what), TextFont::from_font_size(13.0), TextColor(QUIET), Node { width: px(62.0), ..default() }));
                c.spawn((Node { width: px(186.0), height: px(8.0), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(TROUGH))).with_children(|c| {
                    c.spawn((fills, Node { width: Val::Percent(0.0), height: Val::Percent(100.0), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(LEAF)));
                });
            });
            if let Some(note) = note {
                words(c, note, 13.0, CREAM);
            }
        }
    });
}

/// The name of a kind between its neighbours.
fn beside(names: &[&str], at: usize) -> String {
    let n = names.len();
    format!("{}  <  {}  >  {}", names[(at + n - 1) % n], names[at], names[(at + 1) % n])
}

fn say(says: Says, g: &Game) -> String {
    let p = &g.play;
    let pot = p.aimed();
    match says {
        Says::Clock => {
            // Ten minutes at a time is as fine as anybody needs it.
            let minutes = (p.hour() * 6.0) as u32 * 10;
            format!("DAY {}  {:02}:{:02}", p.time.floor(), minutes / 60, minutes % 60)
        }
        Says::Place => {
            let place = Room::at(p.feet).map_or("", Room::name);
            if p.speed == 0 { place.into() } else { format!("{place}  TIME X{}", SPEEDS[p.speed]) }
        }
        Says::News => p.news.0.clone(),
        Says::Hint => {
            let plant = pot.and_then(|x| x.plant.as_ref());
            let key = match plant {
                Some(x) if x.dead => Do::Remove,
                Some(x) if x.age >= 1.0 && x.species.def().harvest.is_some() => Do::Harvest,
                _ if pot.is_some() || p.ghost.is_some_and(|x| x.fits) => Do::Use,
                _ => return p.hint.clone(),
            };
            format!("[{}]  {}", g.prompt(key), p.hint)
        }
        Says::Kinds if p.carried.is_some() => String::new(),
        Says::Kinds => match p.tool {
            Tool::Pots => beside(&PotKind::ALL.map(|k| k.def().name), p.pot_kind),
            Tool::Seeds => beside(&Species::ALL.map(|s| s.def().name), p.seed_kind),
            _ => String::new(),
        },
        Says::Likes if p.tool == Tool::Seeds && p.carried.is_none() => {
            let s = Species::ALL[p.seed_kind].def();
            format!("{}.  ABOUT {} DAYS", s.likes, s.days)
        }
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
        Says::ToolName(i) => {
            let name = match Tool::ALL[i] {
                Tool::Water => format!("WATER {:.0}%", p.can * 100.0),
                t => t.name().into(),
            };
            if g.pad { name } else { format!("{} {name}", g.prompt(TOOLS[i])) }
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
            let tools = if g.pad { format!("{} {} TOOL", g.prompt(Do::LastTool), g.prompt(Do::NextTool)) } else { format!("{} TO {} TOOL", g.prompt(Do::Pots), g.prompt(Do::Hands)) };
            let kinds = if g.pad { format!("{} KIND", g.prompt(Do::NextKind)) } else { "WHEEL KIND".into() };
            let others = [(Do::Harvest, "HARVEST"), (Do::Remove, "REMOVE"), (Do::Undo, "UNDO"), (Do::Lamp, "LAMP"), (Do::Faster, "TIME"), (Do::Sleep, "SLEEP")].map(|(what, word)| format!("{} {word}", g.prompt(what)));
            format!("{tools}   {kinds}   {}   {} MENU", others.join("   "), if g.pad { "START" } else { "ESC" })
        }
    }
}

fn write(game: Res<Game>, mut all: Query<(&Says, &mut Text)>) {
    for (says, mut text) in &mut all {
        let now = say(*says, &game);
        if text.0 != now {
            text.0 = now;
        }
    }
}

fn fill(game: Res<Game>, mut bars: Query<(&Fills, &mut Node, &mut BackgroundColor)>) {
    let Some(pot) = game.play.aimed() else { return };
    let plant = pot.plant.as_ref();
    for (what, mut node, mut colour) in &mut bars {
        let (share, good) = match what {
            Fills::Growth => (plant.map_or(0.0, |p| p.age), true),
            Fills::Water => (pot.wet / 1.3, pot.wet >= crate::play::DRY && pot.wet <= crate::play::SWAMP),
            Fills::Light => { let l = game.play.light_on(pot); (l, plant.is_none_or(|p| l >= p.species.def().light.0 * 0.8)) }
            Fills::Health => (plant.map_or(0.0, |p| p.health), plant.is_none_or(|p| p.health > 0.6)),
        };
        let wide = Val::Percent((share.clamp(0.0, 1.0) * 100.0).round());
        if node.width != wide {
            node.width = wide;
        }
        colour.set_if_neq(BackgroundColor(if good { LEAF } else { Color::srgb(0.93, 0.52, 0.30) }));
    }
}

fn show(game: Res<Game>, mut all: Query<(&Shows, &mut Node, &mut Visibility)>, mut plates: Query<(&ToolPlate, &mut BackgroundColor), Without<MenuPlate>>, mut menu: Query<(&MenuPlate, &mut BackgroundColor), Without<ToolPlate>>, mut dot: Query<&mut BackgroundColor, (With<Dot>, Without<ToolPlate>, Without<MenuPlate>)>) {
    let p = &game.play;
    let pot = p.aimed();
    let rows = game.rows();
    let picks = game.drop.and_then(|(row, _)| game.picks(row)).map_or(0, |p| p.0.len());
    for (what, mut node, mut seen) in &mut all {
        let yes = match what {
            Shows::Playing => !game.paused && game.film.is_none(),
            Shows::Film => game.film.is_some(),
            Shows::Menu => game.paused,
            Shows::MenuRow(i) => *i < rows.len(),
            Shows::Slider(i) => rows.get(*i).is_some_and(|r| r.slides()),
            Shows::PadColumn(_) => game.page == Page::Controls,
            Shows::Picks => game.drop.is_some(),
            Shows::Pick(i) => *i < picks,
            Shows::Lesson => game.lesson.is_some(),
            Shows::News => p.news.1 > 0.0,
            Shows::Card => pot.is_some(),
            Shows::Bar(plant_only) => pot.is_some_and(|x| if *plant_only { x.plant.as_ref().is_some_and(|p| !p.dead) } else { true }),
        };
        // Bars that are not needed leave no gap.
        let display = if yes { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
        seen.set_if_neq(Visibility::Inherited);
    }
    let tool = if p.carried.is_some() { Tool::Hands } else { p.tool };
    for (plate, mut colour) in &mut plates {
        colour.set_if_neq(BackgroundColor(if Tool::ALL[plate.0] == tool { CLAY } else { PLATE }));
    }
    for (row, mut colour) in &mut menu {
        colour.set_if_neq(BackgroundColor(if row.0 == game.row { CLAY } else { Color::NONE }));
    }
    for mut colour in &mut dot {
        colour.set_if_neq(BackgroundColor(if pot.is_some() || p.ghost.is_some_and(|g| g.fits) { LEAF } else { CREAM }));
    }
}

/// The film goes dark from one shot to the next.
fn shade(game: Res<Game>, mut all: Query<&mut BackgroundColor, With<Shade>>) {
    let dark = game.film.as_ref().map_or(0.0, |f| f.dark());
    for mut colour in &mut all {
        colour.set_if_neq(BackgroundColor(Color::srgba(0.0, 0.0, 0.0, dark)));
    }
}

/// The list where it belongs, sliders as far as they are, and plates under what can be opened.
fn arrange(
    game: Res<Game>,
    mut list: Query<&mut Node, With<PickList>>,
    mut picks: Query<(&PickPlate, &mut BackgroundColor), Without<Field>>,
    mut fields: Query<(&Field, &mut Node, &mut BackgroundColor), Without<PickList>>,
    mut fulls: Query<(&Full, &mut Node), (Without<PickList>, Without<Field>)>,
    mut knobs: Query<(&Knob, &mut Node), (Without<PickList>, Without<Field>, Without<Full>)>,
) {
    let rows = game.rows();
    if let Some((row, at)) = game.drop
        && let (Some(i), Some((all, _)), Ok(mut node)) = (rows.iter().position(|r| *r == row), game.picks(row), list.single_mut())
    {
        // Down from its row, or up if there is no room under it.
        let high = all.len() as f32 * PICK + PICK_PAD * 2.0;
        let step = ROW + ROW_GAP;
        let under = (i + 1) as f32 * step;
        let top = px(if under + high <= COLUMN as f32 * step { under } else { i as f32 * step - ROW_GAP - high });
        if node.top != top {
            node.top = top;
        }
        for (pick, mut colour) in &mut picks {
            colour.set_if_neq(BackgroundColor(if pick.0 == at { CLAY } else { Color::NONE }));
        }
    }
    for (field, mut node, mut colour) in &mut fields {
        let plate = rows.get(field.0).is_some_and(|r| r.typed() || game.picks(*r).is_some());
        // (Beside a slider as wide as its longest word, so that sliders stand in line.)
        const PERCENT: f32 = 52.0;
        let (wide, pad) = match rows.get(field.0) {
            _ if plate => (px(FIELD), UiRect::axes(px(10.0), px(3.0))),
            Some(r) if r.slides() => (px(PERCENT), UiRect::default()),
            _ => (Val::Auto, UiRect::default()),
        };
        if node.width != wide {
            (node.width, node.padding) = (wide, pad);
        }
        colour.set_if_neq(BackgroundColor(if plate { PLATE } else { Color::NONE }));
    }
    let share = |i: usize| rows.get(i).filter(|r| r.slides()).map(|r| Val::Percent((game.slider(*r) * 100.0).round()));
    for (full, mut node) in &mut fulls {
        if let Some(wide) = share(full.0).filter(|w| node.width != *w) {
            node.width = wide;
        }
    }
    for (knob, mut node) in &mut knobs {
        if let Some(left) = share(knob.0).filter(|l| node.left != *l) {
            node.left = left;
        }
    }
}

/// The pointer chooses rows of the menu, presses them, and drags sliders.
fn point(
    mut game: ResMut<Game>,
    mut pressed: ResMut<Pressed>,
    rows: Query<(&MenuPlate, &Interaction), Changed<Interaction>>,
    picks: Query<(&PickPlate, &Interaction), Changed<Interaction>>,
    tracks: Query<(&Track, &Interaction, &RelativeCursorPosition)>,
) {
    if !game.paused || game.listening.is_some() {
        return;
    }
    let all = game.rows();
    for (row, now) in &rows {
        match now {
            Interaction::None => {}
            Interaction::Hovered => if game.row != row.0 && game.drop.is_none() && row.0 < all.len() { (game.row, game.sure) = (row.0, false) },
            Interaction::Pressed => pressed.row = all.get(row.0).copied(),
        }
    }
    for (pick, now) in &picks {
        match now {
            Interaction::None => {}
            Interaction::Hovered => game.drop = game.drop.map(|(row, _)| (row, pick.0)),
            Interaction::Pressed => pressed.pick = Some(pick.0),
        }
    }
    let mut dragged = false;
    for (track, now, at) in &tracks {
        if *now == Interaction::Pressed && let (Some(row), Some(at)) = (all.get(track.0).filter(|r| r.slides()), at.normalized) {
            // (Counted from the middle.)
            game.slide(*row, at.x + 0.5);
            (game.row, dragged) = (track.0, true);
        }
    }
    if game.slid && !dragged {
        game.slid = false;
        game.keep_settings();
    }
}

/// Who that is, over their heads.
fn names(mut commands: Commands, home: Res<Home>, game: Res<Game>, eye: Query<(&Camera, &Transform), With<crate::scene::Eye>>, scale: Res<UiScale>, mut old: Query<(Entity, &NameOver, &mut Node, &mut BackgroundColor, &Children)>, mut words: Query<&mut Text>) {
    let others = if game.paused { &[][..] } else { &game.play.others };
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
        // Not through walls.
        let at = o.body.feet + Vec3::Y * OVER;
        let way = at - game.play.eye();
        let seen = cast(&home.house.solids, game.play.eye(), way.normalize_or(Vec3::Y), way.length()).is_none();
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

fn scale(windows: Query<&Window, With<PrimaryWindow>>, mut scale: ResMut<UiScale>) {
    if let Ok(window) = windows.single() {
        set_scale(&mut scale, fit(window, DRAWN_FOR));
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Pressed>().add_systems(Startup, build).add_systems(Update, point.before(Rules)).add_systems(Update, (scale, write, fill, show, arrange, shade, names).after(Rules));
}
