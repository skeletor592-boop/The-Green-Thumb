//! The places there are to live in: a log cabin in the mountains, where everybody begins, and the house
//! with the garden, which is for sale on the computer. Both stand in one world, so far apart that nothing
//! of one is seen or lit from the other: plants go on growing in the one while somebody is in the other.

use super::{HALF, Room};
use glam::{Vec2, Vec3};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Site {
    Cabin,
    House,
}

/// Where the north-west corner of the cabin is.
pub const CABIN: Vec3 = Vec3::new(100.0, 0.0, 0.0);
/// West of it is all that belongs to the house, and east of it all that belongs to the cabin.
const BETWEEN: f32 = 60.0;

impl Site {
    pub const ALL: [Site; 2] = [Site::Cabin, Site::House];

    pub fn at(p: Vec3) -> Self {
        if p.x > BETWEEN { Site::Cabin } else { Site::House }
    }

    pub fn name(self) -> &'static str {
        match self {
            Site::Cabin => "MOUNTAIN CABIN",
            Site::House => "GARDEN HOUSE",
        }
    }

    /// What it is like, for whoever thinks of buying it.
    pub fn about(self) -> &'static str {
        match self {
            Site::Cabin => "A SMALL LOG CABIN BY A LAKE, HIGH UP IN THE MOUNTAINS. ONE WARM ROOM WITH A STOVE, A PLACE TO SLEEP, A WORKROOM, A SUNNY PORCH AND A FEW BEDS TO PLANT IN.",
            Site::House => "A LARGE HOUSE WITH A GARDEN: EIGHT ROOMS, A SUNROOM WITH A GLASS ROOF, A WIDE DECK, AND LONG BEDS ALL AROUND THE YARD. ROOM FOR EVERYTHING THAT GROWS.",
        }
    }

    /// Dollars it costs. Everybody has the cabin.
    pub fn price(self) -> u32 {
        match self {
            Site::Cabin => 0,
            Site::House => 1000,
        }
    }

    /// Its north-west corner, which its own plan is drawn from.
    pub fn origin(self) -> Vec3 {
        match self {
            Site::Cabin => CABIN,
            Site::House => Vec3::ZERO,
        }
    }

    /// The middle of what is seen there: of the sky, and of the land.
    pub fn middle(self) -> Vec3 {
        match self {
            Site::Cabin => CABIN + Vec3::new(4.5, 0.0, 5.5),
            Site::House => Vec3::new(6.5, 0.0, 6.0),
        }
    }

    /// West, north, east, south: where the fence around it runs.
    pub fn fence(self) -> [f32; 4] {
        match self {
            Site::Cabin => [CABIN.x - 7.0, -6.0, CABIN.x + 16.0, 17.0],
            Site::House => super::FENCE,
        }
    }

    /// The parts of it with a roof over them.
    pub(crate) fn roofed(self) -> &'static [[f32; 4]] {
        match self {
            Site::Cabin => &[[CABIN.x, 0.0, CABIN.x + 9.0, 6.0]],
            // The old part, and the wing east of it, which is not as deep.
            Site::House => &[[0.0, 0.0, 13.0, 10.0], [13.0, 4.0, 19.0, 10.0]],
        }
    }

    /// All floors that are level with the rooms.
    pub(super) fn floors(self) -> &'static [[f32; 4]] {
        match self {
            Site::Cabin => &[[CABIN.x - HALF, -HALF, CABIN.x + 9.0 + HALF, 8.5]],
            // (The old part with the deck, the wing, and the porch before it.)
            Site::House => &[[-HALF, -HALF, 13.0 + HALF, 13.5], [13.0, 3.9, 19.0 + HALF, 10.0 + HALF], [13.1, 1.8, 15.6, 3.9]],
        }
    }

    /// Where one stands who has just come in, and which way they look: round, and up.
    pub fn door(self) -> (Vec3, f32, f32) {
        match self {
            Site::Cabin => (CABIN + Vec3::new(3.9, 0.0, 4.95), 0.85, -0.16),
            Site::House => (Vec3::new(14.2, 0.0, 5.4), std::f32::consts::PI, -0.12),
        }
    }

    /// Where parcels stand before its front door: the middles of their feet.
    pub fn parcels(self) -> [Vec3; 3] {
        match self {
            Site::Cabin => [4.65, 5.15, 5.65].map(|x| CABIN + Vec3::new(x, 0.0, 6.42)),
            Site::House => super::PARCELS,
        }
    }

    /// How far what stands in the office of the house has been moved, to be in the workroom of this one.
    pub fn desk(self) -> Vec3 {
        match self {
            Site::Cabin => CABIN + Vec3::new(-11.1, 0.0, -1.0),
            Site::House => Vec3::ZERO,
        }
    }

    /// The eyes of somebody who sits on the chair before the computer, and where the chair is.
    pub fn seated(self) -> Vec3 {
        self.desk() + Vec3::new(17.38, 1.19, 5.88)
    }

    pub fn chair(self) -> Vec3 {
        self.desk() + Vec3::new(17.35, 0.0, 5.76)
    }

    /// A place within its fence, as near to `p` as that allows.
    pub fn within(self, p: Vec2, margin: f32) -> Vec2 {
        let [w, n, e, s] = self.fence();
        p.clamp(Vec2::new(w, n) + margin, Vec2::new(e, s) - margin)
    }
}

/// What a place is called: its room, or the land around the house.
pub fn called(p: Vec3) -> &'static str {
    Room::at(p).map_or(match Site::at(p) { Site::Cabin => "MEADOW", Site::House => "YARD" }, Room::name)
}
