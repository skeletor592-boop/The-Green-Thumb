//! The things the guardians bring into their halls. Each ornament travels with its own limb.
use super::*;

const GILT: Stain = Stain(0xbd_87_42, 0.31);
const PALE: Stain = Stain(0xc0_b1_90, 0.36);
const PORT: Stain = Stain(0x65_12_1c, 0.38);
const SLATE: Stain = Stain(0x37_42_4d, 0.34);

/// Replace the open hand and sleeve together. The binding and the clenched hand share the weapon pivot.
pub(super) fn hold(arm: &mut Shape, mut tool: Shape, tilt: f32, skin: Stain, left: bool) {
    let elbow = v(0.0, -0.31, 0.05);
    *arm = Shape::default();
    arm.tube(&[(Vec3::Y * 0.034, 0.069), (elbow, 0.056), (WRIST, 0.033)], 8, skin.dim(0.7));
    for i in 0..5 {
        let f = i as f32 * 0.17;
        arm.tube(
            &[
                (elbow.lerp(WRIST, f), 0.066 - 0.022 * f),
                (elbow.lerp(WRIST, f + 0.165), 0.06 - 0.022 * f),
            ],
            8,
            if i == 0 || i == 4 { BRONZE } else { LEATHER },
        );
    }
    tool.tube(&[(v(0.0, 0.0, 0.054), 0.029), (v(0.0, 0.0, -0.054), 0.029)], 8, LEATHER);
    clasp(&mut tool, tilt, skin);
    if left {
        tool = tool.moved(Transform::from_scale(v(-1.0, 1.0, 1.0)));
    }
    give(arm, &tool, tilt);
}

fn hoop(s: &mut Shape, at: Vec3, rx: f32, ry: f32, r: f32, ink: Stain) {
    let path: Vec<_> = (0..=32)
        .map(|i| {
            let a = TAU * i as f32 / 32.0;
            (at + v(rx * a.cos(), ry * a.sin(), 0.0), r)
        })
        .collect();
    s.tube(&path, 6, ink);
}

// Torn panels share a shoulder seam and separate toward the ground.
fn train(s: &mut Shape, y: f32, width: f32, drop: f32, dye: Stain, wind: f32) {
    for x in [-1.0f32, 1.0] {
        for k in 0..3 {
            let n = k as f32;
            let mut seam = Vec::new();
            let mut edge = Vec::new();
            for j in 0..=20 {
                let u = j as f32 / 20.0;
                let fold = (u * 23.0 + n).sin();
                seam.push(v(x * (0.044 + u * 0.178), y - u * 0.075, 0.079 + 0.038 * fold));
                edge.push(v(
                    wind + x * (0.028 + u * width * (1.0 - 0.14 * n)),
                    y - drop + 0.12 * n + 0.07 * fold + 0.182 * u + (if j % 6 == 0 { 0.084 } else { 0.0 }),
                    0.23 + 0.083 * fold + 0.09 * n,
                ));
            }
            s.sheet(&seam, &edge, dye.dim(1.0 - 0.17 * n));
            for j in (3..18).step_by(5) {
                s.rag(&edge[j..j + 3], v(wind * 0.20, -0.146, 0.036), 0.7, dye);
            }
        }
    }
}

fn finish_clock(t: &mut Shape, h: &mut Shape, arms: &mut [&mut Limb]) {
    let hub = v(0.0, 1.27, -0.19);
    hoop(t, hub, 0.151, 0.151, 0.014, GILT);
    hoop(t, hub, 0.125, 0.125, 0.006, BRONZE);
    for i in 0..12 {
        let a = TAU * i as f32 / 12.0;
        let d = v(a.sin(), a.cos(), 0.0);
        t.tube(&[(hub + d * 0.15, 0.009), (hub + d * 0.119, 0.006)], 4, PALE);
    }
    for d in [v(-0.039, 0.121, 0.0), v(0.085, 0.04, 0.0)] {
        t.tube(&[(hub - Vec3::Z * 0.014, 0.015), (hub + d - Vec3::Z * 0.014, 0.002)], 5, GILT);
    }
    let pivot = v(0.0, 0.15, 0.055);
    hoop(h, pivot, 0.209, 0.209, 0.012, BRONZE);
    for x in [-1.0f32, 1.0] {
        let a = &mut arms[usize::from(x > 0.0)].shape;
        for j in 0..3 {
            let y = 0.121 - j as f32 * 0.102;
            folds(
                a,
                v(0.0, y, 0.0),
                v(0.062, 0.034, 0.058),
                v(0.196 - j as f32 * 0.023, 0.139, 0.155),
                SLATE,
                GILT,
            );
        }
        t.chain(v(x * 0.12, 1.01, -0.112), v(x * 0.062, 0.64, -0.207), 0.022, BRONZE);
        if x < 0.0 {
            continue;
        }
        let axle = v(0.0, 1.665, 0.141);
        t.tube(&[(v(0.0, 1.33, 0.084), 0.051), (axle, 0.036)], 7, BRONZE);
        hoop(t, axle, 0.343, 0.343, 0.019, GILT);
        for j in 0..16 {
            let a = j as f32 * TAU / 16.0;
            let d = v(a.cos(), a.sin(), 0.0);
            t.tube(&[(axle + d * 0.337, 0.024), (axle + d * 0.39, 0.022)], 4, BRONZE);
            if j % 4 == 0 {
                t.tube(&[(axle, 0.016), (axle + d * 0.344, 0.012)], 5, GILT);
            }
        }
    }
    t.tube(&[(v(0.0, 1.06, -0.15), 0.012), (v(0.0, 0.64, -0.203), 0.015)], 5, GILT);
    hoop(t, v(0.0, 0.64, -0.204), 0.065, 0.084, 0.017, GILT);
    train(t, 1.44, 0.44, 1.238, Stain(0x28_35_55, 0.3), 0.06);
}

fn stag(t: &mut Shape, h: &mut Shape) {
    for x in [-1.0f32, 1.0] {
        let p = |u, y, z| v(x * u, y, z);
        let branch = [
            p(0.072, 0.084, 0.0),
            p(0.35, 0.373, 0.09),
            p(0.75, 0.421, 0.155),
            p(1.126, 0.69, 0.06),
            p(1.23, 1.078, -0.093),
        ];
        h.tube(
            &[
                (branch[0], 0.065),
                (branch[1], 0.047),
                (branch[2], 0.033),
                (branch[3], 0.021),
                (branch[4], 0.002),
            ],
            7,
            BONE,
        );
        for i in 0..6 {
            let root = branch[1 + i / 3].lerp(branch[2 + i / 3], (i % 3) as f32 / 3.0);
            let fork = root + p(0.093, 0.189, 0.0);
            h.tube(
                &[
                    (root, 0.024),
                    (fork, 0.015),
                    (fork + p(-0.041, 0.179 + 0.122 * (i % 3) as f32, -0.053), 0.001),
                ],
                6,
                BONE,
            );
            h.bow(
                fork,
                fork + p(0.16, 0.068, 0.0),
                fork + p(0.19, 0.228, 0.067),
                0.013,
                0.001,
                OLD,
            );
        }
        for j in [2usize, 3] {
            let root = branch[j];
            let end = root - Vec3::Y * (if j == 2 { 0.303 } else { 0.171 });
            h.chain(root, end, 0.0, BRONZE);
            h.join(
                &steel::hand_lamp(true),
                Transform::from_translation(end).with_scale(Vec3::splat(0.92)),
            );
        }
        for i in 0..9 {
            let n = i as f32;
            let root = p(0.117, 1.72, -0.45 + 0.096 * n);
            t.bow(
                root,
                root + p(0.336, 0.017, -0.024),
                root + p(0.33, -0.469, 0.015),
                0.047,
                0.002,
                BONE,
            );
            t.rag(
                &[root, root + Vec3::Z * 0.104],
                p(0.271, -1.035, 0.246),
                0.64,
                Stain(0x30_3b_26, 0.5),
            );
        }
        h.bow(
            p(0.067, 0.03, -0.15),
            p(0.28, -0.11, -0.458),
            p(0.133, -0.398, -0.513),
            0.046,
            0.001,
            PALE,
        );
    }
}

fn foundry(t: &mut Shape, h: &mut Shape, arms: &mut [&mut Limb]) {
    let vent = v(0.0, 1.24, -0.22);
    hoop(t, vent, 0.161, 0.173, 0.03, RUST.dim(1.55));
    for i in -3..=3 {
        let x = i as f32 * 0.041;
        let y = (0.0256 - x * x).sqrt();
        t.tube(
            &[
                (vent + v(x, y, 0.0), 0.012),
                (vent + v(x, 0.0, -0.051), 0.014),
                (vent + v(x, -y, 0.0), 0.011),
            ],
            6,
            IRON,
        );
    }
    for x in [-1.0f32, 1.0] {
        let root = v(0.221 * x, 1.375, 0.036);
        let end = root + v(x * 0.154, if x < 0.0 { 0.489 } else { 0.68 }, 0.099);
        t.tube(&[(root, 0.111), (end, 0.061)], 9, IRON);
        for k in [0.31, 0.68, 0.94] {
            t.tube(
                &[
                    (root.lerp(end, k), 0.12 - k * 0.05),
                    (root.lerp(end, k + 0.06), 0.119 - k * 0.05),
                ],
                10,
                RUST.dim(1.67),
            );
        }
        t.tube(&[(end, 0.06), (end + Vec3::Y * 0.005, 0.058)], 9, VOID);
        let a = &mut arms[usize::from(x > 0.0)].shape;
        a.tube(
            &[
                (v(0.0, 0.128, 0.0), 0.112),
                (v(0.0, 0.044, 0.0), 0.191),
                (v(0.0, -0.127, 0.0), 0.155),
            ],
            8,
            IRON,
        );
        for j in 0..8 {
            let angle = j as f32 * TAU / 8.0;
            let d = v(angle.cos(), 0.0, angle.sin());
            a.tube(&[(d * 0.14, 0.027), (d * 0.188, 0.021)], 6, RUST.dim(1.76));
            let q = d * 0.101 + Vec3::Y * 0.081;
            a.tube(&[(q, 0.047), (q + d * 0.069 + Vec3::Y * 0.123, 0.002)], 5, IRON);
        }
        if x < 0.0 {
            for j in 0..4 {
                let q = WRIST + v((j as f32 - 1.5) * 0.037, -0.078, -0.05);
                a.tube(
                    &[
                        (q, 0.028),
                        (q + v(0.0, -0.089, -0.036), 0.021),
                        (q + v(0.0, -0.139, 0.024), 0.003),
                    ],
                    5,
                    IRON,
                );
            }
        }
        for j in 0..5 {
            let p = v(x * (0.022 + j as f32 * 0.042), 0.958, -0.162);
            t.rag(
                &[p, p + Vec3::X * x * 0.052],
                v(x * 0.068, -0.649, 0.028),
                0.36,
                LEATHER.dim(1.9),
            );
        }
    }
    for i in -2..=2 {
        let p = v(i as f32 * 0.035, 0.022, -0.204);
        h.tube(
            &[(p + Vec3::Y * 0.093, 0.011), (p, 0.01), (p - Vec3::Y * 0.132, 0.002)],
            5,
            RUST.dim(1.8),
        );
    }
}

fn hesk(t: &mut Shape, h: &mut Shape) {
    // His face is a hole. The grey beard divides around it like roots around a well.
    train(t, 1.458, 0.43, 1.12, Stain(0x49_42_37, 0.39), -0.27);
    folds(
        t,
        v(0.0, 1.515, -0.046),
        v(0.096, 0.074, 0.094),
        v(0.317, 0.194, 0.197),
        Stain(0x56_4b_3e, 0.49),
        LEATHER,
    );
    for x in [-1.0f32, 1.0] {
        for i in 0..9 {
            let f = i as f32 / 8.0;
            let lock = v(x * (0.031 + 0.032 * f), 0.051 + 0.074 * f, -0.071 + 0.031 * f);
            h.bow(
                lock,
                lock + v(x * 0.038, -0.23, -0.061),
                v(x * (0.021 + 0.084 * f), -0.472 + 0.173 * f, -0.141),
                0.012,
                0.001,
                Stain(0x64_5c_51, 0.44),
            );
        }
        t.tube(
            &[(v(x * 0.14, 1.42, -0.152), 0.035), (v(-x * 0.113, 0.951, -0.135), 0.03)],
            5,
            LEATHER.dim(1.54),
        );
        for i in 0..3 {
            let p = v(x * (0.044 + 0.049 * i as f32), 0.977, -0.153);
            let drop = 0.114 + 0.072 * (i as f32 + x * 0.68).cos();
            t.chain(p, p + v(0.0, -drop, -0.016), 0.01, BRONZE);
            let end = p + v(0.0, -drop - 0.032, -0.016);
            hoop(t, end, 0.022, 0.036, 0.005, GILT);
            t.tube(
                &[
                    (end, 0.006),
                    (end - Vec3::Y * 0.094, 0.008),
                    (end + v(0.022, -0.094, 0.0), 0.005),
                ],
                4,
                GILT,
            );
        }
    }
    hoop(h, v(0.0, 0.102, -0.085), 0.046, 0.071, 0.008, OLD);
}

fn choir(t: &mut Shape, h: &mut Shape) {
    // A folding organ: long pipes in the middle and a second row of candles.
    train(t, 1.596, 0.607, 1.472, Stain(0x56_39_49, 0.39), 0.0);
    for x in [-1.0f32, 1.0] {
        for i in 0..7 {
            let f = i as f32 / 6.0;
            let toe = v(x * (0.095 + f * 0.071), 1.204, 0.062);
            let mouth = v(x * (0.236 + 0.474 * f), 2.154 - 0.48 * f, 0.164);
            t.tube(&[(toe, 0.029), (mouth, 0.033)], 8, BRONZE.dim(1.36));
            for k in [0.79, 0.953] {
                t.tube(&[(toe.lerp(mouth, k), 0.039), (toe.lerp(mouth, k + 0.023), 0.039)], 7, GILT);
            }
            candle(t, mouth - Vec3::Y * 0.008, 0.08 + 0.087 * (i % 2) as f32, i % 3 != 1);
            t.rag(
                &[toe.lerp(mouth, 0.75), toe.lerp(mouth, 0.69) + Vec3::X * x * 0.063],
                v(x * 0.043, -0.812, 0.147),
                0.48,
                PORT.dim(0.69),
            );
        }
        let hem = [
            v(x * 0.067, 0.185, -0.057),
            v(x * 0.1, 0.183, 0.0),
            v(x * 0.076, 0.184, 0.093),
        ];
        h.rag(&hem, v(x * 0.202, -0.89, 0.002), 0.36, PALE.dim(0.64));
        t.chain(v(x * 0.15, 1.45, -0.11), v(x * 0.112, 0.89, -0.179), 0.043, GILT);
        t.rag(
            &[v(x * 0.049, 0.916, -0.16), v(x * 0.172, 0.929, -0.111)],
            v(x * 0.115, -0.95, -0.167),
            0.197,
            PALE.dim(0.8),
        );
    }
}

fn cutter(t: &mut Shape, h: &mut Shape, arms: &mut [&mut Limb]) {
    t.tube(&[(v(0.0, 1.012, 0.0), 0.173), (v(0.0, 0.947, 0.0), 0.203)], 12, LEATHER);
    // A winding red blindfold and two ragged tails, pointing away from the knives.
    for n in 0..3 {
        let f = n as f32;
        let start = v(-0.046, 1.442 - f * 0.039, -0.061);
        let spine: Vec<_> = (0..=24)
            .map(|i| {
                let u = i as f32 / 24.0;
                start
                    + v(
                        -u * (0.766 - 0.107 * f),
                        0.084 * (u * 9.0 + f).sin() - u * u * (0.18 + 0.276 * f),
                        0.304 * u,
                    )
            })
            .collect();
        t.rag(&spine, v(-0.081, -0.174, 0.04), 0.53, PORT.dim(1.51 - f * 0.198));
        h.tube(
            &[
                (v(-0.083, 0.065 - f * 0.026, -0.048), 0.022),
                (v(-0.009, 0.043 - f * 0.035, -0.124), 0.018),
                (v(0.089, 0.081 - f * 0.024, -0.052), 0.02),
            ],
            6,
            PORT.dim(1.53 - f * 0.22),
        );
        folds(
            &mut arms[1].shape,
            v(0.0, 0.087 - f * 0.064, 0.0),
            v(0.051, 0.028, 0.048),
            v(0.133, 0.106, 0.117),
            SLATE,
            STEEL.dim(1.51),
        );
    }
    train(t, 1.02, 0.25, 0.79, PORT.dim(0.75), -0.126);
    for x in [-1.0f32, 1.0] {
        t.tube(
            &[(v(x * 0.107, 1.39, -0.216), 0.023), (v(-x * 0.122, 0.994, -0.139), 0.02)],
            5,
            LEATHER.dim(2.0),
        );
        for i in 0..3 {
            let n = i as f32;
            let root = v(x * (0.116 + 0.024 * n), 0.983, -0.098);
            t.tube(&[(root, 0.014), (root + v(x * 0.022, 0.124, -0.021), 0.012)], 6, BONE);
            t.tube(
                &[(root, 0.021), (root + v(x * 0.023, -0.18 + 0.025 * n, -0.057), 0.003)],
                4,
                IRON,
            );
        }
    }
}

fn sleeper(t: &mut Shape) {
    // The blanket remembers a much larger shape. Two long empty hands keep watch.
    let night = Stain(0x24_21_32, 0.37);
    let mut shell = Shape::default();
    let mut c = Clay::new(0.023, 0.003);
    c.egg(v(0.0, 1.206, 0.283), v(0.241, 0.299, 0.163), ex(-0.13), night);
    c.egg(v(0.0, 1.216, 0.125), v(0.178, 0.208, 0.115), Quat::IDENTITY, VOID)
        .cut();
    c.fire(0.015, &mut shell);
    t.join(&shell, Transform::IDENTITY);
    for x in [-1.0f32, 1.0] {
        let shoulder = v(x * 0.269, 1.112, 0.239);
        let wrist = v(x * 0.599, 0.61, 0.078);
        t.tube(
            &[
                (v(0.0, 0.768, 0.065), 0.108),
                (shoulder, 0.126),
                (v(x * 0.534, 1.029, 0.278), 0.069),
                (wrist, 0.042),
            ],
            7,
            night,
        );
        t.rag(
            &[v(0.0, 1.23, 0.26), shoulder, v(x * 0.527, 1.04, 0.27)],
            v(x * 0.04, -1.14, 0.02),
            0.398,
            night,
        );
        for i in 0..5 {
            let f = i as f32 / 4.0;
            let joint = wrist + v(x * (0.148 * f - 0.094), -0.128, 0.003);
            t.tube(
                &[
                    (wrist, 0.021),
                    (joint, 0.017),
                    (joint + v(-x * 0.024, -0.173 - 0.068 * f, -0.07), 0.011),
                    (joint + v(-x * 0.124, -0.218, -0.126), 0.0009),
                ],
                5,
                GREY,
            );
        }
        t.ember(v(x * 0.067, 1.288, 0.22), 0.007, 0xe6_b3_85);
        t.rag(
            &[v(x * 0.009, 0.849, -0.084), v(x * 0.092, 0.828, -0.058)],
            v(x * 0.072, -0.526, -0.081),
            0.295,
            PALE.dim(0.78),
        );
    }
}

fn mire(t: &mut Shape) {
    let moss = Stain(0x4c_54_29, 0.48);
    // The two gum ridges surround the original teeth and run back into the shell.
    for sign in [-1.0f32, 1.0] {
        let rim: Vec<_> = (0..=28)
            .map(|i| {
                let a = PI * i as f32 / 28.0;
                (v(0.292 * a.cos(), 0.60 + sign * 0.136, -0.237 - 0.245 * a.sin()), 0.055)
            })
            .collect();
        t.tube(&rim, 8, GUM);
        let p = |u, y, z| v(sign * u, y, z);
        t.tube(
            &[
                (p(0.241, 0.56, -0.212), 0.078),
                (p(0.396, 0.424, -0.52), 0.071),
                (p(0.359, 0.622, -0.689), 0.043),
                (p(0.232, 0.89, -0.714), 0.001),
            ],
            7,
            BONE,
        );
        for i in 0..12 {
            let f = i as f32 / 11.0;
            let a = p(0.17 + 0.212 * f, 0.849 - 0.133 * f, 0.109 * (f * 21.0).cos());
            let b = a + p(f * 0.206, 0.364 + 0.154 * (f * 22.0).sin(), 0.06);
            t.tube(&[(a, 0.037), (b, 0.004)], 5, HAFT);
            t.rag(&[a, a + Vec3::X * sign * 0.04], p(0.116, -0.461, 0.028), 0.58, moss);
            t.bow(
                b.lerp(a, 0.34),
                b + p(0.093, 0.0, 0.0),
                b + p(0.115, 0.086, 0.0),
                0.014,
                0.001,
                moss,
            );
        }
    }
}
fn fifth(t: &mut Shape, h: &mut Shape, arms: &mut [&mut Limb]) {
    // The lost delver still wears the player's road gear, bleached and split down the back.
    road_gear(t, Stain(0x29_30_32, 0.5), Stain(0x52_6f_68, 0.55));
    train(t, 1.39, 0.32, 1.25, Stain(0x24_35_32, 0.58), 0.27);
    for x in [-1.0f32, 1.0] {
        for i in 0..5 {
            let n = i as f32;
            let root = v(x * 0.099, 1.316 - n * 0.073, 0.039);
            let point = root + v(x * (0.219 - 0.023 * n), 0.152 - n * 0.064, -0.223);
            t.bow(root, point + v(x * 0.141, 0.023, 0.16), point, 0.021, 0.002, BONE);
        }
        h.chain(v(x * 0.079, 0.141, -0.067), v(x * 0.033, 0.006, -0.129), 0.031, BRONZE);
        let arm = &mut arms[usize::from(x > 0.0)].shape;
        arm.rag(
            &[v(x * 0.063, 0.009, 0.0), v(0.0, 0.036, 0.062), v(-x * 0.056, 0.0, 0.0)],
            v(x * 0.078, -0.39, 0.091),
            0.68,
            SHROUD,
        );
    }
    stare(h, 0.103, -0.105, 0.029, 0.004, COLD);
}

fn harvest(t: &mut Shape, h: &mut Shape, arms: &mut [&mut Limb]) {
    let straw = Stain(0xae_7c_38, 0.39);
    t.tube(
        &[
            (v(-0.696, 1.419, 0.091), 0.029),
            (v(0.0, 1.399, 0.076), 0.049),
            (v(0.733, 1.371, 0.094), 0.032),
        ],
        5,
        HAFT,
    );
    for side in [-1.0f32, 1.0] {
        let p = |x, y, z| v(x * side, y, z);
        for i in 0..32 {
            let f = i as f32 / 31.0;
            let phase = f * 57.0;
            let base = p(0.06 + 0.195 * f, 1.416, -0.046 + 0.044 * phase.sin());
            t.tube(
                &[
                    (base, 0.025),
                    (base + p(0.128, 0.026, -0.014), 0.016),
                    (p(0.37 + f * 0.334, 1.302 + 0.22 * phase.sin(), 0.034 * phase.cos()), 0.001),
                ],
                4,
                straw.dim(0.87 + 0.315 * phase.cos()),
            );
            let hip = p(f * 0.174, 0.986, -0.111 + 0.032 * f);
            t.tube(
                &[
                    (hip, 0.011),
                    (hip + p(f * 0.132, -0.496, -0.076), 0.008),
                    (hip + p(f * 0.226, -0.627 + 0.183 * phase.sin(), -0.058), 0.001),
                ],
                4,
                straw.dim(0.75 + 0.261 * phase.sin()),
            );
        }
        for j in 0..4 {
            let a = p(0.31 + j as f32 * 0.087, 1.4, 0.09);
            t.rag(
                &[a, a + p(0.089, 0.0, 0.0)],
                p(0.12, -0.769 + 0.102 * j as f32, 0.094),
                0.51,
                PORT.dim(0.84),
            );
        }
        let arm = &mut arms[usize::from(side > 0.0)].shape;
        for j in 0..3 {
            let a = v(0.0, -0.068 - 0.061 * j as f32, 0.015);
            arm.tube(&[(a, 0.076), (a - Vec3::Y * 0.034, 0.073)], 8, ROPE);
        }
        h.bow(
            p(0.062, 0.156, 0.02),
            p(0.256, 0.255, 0.084),
            p(0.182, 0.473, -0.08),
            0.036,
            0.002,
            HAFT,
        );
    }
}

fn nurse(t: &mut Shape, h: &mut Shape) {
    let ice = Stain(0x80_a6_bc, 0.2);
    train(t, 1.57, 0.523, 1.383, Stain(0x36_4c_68, 0.34), 0.04);
    for side in [-1.0f32, 1.0] {
        let p = |x, y, z| v(x * side, y, z);
        let top = [p(0.049, 1.659, -0.025), p(0.167, 1.59, -0.041), p(0.25, 1.522, 0.048)];
        let hem = [p(0.142, 1.302, -0.159), p(0.294, 1.332, -0.119), p(0.441, 1.263, 0.08)];
        t.sheet(&top, &hem, ice.dim(0.63));
        t.tube(&hem.map(|v| (v, 0.011)), 5, ice);
        for j in 0..13 {
            let f = j as f32 / 12.0;
            let root = hem[j / 7].lerp(hem[j / 7 + 1], f * 2.0 - (j / 7) as f32);
            t.tube(
                &[
                    (root, 0.019),
                    (root + p(0.018, -0.086, 0.0), 0.013),
                    (root + p(0.046, -0.293 + 0.145 * (f * 26.0).cos(), -0.018), 0.001),
                ],
                4,
                ice,
            );
        }
        for j in 0..6 {
            let n = j as f32;
            let root = p(0.04 + 0.031 * n, 1.584, 0.01);
            let tip = p(0.185 + 0.066 * n, 2.168 - 0.094 * n + 0.119 * (2.0 * n).sin(), 0.13);
            t.tube(&[(root, 0.044), (tip.lerp(root, 0.39), 0.03), (tip, 0.001)], 5, ice.dim(0.85));
        }
        h.rag(
            &[p(0.076, 0.205, -0.06), p(0.088, 0.218, 0.048)],
            p(0.124, -0.655, 0.0),
            0.231,
            PALE.dim(0.77),
        );
    }
}

fn throat(t: &mut Shape) {
    let raw = Stain(0x81_32_2d, 0.35);
    for (r, z) in [(1.0, -0.313), (0.74, -0.168)] {
        hoop(t, v(0.0, 0.9, z), 0.31 * r, 0.421 * r, 0.046, raw);
    }
    for x in [-1.0f32, 1.0] {
        let p = |u, y, z| v(x * u, y, z);
        for j in 0..6 {
            let f = j as f32 / 5.0;
            let root = p(0.347, 0.494 + 0.719 * f, 0.003);
            let joint = root + p(0.31, 0.372 * f - 0.16, -0.24);
            let tip = joint + p(0.031 - 0.138 * f, 0.58 * f - 0.23, -0.32);
            t.tube(&[(root, 0.082), (joint, 0.049), (tip, 0.003)], 6, raw.dim(0.79));
            t.tube(&[(joint, 0.044), (joint.lerp(tip, 0.26), 0.036), (tip, 0.001)], 5, BONE);
        }
        t.bow(
            p(0.287, 0.696, -0.278),
            p(0.527, 0.47, -0.642),
            p(0.131, 0.362, -0.772),
            0.064,
            0.001,
            PALE,
        );
        t.bow(
            p(0.266, 1.13, -0.277),
            p(0.481, 1.437, -0.491),
            p(0.043, 1.37, -0.671),
            0.059,
            0.001,
            BONE,
        );
    }
}

fn keeper(t: &mut Shape, h: &mut Shape) {
    // An open ledger rises from the spine of the filing cabinet.
    train(t, 1.484, 0.47, 1.396, Stain(0x47_25_1a, 0.35), 0.0);
    for x in [-1.0f32, 1.0] {
        let p = |u, y, z| v(x * u, y, z);
        for i in 0..10 {
            let f = i as f32 / 9.0;
            let spine = [p(0.047, 1.18, 0.102), p(0.067, 1.72, 0.096)];
            let edge = [
                p(0.62 - 0.23 * f, 1.31 - 0.34 * f, 0.32 - 0.254 * f),
                p(0.706 - 0.426 * f, 1.917 + 0.238 * f, 0.345 - 0.258 * f),
            ];
            t.sheet(
                &spine,
                &edge,
                if i == 0 {
                    LEATHER.dim(1.5)
                } else {
                    PALE.dim(0.64 + 0.027 * i as f32)
                },
            );
            if i % 2 == 0 {
                let a = edge[0].lerp(edge[1], 0.47);
                t.rag(&[a, a + Vec3::X * x * 0.046], p(0.091, -0.947 + 0.22 * f, 0.064), 0.319, PORT);
            }
            t.tube(&[(edge[0], 0.009), (edge[1], 0.005)], 4, BRONZE);
        }
        for i in 0..5 {
            let f = i as f32 / 4.0;
            let a = p(0.074, 0.133, 0.033 * f - 0.026);
            let b = p(0.139 + 0.077 * f, -0.297 - 0.282 * f, 0.06 * f);
            h.sheet(&[a, a + p(0.029, 0.033, 0.002)], &[b, b + p(0.042, -0.027, 0.0)], PALE);
            h.tube(&[(a, 0.004), (b, 0.003)], 3, IRON);
        }
        t.chain(p(0.178, 1.527, -0.075), p(0.0, 1.26, -0.165), 0.047, GILT);
    }
    hoop(t, v(0.0, 1.222, -0.185), 0.043, 0.057, 0.012, GILT);
}

fn showman(t: &mut Shape, h: &mut Shape, arms: &mut [&mut Limb]) {
    train(t, 1.408, 0.466, 1.261, PORT, 0.079);
    // Pleated mourning ruff, with the underside blackened by the footlights.
    let mut rim = Vec::new();
    let mut neck = Vec::new();
    for j in 0..=72 {
        let a = j as f32 * TAU / 72.0;
        let d = v(a.sin(), 0.0, -a.cos());
        neck.push(d * 0.079 + v(0.0, 1.509, -0.05));
        rim.push(d * 0.249 + v(0.0, 1.502 - a.cos() * 0.092 + if j % 2 == 0 { 0.028 } else { -0.028 }, -0.05));
    }
    t.sheet(&neck, &rim, PALE);
    t.tube(&rim.iter().map(|&a| (a, 0.006)).collect::<Vec<_>>(), 4, PORT);
    for x in [-1.0f32, 1.0] {
        let arm = &mut arms[usize::from(x > 0.0)].shape;
        folds(
            arm,
            v(0.0, 0.066, 0.0),
            v(0.069, 0.012, 0.052),
            v(0.158, 0.053, 0.119),
            PORT,
            GILT,
        );
        for k in 0..16 {
            let a = k as f32 * TAU / 16.0;
            let q = v(0.151 * a.cos(), 0.011, 0.112 * a.sin());
            arm.tube(&[(q, 0.011), (q * 1.12 - Vec3::Y * 0.166, 0.005)], 4, GILT);
        }
        for j in 0..5 {
            let root = v(x * 0.069, 0.285 + 0.022 * j as f32, 0.016);
            let tip = root + v(x * (0.335 - 0.039 * j as f32), 0.146 + 0.036 * j as f32, 0.112);
            h.bow(
                root,
                tip + Vec3::Y * 0.104,
                tip,
                0.027,
                0.001,
                if j % 2 == 0 { PORT.dim(1.5) } else { IRON },
            );
        }
    }
}

fn buried(t: &mut Shape) {
    // The sunken yoke and broken links still drag behind it.
    let patina = Stain(0x41_6b_5e, 0.36);
    t.tube(
        &[
            (v(-0.738, 1.744, 0.05), 0.083),
            (v(0.0, 1.728, 0.01), 0.126),
            (v(0.74, 1.68, -0.04), 0.087),
        ],
        5,
        HAFT.dim(1.72),
    );
    for x in [-1.0f32, 1.0] {
        let p = |u, y, z| v(x * u, y, z);
        let y = 1.716 - 0.033 * x;
        t.tube(&[(p(0.52, y, -x * 0.03), 0.114), (p(0.652, y, -x * 0.036), 0.113)], 7, IRON);
        for j in 0..5 {
            let a = p(0.606, y - 0.118 * j as f32, 0.023);
            hoop(t, a, if j % 2 == 0 { 0.045 } else { 0.012 }, 0.071, 0.014, RUST.dim(1.9));
        }
        t.bow(
            p(0.155, 1.44, 0.085),
            p(0.581, 1.444, 0.053),
            p(0.716, 0.893, 0.0),
            0.071,
            0.003,
            patina,
        );
    }
    for (radius, y) in [(0.319, 1.273), (0.532, 0.59), (0.65, 0.379)] {
        let line: Vec<_> = (0..=40)
            .map(|j| {
                let a = TAU * j as f32 / 40.0;
                (v(radius * a.sin(), y, radius * a.cos()), 0.022)
            })
            .collect();
        t.tube(&line, 6, GILT.dim(0.72));
        for j in (0..40).step_by(2) {
            let a = line[j].0;
            t.tube(&[(a, 0.021), (a - Vec3::Y * 0.093, 0.006)], 4, patina);
        }
    }
}

fn collector(t: &mut Shape, h: &mut Shape, arms: &mut [&mut Limb]) {
    train(t, 1.419, 0.532, 1.342, Stain(0x40_26_32, 0.33), -0.084);
    let mask = skull_at(OLD, Mouth::Open(0.04), 0.016);
    for x in [-1.0f32, 1.0] {
        let p = |u, y, z| v(x * u, y, z);
        // The trophies are skewered, with the points showing above their heads.
        for j in 0..3 {
            let f = j as f32;
            let end = p(0.265 + 0.187 * f, 2.029 - 0.217 * f, 0.139 + 0.079 * f);
            let root = p(0.087, 0.92, 0.08);
            let socket = end.lerp(root, 0.119);
            t.tube(
                &[(root, 0.032), (socket, 0.023), (end.lerp(root, -0.131), 0.001)],
                7,
                IRON.dim(1.63),
            );
            t.join(
                &mask,
                Transform::from_translation(socket)
                    .with_rotation(zed(-x * (0.201 + 0.18 * f)))
                    .with_scale(Vec3::splat(0.914)),
            );
            t.rag(&[socket, socket + p(0.057, 0.012, 0.0)], p(0.13, -0.718, 0.052), 0.62, PORT);
        }
        let a = &mut arms[usize::from(x > 0.0)].shape;
        for i in 0..2 {
            folds(
                a,
                v(0.0, 0.065 - i as f32 * 0.095, 0.0),
                v(0.05, 0.055, 0.043),
                v(0.148, 0.112, 0.122),
                IRON,
                BRONZE,
            );
        }
        for j in 0..4 {
            let root = p(0.015 + j as f32 * 0.017, 0.103, -0.096);
            h.tube(
                &[
                    (root, 0.011),
                    (root + p(0.012, -0.113, -0.018), 0.009),
                    (root + p(-0.01, -0.201, 0.021), 0.001),
                ],
                5,
                STEEL,
            );
        }
    }
}
/// Attach each ornament to its moving part. The Choirless and Ferrywife build their own.
pub(super) fn finish(kind: Kind, parts: &mut [Limb; 6]) {
    let [trunk, head, left, right, _, _] = parts;
    let (t, h) = (&mut trunk.shape, &mut head.shape);
    let mut arms = [left, right];
    match kind {
        Kind::Hourwarden => finish_clock(t, h, &mut arms),
        Kind::LanternStag => stag(t, h),
        Kind::Bellfounder => foundry(t, h, &mut arms),
        Kind::OtherHesk => hesk(t, h),
        Kind::Choirmother => choir(t, h),
        Kind::Mae => cutter(t, h, &mut arms),
        Kind::FirstSleeper => sleeper(t),
        Kind::Miremaw => mire(t),
        Kind::FifthDelver => fifth(t, h, &mut arms),
        Kind::StrawKing => harvest(t, h, &mut arms),
        Kind::NightNurse => nurse(t, h),
        Kind::SwallowedWord => throat(t),
        Kind::KeeperOfNames => keeper(t, h),
        Kind::Ringmaster => showman(t, h, &mut arms),
        Kind::TenthBell => buried(t),
        Kind::Collector => collector(t, h, &mut arms),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grip_reaches_inside_the_cuff_on_both_hands() {
        let cuff_radius = 0.033;
        for (tilt, left) in [(-0.35, false), (-0.35, true), (0.0, true), (-0.2, false), (0.15, false)] {
            let mut arm = Shape::default();
            hold(&mut arm, Shape::default(), tilt, BONE, left);
            let mut places = arm.lit.places();
            assert!(places.any(|(p, held)| held && p.distance(WRIST) < cuff_radius));
            assert!(arm.lit.places().any(|(p, held)| !held && p.distance(WRIST) <= cuff_radius + 0.001));
        }
    }
}
