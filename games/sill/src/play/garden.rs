//! What grows in the earth: beds, and trees that are planted out of their pots.

use super::{Act, BESIDE_STONES, Deed, FRESH_EARTH, Ghost, Heard, Item, Play, Pot, REACH, Wish, rounded};
use crate::{house::{House, LOW, Site}, light::Light, plants::{PotKind, SAPLING}, shelves::{Shelf, Soil}};
use glam::Vec3;

impl Pot {
    /// Whether a tree in it has grown as large as it can in there.
    pub fn outgrown(&self) -> bool {
        !self.kind.in_earth() && self.plant.as_ref().is_some_and(|p| !p.dead && p.species.is_tree() && p.age >= SAPLING)
    }

    /// Whether there is earth enough for a whole tree, and no roof over it.
    pub(super) fn has_room(&self) -> bool {
        self.kind.in_earth() && !Site::at(self.at).covers(self.at)
    }
}

impl Play {
    /// Puts up the beds that belong to the houses, wherever nothing else stands.
    pub(crate) fn lay_gardens(&mut self, house: &House) {
        for (kind, at, turn) in Site::ALL.into_iter().flat_map(crate::house::garden::beds) {
            self.next_id += 1;
            self.stand_shelf(Shelf { id: self.next_id, kind, at, turn, tank: 0.0 }, house);
        }
    }

    /// How old what grows in a pot or in the earth can get there, 0 to 1. Only trees need so much room: in a pot they
    /// stay saplings, and close to the side of a bed they stop where their roots would come through the boards.
    pub(crate) fn grows_to(&self, pot: &Pot) -> f32 {
        if pot.plant.as_ref().is_none_or(|p| !p.species.is_tree()) {
            return 1.0;
        }
        if pot.has_room() { self.root_room(pot.at) } else { SAPLING }
    }

    /// The same for a tree in the earth at a place.
    fn root_room(&self, at: Vec3) -> f32 {
        /// Metres from the trunk of a sapling to the boards, and from that of a whole tree.
        const SMALL: f32 = 0.1;
        const WHOLE: f32 = 0.27;
        /// As in all the beds.
        const BOARDS: f32 = 0.05;
        // (In the lawn there is always room.)
        let Some(soil) = self.soil_at(at, 0.0) else { return 1.0 };
        let part = ((soil.to_side(at) - BOARDS - SMALL) / (WHOLE - SMALL)).clamp(0.0, 1.0);
        SAPLING + (1.0 - SAPLING) * part
    }

    /// Whether a tree in a bed has grown as large as the nearest side of it allows.
    pub(crate) fn is_cramped(&self, pot: &Pot) -> bool {
        const NEARLY: f32 = 0.01;
        let most = self.grows_to(pot);
        pot.has_room() && most < 1.0 && pot.plant.as_ref().is_some_and(|p| !p.dead && p.age < 1.0 && p.age >= most - NEARLY)
    }

    /// The bed with so much soil around a place.
    pub(super) fn soil_at(&self, at: Vec3, around: f32) -> Option<Soil> {
        self.shelves.iter().filter_map(|s| s.soil()).find(|s| s.holds(at, around))
    }

    /// Whether so much around a place is all earth to sow in, of a bed.
    pub(super) fn bedded(&self, at: Vec3, around: f32) -> bool {
        self.soil_at(at, around).is_some()
    }

    /// Whether a tree can take root there: in a bed or in the lawn, under the sky.
    fn takes_root(&self, at: Vec3, house: &House) -> bool {
        const LEVEL: f32 = 0.05;
        let lawn = !House::indoors(at) && !house.paved(at) && (at.y - LOW).abs() < LEVEL;
        !Site::at(at).covers(at) && (lawn || self.bedded(at, 0.0))
    }

    /// Whether a place is fit for the kinds that grow in the earth, or why not.
    pub(super) fn earth_fits(&self, kind: PotKind, at: Vec3, house: &House) -> Result<(), &'static str> {
        match kind {
            PotKind::Ground if !self.bedded(at, BESIDE_STONES.min(0.05)) => Err("SOW IN A BED OR IN A POT"),
            PotKind::Tree if !self.takes_root(at, house) => Err("PLANT IT IN A BED OR IN THE LAWN"),
            _ => Ok(()),
        }
    }

    /// A tree that is carried out to the lawn or a bed is planted there. False if nothing of that is so.
    pub(super) fn plant_out(&mut self, w: &Wish, house: &House, light: &Light) -> bool {
        let Some(species) = self.carried.as_ref().filter(|c| c.pot.outgrown()).and_then(|c| c.pot.plant.as_ref()).map(|p| p.species) else { return false };
        let hit = self.cast(house, self.eye(), self.ahead(), REACH + 0.4).filter(|h| h.normal.y > 0.5);
        let Some(at) = hit.map(|h| Self::level(h.at, house)).filter(|at| self.takes_root(*at, house)) else { return false };
        let (kind, name) = (PotKind::Tree, species.def().name);
        let at = if w.snap { self.in_row(kind, at, house) } else { at };
        let place = self.stands(kind, at, w.snap, house);
        self.ghost = Some(Ghost { kind, at: place.unwrap_or(at), turn: 0.0, fits: place.is_ok() });
        let cramped = place.is_ok_and(|at| self.root_room(at) < 1.0);
        self.hint = place.map_or_else(String::from, |_| if cramped { "SO CLOSE TO THE SIDE IT WILL STAY SMALL".into() } else { format!("PLANT THE {name} HERE") });
        if !w.used {
            return true;
        }
        let (Ok(at), Some(c)) = (place, self.carried.take_if(|_| place.is_ok())) else {
            self.heard.push(Heard::Refuse);
            return true;
        };
        self.acts.push(Act::Root { id: c.pot.id, at: rounded(at) });
        self.root(c.pot, at, house, light);
        self.heard.push(Heard::Thud);
        self.does(Deed::Set, at);
        self.tell(if cramped { format!("THE {name} HAS LITTLE ROOM FOR ITS ROOTS: IT WILL STAY SMALL HERE") } else { format!("THE {name} CAN GROW TALL NOW. ITS POT IS IN THE STORAGE ROOM") });
        true
    }

    /// Takes a tree out of its pot and sets it into the earth.
    pub(super) fn root(&mut self, pot: Pot, at: Vec3, house: &House, light: &Light) {
        self.stock.add(Item::Pot(pot.kind), 1);
        self.stand(Pot { at, kind: PotKind::Tree, soil: 1.0, wet: pot.wet.max(FRESH_EARTH), ..pot }, house, light);
    }
}
