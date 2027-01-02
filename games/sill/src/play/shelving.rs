//! Putting up shelves, hooks, lights, shades, raised beds and water systems, and taking them down again.

use super::{Act, Deed, HIGH, Heard, Item, Play, Pot, REACH, ShelfGhost, Wish, SLACK, no_room, snapped};
use crate::{coop::rounded, house::{House, LOW, Site}, plants::PotKind, shelves::{Family, Mount, Shelf, ShelfKind, front, turn_to}};
use glam::{Vec2, Vec3};

/// Between a shelf and the wall behind it.
const GAP: f32 = 0.004;
/// What may touch without being in the way.
const TOUCH: f32 = 0.002;

/// Whether a hanging pot at a place hangs from that hook.
fn hangs_from(at: Vec3, hook: Vec3) -> bool {
    const NEAR: f32 = 0.05;
    (at + Vec3::Y * PotKind::ROPE).distance(hook) < NEAR
}

fn overlap(a: (Vec3, Vec3), b: (Vec3, Vec3)) -> bool {
    a.0.cmplt(b.1 - TOUCH).all() && a.1.cmpgt(b.0 + TOUCH).all()
}

/// The nearest place in line with others: along the wall, and at the same heights.
fn in_line(kind: ShelfKind, at: Vec3, turn: u8) -> Vec3 {
    let along = front(turn).z.abs() > 0.5;
    let (x, z) = (snapped(at.x), snapped(at.z));
    match kind.def().mount {
        // How far it is from its wall stays as it is.
        Mount::Wall | Mount::Floor if along => Vec3::new(x, snapped(at.y), at.z),
        Mount::Wall | Mount::Floor => Vec3::new(at.x, snapped(at.y), z),
        Mount::Ground if along => Vec3::new(x, at.y, at.z),
        Mount::Ground => Vec3::new(at.x, at.y, z),
        Mount::Ceiling => Vec3::new(x, at.y, z),
    }
}

/// How high the ground is that something stands on: the floor and the deck, or the yard.
fn base(at: Vec3) -> f32 {
    if House::indoors(at) { 0.0 } else { LOW }
}

impl Play {
    /// Works out anew what shelves and parcels are in the way of.
    pub(crate) fn rebuild(&mut self) {
        self.built = self.shelves.iter().flat_map(|s| s.solids().map(|b| (s.id, b))).chain(self.parcel_solids()).collect();
    }

    pub(super) fn look_for_shelf(&self, house: &House) -> Option<u32> {
        let hit = self.cast(house, self.eye(), self.ahead(), REACH);
        // Hooks are so small that beside them is near enough.
        const EASY: f32 = 0.06;
        let far = hit.map_or(REACH, |h| h.far + 0.1);
        let small = self.shelves.iter().filter(|s| s.kind.def().family == Family::Hooks).find(|s| {
            let (lo, hi) = s.hull();
            crate::house::enters(self.eye(), self.ahead(), far, lo - EASY, hi + EASY).is_some()
        });
        if let Some(s) = small {
            return Some(s.id);
        }
        let (id, _) = self.built.get(hit?.which.checked_sub(house.solids.len())?)?;
        self.shelves.iter().any(|s| s.id == *id).then_some(*id)
    }

    /// All the hooks there are, for the cords of hanging pots.
    fn hooks(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.shelves.iter().flat_map(Shelf::hooks)
    }

    /// Where a hanging pot would hang from the free hook nearest to where the player looks.
    pub(super) fn hook_spot(&self, house: &House) -> Option<Vec3> {
        const NEAR: f32 = 0.45;
        let (eye, way) = (self.eye(), self.ahead());
        let far = self.cast(house, eye, way, REACH + 0.6).map_or(REACH + 0.6, |h| h.far);
        // (Where the pot will be is as good to look at as the hook itself.)
        let off = |hook: Vec3| {
            let low = hook - Vec3::Y * PotKind::ROPE;
            [hook, hook.lerp(low, 0.5), low].into_iter().map(|p| (eye + way * (p - eye).dot(way).clamp(0.0, far)).distance(p)).fold(f32::MAX, f32::min)
        };
        let taken = |hook: Vec3| self.pots.iter().any(|p| p.kind.hangs() && hangs_from(p.at, hook));
        self.hooks().filter(|h| !taken(*h)).map(|h| (off(h), h)).filter(|x| x.0 < NEAR).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1 - Vec3::Y * PotKind::ROPE)
    }

    /// Whether the air is warm and moist at a pot: in a greenhouse, or under the lid of a propagator.
    pub fn is_moist(&self, p: &Pot) -> bool {
        let leaves = p.at + Vec3::Y * p.kind.def().height;
        self.shelves.iter().any(|s| s.keeps_moist(leaves) || s.keeps_moist(p.at))
    }

    /// Whether a hanging pot at a place would be on a hook.
    pub(super) fn on_hook(&self, at: Vec3) -> bool {
        self.hooks().any(|h| hangs_from(at, h))
    }

    /// Raised beds click together, and so do the pieces of a greenhouse: flush with the side of one that is near, and in line with its end.
    fn beside_others(&self, kind: ShelfKind, at: Vec3, turn: u8) -> Vec3 {
        /// Metres that one is pulled; the pieces of a greenhouse are larger, and so is that.
        const BED_PULLS: f32 = 0.35;
        const GLASS_PULLS: f32 = 0.75;
        let pulls = if kind.is_glass() { GLASS_PULLS } else { BED_PULLS };
        // (Round ones stand by themselves.)
        let bed = |k: ShelfKind| matches!(k, ShelfKind::Bed(bed) if !bed.round());
        let joins = |k: ShelfKind| bed(kind) && bed(k) || kind.is_glass() && k.is_glass();
        if !joins(kind) {
            return at;
        }
        let (lo, hi) = kind.hull(at, turn);
        let mut best = Vec3::ZERO;
        let mut least = pulls;
        for (a, b) in self.shelves.iter().filter(|s| joins(s.kind) && (s.at.y - at.y).abs() < 0.01).map(Shelf::hull) {
            let ends = |lo: f32, hi: f32, a: f32, b: f32| if (a - lo).abs() < (b - hi).abs() { a - lo } else { b - hi };
            let (along_x, along_z) = (ends(lo.x, hi.x, a.x, b.x), ends(lo.z, hi.z, a.z, b.z));
            for by in [Vec3::new(b.x - lo.x, 0.0, along_z), Vec3::new(a.x - hi.x, 0.0, along_z), Vec3::new(along_x, 0.0, b.z - lo.z), Vec3::new(along_x, 0.0, a.z - hi.z)] {
                if by.length() < least {
                    (best, least) = (by, by.length());
                }
            }
        }
        at + best
    }

    /// A shade that is made for beds goes right over the one that is nearest, as that is turned.
    fn over_bed(&self, kind: ShelfKind, at: Vec3, turn: u8) -> Option<(Vec3, u8)> {
        const PULLS: f32 = 0.6;
        let (wide, deep) = (kind.def().size.x, kind.def().size.z);
        let long = match kind {
            ShelfKind::BedHoop => false,
            ShelfKind::LongBedHoop | ShelfKind::ShadeFrame => true,
            _ => return None,
        };
        let middle = at + front(turn) * deep * 0.5;
        let beds = self.shelves.iter().filter(|s| s.kind.def().family == Family::Beds && s.kind.def().size.x < wide && s.kind.def().size.z < deep);
        let (_, over, turn) = beds.map(|s| {
            let (lo, hi) = s.hull();
            let over = ((lo + hi) * 0.5).with_y(s.at.y);
            (over.with_y(0.0).distance(middle.with_y(0.0)), over, if long { s.turn } else { turn })
        }).filter(|x| x.0 < PULLS).min_by(|a, b| a.0.total_cmp(&b.0))?;
        Some((over - front(turn) * deep * 0.5, turn))
    }

    /// By how many quarters the one in the hand was turned.
    pub(super) fn quarters(&self) -> u8 {
        if self.shelf_turn.0 == self.shelf_kind && ShelfKind::ALL[self.shelf_kind].turns() { self.shelf_turn.1 } else { 0 }
    }

    /// Where a shelf would go if it were put where the player looks, and how it would be turned. One that
    /// snaps goes right against a wall that is near.
    fn shelf_spot(&self, kind: ShelfKind, snap: bool, house: &House) -> Result<(Vec3, u8), &'static str> {
        const LEVEL: f32 = 0.5;
        let hit = self.cast(house, self.eye(), self.ahead(), REACH + 0.4);
        let mount = kind.def().mount;
        let turned = |way: Vec3| (turn_to(way) + self.quarters()) % 4;
        if mount == Mount::Ceiling {
            let hit = hit.filter(|h| h.normal.y < -LEVEL && h.at.y > HIGH - 0.1).ok_or("LOOK UP AND FIX IT TO THE CEILING")?;
            // Across the way one looks, about the place that is looked at.
            let turn = turned((self.eye() - hit.at).with_y(0.0));
            return Ok((hit.at - front(turn) * kind.def().size.z * 0.5, turn));
        }
        if kind.is_glass() {
            // As what it is to be joined to is turned, so that it need not be turned by hand.
            const JOINS: f32 = 3.0;
            let (at, own) = self.ground_spot(kind, hit.map(|h| h.at))?;
            let near = |s: &&Shelf| s.at.distance(at);
            let first = self.shelves.iter().filter(|s| snap && s.kind.is_glass() && near(s) < JOINS).min_by(|a, b| near(a).total_cmp(&near(b)));
            let middle = at + front(own) * kind.def().size.z * 0.5;
            let turn = first.map_or(own, |s| (s.turn + self.quarters()) % 4);
            return Ok((middle - front(turn) * kind.def().size.z * 0.5, turn));
        }
        if kind.def().family == Family::Shades {
            return if mount == Mount::Wall { self.window_spot(kind, hit.map(|h| h.far), house) } else { self.ground_spot(kind, hit.map(|h| h.at)) };
        }
        if mount == Mount::Wall {
            // How low and how high one can hang. A pot on a hook needs room under it.
            let lowest = if kind.def().family == Family::Hooks { 1.3 } else { 0.35 };
            const HIGHEST: f32 = HIGH - 0.35;
            let hit = hit.filter(|h| h.normal.y.abs() < LEVEL).ok_or("LOOK AT A WALL TO HANG IT ON")?;
            return Ok(((hit.at + hit.normal * GAP).with_y(hit.at.y.clamp(lowest, HIGHEST)), turn_to(hit.normal)));
        }
        let hit = hit.ok_or("LOOK AT THE FLOOR NEARBY")?;
        let deep = kind.def().size.z;
        // Right against a wall, with whichever side is turned to it.
        let half = if self.quarters().is_multiple_of(2) { deep } else { kind.def().size.x } * 0.5;
        let beside = |wall: Vec3, out: Vec3, y: f32| {
            let turn = turned(out);
            ((wall + out * (GAP + half) - front(turn) * deep * 0.5).with_y(y), turn)
        };
        if hit.normal.y.abs() < LEVEL {
            if !snap {
                return Err("LOOK AT WHAT IT SHOULD STAND ON");
            }
            // At the foot of the wall.
            let y = if mount == Mount::Ground { base(hit.at + hit.normal * 0.1) } else { 0.0 };
            return Ok(beside(hit.at, hit.normal, y));
        }
        let y = if mount == Mount::Ground { base(hit.at) } else { 0.0 };
        if hit.at.y < -0.05 && mount == Mount::Floor {
            return Err("IT STANDS INSIDE OR ON THE DECK");
        }
        if hit.normal.y < 0.0 || hit.at.y > 0.05 {
            return Err(if mount == Mount::Floor { "IT STANDS ON THE FLOOR" } else { "LOOK AT THE GROUND BESIDE IT" });
        }
        let way = front(turn_to((self.eye() - hit.at).with_y(0.0)));
        // Near a wall, right against it.
        const NEAR: f32 = 0.35;
        let wall = self.cast(house, hit.at.with_y(0.3), -way, half + NEAR).filter(|h| snap && h.normal.dot(way) > LEVEL);
        let turn = turned(way);
        Ok(wall.map_or(((hit.at - front(turn) * deep * 0.5).with_y(y), turn), |h| beside(h.at, way, y)))
    }

    /// Over the window that is looked at, or that has most of it: in its middle, or anywhere along a wide one.
    fn window_spot(&self, kind: ShelfKind, far: Option<f32>, house: &House) -> Result<(Vec3, u8), &'static str> {
        /// From the middle of a wall to its face, and how far over the glass it is fixed.
        const HALF_WALL: f32 = 0.1;
        const OVER: f32 = 0.15;
        /// The frame is there as well to be looked at. Under that height it is a door.
        const AROUND: f32 = 0.35;
        const DOOR: f32 = 0.3;
        let (eye, way, far) = (self.eye(), self.ahead(), far.unwrap_or(REACH + 0.4).min(REACH + 0.4) + HALF_WALL * 2.0);
        let found = house.openings.iter().filter(|o| o.axis != 1 && o.at.y - o.half.y > DOOR).filter_map(|o| {
            let t = (o.at[o.axis] - eye[o.axis]) / way[o.axis];
            let q = eye + way * t;
            let along = 2 - o.axis;
            let near = t.is_finite() && t > 0.0 && t < far && (q[along] - o.at[along]).abs() < o.half[along] + AROUND && (q.y - o.at.y).abs() < o.half.y + AROUND;
            near.then_some((t, o, q))
        }).min_by(|a, b| a.0.total_cmp(&b.0));
        let (_, o, q) = found.ok_or("LOOK AT A WINDOW TO HANG IT UP")?;
        let (along, mut out, mut at) = (2 - o.axis, Vec3::ZERO, o.at);
        out[o.axis] = (eye[o.axis] - o.at[o.axis]).signum();
        let free = (o.half[along] - kind.def().size.x * 0.5).max(0.0);
        at[along] += (q[along] - o.at[along]).clamp(-free, free);
        Ok(((at + out * (HALF_WALL + GAP)).with_y(o.at.y + o.half.y + OVER), turn_to(out)))
    }

    /// Over whatever is looked at: what shades the yard may stand about beds and pots.
    fn ground_spot(&self, kind: ShelfKind, hit: Option<Vec3>) -> Result<(Vec3, u8), &'static str> {
        let at = hit.ok_or("LOOK AT THE GROUND NEARBY")?;
        let turn = (turn_to((self.eye() - at).with_y(0.0)) + self.quarters()) % 4;
        Ok((at.with_y(base(at)) - front(turn) * kind.def().size.z * 0.5, turn))
    }

    /// The place nearest to `at` where none of its legs stands on anything, in a doorway or on somebody.
    fn legs_fit(&self, kind: ShelfKind, at: Vec3, turn: u8, house: &House) -> Result<Vec3, &'static str> {
        const STEP: f32 = 0.1;
        const STEPS: i32 = 5;
        /// Somebody's middle stays so far from a leg.
        const ROOM: f32 = 0.24;
        let flat = |p: Vec3| Vec2::new(p.x, p.z);
        let site = Site::at(at);
        let clear = |to: Vec3| {
            let (lo, hi) = kind.hull(to, turn);
            let inside = [lo, hi, lo.with_x(hi.x), lo.with_z(hi.z)].into_iter().all(|c| base(c) == to.y && site.within(flat(c), 0.0).distance(flat(c)) < TOUCH);
            inside && Shelf { id: 0, kind, at: to, turn, tank: 0.0 }.solids().all(|leg| {
                let (a, b) = (flat(leg.lo), flat(leg.hi));
                let apart = |p: Vec3| flat(p).clamp(a, b).distance(flat(p));
                !self.solids(house).any(|s| !s.flat && overlap((leg.lo, leg.hi), (s.lo, s.hi)))
                    && !house.doorways.iter().any(|d| leg.lo.y < 1.0 && a.cmplt(d.hi).all() && b.cmpgt(d.lo).all())
                    && !self.pots.iter().any(|p| p.at.y < leg.hi.y && p.at.y + p.kind.def().height > leg.lo.y && apart(p.at) < p.kind.def().radius)
                    && (self.eye().y <= 0.0 || leg.lo.y > 1.0 || !self.others.iter().map(|o| o.body.feet).chain([self.feet]).any(|p| apart(p) < ROOM))
            })
        };
        let mut ways: Vec<Vec3> = (-STEPS..=STEPS).flat_map(|x| (-STEPS..=STEPS).map(move |z| Vec3::new(x as f32, 0.0, z as f32) * STEP)).collect();
        ways.sort_by(|a, b| a.length().total_cmp(&b.length()));
        ways.into_iter().map(|by| at + by).find(|to| clear(*to)).ok_or("NO ROOM FOR ITS LEGS HERE")
    }

    /// Moves a shelf off whatever it touches, if it can go there at all.
    pub(crate) fn shelf_fits(&self, kind: ShelfKind, at: Vec3, turn: u8, house: &House) -> Result<Vec3, &'static str> {
        const FURTHEST: f32 = 0.6;
        const PASSES: usize = 8;
        if kind.is_glass() || kind.def().family == Family::Shades && kind.def().mount == Mount::Ground {
            return self.legs_fit(kind, at, turn, house);
        }
        let (mut to, out, mount) = (at, front(turn), kind.def().mount);
        let along = Vec3::new(out.z.abs(), 0.0, out.x.abs());
        for pass in 0..=PASSES {
            let hull = kind.hull(to, turn);
            let Some(s) = self.solids(house).find(|s| !s.flat && overlap(hull, (s.lo, s.hi))) else { break };
            if pass == PASSES {
                return Err("NO ROOM HERE");
            }
            // The shortest way out; along the wall only, for one that hangs there.
            let ways = [(s.hi.x - hull.0.x, Vec3::X), (hull.1.x - s.lo.x, Vec3::NEG_X), (s.hi.z - hull.0.z, Vec3::Z), (hull.1.z - s.lo.z, Vec3::NEG_Z)];
            let way = ways.into_iter().filter(|w| mount != Mount::Wall || w.1.dot(along).abs() > 0.5).min_by(|a, b| a.0.total_cmp(&b.0));
            let Some((by, way)) = way else { return Err("NO ROOM HERE") };
            to += way * (by + TOUCH * 0.5);
        }
        if to.distance(at) > FURTHEST {
            return Err("NO ROOM HERE");
        }
        let hull = kind.hull(to, turn);
        if matches!(mount, Mount::Wall | Mount::Ceiling) {
            // Something to hang it on, from end to end.
            let (off, on) = if mount == Mount::Wall { (out * 0.05 - Vec3::Y * 0.02, -out) } else { (out * kind.def().size.z * 0.5 - Vec3::Y * 0.05, Vec3::Y) };
            let half = (kind.def().size.x * 0.5 - 0.03).max(0.0);
            for side in [-1.0, 0.0, 1.0] {
                let from = to + along * half * side + off;
                if crate::house::cast(&house.solids, from, on, 0.12).is_none() {
                    return Err(if mount == Mount::Wall { "THERE IS NO WALL BEHIND ALL OF IT" } else { "THERE IS NO CEILING OVER ALL OF IT" });
                }
            }
        }
        if hull.0.y < 0.2 {
            let (lo, hi) = (Vec2::new(hull.0.x, hull.0.z), Vec2::new(hull.1.x, hull.1.z));
            if house.doorways.iter().any(|d| lo.cmplt(d.hi).all() && hi.cmpgt(d.lo).all()) {
                return Err("KEEP THE DOORWAY CLEAR");
            }
            if self.eye().y > 0.0 && self.others.iter().map(|o| o.body.feet).chain([self.feet]).any(|p| Vec2::new(p.x, p.z).clamp(lo, hi).distance(Vec2::new(p.x, p.z)) < 0.24) {
                return Err("SOMEBODY STANDS THERE");
            }
        }
        for p in &self.pots {
            let d = p.kind.def();
            if p.kind.hangs() && kind.def().family == Family::Hooks {
                continue;
            }
            let r = Vec3::new(d.radius, 0.0, d.radius);
            if overlap(hull, (p.at - r, p.at + r + Vec3::Y * d.height)) {
                return Err("A POT IS IN THE WAY");
            }
        }
        // In the yard: all of it, and not beyond the fence.
        if mount == Mount::Ground && to.y < -0.01 {
            let flat = |p: Vec3| Vec2::new(p.x, p.z);
            let out = |c: Vec3| House::indoors(c) || Site::at(to).within(flat(c), 0.0).distance(flat(c)) > TOUCH;
            return if [hull.0, hull.1, hull.0.with_x(hull.1.x), hull.0.with_z(hull.1.z)].into_iter().any(out) { Err("NO ROOM HERE") } else { Ok(to) };
        }
        // On a floor, not beyond its edge.
        if matches!(mount, Mount::Floor | Mount::Ground) && [hull.0, hull.1].iter().any(|c| crate::house::cast(&house.solids, c.with_y(0.05), Vec3::NEG_Y, 0.1).is_none()) {
            return Err("IT STANDS ON THE FLOOR");
        }
        Ok(to)
    }

    /// The shelf in the hand.
    pub(super) fn put_up(&mut self, w: &Wish, house: &House) {
        let kind = ShelfKind::ALL[self.shelf_kind];
        let name = kind.def().name;
        let fits = if self.stock.count(Item::Shelf(kind)) == 0 {
            Err(format!("NO {name} LEFT: ORDER ONE ON THE COMPUTER"))
        } else {
            self.shelf_spot(kind, w.snap, house).map(|(at, turn)| if w.snap { self.over_bed(kind, at, turn).unwrap_or((in_line(kind, at, turn), turn)) } else { (at, turn) }).map(|(at, turn)| (if w.snap { self.beside_others(kind, at, turn) } else { at }, turn)).map_err(String::from).and_then(|(at, turn)| {
                // (Without snapping it goes where one looks, or not at all.)
                let fits = self.shelf_fits(kind, at, turn, house).and_then(|to| {
                    let (lo, hi) = kind.hull(at, turn);
                    if w.snap || to.distance(at) < SLACK { Ok(to) } else { Err(no_room(lo, hi, house)) }
                });
                self.shelf_ghost = Some(ShelfGhost { kind, at: fits.unwrap_or(at), turn, fits: fits.is_ok() });
                fits.map(|at| (rounded(at), turn)).map_err(String::from)
            })
        };
        self.hint = match &fits {
            Ok(_) => format!("PUT THE {name} HERE"),
            Err(why) => why.clone(),
        };
        if !w.used {
            return;
        }
        let Ok((at, turn)) = fits else { return self.heard.push(Heard::Refuse) };
        self.next_id += 1;
        let shelf = Shelf { id: self.next_id, kind, at, turn, tank: 0.0 };
        self.stock.take(Item::Shelf(kind));
        self.shelves.push(shelf.clone());
        self.rebuild();
        self.acts.push(Act::PutUp(shelf));
        self.heard.push(Heard::Thud);
        self.does(Deed::Set, at);
    }

    /// Puts one up for good, where it can be: from a save, or from somebody else.
    pub(crate) fn stand_shelf(&mut self, shelf: Shelf, house: &House) -> bool {
        const NEAR: f32 = 0.05;
        let Shelf { kind, at, turn, .. } = shelf;
        if !at.is_finite() || self.shelves.iter().any(|s| s.id == shelf.id) || !self.shelf_fits(kind, at, turn, house).is_ok_and(|to| to.distance(at) < NEAR) {
            return false;
        }
        self.shelves.push(shelf);
        self.rebuild();
        true
    }

    pub(super) fn put_up_as(&mut self, shelf: Shelf, house: &House) {
        let item = Item::Shelf(shelf.kind);
        if self.stock.count(item) > 0 && self.stand_shelf(Shelf { tank: 0.0, ..shelf }, house) {
            self.stock.take(item);
        }
    }

    /// Whether anything stands on a shelf, hangs from it or grows in it.
    pub(crate) fn in_use(&self, shelf: &Shelf) -> bool {
        // (Of round beds also the middle, where the boxes they are made of only touch.)
        let grows_in = |at: Vec3| shelf.soil().is_some_and(|s| (at.y - s.hi.y).abs() < 0.03 && s.holds(at, 0.0));
        self.pots.iter().any(|p| grows_in(p.at)) || self.pots.iter().any(|p| p.kind == PotKind::Cup && shelf.sites().any(|s| s.distance(p.at) < TOUCH * 10.0)) || shelf.hooks().any(|h| self.pots.iter().any(|p| p.kind.hangs() && hangs_from(p.at, h))) || self.pots.iter().filter(|p| !p.kind.hangs()).any(|p| {
            let under = |s: crate::house::Solid| (p.at.y - s.hi.y).abs() < 0.03 && p.at.x > s.lo.x && p.at.x < s.hi.x && p.at.z > s.lo.z && p.at.z < s.hi.z;
            shelf.solids().any(under)
        })
    }

    pub(super) fn take_down_one(&mut self, id: u32, _house: &House) -> Option<Shelf> {
        let i = self.shelves.iter().position(|s| s.id == id)?;
        if self.in_use(&self.shelves[i]) {
            return None;
        }
        let shelf = self.shelves.remove(i);
        self.stock.add(Item::Shelf(shelf.kind), 1);
        self.rebuild();
        Some(shelf)
    }

    /// The shelf that is looked at goes back to the storage room, and is at hand to be put elsewhere.
    pub(super) fn take_down(&mut self, house: &House) {
        let Some(id) = self.aim_shelf.take() else { return };
        let Some(shelf) = self.take_down_one(id, house) else {
            self.heard.push(Heard::Refuse);
            let grows = self.shelves.iter().any(|s| s.id == id && matches!(s.kind.def().family, Family::Beds | Family::Hydro));
            return self.tell(if grows { "CLEAR AWAY WHAT GROWS IN IT FIRST" } else { "TAKE THE POTS OFF IT FIRST" });
        };
        self.acts.push(Act::TakeDown { id });
        self.heard.push(Heard::Lift);
        self.does(Deed::Clear, shelf.at);
        self.shelf_kind = ShelfKind::ALL.iter().position(|k| *k == shelf.kind).unwrap_or(0);
        self.tool = super::Tool::Shelves;
        self.tell("TAKEN DOWN. PUT IT UP ELSEWHERE, OR LEAVE IT IN THE STORAGE ROOM");
    }
}
