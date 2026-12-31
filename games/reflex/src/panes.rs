//! Painted glass: each a new rule, one after every keeper.

use oz_core::rng::Rng;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pane {
    Keen,
    Split,
    Swift,
    Wind,
    Heart,
    Bright,
    Broad,
    Still,
    Glass,
    Crescendo,
    Nerve,
    Third,
    Razor,
    Interval,
    Dawn,
    Haste,
}

impl Pane {
    pub const ALL: [Pane; 16] = [Pane::Keen, Pane::Split, Pane::Swift, Pane::Wind, Pane::Heart, Pane::Bright, Pane::Broad, Pane::Still, Pane::Glass, Pane::Crescendo, Pane::Nerve, Pane::Third, Pane::Razor, Pane::Interval, Pane::Dawn, Pane::Haste];

    pub fn told(self) -> (&'static str, &'static str) {
        match self {
            Pane::Keen => ("KEEN MIRROR", "THE MOMENT FOR A PARRY LASTS LONGER"),
            Pane::Split => ("SPLIT GLINT", "A PARRY SENDS BACK A SECOND, SMALLER SHARD"),
            Pane::Swift => ("SWIFT STEP", "DASHES COME BACK FASTER"),
            Pane::Wind => ("SECOND WIND", "EVERY PARRY GIVES BACK HALF A DASH"),
            Pane::Heart => ("HEARTGLASS", "ROOM FOR TWO MORE HEARTS, AND TWO HEARTS"),
            Pane::Bright => ("BRIGHT GLINT", "THE FLARE FILLS WITH EIGHT INSTEAD OF TWELVE"),
            Pane::Broad => ("BROAD WARD", "THE MIRROR COVERS YOUR SIDES TOO"),
            Pane::Still => ("STILL FLAME", "THE WARD BURNS NOTHING WHILE YOU STAND STILL"),
            Pane::Glass => ("GLASS HEART", "HALF THE HEARTS, TWICE THE HARM"),
            Pane::Crescendo => ("CRESCENDO", "EACH PARRY WITHOUT A HIT MAKES THE NEXT STRONGER"),
            Pane::Nerve => ("COOL NERVE", "A MISSED PARRY COSTS NO TIME"),
            Pane::Third => ("THIRD STEP", "ONE MORE DASH"),
            Pane::Razor => ("RAZOR", "DASH THROUGH THE KEEPER TO CUT IT"),
            Pane::Interval => ("INTERVAL", "NOTHING HURTS FOR HALF A SECOND AFTER A PARRY"),
            Pane::Dawn => ("SECOND DAWN", "ONCE, YOU GET UP AGAIN BY YOURSELF"),
            Pane::Haste => ("HASTE", "YOU WALK FASTER, EVEN BEHIND THE WARD"),
        }
    }

    /// Three this player does not have.
    pub fn offer(had: &[Pane], rng: &mut Rng) -> Vec<Pane> {
        let mut left: Vec<Pane> = Self::ALL.into_iter().filter(|p| !had.contains(p)).collect();
        (0..3.min(left.len())).map(|_| left.remove(rng.below(left.len()))).collect()
    }
}
