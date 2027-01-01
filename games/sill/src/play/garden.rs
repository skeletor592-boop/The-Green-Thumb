//! What grows in the earth: beds of the yard, raised beds, and trees that are planted out of their pots.

use super::{Act, BESIDE_STONES, Deed, FRESH_EARTH, Ghost, Heard, Item, Play, Pot, REACH, Wish, rounded};
use crate::{house::{House, LOW, Site}, light::Light, plants::{PotKind, SAPLING}};
use glam::Vec3;

impl Pot {
    /// Whether a tree in it has grown as large as it can in there.
    pub fn outgrown(&self) -> bool {
        !self.kind.in_earth() && self.plant.as_ref().is_some_and(|p| !p.dead && p.species.is_tree() && p.age >= SAPLING)
    }

    /// Whether there is room for a whole tree: in the earth, and no roof over it.
    pub(super) fn has_room(&self) -> bool {
        self.kind.in_earth() && !Site::at(self.at).covers(self.at)
    }
}

impl Play {
    /// Whether so much around a place is all earth to sow in, of a bed in the yard or a raised one.
    pub(super) fn bedded(&self, at: Vec3, around: f32, house: &House) -> bool {
        const LEVEL: f32 = 0.05;
        let raised = self.shelves.iter().filter_map(|s| s.soil()).any(|(lo, hi)| (at.y - hi.y).abs() < LEVEL && at.x > lo.x + around && at.x < hi.x - around && at.z > lo.z + around && at.z < hi.z - around);
        raised || (at.y - house.ground(at)).abs() < LEVEL && house.in_bed(at, around)
    }

    /// Whether a tree can take root there: in a bed or in the lawn, under the sky.
    fn takes_root(&self, at: Vec3, house: &House) -> bool {
        const LEVEL: f32 = 0.05;
        let lawn = !House::indoors(at) && !house.paved(at) && (at.y - LOW).abs() < LEVEL;
        !Site::at(at).covers(at) && (lawn || self.bedded(at, 0.0, house))
    }

    /// Whether a place is fit for the kinds that grow in the earth, or why not.
    pub(super) fn earth_fits(&self, kind: PotKind, at: Vec3, house: &House) -> Result<(), &'static str> {
        match kind {
            PotKind::Ground if !self.bedded(at, BESIDE_STONES.min(0.05), house) => Err("SOW IN A BED OR IN A POT"),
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
        self.hint = place.map_or_else(String::from, |_| format!("PLANT THE {name} HERE"));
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
        self.tell(format!("THE {name} CAN GROW TALL NOW. ITS POT IS IN THE STORAGE ROOM"));
        true
    }

    /// Takes a tree out of its pot and sets it into the earth.
    pub(super) fn root(&mut self, pot: Pot, at: Vec3, house: &House, light: &Light) {
        self.stock.add(Item::Pot(pot.kind), 1);
        self.stand(Pot { at, kind: PotKind::Tree, soil: 1.0, wet: pot.wet.max(FRESH_EARTH), ..pot }, house, light);
    }
}
