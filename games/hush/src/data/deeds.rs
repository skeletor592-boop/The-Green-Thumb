//! Things that cannot be bought or found. There is one of each, and one way to come by it.

use super::gear::NAMED;

pub struct Deed {
    /// Which of the things with names it is.
    pub gives: u8,
    /// What the book says of it before, and what is said when it is done.
    pub hint: &'static str,
    pub done: &'static str,
}

const FIRST: u8 = 54;

const fn d(n: u8, hint: &'static str, done: &'static str) -> Deed {
    Deed { gives: FIRST + n, hint, done }
}

pub const UNTOUCHED: usize = 0;
pub const TENTH: usize = 1;
pub const COLLECTOR: usize = 2;
pub const BLACKOUT: usize = 3;
pub const TOLL: usize = 4;
pub const RED: usize = 5;
pub const THIEF: usize = 6;
pub const BEARERS: usize = 7;
pub const BLIND: usize = 8;
pub const THREAD: usize = 9;
pub const POLITE: usize = 10;
pub const STRAW: usize = 11;
pub const CARRIED: usize = 12;
pub const SOFTLY: usize = 13;
pub const GIVEN: usize = 14;
pub const CORNERS: usize = 15;
pub const RUNG: usize = 16;
pub const STONES: usize = 17;

pub static DEEDS: [Deed; 18] = [
    d(0, "BRING DOWN A GUARDIAN, AND LET IT NEVER ONCE TOUCH YOU.", "IT NEVER LAID A HAND ON YOU."),
    d(1, "NINE BELLS HANG ON THE STAIR. THERE IS ONE THAT WALKS.", "THE TENTH BELL IS SILENT."),
    d(2, "SOMETHING WALKS THE STAIR IN OTHER PEOPLE'S SHOES. TAKE THEM BACK.", "ITS COLLECTION IS BROKEN UP."),
    d(3, "WHEN EVERY LAMP GOES OUT, BE THERE WHEN THEY COME BACK. WHOLE.", "THE DARK HAD YOU, AND GAVE YOU BACK."),
    d(4, "WHEN SOMEBODY RINGS FOR THEM THREE TIMES, BE STANDING AFTER THE THIRD.", "THREE TIMES, AND YOU ARE STILL HERE."),
    d(5, "THE RED HOUR BELONGS TO WHOEVER TAKES EIGHT IN IT.", "IT WAS YOUR HOUR."),
    d(6, "CATCH THE ONE THAT RUNS.", "IT WAS NOT ITS SACK."),
    d(7, "WHEN THEY CARRY SOMEBODY PAST, LET THEM HAVE THE DARK.", "THEY SAW THAT YOU DID NOT LOOK."),
    d(8, "FELL A GUARDIAN WITH NO LAMP LIT.", "YOU DID NOT NEED TO SEE IT."),
    d(9, "FELL A GUARDIAN WITH ALMOST NO LIFE LEFT IN YOU.", "THERE WAS ONE THREAD, AND IT HELD."),
    d(10, "SAY NO TO A GUARDIAN SIX TIMES, WITH A SHIELD, AT EXACTLY THE RIGHT MOMENT.", "SIX TIMES NO."),
    d(11, "ODD SAYS A HUNDRED BLOWS OPEN THE HATCH. HE WILL NOT SAY WHAT THREE HUNDRED DO.", "THREE HUNDRED. THERE WAS SOMETHING IN THE STRAW."),
    d(12, "FALL TEN TIMES. WAKE AT HOME TEN TIMES. ASK HOW.", "SOMEBODY LEFT THIS ROUND YOUR SHOULDERS."),
    d(13, "CROSS A WHOLE FLOOR BELOW THE THIRD, AND LEAVE EVERYTHING ON IT ALIVE.", "NOTHING HERE KNOWS YOU CAME."),
    d(14, "GIVE AWAY MORE OF YOURSELF THAN IS SENSIBLE.", "THIS IS WHAT IS LEFT, AND IT IS HARD."),
    d(15, "FOUR STAIRS GO OFF TO THE SIDE. SOMETHING WAITS AT THE END OF EACH.", "ALL FOUR CORNERS OF IT."),
    d(16, "RING A CHAPEL BELL THAT HAS BEEN RUNG. AGAIN. AND AGAIN.", "SOMETHING FALLS OUT OF IT."),
    d(17, "READ THIRTY OF THE STONES.", "NOW YOU KNOW ALL THE WORDS."),
];

impl Deed {
    pub fn name(&self) -> &'static str {
        NAMED[usize::from(self.gives) % NAMED.len()].name
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_gives_its_own_and_none_of_them_lies_about() {
        for (i, deed) in DEEDS.iter().enumerate() {
            assert_eq!(usize::from(deed.gives), usize::from(FIRST) + i);
            assert!(NAMED[usize::from(deed.gives)].from.is_none(), "{} can be found", deed.name());
        }
        assert_eq!(usize::from(super::super::gear::given::NIGHT_LOG), usize::from(FIRST) + DEEDS.len());
    }
}
