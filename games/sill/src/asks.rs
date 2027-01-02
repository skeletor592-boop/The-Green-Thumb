//! The box that asks before something is taken away, or the game is left.

use crate::{
    game::{Company, Game},
    menu::Why,
    plants::PotKind,
    play::{Heard, Play},
};
use oz_input::nav::UiNav;

/// What is to go.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Target {
    Pot(u32),
    Shelf(u32),
    /// The game in a save file, which another is written over.
    Save(usize, Why),
    /// A save file that is thrown away.
    Delete(usize),
    /// The player: out of the game, or to the main menu.
    Leave,
    Title,
    /// Nothing: it is a letter, to be read.
    Letter,
}

/// The buttons of the box.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Button {
    Yes,
    /// (Only where there are two ways to go.)
    Title,
    No,
}

/// The box, while it is open.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Asks {
    pub about: Target,
    pub title: String,
    pub text: &'static str,
    pub chosen: Button,
}

impl Asks {
    pub fn buttons(&self) -> &'static [Button] {
        if self.about == Target::Letter {
            &[Button::No]
        } else if self.about == Target::Leave { &[Button::Yes, Button::Title, Button::No] } else { &[Button::Yes, Button::No] }
    }

    pub fn label(&self, button: Button) -> &'static str {
        match (button, self.about) {
            (Button::Title, _) => "MAIN MENU",
            // With a shelf of games to go back to, that is where it leads.
            (Button::Yes, Target::Leave) if oz_shell::launched() => oz_shell::quit_label(),
            (Button::Yes, Target::Leave) => "SAVE AND QUIT",
            (Button::Yes, Target::Save(..)) => "REPLACE IT",
            (Button::Yes, Target::Delete(_)) => "DELETE IT",
            (Button::Yes, _) => "REMOVE IT",
            (Button::No, Target::Letter) => "GO ON",
            (Button::No, Target::Leave) => "KEEP PLAYING",
            (Button::No, _) => "KEEP IT",
        }
    }
}

impl Play {
    /// What would be taken away here, and what then becomes of it. None if there is nothing, or if it
    /// could not be taken away anyhow.
    pub fn removal(&self) -> Option<Asks> {
        if let Some(pot) = self.aimed().filter(|p| self.at_hand(p)) {
            let (name, text) = match &pot.plant {
                Some(x) if pot.kind.rooted() => (x.species.def().name, if pot.kind == PotKind::Cup { "IT IS TAKEN OUT OF THE WATER AND THROWN AWAY." } else { "IT IS DUG OUT OF THE EARTH AND THROWN AWAY." }),
                Some(x) => (x.species.def().name, "THE PLANT IS THROWN AWAY. THE POT AND ITS SOIL STAY."),
                None if pot.soil > 0.0 => (pot.kind.def().name, "IT GOES BACK TO THE STORAGE ROOM. ITS SOIL IS LOST."),
                None => (pot.kind.def().name, "IT GOES BACK TO THE STORAGE ROOM."),
            };
            return Some(Asks { about: Target::Pot(pot.id), title: format!("REMOVE THE {name}?"), text, chosen: Button::Yes });
        }
        let shelf = self.shelves.iter().find(|s| Some(s.id) == self.aim_shelf).filter(|s| !self.in_use(s))?;
        Some(Asks { about: Target::Shelf(shelf.id), title: format!("REMOVE THE {}?", shelf.kind.def().name), text: "IT GOES BACK TO THE STORAGE ROOM.", chosen: Button::Yes })
    }

    /// Whether that is still what is looked at. (Somebody else may have been quicker.)
    fn looks_at(&self, what: Target) -> bool {
        match what {
            Target::Pot(id) => self.aim == Some(id),
            Target::Shelf(id) => self.aim_shelf == Some(id),
            Target::Save(..) | Target::Delete(_) | Target::Leave | Target::Title | Target::Letter => true,
        }
    }
}

impl Game {
    /// Something should go: asks first. True if there is nothing to ask about, and it may be tried at once.
    pub fn ask_to_remove(&mut self) -> bool {
        self.asks = self.play.removal();
        if self.asks.is_some() {
            self.play.heard_from_afar.push(Heard::Choose);
        }
        self.asks.is_none()
    }

    /// A game should be written over another: asks first.
    pub fn ask_to_replace(&mut self, slot: usize, why: Why) {
        self.asks = Some(Asks { about: Target::Save(slot, why), title: format!("REPLACE {}?", self.file_name(slot)), text: "THE GAME THAT IS IN IT NOW IS LOST FOR GOOD.", chosen: Button::Yes });
    }

    /// A save file should go: asks first. Not the one that is played: it would be written again at once.
    pub fn ask_to_delete(&mut self, slot: usize) {
        if self.is_played(slot) {
            self.said = "YOU ARE PLAYING THIS ONE. DELETE IT FROM THE MAIN MENU".into();
            return self.play.heard_from_afar.push(Heard::Refuse);
        }
        self.asks = Some(Asks { about: Target::Delete(slot), title: format!("DELETE {}?", self.file_name(slot)), text: "THE HOUSE AND ALL THAT GROWS IN IT ARE LOST FOR GOOD.", chosen: Button::No });
    }

    /// Opens the last letter of the story.
    pub fn read_letter(&mut self) {
        let chapter = self.play.tale.chapter();
        self.play.tale.unread = false;
        self.play.heard_from_afar.push(Heard::Open);
        self.asks = Some(Asks { about: Target::Letter, title: chapter.title.into(), text: chapter.letter, chosen: Button::No });
    }

    /// Somebody wants to go: asks where to.
    pub fn ask_to_leave(&mut self) {
        let text = match self.coop.state {
            Company::Alone if self.lesson.is_some() => "THE TUTORIAL ENDS. YOUR OWN HOUSE IS SAVED.",
            Company::Alone | Company::Joining => "YOUR GAME IS SAVED EITHER WAY.",
            Company::Visiting => "YOU LEAVE YOUR FRIEND'S HOUSE. YOUR OWN IS SAVED.",
            _ => "YOUR GAME IS SAVED EITHER WAY. YOUR FRIENDS GO HOME.",
        };
        self.asks = Some(Asks { about: Target::Leave, title: "LEAVE THE GAME?".into(), text, chosen: Button::Yes });
    }

    /// One frame of the open box. What it asked about, if that is to go now.
    pub fn answer(&mut self, nav: &UiNav) -> Option<Target> {
        let clicked = self.answered.take();
        let asks = self.asks.as_mut()?;
        if nav.back || nav.alt {
            self.asks = None;
            self.play.heard_from_afar.push(Heard::Choose);
            return None;
        }
        let (all, now) = (asks.buttons(), asks.chosen);
        let at = all.iter().position(|b| *b == now).unwrap_or(0);
        let to = (at + nav.right as usize).saturating_sub(nav.left as usize).min(all.len() - 1);
        if to != at {
            asks.chosen = all[to];
            self.play.heard_from_afar.push(Heard::Choose);
        }
        let button = clicked.or(nav.accept.then_some(asks.chosen)).filter(|b| all.contains(b))?;
        let about = asks.about;
        self.asks = None;
        let about = match button {
            Button::Yes => about,
            Button::Title => Target::Title,
            Button::No => {
                self.play.heard_from_afar.push(Heard::Choose);
                return None;
            }
        };
        self.play.looks_at(about).then_some(about)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{house::CABIN, play::Wish, testing::{game, home, look_from}};
    use glam::Vec3;

    #[test]
    fn a_letter_is_read_and_put_away() {
        let mut g = game();
        g.paused = false;
        g.play.set_mode(crate::play::Mode::Story);
        g.play.tale.unread = true;
        g.read_letter();
        assert!(!g.play.tale.unread && !g.hands_free() && g.asks.as_ref().is_some_and(|a| a.buttons() == [Button::No] && a.text.contains("WREN")));
        // Whatever is pressed, nothing is removed by it.
        assert!(g.answer(&UiNav { accept: true, ..Default::default() }).is_none() && g.asks.is_none());
    }

    #[test]
    fn nothing_goes_without_being_asked_about() {
        let home = home();
        let mut g = game();
        g.paused = false;
        let step = |g: &mut Game, remove: bool| g.play.step(&Wish { remove, ..Default::default() }, &home.house, &home.light, 0.02);
        // Nothing is looked at: nothing to ask.
        look_from(&mut g.play, CABIN + Vec3::new(3.9, 0.0, 4.9), CABIN + Vec3::new(3.9, 3.0, 4.8));
        step(&mut g, false);
        assert!(g.ask_to_remove() && g.asks.is_none());
        // The snake plant beside the stove.
        look_from(&mut g.play, CABIN + Vec3::new(1.5, 0.0, 1.5), CABIN + Vec3::new(0.5, 0.25, 1.85));
        step(&mut g, false);
        let id = g.play.aim.expect("it is looked at");
        let still = |g: &Game| g.play.pot(id).expect("the pot").plant.is_some();
        // No: with the other button, by going back, and with the pointer.
        for no in [UiNav { back: true, ..Default::default() }, UiNav { accept: true, ..Default::default() }] {
            assert!(!g.ask_to_remove() && !g.hands_free());
            assert!(g.answer(&UiNav { right: true, ..Default::default() }).is_none() && g.answer(&no).is_none());
            assert!(g.asks.is_none() && still(&g));
        }
        g.ask_to_remove();
        g.answered = Some(Button::No);
        assert!(g.answer(&UiNav::default()).is_none() && g.asks.is_none());
        // Yes.
        g.ask_to_remove();
        let yes = g.answer(&UiNav { accept: true, ..Default::default() }) == Some(Target::Pot(id));
        step(&mut g, yes);
        assert!(yes && !still(&g));
        // Gone in the meantime: then nothing else goes in its stead.
        g.ask_to_remove();
        g.play.aim = None;
        assert!(g.answer(&UiNav { accept: true, ..Default::default() }).is_none());
    }
}
