//! The box that asks before something is taken away.

use crate::{
    game::Game,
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
}

/// The box, while it is open.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Asks {
    pub about: Target,
    pub title: String,
    pub text: &'static str,
    /// Which of the two buttons is chosen: whether to take it away.
    pub yes: bool,
}

impl Play {
    /// What would be taken away here, and what then becomes of it. None if there is nothing, or if it
    /// could not be taken away anyhow.
    pub fn removal(&self) -> Option<Asks> {
        if let Some(pot) = self.aimed() {
            let (name, text) = match &pot.plant {
                Some(x) if pot.kind == PotKind::Ground => (x.species.def().name, "IT IS DUG OUT OF THE BED AND THROWN AWAY."),
                Some(x) => (x.species.def().name, "THE PLANT IS THROWN AWAY. THE POT AND ITS SOIL STAY."),
                None if pot.soil > 0.0 => (pot.kind.def().name, "IT GOES BACK TO THE STORAGE ROOM. ITS SOIL IS LOST."),
                None => (pot.kind.def().name, "IT GOES BACK TO THE STORAGE ROOM."),
            };
            return Some(Asks { about: Target::Pot(pot.id), title: format!("REMOVE THE {name}?"), text, yes: true });
        }
        let shelf = self.shelves.iter().find(|s| Some(s.id) == self.aim_shelf).filter(|s| !self.in_use(s))?;
        Some(Asks { about: Target::Shelf(shelf.id), title: format!("REMOVE THE {}?", shelf.kind.def().name), text: "IT GOES BACK TO THE STORAGE ROOM.", yes: true })
    }

    /// Whether that is still what is looked at. (Somebody else may have been quicker.)
    fn looks_at(&self, what: Target) -> bool {
        match what {
            Target::Pot(id) => self.aim == Some(id),
            Target::Shelf(id) => self.aim_shelf == Some(id),
            Target::Save(..) => true,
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
        self.asks = Some(Asks { about: Target::Save(slot, why), title: format!("REPLACE {}?", self.file_name(slot)), text: "THE GAME THAT IS IN IT NOW IS LOST FOR GOOD.", yes: true });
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
        if nav.left != nav.right && asks.yes != nav.left {
            asks.yes = nav.left;
            self.play.heard_from_afar.push(Heard::Choose);
        }
        let yes = clicked.or(nav.accept.then_some(asks.yes))?;
        let about = asks.about;
        self.asks = None;
        if !yes {
            self.play.heard_from_afar.push(Heard::Choose);
        }
        (yes && self.play.looks_at(about)).then_some(about)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{play::Wish, testing::{game, home, look_from}};
    use glam::Vec3;

    #[test]
    fn nothing_goes_without_being_asked_about() {
        let home = home();
        let mut g = game();
        g.paused = false;
        let step = |g: &mut Game, remove: bool| g.play.step(&Wish { remove, ..Default::default() }, &home.house, &home.light, 0.02);
        // Nothing is looked at: nothing to ask.
        look_from(&mut g.play, Vec3::new(8.6, 0.0, 1.9), Vec3::new(8.6, 3.0, 2.0));
        step(&mut g, false);
        assert!(g.ask_to_remove() && g.asks.is_none());
        // The snake plant in the living room.
        look_from(&mut g.play, Vec3::new(1.2, 0.0, 4.86), Vec3::new(0.42, 0.25, 4.62));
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
        g.answered = Some(false);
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
