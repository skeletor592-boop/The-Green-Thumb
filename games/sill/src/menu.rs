//! The menu: its pages, what stands in them, and what happens when a row is pressed. How it looks
//! is in `face/menu.rs`.

use crate::{
    coop::{MOST_PEOPLE, NAME, name_of},
    files,
    game::{Ask, Company, Game, Home, NAME_OF_GAME},
    hands::plain,
    books::{Book, Reading},
    keys::Do,
    notices::Shown,
    outfit::{Outfit, Part as Worn},
    play::Mode,
    settings::{BRIGHTNESS, Occlusion, Screen, Shadows, Tips, UI_SIZE, VIEW},
    units::{Clock, Units},
};
use bevy::prelude::*;
use oz_input::actions::{Action, ActionMap};

mod stats;
pub use stats::Stat;

/// The most rows any page with a list has.
pub const MOST_ROWS: usize = 15;
/// The most a list that drops down can hold.
pub const MOST_PICKS: usize = 12;
/// Letters of an invitation, at most.
const INVITATION: usize = 400;
/// Games on the local network that are listed.
const MOST_FOUND: usize = 6;

/// The pages of the menu.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Main,
    /// How a new game is to be played.
    Modes,
    Files(Why),
    /// To give save files names, on the way to one of the pages for them.
    Names(Why),
    /// To throw some of them away.
    Delete(Why),
    Coop,
    /// All there is to know of the game that is played.
    Stats,
    /// What the player looks like.
    Character,
    Graphics,
    Sound,
    /// What stands on the screen, and how.
    Interface,
    /// The controls, on a picture of a keyboard and on one of a controller.
    Controls,
    Pad,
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
            Page::Modes => "CHOOSE A MODE",
            Page::Files(Why::New) => "NEW GAME",
            Page::Files(Why::Save) => "SAVE GAME",
            Page::Files(Why::Load) => "LOAD GAME",
            Page::Names(_) => "RENAME A SAVE",
            Page::Delete(_) => "DELETE A SAVE",
            Page::Coop => "CO-OP",
            Page::Stats => "STATS",
            Page::Character => "CHARACTER",
            Page::Graphics => "GRAPHICS",
            Page::Sound => "SOUND",
            Page::Interface => "UI",
            Page::Controls => "KEYBOARD AND MOUSE",
            Page::Pad => "CONTROLLER",
        }
    }

    /// Whether its rows are labels around a picture, not a list.
    pub fn pictured(self) -> bool {
        matches!(self, Page::Controls | Page::Pad)
    }
}

/// The rows of the menu, on whichever page.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Row {
    Continue,
    New,
    /// A new game, played so.
    Begin(Mode),
    /// The last letter of the story.
    Letter,
    /// A save file by its number, and one that is not there yet.
    File(usize),
    NewFile,
    Open(Page),
    /// A house to practise in; and while there, on to the next step, or out.
    Lesson,
    /// A line on the page of numbers. There is nothing to press.
    Stat(Stat),
    /// The list of notifications.
    Notices,
    /// Writes to friends.
    Chat,
    SkipStep,
    EndLesson,
    Intro,
    Exit,
    Monitor,
    Fullscreen,
    Vsync,
    Resolution,
    Smooth,
    Shadows,
    Corners,
    Edges,
    Glow,
    View,
    UiSize,
    /// Which notifications come up by themselves.
    Toasts,
    /// Whether the bell with the number of notifications is there.
    Bell,
    /// Whether what can be done stays there, goes away or never comes.
    Tips,
    /// The same for the name of what is in the hand.
    ItemName,
    /// The list of keys at the left side.
    KeysListed,
    /// Trimming and remedies as small games.
    Games,
    Units,
    Clock,
    Brightness,
    IntroFirst,
    Master,
    Effects,
    Nature,
    Music,
    /// Which piece is played.
    Song,
    /// The device that sound comes from.
    Speaker,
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
    /// Joins with the code that was copied.
    Paste,
    Called,
    /// A part of what the player looks like, and all of it by chance.
    Wear(Worn),
    Surprise,
    /// A game that was found on the local network.
    Found(usize),
    /// Ends playing together, or trying to.
    Part,
    Back,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fixed {
    /// (On a controller only: the keys for it can be changed.)
    Walk,
    Look,
    Menu,
}

impl Row {
    /// Whether left and right change it.
    pub fn turns(self) -> bool {
        self.slides() || matches!(self, Row::LookSpeed | Row::Upside | Row::Wear(_))
    }

    /// Whether it is a slider.
    pub fn slides(self) -> bool {
        self.span().is_some()
    }

    /// A slider's least and most, how fine it is, and how far a key moves it.
    fn span(self) -> Option<[f32; 4]> {
        match self {
            Row::Master | Row::Effects | Row::Nature | Row::Music => Some([0.0, 1.0, 0.01, 0.05]),
            Row::View => Some([VIEW[0], VIEW[1], 1.0, 5.0]),
            Row::UiSize => Some([UI_SIZE[0], UI_SIZE[1], 0.05, 0.05]),
            _ => None,
        }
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
            Row::Begin(mode) => mode.name().into(),
            Row::Letter => "READ THE LETTER".into(),
            Row::File(slot) => {
                let now = if g.begun && g.settings.slot == slot { " (NOW)" } else { "" };
                format!("{}{now}", g.file_name(slot))
            }
            Row::NewFile if g.typing == Some(self) => "WHAT IS IT CALLED?".into(),
            Row::NewFile => if matches!(g.page, Page::Files(Why::Save)) { "SAVE AS A NEW FILE" } else { "IN A NEW FILE" }.into(),
            Row::Open(Page::Names(_)) => "RENAME A SAVE".into(),
            Row::Open(Page::Delete(_)) => "DELETE A SAVE".into(),
            Row::Open(Page::Files(Why::Save)) => "SAVE GAME".into(),
            Row::Open(Page::Files(_)) => "LOAD GAME".into(),
            Row::Open(Page::Coop) => "CO-OP".into(),
            Row::Open(Page::Stats) => "STATS".into(),
            Row::Stat(what) => what.title().into(),
            Row::Open(Page::Character) => "CHARACTER".into(),
            Row::Open(Page::Graphics) => "GRAPHICS SETTINGS".into(),
            Row::Open(Page::Sound) => "SOUND SETTINGS".into(),
            Row::Open(Page::Interface) => "UI SETTINGS".into(),
            Row::Open(Page::Pad) => "CONTROLLER PAGE".into(),
            Row::Open(_) if g.page == Page::Pad => "KEYBOARD PAGE".into(),
            Row::Open(_) => "CONTROLS".into(),
            Row::Lesson => "TUTORIAL".into(),
            Row::SkipStep => "SKIP THIS STEP".into(),
            Row::EndLesson => "END TUTORIAL".into(),
            Row::Intro => "WATCH INTRO".into(),
            // With a shelf of games to go back to, that is where it leads.
            Row::Exit if oz_shell::launched() => oz_shell::quit_label().into(),
            Row::Exit => "EXIT GAME".into(),
            Row::Monitor => "MONITOR".into(),
            Row::Fullscreen => "DISPLAY MODE".into(),
            Row::Vsync => "VSYNC".into(),
            Row::Resolution => "RESOLUTION".into(),
            Row::Smooth => "KEEP IT SMOOTH".into(),
            Row::Shadows => "SHADOWS".into(),
            Row::Corners => "AMBIENT OCCLUSION".into(),
            Row::Edges => "SMOOTH EDGES".into(),
            Row::Glow => "GLOW".into(),
            Row::View => "FIELD OF VIEW".into(),
            Row::UiSize => "UI SIZE".into(),
            Row::Toasts => "NOTIFICATIONS".into(),
            Row::Bell => "NOTIFICATION ICON".into(),
            Row::Tips => "TIPS AT THE BOTTOM".into(),
            Row::ItemName => "NAME OF THE ITEM".into(),
            Row::KeysListed => "CONTROLS ON THE LEFT".into(),
            Row::Games => "MINI GAMES".into(),
            Row::Units => "UNITS".into(),
            Row::Clock => "CLOCK".into(),
            Row::Notices if g.play.notices.unread() > 0 => format!("NOTIFICATIONS ({})", g.play.notices.unread()),
            Row::Notices => "NOTIFICATIONS".into(),
            Row::Chat => "WRITE TO FRIENDS".into(),
            Row::Brightness => "BRIGHTNESS".into(),
            Row::IntroFirst => "INTRO AT START".into(),
            Row::Master => "MASTER VOLUME".into(),
            Row::Effects => "TOOLS AND STEPS".into(),
            Row::Nature => "BIRDS AND AIR".into(),
            Row::Music => "BACKGROUND MUSIC".into(),
            Row::Song => "WHAT IS PLAYED".into(),
            Row::Speaker => "OUTPUT DEVICE".into(),
            Row::LookSpeed => "LOOK SPEED".into(),
            Row::Upside => "INVERT LOOK".into(),
            Row::Bind(what) => what.title().into(),
            Row::Always(Fixed::Walk) => "WALK".into(),
            Row::Always(Fixed::Look) => "LOOK AROUND".into(),
            Row::Always(Fixed::Menu) => "MENU".into(),
            Row::Defaults => "RESET CONTROLS".into(),
            Row::HostOnline => "HOST ONLINE".into(),
            Row::HostLocal => "HOST ON LOCAL NETWORK".into(),
            Row::Code if g.coop.state == Company::HostingLocal => "ADDRESS (PRESS TO COPY)".into(),
            Row::Code => "INVITE CODE (PRESS TO COPY)".into(),
            Row::Join => "JOIN WITH A CODE".into(),
            Row::Paste => "PASTE CODE AND JOIN".into(),
            Row::Called => "YOUR NAME".into(),
            Row::Wear(part) => part.name().into(),
            Row::Surprise => "SURPRISE ME".into(),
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
        if g.typing == Some(self) {
            // (The end of it, if it is long.)
            const SHOWN: usize = 22;
            return format!("{}_", &g.text[g.text.len().saturating_sub(SHOWN)..]);
        }
        match self {
            Row::Stat(what) => what.value(g),
            Row::File(slot) => g.saves.iter().find(|s| s.slot == slot).map_or(String::new(), |s| match s.holds {
                Some((day, plants)) => {
                    // (In columns, one under the other: each letter is as wide as any other.)
                    let (day, plants) = (format!("DAY {day}"), format!("{plants} PLANT{}", if plants == 1 { " " } else { "S" }));
                    format!("{:<9}  {day:<8}  {plants:>10}", s.mode.name())
                },
                None => "CANNOT BE READ".into(),
            }),
            Row::Master | Row::Effects | Row::Nature | Row::Music => format!("{:.0}%", g.slider(self) * 100.0),
            Row::View => format!("{:.0}", g.settings.picture.view),
            Row::UiSize => format!("{:.0}%", g.settings.ui_size * 100.0),
            Row::LookSpeed => format!("< {:.1} >", g.settings.look_speed),
            Row::Upside => if g.settings.upside { "< ON >" } else { "< OFF >" }.into(),
            Row::Bind(what) if g.listening == Some(what) => "PRESS A KEY".into(),
            Row::Bind(what) => {
                let names: Vec<String> = [0, 1].into_iter().filter_map(|slot| g.settings.binds.key(what, slot)).map(|b| b.name()).collect();
                if names.is_empty() { "NONE".into() } else { names.join(" / ") }
            }
            Row::Always(Fixed::Walk) => String::new(),
            Row::Always(Fixed::Look) => "MOUSE".into(),
            Row::Always(Fixed::Menu) => "ESC".into(),
            Row::Join => "TYPE IT".into(),
            Row::Called => g.name(),
            Row::Wear(part) => format!("< {} >", g.settings.outfit.says(part)),
            Row::Code => g.coop.code.clone().unwrap_or_else(|| "...".into()),
            Row::Found(i) => g.coop.found.get(i).map_or(String::new(), |f| format!("{} OF {MOST_PEOPLE}", f.people)),
            _ => String::new(),
        }
    }

    /// Whether it waits for its new key.
    pub fn is_heard(self, g: &Game) -> bool {
        matches!(self, Row::Bind(what) if g.listening == Some(what))
    }

    /// The same on a controller.
    pub fn pad_value(self, g: &Game) -> String {
        match self {
            Row::Bind(what) if g.listening == Some(what) => "PRESS A BUTTON".into(),
            Row::Bind(Do::Forward | Do::Back | Do::Left | Do::Right) => "LEFT STICK".into(),
            Row::Bind(what) => g.settings.binds.pad(what).map_or("-", |b| g.family.label(b)).into(),
            Row::Always(Fixed::Walk) => "LEFT STICK".into(),
            Row::Always(Fixed::Look) => "RIGHT STICK".into(),
            Row::Always(Fixed::Menu) => g.family.label(GamepadButton::Start).into(),
            _ => String::new(),
        }
    }
}

/// A device's name as it fits in the list, in letters that there are.
fn shown(device: &str) -> String {
    const LETTERS: usize = 22;
    let plain: String = device.chars().map(|c| if c.is_ascii_graphic() || c == ' ' { c.to_ascii_uppercase() } else { '?' }).collect();
    // (Two outlets of one card often differ only at the end.)
    if plain.len() <= LETTERS { plain } else { format!("{}..{}", plain[..13].trim_end(), plain[plain.len() - 7..].trim_start()) }
}

/// The next step up or down. Pressed rather than turned (`by` 0), the least comes after the most.
fn turn(x: f32, by: i32, each: f32, least: f32, most: f32) -> f32 {
    let step = if by < 0 { -1.0 } else { 1.0 };
    let next = ((x + step * each) / each).round() * each;
    if by == 0 && next > most + 0.001 { least } else { next.clamp(least, most) }
}

impl Game {
    /// Opens the list of notifications.
    pub fn read_notices(&mut self) {
        self.play.notices.opened();
        (self.book, self.bag) = (Some(Reading::open(Book::Notices)), None);
    }

    fn open_page(&mut self, page: Page, home: &Home) {
        (self.page, self.row) = (page, 0);
        self.said.clear();
        if let Page::Files(why) | Page::Names(why) | Page::Delete(why) = page {
            self.saves = files::saves(home);
            // To save, the file that is played comes first to hand.
            let now = Row::File(self.settings.slot);
            self.row = self.rows().iter().position(|r| why != Why::New && *r == now).unwrap_or(0);
        }
    }

    /// A file was pressed on one of the pages for them. Another game is not lost without being asked
    /// about.
    fn press_file(&mut self, slot: usize, home: &Home) {
        if let Page::Delete(_) = self.page {
            return self.ask_to_delete(slot);
        }
        let Page::Files(why) = self.page else {
            // On the page for names, the name is typed.
            if self.saves.iter().any(|s| s.slot == slot && s.holds.is_some()) {
                (self.text, self.typing) = (self.saves.iter().find(|s| s.slot == slot).map_or(String::new(), |s| s.name.clone()), Some(Row::File(slot)));
            } else {
                self.said = format!("{} CANNOT BE READ", self.file_name(slot));
            }
            return;
        };
        let loses = why == Why::New || (why == Why::Save && slot != self.settings.slot);
        if loses {
            self.ask_to_replace(slot, why);
        } else {
            self.take_file(slot, why, home);
        }
    }

    /// A file was chosen, new or not.
    pub fn take_file(&mut self, slot: usize, why: Why, home: &Home) {
        match why {
            Why::New => {
                self.begin(slot, home);
                (self.paused, self.page, self.row) = (false, Page::Main, 0);
            }
            Why::Save => {
                self.use_slot(slot);
                let done = self.save();
                self.open_page(Page::Main, home);
                self.saves = files::saves(home);
                self.said = if done { format!("SAVED IN {}", self.file_name(slot)) } else { "IT COULD NOT BE SAVED. IS THE DISK FULL?".into() };
            }
            Why::Load => {
                self.save();
                match files::load(slot, home) {
                    Some(play) => {
                        self.leave_stage();
                        (self.play, self.fresh, self.begun, self.paused, self.page, self.row) = (play, true, true, false, Page::Main, 0);
                        self.use_slot(slot);
                    }
                    None => self.said = format!("{} CANNOT BE READ", self.file_name(slot)),
                }
            }
        }
    }

    /// Throws a save file away. The page stays open, for there may be more.
    pub fn delete_file(&mut self, slot: usize, home: &Home) {
        let name = self.file_name(slot);
        let gone = !self.is_played(slot) && files::remove(&files::file_of(slot));
        self.saves = files::saves(home);
        self.said = if gone { format!("{name} IS DELETED") } else { format!("{name} CANNOT BE DELETED") };
        if gone && slot == self.settings.slot {
            // (There is nothing left to go on with.)
            self.begun = false;
        }
        self.row = self.row.min(self.rows().len().saturating_sub(1));
    }

    /// Whether that is the game one is in just now: it would only be saved again.
    pub fn is_played(&self, slot: usize) -> bool {
        self.begun && self.title.is_none() && slot == self.settings.slot
    }

    /// Whether a little room is left over a row of the page that is open, because something else begins there: games
    /// and what is done with them, settings, and the way out.
    pub fn sets_apart(&self, row: Row) -> bool {
        match (self.page, row) {
            (Page::Main, Row::Notices | Row::SkipStep | Row::Lesson | Row::Open(Page::Character) | Row::Exit | Row::EndLesson) => true,
            (Page::Main, _) => false,
            (Page::Files(_), Row::Open(Page::Names(_))) => true,
            (Page::Files(_), Row::File(slot)) => self.saves.first().is_some_and(|s| s.slot == slot) && self.rows().first() == Some(&Row::NewFile),
            (Page::Coop, Row::HostOnline | Row::Join | Row::Found(0)) => true,
            (Page::Graphics, Row::Shadows | Row::View) => true,
            (Page::Sound, Row::Song) => true,
            (Page::Character, Row::Surprise) => true,
            (_, Row::Back) => true,
            _ => false,
        }
    }

    pub fn rows(&self) -> Vec<Row> {
        match self.page {
            Page::Main => {
                if self.title.is_some() {
                    return [
                        (self.begun, Row::Continue),
                        (true, Row::New),
                        (!self.saves.is_empty(), Row::Open(Page::Files(Why::Load))),
                        (true, Row::Lesson),
                        (true, Row::Open(Page::Coop)),
                        (true, Row::Open(Page::Character)),
                        (true, Row::Open(Page::Graphics)),
                        (true, Row::Open(Page::Sound)),
                        (true, Row::Open(Page::Interface)),
                        (true, Row::Open(Page::Controls)),
                        (true, Row::Intro),
                        (true, Row::Exit),
                    ].into_iter().filter(|r| r.0).map(|r| r.1).collect();
                }
                // In the middle of a game: what belongs to it. The rest is in the main menu.
                let (alone, learning) = (!self.coop.together() && self.lesson.is_none(), self.lesson.is_some());
                [
                    (self.can_play(), Row::Continue),
                    (self.begun && !self.is_out(), Row::Open(Page::Files(Why::Save))),
                    (alone && !self.saves.is_empty(), Row::Open(Page::Files(Why::Load))),
                    (self.can_play() && !learning && self.play.mode == Mode::Story, Row::Letter),
                    (self.can_play() && !learning, Row::Notices),
                    (learning, Row::SkipStep),
                    (!learning, Row::Open(Page::Stats)),
                    (!learning, Row::Open(Page::Coop)),
                    (!learning, Row::Open(Page::Character)),
                    (true, Row::Open(Page::Graphics)),
                    (true, Row::Open(Page::Sound)),
                    (true, Row::Open(Page::Interface)),
                    (true, Row::Open(Page::Controls)),
                    (learning, Row::EndLesson),
                    (true, Row::Exit),
                ].into_iter().filter(|r| r.0).map(|r| r.1).collect()
            }
            Page::Modes => Mode::ALL.into_iter().map(Row::Begin).chain([Row::Back]).collect(),
            Page::Files(why) => {
                let new = (why != Why::Load && self.free_slot().is_some()).then_some(Row::NewFile);
                let names = (why != Why::New && !self.saves.is_empty()).then_some(Row::Open(Page::Names(why)));
                let delete = (why != Why::New && !self.saves.is_empty()).then_some(Row::Open(Page::Delete(why)));
                new.into_iter().chain(self.saves.iter().map(|s| Row::File(s.slot))).chain(names).chain(delete).chain([Row::Back]).collect()
            }
            Page::Names(_) | Page::Delete(_) => self.saves.iter().map(|s| Row::File(s.slot)).chain([Row::Back]).collect(),
            Page::Coop => match self.coop.state {
                Company::Alone => [Row::Called, Row::HostOnline, Row::HostLocal, Row::Join, Row::Paste].into_iter().chain((0..self.coop.found.len().min(MOST_FOUND)).map(Row::Found)).chain([Row::Back]).collect(),
                Company::Joining => vec![Row::Part, Row::Back],
                Company::Visiting => vec![Row::Continue, Row::Chat, Row::Part, Row::Back],
                _ => vec![Row::Continue, Row::Code, Row::Chat, Row::Part, Row::Back],
            },
            Page::Stats => Stat::of(self).into_iter().map(Row::Stat).chain([Row::Back]).collect(),
            Page::Character => [Row::Called].into_iter().chain(Worn::SHOWN.map(Row::Wear)).chain([Row::Surprise, Row::Back]).collect(),
            Page::Graphics => vec![Row::Monitor, Row::Resolution, Row::Fullscreen, Row::Vsync, Row::Smooth, Row::Shadows, Row::Corners, Row::Edges, Row::Glow, Row::Brightness, Row::View, Row::Back],
            Page::Interface => vec![Row::UiSize, Row::Toasts, Row::Bell, Row::Tips, Row::ItemName, Row::KeysListed, Row::Games, Row::Units, Row::Clock, Row::IntroFirst, Row::Back],
            Page::Sound => vec![Row::Master, Row::Music, Row::Effects, Row::Nature, Row::Song, Row::Speaker, Row::Back],
            Page::Controls => Do::ALL.iter().map(|d| Row::Bind(*d)).chain([Row::Always(Fixed::Look), Row::Always(Fixed::Menu), Row::LookSpeed, Row::Upside, Row::Defaults, Row::Open(Page::Pad), Row::Back]).collect(),
            Page::Pad => {
                // (Walking is always the stick. Boxes have no button, unless somebody gave them one.)
                let own = |d: &Do| match d {
                    Do::Forward | Do::Back | Do::Left | Do::Right => false,
                    Do::Box(_) | Do::Notices | Do::Chat => self.settings.binds.pad(*d).is_some(),
                    _ => true,
                };
                Do::ALL.iter().copied().filter(own).map(Row::Bind).chain([Row::Always(Fixed::Walk), Row::Always(Fixed::Look), Row::Always(Fixed::Menu), Row::LookSpeed, Row::Upside, Row::Defaults, Row::Open(Page::Controls), Row::Back]).collect()
            }
        }
    }

    /// One page back; from the first, back to the game if there is one.
    pub fn back(&mut self) {
        self.said.clear();
        if self.page == Page::Main {
            // (Before the main menu there is nothing to go back to.)
            self.paused = self.title.is_some() || !self.can_play();
            return;
        }
        let from = match self.page {
            Page::Modes => Row::New,
            Page::Files(Why::New) => Row::Begin(self.wants),
            Page::Pad => Row::Open(Page::Controls),
            page => Row::Open(page),
        };
        self.page = match self.page {
            Page::Names(why) | Page::Delete(why) => Page::Files(why),
            Page::Files(Why::New) => Page::Modes,
            _ => Page::Main,
        };
        self.row = self.rows().iter().position(|r| *r == from).unwrap_or(0);
    }

    /// Up and down the rows, and any way from label to label around a picture.
    pub fn choose(&mut self, down: i32, right: i32) {
        let many = self.rows().len() as i32;
        if self.page.pictured() {
            let labels = crate::board::labels(&self.rows(), self);
            self.row = crate::board::next(&labels, self.row, Vec2::new(right as f32, down as f32));
            return;
        }
        self.row = (self.row as i32 + down).rem_euclid(many) as usize;
    }

    /// From one page of the controls to the other. Nothing on any other page.
    pub fn turn_page(&mut self, home: &Home) {
        match self.page {
            Page::Controls => self.open_page(Page::Pad, home),
            Page::Pad => self.open_page(Page::Controls, home),
            _ => {}
        }
    }

    /// Whether left and right change the chosen row.
    pub fn turns(&self) -> bool {
        self.rows().get(self.row).is_some_and(|r| r.turns())
    }

    /// Presses a row (`by` 0), or turns it a step up or down. True if that leaves the game.
    pub fn press(&mut self, row: Row, by: i32, home: &Home) -> bool {
        // A list that was open is closed by pressing its row again.
        let open = self.drop.take().map(|d| d.0);
        if by != 0 && !row.turns() {
            return false;
        }
        if let Some((_, now)) = self.picks(row) {
            self.drop = (open != Some(row)).then_some((row, now));
            return false;
        }
        if let Some([least, most, _, step]) = row.span() {
            if by != 0 {
                self.slide(row, self.slider(row) + step / (most - least) * by as f32);
            }
            return false;
        }
        match row {
            Row::Continue => {
                self.leave_stage();
                self.said.clear();
                self.paused = false;
            }
            // With nothing saved yet there is nothing to choose.
            Row::New => self.open_page(Page::Modes, home),
            Row::Begin(mode) => {
                self.wants = mode;
                if self.saves.is_empty() { self.take_file(1, Why::New, home) } else { self.open_page(Page::Files(Why::New), home) }
            }
            Row::Letter => {
                self.paused = false;
                self.read_letter();
            }
            Row::NewFile => {
                // Its name first. Nothing is made before that is done.
                (self.text, self.typing) = (String::new(), Some(Row::NewFile));
            }
            Row::File(slot) => self.press_file(slot, home),
            // The controls open on what is in the hand.
            Row::Open(Page::Controls) if self.page == Page::Main && self.pad => self.open_page(Page::Pad, home),
            Row::Open(page) => self.open_page(page, home),
            Row::Lesson => self.begin_lesson(),
            Row::Notices => {
                self.leave_stage();
                self.paused = false;
                self.read_notices();
            }
            Row::Chat => {
                self.leave_stage();
                self.paused = false;
                self.coop.chat.open();
            }
            Row::Stat(_) => {}
            Row::SkipStep => {
                if let Some(lesson) = &mut self.lesson {
                    lesson.skip(&mut self.play);
                    self.paused = false;
                }
            }
            Row::EndLesson => self.show_title(home),
            Row::Intro => self.show_film(home),
            // In the middle of a game, one may only want to go to the main menu.
            Row::Exit if self.title.is_none() => self.ask_to_leave(),
            Row::Exit => return self.may_leave(),
            Row::Back => self.back(),
            Row::Bind(what) => self.listening = Some(what),
            Row::LookSpeed => self.settings.look_speed = turn(self.settings.look_speed, by, 0.1, 0.3, 2.5),
            Row::Upside => self.settings.upside = !self.settings.upside,
            // (Pressed, it goes on to the next.)
            Row::Wear(part) => self.settings.outfit = self.settings.outfit.turned(part, if by < 0 { -1 } else { 1 }),
            Row::Surprise => self.settings.outfit = Outfit::rolled(oz_net::random_u64() as u32),
            Row::Defaults => (self.settings.binds, self.settings.look_speed, self.settings.upside) = (ActionMap::default(), 1.0, false),
            Row::HostOnline | Row::HostLocal => {
                // Friends come to the house there is, or to a new one.
                self.leave_stage();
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
            Row::Paste => self.join_pasted(oz_engine::clipboard::paste()),
            Row::Join | Row::Called => {
                self.text = if row == Row::Called { self.name() } else { String::new() };
                self.typing = Some(row);
            }
            // Lists and sliders were seen to above; the rest is only there to be read.
            _ => {}
        }
        if row.turns() || matches!(row, Row::Defaults | Row::Surprise) {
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
            Row::Monitor => {
                let says = |(i, s): (usize, &Screen)| format!("{}: {} X {}{}", i + 1, s.size.0, s.size.1, if s.main { " (MAIN)" } else { "" });
                let all = ["AUTOMATIC".to_string()].into_iter().chain(self.screens.iter().take(MOST_PICKS - 1).enumerate().map(says)).collect();
                (all, self.screens.iter().take(MOST_PICKS - 1).position(|s| s.id == p.monitor).map_or(0, |i| i + 1))
            }
            Row::Fullscreen => (vec!["FULL SCREEN".into(), "WINDOW".into()], !self.full as usize),
            Row::Vsync => on(self.shared.vsync),
            Row::Smooth => on(p.smooth),
            Row::Shadows => (Shadows::ALL.map(|s| s.name().into()).into(), p.shadows as usize),
            Row::Corners => (Occlusion::ALL.map(|o| o.name().into()).into(), p.corners as usize),
            Row::Edges => on(p.edges),
            Row::Glow => on(p.glow),
            Row::Brightness => steps(&BRIGHTNESS, p.brightness, &|x| if x == 0.0 { "NORMAL".into() } else { format!("{x:+.1}") }),
            Row::IntroFirst => on(self.settings.intro),
            Row::Toasts => (Shown::ALL.map(|s| s.name().into()).into(), self.settings.notices as usize),
            Row::Bell => (Tips::ALL.map(|t| t.name().into()).into(), self.settings.bell as usize),
            Row::Tips => (Tips::ALL.map(|t| t.name().into()).into(), self.settings.tips as usize),
            Row::ItemName => (Tips::ALL.map(|t| t.name().into()).into(), self.settings.item_name as usize),
            Row::KeysListed => on(self.settings.keys_listed),
            Row::Games => on(self.settings.games),
            Row::Clock => (Clock::ALL.map(|c| c.name().into()).into(), self.settings.clock as usize),
            Row::Units => (Units::ALL.map(|u| u.title().into()).into(), self.settings.units as usize),
            Row::Song => {
                let all: Vec<String> = ["ALL IN TURN".into()].into_iter().chain(self.songs.iter().take(MOST_PICKS - 1).cloned()).collect();
                let now = all.iter().skip(1).position(|s| *s == self.settings.song).map_or(0, |i| i + 1);
                (all, now)
            }
            Row::Speaker => {
                let devices = self.devices();
                let now = devices.iter().position(|d| *d == self.shared.speaker).unwrap_or(0);
                (devices.iter().map(|d| if d.is_empty() { "SYSTEM DEFAULT".into() } else { shown(d) }).collect(), now)
            }
            _ => return None,
        })
    }

    /// The devices for sound that can be chosen, the system's own first, as an empty name. The one that was
    /// chosen is among them even while it is unplugged.
    fn devices(&self) -> Vec<String> {
        let chosen = Some(&self.shared.speaker).filter(|s| !s.is_empty());
        let others = self.speakers.iter().filter(|s| Some(*s) != chosen);
        std::iter::once(String::new()).chain(chosen.into_iter().chain(others).take(MOST_PICKS - 1).cloned()).collect()
    }

    /// Takes something from the list that is open, and closes it.
    pub fn pick(&mut self, i: usize) {
        let Some((row, _)) = self.drop.take() else { return };
        let p = &mut self.settings.picture;
        let on = i == 0;
        match row {
            // (The monitor's own, whichever monitor it is next time.)
            Row::Resolution => p.size = self.sizes.get(i).copied().filter(|_| i > 0),
            Row::Monitor => {
                p.monitor = if on { String::new() } else { self.screens.get(i - 1).map(|s| s.id.clone()).unwrap_or_default() };
                // (The sizes are those of another one now.)
                p.size = None;
            }
            Row::Fullscreen => self.full = on,
            Row::Vsync => self.shared.vsync = on,
            Row::Smooth => p.smooth = on,
            Row::Shadows => p.shadows = Shadows::ALL.get(i).copied().unwrap_or(p.shadows),
            Row::Corners => p.corners = Occlusion::ALL.get(i).copied().unwrap_or(p.corners),
            Row::Edges => p.edges = on,
            Row::Glow => p.glow = on,
            Row::Brightness => p.brightness = BRIGHTNESS.get(i).copied().unwrap_or(p.brightness),
            Row::IntroFirst => self.settings.intro = on,
            Row::Toasts => self.settings.notices = Shown::ALL.get(i).copied().unwrap_or(self.settings.notices),
            Row::Bell => self.settings.bell = Tips::ALL.get(i).copied().unwrap_or(self.settings.bell),
            Row::Tips => self.settings.tips = Tips::ALL.get(i).copied().unwrap_or(self.settings.tips),
            Row::ItemName => self.settings.item_name = Tips::ALL.get(i).copied().unwrap_or(self.settings.item_name),
            Row::KeysListed => self.settings.keys_listed = on,
            Row::Games => self.settings.games = on,
            Row::Clock => self.settings.clock = Clock::ALL.get(i).copied().unwrap_or(self.settings.clock),
            Row::Units => self.settings.units = Units::ALL.get(i).copied().unwrap_or(self.settings.units),
            Row::Speaker => self.shared.speaker = self.devices().get(i).cloned().unwrap_or_default(),
            Row::Song => self.settings.song = if on { String::new() } else { self.songs.get(i - 1).cloned().unwrap_or_default() },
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
        let Some([least, most, ..]) = row.span() else { return 0.0 };
        let now = match row {
            Row::Master => self.shared.volume,
            Row::Effects => self.settings.effects,
            Row::Nature => self.settings.nature,
            Row::Music => self.settings.music,
            Row::View => self.settings.picture.view,
            Row::UiSize => self.settings.ui_size,
            _ => least,
        };
        ((now - least) / (most - least)).clamp(0.0, 1.0)
    }

    pub fn slide(&mut self, row: Row, to: f32) {
        let Some([least, most, fine, _]) = row.span() else { return };
        // (Counted in whole steps, so that they come out round.)
        let steps = (1.0 / fine).round().max(1.0);
        let to = if fine < 1.0 { ((least + to * (most - least)) * steps).round() / steps } else { (least + to * (most - least)).round() }.clamp(least, most);
        let now = match row {
            Row::Master => &mut self.shared.volume,
            Row::Effects => &mut self.settings.effects,
            Row::Nature => &mut self.settings.nature,
            Row::Music => &mut self.settings.music,
            Row::View => &mut self.settings.picture.view,
            Row::UiSize => &mut self.settings.ui_size,
            _ => return,
        };
        if *now != to {
            (*now, self.slid) = (to, true);
        }
    }

    /// Done typing.
    pub fn typed(&mut self, home: &Home) {
        match self.typing.take() {
            Some(Row::File(slot)) => {
                let name = std::mem::take(&mut self.text);
                self.said = if self.rename(slot, &name, home) { format!("IT IS CALLED {} NOW", self.file_name(slot)) } else { "IT COULD NOT BE SAVED. IS THE DISK FULL?".into() };
            }
            Some(Row::NewFile) => {
                let (Some(slot), Page::Files(why), name) = (self.free_slot(), self.page, files::tidy(&self.text, files::MOST_LETTERS)) else { return };
                if why == Why::Save {
                    // (The file it was in until now keeps its own name.)
                    self.own_mut().name = name;
                    self.take_file(slot, why, home);
                } else {
                    self.take_file(slot, why, home);
                    self.rename(slot, &name, home);
                }
            }
            Some(Row::Called) => {
                self.shared.name = name_of(&self.text);
                self.keep_settings();
            }
            Some(Row::Join) if !self.text.trim().is_empty() => self.coop.ask = Some(Ask::Join(self.text.trim().into())),
            _ => {}
        }
    }

    /// Joins with what was copied, if that is anything.
    fn join_pasted(&mut self, copied: Option<String>) {
        let mut code = plain(&copied.unwrap_or_default());
        code.truncate(INVITATION);
        if code.trim().is_empty() {
            self.coop.says = "NOTHING IS COPIED. COPY THE CODE YOUR FRIEND SENT YOU, THEN PRESS THIS AGAIN".into();
        } else {
            self.coop.ask = Some(Ask::Join(code.trim().into()));
        }
    }

    /// How much can be typed: a code is short, but a pasted invitation is not.
    pub fn room_for_text(&self) -> usize {
        match self.typing {
            Some(Row::Called) => NAME,
            Some(Row::File(_) | Row::NewFile) => files::MOST_LETTERS,
            _ => INVITATION,
        }
    }
}

#[cfg(test)]
mod tests;
