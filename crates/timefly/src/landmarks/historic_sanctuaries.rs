//! Ottoman, Sikh, Sudano-Sahelian, Inca and Javanese sanctuaries and the Qin burial mound.
use super::castles::{Colour, GOLD, PALE, WHITE, block, round, segment, taper};
use super::models::{GROUND_TOP_M, Lod, Model, jitter, text};
use super::pagan::GroundGrid;
use super::parts::{face, prism};
use bevy::prelude::*;
use serde::Deserialize;
use serde_json::{Map, Value};
use std::f32::consts::{FRAC_PI_2, TAU};

const LEAD: Colour = [104, 119, 130];
const ADOBE: Colour = [177, 126, 86];
const ANDESITE: Colour = [106, 105, 99];

pub(super) fn sides(lod: Lod) -> usize {
    match lod {
        Lod::Full => 24,
        Lod::Mid => 16,
        Lod::Far => 10,
    }
}

pub(super) fn dome(
    m: &mut Model,
    c: Colour,
    p: Vec2,
    base: f32,
    radius: f32,
    height: f32,
    n: usize,
) {
    let profile: Vec<_> = (0..=7)
        .map(|i| {
            let a = FRAC_PI_2 * i as f32 / 7.;
            (radius * a.cos().max(0.), base + height * a.sin())
        })
        .collect();
    round(m, c, p, &profile, n);
}

/// Open colonnade with a roof and a clear walk below.
fn colonnade(m: &mut Model, a: Vec2, b: Vec2, height: f32, bays: usize, lod: Lod) {
    segment(m, PALE, a, b, height - 0.8, height, 4.);
    for i in 0..=bays {
        let p = a.lerp(b, i as f32 / bays as f32);
        round(
            m,
            WHITE,
            p,
            &[
                (0.7, 0.),
                (0.55, 0.8),
                (0.5, height - 1.2),
                (0.8, height - 0.8),
            ],
            8,
        );
        if lod != Lod::Far && i < bays {
            dome(
                m,
                LEAD,
                a.lerp(b, (i as f32 + 0.5) / bays as f32),
                height,
                2.,
                1.7,
                10,
            );
        }
    }
}

fn blue_mosque(m: &mut Model, phase: &str, lod: Lod) {
    let p = Vec2::new(34., 0.);
    let built = phase == "complete";
    let wall = if built { 13.5 } else { 4.5 };
    block(m, PALE, p, 0., wall, Vec2::new(51., 57.));
    if built {
        block(m, WHITE, p, wall, 22., Vec2::splat(31.));
        round(
            m,
            PALE,
            p,
            &[(13.2, 20.), (13., 30.), (12.2, 31.)],
            sides(lod),
        );
        dome(m, LEAD, p, 31., 12.2, 12., sides(lod));
        for axis in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
            let q = p + axis * 15.;
            round(m, PALE, q, &[(11.3, wall), (11., 22.8)], sides(lod));
            dome(m, LEAD, q, 22.8, 11.1, 9., sides(lod));
            for sign in [-1., 1.] {
                let t = q + axis * 3.8 + axis.perp() * sign * 9.9;
                dome(m, LEAD, t, wall, 7.6, 6.1, sides(lod));
            }
        }
        // Arched windows articulate the low prayer-hall facade below the domes.
        if lod == Lod::Full {
            for n in -5..=5 {
                for z in [-28.53, 28.53] {
                    let q = p + Vec2::new(n as f32 * 4.35, z);
                    block(m, [71, 85, 93], q, 4., 8.6, Vec2::new(1.8, 0.16));
                    block(m, [92, 108, 118], q, 10., 12.1, Vec2::new(1.1, 0.16));
                }
            }
        }
        // The marble court extends from the prayer hall to the three arcades.
        block(
            m,
            [215, 208, 191],
            Vec2::new(-20., 0.),
            0.,
            0.72,
            Vec2::new(59., 56.),
        );
        for z in [-27., 27.] {
            colonnade(m, Vec2::new(-48., z), Vec2::new(7., z), 7., 9, lod);
        }
        colonnade(m, Vec2::new(-48., -27.), Vec2::new(-48., 27.), 7., 9, lod);
        let f = Vec2::new(-21., 0.);
        round(m, WHITE, f, &[(3., 0.), (2.8, 1.3), (2.4, 1.5)], 6);
        for k in 0..6 {
            let a = k as f32 * TAU / 6.;
            let q = f + 2.5 * Vec2::from_angle(a);
            round(m, PALE, q, &[(0.2, 1.3), (0.2, 4.)], 6);
        }
        dome(m, LEAD, f, 4., 3.4, 2.1, 12);
    }
    for (x, z) in [
        (7.5, -30.7),
        (60.8, -31.),
        (61.2, 30.65),
        (6.5, 29.6),
        (-50.2, 29.4),
        (-49.3, -33.4),
    ] {
        let q = Vec2::new(x, z);
        if !built {
            round(m, PALE, q, &[(2.2, 0.), (1.7, 5.)], 8);
            continue;
        }
        let count = if x < 0. { 2 } else { 3 };
        let h = if count == 2 { 59. } else { 66. };
        round(
            m,
            PALE,
            q,
            &[(2.1, 0.), (2., 8.), (1.42, 12.), (1., h - 9.)],
            sides(lod) / 2,
        );
        for k in 0..count {
            let y = 21. + k as f32 * 12.;
            round(
                m,
                WHITE,
                q,
                &[(1.3, y - 1.), (2.05, y), (2.05, y + 0.65), (1.25, y + 0.95)],
                12,
            );
        }
        round(m, LEAD, q, &[(1.45, h - 9.), (0.16, h)], 12);
    }
}

/// Surviving rammed earth keeps its square plan while erosion softens the shoulders.
fn qin_weathered(m: &mut Model, lod: Lod) {
    let axes = Vec2::new(174., 169.);
    let edge = |t: f32| 1. + 0.019 * (t * 3.).sin() + 0.014 * (t * 7. + 0.75).cos();
    let radius = |p: Vec2| (p.x.abs().powi(6) + p.y.abs().powi(6)).powf(1. / 6.);
    let height = |p: Vec2| {
        let u = p / axes;
        let r = radius(u) / edge(u.y.atan2(u.x));
        let stations = [
            (0., 51.3),
            (0.20, 51.05),
            (0.34, 47.4),
            (0.46, 39.3),
            (0.57, 33.8),
            (0.64, 31.9),
            (0.73, 22.1),
            (0.80, 18.3),
            (0.84, 17.1),
            (0.91, 9.4),
            (1., 0.),
        ];
        stations
            .windows(2)
            .find_map(|w| {
                let [(a, lo), (b, hi)] = [w[0], w[1]];
                (r <= b).then(|| {
                    let t = ((r - a) / (b - a)).clamp(0., 1.);
                    lo + (hi - lo) * t
                })
            })
            .unwrap_or(0.)
    };
    let n = if lod == Lod::Full { 48 } else { 32 };
    let pos = |i: usize, r: f32| {
        let t = TAU * i as f32 / n as f32;
        let u = Vec2::from_angle(t);
        let p = u * (edge(t) * r / radius(u)) * axes;
        Vec3::new(p.x, height(p), p.y)
    };
    let radii = [
        0.16, 0.20, 0.34, 0.46, 0.57, 0.64, 0.73, 0.80, 0.84, 0.91, 1.,
    ];
    for i in 0..n {
        face(
            m.part([107, 119, 71]),
            &[Vec3::new(0., 51.3, 0.), pos(i, 0.16), pos(i + 1, 0.16)],
            Vec3::Y,
        );
        for (j, rr) in radii.windows(2).enumerate() {
            let seed = (i / 3 + j * 5) as u32;
            face(
                m.part(jitter([113, 126, 74], seed, 4)),
                &[
                    pos(i, rr[0]),
                    pos(i + 1, rr[0]),
                    pos(i + 1, rr[1]),
                    pos(i, rr[1]),
                ],
                Vec3::Y,
            );
        }
        face(
            m.part([115, 106, 73]),
            &[Vec3::ZERO, pos(i, 1.), pos(i + 1, 1.)],
            Vec3::NEG_Y,
        );
    }
    for ix in -18i32..=18 {
        for iz in -18i32..=18 {
            let p = Vec2::new(ix as f32 * 10., iz as f32 * 10.);
            let h = height(p);
            if h <= 0.25 {
                continue;
            }
            m.collide(Vec3::new(p.x, h * 0.5, p.y), Vec3::new(10., h, 10.));
            let seed = ((ix + 18) * 41 + iz + 18) as u32;
            let hash = seed.wrapping_mul(2654435761).rotate_left(9);
            if lod == Lod::Far || hash % 7 > 2 || (p.x.abs() < 5. && p.y < 0.) {
                continue;
            }
            let shift = Vec2::new((hash % 9) as f32 - 4., ((hash >> 12) % 9) as f32 - 4.);
            let q = p + shift;
            let base = height(q) - 0.15;
            let size = 2. + ((hash >> 5) % 31) as f32 * 0.10;
            let c = jitter([78, 102, 57], seed, 12);
            round(
                m,
                c,
                q,
                &[
                    (size * 0.28, base),
                    (size, base + size * 0.8),
                    (size * 0.78, base + size * 1.45),
                    (0.15, base + size * 2.15),
                ],
                6,
            );
        }
    }
}

fn qin(m: &mut Model, phase: &str, lod: Lod) {
    if phase == "weathered" {
        qin_weathered(m, lod);
        return;
    }
    let h = if phase == "earthworks" { 21. } else { 60. };
    let colour = [163, 133, 82];
    // A broad rectangular rammed-earth burial hill with three shoulders and a flat cap.
    let p = Vec2::ZERO;
    taper(
        m,
        colour,
        p,
        0.,
        h * 0.32,
        Vec2::new(355., 345.),
        Vec2::new(278., 268.),
    );
    taper(
        m,
        colour,
        p,
        h * 0.32,
        h * 0.73,
        Vec2::new(272., 262.),
        Vec2::new(157., 148.),
    );
    taper(
        m,
        colour,
        p,
        h * 0.73,
        h,
        Vec2::new(153., 145.),
        Vec2::new(61., 57.),
    );
}

fn golden_temple(m: &mut Model, phase: &str, lod: Lod) -> Option<()> {
    let ring: Vec<[f32; 2]> =
        serde_json::from_str(include_str!("../../assets/landmarks/amritsar-pool.json")).ok()?;
    let outline: Vec<_> = ring.into_iter().map(Vec2::from_array).collect();
    // The sarovar is a visible, level water surface. Its bed never blocks flight above the water.
    prism(
        m.part(if phase == "wreck" {
            [104, 99, 75]
        } else {
            [66, 133, 131]
        }),
        &outline,
        0.,
        0.70,
        true,
    );
    for (&a, &b) in outline.iter().zip(outline.iter().cycle().skip(1)) {
        segment(m, WHITE, a, b, 0., 1.1, 2.2);
        if matches!(phase, "rebuilt" | "gold") {
            // Paved parikrama round the water: the polygon keeps the shore's landings.
            let outer_a = a * 1.076;
            let outer_b = b * 1.076;
            prism(
                m.part([217, 210, 191]),
                &[a, b, outer_b, outer_a],
                0.,
                0.84,
                true,
            );
            segment(m, PALE, outer_a, outer_b, 0., 1.14, 0.94);
        }
    }
    if phase == "tank" {
        return Some(());
    }
    let mut shrine = Model::default();
    block(&mut shrine, WHITE, Vec2::ZERO, 0., 1.6, Vec2::splat(22.8));
    segment(
        m,
        PALE,
        Vec2::new(-52.6, -40.5),
        Vec2::new(-9., -5.),
        0.,
        2.,
        6.,
    );
    if matches!(phase, "rebuilt" | "gold") {
        let shore = Vec2::new(-52.6, -40.5);
        let direction = (Vec2::new(-9., -5.) - shore).normalize();
        let across = direction.perp();
        let mut gate = Model::default();
        for sign in [-1., 1.] {
            let p = shore + Vec2::Y * (4.2 * sign);
            block(&mut gate, WHITE, p, 0., 8.6, Vec2::new(5.7, 4.));
            round(
                &mut gate,
                PALE,
                p,
                &[(1.6, 8.6), (1.55, 10.5), (1.9, 11.1), (0.12, 13.1)],
                12,
            );
        }
        block(&mut gate, PALE, shore, 6.8, 9.1, Vec2::new(5.9, 12.6));
        m.extend_turned(gate, shore, direction.y.atan2(direction.x));
        for sign in [-1., 1.] {
            let start = shore + across * (2.85 * sign);
            let end = Vec2::new(-9., -5.) + across * (2.85 * sign);
            segment(m, WHITE, start, end, 2., 2.64, 0.24);
            if lod != Lod::Far {
                for i in 1..7 {
                    let q = start.lerp(end, i as f32 / 7.);
                    round(
                        m,
                        PALE,
                        q,
                        &[(0.16, 2.), (0.10, 3.55), (0.28, 3.73), (0.13, 4.08)],
                        8,
                    );
                }
            }
        }
    }
    if phase != "wreck" {
        block(&mut shrine, WHITE, Vec2::ZERO, 1.6, 8.5, Vec2::splat(16.5));
        let metal = if phase == "gold" {
            GOLD
        } else {
            [191, 181, 155]
        };
        block(&mut shrine, metal, Vec2::ZERO, 8.5, 14., Vec2::splat(16.2));
        block(&mut shrine, PALE, Vec2::ZERO, 13.6, 14.4, Vec2::splat(17.9));
        round(
            &mut shrine,
            metal,
            Vec2::ZERO,
            &[
                (3.3, 14.4),
                (3.4, 16.),
                (3., 16.5),
                (4.5, 18.2),
                (4.2, 19.5),
                (2., 21.5),
                (0.4, 23.1),
                (0.35, 24.7),
            ],
            sides(lod),
        );
        for x in [-6.5, 6.5] {
            for z in [-6.5, 6.5] {
                let q = Vec2::new(x, z);
                round(
                    &mut shrine,
                    metal,
                    q,
                    &[(1.4, 14.4), (1.2, 16.3), (1.7, 17.), (0.35, 18.5)],
                    12,
                );
            }
        }
        if lod != Lod::Far {
            for n in -2..=2 {
                for sign in [-1., 1.] {
                    let a = n as f32 * 2.8;
                    for p in [Vec2::new(a, sign * 8.28), Vec2::new(sign * 8.28, a)] {
                        block(
                            &mut shrine,
                            [83, 72, 57],
                            p,
                            2.1,
                            6.6,
                            if p.x.abs() > 8. {
                                Vec2::new(0.15, 1.4)
                            } else {
                                Vec2::new(1.4, 0.15)
                            },
                        );
                    }
                }
            }
        }
    }
    m.extend_turned(shrine, Vec2::ZERO, 0.60);
    Some(())
}

fn djenne(m: &mut Model, phase: &str, lod: Lod) {
    let top = match phase {
        "ruin" => 2.8,
        "early" => 8.5,
        _ => 10.,
    };
    block(m, [155, 109, 77], Vec2::ZERO, 0., 2.6, Vec2::new(69., 67.));
    taper(
        m,
        ADOBE,
        Vec2::new(10., 0.),
        2.6,
        top + 2.6,
        Vec2::new(30., 55.),
        Vec2::new(28., 53.),
    );
    for side in [-1., 1.] {
        segment(
            m,
            ADOBE,
            Vec2::new(-31., side * 27.),
            Vec2::new(-4., side * 27.),
            2.6,
            top,
            2.,
        );
    }
    segment(
        m,
        ADOBE,
        Vec2::new(-31., -27.),
        Vec2::new(-31., 27.),
        2.6,
        top,
        2.,
    );
    for n in -5i32..=5 {
        let tower = n % 4 == 0 && phase != "ruin";
        let hi = if tower && phase == "banco" {
            19.5
        } else if tower {
            13.0
        } else {
            top + 3.
        };
        let q = Vec2::new(23.8, n as f32 * 4.9);
        let w = if tower { 5.0 } else { 2.2 };
        taper(
            m,
            ADOBE,
            q,
            2.6,
            hi,
            Vec2::new(w + 1.6, w + 2.),
            Vec2::splat(w * 0.66),
        );
        round(m, ADOBE, q, &[(w * 0.36, hi), (0.18, hi + 1.4)], 8);
        if tower && phase == "banco" {
            round(
                m,
                [222, 207, 163],
                q,
                &[(0.19, hi + 1.4), (0.28, hi + 1.7), (0.12, hi + 2.)],
                8,
            );
        }
        if lod == Lod::Full && phase != "ruin" {
            for y in [5., 7.1, 9.2, 11.3, 13.4, 15.5] {
                if y < hi {
                    for side in [-1., 1.] {
                        block(
                            m,
                            [83, 66, 44],
                            q + Vec2::new(w * 0.44, side * w * 0.32),
                            y,
                            y + 0.22,
                            Vec2::new(2.5, 0.2),
                        );
                    }
                }
            }
        }
    }
}

fn inca_walls(m: &mut Model, phase: &str, lod: Lod, grid: Option<GroundGrid>) -> Option<()> {
    let paths: Vec<Vec<[f32; 2]>> = serde_json::from_str(include_str!(
        "../../assets/landmarks/sacsayhuaman-walls.json"
    ))
    .ok()?;
    let at = |p: Vec2| grid.as_ref().map_or(0., |g| g.at(p.x, p.y));
    let mut wall = |a: Vec2, b: Vec2, level: f32, rise: f32, bench: f32| {
        let floor = at((a + b) / 2.);
        let base = floor + rise;
        let y = base + level;
        segment(m, [136, 131, 113], a, b, base - 0.4, y, 2.5);
        // Each north-facing retaining wall carries a turf bench to its south. The
        // three crests rise in sequence, even on the coarse regional elevation grid.
        if (b.x - a.x).abs() > 0.1 && bench > 0. {
            let shift = Vec2::Y * bench;
            prism(
                m.part([119, 130, 77]),
                &[a, b, b + shift, a + shift],
                floor - 0.35,
                y - 0.24,
                true,
            );
            let pieces = ((b.x - a.x).abs() / 3.).ceil() as usize;
            for i in 0..pieces {
                let centre = a.lerp(b, (i as f32 + 0.5) / pieces as f32) + shift * 0.5;
                m.collide(
                    Vec3::new(centre.x, (floor + y) * 0.5, centre.y),
                    Vec3::new((b.x - a.x).abs() / pieces as f32, y - floor, bench),
                );
            }
        }
        // Each face has individually fitted polygonal blocks with alternating joints.
        if lod == Lod::Full {
            let d = b - a;
            let n = (d.length() / 3.1).ceil().max(1.) as usize;
            let out = d.perp().normalize_or_zero() * 1.32;
            for row in 0..3 {
                for k in 0..=n {
                    let s = if row % 2 == 0 { 0. } else { 0.5 };
                    let start = ((k as f32 - s) / n as f32).clamp(0., 1.);
                    let end = ((k as f32 + 1. - s) / n as f32).clamp(0., 1.);
                    if end - start < 0.01 {
                        continue;
                    }
                    let aa = a + d * start;
                    let bb = a + d * end;
                    let bot = base + level * row as f32 / 3. + 0.05;
                    let top = bot + level / 3. - 0.1;
                    let piece = m.part(jitter([147, 142, 127], (k * 11 + row * 5) as u32, 8));
                    for sign in [-1., 1.] {
                        let v = |q: Vec2, h: f32| Vec3::new(q.x, h, q.y);
                        let corner = out * sign;
                        face(
                            piece,
                            &[
                                v(aa + corner + d * 0.006, bot),
                                v(bb + corner - d * 0.014, bot),
                                v(bb + corner - d * 0.003, top - 0.22),
                                v(bb + corner - d * 0.015, top),
                                v(aa + corner + d * 0.016, top),
                            ],
                            Vec3::new(corner.x, 0., corner.y),
                        );
                    }
                }
            }
        }
    };
    for (i, path) in paths.iter().enumerate() {
        for w in path.windows(2) {
            let a = Vec2::from_array(w[0]);
            let b = Vec2::from_array(w[1]);
            let (rise, bench) = match i {
                0 => (0., 11.5),
                1 => (10., 16.),
                _ => (0., 0.),
            };
            wall(a, b, if i == 0 { 6.8 } else { 5.3 }, rise, bench);
            if i == 0 {
                let shift = Vec2::new(0., 11.5);
                wall(a + shift, b + shift, 5.7, 5.9, 12.);
            }
        }
    }
    let p = Vec2::new(-84.7, 39.);
    let floor = at(p) + 12.;
    // The tower stands on the faced upper terrace above the three zigzags.
    round(
        m,
        [117, 127, 75],
        p,
        &[(24., at(p) - 0.2), (17., floor)],
        24,
    );
    let h = if phase == "inca" { 12.0 } else { 1.25 };
    // The surviving concentric foundation belongs to a rounded summit tower.
    for radius in [5.5, 8.2, 12.2] {
        for i in 0..24 {
            let side = |j: usize| p + Vec2::from_angle(TAU * j as f32 / 24.) * radius;
            segment(
                m,
                [148, 140, 118],
                side(i),
                side(i + 1),
                floor - 0.2,
                floor + h,
                0.9,
            );
        }
    }
    Some(())
}

#[derive(Deserialize)]
struct ShrinePlan {
    main: Vec<[f32; 2]>,
    outer: Vec<[f32; 2]>,
}
fn prambanan(m: &mut Model, phase: &str, lod: Lod) -> Option<()> {
    let plan: ShrinePlan = serde_json::from_str(include_str!(
        "../../assets/landmarks/prambanan-shrines.json"
    ))
    .ok()?;
    // Two concentric, cardinal courts surround the six central temples. Four
    // breaks in each enclosure give the shrine rows a clear approach.
    let ruined = phase == "ruin";
    block(
        m,
        if ruined {
            [147, 141, 119]
        } else {
            [163, 155, 134]
        },
        Vec2::ZERO,
        0.,
        1.25,
        Vec2::splat(110.),
    );
    for r in [55., 111.] {
        for dir in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
            let tangent = dir.perp();
            for sign in [-1., 1.] {
                let side = tangent * sign;
                let near = dir * r + side * 3.8;
                let far = dir * r + side * r;
                let height = if ruined || (r > 100. && phase != "mataram") {
                    1.05
                } else if r < 100. {
                    3.55
                } else {
                    2.8
                };
                segment(m, ANDESITE, near, far, 0., height, 1.65);
                if r < 100. && !ruined {
                    taper(
                        m,
                        ANDESITE,
                        near,
                        1.25,
                        5.3,
                        Vec2::splat(3.2),
                        Vec2::splat(2.0),
                    );
                }
            }
        }
    }
    for sign in [-1., 1.] {
        // The pair of smaller Apit temples stands between the two rows, by the north and south gates.
        let q = Vec2::new(-2., sign * 43.8);
        taper(m, ANDESITE, q, 1.25, 3.5, Vec2::splat(6.), Vec2::splat(5.4));
        if matches!(phase, "mataram" | "main") {
            block(m, ANDESITE, q, 3.5, 6.5, Vec2::splat(4.35));
            taper(
                m,
                ANDESITE,
                q,
                6.5,
                12.,
                Vec2::splat(4.7),
                Vec2::splat(0.65),
            );
        }
    }
    for pos in plan.outer {
        let p = Vec2::from_array(pos);
        let h = if phase == "mataram" { 5.8 } else { 1.4 };
        let plinth = (h * 0.38_f32).max(GROUND_TOP_M + 0.10);
        taper(
            m,
            ANDESITE,
            p,
            0.,
            plinth,
            Vec2::splat(6.1),
            Vec2::splat(5.8),
        );
        taper(
            m,
            ANDESITE,
            p,
            plinth,
            h,
            Vec2::splat(4.7),
            Vec2::splat(1.4),
        );
    }
    for (i, pos) in plan.main.into_iter().enumerate() {
        let p = Vec2::from_array(pos);
        let h = [47., 33., 33., 24., 22., 22.][i];
        let w = [32., 22., 22., 15., 14., 13.][i];
        let restored = match phase {
            "mataram" | "main" => true,
            "vishnu" => i < 3,
            "brahma" => i < 2,
            "shiva" => i == 0,
            _ => false,
        };
        taper(
            m,
            ANDESITE,
            p,
            0.,
            3.1,
            Vec2::splat(w),
            Vec2::splat(w - 1.5),
        );
        if !restored {
            taper(
                m,
                [123, 120, 107],
                p,
                3.1,
                4.7,
                Vec2::splat(w * 0.7),
                Vec2::splat(w * 0.43),
            );
            continue;
        }
        let front = if i < 3 { 1. } else { -1. };
        block(m, ANDESITE, p, 3.1, h * 0.40, Vec2::splat(w * 0.63));
        block(
            m,
            [52, 51, 44],
            p + Vec2::X * front * w * 0.317,
            4.2,
            h * 0.32,
            Vec2::new(0.15, w * 0.18),
        );
        for j in 0..6 {
            let y = h * (0.40 + j as f32 * 0.085);
            let wide = w * (0.75 - j as f32 * 0.092);
            taper(
                m,
                jitter(ANDESITE, j, 4),
                p,
                y,
                y + h * 0.085,
                Vec2::splat(wide),
                Vec2::splat(wide * 0.77),
            );
            if lod != Lod::Far && j < 3 {
                for x in [-1., 1.] {
                    for z in [-1., 1.] {
                        let q = p + Vec2::new(x, z) * wide * 0.41;
                        round(
                            m,
                            ANDESITE,
                            q,
                            &[
                                (wide * 0.08, y),
                                (wide * 0.066, y + h * 0.052),
                                (0.2, y + h * 0.10),
                            ],
                            8,
                        );
                    }
                }
            }
        }
        round(
            m,
            ANDESITE,
            p,
            &[(w * 0.095, h * 0.91), (w * 0.060, h * 0.96), (0.12, h)],
            8,
        );
        for j in 0..6 {
            let q = p + Vec2::X * front * (w * 0.55 - j as f32 * 0.50);
            block(
                m,
                ANDESITE,
                q,
                0.,
                0.7 + j as f32 * 0.49,
                Vec2::new(0.52, w * 0.17),
            );
        }
    }
    Some(())
}

pub fn build(params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let mut m = Model::default();
    let phase = text(params, "phase")?;
    match text(params, "site")? {
        "sultan-ahmed-mosque" => blue_mosque(&mut m, phase, lod),
        "qin-mausoleum" => qin(&mut m, phase, lod),
        "harmandir-sahib" => {
            // The mapped plan uses east/south metres. Align it with the tank's own footprint.
            let mut plan = Model::default();
            golden_temple(&mut plan, phase, lod)?;
            m.extend_turned(plan, Vec2::ZERO, -33f32.to_radians());
        }
        "great-mosque-djenne" => djenne(&mut m, phase, lod),
        "sacsayhuaman" => inca_walls(
            &mut m,
            phase,
            lod,
            params
                .get("ground_grid_m")
                .map(|v| serde_json::from_value(v.clone()))
                .transpose()
                .ok()?,
        )?,
        "prambanan" => prambanan(&mut m, phase, lod)?,
        _ => return None,
    }
    m.batch_flat_parts();
    Some(m)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn model(site: &str, phase: &str) -> Model {
        build(
            json!({"site":site,"phase":phase}).as_object().unwrap(),
            Lod::Full,
        )
        .unwrap()
    }

    fn occupied(m: &Model, p: Vec3) -> bool {
        m.colliders
            .iter()
            .any(|c| (p - c.centre).abs().cmple(c.half).all())
    }

    #[test]
    fn the_court_and_the_fountain_stand_apart_from_the_prayer_hall() {
        let m = model("sultan-ahmed-mosque", "complete");
        assert!(occupied(&m, Vec3::new(60.8, 40., -31.)));
        assert!(!occupied(&m, Vec3::new(-20., 4., 12.)));
        assert!(!occupied(
            &model("sultan-ahmed-mosque", "foundation"),
            Vec3::new(60.8, 40., -31.)
        ));
    }

    #[test]
    fn the_three_trimurti_temples_reappear_independently() {
        let plan: ShrinePlan = serde_json::from_str(include_str!(
            "../../assets/landmarks/prambanan-shrines.json"
        ))
        .unwrap();
        for (phase, count) in [("ruin", 0), ("shiva", 1), ("brahma", 2), ("vishnu", 3)] {
            let m = model("prambanan", phase);
            for (i, p) in plan.main.iter().take(3).enumerate() {
                assert_eq!(
                    occupied(&m, Vec3::new(p[0], 15., p[1])),
                    i < count,
                    "{phase} shrine {i}"
                );
            }
        }
    }
}
