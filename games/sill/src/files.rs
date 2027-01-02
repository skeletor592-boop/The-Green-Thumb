//! What is kept on disk: the save files, and notes on how the last run went.

use crate::{game::Home, play::{Mode, Play}};
use bevy::prelude::*;
use oz_shell::shared::config_dir;
use std::{fs, path::PathBuf};

pub fn folder() -> Option<PathBuf> {
    if cfg!(test) {
        // Tests leave the player's own files alone, and one another's.
        return Some(std::env::temp_dir().join(format!("sill-test-{}-{:?}", std::process::id(), std::thread::current().id())));
    }
    config_dir().map(|dir| dir.join("sill"))
}

/// A save file: its number, and the day and how many plants live there. Nothing, if it cannot be read.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Save {
    pub slot: usize,
    /// What the player calls it; empty if they never said.
    pub name: String,
    pub holds: Option<(u32, usize)>,
    pub mode: Mode,
}

/// As many as there can be.
pub const MOST_SAVES: usize = 10;
/// Letters in the name of one.
pub const MOST_LETTERS: usize = 16;

/// What was typed or read, as a name: short, and nothing that a line of a save cannot hold.
pub fn tidy(name: &str, most: usize) -> String {
    let name: String = name.trim().chars().filter(|c| c.is_ascii_graphic() || *c == ' ').take(most).collect();
    name.trim_end().to_ascii_uppercase()
}

/// The first is called as it was when there was only one.
pub fn file_of(slot: usize) -> String {
    if slot == 1 { "house.txt".into() } else { format!("house-{slot}.txt") }
}

/// The save files there are.
pub fn saves(home: &Home) -> Vec<Save> {
    let holds = |text: &str| {
        let play = Play::load(text, &home.house, &home.light)?;
        let counts = (play.time as u32, play.pots.iter().filter(|p| p.plant.as_ref().is_some_and(|x| !x.dead)).count());
        Some((play.name, counts, play.mode))
    };
    // (One that is there but is no text is still there, and is not to be written over unasked.)
    let there = |slot: usize| folder().is_some_and(|dir| dir.join(file_of(slot)).exists());
    (1..=MOST_SAVES).filter(|slot| there(*slot)).map(|slot| match read(&file_of(slot)).and_then(|text| holds(&text)) {
        Some((name, counts, mode)) => Save { slot, name, holds: Some(counts), mode },
        None => Save { slot, name: String::new(), holds: None, mode: Mode::Free },
    }).collect()
}

pub fn load(slot: usize, home: &Home) -> Option<Play> {
    Play::load(&read(&file_of(slot))?, &home.house, &home.light)
}

pub fn read(file: &str) -> Option<String> {
    fs::read_to_string(folder()?.join(file)).ok()
}

/// Written beside it and moved into place, so a crash never leaves half a file.
/// Removes a file of ours. False if that could not be.
pub fn remove(file: &str) -> bool {
    folder().is_some_and(|dir| std::fs::remove_file(dir.join(file)).is_ok())
}

pub fn write(file: &str, text: &str) -> bool {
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
