//! What is going on: playing or paused, the settings, and keeping it all on disk.

use crate::{coop::{MOST_PEOPLE, NAME, Visiting, World, name_of}, film::Film, hands, house::House, keys::Do, lesson::Lesson, light::Light, net, play::{Play, Wish}};
use bevy::prelude::*;
use oz_input::{actions::{Action, ActionMap}, pad::Family};
use oz_shell::{Shared, curtain::Curtain, shared::config_dir};
use std::{fs, path::PathBuf};

/// The house and its light, which never change.
#[derive(Resource)]
pub struct Home {
    pub house: House,
    pub light: Light,
}

/// Seconds between two saves.
const SAVE_EVERY: f32 = 20.0;

/// What it is called, everywhere.
pub const NAME_OF_GAME: &str = "THE GREEN THUMB";

/// The pages of the menu.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Main,
    Files(Why),
    Coop,
    Graphics,
    Sound,
    Controls,
}

/// What a save file is chosen for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Why {
    New,
    Save,
    Load,
}

impl Page {
    pub fn title(self) -> &'static str {
        match self {
            Page::Main => NAME_OF_GAME,
            Page::Files(Why::New) => "NEW GAME",
            Page::Files(Why::Save) => "SAVE GAME",
            Page::Files(Why::Load) => "LOAD GAME",
            Page::Coop => "CO-OP",
            Page::Graphics => "GRAPHICS",
            Page::Sound => "SOUND",
            Page::Controls => "CONTROLS",
        }
    }
}

/// The rows of the menu, on whichever page.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Row {
    Continue,
    New,
    /// A save file by its number, and one that is not there yet.
    File(usize),
    NewFile,
    Open(Page),
    /// A house to practise in; and while there, on to the next step, or out.
    Lesson,
    SkipStep,
    EndLesson,
    Intro,
    Exit,
    Fullscreen,
    Vsync,
    Resolution,
    Smooth,
    Shadows,
    Corners,
    Edges,
    Glow,
    View,
    Brightness,
    IntroFirst,
    Master,
    Effects,
    Nature,
    LookSpeed,
    Upside,
    Bind(Do),
    /// What cannot be changed, but should be known: looking round, and the menu.
    Always(Fixed),
    Defaults,
    HostOnline,
    HostLocal,
    /// The code that lets friends in. Pressed, it is copied.
    Code,
    /// Typed in: a friend's code, and the player's own name.
    Join,
    Called,
    /// A game that was found on the local network.
    Found(usize),
    /// Ends playing together, or trying to.
    Part,
    Back,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fixed {
    Look,
    Menu,
}

/// The most rows any page has.
pub const MOST_ROWS: usize = 6 + Do::ALL.len();
/// How many stand under one another before a new column begins.
pub const COLUMN: usize = 14;
/// The most a list that drops down can hold.
pub const MOST_PICKS: usize = 12;
/// Games on the local network that are listed.
const MOST_FOUND: usize = 6;

impl Row {
    /// Whether left and right change it.
    fn turns(self) -> bool {
        self.slides() || matches!(self, Row::LookSpeed | Row::Upside)
    }

    /// Whether it is a slider.
    pub fn slides(self) -> bool {
        matches!(self, Row::Master | Row::Effects | Row::Nature)
    }

    /// Whether it is typed in.
    pub fn typed(self) -> bool {
        matches!(self, Row::Join | Row::Called)
    }

    pub fn title(self, g: &Game) -> String {
        match self {
            Row::Continue if g.coop.together() => "BACK TO THE HOUSE".into(),
            Row::Continue if g.lesson.is_some() => "BACK TO THE TUTORIAL".into(),
            Row::Continue => "CONTINUE GAME".into(),
            Row::New => "NEW GAME".into(),
            Row::File(slot) if g.sure && g.rows().get(g.row) == Some(&self) => format!("SURE? SAVE {slot} WILL BE LOST"),
            Row::File(slot) => {
                let now = if g.begun && g.settings.slot == slot { " (NOW)" } else { "" };
                let verb = match g.page {
                    Page::Files(Why::New) => "OVERWRITE ",
                    Page::Files(Why::Save) if now.is_empty() => "OVERWRITE ",
                    _ => "",
                };
                format!("{verb}SAVE {slot}{now}")
            }
            Row::NewFile => "NEW SAVE FILE".into(),
            Row::Open(Page::Files(Why::Save)) => "SAVE GAME".into(),
            Row::Open(Page::Files(_)) => "LOAD GAME".into(),
            Row::Open(Page::Coop) => "CO-OP".into(),
            Row::Open(Page::Graphics) => "GRAPHICS SETTINGS".into(),
            Row::Open(Page::Sound) => "SOUND SETTINGS".into(),
            Row::Open(_) => "CONTROLS".into(),
            Row::Lesson => "TUTORIAL".into(),
            Row::SkipStep => "SKIP THIS STEP".into(),
            Row::EndLesson => "END TUTORIAL".into(),
            Row::Intro => "WATCH INTRO".into(),
            // With a shelf of games to go back to, that is where it leads.
            Row::Exit if oz_shell::launched() => oz_shell::quit_label().into(),
            Row::Exit => "EXIT GAME".into(),
            Row::Fullscreen => "DISPLAY MODE".into(),
            Row::Vsync => "VSYNC".into(),
            Row::Resolution => "RESOLUTION".into(),
            Row::Smooth => "KEEP IT SMOOTH".into(),
            Row::Shadows => "SHADOWS".into(),
            Row::Corners => "SOFT CORNERS".into(),
            Row::Edges => "SMOOTH EDGES".into(),
            Row::Glow => "GLOW".into(),
            Row::View => "FIELD OF VIEW".into(),
            Row::Brightness => "BRIGHTNESS".into(),
            Row::IntroFirst => "INTRO AT START".into(),
            Row::Master => "MASTER VOLUME".into(),
            Row::Effects => "TOOLS AND STEPS".into(),
            Row::Nature => "BIRDS AND AIR".into(),
            Row::LookSpeed => "LOOK SPEED".into(),
            Row::Upside => "INVERT LOOK".into(),
            Row::Bind(what) => what.title().into(),
            Row::Always(Fixed::Look) => "LOOK AROUND".into(),
            Row::Always(Fixed::Menu) => "MENU".into(),
            Row::Defaults => "RESET CONTROLS".into(),
            Row::HostOnline => "HOST ONLINE".into(),
            Row::HostLocal => "HOST ON LOCAL NETWORK".into(),
            Row::Code if g.coop.state == Company::HostingLocal => "ADDRESS (PRESS TO COPY)".into(),
            Row::Code => "INVITE CODE (PRESS TO COPY)".into(),
            Row::Join => "JOIN WITH A CODE".into(),
            Row::Called => "YOUR NAME".into(),
            Row::Found(i) => g.coop.found.get(i).map_or(String::new(), |f| format!("JOIN {}", f.name)),
            Row::Part => match g.coop.state {
                Company::Joining => "CANCEL",
                Company::Visiting => "LEAVE THE HOUSE",
                _ => "END CO-OP",
            }.into(),
            Row::Back => "BACK".into(),
        }
    }

    /// What it is set to; empty for what is only pressed.
    pub fn value(self, g: &Game) -> String {
        if let Some((all, now)) = g.picks(self) {
            return all.get(now).cloned().unwrap_or_default();
        }
        match self {
            Row::File(slot) => g.saves.iter().find(|s| s.slot == slot).map_or(String::new(), |s| match s.holds {
                Some((day, plants)) => format!("DAY {day}, {plants} PLANT{}", if plants == 1 { "" } else { "S" }),
                None => "CANNOT BE READ".into(),
            }),
            Row::Master | Row::Effects | Row::Nature => format!("{:.0}%", g.slider(self) * 100.0),
            Row::LookSpeed => format!("< {:.1} >", g.settings.look_speed),
            Row::Upside => if g.settings.upside { "< ON >" } else { "< OFF >" }.into(),
            Row::Bind(what) if g.listening == Some(what) => "PRESS A KEY".into(),
            Row::Bind(what) => {
                let names: Vec<String> = [0, 1].into_iter().filter_map(|slot| g.settings.binds.key(what, slot)).map(|b| b.name()).collect();
                if names.is_empty() { "NONE".into() } else { names.join(" / ") }
            }
            Row::Always(Fixed::Look) => "MOUSE".into(),
            Row::Always(Fixed::Menu) => "ESC".into(),
            Row::Join | Row::Called if g.typing == Some(self) => {
                // (The end of it, if it is long.)
                const SHOWN: usize = 22;
                format!("{}_", &g.text[g.text.len().saturating_sub(SHOWN)..])
            },
            Row::Join => "TYPE IT".into(),
            Row::Called => g.name(),
            Row::Code => g.coop.code.clone().unwrap_or_else(|| "...".into()),
            Row::Found(i) => g.coop.found.get(i).map_or(String::new(), |f| format!("{} OF {MOST_PEOPLE}", f.people)),
            _ => String::new(),
        }
    }

    /// The same on a controller, beside the keys.
    pub fn pad_value(self, g: &Game) -> String {
        match self {
            Row::Bind(what) if g.listening == Some(what) => "OR A BUTTON".into(),
            Row::Bind(Do::Forward | Do::Back | Do::Left | Do::Right) => "LEFT STICK".into(),
            Row::Bind(what) => g.settings.binds.pad(what).map_or("-", |b| g.family.label(b)).into(),
            Row::Always(Fixed::Look) => "RIGHT STICK".into(),
            Row::Always(Fixed::Menu) => g.family.label(GamepadButton::Start).into(),
            _ => String::new(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shadows {
    Low,
    Medium,
    High,
}

impl Shadows {
    const ALL: [Shadows; 3] = [Shadows::Low, Shadows::Medium, Shadows::High];

    pub fn name(self) -> &'static str {
        ["LOW", "MEDIUM", "HIGH"][self as usize]
    }

    /// Points along each side of the sun's shadow maps.
    pub fn size(self) -> usize {
        [1024, 2048, 4096][self as usize]
    }
}

/// How it should look.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Look {
    /// How many pixels, across and down. None: as many as the monitor has.
    pub size: Option<(u32, u32)>,
    /// Fewer pixels while the machine cannot keep up.
    pub smooth: bool,
    pub shadows: Shadows,
    /// Shade where things meet.
    pub corners: bool,
    pub edges: bool,
    pub glow: bool,
    /// Degrees from the lower edge of the picture to the upper.
    pub view: f32,
    /// Steps of light, as a photographer counts them.
    pub brightness: f32,
}

#[derive(Clone, Debug)]
pub struct Settings {
    /// The save file that is played.
    pub slot: usize,
    pub picture: Look,
    /// The film plays whenever the game is started.
    pub intro: bool,
    pub effects: f32,
    pub nature: f32,
    pub look_speed: f32,
    /// Up on the stick or the mouse looks down.
    pub upside: bool,
    pub binds: ActionMap<Do>,
}

impl Default for Settings {
    fn default() -> Self {
        let picture = Look { size: None, smooth: true, shadows: Shadows::Medium, corners: true, edges: true, glow: true, view: 60.0, brightness: 0.0 };
        Self { slot: 1, picture, intro: true, effects: 1.0, nature: 1.0, look_speed: 1.0, upside: false, binds: ActionMap::default() }
    }
}

#[derive(Resource)]
pub struct Game {
    pub play: Play,
    /// While it is shown, `play` is the house it plays in.
    pub film: Option<Film>,
    /// While it is given, `play` is the house to practise in.
    pub lesson: Option<Lesson>,
    /// What the player wants this frame.
    pub wish: Wish,
    /// The menu is up, which page of it, and which row is chosen.
    pub paused: bool,
    pub page: Page,
    pub row: usize,
    /// A new game has been asked for once, and has to be asked for again.
    pub sure: bool,
    /// The action whose new key is waited for.
    pub listening: Option<Do>,
    /// Whether there is a game to go on with.
    pub begun: bool,
    /// A controller is in use, and whose.
    pub pad: bool,
    pub family: Family,
    pub settings: Settings,
    pub shared: Shared,
    /// The whole screen, or a window. (Each start begins with the whole screen.)
    pub full: bool,
    /// What the monitor can show, the largest first: that is its own.
    pub sizes: Vec<(u32, u32)>,
    /// The row whose list is open, and what is chosen in it.
    pub drop: Option<(Row, usize)>,
    /// A slider was moved, and is not kept yet.
    pub slid: bool,
    /// The row that is typed into, and what is there so far.
    pub typing: Option<Row>,
    pub text: String,
    pub coop: Coop,
    /// The save files there are, as they were when a page last asked.
    pub saves: Vec<Save>,
    /// What came of saving or loading.
    pub said: String,
    /// The player's own house, while they are in somebody else's.
    away: Option<Play>,
    /// Another house than the last frame: everything has to be drawn anew.
    pub fresh: bool,
    since_save: f32,
}

/// Whether somebody else is in the house, or the player in theirs.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Company {
    #[default]
    Alone,
    HostingOnline,
    HostingLocal,
    Joining,
    Visiting,
}

/// A game on the local network.
#[derive(Clone, PartialEq, Debug)]
pub struct Near {
    pub name: String,
    pub people: u8,
    pub address: String,
}

/// What is wanted of the network.
#[derive(Clone, PartialEq, Debug)]
pub enum Ask {
    Host { online: bool },
    Join(String),
    Part,
}

/// Playing together, as far as the menu knows of it. `net.rs` does the rest.
#[derive(Default)]
pub struct Coop {
    pub state: Company,
    pub code: Option<String>,
    /// How it is going, or what went wrong.
    pub says: String,
    pub found: Vec<Near>,
    pub ask: Option<Ask>,
}

impl Coop {
    pub fn together(&self) -> bool {
        matches!(self.state, Company::HostingOnline | Company::HostingLocal | Company::Visiting)
    }
}

/// Sizes of the picture that suit a monitor: those it can show itself and that have its shape, so
/// that nothing is drawn out. The largest is its own.
pub fn sizes_for(own: (u32, u32), modes: impl Iterator<Item = (u32, u32)>) -> Vec<(u32, u32)> {
    const LEAST: u32 = 600;
    const SAME_SHAPE: f32 = 0.02;
    let shape = |s: (u32, u32)| s.0 as f32 / s.1.max(1) as f32;
    let mut all: Vec<_> = modes.filter(|m| m.1 >= LEAST && m.0 <= own.0 && m.1 <= own.1 && (shape(*m) / shape(own) - 1.0).abs() < SAME_SHAPE).chain([own]).collect();
    all.sort_by(|a, b| b.cmp(a));
    all.dedup();
    all.truncate(MOST_PICKS);
    all
}

fn folder() -> Option<PathBuf> {
    if cfg!(test) {
        // Tests leave the player's own files alone, and one another's.
        return Some(std::env::temp_dir().join(format!("sill-test-{}-{:?}", std::process::id(), std::thread::current().id())));
    }
    config_dir().map(|dir| dir.join("sill"))
}

/// A save file: its number, and the day and how many plants live there. Nothing, if it cannot be read.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Save {
    pub slot: usize,
    pub holds: Option<(u32, usize)>,
}

/// As many as there can be.
pub const MOST_SAVES: usize = 10;

/// The first is called as it was when there was only one.
fn file_of(slot: usize) -> String {
    if slot == 1 { "house.txt".into() } else { format!("house-{slot}.txt") }
}

/// The save files there are.
fn saves(home: &Home) -> Vec<Save> {
    let holds = |text: &str| {
        let play = Play::load(text, &home.house, &home.light)?;
        Some((play.time as u32, play.pots.iter().filter(|p| p.plant.as_ref().is_some_and(|x| !x.dead)).count()))
    };
    // (One that is there but is no text is still there, and is not to be written over unasked.)
    let there = |slot: usize| folder().is_some_and(|dir| dir.join(file_of(slot)).exists());
    (1..=MOST_SAVES).filter(|slot| there(*slot)).map(|slot| Save { slot, holds: read(&file_of(slot)).and_then(|text| holds(&text)) }).collect()
}

fn read(file: &str) -> Option<String> {
    fs::read_to_string(folder()?.join(file)).ok()
}

/// Written beside it and moved into place, so a crash never leaves half a file.
fn write(file: &str, text: &str) -> bool {
    let Some(dir) = folder() else { return false };
    let (path, part) = (dir.join(file), dir.join(format!("{file}.part")));
    if fs::create_dir_all(&dir).is_err() || fs::write(&part, text).is_err() || fs::rename(&part, &path).is_err() {
        warn!("could not save {}", path.display());
        return false;
    }
    true
}

/// From now on, what goes wrong is written down where it can be found: a game with no console of
/// its own would just be gone. `run` is the whole game.
pub fn with_notes(run: fn()) {
    use std::io::Write;
    const NOTES: &str = "last-run.txt";
    let Some(dir) = folder().filter(|dir| fs::create_dir_all(dir).is_ok()) else { return run() };
    let path = dir.join(NOTES);
    let _ = fs::write(&path, format!("STARTED, version {}\n", env!("CARGO_PKG_VERSION")));
    let add = move |text: &str| {
        if let Ok(mut file) = fs::OpenOptions::new().append(true).open(&path) {
            let _ = writeln!(file, "{text}");
        }
    };
    let (note, usual) = (add.clone(), std::panic::take_hook());
    std::panic::set_hook(Box::new(move |what| {
        note(&format!("CRASHED: {what}\n{}", std::backtrace::Backtrace::force_capture()));
        usual(what);
    }));
    run();
    add("ENDED as it should");
}

const SETTINGS: &str = "settings.txt";

impl Settings {
    fn load() -> Self {
        Self::parse(&read(SETTINGS).unwrap_or_default())
    }

    /// Anything missing or odd keeps its default.
    fn parse(text: &str) -> Self {
        let mut s = Self::default();
        for (key, value) in text.lines().filter_map(|l| l.split_once('=')) {
            let number = |least: f32, most: f32, usual: f32| value.parse::<f32>().ok().filter(|x| x.is_finite()).map_or(usual, |x| x.clamp(least, most));
            let yes = value == "true";
            let p = &mut s.picture;
            match key {
                "size" => p.size = value.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))).filter(|(w, h)| *w >= 320 && *h >= 200),
                "smooth" => p.smooth = yes,
                "shadows" => p.shadows = Shadows::ALL.into_iter().find(|x| x.name() == value).unwrap_or(p.shadows),
                "corners" => p.corners = yes,
                "edges" => p.edges = yes,
                "glow" => p.glow = yes,
                "view" => p.view = number(45.0, 90.0, p.view),
                "brightness" => p.brightness = number(-1.5, 1.5, p.brightness),
                "slot" => s.slot = value.parse().ok().filter(|n| (1..=MOST_SAVES).contains(n)).unwrap_or(s.slot),
                "intro" => s.intro = yes,
                "effects" => s.effects = number(0.0, 1.0, s.effects),
                "nature" => s.nature = number(0.0, 1.0, s.nature),
                "look_speed" => s.look_speed = number(0.3, 2.5, s.look_speed),
                "upside" => s.upside = yes,
                _ => s.binds.load_line(key, value),
            }
        }
        s
    }

    fn text(&self) -> String {
        let p = &self.picture;
        format!(
            "slot={}\nsize={}\nsmooth={}\nshadows={}\ncorners={}\nedges={}\nglow={}\nview={}\nbrightness={}\nintro={}\neffects={}\nnature={}\nlook_speed={}\nupside={}\n{}",
            self.slot, p.size.map_or("monitor".into(), |(w, h)| format!("{w}x{h}")), p.smooth, p.shadows.name(), p.corners, p.edges, p.glow, p.view, p.brightness, self.intro, self.effects, self.nature, self.look_speed, self.upside, self.binds.save_lines(),
        )
    }

    fn save(&self) {
        write(SETTINGS, &self.text());
    }
}

/// Degrees of view, and steps of brightness, that can be picked.
const VIEWS: [f32; 10] = [45.0, 50.0, 55.0, 60.0, 65.0, 70.0, 75.0, 80.0, 85.0, 90.0];
const BRIGHTNESS: [f32; 7] = [1.5, 1.0, 0.5, 0.0, -0.5, -1.0, -1.5];

/// The next step up or down. Pressed rather than turned (`by` 0), the least comes after the most.
fn turn(x: f32, by: i32, each: f32, least: f32, most: f32) -> f32 {
    let step = if by < 0 { -1.0 } else { 1.0 };
    let next = ((x + step * each) / each).round() * each;
    if by == 0 && next > most + 0.001 { least } else { next.clamp(least, most) }
}

fn load(slot: usize, home: &Home) -> Option<Play> {
    Play::load(&read(&file_of(slot))?, &home.house, &home.light)
}

impl Game {
    pub fn open(home: &Home) -> Self {
        let mut settings = Settings::load();
        let saves = saves(home);
        // The one played last, or else any that can be.
        let good = |s: &&Save| s.holds.is_some();
        if let Some(save) = saves.iter().filter(good).find(|s| s.slot == settings.slot).or(saves.iter().find(good)) {
            settings.slot = save.slot;
        }
        let kept = load(settings.slot, home);
        let begun = kept.is_some();
        let mut game = Self {
            film: None, lesson: None, play: kept.unwrap_or_else(|| Play::new(&home.house, &home.light)), wish: Wish::default(), paused: true, page: Page::Main, row: 0, sure: false, listening: None,
            begun, pad: false, family: Family::default(), settings, shared: Shared::load(), fresh: true, since_save: 0.0,
            full: true, sizes: Vec::new(), drop: None, slid: false, typing: None, text: String::new(), coop: Coop::default(), away: None, saves, said: String::new(),
        };
        if game.settings.intro {
            game.show_film(home);
        }
        game
    }

    /// Shows the intro in place of the player's own house, which waits.
    pub fn show_film(&mut self, home: &Home) {
        self.end_film();
        let own = std::mem::replace(&mut self.play, Play::new(&home.house, &home.light));
        let (film, stage) = Film::begin(own, &home.house, &home.light);
        (self.film, self.play, self.fresh, self.paused) = (Some(film), stage, true, false);
    }

    /// Back to the player's own house, and to the menu.
    pub fn end_film(&mut self) {
        if let Some(film) = self.film.take() {
            (self.play, self.fresh, self.paused, self.page, self.row) = (film.kept, true, true, Page::Main, 0);
        }
    }

    /// Keeps the player's own house in its file. False if that went wrong.
    pub fn save(&mut self) -> bool {
        self.since_save = 0.0;
        let own = self.away.as_ref().or(self.film.as_ref().map(|f| &f.kept)).unwrap_or(&self.play);
        !self.begun || write(&file_of(self.settings.slot), &own.save())
    }

    /// The first number that no file has.
    fn free_slot(&self) -> Option<usize> {
        (1..=MOST_SAVES).find(|n| self.saves.iter().all(|s| s.slot != *n))
    }

    fn use_slot(&mut self, slot: usize) {
        self.settings.slot = slot;
        self.settings.save();
    }

    /// A new house, in a file that is new or written over.
    fn begin(&mut self, slot: usize, home: &Home) {
        // The one that is left is kept as it is.
        self.save();
        self.use_slot(slot);
        (self.play, self.fresh, self.begun) = (Play::new(&home.house, &home.light), true, true);
        self.save();
        self.saves = saves(home);
    }

    fn open_page(&mut self, page: Page, home: &Home) {
        (self.page, self.row) = (page, 0);
        self.said.clear();
        if let Page::Files(why) = page {
            self.saves = saves(home);
            // To save, the file that is played comes first to hand.
            let now = Row::File(self.settings.slot);
            self.row = self.rows().iter().position(|r| why != Why::New && *r == now).unwrap_or(0);
        }
    }

    /// A file was chosen, new or not.
    fn take_file(&mut self, slot: usize, why: Why, home: &Home) {
        match why {
            Why::New => {
                self.begin(slot, home);
                (self.paused, self.page, self.row) = (false, Page::Main, 0);
            }
            Why::Save => {
                self.use_slot(slot);
                let done = self.save();
                self.open_page(Page::Main, home);
                self.said = if done { format!("SAVED IN SAVE {slot}") } else { "IT COULD NOT BE SAVED. IS THE DISK FULL?".into() };
            }
            Why::Load => {
                self.save();
                match load(slot, home) {
                    Some(play) => {
                        (self.play, self.fresh, self.begun, self.paused, self.page, self.row) = (play, true, true, false, Page::Main, 0);
                        self.use_slot(slot);
                    }
                    None => self.said = format!("SAVE {slot} CANNOT BE READ"),
                }
            }
        }
    }

    pub fn rows(&self) -> Vec<Row> {
        match self.page {
            Page::Main => {
                // Neither a new house nor the film while others are here.
                let (alone, learning) = (!self.coop.together() && self.lesson.is_none(), self.lesson.is_some());
                [
                    (self.can_play(), Row::Continue), (self.begun && self.away.is_none(), Row::Open(Page::Files(Why::Save))), (alone, Row::New), (alone && !self.saves.is_empty(), Row::Open(Page::Files(Why::Load))), (learning, Row::SkipStep), (learning, Row::EndLesson), (alone, Row::Lesson), (!learning, Row::Open(Page::Coop)), (true, Row::Open(Page::Graphics)), (true, Row::Open(Page::Sound)),
                    (true, Row::Open(Page::Controls)), (alone, Row::Intro), (true, Row::Exit),
                ].into_iter().filter(|r| r.0).map(|r| r.1).collect()
            }
            Page::Files(why) => {
                let new = (why != Why::Load && self.free_slot().is_some()).then_some(Row::NewFile);
                new.into_iter().chain(self.saves.iter().map(|s| Row::File(s.slot))).chain([Row::Back]).collect()
            }
            Page::Coop => match self.coop.state {
                Company::Alone => [Row::Called, Row::HostOnline, Row::HostLocal, Row::Join].into_iter().chain((0..self.coop.found.len().min(MOST_FOUND)).map(Row::Found)).chain([Row::Back]).collect(),
                Company::Joining => vec![Row::Part, Row::Back],
                Company::Visiting => vec![Row::Continue, Row::Part, Row::Back],
                _ => vec![Row::Continue, Row::Code, Row::Part, Row::Back],
            },
            Page::Graphics => vec![Row::Resolution, Row::Fullscreen, Row::Vsync, Row::Smooth, Row::Shadows, Row::Corners, Row::Edges, Row::Glow, Row::View, Row::Brightness, Row::IntroFirst, Row::Back],
            Page::Sound => vec![Row::Master, Row::Effects, Row::Nature, Row::Back],
            Page::Controls => [Row::LookSpeed, Row::Upside].into_iter().chain(Do::ALL.iter().map(|d| Row::Bind(*d))).chain([Row::Always(Fixed::Look), Row::Always(Fixed::Menu), Row::Defaults, Row::Back]).collect(),
        }
    }

    /// Stops playing and shows the menu.
    pub fn pause(&mut self) {
        self.end_film();
        (self.paused, self.page, self.row, self.sure, self.listening, self.drop, self.typing) = (true, Page::Main, 0, false, None, None, None);
        self.save();
    }

    /// One page back; from the first, back to the game if there is one.
    pub fn back(&mut self) {
        self.sure = false;
        self.said.clear();
        if self.page == Page::Main {
            self.paused = !self.can_play();
            return;
        }
        let from = if self.page == Page::Files(Why::New) { Row::New } else { Row::Open(self.page) };
        self.page = Page::Main;
        self.row = self.rows().iter().position(|r| *r == from).unwrap_or(0);
    }

    /// Up and down the rows, and from column to column where left and right change nothing.
    pub fn choose(&mut self, down: i32, right: i32) {
        let many = self.rows().len() as i32;
        self.sure = false;
        if right != 0 && many <= COLUMN as i32 {
            return;
        }
        self.row = if right == 0 { (self.row as i32 + down).rem_euclid(many) } else { (self.row as i32 + right * COLUMN as i32).clamp(0, many - 1) } as usize;
    }

    /// Whether left and right change the chosen row.
    pub fn turns(&self) -> bool {
        self.rows().get(self.row).is_some_and(|r| r.turns())
    }

    /// Presses a row (`by` 0), or turns it a step up or down. True if that leaves the game.
    pub fn press(&mut self, row: Row, by: i32, home: &Home) -> bool {
        let sure = std::mem::take(&mut self.sure);
        // A list that was open is closed by pressing its row again.
        let open = self.drop.take().map(|d| d.0);
        if by != 0 && !row.turns() {
            return false;
        }
        if let Some((_, now)) = self.picks(row) {
            self.drop = (open != Some(row)).then_some((row, now));
            return false;
        }
        if row.slides() {
            const STEP: f32 = 0.05;
            if by != 0 {
                self.slide(row, self.slider(row) + STEP * by as f32);
            }
            return false;
        }
        match row {
            Row::Continue => {
                self.said.clear();
                self.paused = false;
            }
            // With nothing saved yet there is nothing to choose.
            Row::New if self.saves.is_empty() => self.take_file(1, Why::New, home),
            Row::New => self.open_page(Page::Files(Why::New), home),
            Row::NewFile => {
                if let (Page::Files(why), Some(slot)) = (self.page, self.free_slot()) {
                    self.take_file(slot, why, home);
                }
            }
            Row::File(slot) => {
                let Page::Files(why) = self.page else { return false };
                // Another game is not lost without being asked twice.
                let loses = why == Why::New || (why == Why::Save && slot != self.settings.slot);
                if loses && !sure {
                    self.sure = true;
                } else {
                    self.take_file(slot, why, home);
                }
            }
            Row::Open(page) => self.open_page(page, home),
            Row::Lesson => {
                self.save();
                let (lesson, house) = Lesson::begin(&home.house, &home.light);
                self.away = Some(std::mem::replace(&mut self.play, house));
                (self.lesson, self.fresh, self.paused, self.row) = (Some(lesson), true, false, 0);
            }
            Row::SkipStep => {
                if let Some(lesson) = &mut self.lesson {
                    lesson.skip(&mut self.play);
                    self.paused = false;
                }
            }
            Row::EndLesson => self.go_home(Page::Main),
            Row::Intro => self.show_film(home),
            Row::Exit => {
                self.save();
                return true;
            }
            Row::Back => self.back(),
            Row::Bind(what) => self.listening = Some(what),
            Row::LookSpeed => self.settings.look_speed = turn(self.settings.look_speed, by, 0.1, 0.3, 2.5),
            Row::Upside => self.settings.upside = !self.settings.upside,
            Row::Defaults => (self.settings.binds, self.settings.look_speed, self.settings.upside) = (ActionMap::default(), 1.0, false),
            Row::HostOnline | Row::HostLocal => {
                // Friends come to the house there is, or to a new one.
                if !self.begun {
                    self.begin(self.free_slot().unwrap_or(1), home);
                }
                self.coop.ask = Some(Ask::Host { online: row == Row::HostOnline });
            }
            Row::Code => {
                if self.coop.code.as_ref().is_some_and(|code| oz_engine::clipboard::copy(code)) {
                    self.coop.says = "COPIED. SEND IT TO YOUR FRIENDS".into();
                }
            }
            Row::Found(i) => self.coop.ask = self.coop.found.get(i).map(|f| Ask::Join(f.address.clone())),
            Row::Part => self.coop.ask = Some(Ask::Part),
            Row::Join | Row::Called => {
                self.text = if row == Row::Called { self.name() } else { String::new() };
                self.typing = Some(row);
            }
            // Lists and sliders were seen to above; the rest is only there to be read.
            _ => {}
        }
        if row.turns() || row == Row::Defaults {
            self.keep_settings();
        }
        false
    }

    /// What a row's list holds, and which of it is set; none if it has no list.
    pub fn picks(&self, row: Row) -> Option<(Vec<String>, usize)> {
        let p = &self.settings.picture;
        let on = |yes: bool| (vec!["ON".to_string(), "OFF".to_string()], !yes as usize);
        let steps = |all: &[f32], now: f32, say: &dyn Fn(f32) -> String| {
            let near = |x: f32| (x - now).abs();
            (all.iter().map(|x| say(*x)).collect(), (0..all.len()).min_by(|a, b| near(all[*a]).total_cmp(&near(all[*b]))).unwrap_or(0))
        };
        Some(match row {
            Row::Resolution => {
                let says = |(i, s): (usize, &(u32, u32))| format!("{} X {}{}", s.0, s.1, if i == 0 { " (MONITOR)" } else { "" });
                (self.sizes.iter().enumerate().map(says).collect(), p.size.and_then(|s| self.sizes.iter().position(|x| *x == s)).unwrap_or(0))
            }
            Row::Fullscreen => (vec!["FULL SCREEN".into(), "WINDOW".into()], !self.full as usize),
            Row::Vsync => on(self.shared.vsync),
            Row::Smooth => on(p.smooth),
            Row::Shadows => (Shadows::ALL.map(|s| s.name().into()).into(), p.shadows as usize),
            Row::Corners => on(p.corners),
            Row::Edges => on(p.edges),
            Row::Glow => on(p.glow),
            Row::View => steps(&VIEWS, p.view, &|x| format!("{x:.0} DEGREES")),
            Row::Brightness => steps(&BRIGHTNESS, p.brightness, &|x| if x == 0.0 { "NORMAL".into() } else { format!("{x:+.1}") }),
            Row::IntroFirst => on(self.settings.intro),
            _ => return None,
        })
    }

    /// Takes something from the list that is open, and closes it.
    pub fn pick(&mut self, i: usize) {
        let Some((row, _)) = self.drop.take() else { return };
        let p = &mut self.settings.picture;
        let on = i == 0;
        match row {
            // (The monitor's own, whichever monitor it is next time.)
            Row::Resolution => p.size = self.sizes.get(i).copied().filter(|_| i > 0),
            Row::Fullscreen => self.full = on,
            Row::Vsync => self.shared.vsync = on,
            Row::Smooth => p.smooth = on,
            Row::Shadows => p.shadows = Shadows::ALL.get(i).copied().unwrap_or(p.shadows),
            Row::Corners => p.corners = on,
            Row::Edges => p.edges = on,
            Row::Glow => p.glow = on,
            Row::View => p.view = VIEWS.get(i).copied().unwrap_or(p.view),
            Row::Brightness => p.brightness = BRIGHTNESS.get(i).copied().unwrap_or(p.brightness),
            Row::IntroFirst => self.settings.intro = on,
            _ => {}
        }
        self.keep_settings();
    }

    /// Up and down in the list that is open.
    pub fn choose_pick(&mut self, down: i32) {
        let Some((row, now)) = self.drop else { return };
        let many = self.picks(row).map_or(1, |p| p.0.len().max(1)) as i32;
        self.drop = Some((row, (now as i32 + down).rem_euclid(many) as usize));
    }

    /// How far along a slider is, 0 to 1.
    pub fn slider(&self, row: Row) -> f32 {
        match row {
            Row::Master => self.shared.volume,
            Row::Effects => self.settings.effects,
            Row::Nature => self.settings.nature,
            _ => 0.0,
        }
    }

    pub fn slide(&mut self, row: Row, to: f32) {
        // Whole percents.
        let to = (to * 100.0).round().clamp(0.0, 100.0) / 100.0;
        let now = match row {
            Row::Master => &mut self.shared.volume,
            Row::Effects => &mut self.settings.effects,
            Row::Nature => &mut self.settings.nature,
            _ => return,
        };
        if *now != to {
            (*now, self.slid) = (to, true);
        }
    }

    /// The share of the window's pixels that the picture is drawn with, each way.
    pub fn share_of(&self, window: (u32, u32)) -> f32 {
        self.settings.picture.size.map_or(1.0, |(w, h)| (w as f32 / window.0.max(1) as f32).min(h as f32 / window.1.max(1) as f32).min(1.0))
    }

    /// Whether there is a house to go to from the menu.
    fn can_play(&self) -> bool {
        self.begun || self.away.is_some()
    }

    /// The player's name, for others.
    pub fn name(&self) -> String {
        name_of(&self.shared.name)
    }

    /// Done typing.
    pub fn typed(&mut self) {
        match self.typing.take() {
            Some(Row::Called) => {
                self.shared.name = name_of(&self.text);
                self.keep_settings();
            }
            Some(_) if !self.text.trim().is_empty() => self.coop.ask = Some(Ask::Join(self.text.trim().into())),
            _ => {}
        }
    }

    /// How much can be typed: a code is short, but a pasted invitation is not.
    pub fn room_for_text(&self) -> usize {
        const INVITATION: usize = 400;
        if self.typing == Some(Row::Called) { NAME } else { INVITATION }
    }

    /// Into somebody else's house. Their own waits, saved.
    pub fn visit(&mut self, seat: u8, world: World, home: &Home) -> Visiting {
        self.end_film();
        self.save();
        self.lesson = None;
        let (me, theirs) = Visiting::enter(seat, world, &home.house, &home.light);
        let own = std::mem::replace(&mut self.play, theirs);
        self.away.get_or_insert(own);
        (self.fresh, self.paused, self.page, self.row, self.drop, self.typing, self.listening) = (true, false, Page::Main, 0, None, None, None);
        me
    }

    /// And out of it again.
    pub fn go_home(&mut self, page: Page) {
        self.lesson = None;
        if let Some(own) = self.away.take() {
            (self.play, self.fresh, self.paused) = (own, true, true);
        }
        (self.page, self.row, self.drop, self.typing, self.listening) = (page, 0, None, None, None);
    }

    pub fn keep_settings(&self) {
        self.settings.save();
        if !cfg!(test) {
            self.shared.save();
        }
    }

    /// What to press for something, in the words of the device in use.
    pub fn prompt(&self, what: Do) -> String {
        if self.pad { self.settings.binds.pad(what).map_or("-", |b| self.family.label(b)).into() } else { self.settings.binds.key(what, 0).or(self.settings.binds.key(what, 1)).map_or("-".into(), |b| b.name()) }
    }
}

fn step(time: Res<Time>, home: Res<Home>, mut game: ResMut<Game>, curtain: Option<Res<Curtain>>) {
    let game = &mut *game;
    // The menu stops the clock only for somebody who is alone.
    let waits = game.paused && !game.coop.together();
    if waits || curtain.is_some_and(|c| !c.open()) {
        game.play.heard.clear();
        game.play.pours = default();
        return;
    }
    // A frame that took long does not send anybody through a wall.
    const LONGEST: f32 = 0.05;
    let dt = time.delta_secs().min(LONGEST);
    if let Some(film) = &mut game.film {
        if !film.advance(&mut game.play, &home.house, &home.light, dt) {
            game.end_film();
        }
        return;
    }
    let wish = if game.paused { Wish::default() } else { game.wish.clone() };
    game.play.step(&wish, &home.house, &home.light, dt);
    if let Some(lesson) = &mut game.lesson
        && !lesson.watch(&mut game.play, wish.used, dt)
    {
        game.go_home(Page::Main);
        game.said = "NOW YOU KNOW HOW. HAVE FUN!".into();
        return;
    }
    game.since_save += dt;
    if game.since_save > SAVE_EVERY {
        game.save();
    }
}

/// Closing the window keeps what there is.
fn last_words(mut closing: MessageReader<bevy::window::WindowCloseRequested>, mut game: ResMut<Game>) {
    if closing.read().next().is_some() {
        game.save();
    }
}

/// After the player's wishes are known, and before anything is drawn.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct Rules;

pub fn plugin(app: &mut App) {
    let house = House::new();
    let light = Light::bake(&house);
    let home = Home { house, light };
    app.init_resource::<net::Net>().insert_resource(Game::open(&home)).insert_resource(home).add_systems(Update, (hands::read, hands::menu, hands::window, step, net::talk, last_words).chain().in_set(Rules));
}

#[cfg(test)]
mod tests {
    use super::*;
    use oz_input::bind::Bind;

    #[test]
    fn settings_survive_their_file() {
        let mut s = Settings::default();
        s.picture = Look { size: Some((1920, 1080)), smooth: false, shadows: Shadows::High, corners: false, edges: false, glow: false, view: 75.0, brightness: -0.5 };
        (s.effects, s.nature, s.look_speed, s.upside, s.intro) = (0.3, 0.0, 1.7, true, false);
        s.binds.set_key(Do::Harvest, 0, Bind::Key(KeyCode::Equal));
        let back = Settings::parse(&s.text());
        assert_eq!((back.picture, back.effects, back.nature, back.look_speed, back.upside), (s.picture, 0.3, 0.0, 1.7, true));
        assert!(back.binds == s.binds && !back.intro);
        assert_eq!(Settings::parse("view=NaN\nnonsense\nsize=9xpotato").picture, Settings::default().picture);
    }

    #[test]
    fn turning_stops_at_the_ends_and_pressing_goes_round() {
        assert_eq!(turn(1.0, 1, 0.1, 0.5, 1.0), 1.0);
        assert_eq!(turn(1.0, 0, 0.1, 0.5, 1.0), 0.5);
        assert!((turn(0.8, -1, 0.1, 0.5, 1.0) - 0.7).abs() < 0.001);
    }

    #[test]
    fn a_monitor_is_offered_what_it_can_show() {
        let modes = [(640, 480), (1280, 720), (1920, 1080), (1920, 1080), (1280, 1024), (2560, 1440), (3840, 2160), (1366, 768)];
        assert_eq!(sizes_for((2560, 1440), modes.into_iter()), [(2560, 1440), (1920, 1080), (1366, 768), (1280, 720)]);
        assert_eq!(sizes_for((3840, 2160), modes.into_iter())[0], (3840, 2160));
        assert_eq!(sizes_for((1024, 600), std::iter::empty()), [(1024, 600)], "with nothing to go by, its own");
    }

    fn game() -> Game {
        let house = House::new();
        let light = Light::bake(&house);
        let mut g = Game::open(&Home { house, light });
        g.end_film();
        g.sizes = vec![(2560, 1440), (1920, 1080), (1280, 720)];
        g
    }

    #[test]
    fn lists_drop_down_and_are_picked_from() {
        let mut g = game();
        g.page = Page::Graphics;
        for row in g.rows() {
            let Some((all, now)) = g.picks(row) else { assert_eq!(row, Row::Back); continue };
            assert!(all.len() <= MOST_PICKS && now < all.len(), "{row:?}");
            for i in 0..all.len() {
                g.drop = Some((row, i));
                g.pick(i);
                assert_eq!((g.picks(row).map(|p| p.1), g.drop), (Some(i), None), "{row:?} {}", all[i]);
                assert_eq!(row.value(&g), all[i]);
            }
        }
        g.drop = Some((Row::Resolution, 0));
        g.choose_pick(-1);
        assert_eq!(g.drop, Some((Row::Resolution, 2)));
        g.pick(1);
        assert_eq!(g.settings.picture.size, Some((1920, 1080)));
        assert_eq!((g.share_of((2560, 1440)), g.share_of((1280, 720))), (0.75, 1.0));
        g.drop = Some((Row::Resolution, 0));
        g.pick(0);
        assert_eq!(g.settings.picture.size, None);
    }

    #[test]
    fn sliders_go_from_nothing_to_all() {
        let mut g = game();
        for row in [Row::Master, Row::Effects, Row::Nature] {
            for (to, is) in [(-3.0, 0.0), (0.333, 0.33), (7.0, 1.0)] {
                g.slide(row, to);
                assert_eq!(g.slider(row), is);
            }
        }
        assert!(g.slid);
    }

    #[test]
    fn every_page_fits_and_has_a_way_back() {
        let mut g = game();
        g.begun = true;
        g.saves = (1..=MOST_SAVES).map(|slot| Save { slot, holds: Some((3, 1)) }).collect();
        g.coop.found = vec![Near { name: "A".into(), people: 1, address: "x".into() }; 9];
        for state in [Company::Alone, Company::HostingOnline, Company::HostingLocal, Company::Joining, Company::Visiting] {
            g.coop.state = state;
            for page in [Page::Main, Page::Files(Why::New), Page::Files(Why::Save), Page::Files(Why::Load), Page::Coop, Page::Graphics, Page::Sound, Page::Controls] {
                g.page = page;
                let rows = g.rows();
                assert!(rows.len() <= MOST_ROWS && (page == Page::Controls || rows.len() <= COLUMN), "{page:?}");
                assert_eq!(*rows.last().expect("one"), if page == Page::Main { Row::Exit } else { Row::Back });
                assert!(rows.iter().all(|r| !r.title(&g).is_empty()), "{page:?} {rows:?}");
            }
        }
    }

    #[test]
    fn a_visit_leaves_the_own_house_alone() {
        let mut g = game();
        let house = House::new();
        let light = Light::bake(&house);
        let home = Home { house, light };
        (g.begun, g.play.time) = (true, 7.5);
        let world = World { ack: 0, time: 3.25, speed: 0, lamps: Vec::new(), harvests: 2, pots: Vec::new(), people: Vec::new() };
        g.visit(1, world, &home);
        assert!(!g.paused && g.play.time == 3.25 && g.play.pots.is_empty());
        g.go_home(Page::Coop);
        assert!(g.paused && g.play.time == 7.5 && g.play.pots.len() == 3 && g.page == Page::Coop);
    }

    #[test]
    fn a_new_game_goes_where_it_is_told_to() {
        let house = House::new();
        let light = Light::bake(&house);
        let home = Home { house, light };
        let mut g = game();
        assert!(!g.begun && g.saves.is_empty());
        // The first one asks nothing.
        g.press(Row::New, 0, &home);
        assert!(g.begun && !g.paused && g.settings.slot == 1);
        g.play.time = 9.5;
        g.pause();
        // The second one asks, and goes to a file of its own.
        g.press(Row::New, 0, &home);
        assert_eq!((g.page, g.rows()), (Page::Files(Why::New), vec![Row::NewFile, Row::File(1), Row::Back]));
        assert_eq!(Row::File(1).value(&g), "DAY 9, 2 PLANTS");
        g.press(Row::NewFile, 0, &home);
        assert_eq!((g.settings.slot, g.play.time as u32, g.saves.len()), (2, 1, 2));
        // Or over the first, but not without asking twice.
        g.play.time = 4.5;
        g.pause();
        g.press(Row::New, 0, &home);
        g.row = 1;
        g.press(Row::File(1), 0, &home);
        assert!(g.sure && g.paused && Row::File(1).title(&g).starts_with("SURE"));
        assert_eq!(load(1, &home).expect("still there").time, 9.5);
        g.press(Row::File(1), 0, &home);
        assert!(!g.paused && g.settings.slot == 1);
        assert_eq!((load(1, &home).expect("new").time as u32, load(2, &home).expect("kept").time), (1, 4.5));
    }

    #[test]
    fn games_are_saved_and_loaded_by_file() {
        let house = House::new();
        let light = Light::bake(&house);
        let home = Home { house, light };
        let mut g = game();
        g.press(Row::New, 0, &home);
        g.play.time = 6.5;
        g.pause();
        // Into the same file at once, and into another.
        g.press(Row::Open(Page::Files(Why::Save)), 0, &home);
        assert_eq!(g.rows()[g.row], Row::File(1));
        g.press(Row::File(1), 0, &home);
        assert_eq!((g.page, g.said.as_str()), (Page::Main, "SAVED IN SAVE 1"));
        g.press(Row::Open(Page::Files(Why::Save)), 0, &home);
        g.press(Row::NewFile, 0, &home);
        g.play.time = 8.5;
        assert_eq!(g.settings.slot, 2);
        g.pause();
        g.press(Row::Open(Page::Files(Why::Load)), 0, &home);
        g.press(Row::File(1), 0, &home);
        assert_eq!((g.play.time, g.settings.slot, g.paused), (6.5, 1, false));
        // Started again, it goes on with the last one played; a broken file is not taken for none.
        assert!(write(&file_of(3), "what is this"));
        g.press(Row::Open(Page::Files(Why::Load)), 0, &home);
        g.press(Row::File(3), 0, &home);
        assert!(g.said.contains("CANNOT") && g.play.time == 6.5 && g.free_slot() == Some(4));
        let mut again = Game::open(&home);
        again.end_film();
        assert_eq!((again.play.time, again.settings.slot, again.saves.len()), (6.5, 1, 3));
    }

    #[test]
    fn the_tutorial_leaves_the_own_house_alone() {
        let house = House::new();
        let light = Light::bake(&house);
        let home = Home { house, light };
        let mut g = game();
        g.press(Row::New, 0, &home);
        g.play.time = 5.5;
        g.pause();
        g.press(Row::Lesson, 0, &home);
        assert!(!g.paused && g.play.pots.is_empty());
        g.play.time = 2.5;
        g.pause();
        let rows = g.rows();
        assert!(rows.contains(&Row::SkipStep) && !rows.contains(&Row::New) && !rows.contains(&Row::Open(Page::Coop)));
        assert!(!rows.contains(&Row::Open(Page::Files(Why::Save))));
        assert_eq!(load(1, &home).expect("it").time, 5.5);
        g.press(Row::EndLesson, 0, &home);
        assert!(g.lesson.is_none() && g.paused && g.play.time == 5.5 && g.play.pots.len() == 3);
        assert!(g.press(Row::Exit, 0, &home));
    }
}
