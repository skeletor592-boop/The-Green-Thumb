//! What a hand in the floor holds out, once on every floor: one of three things, and it lasts
//! until they are next at home with no place kept below. The deeper they go without stopping,
//! the more of them they carry.

use super::perks::{Perk::*, Perks};

pub struct Boon {
    pub name: &'static str,
    pub about: &'static str,
    pub perks: Perks,
    /// It costs something, and is worth more for it.
    pub bargain: bool,
}

/// How many are held out at once.
pub const HELD_OUT: usize = 3;
/// For each one carried: percent more gold, and percent more learned.
pub const GOLD_EACH: i32 = 6;
pub const LESSON_EACH: i32 = 4;

const fn gift(name: &'static str, perks: Perks, about: &'static str) -> Boon {
    Boon { name, about, perks, bargain: false }
}
const fn bargain(name: &'static str, perks: Perks, about: &'static str) -> Boon {
    Boon { name, about, perks, bargain: true }
}

pub static BOONS: [Boon; 38] = [
    gift("A WARM COIN", &[(Life, 14)], "SOMEBODY HAS BEEN HOLDING IT."),
    gift("A SPLINTER", &[(Might, 7)], "IT GOES IN. YOU ARE STRONGER FOR IT."),
    gift("HER RIBBON'S END", &[(Haste, 6)], "BLUE. FRAYED. QUICK."),
    gift("SECOND SUPPER", &[(Feast, 3)], "IT WAS LEFT OUT FOR YOU."),
    gift("A HELD NOTE", &[(Toll, 4)], "IT HAS NOT STOPPED SINCE THE BELL WAS BROKEN."),
    gift("A CLEAN CUT", &[(Bleed, 3)], "ON THE PALM. IT IS NOT YOUR PALM."),
    gift("PILOT LIGHT", &[(Burn, 3)], "SMALL AND BLUE AND NEVER OUT."),
    gift("SEVENTH SNOW", &[(Chill, 3)], "IT DOES NOT MELT IN YOUR HAND."),
    gift("AN OLD STEP", &[(Nimble, 15), (Clean, 10)], "LEFT, RIGHT, TURN. SOMEBODY DANCED HERE."),
    gift("A HINGE", &[(Shake, 18)], "EVERYTHING HAS ONE."),
    gift("LONG BREATH", &[(Breath, 16), (Lungs, 12)], "IT WAS HELD FOR FORTY YEARS. NOW IT IS YOURS."),
    gift("A QUIET WORD", &[(Lore, 14)], "YOU KNOW WHERE TO PUT IT."),
    gift("A THIMBLE", &[(Armour, 6)], "WORN THIN ON ONE SIDE."),
    gift("KNUCKLEBONES", &[(Execute, 20)], "THROW THEM WHEN THEY ARE DOWN."),
    gift("A SHORT FUSE", &[(Ready, 22)], "NOT MUCH LEFT OF IT."),
    gift("CURTAIN CALL", &[(Craft, 25)], "THEY WILL WANT TO SEE IT AGAIN."),
    gift("A SPARE KEY", &[(Find, 3), (Gold, 20)], "IT OPENS NOTHING. THINGS OPEN ANYWAY."),
    gift("LAST WICK", &[(Oil, 80), (Beacon, 6)], "BURNS LIKE IT KNOWS."),
    gift("PULSE", &[(Mending, 5)], "IT IS STILL GOING."),
    gift("A DROP LEFT", &[(Leech, 1)], "AT THE BOTTOM OF THE CUP."),
    gift("SMALL CHANGE", &[(Sip, 1), (Spirit, 5)], "THEY WILL NOT MISS IT."),
    gift("A HARD LOOK", &[(Parry, 25), (Bulwark, 15)], "IT STOPS THINGS."),
    gift("THEIR OTHER SIDE", &[(Backstab, 30)], "NOBODY EVER SEWS THE BACK AS WELL."),
    gift("A RUNNING JUMP", &[(Stride, 8), (Ease, 8)], "FROM WHEN YOU WERE SMALL."),
    gift("DEAD WEIGHT", &[(Heavy, 18)], "IT WANTS TO GO DOWN."),
    gift("A LIT FUSE", &[(Pyre, 1), (Burn, 1)], "HAND IT TO SOMEBODY ELSE."),
    gift("A TIED LACE", &[(Flow, 1), (Switch, 20)], "TWO LOOPS. PULL."),
    gift("AFTERTASTE", &[(Leftover, 20)], "THE LAST ONE IS STILL IN YOUR MOUTH."),
    bargain("A PINCH OF GLASS", &[(Might, 22), (Armour, -10)], "IN THE BREAD. YOU ATE IT ANYWAY."),
    bargain("SOMEONE'S HEART", &[(Life, 45), (Stride, -6), (Nimble, -10)], "IT IS HEAVY, WITH BOTH OF THEM IN THERE."),
    bargain("A YEAR OFF", &[(Haste, 15), (Life, -18)], "YOU WERE NOT USING IT."),
    bargain("NOTHING TO DRINK", &[(Feast, 7), (Tonic, -40)], "YOU WILL HAVE TO GET IT FROM THEM."),
    bargain("THE DEBT", &[(Gold, 100), (Life, -12)], "SIGN THERE. AND THERE."),
    bargain("AN EMPTY HEAD", &[(Craft, 40), (Ready, 30), (Spirit, -10)], "ONE THING IN IT, AND THAT ONE LOUD."),
    bargain("DEAF IN ONE EAR", &[(Shake, 35), (Heavy, 15), (Parry, -30)], "THE LOUD ONE GOES IN, THOUGH."),
    bargain("OPEN WRISTS", &[(Leech, 3), (Mending, -4), (Bleed, 2)], "IT GOES BOTH WAYS."),
    bargain("NO LAMP", &[(Blackheart, 1), (Oil, -50)], "THEY SEE YOU ANYWAY."),
    bargain("ALL OF IT, NOW", &[(Rhythm, 1), (Might, 8), (Life, -20)], "DO NOT LET IT STOP."),
];

/// What is held out: never what is carried already, and the last of the three a bargain as
/// often as not.
pub fn held_out(carried: &[u8], rng: &mut oz_core::rng::Rng) -> [u8; HELD_OUT] {
    let mut three = [0; HELD_OUT];
    for i in 0..HELD_OUT {
        let bargains = i + 1 == HELD_OUT && rng.chance(0.6);
        let fit = |held: bool| -> Vec<u8> {
            (0..BOONS.len() as u8).filter(|b| !three[..i].contains(b) && (held || !carried.contains(b)) && BOONS[usize::from(*b)].bargain == bargains).collect()
        };
        let fresh = fit(false);
        let from = if fresh.is_empty() { fit(true) } else { fresh };
        three[i] = rng.pick(&from).copied().unwrap_or(0);
    }
    three
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_different_things_are_held_out_and_none_that_is_carried() {
        let mut rng = oz_core::rng::Rng::new(3);
        let mut carried = Vec::new();
        for _ in 0..24 {
            let three = held_out(&carried, &mut rng);
            assert!(three[0] != three[1] && three[1] != three[2] && three[0] != three[2]);
            assert!(three.iter().all(|b| !carried.contains(b)));
            carried.push(three[0]);
        }
        // Whoever has had them all is not left with nothing.
        held_out(&(0..BOONS.len() as u8).collect::<Vec<_>>(), &mut rng);
    }

    #[test]
    fn a_bargain_costs_something_and_a_gift_does_not() {
        for b in &BOONS {
            assert_eq!(b.perks.iter().any(|(_, n)| *n < 0), b.bargain, "{}", b.name);
        }
    }
}
