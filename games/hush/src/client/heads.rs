//! The heads of the living. A monster's face may be a lump with a hole in it; a person's
//! is looked at from an arm's length for as long as they care to talk.

use bevy::prelude::*;
use std::f32::consts::PI;
use oz_engine::sculpt::{Clay, Shape, Stain, v};
use oz_core::noise::value3;

#[derive(Clone, Copy, PartialEq)]
pub enum Cut {
    /// Parted, and falling so far.
    Loose(f32),
    /// Parted, drawn back and tied.
    Tied(f32),
    /// Cut close to the skull with a knife.
    Cropped,
    /// Whatever shows at the front of a hood.
    Under,
    Bald,
    /// Drawn up into a knot on the crown.
    Top(f32),
    /// Drawn back into one braid, or down into two.
    Braid(f32),
    Braids(f32),
    /// The sides shorn, and what is left standing.
    Crest(f32),
    /// All of it over to one side.
    Swept(f32),
    Curls(f32),
}

/// What makes one face not another. Everything is nought for most people, and runs from -1 to 1.
#[derive(Clone, Copy, Default)]
pub struct More {
    pub wide: f32,
    pub chin: f32,
    pub cheek: f32,
    pub nose_wide: f32,
    pub lips: f32,
    pub mouth: f32,
    pub ears: f32,
    pub eye_big: f32,
    pub apart: f32,
    pub open: f32,
    pub sunk: f32,
    pub brow: f32,
    pub thick: f32,
    pub scar: u8,
    pub paint: Option<(u8, u32)>,
    /// Which eye is covered: -1, 1, or neither.
    pub patch: f32,
    pub rings: [bool; 2],
    pub beard: Beard,
    /// If it is not the colour of the hair.
    pub beard_dye: Option<Stain>,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Beard {
    #[default]
    Grown,
    Stubble,
    Lip,
    Chin,
    Braided,
}

pub struct Look {
    pub skin: Stain,
    pub dye: Stain,
    pub iris: u32,
    /// Nought is young, one is as old as Hesk.
    pub age: f32,
    /// How wide the jaw is, 1 being most people's.
    pub jaw: f32,
    pub nose: f32,
    pub cut: Cut,
    /// How far a beard falls; nought is none.
    pub beard: f32,
    pub seed: f32,
    pub more: More,
}

const CROWN: Vec3 = v(0.0, 0.152, 0.018);
const SKULL: Vec3 = v(0.0735, 0.0850, 0.0925);

/// The colour of lips and lids on such skin.
fn raw(skin: Stain, k: f32) -> Stain {
    let part = |s: u32, k: f32| (((skin.0 >> s & 255) as f32 * k) as u32).min(255) << s;
    Stain(part(16, 0.92 * k) | part(8, 0.62 * k) | part(0, 0.62 * k), 0.15)
}

/// A place on the skull, so far down from the top towards a side; straight ahead is nought.
fn scalp(down: f32, round: f32, off: f32) -> Vec3 {
    CROWN + v(round.sin() * down.sin(), down.cos(), -round.cos() * down.sin()) * (SKULL + Vec3::splat(off))
}

pub fn head(l: &Look) -> Shape {
    let s = &mut Shape::default();
    flesh(s, l);
    // Flush over the cheeks and nose, cooler shadows beneath the eyes.
    s.paint(|p, _| {
        let cheek = ((p.abs() - v(0.041, 0.082, 0.076)) * v(37.0, 57.0, 38.0)).length();
        let warmth = (1.0 - cheek).max(0.0);
        (raw(l.skin, 1.32), if p.z < 0.0 { warmth * 0.48 } else { 0.0 })
    });
    // Folds follow the skin as the jaw and cheek controls change.
    if l.age > 0.43 {
        s.paint(|p, _| {
            let x = p.x.abs() * 1000.;
            let y = p.y * 1000.;
            let crease = falloff((x - 17. - (73. - y) * 0.44) / 1.8) * falloff((y - 58.) / 15.);
            let brow = falloff((y - 143. + 3. * (x * 0.1).cos()) / 1.25) * falloff(x / 37.);
            let bag = falloff((y - 95. - (x - 30.).powi(2) * 0.02) / 1.75) * falloff((x - 31.) / 17.);
            (l.skin.dim(0.48), if p.z < -0.045 { (crease + brow + bag) * l.age * 0.9 } else { 0. })
        });
    }
    marked(s, l);
    eyes(s, l);
    mouth(s, l);
    if l.cut != Cut::Bald {
        hair(s, l);
    }
    if l.beard > 0.0 && l.more.beard != Beard::Stubble {
        beard(s, l);
    }
    std::mem::take(s).moved(Transform::from_scale(v(1.0 + 0.075 * l.more.wide, 1.0, 1.0 + 0.02 * l.more.wide)))
}

// Heights and depths are in millimetres here. A common profile keeps the
// brows, eyelids and mouth attached when the player changes the proportions.
fn falloff(x: f32) -> f32 {
    (-x * x).exp()
}

fn profile(l: &Look, y: f32) -> Vec3 {
    // Half width, distance to the face, distance to the back of the head.
    let jaw = l.jaw;
    let chin = l.more.chin;
    let rings = [
        (0., v(3., 62., -57.)),
        (4., v(23. * jaw, 79. + 5. * chin, -28.)),
        (12., v(36. * jaw, 87. + 5. * chin, 3.)),
        (25., v(45. * jaw, 86. + 2. * chin, 21.)),
        (42., v(54. * jaw, 89., 34.)),
        (62., v(59. * jaw.sqrt(), 88., 59.)),
        (84., v(66., 86., 79.)),
        (104., v(69., 84., 96.)),
        (122., v(69., 86., 106.)),
        (147., v(72., 81., 110.)),
        (173., v(71., 75., 107.)),
        (193., v(65., 64., 98.)),
        (214., v(52., 45., 82.)),
        (230., v(29., 18., 54.)),
        (237., v(1., -17., 19.)),
    ];
    let i = rings.partition_point(|(h, _)| *h <= y).saturating_sub(1).min(rings.len() - 2);
    let (a, p) = rings[i];
    let (b, q) = rings[i + 1];
    let (lo, prev) = rings[i.saturating_sub(1)];
    let (hi, next) = rings[(i + 2).min(rings.len() - 1)];
    let t = (y - a) / (b - a);
    p.lerp(q, t * t * (3. - 2. * t)) + ((q - prev) * ((1. - t) / (b - lo)) - (next - p) * (t / (hi - a))) * (t * (1. - t) * (b - a))
}

fn lip_line(l: &Look, t: f32) -> f32 {
    46. + 1.0 * falloff((t.abs() - 0.35) / 0.24) + (2.2 * l.seed.cos() - 1.8 * l.age) * t * t + l.seed.sin() * t
}

fn face_depth(l: &Look, x: f32, y: f32, r: Vec3) -> f32 {
    let m = &l.more;
    let a = x.abs();
    let u = (a / r.x).min(1.);
    let plane = |cx: f32, cy: f32, w: f32, h: f32| falloff((a - cx) / w) * falloff((y - cy) / h);
    let eye = 31. + 3.6 * m.apart;
    let cheek = plane(40., 87. + m.cheek * 4., 21., 16.);
    let socket = plane(eye, 107., 19., 10.);
    let brow = plane(eye, 121. + 2. * l.seed.sin() * x.signum(), 25., 8.);
    let bridge = 1. + 0.23 * m.nose_wide;
    let nose = (10. + 5. * l.nose) * plane(0., 96., 9. * bridge, 24.)
        + (10. + 4.8 * l.nose) * plane(0., 79., 10. * bridge, 10.)
        + 7.2 * plane(11. * bridge, 77., 6.2 * bridge, 7.2)
        - 1.2 * plane(8. * bridge, 73., 3.3, 2.2);
    let t = x / (24. + l.more.mouth * 4. + (l.jaw - 1.) * 11.);
    let lip = (y - lip_line(l, t.clamp(-1., 1.))) / (1. + m.lips * 0.3 - l.age * 0.18);
    let mouth = (4.4 * falloff((lip - 3.) / 4.) + 5. * falloff((lip + 4.) / 4.5) - 1.7 * falloff(lip / 1.6)) * falloff(t * t)
        - 2.2 * plane(24., 46., 4., 4.)
        - 1.7 * plane(0., 60., 3., 7.)
        - 2. * plane(0., 33., 15., 4.);
    let fold = falloff((a - (17. + (73. - y) * 0.43)) / 3.8) * falloff((y - 59.) / 16.);
    let forms = nose + mouth + cheek * (4.3 + 3. * m.cheek) - socket * (8. + 3. * m.sunk) + brow * (4. + m.brow)
        - plane(49., 62., 13., 19.) * (1. + 4. * l.age)
        - fold * (0.3 + 2.4 * l.age)
        + plane(0., 16., 20., 9.) * (2. + m.chin);
    let round = (1. - u * u).max(0.).sqrt();
    r.y * round * (1. + 0.22 * u * u * falloff((y - 94.) / 70.)) + forms * (1. - u.powi(8))
}

fn point(l: &Look, x: f32, y: f32) -> Vec3 {
    v(x, y, -face_depth(l, x, y, profile(l, y))) * 0.001
}

fn flesh(s: &mut Shape, l: &Look) {
    let skin = l.skin;
    // More columns toward the nose, more rows from the chin to the brows.
    s.patch(100, 90, |u, t| {
        let y = if t < 0.75 { t * 192. } else { 144. + (t - 0.75) * 372. };
        let r = profile(l, y);
        let k = u * 2. - 1.;
        let a = k * (1.15 + (PI - 1.15) * k.abs().powi(5));
        let x = r.x * a.sin();
        let d = if a.cos() > 0. { face_depth(l, x, y, r) } else { r.z * a.cos() };
        let mut ink = skin;
        if d > 40. {
            let w = x / (24. + 4. * l.more.mouth + (l.jaw - 1.) * 11.);
            let lip = (y - lip_line(l, w)) / (1. + 0.3 * l.more.lips - l.age * 0.18);
            if w.abs() < 1. && lip.abs() < (1. - w * w).sqrt() * if lip > 0. { 5.5 } else { 7. } {
                ink = raw(skin, if lip > 0. { 0.97 } else { 1.16 });
            }

            if (x.abs() - 31.).abs() < 17. && (y - 107.).abs() < 8. {
                ink = skin.dim(0.79);
            }
        }
        (v(x, y, -d) * 0.001, ink)
    });
    // A second pass picks out the nostril opening along the underside of the wing.
    for side in [-1., 1.] {
        let path: Vec<_> = (0..=6)
            .map(|i| {
                let t = i as f32 / 6.;
                let x = side * (5. + t * 7.) * (1. + 0.23 * l.more.nose_wide);
                (point(l, x, 73.5 + 1.2 * (PI * t).sin()) - Vec3::Z * 0.00035, 0.00025 + 0.00065 * (PI * t).sin())
            })
            .collect();
        s.tube(&path, 5, l.skin.dim(0.31));
    }
    let mut c = Clay::new(0.009, 0.0004);
    c.bone(v(0., -0.055, 0.015), v(0., 0.077, 0.014), 0.045 * l.jaw.sqrt(), 0.041, skin);
    for side in [-1., 1.] {
        c.bone(v(side * 0.012, -0.045, -0.023), v(side * 0.05, 0.067, 0.006), 0.008, 0.011, skin);
        let ear = 1. + l.more.ears * 0.25;
        let at = v(side * 0.071, 0.103, 0.001);
        c.bone(v(side * 0.047, 0.094, 0.004), at, 0.014, 0.009, skin);
        c.ball(at, v(0.011, 0.028, 0.016) * ear, skin);
        c.soft(0.002).ball(at + v(side * 0.008, 0.003, -0.008), v(0.007, 0.017, 0.01) * ear, skin.dim(0.65)).cut();
    }
    c.fire(0.007, s);
}

fn eyes(s: &mut Shape, l: &Look) {
    let m = &l.more;
    let span = 14.0 + 1.8 * m.eye_big;
    for side in [-1.0f32, 1.] {
        let cx = side * (31. + 3.6 * m.apart);
        let slit = 5.25 + 1.4 * m.open - 0.7 * l.age;
        let contour = |t: f32, h: f32| {
            let x = cx + span * t;
            let y = 106. + 1.4 * t * side + h * slit * (1. - t * t);
            let p = point(l, x, y);
            p - Vec3::Z * (0.001 + 0.0048 * (1. - t * t) * (1. - 0.25 * h * h))
        };
        if m.patch != side {
            s.patch(24, 9, |u, w| {
                let t = 2. * u - 1.;
                let h = w * 1.78 - 0.83;
                let p = contour(t, h);
                let radius = ((p.x * 1000. - cx + 0.45 * side).powi(2) + (p.y * 1000. - 106.0).powi(2)).sqrt();
                let ink = if (p.x * 1000. - cx + 1.9).abs() < 0.82 && (p.y * 1000. - 107.).abs() < 0.62 {
                    Stain(0xcf_b9_9f, 0.)
                } else if radius < 3.4 {
                    Stain(0x09_07_06, 0.)
                } else if radius < 5.6 {
                    Stain(l.iris, 0.).dim(if h < 0. { 1.23 } else { 0.74 })
                } else if radius < 6.35 {
                    Stain(0x2b_20_19, 0.)
                } else {
                    Stain(0x76_6b_62, 0.1)
                };
                (p, ink.dim(1. - 0.22 * h - 0.42 * t * t))
            });
            for h in [-0.83, 0.95] {
                let above = h > 0.;
                s.patch(24, 5, |u, w| {
                    let t = u * 2. - 1.;
                    let f = if above { w } else { 1. - w };
                    let rim = contour(t, h);
                    let y = rim.y * 1000. + h * 8. * f;
                    let p = rim.lerp(point(l, rim.x * 1000., y) + Vec3::Z * 0.001, f);
                    (p - Vec3::Z * (0.002 * (PI * f).sin()), l.skin.dim(if above { 0.86 } else { 0.95 }))
                });
                let line: Vec<_> = (0..=20)
                    .map(|i| {
                        let t = i as f32 / 10. - 1.;
                        (contour(t, h), (1. - 0.84 * t * t) * if above { 0.00125 } else { 0.00045 })
                    })
                    .collect();
                s.tube(&line, 5, if above { l.dye.dim(0.45) } else { raw(l.skin, 1.0) });
            }
        }
        let brow = |t: f32| {
            let x = cx + side * t * 21.;
            let y = 121. + 3.6 * (1. - (t - 0.23).powi(2)) + 1.7 * side * l.seed.sin() + 1.5 * t;
            point(l, x, y)
        };
        for i in 0..27 {
            let t = i as f32 / 14. - 1.;
            let a = brow(t);
            let d = (1. - t * t * 0.74) * (1. + 0.42 * m.brow);
            s.tube(
                &[
                    (a + v(0., -0.002 * d, 0.0004), 0.00155 * d),
                    (a.lerp(brow(t + 0.24), 0.55) - Vec3::Z * 0.001, 0.00195 * d),
                    (brow(t + 0.24) + v(0., 0.002 * d, 0.), 0.0003),
                ],
                5,
                l.dye.dim(0.72),
            );
        }
    }
}

fn mouth(s: &mut Shape, l: &Look) {
    let lip: Vec<_> = (0..=30)
        .map(|i| {
            let t = i as f32 / 15. - 1.;
            let x = t * (24. + 4. * l.more.mouth + (l.jaw - 1.) * 11.);
            (point(l, x, lip_line(l, t)) - Vec3::Z * 0.00055, 0.0009 - 0.00055 * t * t)
        })
        .collect();
    s.tube(&lip, 5, raw(l.skin, 0.52));
}

/// What has been done to a face since: paint, scars, a patch, rings, and what a razor leaves.
fn marked(s: &mut Shape, l: &Look) {
    let m = &l.more;
    let beard = m.beard_dye.unwrap_or(l.dye).dim(0.55);
    let stubble = l.beard > 0.0;
    s.paint(|p, _| {
        let jaw = p.y < 0.062 - p.z.max(-0.09) * 0.10 && p.y > 0.0 && p.z < 0.012 && !(p.y > 0.036 && p.y < 0.054 && p.x.abs() < 0.024);
        if stubble && jaw {
            return (beard, 0.32 + value3(p * 240.0) * 0.24);
        }
        (l.skin, 0.0)
    });
    if let Some((kind, ink)) = m.paint {
        let ink = Stain(ink, 0.06);
        s.paint(|p, _| {
            let (x, y) = (p.x.abs(), p.y);
            let on = p.z < 0.0 && match kind {
                1 => (y - 0.108 + value3(p * 90.0) * 0.002).abs() < 0.0165,
                2 => (x - 0.031).abs() < 0.0065 && y > 0.030 && y < 0.104,
                3 => p.x > value3(p * 60.0) * 0.004 && y > 0.0,
                4 => x > 0.018 && y < 0.094 && y > 0.038 && ((y + x * 0.22) * 82.0).fract() < 0.52,
                5 => (y > 0.140 && y < 0.182 && x < 0.004 + (0.182 - y) * 0.52) || (y > 0.133 && y <= 0.140 && x < 0.029) || (y > 0.124 && y < 0.133 && x < 0.005),
                _ => y < 0.041 && y > -0.012 && (x * 105.0 + 0.5).fract() < 0.55 && x < 0.034,
            };
            (ink, if on { 0.90 } else { 0.0 })
        });
    }
    let cuts: &[&[(f32, f32)]] = match m.scar {
        1 => &[&[(0.026, 0.156), (0.031, 0.130), (0.034, 0.100), (0.040, 0.070), (0.038, 0.052)]],
        2 => &[&[(-0.060, 0.082), (-0.046, 0.070), (-0.030, 0.052), (-0.022, 0.044)]],
        3 => &[&[(0.008, 0.064), (0.010, 0.050), (0.007, 0.036), (0.010, 0.024)]],
        4 => &[&[(-0.044, 0.160), (-0.026, 0.146), (-0.008, 0.140), (0.010, 0.132)]],
        5 => &[&[(-0.034, -0.014), (-0.012, -0.022), (0.012, -0.022), (0.036, -0.012)]],
        6 => &[&[(0.052, 0.128), (0.036, 0.094), (0.014, 0.060)], &[(0.036, 0.136), (0.020, 0.102), (-0.002, 0.068)], &[(0.062, 0.104), (0.050, 0.076), (0.032, 0.046)]],
        _ => &[],
    };
    for cut in cuts {
        // Fine enough steps to lie on whatever it crosses.
        let mut path = Vec::new();
        for w in cut.windows(2) {
            for i in 0..4 {
                let t = i as f32 / 4.0;
                path.push(s.front(w[0].0 + (w[1].0 - w[0].0) * t, w[0].1 + (w[1].1 - w[0].1) * t));
            }
        }
        let last = path.len() - 1;
        let at = |out: f32, r: f32| path.iter().enumerate().map(|(i, p)| (*p + v(0.0, 0.0, out), if i == 0 || i == last { r * 0.3 } else { r })).collect::<Vec<_>>();
        let (deep, pale) = (at(-0.0006, 0.0014), at(0.0010, 0.0028));
        s.tube(&pale, 5, Stain(0xa0_70_62, 0.05).dim(0.45 + (l.skin.0 >> 16 & 255) as f32 / 255.0 * 0.6));
        s.tube(&deep, 4, raw(l.skin, 0.62));
        // Somebody sewed it, once.
        for p in path.iter().skip(1).step_by(3) {
            s.tube(&[(*p + v(-0.006, 0.001, 0.001), 0.0008), (*p + v(0.0, 0.0, -0.0022), 0.0009), (*p + v(0.006, -0.001, 0.001), 0.0008)], 3, raw(l.skin, 0.40));
        }
    }
    if m.patch != 0.0 {
        let ink = Stain(0x14_0e_0c, 0.2);
        let mut c = Clay::new(0.004, 0.0008);
        c.ball(v(m.patch * 0.031, 0.1065, -0.0850), v(0.0225, 0.0190, 0.0060), ink);
        c.fire(0.0042, s);
        let strap: Vec<_> = (0..=16).map(|i| {
            let a = i as f32 / 16.0 * 2.0 * PI;
            let tilt = (a.sin() * m.patch) * -0.022;
            (CROWN + v(a.sin() * 0.0775, -0.022 - tilt + 0.012, -a.cos() * 0.0965), 0.0030)
        }).collect();
        s.tube(&strap, 4, ink);
    }
    for (on, x) in m.rings.into_iter().zip([-1.0f32, 1.0]) {
        if on {
            let ring: Vec<_> = (0..=9).map(|i| { let a = i as f32 / 9.0 * 2.0 * PI; (v(x * 0.0815, 0.066 + a.cos() * 0.0095, 0.009 + a.sin() * 0.0095), 0.0019) }).collect();
            s.tube(&ring, 4, Stain(0xc8_96_40, 0.05));
        }
    }
}

/// One lock: over the skull from the parting to `round`, and then down.
#[allow(clippy::too_many_arguments)]
fn lock(s: &mut Shape, root: Vec3, round: f32, down: f32, long: f32, thick: f32, k: f32, ink: Stain, tie: Option<Vec3>, curl: f32) {
    let to_dir = |p: Vec3| ((p - CROWN) / SKULL).normalize();
    let (a, b) = (to_dir(root), to_dir(scalp(down, round, 0.0)));
    let full = a.angle_between(b).max(1e-3);
    let mut path = Vec::new();
    for i in 0..=5 {
        let t = i as f32 / 5.0;
        let d = (a * ((1.0 - t) * full).sin() + b * (t * full).sin()) / full.sin();
        path.push((CROWN + d * (SKULL + Vec3::splat(0.0035 + 0.0030 * (t * PI).sin() + 0.0012 * (k * 7.0).sin())), thick * (0.55 + 0.45 * (t * 2.0).min(1.0))));
    }
    let (end, w) = path[5];
    if let Some(knot) = tie {
        path.push((end.lerp(knot, 0.55) + v(0.0, 0.004, 0.008), w * 0.85));
        path.push((knot, w * 0.5));
    } else if long > 0.004 {
        let out = v(b.x, 0.0, b.z).normalize_or_zero();
        let steps = if curl > 0.0 { 14 } else { 5 };
        for i in 1..=steps {
            let t = i as f32 / steps as f32;
            let coil = v((k * 5.0 + t * 15.0).cos(), 0.0, (k * 5.0 + t * 15.0).sin()) * curl * t.min(0.5);
            let wave = coil + v(value3(v(k, t * 1.6, 0.0)), 0.0, value3(v(k, t * 1.6, 9.0))) * 0.022 * t;
            path.push((end + out * (0.010 * (t * PI).sin() - 0.006 * t) + wave - Vec3::Y * long * t, w * (1.0 - t).max(0.06).powf(0.55)));
        }
    }
    s.tube(&path, 5, ink);
}

fn hair(s: &mut Shape, l: &Look) {
    let h = |i: i32| ((i as f32 * 12.9898 + l.seed * 78.233).sin() * 43_758.547).fract().abs();
    let ink = |i: i32| l.dye.dim(0.70 + h(i + 500) * 0.55);
    let back = (1.0 - l.age * 0.35) * 0.010;
    let cropped = matches!(l.cut, Cut::Cropped | Cut::Crest(_));
    let hairline = |a: f32| {
        let t = a.abs();
        let temple = falloff((t - 0.93) / 0.22);
        let side = falloff((t - 1.52) / 0.30);
        167. + l.age * 9. + 7. * falloff((t - 0.43) / 0.28) - 44. * temple - 12. * side - 78. * ((t - 0.62) / 1.32).clamp(0., 1.)
            + 2. * (a * 17. + l.seed).sin()
    };
    let root = |a: f32, y: f32, raise: f32| {
        let r = profile(l, y);
        let x = a.sin() * r.x;
        let z = if a.cos() > 0. { -face_depth(l, x, y, r) } else { -a.cos() * r.z };
        v(x, y, z) * 0.001 + v(a.sin(), (y - 150.) / 85., -a.cos()).normalize_or_zero() * raise
    };
    // The first row sits under the skin. Every lock grows out of the cap.
    s.patch(78, 11, |u, t| {
        let a = (u * 2. - 1.) * PI;
        let start = hairline(a);
        let y = start + (237. - start) * t;
        let lift = if cropped { 0.003 } else { 0.007 };
        let p = root(a, y, if t < 0.01 { -0.001 } else { lift * (0.92 + 0.09 * (a * 35.).sin()) });
        (p, ink((u * 110.) as i32).dim(0.79))
    });
    // Close the crown where the last ring of hair converges.
    s.tube(&[(v(0., 0.232, 0.018), 0.021), (v(0., if cropped { 0.240 } else { 0.244 }, 0.018), 0.003)], 10, l.dye.dim(0.85));
    // The fringe sweeps away from a parting. Tied hair pulls back at the temples.
    let loose = matches!(l.cut, Cut::Loose(_) | Cut::Swept(_) | Cut::Curls(_));
    let parting = 0.35 * l.seed.sin();
    for i in 0..62 {
        let a = (i as f32 / 30.5 - 1.) * 1.22;
        let y = hairline(a);
        let dir = (a - parting).signum();
        let sweep = if loose { 0.35 + h(i) * 0.34 } else { 0.13 };
        let length = if loose { (10. + h(i + 20) * 22.) * (1. - 0.62 * l.age) } else { 3. + h(i + 20) * 5. };
        let width = if cropped { 0.0018 } else { 0.0045 + 0.002 * h(i + 22) };
        let mut path = Vec::new();
        for j in 0..=6 {
            let f = j as f32 / 6.;
            let angle = a + dir * sweep * (f * f - 0.36);
            let height = (y + (1. - f) * (if cropped { 19. } else { 49. } + h(i + 3) * 15.) - length * f).min(231.);
            let offset = if cropped { 0.002 } else { 0.006 + 0.006 * (PI * f).sin() };
            let p = root(angle, height, if j == 0 { -0.002 } else { offset });
            path.push((p, width * (1. - f.powi(3)).max(0.035)));
        }
        s.tube(&path, 4, ink(i + 8));
    }
    let mut part = (h(1) - 0.5) * 0.032;
    let curl = if matches!(l.cut, Cut::Curls(_)) { 0.020 } else { 0.0 };
    let bulk = 1.0 + 0.32 * l.more.thick;
    if let Cut::Crest(tall) = l.cut {
        // It stands from the brow to the nape, and leans whichever way it was slept on.
        for i in 0..34 {
            let k = i as f32 / 33.0;
            let down = 0.72 - k * 2.55;
            let root = scalp(down.abs(), if down > 0.0 { 0.0 } else { PI }, 0.0) + v((h(i) - 0.5) * 0.014, 0.0, 0.0);
            let out = ((root - CROWN) / SKULL).normalize();
            let long = tall * (0.45 + 0.55 * (k * PI).sin().max(0.0)) * (0.80 + h(i + 40) * 0.35);
            let tip = root + out * long + v((h(i + 80) - 0.5) * 0.02, 0.004, 0.018 + long * 0.25);
            s.tube(&[(root - out * 0.004, 0.0105 * bulk), (root.lerp(tip, 0.5), 0.0085 * bulk), (tip, 0.0008)], 5, ink(i));
        }
        return;
    }
    let (many, long, tie) = match l.cut {
        Cut::Cropped | Cut::Bald | Cut::Crest(_) => return,
        Cut::Top(long) => (24, long, Some(v(0.0, 0.262, 0.030))),
        Cut::Braid(long) | Cut::Braids(long) => (24, long, Some(v(0.0, 0.098, 0.118))),
        Cut::Swept(long) => {
            part = 0.052;
            (24, long, None)
        }
        Cut::Curls(long) => (24, long, None),
        Cut::Loose(long) => (24, long, None),
        Cut::Tied(long) => (24, long, Some(v(0.0, 0.118, 0.122))),
        Cut::Under => (7, 0.10, None),
    };
    for (n, x) in [-1.0f32, 1.0].into_iter().enumerate() {
        for i in 0..many {
            let k = i as f32 / 23.0;
            let id = i + n as i32 * 40;
            // From front to back along the parting, and round from the temple to the nape.
            let root = scalp(
                (k * 1.25 - 0.62 + back * 6.0).abs().max(0.02),
                if k * 1.25 - 0.62 + back * 6.0 < 0.0 { part * 8.0 } else { PI },
                0.0,
            ) + v(part * (1.0 - k), 0.0, 0.0);
            let round = x * (0.98 + k * (PI - 1.02) + (h(id) - 0.5) * 0.10);
            // Shorter where it would hang in the eyes.
            let fall = if matches!(l.cut, Cut::Swept(_)) { if x < 0.0 { 1.35 } else { 0.25 } } else { 1.0 }
                * long
                * (0.62 + 0.38 * (k * 2.4).min(1.0))
                * (0.80 + h(id + 90) * 0.34);
            let tie = if matches!(l.cut, Cut::Braids(_)) { Some(v(x * 0.082, 0.052, 0.020)) } else { tie };
            if matches!(l.cut, Cut::Top(_)) {
                // From the hairline up, all the way round.
                let from = scalp(1.36 + 0.28 * k, x * (0.42 + k * (PI - 0.42)), 0.0);
                lock(
                    s,
                    from,
                    x * (0.4 + k * 2.6),
                    0.16,
                    0.0,
                    (0.0105 + h(id + 30) * 0.003) * bulk,
                    l.seed * 3.0 + id as f32 * 1.37,
                    ink(id),
                    tie,
                    0.0,
                );
                continue;
            }
            lock(
                s,
                root,
                round,
                1.62 + (h(id + 60) - 0.5) * 0.16,
                fall,
                (0.0098 + h(id + 30) * 0.0035) * bulk,
                l.seed * 3.0 + id as f32 * 1.37,
                ink(id),
                tie,
                curl,
            );
            if i % 2 == 0 {
                lock(
                    s,
                    root + v(x * 0.004, 0.001, 0.003),
                    round + x * 0.06,
                    1.25 + h(id + 70) * 0.25,
                    if tie.is_some() { 0.0 } else { fall * 0.55 },
                    0.0070 * bulk,
                    l.seed * 5.0 + id as f32,
                    ink(id + 7).dim(1.12),
                    tie,
                    curl,
                );
            }
        }
    }
    let braid = |s: &mut Shape, from: Vec3, by: &dyn Fn(f32) -> Vec3, id: i32| {
        let steps = (long / 0.011).ceil().max(6.0) as i32;
        for strand in 0..3 {
            let path: Vec<_> = (0..=steps)
                .map(|i| {
                    let t = i as f32 / steps as f32;
                    let a = t * steps as f32 * 0.62 + strand as f32 * 2.0 * PI / 3.0;
                    (from + by(t) + v(a.sin() * 0.0085, 0.0, (a * 2.0).sin() * 0.0050) * bulk, 0.0082 * bulk * (1.0 - 0.45 * t))
                })
                .collect();
            s.tube(&path, 5, ink(id + strand));
        }
        let end = from + by(1.0);
        s.tube(&[(end + v(0.0, 0.008, 0.0), 0.0095 * bulk), (end - v(0.0, 0.004, 0.0), 0.0095 * bulk)], 6, Stain(0x6a_4a_24, 0.2));
        s.tube(&[(end, 0.0075 * bulk), (end - v(0.0, 0.018, 0.0), 0.0090 * bulk), (end - v(0.0, 0.042, 0.0), 0.0008)], 5, ink(id + 4));
    };
    match l.cut {
        Cut::Braid(_) => return braid(s, v(0.0, 0.098, 0.118), &|t| v(0.0, -long * t, 0.016 + 0.012 * (t * PI).sin()), 300),
        Cut::Braids(_) => {
            for x in [-1.0f32, 1.0] {
                // Over the shoulder, and down in front of it.
                braid(
                    s,
                    v(x * 0.082, 0.052, 0.020),
                    &|t| v(x * 0.022 * (t * 2.0).min(1.0), -long * t, -0.120 * (t * 1.5).min(1.0).powf(1.4)),
                    320 + x as i32 * 5,
                );
            }
            return;
        }
        Cut::Top(_) => {
            let knot = v(0.0, 0.262, 0.030);
            let mut c = Clay::new(0.006, 0.003);
            c.ball(knot + v(0.0, 0.016, 0.004), v(0.030, 0.025, 0.030) * bulk, l.dye.dim(0.9));
            c.fire(0.0065, s);
            s.tube(&[(knot + v(0.0, -0.008, 0.0), 0.020), (knot + v(0.0, 0.002, 0.0), 0.021)], 8, Stain(0x6a_4a_24, 0.2));
            for i in 0..7 {
                let a = i as f32 * 0.9;
                let e = knot + v(a.cos() * 0.012, 0.020, a.sin() * 0.012);
                s.tube(
                    &[
                        (e, 0.008),
                        (e + v(a.cos() * 0.03, 0.018, 0.020 + a.sin() * 0.03), 0.008),
                        (e + v(a.cos() * 0.05, 0.010 - long * 0.6, 0.050 + a.sin() * 0.03), 0.0008),
                    ],
                    5,
                    ink(i + 260),
                );
            }
            return;
        }
        _ => {}
    }
    if let Some(knot) = tie {
        s.tube(&[(knot + v(0.0, 0.004, -0.006), 0.015), (knot + v(0.0, -0.004, 0.012), 0.014)], 7, Stain(0x3a_24_18, 0.3));
        for i in 0..9 {
            let a = i as f32 * 0.7;
            let e = knot + v(a.cos() * 0.010, 0.0, 0.010 + a.sin() * 0.007);
            let end = v((h(i + 200) - 0.5) * 0.05, -long * (0.8 + h(i + 210) * 0.3), 0.018);
            s.tube(
                &[(e, 0.009), (e + end * 0.4 + v(0.0, 0.0, 0.016), 0.011), (e + end * 0.8, 0.007), (e + end, 0.0008)],
                5,
                ink(i + 220),
            );
        }
    }
    // A few that will not lie down.
    for i in 0..10 {
        let (a, x) = ((1.1 + h(i + 300) * 1.9) * if i % 2 == 0 { 1.0 } else { -1.0 }, h(i + 320));
        let p = scalp(0.5 + x * 0.9, a, 0.006);
        let out = (p - CROWN).normalize();
        s.tube(
            &[
                (p, 0.0016),
                (p + out * 0.012 + v(0.0, -0.006, 0.006), 0.0012),
                (p + out * 0.018 + v(0.0, -0.024 - x * 0.02, 0.012), 0.0003),
            ],
            3,
            ink(i),
        );
    }
}

fn beard(s: &mut Shape, l: &Look) {
    let (dye, kind) = (l.more.beard_dye.unwrap_or(l.dye), l.more.beard);
    let h = |i: i32| ((i as f32 * 7.131 + l.seed * 31.7).sin() * 9_631.17).fract().abs();
    let ink = |i: i32| dye.dim(0.68 + h(i + 50) * 0.60);
    // A short beard follows the jaw before individual strands fall away.
    if kind == Beard::Grown {
        s.paint(|p, _| {
            let edge = 0.034 + p.x.abs() * 0.66 + 0.004 * value3(p * 190.0);
            let below = (edge - p.y) * 93.0;
            let covered = p.z < 0.006 && p.y > 0.0 && (p.x.abs() > 0.025 || p.y < 0.035);
            (dye, if covered { below.clamp(0.0, 1.0) * 0.86 } else { 0.0 })
        });
    }
    if kind != Beard::Lip {
        for i in 0..105 {
            let t = i as f32 / 52. - 1.;
            if kind == Beard::Chin && t.abs() > 0.34 {
                continue;
            }
            let x = 59. * t * l.jaw.sqrt();
            let y = 18. + 47. * t * t + h(i) * 12.;
            let top = point(l, x, y);
            let len = l.beard * (1. - 0.6 * t * t) * (0.66 + 0.42 * h(i + 441));
            let out = v(t * 0.5, 0., -1.);
            let mid = top + out * 0.003 - Vec3::Y * 0.012;
            let fall = v(x * 0.00083, 0.004 + 0.039 * t * t - len * 0.5, -0.091 + 0.028 * t * t);
            let end = v(x * 0.00072, 0.002 + 0.037 * t * t - len, -0.084 + 0.024 * t * t);
            let wave = v(h(i + 20) - 0.5, 0., h(i + 30) - 0.5) * 0.007;
            s.tube(&[(top - out * 0.005, 0.0025), (mid, 0.0035), (fall + wave, 0.0032), (end + wave * 1.5, 0.0002)], 4, ink(i));
        }
    }
    if kind == Beard::Braided {
        let from = v(0.0, -0.030, -0.078);
        for strand in 0..3 {
            let path: Vec<_> = (0..=16)
                .map(|i| {
                    let (t, a) = (i as f32 / 16.0, i as f32 * 0.72 + strand as f32 * 2.0 * PI / 3.0);
                    (from + v(a.sin() * 0.0080, -0.15 * t, -0.010 * t + (a * 2.0).sin() * 0.0045), 0.0085 * (1.0 - 0.4 * t))
                })
                .collect();
            s.tube(&path, 5, ink(strand + 70));
        }
        s.tube(&[(from + v(0.0, -0.142, -0.010), 0.0095), (from + v(0.0, -0.156, -0.010), 0.0095)], 6, Stain(0xa0_78_38, 0.1));
    }
    // Over the lip, and down past the corners of it.
    for x in [-1.0f32, 1.0] {
        for i in 0..6 {
            let t = i as f32 / 5.0;
            let from = v(x * (0.0025 + t * 0.012), 0.0630 - t * 0.0015, -0.0920 + t * 0.0030);
            let to = v(x * (0.012 + t * 0.019), 0.0510 - t * 0.0120 - l.beard * 0.08, -0.0985 + t * 0.0130);
            s.tube(&[(from, 0.0024), (from.lerp(to, 0.5) + v(x * 0.002, 0.003, -0.0022), 0.0032), (to, 0.0005)], 4, ink(i + 100));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_cut_of_hair_makes_a_head() {
        for cut in [Cut::Loose(0.2), Cut::Tied(0.2), Cut::Cropped, Cut::Under, Cut::Bald, Cut::Top(0.1), Cut::Braid(0.3), Cut::Braids(0.3), Cut::Crest(0.08), Cut::Swept(0.1), Cut::Curls(0.1)] {
            let l = Look { skin: Stain(0x86_66_50, 0.3), dye: Stain(0x20_18_10, 0.3), iris: 0x30_40_40, age: 0.5, jaw: 1.0, nose: 1.0, cut, beard: 0.08, seed: 2.0, more: More::default() };
            for (p, _) in head(&l).lit.places() {
                assert!(p.is_finite() && p.length() < 0.6, "{p}");
            }
        }
    }
}
