//! Those of the four places off the stair, their guardians, and the two that go where they like.

use super::{Mouth::{Open, Sewn, Shut}, *};

const RIME: Stain = Stain(0x7c_8c_9a, 0.26);
const FROZEN: Stain = Stain(0x56_66_74, 0.34);
const MEAT: Stain = Stain(0x6a_26_24, 0.40);
const FAT: Stain = Stain(0x86_62_50, 0.40);
const INK: Stain = Stain(0x0c_0b_12, 0.12);
const PAGE: Stain = Stain(0x86_78_5c, 0.46);
const COVER: Stain = Stain(0x3a_20_1a, 0.40);
const GREASE: Stain = Stain(0x8c_86_7c, 0.34);
const WINE: Stain = Stain(0x4a_16_1c, 0.44);
const MOTLEY: Stain = Stain(0x5e_4a_1c, 0.46);

/// A turn that lays something made facing -z against the side of a round thing, looking out at `a`.
fn outward(a: f32) -> Quat {
    Quat::from_rotation_y(-a - FRAC_PI_2)
}

/// Ice that has run down and set.
fn icicles(s: &mut Shape, at: Vec3, wide: f32, deep: f32, many: i32, long: f32) {
    for i in 0..many {
        let a = i as f32 / many as f32 * TAU;
        let p = at + v(a.cos() * wide, 0.0, a.sin() * deep);
        let k = 0.45 + ((i * 7) % 5) as f32 * 0.16;
        s.tube(&[(p, 0.014), (p - Vec3::Y * long * k * 0.5, 0.009), (p - Vec3::Y * long * k, 0.0008)], 4, RIME);
    }
}

/// Growing outward through the cloth.
fn frost(s: &mut Shape, low: f32, high: f32, wide: f32, deep: f32, many: i32) {
    for i in 0..many {
        let a = i as f32 * 2.399;
        let y = low + (high - low) * (i as f32 + 0.5) / many as f32;
        let p = v(a.cos() * wide, y, a.sin() * deep);
        s.tube(&[(p * v(0.75, 1.0, 0.75), 0.022), (p * v(1.30, 1.0, 1.30) + v(0.0, 0.05, 0.0), 0.002)], 4, RIME.dim(0.8 + (i % 3) as f32 * 0.14));
    }
}

fn tooth(s: &mut Shape, at: Vec3, way: Vec3, thick: f32) {
    s.tube(&[(at - way * 0.2, thick * 0.8), (at + way * 0.3, thick), (at + way, thick * 0.06)], 5, BONE);
}

fn top_hat(s: &mut Shape, cloth: Stain, band: Stain) {
    let mut c = Clay::new(0.008, 0.002);
    c.lathe(v(0.0, 0.205, 0.01), &[(0.0, 0.165), (0.012, 0.160), (0.022, 0.095), (0.14, 0.088), (0.25, 0.102), (0.262, 0.090)], 1.08, cloth);
    c.lathe(v(0.0, 0.232, 0.01), &[(0.0, 0.099), (0.034, 0.096)], 1.08, band);
    c.fire(0.0115, s);
}

/// White, with what was painted on it since, by somebody in a hurry.
fn painted(mouth: Mouth, ink: Stain) -> Shape {
    with(face_of(GREASE, mouth, 0.7, 0.0090), |s| {
        for x in [-1.0f32, 1.0] {
            // Down through both eyes, and from the corners of the mouth, too far.
            s.tube(&[(v(x * 0.030, 0.158, -0.081), 0.004), (v(x * 0.031, 0.128, -0.090), 0.006), (v(x * 0.034, 0.080, -0.083), 0.005), (v(x * 0.036, 0.040, -0.070), 0.001)], 4, VOID);
            s.tube(&[(v(x * 0.020, 0.034, -0.086), 0.004), (v(x * 0.045, 0.046, -0.070), 0.0045), (v(x * 0.064, 0.082, -0.046), 0.001)], 4, ink);
        }
    })
}

fn book(open: bool, k: f32) -> Shape {
    let mut s = Shape::default();
    let mut c = Clay::new(0.006, 0.0025);
    for m in [-1.0f32, 1.0] {
        let turn = zed(m * if open { 0.22 } else { 1.52 });
        c.slab(v(m * if open { 0.105 } else { 0.028 }, if open { 0.022 } else { 0.10 }, 0.0) * k, v(0.105, 0.006, 0.145) * k, 0.003, turn, COVER);
        c.slab(v(m * if open { 0.098 } else { 0.012 }, if open { 0.038 } else { 0.10 }, 0.0) * k, v(0.095, 0.014, 0.135) * k, 0.003, turn, PAGE);
    }
    c.fire(0.0135 * k.max(0.8), &mut s);
    s
}

pub(super) fn anatomy(kind: Kind) -> [Limb; 6] {
    match kind {
        Kind::RimeWalker => {
            // Whoever went out for wood. He is still carrying it.
            let coat_ = Stain(0x30_32_38, 0.42);
            let t = with(coat(coat_, 0.55, 0.7, 0.16), |s| {
                frost(s, 0.75, 1.48, 0.17, 0.13, 26);
                for i in 0..7 {
                    let (x, y) = ((i % 3) as f32 * 0.055 - 0.055, 1.30 + (i / 3) as f32 * 0.055);
                    s.tube(&[(v(-0.30 + x * 0.3, y, 0.10 + x * 0.5), 0.026), (v(0.30 + x * 0.4, y + 0.05 + x * 0.2, 0.12 + x * 0.5), 0.022)], 6, BARK.dim(1.2));
                }
                s.tube(&[(v(-0.12, 1.24, 0.14), 0.009), (v(-0.17, 1.43, -0.12), 0.009), (v(-0.06, 1.10, -0.20), 0.009)], 4, ROPE);
                s.tube(&[(v(0.12, 1.24, 0.14), 0.009), (v(0.17, 1.43, -0.12), 0.009), (v(0.06, 1.10, -0.20), 0.009)], 4, ROPE);
                icicles(s, v(0.0, 0.60, 0.0), 0.19, 0.15, 13, 0.24);
            });
            let head = with(face(FROZEN, Open(0.050), 0.9), |s| {
                hair(s, 0.05, 0.0, Stain(0x5e_66_6c, 0.4));
                // Breath, from when there was any. It froze going out.
                for i in 0..13 {
                    let x = (i as f32 - 6.0) * 0.0085;
                    let long = 0.10 + ((i * 5) % 4) as f32 * 0.028 - x.abs() * 0.7;
                    s.tube(&[(v(x, 0.030, -0.082), 0.007), (v(x * 1.2, 0.03 - long * 0.5, -0.094), 0.0055), (v(x * 1.3, 0.03 - long, -0.080), 0.0006)], 4, RIME);
                }
                icicles(s, v(0.0, 0.145, -0.030), 0.072, 0.066, 11, 0.045);
                stare(s, 0.110, -0.089, 0.029, 0.0052, COLD);
            });
            let a = with(arm(FROZEN, Some(coat_), 1.12, 0.075, false), |s| icicles(s, WRIST + v(0.0, 0.02, 0.0), 0.035, 0.030, 7, 0.13));
            Man::new(t, head, a, leg(FROZEN, Some(ASH), 1.1)).lean(0.16).arm(Weapon::Axe).parts()
        }
        Kind::HarnessDog => {
            let head = with(hound(FROZEN, BONE, 0.07, false), |s| {
                icicles(s, v(0.0, -0.055, -0.13), 0.028, 0.05, 9, 0.09);
                stare(s, 0.040, -0.112, 0.045, 0.0085, COLD);
            });
            beast(Hide { skin: FROZEN.dim(0.75), bone: BONE.dim(0.8), ribs: true, head }, |s| {
                for z in [-0.40f32, -0.16, 0.14] {
                    let r = if z < 0.0 { 0.175 } else { 0.115 };
                    let ring: Vec<_> = (0..=12).map(|k| { let a = k as f32 / 12.0 * TAU; (v(a.cos() * r * 0.88, 0.775 + a.sin() * r * 1.05, z), 0.015) }).collect();
                    s.tube(&ring, 5, LEATHER);
                }
                for x in [-1.0f32, 1.0] {
                    // The traces were cut. The sled is somewhere behind, and not empty.
                    s.tube(&[(v(x * 0.15, 0.80, -0.38), 0.012), (v(x * 0.155, 0.76, -0.10), 0.012), (v(x * 0.13, 0.70, 0.40), 0.011), (v(x * 0.17, 0.36, 0.66), 0.009), (v(x * 0.14, 0.03, 0.98), 0.006)], 5, LEATHER.dim(0.8));
                    s.join(&bell(0.045, BRONZE), Transform::from_xyz(x * 0.15, 0.72, -0.40));
                }
                for i in 0..17 {
                    let k = i as f32 / 16.0;
                    let p = v(((i * 5) % 3) as f32 * 0.035 - 0.035, 0.915 - k * 0.04, -0.46 + k * 0.90);
                    s.tube(&[(p, 0.020), (p + v(0.0, 0.10 + (i % 3) as f32 * 0.03, 0.07), 0.001)], 4, RIME.dim(0.85));
                }
            })
        }
        Kind::Drifter => {
            // From a little way off it is a drift. It has been a drift for years.
            let snow = Stain(0x74_82_90, 0.18);
            let mut t = Shape::default();
            let mut c = Clay::new(0.09, 0.012);
            c.ball(v(0.0, 0.50, 0.06), v(0.56, 0.30, 0.52), snow).ball(v(0.22, 0.66, 0.22), v(0.26, 0.20, 0.26), snow).ball(v(-0.24, 0.60, -0.08), v(0.24, 0.18, 0.28), snow.dim(0.92));
            c.soft(0.03).egg(v(0.0, 0.47, -0.46), v(0.24, 0.13, 0.20), Quat::IDENTITY, GUM).cut();
            c.fire(0.0260, &mut t);
            for i in 0..12 {
                let a = PI * (i as f32 + 0.5) / 12.0;
                for up in [1.0f32, -1.0] {
                    let p = v(a.cos() * 0.225, 0.47 + up * a.sin() * 0.115, -0.50);
                    t.tube(&[(p, 0.018), (p + v(-a.cos() * 0.05, -up * 0.085, -0.03), 0.001)], 4, RIME);
                }
            }
            // Those it has had. A sleeve, a hand; a boot; a face quite near the top.
            t.join(&face(FROZEN, Shut, 0.8), Transform::from_xyz(0.17, 0.72, -0.10).with_rotation(ex(-0.7) * zed(0.5)).with_scale(Vec3::splat(1.05)));
            t.join(&arm(FROZEN, Some(ASH), 1.0, 0.08, false), Transform::from_xyz(-0.22, 0.60, 0.10).with_rotation(zed(0.7) * ex(PI)));
            t.join(&arm(FROZEN, Some(WINE), 0.9, 0.08, false), Transform::from_xyz(0.36, 0.52, 0.10).with_rotation(zed(-1.0) * ex(PI + 0.3)).with_scale(Vec3::splat(0.85)));
            t.join(&leg(FROZEN, Some(ASH), 1.0), Transform::from_xyz(-0.05, 0.62, 0.38).with_rotation(ex(-2.2)).with_scale(Vec3::splat(0.6)));
            t.ember(v(-0.075, 0.625, -0.44), 0.013, COLD).ember(v(0.075, 0.625, -0.44), 0.013, COLD).ember(v(0.0, 0.665, -0.42), 0.008, COLD);
            crab(FROZEN.dim(0.8), t, None)
        }
        Kind::Molar => {
            let mut t = Shape::default();
            let mut c = Clay::new(0.05, 0.006);
            let ivory = Stain(0x8a_7c_5e, 0.44);
            // Four cusps up, and the roots hang behind.
            for (x, z) in [(-0.21f32, -0.16f32), (0.21, -0.16), (-0.21, 0.20), (0.21, 0.20)] {
                c.ball(v(x, 0.74, z), v(0.20, 0.27, 0.20), ivory);
            }
            c.ball(v(0.0, 0.62, 0.02), v(0.40, 0.24, 0.38), ivory);
            c.soft(0.05).egg(v(0.0, 1.02, 0.02), v(0.13, 0.20, 0.13), Quat::IDENTITY, VOID).cut();
            c.soft(0.02).ball(v(0.22, 0.86, -0.32), v(0.085, 0.105, 0.09), Stain(0x20_14_0e, 0.7)).cut();
            c.fire(0.0240, &mut t);
            let mut c = Clay::new(0.05, 0.010);
            c.ball(v(0.0, 0.46, 0.04), v(0.38, 0.13, 0.36), MEAT).bone(v(-0.2, 0.46, 0.20), v(-0.28, 0.30, 0.66), 0.10, 0.018, MEAT).bone(v(0.2, 0.46, 0.20), v(0.30, 0.34, 0.62), 0.10, 0.018, MEAT);
            c.fire(0.0210, &mut t);
            for i in 0..14 {
                let a = i as f32 / 14.0 * TAU;
                t.tube(&[(v(a.cos() * 0.34, 0.50, 0.04 + a.sin() * 0.33), 0.022), (v(a.cos() * 0.43, 0.42, 0.04 + a.sin() * 0.42), 0.017), (v(a.cos() * 0.42, 0.28 - (i % 3) as f32 * 0.05, 0.04 + a.sin() * 0.43), 0.002)], 5, MEAT.dim(0.8));
            }
            // In the rotten place there is an eye.
            t.eye(v(0.21, 0.855, -0.305), 0.050, EYE_WHITE, VOID, DULL);
            cracks_dark(&mut t, v(0.0, 0.66, 0.02), v(0.415, 0.34, 0.39), 7);
            crab(MEAT, t, Some(ivory))
        }
        Kind::Swallowed => {
            // It got most of the way down.
            let t = with(torso(FAT, 0.55, 0.12), |s| {
                let mut c = Clay::new(0.04, 0.010);
                c.ball(v(0.0, 1.05, -0.06), v(0.205, 0.20, 0.185), FAT).ball(v(0.08, 0.95, -0.16), v(0.09, 0.09, 0.08), MEAT);
                c.fire(0.0200, s);
                // Hands and a mouth, pressed out from the inside.
                for (x, y, r) in [(-0.10f32, 1.12f32, 0.4f32), (0.11, 1.10, -0.5)] {
                    let mut palm = Shape::default();
                    hand(&mut palm, Vec3::ZERO, 0.095, FAT.dim(0.9), false, FAT.dim(0.7));
                    s.join(&palm, Transform::from_xyz(x, y, -0.225).with_rotation(zed(r + PI) * ex(-0.3)).with_scale(Vec3::splat(1.15)));
                }
                s.join(&face(FAT.dim(0.92), Open(0.05), 1.0), Transform::from_xyz(0.0, 0.93, -0.160).with_rotation(zed(0.15)).with_scale(Vec3::splat(0.92)));
                s.skirt(v(0.0, 0.92, 0.0), 0.17, 0.15, v(0.0, -0.34, 0.0), 0.02, 0.9, DRIED);
                for i in 0..9 {
                    let a = i as f32 * 0.7;
                    s.tube(&[(v(a.cos() * 0.15, 1.36, a.sin() * 0.11), 0.010), (v(a.cos() * 0.19, 1.16, a.sin() * 0.17), 0.012), (v(a.cos() * 0.20, 0.95 - (i % 3) as f32 * 0.06, a.sin() * 0.18), 0.002)], 4, GORE);
                }
            });
            let head = with(Shape::default(), |s| {
                // A film over the face, and the face behind it.
                let mut c = Clay::new(0.028, 0.003);
                c.ball(v(0.0, 0.125, 0.0), v(0.088, 0.122, 0.105), FAT).bone(v(0.0, -0.03, 0.01), v(0.0, 0.06, 0.0), 0.055, 0.055, FAT);
                c.soft(0.020);
                for x in [-1.0f32, 1.0] {
                    c.ball(v(x * 0.032, 0.140, -0.102), v(0.022, 0.017, 0.016), MEAT.dim(0.4)).cut();
                }
                c.ball(v(0.0, 0.060, -0.098), v(0.024, 0.046, 0.024), GORE).cut();
                c.fire(0.0088, s);
                for i in 0..5 {
                    let x = (i as f32 - 2.0) * 0.010;
                    s.tube(&[(v(x, 0.10, -0.092), 0.0028), (v(x * 1.3, 0.060, -0.104), 0.0020), (v(x, 0.020, -0.090), 0.0028)], 3, FAT);
                }
            });
            Man::new(t, head, arm(FAT, None, 1.05, 0.10, false), leg(MEAT.dim(0.8), None, 1.15)).lean(0.12).parts()
        }
        Kind::BellTongue => {
            // Nine were cut out. They did not stop.
            let mut t = Shape::default();
            let mut c = Clay::new(0.05, 0.007);
            let mut last = v(0.0, 0.34, 0.34);
            for i in 1..=9 {
                let k = i as f32 / 9.0;
                let p = v(0.0, 0.34 + (k * 2.2).sin() * 0.72, 0.34 - k * 0.30 - (k - 0.6).max(0.0) * 1.5);
                let r = 0.17 + (k * PI).sin() * 0.06 - k * 0.05;
                c.bone(last, p, r + 0.01, r, if i < 3 { GORE } else { MEAT });
                last = p;
            }
            c.soft(0.02).slab(v(0.0, 1.10, -0.32), v(0.010, 0.30, 0.20), 0.004, ex(0.5), GUM).cut();
            c.fire(0.0215, &mut t);
            for i in 0..34 {
                let a = i as f32 * 2.399;
                let k = 0.30 + (i as f32 / 34.0) * 0.65;
                let p = v(0.0, 0.34 + (k * 2.2).sin() * 0.72, 0.34 - k * 0.30 - (k - 0.6).max(0.0) * 1.5);
                let out = v(a.cos(), 0.15, a.sin()).normalize();
                t.tube(&[(p + out * 0.17, 0.018), (p + out * 0.235, 0.006)], 4, MEAT.dim(1.25));
            }
            // An iron eye through the root of it, where it hung.
            let ring: Vec<_> = (0..=12).map(|k| { let a = k as f32 / 12.0 * TAU; (v(a.cos() * 0.13, 0.30 + a.sin() * 0.13, 0.52), 0.026) }).collect();
            t.tube(&ring, 6, IRON);
            t.chain(v(0.12, 0.24, 0.54), v(0.38, 0.02, 0.86), 0.06, RUST);
            for i in 0..11 {
                let a = PI * i as f32 / 10.0;
                tooth(&mut t, v(a.cos() * 0.155, 0.86 + a.sin() * 0.05, -0.46), v(0.0, -0.12 - (i % 3) as f32 * 0.03, -0.04), 0.017);
            }
            crab(GORE.dim(1.4), t, None)
        }
        Kind::Blot => {
            let mut t = Shape::default();
            let mut c = Clay::new(0.10, 0.006);
            c.ball(v(0.0, 0.34, 0.04), v(0.34, 0.26, 0.34), INK).ball(v(0.03, 0.60, -0.04), v(0.17, 0.20, 0.17), INK).ball(v(0.0, 0.10, 0.02), v(0.50, 0.09, 0.50), INK);
            for i in 0..7 {
                let a = i as f32 * 0.9;
                c.bone(v(a.cos() * 0.25, 0.22, a.sin() * 0.25), v(a.cos() * 0.56, 0.03, a.sin() * 0.56), 0.06, 0.02, INK);
            }
            c.fire(0.0230, &mut t);
            // It has picked up what was written.
            for i in 0..9 {
                let a = i as f32 * 2.399;
                let y = 0.16 + i as f32 * 0.060;
                let r = 0.36 - i as f32 * 0.022;
                t.rag(&[v(a.cos() * r - a.sin() * 0.06, y, a.sin() * r + a.cos() * 0.06), v(a.cos() * r + a.sin() * 0.06, y + 0.02, a.sin() * r - a.cos() * 0.06)], v(a.cos() * 0.08, 0.10, a.sin() * 0.08), 0.4, PAGE);
            }
            t.join(&skull(INK.dim(1.6), Open(0.05)), Transform::from_xyz(0.0, 0.50, -0.14).with_scale(Vec3::splat(1.35)));
            stare(&mut t, 0.655, -0.262, 0.040, 0.012, 0xc8_b8_90);
            crab(INK, t, None)
        }
        Kind::Reader => {
            // Tall enough for the top shelf. He has read all of them and he would like another.
            let suit = Stain(0x22_1e_1c, 0.42);
            let t = with(coat(suit, 0.62, 0.3, 0.14), |s| {
                s.rag(&[v(-0.03, 1.41, -0.25), v(0.03, 1.41, -0.25)], v(0.0, -0.34, 0.06), 0.2, WINE);
                for (i, x) in [(0, -1.0f32), (1, 1.0), (2, -1.0)] {
                    s.join(&book(false, 0.8), Transform::from_xyz(x * 0.15, 0.98 - i as f32 * 0.05, -0.02).with_rotation(outward(if x > 0.0 { 0.0 } else { PI }) * zed(0.2)));
                }
            });
            let head = with(face(Stain(0x7c_72_60, 0.40), Sewn, 1.0), |s| {
                hair(s, 0.03, 0.0, Stain(0x4c_48_44, 0.4));
                for x in [-1.0f32, 1.0] {
                    // Spectacles, and nothing whatever behind them.
                    let ring: Vec<_> = (0..=12).map(|k| { let a = k as f32 / 12.0 * TAU; (v(x * 0.034 + a.cos() * 0.027, 0.113 + a.sin() * 0.027, -0.102), 0.0036) }).collect();
                    s.tube(&ring, 5, BRONZE);
                    s.ember(v(x * 0.034, 0.113, -0.100), 0.021, 0x9c_8c_60);
                    s.tube(&[(v(x * 0.060, 0.115, -0.100), 0.003), (v(x * 0.088, 0.110, 0.02), 0.003)], 4, BRONZE);
                }
            });
            let mut m = Man::new(t, head, arm(Stain(0x74_6a_5a, 0.40), Some(suit), 0.86, 0.17, false).moved(Transform::from_scale(v(1.0, 1.18, 1.18))), leg(suit, Some(suit), 0.86)).lean(0.14);
            m.arms[0].join(&book(true, 1.25), Transform::from_translation(WRIST * 1.18 + v(0.04, -0.06, -0.10)).with_rotation(ex(0.7)));
            m.parts()
        }
        Kind::Bookworm => {
            let grub = Stain(0x7e_70_54, 0.40);
            let head = with(Shape::default(), |s| {
                let mut c = Clay::new(0.03, 0.004);
                c.ball(v(0.0, 0.0, -0.04), v(0.150, 0.145, 0.15), COVER.dim(1.1));
                c.soft(0.02).egg(v(0.0, -0.01, -0.19), v(0.085, 0.085, 0.10), Quat::IDENTITY, GUM).cut();
                c.fire(0.0125, s);
                for i in 0..14 {
                    let a = i as f32 / 14.0 * TAU;
                    tooth(s, v(a.cos() * 0.085, -0.01 + a.sin() * 0.085, -0.155), v(-a.cos() * 0.045, -a.sin() * 0.045, -0.035), 0.011);
                }
                for x in [-1.0f32, 1.0] {
                    s.bow(v(x * 0.12, -0.03, -0.10), v(x * 0.21, -0.04, -0.26), v(x * 0.03, -0.04, -0.36), 0.030, 0.004, IRON.dim(0.8));
                    for k in 0..3 {
                        s.ember(v(x * (0.05 + k as f32 * 0.028), 0.095 - k as f32 * 0.018, -0.135 + k as f32 * 0.012), 0.0085, 0xc8_a0_50);
                    }
                }
            });
            let mut p = beast(Hide { skin: grub, bone: grub.dim(0.7), ribs: false, head }, |s| {
                let mut c = Clay::new(0.03, 0.005);
                for i in 0..9 {
                    let k = i as f32 / 8.0;
                    let r = 0.215 - (k - 0.35).abs() * 0.16;
                    c.ball(v(0.0, 0.70 + (k * PI).sin() * 0.10 - k * 0.12, -0.46 + k * 1.10), v(r, r, 0.095), if i % 2 == 0 { grub } else { grub.dim(0.8) });
                }
                c.fire(0.0215, s);
                // It has gone right through the middle of several.
                for (z, r, k) in [(-0.26f32, 0.22f32, 0.26f32), (0.10, 0.215, 0.24), (0.34, 0.17, 0.20)] {
                    let y = 0.77 - (z + 0.1).max(0.0) * 0.12;
                    let mut c = Clay::new(0.006, 0.003);
                    c.slab(v(0.0, y, z), v(k, k * 1.18, 0.045), 0.006, ex(0.12) * zed(z * 1.4), PAGE).slab(v(0.0, y, z - 0.052), v(k * 1.05, k * 1.23, 0.008), 0.004, ex(0.12) * zed(z * 1.4), COVER).slab(v(0.0, y, z + 0.052), v(k * 1.05, k * 1.23, 0.008), 0.004, ex(0.12) * zed(z * 1.4), COVER);
                    c.soft(0.008).ball(v(0.0, y, z), v(r * 0.8, r * 0.8, 0.2), VOID).cut();
                    c.fire(0.0190, s);
                }
            });
            for l in [LEFT, RIGHT, LEG_L, LEG_R] {
                p[l].shape = p[l].shape.moved(Transform::from_scale(v(1.25, 1.0, 1.25)));
            }
            p
        }
        Kind::Tumbler => {
            // Bent the wrong way, since the last night of the fair.
            let t = with(torso(GREASE.dim(0.8), -0.1, 0.10), |s| {
                for i in 0..9 {
                    let a = i as f32 / 9.0 * TAU;
                    let ink = if i % 2 == 0 { WINE } else { MOTLEY };
                    s.tube(&[(v(a.cos() * 0.125, 1.44, a.sin() * 0.10 - 0.07), 0.022), (v(a.cos() * 0.165, 1.25, a.sin() * 0.125 - 0.05), 0.030), (v(a.cos() * 0.115, 1.02, a.sin() * 0.090), 0.026), (v(a.cos() * 0.145, 0.86, a.sin() * 0.115), 0.012)], 5, ink);
                }
                s.skirt(v(0.0, 1.50, -0.09), 0.075, 0.075, v(0.0, -0.035, 0.0), 0.16, 0.5, LINEN.dim(0.9));
                s.skirt(v(0.0, 1.50, -0.09), 0.065, 0.065, v(0.0, -0.015, 0.0), 0.12, 0.5, LINEN.dim(0.7));
                s.skirt(v(0.0, 0.93, 0.0), 0.145, 0.120, v(0.0, -0.16, 0.0), 0.10, 0.9, WINE);
            });
            let head = with(painted(Open(0.075), WINE), |s| {
                // On upside down.
                stare(s, 0.108, -0.093, 0.029, 0.0055, 0xc8_b8_90);
            }).moved(Transform::from_xyz(0.0, 0.215, -0.02).with_rotation(zed(PI - 0.12)));
            let head = with(head, |s| {
                for x in [-1.0f32, 0.0, 1.0] {
                    s.tube(&[(v(x * 0.03, 0.215, 0.03), 0.050), (v(x * 0.12, 0.30, 0.05), 0.032), (v(x * 0.21, 0.24 + (1.0 - x.abs()) * 0.12, 0.04), 0.010)], 6, if x == 0.0 { MOTLEY } else { WINE });
                    s.join(&bell(0.045, BRONZE), Transform::from_xyz(x * 0.21, 0.24 + (1.0 - x.abs()) * 0.12, 0.04));
                }
            });
            let a = arm(GREASE.dim(0.8), Some(MOTLEY), 0.86, 0.12, false).moved(Transform::from_scale(v(1.0, 1.12, 1.12)));
            Man::new(t, head, a, leg(GREASE.dim(0.8), Some(WINE), 0.86)).lean(0.10).arm(Weapon::Hooks).parts()
        }
        Kind::TwinCalf => {
            // Two pence to see it. It saw everybody back.
            let hide = Stain(0x5a_44_36, 0.46);
            let one = |m: f32| with(Shape::default(), |s| {
                let mut c = Clay::new(0.03, 0.004);
                c.ball(v(0.0, 0.03, -0.03), v(0.085, 0.085, 0.10), hide).bone(v(0.0, 0.02, -0.08), v(0.0, -0.045, -0.26), 0.068, 0.048, hide).ball(v(0.0, -0.055, -0.27), v(0.056, 0.045, 0.040), FAT);
                c.soft(0.010);
                for x in [-1.0f32, 1.0] {
                    c.ball(v(x * 0.024, -0.045, -0.312), v(0.010, 0.013, 0.014), VOID).cut();
                    c.ball(v(x * 0.074, 0.045, -0.085), v(0.016, 0.022, 0.024), VOID).cut();
                }
                c.slab(v(0.0, -0.088, -0.22), v(0.040, 0.010, 0.10), 0.004, ex(0.30), GUM).cut();
                c.fire(0.0118, s);
                for i in 0..6 {
                    for x in [-1.0f32, 1.0] {
                        s.tube(&[(v(x * 0.034, -0.070 - i as f32 * 0.002, -0.27 + i as f32 * 0.026), 0.0075), (v(x * 0.032, -0.105, -0.27 + i as f32 * 0.026), 0.004)], 4, BONE);
                    }
                }
                for x in [-1.0f32, 1.0] {
                    s.ember(v(x * 0.078, 0.047, -0.092), 0.0095, 0xb0_a8_90);
                    s.rag(&[v(x * 0.075, 0.075, -0.02), v(x * 0.080, 0.050, 0.03)], v(x * 0.11, -0.025, 0.02), 0.3, hide.dim(0.8));
                    s.bow(v(x * 0.05, 0.095, -0.02), v(x * 0.10, 0.17, -0.02), v(x * 0.07, 0.24, -0.07), 0.018, 0.003, BONE.dim(0.6));
                }
                s.tube(&[(v(-0.05, -0.06, -0.30), 0.006), (v(0.0, -0.095, -0.325), 0.007), (v(0.05, -0.06, -0.30), 0.006)], 4, BRONZE);
                let _ = m;
            });
            let head = with(Shape::default(), |s| {
                for m in [-1.0f32, 1.0] {
                    s.join(&one(m), Transform::from_xyz(m * 0.115, 0.02 + m * 0.02, -0.02).with_rotation(Quat::from_rotation_y(-m * 0.38) * zed(m * -0.18)).with_scale(Vec3::splat(1.10)));
                    s.tube(&[(v(m * 0.03, -0.03, 0.08), 0.085), (v(m * 0.10, 0.0, 0.0), 0.070)], 8, hide);
                }
            });
            beast(Hide { skin: hide, bone: hide.dim(0.7), ribs: true, head }, |s| {
                let mut c = Clay::new(0.05, 0.006);
                c.egg(v(0.0, 0.74, 0.0), v(0.165, 0.175, 0.34), Quat::IDENTITY, hide);
                c.fire(0.0220, s);
                seam_along(s, v(0.0, 0.925, -0.40), v(0.0, 0.905, 0.36), 14);
                for x in [-1.0f32, 1.0] {
                    s.rag(&[v(x * 0.172, 0.90, -0.22), v(x * 0.182, 0.90, 0.0), v(x * 0.172, 0.88, 0.22)], v(x * 0.03, -0.38, 0.0), 0.6, WINE);
                    for i in 0..4 {
                        s.tube(&[(v(x * 0.20, 0.53, -0.16 + i as f32 * 0.11), 0.006), (v(x * 0.20, 0.45, -0.16 + i as f32 * 0.11), 0.014)], 4, BRONZE);
                    }
                }
            })
        }
        Kind::BalloonMan => {
            let suit = Stain(0x3c_2c_36, 0.44);
            let head = with(painted(Sewn, DRIED), |s| {
                top_hat(s, suit, WINE);
                stare(s, 0.110, -0.092, 0.029, 0.0045, 0xc8_b8_90);
            });
            let t = with(robes(suit, 0.6), |s| {
                for i in 0..5 {
                    s.tube(&[(v(0.0, 1.48 - i as f32 * 0.11, -0.135 - i as f32 * 0.006), 0.020), (v(0.0, 1.48 - i as f32 * 0.11, -0.150 - i as f32 * 0.006), 0.010)], 7, BRONZE);
                }
            });
            let mut r = Robed::new(t, head, wide_sleeve(suit, GREASE, 0.13));
            let from = v(0.0, -0.62, -0.17);
            for i in 0..7 {
                // Heads. They float; nobody has asked what is in them.
                let a = i as f32 * 0.9;
                let to = v(a.cos() * (0.14 + (i % 3) as f32 * 0.07) + 0.05, 0.42 + i as f32 * 0.09, a.sin() * 0.19 - 0.10);
                r.arms[1].tube(&[(from, 0.0035), (from.lerp(to, 0.5) + v(0.02, 0.0, 0.03), 0.0030), (to, 0.0030)], 3, ROPE);
                let skin = [GREASE, CORPSE, WINE.dim(1.3), GREY, MOTLEY, GREASE.dim(0.8), MEAT][i];
                r.arms[1].join(&face_of(skin, if i % 2 == 0 { Open(0.045) } else { Sewn }, 0.2, 0.0135), Transform::from_translation(to).with_rotation(Quat::from_rotation_y(a * 0.5 - 1.0) * zed((i as f32).sin() * 0.3)).with_scale(v(1.25, 1.12, 1.25)));
            }
            r.parts()
        }
        Kind::NightNurse => {
            let (cloth, apron) = (Stain(0x2a_30_3a, 0.40), Stain(0x7a_82_88, 0.36));
            let t = with(robes(cloth, 0.6), |s| {
                s.rag(&[v(-0.13, 1.58, -0.125), v(0.0, 1.58, -0.150), v(0.13, 1.58, -0.125)], v(0.0, -1.05, -0.12), 0.5, apron);
                s.rag(&[v(-0.05, 1.20, -0.185), v(0.06, 1.18, -0.188)], v(0.0, -0.62, -0.075), 0.7, DRIED);
                frost(s, 0.15, 1.35, 0.26, 0.21, 34);
                icicles(s, v(0.0, 0.30, 0.0), 0.32, 0.25, 19, 0.28);
                // On her back, wrapped in all the blankets there were.
                let small = child(FROZEN, LINEN.dim(0.8), Shape::default(), 0.4);
                s.join(&small[TRUNK].shape, Transform::from_xyz(0.0, 0.62, 0.17).with_rotation(ex(-0.1)));
                s.join(&with(face(FROZEN, Shut, 0.2), |s| hair(s, 0.10, 0.2, HAIR)), Transform::from_xyz(0.06, 1.55, 0.18).with_rotation(Quat::from_rotation_y(-0.4) * zed(-0.4)).with_scale(Vec3::splat(0.92)));
                for i in 0..4 {
                    let y = 0.98 + i as f32 * 0.14;
                    let ring: Vec<_> = (0..=14).map(|k| { let a = k as f32 / 14.0 * TAU; (v(a.cos() * 0.195, y + a.cos() * 0.04, 0.06 + a.sin() * 0.235), 0.017) }).collect();
                    s.tube(&ring, 5, apron.dim(0.8));
                }
            });
            let head = with(face(RIME.dim(0.9), Open(0.040), 1.0), |s| {
                hair(s, 0.14, 0.3, Stain(0x52_58_5e, 0.4));
                s.rag(&[v(0.10, 0.13, -0.05), v(0.085, 0.225, -0.02), v(0.0, 0.265, 0.0), v(-0.085, 0.225, -0.02), v(-0.10, 0.13, -0.05)], v(0.0, -0.42, 0.15), 0.4, apron.dim(0.8));
                for i in 0..9 {
                    let a = PI * (0.1 + i as f32 / 8.0 * 0.8);
                    s.tube(&[(v(a.cos() * 0.09, 0.19 + a.sin() * 0.05, -0.02), 0.013), (v(a.cos() * 0.17, 0.22 + a.sin() * 0.18, 0.01), 0.001)], 4, RIME);
                }
                stare(s, 0.108, -0.092, 0.029, 0.0075, COLD);
                for x in [-1.0f32, 1.0] {
                    s.tube(&[(v(x * 0.030, 0.095, -0.094), 0.006), (v(x * 0.034, 0.02, -0.086), 0.006), (v(x * 0.033, -0.08, -0.070), 0.001)], 4, RIME);
                }
            });
            let mut r = Robed::new(t, head, wide_sleeve(cloth, FROZEN, 0.17));
            // The lamp she went round with. It gives a blue light now, and no warmth.
            let hang = v(0.0, -0.68, -0.18);
            r.arms[0].chain(hang, hang - Vec3::Y * 0.14, 0.0, IRON);
            let mut c = Clay::new(0.006, 0.002);
            c.lathe(hang - Vec3::Y * 0.37, &[(0.0, 0.070), (0.03, 0.074), (0.04, 0.050)], 1.0, IRON).lathe(hang - Vec3::Y * 0.20, &[(0.0, 0.072), (0.03, 0.040), (0.05, 0.010)], 1.0, IRON);
            c.fire(0.0115, &mut r.arms[0]);
            for i in 0..5 {
                let a = i as f32 / 5.0 * TAU;
                r.arms[0].tube(&[(hang + v(a.cos() * 0.062, -0.35, a.sin() * 0.062), 0.006), (hang + v(a.cos() * 0.062, -0.18, a.sin() * 0.062), 0.006)], 4, IRON);
            }
            r.arms[0].ember(hang - Vec3::Y * 0.27, 0.042, 0x9c_c8_e0);
            let mut spike = Shape::default();
            spike.tube(&[(v(0.0, 0.0, 0.16), 0.016), (v(0.01, 0.0, -0.20), 0.036), (v(-0.01, 0.02, -0.62), 0.028), (v(0.0, 0.0, -1.12), 0.001)], 6, RIME);
            regalia::hold(&mut r.arms[1], spike, -0.2, FROZEN, false);
            r.parts()
        }
        Kind::SwallowedWord => {
            // A mouth that something is stuck in.
            let mut t = Shape::default();
            let mut c = Clay::new(0.10, 0.012);
            c.ball(v(0.0, 0.66, 0.16), v(0.52, 0.48, 0.50), MEAT).ball(v(0.0, 1.02, 0.02), v(0.44, 0.36, 0.40), MEAT).ball(v(0.34, 0.50, 0.30), v(0.26, 0.24, 0.28), GORE.dim(1.3)).ball(v(-0.36, 0.56, 0.28), v(0.25, 0.26, 0.28), MEAT.dim(0.8));
            c.soft(0.05).egg(v(0.0, 0.90, -0.36), v(0.30, 0.42, 0.34), Quat::IDENTITY, GUM).cut();
            c.fire(0.0290, &mut t);
            for row in 0..2 {
                let (r, z, long) = [(1.0f32, -0.34f32, 0.15f32), (0.74, -0.18, 0.11)][row];
                for i in 0..19 {
                    let a = (i as f32 + row as f32 * 0.5) / 19.0 * TAU;
                    let p = v(a.cos() * 0.295 * r, 0.90 + a.sin() * 0.405 * r, z + a.sin().abs() * 0.03);
                    tooth(&mut t, p, v(-a.cos() * long * 0.8, -a.sin() * long, -0.05), 0.028 - row as f32 * 0.006);
                }
            }
            // The word. It is about six, and it has nearly got an arm free.
            t.join(&with(face(Stain(0x82_76_68, 0.34), Open(0.085), 0.5), |s| hair(s, 0.16, 0.5, HAIR)), Transform::from_xyz(0.0, 0.84, -0.22).with_rotation(ex(0.10)).with_scale(Vec3::splat(1.75)));
            for (x, y, tilt) in [(-0.20f32, 0.72f32, 0.9f32), (0.19, 0.66, -0.7)] {
                t.join(&arm(Stain(0x7a_6e_60, 0.36), None, 0.9, 0.085, false), Transform::from_xyz(x, y, -0.24).with_rotation(zed(tilt) * ex(1.5)).with_scale(Vec3::splat(0.92)));
            }
            for i in 0..11 {
                let a = i as f32 * 0.571;
                t.tube(&[(v(a.cos() * 0.30, 1.22 + (i % 3) as f32 * 0.04, 0.06 + a.sin() * 0.26), 0.050), (v(a.cos() * 0.40, 1.44 + (i % 2) as f32 * 0.13, 0.08 + a.sin() * 0.36), 0.030), (v(a.cos() * 0.30, 1.62 + (i % 4) as f32 * 0.07, 0.06 + a.sin() * 0.30), 0.003)], 6, GORE.dim(1.2));
            }
            for (x, y, z) in [(-0.36f32, 1.16f32, -0.18f32), (0.37, 1.10, -0.20), (0.27, 1.32, -0.12), (-0.20, 1.35, -0.18), (-0.46, 0.80, -0.14), (0.47, 0.76, -0.10)] {
                t.eye(v(x, y, z), 0.045, EYE_WHITE, VOID, 0xc8_a0_60);
            }
            crab(MEAT.dim(0.85), t, Some(GORE.dim(1.5)))
        }
        Kind::KeeperOfNames => {
            let gown = Stain(0x2a_20_16, 0.44);
            let t = with(robes(gown, 0.5), |s| {
                // Drawers all the way down. Every one of them is somebody.
                let mut c = Clay::new(0.005, 0.0025);
                for row in 0..6 {
                    for k in -1..=1 {
                        let y = 0.34 + row as f32 * 0.155;
                        let r = 0.285 - row as f32 * 0.022;
                        let a = -FRAC_PI_2 + k as f32 * 0.62;
                        let out = if (row * 3 + k + 1) % 5 == 2 { 0.09 } else { 0.0 };
                        let at = v(a.cos() * (r + out), y, a.sin() * (r * 0.80 + out));
                        c.slab(at, v(0.072, 0.060, 0.050 + out * 0.4), 0.005, outward(a), HAFT.dim(0.9 + (k as f32) * 0.12));
                    }
                }
                c.fire(0.0165, s);
                for row in 0..6 {
                    for k in -1..=1 {
                        let y = 0.34 + row as f32 * 0.155;
                        let r = 0.285 - row as f32 * 0.022 + 0.056;
                        let a = -FRAC_PI_2 + k as f32 * 0.62;
                        let open = (row * 3 + k + 1) % 5 == 2;
                        let r = r + if open { 0.125 } else { 0.0 };
                        let p = v(a.cos() * r, y, a.sin() * (r * 0.80 + 0.012));
                        s.tube(&[(p, 0.010), (p + v(a.cos(), 0.0, a.sin()) * 0.015, 0.012)], 6, BRONZE);
                        if open {
                            for j in 0..4 {
                                let q = p + v((j as f32 - 1.5) * 0.026, 0.05, 0.05);
                                s.rag(&[q, q + v(0.022, 0.0, 0.004)], v(0.0, 0.075, 0.01), 0.2, PAGE);
                            }
                        }
                    }
                }
                s.skirt(v(0.0, 1.64, -0.02), 0.09, 0.09, v(0.0, -0.05, 0.0), 0.11, 0.3, PAGE);
            });
            let head = with(face(Stain(0x86_7a_64, 0.38), Sewn, 1.0), |s| {
                hair(s, 0.02, 0.0, Stain(0x46_40_3a, 0.4));
                let mut c = Clay::new(0.010, 0.002);
                c.ball(v(0.0, 0.275, 0.05), v(0.075, 0.070, 0.075), Stain(0x46_40_3a, 0.4));
                c.fire(0.0120, s);
                for i in 0..7 {
                    let a = i as f32 * 0.9;
                    s.tube(&[(v(a.cos() * 0.02, 0.28, 0.05 + a.sin() * 0.02), 0.005), (v(a.cos() * 0.20, 0.30 + a.sin() * 0.13, 0.05 + a.sin() * 0.05), 0.0045), (v(a.cos() * 0.22, 0.30 + a.sin() * 0.14, 0.05), 0.001)], 4, if i % 2 == 0 { BRONZE } else { PAGE });
                }
                // Her eyes have been pasted over, with a word on each.
                s.rag(&[v(-0.068, 0.128, -0.082), v(-0.006, 0.128, -0.106)], v(0.0, -0.036, 0.004), 0.1, PAGE.dim(1.1));
                s.rag(&[v(0.006, 0.128, -0.106), v(0.068, 0.128, -0.082)], v(0.0, -0.036, 0.004), 0.1, PAGE.dim(1.1));
                for x in [-1.0f32, 1.0] {
                    s.tube(&[(v(x * 0.018, 0.112, -0.106), 0.0022), (v(x * 0.052, 0.110, -0.094), 0.0022)], 3, INK);
                }
            });
            let mut r = Robed::new(t, head, wide_sleeve(gown, Stain(0x7c_70_5c, 0.4), 0.19));
            r.arms[0].join(&book(true, 1.5), Transform::from_translation(WRIST + v(0.05, -0.05, -0.12)).with_rotation(ex(0.6)));
            let mut shears = Shape::default();
            for m in [-1.0f32, 1.0] {
                shears.tube(&[(v(m * 0.05, 0.0, 0.14), 0.013), (v(m * 0.012, 0.0, -0.06), 0.015), (v(-m * 0.045, m * 0.006, -0.40), 0.020), (v(-m * 0.075, m * 0.006, -0.74), 0.001)], 5, STEEL);
                let ring: Vec<_> = (0..=10).map(|k| { let a = k as f32 / 10.0 * TAU; (v(m * 0.055 + a.cos() * 0.045, 0.0, 0.19 + a.sin() * 0.055), 0.011) }).collect();
                shears.tube(&ring, 5, IRON);
            }
            regalia::hold(&mut r.arms[1], shears, -0.2, LEATHER, false);
            for x in [-1.0f32, 1.0] {
                let mut more = wide_sleeve(gown.dim(0.85), Stain(0x70_64_52, 0.4), 0.21);
                if x > 0.0 {
                    more.tube(&[(WRIST + v(0.0, -0.05, -0.02), 0.006), (WRIST + v(0.0, -0.16, -0.26), 0.012), (WRIST + v(0.03, -0.26, -0.52), 0.002)], 5, LINEN);
                }
                r.trunk.join(&more, Transform::from_xyz(x * 0.19, 1.50, 0.05).with_rotation(Quat::from_rotation_y(x * -0.35) * zed(x * 1.05) * ex(1.1)));
            }
            r.parts()
        }
        Kind::Ringmaster => {
            let red = Stain(0x64_1a_1c, 0.40);
            let t = with(coat(red, 0.70, 0.5, 0.05), |s| {
                for i in 0..5 {
                    let y = 1.36 - i as f32 * 0.085;
                    s.tube(&[(v(-0.10, y + 0.02, -0.155), 0.009), (v(0.0, y, -0.180), 0.010), (v(0.10, y + 0.02, -0.155), 0.009)], 5, BRONZE);
                    for x in [-1.0f32, 1.0] {
                        s.tube(&[(v(x * 0.10, y + 0.02, -0.155), 0.017), (v(x * 0.10, y + 0.02, -0.172), 0.010)], 7, BRONZE);
                    }
                }
                for x in [-1.0f32, 1.0] {
                    let mut c = Clay::new(0.015, 0.003);
                    c.egg(v(x * 0.215, 1.435, -0.04), v(0.085, 0.028, 0.075), zed(x * -0.25), BRONZE);
                    c.fire(0.0130, s);
                    for i in 0..8 {
                        let a = i as f32 / 8.0 * TAU;
                        let p = v(x * 0.215 + a.cos() * 0.075, 1.425, -0.04 + a.sin() * 0.068);
                        s.tube(&[(p, 0.006), (p - Vec3::Y * 0.085, 0.004)], 4, BRONZE);
                    }
                }
                // A row of ticket stubs round the hem. One is not torn.
                for i in 0..15 {
                    let a = i as f32 / 15.0 * TAU;
                    let p = v(a.cos() * 0.185, 0.92, a.sin() * 0.150);
                    s.rag(&[p, p + v(-a.sin() * 0.03, 0.0, a.cos() * 0.03)], v(a.cos() * 0.02, -0.085, a.sin() * 0.02), if i == 11 { 0.0 } else { 0.8 }, PAGE);
                }
            });
            let head = with(painted(Open(0.095), WINE), |s| {
                top_hat(s, BLACK, WINE);
                s.join(&with(Shape::default(), |s| top_hat(s, BLACK, DRIED)), Transform::from_xyz(0.015, 0.215, 0.0).with_rotation(zed(-0.10)).with_scale(Vec3::splat(0.86)));
                for x in [-1.0f32, 1.0] {
                    s.bow(v(x * 0.008, 0.052, -0.100), v(x * 0.075, 0.030, -0.125), v(x * 0.115, 0.105, -0.085), 0.008, 0.001, HAIR);
                }
                stare(s, 0.108, -0.094, 0.029, 0.0075, HOT);
            });
            let mut m = Man::new(t, head, arm(GREASE, Some(red), 1.0, 0.10, true), leg(BLACK, Some(BLACK), 1.0)).lean(0.05).wide(0.22);
            let mut whip = Shape::default();
            whip.tube(&[(v(0.0, 0.0, 0.16), 0.017), (v(0.0, 0.0, -0.30), 0.013)], 6, LEATHER);
            // Teeth plaited in, all the way along.
            let mut path = Vec::new();
            for i in 0..=22 {
                let k = i as f32 / 22.0;
                path.push((v((k * 7.5).sin() * 0.16 * k, (k * 5.0).cos() * 0.10 * k - k * k * 0.95, -0.30 - k * 1.05), 0.013 * (1.0 - k) + 0.003));
            }
            whip.tube(&path, 5, LEATHER);
            for (p, _) in path.iter().skip(4).step_by(2) {
                tooth(&mut whip, *p, v(0.022, 0.026, 0.0), 0.007);
            }
            regalia::hold(&mut m.arms[1], whip, 0.15, BLACK, false);
            m.arms[0].tube(&[(WRIST + v(0.0, -0.06, 0.24), 0.012), (WRIST + v(0.0, -0.08, -0.50), 0.012)], 6, BLACK);
            m.arms[0].ember(WRIST + v(0.0, -0.08, -0.52), 0.030, 0xc8_b8_90);
            m.parts()
        }
        Kind::TenthBell => {
            // Nine were hung. The founder made ten, and did not say what was wrong with it.
            let mut t = Shape::default();
            t.join(&bell(1.36, VERDIGRIS), Transform::from_xyz(0.0, 1.66, 0.0).with_scale(v(0.92, 1.0, 0.92)));
            for (a, y) in [(0.6f32, 0.46f32), (2.5, 0.50), (4.1, 0.44), (5.5, 0.47)] {
                t.join(&arm(GREY, None, 1.0, 0.10, false), Transform::from_xyz(a.cos() * 0.52, y, a.sin() * 0.50).with_rotation(outward(a) * ex(-0.5)).with_scale(Vec3::splat(0.95)));
            }
            t.tube(&[(v(-0.16, 1.62, 0.0), 0.050), (v(-0.12, 1.80, 0.0), 0.046), (v(0.12, 1.80, 0.0), 0.046), (v(0.16, 1.62, 0.0), 0.050)], 8, IRON);
            for x in [-1.0f32, 1.0] {
                t.chain(v(x * 0.14, 1.74, 0.02), v(x * 0.52, 0.72, 0.30), 0.10, RUST);
                t.chain(v(x * 0.52, 0.72, 0.30), v(x * 0.62, 0.02, 0.62), 0.05, RUST);
            }
            // Somebody was standing in the mould.
            t.join(&face(VERDIGRIS.dim(1.25), Open(0.095), 0.9), Transform::from_xyz(0.0, 0.92, -0.335).with_rotation(ex(-0.22)).with_scale(Vec3::splat(1.85)));
            for (x, r) in [(-0.27f32, 0.35f32), (0.27, -0.35)] {
                let mut palm = Shape::default();
                hand(&mut palm, Vec3::ZERO, 0.13, VERDIGRIS.dim(1.2), false, VERDIGRIS.dim(0.8));
                t.join(&palm, Transform::from_xyz(x, 0.98, -0.36).with_rotation(zed(PI + r) * ex(-0.2)).with_scale(Vec3::splat(1.7)));
            }
            t.ember(v(-0.054, 1.118, -0.475), 0.016, HOT).ember(v(0.054, 1.118, -0.475), 0.016, HOT).ember(v(0.0, 0.36, 0.0), 0.10, DULL);
            crab(GREY, t, Some(VERDIGRIS))
        }
        Kind::Collector => {
            // It has one of each. It does not have one of you.
            let cloth = Stain(0x20_1c_22, 0.42);
            let t = with(coat(cloth, 0.75, 0.9, 0.12), |s| {
                let ring: Vec<_> = (0..=14).map(|k| { let a = k as f32 / 14.0 * TAU; (v(a.cos() * 0.170, 0.99, a.sin() * 0.138 - 0.01), 0.018) }).collect();
                s.tube(&ring, 5, LEATHER);
                let heads: [Shape; 6] = [skull_at(BONE, Shut, 0.013), face_of(CORPSE, Sewn, 0.8, 0.0125), helm(RUST, false), face_of(GREASE, Open(0.05), 0.5, 0.0125), sack(SHROUD), skull_at(OLD, Open(0.04), 0.013)];
                for (i, h) in heads.iter().enumerate() {
                    let a = 0.25 + i as f32 / 6.0 * TAU;
                    s.join(h, Transform::from_xyz(a.cos() * 0.235, 0.76 - (i % 2) as f32 * 0.07, a.sin() * 0.205).with_rotation(outward(a) * zed((i as f32 * 1.7).sin() * 0.4)).with_scale(Vec3::splat(0.80)));
                    s.tube(&[(v(a.cos() * 0.175, 0.98, a.sin() * 0.14), 0.006), (v(a.cos() * 0.225, 0.92, a.sin() * 0.195), 0.006)], 4, HAIR);
                }
                for x in [-1.0f32, 1.0] {
                    s.join(&steel::weapon(if x < 0.0 { Weapon::Sword } else { Weapon::Halberd }).carried(), Transform::from_xyz(x * 0.10, 1.05, 0.16).with_rotation(zed(x * -0.55) * ex(FRAC_PI_2)).with_scale(Vec3::splat(0.9)));
                }
                s.rag(&[v(0.22, 1.46, 0.0), v(0.10, 1.50, 0.12), v(-0.10, 1.50, 0.12), v(-0.22, 1.46, 0.0)], v(0.0, -1.15, 0.12), 0.9, WINE.dim(0.7));
            });
            let head = with(helm(IRON, true), |s| {
                stare(s, 0.125, -0.085, 0.030, 0.0075, DULL);
                // It is on a stick.
                s.tube(&[(v(0.0, -0.16, 0.02), 0.022), (v(0.0, 0.05, 0.0), 0.020)], 6, HAFT);
            });
            let mut m = Man::new(t, head, arm(BLACK, Some(cloth), 1.05, 0.12, true), leg(BLACK, Some(cloth), 1.05)).lean(0.12).wide(0.225);
            regalia::hold(&mut m.arms[1], steel::weapon(Weapon::Greatblade), -0.35, IRON, false);
            m.arms[0].join(&skull(BONE, Open(0.03)), Transform::from_translation(WRIST + v(0.0, -0.32, -0.04)).with_scale(Vec3::splat(0.85)));
            m.arms[0].tube(&[(WRIST + v(0.0, -0.06, -0.03), 0.008), (WRIST + v(0.0, -0.14, -0.03), 0.010)], 4, HAIR);
            m.parts()
        }
        _ => unreachable!("{kind:?} is sculpted elsewhere"),
    }
}

/// What stands about in the places aside, two of each.
pub(super) fn dressing(n: usize) -> Shape {
    with(Shape::default(), |s| match n {
        // Somebody made somebody. The coal has been put back since, a little closer together.
        0 => {
            let snow = Stain(0x86_94_a2, 0.14);
            let mut c = Clay::new(0.06, 0.008);
            c.ball(v(0.0, 0.32, 0.0), v(0.40, 0.36, 0.38), snow).ball(v(0.02, 0.82, 0.0), v(0.28, 0.26, 0.27), snow).ball(v(0.0, 1.22, -0.02), v(0.19, 0.19, 0.19), snow);
            c.soft(0.02).egg(v(0.0, 1.14, -0.20), v(0.095, 0.045, 0.07), Quat::IDENTITY, GUM).cut();
            c.fire(0.0240, s);
            for i in 0..9 {
                let x = (i as f32 - 4.0) * 0.019;
                s.tube(&[(v(x, 1.175 - x.abs() * 0.15, -0.185), 0.009), (v(x, 1.130, -0.200), 0.003)], 4, BONE);
            }
            for x in [-1.0f32, 1.0] {
                s.tube(&[(v(x * 0.058, 1.265, -0.175), 0.024), (v(x * 0.058, 1.265, -0.205), 0.016)], 6, VOID);
                s.join(&arm(FROZEN, Some(ASH), 0.9, 0.09, false), Transform::from_xyz(x * 0.20, 0.92, 0.0).with_rotation(zed(x * 1.9) * ex(0.3)).with_scale(Vec3::splat(0.95)));
            }
            s.rag(&[v(-0.15, 1.05, -0.15), v(0.0, 1.03, -0.20), v(0.15, 1.05, -0.15)], v(0.0, -0.14, -0.02), 0.5, WINE);
            s.rag(&[v(0.08, 1.02, -0.20), v(0.14, 1.04, -0.17)], v(0.0, -0.42, -0.06), 0.6, WINE);
            s.join(&with(Shape::default(), |s| top_hat(s, BLACK, WINE)), Transform::from_xyz(0.02, 1.08, 0.0).with_rotation(zed(-0.12)).with_scale(Vec3::splat(1.35)));
        }
        // They sat down with their backs together, to keep warm.
        1 => {
            for (a, x) in [(0.0f32, -0.16f32), (PI, 0.16), (1.5, 0.0)] {
                let turn = Quat::from_rotation_y(a);
                let at = turn * v(0.0, 0.0, -0.12) + v(x, 0.0, 0.0);
                let mut one = coat(ASH, 0.4, 0.7, 0.10);
                frost(&mut one, 0.85, 1.5, 0.17, 0.14, 22);
                s.join(&one, Transform::from_translation(at - Vec3::Y * 0.78).with_rotation(turn));
                s.join(&with(face(FROZEN, Shut, 0.6), |s| icicles(s, v(0.0, 0.14, -0.03), 0.07, 0.07, 9, 0.07)), Transform::from_translation(at + turn * v(0.0, 0.71, -0.13)).with_rotation(turn * ex(-0.65)));
                for x in [-1.0f32, 1.0] {
                    s.join(&leg(FROZEN, Some(ASH), 1.0), Transform::from_translation(at + turn * v(x * 0.10, 0.12, -0.06)).with_rotation(turn * Quat::from_rotation_y(x * -0.2) * ex(1.35)));
                }
            }
        }
        // A bed of teeth, coming through.
        2 => {
            let mut c = Clay::new(0.06, 0.012);
            c.ball(v(0.0, 0.0, 0.0), v(0.55, 0.16, 0.45), MEAT);
            c.fire(0.0260, s);
            for i in 0..23 {
                let a = i as f32 * 2.399;
                let r = 0.08 + (i as f32 / 23.0).sqrt() * 0.40;
                tooth(s, v(a.cos() * r, 0.13 - r * 0.18, a.sin() * r * 0.8), v(a.cos() * 0.05, 0.13 + (i % 4) as f32 * 0.055, a.sin() * 0.05), 0.030 + (i % 3) as f32 * 0.008);
            }
        }
        // It still wants something to hold.
        3 => {
            let mut c = Clay::new(0.05, 0.010);
            c.ball(v(0.0, 0.02, 0.1), v(0.40, 0.18, 0.30), MEAT).ball(v(0.15, 0.10, 0.15), v(0.20, 0.18, 0.18), GORE.dim(1.3));
            c.fire(0.0240, s);
            for i in 0..5 {
                let a = i as f32 * 1.26 + 0.4;
                s.join(&arm(FAT.dim(0.8 + (i % 2) as f32 * 0.15), None, 1.0, 0.10, false), Transform::from_xyz(a.cos() * 0.20, 0.06, a.sin() * 0.14).with_rotation(outward(a) * ex(PI - 0.35)).with_scale(Vec3::splat(0.9 + (i % 3) as f32 * 0.15)));
            }
            s.eye(v(0.0, 0.235, -0.09), 0.055, EYE_WHITE, VOID, 0xc8_a0_60);
        }
        // Returned, and not put back.
        4 => for i in 0..15 {
            let a = i as f32 * 2.399;
            let pile = i % 3;
            let at = v([-0.26, 0.10, 0.36][pile as usize] + a.cos() * 0.025, (i / 3) as f32 * 0.058 + 0.03, 0.05 + a.sin() * 0.03 + pile as f32 * 0.05);
            let mut c = Clay::new(0.004, 0.0025);
            let (turn, k) = (Quat::from_rotation_y(a.sin() * 0.5), 0.9 + (i % 4) as f32 * 0.08);
            c.slab(at, v(0.125, 0.020, 0.165) * k, 0.004, turn, PAGE).slab(at + v(0.0, 0.024, 0.0), v(0.132, 0.005, 0.172) * k, 0.003, turn, [COVER, WINE, ASH, MOTLEY.dim(0.7)][i as usize % 4]).slab(at - v(0.0, 0.024, 0.0), v(0.132, 0.005, 0.172) * k, 0.003, turn, [COVER, WINE, ASH, MOTLEY.dim(0.7)][i as usize % 4]);
            c.fire(0.0190, s);
            if i == 14 {
                candle(s, at + v(0.0, 0.03, 0.0), 0.12, true);
            }
        },
        // Whoever was looking something up.
        5 => {
            let mut c = Clay::new(0.006, 0.003);
            c.slab(v(0.0, 0.72, 0.0), v(0.52, 0.025, 0.32), 0.01, Quat::IDENTITY, HAFT);
            for (x, z) in [(-0.46f32, 0.26f32), (0.46, 0.26), (-0.46, -0.26), (0.46, -0.26)] {
                c.slab(v(x, 0.35, z), v(0.028, 0.35, 0.028), 0.006, Quat::IDENTITY, HAFT.dim(0.8));
            }
            c.fire(0.0220, s);
            s.join(&book(true, 1.3), Transform::from_xyz(-0.10, 0.75, -0.05).with_rotation(Quat::from_rotation_y(0.2)));
            s.join(&skull(OLD, Shut), Transform::from_xyz(-0.02, 0.80, 0.02).with_rotation(zed(1.2) * ex(-0.5)));
            s.join(&bone_arm(OLD, 0.06), Transform::from_xyz(-0.30, 0.79, 0.30).with_rotation(ex(1.45) * zed(0.2)));
            candle(s, v(0.34, 0.74, 0.08), 0.15, true);
            candle(s, v(0.42, 0.74, 0.02), 0.07, false);
        }
        // Off the roundabout. It was a child's favourite.
        6 => {
            let paint = GREASE.dim(0.85);
            let mut c = Clay::new(0.07, 0.006);
            c.egg(v(0.0, 0.95, 0.05), v(0.17, 0.20, 0.42), Quat::IDENTITY, paint).bone(v(0.0, 1.02, -0.26), v(0.0, 1.42, -0.50), 0.135, 0.080, paint).bone(v(0.0, 1.45, -0.50), v(0.0, 1.24, -0.76), 0.085, 0.055, paint);
            c.soft(0.012);
            for x in [-1.0f32, 1.0] {
                c.ball(v(x * 0.082, 1.42, -0.56), v(0.03, 0.028, 0.032), VOID).cut();
            }
            c.slab(v(0.0, 1.235, -0.72), v(0.05, 0.012, 0.11), 0.004, ex(0.65), GUM).cut();
            c.fire(0.0230, s);
            for (x, z, knee, foot) in [(-0.10f32, -0.24f32, v(-0.02, -0.26, -0.24), v(0.0, -0.50, -0.08)), (0.10, -0.24, v(0.02, -0.18, -0.30), v(0.0, -0.40, -0.40)), (-0.10, 0.36, v(0.0, -0.30, 0.10), v(0.0, -0.62, 0.26)), (0.10, 0.36, v(0.0, -0.32, 0.04), v(0.0, -0.66, 0.16))] {
                let hip = v(x, 0.86, z);
                s.tube(&[(hip, 0.080), (hip + knee, 0.042), (hip + foot, 0.030), (hip + foot - v(0.0, 0.05, 0.02), 0.045)], 7, paint.dim(0.9));
            }
            for i in 0..8 {
                let x = (i as f32 - 3.5) * 0.013;
                s.tube(&[(v(x, 1.225, -0.785), 0.007), (v(x, 1.185, -0.795), 0.005)], 4, BONE);
                let k = i as f32 / 7.0;
                let p = v(0.0, 1.10 + k * 0.42, -0.14 - k * 0.30);
                s.tube(&[(p, 0.034), (p + v(0.05, -0.06, 0.12), 0.024), (p + v(0.03, -0.20, 0.16), 0.002)], 5, HAIR);
            }
            for x in [-1.0f32, 1.0] {
                s.ember(v(x * 0.088, 1.42, -0.575), 0.012, DULL);
                s.rag(&[v(x * 0.17, 1.08, -0.12), v(x * 0.19, 1.08, 0.06), v(x * 0.17, 1.08, 0.22)], v(0.0, -0.26, 0.0), 0.5, WINE);
            }
            // The pole goes in at the top, and it was not made for it.
            s.tube(&[(v(0.0, 0.0, 0.04), 0.028), (v(0.0, 2.7, 0.04), 0.028)], 7, BRONZE);
            for i in 0..5 {
                s.tube(&[(v(0.0, 0.74, 0.04 + i as f32 * 0.02), 0.010), (v(0.02, 0.60 - i as f32 * 0.07, 0.05), 0.002)], 4, DRIED);
            }
        }
        // A rib, and it goes all the way over.
        8 => {
            let mut path = Vec::new();
            for i in 0..=14 {
                let t = i as f32 / 14.0;
                path.push((v((t * 7.0).sin() * 0.035, t.powf(0.85) * 4.55, 0.02 + t.powf(2.2) * 1.45), 0.125 * (1.0 - t * 0.55) + (t * 21.0).sin() * 0.008));
            }
            s.tube(&path, 9, BONE.dim(0.72));
            let mut c = Clay::new(0.06, 0.012);
            for (p, _) in path.iter().step_by(3) {
                c.ball(*p - Vec3::Z * 0.06, v(0.19, 0.20, 0.13), MEAT);
            }
            c.ball(v(0.0, 0.05, 0.05), v(0.30, 0.24, 0.24), MEAT);
            c.fire(0.0480, s);
            for i in 0..6 {
                let (p, _) = path[2 + i * 2];
                s.rag(&[p + v(-0.02, 0.0, 0.0), p + v(0.03, 0.05, 0.0)], v(((i * 5) % 3) as f32 * 0.12 - 0.12, -0.5 - (i % 2) as f32 * 0.3, -0.04), 0.7, GORE);
            }
        }
        // Something under the skin of it, and it has turned over.
        9 => {
            let mut c = Clay::new(0.10, 0.010);
            c.ball(v(0.0, 0.0, 0.05), v(0.46, 0.54, 0.24), MEAT).ball(v(0.10, 0.26, 0.17), v(0.17, 0.18, 0.13), FAT.dim(0.8)).ball(v(-0.14, -0.16, 0.18), v(0.15, 0.14, 0.12), MEAT.dim(1.15));
            c.soft(0.03).egg(v(-0.02, 0.02, 0.30), v(0.17, 0.035, 0.10), zed(0.5), GUM).cut();
            c.fire(0.0330, s);
            for i in 0..8 {
                let a = i as f32 * 0.785 + 0.2;
                let far = 0.85 + ((i * 5) % 3) as f32 * 0.2;
                s.tube(&[(v(a.cos() * 0.28, a.sin() * 0.34, 0.20), 0.034), (v((a + 0.15).cos() * far * 0.7, (a + 0.15).sin() * far * 0.7, 0.13), 0.026), (v((a - 0.1).cos() * far, (a - 0.1).sin() * far, 0.03), 0.010)], 6, GORE.dim(1.1));
            }
            s.join(&face_of(FAT.dim(0.8), Shut, 0.7, 0.014), Transform::from_xyz(0.14, 0.10, 0.27).with_rotation(Quat::from_rotation_y(PI) * zed(0.7)).with_scale(Vec3::splat(1.1)));
        }
        // A mouth that has nothing to do with anything.
        10 => {
            let mut c = Clay::new(0.07, 0.010);
            c.ball(v(0.0, 0.0, 0.02), v(0.52, 0.34, 0.20), MEAT).ball(v(0.0, 0.20, 0.13), v(0.36, 0.09, 0.09), GORE.dim(1.3)).ball(v(0.0, -0.20, 0.13), v(0.34, 0.09, 0.09), GORE.dim(1.3));
            c.soft(0.03).egg(v(0.0, 0.0, 0.22), v(0.34, 0.13, 0.20), Quat::IDENTITY, GUM).cut();
            c.fire(0.0310, s);
            for i in 0..13 {
                let x = (i as f32 - 6.0) / 6.0;
                let y = (1.0 - x * x * 0.85).sqrt() * 0.135;
                for up in [1.0f32, -1.0] {
                    tooth(s, v(x * 0.31, up * y, 0.16), v(0.0, -up * (0.085 + ((i * 3) % 4) as f32 * 0.018), 0.03), 0.024);
                }
            }
        }
        // It goes from the floor to the roof, and it is swallowing.
        11 => {
            let mut c = Clay::new(0.24, 0.014);
            for i in 0..11 {
                let y = i as f32 / 10.0;
                let wide = 0.40 + (y * 2.0 - 1.0).powi(2) * 0.62 + (y * 23.0).sin() * 0.05;
                c.ball(v((y * 9.0).sin() * 0.12, y * 4.4, (y * 7.0).cos() * 0.12), v(wide, 0.40, wide), if i % 3 == 1 { MEAT.dim(1.15) } else { MEAT });
            }
            c.ball(v(0.30, 1.75, 0.22), v(0.26, 0.34, 0.24), FAT.dim(0.75)).ball(v(-0.34, 2.7, 0.10), v(0.22, 0.28, 0.24), FAT.dim(0.7));
            c.fire(0.0620, s);
            for i in 0..5 {
                let a = i as f32 * 1.26;
                let path: Vec<_> = (0..=9).map(|k| {
                    let y = k as f32 / 9.0;
                    let wide = 0.44 + (y * 2.0 - 1.0).powi(2) * 0.62;
                    let turn = a + y * 1.4 + (y * 11.0 + a).sin() * 0.15;
                    (v(turn.cos() * wide + (y * 9.0).sin() * 0.12, y * 4.4, turn.sin() * wide + (y * 7.0).cos() * 0.12), 0.045 + 0.02 * (y * 15.0).sin())
                }).collect();
                s.tube(&path, 6, GORE.dim(1.15));
            }
        }
        // Knock one down and win one.
        _ => {
            let mut c = Clay::new(0.006, 0.003);
            c.slab(v(0.0, 0.42, 0.0), v(0.80, 0.40, 0.22), 0.012, Quat::IDENTITY, WINE.dim(0.8)).slab(v(0.0, 0.84, -0.02), v(0.86, 0.025, 0.27), 0.010, Quat::IDENTITY, HAFT);
            c.fire(0.0300, s);
            for i in 0..5 {
                let x = -0.60 + i as f32 * 0.30;
                let h = [skull(BONE, Shut), painted(Sewn, WINE), skull(OLD, Open(0.04)), face_of(CORPSE, Open(0.05), 0.8, 0.012), painted(Open(0.06), DRIED)][i as usize].clone();
                s.join(&h, Transform::from_xyz(x, 0.88, 0.02).with_rotation(Quat::from_rotation_y((i as f32 * 1.9).sin() * 0.35) * zed((i as f32 * 2.3).cos() * 0.15)));
            }
            for x in [-0.82f32, 0.82] {
                s.tube(&[(v(x, 0.0, 0.18), 0.030), (v(x, 2.10, 0.18), 0.026)], 6, HAFT);
            }
            s.rag(&[v(-0.86, 2.08, 0.18), v(-0.45, 2.05, 0.10), v(0.0, 2.10, 0.06), v(0.45, 2.05, 0.10), v(0.86, 2.08, 0.18)], v(0.0, -0.34, -0.20), 0.7, MOTLEY);
            for i in 0..9 {
                let x = -0.8 + i as f32 * 0.2;
                s.ember(v(x, 2.06 - (i % 2) as f32 * 0.03, 0.02), 0.022, 0xe0_a0_50);
            }
        }
    })
}

fn seam_along(s: &mut Shape, a: Vec3, b: Vec3, many: i32) {
    s.tube(&[(a, 0.007), (b, 0.007)], 4, DRIED);
    for i in 0..many {
        let p = a.lerp(b, (i as f32 + 0.5) / many as f32);
        s.tube(&[(p + v(-0.032, -0.006, 0.0), 0.0045), (p + v(0.0, 0.012, 0.0), 0.0045), (p + v(0.032, -0.006, 0.006), 0.0045)], 4, ROPE.dim(0.7));
    }
}

/// Cracks with nothing behind them.
fn cracks_dark(s: &mut Shape, at: Vec3, r: Vec3, many: i32) {
    for i in 0..many {
        let a = i as f32 * 2.399;
        let mut path = Vec::new();
        for k in 0..5 {
            let y = 0.55 - k as f32 * 0.17;
            let b = a + (i as f32 * 1.9 + k as f32 * 2.2).sin() * 0.12;
            let flat = (1.0 - y * y).max(0.0).sqrt();
            path.push((at + v(b.cos() * flat, y, b.sin() * flat) * r, 0.007 - k as f32 * 0.0012));
        }
        s.tube(&path, 4, VOID);
    }
}

