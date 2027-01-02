//! What is going on: whose house is played in, and going from one to another.

use std::sync::Arc;
use crate::{
    chat::Chat,
    bag::{Bag, Press},
    asks::{Asks, Button},
    books::{Book, By, Reading, Sort},
    coop::{Visiting, World, name_of},
    files::{self, MOST_SAVES, Save},
    film::Film,
    gallery::Gallery,
    hands,
    house::House,
    keys::Do,
    lesson::Lesson,
    light::Light,
    notices::Shown,
    menu::{Page, Row},
    net,
    play::{Heard, Mode, Play, Thing, Wish},
    settings::{Screen, Settings},
    shots, trailer,
    stock::List,
};
use bevy::prelude::*;
use oz_input::{bind::Bind, nav::UiNav, pad::Family};
use oz_shell::{Shared, curtain::Curtain};

/// The house and its light, which never change. (Threads that draw plants keep them too.)
#[derive(Resource, Clone)]
pub struct Home {
    pub house: Arc<House>,
    pub light: Arc<Light>,
}

impl Home {
    pub fn new() -> Self {
        let house = House::new();
        for line in house.clashes() {
            warn!("something lies in something else: {line}");
        }
        let light = Light::bake(&house);
        Self { house: Arc::new(house), light: Arc::new(light) }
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
    /// The main menu, with its pictures: `play` is the house they are of.
    pub title: Option<Gallery>,
    /// To the main menu, as soon as the friends are gone.
    pub leaving: bool,
    /// While it is given, `play` is the house to practise in.
    pub lesson: Option<Lesson>,
    /// How the next new game is to be played.
    pub wants: Mode,
    /// What the player wants this frame.
    pub wish: Wish,
    /// The bag, while it is open, and what the pointer pressed in it.
    pub bag: Option<Bag>,
    pub pressed: Option<Press>,
    /// The computer, the list of the storage room or the encyclopedia, while it is open.
    pub book: Option<Reading>,
    /// What was pressed in it in this frame, and with the pointer.
    pub nav: UiNav,
    pub click: Option<Click>,
    /// What is asked before something is taken away, and what the pointer answered.
    pub asks: Option<Asks>,
    pub answered: Option<Button>,
    /// The order that the shop was last in.
    sort: Sort,
    /// The bag as it was when it was last open.
    pub bag_left: Option<Bag>,
    /// What is about to be ordered.
    pub cart: List,
    /// Degrees that the eye sees just now, from the lower edge of the picture to the upper.
    pub view: f32,
    /// How far the player has sat down at the computer: from 0, standing, to 1, reading.
    pub seat: f32,
    /// The menu is up, which page of it, and which row is chosen.
    pub paused: bool,
    pub page: Page,
    pub row: usize,
    /// The action whose new key is waited for.
    pub listening: Option<Do>,
    /// Whether there is a game to go on with.
    pub begun: bool,
    /// A controller is in use, and whose.
    pub pad: bool,
    pub family: Family,
    pub settings: Settings,
    pub shared: Shared,
    /// The music there is, by name, as far as it is ready.
    pub songs: Vec<String>,
    /// The devices that sound can come from, by their names.
    pub speakers: Vec<String>,
    /// The whole screen, or a window. (Each start begins with the whole screen.)
    pub full: bool,
    /// The monitors that are plugged in, from left to right.
    pub screens: Vec<Screen>,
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
    /// The trailer is taken: it moves everything itself, and nothing is written over the picture.
    pub filmed: bool,
    since_save: f32,
}

/// What the pointer pressed in a book.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Click {
    Tab(usize),
    Line(usize),
    /// The button that says what the chosen line does.
    Does,
    /// The button that sells everything there is to sell.
    SellAll,
    /// The buttons beside a line: one less in the cart, and one more.
    Fewer(usize),
    More(usize),
    /// The field that is searched by.
    Search,
    /// A button for the order of the shop, or the key that goes through them all.
    Sort(Option<By>),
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
    /// What they write to each other.
    pub chat: Chat,
    /// Where the player points, until the others have been told.
    pub ping: Option<Vec3>,
}

impl Coop {
    pub fn together(&self) -> bool {
        matches!(self.state, Company::HostingOnline | Company::HostingLocal | Company::Visiting)
    }
}

impl Game {
    pub fn open(home: &Home) -> Self {
        let mut settings = Settings::load();
        let saves = files::saves();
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
            title: None,
            leaving: false,
            lesson: None,
            wants: Mode::Story,
            wish: Wish::default(),
            bag: None,
            pressed: None,
            book: None,
            nav: UiNav::default(),
            click: None,
            asks: None,
            answered: None,
            sort: Sort::Name,
            bag_left: None,
            cart: List::new(),
            seat: 0.0,
            view: Self::NARROW,
            paused: true,
            page: Page::Main,
            row: 0,
            listening: None,
            begun,
            pad: false,
            family: Family::default(),
            settings,
            shared: Shared::load(),
            songs: Vec::new(),
            speakers: Vec::new(),
            full: true,
            screens: Vec::new(),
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
            filmed: false,
            since_save: 0.0,
        };
        if game.settings.intro {
            game.show_film(home);
        } else {
            game.show_title(home);
        }
        game
    }

    /// Somebody in the house wrote something, perhaps the player. False if it was nothing.
    pub fn hears_from(&mut self, seat: u8, name: &str, text: &str) -> bool {
        let came = self.coop.chat.came(seat, name, text);
        if came {
            self.play.heard_from_afar.push(Heard::Chat);
        }
        came
    }

    /// Points something out to everybody.
    pub fn points(&mut self, house: &House) {
        match self.play.points_at(house) {
            Some(at) if self.play.pinged(self.play.seat, at) => self.coop.ping = Some(at),
            Some(_) => {}
            None => self.play.heard_from_afar.push(Heard::Refuse),
        }
    }

    /// Whether the mouse looks about, and does not point at anything.
    pub fn looks(&self) -> bool {
        !self.paused && self.coop.chat.writing.is_none() && self.bag.is_none() && self.book.is_none() && self.asks.is_none()
    }

    /// Whether nothing is before the player's eyes but the house, and their hands are free to act.
    pub fn hands_free(&self) -> bool {
        self.looks() && !self.play.asleep()
    }

    /// Near enough to the computer's screen to read what is on it.
    pub fn seated(&self) -> bool {
        const NEAR: f32 = 0.97;
        self.seat >= NEAR
    }

    /// Degrees of view for a page with something to look at in it, for the film and for the pictures of
    /// the main menu. With a wide one, whatever is not in the middle is drawn out.
    pub const NARROW: f32 = crate::settings::VIEW[0];

    /// How much the eye is to see, in degrees.
    pub fn view_wanted(&self) -> f32 {
        if self.book.is_some() || self.film.is_some() || self.title.is_some() || matches!(&self.play.chore, Some(c) if matches!(c.work, crate::play::Work::Hunt(_))) { Self::NARROW } else { self.settings.picture.view }
    }

    /// How large everything on the screen is, against what it is drawn for. `room` is the window in pixels of that
    /// size. The menu scrolls if it gets too long. A page of a fixed size grows as far as the window lets it.
    pub fn ui_size(&self, room: Vec2) -> f32 {
        /// The tutorial's plate is wide, and has the clock beside it.
        const BESIDE_LESSON: f32 = 1.1;
        let fits = |page: Vec2| (room / page).min_element().max(1.0);
        let most = if self.film.is_some() || self.paused && self.page.pictured() {
            1.0
        } else if self.paused {
            f32::MAX
        } else if self.book.is_some() {
            fits(crate::face::PAGE + crate::face::AROUND)
        } else if self.bag.is_some() {
            fits(crate::face::BAG_PAGE + crate::face::AROUND)
        } else if self.lesson.is_some() {
            BESIDE_LESSON
        } else {
            f32::MAX
        };
        self.settings.ui_size.min(most)
    }

    /// The book whose page can be seen: that of the computer is on its screen, and has to be sat down to.
    pub fn reads(&self) -> Option<&Reading> {
        self.book.as_ref().filter(|b| !self.paused && (b.book != Book::Computer || self.seated()))
    }

    /// Whether the clock stands still: the menu stops it only for somebody who is alone.
    pub fn waits(&self) -> bool {
        self.paused && !self.coop.together()
    }

    /// Whether the clock should stand. Alone, whatever is opened stops it; in company only the host's menu
    /// does, for everybody, and they can go on with what they are doing. (A guest hears of it from the host.)
    fn stops_the_clock(&self) -> bool {
        if self.coop.together() { self.paused } else { !self.hands_free() && !self.play.asleep() }
    }

    /// Shows the intro in place of the player's own house, which waits.
    pub fn show_film(&mut self, home: &Home) {
        self.leave_stage();
        let own = std::mem::replace(&mut self.play, Play::new(&home.house, &home.light));
        let (film, stage) = Film::begin(own, &home.house, &home.light);
        (self.film, self.play, self.fresh, self.paused) = (Some(film), stage, true, false);
    }

    /// Shows the scene before the letter that has come, and then the letter.
    pub fn show_tale(&mut self, home: &Home) {
        let tale = self.play.tale.now().0;
        let own = std::mem::replace(&mut self.play, Play::new(&home.house, &home.light));
        let (film, stage) = Film::tell(tale, own, &home.house, &home.light);
        (self.film, self.play, self.fresh, self.paused) = (Some(film), stage, true, false);
    }

    /// The film is over: the main menu, or whatever was done before it, with the letter.
    pub fn end_film(&mut self, home: &Home) {
        match &self.film {
            Some(film) if film.tells.is_some() => {
                self.leave_stage();
                self.read_letter();
            }
            Some(_) => self.show_title(home),
            None => {}
        }
    }

    /// The main menu, in front of its pictures. The player's own house waits, saved, and so it does when
    /// they were in the one to practise in.
    pub fn show_title(&mut self, home: &Home) {
        self.leave_stage();
        self.close();
        self.lesson = None;
        if let Some(own) = self.away.take() {
            self.play = own;
        }
        self.save();
        let own = std::mem::replace(&mut self.play, Play::new(&home.house, &home.light));
        let (title, stage) = Gallery::open(own, &home.house, &home.light);
        (self.title, self.play, self.fresh, self.paused, self.leaving) = (Some(title), stage, true, true, false);
        (self.page, self.row, self.drop, self.typing, self.listening) = (Page::Main, 0, None, None, None);
        self.said.clear();
    }

    /// Out of the house of the film or of the main menu, into the player's own.
    pub fn leave_stage(&mut self) {
        let kept = self.film.take().map(|f| f.kept).or(self.title.take().map(|t| t.kept));
        if let Some(own) = kept {
            (self.play, self.fresh) = (own, true);
        }
    }

    /// The player's own house, wherever they are.
    pub fn own(&self) -> &Play {
        self.away.as_ref().or(self.film.as_ref().map(|f| &f.kept)).or(self.title.as_ref().map(|t| &t.kept)).unwrap_or(&self.play)
    }

    pub fn own_mut(&mut self) -> &mut Play {
        self.away.as_mut().or(self.film.as_mut().map(|f| &mut f.kept)).or(self.title.as_mut().map(|t| &mut t.kept)).unwrap_or(&mut self.play)
    }

    /// From a game to the main menu. Friends are parted from first, for the house has to know of it.
    pub fn go_to_title(&mut self, home: &Home) {
        if self.coop.state == Company::Alone {
            self.show_title(home);
        } else {
            (self.coop.ask, self.leaving) = (Some(Ask::Part), true);
        }
    }

    /// Saves, to leave the game. False if that went wrong: they are told, and can leave all the same.
    pub fn may_leave(&mut self) -> bool {
        const FAILED: &str = "IT COULD NOT BE SAVED. IS THE DISK FULL? QUIT AGAIN TO LEAVE ALL THE SAME";
        if self.save() || self.said == FAILED {
            return true;
        }
        self.said = FAILED.into();
        false
    }

    /// Keeps the player's own house in its file. False if that went wrong.
    pub fn save(&mut self) -> bool {
        self.since_save = 0.0;
        !self.begun || files::write(&files::file_of(self.settings.slot), &self.own().save())
    }

    /// The same while playing, without waiting for the disk.
    fn save_beside(&mut self) {
        self.since_save = 0.0;
        if self.begun {
            files::write_beside(files::file_of(self.settings.slot), self.own().save());
        }
    }

    /// What a save file is called.
    pub fn file_name(&self, slot: usize) -> String {
        self.saves.iter().find(|s| s.slot == slot).map(|s| s.name.clone()).filter(|n| !n.is_empty()).unwrap_or_else(|| format!("SAVE {slot}"))
    }

    /// Calls a save file something else, or nothing. False if that could not be written.
    pub fn rename(&mut self, slot: usize, name: &str, home: &Home) -> bool {
        let name = files::tidy(name, files::MOST_LETTERS);
        let done = if self.begun && slot == self.settings.slot {
            self.own_mut().name = name;
            self.save()
        } else if let Some(mut play) = files::load(slot, home) {
            play.name = name;
            files::write(&files::file_of(slot), &play.save())
        } else {
            false
        };
        self.saves = files::saves();
        done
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
        self.leave_stage();
        self.use_slot(slot);
        (self.play, self.fresh, self.begun) = (self.new_house(home), true, true);
        self.save();
        self.saves = files::saves();
    }

    /// A house as it is found by whoever begins to play in the way that was chosen.
    fn new_house(&self, home: &Home) -> Play {
        let mut play = if self.wants == Mode::Creative { Play::garden_house(&home.house, &home.light) } else { Play::new(&home.house, &home.light) };
        play.sky = crate::weather::any();
        play.in_mode(self.wants)
    }

    /// Stops playing and shows the menu.
    pub fn pause(&mut self) {
        (self.paused, self.page, self.row, self.listening, self.drop, self.typing) = (true, Page::Main, 0, None, None, None);
        (self.bag, self.book, self.asks) = (None, None, None);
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
    pub fn begin_lesson(&mut self) {
        self.save();
        self.leave_stage();
        let (lesson, house) = Lesson::begin();
        self.close();
        self.away = Some(std::mem::replace(&mut self.play, house));
        (self.lesson, self.fresh, self.paused, self.row) = (Some(lesson), true, false, 0);
    }

    /// Into somebody else's house. Their own waits, saved.
    pub fn visit(&mut self, seat: u8, world: World, home: &Home) -> Visiting {
        self.save();
        self.leave_stage();
        self.lesson = None;
        let (me, theirs) = Visiting::enter(seat, world, &home.house, &home.light);
        let own = std::mem::replace(&mut self.play, theirs);
        // (What was written to them before is no news.)
        self.play.tale.unread = false;
        self.away.get_or_insert(own);
        self.close();
        (self.fresh, self.paused, self.page, self.row, self.drop, self.typing, self.listening) = (true, false, Page::Main, 0, None, None, None);
        me
    }

    /// Back in the house that is visited, after the line broke.
    pub fn visit_again(&mut self, me: &mut Visiting, seat: u8, world: World, home: &Home) {
        me.again(seat, world, &mut self.play, &home.house, &home.light);
    }

    /// Whatever was open belongs to the house that is left.
    fn close(&mut self) {
        (self.book, self.bag, self.asks) = (None, None, None);
        self.cart.clear();
    }

    /// And out of it again: to the main menu, at the page for playing together.
    pub fn go_home(&mut self, home: &Home) {
        let page = if self.leaving { Page::Main } else { Page::Coop };
        self.show_title(home);
        self.page = page;
    }

    pub fn keep_settings(&self) {
        self.settings.save();
        if !cfg!(test) {
            self.shared.save();
        }
    }

    /// One frame of an open book, after the house has had its own: what is traded there goes out
    /// with everything else that was done.
    fn read_on(&mut self) {
        match self.play.called {
            Some(Thing::Computer) => {
                self.book = Some(Reading { sort: self.sort, ..Reading::open(Book::Computer) });
                self.play.heard.push(Heard::Sit);
            }
            Some(Thing::Storage) => self.book = Some(Reading::open(Book::Storage)),
            _ => {}
        }
        let (mut nav, mut click) = (std::mem::take(&mut self.nav), self.click.take());
        if self.reads().is_none() {
            // Nothing is chosen before it can be seen. But whoever sits down can get up at once.
            (nav, click) = (UiNav { back: nav.back, alt: nav.alt, ..default() }, None);
        }
        if let Some(mut book) = self.book.take() {
            match click {
                Some(Click::Tab(i)) if i < book.book.tabs().len() => {
                    book.go(i);
                    self.play.heard.push(Heard::Choose);
                }
                Some(Click::Line(i)) if i < book.lines(&self.play, &self.cart).len() => {
                    book.choose(i);
                    // (In the shop there are buttons for what goes into the cart.)
                    nav.accept = !book.sells(book.chosen(&self.play, &self.cart));
                }
                Some(Click::Search) => book.search.typing = true,
                Some(Click::Does) => nav.accept = true,
                Some(Click::SellAll | Click::Sort(None)) if book.for_all(&self.play).is_some() => book.do_for_all(&mut self.play),
                Some(Click::Sort(by)) if book.sorts() => {
                    book.sort_by(by);
                    self.sort = book.sort;
                    self.play.heard.push(Heard::Choose);
                }
                Some(Click::Fewer(i) | Click::More(i)) if i < book.lines(&self.play, &self.cart).len() => {
                    book.choose(i);
                    (nav.left, nav.right) = (matches!(click, Some(Click::Fewer(_))), matches!(click, Some(Click::More(_))));
                }
                _ => {}
            }
            if book.turn(&nav, &mut self.play, &mut self.cart) {
                self.book = Some(book);
            }
        }
        let sat = self.play.typing;
        self.play.typing = self.book.as_ref().is_some_and(|b| b.book == Book::Computer);
        if sat && !self.play.typing {
            self.play.heard.push(Heard::Sit);
        }
    }

    /// What to press for something, in the words of the device in use.
    pub fn prompt(&self, what: Do) -> String {
        let binds = &self.settings.binds;
        if self.pad {
            return binds.pad(what).map_or("-", |b| self.family.label(b)).into();
        }
        match binds.key(what, 0).or(binds.key(what, 1)) {
            Some(Bind::Mouse(MouseButton::Left)) => "LEFT CLICK".into(),
            Some(Bind::Mouse(MouseButton::Right)) => "RIGHT CLICK".into(),
            key => key.map_or("-".into(), |b| b.name()),
        }
    }
}

fn step(time: Res<Time>, home: Res<Home>, mut game: ResMut<Game>, curtain: Option<Res<Curtain>>) {
    let game = &mut *game;
    (game.play.units, game.play.clock, game.play.outfit, game.play.games, game.play.warned) = (game.settings.units, game.settings.clock, game.settings.outfit, game.settings.games, game.settings.notices != Shown::None);
    if game.play.asleep() {
        // Somebody went to bed, or to another house: whatever the others had open is put away.
        (game.book, game.bag, game.asks) = (None, None, None);
    }
    if let Some(title) = &mut game.title
        && curtain.as_ref().is_none_or(|c| c.open())
    {
        // (Not faster than they can be looked at, after a frame that took long.)
        const LONGEST: f32 = 0.1;
        title.advance(&mut game.play, time.delta_secs().min(LONGEST));
    }
    if game.waits() || curtain.is_some_and(|c| !c.open()) {
        game.play.heard.clear();
        game.play.pours = default();
        return;
    }
    // A frame that took long does not send anybody through a wall.
    const LONGEST: f32 = 0.05;
    let dt = time.delta_secs().min(LONGEST);
    if let Some(film) = &mut game.film {
        if !film.advance(&mut game.play, &home.house, &home.light, dt) {
            game.end_film(&home);
        }
        return;
    }
    if game.filmed {
        return;
    }
    let wish = if game.paused { Wish::default() } else { game.wish };
    if game.coop.state != Company::Visiting {
        game.play.still = game.stops_the_clock();
    }
    game.play.step(&wish, &home.house, &home.light, dt);
    // (Behind a menu or a page nobody would see them go by.)
    if !game.paused && game.book.is_none() && !game.play.asleep() {
        game.play.notices.pass(dt);
    }
    game.read_on();
    if let Some(book) = &mut game.book {
        book.dwell(&mut game.play, dt);
    }
    // A letter waits until whoever gets it has their hands free.
    if game.play.tale.unread && game.lesson.is_none() && game.hands_free() {
        // (A house that friends are in cannot wait for a film.)
        if game.coop.state == Company::Alone && !game.filmed { game.show_tale(&home) } else { game.read_letter() }
        return;
    }
    if let Some(lesson) = &mut game.lesson
        && !lesson.watch(&mut game.play, wish.used, dt)
    {
        game.show_title(&home);
        game.said = "NOW YOU KNOW HOW. HAVE FUN!".into();
        return;
    }
    game.since_save += dt;
    if game.since_save > SAVE_EVERY {
        game.save_beside();
    }
}

/// The same, for tests that press keys.
#[cfg(test)]
pub fn step_for_test(time: Res<Time>, home: Res<Home>, game: ResMut<Game>) {
    step(time, home, game, None);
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
        .add_systems(Update, (hands::read, hands::menu, hands::window, shots::direct, trailer::direct, step, net::talk, last_words).chain().in_set(Rules));
}
