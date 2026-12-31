//! The house as text, for a save file, and back again.

use super::{BRIMFUL, FAR_CORNER, MARGIN, MOST_POTS, Play, Plant, Pot};
use crate::{house::{House, Room}, light::Light, plants::{PotKind, Species}, shelves::{Shelf, ShelfKind}, stock::{Item, List, MOST_KEPT, MOST_PARCELS, Parcel, Stock}};
use glam::Vec3;

impl Play {
    /// Everything worth keeping, as text.
    pub fn save(&self) -> String {
        let mut out = format!("version=2\ntime={}\ncan={}\nharvests={}\nat={},{},{},{}\n", self.time, self.can, self.harvests, self.feet.x, self.feet.z, self.yaw, self.pitch);
        for r in &self.lamps {
            out += &format!("lamp={}\n", Room::ALL.iter().position(|x| x == r).unwrap_or(0));
        }
        out += &self.keep_stock();
        // (Before the pots, which may stand on them.)
        for s in &self.shelves {
            out += &format!("shelf={},{},{},{},{}\n", s.kind.def().id, s.at.x, s.at.y, s.at.z, s.turn);
        }
        // What is carried goes back to where it was.
        let carried = self.carried.as_ref().map(|c| Pot { at: c.from, ..c.pot.clone() });
        let lifted: Vec<Pot> = self.lifted.iter().map(|(_, pot, from)| Pot { at: *from, ..pot.clone() }).collect();
        for p in self.pots.iter().chain(&carried).chain(&lifted) {
            let kind = PotKind::ALL.iter().position(|k| *k == p.kind).unwrap_or(0);
            out += &format!("pot={kind},{},{},{},{},{}", p.at.x, p.at.y, p.at.z, p.soil, p.wet);
            if let Some(x) = &p.plant {
                out += &format!(",{},{},{},{},{},{}", x.species.def().id, x.age, x.health, x.leggy, x.seed, x.dead as u8);
            }
            out.push('\n');
            if p.turn != 0.0 {
                out += &format!("turned={}\n", p.turn);
            }
        }
        out
    }

    /// Reads that again. What is odd in it is left out.
    pub fn load(text: &str, house: &House, light: &Light) -> Option<Self> {
        let mut lines = text.lines().filter_map(|l| l.split_once('='));
        // (The first version knew nothing of money: those houses begin with what a new one has.)
        let kept_stock = match lines.next() {
            Some(("version", "1")) => false,
            Some(("version", "2")) => true,
            _ => return None,
        };
        let mut p = Self::new(house, light);
        p.pots.clear();
        p.shelves.clear();
        p.rebuild();
        if kept_stock {
            p.stock = Stock::EMPTY;
        }
        let number = |s: &str| s.parse::<f32>().ok().filter(|x| x.is_finite());
        for (key, value) in lines {
            let parts: Vec<&str> = value.split(',').collect();
            let all: Vec<f32> = parts.iter().map_while(|s| number(s)).collect();
            match (key, all.as_slice()) {
                ("time", [t]) => p.time = t.max(1.0),
                ("can", [c]) => p.can = c.clamp(0.0, 1.0),
                ("harvests", [n]) => p.harvests = *n as u32,
                ("at", [x, z, yaw, pitch]) => (p.feet, p.yaw, p.pitch) = (Vec3::new(x.clamp(MARGIN, FAR_CORNER.x), 0.0, z.clamp(MARGIN, FAR_CORNER.y)), *yaw, pitch.clamp(-1.5, 1.5)),
                ("lamp", [n]) => p.lamps.extend(Room::ALL.get(*n as usize).filter(|r| r.lamp().is_some())),
                ("pot", [kind, x, y, z, soil, wet]) if p.pots.len() < MOST_POTS => {
                    let Some(kind) = PotKind::ALL.get(*kind as usize) else { continue };
                    let mut pot = p.fresh(*kind, Vec3::new(*x, *y, *z));
                    (pot.soil, pot.wet) = (soil.clamp(0.0, 1.0), wet.clamp(0.0, BRIMFUL));
                    if let [_, _, _, _, _, _, id, age, health, leggy, seed, dead] = parts.as_slice() {
                        let whole = |s: &str| number(s).map(|x| x.clamp(0.0, 1.0));
                        if let (Some(species), Some(age), Some(health), Some(leggy), Ok(seed)) = (Species::by_id(id), whole(age), whole(health), whole(leggy), seed.parse()) {
                            pot.plant = Some(Plant { health, leggy, dead: *dead == "1", ..Plant::new(species, age, seed) });
                        }
                    }
                    if pot.kind.hangs() {
                        p.hook_for(pot.at, house);
                    }
                    // The furniture may have been moved since.
                    pot.at = p.home_for(pot.kind, pot.at, house);
                    p.stand(pot, house, light);
                }
                // (Of the pot before it.)
                ("turned", [turn]) => {
                    if let Some(pot) = p.pots.last_mut() {
                        pot.turn = turn.rem_euclid(std::f32::consts::TAU);
                    }
                }
                ("shelf", _) => {
                    if let [id, place @ ..] = parts.as_slice()
                        && let (Some(kind), [Some(x), Some(y), Some(z), Some(turn)]) = (ShelfKind::by_id(id), [0, 1, 2, 3].map(|i| place.get(i).and_then(|s| number(s))))
                    {
                        p.next_id += 1;
                        let shelf = Shelf { id: p.next_id, kind, at: Vec3::new(x, y, z), turn: turn as u8 % 4 };
                        // Where the house has changed since, it goes back to the storage room.
                        if !p.stand_shelf(shelf, house) {
                            p.stock.add(Item::Shelf(kind), 1);
                        }
                    }
                }
                _ => p.recall_stock(key, value),
            }
        }
        Some(p)
    }

    fn keep_stock(&self) -> String {
        let s = &self.stock;
        let mut out = format!("money={}\nsoil={}\n", s.money, s.soil);
        for item in Item::all().filter(|i| *i != Item::Soil && s.count(*i) > 0) {
            out += &format!("has={},{}\n", word(item), s.count(item));
        }
        for (species, n) in Species::ALL.iter().zip(&s.goods).filter(|x| *x.1 > 0) {
            out += &format!("goods={},{n}\n", species.def().id);
        }
        // One that is being opened is empty already.
        for p in self.parcels.iter().filter(|p| p.open.is_none()) {
            out += &format!("parcel={}", p.due);
            for (item, n) in &p.holds {
                out += &format!(",{},{n}", word(*item));
            }
            out.push('\n');
        }
        out
    }

    fn recall_stock(&mut self, key: &str, value: &str) {
        let of = |text: &str| Item::all().find(|i| word(*i) == text);
        let pair = value.split_once(',').and_then(|(what, n)| Some((what, n.parse::<u16>().ok()?.min(MOST_KEPT))));
        match (key, pair) {
            ("money", _) => self.stock.money = value.parse().unwrap_or(0),
            ("soil", _) => self.stock.soil = value.parse().unwrap_or(0.0),
            ("has", Some((what, n))) => {
                if let Some(item) = of(what) {
                    self.stock.add(item, n);
                }
            }
            ("goods", Some((what, n))) => {
                if let Some(species) = Species::by_id(what) {
                    *self.stock.goods_of(species) = n;
                }
            }
            ("parcel", _) if self.parcels.len() < MOST_PARCELS => {
                let mut parts = value.split(',');
                let due = parts.next().and_then(|s| s.parse::<f32>().ok()).filter(|x| x.is_finite()).unwrap_or(0.0);
                let rest: Vec<&str> = parts.collect();
                let holds: List = rest.chunks_exact(2).filter_map(|c| Some((of(c[0])?, c[1].parse().ok()?))).collect();
                if !holds.is_empty() {
                    self.next_id += 1;
                    self.parcels.push(Parcel { id: self.next_id, due, slot: None, open: None, holds });
                }
            }
            _ => {}
        }
        self.stock = self.stock.clone().sane();
    }
}

/// What a thing is called in a save. Never change one.
fn word(item: Item) -> String {
    match item {
        Item::Seeds(s) => format!("seed-{}", s.def().id),
        Item::Pot(k) => format!("pot-{}", PotKind::ALL.iter().position(|x| *x == k).unwrap_or(0)),
        Item::Soil => "soil".into(),
        Item::Shelf(k) => format!("shelf-{}", k.def().id),
    }
}
