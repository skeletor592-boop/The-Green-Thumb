//! Where everything is: panels, jacks, keys and tops, and what a line of sight meets first.
//! Worked out from the studio's data alone.

use crate::{
    build::{self, DRUMKIT},
    cords,
    panel::{key_under, knob_mid, on_panel, pad_under},
    studio::{Id, Place, Studio},
    things::{CELL, DECK_CELL, Item, On, What, find},
};
use bevy::prelude::*;
use oz_rack::{
    Ctl,
    def::Counts,
    face::{Face, Spot, back, face},
    modules,
};
use std::sync::OnceLock;

/// Every module's panel, laid out once.
pub fn faces() -> &'static [Face] {
    static ALL: OnceLock<Vec<Face>> = OnceLock::new();
    ALL.get_or_init(|| modules::all().iter().map(face).collect())
}

/// The backs of those that have their jacks there.
pub fn backs() -> &'static [Option<Face>] {
    static ALL: OnceLock<Vec<Option<Face>>> = OnceLock::new();
    ALL.get_or_init(|| modules::all().iter().map(back).collect())
}

/// Every module's settings and jacks, counted once.
pub fn counts() -> &'static [Counts] {
    static ALL: OnceLock<Vec<Counts>> = OnceLock::new();
    ALL.get_or_init(|| modules::all().iter().map(|d| d.counts()).collect())
}

pub fn stand(at: [f32; 3], yaw: f32) -> Transform {
    Transform::from_translation(Vec3::from(at)).with_rotation(Quat::from_rotation_y(yaw))
}

/// Where a thing itself is (for a module: the middle of its panel).
pub fn place(studio: &Studio, id: Id) -> Option<Transform> {
    let t = studio.things.get(&id)?;
    let at = place_of(studio, &t.key, &t.place)?;
    Some(match (t.lean, t.place) { (Some(turn), Place::Room { .. }) => at.with_rotation(Quat::from_array(turn)), _ => at })
}

pub fn place_of(studio: &Studio, key: &str, place: &Place) -> Option<Transform> {
    match *place {
        Place::Room { at, yaw } => Some(stand(at, yaw)),
        Place::Rack { rack, row, x } => {
            let r = studio.things.get(&rack)?;
            let holder = find(&r.key)?;
            if key == "tape" {
                // Lying in the machine's well.
                let p = panel(studio, rack)?;
                let well = p.face().places.iter().find(|q| q.spot == Spot::Well(x as usize))?;
                return Some(Transform { translation: p.point(well.x, well.y) + p.out() * 0.001, rotation: p.at.rotation * Quat::from_rotation_x(std::f32::consts::FRAC_PI_2), ..default() });
            }
            let Place::Room { at, yaw } = r.place else { return None };
            if let What::Bay { .. } = holder.what {
                return Some(stand(at, yaw) * build::in_bay(holder, row, crate::studio::units_of(key)?));
            }
            let wide = faces()[find(key)?.module()?].w;
            Some(stand(at, yaw) * build::in_rack(find(&r.key)?, row, x as f32, wide))
        }
    }
}

/// A panel in the room: its middle, facing out along its +Z.
#[derive(Clone, Copy, Debug)]
pub struct Panel {
    pub id: Id,
    pub module: usize,
    pub at: Transform,
    pub cell: f32,
    /// This is its back.
    pub back: bool,
}

impl Panel {
    pub fn face(&self) -> &'static Face {
        match &backs()[self.module] {
            Some(b) if self.back => b,
            _ => &faces()[self.module],
        }
    }
    pub fn point(&self, x: f32, y: f32) -> Vec3 {
        self.at.transform_point(on_panel(self.face(), x, y, self.cell))
    }
    pub fn out(&self) -> Vec3 {
        self.at.rotation * Vec3::Z
    }
}

pub fn panel(studio: &Studio, id: Id) -> Option<Panel> {
    let t = studio.things.get(&id)?;
    let item = find(&t.key)?;
    let base = place(studio, id)?;
    match item.what {
        What::Module(module) => Some(Panel { id, module, at: base, cell: CELL, back: false }),
        What::Unit(module) => Some(Panel { id, module, at: base, cell: DECK_CELL, back: false }),
        What::Gear(module) => {
            let f = &faces()[module];
            Some(Panel { id, module, at: base * build::panel_of(item, f.w, f.h), cell: DECK_CELL, back: false })
        }
        _ => None,
    }
}

/// How deep a wide unit is, front to back.
pub const DEEP: f32 = 0.3;

/// The side of a wide unit with the plugs in it.
pub fn behind(p: &Panel) -> Option<Panel> {
    backs()[p.module].as_ref()?;
    Some(Panel { at: p.at * Transform::from_xyz(0.0, 0.0, -DEEP).with_rotation(Quat::from_rotation_y(std::f32::consts::PI)), back: true, ..*p })
}

/// The side of a thing that has this on it.
fn side(studio: &Studio, id: Id, spot: Spot) -> Option<Panel> {
    let p = panel(studio, id)?;
    if matches!(spot, Spot::In(_) | Spot::Out(_)) { behind(&p).or(Some(p)) } else { Some(p) }
}

/// A jack's mouth, and the way out of it.
pub fn jack(studio: &Studio, id: Id, spot: Spot) -> Option<(Vec3, Vec3)> {
    let p = side(studio, id, spot)?;
    let place = p.face().places.iter().find(|q| q.spot == spot)?;
    let (x, y) = knob_mid(place);
    Some((p.point(x, y), p.out()))
}

/// What a line of sight has met.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hit {
    /// Part of a panel; how far across and down it was met, 0 to 1.
    Spot { id: Id, spot: Spot, u: f32, v: f32 },
    /// A key or pad, and how hard it would be hit there.
    Key { id: Id, note: u8, vel: f32 },
    /// The thing itself.
    Body { id: Id },
    /// A cable, by its input, and whether that end is the nearer one.
    Cable { to: (Id, u8), near: bool },
}

impl Hit {
    pub fn id(&self) -> Id {
        match self {
            Hit::Spot { id, .. } | Hit::Key { id, .. } | Hit::Body { id } | Hit::Cable { to: (id, _), .. } => *id,
        }
    }
}

/// The box round a thing, seen from where it stands.
pub fn box_of(item: &Item) -> (Vec3, Vec3) {
    let [w, h, deep] = item.size;
    match (item.what, item.on) {
        (What::Module(_), _) => (Vec3::new(-w * 0.5, -h * 0.5, -0.1), Vec3::new(w * 0.5, h * 0.5, 0.0)),
        (What::Unit(_), _) => (Vec3::new(-w * 0.5, -h * 0.5, -DEEP), Vec3::new(w * 0.5, h * 0.5, 0.0)),
        (_, On::Floor) => (Vec3::new(-w * 0.5, 0.0, -deep * 0.5), Vec3::new(w * 0.5, h, deep * 0.5)),
        (_, On::Ceiling) => (Vec3::new(-w * 0.5, -h, -deep * 0.5), Vec3::new(w * 0.5, 0.0, deep * 0.5)),
        (_, On::Wall) => (Vec3::new(-w * 0.5, -h * 0.5, 0.0), Vec3::new(w * 0.5, h * 0.5, deep)),
    }
}

/// How far along a line a thing's box is met, and the side it is met on.
pub fn box_hit(place: &Transform, item: &Item, from: Vec3, dir: Vec3) -> Option<(f32, Vec3)> {
    let back = place.compute_affine().inverse();
    let (o, d) = (back.transform_point3(from), back.transform_vector3(dir));
    let (lo, hi) = box_of(item);
    let (mut near, mut far, mut side) = (0.0f32, f32::MAX, Vec3::Y);
    for n in 0..3 {
        if d[n].abs() < 1e-7 {
            if o[n] < lo[n] || o[n] > hi[n] {
                return None;
            }
            continue;
        }
        let (mut a, mut b) = ((lo[n] - o[n]) / d[n], (hi[n] - o[n]) / d[n]);
        let mut face = Vec3::ZERO;
        face[n] = -d[n].signum();
        if a > b {
            std::mem::swap(&mut a, &mut b);
        }
        if a > near {
            near = a;
            side = face;
        }
        far = far.min(b);
    }
    (near <= far && near > 0.0).then_some((near, place.rotation * side))
}

/// Everything that can be pointed at, kept ready so looking costs nothing.
#[derive(Resource, Default)]
pub struct Reach {
    pub panels: Vec<Panel>,
    pub bodies: Vec<(Id, Transform, &'static Item)>,
    /// The cables that can be seen, as they lie, each by its input.
    pub cords: Vec<((Id, u8), Vec<Vec3>)>,
}

impl Reach {
    pub fn update(&mut self, studio: &Studio) {
        self.panels = studio.things.keys().filter_map(|id| panel(studio, *id)).flat_map(|p| [Some(p), behind(&p)]).flatten().collect();
        self.bodies = studio.things.iter().filter_map(|(id, t)| Some((*id, place(studio, *id)?, find(&t.key)?))).collect();
    }

    pub fn panel(&self, id: Id) -> Option<&Panel> {
        self.panels.iter().find(|p| p.id == id)
    }

    /// The side with this on it.
    pub fn side(&self, id: Id, spot: Spot) -> Option<&Panel> {
        self.panels.iter().find(|p| p.id == id && p.face().places.iter().any(|q| q.spot == spot))
    }

    /// What is under the eye within `far` metres. `jacks`: a cable is in hand and wants one;
    /// aim is generous then.
    pub fn look(&self, from: Vec3, dir: Vec3, far: f32, jacks: bool) -> Option<(f32, Hit)> {
        let mut best: Option<(f32, Hit)> = None;
        let mut take = |t: f32, hit: Hit| if t > 0.0 && t < far && best.is_none_or(|b| t < b.0) { best = Some((t, hit)) };
        for (id, at, item) in &self.bodies {
            // (A quick look whether it is anywhere near the line.)
            if let Some((t, _)) = box_hit(at, item, from, dir) {
                // The box round a drum kit or plant is mostly air.
                let slack = match item.what {
                    _ if item.key == "drumkit" => 9.0,
                    // Its keys are well inside.
                    _ if item.key == "piano" => 0.6,
                    What::Rack { .. } | What::Bay { .. } => 0.35,
                    _ if crate::loud::airy(item.key) => 0.5,
                    _ => 0.02,
                };
                take(t + slack, Hit::Body { id: *id });
            }
            if item.key == "drumkit" {
                for (note, mid, r) in DRUMKIT {
                    let mid = at.transform_point(mid);
                    let along = (mid - from).dot(dir);
                    let miss = (from + dir * along).distance(mid);
                    if miss < r {
                        take(along - 0.1, Hit::Key { id: *id, note, vel: 1.0 - 0.5 * miss / r });
                    }
                }
            }
        }
        for p in &self.panels {
            let out = p.out();
            let k = dir.dot(out);
            if k > -0.05 {
                continue;
            }
            let t = (p.at.translation - from).dot(out) / k;
            if t <= 0.0 || t > far {
                continue;
            }
            let q = p.at.rotation.inverse() * (from + dir * t - p.at.translation) / p.cell;
            let f = p.face();
            let (x, y) = (q.x + f.w * 0.5, f.h * 0.5 - q.y);
            if x < 0.0 || y < 0.0 || x > f.w || y > f.h {
                continue;
            }
            let t = t - 0.03;
            let spot = if jacks {
                f.places
                    .iter()
                    .filter(|p| matches!(p.ctl, Ctl::In(_) | Ctl::Out(_)))
                    .map(|p| (Vec2::from(knob_mid(p)).distance(Vec2::new(x, y)), p))
                    .filter(|p| p.0 < 0.85)
                    .min_by(|a, b| a.0.total_cmp(&b.0))
                    .map(|p| p.1)
            } else {
                f.places.iter().find(|p| p.holds(x, y))
            };
            let Some(place) = spot else {
                take(t, Hit::Body { id: p.id });
                continue;
            };
            let (u, v) = ((x - place.x) / place.w + 0.5, (y - place.y) / place.h + 0.5);
            match place.ctl {
                Ctl::Keys { from, n } => {
                    let Some(note) = key_under(from, n, u, v) else { continue };
                    take(t, Hit::Key { id: p.id, note, vel: 0.45 + 0.5 * v.clamp(0.0, 1.0) });
                }
                Ctl::Pads { n } => take(t, Hit::Key { id: p.id, note: pad_under(n, u, v), vel: 0.9 }),
                _ => take(t, Hit::Spot { id: p.id, spot: place.spot, u, v }),
            }
        }
        // A cable in the air, unless something with a use is right under the eye.
        if !jacks && !matches!(best, Some((_, Hit::Spot { .. } | Hit::Key { .. }))) {
            let most = best.map_or(far, |b| b.0 + 0.04);
            let cord = self.cords.iter().filter_map(|(to, line)| {
                let (t, miss, along) = cords::near(line, from, dir)?;
                (t < most && miss < 0.007 + t * 0.006).then_some((miss, t, *to, along))
            });
            if let Some((_, t, to, along)) = cord.min_by(|a, b| a.0.total_cmp(&b.0)) {
                best = Some((t, Hit::Cable { to, near: along > 0.5 }));
            }
        }
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::studio::{Op, Thing};

    fn studio() -> Studio {
        let mut s = Studio::default();
        let at = |x: f32| Place::Room { at: [x, 0.0, -2.0], yaw: 0.3 };
        assert!(s.apply(&Op::Add { id: 1, thing: Thing::new("rack_studio", at(0.0)) }));
        for (id, key) in [(2, "vco"), (3, "ladder")] {
            let place = s.slot(key, 1, 1, 6, None).unwrap();
            assert!(s.apply(&Op::Add { id, thing: Thing::new(key, place) }));
        }
        assert!(s.apply(&Op::Add { id: 8, thing: Thing::new("bay_low", at(-4.0)) }));
        for (id, key, row) in [(9, "u_bus", 0), (10, "x_hall", 3), (11, "u_bay", 6)] {
            assert!(s.apply(&Op::Add { id, thing: Thing::new(key, Place::Rack { rack: 8, row, x: 0 }) }));
        }
        for (id, key, x) in [(4, "keys", 2.5), (5, "monitor", -2.5), (6, "drumkit", 3.4), (7, "desk_mid", -1.0)] {
            assert!(s.apply(&Op::Add { id, thing: Thing::new(key, at(x)) }), "{key}");
        }
        s
    }

    /// Look straight at every single thing on every panel: that is what is met.
    #[test]
    fn whatever_you_look_at_is_what_you_get() {
        let s = studio();
        let mut r = Reach::default();
        r.update(&s);
        for p in &r.panels {
            for place in &p.face().places {
                if matches!(place.ctl, Ctl::Keys { .. } | Ctl::Pads { .. }) {
                    continue;
                }
                let at = p.point(place.x, place.y);
                let from = at + p.out() * 0.7;
                let hit = r.look(from, (at - from).normalize(), 3.0, false).map(|h| h.1);
                assert!(matches!(hit, Some(Hit::Spot { id, spot, .. }) if id == p.id && spot == place.spot), "{} {:?}: {hit:?}", modules::all()[p.module].key, place.spot);
            }
        }
        let keys = r.panel(4).unwrap();
        let f = keys.face().places.iter().find(|p| matches!(p.ctl, Ctl::Keys { .. })).unwrap();
        let at = keys.point(f.x - f.w * 0.5 + 0.1, f.y + f.h * 0.4);
        assert!(matches!(r.look(at + Vec3::Y * 0.5, Vec3::NEG_Y, 2.0, false), Some((_, Hit::Key { id: 4, note: 36, .. }))));
    }

    #[test]
    fn a_cable_finds_the_nearest_jack() {
        let s = studio();
        let mut r = Reach::default();
        r.update(&s);
        let (at, out) = jack(&s, 2, Spot::Out(0)).unwrap();
        let from = at + out * 0.6 + Vec3::X * 0.018;
        assert!(matches!(r.look(from, -out, 2.0, true), Some((_, Hit::Spot { id: 2, spot: Spot::Out(0), .. }))));
    }
}
