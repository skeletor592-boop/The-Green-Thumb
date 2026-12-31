//! Maps and rule sets kept on this machine: one small text file each, in `forge/` and
//! `variants/` inside the game's config folder, so they can be backed up or sent to a friend.

use bevy::prelude::*;
use oz_core::forge::{ForgeMap, file, starters::starters};
use oz_sim::share::Creation;
use std::{fs, io, path::PathBuf};

/// Where the map being built goes by itself, so a crash or a hasty exit loses nothing.
const LAST: &str = "_last";
/// More files than this are not listed.
const MOST: usize = 200;

/// Everything there is to choose from.
#[derive(Resource, Default)]
pub struct Library {
    pub maps: Vec<Saved>,
    /// Custom games: the rules, and the forged map they were saved with, if any.
    pub games: Vec<Creation>,
}

/// A map that can be opened.
#[derive(Clone, Debug, PartialEq)]
pub struct Saved {
    pub map: ForgeMap,
    pub from: Source,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// Kept by itself when the last session ended.
    LastTime,
    Mine,
    /// Comes with the game.
    Starter,
}

fn folder(name: &str) -> Option<PathBuf> {
    Some(crate::settings::config_dir()?.join(name))
}

/// A file name for a title: small letters and digits only, so no name leads anywhere else.
fn file_name(title: &str) -> String {
    title.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect()
}

/// Writes next to the old file first, so a full disk never costs the last good copy.
fn write(folder_name: &str, title: &str, ending: &str, text: &str) -> io::Result<()> {
    let dir = folder(folder_name).ok_or_else(|| io::Error::other("no settings folder"))?;
    fs::create_dir_all(&dir)?;
    let part = dir.join(format!("{title}.part"));
    fs::write(&part, text)?;
    fs::rename(part, dir.join(format!("{title}.{ending}")))
}

/// Every file of a kind, newest first.
fn read(folder_name: &str, ending: &str) -> Vec<(String, String)> {
    let Some(entries) = folder(folder_name).and_then(|dir| fs::read_dir(dir).ok()) else { return Vec::new() };
    let mut files: Vec<_> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == ending))
        .map(|p| (fs::metadata(&p).and_then(|m| m.modified()).ok(), p))
        .collect();
    files.sort_by(|a, b| b.cmp(a));
    files.into_iter().take(MOST).filter_map(|(_, p)| Some((p.file_stem()?.to_str()?.to_string(), fs::read_to_string(&p).ok()?))).collect()
}

impl Library {
    pub fn read() -> Self {
        let mut library = Self::default();
        library.refresh();
        library
    }

    /// Reads the folders again.
    pub fn refresh(&mut self) {
        self.maps.clear();
        for (name, text) in read("forge", "map") {
            let Some(map) = file::read(&text) else { continue };
            if name == LAST {
                self.maps.insert(0, Saved { map, from: Source::LastTime });
            } else {
                self.maps.push(Saved { map, from: Source::Mine });
            }
        }
        self.maps.extend(starters().into_iter().map(|map| Saved { map, from: Source::Starter }));
        self.games = read("variants", "rules").into_iter().filter(|(name, _)| name != LAST).filter_map(|(_, text)| Creation::from_text(&text)).filter(|c| c.game.is_some()).collect();
    }

    /// Is there a saved map of this name (saving would replace it)?
    pub fn has_map(&self, name: &str) -> bool {
        self.maps.iter().any(|s| s.from == Source::Mine && file_name(&s.map.name) == file_name(name))
    }

    pub fn save_map(&mut self, map: &ForgeMap) -> io::Result<()> {
        write("forge", &file_name(&map.name), "map", &file::write(map))?;
        self.refresh();
        Ok(())
    }

    pub fn delete_map(&mut self, name: &str) {
        if let Some(dir) = folder("forge") {
            let _ = fs::remove_file(dir.join(format!("{}.map", file_name(name))));
        }
        self.refresh();
    }

    pub fn save_game(&mut self, what: &Creation) -> io::Result<()> {
        let name = what.game.as_ref().map(|g| file_name(&g.name)).ok_or_else(|| io::Error::other("no game in it"))?;
        write("variants", &name, "rules", &what.to_text())?;
        self.refresh();
        Ok(())
    }

    fn has_game(&self, name: &str) -> bool {
        self.games.iter().filter_map(|c| c.game.as_ref()).any(|g| file_name(&g.name) == file_name(name))
    }

    /// Is exactly this saved already?
    pub fn has(&self, what: &Creation) -> bool {
        let text = what.to_text();
        if what.game.is_some() {
            self.games.iter().any(|c| c.to_text() == text)
        } else {
            self.maps.iter().any(|s| s.from == Source::Mine && file::write(&s.map) == text)
        }
    }

    /// Saves something a friend made, never over anything that is here: a taken name gets a
    /// number. A game's map goes to the maps too, to build on. Returns the name it has now.
    pub fn keep(&mut self, what: &Creation) -> io::Result<String> {
        let mut what = what.clone();
        if let Some(map) = &mut what.map
            && !self.maps.iter().any(|s| s.from != Source::LastTime && file::write(&s.map) == file::write(map))
        {
            map.name = free_name(&map.name, |name| self.has_map(name));
            write("forge", &file_name(&map.name), "map", &file::write(map))?;
        }
        if let Some(game) = &mut what.game {
            game.name = free_name(&game.name, |name| self.has_game(name));
            self.save_game(&what)?;
        } else {
            self.refresh();
        }
        Ok(what.title())
    }

    pub fn delete_game(&mut self, name: &str) {
        if let Some(dir) = folder("variants") {
            let _ = fs::remove_file(dir.join(format!("{}.rules", file_name(name))));
        }
        self.refresh();
    }
}

/// Keeps the map being built, whatever happens next.
pub fn keep_last(map: &ForgeMap) {
    if !map.objects.is_empty()
        && let Err(error) = write("forge", LAST, "map", &file::write(map))
    {
        warn!("could not keep the map: {error}");
    }
}

/// The game last played, and its map, for the next custom game from the main menu.
pub fn keep_game(what: &Creation) {
    if let Err(error) = write("variants", LAST, "rules", &what.to_text()) {
        warn!("could not keep the rules: {error}");
    }
}

pub fn last_game() -> Option<Creation> {
    let text = fs::read_to_string(folder("variants")?.join(format!("{LAST}.rules"))).ok()?;
    Creation::from_text(&text)
}

/// `name`, or with a number after it, whatever is not taken yet.
fn free_name(name: &str, taken: impl Fn(&str) -> bool) -> String {
    let mut out = name.to_string();
    let mut number = 2;
    while taken(&out) && number < 1000 {
        let ending = format!(" {number}");
        let room = oz_core::forge::NAME_MAX - ending.len();
        out = name.chars().take(room).collect::<String>().trim_end().to_string() + &ending;
        number += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_kept_takes_the_place_of_another() {
        let taken = ["ICE FORT", "ICE FORT 2", "A NAME AS LONG AS IT"];
        let free = |name: &str| free_name(name, |n| taken.contains(&n));
        assert_eq!(free("MINE"), "MINE");
        assert_eq!(free("ICE FORT"), "ICE FORT 3");
        let long = free("A NAME AS LONG AS IT");
        assert!(long.ends_with(" 2") && long.len() <= oz_core::forge::NAME_MAX, "{long}");
    }

    #[test]
    fn no_title_leaves_the_folder() {
        assert_eq!(file_name("MY MAP #2"), "my-map--2");
        assert_eq!(file_name("../../ETC"), "------etc");
        // (`_last` cannot be made from a title, so no saved map is mistaken for it.)
        assert_ne!(file_name("_LAST"), LAST);
    }
}
