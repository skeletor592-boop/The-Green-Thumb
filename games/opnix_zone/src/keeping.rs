//! The few things the shelf remembers.

use crate::games::GAMES;
use bevy::prelude::*;
use oz_shell::Shared;
use std::{fs, path::PathBuf};

#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct Settings {
    /// The same in every game.
    pub shared: Shared,
    /// The game played last, in front when the shelf opens.
    pub last: usize,
}

fn path() -> Option<PathBuf> {
    oz_shell::shared::config_dir().map(|dir| dir.join("launcher.txt"))
}

impl Settings {
    pub fn load() -> Self {
        let own = path().and_then(|p| fs::read_to_string(p).ok()).map_or_else(Self::default, |text| Self::parse(&text));
        Self { shared: Shared::load(), ..own }
    }

    /// Anything missing or odd in the file keeps its default.
    fn parse(text: &str) -> Self {
        let mut s = Self::default();
        for (key, value) in text.lines().filter_map(|line| line.split_once('=')) {
            if key == "last" {
                s.last = GAMES.iter().position(|g| g.id == value).unwrap_or(s.last);
            }
        }
        s
    }

    fn text(&self) -> String {
        format!("last={}\n", GAMES[self.last].id)
    }

    pub fn save(&self) {
        self.shared.save();
        let Some(path) = path() else { return };
        // Written beside it and moved into place, so a crash never leaves half a file.
        let part = path.with_extension("part");
        let done = path.parent().is_none_or(|dir| fs::create_dir_all(dir).is_ok()) && fs::write(&part, self.text()).is_ok() && fs::rename(&part, &path).is_ok();
        if !done {
            warn!("could not save {}", path.display());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_survive_their_file_and_bad_ones_do_no_harm() {
        let s = Settings { last: GAMES.len() - 1, ..default() };
        assert_eq!(Settings::parse(&s.text()), s);
        assert_eq!(Settings::parse("last=chess\nnonsense"), Settings::default());
    }
}
