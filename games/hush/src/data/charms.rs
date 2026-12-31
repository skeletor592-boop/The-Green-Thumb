//! Charms: small things worn on a string. Three at a time. Most of them want something back.

use super::perks::{Perk::*, Perks};

pub struct Charm {
    pub name: &'static str,
    pub about: &'static str,
    pub perks: Perks,
    /// The region it turns up in, or none if someone gives it.
    pub from: Option<u8>,
}

const fn c(name: &'static str, from: Option<u8>, perks: Perks, about: &'static str) -> Charm {
    Charm { name, about, perks, from }
}

pub mod given {
    pub const LOCKET: u8 = 20;
    pub const BABYS_BELL: u8 = 21;
    pub const CHECKMATE: u8 = 22;
    pub const RIBBON: u8 = 23;
}

pub static CHARMS: [Charm; 36] = [
    c("MILK TOOTH", Some(1), &[(Life, 15), (Mending, 2)], "SMALL. NOT YOURS. WARM."),
    c("SOMEBODY'S THUMB", Some(1), &[(Parry, 25)], "IT POINTS AT WHATEVER IS ABOUT TO HAPPEN."),
    c("BONE WHISTLE", Some(1), &[(Riposte, 30)], "NO SOUND COMES OUT. SOMETHING STILL ANSWERS."),
    c("DROWNED PENNY", Some(2), &[(Gold, 60), (Magnet, 1), (Life, -8)], "HEADS ON BOTH SIDES. THEY ARE NOT THE SAME HEAD."),
    c("EEL SKIN", Some(2), &[(Nimble, 22)], "NOTHING HAS EVER HELD IT TWICE."),
    c("A SMALL WET CANDLE", Some(2), &[(Lastlight, 1), (Oil, 30)], "IT DOES NOT KNOW IT IS OUT."),
    c("MAINSPRING", Some(3), &[(Haste, 12), (Lungs, -15)], "WOUND TIGHT. SO ARE YOU."),
    c("THE NINTH MINUTE", Some(3), &[(Longshadow, 1), (Clean, 10)], "SOMEBODY LEFT EARLY. THIS IS WHAT WAS LEFT OVER."),
    c("BRASS EYELID", Some(3), &[(Mirror, 1)], "IT BLINKS SO YOU DO NOT HAVE TO."),
    c("MOTH IN AMBER", Some(4), &[(NightEye, 1), (Lore, 10)], "ONCE A NIGHT IT TURNS ROUND."),
    c("OWL PELLET", Some(4), &[(Backstab, 35), (Softfoot, 1)], "THERE IS A RING IN IT. THERE IS A FINGER IN THE RING."),
    c("GREEN STICK", Some(4), &[(Mending, 8)], "STILL TRYING."),
    c("CLINKER", Some(5), &[(Burn, 4), (Wildfire, 1)], "THE LAST COAL OF A FIRE THAT ATE A STREET."),
    c("FOUNDER'S THIMBLE", Some(5), &[(Quake, 1), (Shake, 15)], "HE WORE IT TO TEST THE METAL. ONCE."),
    c("DOOR KEY", Some(6), &[(Secrets, 1), (Find, 2)], "FOR YOUR OWN FRONT DOOR. YOU NEVER HAD ONE CUT."),
    c("SPARE FACE", Some(6), &[(Echo, 1), (Life, -15)], "SMILES WHEN YOU DO. A LITTLE AFTER."),
    c("SALT TEAR", Some(7), &[(Wrath, 1), (Thrift, 10)], "IT NEVER DRIES. IT NEVER FALLS."),
    c("HYMN, PAGE 40", Some(7), &[(Coda, 2), (Knellborn, 1)], "THE VERSE THEY SKIPPED."),
    c("FRAYED END", Some(8), &[(SecondWind, 1), (Glass, 1)], "ONE THREAD. IT HAS HELD SO FAR."),
    c("A PIECE OF QUIET", Some(9), &[(Stillness, 1), (Shake, 30), (Spirit, 10)], "PUT IT TO YOUR EAR. THAT IS HOW BIG IT IS."),
    c("SILVER LOCKET", None, &[(SecondWind, 1), (Life, 10)], "TWO FACES IN IT. SHE GAVE IT BACK TO YOU. SHE SAID SHE KNOWS THEM BY HEART."),
    c("BABY'S BELL", None, &[(Toll, 5), (Mending, 5)], "IT IS THE ONLY BELL IN LOWMARCH THAT NEVER TOOK ANYTHING."),
    c("WHITE KING", None, &[(Rhythm, 1), (Clean, 15), (Parry, 15)], "VEX TIPPED IT OVER FOR YOU. GENTLY."),
    c("BLUE RIBBON", None, &[(Life, 25), (Spirit, 8), (Lastlight, 1)], "HESK DOES NOT KNOW WHOSE IT WAS. HESK HAS KEPT IT FORTY YEARS."),
    // Found later.
    c("CROOKED FINGER", Some(1), &[(Grudge, 25)], "IT HAS SOMEONE IN MIND."),
    c("TWO SPOONS", Some(1), &[(Kin, 18), (Shoulder, 1)], "ONE INSIDE THE OTHER. THEY WERE FOUND LIKE THAT."),
    c("PEARL OF BATHWATER", Some(2), &[(Spirit, 12), (Chill, 2)], "DO NOT HOLD IT TO THE LIGHT. SHE WILL THINK IT IS MORNING."),
    c("ESCAPEMENT", Some(3), &[(Ninth, 1)], "TICK. TICK. TICK. TICK. TICK. TICK. TICK. TICK."),
    c("SOMETHING'S VELVET", Some(4), &[(Stride, 10), (Clean, 12)], "SHED IN SPRING. THERE IS NO SPRING HERE."),
    c("A CUP OF BRONZE", Some(5), &[(Marrow, 10), (Might, 6)], "STILL LIQUID. IT DOES NOT BURN YOU. YOU WISH IT WOULD."),
    c("HAT PIN", Some(6), &[(Execute, 25), (Bleed, 2)], "SHE WAS NEVER ONCE FRIGHTENED ON A TRAIN."),
    c("PAPER CROWN", Some(6), &[(Lesson, 30), (Armour, -5)], "IT IS SOMEBODY'S BIRTHDAY. IT HAS BEEN FOR SOME TIME."),
    c("STOPPED PIPE", Some(7), &[(Quicktongue, 20), (Twin, 1), (Spirit, -5)], "PUT YOUR THUMB OVER THE END AND FEEL IT TRY."),
    c("SLIPKNOT", Some(8), &[(Unheld, 1), (Nimble, 15)], "THE ONE THAT WAS TIED WRONG. ON PURPOSE."),
    c("EVERYONE'S TEETH", Some(9), &[(Leech, 2), (Feast, 5), (Tonic, -30)], "THEY FIT TOGETHER. THAT IS THE WORST THING ABOUT THEM."),
    c("BEDTIME CANDLE", Some(9), &[(Blaze, 1), (Oil, 40)], "ONE MORE PAGE."),
];
