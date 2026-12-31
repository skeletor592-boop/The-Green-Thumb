//! Several people in one house, as far as the rules go: what somebody at another seat does to it.

use super::{BRIMFUL, Body, Item, MOST_POTS, Play, Plant, Pot, SOIL_FOR_SEED, Tool};
use crate::{coop::{Act, SEAT_SHIFT}, house::House, light::Light};
use glam::Vec3;

impl Play {
    /// Becomes somebody at a seat of another house.
    pub fn visit(&mut self, seat: u8) {
        (self.guest, self.next_id) = (true, (seat as u32) << SEAT_SHIFT);
        // Not all in one spot.
        self.feet.x += seat as f32 * 0.7;
    }

    pub fn body(&self) -> Body {
        Body { feet: self.feet, yaw: self.yaw, pitch: self.pitch, crouched: self.crouched > 0.5, tool: if self.carried.is_some() { Tool::Hands } else { self.tool }, seed_kind: self.seed_kind as u8, pours: self.pours, can: self.can, typing: self.typing, deed: self.deed, deeds: self.deeds, onto: self.onto, turn: self.carried.as_ref().map_or(0.0, |c| c.pot.turn) }
    }

    /// What somebody at another seat carries.
    pub fn held_by(&self, seat: u8) -> Option<Pot> {
        self.lifted.iter().find(|l| l.0 == seat).map(|l| l.1.clone())
    }

    /// Whoever carried it has gone: it stands where it stood.
    pub fn put_back(&mut self, seat: u8, house: &House, light: &Light) {
        while let Some(i) = self.lifted.iter().position(|l| l.0 == seat) {
            let (_, mut pot, from) = self.lifted.remove(i);
            pot.at = self.home_for(pot.kind, from, house);
            self.stand(pot, house, light);
        }
    }

    /// Somebody at another seat did something. What cannot be is left undone, and they will hear
    /// how the house really is.
    pub fn done_by(&mut self, seat: u8, act: Act, house: &House, light: &Light) {
        // A step or two apart, two people may see a place a little differently.
        const NEAR: f32 = 0.1;
        let there = |p: &Self, id: u32| p.pots.iter().position(|x| x.id == id);
        let taken = |p: &Self, id: u32| there(p, id).is_some() || p.lifted.iter().any(|l| l.1.id == id) || p.carried.as_ref().is_some_and(|c| c.pot.id == id);
        let part = |x: f32| if x.is_finite() { x.clamp(0.0, 1.0) } else { 0.0 };
        match act {
            Act::Put { id, kind, at } => {
                if id >> SEAT_SHIFT == seat as u32 && !taken(self, id) && self.pots.len() < MOST_POTS && let Some(at) = self.fits(kind, at, house).ok().filter(|to| to.distance(at) < NEAR) && self.stock.take(Item::Pot(kind)) {
                    self.stand(Pot { id, kind, at, turn: 0.0, soil: 0.0, wet: 0.0, plant: None, light: 0.0, toward: Vec3::Z }, house, light);
                }
            }
            Act::Soil { id, by } => {
                if let Some(p) = self.pots.iter_mut().find(|p| p.id == id && p.plant.is_none()) {
                    let by = part(by).min(1.0 - p.soil).min(self.stock.soil / p.kind.litres());
                    self.stock.soil = (self.stock.soil - by * p.kind.litres()).max(0.0);
                    p.soil += by;
                }
            }
            Act::Water { id, by } => {
                if let Some(p) = self.pots.iter_mut().find(|p| p.id == id) {
                    p.wet = (p.wet + part(by)).min(BRIMFUL);
                }
            }
            Act::Sow { id, species, seed } => {
                // (Soil is told in round numbers.)
                if let Some(p) = self.pots.iter_mut().find(|p| p.id == id && p.plant.is_none() && p.soil > SOIL_FOR_SEED - 0.02) && self.stock.take(Item::Seeds(species)) {
                    p.plant = Some(Plant::new(species, 0.0, seed));
                }
            }
            Act::Lift { id } => {
                if let Some(i) = there(self, id).filter(|_| self.held_by(seat).is_none()) {
                    let pot = self.pots.remove(i);
                    self.lifted.push((seat, pot.clone(), pot.at));
                }
            }
            Act::Down { id, at, turn } => {
                if let Some(i) = self.lifted.iter().position(|l| l.0 == seat && l.1.id == id) {
                    let (_, mut pot, from) = self.lifted.remove(i);
                    pot.turn = turn.rem_euclid(std::f32::consts::TAU);
                    pot.at = self.fits(pot.kind, at, house).ok().filter(|to| to.distance(at) < NEAR).unwrap_or_else(|| self.home_for(pot.kind, from, house));
                    self.stand(pot, house, light);
                }
            }
            Act::Harvest { id } => {
                if let Some(p) = self.pots.iter_mut().find(|p| p.id == id).and_then(|p| p.plant.as_mut()) && let Some((_, back)) = p.ripe() {
                    (p.age, p.told_grown) = (back, false);
                    *self.stock.goods_of(p.species) += 1;
                    self.harvests += 1;
                }
            }
            Act::Remove { id } => {
                if let Some(i) = there(self, id) && self.pots[i].plant.take().is_none() {
                    let pot = self.pots.remove(i);
                    self.stock.add(Item::Pot(pot.kind), 1);
                }
            }
            Act::RestorePot(pot) => {
                if !taken(self, pot.id) && self.pots.len() < MOST_POTS && let Some(at) = self.fits(pot.kind, pot.at, house).ok().filter(|to| to.distance(pot.at) < NEAR) && self.stock.take(Item::Pot(pot.kind)) {
                    self.stand(Pot { at, soil: part(pot.soil), wet: pot.wet.clamp(0.0, BRIMFUL), ..pot }, house, light);
                }
            }
            Act::RestorePlant(id, plant) => {
                if let Some(p) = self.pots.iter_mut().find(|p| p.id == id && p.plant.is_none()) {
                    p.plant = Some(plant);
                }
            }
            Act::PutUp(shelf) => {
                if shelf.id >> SEAT_SHIFT == seat as u32 {
                    self.put_up_as(shelf, house);
                }
            }
            Act::TakeDown { id } => drop(self.take_down_one(id, house)),
            Act::Buy(list) => drop(self.order(list)),
            Act::Open { id } => drop(self.open(id)),
            Act::Sell { id } => drop(self.sell(id)),
            Act::SellGoods(species) => drop(self.sell_goods(species)),
            Act::Lamp(room, on) => {
                self.lamps.retain(|r| *r != room);
                if on && room.lamp().is_some() {
                    self.lamps.push(room);
                }
            }
        }
    }
}
