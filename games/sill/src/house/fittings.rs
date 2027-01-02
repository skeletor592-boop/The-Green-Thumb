//! What is in the houses to be turned on and off besides the lamps: a stove for wood, a place for a fire, a
//! kitchen stove, a fountain, a bath, a shower and a fridge. Where they are, what can be done with them, and how the
//! kitchen stove, the bath and the fridge are built. What they do when they are on is drawn in `scene/fittings.rs`.

use super::{BLACK, House, Is, LINEN, LOW, STEEL, Site, WHITE, hex, v};
use crate::shape::Look;
use glam::Vec3;

/// One of them.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Fitting {
    WoodStove,
    FirePit,
    Stove,
    Fountain,
    Bath,
    Fridge,
    FlatStove,
    FlatFridge,
    FireBowl,
    Shower,
}

/// The four places of the kitchen stove where something can be cooked, from the corner of the house.
pub const RINGS: [Vec3; 4] = [v(10.27, 0.925, 9.47), v(10.56, 0.925, 9.47), v(10.27, 0.925, 9.71), v(10.56, 0.925, 9.71)];
/// The one the kettle is on, and where its steam comes out. (One in front: over those behind is the window sill.)
pub const KETTLE: usize = 1;
pub const SPOUT: Vec3 = v(10.43, 1.085, 9.47);
/// The window of the oven.
pub const OVEN: [Vec3; 2] = [v(10.18, 0.3, 9.29), v(10.645, 0.58, 9.296)];
/// The pane of the stove for wood, from the corner of the cabin.
pub const PANE: [Vec3; 2] = [v(0.37, 0.35, 0.899), v(0.69, 0.65, 0.92)];
/// The water in the bath, when it is full and when it is empty, and the mouth of its tap.
pub const BATH: [Vec3; 2] = [v(5.2, 0.14, 0.22), v(5.87, 0.45, 1.87)];
pub const BATH_SPOUT: Vec3 = v(5.535, 0.7, 0.34);
/// The fridge, and how thick it is.
pub const FRIDGE: [Vec3; 2] = [v(12.05, 0.0, 9.2), v(12.86, 1.85, 9.88)];
pub const FRIDGE_WALL: f32 = 0.05;
/// How far the kitchen of the house was moved to be that of the apartment.
pub const FLAT_KITCHEN: Vec3 = v(-7.0, 0.0, -2.4);
/// The bowl for a fire on the roof, where it stands and where the coals lie, from the corner of the apartment.
pub const FIRE_BOWL: Vec3 = v(7.5, LOW + 0.4, 13.3);
/// The shower, from corner to corner, and the middle of its head.
pub const SHOWER: [Vec3; 2] = [v(4.1, 0.0, 0.1), v(5.0, 2.2, 1.25)];
pub const SHOWER_HEAD: Vec3 = v(4.55, 2.08, 0.62);
/// Seconds until the bath is full.
pub const FILLS: f32 = 7.0;

impl Fitting {
    /// (Saves and what goes over the wire count on it: new ones come last.)
    pub const ALL: [Fitting; 10] = [Fitting::WoodStove, Fitting::FirePit, Fitting::Stove, Fitting::Fountain, Fitting::Bath, Fitting::Fridge, Fitting::FlatStove, Fitting::FlatFridge, Fitting::FireBowl, Fitting::Shower];

    pub fn site(self) -> Site {
        match self {
            Fitting::WoodStove | Fitting::FirePit => Site::Cabin,
            Fitting::Stove | Fitting::Fountain | Fitting::Bath | Fitting::Fridge => Site::House,
            Fitting::FlatStove | Fitting::FlatFridge | Fitting::FireBowl | Fitting::Shower => Site::Apartment,
        }
    }

    /// How far it is from where its places are told from: the corner of its house, or the kitchen of the house.
    pub fn moved(self) -> Vec3 {
        let corner = self.site().origin();
        if matches!(self, Fitting::FlatStove | Fitting::FlatFridge) { corner + FLAT_KITCHEN } else { corner }
    }

    /// What has to be looked at to use it: two corners.
    pub fn reach(self) -> (Vec3, Vec3) {
        let (lo, hi) = match self {
            Fitting::WoodStove => (v(0.2, 0.1, 0.25), v(0.88, 0.9, 0.95)),
            Fitting::FirePit => (v(5.35, LOW, 13.25), v(6.45, LOW + 0.5, 14.35)),
            Fitting::FireBowl => (FIRE_BOWL - v(0.5, 0.4, 0.5), FIRE_BOWL + v(0.5, 0.15, 0.5)),
            Fitting::Shower => (SHOWER[0], SHOWER[1]),
            Fitting::Stove | Fitting::FlatStove => (v(10.1, 0.1, 9.25), v(10.73, 1.12, 9.85)),
            Fitting::Fountain => (v(5.8, LOW, 18.7), v(7.2, LOW + 1.15, 20.1)),
            Fitting::Bath => (v(5.12, 0.0, 0.14), v(5.95, 0.8, 1.95)),
            Fitting::Fridge | Fitting::FlatFridge => (v(12.05, 0.0, 9.12), v(12.86, 1.84, 9.3)),
        };
        (lo + self.moved(), hi + self.moved())
    }

    /// Where it is, for whoever hears it or reaches for it.
    pub fn at(self) -> Vec3 {
        let (lo, hi) = self.reach();
        (lo + hi) * 0.5
    }

    /// What can be done with it, if it is on or off.
    pub fn hint(self, on: bool) -> &'static str {
        match (self, on) {
            (Fitting::WoodStove | Fitting::FirePit | Fitting::FireBowl, false) => "LIGHT THE FIRE",
            (Fitting::WoodStove | Fitting::FirePit | Fitting::FireBowl, true) => "PUT THE FIRE OUT",
            (Fitting::Stove | Fitting::FlatStove, false) => "TURN THE STOVE ON",
            (Fitting::Stove | Fitting::FlatStove, true) => "TURN THE STOVE OFF",
            (Fitting::Fountain, false) => "TURN THE FOUNTAIN ON",
            (Fitting::Fountain, true) => "TURN THE FOUNTAIN OFF",
            (Fitting::Shower, false) => "TURN THE SHOWER ON",
            (Fitting::Shower, true) => "TURN THE SHOWER OFF",
            (Fitting::Bath, false) => "RUN A BATH",
            (Fitting::Bath, true) => "LET THE WATER OUT",
            (Fitting::Fridge | Fitting::FlatFridge, false) => "OPEN THE FRIDGE",
            (Fitting::Fridge | Fitting::FlatFridge, true) => "CLOSE THE FRIDGE",
        }
    }

    /// What a save calls it. Never change one.
    pub fn id(self) -> &'static str {
        match self {
            Fitting::WoodStove => "wood-stove",
            Fitting::FirePit => "fire-pit",
            Fitting::Stove => "stove",
            Fitting::Fountain => "fountain",
            Fitting::Bath => "bath",
            Fitting::Fridge => "fridge",
            Fitting::FlatStove => "flat-stove",
            Fitting::FlatFridge => "flat-fridge",
            Fitting::FireBowl => "fire-bowl",
            Fitting::Shower => "shower",
        }
    }

    /// Whether it is a fire that dries what stands near it. (A flame under a pan does not.)
    pub fn warms(self) -> bool {
        matches!(self, Fitting::WoodStove | Fitting::FirePit | Fitting::FireBowl)
    }

    /// Whether it burns.
    pub fn burns(self) -> bool {
        matches!(self, Fitting::WoodStove | Fitting::FirePit | Fitting::Stove | Fitting::FlatStove | Fitting::FireBowl)
    }
}

impl House {
    /// A kitchen stove among the units: an oven with a window, four places to cook, knobs, and a kettle.
    pub(super) fn stove(&mut self) {
        let (w, e, front) = (10.121, 10.704, 9.302);
        self.put(v(w, 0.13, front - 0.006), v(e, 0.72, 9.322), 0x2f3335, Look::Metal, Is::Slight);
        self.put(v(w, 0.73, front - 0.006), v(e, 0.845, 9.322), STEEL, Look::Metal, Is::Slight);
        self.put(OVEN[0], OVEN[1], 0x0d0c0b, Look::Glaze, Is::Air);
        let bar = [v(w + 0.06, 0.655, front - 0.006), v(w + 0.06, 0.655, front - 0.045), v(e - 0.06, 0.655, front - 0.045), v(e - 0.06, 0.655, front - 0.006)];
        self.of(Look::Metal).tube(&bar, 10, None, |_| 0.009, |_| hex(STEEL));
        for i in 0..5 {
            let x = w + 0.085 + i as f32 * 0.103;
            self.of(Look::Paint).tube(&[v(x, 0.788, front - 0.004), v(x, 0.788, front - 0.032)], 16, None, |_| 0.019, |_| hex(BLACK));
            self.put(v(x - 0.002, 0.79, front - 0.034), v(x + 0.002, 0.806, front - 0.03), WHITE, Look::Paint, Is::Air);
        }
        self.put(v(w + 0.005, 0.9, 9.34), v(e - 0.005, 0.91, 9.84), 0x26292b, Look::Metal, Is::Slight);
        for at in RINGS {
            let foot = at.with_y(0.91);
            self.of(Look::Metal).lathe(foot, &[(0.0, 0.016), (0.03, 0.016), (0.034, 0.008), (0.034, 0.0)], hex(0x50565a), 24);
            // What a pan stands on: four bars of iron.
            for i in 0..4 {
                let (sin, cos) = (i as f32 * std::f32::consts::FRAC_PI_2).sin_cos();
                let way = v(cos, 0.0, sin);
                self.of(Look::Paint).tube(&[foot + way * 0.095, foot + way * 0.095 + Vec3::Y * 0.03, foot + way * 0.022 + Vec3::Y * 0.03], 6, None, |_| 0.005, |_| hex(BLACK));
            }
        }
        // A kettle with a handle and a spout, enamelled.
        const ENAMEL: u32 = 0xb5452f;
        let foot = RINGS[KETTLE].with_y(0.945);
        self.of(Look::Glaze).lathe(foot, &[(0.0, 0.0), (0.082, 0.0), (0.094, 0.02), (0.09, 0.07), (0.062, 0.115), (0.035, 0.125), (0.0, 0.13)], hex(ENAMEL), 32);
        self.of(Look::Glaze).tube(&[foot + v(-0.07, 0.05, 0.0), foot + v(-0.105, 0.09, 0.0), SPOUT - Vec3::Y * 0.01], 12, None, |t| 0.018 - 0.008 * t, |_| hex(ENAMEL));
        self.of(Look::Paint).ball(foot + v(0.0, 0.14, 0.0), 0.012, hex(BLACK), 12, 1.0);
        let arch: Vec<Vec3> = (0..=10).map(|i| { let (sin, cos) = (i as f32 / 10.0 * std::f32::consts::PI).sin_cos(); foot + v(0.0, 0.085 + sin * 0.125, cos * 0.075) }).collect();
        self.of(Look::Paint).tube(&arch, 10, None, |_| 0.007, |_| hex(BLACK));
        self.solid(foot - v(0.1, 0.0, 0.1), foot + v(0.1, 0.16, 0.1), ENAMEL, Is::Slight);
    }

    /// A bath that can be filled: its sides, its floor, and a tap at its head.
    pub(super) fn bath(&mut self) {
        let (lo, hi) = (v(5.12, 0.0, 0.14), v(5.95, 0.56, 1.95));
        let [inner, full] = BATH;
        for (a, b) in [
            (lo, v(inner.x, hi.y, hi.z)),
            (v(full.x, lo.y, lo.z), hi),
            (v(inner.x - 0.03, lo.y, lo.z), v(full.x + 0.03, hi.y, inner.z)),
            (v(inner.x - 0.03, lo.y, full.z), v(full.x + 0.03, hi.y, hi.z)),
        ] {
            self.cushion(a, b, WHITE, Look::Glaze, 0.03, Is::Air);
        }
        self.put(v(lo.x + 0.02, 0.02, lo.z + 0.02), v(hi.x - 0.02, inner.y, hi.z - 0.02), WHITE, Look::Glaze, Is::Air);
        self.solid(lo, hi, WHITE, Is::Solid);
        self.of(Look::Metal).lathe(v(BATH_SPOUT.x, inner.y, 0.5), &[(0.0, 0.003), (0.026, 0.003), (0.03, 0.0)], hex(STEEL), 24);
        self.tap(v(BATH_SPOUT.x, 0.56, 0.18), BATH_SPOUT, 0.76, 0.013);
    }

    /// A fridge without its door, which swings (`scene/fittings.rs` has it), and what is kept in it.
    pub(super) fn fridge(&mut self) {
        let [lo, hi] = FRIDGE;
        const WALL: f32 = FRIDGE_WALL;
        const ENAMEL: u32 = 0xe4e3de;
        let lo = lo.with_z(lo.z + WALL);
        for (a, b) in [
            (lo, v(lo.x + WALL, hi.y, hi.z)),
            (v(hi.x - WALL, lo.y, lo.z), hi),
            (v(lo.x, hi.y - WALL, lo.z), hi),
            (lo, v(hi.x, 0.12, hi.z)),
            (v(lo.x, lo.y, hi.z - WALL), hi),
        ] {
            self.put(a, b, ENAMEL, Look::Paint, Is::Air);
        }
        self.solid(FRIDGE[0], FRIDGE[1], ENAMEL, Is::Solid);
        let (w, e, n, s) = (lo.x + WALL, hi.x - WALL, lo.z + 0.03, hi.z - WALL);
        for y in [0.5, 0.88, 1.26] {
            self.put(v(w, y, n), v(e, y + 0.012, s), 0xc9dadd, Look::Glaze, Is::Air);
        }
        // Milk, juice, cheese, jars, a bowl of eggs, and greens from the garden.
        for (x, h, colour) in [(0.1, 0.26, 0xf2f0ea), (0.21, 0.26, 0xf2f0ea), (0.34, 0.22, 0xd98a2b)] {
            self.cushion(v(w + x, 1.272, n + 0.12), v(w + x + 0.085, 1.272 + h, n + 0.205), colour, Look::Paint, 0.012, Is::Air);
        }
        self.cushion(v(w + 0.1, 0.892, n + 0.12), v(w + 0.32, 0.97, n + 0.28), 0xe0b64a, Look::Paint, 0.01, Is::Air);
        for i in 0..3 {
            let at = v(w + 0.42 + i as f32 * 0.1, 0.892, n + 0.17);
            self.of(Look::Glaze).lathe(at, &[(0.0, 0.0), (0.038, 0.0), (0.04, 0.09), (0.03, 0.105), (0.0, 0.105)], hex([0x8e2f2a, 0x6f7f3a, 0xc07a2c][i]), 20);
            self.of(Look::Metal).lathe(at + Vec3::Y * 0.105, &[(0.0, 0.016), (0.034, 0.016), (0.035, 0.0)], hex(STEEL), 20);
        }
        self.of(Look::Glaze).lathe(v(w + 0.22, 0.512, n + 0.24), &[(0.0, 0.0), (0.06, 0.0), (0.13, 0.07), (0.122, 0.07), (0.055, 0.012), (0.0, 0.012)], hex(LINEN), 28);
        for i in 0..6 {
            let (sin, cos) = (i as f32 * 1.05).sin_cos();
            self.of(Look::Glaze).ball(v(w + 0.22 + cos * 0.06, 0.562, n + 0.24 + sin * 0.06), 0.026, hex(0xd9a984), 14, 1.2);
        }
        for i in 0..7 {
            let (sin, cos) = (i as f32 * 2.4).sin_cos();
            self.of(Look::Cloth).ball(v(w + 0.5 + cos * 0.06, 0.56 + (i % 3) as f32 * 0.03, n + 0.22 + sin * 0.05), 0.05, hex(if i % 2 == 0 { 0x6f9a43 } else { 0x86ad55 }), 10, 0.7);
        }
        for i in 0..5 {
            self.of(Look::Glaze).ball(v(w + 0.12 + i as f32 * 0.11, 0.165, n + 0.2), 0.042, hex(if i % 2 == 0 { 0xb8352a } else { 0xc9822f }), 14, 0.95);
        }
    }
}
