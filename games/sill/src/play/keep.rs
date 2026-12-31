//! The house as text, for a save file, and back again.

use super::{BRIMFUL, MOST_POTS, Play, Plant, Pot};
use crate::{house::{House, Room}, light::Light, plants::{PotKind, Species}};
use glam::Vec3;

impl Play {
    /// Everything worth keeping, as text.
    pub fn save(&self) -> String {
        let mut out = format!("version=1\ntime={}\ncan={}\nharvests={}\nat={},{},{},{}\n", self.time, self.can, self.harvests, self.feet.x, self.feet.z, self.yaw, self.pitch);
        for r in &self.lamps {
            out += &format!("lamp={}\n", Room::ALL.iter().position(|x| x == r).unwrap_or(0));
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
        }
        out
    }

    /// Reads that again. What is odd in it is left out.
    pub fn load(text: &str, house: &House, light: &Light) -> Option<Self> {
        let mut lines = text.lines().filter_map(|l| l.split_once('='));
        if lines.next() != Some(("version", "1")) {
            return None;
        }
        let mut p = Self::new(house, light);
        p.pots.clear();
        let number = |s: &str| s.parse::<f32>().ok().filter(|x| x.is_finite());
        for (key, value) in lines {
            let parts: Vec<&str> = value.split(',').collect();
            let all: Vec<f32> = parts.iter().map_while(|s| number(s)).collect();
            match (key, all.as_slice()) {
                ("time", [t]) => p.time = t.max(1.0),
                ("can", [c]) => p.can = c.clamp(0.0, 1.0),
                ("harvests", [n]) => p.harvests = *n as u32,
                ("at", [x, z, yaw, pitch]) => (p.feet, p.yaw, p.pitch) = (Vec3::new(x.clamp(0.35, 12.65), 0.0, z.clamp(0.35, 13.05)), *yaw, pitch.clamp(-1.5, 1.5)),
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
                    // The furniture may have been moved since.
                    pot.at = p.home_for(pot.kind, pot.at, house);
                    p.stand(pot, house, light);
                }
                _ => {}
            }
        }
        Some(p)
    }
}
