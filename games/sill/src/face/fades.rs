//! What stands over the ten boxes goes away by itself once it has been read, and comes back when
//! there is something else to say; unless the player wants it always, or never.

use super::{Says, texts::say};
use crate::{game::Game, settings::Tips};
use bevy::prelude::*;

/// Seconds that it is there, and how long it takes to go.
const STAYS: f32 = 4.0;
const GOES: f32 = 0.5;

/// Which of the two it is.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fades {
    /// What can be done here.
    Hint,
    /// What is in the hand.
    Held,
}

/// How strong the plate and its words are when they are fully there.
#[derive(Component)]
pub struct Whole(f32);

/// What was said last, and for how long.
#[derive(Default)]
pub struct Said {
    what: String,
    since: f32,
}

impl Said {
    fn hear(&mut self, what: String, dt: f32) {
        self.since += dt;
        if what != self.what {
            (self.what, self.since) = (what, 0.0);
        }
    }

    /// How much of it is there, 0 to 1.
    fn seen(&self, tips: Tips) -> f32 {
        match tips {
            _ if self.what.is_empty() => 0.0,
            Tips::Off => 0.0,
            Tips::On => 1.0,
            Tips::Fade => (1.0 - (self.since - STAYS) / GOES).clamp(0.0, 1.0),
        }
    }
}

pub fn fade(
    time: Res<Time>,
    game: Res<Game>,
    mut hint: Local<Said>,
    mut held: Local<Said>,
    mut plates: Query<(Entity, &Fades, &mut BackgroundColor, &mut Visibility, Option<&Whole>, &Children)>,
    mut words: Query<(&mut TextColor, &mut TextShadow)>,
    mut commands: Commands,
) {
    if !game.hands_free() {
        return;
    }
    let dt = time.delta_secs();
    // (The same words about another pot are news.)
    hint.hear(if game.play.hint.is_empty() { String::new() } else { format!("{}{}{:?}", say(Says::Hint, &game), say(Says::Likes, &game), game.play.aim) }, dt);
    held.hear(say(Says::ToolName, &game), dt);
    for (e, which, mut plate, mut there, whole, inside) in &mut plates {
        let seen = match which {
            Fades::Hint => hint.seen(game.settings.tips),
            Fades::Held => held.seen(game.settings.item_name),
        };
        let own = whole.map_or(plate.0.alpha(), |w| w.0);
        if whole.is_none() {
            commands.entity(e).insert(Whole(own));
        }
        there.set_if_neq(crate::scene::visible(seen > 0.0));
        plate.set_if_neq(BackgroundColor(plate.0.with_alpha(own * seen)));
        for word in inside.iter() {
            if let Ok((mut colour, mut shadow)) = words.get_mut(word) {
                colour.set_if_neq(TextColor(colour.0.with_alpha(seen)));
                let dark = super::SHADOW * seen;
                if shadow.color.alpha() != dark {
                    shadow.color.set_alpha(dark);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_go_away_and_come_back_with_something_new() {
        let mut said = Said::default();
        said.hear(String::new(), 1.0);
        assert_eq!(said.seen(Tips::On), 0.0);
        let mut wait = |what: &str, seconds: f32| {
            for _ in 0..(seconds * 10.0) as usize {
                said.hear(what.into(), 0.1);
            }
            said.seen(Tips::Fade)
        };
        assert_eq!(wait("PICK IT UP", 3.0), 1.0);
        assert_eq!(wait("PICK IT UP", 3.0), 0.0);
        assert_eq!(wait("HOLD TO WATER", 0.1), 1.0);
        assert_eq!(wait("", 0.1), 0.0);
        // Or they stay, or are never there.
        wait("PICK IT UP", 9.0);
        assert_eq!((said.seen(Tips::Fade), said.seen(Tips::On), said.seen(Tips::Off)), (0.0, 1.0, 0.0));
    }
}
