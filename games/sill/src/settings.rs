//! What the player has set: the picture, the sound, the keys. Kept in a file of the game's own.

use crate::{files::{self, MOST_SAVES}, keys::Do, notices::Shown, outfit::Outfit, units::{Clock, Units}};
use bevy::{prelude::{KeyCode, MouseButton}, window::Monitor};
use oz_input::{actions::{Action, ActionMap}, bind::Bind};

const SETTINGS: &str = "settings.txt";
/// Which keys were the usual ones when a file was written.
const CONTROLS: u32 = 3;

/// Degrees of view, from the lower edge of the picture to the upper: the least and the most.
pub const VIEW: [f32; 2] = [65.0, 110.0];
/// How large everything on the screen can be, against what it is drawn for.
pub const UI_SIZE: [f32; 2] = [0.7, 1.3];
/// Steps of brightness that can be picked.
pub const BRIGHTNESS: [f32; 7] = [1.5, 1.0, 0.5, 0.0, -0.5, -1.0, -1.5];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shadows {
    Low,
    Medium,
    High,
}

/// How dark it gets where things meet: in corners, under pots and furniture, between leaves (ambient occlusion).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Occlusion {
    Off,
    Low,
    High,
}

impl Occlusion {
    pub const ALL: [Occlusion; 3] = [Occlusion::Off, Occlusion::Low, Occlusion::High];

    pub fn name(self) -> &'static str {
        ["OFF", "LOW", "HIGH"][self as usize]
    }

    /// As it stands in the file. (It was only on or off once.)
    fn read(text: &str) -> Option<Self> {
        match text {
            "true" => Some(Occlusion::High),
            "false" => Some(Occlusion::Off),
            _ => Self::ALL.into_iter().find(|o| o.name() == text),
        }
    }
}

impl Shadows {
    pub const ALL: [Shadows; 3] = [Shadows::Low, Shadows::Medium, Shadows::High];

    pub fn name(self) -> &'static str {
        ["LOW", "MEDIUM", "HIGH"][self as usize]
    }

    /// Points along each side of the sun's shadow maps.
    pub fn size(self) -> usize {
        [1024, 2048, 4096][self as usize]
    }
}

/// When what stands over the ten boxes is there: what can be done here, and what is in the hand.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tips {
    /// It goes away once it was read.
    Fade,
    On,
    Off,
}

impl Tips {
    pub const ALL: [Tips; 3] = [Tips::Fade, Tips::On, Tips::Off];

    pub fn name(self) -> &'static str {
        ["FADE AWAY", "ON", "OFF"][self as usize]
    }
}

/// A monitor that is plugged in.
#[derive(Clone, PartialEq, Debug)]
pub struct Screen {
    /// What it is known by when the game is started again: its name, or where it stands if it has none.
    pub id: String,
    /// Pixels, across and down.
    pub size: (u32, u32),
    /// The one the system begins on.
    pub main: bool,
}

impl Screen {
    pub fn of(m: &Monitor, main: bool) -> Self {
        let at = m.physical_position;
        let id = m.name.as_ref().map(|n| n.trim().replace('\n', " ")).filter(|n| !n.is_empty()).unwrap_or_else(|| format!("at {} {}", at.x, at.y));
        Self { id, size: (m.physical_width, m.physical_height), main }
    }
}

/// How it should look.
#[derive(Clone, PartialEq, Debug)]
pub struct Look {
    /// The [`Screen::id`] of the monitor it is shown on. Empty: whichever the window is on.
    pub monitor: String,
    /// How many pixels, across and down. None: as many as the monitor has.
    pub size: Option<(u32, u32)>,
    /// Fewer pixels while the machine cannot keep up.
    pub smooth: bool,
    pub shadows: Shadows,
    /// Shade where things meet.
    pub corners: Occlusion,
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
    /// The code friends came in with last: it stays the same, so that they find the way back.
    pub room: String,
    pub picture: Look,
    /// The film plays whenever the game is started.
    pub intro: bool,
    /// How large everything on the screen is.
    pub ui_size: f32,
    pub effects: f32,
    pub nature: f32,
    pub music: f32,
    /// The piece that is always played; empty for all of them in turn.
    pub song: String,
    pub look_speed: f32,
    /// Up on the stick or the mouse looks down.
    pub upside: bool,
    /// Which notifications come up by themselves.
    pub notices: Shown,
    pub tips: Tips,
    /// The name of what is in the hand.
    pub item_name: Tips,
    /// The bell with the number of notifications.
    pub bell: Tips,
    /// The list of keys at the left side.
    pub keys_listed: bool,
    /// Trimming and remedies are small games, and not done at once.
    pub games: bool,
    pub units: Units,
    pub clock: Clock,
    /// What is put down lines up in rows.
    pub snap: bool,
    /// What the player looks like.
    pub outfit: Outfit,
    pub binds: ActionMap<Do>,
}

impl Default for Settings {
    fn default() -> Self {
        let picture = Look { monitor: String::new(), size: None, smooth: true, shadows: Shadows::Medium, corners: Occlusion::High, edges: true, glow: true, view: VIEW[0], brightness: 0.0 };
        Self { slot: 1, room: String::new(), picture, ui_size: 1.0, intro: true, effects: 1.0, nature: 1.0, music: 0.6, song: String::new(), look_speed: 1.0, upside: false, games: true, notices: Shown::All, tips: Tips::Fade, item_name: Tips::Fade, bell: Tips::On, keys_listed: true, units: Units::Metric, clock: Clock::Whole, snap: false, outfit: Outfit::default(), binds: ActionMap::default() }
    }
}

impl Settings {
    pub fn load() -> Self {
        let text = files::read(SETTINGS).unwrap_or_default();
        let mut s = Self::parse(&text);
        if !text.lines().any(|l| l.starts_with("outfit=")) {
            // Somebody of their own from the start, so that friends who never chose anything can be told apart.
            s.outfit = Outfit::rolled(oz_net::random_u64() as u32);
            s.save();
        }
        s
    }

    /// Anything missing or odd keeps its default.
    fn parse(text: &str) -> Self {
        let mut s = Self::default();
        let mut controls = 0;
        for (key, value) in text.lines().filter_map(|l| l.split_once('=')) {
            let number = |least: f32, most: f32, usual: f32| value.parse::<f32>().ok().filter(|x| x.is_finite()).map_or(usual, |x| x.clamp(least, most));
            let yes = value == "true";
            let p = &mut s.picture;
            match key {
                "size" => p.size = value.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))).filter(|(w, h)| *w >= 320 && *h >= 200),
                "monitor" => p.monitor = value.into(),
                "smooth" => p.smooth = yes,
                "shadows" => p.shadows = Shadows::ALL.into_iter().find(|x| x.name() == value).unwrap_or(p.shadows),
                "corners" => p.corners = Occlusion::read(value).unwrap_or(p.corners),
                "edges" => p.edges = yes,
                "glow" => p.glow = yes,
                "view" => p.view = number(VIEW[0], VIEW[1], p.view).round(),
                "brightness" => p.brightness = number(-1.5, 1.5, p.brightness),
                "ui_size" => s.ui_size = number(UI_SIZE[0], UI_SIZE[1], s.ui_size),
                "room" => s.room = value.into(),
                "slot" => s.slot = value.parse().ok().filter(|n| (1..=MOST_SAVES).contains(n)).unwrap_or(s.slot),
                "intro" => s.intro = yes,
                "effects" => s.effects = number(0.0, 1.0, s.effects),
                "nature" => s.nature = number(0.0, 1.0, s.nature),
                "music" => s.music = number(0.0, 1.0, s.music),
                "song" => s.song = files::tidy(value, 40),
                "look_speed" => s.look_speed = number(0.3, 2.5, s.look_speed),
                "upside" => s.upside = yes,
                "notices" => s.notices = Shown::ALL.into_iter().find(|x| x.name() == value).unwrap_or(s.notices),
                // (They were one setting once: a file without the second has the same for both.)
                "tips" => {
                    s.tips = Tips::ALL.into_iter().find(|x| x.name() == value).unwrap_or(s.tips);
                    s.item_name = s.tips;
                }
                "item_name" => s.item_name = Tips::ALL.into_iter().find(|x| x.name() == value).unwrap_or(s.item_name),
                "bell" => s.bell = Tips::ALL.into_iter().find(|x| x.name() == value).unwrap_or(s.bell),
                "keys_listed" => s.keys_listed = yes,
                "games" => s.games = yes,
                "clock" => s.clock = Clock::ALL.into_iter().find(|x| x.name() == value).unwrap_or(s.clock),
                "units" => s.units = Units::ALL.into_iter().find(|x| x.name() == value).unwrap_or(s.units),
                "snap" => s.snap = yes,
                "outfit" => s.outfit = Outfit::parse(value),
                "controls" => controls = value.parse().unwrap_or(0),
                _ => s.binds.load_line(key, value),
            }
        }
        // Jumping is newer than some of these files: it takes no key that somebody has put to another use.
        if !text.lines().any(|l| l.starts_with("key.jump=")) {
            let others = || Do::ALL.iter().filter(|d| **d != Do::Jump);
            let keys = Do::Jump.default_keys().map(|k| k.filter(|k| !others().any(|d| [0, 1].iter().any(|slot| s.binds.key(*d, *slot) == Some(*k)))));
            let pad_taken = others().any(|d| s.binds.pad(*d).is_some() && s.binds.pad(*d) == Do::Jump.default_pad());
            if keys != Do::Jump.default_keys() {
                s.binds.load_line("key.jump", "-none- -none-");
            }
            if pad_taken {
                s.binds.load_line("pad.jump", "none");
            }
        }
        // Before the bag and the ring, choosing was on two keys. Whoever left it so gets the right button too.
        let before = [KeyCode::KeyQ, KeyCode::Tab].map(|k| Some(Bind::Key(k)));
        if controls < 2 && [0, 1].map(|slot| s.binds.key(Do::Choose, slot)) == before {
            for (slot, key) in Do::Choose.default_keys().into_iter().flatten().enumerate() {
                s.binds.set_key(Do::Choose, slot, key);
            }
        }
        // Then Tab opened the encyclopedia, and now it opens the bag, for whoever had both as they were.
        let keys = |s: &Self, what| [0, 1].map(|slot| s.binds.key(what, slot));
        let were = [[Some(Bind::Key(KeyCode::KeyG)), Some(Bind::Key(KeyCode::Tab))], [Some(Bind::Mouse(MouseButton::Right)), Some(Bind::Key(KeyCode::KeyQ))]];
        if controls == 2 && [keys(&s, Do::Guide), keys(&s, Do::Choose)] == were {
            let usual = ActionMap::<Do>::default().save_lines();
            for (key, value) in usual.lines().filter_map(|l| l.split_once('=')).filter(|l| ["key.guide", "key.choose"].contains(&l.0)) {
                s.binds.load_line(key, value);
            }
        }
        s
    }

    fn text(&self) -> String {
        let p = &self.picture;
        format!(
            "slot={}\nroom={}\nui_size={}\nmonitor={}\nsize={}\nsmooth={}\nshadows={}\ncorners={}\nedges={}\nglow={}\nview={}\nbrightness={}\nintro={}\neffects={}\nnature={}\nmusic={}\nsong={}\nlook_speed={}\nupside={}\nnotices={}\ntips={}\nitem_name={}\nbell={}\nkeys_listed={}\ngames={}\nunits={}\nclock={}\nsnap={}\noutfit={}\ncontrols={CONTROLS}\n{}",
            self.slot, self.room, self.ui_size, p.monitor, p.size.map_or("monitor".into(), |(w, h)| format!("{w}x{h}")), p.smooth, p.shadows.name(), p.corners.name(), p.edges, p.glow, p.view, p.brightness, self.intro, self.effects, self.nature, self.music, self.song, self.look_speed, self.upside, self.notices.name(), self.tips.name(), self.item_name.name(), self.bell.name(), self.keys_listed, self.games, self.units.name(), self.clock.name(), self.snap, self.outfit.text(), self.binds.save_lines(),
        )
    }

    pub fn save(&self) {
        files::write(SETTINGS, &self.text());
    }
}

/// Sizes that pictures usually have.
const USUAL: [(u32, u32); 32] = [
    (7680, 4320), (5120, 2880), (3840, 2160), (3200, 1800), (2560, 1440), (2048, 1152), (1920, 1080), (1600, 900), (1366, 768), (1280, 720), (1024, 576),
    (3840, 2400), (2880, 1800), (2560, 1600), (1920, 1200), (1680, 1050), (1440, 900), (1280, 800),
    (5120, 2160), (3440, 1440), (2560, 1080), (1720, 720), (5120, 1440), (3840, 1080), (2560, 720),
    (2160, 1440), (1920, 1280), (1620, 1080), (1600, 1200), (1400, 1050), (1280, 960), (1024, 768),
];

/// Sizes of the picture that suit a monitor: the usual ones and those it can show itself, as far as they
/// have its shape, so that nothing is drawn out. (The house is drawn that large and then fills the
/// screen: the monitor need not know the size.) The largest is its own.
pub fn sizes_for(own: (u32, u32), modes: impl Iterator<Item = (u32, u32)>) -> Vec<(u32, u32)> {
    const LEAST: u32 = 540;
    const SAME_SHAPE: f32 = 0.02;
    /// With fewer than that to choose from, there are parts of its own size too.
    const FEW: usize = 5;
    const PARTS: [f32; 5] = [0.85, 0.75, 2.0 / 3.0, 0.6, 0.5];
    let shape = |s: (u32, u32)| s.0 as f32 / s.1.max(1) as f32;
    let suits = |m: &(u32, u32)| m.1 >= LEAST && m.0 <= own.0 && m.1 <= own.1 && (shape(*m) / shape(own) - 1.0).abs() < SAME_SHAPE;
    let mut all: Vec<_> = modes.chain(USUAL).filter(suits).chain([own]).collect();
    all.sort_by(|a, b| b.cmp(a));
    all.dedup();
    if all.len() < FEW {
        let part = |x: u32, by: f32| (x as f32 * by * 0.5).round() as u32 * 2;
        all.extend(PARTS.map(|by| (part(own.0, by), part(own.1, by))).iter().filter(|m| suits(m)));
        all.sort_by(|a, b| b.cmp(a));
        all.dedup();
    }
    all.truncate(crate::menu::MOST_PICKS);
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_survive_their_file() {
        let mut s = Settings { picture: Look { monitor: "HDMI-1".into(), size: Some((1920, 1080)), smooth: false, shadows: Shadows::High, corners: Occlusion::Low, edges: false, glow: false, view: 75.0, brightness: -0.5 }, ..Settings::default() };
        s.ui_size = 1.15;
        (s.tips, s.item_name, s.bell, s.keys_listed, s.units, s.clock) = (Tips::Off, Tips::On, Tips::Fade, false, Units::Us, Clock::Halves);
        (s.music, s.song) = (0.25, "FIRST LIGHT".into());
        (s.effects, s.nature, s.look_speed, s.upside, s.intro, s.snap, s.notices) = (0.3, 0.0, 1.7, true, false, true, Shown::Urgent);
        s.outfit = Outfit::rolled(5);
        s.binds.set_key(Do::Harvest, 0, Bind::Key(KeyCode::Equal));
        let back = Settings::parse(&s.text());
        assert_eq!((back.ui_size, back.music, back.song.as_str()), (1.15, 0.25, "FIRST LIGHT"));
        // What an older version could be set to is brought into what there is now.
        assert_eq!(["view=45", "view=200"].map(|t| Settings::parse(t).picture.view), VIEW);
        assert_eq!((back.picture, back.effects, back.nature, back.look_speed, back.upside), (s.picture, 0.3, 0.0, 1.7, true));
        assert_eq!((back.tips, back.item_name, back.bell, back.keys_listed, back.units, back.clock), (Tips::Off, Tips::On, Tips::Fade, false, Units::Us, Clock::Halves));
        assert!(back.binds == s.binds && !back.intro && back.snap && back.outfit == s.outfit && back.notices == Shown::Urgent);
        // Keys from before the right button make room for it, unless they had been changed.
        let choose = |text: &str| Settings::parse(text).binds.key(Do::Choose, 0);
        assert_eq!(choose("key.choose=Q TAB"), Some(Bind::Mouse(MouseButton::Right)));
        assert_eq!(choose("key.choose=G TAB"), Some(Bind::Key(KeyCode::KeyG)));
        assert_eq!(choose("controls=2\nkey.choose=Q TAB"), Some(Bind::Key(KeyCode::KeyQ)));
        // Tab goes from the encyclopedia to the bag, and nothing else changes places.
        let mut old = Settings::default();
        old.binds.load_line("key.guide", "G TAB");
        old.binds.load_line("key.choose", &format!("{} Q", Bind::Mouse(MouseButton::Right).name()));
        let old = old.text().replace(&format!("controls={CONTROLS}"), "controls=2");
        assert!(old.contains("key.guide=G TAB") && Settings::parse(&old).binds == ActionMap::default());
        let own = old.replace("key.guide=G TAB", "key.guide=J TAB");
        assert_eq!(Settings::parse(&own).binds.key(Do::Guide, 1), Some(Bind::Key(KeyCode::Tab)));
        assert_eq!(Settings::parse("view=NaN\nnonsense\nsize=9xpotato").picture, Settings::default().picture);
    }

    #[test]
    fn a_monitor_is_offered_what_it_can_show() {
        let modes = [(640, 480), (1280, 720), (1920, 1080), (1920, 1080), (1280, 1024), (2560, 1440), (3840, 2160), (1366, 768)];
        assert_eq!(sizes_for((2560, 1440), modes.into_iter()), [(2560, 1440), (2048, 1152), (1920, 1080), (1600, 900), (1366, 768), (1280, 720), (1024, 576)]);
        assert_eq!(sizes_for((3840, 2160), modes.into_iter())[0], (3840, 2160));
        assert_eq!(sizes_for((1024, 600), std::iter::empty()), [(1024, 600)], "with nothing smaller that would do, its own");
        // However odd the monitor, there is something to choose, and nothing is larger than it is.
        for own in [(1920, 1080), (2560, 1600), (3440, 1440), (1280, 800), (3000, 2000), (2256, 1504), (1080, 1920)] {
            let all = sizes_for(own, std::iter::empty());
            assert!(all.len() >= 3 && all[0] == own && all.iter().all(|s| s.0 <= own.0 && s.1 <= own.1), "{own:?}: {all:?}");
        }
    }

    /// Files from before one could jump: the keys they have given to something else stay with that.
    #[test]
    fn jumping_takes_nobodys_key() {
        let old = |change: &[(&str, &str)]| {
            let mut text: Vec<String> = Settings::default().text().lines().filter(|l| !l.contains(".jump=")).map(String::from).collect();
            for (key, value) in change {
                text.retain(|l| !l.starts_with(&format!("{key}=")));
                text.push(format!("{key}={value}"));
            }
            Settings::parse(&text.join("\n")).binds
        };
        let usual = old(&[]);
        assert_eq!((usual.key(Do::Jump, 0), usual.pad(Do::Jump)), (Some(Bind::Key(KeyCode::Space)), Do::Jump.default_pad()));
        let space = Bind::Key(KeyCode::Space).name();
        let own = old(&[("key.snap", &format!("{space} -none-")), ("pad.lamp", "l2")]);
        assert_eq!((own.key(Do::Jump, 0), own.key(Do::Snap, 0)), (None, Some(Bind::Key(KeyCode::Space))));
        assert!(own.pad(Do::Lamp).is_some() && own.pad(Do::Jump).is_none());
    }
}
