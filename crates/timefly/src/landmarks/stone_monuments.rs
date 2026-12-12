//! Monument geometry for the Roman arcade, domed sanctuaries, French cathedral and prehistoric sites.
use super::castles::{Colour, GOLD, PALE, WHITE, block, round, segment, taper};
use super::historic_sanctuaries::{dome, sides};
use super::models::{Lod, Model, jitter, num, text};
use super::pagan::GroundGrid;
use super::parts::{face, slab};
use super::river_temples::section;
use bevy::prelude::*;
use serde_json::{Map, Value};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const LEAD: Colour = [104, 114, 125];
const BRICK: Colour = [162, 122, 97];
const GRASS: Colour = [109, 126, 73];
const GRANITE: Colour = [161, 150, 130];
const WINDOW: Colour = [61, 71, 78];

/// Closed wedge between two rings. Each end profile gives radius and elevation along its perimeter.
fn wedge(m: &mut Model, c: Colour, p: Vec2, angles: [f32; 2], profile: &[(f32, f32)]) {
    let at = |t: f32, (r, y): (f32, f32)| Vec3::new(p.x + r * t.cos(), y, p.y + r * t.sin());
    let [a, b] = angles;
    let mid = profile.iter().map(|&(r, y)| Vec2::new(r, y)).sum::<Vec2>() / profile.len() as f32;
    let radial = Vec2::from_angle((a + b) * 0.5);
    let body = m.part(c);
    for (t, sign) in [(a, -1.), (b, 1.)] {
        let dir = Vec2::from_angle(t).perp() * sign;
        face(
            body,
            &profile.iter().map(|&q| at(t, q)).collect::<Vec<_>>(),
            Vec3::new(dir.x, 0., dir.y),
        );
    }
    for (&u, &v) in profile.iter().zip(profile.iter().cycle().skip(1)) {
        let n = Vec2::new((u.0 + v.0) * 0.5, (u.1 + v.1) * 0.5) - mid;
        face(
            body,
            &[at(a, u), at(b, u), at(b, v), at(a, v)],
            Vec3::new(n.x * radial.x, n.y, n.x * radial.y),
        );
    }
}

/// Gabled roof running along x. Thin transverse colliders follow both roof pitches.
fn roof(m: &mut Model, c: Colour, x: [f32; 2], width: f32, eaves: f32, ridge: f32) {
    slab(
        m.part(c),
        x[0],
        x[1],
        &[
            Vec2::new(-width * 0.5, eaves),
            Vec2::new(0., ridge),
            Vec2::new(width * 0.5, eaves),
        ],
    );
    let strip = width / 10.;
    for i in 0..10 {
        // The two central strips must share the ridge even after f32 rounding.
        let z = (i as f32 - 4.5) * strip;
        let top = eaves + (ridge - eaves) * (1. - (2. * z / width).abs());
        m.collide(
            Vec3::new((x[0] + x[1]) * 0.5, (top + eaves) * 0.5, z),
            Vec3::new(x[1] - x[0], top - eaves, strip),
        );
    }
}

fn pantheon(m: &mut Model, phase: &str, lod: Lod) {
    let ancient = matches!(phase, "agrippa" | "burnt");
    let burnt = phase == "burnt";
    let portico = if ancient { 26. } else { 32. };
    block(
        m,
        PALE,
        Vec2::new(25., 0.),
        0.,
        1.1,
        Vec2::new(29., portico + 1.),
    );
    for (row, cols) in [(0, 8), (1, 4), (2, 4)] {
        for j in 0..cols {
            let z = if cols == 8 {
                (j as f32 - 3.5) * 4.15
            } else {
                [-14.5, -6.2, 6.2, 14.5][j]
            };
            let p = Vec2::new(38. - row as f32 * 6.2, z * portico / 32.);
            let h = if burnt {
                4. + (j % 3) as f32 * 1.6
            } else {
                14.6
            };
            round(
                m,
                GRANITE,
                p,
                &[(0.94, 1.1), (0.89, 1.8), (0.70, h - 0.7), (1.04, h)],
                10,
            );
        }
    }
    if !burnt {
        block(
            m,
            PALE,
            Vec2::new(25.1, 0.),
            14.6,
            16.8,
            Vec2::new(28.3, portico + 1.2),
        );
        roof(m, LEAD, [10.9, 39.3], portico + 1.5, 16.8, 21.);
        slab(
            m.part(PALE),
            39.3,
            39.6,
            &[
                Vec2::new(-portico * 0.5, 16.8),
                Vec2::new(0., 20.8),
                Vec2::new(portico * 0.5, 16.8),
            ],
        );
    }
    let p = Vec2::new(-6.4, -2.);
    if ancient {
        block(
            m,
            BRICK,
            p,
            0.,
            if burnt { 3.1 } else { 12.5 },
            Vec2::new(33., 28.),
        );
        if !burnt {
            roof(m, [148, 111, 91], [-23., 10.3], 29., 12.5, 17.4);
        }
        return;
    }
    let n = sides(lod) * 2;
    // The Pantheon's entrance is in the north wall facing the portico.
    for i in 0..n {
        let a = (i as f32 - 0.5) * TAU / n as f32;
        let b = a + TAU / n as f32;
        let in_door = ((a + b) * 0.5).cos() > 0.983;
        let lo = if in_door { 9. } else { 0. };
        wedge(
            m,
            BRICK,
            p,
            [a, b],
            &[(21.6, lo), (26., lo), (26., 22.), (21.6, 22.)],
        );
        let q = p + Vec2::from_angle((a + b) * 0.5) * 23.8;
        let tangent = Vec2::from_angle((a + b) * 0.5).perp().abs();
        let size = tangent * (TAU * 23.8 / n as f32) + Vec2::from_angle((a + b) * 0.5).abs() * 4.4;
        m.collide(
            Vec3::new(q.x, (22. + lo) * 0.5, q.y),
            Vec3::new(size.x, 22. - lo, size.y),
        );
        // The annular concrete dome terminates at a 8.9-m opening.
        for j in 0..8 {
            let angle = |k: usize| (k as f32 / 8.) * (4.45f32 / 21.6).acos();
            let inner = |k: usize| (21.6 * angle(k).cos(), 21.6 + 21.6 * angle(k).sin());
            let outer = |k: usize| {
                let (r, y) = inner(k);
                (r + 2.6 * (1. - k as f32 / 8.), y + 1.5 - k as f32 * 0.1)
            };
            wedge(
                m,
                if j < 2 { BRICK } else { LEAD },
                p,
                [a, b],
                &[inner(j), outer(j), outer(j + 1), inner(j + 1)],
            );
            let (r0, h0) = outer(j);
            let (r1, h1) = inner(j + 1);
            let dir = Vec2::from_angle((a + b) * 0.5);
            let d = dir.abs() * (r0 - r1) + dir.perp().abs() * ((r0 + r1) * 0.5 * TAU / n as f32);
            let q = p + dir * (r0 + r1) * 0.5;
            m.collide(
                Vec3::new(q.x, (h0 + h1) * 0.5, q.y),
                Vec3::new(d.x, (h1 - h0).abs().max(1.0), d.y),
            );
        }
    }
    if phase == "church" {
        block(m, PALE, Vec2::new(30., 0.), 19., 22.7, Vec2::splat(0.34));
        block(m, PALE, Vec2::new(30., 0.), 21.5, 21.9, Vec2::new(0.4, 1.9));
    }
}

fn rose(m: &mut Model, x: f32, z: f32, h: f32, r: f32) {
    for (radius, offset, c) in [(r, 0., PALE), (r * 0.84, 0.12, [55, 69, 91])] {
        let profile: Vec<_> = (0..18)
            .map(|j| Vec2::new(z, h) + radius * Vec2::from_angle(j as f32 * TAU / 18.))
            .collect();
        slab(m.part(c), x - offset - 0.14, x - offset, &profile);
    }
    for j in 0..8 {
        let a = TAU * j as f32 / 8.;
        let u = Vec2::from_angle(a) * r * 0.8;
        let v = Vec2::from_angle(a).perp() * 0.09;
        let p = Vec2::new(z, h);
        slab(
            m.part(PALE),
            x - 0.31,
            x - 0.2,
            &[p - v, p + u - v, p + u + v, p + v],
        );
    }
}

fn notre_dame(m: &mut Model, phase: &str, lod: Lod) {
    let early = phase == "choir";
    let fire = phase == "fire";
    let start = if early { 14. } else { -56. };
    for side in [-1., 1.] {
        block(
            m,
            PALE,
            Vec2::new((start + 42.) * 0.5, side * 10.),
            0.,
            if early { 12. } else { 32. },
            Vec2::new(42. - start, 1.8),
        );
        block(
            m,
            PALE,
            Vec2::new((start + 43.) * 0.5, side * 16.7),
            0.,
            if early { 6. } else { 17.5 },
            Vec2::new(43. - start, 2.5),
        );
        if !early {
            block(
                m,
                LEAD,
                Vec2::new(-7., side * 13.5),
                17.2,
                18.6,
                Vec2::new(97., 7.1),
            );
            for i in 0..10 {
                let x = -47. + i as f32 * 9.6;
                block(
                    m,
                    PALE,
                    Vec2::new(x, side * 21.8),
                    0.,
                    16.8,
                    Vec2::new(2., 2.3),
                );
                let zz = |j: f32| side * (10.5 + j * 11.2);
                let points = [
                    Vec2::new(zz(0.), 30.),
                    Vec2::new(zz(0.), 27.4),
                    Vec2::new(zz(0.55), 24.),
                    Vec2::new(zz(1.), 15.8),
                    Vec2::new(zz(1.), 19.3),
                    Vec2::new(zz(0.56), 26.7),
                ];
                slab(m.part(PALE), x - 0.85, x + 0.85, &points);
                for j in 0..4 {
                    let z = zz((j as f32 + 0.5) / 4.);
                    let y = 29. - (j as f32 + 0.5) * 2.7;
                    m.collide(Vec3::new(x, y, z), Vec3::new(1.7, 3.3, 3.0));
                }
                if lod != Lod::Far {
                    block(
                        m,
                        WINDOW,
                        Vec2::new(x + 3.8, side * 10.94),
                        21.5,
                        29.,
                        Vec2::new(3., 0.18),
                    );
                }
            }
        }
    }
    let apse = Vec2::new(40., 0.);
    let high = if early { 10. } else { 28. };
    round(
        m,
        PALE,
        apse,
        &[(16.5, 0.), (16.5, 16f32.min(high)), (10.5, high)],
        18,
    );
    if early {
        return;
    }
    round(m, LEAD, apse, &[(10.6, 28.), (0., 42.)], 18);
    block(m, PALE, Vec2::new(6., 0.), 0., 30.8, Vec2::new(16.4, 54.));
    if !fire {
        roof(m, LEAD, [-51., 41.], 22.4, 32., 44.);
        let mut trans = Model::default();
        roof(&mut trans, LEAD, [-21., 33.], 16.8, 30.8, 40.5);
        m.extend_turned(trans, Vec2::new(6., 0.), FRAC_PI_2);
    }
    block(m, PALE, Vec2::new(-56., 0.), 0., 39., Vec2::new(15., 40.5));
    for side in [-1., 1.] {
        let z = side * 12.9;
        block(
            m,
            PALE,
            Vec2::new(-55.6, z),
            39.,
            48.,
            Vec2::new(15.2, 13.8),
        );
        for ox in [-6., 6.] {
            for oz in [-5.7, 5.7] {
                block(
                    m,
                    PALE,
                    Vec2::new(-55.6 + ox, z + oz),
                    48.,
                    68.,
                    Vec2::new(3.2, 3.1),
                );
            }
        }
        block(
            m,
            PALE,
            Vec2::new(-55.6, z),
            65.,
            69.,
            Vec2::new(15.3, 14.2),
        );
        if lod != Lod::Far {
            for dz in [-2., 2.] {
                block(
                    m,
                    PALE,
                    Vec2::new(-62., z + dz),
                    48.,
                    65.,
                    Vec2::new(1.2, 0.9),
                );
            }
        }
    }
    for j in -1..=1 {
        let z = j as f32 * 12.;
        block(m, WINDOW, Vec2::new(-63.6, z), 0., 8.9, Vec2::new(0.22, 6.));
        slab(
            m.part(WINDOW),
            -63.74,
            -63.54,
            &[
                Vec2::new(z - 3., 8.9),
                Vec2::new(z, 12.4),
                Vec2::new(z + 3., 8.9),
            ],
        );
    }
    rose(m, -63.56, 0., 24.6, 5.3);
    if matches!(phase, "medieval" | "viollet" | "reopened") {
        let p = Vec2::new(6., 0.);
        let h = if phase == "medieval" { 73. } else { 96. };
        round(
            m,
            LEAD,
            p,
            &[
                (4.7, 40.),
                (3.5, 47.),
                (2.8, h * 0.68),
                (2.3, h * 0.73),
                (0.12, h),
            ],
            8,
        );
        for j in 0..8 {
            let q = p + Vec2::from_angle(j as f32 * TAU / 8.) * 3.7;
            round(m, LEAD, q, &[(0.5, 43.), (0.36, 51.), (0., 54.)], 5);
        }
    }
}

fn rock(m: &mut Model, phase: &str, lod: Lod) {
    let c = if phase == "umayyad" {
        [148, 131, 85]
    } else {
        [51, 112, 144]
    };
    let p = Vec2::ZERO;
    let steps = 8;
    for j in 0..steps {
        let a = (j as f32 - 0.5) * TAU / 8.;
        let b = a + TAU / 8.;
        let pos = |t: f32, r: f32| Vec2::from_angle(t) * r;
        wedge(
            m,
            PALE,
            p,
            [a, b],
            &[(0., 0.), (26.75, 0.), (26.75, 5.6), (0., 5.6)],
        );
        wedge(
            m,
            c,
            p,
            [a, b],
            &[(0., 5.6), (26.75, 5.6), (26.75, 11.), (0., 11.)],
        );
        wedge(
            m,
            LEAD,
            p,
            [a, b],
            &[(0., 11.), (27., 11.), (13.8, 16.), (0., 16.)],
        );
        let u = pos(a, 26.83);
        let v = pos(b, 26.83);
        let dir = (u + v).normalize();
        for k in 0..7 {
            let q = u.lerp(v, (k as f32 + 0.5) / 7.);
            let tang = (v - u).normalize();
            segment(
                m,
                if phase == "umayyad" {
                    [96, 89, 62]
                } else {
                    [56, 78, 95]
                },
                q - tang * 0.63,
                q + tang * 0.63,
                7.,
                9.1,
                0.18,
            );
        }
        if j % 2 == 0 {
            let q = dir * 28.;
            let edge = dir.perp();
            for s in [-1., 1.] {
                round(
                    m,
                    WHITE,
                    q + edge * (2.7 * s),
                    &[(0.54, 0.), (0.48, 5.5)],
                    8,
                );
            }
            segment(m, PALE, q - edge * 3.4, q + edge * 3.4, 5.5, 6.5, 4.);
        }
    }
    // Inscribed strips approximate the octagonal enclosure below the eaves.
    for j in -4..=4 {
        let z = j as f32 * 5.;
        let half = 24.7f32.min(34.9 - z.abs());
        m.collide(Vec3::new(0., 6., z), Vec3::new(half * 2., 12., 5.));
    }
    round(
        m,
        c,
        p,
        &[(12.7, 13.), (12.5, 20.8), (11.1, 21.8)],
        sides(lod),
    );
    dome(
        m,
        if phase == "gold" {
            GOLD
        } else if phase == "umayyad" {
            [176, 153, 87]
        } else {
            LEAD
        },
        p,
        21.6,
        11.1,
        12.7,
        sides(lod),
    );
    round(m, GOLD, p, &[(0.65, 34.), (0.27, 35.9), (0.05, 37.)], 8);
}

/// The mapped upper terrace opens the approach on all sides of the sanctuary.
fn rock_square(m: &mut Model, phase: &str, lod: Lod, grid: Option<&GroundGrid>) {
    #[derive(serde::Deserialize)]
    struct Square {
        triangles: Vec<[[f32; 2]; 3]>,
        gates: Vec<[[f32; 2]; 2]>,
        chain: [f32; 2],
        ascension: [f32; 2],
    }
    static SQUARE: std::sync::LazyLock<Square> = std::sync::LazyLock::new(|| {
        serde_json::from_str(include_str!("../../assets/landmarks/rock-square.json"))
            .expect("surveyed upper platform parses")
    });
    let at = |x: f32, z: f32| grid.map_or(0., |g| g.at(x, z));
    for t in &SQUARE.triangles {
        super::parts::paved_surface(m, [188, 178, 151], *t, 0.13, &at);
    }
    let p = Vec2::from_array(SQUARE.chain);
    let y = at(p.x, p.y);
    for (count, r, top) in [(11, 6.15, 4.1), (6, 3.1, 6.7)] {
        for i in 0..count {
            let q = p + Vec2::from_angle(TAU * i as f32 / count as f32) * r;
            round(
                m,
                PALE,
                q,
                &[
                    (0.43, y),
                    (0.30, y + 0.6),
                    (0.27, y + top - 0.35),
                    (0.45, y + top),
                ],
                8,
            );
        }
    }
    round(
        m,
        LEAD,
        p,
        &[(6.9, y + 4.), (6.8, y + 4.7), (3.5, y + 6.65)],
        11,
    );
    round(m, [78, 130, 144], p, &[(3.5, y + 6.6), (3.3, y + 7.7)], 6);
    dome(m, LEAD, p, y + 7.7, 3.4, 3., sides(lod));
    if phase == "arcades" {
        let p = Vec2::from_array(SQUARE.ascension);
        let y = at(p.x, p.y);
        round(m, PALE, p, &[(3.6, y), (3.6, y + 4.7), (3., y + 5.35)], 8);
        dome(m, LEAD, p, y + 5.35, 3., 2.6, 16);
        for [a, b] in &SQUARE.gates {
            let a = Vec2::from_array(*a);
            let b = Vec2::from_array(*b);
            let dir = b - a;
            let n = (dir.length() / 3.6).round().max(2.) as usize;
            let mid = (a + b) * 0.5;
            let y = at(mid.x, mid.y);
            segment(m, PALE, a, b, y + 5.2, y + 5.85, 0.9);
            for i in 0..=n {
                let q = a.lerp(b, i as f32 / n as f32);
                round(
                    m,
                    PALE,
                    q,
                    &[
                        (0.48, at(q.x, q.y) - 0.2),
                        (0.32, y + 4.85),
                        (0.63, y + 5.26),
                    ],
                    8,
                );
            }
        }
    }
}

fn menhirs(
    m: &mut Model,
    params: &Map<String, Value>,
    lod: Lod,
    grid: Option<&GroundGrid>,
) -> Option<()> {
    use std::collections::BTreeMap;
    use std::sync::LazyLock;
    static FIELDS: LazyLock<BTreeMap<String, Vec<[f32; 2]>>> = LazyLock::new(|| {
        serde_json::from_str(include_str!("../../assets/landmarks/carnac-menhirs.json"))
            .expect("mapped Carnac fields parse")
    });
    let points = FIELDS.get(text(params, "field")?)?;
    let (west, east) = (points.first()?[0], points.last()?[0]);
    for (i, &[x, z]) in points.iter().enumerate() {
        let p = Vec2::new(x, z);
        let floor = grid.map_or(0., |g| g.at(x, z));
        let seed = (i as u32).wrapping_mul(2_654_435_761);
        let t = ((x - west) / (east - west).max(1.)).clamp(0., 1.);
        let noise = ((seed >> 12) % 101) as f32 * 0.01;
        let h = 0.64 + (1. - t) * (1. - t) * (1.8 + noise * 1.8) + noise * 0.9;
        let r = h * 0.21 + 0.23;
        let n = if lod == Lod::Far { 4 } else { 5 };
        let turn = (seed % 24) as f32 * 0.27;
        let lean = Vec2::from_angle(turn) * h * 0.09;
        let ring = |k: usize, height: f32, scale: f32, tilt: Vec2| {
            let a = turn + TAU * k as f32 / n as f32;
            let d = Vec2::from_angle(a) * r * scale;
            Vec3::new(
                p.x + d.x + tilt.x,
                floor + height,
                p.y + d.y * 0.74 + tilt.y,
            )
        };
        let c = jitter([154, 150, 128], seed, 8);
        let body = m.part(c);
        for (y0, y1, s0, s1, l0, l1) in [
            (-0.18, h * 0.63, 1., 0.84, Vec2::ZERO, lean * 0.4),
            (h * 0.63, h, 0.84, 0.27, lean * 0.4, lean),
        ] {
            for k in 0..n {
                let a = ring(k, y0, s0, l0);
                let b = ring((k + 1) % n, y0, s0, l0);
                let u = ring(k, y1, s1, l1);
                let v = ring((k + 1) % n, y1, s1, l1);
                face(
                    body,
                    &[a, b, v, u],
                    Vec3::new((a.x + b.x) * 0.5 - x, 0., (a.z + b.z) * 0.5 - z),
                );
            }
        }
        face(
            body,
            &(0..n).map(|k| ring(k, h, 0.27, lean)).collect::<Vec<_>>(),
            Vec3::Y,
        );
        face(
            body,
            &(0..n)
                .map(|k| ring(k, -0.18, 1., Vec2::ZERO))
                .collect::<Vec<_>>(),
            Vec3::NEG_Y,
        );
        m.collide(
            Vec3::new(x, floor + h * 0.5, z),
            Vec3::new(r * 1.65, h, r * 1.35),
        );
    }
    Some(())
}

fn newgrange(m: &mut Model, phase: &str, lod: Lod) {
    let open = phase != "overgrown";
    let quartz = phase == "quartz";
    let n = if lod == Lod::Full { 96 } else { 64 };
    // The entry is in the southeast side. The low roofbox sits directly over its lintel.
    for i in 0..n {
        let a = (i as f32 - 0.5) * TAU / n as f32;
        let b = a + TAU / n as f32;
        let dir = Vec2::from_angle((a + b) * 0.5);
        let entrance = dir.x > 0.997 && open;
        let wall: f32 = if quartz && dir.x > 0.52 {
            4.2
        } else if open {
            2.8
        } else {
            1.2
        };
        let lo = if entrance { 3.45 } else { 0. };
        let outer = if quartz { 39.5 } else { 41. };
        wedge(
            m,
            GRASS,
            Vec2::ZERO,
            [a, b],
            &[
                (17., lo),
                (outer, lo),
                (outer, wall.max(lo + 0.15)),
                (31., 7.1),
                (17., 10.),
            ],
        );
        if quartz && dir.x > 0.52 && !entrance {
            wedge(
                m,
                [222, 218, 199],
                Vec2::ZERO,
                [a, b],
                &[(39.35, 1.1), (40.1, 1.1), (40.1, wall), (39.35, wall)],
            );
        }
        for (r, bot, top, width) in [(23.8, lo, 9., 13.6), (35.8, lo, wall + 1.0, 10.3)] {
            let q = dir * r;
            let size = dir.abs() * width + dir.perp().abs() * (r * TAU / n as f32);
            m.collide(
                Vec3::new(q.x, (bot + top) * 0.5, q.y),
                Vec3::new(size.x, (top - bot).max(0.1), size.y),
            );
        }
    }
    round(
        m,
        GRASS,
        Vec2::ZERO,
        &[(17.1, 0.), (17.1, 10.), (6.8, 10.9), (0., 11.)],
        sides(lod),
    );
    for i in 0..97 {
        let a = (i as f32 + 0.5) * TAU / 97.;
        if open && a.cos() > 0.998 {
            continue;
        }
        let p = Vec2::from_angle(a) * 40.9;
        let width = if i % 5 == 0 { 1.65 } else { 1.3 };
        let h = if open { 1.42 } else { 0.74 };
        let mut stone = Model::default();
        taper(
            &mut stone,
            jitter(GRANITE, i, 8),
            p,
            0.,
            h,
            Vec2::new(width, 2.45),
            Vec2::new(width * 0.8, 2.15),
        );
        m.extend_turned(stone, p, a);
    }
    if open {
        for z in [-1.45, 1.45] {
            block(m, GRANITE, Vec2::new(32.2, z), 0., 3.5, Vec2::new(21., 0.8));
        }
        block(
            m,
            GRANITE,
            Vec2::new(32.7, 0.),
            2.13,
            2.66,
            Vec2::new(20.9, 3.4),
        );
        block(
            m,
            GRANITE,
            Vec2::new(42., 0.),
            3.20,
            3.68,
            Vec2::new(1.7, 3.5),
        );
        block(
            m,
            GRANITE,
            Vec2::new(44.1, 0.),
            0.,
            0.95,
            Vec2::new(1.2, 3.3),
        );
    }
}

/// The visitor enclosure and access routes follow the drawn terrain outside the cairn.
/// The traced meadow has a separate perimeter from the archaeological footprint.
#[derive(serde::Deserialize)]
struct NewgrangeGrounds {
    turf: Vec<[[f32; 2]; 3]>,
    gravel: Vec<[[f32; 2]; 3]>,
    shelter: [[f32; 2]; 4],
}
static NEWGRANGE_GROUNDS: std::sync::LazyLock<NewgrangeGrounds> = std::sync::LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../assets/landmarks/newgrange-grounds.json"
    ))
    .expect("surveyed Newgrange grounds parse")
});

fn newgrange_grounds(m: &mut Model, grid: Option<&GroundGrid>) {
    let plan = &*NEWGRANGE_GROUNDS;
    let at = |x: f32, z: f32| grid.map_or(0., |g| g.at(x, z));
    // Ground-grid samples sit EMBED_M below the rendered terrain. Both surfaces
    // must clear it, otherwise the procedural agricultural tracks show through.
    for (triangles, colour) in [
        (&plan.turf, [109, 132, 74]),
        (&plan.gravel, [177, 166, 144]),
    ] {
        for &tri in triangles {
            super::parts::paved_surface(m, colour, tri, 0.52, &at);
        }
    }
    let [a, b, c, d] = plan.shelter.map(Vec2::from_array);
    let mid = (a + b + c + d) * 0.25;
    let ground = at(mid.x, mid.y);
    let left = (a + d) * 0.5;
    let right = (b + c) * 0.5;
    let width = a.distance(d);
    segment(m, [94, 110, 78], left, right, ground, ground + 2.8, width);
    segment(
        m,
        [77, 89, 75],
        left,
        right,
        ground + 2.8,
        ground + 3.2,
        width + 0.4,
    );
}

fn arcade(m: &mut Model, x: f32, bay: f32, lower: f32, top: f32, depth: f32, lod: Lod) {
    let h = top - lower;
    let r = (bay * 0.41).min(h * 0.62);
    let spring = top - r - 0.73;
    let pier = (bay - 2. * r) * 0.5;
    for sign in [-1., 1.] {
        block(
            m,
            GRANITE,
            Vec2::new(x + sign * (bay - pier) * 0.5, 0.),
            lower,
            top,
            Vec2::new(pier, depth),
        );
    }
    let pieces = if lod == Lod::Full { 10 } else { 6 };
    for i in 0..pieces {
        let p = |j: usize| {
            let a = PI * j as f32 / pieces as f32;
            Vec2::new(x + r * a.cos(), spring + r * a.sin())
        };
        let a = p(i);
        let b = p(i + 1);
        section(
            m,
            jitter(GRANITE, i as u32, 4),
            &[a, b, Vec2::new(b.x, top), Vec2::new(a.x, top)],
            -depth / 2.,
            depth / 2.,
        );
        let base = (a.y + b.y) * 0.5;
        m.collide(
            Vec3::new((a.x + b.x) * 0.5, (top + base) * 0.5, 0.),
            Vec3::new(a.x - b.x, top - base, depth),
        );
    }
}

fn segovia(
    m: &mut Model,
    params: &Map<String, Value>,
    lod: Lod,
    grid: Option<&GroundGrid>,
) -> Option<()> {
    let len = num(params, "length")?;
    let bays = num(params, "bays")? as usize;
    let left = num(params, "start_height")?;
    let right = num(params, "end_height")?;
    let bay = len / bays as f32;
    let double = num(params, "orders")? == 2.;
    for i in 0..bays {
        let t = (i as f32 + 0.5) / bays as f32;
        let x = (t - 0.5) * len;
        let floor = grid.map_or(0., |g| g.at(x, 0.));
        let h = left + (right - left) * t;
        let deck = floor + h - 0.85;
        if double {
            let mid = deck - 7.2;
            arcade(m, x, bay, floor - 0.3, mid, 3.5, lod);
            block(
                m,
                PALE,
                Vec2::new(x, 0.),
                mid,
                mid + 0.36,
                Vec2::new(bay, 3.7),
            );
            arcade(m, x, bay, mid + 0.36, deck, 2.7, lod);
        } else {
            arcade(m, x, bay, floor - 0.3, deck, 2.9, lod);
        }
        block(
            m,
            GRANITE,
            Vec2::new(x, 0.),
            deck,
            deck + 0.4,
            Vec2::new(bay, 2.65),
        );
        for z in [-1.06, 1.06] {
            block(
                m,
                PALE,
                Vec2::new(x, z),
                deck + 0.4,
                deck + 0.85,
                Vec2::new(bay, 0.36),
            );
        }
        if i == 0 && text(params, "phase") == Some("statue") {
            let p = Vec2::new(x - bay * 0.48, 1.8);
            block(m, WINDOW, p, deck - 3.8, deck - 0.8, Vec2::new(1.25, 0.24));
            round(
                m,
                PALE,
                p + Vec2::Y * 0.19,
                &[(0.43, deck - 3.8), (0.24, deck - 2.1), (0.22, deck - 1.6)],
                8,
            );
        }
    }
    Some(())
}

pub fn build(params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let site = text(params, "site")?;
    let phase = text(params, "phase")?;
    let grid: Option<GroundGrid> = params
        .get("ground_grid_m")
        .map(|v| serde_json::from_value(v.clone()))
        .transpose()
        .ok()?;
    let mut m = Model::default();
    match site {
        "pantheon-rome" => pantheon(&mut m, phase, lod),
        "notre-dame-paris" => notre_dame(&mut m, phase, lod),
        "dome-of-the-rock" => rock(&mut m, phase, lod),
        "rock-square" => rock_square(&mut m, phase, lod, grid.as_ref()),
        "carnac" => menhirs(&mut m, params, lod, grid.as_ref())?,
        "newgrange" => newgrange(&mut m, phase, lod),
        "newgrange-grounds" => newgrange_grounds(&mut m, grid.as_ref()),
        "segovia" => segovia(&mut m, params, lod, grid.as_ref())?,
        _ => return None,
    }
    m.batch_flat_parts();
    Some(m)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn hit(m: &Model, v: Vec3) -> bool {
        m.colliders
            .iter()
            .any(|c| (v - c.centre).abs().cmple(c.half).all())
    }

    #[test]
    fn the_pantheon_has_an_oculus_and_a_door_below_its_portico() {
        let mut m = Model::default();
        pantheon(&mut m, "hadrian", Lod::Full);
        assert!(!hit(&m, Vec3::new(-6.4, 43., -2.)));
        assert!(!hit(&m, Vec3::new(17., 4., -2.)));
        assert!(hit(&m, Vec3::new(-6.4, 9., 21.8)));
    }

    #[test]
    fn the_fire_takes_the_paris_spire_and_roof_leaving_the_west_towers() {
        for (phase, roof_present) in [("viollet", true), ("fire", false), ("reopened", true)] {
            let mut m = Model::default();
            notre_dame(&mut m, phase, Lod::Mid);
            assert_eq!(hit(&m, Vec3::new(6., 75., 0.)), roof_present);
            assert_eq!(hit(&m, Vec3::new(-25., 37., 0.)), roof_present);
            assert!(hit(&m, Vec3::new(-55.6, 67., 12.9)));
        }
    }

    #[test]
    fn newgrange_visitor_gravel_follows_the_surveyed_meadow_paths() {
        let covered = |tris: &[[[f32; 2]; 3]], point: [f32; 2]| {
            let p = Vec2::from_array(point);
            tris.iter().any(|t| {
                let [a, b, c] = t.map(Vec2::from_array);
                let signs = [(a, b), (b, c), (c, a)].map(|(a, b)| (b - a).perp_dot(p - a));
                signs.iter().all(|s| *s >= -0.001) || signs.iter().all(|s| *s <= 0.001)
            })
        };
        let plan = &*NEWGRANGE_GROUNDS;
        // Surveyed waypoints on the access lane, front spur and kerb circuit.
        for p in [[7.6, 92.9], [40.8, 14.9], [-46.3, -7.4]] {
            assert!(covered(&plan.gravel, p));
            assert!(!covered(&plan.turf, p));
        }
        for p in [[70., 0.], [80., 50.]] {
            assert!(covered(&plan.turf, p));
            assert!(!covered(&plan.gravel, p));
        }
        for p in [[0., 0.], [-60., 80.]] {
            assert!(!covered(&plan.turf, p) && !covered(&plan.gravel, p));
        }
    }

    #[test]
    fn azoguejo_leaves_both_orders_of_arches_open() {
        let mut m = Model::default();
        for (base, top) in [(0., 17.), (17., 26.)] {
            arcade(&mut m, 0., 6.35, base, top, 3., Lod::Full);
            assert!(!hit(&m, Vec3::new(0., base + 1., 0.)));
            assert!(hit(&m, Vec3::new(3.05, base + 1., 0.)));
        }
    }
}
