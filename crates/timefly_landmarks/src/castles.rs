//! Rock-hewn churches, fortified halls and their courts. All dimensions are metres.
//! Each court, keep, tower or curtain has its own ground seat on sloping sites.
use super::models::{Lod, Model};
use super::parts::{battered, face, lathe_caps, lathe_sides, solid};
use crate::prelude::*;
use std::f32::consts::TAU;
use timefly_core::landmarks::params::sites::FortifiedHall;

pub(super) type Colour = [u8; 3];
pub(super) const STONE: Colour = [154, 144, 123];
pub(super) const PALE: Colour = [224, 215, 184];
pub(super) const WHITE: Colour = [226, 222, 203];
pub(super) const TILE: Colour = [58, 68, 77];
pub(super) const RED: Colour = [157, 65, 45];
pub(super) const GOLD: Colour = [229, 178, 65];
const BLUE: Colour = [46, 86, 137];
const DARK: Colour = [61, 50, 44];

pub(super) fn block(m: &mut Model, c: Colour, p: Vec2, base: f32, top: f32, size: Vec2) {
    solid(
        m,
        c,
        Vec3::new(p.x, (base + top) * 0.5, p.y),
        Vec3::new(size.x, top - base, size.y),
    );
}
pub(super) fn taper(
    m: &mut Model,
    c: Colour,
    p: Vec2,
    base: f32,
    top: f32,
    wide: Vec2,
    narrow: Vec2,
) {
    battered(m, c, p, (base, wide), (top, narrow));
}
/// Fit collision to each band; one tall bounding box would block approach to a finial.
/// The sharpest bend (radians) in a turned profile that is still shaded round.
const SMOOTH_BEND: f32 = 0.7;
pub(super) fn round(m: &mut Model, c: Colour, p: Vec2, profile: &[(f32, f32)], n: usize) {
    // Up to eight sides is an octagon (or a far view) and keeps its faces. More make a round
    // solid: shade each run of its profile round. A bend sharper than a dome's own facets (an eave, a
    // cornice, a cone on its drum) starts a new run and stays crisp.
    let climb = |i: usize| {
        let [(a, lo), (b, hi)] = [profile[i], profile[i + 1]];
        (hi - lo).atan2(b - a)
    };
    let round = n > 8;
    let mut start = 0;
    for i in 1..profile.len() {
        if i + 1 == profile.len() || (climb(i) - climb(i - 1)).abs() > SMOOTH_BEND {
            let side = if round { m.round_part(c) } else { m.part(c) };
            lathe_sides(side, p, &profile[start..=i], n, 0.);
            start = i;
        }
    }
    lathe_caps(m.part(c), p, profile, n, 0.);
    for band in profile.windows(2) {
        let [(a, lo), (b, hi)] = [band[0], band[1]];
        if hi > lo {
            let r = (a + b) * 0.5;
            for strip in 0..5 {
                let offset = (strip as f32 - 2.) * 0.4 * r;
                let half = (r * r - offset * offset).max(0.).sqrt();
                m.collide(
                    Vec3::new(p.x + offset, (hi + lo) * 0.5, p.y),
                    Vec3::new(0.4 * r, hi - lo, 2. * half),
                );
            }
        }
    }
}
pub(super) fn segment(m: &mut Model, c: Colour, a: Vec2, b: Vec2, lo: f32, hi: f32, width: f32) {
    let delta = b - a;
    let pieces = (delta.length() / 12.).ceil().max(1.) as usize;
    let mut straight = Model::default();
    let mid = (a + b) * 0.5;
    for i in 0..pieces {
        let x = delta.length() * ((i as f32 + 0.5) / pieces as f32 - 0.5);
        block(
            &mut straight,
            c,
            mid + Vec2::X * x,
            lo,
            hi,
            Vec2::new(delta.length() / pieces as f32, width),
        );
    }
    m.extend_turned(straight, mid, delta.y.atan2(delta.x));
}
fn battlements(m: &mut Model, lod: Lod, c: Colour, p: Vec2, half: Vec2, y: f32) {
    if lod != Lod::Full {
        return;
    }
    for (size, side) in [(half.x, Vec2::X), (half.y, Vec2::Y)] {
        let normal = Vec2::ONE - side;
        let n = (size / 2.).ceil() as usize;
        for i in 0..n {
            let at = (2. * (i as f32 + 0.5) / n as f32 - 1.) * size;
            for s in [-1., 1.] {
                block(
                    m,
                    c,
                    p + side * at + normal * (half.dot(normal) - 0.38) * s,
                    y,
                    y + 0.95,
                    side * 1.7 + normal * 0.75,
                );
            }
        }
    }
}
fn windows(m: &mut Model, p: Vec2, size: Vec2, y: f32, height: f32, count: usize) {
    for k in 0..count {
        let at = ((k as f32 + 0.5) / count as f32 - 0.5) * size.x;
        for side in [-1., 1.] {
            block(
                m,
                DARK,
                p + Vec2::new(at, side * size.y * 0.5),
                y,
                y + height,
                Vec2::new((size.x / count as f32 * 0.34).min(2.3), 0.16),
            );
        }
    }
}
fn rock_church(m: &mut Model, lod: Lod, st: &FortifiedHall, cross: bool, shelter: bool) {
    let (size, h) = (Vec2::new(st.length_m, st.width_m), st.height_m);
    let rock = [141, 91, 67];
    let p = Vec2::ZERO;
    if cross {
        // The graded cut supplies the ground collision. Its exposed scarp is volcanic
        // rock, including a narrow access trench through the downhill return.
        let court = size + Vec2::splat(13.0);
        let floor = 0.62;
        block(m, [151, 109, 79], Vec2::ZERO, -0.20, floor, court);
        let half = court * 0.5;
        for normal in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
            let along = normal.perp();
            let reach = along.abs().dot(half);
            let edge = normal.abs().dot(half);
            let spans = if normal == Vec2::NEG_Y {
                vec![(-reach, -3.0), (0.4, reach)]
            } else {
                vec![(-reach, reach)]
            };
            for (a, b) in spans {
                let at = |u: f32, v: f32, y: f32| {
                    let q = along * u + normal * v;
                    Vec3::new(q.x, y, q.y)
                };
                let inset = 1.45;
                let rim = h - 0.45;
                let colour = if normal.x == 0. {
                    [143, 98, 72]
                } else {
                    [152, 106, 77]
                };
                let wall = m.part(colour);
                let lo_a = at(a, edge - inset, floor);
                let lo_b = at(b, edge - inset, floor);
                let back_a = at(a, edge, floor);
                let back_b = at(b, edge, floor);
                let hi_a = at(a, edge, rim);
                let hi_b = at(b, edge, rim);
                let out = Vec3::new(normal.x, 0., normal.y);
                let end = Vec3::new(along.x, 0., along.y);
                face(wall, &[lo_a, lo_b, hi_b, hi_a], -out + 0.15 * Vec3::Y);
                face(wall, &[back_a, hi_a, hi_b, back_b], out);
                face(wall, &[lo_a, back_a, back_b, lo_b], Vec3::NEG_Y);
                face(wall, &[lo_a, hi_a, back_a], -end);
                face(wall, &[lo_b, back_b, hi_b], end);
                // A thin closed retaining skin at the pad edge leaves the court flyable.
                let centre = along * ((a + b) * 0.5) + normal * (edge - inset * 0.43);
                m.collide(
                    Vec3::new(centre.x, (rim + floor) * 0.5, centre.y),
                    Vec3::new(
                        along.x.abs() * (b - a) + normal.x.abs() * inset,
                        rim - floor,
                        along.y.abs() * (b - a) + normal.y.abs() * inset,
                    ),
                );
            }
        }
    }
    let arms = if cross {
        vec![
            Vec2::new(size.x, size.y * 0.38),
            Vec2::new(size.x * 0.38, size.y),
        ]
    } else {
        vec![size]
    };
    // Near enough, a church the fly may enter is hollow.
    let within = st.inside.as_deref().filter(|_| lod != Lod::Far);
    let hollow = within.and_then(|style| super::lalibela::hollow(style, size, h, lod));
    let solid = hollow.is_none();
    if let Some(church) = hollow {
        m.extend(church);
    }
    for (i, arm) in arms.iter().enumerate() {
        // Slightly different slab heights keep the crossing free of coincident roof faces.
        let y = h + 0.015 * i as f32;
        taper(m, rock, p, 0., 1.3, *arm + Vec2::splat(1.4), *arm);
        if solid {
            block(m, rock, p, 1.3, y, *arm);
        }
        block(m, [160, 106, 75], p, y, y + 0.36, *arm + Vec2::splat(0.35));
        if solid && lod != Lod::Far {
            windows(m, p, *arm, 2.6, 2.0, if cross { 3 } else { 7 });
            windows(m, p, *arm, h * 0.73, 1.4, if cross { 3 } else { 7 });
        }
    }
    if cross && lod != Lod::Far {
        for k in 0..3 {
            let extent = size * (0.78 - 0.20 * k as f32);
            let y = h + 0.4 + 0.17 * k as f32;
            block(m, [171, 117, 86], p, y, y + 0.16, Vec2::new(extent.x, 1.15));
            block(m, [174, 119, 89], p, y, y + 0.18, Vec2::new(1.15, extent.y));
        }
    }
    if shelter {
        let roof = size + Vec2::splat(6.);
        taper(m, [197, 194, 175], p, h + 4., h + 5., roof, roof * 0.9);
        for x in [-1., 1.] {
            for z in [-1., 1.] {
                block(
                    m,
                    STONE,
                    roof * Vec2::new(x, z) * 0.43,
                    0.,
                    h + 4.,
                    Vec2::splat(0.65),
                );
            }
        }
    }
}
fn onion(m: &mut Model, p: Vec2, y: f32, r: f32, c: Colour, lod: Lod) {
    let sides = if lod == Lod::Far { 8 } else { 16 };
    round(
        m,
        WHITE,
        p,
        &[(0.65 * r, y), (0.65 * r, y + 0.8 * r)],
        sides,
    );
    round(
        m,
        c,
        p,
        &[
            (0.66 * r, y + 0.8 * r),
            (r, y + 1.32 * r),
            (0.91 * r, y + 1.8 * r),
            (0.47 * r, y + 2.22 * r),
            (0.08 * r, y + 2.8 * r),
        ],
        sides,
    );
    if lod != Lod::Far {
        block(m, GOLD, p, y + 2.7 * r, y + 3.25 * r, Vec2::splat(0.23));
        block(
            m,
            GOLD,
            p,
            y + 3.02 * r,
            y + 3.08 * r,
            Vec2::new(0.48 * r, 0.23),
        );
    }
}
/// The glazed bands spiral over the painted cupolas. Subdivide each lobe so
/// the ribbon remains on the bulb instead of cutting across its facets.
fn glazed_bands(m: &mut Model, c: Colour, p: Vec2, y: f32, r: f32, reverse: bool) {
    let profile = [
        (0.66, 0.8),
        (1., 1.32),
        (0.91, 1.8),
        (0.47, 2.22),
        (0.08, 2.8),
    ];
    let band = m.part(c);
    for i in 0..8 {
        let root = TAU * i as f32 / 8.;
        for pair in profile.windows(2) {
            for j in 0..3 {
                let point = |f: f32, offset: f32| {
                    let (a, lo) = pair[0];
                    let (b, hi) = pair[1];
                    let h = lo + (hi - lo) * f;
                    let theta = root + if reverse { -0.58 * h } else { 0.58 * h } + offset;
                    let radius = (a + (b - a) * f) * r + 0.07;
                    Vec3::new(
                        p.x + theta.cos() * radius,
                        y + h * r,
                        p.y + theta.sin() * radius,
                    )
                };
                let a = j as f32 / 3.;
                let b = (j + 1) as f32 / 3.;
                let points = [point(a, 0.), point(a, 0.28), point(b, 0.28), point(b, 0.)];
                let out = points[0] - Vec3::new(p.x, points[0].y, p.y);
                face(band, &points, out);
            }
        }
    }
}
fn russian(m: &mut Model, lod: Lod, kind: &str, size: Vec2, h: f32, phase: &str) {
    let p = Vec2::ZERO;
    match kind {
        "curtain" => {
            block(m, RED, p, 0., h, size);
            battlements(m, lod, RED, p, size * 0.5, h);
        }
        "tower" => {
            let crown = phase != "early";
            let top = if crown { h * 0.48 } else { h };
            block(m, RED, p, 0., top, size);
            battlements(m, lod, RED, p, size * 0.5, top);
            if crown {
                block(m, WHITE, p, top, top + h * 0.08, size * 0.74);
                block(m, RED, p, top + h * 0.08, top + h * 0.17, size * 0.58);
                taper(
                    m,
                    [61, 105, 84],
                    p,
                    top + h * 0.17,
                    h,
                    size * 0.75,
                    Vec2::splat(0.35),
                );
            }
        }
        "belfry" => {
            for (a, b, r) in [(0., 0.43, 9.), (0.43, 0.69, 6.9), (0.69, 0.89, 5.5)] {
                round(m, WHITE, p, &[(r, h * a), (r, h * b)], 8);
                round(m, PALE, p, &[(r * 1.06, h * b - 0.8), (r * 1.06, h * b)], 8);
            }
            onion(m, p, h * 0.89, 3.5, GOLD, lod);
        }
        "cathedral" => {
            block(m, WHITE, p, 0., h * 0.65, size);
            for (x, z) in [(0., 0.), (-0.3, -0.3), (0.3, -0.3), (-0.3, 0.3), (0.3, 0.3)] {
                onion(
                    m,
                    Vec2::new(x, z) * size,
                    h * 0.65,
                    if x == 0. { h * 0.13 } else { h * 0.10 },
                    GOLD,
                    lod,
                );
            }
            if lod == Lod::Full {
                windows(m, p, size, h * 0.28, h * 0.17, 6)
            }
        }
        _ => {
            let colours = [RED, [63, 132, 90], GOLD, BLUE];
            block(m, RED, p, 0., 5., size * 0.74);
            round(
                m,
                RED,
                p,
                &[
                    (7.4, 5.),
                    (7.1, 25.),
                    (7.8, 27.),
                    (5.8, 36.),
                    (6.9, 37.),
                    (1.4, 59.),
                ],
                8,
            );
            if lod != Lod::Far {
                for (r, y) in [
                    (7.55, 25.2),
                    (7.25, 27.7),
                    (6.6, 31.),
                    (6.1, 34.3),
                    (6.88, 37.4),
                    (5.7, 41.8),
                    (4.4, 47.),
                ] {
                    round(m, PALE, p, &[(r, y), (r - 0.12, y + 0.52)], 8);
                }
            }
            onion(m, p, 58.8, 1.9, GOLD, lod);
            for i in 0..8 {
                let a = TAU * i as f32 / 8.;
                let q = Vec2::new(a.cos(), a.sin()) * size * 0.33;
                let r = if i % 2 == 0 { 4.9 } else { 3.8 };
                let y = if i % 2 == 0 { 26. } else { 19. };
                round(
                    m,
                    RED,
                    q,
                    &[
                        (r * 1.34, 2.),
                        (r * 1.34, 8.),
                        (r * 1.06, 10.),
                        (r * 1.06, y),
                    ],
                    8,
                );
                round(m, WHITE, q, &[(r * 1.13, y - 1.1), (r * 1.13, y)], 8);
                onion(
                    m,
                    q,
                    y,
                    r,
                    if phase == "painted" {
                        colours[i % 4]
                    } else {
                        GOLD
                    },
                    lod,
                );
                if lod != Lod::Far {
                    for (h, k) in [(8.8, 1.22), (y - 3.2, 1.09)] {
                        round(m, PALE, q, &[(r * k, h), (r * k, h + 0.36)], 8);
                    }
                    if phase == "painted" {
                        let glaze = [WHITE, [237, 191, 75], [75, 147, 94], [229, 225, 202]][i % 4];
                        glazed_bands(m, glaze, q, y, r, i % 2 == 0);
                    }
                }
            }
        }
    }
}
fn heaven(m: &mut Model, lod: Lod, kind: &str, phase: &str) {
    let p = Vec2::ZERO;
    let n = if lod == Lod::Far { 16 } else { 48 };
    let altar = kind == "altar";
    let vault = kind == "vault";
    let r = if altar && phase == "early" {
        27.
    } else if altar {
        35.
    } else if vault {
        15.
    } else {
        44.5
    };
    for i in 0..if vault { 1 } else { 3 } {
        let y = i as f32 * 1.8;
        let radius = r - i as f32 * if altar { 6. } else { 4. };
        round(m, WHITE, p, &[(radius, y), (radius, y + 1.8)], n);
        if lod == Lod::Full {
            balustrade(m, radius, y);
        }
    }
    if altar || phase == "foundation" {
        return;
    }
    if phase == "rectangular" {
        block(m, RED, p, 5.4, 17., Vec2::new(27., 40.));
        taper(
            m,
            [220, 172, 63],
            p,
            17.,
            26.,
            Vec2::new(32., 46.),
            Vec2::new(1., 29.),
        );
        return;
    }
    if !vault && lod != Lod::Far {
        let tiles = [0, 1, 2].map(|i| tiles(phase, i));
        m.extend(super::prayer_hall::hall(tiles, lod));
        return;
    }
    let tiers = if vault { 1 } else { 3 };
    let mut y = if vault { 1.8 } else { 5.4 };
    for i in 0..tiers {
        y = hall_tier(m, lod, n, [i, tiers], y, vault, phase);
    }
    round(
        m,
        GOLD,
        p,
        &[(0.78, y), (0.75, y + 0.6), (0.12, y + 1.7)],
        12,
    );
}

/// The marble balustrade round a terrace of `radius` whose floor is at `y`: posts and rails,
/// broken at the four stairs.
fn balustrade(m: &mut Model, radius: f32, y: f32) {
    for j in 0..72 {
        if !(2..=16).contains(&(j % 18)) {
            continue;
        }
        let a = TAU * j as f32 / 72.;
        let q = Vec2::new(a.cos(), a.sin()) * (radius - 0.6);
        block(m, PALE, q, y + 1.8, y + 2.86, Vec2::splat(0.42));
        if j % 18 < 16 {
            let next = a + TAU / 72.;
            let end = Vec2::new(next.cos(), next.sin()) * (radius - 0.6);
            segment(m, WHITE, q, end, y + 2.2, y + 2.59, 0.28);
        }
    }
}

/// Tier `i` of `tiers` of the round hall from `y`: its red wall and columns, painted eaves
/// (and the lattice panels round the lowest) and its conical roof. Returns the roof's top.
/// The glaze of the hall's roof `i` from the lowest up.
fn tiles(phase: &str, i: usize) -> Colour {
    if phase == "tricolour" {
        [[60, 118, 81], GOLD, BLUE][i]
    } else {
        BLUE
    }
}
fn hall_tier(
    m: &mut Model,
    lod: Lod,
    n: usize,
    [i, tiers]: [usize; 2],
    y: f32,
    vault: bool,
    phase: &str,
) -> f32 {
    let p = Vec2::ZERO;
    let rad = if vault { 9. } else { 12.1 - i as f32 * 2.6 };
    let wall = if i == 0 { 7.0 } else { 3.5 };
    round(m, RED, p, &[(rad, y), (rad, y + wall)], n);
    if lod == Lod::Full {
        for j in 0..24 {
            let a = TAU * j as f32 / 24.;
            block(
                m,
                [176, 60, 41],
                Vec2::new(a.cos(), a.sin()) * rad,
                y,
                y + wall,
                Vec2::splat(0.48),
            );
        }
    }
    if lod != Lod::Far {
        // Painted tie-beams and gilded edging under the blue eaves.
        round(
            m,
            [54, 108, 104],
            p,
            &[(rad + 0.16, y + wall - 1.1), (rad + 0.16, y + wall - 0.4)],
            n,
        );
        round(
            m,
            [204, 163, 78],
            p,
            &[(rad + 0.21, y + wall - 0.42), (rad + 0.21, y + wall - 0.24)],
            n,
        );
        if i == 0 {
            lattice_panels(m, rad, y, wall);
        }
    }
    let roof = if vault {
        9.5
    } else if i == 2 {
        7.5
    } else {
        5.
    };
    round(
        m,
        tiles(phase, i),
        p,
        &[
            (rad + 2.4, y + wall),
            (rad + 1., y + wall + 0.7),
            (
                if vault { rad * 0.68 } else { rad - 0.8 },
                y + wall + roof * 0.47,
            ),
            (
                if i + 1 == tiers { 0.35 } else { rad - 2.6 },
                y + wall + roof,
            ),
        ],
        n,
    );
    y + wall + roof
}

/// The lattice panels between the lowest tier's columns.
fn lattice_panels(m: &mut Model, rad: f32, y: f32, wall: f32) {
    for bay in 0..24 {
        let a = TAU * (bay as f32 + 0.5) / 24.;
        let q = Vec2::new(a.cos(), a.sin()) * (rad + 0.04);
        let mut panel = Model::default();
        block(
            &mut panel,
            [80, 72, 64],
            q,
            y + 1.15,
            y + wall - 1.63,
            Vec2::new(0.16, 1.35),
        );
        for line in [-0.4, 0., 0.4] {
            block(
                &mut panel,
                [156, 94, 65],
                q + Vec2::new(0.105, line),
                y + 1.15,
                y + wall - 1.63,
                Vec2::new(0.04, 0.09),
            );
        }
        m.extend_turned(panel, q, a);
    }
}
fn keep(m: &mut Model, lod: Lod, size: Vec2, h: f32, tiers: usize) {
    let p = Vec2::ZERO;
    let stone = h * 0.32;
    let courses = if lod == Lod::Full { 12 } else { 1 };
    for row in 0..courses {
        let a = row as f32 / courses as f32;
        let b = (row + 1) as f32 / courses as f32;
        let ext = |t: f32| size * (1. + 0.18 * (1. - t).powi(2));
        taper(
            m,
            super::models::jitter(STONE, row as u32, 6),
            p,
            a * stone,
            b * stone,
            ext(a),
            ext(b),
        );
    }
    for i in 0..tiers {
        let floor = size * (1. - 0.55 * i as f32 / tiers as f32);
        let height = (h - stone) / tiers as f32;
        let base = stone + i as f32 * height;
        block(m, WHITE, p, base, base + height * 0.68, floor);
        taper(
            m,
            TILE,
            p,
            base + height * 0.68,
            base + height,
            floor + Vec2::splat(2.6),
            Vec2::new(
                floor.x * 0.60,
                if i + 1 == tiers { 0.3 } else { floor.y * 0.55 },
            ),
        );
        if lod != Lod::Far {
            windows(
                m,
                p,
                floor,
                base + height * 0.18,
                height * 0.24,
                if tiers >= 4 { 7 } else { 3 },
            );
            let mut ends = Model::default();
            windows(
                &mut ends,
                p,
                Vec2::new(floor.y, floor.x),
                base + height * 0.18,
                height * 0.24,
                if tiers >= 4 { 6 } else { 3 },
            );
            m.extend_turned(ends, p, std::f32::consts::FRAC_PI_2);
            if i % 2 == 0 {
                for sign in [-1., 1.] {
                    let g = p + Vec2::X * sign * floor.x * 0.44;
                    taper(
                        m,
                        WHITE,
                        g,
                        base + height * 0.58,
                        base + height * 1.08,
                        Vec2::new(floor.x * 0.23, floor.y * 0.53),
                        Vec2::new(floor.x * 0.23, 0.28),
                    );
                    taper(
                        m,
                        TILE,
                        g,
                        base + height * 0.76,
                        base + height * 1.11,
                        Vec2::new(floor.x * 0.23 + 0.25, floor.y * 0.34),
                        Vec2::new(floor.x * 0.23 + 0.25, 0.28),
                    );
                }
            }
            if i % 2 == 0 {
                for side in [-1., 1.] {
                    let g = p + Vec2::Y * side * floor.y * 0.37;
                    taper(
                        m,
                        WHITE,
                        g,
                        base + height * 0.58,
                        base + height * 1.09,
                        Vec2::new(floor.x * 0.36, floor.y * 0.30),
                        Vec2::new(0.25, floor.y * 0.30),
                    );
                }
            }
        }
    }
}
fn nasrid(m: &mut Model, lod: Lod, kind: &str, size: Vec2, h: f32, phase: &str) {
    let p = Vec2::ZERO;
    let ochre = [177, 133, 97];
    if kind == "charles" {
        // Four sides of a square outside a circular open courtyard.
        let n = 48;
        let radius = size.min_element() * 0.234;
        for i in 0..n {
            let ray = |j: usize| {
                let a = TAU * j as f32 / n as f32;
                Vec2::new(a.cos(), a.sin())
            };
            let a = ray(i);
            let b = ray(i + 1);
            let outer =
                |dir: Vec2| dir * (size * 0.5 / dir.abs().max(Vec2::splat(0.0001))).min_element();
            let inner = radius + 2.2;
            let outline = [a * inner, outer(a), outer(b), b * inner];
            super::parts::prism(m.part(ochre), &outline, 0., h, true);
            let arcade = [a * radius, a * inner, b * inner, b * radius];
            for level in [0.50, 1.0] {
                super::parts::prism(m.part(PALE), &arcade, level * h - 0.8, level * h, true);
            }
            if i % 2 == 0 {
                let centre = a * radius;
                for (lo, hi) in [(0., h * 0.5), (h * 0.5, h)] {
                    round(
                        m,
                        PALE,
                        centre,
                        &[(0.52, lo), (0.41, hi - 0.65), (0.64, hi - 0.25), (0.64, hi)],
                        8,
                    );
                }
            }
        }
        // Collision strips fill the whole annulus, leaving the gallery interior open.
        let strips = 64;
        let step = size.x / strips as f32;
        for i in 0..strips {
            let x = (i as f32 + 0.5) * step - size.x / 2.;
            let extent = ((radius + 2.2).powi(2) - x * x).max(0.).sqrt();
            let depth = size.y / 2. - extent;
            for sign in [-1., 1.] {
                m.collide(
                    Vec3::new(x, h * 0.5, sign * (extent + depth * 0.5)),
                    Vec3::new(step, h, depth),
                );
            }
        }
        if lod != Lod::Far {
            for side in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
                let along = side.perp();
                let wall = side * (size.dot(side.abs()) * 0.5 + 0.12);
                let cap = |width: f32, depth: f32| along.abs() * width + side.abs() * depth;
                let span = size.dot(along.abs());
                for y in [h * 0.48, h * 0.96] {
                    block(m, [204, 169, 127], wall, y, y + 0.35, cap(span, 0.40));
                }
                for i in -5..=5 {
                    let p = wall + along * (i as f32 * span / 12.);
                    for floor in [0., 0.50] {
                        let base = h * (floor + 0.13);
                        block(m, [86, 71, 57], p, base, base + h * 0.19, cap(1.65, 0.2));
                        block(
                            m,
                            [205, 170, 129],
                            p,
                            base + h * 0.19,
                            base + h * 0.19 + 0.35,
                            cap(2.22, 0.37),
                        );
                        if lod == Lod::Full {
                            block(
                                m,
                                [202, 166, 124],
                                p + along * 2.18,
                                h * (floor + 0.04),
                                h * (floor + 0.46),
                                cap(0.42, 0.34),
                            );
                        }
                    }
                }
            }
        }
    } else if kind == "palace" {
        let wing = 5.;
        for sign in [-1., 1.] {
            block(
                m,
                ochre,
                p + Vec2::X * sign * (size.x - wing) * 0.5,
                0.,
                h,
                Vec2::new(wing, size.y),
            );
            block(
                m,
                ochre,
                p + Vec2::Y * sign * (size.y - wing) * 0.5,
                0.,
                h,
                Vec2::new(size.x - 2. * wing, wing),
            );
            let tile = [157, 91, 61];
            taper(
                m,
                tile,
                p + Vec2::X * sign * (size.x - wing) * 0.5,
                h,
                h + 1.75,
                Vec2::new(wing + 0.65, size.y + 0.6),
                Vec2::new(0.45, size.y - 3.),
            );
            taper(
                m,
                tile,
                p + Vec2::Y * sign * (size.y - wing) * 0.5,
                h,
                h + 1.5,
                Vec2::new(size.x - 2. * wing, wing + 0.65),
                Vec2::new(size.x - 2. * wing - 2., 0.42),
            );
            for i in 0..if lod == Lod::Far { 3 } else { 14 } {
                let count = if lod == Lod::Far { 3 } else { 14 };
                let q = Vec2::new(
                    size.x * ((i as f32 + 0.5) / count as f32 - 0.5),
                    sign * (size.y * 0.5 - wing - 1.),
                );
                round(m, PALE, q, &[(0.34, 0.), (0.28, h * 0.72)], 8);
            }
            block(
                m,
                [141, 84, 57],
                p + Vec2::Y * sign * (size.y * 0.5 - wing),
                h * 0.72,
                h * 0.85,
                Vec2::new(size.x, 3.),
            );
        }
        if phase == "myrtles" {
            block(
                m,
                [64, 107, 102],
                p,
                0.,
                0.62,
                Vec2::new(size.x * 0.65, size.y * 0.25),
            );
        } else {
            round(m, PALE, p, &[(2.5, 0.), (2.5, 1.), (1.4, 1.3)], 16);
        }
    } else {
        block(m, ochre, p, 0., h, size);
        battlements(m, lod, ochre, p, size * 0.5, h);
        if lod == Lod::Full && kind == "turret" {
            windows(m, p, size, h * 0.74, 1.3, 3);
        }
    }
}
pub fn build(st: &FortifiedHall, lod: Lod) -> Option<Model> {
    let kind = st.piece.as_str();
    let phase = st.phase.as_deref().unwrap_or("built");
    let size = Vec2::new(st.length_m, st.width_m);
    let h = st.height_m;
    let mut m = Model::default();
    match kind {
        "church" | "cross" => rock_church(&mut m, lod, st, kind == "cross", phase == "sheltered"),
        "curtain" | "tower" | "cathedral" | "basil" | "belfry" => {
            russian(&mut m, lod, kind, size, h, phase)
        }
        "annex" => {
            let p = Vec2::ZERO;
            block(&mut m, PALE, p, 0., 1.2, size + Vec2::splat(1.6));
            block(&mut m, RED, p, 1.2, h * 0.63, size);
            if lod != Lod::Far {
                windows(&mut m, p, size, 2.1, h * 0.24, 9);
            }
            taper(
                &mut m,
                BLUE,
                p,
                h * 0.63,
                h,
                size + Vec2::splat(2.2),
                Vec2::new(size.x - size.y * 0.7, 0.3),
            );
        }
        "hall" | "vault" | "altar" => heaven(&mut m, lod, kind, phase),
        "gallery" => {
            // Low white defensive galleries between the castle's higher keeps.
            let base = h * 0.36;
            taper(&mut m, STONE, Vec2::ZERO, 0., base, size, size * 0.93);
            block(&mut m, WHITE, Vec2::ZERO, base, h * 0.71, size * 0.9);
            taper(
                &mut m,
                TILE,
                Vec2::ZERO,
                h * 0.71,
                h,
                size + Vec2::splat(0.8),
                Vec2::new(size.x - 2.0, 0.35),
            );
            if lod == Lod::Full {
                windows(&mut m, Vec2::ZERO, size * 0.90, base + 0.6, 0.83, 5);
            }
        }
        "keep" => keep(&mut m, lod, size, h, st.tiers? as usize),
        "charles" | "palace" | "rampart" | "turret" => nasrid(&mut m, lod, kind, size, h, phase),
        _ => return None,
    };
    Some(m)
}
