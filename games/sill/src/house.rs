//! The house with the garden: eight rooms, a deck and a porch on one floor; `house/cabin.rs` is the cabin in
//! the mountains, `house/flat.rs` the apartment in the city, and `house/site.rs` tells them apart. Everything solid is a box along the axes,
//! used for drawing it, walking into it, standing pots on it, and working out its light.
//! `x` runs west to east, `z` north to south, and the floor is at `y = 0`.

mod cabin;
pub mod garden;
mod flat;
pub mod fittings;
mod site;
mod wing;
mod yard;

pub use flat::City;
pub use site::{CABIN, Site, called};
use wing::PARCELS;

use crate::{
    plants::Pile,
    shape::{Cut, Dice, Look, Shape, Stand, hex, smooth},
};
use glam::{Vec2, Vec3};
use oz_engine::clash::{self, Piece};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// From floor to ceiling.
pub const HIGH: f32 = 2.7;
/// How far to either side of a wall a doorway is kept clear.
const DOORSTEP: f32 = 0.9;
/// How far below the floor the ground of the yard is.
pub const LOW: f32 = -0.16;
/// West, north, east, south: where the fence around the yard runs.
const FENCE: [f32; 4] = [-9.0, -10.0, 27.0, 26.0];
/// The way down from the deck: from and to along its south side.
const DOWN: [f32; 2] = [5.9, 7.1];
/// Half as thick as a wall.
const HALF: f32 = 0.1;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Room {
    Living,
    Kitchen,
    Bedroom,
    Bathroom,
    Sunroom,
    Deck,
    Hall,
    Office,
    Storage,
    Porch,
    Cabin,
    CabinNook,
    CabinWork,
    CabinPorch,
    FlatLiving,
    FlatKitchen,
    FlatBedroom,
    FlatBathroom,
    FlatStudy,
    FlatDeck,
}

impl Room {
    /// (Saves and what goes over the wire count on it: new ones come last.)
    pub const ALL: [Room; 20] = [
        Room::Living, Room::Kitchen, Room::Bedroom, Room::Bathroom, Room::Sunroom, Room::Deck, Room::Hall, Room::Office, Room::Storage, Room::Porch,
        Room::Cabin, Room::CabinNook, Room::CabinWork, Room::CabinPorch,
        Room::FlatLiving, Room::FlatKitchen, Room::FlatBedroom, Room::FlatBathroom, Room::FlatStudy, Room::FlatDeck,
    ];

    /// From the corner of the apartment to where it stands.
    fn flat([w, n, e, s]: [f32; 4]) -> [f32; 4] {
        let x = Site::Apartment.origin().x;
        [x + w, n, x + e, s]
    }

    /// West, north, east, south.
    pub fn bounds(self) -> [f32; 4] {
        match self {
            Room::Living => [0.0, 4.0, 7.0, 10.0],
            Room::Kitchen => [7.0, 4.0, 13.0, 10.0],
            Room::Bedroom => [0.0, 0.0, 5.0, 4.0],
            Room::Bathroom => [5.0, 0.0, 8.0, 4.0],
            Room::Sunroom => [8.0, 0.0, 13.0, 4.0],
            Room::Deck => [0.0, 10.0, 13.0, 13.5],
            Room::Hall => [13.0, 4.0, 15.5, 10.0],
            Room::Office => [15.5, 4.0, 19.0, 7.0],
            Room::Storage => [15.5, 7.0, 19.0, 10.0],
            Room::Porch => [13.0, 1.8, 15.6, 4.0],
            Room::Cabin => [CABIN.x, 0.0, CABIN.x + 5.0, 6.0],
            Room::CabinNook => [CABIN.x + 5.0, 0.0, CABIN.x + 9.0, 3.0],
            Room::CabinWork => [CABIN.x + 5.0, 3.0, CABIN.x + 9.0, 6.0],
            Room::CabinPorch => [CABIN.x, 6.0, CABIN.x + 9.0, 8.5],
            Room::FlatLiving => Self::flat([6.0, 3.6, 11.0, 7.6]),
            Room::FlatKitchen => Self::flat([0.0, 3.6, 6.0, 7.6]),
            Room::FlatBedroom => Self::flat([0.0, 0.0, 4.0, 3.6]),
            Room::FlatBathroom => Self::flat([4.0, 0.0, 6.4, 3.6]),
            Room::FlatStudy => Self::flat([6.4, 0.0, 11.0, 3.6]),
            Room::FlatDeck => Self::flat([0.0, 7.6, 11.6, 9.9]),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Room::Living => "LIVING ROOM",
            Room::Kitchen => "KITCHEN",
            Room::Bedroom => "BEDROOM",
            Room::Bathroom => "BATHROOM",
            Room::Sunroom => "SUNROOM",
            Room::Deck => "DECK",
            Room::Hall => "HALL",
            Room::Office => "OFFICE",
            Room::Storage => "STORAGE ROOM",
            Room::Porch => "FRONT DOOR",
            Room::Cabin => "CABIN",
            Room::CabinNook => "CABIN BEDROOM",
            Room::CabinWork => "WORKROOM",
            Room::CabinPorch => "CABIN PORCH",
            Room::FlatLiving => "LIVING ROOM",
            Room::FlatKitchen => "KITCHEN",
            Room::FlatBedroom => "BEDROOM",
            Room::FlatBathroom => "BATHROOM",
            Room::FlatStudy => "STUDY",
            Room::FlatDeck => "ROOF DECK",
        }
    }

    pub fn at(p: Vec3) -> Option<Room> {
        Self::ALL.into_iter().find(|r| {
            let [w, n, e, s] = r.bounds();
            p.x >= w && p.x < e && p.z >= n && p.z < s
        })
    }

    /// Where its lamp hangs; there is none on the deck.
    pub fn lamp(self) -> Option<Vec3> {
        match self {
            Room::Living => Some(Vec3::new(2.25, 2.1, 7.25)),
            Room::Kitchen => Some(Vec3::new(10.1, 1.75, 6.7)),
            Room::Bedroom => Some(Vec3::new(2.5, 2.3, 2.4)),
            Room::Bathroom => Some(Vec3::new(6.5, 2.45, 2.2)),
            Room::Sunroom => Some(Vec3::new(10.5, 2.35, 2.0)),
            Room::Deck => None,
            Room::Hall => Some(Vec3::new(14.3, 2.3, 7.2)),
            Room::Office => Some(Vec3::new(17.2, 2.3, 5.4)),
            Room::Storage => Some(Vec3::new(17.2, 2.45, 8.4)),
            Room::Porch => Some(Vec3::new(13.3, 1.98, 3.8)),
            Room::Cabin => Some(CABIN + Vec3::new(3.1, 1.95, 3.55)),
            Room::CabinNook => Some(CABIN + Vec3::new(6.3, 2.2, 1.7)),
            Room::CabinWork => Some(CABIN + Vec3::new(7.4, 2.45, 4.4)),
            Room::CabinPorch => Some(CABIN + Vec3::new(4.3, 1.98, 6.2)),
            Room::FlatLiving => Some(Site::Apartment.origin() + Vec3::new(9.4, 2.15, 5.4)),
            Room::FlatKitchen => Some(Site::Apartment.origin() + Vec3::new(2.4, 1.75, 5.25)),
            Room::FlatBedroom => Some(Site::Apartment.origin() + Vec3::new(1.6, 2.25, 2.6)),
            Room::FlatBathroom => Some(Site::Apartment.origin() + Vec3::new(5.2, 2.45, 2.0)),
            Room::FlatStudy => Some(Site::Apartment.origin() + Vec3::new(8.4, 2.25, 1.9)),
            Room::FlatDeck => Some(Site::Apartment.origin() + Vec3::new(5.45, 1.98, 7.8)),
        }
    }
}

/// A box nobody walks through.
#[derive(Clone, Copy, Debug)]
pub struct Solid {
    pub lo: Vec3,
    pub hi: Vec3,
    pub colour: Vec3,
    /// So thin that feet and pots take no notice of its edge.
    pub flat: bool,
    /// Large enough to matter to the light.
    pub shades: bool,
}

/// A way in for the sun: a middle, half its size, and the axis it faces along.
#[derive(Clone, Copy, Debug)]
pub struct Opening {
    pub at: Vec3,
    pub half: Vec3,
    pub axis: usize,
}

/// The floor in a doorway and a step to either side of it, seen from above.
#[derive(Clone, Copy, Debug)]
pub struct Doorway {
    pub lo: Vec2,
    pub hi: Vec2,
}

impl Doorway {
    /// Whether something round stands in the way there.
    pub fn blocked_by(&self, at: Vec2, r: f32) -> bool {
        at.clamp(self.lo, self.hi).distance(at) < r
    }
}

pub struct House {
    pub solids: Vec<Solid>,
    pub openings: Vec<Opening>,
    /// What does not move, by what it is covered with.
    pub looks: Pile,
    /// The garden, which has light enough of its own.
    pub garden: Pile,
    /// The roof, which is out in the same light.
    pub roof: Pile,
    /// All of these of the cabin, and of the apartment.
    pub cabin: Piles,
    pub flat: Piles,
    /// What is seen from the apartment.
    pub city: City,
    /// The bulbs of each room, drawn only while they are lit.
    pub bulbs: Vec<(Room, Shape)>,
    /// The floor that has to stay clear so that one can walk from room to room.
    pub doorways: Vec<Doorway>,
    /// Where a can is filled.
    pub taps: Vec<Tap>,
    /// What has to be looked at to use a computer, and what its screen shows light from.
    pub computers: Vec<(Vec3, Vec3)>,
    pub screens: Vec<Shape>,
    /// Where the heads of the sprinklers stand, for whoever buys them.
    pub sprinklers: Vec<Vec3>,
    /// What has to be looked at to go to sleep.
    pub beds: Vec<(Vec3, Vec3)>,
    /// Where seeds, pots and soil are kept: three of them in each place.
    pub racks: Vec<(Vec3, Vec3)>,
    /// The paving in the yards.
    pub strips: Vec<Strip>,
    /// What lies and stands on the ground of the yards, to see that none of it is in another.
    pub laid: Vec<Piece>,
    /// What goes around the yards: nothing is put on it.
    pub fences: Vec<(Vec3, Vec3)>,
    /// What one can sit down on out there.
    pub seats: Vec<Seat>,
    /// While it is built: what its roof is covered with, and whether its walls are of logs.
    roofing: Roofing,
    logs: bool,
}

/// What is drawn of a house.
#[derive(Default)]
pub struct Piles {
    pub looks: Pile,
    pub garden: Pile,
    pub roof: Pile,
}

/// The colours of a roof, and what the wall under its ends is made of.
#[derive(Clone, Copy)]
struct Roofing {
    tiles: u32,
    ridge: u32,
    gable: (Look, u32),
    trim: u32,
}

/// Paving in the yard: all that is so near to a line.
#[derive(Clone, Debug)]
pub struct Strip {
    pub line: Vec<Vec2>,
    pub half: f32,
    /// How high it is, with the floor of the house at 0.
    pub high: f32,
}

impl Strip {
    /// How far a place is from its line.
    fn off(&self, p: Vec2) -> f32 {
        let one = self.line.first().map_or(f32::MAX, |a| a.distance(p));
        self.line.windows(2).map(|w| {
            let along = w[1] - w[0];
            (w[0] + along * ((p - w[0]).dot(along) / along.length_squared().max(1e-6)).clamp(0.0, 1.0)).distance(p)
        }).fold(one, f32::min)
    }
}

/// Something to sit on, out in a yard.
#[derive(Clone, Copy, Debug)]
pub struct Seat {
    /// What has to be looked at.
    pub lo: Vec3,
    pub hi: Vec3,
    /// Where the feet of whoever sits there are, and which way they look.
    pub at: Vec3,
    pub yaw: f32,
}

/// Where a can is filled.
#[derive(Clone, Copy, Debug)]
pub struct Tap {
    /// What has to be looked at.
    pub lo: Vec3,
    pub hi: Vec3,
    /// Where the water comes out, and where the can stands under it, turned so far.
    pub spout: Vec3,
    pub stand: Vec3,
    pub turn: f32,
    /// The top of the post it is on, out in the yard, where a hose can be hung up.
    pub hose: Option<Vec3>,
}

/// What a ray met first.
#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub far: f32,
    pub at: Vec3,
    pub normal: Vec3,
    pub which: usize,
}

/// How far along a ray enters a box, and through which axis; none from inside it.
pub fn enters(from: Vec3, way: Vec3, most: f32, lo: Vec3, hi: Vec3) -> Option<(f32, usize)> {
    let (mut near, mut far, mut axis) = (0.0, most, None);
    for k in 0..3 {
        let inverse = 1.0 / if way[k].abs() < 1e-9 { 1e-9 } else { way[k] };
        let (a, b) = ((lo[k] - from[k]) * inverse, (hi[k] - from[k]) * inverse);
        if a.min(b) > near {
            (near, axis) = (a.min(b), Some(k));
        }
        far = far.min(a.max(b));
        if near > far {
            return None;
        }
    }
    axis.map(|k| (near, k))
}

pub fn cast(solids: &[Solid], from: Vec3, way: Vec3, most: f32) -> Option<Hit> {
    let (mut best, mut found) = (most, None);
    for (i, s) in solids.iter().enumerate() {
        if let Some((t, k)) = enters(from, way, best, s.lo, s.hi) {
            (best, found) = (t, Some((i, k)));
        }
    }
    found.map(|(which, k)| {
        let mut normal = Vec3::ZERO;
        normal[k] = -way[k].signum();
        Hit { far: best, at: from + way * best, normal, which }
    })
}

/// The colours of the house.
mod paint {
    pub const WALL: u32 = 0xece4d6;
    pub const CEILING: u32 = 0xf4f1ea;
    pub const TRIM: u32 = 0xf2eee6;
    pub const OAK: u32 = 0xb98a58;
    pub const WALNUT: u32 = 0x6e4a30;
    pub const PINE: u32 = 0xd2ab78;
    pub const FLOOR: u32 = 0xa87a4e;
    pub const SOFA: u32 = 0x5c7065;
    pub const CUSHION: u32 = 0xc98a4b;
    pub const LINEN: u32 = 0xe9e2d4;
    pub const WHITE: u32 = 0xf3f1ec;
    pub const STEEL: u32 = 0xc9cbcc;
    pub const BLACK: u32 = 0x24221f;
    pub const WORKTOP: u32 = 0xd9d5cc;
    pub const CABINET: u32 = 0x53665a;
    pub const MUG: u32 = 0x39586e;
    pub const DECK: u32 = 0x9c7a57;
    pub const BRASS: u32 = 0xb58d4e;
}
use paint::*;

/// What becomes of a box besides being drawn.
#[derive(Clone, Copy, PartialEq)]
enum Is {
    /// In the way of everything.
    Solid,
    /// In the way, but too small for the light to notice.
    Slight,
    /// A carpet: something to stand on, not to trip over.
    Flat,
    /// Only to look at.
    Air,
}

/// A hole in a wall, from `a` to `b` along it.
#[derive(Clone, Copy)]
struct Hole {
    a: f32,
    b: f32,
    low: f32,
    high: f32,
    window: bool,
    /// Whether the sky is on the other side.
    outside: bool,
    /// Which way the sill sticks out, if there is one.
    sill: f32,
}

fn window(a: f32, b: f32, low: f32, high: f32, sill: f32) -> Hole {
    Hole { a, b, low, high, window: true, outside: true, sill }
}
fn door(a: f32, b: f32) -> Hole {
    Hole { a, b, low: 0.0, high: 2.12, window: false, outside: false, sill: 0.0 }
}

#[derive(Clone, Copy, PartialEq)]
enum Runs {
    /// Along x, at a z.
    East,
    /// Along z, at an x.
    South,
}

/// How far a gable's edge stands out over its wall.
const GABLE: f32 = 0.28;

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

impl House {
    fn empty() -> Self {
        Self {
            solids: Vec::new(), openings: Vec::new(), looks: Pile::new(), garden: Pile::new(), roof: Pile::new(), cabin: Piles::default(), flat: Piles::default(), city: City::default(), bulbs: Vec::new(), doorways: Vec::new(), taps: Vec::new(), sprinklers: Vec::new(), computers: Vec::new(), screens: Vec::new(), beds: Vec::new(), racks: Vec::new(), strips: Vec::new(), laid: Vec::new(), fences: Vec::new(), seats: Vec::new(),
            roofing: Roofing { tiles: 0x8f5743, ridge: 0x8f5743, gable: (Look::Plaster, WALL), trim: TRIM }, logs: false,
        }
    }

    /// All of them.
    pub fn new() -> Self {
        let mut h = Self::empty();
        h.shell();
        h.deck();
        h.living_room();
        h.kitchen();
        h.bedroom();
        h.bathroom();
        h.sunroom();
        h.wing();
        h.lamps(Site::House);
        h.outside();
        h.roof();
        (h.cabin, _) = h.take_in(Self::cabin(), CABIN);
        (h.flat, h.city) = h.take_in(Self::flat(), Site::Apartment.origin());
        h.sprinklers = h.heads();
        h
    }

    /// Adds another house where it stands, and returns what is drawn of it.
    fn take_in(&mut self, mut other: Self, at: Vec3) -> (Piles, City) {
        other.shift(at);
        let piles = Piles { looks: std::mem::take(&mut other.looks), garden: std::mem::take(&mut other.garden), roof: std::mem::take(&mut other.roof) };
        let city = std::mem::take(&mut other.city);
        self.join(other, Vec3::ZERO);
        (piles, city)
    }

    /// Beside the beds, on whichever side of one there is room, and not too close together.
    fn heads(&self) -> Vec<Vec3> {
        const APART: f32 = 3.2;
        /// Beyond the wall of a bed, and how much room one needs.
        const BESIDE: f32 = 0.13;
        const ROOM: f32 = 0.12;
        let hulls: Vec<(Vec3, Vec3)> = Site::ALL.into_iter().flat_map(garden::beds).map(|(kind, at, turn)| kind.hull(at, turn)).collect();
        let clear = |p: Vec3, lo: Vec3, hi: Vec3| p.x < lo.x - ROOM || p.x > hi.x + ROOM || p.z < lo.z - ROOM || p.z > hi.z + ROOM || hi.y < LOW + 0.05 || lo.y > 1.0;
        let free = |p: Vec3| !Self::indoors(p) && !self.paved(p) && self.solids.iter().all(|s| clear(p, s.lo, s.hi)) && hulls.iter().all(|(lo, hi)| clear(p, *lo, *hi));
        let mut all: Vec<Vec3> = Vec::new();
        for (lo, hi) in &hulls {
            let middle = ((*lo + *hi) * 0.5).with_y(LOW);
            let half = (*hi - *lo) * 0.5 + BESIDE;
            let around = [middle + Vec3::Z * half.z, middle + Vec3::X * half.x, middle - Vec3::Z * half.z, middle - Vec3::X * half.x];
            let at = around.into_iter().find(|p| free(*p));
            all.extend(at.filter(|at| all.iter().all(|a| a.distance(*at) > APART)));
        }
        all
    }

    /// Moves all of it.
    fn shift(&mut self, by: Vec3) {
        let flat = Vec2::new(by.x, by.z);
        for s in self.looks.values_mut().chain(self.garden.values_mut()).chain(self.roof.values_mut()).chain(self.bulbs.iter_mut().map(|b| &mut b.1)).chain(&mut self.screens).chain(self.city.houses.values_mut()).chain([&mut self.city.lit]) {
            for p in &mut s.pos {
                *p = (Vec3::from_array(*p) + by).to_array();
            }
        }
        for s in &mut self.solids {
            (s.lo, s.hi) = (s.lo + by, s.hi + by);
        }
        for o in &mut self.openings {
            o.at += by;
        }
        for d in &mut self.doorways {
            (d.lo, d.hi) = (d.lo + flat, d.hi + flat);
        }
        for t in &mut self.taps {
            (t.lo, t.hi, t.spout, t.stand) = (t.lo + by, t.hi + by, t.spout + by, t.stand + by);
            t.hose = t.hose.map(|post| post + by);
        }
        for s in &mut self.seats {
            (s.lo, s.hi, s.at) = (s.lo + by, s.hi + by, s.at + by);
        }
        for b in self.computers.iter_mut().chain(&mut self.beds).chain(&mut self.racks).chain(&mut self.fences) {
            *b = (b.0 + by, b.1 + by);
        }
        for p in self.strips.iter_mut().flat_map(|s| &mut s.line).chain(self.laid.iter_mut().flat_map(|p| &mut p.rim)) {
            *p += flat;
        }
    }

    /// Adds what was built by itself, so far from where it was built.
    fn join(&mut self, mut other: Self, by: Vec3) {
        other.shift(by);
        for (to, from) in [(&mut self.looks, other.looks), (&mut self.garden, other.garden), (&mut self.roof, other.roof)] {
            for (look, shape) in from {
                to.entry(look).or_default().join(shape);
            }
        }
        self.solids.append(&mut other.solids);
        self.openings.append(&mut other.openings);
        self.bulbs.append(&mut other.bulbs);
        self.doorways.append(&mut other.doorways);
        self.taps.append(&mut other.taps);
        self.computers.append(&mut other.computers);
        self.screens.append(&mut other.screens);
        self.beds.append(&mut other.beds);
        self.racks.append(&mut other.racks);
        self.strips.append(&mut other.strips);
        self.laid.append(&mut other.laid);
        self.fences.append(&mut other.fences);
        self.seats.append(&mut other.seats);
    }

    /// Whether a place is on the floor of the house, the deck or the porch.
    pub fn indoors(p: Vec3) -> bool {
        Site::at(p).floors().iter().any(|[w, n, e, s]| p.x >= *w && p.x <= *e && p.z >= *n && p.z <= *s)
    }

    /// Everything on the ground of the yards that is in something else, in words: there should be nothing. The beds
    /// that come with the houses are looked at as well.
    pub fn clashes(&self) -> Vec<String> {
        /// Metres that are taken for touching.
        const TOUCHES: f32 = 0.005;
        let flat = |p: Vec3| Vec2::new(p.x, p.z);
        let beds = Site::ALL.into_iter().flat_map(garden::beds).map(|(kind, at, turn)| {
            let (lo, hi) = kind.hull(at, turn);
            let (lo2, hi2) = (flat(lo), flat(hi));
            if kind.is_round() { Piece::round("a round bed", (lo2 + hi2) * 0.5, (hi2.x - lo2.x) * 0.5, lo.y, hi.y) } else { Piece::slab("a bed", lo2, hi2, lo.y, hi.y) }
        });
        let all: Vec<Piece> = self.laid.iter().cloned().chain(beds).collect();
        // (The rows of the path are one thing, and so is what they belong to.)
        clash::report(&all, TOUCHES).into_iter().filter(|line| line.matches("the path").count() < 2).collect()
    }

    /// Whether something at a place would be on a fence, a hedge or the wall around a yard, or hang on it.
    pub fn on_fence(&self, at: Vec3, hangs: bool, r: f32) -> bool {
        let near = if hangs { r + 0.1 } else { 0.02 };
        self.fences.iter().any(|(lo, hi)| {
            let off = at - at.clamp(*lo, *hi);
            off.x.abs().max(off.z.abs()) < near && at.y < hi.y + 0.1 && (hangs || at.y > hi.y - 0.1)
        })
    }

    /// How high the ground is there, indoors and out.
    pub fn ground(&self, p: Vec3) -> f32 {
        if Self::indoors(p) {
            return 0.0;
        }
        let at = Vec2::new(p.x, p.z);
        self.strips.iter().filter(|s| s.off(at) < s.half).map(|s| s.high).fold(LOW, f32::max)
    }

    /// Whether one walks on stone there, out in the yard.
    pub fn paved(&self, p: Vec3) -> bool {
        let at = Vec2::new(p.x, p.z);
        self.strips.iter().any(|s| s.off(at) < s.half)
    }

    fn of(&mut self, look: Look) -> &mut Shape {
        self.looks.entry(look).or_default()
    }

    fn solid(&mut self, lo: Vec3, hi: Vec3, colour: u32, is: Is) {
        if is != Is::Air {
            self.solids.push(Solid { lo, hi, colour: hex(colour), flat: is == Is::Flat, shades: is == Is::Solid });
        }
    }

    /// A box with its edges broken by a few millimetres.
    fn put(&mut self, lo: Vec3, hi: Vec3, colour: u32, look: Look, is: Is) {
        self.of(look).block(lo, hi, hex(colour), 0.005, false);
        self.solid(lo, hi, colour, is);
    }

    /// Walls, floors and ceilings, which meet without a seam.
    fn slab(&mut self, lo: Vec3, hi: Vec3, colour: u32, look: Look) {
        self.of(look).block(lo, hi, hex(colour), 0.0, false);
        self.solid(lo, hi, colour, Is::Solid);
    }

    fn cushion(&mut self, lo: Vec3, hi: Vec3, colour: u32, look: Look, round: f32, is: Is) {
        self.of(look).block(lo, hi, hex(colour), round, true);
        self.solid(lo, hi, colour, is);
    }

    fn wall(&mut self, runs: Runs, at: f32, from: f32, to: f32, holes: &[Hole]) {
        let place = |a: f32, b: f32, low: f32, high: f32, near: f32, far: f32| match runs {
            Runs::East => (v(a, low, at + near), v(b, high, at + far)),
            Runs::South => (v(at + near, low, a), v(at + far, high, b)),
        };
        let plain = |h: &mut Self, a: f32, b: f32, low: f32, high: f32| {
            if b - a > 0.001 && high - low > 0.001 {
                if h.logs {
                    return h.log_wall(runs, at, [a, b], [low, high]);
                }
                let (lo, hi) = place(a, b, low, high, -HALF, HALF);
                h.slab(lo, hi, WALL, Look::Plaster);
                if low == 0.0 {
                    for (near, far) in [(-HALF - 0.014, -HALF), (HALF, HALF + 0.014)] {
                        let (lo, hi) = place(a, b, 0.0, 0.1, near, far);
                        h.put(lo, hi, TRIM, Look::Paint, Is::Air);
                    }
                }
            }
        };
        let trim = |h: &mut Self, a: f32, b: f32, low: f32, high: f32, near: f32, far: f32, is: Is| {
            let (lo, hi) = place(a, b, low, high, near, far);
            h.put(lo, hi, TRIM, Look::Paint, is);
        };
        const FRAME: f32 = 0.05;
        const CASING: f32 = 0.07;
        /// Trims overlap a little, so that no light shows between them.
        const LAP: f32 = 0.006;
        let mut done = from;
        for o in holes {
            plain(self, done, o.a, 0.0, HIGH);
            plain(self, o.a, o.b, 0.0, o.low);
            plain(self, o.a, o.b, o.high, HIGH);
            let deep = if o.window { 0.06 } else { HALF + 0.02 };
            trim(self, o.a, o.a + FRAME, o.low, o.high, -deep, deep, Is::Air);
            trim(self, o.b - FRAME, o.b, o.low, o.high, -deep, deep, Is::Air);
            trim(self, o.a, o.b, o.high - FRAME, o.high, -deep, deep, Is::Air);
            for (near, far) in [(-HALF - 0.018, -HALF), (HALF, HALF + 0.018)] {
                trim(self, o.a - CASING, o.a + LAP, o.low, o.high + CASING, near, far, Is::Air);
                trim(self, o.b - LAP, o.b + CASING, o.low, o.high + CASING, near, far, Is::Air);
                trim(self, o.a - CASING, o.b + CASING, o.high - LAP, o.high + CASING, near, far, Is::Air);
            }
            if o.window {
                trim(self, o.a, o.b, o.low, o.low + FRAME, -0.06, 0.06, Is::Air);
                let panes = ((o.b - o.a) / 0.85).round() as i32;
                for i in 1..panes {
                    let m = o.a + (o.b - o.a) * i as f32 / panes as f32;
                    trim(self, m - 0.02, m + 0.02, o.low, o.high, -0.03, 0.03, Is::Air);
                }
                let m = o.low + (o.high - o.low) * 0.62;
                trim(self, o.a, o.b, m - 0.014, m + 0.014, -0.025, 0.025, Is::Air);
                let (near, far) = if o.sill > 0.0 { (-HALF, HALF + 0.22) } else { (-HALF - 0.22, HALF) };
                trim(self, o.a - 0.1, o.b + 0.1, o.low - 0.035, o.low + 0.005, near, far, Is::Slight);
            } else {
                let (lo, hi) = place(o.a, o.b, 0.0, 0.012, -HALF - 0.02, HALF + 0.02);
                self.put(lo, hi, OAK, Look::Wood, Is::Flat);
                let (lo, hi) = place(o.a, o.b, 0.0, 0.0, -DOORSTEP, DOORSTEP);
                self.doorways.push(Doorway { lo: Vec2::new(lo.x, lo.z), hi: Vec2::new(hi.x, hi.z) });
            }
            if o.outside {
                let (lo, hi) = place(o.a + FRAME, o.b - FRAME, o.low + FRAME, o.high - FRAME, 0.0, 0.0);
                self.openings.push(Opening { at: (lo + hi) * 0.5, half: (hi - lo) * 0.5, axis: if runs == Runs::East { 2 } else { 0 } });
            }
            done = o.b;
        }
        plain(self, done, to, 0.0, HIGH);
    }

    fn shell(&mut self) {
        // Holes go from west to east and from north to south.
        self.wall(Runs::East, 10.0, -0.1, 19.1, &[window(0.7, 2.5, 0.75, 2.25, -1.0), Hole { high: 2.25, outside: true, ..door(3.1, 4.7) }, window(5.2, 6.5, 0.75, 2.25, -1.0), window(8.0, 11.2, 1.12, 2.25, -1.0), window(13.7, 14.9, 0.9, 2.2, -1.0), window(16.6, 17.8, 1.5, 2.2, -1.0)]);
        self.wall(Runs::East, 0.0, -0.1, 13.1, &[window(1.5, 3.5, 0.9, 2.2, 1.0), window(6.0, 7.0, 1.4, 2.2, 1.0), window(8.5, 12.5, 0.75, 2.35, 1.0)]);
        self.wall(Runs::South, 0.0, 0.1, 9.9, &[window(1.2, 2.8, 0.9, 2.2, 1.0), window(5.8, 8.2, 0.75, 2.25, 1.0)]);
        self.wall(Runs::South, 13.0, 0.1, 9.9, &[window(0.6, 3.4, 0.75, 2.35, -1.0), Hole { high: 2.3, ..door(5.5, 7.1) }]);
        self.wall(Runs::East, 4.0, 0.1, 12.9, &[door(3.6, 4.5), door(5.6, 6.45), door(9.6, 11.2)]);
        self.wall(Runs::South, 7.0, 4.1, 9.9, &[Hole { high: 2.3, ..door(5.6, 8.4) }]);
        self.wall(Runs::South, 5.0, 0.1, 3.9, &[]);
        self.wall(Runs::South, 8.0, 0.1, 3.9, &[]);
        self.slab(v(0.0, -0.12, 4.0), v(13.0, 0.0, 10.0), FLOOR, Look::Boards);
        self.slab(v(0.0, -0.12, 0.0), v(5.0, 0.0, 4.0), FLOOR, Look::Boards);
        self.slab(v(5.0, -0.12, 0.0), v(8.0, 0.0, 4.0), 0xd8d6d0, Look::Tiles);
        self.slab(v(8.0, -0.12, 0.0), v(13.0, 0.0, 4.0), 0xb4694a, Look::Tiles);
        // The ceiling, with a skylight over the sunroom.
        let top = HIGH + 0.2;
        for (w, n, e, s) in [(-0.1, 3.5, 13.1, 10.1), (-0.1, -0.1, 8.5, 3.5), (8.5, -0.1, 13.1, 0.5), (12.5, 0.5, 13.1, 3.5)] {
            self.slab(v(w, HIGH, n), v(e, top, s), CEILING, Look::Plaster);
        }
        for i in 0..5 {
            let x = 8.5 + i as f32;
            self.put(v(x - 0.03, HIGH + 0.06, 0.5), v(x + 0.03, HIGH + 0.14, 3.5), TRIM, Look::Paint, Is::Slight);
        }
        for z in [0.53, 2.0, 3.47] {
            self.put(v(8.5, HIGH + 0.06, z - 0.03), v(12.5, HIGH + 0.14, z + 0.03), TRIM, Look::Paint, Is::Slight);
        }
        self.openings.push(Opening { at: v(10.5, HIGH + 0.1, 2.0), half: v(1.95, 0.0, 1.45), axis: 1 });
    }

    /// One side of a roof: from an eave (its two ends) up to the ridge, in courses that lie over one
    /// another like tiles do.
    fn slope(&mut self, a: Vec3, b: Vec3, rise: Vec3, tiles: u32) {
        /// How much of the slope a course shows, and how thick a tile is.
        const COURSE: f32 = 0.27;
        const TILE: f32 = 0.032;
        let along = b - a;
        let up = along.cross(rise).normalize_or(Vec3::Y);
        let up = if up.y < 0.0 { -up } else { up };
        let many = (rise.length() / COURSE).round().max(1.0) as usize;
        let mut dice = Dice::new(tiles);
        let roof = self.roof.entry(Look::Tiles).or_default();
        for i in 0..many {
            let (from, to) = (rise * (i as f32 / many as f32), rise * ((i + 1) as f32 / many as f32));
            // Weathered, each course a little otherwise.
            let shade = hex(tiles) * (0.88 + dice.roll() * 0.2);
            let (low, high) = (up * TILE, up * TILE * 0.25);
            let (wide, deep) = (along.length(), (to - from).length());
            let mut face = |corners: [Vec3; 4], n: Vec3, size: Vec2| {
                let uv = [Vec2::ZERO, Vec2::new(size.x, 0.0), size, Vec2::new(0.0, size.y)];
                let at: Vec<u32> = corners.iter().zip(uv).map(|(p, uv)| roof.point(*p, n, uv, along, shade)).collect();
                roof.quad(at[0], at[1], at[2], at[3]);
            };
            face([a + from + low, b + from + low, b + to + high, a + to + high], up, Vec2::new(wide, deep));
            face([a + from, b + from, b + from + low, a + from + low], -rise.normalize_or(Vec3::X), Vec2::new(wide, TILE));
        }
    }

    /// Two slopes that meet in a ridge, with boards along the edges, gutters, and walls under the ends.
    /// `eaves` are the middles of the lower edges, `ridge` its two ends.
    fn gable(&mut self, ridge: [Vec3; 2], eaves: [Vec3; 2], past: [f32; 2], ends: [bool; 2]) {
        /// How thick the boards along the edges are.
        const EDGE: f32 = 0.03;
        let Roofing { tiles, ridge: ridge_colour, gable, trim: edges } = self.roofing;
        let along = (ridge[1] - ridge[0]).normalize_or(Vec3::X);
        for (k, eave) in eaves.into_iter().enumerate() {
            let on = |end: Vec3| eave + along * (end - eave).dot(along);
            let rise = ridge[0] - on(ridge[0]);
            // Past the walls, on down the same slope.
            let level = Vec3::new(rise.x, 0.0, rise.z);
            let over = rise * (past[k] / level.length().max(0.01));
            let (a, b) = (on(ridge[0]) - over, on(ridge[1]) - over);
            self.slope(a, b, rise + over, tiles + k as u32);
            let trim = self.roof.entry(Look::Paint).or_default();
            let away = -level.normalize_or(Vec3::X);
            // The underside, a board along the edge, and a gutter before it.
            let first: Vec<u32> = [a, b, b + over, a + over].iter().map(|p| trim.point(*p - Vec3::Y * 0.012, Vec3::NEG_Y, Vec2::new(p.x, p.z), along, hex(edges))).collect();
            trim.quad(first[0], first[1], first[2], first[3]);
            trim.plank([a, b], Vec3::NEG_Y * 0.15, -away * EDGE, hex(edges));
            let gutter = away * 0.06 - Vec3::Y * 0.045;
            trim.tube(&[a + gutter, b + gutter], 14, None, |_| 0.058, |_| hex(0x5a5550));
            // (A tube has no ends of its own: one would look right through it.)
            for end in [a, b] {
                trim.ball(end + gutter, 0.058, hex(0x5a5550), 14, 1.0);
            }
        }
        let ridge_up = Vec3::Y * 0.02;
        self.roof.entry(Look::Terracotta).or_default().tube(&[ridge[0] + ridge_up, ridge[1] + ridge_up], 14, None, |_| 0.075, |_| hex(ridge_colour));
        for (i, end) in ridge.into_iter().enumerate() {
            if !ends[i] {
                continue;
            }
            // The wall goes on up under the roof, a little in from its edge.
            let out = if i == 0 { -along } else { along };
            let inward = -out * GABLE;
            let foot = eaves.map(|e| e + along * (end - e).dot(along) + inward);
            let wall = self.roof.entry(gable.0).or_default();
            let at: Vec<u32> = [foot[0], foot[1], end + inward].iter().map(|p| wall.point(*p, out, Vec2::new(p.x + p.z, p.y), along.cross(Vec3::Y), hex(gable.1))).collect();
            wall.tri(at[0], at[1], at[2]);
            // Boards along the slanting edges.
            let trim = self.roof.entry(Look::Paint).or_default();
            for (k, e) in eaves.into_iter().enumerate() {
                /// As high as the lowest course of tiles, so that nobody looks in under them from the side.
                const OVER: f32 = 0.036;
                let from = e + along * (end - e).dot(along);
                let rise = end - from;
                // (Down past the walls as the tiles do.)
                let from = from - rise * (past[k] / Vec3::new(rise.x, 0.0, rise.z).length().max(0.01));
                trim.plank([from + Vec3::Y * OVER, end + Vec3::Y * OVER], Vec3::NEG_Y * (0.16 + OVER), -out * EDGE, hex(edges));
                // And the underside of what stands out over the wall: tiles are only to be seen from above.
                let (low, back) = (Vec3::NEG_Y * 0.012, inward * 1.05);
                let under: Vec<u32> = [from, end, end + back, from + back].iter().map(|p| trim.point(*p + low, Vec3::NEG_Y, Vec2::new(p.x, p.z), out, hex(edges))).collect();
                trim.quad(under[0], under[1], under[2], under[3]);
            }
        }
    }

    /// A tiled roof over the house, with a wing of it to the north. The sunroom keeps its glass.
    fn roof(&mut self) {
        let top = HIGH + 0.2;
        // Far out over the deck, and hardly at all over the sunroom's glass.
        const EAVES: [f32; 2] = [0.1, 0.42];
        let ridge = top + 1.65;
        self.gable([v(-0.1 - GABLE, ridge, 6.8), v(19.1 + GABLE, ridge, 6.8)], [v(6.5, top, 3.5), v(6.5, top, 10.1)], EAVES, [true, true]);
        // Its ridge is lower, and runs in under the first.
        let wing = top + 1.45;
        self.gable([v(4.15, wing, -0.1 - GABLE), v(4.15, wing, 6.5)], [v(-0.1, top, 3.0), v(8.4, top, 3.0)], [0.3, 0.12], [true, false]);
        // A chimney of brick, over the kitchen.
        let brick = self.roof.entry(Look::Terracotta).or_default();
        brick.block(v(11.2, ridge - 0.9, 7.6), v(11.85, ridge + 0.75, 8.2), hex(0x9a6a55), 0.01, false);
        brick.block(v(11.12, ridge + 0.75, 7.52), v(11.93, ridge + 0.85, 8.28), hex(0xb9b2a6), 0.012, false);
        for x in [11.36, 11.69] {
            brick.lathe(v(x, ridge + 0.85, 7.9), &[(0.1, 0.0), (0.085, 0.3), (0.1, 0.32), (0.075, 0.32), (0.07, 0.05), (0.0, 0.05)], hex(0xa85f42), 24);
        }
    }

    fn deck(&mut self) {
        self.slab(v(0.0, -0.12, 10.1), v(13.0, 0.0, 13.5), DECK, Look::Boards);
        // A railing, open where a step leads down to the yard.
        const POST: f32 = 0.045;
        let open = |x: f32| x > DOWN[0] - POST * 2.0 && x < DOWN[1] + POST * 2.0;
        for x in (0..9).map(|i| 0.05 + i as f32 * 12.9 / 8.0).filter(|x| !open(*x)).chain([DOWN[0] - POST - 0.005, DOWN[1] + POST + 0.005]) {
            self.put(v(x - POST, 0.0, 13.36), v(x + POST, 1.02, 13.45), TRIM, Look::Paint, Is::Slight);
        }
        for (from, to) in [(0.0, DOWN[0] - 0.005), (DOWN[1] + 0.005, 13.0)] {
            self.put(v(from, 1.0, 13.32), v(to, 1.05, 13.49), TRIM, Look::Paint, Is::Slight);
            self.put(v(from, 0.12, 13.38), v(to, 0.17, 13.43), TRIM, Look::Paint, Is::Slight);
        }
        for x in (0..104).map(|i| 0.06 + i as f32 * 0.124).filter(|x| !open(*x)) {
            self.put(v(x, 0.15, 13.395), v(x + 0.025, 1.0, 13.42), TRIM, Look::Paint, Is::Air);
        }
        self.doorways.push(Doorway { lo: Vec2::new(DOWN[0], 12.8), hi: Vec2::new(DOWN[1], 14.0) });
        for x in [0.0, 12.92] {
            self.put(v(x, 1.0, 10.1), v(x + 0.12, 1.05, 13.4), TRIM, Look::Paint, Is::Slight);
            for i in 0..26 {
                let z = 10.2 + i as f32 * 0.124;
                self.put(v(x + 0.05, 0.0, z), v(x + 0.075, 1.0, z + 0.025), TRIM, Look::Paint, Is::Air);
            }
            self.solid(v(x, 0.0, 10.1), v(x + 0.1, 1.0, 13.4), TRIM, Is::Slight);
        }
        self.table(8.6, 11.4, 10.0, 12.3, 0.72, OAK, 0.04, 0.06);
        self.put(v(5.6, 0.38, 10.3), v(7.4, 0.43, 10.72), OAK, Look::Wood, Is::Slight);
        for x in [5.7, 7.24] {
            self.put(v(x, 0.0, 10.34), v(x + 0.06, 0.38, 10.68), OAK, Look::Wood, Is::Slight);
        }
        self.stool(1.2, 10.7, 0.4, 0.2, PINE);
    }

    fn table(&mut self, w: f32, n: f32, e: f32, s: f32, high: f32, colour: u32, thick: f32, leg: f32) {
        self.put(v(w, high - thick, n), v(e, high, s), colour, Look::Wood, Is::Solid);
        for x in [w + 0.03, e - 0.03 - leg] {
            for z in [n + 0.03, s - 0.03 - leg] {
                self.put(v(x, 0.0, z), v(x + leg, high - thick, z + leg), colour, Look::Wood, Is::Slight);
            }
        }
        for z in [n + 0.045, s - 0.065] {
            self.put(v(w + 0.05, high - thick - 0.07, z), v(e - 0.05, high - thick, z + 0.02), colour, Look::Wood, Is::Slight);
        }
    }

    fn stool(&mut self, x: f32, z: f32, high: f32, r: f32, colour: u32) {
        let s = self.of(Look::Wood);
        s.lathe(v(x, 0.0, z), &[(0.0, high - 0.035), (r - 0.01, high - 0.035), (r, high - 0.025), (r, high - 0.006), (r - 0.008, high), (0.0, high)], hex(colour), 28);
        for i in 0..3 {
            let (sin, cos) = (i as f32 * TAU / 3.0 + 0.4).sin_cos();
            s.tube(&[v(x + cos * r * 1.05, 0.0, z + sin * r * 1.05), v(x + cos * r * 0.6, high - 0.03, z + sin * r * 0.6)], 8, None, |_| 0.014, |_| hex(colour));
        }
        // The largest square inside the round, or nearly.
        let q = r * 0.86;
        self.solid(v(x - q, high - 0.04, z - q), v(x + q, high, z + q), colour, Is::Slight);
    }

    /// Open shelves, the longer way along the wall.
    fn shelves(&mut self, w: f32, n: f32, e: f32, s: f32, high: f32, many: usize, colour: u32) {
        let east = e - w > s - n;
        let (ax, az) = if east { (0.03, 0.0) } else { (0.0, 0.03) };
        if east {
            self.put(v(w, 0.0, n), v(w + 0.03, high, s), colour, Look::Wood, Is::Solid);
            self.put(v(e - 0.03, 0.0, n), v(e, high, s), colour, Look::Wood, Is::Solid);
        } else {
            self.put(v(w, 0.0, n), v(e, high, n + 0.03), colour, Look::Wood, Is::Solid);
            self.put(v(w, 0.0, s - 0.03), v(e, high, s), colour, Look::Wood, Is::Solid);
        }
        for i in 0..=many {
            let y = 0.08 + i as f32 * (high - 0.11) / many as f32;
            self.put(v(w + ax, y, n + az), v(e - ax, y + 0.028, s - az), colour, Look::Wood, Is::Solid);
        }
    }

    /// A framed picture on a wall, facing `turn` round from south.
    fn picture(&mut self, at: Vec3, turn: f32, wide: f32, high: f32, ground: u32, figure: u32) {
        let stand = Stand::turned(at, turn, 0.0);
        let (x, y) = (wide * 0.5, high * 0.5);
        let frame = self.of(Look::Wood);
        frame.stand = stand;
        frame.block(v(-x, -y, 0.0), v(x, y, 0.025), hex(WALNUT), 0.004, false);
        frame.stand = Stand::HERE;
        let s = self.of(Look::Paint);
        s.stand = stand;
        s.block(v(0.03 - x, 0.03 - y, 0.02), v(x - 0.03, y - 0.03, 0.028), hex(ground), 0.0, false);
        // A round thing low down and a smaller one above it.
        for (cx, cy, r, c) in [(-0.04, -0.12, 0.26, figure), (0.12, 0.2, 0.1, 0xe8d9b8)] {
            let k = wide.min(high);
            let first = s.point(v(cx * k, cy * k, 0.0295), Vec3::Z, Vec2::ZERO, Vec3::X, hex(c));
            for i in 0..=32 {
                let (sin, cos) = (i as f32 / 32.0 * TAU).sin_cos();
                s.point(v((cx + cos * r) * k, (cy + sin * r) * k, 0.0295), Vec3::Z, Vec2::ZERO, Vec3::X, hex(c));
            }
            for i in 1..=32 {
                s.tri(first, first + i, first + i + 1);
            }
        }
        s.stand = Stand::HERE;
    }

    fn living_room(&mut self) {
        self.put(v(0.7, 0.0, 6.1), v(3.8, 0.014, 8.3), 0xffffff, Look::Rug, Is::Flat);
        // The sofa stands out in the room: there is a way behind it to the shelves, and east of it
        // from the bedroom to the deck.
        let (w, n, long) = (1.1, 5.25, 2.3);
        let e = w + long;
        self.cushion(v(w + 0.05, 0.12, n + 0.05), v(e - 0.05, 0.3, n + 0.9), SOFA, Look::Cloth, 0.03, Is::Solid);
        self.cushion(v(w, 0.1, n), v(e, 0.78, n + 0.24), SOFA, Look::Cloth, 0.05, Is::Solid);
        self.cushion(v(w, 0.1, n), v(w + 0.2, 0.6, n + 0.93), SOFA, Look::Cloth, 0.05, Is::Solid);
        self.cushion(v(e - 0.2, 0.1, n), v(e, 0.6, n + 0.93), SOFA, Look::Cloth, 0.05, Is::Solid);
        let seat = (long - 0.4) * 0.5;
        for i in 0..2 {
            let x = w + 0.2 + i as f32 * seat;
            self.cushion(v(x + 0.004, 0.28, n + 0.22), v(x + seat - 0.004, 0.46, n + 0.94), SOFA, Look::Cloth, 0.06, Is::Solid);
            self.cushion(v(x + 0.01, 0.44, n + 0.2), v(x + seat - 0.01, 0.86, n + 0.4), SOFA, Look::Cloth, 0.08, Is::Solid);
        }
        for (x, turn, c) in [(w + 0.42, 0.2, CUSHION), (e - 0.44, -0.25, LINEN)] {
            let s = self.of(Look::Cloth);
            s.stand = Stand::turned(v(x, 0.63, n + 0.48), turn, -0.35);
            s.block(v(-0.2, -0.2, -0.06), v(0.2, 0.2, 0.06), hex(c), 0.055, true);
            s.stand = Stand::HERE;
        }
        for x in [w + 0.08, e - 0.13] {
            for z in [n + 0.06, n + 0.82] {
                self.put(v(x, 0.0, z), v(x + 0.05, 0.11, z + 0.05), WALNUT, Look::Wood, Is::Air);
            }
        }
        self.table(1.6, 6.95, 2.9, 7.6, 0.4, WALNUT, 0.04, 0.045);
        self.put(v(1.67, 0.13, 7.02), v(2.83, 0.15, 7.53), WALNUT, Look::Wood, Is::Slight);
        let s = self.of(Look::Paint);
        s.stand = Stand::turned(v(1.95, 0.4, 7.2), 0.3, 0.0);
        s.block(v(-0.13, 0.0, -0.09), v(0.13, 0.025, 0.09), hex(0x9a4632), 0.003, false);
        s.block(v(-0.12, 0.025, -0.085), v(0.11, 0.047, 0.085), hex(0xd8c9a4), 0.003, false);
        s.stand = Stand::HERE;
        self.table(0.62, 5.2, 1.04, 5.64, 0.55, WALNUT, 0.03, 0.035);
        // The bookcase, with books on some of its shelves.
        self.shelves(0.72, 4.11, 2.0, 4.46, 1.95, 5, OAK);
        let mut dice = Dice::new(7);
        const SPINES: [u32; 8] = [0x7c3b2e, 0x2f4858, 0xc9a35a, 0x58684e, 0xdcd2bd, 0x38302b, 0x9a6a4a, 0x54708a];
        for (row, from, to) in [(4, 0.78, 1.3), (2, 1.35, 1.93), (1, 0.78, 1.2)] {
            let y = 0.108 + row as f32 * 0.368;
            let mut x = from;
            while x < to {
                let (wide, tall, deep) = (0.018 + dice.roll() * 0.03, 0.2 + dice.roll() * 0.08, dice.roll() * 0.03);
                let spine = SPINES[(dice.roll() * 8.0) as usize % 8];
                self.put(v(x, y, 4.14), v(x + wide, y + tall, 4.33 + deep), spine, Look::Paint, Is::Air);
                x += wide + 0.001;
            }
            self.solid(v(from, y, 4.14), v(x, y + 0.26, 4.35), WALNUT, Is::Slight);
        }
        // A long low cabinet under the west window: made for pots.
        self.put(v(0.14, 0.08, 5.7), v(0.56, 0.6, 8.3), OAK, Look::Wood, Is::Solid);
        for i in 0..4 {
            let z = 5.73 + i as f32 * 0.645;
            self.put(v(0.555, 0.11, z), v(0.575, 0.57, z + 0.62), OAK, Look::Wood, Is::Slight);
        }
        // The armchair, in the corner by the window and clear of the kitchen.
        const RUST: u32 = 0xb5694a;
        self.cushion(v(5.75, 0.14, 8.75), v(6.6, 0.44, 9.6), RUST, Look::Cloth, 0.055, Is::Solid);
        self.cushion(v(6.4, 0.14, 8.7), v(6.65, 0.88, 9.65), RUST, Look::Cloth, 0.07, Is::Solid);
        for z in [8.67, 9.54] {
            self.cushion(v(5.8, 0.3, z), v(6.6, 0.6, z + 0.14), RUST, Look::Cloth, 0.055, Is::Solid);
        }
        for x in [5.82, 6.5] {
            for z in [8.77, 9.53] {
                self.put(v(x, 0.0, z), v(x + 0.04, 0.15, z + 0.04), WALNUT, Look::Wood, Is::Air);
            }
        }
        self.stool(1.9, 9.6, 0.5, 0.17, PINE);
        self.stool(5.3, 9.65, 0.32, 0.15, PINE);
        self.stool(0.45, 9.45, 0.45, 0.18, WALNUT);
        self.picture(v(3.02, 1.6, 4.1), 0.0, 0.62, 0.8, 0x9c5a3a, 0x2c4a3c);
        self.picture(v(6.9, 1.55, 4.9), -FRAC_PI_2, 0.6, 0.45, 0x5d7b86, 0x2f3f4a);
        self.picture(v(0.1, 1.55, 4.95), FRAC_PI_2, 0.5, 0.65, 0xb08a4a, 0x7a3a26);
    }

    fn kitchen(&mut self) {
        self.units();
        self.sideboard();
        self.dining();
    }

    /// Cupboards along a wall with a basin, a stove and a fridge.
    fn units(&mut self) {
        // Units under the south window; the worktop leaves a hole for the sink.
        const SINK: [f32; 4] = [9.05, 9.37, 9.65, 9.78];
        const SINK_FLOOR: f32 = 0.67;
        let [w, n, e, s] = SINK;
        for (lo, hi) in [
            (v(7.12, 0.1, 9.32), v(w, 0.86, 9.88)),
            (v(e, 0.1, 9.32), v(11.9, 0.86, 9.88)),
            (v(w, 0.1, 9.32), v(e, SINK_FLOOR - 0.01, 9.88)),
            (v(w, SINK_FLOOR - 0.01, 9.32), v(e, 0.86, n)),
            (v(w, SINK_FLOOR - 0.01, s), v(e, 0.86, 9.88)),
        ] {
            self.put(lo, hi, CABINET, Look::Paint, Is::Solid);
        }
        self.put(v(7.12, 0.0, 9.38), v(11.9, 0.1, 9.88), BLACK, Look::Paint, Is::Slight);
        for (w, n, e, s) in [(7.1, 9.27, w, 9.9), (e, 9.27, 11.93, 9.9), (w, 9.27, e, n), (w, s, e, 9.9)] {
            self.put(v(w, 0.86, n), v(e, 0.9, s), WORKTOP, Look::Stone, Is::Solid);
        }
        // A deep basin, and a tap that stays under the window sill.
        const SHEET: f32 = 0.006;
        const RIM: f32 = 0.905;
        self.put(v(w, SINK_FLOOR, n), v(e, SINK_FLOOR + SHEET, s), WHITE, Look::Glaze, Is::Slight);
        for (lo, hi) in [(v(w, SINK_FLOOR, n), v(w + SHEET, RIM, s)), (v(e - SHEET, SINK_FLOOR, n), v(e, RIM, s)), (v(w, SINK_FLOOR, n), v(e, RIM, n + SHEET)), (v(w, SINK_FLOOR, s - SHEET), v(e, RIM, s))] {
            self.put(lo, hi, WHITE, Look::Glaze, Is::Air);
        }
        let middle = v((w + e) * 0.5, 0.0, (n + s) * 0.5);
        self.of(Look::Metal).lathe(middle + Vec3::Y * (SINK_FLOOR + SHEET), &[(0.0, 0.003), (0.026, 0.003), (0.03, 0.0)], hex(BLACK), 24);
        self.tap(v(middle.x, 0.9, 9.835), middle + Vec3::Y * 1.0, 1.062, 0.012);
        self.taps.push(Tap { lo: v(9.0, SINK_FLOOR, 9.3), hi: v(9.7, 1.08, 9.9), spout: middle + Vec3::Y * 1.0, stand: middle + Vec3::Y * (SINK_FLOOR + SHEET), turn: FRAC_PI_2, hose: None });
        for i in 0..8 {
            let x = 7.14 + i as f32 * 0.595;
            // (Where the stove is, there is no door.)
            if i == 5 {
                continue;
            }
            self.put(v(x + 0.006, 0.13, 9.302), v(x + 0.589, 0.835, 9.322), CABINET, Look::Paint, Is::Slight);
            self.put(v(x + 0.22, 0.75, 9.275), v(x + 0.375, 0.762, 9.287), BRASS, Look::Metal, Is::Air);
        }
        self.stove();
        self.fridge();
    }

    /// A sideboard and two shelves on the west wall.
    fn sideboard(&mut self) {
        self.put(v(7.12, 0.08, 4.2), v(7.55, 0.86, 5.45), CABINET, Look::Paint, Is::Solid);
        self.put(v(7.1, 0.86, 4.18), v(7.58, 0.9, 5.48), PINE, Look::Wood, Is::Solid);
        for y in [1.45, 1.85] {
            self.put(v(7.12, y, 4.3), v(7.36, y + 0.035, 5.4), OAK, Look::Wood, Is::Solid);
        }
    }

    /// A table with four chairs.
    fn dining(&mut self) {
        self.table(9.0, 6.2, 11.2, 7.2, 0.75, OAK, 0.04, 0.06);
        for (x, z, turn) in [(9.6, 5.95, PI), (10.6, 5.98, PI + 0.1), (9.55, 7.5, 0.0), (10.65, 7.46, -0.15)] {
            let s = self.of(Look::Wood);
            s.stand = Stand::turned(v(x, 0.0, z), turn, 0.0);
            s.block(v(-0.21, 0.43, -0.2), v(0.21, 0.46, 0.2), hex(WALNUT), 0.01, false);
            for a in [-0.18, 0.15] {
                for b in [-0.18, 0.15] {
                    s.block(v(a, 0.0, b), v(a + 0.032, if b > 0.0 { 0.9 } else { 0.44 }, b + 0.032), hex(WALNUT), 0.005, false);
                }
            }
            for y in [0.62, 0.78] {
                s.block(v(-0.18, y, 0.155), v(0.18, y + 0.07, 0.175), hex(WALNUT), 0.005, false);
            }
            s.stand = Stand::HERE;
            self.solid(v(x - 0.2, 0.42, z - 0.2), v(x + 0.2, 0.46, z + 0.2), WALNUT, Is::Slight);
        }
    }

    /// A swan-necked tap: from its foot up to `high`, over, and down to the spout; with a lever.
    fn tap(&mut self, foot: Vec3, spout: Vec3, high: f32, thick: f32) {
        let up = |at: Vec3, y: f32| v(at.x, y, at.z);
        let bend = (high - spout.y) * 0.7;
        let mut way = vec![foot, up(foot, high - bend)];
        for i in 1..8 {
            let t = i as f32 / 8.0;
            // Half a circle, drawn out as far as the spout is.
            let (sin, cos) = (t * PI).sin_cos();
            way.push(up(foot.lerp(spout, (1.0 - cos) * 0.5), high - bend + sin * bend));
        }
        way.extend([up(spout, high - bend), spout]);
        let steel = hex(STEEL);
        let metal = self.of(Look::Metal);
        metal.tube(&way, 14, None, |_| thick, |_| steel);
        // A collar where it stands, and a mouth with an inside.
        metal.lathe(foot, &[(thick * 2.1, 0.0), (thick * 2.1, 0.006), (thick, 0.014)], steel, 24);
        metal.lathe(spout, &[(0.0, 0.006), (thick * 0.7, 0.006), (thick * 0.75, -0.002), (thick * 1.15, -0.002), (thick * 1.15, 0.014), (thick, 0.016)], steel, 20);
        let side = Vec3::Y.cross(spout - foot).normalize_or(Vec3::X);
        let hub = foot + Vec3::Y * 0.045;
        metal.tube(&[hub, hub + side * 0.03, hub + side * 0.075 + Vec3::Y * 0.02], 10, None, |t| thick * (0.75 - 0.3 * t), |_| steel);
    }

    fn bedroom(&mut self) {
        self.bed([1.55, 3.45], 2.6, 2, 0x8797a0);
        for x in [1.05, 3.52] {
            self.table(x, 0.3, x + 0.42, 0.72, 0.5, WALNUT, 0.03, 0.035);
        }
        self.put(v(4.42, 0.1, 1.3), v(4.88, 0.85, 2.9), OAK, Look::Wood, Is::Solid);
        for i in 0..6 {
            let (z, y) = (1.32 + (i % 2) as f32 * 0.79, 0.14 + (i / 2) as f32 * 0.235);
            self.put(v(4.402, y, z), v(4.422, y + 0.225, z + 0.77), OAK, Look::Wood, Is::Slight);
            self.of(Look::Metal).ball(v(4.39, y + 0.115, z + 0.385), 0.014, hex(BRASS), 10, 1.0);
        }
        self.stool(0.5, 3.4, 0.55, 0.2, PINE);
        self.picture(v(4.9, 1.62, 2.1), -FRAC_PI_2, 0.75, 0.55, 0x6f8f86, 0x24443c);
    }

    /// A bed with its head to the north: from west to east, how far south it goes, and a pillow for each who sleeps in it.
    fn bed(&mut self, [w, e]: [f32; 2], foot: f32, pillows: usize, blanket: u32) {
        const HEAD: f32 = 0.24;
        self.put(v(w + 0.05, 0.12, HEAD + 0.26), v(e - 0.05, 0.3, foot), WALNUT, Look::Wood, Is::Solid);
        self.cushion(v(w + 0.08, 0.28, HEAD + 0.11), v(e - 0.08, 0.52, foot - 0.04), LINEN, Look::Cloth, 0.07, Is::Solid);
        self.put(v(w, 0.1, HEAD), v(e, 0.86, HEAD + 0.1), WALNUT, Look::Wood, Is::Solid);
        self.beds.push((v(w, 0.1, HEAD), v(e, 0.76, foot)));
        self.cushion(v(w + 0.05, 0.34, 1.1), v(e - 0.05, 0.57, foot), blanket, Look::Cloth, 0.06, Is::Solid);
        // (Close together in a wide bed, and never over its edge in a narrow one.)
        // They rest against the headboard, and slope down toward the foot.
        const LEANS: f32 = 0.3;
        let each = ((e - w - 0.2) / pillows as f32).min(0.85);
        for i in 0..pillows {
            let s = self.of(Look::Cloth);
            s.stand = Stand::turned(v((w + e) * 0.5 + (i as f32 - (pillows - 1) as f32 * 0.5) * each, 0.62, HEAD + 0.38), 0.0, LEANS);
            s.block(v(-0.33, -0.07, -0.2), v(0.33, 0.07, 0.2), hex(WHITE), 0.068, true);
            s.stand = Stand::HERE;
        }
    }

    fn bathroom(&mut self) {
        const TILE: u32 = 0xc5d2cc;
        self.bath();
        self.put(v(5.1, 0.0, 0.1), v(5.115, 1.9, 2.2), TILE, Look::Tiles, Is::Air);
        self.put(v(5.1, 0.0, 0.1), v(7.9, 1.36, 0.112), TILE, Look::Tiles, Is::Air);
        self.basin();
    }

    /// A basin on a cupboard with a mirror, and a toilet.
    fn basin(&mut self) {
        self.put(v(7.35, 0.12, 1.3), v(7.88, 0.8, 2.4), OAK, Look::Wood, Is::Solid);
        self.put(v(7.32, 0.8, 1.27), v(7.9, 0.84, 2.43), WHITE, Look::Glaze, Is::Solid);
        self.of(Look::Glaze).lathe(v(7.6, 0.835, 1.85), &[(0.0, 0.02), (0.13, 0.03), (0.19, 0.11), (0.2, 0.125), (0.19, 0.12), (0.12, 0.045), (0.0, 0.035)], hex(WHITE), 32);
        let spout = v(7.63, 1.15, 1.85);
        self.tap(v(7.845, 0.84, 1.85), spout, 1.225, 0.011);
        self.taps.push(Tap { lo: v(7.38, 0.8, 1.6), hi: v(7.9, 1.24, 2.1), spout, stand: v(7.61, 0.868, 1.85), turn: 0.0, hose: None });
        self.put(v(7.88, 1.15, 1.4), v(7.895, 1.95, 2.3), 0xdde4e6, Look::Metal, Is::Air);
        self.cushion(v(7.42, 0.0, 0.2), v(7.85, 0.42, 0.72), WHITE, Look::Glaze, 0.06, Is::Solid);
        self.cushion(v(7.66, 0.4, 0.18), v(7.88, 0.82, 0.74), WHITE, Look::Glaze, 0.04, Is::Solid);
    }

    fn sunroom(&mut self) {
        // The potting bench.
        self.table(8.15, 2.85, 9.45, 3.8, 0.86, PINE, 0.045, 0.06);
        self.put(v(8.2, 0.25, 2.9), v(9.4, 0.28, 3.75), PINE, Look::Wood, Is::Slight);
        self.put(v(8.15, 1.28, 3.68), v(9.45, 1.31, 3.88), PINE, Look::Wood, Is::Slight);
        for x in [8.17, 9.4] {
            self.put(v(x, 0.86, 3.82), v(x + 0.035, 1.55, 3.86), PINE, Look::Wood, Is::Slight);
        }
        self.cushion(v(8.3, 0.28, 3.0), v(8.8, 0.48, 3.55), 0x3d4a35, Look::Cloth, 0.09, Is::Air);
        self.cushion(v(8.86, 0.28, 3.05), v(9.3, 0.43, 3.6), 0x8b5b3a, Look::Cloth, 0.07, Is::Air);
        // Steps for pots under the east window, shelves on the west wall, a table to the north.
        for i in 0..3 {
            let (n, high) = (1.35 - i as f32 * 0.42, 0.26 * (i + 1) as f32);
            self.put(v(11.9, high - 0.03, n), v(12.75, high, n + 0.4), PINE, Look::Wood, Is::Slight);
            for x in [11.93, 12.68] {
                self.put(v(x, 0.0, n + 0.35), v(x + 0.04, high - 0.03, n + 0.39), PINE, Look::Wood, Is::Slight);
            }
        }
        self.shelves(8.12, 0.5, 8.45, 2.2, 1.5, 3, PINE);
        self.table(9.9, 0.3, 11.4, 0.72, 0.62, PINE, 0.03, 0.04);
    }

    fn lamps(&mut self, site: Site) {
        for room in Room::ALL {
            let Some(at) = room.lamp().filter(|at| Site::at(*at) == site).map(|at| at - site.origin()) else { continue };
            let mut bulbs = Shape::default();
            match room {
                Room::Porch | Room::CabinPorch | Room::FlatDeck => {
                    // The wall is behind it: south of the first, north of the others.
                    let back = if room == Room::Porch { 1.0 } else { -1.0 };
                    // A lantern on the wall: a hood, a floor and four bars.
                    let iron = hex(BLACK);
                    let s = self.of(Look::Metal);
                    s.lathe(at, &[(0.0, 0.17), (0.02, 0.15), (0.095, 0.1), (0.09, 0.095), (0.0, 0.12)], iron, 20);
                    s.lathe(at, &[(0.0, -0.075), (0.06, -0.075), (0.065, -0.055), (0.0, -0.055)], iron, 20);
                    for i in 0..4 {
                        let (sin, cos) = (i as f32 * FRAC_PI_2 + 0.78).sin_cos();
                        s.tube(&[at + v(cos * 0.058, -0.06, sin * 0.058), at + v(cos * 0.08, 0.1, sin * 0.08)], 6, None, |_| 0.004, |_| iron);
                    }
                    s.tube(&[at + v(0.0, 0.16, 0.0), at + v(0.0, 0.2, 0.04 * back), at + v(0.0, 0.17, 0.1 * back)], 8, None, |_| 0.008, |_| iron);
                    bulbs.lathe(at, &[(0.0, -0.05), (0.03, -0.045), (0.034, 0.04), (0.0, 0.075)], Vec3::ONE, 16);
                }
                Room::Bathroom | Room::Storage | Room::CabinWork | Room::FlatBathroom => {
                    bulbs.lathe(v(at.x, HIGH - 0.045, at.z), &[(0.0, -0.06), (0.1, -0.05), (0.16, -0.01), (0.17, 0.04)], Vec3::ONE, 32);
                }
                Room::Sunroom => {
                    self.put(v(8.6, 2.4, 1.97), v(12.4, 2.43, 2.03), BLACK, Look::Paint, Is::Air);
                    for x in [9.2, 10.5, 11.8] {
                        let s = self.of(Look::Paint);
                        s.tube(&[v(x, HIGH + 0.08, 2.0), v(x, 2.42, 2.0)], 6, None, |_| 0.004, |_| hex(BLACK));
                        s.lathe(v(x, 2.4, 2.0), &[(0.02, 0.0), (0.05, -0.01), (0.09, -0.09), (0.085, -0.09), (0.045, -0.02)], hex(BLACK), 24);
                        bulbs.ball(v(x, 2.34, 2.0), 0.034, Vec3::ONE, 14, 1.0);
                    }
                }
                _ => {
                    let (r, colour, look) = if matches!(room, Room::Kitchen | Room::FlatKitchen) { (0.24, 0x3f5449, Look::Paint) } else { (0.2, LINEN, Look::Cloth) };
                    self.of(Look::Paint).tube(&[v(at.x, HIGH, at.z), at + Vec3::Y * 0.16], 6, None, |_| 0.004, |_| hex(BLACK));
                    self.of(look).lathe(at, &[(0.02, 0.18), (0.06, 0.17), (r * 0.8, 0.07), (r, -0.03), (r - 0.006, -0.03), (r * 0.78, 0.06), (0.055, 0.16)], hex(colour), 36);
                    bulbs.ball(at + Vec3::Y * 0.03, 0.045, Vec3::ONE, 16, 1.0);
                }
            }
            self.bulbs.push((room, bulbs));
        }
    }

    /// A post with a tap, and a stone under it for the can.
    fn standpipe(&mut self, at: Vec2, to: Vec2) {
        const TOP: f32 = 0.52;
        let (spout, stand) = (v(at.x + to.x, 0.36, at.y + to.y), v(at.x + to.x, LOW + 0.05, at.y + to.y));
        self.put(v(at.x - 0.045, LOW, at.y - 0.045), v(at.x + 0.045, TOP, at.y + 0.045), WALNUT, Look::Wood, Is::Slight);
        self.put(stand - v(0.15, 0.07, 0.13), stand + v(0.15, 0.0, 0.13), 0x9d978c, Look::Stone, Is::Slight);
        let foot = v(at.x, TOP, at.y);
        self.laid.push(Piece::slab("a spigot", Vec2::new(stand.x - 0.15, stand.z - 0.13), Vec2::new(stand.x + 0.15, stand.z + 0.13), LOW, TOP));
        self.tap(foot, spout, TOP + 0.1, 0.012);
        let half = v(0.16, 0.0, 0.2);
        self.taps.push(Tap { lo: stand.min(foot.with_y(LOW)) - half, hi: stand.max(foot) + half + Vec3::Y * 0.14, spout, stand, turn: if to.y > 0.0 { FRAC_PI_2 } else { -FRAC_PI_2 }, hose: Some(foot) });
    }

    fn outside(&mut self) {
        let yard = yard::lay_out();
        self.settle_into(yard, Room::Porch);
        // Where a can is filled out here: by the deck, and by the porch.
        for (at, to) in [(Vec2::new(5.5, 13.72), Vec2::new(0.0, 0.17)), (Vec2::new(15.35, 1.62), Vec2::new(0.0, -0.17))] {
            self.standpipe(at, to);
        }
    }

    /// Takes over what was laid out around it. Its lights are lit with the lamp of a porch.
    fn settle_into(&mut self, yard: yard::Yard, porch: Room) {
        self.garden = yard.pile;
        self.strips = yard.strips;
        self.laid.extend(yard.laid);
        self.fences.extend(yard.fences);
        self.seats.extend(yard.seats);
        for (lo, hi) in yard.solids {
            self.solid(lo, hi, 0x64853d, Is::Slight);
        }
        if let Some((_, bulbs)) = self.bulbs.iter_mut().find(|b| b.0 == porch) {
            for at in yard.lights {
                bulbs.ball(at, 0.024, Vec3::ONE, 10, 1.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ray_stops_at_the_first_thing() {
        let h = House::new();
        let down = cast(&h.solids, v(2.2, 1.6, 7.2), Vec3::NEG_Y, 5.0).expect("the coffee table");
        assert!((down.at.y - 0.4).abs() < 0.001 && down.normal == Vec3::Y);
        let up = cast(&h.solids, v(4.5, 1.6, 9.0), Vec3::Y, 5.0).expect("the ceiling");
        assert!((up.at.y - HIGH).abs() < 0.001 && up.normal == Vec3::NEG_Y);
        assert!(cast(&h.solids, v(4.0, 1.6, 9.0), Vec3::Z, 3.0).is_none(), "out through the open door");
    }

    #[test]
    fn nothing_on_the_ground_lies_in_something_else() {
        let h = &crate::testing::home().house;
        assert!(h.laid.len() > 40 && h.seats.len() == 6);
        assert_eq!(h.clashes(), Vec::<String>::new());
    }

    #[test]
    fn nothing_stands_in_a_doorway() {
        let h = House::new();
        assert_eq!(h.doorways.len(), 21);
        for d in &h.doorways {
            for s in h.solids.iter().filter(|s| !s.flat && s.lo.y < 1.9 && s.hi.y > 0.02) {
                // (Walls end where the doorway begins.)
                const TOUCH: f32 = 0.001;
                let apart = s.hi.x <= d.lo.x + TOUCH || s.lo.x >= d.hi.x - TOUCH || s.hi.z <= d.lo.y + TOUCH || s.lo.z >= d.hi.y - TOUCH;
                assert!(apart, "{s:?} is in {d:?}");
            }
        }
    }

    #[test]
    fn one_can_walk_to_every_room() {
        walks(Site::House, Vec2::new(10.0, 1.9));
        walks(Site::Cabin, Vec2::new(CABIN.x + 3.9, 4.6));
        walks(Site::Apartment, Vec2::new(Site::Apartment.origin().x + 7.5, 6.5));
    }

    /// From a place in one of the rooms to all the others of that house.
    fn walks(site: Site, from: Vec2) {
        const STEP: f32 = 0.1;
        /// Wider than the player, so that no way is a squeeze.
        const BODY: f32 = 0.3;
        let h = House::new();
        let (wide, deep) = (190_usize, 134_usize);
        let at = |i: usize| Vec2::new(site.origin().x + (i % wide) as f32 * STEP, (i / wide) as f32 * STEP);
        let free: Vec<bool> = (0..wide * deep).map(|i| {
            let p = at(i);
            !h.solids.iter().any(|s| s.hi.y > 0.2 && s.lo.y < 1.7 && p.clamp(Vec2::new(s.lo.x, s.lo.z), Vec2::new(s.hi.x, s.hi.z)).distance(p) < BODY)
        }).collect();
        let start = (from.y / STEP).round() as usize * wide + ((from.x - site.origin().x) / STEP).round() as usize;
        assert!(free[start], "something stands at {from}");
        let (mut seen, mut next) = (vec![false; free.len()], vec![start]);
        while let Some(i) = next.pop() {
            if seen[i] || !free[i] {
                continue;
            }
            seen[i] = true;
            next.extend([i + 1, i - 1, i + wide, i.saturating_sub(wide)].into_iter().filter(|j| *j < free.len()));
        }
        for room in Room::ALL.into_iter().filter(|r| Site::at(v(r.bounds()[0], 0.0, 0.0)) == site) {
            let floor = (0..free.len()).filter(|i| seen[*i] && Room::at(Vec3::new(at(*i).x, 0.0, at(*i).y)) == Some(room)).count();
            assert!(floor > 80, "{room:?} has {floor} places to stand");
        }
    }

    #[test]
    fn the_yard_can_be_walked_from_both_doors_to_every_bed() {
        yard(Site::House, Vec2::new(4.0, 12.0), &[Vec2::new(6.5, 15.5), Vec2::new(14.2, -6.0), Vec2::new(14.2, 2.4)]);
        yard(Site::Cabin, Vec2::new(103.4, 7.5), &[Vec2::new(104.5, -3.0), Vec2::new(97.0, 12.0), Vec2::new(112.1, 7.0)]);
        yard(Site::Apartment, Vec2::new(-92.5, 9.3), &[Vec2::new(-97.0, -2.6), Vec2::new(-92.5, 15.2), Vec2::new(-86.0, 0.0)]);
    }

    fn yard(site: Site, from: Vec2, to: &[Vec2]) {
        const STEP: f32 = 0.1;
        const BODY: f32 = 0.24;
        let h = House::new();
        let [w, n, e, s] = site.fence();
        let (wide, deep) = (((e - w) / STEP) as usize, ((s - n) / STEP) as usize);
        let at = |i: usize| Vec2::new(w + (i % wide) as f32 * STEP, n + (i / wide) as f32 * STEP);
        let index = |p: Vec2| ((p.y - n) / STEP).round() as usize * wide + ((p.x - w) / STEP).round() as usize;
        let beds: Vec<Solid> = garden::beds(site).into_iter().flat_map(|(kind, at, turn)| crate::shelves::Shelf { id: 0, kind, at, turn, tank: 0.0 }.solids().collect::<Vec<_>>()).collect();
        let near: Vec<&Solid> = h.solids.iter().filter(|s| s.hi.y > 0.2 && s.lo.y < 1.7).chain(&beds).collect();
        let free: Vec<bool> = (0..wide * deep).map(|i| { let p = at(i); !near.iter().any(|s| p.clamp(Vec2::new(s.lo.x, s.lo.z), Vec2::new(s.hi.x, s.hi.z)).distance(p) < BODY) }).collect();
        let (mut seen, mut next) = (vec![false; free.len()], vec![index(from)]);
        while let Some(i) = next.pop() {
            if seen[i] || !free[i] {
                continue;
            }
            seen[i] = true;
            assert!(i % wide > 0 && i % wide < wide - 1 && i / wide > 0 && i / wide < deep - 1, "nobody gets over the fence at {}", at(i));
            next.extend([i + 1, i - 1, i + wide, i - wide]);
        }
        assert!(to.iter().all(|p| seen[index(*p)]));
        for (kind, at_, turn) in garden::beds(site) {
            // An arm's length away is near enough to garden.
            let (lo, hi) = kind.hull(at_, turn);
            let m = Vec2::new(lo.x + hi.x, lo.z + hi.z) * 0.5;
            assert!((0..free.len()).any(|i| seen[i] && at(i).distance(m) < 1.4), "nobody gets to the bed at {m}");
        }
    }

    #[test]
    fn the_ground_has_its_height() {
        let h = House::new();
        for (at, high) in [(v(6.0, 0.0, 12.0), 0.0), (v(17.0, 0.0, 5.0), 0.0), (v(14.2, 0.0, 2.5), 0.0), (v(12.0, 0.0, 17.0), LOW), (v(6.5, 0.0, 18.6), LOW + 0.045), (v(104.0, 0.0, 7.5), 0.0), (v(102.0, 0.0, 5.0), 0.0), (v(98.0, 0.0, 12.0), LOW)] {
            assert_eq!(h.ground(at), high, "{at}");
        }
        assert!(h.paved(v(6.5, 0.0, 18.6)) && !h.paved(v(12.0, 0.0, 17.0)));
    }

    #[test]
    fn every_place_is_in_one_room() {
        assert_eq!(Room::at(v(10.0, 1.0, 2.0)), Some(Room::Sunroom));
        assert_eq!(Room::at(v(3.0, 1.0, 12.0)), Some(Room::Deck));
        assert_eq!(Room::at(v(17.0, 1.0, 6.0)), Some(Room::Office));
        for (site, porch) in [(Site::House, Room::Porch), (Site::Cabin, Room::CabinPorch), (Site::Apartment, Room::FlatDeck)] {
            assert!(site.parcels().iter().all(|at| Room::at(*at) == Some(porch)));
            assert_eq!(Site::at(site.door().0), site);
        }
        assert_eq!(Room::at(v(30.0, 1.0, 12.0)), None);
    }

    #[test]
    fn there_is_a_roof_over_every_room_but_glass_over_the_sunroom() {
        let h = House::new();
        // Seen straight from above: how high the topmost tile over a place is.
        let tiles = &h.roof[&Look::Tiles];
        let over = |x: f32, z: f32| tiles.idx.chunks(3).filter_map(|t| {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec3::from_array(tiles.pos[i as usize]));
            let side = |p: Vec3, q: Vec3| (q.x - p.x) * (z - p.z) - (q.z - p.z) * (x - p.x);
            let (u, v, w) = (side(b, c), side(c, a), side(a, b));
            let all = u + v + w;
            (all.abs() > 1e-6 && u / all >= 0.0 && v / all >= 0.0 && w / all >= 0.0).then(|| (a.y * u + b.y * v + c.y * w) / all)
        }).fold(f32::MIN, f32::max);
        for r in [Room::Living, Room::Kitchen, Room::Bedroom, Room::Bathroom, Room::Hall, Room::Office, Room::Storage] {
            let [w, n, e, s] = r.bounds();
            for (i, j) in [(0.1, 0.1), (0.9, 0.1), (0.5, 0.5), (0.1, 0.9), (0.9, 0.9)] {
                let high = over(w + (e - w) * i, n + (s - n) * j);
                assert!(high > HIGH + 0.2 && high < 5.0, "{r:?} {i} {j}: {high}");
            }
        }
        assert_eq!(over(10.5, 2.0), f32::MIN);
    }

    #[test]
    fn everything_drawn_is_sound() {
        let h = House::new();
        for s in [&h.looks, &h.garden, &h.roof, &h.cabin.looks, &h.cabin.garden, &h.cabin.roof, &h.flat.looks, &h.flat.garden, &h.flat.roof, &h.city.houses].into_iter().flat_map(|p| p.values()).chain(h.bulbs.iter().map(|b| &b.1)).chain([&h.city.lit]) {
            assert!(!s.is_empty());
            assert!(s.pos.iter().chain(&s.nor).flatten().all(|x| x.is_finite()));
            assert!(s.nor.iter().all(|n| (Vec3::from_array(*n).length() - 1.0).abs() < 0.01));
            assert!(s.idx.iter().all(|i| (*i as usize) < s.pos.len()));
        }
    }
}
