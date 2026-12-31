//! What someone set, and the rooms they were in, kept in `opnix-zone/sluice/` in the user's
//! config folder. The name, the volume and the window belong to all of Opnix Zone.

use crate::engine::{disk, room::Setup, trust::Code};
use bevy::prelude::*;
use oz_shell::{Shared, shared::config_dir};
use std::{fs, path::PathBuf};

/// How the list of files is sorted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Order {
    #[default]
    Newest,
    Name,
    Largest,
    Kind,
}

impl Order {
    pub const ALL: [Order; 4] = [Order::Newest, Order::Name, Order::Largest, Order::Kind];
    pub fn name(self) -> &'static str {
        ["Newest first", "By name", "Largest first", "By kind"][self as usize]
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Visit {
    pub code: Code,
    /// Seconds since 1970.
    pub at: u64,
    /// Who was there.
    pub with: String,
}

#[derive(Resource, Clone, Debug, PartialEq)]
pub struct Options {
    pub shared: Shared,
    pub color: u8,
    pub downloads: PathBuf,
    /// See [`Self::AUTO`].
    pub auto: u64,
    pub upload: u64,
    pub nearby: bool,
    pub lookup: bool,
    pub sound: bool,
    pub rumble: f32,
    pub calm: bool,
    /// Size of everything, in hundredths.
    pub zoom: u32,
    pub order: Order,
    pub recent: Vec<Visit>,
    /// Names our files so nobody else can tell which they are, and stays the same.
    pub secret: [u8; 32],
}

const MB: u64 = 1_000_000;
const MOST_RECENT: usize = 8;

impl Options {
    pub const AUTO: [u64; 5] = [0, 25 * MB, 250 * MB, 2_500 * MB, u64::MAX];
    pub const UPLOAD: [u64; 9] = [0, MB / 2, MB, 2 * MB, 5 * MB, 10 * MB, 25 * MB, 50 * MB, 100 * MB];
    pub const ZOOM: [u32; 6] = [80, 90, 100, 115, 130, 150];

    pub fn new() -> Self {
        let mut secret = [0; 32];
        // (Without good chance there would be no safe connection either.)
        let _ = ring::rand::SecureRandom::fill(&ring::rand::SystemRandom::new(), &mut secret);
        Self {
            shared: Shared::default(),
            color: secret[0] % crate::draw::hue::PEOPLE.len() as u8,
            downloads: disk::downloads(),
            auto: 0,
            upload: 0,
            nearby: true,
            lookup: true,
            sound: true,
            rumble: 0.7,
            calm: false,
            zoom: 100,
            order: Order::default(),
            recent: Vec::new(),
            secret,
        }
    }

    fn dir() -> Option<PathBuf> {
        config_dir().map(|d| d.join("sluice"))
    }

    pub fn load() -> Self {
        let mut own = Self::new();
        let text = Self::dir().and_then(|d| fs::read_to_string(d.join("settings.txt")).ok());
        let fresh = !text.as_deref().is_some_and(|t| own.read(t));
        own.shared = Shared::load();
        if fresh {
            // (So the secret stays what it is.)
            own.save();
        }
        own
    }

    /// Whatever is missing or odd keeps its default. Returns whether there was a secret.
    fn read(&mut self, text: &str) -> bool {
        let mut known = false;
        for (key, value) in text.lines().filter_map(|l| l.split_once('=')) {
            let yes = value == "true";
            match key {
                "color" => self.color = value.parse().unwrap_or(self.color),
                "downloads" if !value.trim().is_empty() => self.downloads = value.into(),
                "auto" => self.auto = value.parse().unwrap_or(0),
                "upload" => self.upload = value.parse().unwrap_or(0),
                "nearby" => self.nearby = yes,
                "lookup" => self.lookup = yes,
                "sound" => self.sound = yes,
                "rumble" => self.rumble = value.parse().ok().filter(|v: &f32| v.is_finite()).unwrap_or(0.7).clamp(0.0, 1.0),
                "calm" => self.calm = yes,
                "zoom" => self.zoom = value.parse().ok().filter(|z| Self::ZOOM.contains(z)).unwrap_or(100),
                "order" => self.order = Order::ALL.into_iter().find(|o| o.name() == value).unwrap_or_default(),
                "secret" => {
                    let bytes: Vec<u8> = (0..value.len() / 2).filter_map(|i| u8::from_str_radix(value.get(i * 2..i * 2 + 2)?, 16).ok()).collect();
                    if let Ok(secret) = <[u8; 32]>::try_from(bytes) {
                        (self.secret, known) = (secret, true);
                    }
                }
                "room" => {
                    let mut parts = value.splitn(3, ' ');
                    if let (Some(code), Some(at)) = (parts.next().and_then(Code::read), parts.next().and_then(|a| a.parse().ok())) {
                        self.recent.push(Visit { code, at, with: disk::clean_text(parts.next().unwrap_or_default(), 60) });
                    }
                }
                _ => {}
            }
        }
        self.recent.truncate(MOST_RECENT);
        known
    }

    fn text(&self) -> String {
        let secret: String = self.secret.iter().map(|b| format!("{b:02x}")).collect();
        let mut text = format!(
            "color={}\ndownloads={}\nauto={}\nupload={}\nnearby={}\nlookup={}\nsound={}\nrumble={}\ncalm={}\nzoom={}\norder={}\nsecret={secret}\n",
            self.color,
            self.downloads.display().to_string().replace(['\n', '\r'], ""),
            self.auto,
            self.upload,
            self.nearby,
            self.lookup,
            self.sound,
            self.rumble,
            self.calm,
            self.zoom,
            self.order.name(),
        );
        for v in &self.recent {
            text += &format!("room={} {} {}\n", v.code.pretty(), v.at, v.with);
        }
        text
    }

    pub fn save(&self) {
        self.shared.save();
        let Some(dir) = Self::dir() else { return };
        let (path, part) = (dir.join("settings.txt"), dir.join("settings.part"));
        // Room codes and the secret are nobody else's business.
        let write = || -> std::io::Result<()> {
            fs::create_dir_all(&dir)?;
            let mut open = fs::OpenOptions::new();
            open.write(true).create(true).truncate(true);
            #[cfg(unix)]
            std::os::unix::fs::OpenOptionsExt::mode(&mut open, 0o600);
            std::io::Write::write_all(&mut open.open(&part)?, self.text().as_bytes())?;
            fs::rename(&part, &path)
        };
        if let Err(e) = write() {
            warn!("could not save {}: {e}", path.display());
        }
    }

    /// Notes that we are in this room.
    pub fn visit(&mut self, code: &Code, with: &str) {
        let with = if with.is_empty() { self.recent.iter().find(|v| v.code == *code).map(|v| v.with.clone()).unwrap_or_default() } else { with.into() };
        self.recent.retain(|v| v.code != *code);
        self.recent.insert(0, Visit { code: code.clone(), at: disk::now(), with });
        self.recent.truncate(MOST_RECENT);
    }

    pub fn name(&self) -> String {
        let name = self.shared.name.trim();
        if !name.is_empty() {
            return name.into();
        }
        "Friend".into()
    }

    pub fn setup(&self) -> Setup {
        Setup {
            name: self.name(),
            color: self.color,
            downloads: self.downloads.clone(),
            auto: self.auto,
            upload: self.upload,
            nearby: self.nearby,
            lookup: self.lookup,
            secret: self.secret,
            inside: false,
        }
    }
}

impl Default for Options {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn they_survive_their_file_and_nonsense_does_no_harm() {
        let mut o = Options { auto: 5, upload: 7, calm: true, order: Order::Largest, zoom: 130, ..Options::new() };
        o.visit(&Code::read("K7Q-4MZ-P2XA").unwrap(), "ADA, BOB");
        let mut back = Options::new();
        assert!(back.read(&o.text()));
        assert_eq!(back, o);
        let mut odd = Options::new();
        assert!(!odd.read("zoom=7\nrumble=NaN\nroom=nonsense\nsecret=zz\nsecret=é\n=\nlookup=true"));
        assert_eq!((odd.zoom, odd.rumble, odd.recent.len()), (100, 0.7, 0));
    }

    #[test]
    fn a_room_is_listed_once_and_keeps_its_people() {
        let mut o = Options::new();
        let code = Code::read("K7Q-4MZ-P2XA").unwrap();
        o.visit(&code, "ADA");
        o.visit(&Code::fresh(), "");
        o.visit(&code, "");
        assert_eq!((o.recent.len(), o.recent[0].with.as_str()), (2, "ADA"));
    }
}
