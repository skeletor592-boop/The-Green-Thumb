//! Watering cans: what each can do, and how it looks.

use crate::{plants::Pile, shape::{Look, Shape, Stand, curve, hex}};
use glam::Vec3;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CanKind {
    Classic,
    Copper,
    Enamel,
    Garden,
    Brass,
    /// The hose out in the yard, which never runs dry.
    Hose,
}

/// All there is to know of one.
pub struct CanDef {
    /// What a save calls it. Never change one.
    pub id: &'static str,
    pub name: &'static str,
    pub about: &'static str,
    pub price: u32,
    /// How much it holds and how fast it pours, with the first one at 1.
    pub holds: f32,
    pub pours: f32,
    /// Metres around what it waters that get wet as well.
    pub wide: f32,
    /// How large it is, with the first one at 1.
    pub size: f32,
    colour: u32,
    trim: u32,
    body: &'static [(f32, f32)],
    /// How thick the spout is at the can, and how wide its rose.
    spout: f32,
    rose: f32,
}

/// The colour of the hose.
pub const HOSE: u32 = 0x3d8a58;
/// Where it goes into its nozzle.
pub const HOSE_ENDS: Vec3 = Vec3::new(0.0, 0.03, 0.075);

/// What is held of the hose: a pistol grip, a lever, and a rose where a can has its own.
fn nozzle(body: Vec3, trim: Vec3) -> Shape {
    let v = Vec3::new;
    let mut s = Shape::default();
    s.tube(&curve(&[HOSE_ENDS, v(0.0, 0.09, 0.06), v(0.0, 0.145, 0.02), v(0.0, 0.156, -0.06), v(0.0, 0.156, -0.19)], 8), 16, None, |t| if t < 0.45 { 0.017 } else { 0.0135 }, |_| body);
    // The lever, before the fingers.
    s.tube(&curve(&[v(0.0, 0.135, -0.03), v(0.0, 0.1, -0.012), v(0.0, 0.05, 0.028)], 6), 8, None, |_| 0.0045, |_| trim);
    // A collar where the hose goes in.
    s.stand = Stand::along(HOSE_ENDS, v(0.0, -0.95, 0.25));
    s.lathe(Vec3::ZERO, &[(0.0, -0.012), (0.02, -0.012), (0.02, 0.016), (0.012, 0.018)], trim, 20);
    s.stand = Stand::along(v(0.0, 0.156, -0.185), Vec3::NEG_Z);
    s.lathe(Vec3::ZERO, &[(0.0145, -0.01), (0.017, 0.0), (0.026, 0.03), (0.027, 0.04), (0.0, 0.042)], trim, 24);
    s.stand = Stand::HERE;
    s
}

impl CanKind {
    pub const ALL: [CanKind; 6] = [CanKind::Classic, CanKind::Copper, CanKind::Enamel, CanKind::Garden, CanKind::Brass, CanKind::Hose];

    pub fn def(self) -> &'static CanDef {
        // Inside every body there is room for the same water: 7 cm to each side, 1 to 13 cm high.
        match self {
            CanKind::Classic => &CanDef { id: "can", name: "WATERING CAN", about: "THE ONE THAT WAS ALWAYS THERE", price: 8, holds: 1.0, pours: 1.0, wide: 0.0, size: 1.0, colour: 0x5e7f78, trim: 0xb08a4e, body: &[(0.0, 0.0), (0.07, 0.0), (0.076, 0.006), (0.076, 0.13), (0.07, 0.142), (0.045, 0.15), (0.045, 0.156), (0.041, 0.156), (0.041, 0.147), (0.068, 0.138), (0.072, 0.128), (0.072, 0.008), (0.0, 0.006)], spout: 0.014, rose: 0.024 },
            CanKind::Copper => &CanDef { id: "can-copper", name: "COPPER CAN", about: "SMALL. POURS SLOWLY, SO THAT NOTHING IS DROWNED", price: 18, holds: 0.7, pours: 0.5, wide: 0.0, size: 0.84, colour: 0xc77a4a, trim: 0x8a4f2e, body: &[(0.0, 0.0), (0.066, 0.0), (0.084, 0.02), (0.092, 0.055), (0.086, 0.1), (0.076, 0.13), (0.05, 0.148), (0.04, 0.162), (0.044, 0.17), (0.04, 0.17), (0.036, 0.162), (0.046, 0.146), (0.072, 0.128), (0.082, 0.098), (0.088, 0.055), (0.08, 0.022), (0.0, 0.006)], spout: 0.009, rose: 0.009 },
            CanKind::Enamel => &CanDef { id: "can-enamel", name: "ENAMEL CAN", about: "HOLDS HALF AS MUCH AGAIN", price: 22, holds: 1.5, pours: 1.0, wide: 0.0, size: 1.08, colour: 0xf0ece0, trim: 0x274f78, body: &[(0.0, 0.0), (0.084, 0.0), (0.086, 0.005), (0.077, 0.14), (0.079, 0.146), (0.077, 0.15), (0.073, 0.15), (0.073, 0.128), (0.076, 0.008), (0.0, 0.006)], spout: 0.014, rose: 0.022 },
            CanKind::Garden => &CanDef { id: "can-garden", name: "GARDEN CAN", about: "HOLDS A LOT, AND WATERS WHAT STANDS CLOSE BY AS WELL", price: 40, holds: 2.5, pours: 1.5, wide: 0.5, size: 1.22, colour: 0xa9b1b3, trim: 0x7b8486, body: &[(0.0, 0.0), (0.08, 0.0), (0.082, 0.004), (0.08, 0.012), (0.08, 0.04), (0.083, 0.044), (0.08, 0.048), (0.08, 0.1), (0.083, 0.104), (0.08, 0.108), (0.08, 0.14), (0.076, 0.146), (0.074, 0.14), (0.074, 0.008), (0.0, 0.006)], spout: 0.017, rose: 0.04 },
            CanKind::Brass => &CanDef { id: "can-brass", name: "GOLDEN CAN", about: "THE BEST THERE IS: HOLDS MOST, POURS FAST AND WIDE", price: 120, holds: 4.0, pours: 1.8, wide: 0.7, size: 1.1, colour: 0xd9a83c, trim: 0x274a3a, body: &[(0.0, 0.0), (0.062, 0.0), (0.066, 0.008), (0.078, 0.02), (0.09, 0.07), (0.088, 0.105), (0.077, 0.132), (0.054, 0.146), (0.054, 0.156), (0.06, 0.16), (0.054, 0.162), (0.049, 0.156), (0.049, 0.144), (0.073, 0.128), (0.084, 0.104), (0.086, 0.07), (0.075, 0.022), (0.0, 0.01)], spout: 0.013, rose: 0.032 },
            // (It is always there, so nobody ever buys one.)
            CanKind::Hose => &CanDef { id: "hose", name: "GARDEN HOSE", about: "NEVER RUNS EMPTY, SPRAYS FAR, AND WATERS WHAT STANDS CLOSE BY AS WELL. ONLY OUT IN THE YARD", price: 25, holds: 1.0, pours: 1.6, wide: 0.75, size: 1.0, colour: 0x2f6f4a, trim: 0xb08a4e, body: &[], spout: 0.012, rose: 0.022 },
        }
    }

    /// The can standing on its foot, its spout to the front.
    pub fn pile(self) -> Pile {
        let v = Vec3::new;
        let d = self.def();
        let (body, trim) = (hex(d.colour), hex(d.trim));
        if self == CanKind::Hose {
            return Pile::from([(Look::Metal, nozzle(body, trim))]);
        }
        let mut can = Shape::default();
        can.lathe(Vec3::ZERO, d.body, body, 40);
        let thin = d.spout * 0.57;
        can.tube(&curve(&[v(0.0, 0.03, -0.07), v(0.0, 0.075, -0.14), v(0.0, 0.15, -0.215)], 6), 14, None, |t| d.spout - (d.spout - thin) * t, |_| body);
        can.tube(&curve(&[v(0.0, 0.135, 0.066), v(0.0, 0.17, 0.1), v(0.0, 0.15, 0.14), v(0.0, 0.09, 0.145), v(0.0, 0.03, 0.075)], 6), 10, None, |_| 0.007, |_| trim);
        can.tube(&curve(&[v(0.0, 0.15, -0.035), v(0.0, 0.2, -0.02), v(0.0, 0.2, 0.03), v(0.0, 0.15, 0.045)], 6), 10, None, |_| 0.006, |_| trim);
        can.stand = Stand::along(v(0.0, 0.152, -0.218), v(0.0, 0.7, -0.7));
        can.lathe(Vec3::ZERO, &[(thin * 0.75, -0.02), (d.rose, 0.004), (d.rose, 0.01), (0.0, 0.013)], trim, 24);
        can.stand = Stand::HERE;
        Pile::from([(if self == CanKind::Enamel { Look::Glaze } else { Look::Metal }, can)])
    }
}
