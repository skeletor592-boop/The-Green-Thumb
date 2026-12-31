//! What a player sets once for every game: their name, how loud it is, and the window.
//!
//! Each game still shows these in its own settings. It lays them over its own file when it
//! loads, and puts them back when it saves.

use bevy::log::warn;
use std::{fs, path::PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub struct Shared {
    /// Empty until the player chose one.
    pub name: String,
    /// 0 to 1, over everything.
    pub volume: f32,
    pub fullscreen: bool,
    pub vsync: bool,
    /// The device that is heard, by its name; empty for the system's own.
    pub speaker: String,
}

impl Default for Shared {
    fn default() -> Self {
        Self { name: String::new(), volume: 0.8, fullscreen: false, vsync: true, speaker: String::new() }
    }
}

/// Opnix Zone's folder in the user's config directory.
pub fn config_dir() -> Option<PathBuf> {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .or_else(|| std::env::var_os("APPDATA").map(PathBuf::from))
        .map(|dir| dir.join("opnix-zone"))
}

impl Shared {
    /// Before there was a shared file, each game kept its own: the first one found counts.
    pub fn load() -> Self {
        Self::kept().unwrap_or_default()
    }

    /// The same, or nothing where nothing was ever set.
    pub fn kept() -> Option<Self> {
        let dir = config_dir()?;
        ["shared.txt", "settings.txt", "slipstone/settings.txt"].iter().find_map(|file| fs::read_to_string(dir.join(file)).ok()).map(|text| Self::parse(&text))
    }

    /// Anything missing or odd in the file keeps its default.
    fn parse(text: &str) -> Self {
        let mut s = Self::default();
        for (key, value) in text.lines().filter_map(|line| line.split_once('=')) {
            match key {
                "name" | "callsign" if !matches!(value, "OPERATOR" | "PLAYER") => s.name = value.chars().filter(|c| c.is_ascii_graphic() || *c == ' ').take(16).collect(),
                "volume" => s.volume = value.parse().ok().filter(|v: &f32| v.is_finite()).unwrap_or(s.volume).clamp(0.0, 1.0),
                "fullscreen" => s.fullscreen = matches!(value, "true" | "1"),
                "vsync" => s.vsync = matches!(value, "true" | "1"),
                "speaker" => s.speaker = value.trim().into(),
                _ => {}
            }
        }
        s
    }

    fn text(&self) -> String {
        format!("name={}\nvolume={}\nfullscreen={}\nvsync={}\nspeaker={}\n", self.name, self.volume, self.fullscreen, self.vsync, self.speaker.replace(['\n', '\r'], " "))
    }

    pub fn save(&self) {
        let Some(path) = config_dir().map(|dir| dir.join("shared.txt")) else { return };
        // Written beside it and moved into place, so a crash never leaves half a file.
        let part = path.with_extension("part");
        let done = path.parent().is_none_or(|dir| fs::create_dir_all(dir).is_ok()) && fs::write(&part, self.text()).is_ok() && fs::rename(&part, &path).is_ok();
        if !done {
            warn!("could not save {}", path.display());
        }
    }

    /// A game's own field for the name may be shorter (`most`) and starts out as `own`.
    pub fn name_or(&self, own: &str, most: usize) -> String {
        if self.name.trim().is_empty() { own.into() } else { self.name.chars().take(most).collect() }
    }

    /// Takes a name back from such a field. One that was only cut short stays as long as it was.
    pub fn rename(&mut self, name: &str, own: &str, most: usize) {
        if self.name_or(own, most) != name {
            self.name = name.into();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn they_survive_their_file_and_bad_ones_do_no_harm() {
        let s = Shared { name: "ROLLER".into(), volume: 0.3, fullscreen: true, vsync: false, speaker: "Speakers (USB = loud)".into() };
        assert_eq!(Shared::parse(&s.text()), s);
        assert_eq!(Shared::parse("volume=NaN\nnonsense"), Shared::default());
        assert_eq!(Shared::parse("volume=99").volume, 1.0);
    }

    #[test]
    fn a_players_old_settings_carry_over() {
        let shooter = Shared::parse("sensitivity=1\nfullscreen=true\nvsync=false\nvolume=0.5\ncallsign=RUSTY\n");
        assert_eq!(shooter, Shared { name: "RUSTY".into(), volume: 0.5, fullscreen: true, vsync: false, speaker: String::new() });
        assert_eq!(Shared::parse("version=3\nname=ROLLER\nfullscreen=1\nvsync=0").name, "ROLLER");
        assert_eq!(Shared::parse("callsign=OPERATOR").name, "", "never chosen");
    }

    #[test]
    fn a_short_field_does_not_cut_a_long_name() {
        let mut s = Shared { name: "SIXTEEN LETTERS!".into(), ..Default::default() };
        let short = s.name_or("PLAYER", 12);
        s.rename(&short, "PLAYER", 12);
        assert_eq!(s.name, "SIXTEEN LETTERS!");
        s.rename("NEW", "PLAYER", 12);
        assert_eq!(s.name, "NEW");
        let mut fresh = Shared::default();
        fresh.rename("PLAYER", "PLAYER", 12);
        assert_eq!(fresh.name, "", "a default is not a choice");
    }
}
