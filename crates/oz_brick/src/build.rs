//! A contraption: parts on the grid, what is tied and wired to what, and the questions the
//! workbench asks about it (does this fit, what moves with what, what is wrong with it).

use crate::{
    catalog::{Kind, def, find},
    control::{Channel, Ctl, blank_channels},
    grid::Orient,
    part::*,
};
use glam::{IVec3, Vec3};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::{HashMap, HashSet};

pub type PartId = u32;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Finish {
    #[default]
    Gloss,
    Matte,
    Metallic,
    Clear,
    Neon,
}

impl Finish {
    pub const ALL: [Finish; 5] = [Finish::Gloss, Finish::Matte, Finish::Metallic, Finish::Clear, Finish::Neon];
    pub fn name(self) -> &'static str {
        match self {
            Finish::Gloss => "Gloss",
            Finish::Matte => "Matte",
            Finish::Metallic => "Metallic",
            Finish::Clear => "Clear",
            Finish::Neon => "Neon",
        }
    }
}

/// A sticker on one outside face of one cell, in the part's own directions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sticker {
    pub cell: IVec3,
    pub dir: IVec3,
    pub picture: u8,
    pub turn: u8,
}

fn kind_out<S: Serializer>(kind: &Kind, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_str(def(*kind).id)
}

/// Unknown parts (from a newer game) become a plain beam rather than losing the whole build.
fn kind_in<'de, D: Deserializer<'de>>(d: D) -> Result<Kind, D::Error> {
    Ok(find(&String::deserialize(d)?).unwrap_or(0))
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Part {
    pub id: PartId,
    #[serde(serialize_with = "kind_out", deserialize_with = "kind_in")]
    pub kind: Kind,
    pub at: IVec3,
    pub rot: u8,
    pub colour: [u8; 3],
    pub material: Material,
    pub finish: Finish,
    pub stickers: Vec<Sticker>,
    /// The device's one setting (see [`Device::tuning`]).
    pub tune: f32,
}

impl Part {
    pub fn new(kind: Kind, at: IVec3, rot: Orient) -> Self {
        let d = def(kind);
        let tune = d.device.and_then(Device::tuning).map_or(0.0, |t| t.3);
        Self { id: 0, kind, at, rot: rot.0, colour: d.colour, material: Material::Plastic, finish: Finish::Gloss, stickers: Vec::new(), tune }
    }

    pub fn def(&self) -> &'static PartDef {
        def(self.kind)
    }

    pub fn orient(&self) -> Orient {
        Orient(self.rot)
    }

    pub fn cells(&self) -> impl Iterator<Item = (IVec3, Node)> + '_ {
        self.def().cells.iter().map(|c| (self.at + self.orient().apply(c.at), c.node))
    }

    pub fn sockets(&self) -> impl Iterator<Item = (IVec3, IVec3, Node)> + '_ {
        let o = self.orient();
        self.def().sockets.iter().map(move |s| (self.at + o.apply(s.cell), o.apply(s.dir), s.node))
    }

    /// A point given in the part's own frame.
    pub fn point(&self, local: Vec3) -> Vec3 {
        self.at.as_vec3() + self.orient().applyf(local)
    }

    pub fn centre(&self) -> Vec3 {
        let (n, sum) = self.cells().fold((0.0, Vec3::ZERO), |(n, s), (c, _)| (n + 1.0, s + c.as_vec3()));
        sum / f32::max(n, 1.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RopeKind {
    Rope,
    /// Stretches and pulls back.
    Bungee,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rope {
    pub a: PartId,
    pub b: PartId,
    pub kind: RopeKind,
    /// Extra length on top of the distance between the ends.
    pub slack: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Belt {
    pub a: PartId,
    pub b: PartId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Source {
    /// One of the receiver's channels.
    Channel(u8),
    /// A sensor, timer or gate.
    Part(PartId),
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Wire {
    pub from: Source,
    pub to: PartId,
    /// -1 runs it backwards.
    pub gain: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Build {
    pub name: String,
    pub parts: Vec<Part>,
    /// Pairs that touch but are left loose on purpose.
    pub cuts: Vec<(PartId, PartId)>,
    pub ropes: Vec<Rope>,
    pub belts: Vec<Belt>,
    pub wires: Vec<Wire>,
    pub channels: Vec<Channel>,
    pub next: PartId,
}

impl Default for Build {
    fn default() -> Self {
        Self { name: "My Machine".into(), parts: Vec::new(), cuts: Vec::new(), ropes: Vec::new(), belts: Vec::new(), wires: Vec::new(), channels: blank_channels(), next: 1 }
    }
}

/// Two halves (part index, node) pressed together at a face.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Contact {
    pub a: (usize, Node),
    pub b: (usize, Node),
    pub cell: IVec3,
    pub dir: IVec3,
}

/// What moves with what.
#[derive(Clone, Debug, Default)]
pub struct Skeleton {
    /// Body number of every half of every part.
    pub body: Vec<Vec<usize>>,
    pub bodies: usize,
    /// Joints as (part, joint index) that still have two different bodies.
    pub joints: Vec<(usize, usize)>,
    /// Joints with both halves stuck to the same body.
    pub locked: Vec<(usize, usize)>,
}

impl Skeleton {
    /// How many half-parts are in each body.
    pub fn sizes(&self) -> Vec<usize> {
        let mut n = vec![0; self.bodies];
        for b in self.body.iter().flatten() {
            n[*b] += 1;
        }
        n
    }
}

struct Union(Vec<usize>);
impl Union {
    fn root(&mut self, mut i: usize) -> usize {
        while self.0[i] != i {
            self.0[i] = self.0[self.0[i]];
            i = self.0[i];
        }
        i
    }
    fn join(&mut self, a: usize, b: usize) {
        let (a, b) = (self.root(a), self.root(b));
        // The lower number wins, so bodies come out in part order.
        self.0[a.max(b)] = a.min(b);
    }
}

/// Something the workbench should point out.
#[derive(Clone, Debug, PartialEq)]
pub struct Problem {
    pub text: String,
    pub part: Option<PartId>,
    /// It will not work at all, as opposed to "are you sure".
    pub serious: bool,
}

impl Build {
    pub fn get(&self, id: PartId) -> Option<&Part> {
        self.parts.iter().find(|p| p.id == id)
    }

    pub fn get_mut(&mut self, id: PartId) -> Option<&mut Part> {
        self.parts.iter_mut().find(|p| p.id == id)
    }

    pub fn index(&self, id: PartId) -> Option<usize> {
        self.parts.iter().position(|p| p.id == id)
    }

    pub fn occupied(&self) -> HashMap<IVec3, (usize, Node)> {
        self.parts.iter().enumerate().flat_map(|(i, p)| p.cells().map(move |(c, n)| (c, (i, n)))).collect()
    }

    /// Would this part overlap anything (other than the parts in `ignore`)?
    pub fn fits(&self, part: &Part, ignore: &[PartId]) -> bool {
        let mine: HashSet<IVec3> = part.cells().map(|(c, _)| c).collect();
        self.parts.iter().filter(|p| !ignore.contains(&p.id)).all(|p| p.cells().all(|(c, _)| !mine.contains(&c)))
    }

    pub fn is_cut(&self, a: PartId, b: PartId) -> bool {
        self.cuts.contains(&(a.min(b), a.max(b)))
    }

    /// Every pair of connecting faces that touch, loose or not.
    pub fn touching(&self) -> Vec<Contact> {
        let mut faces: HashMap<(IVec3, IVec3), (usize, Node)> = HashMap::new();
        let mut out = Vec::new();
        for (i, p) in self.parts.iter().enumerate() {
            for (cell, dir, node) in p.sockets() {
                if let Some(other) = faces.get(&(cell + dir, -dir)) {
                    out.push(Contact { a: *other, b: (i, node), cell, dir });
                }
                faces.insert((cell, dir), (i, node));
            }
        }
        out
    }

    pub fn skeleton(&self) -> Skeleton {
        self.skeleton_with(&self.touching(), &self.cuts.iter().copied().collect())
    }

    /// The skeleton once these parts have come loose from everything they touched.
    pub fn skeleton_without(&self, broken: &[bool]) -> Skeleton {
        let left: Vec<Contact> = self.touching().into_iter().filter(|c| !broken[c.a.0] && !broken[c.b.0]).collect();
        self.skeleton_with(&left, &self.cuts.iter().copied().collect())
    }

    fn skeleton_with(&self, contacts: &[Contact], cuts: &HashSet<(PartId, PartId)>) -> Skeleton {
        let mut start = Vec::with_capacity(self.parts.len());
        let mut total = 0;
        for p in &self.parts {
            start.push(total);
            total += p.def().nodes as usize;
        }
        let mut union = Union((0..total).collect());
        for c in contacts {
            let (a, b) = (self.parts[c.a.0].id, self.parts[c.b.0].id);
            if !cuts.contains(&(a.min(b), a.max(b))) {
                union.join(start[c.a.0] + c.a.1 as usize, start[c.b.0] + c.b.1 as usize);
            }
        }
        let mut number = HashMap::new();
        let mut s = Skeleton::default();
        for (i, p) in self.parts.iter().enumerate() {
            s.body.push((0..p.def().nodes as usize).map(|n| {
                let root = union.root(start[i] + n);
                let next = number.len();
                *number.entry(root).or_insert(next)
            }).collect());
        }
        s.bodies = number.len();
        for (i, p) in self.parts.iter().enumerate() {
            for (j, joint) in p.def().joints.iter().enumerate() {
                let same = s.body[i][joint.a as usize] == s.body[i][joint.b as usize];
                if same { s.locked.push((i, j)) } else { s.joints.push((i, j)) }
            }
        }
        s
    }

    /// Which articulated machine (bodies held together by joints) each body is in.
    pub fn assemblies(&self, s: &Skeleton) -> Vec<usize> {
        let mut union = Union((0..s.bodies).collect());
        for (i, j) in &s.joints {
            let d = &self.parts[*i].def().joints[*j];
            union.join(s.body[*i][d.a as usize], s.body[*i][d.b as usize]);
        }
        (0..s.bodies).map(|b| union.root(b)).collect()
    }

    /// Adds a part. It locks to `onto` first; then to its other neighbours unless that would
    /// jam a joint or fuse a moving arm to the frame, in which case those stay loose.
    pub fn place(&mut self, mut part: Part, onto: Option<PartId>) -> Option<PartId> {
        if !self.fits(&part, &[]) {
            return None;
        }
        let id = self.next;
        self.next += 1;
        part.id = id;
        let plain = part.def().nodes == 1 && !matches!(part.def().family, Family::Drive | Family::Wheels);
        self.parts.push(part);
        let new = self.parts.len() - 1;
        let contacts = self.touching();
        let mut near: Vec<(PartId, bool)> = Vec::new();
        for c in &contacts {
            let other = if c.a.0 == new { c.b } else if c.b.0 == new { c.a } else { continue };
            let p = &self.parts[other.0];
            let frame = other.1 == 0 && !matches!(p.def().family, Family::Drive | Family::Wheels);
            match near.iter_mut().find(|n| n.0 == p.id) {
                Some(n) => n.1 &= frame,
                None => near.push((p.id, frame)),
            }
        }
        near.sort_by_key(|(n, _)| (Some(*n) != onto, *n));
        let mut cuts: HashSet<(PartId, PartId)> = self.cuts.iter().copied().collect();
        // Start loose from everything, then lock on one neighbour at a time.
        cuts.extend(near.iter().map(|(n, _)| (*n, id)));
        let mut before = self.skeleton_with(&contacts, &cuts);
        for (i, (n, frame)) in near.iter().enumerate() {
            let other = self.index(*n).unwrap();
            if plain && *frame && i > 0 {
                let (mine, theirs) = (before.body[new][0], before.body[other][0]);
                let whole = self.assemblies(&before);
                if mine != theirs && whole[mine] == whole[theirs] {
                    continue;
                }
            }
            cuts.remove(&(*n, id));
            let after = self.skeleton_with(&contacts, &cuts);
            if after.locked.len() > before.locked.len() {
                cuts.insert((*n, id));
            } else {
                before = after;
            }
        }
        self.cuts = cuts.into_iter().collect();
        self.cuts.sort_unstable();
        Some(id)
    }

    /// Code-side placing: panics if it does not fit.
    pub fn add(&mut self, id: &str, at: [i32; 3], rot: Orient) -> PartId {
        self.place(Part::new(crate::catalog::kind(id), IVec3::from_array(at), rot), None).unwrap_or_else(|| panic!("{id} does not fit at {at:?}"))
    }

    pub fn remove(&mut self, ids: &[PartId]) {
        self.parts.retain(|p| !ids.contains(&p.id));
        self.cuts.retain(|(a, b)| !ids.contains(a) && !ids.contains(b));
        self.ropes.retain(|r| !ids.contains(&r.a) && !ids.contains(&r.b));
        self.belts.retain(|r| !ids.contains(&r.a) && !ids.contains(&r.b));
        self.wires.retain(|w| !ids.contains(&w.to) && !matches!(w.from, Source::Part(p) if ids.contains(&p)));
    }

    /// Locks two touching parts together, or lets them go. True if they are now loose.
    pub fn toggle_link(&mut self, a: PartId, b: PartId) -> Option<bool> {
        let touch = self.touching().iter().any(|c| { let (x, y) = (self.parts[c.a.0].id, self.parts[c.b.0].id); (x, y) == (a, b) || (y, x) == (a, b) });
        if !touch {
            return None;
        }
        let pair = (a.min(b), a.max(b));
        if self.is_cut(a, b) {
            self.cuts.retain(|c| *c != pair);
            Some(false)
        } else {
            self.cuts.push(pair);
            Some(true)
        }
    }

    pub fn has(&self, test: impl Fn(Device) -> bool) -> bool {
        self.parts.iter().any(|p| p.def().device.is_some_and(&test))
    }

    pub fn receiver(&self) -> Option<&Part> {
        self.parts.iter().find(|p| p.def().device == Some(Device::Receiver))
    }

    /// Connects a source to a device; doing it again removes it. True if connected.
    pub fn toggle_wire(&mut self, from: Source, to: PartId) -> bool {
        if let Some(i) = self.wires.iter().position(|w| w.from == from && w.to == to) {
            self.wires.remove(i);
            return false;
        }
        self.wires.push(Wire { from, to, gain: 1.0 });
        true
    }

    pub fn wire(&mut self, channel: u8, to: PartId, gain: f32) {
        self.wires.push(Wire { from: Source::Channel(channel), to, gain });
    }

    /// Ties a rope, or unties the one that is there. None if an end takes no rope.
    pub fn toggle_rope(&mut self, a: PartId, b: PartId, kind: RopeKind) -> Option<bool> {
        if a == b || self.get(a)?.def().tie.is_none() || self.get(b)?.def().tie.is_none() {
            return None;
        }
        let same = |r: &Rope| (r.a, r.b) == (a, b) || (r.b, r.a) == (a, b);
        if self.ropes.iter().any(same) {
            self.ropes.retain(|r| !same(r));
            return Some(false);
        }
        self.ropes.push(Rope { a, b, kind, slack: 0.0 });
        Some(true)
    }

    /// Runs a belt between two pulleys on parallel shafts, or takes it off.
    pub fn toggle_belt(&mut self, a: PartId, b: PartId) -> Result<bool, &'static str> {
        let same = |r: &Belt| (r.a, r.b) == (a, b) || (r.b, r.a) == (a, b);
        if self.belts.iter().any(same) {
            self.belts.retain(|r| !same(r));
            return Ok(false);
        }
        let (Some(p), Some(q)) = (self.get(a), self.get(b)) else { return Err("Pick two pulleys") };
        if a == b || !matches!(p.def().rim, Some(Rim::Pulley(_))) || !matches!(q.def().rim, Some(Rim::Pulley(_))) {
            return Err("Belts go between two pulleys");
        }
        let (x, y) = (p.orient().apply(IVec3::X), q.orient().apply(IVec3::X));
        if x.dot(y) == 0 {
            return Err("The pulleys must face the same way");
        }
        if (p.at - q.at).dot(x) != 0 {
            return Err("Line the pulleys up side by side");
        }
        self.belts.push(Belt { a, b });
        Ok(true)
    }

    /// Pairs of gears (part indices) whose teeth meet.
    pub fn meshes(&self) -> Vec<(usize, usize)> {
        let gears: Vec<(usize, f32, IVec3, IVec3)> = self.parts.iter().enumerate().filter_map(|(i, p)| match p.def().rim {
            Some(Rim::Gear(r)) => Some((i, r, p.at, p.orient().apply(IVec3::X))),
            _ => None,
        }).collect();
        let mut out = Vec::new();
        for (n, (i, ra, pa, xa)) in gears.iter().enumerate() {
            for (j, rb, pb, xb) in &gears[n + 1..] {
                let d = pb - pa;
                if xa.dot(*xb) != 0 && d.dot(*xa) == 0 && (d.as_vec3().length() - ra - rb).abs() < 0.01 {
                    out.push((*i, *j));
                }
            }
        }
        out
    }

    pub fn bounds(&self) -> Option<(IVec3, IVec3)> {
        let mut cells = self.parts.iter().flat_map(|p| p.cells().map(|c| c.0));
        let first = cells.next()?;
        Some(cells.fold((first, first), |(lo, hi), c| (lo.min(c), hi.max(c))))
    }

    /// The lowest point any collider reaches, in build space.
    pub fn floor(&self) -> f32 {
        self.parts.iter().flat_map(|p| p.def().collide.iter().map(|c| {
            let at = p.point(c.at).y;
            let axis = p.orient().applyf(Vec3::X).y.abs();
            at - match c.solid {
                Solid::Block(s) | Solid::Ramp(s) => p.orient().applyf(s).y.abs() * 0.5,
                Solid::Disc(r, w) => if axis > 0.5 { w * 0.5 } else { r },
                Solid::Ball(r) => r,
            }
        })).fold(f32::INFINITY, f32::min)
    }

    pub fn mass(&self) -> f32 {
        self.parts.iter().map(part_mass).sum()
    }

    /// Balance point, in build space.
    pub fn balance(&self) -> Vec3 {
        let mut sum = Vec3::ZERO;
        for p in &self.parts {
            for c in &p.def().collide {
                sum += p.point(c.at) * collide_mass(p, c);
            }
        }
        sum / self.mass().max(1e-6)
    }

    /// The same part on the other side of the middle line: `plane` is twice its z.
    pub fn mirrored(&self, part: &Part, plane: i32) -> Part {
        self.mirrored_on(part, 2, plane)
    }

    /// Mirrored across world axis `across` (0 swaps front and back, 2 the sides).
    pub fn mirrored_on(&self, part: &Part, across: usize, plane: i32) -> Part {
        let rot = part.orient().mirrored(across, part.def().symmetric);
        let mut twin = Part { rot: rot.0, ..part.clone() };
        let lowest = |cells: Vec<IVec3>| cells.into_iter().reduce(|a, b| a.min(b)).unwrap_or(IVec3::ZERO);
        let want = lowest(part.cells().map(|(mut c, _)| { c[across] = plane - c[across]; c }).collect());
        twin.at = IVec3::ZERO;
        twin.at = want - lowest(twin.cells().map(|(c, _)| c).collect());
        twin.stickers.clear();
        twin
    }

    /// The strength a wire needs on the mirror image of a part, so that the pair works together:
    /// both sides drive the same way, and a steering channel turns the machine.
    pub fn mirrored_gain(&self, part: &Part, twin: &Part, across: usize, from: Source, gain: f32) -> f32 {
        let d = part.def();
        let flip = |mut v: IVec3| { v[across] = -v[across]; v };
        let (was, now) = (part.orient(), twin.orient());
        let steers = || {
            let Source::Channel(c) = from else { return false };
            let ch = &self.channels[c as usize];
            if ch.plus.is_empty() && ch.minus.is_empty() {
                // No buttons yet. The first channel on a motor drives it; a second one steers.
                return self.wires.iter().take_while(|w| w.from != from || w.to != part.id).any(|w| w.to == part.id && matches!(w.from, Source::Channel(_)));
            }
            ch.plus.iter().chain(&ch.minus).any(|c| matches!(c, Ctl::LLeft | Ctl::LRight | Ctl::RLeft | Ctl::RRight | Ctl::DLeft | Ctl::DRight))
        };
        let same = match d.device {
            Some(Device::Motor { .. }) => {
                let axis = d.joints.first().map_or(Vec3::X, |j| j.axis);
                let (a, b) = (was.applyf(axis).round().as_ivec3(), now.applyf(axis).round().as_ivec3());
                // Spins as before; on the other side that only looks backwards on its own shaft.
                a.dot(b) as f32 * if across == 2 && steers() { -1.0 } else { 1.0 }
            }
            Some(Device::Servo { .. }) => {
                let axis = d.joints.first().map_or(Vec3::X, |j| j.axis);
                let (a, b) = (was.applyf(axis).round().as_ivec3(), now.applyf(axis).round().as_ivec3());
                // Steering turns both sides alike; anything else moves like a pair of arms.
                -flip(a).dot(b) as f32 * if across == 2 && steers() { -1.0 } else { 1.0 }
            }
            Some(Device::Tread { .. } | Device::Fan { .. } | Device::Rocket { .. }) => {
                was.apply(IVec3::X).dot(now.apply(IVec3::X)) as f32 * if across == 2 && steers() { -1.0 } else { 1.0 }
            }
            _ => 1.0,
        };
        if same < 0.0 { -gain } else { gain }
    }

    pub fn shift(&mut self, by: IVec3) {
        self.parts.iter_mut().for_each(|p| p.at += by);
    }

    /// Electricity: (most it can use, how much it has).
    pub fn power(&self) -> (f32, f32) {
        let devices = || self.parts.iter().filter_map(|p| p.def().device.map(|d| (p, d)));
        let used = devices().map(|(p, d)| d.draw() * if matches!(d, Device::Motor { .. } | Device::Tread { .. } | Device::Fan { .. } | Device::Winch { .. }) { p.tune } else { 1.0 }).sum();
        (used, devices().map(|(_, d)| d.supply()).sum())
    }

    /// What stands between this machine and working.
    pub fn problems(&self) -> Vec<Problem> {
        let mut out = Vec::new();
        let mut say = |text: String, part: Option<PartId>, serious: bool| out.push(Problem { text, part, serious });
        if self.parts.is_empty() {
            say("Click the baseplate to put down your first part.".into(), None, true);
            return out;
        }
        let Some(receiver) = self.receiver() else {
            say("Add a Receiver (Control drawer). It is the brain, and what must reach the flag.".into(), None, true);
            return out;
        };
        let s = self.skeleton();
        for (i, _) in &s.locked {
            let p = &self.parts[*i];
            say(format!("{} is jammed: both its halves are locked to the same thing.", p.def().name), Some(p.id), true);
        }
        let wired: HashSet<PartId> = self.wires.iter().map(|w| w.to).collect();
        for p in &self.parts {
            let Some(d) = p.def().device else { continue };
            if d.has_input() && !wired.contains(&p.id) && !matches!(d, Device::Light | Device::Horn) {
                say(format!("{} has no wire. Use the wire tool.", p.def().name), Some(p.id), false);
            }
        }
        let used: HashSet<u8> = self.wires.iter().filter_map(|w| match w.from { Source::Channel(c) => Some(c), _ => None }).collect();
        for c in used {
            if self.channels.get(c as usize).is_some_and(|c| c.plus.is_empty() && c.minus.is_empty()) {
                say(format!("Channel {} has no button yet. Open the controller.", c + 1), None, true);
            }
        }
        let (need, have) = self.power();
        if need > have + 0.01 {
            say(format!("Not enough power: uses {need:.1}, has {have:.1}. Everything runs at {:.0}%. Add a battery.", have / need * 100.0), None, false);
        }
        let mut whole = self.assemblies(&s);
        // Ropes hold things together too.
        for r in &self.ropes {
            if let (Some(a), Some(b)) = (self.index(r.a), self.index(r.b)) {
                let (a, b) = (whole[s.body[a][0]], whole[s.body[b][0]]);
                whole.iter_mut().filter(|w| **w == b).for_each(|w| *w = a);
            }
        }
        let main = whole[s.body[self.index(receiver.id).unwrap()][0]];
        let loose: Vec<&Part> = self.parts.iter().enumerate().filter(|(i, _)| whole[s.body[*i][0]] != main).map(|(_, p)| p).collect();
        if let Some(first) = loose.first() {
            say(format!("{} not attached to the machine.", if loose.len() == 1 { format!("{} is", first.def().name) } else { format!("{} parts are", loose.len()) }), Some(first.id), false);
        }
        out
    }
}

pub fn collide_mass(part: &Part, c: &Collide) -> f32 {
    let volume = match c.solid {
        Solid::Block(s) => s.x * s.y * s.z,
        Solid::Ramp(s) => s.x * s.y * s.z * 0.5,
        Solid::Disc(r, w) => std::f32::consts::PI * r * r * w,
        Solid::Ball(r) => 4.19 * r * r * r,
    };
    volume * c.heft * part.def().density.unwrap_or(part.material.stuff().density)
}

pub fn part_mass(part: &Part) -> f32 {
    part.def().collide.iter().map(|c| collide_mass(part, c)).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{all, kind};

    const O: Orient = Orient(0);

    #[test]
    fn touching_bricks_become_one_body() {
        let mut b = Build::default();
        b.add("beam4", [0, 0, 0], O);
        b.add("beam4", [4, 0, 0], O);
        b.add("brick22", [0, 1, 0], O);
        assert_eq!(b.skeleton().bodies, 1);
        assert!(b.place(Part::new(kind("beam1"), IVec3::new(1, 0, 0), O), None).is_none(), "cells are taken");
    }

    #[test]
    fn a_wheel_on_a_motor_is_its_own_body() {
        let mut b = Build::default();
        b.add("beam4", [0, 0, 0], O);
        let side = O.pointing(IVec3::X, IVec3::Z);
        b.add("motor", [1, 0, 2], side);
        b.add("wheel_m", [1, 0, 3], side);
        let s = b.skeleton();
        assert_eq!((s.bodies, s.joints.len(), s.locked.len()), (2, 1, 0));
    }

    #[test]
    fn an_arm_beside_the_frame_stays_loose_but_can_be_locked_by_hand() {
        let mut b = Build::default();
        let frame = b.add("beam8", [0, 0, 0], O);
        b.add("hinge", [8, 0, 0], O);
        // Up from the hinge's far half, then back over the frame.
        let post = b.add("beam1", [9, 1, 0], O);
        let arm = b.place(Part::new(kind("beam4"), IVec3::new(5, 1, 0), O), Some(post)).unwrap();
        assert!(b.is_cut(frame, arm));
        assert_eq!(b.skeleton().bodies, 2);
        assert_eq!(b.toggle_link(frame, arm), Some(false));
        assert_eq!(b.skeleton().locked.len(), 1);
        assert!(b.problems().len() == 1, "no receiver comes first");
    }

    #[test]
    fn a_long_shaft_can_run_through_two_axle_blocks() {
        let mut b = Build::default();
        let up = b.add("beam8", [0, 0, 0], O);
        b.place(Part::new(kind("bearing"), IVec3::new(0, 1, 0), O), Some(up));
        b.place(Part::new(kind("bearing"), IVec3::new(5, 1, 0), O), Some(up));
        b.add("wheel_m", [6, 1, 3], O); // not touching
        b.add("rod4", [1, 1, 0], O);
        let s = b.skeleton();
        assert_eq!(s.locked.len(), 0);
        assert_eq!(s.body[1][1], s.body[2][1], "one shaft through both");
    }

    #[test]
    fn gears_mesh_and_mirrors_mirror() {
        let mut b = Build::default();
        b.add("gear8", [0, 0, 0], O);
        b.add("gear24", [0, 2, 0], O);
        b.add("gear24", [0, 5, 0], O);
        assert_eq!(b.meshes(), vec![(0, 1), (1, 2)]);
        for (k, d) in all().iter().enumerate() {
            for r in (0..24).map(Orient) {
                let p = Part::new(k as Kind, IVec3::new(3, 2, 4), r);
                let q = b.mirrored(&p, 1);
                let mut want: Vec<_> = p.cells().map(|(c, _)| (c.x, c.y, 1 - c.z)).collect();
                let mut got: Vec<_> = q.cells().map(|(c, _)| (c.x, c.y, c.z)).collect();
                want.sort();
                got.sort();
                assert_eq!(want, got, "{} rotated {r:?}", d.id);
            }
        }
    }

    #[test]
    fn belts_and_ropes_only_go_where_they_can() {
        let mut b = Build::default();
        let p = b.add("pulley_s", [0, 0, 0], O);
        let q = b.add("pulley_l", [0, 5, 0], O);
        let far = b.add("pulley_s", [2, 9, 0], O);
        assert_eq!(b.toggle_belt(p, q), Ok(true));
        assert!(b.toggle_belt(p, far).is_err());
        assert_eq!(b.toggle_rope(p, q, RopeKind::Rope), None);
        b.remove(&[q]);
        assert!(b.belts.is_empty());
    }
}
