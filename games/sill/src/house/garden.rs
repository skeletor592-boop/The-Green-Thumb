//! The beds that stand in the yards when somebody moves in. They are the same as can be ordered: whoever wants
//! them elsewhere takes them up.

use super::{LOW, Site};
use crate::shelves::{Bed, Make, Rise, ShelfKind, Span};
use glam::{Vec2, Vec3};

/// Which way a bed looks, as a shelf does.
const SOUTH: u8 = 0;
const EAST: u8 = 1;
const NORTH: u8 = 2;
const WEST: u8 = 3;

/// Long beds: the middle of the back of each, from the corner of the house, and which way they look.
const LONG: [(Site, Make, &[(f32, f32)], u8); 15] = [
    // Before the deck, along the fence, and under the windows.
    (Site::House, Make::Timber, &[(1.3, 13.95), (2.9, 13.95), (4.5, 13.95), (8.3, 13.95), (9.9, 13.95), (11.5, 13.95)], SOUTH),
    (Site::House, Make::Timber, &[(-6.0, 24.9), (-4.4, 24.9), (2.0, 24.9), (3.6, 24.9), (10.0, 24.9), (11.6, 24.9), (18.0, 24.9), (19.6, 24.9)], NORTH),
    (Site::House, Make::Timber, &[(-7.9, -6.0), (-7.9, -4.4), (-7.9, 8.0), (-7.9, 9.6)], EAST),
    (Site::House, Make::Timber, &[(25.9, -6.0), (25.9, -4.4), (25.9, 8.0), (25.9, 9.6)], WEST),
    (Site::House, Make::Stone, &[(1.5, -0.3), (3.1, -0.3), (9.7, -0.3), (11.3, -0.3), (17.5, 3.7)], NORTH),
    (Site::House, Make::Stone, &[(-0.3, 2.5), (-0.3, 4.1), (-0.3, 7.5)], WEST),
    (Site::House, Make::Stone, &[(19.3, 5.4), (19.3, 7.0)], EAST),
    // Before the porch, by the workroom, a plot for vegetables, and along the fence.
    (Site::Cabin, Make::Timber, &[(0.95, 8.9), (5.7, 8.9), (7.3, 8.9), (8.9, 8.9)], SOUTH),
    (Site::Cabin, Make::Timber, &[(9.45, 1.4), (9.45, 3.0), (9.45, 4.6)], EAST),
    (Site::Cabin, Make::Timber, &[(10.9, 10.0), (10.9, 11.6), (10.9, 13.2), (13.0, 10.0), (13.0, 11.6), (13.0, 13.2)], EAST),
    (Site::Cabin, Make::Timber, &[(-6.0, 2.0), (-6.0, 3.6), (-6.0, 9.0), (-6.0, 10.6)], EAST),
    // On the roof: along the wall around it, and under the windows.
    (Site::Apartment, Make::Timber, &[(-2.4, 16.2), (-0.8, 16.2), (2.2, 16.2), (3.8, 16.2), (11.2, 16.2), (12.8, 16.2)], NORTH),
    (Site::Apartment, Make::Timber, &[(-4.7, 1.2), (-4.7, 2.8), (-4.7, 8.6), (-4.7, 10.2)], EAST),
    (Site::Apartment, Make::Timber, &[(15.7, 1.2), (15.7, 2.8), (15.7, 8.6)], WEST),
    (Site::Apartment, Make::Stone, &[(1.2, -0.3), (2.8, -0.3), (9.5, -0.3)], NORTH),
];

/// Small ones beside the path to the gate: the middles of their backs.
const SQUARE: [(f32, f32); 6] = [(12.2, -2.9), (12.2, -4.7), (12.2, -6.5), (16.3, -2.9), (16.3, -4.7), (16.3, -6.5)];

/// Round ones for trees and shrubs, by the old trees: their middles.
const ROUND: [(Site, &[(f32, f32)]); 3] = [
    (Site::House, &[(-2.9, 18.8), (16.5, 18.8), (-4.9, 5.8), (1.9, -6.0), (23.2, 4.9)]),
    (Site::Cabin, &[(-2.6, -3.6), (11.4, -3.2), (13.4, 6.4), (-1.2, 14.8)]),
    (Site::Apartment, &[(0.4, 12.6), (13.4, 12.6)]),
];

/// All of them at one of the houses: the kind, where the middle of its back is, and how it is turned.
pub fn beds(site: Site) -> Vec<(ShelfKind, Vec3, u8)> {
    let low = |make, span| ShelfKind::Bed(Bed { make, span, rise: Rise::Low });
    let on = |at: Vec2| site.origin() + Vec3::new(at.x, LOW, at.y);
    let mut all = Vec::new();
    for (_, make, places, turn) in LONG.iter().filter(|x| x.0 == site) {
        all.extend(places.iter().map(|at| (low(*make, Span::Long), on(Vec2::from(*at)), *turn)));
    }
    if site == Site::House {
        all.extend(SQUARE.iter().map(|at| (low(Make::Stone, Span::Square), on(Vec2::from(*at)), SOUTH)));
    }
    let wide = low(Make::Stone, Span::WideRound);
    let back = Vec2::new(0.0, wide.def().size.z * 0.5);
    for (_, places) in ROUND.iter().filter(|x| x.0 == site) {
        all.extend(places.iter().map(|at| (wide, on(Vec2::from(*at) - back), SOUTH)));
    }
    all
}
