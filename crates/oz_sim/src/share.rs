//! Giving custom games and forged maps to each other.
//!
//! A [`Creation`] is a game's rules, a forged map, or both together. It travels three ways:
//! picked in the lobby by anyone ([`crate::state::CustomOrder::Bring`]), sent to everyone
//! there ([`ShareOrder::Send`]; whoever joins later gets it too), or as text ([`Creation::code`])
//! through any chat, with nobody online. Every way in goes through [`Creation::sane`].

use crate::{
    custom::Variant,
    net::NetLink,
    state::{CommandEvent, FxEvent, MatchState, PlayerCommand, Rules},
};
use bevy::prelude::*;
use oz_core::{
    forge::{ForgeMap, file},
    synth::Sfx,
};
use oz_net::PeerId;
use serde::{Deserialize, Serialize};
use std::{collections::{HashMap, VecDeque}, sync::Arc};

/// How a code starts and ends, so it is found in the middle of a chat message.
const CODE: &str = "OZG1.";
const CODE_END: char = '.';
/// The line between a game's rules and its map.
const MAP_LINE: &str = "[map]";
/// Text longer than this is not one of ours (and never unpacked further).
const LONGEST: usize = 500_000;
/// Gifts the host keeps for whoever joins later.
const SHELF: usize = 12;
/// Seconds between two gifts of one player.
const EVERY: f32 = 2.0;

/// Something a player made: rules, a map, or a game with its map.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Creation {
    pub game: Option<Variant>,
    pub map: Option<ForgeMap>,
}

impl Creation {
    pub fn game(variant: Variant) -> Self {
        Self { game: Some(variant), map: None }
    }

    pub fn map(map: ForgeMap) -> Self {
        Self { game: None, map: Some(map) }
    }

    /// What is picked in a lobby or being played.
    pub fn of(rules: &Rules) -> Self {
        Self { game: rules.custom.clone(), map: rules.forge.as_deref().cloned() }
    }

    pub fn is_empty(&self) -> bool {
        self.game.is_none() && self.map.is_none()
    }

    /// Safe to use, whoever it came from. `None` when nothing is in it.
    pub fn sane(self) -> Option<Self> {
        let out = Self { game: self.game.map(Variant::sane), map: self.map.map(ForgeMap::sane) };
        (!out.is_empty()).then_some(out)
    }

    pub fn title(&self) -> String {
        match (&self.game, &self.map) {
            (Some(game), Some(map)) => format!("{} ON {}", game.name, map.name),
            (Some(game), None) => game.name.clone(),
            (None, Some(map)) => map.name.clone(),
            (None, None) => String::new(),
        }
    }

    /// What it is, in a word or two.
    pub fn kind(&self) -> &'static str {
        match (&self.game, &self.map) {
            (Some(_), Some(_)) => "GAME AND MAP",
            (Some(_), None) => "GAME",
            _ => "MAP",
        }
    }

    pub fn to_text(&self) -> String {
        let mut out = self.game.as_ref().map_or(String::new(), Variant::to_text);
        if let Some(map) = &self.map {
            if !out.is_empty() {
                out += &format!("{MAP_LINE}\n");
            }
            out += &file::write(map);
        }
        out
    }

    /// Reads [`Self::to_text`], or a file with only a map or only rules in it.
    pub fn from_text(text: &str) -> Option<Self> {
        if text.len() > LONGEST {
            return None;
        }
        if let Some(map) = file::read(text) {
            return Self::map(map).sane();
        }
        let (rules, map) = match text.split_once(&format!("\n{MAP_LINE}\n")) {
            Some((rules, map)) => (rules, file::read(map)),
            None => (text, None),
        };
        Self { game: Some(Variant::from_text(rules)?), map }.sane()
    }

    /// As one word of text to paste into a chat.
    pub fn code(&self) -> String {
        let packed = miniz_oxide::deflate::compress_to_vec_zlib(self.to_text().as_bytes(), 9);
        format!("{CODE}{}{CODE_END}", encode(&packed))
    }

    /// Reads a code anywhere in what was pasted (line breaks and all), or the text of a file.
    pub fn from_pasted(text: &str) -> Option<Self> {
        let text = text.trim();
        let Some((_, rest)) = text.split_once(CODE) else { return Self::from_text(&text.replace('\r', "")) };
        let code: String = rest.split_once(CODE_END)?.0.chars().filter(|c| !c.is_whitespace()).collect();
        // (The packing carries a checksum: a code with a piece missing is refused.)
        let bytes = miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(&decode(&code)?, LONGEST).ok()?;
        Self::from_text(std::str::from_utf8(&bytes).ok()?)
    }
}

/// The 64 signs that pass through every chat unharmed.
const SIGNS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

fn encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 4 / 3 + 3);
    for three in bytes.chunks(3) {
        let bits = three.iter().enumerate().fold(0u32, |sum, (i, b)| sum | (*b as u32) << (16 - 8 * i));
        for i in 0..=three.len() {
            out.push(SIGNS[(bits >> (18 - 6 * i)) as usize & 63] as char);
        }
    }
    out
}

fn decode(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    for four in text.as_bytes().chunks(4) {
        let mut bits = 0u32;
        for (i, sign) in four.iter().enumerate() {
            bits |= (SIGNS.iter().position(|s| s == sign)? as u32) << (18 - 6 * i);
        }
        out.extend_from_slice(&bits.to_be_bytes()[1..four.len()]);
    }
    Some(out)
}

/// What a player asks the host for.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ShareOrder {
    /// Give this to everyone here.
    Send(Creation),
    /// The game and map that are picked, to keep (guests only know the map's name until the
    /// match loads).
    Ask,
}

/// Something arrived for the player at this machine.
#[derive(Message, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Gift {
    pub from: String,
    pub what: Creation,
    /// Asked for with [`ShareOrder::Ask`]: it goes onto the page that waits for it.
    pub asked: bool,
}

/// The host's copy of everything sent in this lobby. It stays with the connection, so it
/// outlasts every change of map.
#[derive(Default)]
pub struct Shelf {
    /// Number, who sent it (`None`: the host), and what.
    gifts: VecDeque<(u32, Option<PeerId>, Gift)>,
    count: u32,
    /// The last number each guest was given.
    given: HashMap<PeerId, u32>,
}

impl Shelf {
    fn put(&mut self, by: Option<PeerId>, gift: Gift) {
        self.gifts.retain(|(.., old)| old.what != gift.what);
        self.count += 1;
        self.gifts.push_back((self.count, by, gift));
        while self.gifts.len() > SHELF {
            self.gifts.pop_front();
        }
    }

    /// What this guest has not been given yet.
    fn due(&mut self, peer: PeerId) -> Vec<Gift> {
        let last = self.given.insert(peer, self.count).unwrap_or(0);
        self.gifts.iter().filter(|(number, by, _)| *number > last && *by != Some(peer)).map(|(.., gift)| gift.clone()).collect()
    }
}

/// Authority: hands gifts round, to newcomers too.
pub fn hand_round(
    time: Res<Time<Real>>,
    mut orders: MessageReader<CommandEvent>,
    rules: Res<Rules>,
    state: Res<MatchState>,
    forged: Option<Res<crate::forge::Forged>>,
    mut link: ResMut<NetLink>,
    mut gifts: MessageWriter<Gift>,
    mut fx: MessageWriter<FxEvent>,
    mut last: Local<HashMap<u8, f32>>,
) {
    let now = time.elapsed_secs();
    for order in orders.read() {
        let PlayerCommand::Share(wish) = &order.command else { continue };
        let by = order.player;
        let NetLink::Host(host) = link.bypass_change_detection() else {
            fx.write(FxEvent::tell(by, "NOBODY ELSE IS HERE. COPY IT AS A CODE INSTEAD."));
            continue;
        };
        let peer = host.peer_of(by);
        match wish {
            ShareOrder::Send(what) => {
                if last.get(&by).is_some_and(|at| (0.0..EVERY).contains(&(now - at))) {
                    fx.write(FxEvent::tell(by, "ONE AT A TIME: TRY AGAIN IN A MOMENT"));
                    continue;
                }
                let Some(what) = what.clone().sane() else { continue };
                last.insert(by, now);
                let from = host.name_of(by).or_else(|| state.roster.iter().find(|r| r.id == by).map(|r| r.name.clone())).unwrap_or_else(|| "A FRIEND".into());
                let title = what.title();
                let gift = Gift { from, what, asked: false };
                host.shelf.put(peer, gift.clone());
                if peer.is_some() {
                    gifts.write(gift);
                }
                fx.write(FxEvent::tell(by, format!("{title} SENT TO EVERYONE HERE")));
                fx.write(FxEvent::Cue { to: by, sfx: Sfx::UiAccept });
            }
            ShareOrder::Ask => {
                let Some(peer) = peer else { continue };
                if last.get(&by).is_some_and(|at| (0.0..EVERY).contains(&(now - at))) {
                    continue;
                }
                last.insert(by, now);
                let mut what = Creation::of(state.selected_rules(&rules));
                if let Some(forged) = &forged {
                    what.map = Some(forged.map.clone());
                }
                if !what.is_empty() {
                    host.send_gift(peer, Gift { from: String::new(), what, asked: true });
                }
            }
        }
    }
    if let NetLink::Host(host) = link.bypass_change_detection() {
        let here = host.everyone();
        host.shelf.given.retain(|peer, _| here.contains(peer));
        for peer in here {
            for gift in host.shelf.due(peer) {
                host.send_gift(peer, gift);
            }
        }
    }
}

/// Guests: what came in from the host.
pub fn take_gifts(mut link: ResMut<NetLink>, mut gifts: MessageWriter<Gift>) {
    if let NetLink::Client(link) = link.bypass_change_detection() {
        for gift in link.gifts.drain(..) {
            if let Some(what) = gift.what.sane() {
                gifts.write(Gift { from: crate::versus::clean_name(&gift.from), what, asked: gift.asked });
            }
        }
    }
}

/// The rules with this game, and on this map, if it brings one.
pub fn put_on(what: Creation, rules: &mut Rules) {
    if let Some(game) = what.game {
        game.apply(rules);
    }
    if let Some(map) = what.map {
        rules.recipe = map.recipe;
        rules.map = 0;
        rules.forge = Some(Arc::new(map));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::custom::{Game, Opt};
    use oz_core::forge::starters::starters;

    fn made() -> Creation {
        let mut game = Variant::of(Game::Flag);
        game.name = "LOW FLAGS".into();
        game.step(Opt::Gravity, -1);
        Creation { game: Some(game), map: Some(starters().remove(0)) }
    }

    #[test]
    fn a_code_brings_everything_across() {
        for what in [made(), Creation { map: None, ..made() }, Creation { game: None, ..made() }] {
            let what = what.sane().unwrap();
            let read = Creation::from_pasted(&what.code()).expect("reads back");
            assert_eq!((read.title(), read.game.clone()), (what.title(), what.game.clone()));
            assert_eq!(read.to_text(), what.to_text());
            assert_eq!(Creation::from_pasted(&what.to_text()).unwrap().to_text(), what.to_text(), "a file's text will do");
        }
    }

    #[test]
    fn codes_stay_short() {
        // Rules fit any chat; a map with a hundred objects fits most.
        assert!(Creation { map: None, ..made() }.code().len() < 400);
        for map in starters() {
            let (name, count, long) = (map.name.clone(), map.objects.len(), Creation::map(map).code().len());
            println!("{name}: {count} objects, {long} signs");
            assert!(long < 40 * count + 400, "{name}: {long}");
        }
    }

    #[test]
    fn a_code_survives_a_chat() {
        let what = made();
        let code = what.code();
        let (a, b) = code.split_at(70);
        let read = Creation::from_pasted(&format!("Sam: try this!\r\n> {a}\r\n{b} good fun, no?")).expect("found in the message");
        assert_eq!(read.title(), what.title());
    }

    #[test]
    fn broken_codes_are_refused() {
        let code = made().code();
        let bad = [String::new(), "hello".into(), "OZG1.".into(), "OZG1..".into(), code[..code.len() / 2].into(), format!("{}.", &code[..code.len() / 2]), code.replacen(&code[40..44], "AAAA", 1), format!("OZG1.{}.", "A".repeat(300))];
        for (i, text) in bad.iter().enumerate() {
            assert!(Creation::from_pasted(text).is_none(), "{i}");
        }
        // Small to send, enormous unpacked.
        let bomb = miniz_oxide::deflate::compress_to_vec_zlib(&vec![b'#'; 40_000_000], 9);
        assert!(Creation::from_pasted(&format!("{CODE}{}{CODE_END}", encode(&bomb))).is_none());
    }

    #[test]
    fn any_bytes_encode_and_decode() {
        for n in 0..70u8 {
            let bytes: Vec<u8> = (0..n).map(|i| i.wrapping_mul(37) ^ n).collect();
            assert_eq!(decode(&encode(&bytes)), Some(bytes));
        }
    }
}
