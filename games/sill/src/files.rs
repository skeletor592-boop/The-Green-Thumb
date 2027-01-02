//! What is kept on disk: the save files, and notes on how the last run went.

use crate::{game::Home, play::{Mode, Play}};
use bevy::prelude::*;
use oz_shell::shared::config_dir;
use std::{fs, io::Write, path::{Path, PathBuf}, sync::Mutex, thread::JoinHandle};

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
pub fn saves() -> Vec<Save> {
    // (One that is there but is no text is still there, and is not to be written over unasked.)
    let there = |slot: usize| folder().is_some_and(|dir| dir.join(file_of(slot)).exists());
    (1..=MOST_SAVES).filter(|slot| there(*slot)).map(|slot| match read(&file_of(slot)).and_then(|text| Play::glance(&text)) {
        Some((name, counts, mode)) => Save { slot, name, holds: Some(counts), mode },
        None => Save { slot, name: String::new(), holds: None, mode: Mode::Free },
    }).collect()
}

pub fn load(slot: usize, home: &Home) -> Option<Play> {
    Play::load(&read(&file_of(slot))?, &home.house, &home.light)
}

pub fn read(file: &str) -> Option<String> {
    finish();
    fs::read_to_string(folder()?.join(file)).ok()
}

/// Removes a file of ours. False if that could not be.
pub fn remove(file: &str) -> bool {
    finish();
    folder().is_some_and(|dir| std::fs::remove_file(dir.join(file)).is_ok())
}

/// What is being written beside the game.
static WRITES: Mutex<Option<JoinHandle<()>>> = Mutex::new(None);

/// Waits for that, so that nothing is read, written or removed out of turn.
fn finish() {
    let writes = WRITES.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take();
    if let Some(writes) = writes {
        let _ = writes.join();
    }
}

/// False if it could not be written.
pub fn write(file: &str, text: &str) -> bool {
    finish();
    folder().is_some_and(|dir| put(&dir, file, text))
}

/// The same on a thread of its own, for a disk may take longer than a frame. Whoever reads the file waits for it.
pub fn write_beside(file: String, text: String) {
    finish();
    let Some(dir) = folder() else { return };
    *WRITES.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(std::thread::spawn(move || {
        put(&dir, &file, &text);
    }));
}

/// Written beside the old one and moved into its place once it is on the disk, so that neither a crash nor a power cut
/// leaves half a file.
fn put(dir: &Path, file: &str, text: &str) -> bool {
    let (path, part) = (dir.join(file), dir.join(format!("{file}.part")));
    let written = || {
        fs::create_dir_all(dir)?;
        let mut to = fs::File::create(&part)?;
        to.write_all(text.as_bytes())?;
        to.sync_all()?;
        drop(to);
        fs::rename(&part, &path)
    };
    written().inspect_err(|why| warn!("could not save {}: {why}", path.display())).is_ok()
}

/// From now on, what goes wrong is written down where it can be found: a game with no console of
/// its own would just be gone. `run` is the whole game.
pub fn with_notes(run: fn()) {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::home;

    /// The last word counts, whoever wrote it, and whoever reads hears it.
    #[test]
    fn what_is_written_beside_the_game_is_there_when_it_is_read() {
        for n in 0..20 {
            write_beside("t.txt".into(), format!("beside {n}"));
            assert_eq!(read("t.txt"), Some(format!("beside {n}")));
            write_beside("t.txt".into(), "older".into());
            assert!(write("t.txt", "newer"));
            assert_eq!(read("t.txt").as_deref(), Some("newer"));
        }
        write_beside("t.txt".into(), "gone".into());
        assert!(remove("t.txt") && read("t.txt").is_none());
    }

    /// The list says of a save what there is when it is opened.
    #[test]
    fn a_glance_tells_what_is_in_a_save() {
        let home = home();
        for mode in Mode::ALL {
            let mut p = Play::garden_house(&home.house, &home.light).in_mode(mode);
            (p.name, p.time) = ("MY HOUSE".into(), 12.6);
            p.pots[0].plant.as_mut().expect("a plant").dead = true;
            let text = p.save();
            let q = Play::load(&text, &home.house, &home.light).expect("a house");
            let living = q.pots.iter().filter(|p| p.plant.as_ref().is_some_and(|x| !x.dead)).count();
            assert_eq!(Play::glance(&text), Some((q.name, (q.time as u32, living), q.mode)));
        }
        assert_eq!(Play::glance("no house"), None);
        assert_eq!(Play::glance("version=99\ntime=3"), None);
    }
}
