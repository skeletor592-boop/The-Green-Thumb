//! Notifications: what happened in the house while nobody looked. Each is shown for a few seconds at
//! the side of the screen, and kept in a list that can be read later.

use crate::files;

/// What one is about.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Thirst,
    Sick,
    Dead,
    Grown,
    Well,
    Money,
    Parcel,
    People,
    House,
    Sleep,
    /// The story goes on.
    Story,
    /// Too much of it, or too little.
    Light,
}

impl Kind {
    pub const ALL: [Kind; 12] = [Kind::Thirst, Kind::Sick, Kind::Dead, Kind::Grown, Kind::Well, Kind::Money, Kind::Parcel, Kind::People, Kind::House, Kind::Sleep, Kind::Story, Kind::Light];

    /// In a word. A save calls it that too: never change one.
    pub fn name(self) -> &'static str {
        match self {
            Kind::Thirst => "WATER",
            Kind::Sick => "SICK PLANT",
            Kind::Dead => "DEAD PLANT",
            Kind::Grown => "GROWN",
            Kind::Well => "HEALTHY",
            Kind::Money => "MONEY",
            Kind::Parcel => "PARCEL",
            Kind::People => "FRIENDS",
            Kind::House => "HOUSE",
            Kind::Sleep => "BEDTIME",
            Kind::Story => "STORY",
            Kind::Light => "LIGHT",
        }
    }

    pub fn colour(self) -> u32 {
        match self {
            Kind::Thirst => 0x6fb7e0,
            Kind::Sick => 0xe8a03c,
            Kind::Dead => 0xd8583c,
            Kind::Grown | Kind::Well => 0x9cc45c,
            Kind::Money => 0xe6cf6a,
            Kind::Parcel => 0xc89a64,
            Kind::People => 0xc49ae0,
            Kind::House => 0xf0e6d0,
            Kind::Sleep => 0x9aa8f0,
            Kind::Story => 0xf2b47a,
            Kind::Light => 0xf4dc5a,
        }
    }

    /// Something suffers if nobody does anything. Time that flies is slowed down for it.
    pub fn urgent(self) -> bool {
        matches!(self, Kind::Thirst | Kind::Light | Kind::Sick | Kind::Dead | Kind::Sleep)
    }

    /// Whether the list shows it among the plants.
    pub fn of_plants(self) -> bool {
        matches!(self, Kind::Thirst | Kind::Light | Kind::Sick | Kind::Dead | Kind::Grown | Kind::Well)
    }

    /// What is said of several at once, rather than one line for each.
    fn together(self, many: u32) -> Option<String> {
        Some(match self {
            Kind::Thirst => format!("{many} PLANTS NEED WATER"),
            Kind::Light => format!("{many} PLANTS STAND IN THE WRONG LIGHT"),
            Kind::Sick => format!("{many} PLANTS ARE SICK"),
            Kind::Dead => format!("{many} PLANTS HAVE DIED"),
            Kind::Grown => format!("{many} PLANTS ARE FULLY GROWN"),
            _ => return None,
        })
    }
}

/// Which of them come up by themselves. The list has all of them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shown {
    All,
    Urgent,
    None,
}

impl Shown {
    pub const ALL: [Shown; 3] = [Shown::All, Shown::Urgent, Shown::None];

    pub fn name(self) -> &'static str {
        ["ALL", "URGENT", "OFF"][self as usize]
    }

    pub fn shows(self, kind: Kind) -> bool {
        self == Shown::All || self == Shown::Urgent && kind.urgent()
    }
}

/// One in the list.
#[derive(Clone, Debug, PartialEq)]
pub struct Notice {
    pub kind: Kind,
    pub text: String,
    /// The day, and the part of it, when it happened.
    pub time: f32,
}

/// One at the side of the screen.
#[derive(Clone, Debug, PartialEq)]
pub struct Toast {
    pub kind: Kind,
    pub text: String,
    /// How many it stands for.
    pub many: u32,
    /// Seconds since it came up, and those it has left.
    pub since: f32,
    pub left: f32,
}

/// How many the list keeps, and how many are at the side of the screen at once.
pub const KEPT: usize = 40;
pub const AT_ONCE: usize = 4;
/// Letters of one.
const LETTERS: usize = 90;
/// Seconds one stays, and more if something suffers.
const STAYS: f32 = 6.0;
const URGENT_STAYS: f32 = 9.0;
/// Seconds one takes to come in, and to go.
const COMES: f32 = 0.25;
const GOES: f32 = 0.5;

impl Toast {
    /// How much of it is there: it comes and goes gently.
    pub fn there(&self) -> f32 {
        (self.since / COMES).min(self.left / GOES).clamp(0.0, 1.0)
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Notices {
    /// The newest first.
    pub list: Vec<Notice>,
    /// The oldest first.
    pub toasts: Vec<Toast>,
    /// How many came since the list was read.
    pub unread: usize,
}

impl Notices {
    pub fn add(&mut self, kind: Kind, text: &str, time: f32) {
        self.list.insert(0, Notice { kind, text: text.into(), time });
        self.list.truncate(KEPT);
        self.unread = (self.unread + 1).min(KEPT);
        let stays = if kind.urgent() { URGENT_STAYS } else { STAYS };
        // One that is still there stands for this one as well.
        if let Some(t) = self.toasts.iter_mut().find(|t| t.kind == kind && t.left > GOES && (t.text == text || kind.together(2).is_some())) {
            t.many += 1;
            if let Some(all) = kind.together(t.many) {
                t.text = all;
            }
            t.left = stays;
            return;
        }
        self.toasts.push(Toast { kind, text: text.into(), many: 1, since: 0.0, left: stays });
        if self.toasts.len() > AT_ONCE {
            self.toasts.remove(0);
        }
    }

    /// Lets a little time go by at the side of the screen.
    pub fn pass(&mut self, dt: f32) {
        for t in &mut self.toasts {
            (t.since, t.left) = (t.since + dt, t.left - dt);
        }
        self.toasts.retain(|t| t.left > 0.0);
    }

    pub fn read(&mut self) {
        self.unread = 0;
        self.toasts.clear();
    }

    /// Lines for a save, the oldest first.
    pub fn save(&self) -> String {
        self.list.iter().rev().map(|n| format!("notice={},{},{}\n", n.kind.name(), n.time, n.text)).collect()
    }

    /// One of those lines again, which nobody has to be told of any more.
    pub fn load(&mut self, line: &str) {
        let mut parts = line.splitn(3, ',');
        let kind = parts.next().and_then(|name| Kind::ALL.into_iter().find(|k| k.name() == name));
        let time = parts.next().and_then(|t| t.parse::<f32>().ok()).filter(|t| t.is_finite());
        if let (Some(kind), Some(time), Some(text)) = (kind, time, parts.next()) {
            self.list.insert(0, Notice { kind, text: files::tidy(text, LETTERS), time });
            self.list.truncate(KEPT);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn many_of_a_kind_are_one_line_at_the_side_but_all_are_in_the_list() {
        let mut n = Notices::default();
        for name in ["BASIL", "ROSE", "FERN"] {
            n.add(Kind::Thirst, &format!("THE {name} NEEDS WATER"), 2.0);
        }
        n.add(Kind::Money, "WATER BILL: $2", 2.0);
        assert_eq!(n.toasts.iter().map(|t| t.text.as_str()).collect::<Vec<_>>(), ["3 PLANTS NEED WATER", "WATER BILL: $2"]);
        assert_eq!((n.list.len(), n.unread, n.list[0].kind), (4, 4, Kind::Money));
        n.pass(STAYS + 0.1);
        assert_eq!(n.toasts.len(), 1, "what suffers stays longer");
        n.read();
        assert!(n.toasts.is_empty() && n.unread == 0 && n.list.len() == 4);
    }

    #[test]
    fn there_is_an_end_to_both() {
        let mut n = Notices::default();
        for i in 0..100 {
            n.add(Kind::House, &format!("{i}"), i as f32);
        }
        assert_eq!((n.list.len(), n.toasts.len(), n.unread), (KEPT, AT_ONCE, KEPT));
        assert_eq!(n.list[0].text, "99");
    }

    #[test]
    fn the_list_is_the_same_after_it_was_saved() {
        let mut n = Notices::default();
        n.add(Kind::Sick, "APHIDS ON THE ROSE, IN THE YARD", 3.25);
        n.add(Kind::Parcel, "A PARCEL IS AT THE FRONT DOOR", 3.5);
        let mut again = Notices::default();
        n.save().lines().for_each(|l| again.load(l.split_once('=').expect("a line").1));
        assert_eq!((again.list, again.unread), (n.list.clone(), 0));
        again = Notices::default();
        for odd in ["", "SICK PLANT", "WHAT,1,X", "MONEY,NAN,X"] {
            again.load(odd);
        }
        assert!(again.list.is_empty());
    }
}
