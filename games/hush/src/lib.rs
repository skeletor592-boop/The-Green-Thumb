//! HUSH: nobody in Lowmarch has dreamed for a year, and there is a stair under the well.
//!
//! * [`data`]: everything there is, as tables: arms, spells, foes, floors, quests, words.
//! * [`sim`]: the rules, which never draw anything and can be played by a test.
//! * [`net`]: friends, and the door they come in by.
//! * [`client`]: what is seen, heard and pressed.
// Colours are written 0x2a_20_16, and some of them end like the name of a number.
#![allow(clippy::mistyped_literal_suffixes)]

//! * [`sound`]: what is heard, made from nothing.
pub mod client;
pub mod data;
pub mod net;
pub mod sim;
pub mod sound;
