//! Real keyboards and controllers, plugged into this computer: their keys play what is in the
//! studio, their knobs, faders and pads turn whatever they were linked to.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex, mpsc::Receiver};

use crate::studio::Id;

/// What a key, knob or pad said.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Heard {
    Key { ch: u8, note: u8, on: bool, vel: f32 },
    /// A knob, fader, wheel or button: which one, and how far, 0 to 1.
    Turn { knob: u16, v: f32 },
}

/// Numbers of what is not a numbered control on its channel, and of keys used as buttons.
const BEND: u16 = 128;
const PRESS: u16 = 129;
const KEY: u16 = 0x4000;

impl Heard {
    /// The same number for the same knob or pad every time.
    pub fn code(&self) -> u16 {
        match *self {
            Heard::Key { ch, note, .. } => KEY | (ch as u16) << 8 | note as u16,
            Heard::Turn { knob, .. } => knob,
        }
    }
}

/// What a code is called on the screen.
pub fn code_name(code: u16) -> String {
    let (ch, n) = ((code >> 8 & 15) + 1, code & 255);
    match n {
        _ if code & KEY != 0 => format!("KEY {n}"),
        BEND => format!("BEND {ch}"),
        PRESS => format!("PRESSURE {ch}"),
        _ if ch == 1 => format!("MIDI {n}"),
        _ => format!("MIDI {n} CH {ch}"),
    }
}

/// A knob here that follows one out there; or, without a `code`, an instrument that a keyboard
/// always plays. Kept with the studio.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Link {
    /// The name of the keyboard or controller.
    pub from: String,
    pub code: Option<u16>,
    pub id: Id,
    pub param: u16,
}

/// Puts a link in place of whatever moved that knob, or was played by that keyboard, before.
pub fn link(all: &mut Vec<Link>, new: Link) {
    all.retain(|l| if new.code.is_some() { l.code.is_none() || (l.id, l.param) != (new.id, new.param) } else { l.code.is_some() || l.from != new.from });
    all.push(new);
}

/// Takes the bytes of one device apart, and looks after its pedal.
#[derive(Default)]
pub struct Reader {
    pedal: bool,
    late: Vec<(u8, u8)>,
}

impl Reader {
    pub fn read(&mut self, m: &[u8], mut tell: impl FnMut(Heard)) {
        let Some(&s) = m.first() else { return };
        let (ch, at) = (s & 15, ((s & 15) as u16) << 8);
        match (s & 0xf0, m) {
            (0x90, &[_, note, vel]) if vel > 0 => {
                self.late.retain(|n| *n != (ch, note));
                tell(Heard::Key { ch, note: note & 127, on: true, vel: vel.min(127) as f32 / 127.0 });
            }
            (0x80 | 0x90, &[_, note, _]) => {
                if self.pedal { self.late.push((ch, note)) } else { tell(Heard::Key { ch, note: note & 127, on: false, vel: 0.0 }) }
            }
            (0xb0, &[_, n, v]) if n < 120 => {
                if n == 64 {
                    self.pedal = v >= 64;
                    if !self.pedal {
                        self.late.drain(..).for_each(|(ch, note)| tell(Heard::Key { ch, note: note & 127, on: false, vel: 0.0 }));
                    }
                }
                tell(Heard::Turn { knob: at | n as u16, v: v.min(127) as f32 / 127.0 });
            }
            (0xd0, &[_, v]) => tell(Heard::Turn { knob: at | PRESS, v: v.min(127) as f32 / 127.0 }),
            (0xe0, &[_, lo, hi]) => tell(Heard::Turn { knob: at | BEND, v: ((hi as u32 & 127) << 7 | lo as u32 & 127) as f32 / 16_383.0 }),
            _ => {}
        }
    }
}

#[derive(Resource)]
pub struct Midi {
    pub heard: Mutex<Receiver<(Arc<str>, Heard)>>,
    tell: Mutex<std::sync::mpsc::Sender<(Arc<str>, Heard)>>,
    names: Arc<Mutex<Vec<String>>>,
    /// The thread that looks for new ones ends when this is gone.
    _here: Arc<()>,
}

impl Midi {
    /// As if a controller had said this (for scripts and tests).
    pub fn pretend(&self, bytes: &[u8]) {
        if let Ok(tx) = self.tell.lock() {
            Reader::default().read(bytes, |h| drop(tx.send(("PRETEND KEYS".into(), h))));
        }
    }

    /// What is plugged in now.
    pub fn plugged(&self) -> Vec<String> {
        self.names.lock().map(|n| n.clone()).unwrap_or_default()
    }
}

/// Listens to everything plugged in, now or later.
pub fn open() -> Midi {
    let (tx, rx) = std::sync::mpsc::channel();
    let tell = Mutex::new(tx.clone());
    let (names, here) = (Arc::new(Mutex::new(Vec::new())), Arc::new(()));
    #[cfg(feature = "audio")]
    {
        let (names, here) = (names.clone(), Arc::downgrade(&here));
        std::thread::spawn(move || watch(&tx, &names, &here));
    }
    #[cfg(not(feature = "audio"))]
    drop::<std::sync::mpsc::Sender<(Arc<str>, Heard)>>(tx);
    Midi { heard: Mutex::new(rx), tell, names, _here: here }
}

#[cfg(feature = "audio")]
fn watch(tx: &std::sync::mpsc::Sender<(Arc<str>, Heard)>, names: &Mutex<Vec<String>>, here: &std::sync::Weak<()>) {
    let mut held: Vec<(String, midir::MidiInputConnection<()>)> = Vec::new();
    while here.strong_count() > 0 {
        let Ok(input) = midir::MidiInput::new("nightpatch") else { return };
        let ports: Vec<_> = input.ports().into_iter().filter_map(|p| Some((input.port_name(&p).ok()?, p))).collect();
        held.retain(|(name, _)| ports.iter().any(|(n, _)| n == name));
        for (name, port) in ports {
            if held.iter().any(|(n, _)| *n == name) || name.contains("Midi Through") || name.contains("nightpatch") {
                continue;
            }
            let Ok(input) = midir::MidiInput::new("nightpatch") else { continue };
            let (tx, from, mut reader) = (tx.clone(), Arc::<str>::from(plain(&name)), Reader::default());
            let read = move |_: u64, m: &[u8], _: &mut ()| reader.read(m, |h| drop(tx.send((from.clone(), h))));
            if let Ok(c) = input.connect(&port, "keys", read, ()) {
                held.push((name, c));
            }
        }
        if let Ok(mut n) = names.lock() {
            *n = held.iter().map(|h| plain(&h.0)).collect();
        }
        // (In short naps, so nothing is left behind when the game is.)
        for _ in 0..10 {
            if here.strong_count() == 0 { return }
            std::thread::sleep(std::time::Duration::from_millis(250));
        }
    }
}

/// Linux puts numbers after a name that change every time it is plugged in.
fn plain(name: &str) -> String {
    let cut = name.rsplit_once(' ').filter(|(_, n)| n.contains(':') && n.chars().all(|c| c.is_ascii_digit() || c == ':')).map_or(name, |n| n.0);
    cut.split(':').next().unwrap_or(cut).trim().to_uppercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(r: &mut Reader, m: &[u8]) -> Vec<Heard> {
        let mut out = vec![];
        r.read(m, |h| out.push(h));
        out
    }

    #[test]
    fn keys_knobs_and_wheels_are_understood() {
        let mut r = Reader::default();
        assert_eq!(all(&mut r, &[0x90, 60, 127]), [Heard::Key { ch: 0, note: 60, on: true, vel: 1.0 }]);
        assert_eq!(all(&mut r, &[0x90, 60, 0]), [Heard::Key { ch: 0, note: 60, on: false, vel: 0.0 }]);
        assert_eq!(all(&mut r, &[0xb2, 21, 127]), [Heard::Turn { knob: 2 << 8 | 21, v: 1.0 }]);
        assert_eq!(all(&mut r, &[0xe0, 127, 127]), [Heard::Turn { knob: BEND, v: 1.0 }]);
        // Cut short, or nothing at all: no harm.
        for bad in [&[][..], &[0x90], &[0xb0, 3], &[0xf8], &[1, 2, 3]] {
            assert!(all(&mut r, bad).is_empty());
        }
    }

    #[test]
    fn the_pedal_holds_what_is_let_go() {
        let mut r = Reader::default();
        all(&mut r, &[0x90, 60, 90]);
        all(&mut r, &[0xb0, 64, 127]);
        assert!(all(&mut r, &[0x80, 60, 0]).is_empty());
        assert!(all(&mut r, &[0xb0, 64, 0]).contains(&Heard::Key { ch: 0, note: 60, on: false, vel: 0.0 }));
    }

    #[test]
    fn a_knob_follows_one_controller_and_a_keyboard_plays_one_thing() {
        let mut l = vec![];
        let new = |from: &str, code, id, param| Link { from: from.into(), code, id, param };
        link(&mut l, new("A", Some(21), 1, 0));
        link(&mut l, new("A", Some(22), 1, 0));
        assert_eq!(l.len(), 1);
        link(&mut l, new("A", Some(22), 1, 1));
        link(&mut l, new("A", None, 5, 0));
        link(&mut l, new("A", None, 6, 0));
        assert_eq!(l.len(), 3);
    }

    #[test]
    fn a_name_stays_the_same_when_it_is_plugged_in_again() {
        assert_eq!(plain("Little Keys:Little Keys MIDI 1 24:0"), "LITTLE KEYS");
        assert_eq!(plain("Little Keys"), "LITTLE KEYS");
    }
}
