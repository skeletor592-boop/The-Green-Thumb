//! What is going on: whose house is played in, and going from one to another.

use crate::{
    chooser::Chooser,
    coop::{Visiting, World, name_of},
    files::{self, MOST_SAVES, Save},
    film::Film,
    hands,
    house::House,
    keys::Do,
    lesson::Lesson,
    light::Light,
    menu::{Page, Row},
    net,
    play::{Play, Wish},
    settings::Settings,
    shots,
};
use bevy::prelude::*;
use oz_input::pad::Family;
use oz_shell::{Shared, curtain::Curtain};

/// The house and its light, which never change.
#[derive(Resource)]
pub struct Home {
    pub house: House,
    pub light: Light,
}

impl Home {
    pub fn new() -> Self {
        let house = House::new();
        let light = Light::bake(&house);
        Self { house, light }
    }
}

/// Seconds between two saves.
const SAVE_EVERY: f32 = 20.0;

/// What it is called, everywhere.
pub const NAME_OF_GAME: &str = "THE GREEN THUMB";

#[derive(Resource)]
pub struct Game {
    pub play: Play,
    /// While it is shown, `play` is the house it plays in.
    pub film: Option<Film>,
    /// While it is given, `play` is the house to practise in.
    pub lesson: Option<Lesson>,
    /// What the player wants this frame.
    pub wish: Wish,
    /// What branches out to choose from, while it does.
    pub chooser: Option<Chooser>,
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

impl Game {
    pub fn open(home: &Home) -> Self {
        let mut settings = Settings::load();
        let saves = files::saves(home);
        // The one played last, or else any that can be.
        let good = |s: &&Save| s.holds.is_some();
        if let Some(save) = saves.iter().filter(good).find(|s| s.slot == settings.slot).or(saves.iter().find(good)) {
            settings.slot = save.slot;
        }
        let kept = files::load(settings.slot, home);
        let begun = kept.is_some();
        let mut game = Self {
            play: kept.unwrap_or_else(|| Play::new(&home.house, &home.light)),
            film: None,
            lesson: None,
            wish: Wish::default(),
            chooser: None,
            paused: true,
            page: Page::Main,
            row: 0,
            sure: false,
            listening: None,
            begun,
            pad: false,
            family: Family::default(),
            settings,
            shared: Shared::load(),
            full: true,
            sizes: Vec::new(),
            drop: None,
            slid: false,
            typing: None,
            text: String::new(),
            coop: Coop::default(),
            saves,
            said: String::new(),
            away: None,
            fresh: true,
            since_save: 0.0,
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
        !self.begun || files::write(&files::file_of(self.settings.slot), &own.save())
    }

    /// The first number that no file has.
    pub fn free_slot(&self) -> Option<usize> {
        (1..=MOST_SAVES).find(|n| self.saves.iter().all(|s| s.slot != *n))
    }

    pub fn use_slot(&mut self, slot: usize) {
        self.settings.slot = slot;
        self.settings.save();
    }

    /// A new house, in a file that is new or written over.
    pub fn begin(&mut self, slot: usize, home: &Home) {
        // The one that is left is kept as it is.
        self.save();
        self.use_slot(slot);
        (self.play, self.fresh, self.begun) = (Play::new(&home.house, &home.light), true, true);
        self.save();
        self.saves = files::saves(home);
    }

    /// Stops playing and shows the menu.
    pub fn pause(&mut self) {
        self.end_film();
        (self.paused, self.page, self.row, self.sure, self.listening, self.drop, self.typing) = (true, Page::Main, 0, false, None, None, None);
        self.chooser = None;
        self.save();
    }

    /// The share of the window's pixels that the picture is drawn with, each way.
    pub fn share_of(&self, window: (u32, u32)) -> f32 {
        self.settings.picture.size.map_or(1.0, |(w, h)| (w as f32 / window.0.max(1) as f32).min(h as f32 / window.1.max(1) as f32).min(1.0))
    }

    /// Whether they are in another house than their own: a friend's, or the one to practise in.
    pub fn is_out(&self) -> bool {
        self.away.is_some()
    }

    /// Whether there is a house to go to from the menu.
    pub fn can_play(&self) -> bool {
        self.begun || self.is_out()
    }

    /// The player's name, for others.
    pub fn name(&self) -> String {
        name_of(&self.shared.name)
    }

    /// Into the house to practise in. Their own waits, saved.
    pub fn begin_lesson(&mut self, home: &Home) {
        self.save();
        let (lesson, house) = Lesson::begin(&home.house, &home.light);
        self.away = Some(std::mem::replace(&mut self.play, house));
        (self.lesson, self.fresh, self.paused, self.row) = (Some(lesson), true, false, 0);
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
        let binds = &self.settings.binds;
        if self.pad {
            return binds.pad(what).map_or("-", |b| self.family.label(b)).into();
        }
        binds.key(what, 0).or(binds.key(what, 1)).map_or("-".into(), |b| b.name())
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
    let home = Home::new();
    app.init_resource::<net::Net>()
        .insert_resource(Game::open(&home))
        .insert_resource(home)
        .add_systems(Update, (hands::read, hands::menu, hands::window, shots::direct, step, net::talk, last_words).chain().in_set(Rules));
}
