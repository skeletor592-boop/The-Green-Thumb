//! What is kept between sessions: settings, and how far a player has got. Plain text files, each
//! replaced whole so a crash never leaves half of one.

use crate::{controls::Do, game::game, options};
use bevy::prelude::*;
use oz_input::actions::ActionMap;
use std::{
    collections::{BTreeMap, HashMap},
    fs,
    path::PathBuf,
};
use std::sync::atomic::{AtomicBool, Ordering};

/// Nothing is written before a game really runs: tests leave no files.
pub static KEEPING: AtomicBool = AtomicBool::new(false);

/// `OPNIX_HOME` moves everything (tests, screenshots, a USB stick).
pub fn home() -> Option<PathBuf> {
    if let Some(home) = std::env::var_os("OPNIX_HOME") {
        return Some(PathBuf::from(home).join(game().id));
    }
    oz_shell::shared::config_dir().map(|dir| dir.join(game().id))
}

/// Name, volume and window are the same in every game, but not in a folder set apart for a test.
fn shares() -> bool {
    KEEPING.load(Ordering::Relaxed) && std::env::var_os("OPNIX_HOME").is_none()
}

fn write(name: &str, text: &str) {
    if !KEEPING.load(Ordering::Relaxed) {
        return;
    }
    let Some(dir) = home() else { return };
    let (part, done) = (dir.join(format!("{name}.part")), dir.join(name));
    if fs::create_dir_all(&dir).and_then(|_| fs::write(&part, text)).and_then(|_| fs::rename(&part, &done)).is_err() {
        warn!("could not save {}", done.display());
    }
}

fn read(name: &str) -> String {
    home().and_then(|dir| fs::read_to_string(dir.join(name)).ok()).unwrap_or_default()
}

#[derive(Resource, Clone, PartialEq)]
pub struct Settings {
    values: HashMap<&'static str, f32>,
    pub name: String,
    pub color: u8,
    /// The code of the room opened here, kept so friends can use it again, and the last joined.
    pub room_code: String,
    pub last_room: String,
    /// Who this is to a host, so a broken line finds its seat again.
    pub token: u64,
    pub controls: ActionMap<Do>,
}

impl Settings {
    pub fn fresh() -> Self {
        Self {
            values: options::all().map(|o| (o.id, o.usual)).collect(),
            name: String::new(),
            color: 0,
            room_code: String::new(),
            last_room: String::new(),
            token: oz_net::random_u64(),
            controls: default(),
        }
    }

    pub fn get(&self, id: &str) -> f32 {
        debug_assert!(self.values.contains_key(id), "no setting {id}");
        self.values.get(id).copied().unwrap_or(0.0)
    }
    pub fn on(&self, id: &str) -> bool {
        self.get(id) > 0.5
    }
    pub fn pick(&self, id: &str) -> usize {
        self.get(id) as usize
    }
    pub fn set(&mut self, id: &'static str, v: f32) {
        self.values.insert(id, v);
    }
    /// A whole tab back to how it came.
    pub fn reset(&mut self, tab: usize) {
        for o in options::all().filter(|o| o.tab == tab) {
            self.set(o.id, o.usual);
        }
    }

    pub fn shown_name(&self) -> String {
        if self.name.is_empty() { "PLAYER".into() } else { self.name.clone() }
    }

    pub fn write(&self) -> String {
        let mut lines: Vec<String> = self.values.iter().map(|(k, v)| format!("{k}={v}")).collect();
        lines.sort();
        lines.extend([format!("name={}", self.name), format!("suit={}", self.color), format!("room_code={}", self.room_code), format!("last_room={}", self.last_room), format!("token={}", self.token)]);
        lines.join("\n") + "\n" + &self.controls.save_lines()
    }

    pub fn read(text: &str) -> Self {
        let mut s = Self::fresh();
        for (key, value) in text.lines().filter_map(|l| l.split_once('=')) {
            match key {
                "name" => s.name = clean_name(value),
                "suit" => s.color = value.parse().unwrap_or(0),
                "room_code" => s.room_code = value.into(),
                "last_room" => s.last_room = value.into(),
                "token" => s.token = value.parse().unwrap_or(s.token),
                _ => match options::find(key) {
                    Some(o) => s.set(o.id, value.parse().map_or(o.usual, |v| o.fit(v))),
                    None => s.controls.load_line(key, value),
                },
            }
        }
        s
    }

    pub fn load() -> Self {
        let mut s = Self::read(&read("settings.txt"));
        if shares() {
            let shared = oz_shell::Shared::load();
            s.name = clean_name(&shared.name);
            s.set("volume", shared.volume);
            s.set("fullscreen", shared.fullscreen as u8 as f32);
            s.set("vsync", shared.vsync as u8 as f32);
        }
        s
    }
    pub fn save(&self) {
        if shares() {
            let mut shared = oz_shell::Shared::load();
            if clean_name(&shared.name) != self.name {
                shared.name = self.name.clone();
            }
            (shared.volume, shared.fullscreen, shared.vsync) = (self.get("volume"), self.on("fullscreen"), self.on("vsync"));
            shared.save();
        }
        write("settings.txt", &self.write());
    }
}

pub fn clean_name(name: &str) -> String {
    name.chars().filter(|c| c.is_ascii_graphic() || *c == ' ').take(12).collect::<String>().trim().to_ascii_uppercase()
}

/// Numbers a game keeps: best times, what is open, what was met.
#[derive(Resource, Default, Clone, Debug)]
pub struct Profile(BTreeMap<String, i64>);

impl Profile {
    pub fn get(&self, key: &str) -> i64 {
        self.0.get(key).copied().unwrap_or(0)
    }
    pub fn has(&self, key: &str) -> bool {
        self.0.contains_key(key)
    }
    pub fn set(&mut self, key: &str, v: i64) {
        self.0.insert(key.into(), v);
    }
    /// Keeps the higher one; true if this is news.
    pub fn most(&mut self, key: &str, v: i64) -> bool {
        let news = !self.has(key) || self.get(key) < v;
        if news {
            self.set(key, v);
        }
        news
    }
    /// Keeps the lower one; true if this is news.
    pub fn least(&mut self, key: &str, v: i64) -> bool {
        let news = !self.has(key) || self.get(key) > v;
        if news {
            self.set(key, v);
        }
        news
    }
    pub fn load() -> Self {
        Self(read("profile.txt").lines().filter_map(|l| l.split_once('=')).filter_map(|(k, v)| Some((k.to_string(), v.parse().ok()?))).collect())
    }
    pub fn save(&self) {
        write("profile.txt", &self.0.iter().map(|(k, v)| format!("{k}={v}\n")).collect::<String>());
    }
}
