//! What friends can say to each other in a hurry, and what the body does along with it.

/// Something said with the hands, or all of oneself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    /// One arm out, at it.
    Point,
    /// Both arms over the head, to be seen from far off.
    Wave,
    /// A hand up, flat.
    Halt,
    /// The arm brought round, to here.
    Beckon,
    /// Sent on ahead, from the shoulder.
    Onward,
    /// A hand held out, open.
    Hold,
    Bow,
    /// What is in the hand held up as high as it goes, twice.
    Cheer,
    /// Down on one knee, and quiet.
    Kneel,
    /// Beating the chest at whatever is listening.
    Dare,
}

pub struct Word {
    pub says: &'static str,
    pub sign: Sign,
}

const fn w(says: &'static str, sign: Sign) -> Word {
    Word { says, sign }
}

pub const WORDS: [Word; 13] = [
    w("HELP ME!", Sign::Wave),
    w("COME HERE", Sign::Beckon),
    w("WAIT", Sign::Halt),
    w("GO ON", Sign::Onward),
    w("BEHIND YOU!", Sign::Point),
    w("THANK YOU", Sign::Bow),
    w("I NEED TONICS", Sign::Hold),
    w("I HAVE THINGS TO SPARE", Sign::Hold),
    w("GO BACK TO TOWN?", Sign::Beckon),
    w("WELL FOUGHT", Sign::Cheer),
    w("REST A MOMENT", Sign::Kneel),
    w("COME ON, THEN!", Sign::Dare),
    w("GOOD NIGHT", Sign::Bow),
];

/// What goes with something that was said; whatever is not one of these was pointed at.
pub fn sign_of(said: &str) -> Sign {
    WORDS.iter().find(|w| w.says == said).map_or(Sign::Point, |w| w.sign)
}
