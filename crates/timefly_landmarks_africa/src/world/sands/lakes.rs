//! Lakes with sand in, or sand with lakes in. It depends who was there first.
use super::*;

const WHITE: Colour = [246, 242, 230];
const WHITE_LEE: Colour = [222, 214, 198];
const BLUE: Colour = [72, 164, 178];
const GREEN: Colour = [92, 170, 142];
const ORANGE: Colour = [228, 142, 78];
const ORANGE_LEE: Colour = [200, 116, 62];
const REED: Colour = [104, 134, 70];

/// The dunes of the Lençóis: rows of crescents, one after the other.
fn sheet(p: Vec2) -> f32 {
    let mut high = -4_f32;
    for i in 0..6 {
        let k = i as f32;
        let z =
            -250. + 100. * k + 30. * (0.0165 * p.x + 2.1 * k).sin() + 9. * (0.043 * p.x + k).sin();
        let h = 25. + 9. * (0.0165 * p.x + 2.1 * k + 1.4).sin();
        high = high.max(ridge(p, z, h + 5., 74., 1.) - 5.);
    }
    high.min(28.)
}

/// The Lençóis Maranhenses. It means bed sheets. It rains, and the beds fill up.
pub(super) fn lencois(s: &mut Site) {
    let phase = s.phase.unwrap_or("swim");
    let half = [430., 350.];
    let water = 3.;
    let v = Vec2::from(half);
    s.land(
        v,
        [100, 84],
        |p| {
            let k = rim(p, half);
            LOW * (2. * k - 1.) + k * sheet(p).max(water)
        },
        |p, steep| {
            ((p / v).length() < 1.).then(|| {
                if sheet(p) < water + 0.2 {
                    if (0.02 * p.x + 0.03 * p.y).sin() > 0. {
                        BLUE
                    } else {
                        GREEN
                    }
                } else if steep > 0.36 {
                    WHITE_LEE
                } else {
                    WHITE
                }
            })
        },
    );
    s.block(WHITE, [0., 50. + 30. * (6.3_f32).sin(), 9., 5.], 18., 29.3);
    // A place with trees in it. They call it an oasis, though the rest of it's wet as well.
    let grove = Vec2::new(-250., 70.);
    for i in 0..s.steps(22, 14, 7) {
        let p = grove + 46. * Vec2::from_angle(TAU * odd(i)) * odd(i + 40).sqrt();
        let y = sheet(p).max(water);
        s.tree(p, y - 0.4, 6. + 4. * odd(i + 80));
    }
    match phase {
        "goats" => {
            for (x, z) in [(-216., 52.), (-226., 96.), (-286., 60.)] {
                hut(s, Vec2::new(x, z), sheet(Vec2::new(x, z)).max(water));
            }
            for i in 0..9 {
                let p = Vec2::new(-204. + 22. * odd(i), 66. + 20. * odd(i + 20));
                let y = sheet(p).max(water) + LOW;
                if s.near() {
                    s.block([206, 188, 160], [p.x, p.y, 0.9, 0.4], y + 0.3, y + 0.8);
                    s.block([92, 72, 58], [p.x + 0.55, p.y, 0.4, 0.26], y + 0.7, y + 1.);
                }
            }
            folk(
                s,
                &[(-210., 60.)],
                sheet(Vec2::new(-210., 60.)).max(water) + LOW,
            );
        }
        "swim" => {
            for i in 0..12 {
                let p = Vec2::new(-60. + 130. * odd(i + 5), -30. + 60. * odd(i + 45));
                let y = sheet(p);
                // Up to the neck if it's a lake, and up to nothing if it isn't.
                let lo = if y < water {
                    water + LOW - 1.1
                } else {
                    y + LOW
                };
                folk(s, &[(p.x, p.y)], lo);
            }
        }
        _ => {}
    }
}

fn hut(s: &mut Site, p: Vec2, lo: f32) {
    s.block([186, 158, 116], [p.x, p.y, 6., 4.6], lo - 1., lo + 3.);
    s.ridged([164, 140, 92], [p.x, p.y, 7.4, 6.4], lo + 2.9, 2.2);
    s.block(
        [82, 62, 50],
        [p.x, p.y + 2.32, 1., 0.08],
        lo + 0.6,
        lo + 2.6,
    );
}

/// A piece of the Lakes of Ounianga Serir: long fingers of water with long fingers of sand between them.
/// `+x` is the way the wind comes from.
pub(super) fn ounianga(s: &mut Site) {
    let phase = s.phase.unwrap_or("reeds");
    let half = [560., 430.];
    let level = 2.;
    let spit = |p: Vec2| {
        let mut high = -6_f32;
        for (i, z) in [-330., -150., 20., 190., 350.].into_iter().enumerate() {
            let w = 40. + 26. * ease(-220., 400., p.x) + 8. * (0.012 * p.x + i as f32).sin();
            let from = -250. - 40. * odd(i + 4);
            let h = 19. * ease(from, from + 140., p.x);
            high = high.max(ridge(p, z + 7. * (0.009 * p.x).sin(), h + 4., w, -1.) - 4.);
        }
        // The near shore's just a beach.
        high.max(7. * ease(-330., -420., p.x)).min(14.)
    };
    let v = Vec2::from(half);
    s.land(
        v,
        [96, 84],
        |p| {
            let k = rim(p, half);
            LOW * (2. * k - 1.) + k * spit(p).max(level)
        },
        |p, steep| {
            ((p / v).length() < 1.).then(|| {
                if spit(p) < level + 0.1 {
                    if (0.017 * p.x + 0.05 * p.y).sin() > 0.3 {
                        [44, 92, 92]
                    } else {
                        [34, 74, 86]
                    }
                } else if steep > 0.3 {
                    ORANGE_LEE
                } else {
                    ORANGE
                }
            })
        },
    );
    s.block(ORANGE, [0., 20., 8., 5.], 8., 15.4);
    // Reeds all round the edge. They keep the sun off, and that's the only reason there's a lake.
    for i in 0..s.steps(420, 190, 60) {
        let p = Vec2::new(-400. + 820. * odd(i), -330. + 660. * odd(i + 500));
        let y = spit(p);
        if y > level || y < -3.4 || (p / v).length() > 0.72 {
            continue;
        }
        let r = 3. + 4. * odd(i + 900);
        s.post(
            tone(REED, 10 * (i as i32 % 4) - 14),
            p,
            &[(r, level), (0.9 * r, level + 2.2), (0., level + 2.9)],
            s.steps(7, 6, 4),
        );
    }
    for i in 0..s.steps(26, 16, 8) {
        let p = Vec2::new(-372. + 50. * odd(i + 60), -150. + 300. * odd(i + 90));
        palm(s, p, spit(p).max(level) + 0.4, 7. + 5. * odd(i + 120));
    }
    match phase {
        "cattle" => {
            for i in 0..12 {
                let p = Vec2::new(-404. + 24. * odd(i + 8), 20. + 60. * odd(i + 38));
                let y = spit(p).max(level) + LOW;
                cow(s, p, y, 3. * odd(i + 70), i);
            }
            folk(s, &[(-396., 14.), (-390., 86.)], 6.4);
        }
        "reeds" => {
            for i in 0..5 {
                let p = Vec2::new(-410. + 5. * i as f32, -40. + 2. * odd(i));
                camel(s, p, 0.2, spit(p) + LOW, Some(LIME));
            }
            folk(s, &[(-384., -36.), (-380., -34.)], 5.6);
            // Mats and reeds, and a door.
            for (x, z) in [(-420., 30.), (-416., 48.), (-424., -70.)] {
                let y = spit(Vec2::new(x, z)) + LOW;
                tent(s, [196, 170, 116], Vec2::new(x, z), y - 0.4, 3.);
            }
        }
        _ => {}
    }
}

fn cow(s: &mut Site, p: Vec2, lo: f32, turn: f32, i: usize) {
    if !s.near() {
        return;
    }
    let c = [[142, 88, 62], [232, 224, 206], [84, 66, 56]][i % 3];
    s.placed(p, turn, |s| {
        s.block(c, [0., 0., 1.8, 0.7], lo + 0.6, lo + 1.3);
        for (x, z) in [(-0.7, -0.25), (0.7, -0.25), (0.7, 0.25), (-0.7, 0.25)] {
            s.block(c, [x, z, 0.18, 0.18], lo - 0.2, lo + 0.7);
        }
        s.block(c, [1.15, 0., 0.6, 0.36], lo + 1., lo + 1.45);
        for z in [-1., 1.] {
            s.rod(
                LIME,
                Vec3::new(1.1, lo + 1.4, 0.15 * z),
                Vec3::new(1.2, lo + 2., 0.5 * z),
                0.05,
            );
        }
    });
}

/// A date palm.
fn palm(s: &mut Site, p: Vec2, lo: f32, h: f32) {
    s.post(OAK, p, &[(0.3, lo - 1.), (0.22, lo + h)], s.steps(7, 5, 4));
    let n = s.steps(9, 6, 4);
    for k in 0..n {
        let v = Vec2::from_angle(TAU * k as f32 / n as f32 + p.x);
        let part = s.m.part([94, 130, 68]);
        let [a, b, c] = [
            point(p, lo + h),
            point(p + 1.7 * v, lo + h + 0.7),
            point(p + 3. * v, lo + h - 0.9),
        ];
        let w = 0.45 * point(v.perp(), 0.);
        for out in [Vec3::Y, Vec3::NEG_Y] {
            face(part, &[a, b - w, b + w], out);
            face(part, &[b - w, c, b + w], out);
        }
    }
}
