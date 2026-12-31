//! What a creature is built like. The rules may ask (how tall is it, can it be tripped), and
//! `oz_engine::skeleton` gives each of them bones.

/// The shapes creatures are built on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Body {
    /// Two arms, two legs, a head: everything that used to be somebody.
    Man,
    /// Long and thin, robed: no legs to be seen.
    Robe,
    /// On four legs.
    Beast,
    /// Two wings and a hanging body.
    Moth,
    /// A drifting light, with trailing arms if it is given any.
    Wisp,
    /// Broad, on many small legs, with a shell.
    Crab,
    /// On four long legs, taller than a man.
    Stag,
    /// A box with a lid for a head, a tongue, and feet.
    Chest,
    /// Nothing much: a shape cut out of the dark.
    Hole,
    /// As `Man`, half the size.
    Child,
}

impl Body {
    /// Goes on two legs, or would.
    pub fn upright(self) -> bool {
        matches!(self, Body::Man | Body::Robe | Body::Hole | Body::Child)
    }
    pub fn four_legged(self) -> bool {
        matches!(self, Body::Beast | Body::Stag)
    }
}
