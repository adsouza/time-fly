//! Solid masonry with intentionally open bays: Petra's two-storey cliff facade,
//! Ur's processional stairs and the aqueduct tiers across the Gardon.
use super::castles::{Colour, GOLD, PALE, block, round, segment, taper};
use super::models::{GROUND_TOP_M, Lod, Model, jitter, num, text};
use super::parts::face;
use bevy::prelude::*;
use serde_json::{Map, Value};
use std::f32::consts::{PI, TAU};

/// Extrude a convex section in the vertical x/y plane from back to front.
pub(super) fn section(m: &mut Model, c: Colour, xy: &[Vec2], z0: f32, z1: f32) {
    let geom = m.part(c);
    let at = |v: Vec2, z: f32| Vec3::new(v.x, v.y, z);
    let centre = xy.iter().copied().sum::<Vec2>() / xy.len() as f32;
    for (z, out) in [(z0, Vec3::NEG_Z), (z1, Vec3::Z)] {
        face(geom, &xy.iter().map(|v| at(*v, z)).collect::<Vec<_>>(), out);
    }
    for (&p, &q) in xy.iter().zip(xy.iter().cycle().skip(1)) {
        let out = (p + q) * 0.5 - centre;
        face(
            geom,
            &[at(p, z0), at(q, z0), at(q, z1), at(p, z1)],
            Vec3::new(out.x, out.y, 0.),
        );
    }
}
fn aqueduct(m: &mut Model, lod: Lod, phase: &str) {
    let stone = [183, 161, 121];
    let lower = [-75., -54., -31., -2., 24., 47., 67.];
    let mid = [
        -119., -97., -75., -54., -31., -2., 24., 47., 67., 88., 107., 126.,
    ];
    let n = if phase == "roman" { 47 } else { 35 };
    let upper: Vec<f32> = (0..=n).map(|i| -138. + 7.84 * i as f32).collect();
    for (tier, (edges, y, h, w, pier)) in [
        (lower.as_slice(), 0., 21.87, 6.36, 4.70),
        (mid.as_slice(), 21.87, 19.5, 4.56, 4.34),
        (upper.as_slice(), 41.37, 7.42, 3.05, 2.72),
    ]
    .into_iter()
    .enumerate()
    {
        for (i, ends) in edges.windows(2).enumerate() {
            let (a, b) = (ends[0], ends[1]);
            let mid = (a + b) * 0.5;
            let r = (b - a - pier) * 0.5;
            let spring = y + h - r - if tier == 2 { 1.65 } else { 1.1 };
            if i == 0 {
                block(m, stone, Vec2::new(a, 0.), y, y + h, Vec2::new(pier, w));
            }
            block(m, stone, Vec2::new(b, 0.), y, y + h, Vec2::new(pier, w));
            // Radial voussoirs and the spandrel above each. Keep the curved intrados
            // open in both the mesh and collision, even with the far silhouette.
            let slices = match lod {
                Lod::Full => 17,
                Lod::Mid => 11,
                Lod::Far => 7,
            };
            for j in 0..slices {
                let point = |k: usize, radius: f32| {
                    let angle = PI * k as f32 / slices as f32;
                    Vec2::new(mid + radius * angle.cos(), spring + radius * angle.sin())
                };
                let p = point(j, r);
                let q = point(j + 1, r);
                let ring =
                    (if tier == 2 { 0.55_f32 } else { 0.9 }).min((y + h - spring - r) * 0.85);
                let up = point(j, r + ring);
                let v = point(j + 1, r + ring);
                section(
                    m,
                    jitter(
                        stone,
                        (i * 37 + j) as u32,
                        if lod == Lod::Full { 8 } else { 2 },
                    ),
                    &[p, q, v, up],
                    -w / 2.,
                    w / 2.,
                );
                section(
                    m,
                    stone,
                    &[up, v, Vec2::new(v.x, y + h), Vec2::new(up.x, y + h)],
                    -w / 2. + 0.04,
                    w / 2. - 0.04,
                );
                block_collision(
                    m,
                    Vec2::new((p.x + q.x) * 0.5, 0.),
                    (p.y + q.y) * 0.5,
                    y + h,
                    Vec2::new((p.x - q.x).abs(), w),
                );
            }
        }
    }
    if phase == "road" {
        // Pitot's eighteenth-century road is on the east side on the first tier.
        // Carry the road past the last pier to the west bank. The lower
        // arcade itself starts on the gravel bar below the terrace.
        let a = -101.;
        block(
            m,
            stone,
            Vec2::new((a + lower[0]) * 0.5, -5.9),
            0.,
            21.,
            Vec2::new(lower[0] - a, 5.6),
        );
        let b = *lower.last().unwrap();
        let y = 21.85;
        block(
            m,
            [171, 151, 122],
            Vec2::new((a + b) / 2., -5.9),
            y - 1.0,
            y,
            Vec2::new(b - a, 5.6),
        );
        for x in lower {
            block(m, stone, Vec2::new(x, -5.9), 0., y, Vec2::new(4.5, 5.6));
        }
    }
}
fn block_collision(m: &mut Model, p: Vec2, lo: f32, hi: f32, size: Vec2) {
    m.collide(
        Vec3::new(p.x, (lo + hi) * 0.5, p.y),
        Vec3::new(size.x, hi - lo, size.y),
    );
}
fn shwedagon(m: &mut Model, lod: Lod, h: f32, phase: &str) {
    let damaged = phase == "damaged";
    let full = if damaged { 0.78 } else { h / 99. };
    let n = if lod == Lod::Far { 16 } else { 40 };
    let base = Vec2::ZERO;
    let stone = if phase == "early" {
        [184, 157, 104]
    } else {
        GOLD
    };
    if phase != "early" {
        // The paved circumambulation platform predates the late heightening.
        block(
            m,
            [186, 179, 157],
            Vec2::ZERO,
            -0.2,
            0.65,
            Vec2::new(224., 174.),
        );
        for (i, q) in [
            Vec2::new(-83., -48.),
            Vec2::new(-83., 32.),
            Vec2::new(80., -45.),
            Vec2::new(84., 34.),
            Vec2::new(-24., 70.),
            Vec2::new(35., 70.),
            Vec2::new(-28., -70.),
            Vec2::new(34., -70.),
        ]
        .into_iter()
        .enumerate()
        {
            let size = Vec2::new(17., 10.);
            block(m, [182, 110, 69], q, 0.65, 5., size);
            for tier in 0..3 {
                let y = 5. + 2.15 * tier as f32;
                let d = size * (1.0 - 0.24 * tier as f32);
                taper(
                    m,
                    if i % 3 == 0 {
                        [104, 131, 104]
                    } else {
                        [190, 148, 66]
                    },
                    q,
                    y,
                    y + 2.1,
                    d + Vec2::splat(2.),
                    d * Vec2::new(0.65, 0.32),
                );
            }
        }
    }
    // Octagonal terraces, bell, inverted bowl, coiled rings, lotus petals and banana bud.
    // The earliest terrace has a broad exposed tread. Keep it clear of the
    // ground seat even at the smaller medieval scale.
    let terrace_height = |y: f32| {
        if y == 0. {
            0.
        } else {
            (y * full).max(GROUND_TOP_M)
        }
    };
    for (r, y, top) in [
        (42., 0., 2.),
        (38., 2., 4.5),
        (35., 4.5, 7.),
        (31., 7., 10.),
        (27., 10., 14.),
    ] {
        round(
            m,
            stone,
            base,
            &[
                (r * full, terrace_height(y)),
                ((r - 1.) * full, terrace_height(top)),
            ],
            8,
        );
    }
    let profile = [
        (26., 14.),
        (24.5, 17.),
        (21., 22.),
        (19., 28.),
        (15., 36.),
        (10.8, 42.),
        (11.4, 44.),
        (13.7, 46.),
        (12.7, 48.),
        (10.6, 49.5),
        (9.0, 56.),
        (7.2, 63.),
        (6.5, 65.),
        (7., 67.),
        (6.3, 70.),
        (3.8, 76.),
        (1.2, 86.),
    ];
    let shell: Vec<(f32, f32)> = profile
        .into_iter()
        .map(|(r, y)| (r * full, y * full))
        .take_while(|&(_, y)| !damaged || y <= h)
        .collect();
    round(m, stone, base, &shell, n);
    if damaged {
        return;
    }
    for i in 0..if lod == Lod::Far { 3 } else { 7 } {
        let count = if lod == Lod::Far { 3 } else { 7 };
        let t = i as f32 / count as f32;
        let y = (86. + 10. * t) * full;
        let r = (2.6 - 1.9 * t) * full;
        round(
            m,
            [223, 168, 53],
            base,
            &[
                (r * 0.6, y),
                (r, y + 0.35 * full),
                (r * 0.37, y + 1.2 * full),
            ],
            n / 2,
        );
    }
    round(
        m,
        [240, 206, 116],
        base,
        &[
            (0.51 * full, 86. * full),
            (0.45 * full, 97. * full),
            (0.05 * full, h),
        ],
        8,
    );
    if lod != Lod::Far {
        for i in 0..16 {
            let y = (50. + 0.85 * i as f32) * full;
            let r = (10.6 - 0.23 * i as f32) * full;
            round(m, [231, 186, 78], base, &[(r, y), (r, y + 0.19 * full)], n);
        }
    }
    let count = if phase == "early" { 8 } else { 32 };
    for i in 0..count {
        let a = TAU * i as f32 / count as f32;
        let q = Vec2::new(a.cos(), a.sin()) * (49. * full);
        let r = if i % 8 == 0 { 4.4 * full } else { 2.15 * full };
        round(
            m,
            stone,
            q,
            &[
                (r, 0.),
                (r, 1.6 * r),
                (0.84 * r, 2.15 * r),
                (0.35 * r, 2.9 * r),
                (0.08 * r, 4.4 * r),
            ],
            8,
        );
    }
}
fn treasury(m: &mut Model, lod: Lod, phase: &str) {
    let rock = [168, 110, 82];
    let pink = if phase == "fresh" {
        [208, 155, 117]
    } else {
        [188, 130, 98]
    };
    let shadow = [88, 62, 53];
    // Continuous, folded sandstone strata taper down at each end and behind
    // the facade. The terrace at z = 0 stays open in front of the doorway.
    let count = if lod == Lod::Full { 48 } else { 32 };
    let cross_section = |i: usize| {
        let x = -72. + 144. * i as f32 / count as f32;
        let span = (1. - (x.abs() / 72.).powi(3)).clamp(0., 1.);
        let shoulder = ((x.abs() - 12.8) / 7.0).clamp(0., 1.);
        let z = -4.1 + shoulder * (11. + 6. * (0.14 * x).sin() + 3. * (0.42 * x).cos());
        let crest = (47. + 6. * (x * 0.16).cos() + 3. * (x * 0.53).sin()) * span;
        let v = |height: f32, depth: f32| Vec3::new(x, height, depth);
        [
            v(-1.0, z + shoulder * 9.),
            v(crest * 0.12, z + shoulder * 2.6),
            v(crest * 0.48, z - 0.2),
            v(crest * 0.69, z - 0.6 - shoulder * 1.4),
            v(crest * 0.92, z - 0.8),
            v(crest, z - 4.),
            v(crest * 1.08, -16.),
            v(crest * 0.72, -27.),
            v(crest * 0.31, -37.),
            v(-1., -45.),
        ]
    };
    for i in 0..count {
        let a = cross_section(i);
        let b = cross_section(i + 1);
        for band in 0..a.len() - 1 {
            let c = if band < 5 {
                jitter(rock, (band * 11 + i / 4) as u32, 7)
            } else {
                jitter([176, 120, 89], band as u32, 7)
            };
            let out = if band < 5 {
                Vec3::Z
            } else if band < 6 {
                Vec3::Y
            } else {
                -Vec3::Z
            };
            face(
                m.part(c),
                &[a[band], b[band], b[band + 1], a[band + 1]],
                out,
            );
        }
        face(m.part(rock), &[a[0], a[9], b[9], b[0]], Vec3::NEG_Y);
        let x = (a[0].x + b[0].x) * 0.5;
        for (left, right) in a.windows(2).zip(b.windows(2)) {
            let z0 = (left[0].z + right[0].z) * 0.5;
            let z1 = (left[1].z + right[1].z) * 0.5;
            let h = (left[0].y + right[0].y + left[1].y + right[1].y) * 0.25;
            if h > 0. && (z0 - z1).abs() > 0.05 {
                block_collision(
                    m,
                    Vec2::new(x, (z0 + z1) * 0.5),
                    -1.,
                    h,
                    Vec2::new(b[0].x - a[0].x, (z1 - z0).abs()),
                );
            }
        }
        // The wall behind the carved facade carries the full front elevation.
        let z = (a[3].z + b[3].z) * 0.5 - 1.6;
        block_collision(
            m,
            Vec2::new(x, z),
            -1.,
            (a[4].y + b[4].y) * 0.5,
            Vec2::new(b[0].x - a[0].x, 2.2),
        );
    }
    let front = Vec2::new(0., 0.);
    block(m, pink, front, 0., 1.2, Vec2::new(26., 8.));
    // The deep doorway lies between the two central freestanding Corinthian columns.
    for sign in [-1., 1.] {
        block(
            m,
            pink,
            Vec2::new(sign * 7.9, -1.7),
            1.2,
            16.,
            Vec2::new(9.8, 1.4),
        );
    }
    block(
        m,
        shadow,
        Vec2::new(0., -3.65),
        1.2,
        11.,
        Vec2::new(5.8, 0.4),
    );
    for x in [-11.2, -7.6, -3.3, 3.3, 7.6, 11.2] {
        let p = Vec2::new(x, 2.);
        round(
            m,
            pink,
            p,
            &[
                (0.88, 1.2),
                (0.95, 1.7),
                (0.73, 2.3),
                (0.59, 13.1),
                (0.93, 14.3),
            ],
            if lod == Lod::Full { 16 } else { 8 },
        );
        block(m, PALE, p, 14.3, 14.8, Vec2::splat(1.8));
    }
    block(m, pink, Vec2::new(0., 0.7), 14.8, 17.0, Vec2::new(25., 5.3));
    section(
        m,
        pink,
        &[
            Vec2::new(-8.6, 17.),
            Vec2::new(8.6, 17.),
            Vec2::new(0., 20.7),
        ],
        -0.8,
        3.45,
    );
    block_collision(m, front, 17., 19., Vec2::new(10., 5.));
    for sign in [-1., 1.] {
        let p = Vec2::new(sign * 8.4, -0.7);
        block(m, pink, p, 20.7, 30., Vec2::new(6., 2.3));
        for x in [-2.5, 2.5] {
            round(
                m,
                pink,
                p + Vec2::new(x, 2.3),
                &[(0.66, 20.7), (0.56, 28.9), (0.85, 30.)],
                12,
            );
        }
        let s = sign;
        section(
            m,
            pink,
            &[
                Vec2::new(s * 12.2, 30.),
                Vec2::new(s * 5.6, 30.),
                Vec2::new(s * 5.6, 33.3),
            ],
            -2.,
            2.7,
        );
    }
    let c = Vec2::new(0., 0.5);
    for i in 0..6 {
        let a = TAU * i as f32 / 6.;
        round(
            m,
            pink,
            c + 2.8 * Vec2::new(a.cos(), a.sin()),
            &[(0.47, 20.1), (0.42, 29.), (0.65, 30.)],
            8,
        );
    }
    round(
        m,
        pink,
        c,
        &[
            (3.65, 30.),
            (3.65, 30.8),
            (0.68, 34.6),
            (0.61, 35.2),
            (1.05, 36.),
            (0.72, 37.5),
            (0.19, 38.8),
        ],
        16,
    );
    if lod == Lod::Full {
        for i in 0..25 {
            block(
                m,
                [205, 149, 110],
                Vec2::new(i as f32 - 12., 3.42),
                15.8,
                16.2,
                Vec2::new(0.55, 0.23),
            );
        }
    }
}
/// Exposed mudbrick loses its clean batter as runoff cuts the upper works into
/// rounded shoulders and gullies. The lower mass keeps its oblong ground plan.
fn eroded_ur(m: &mut Model, lod: Lod) {
    let count = if lod == Lod::Far { 24 } else { 48 };
    let rings = [
        (Vec2::new(32.5, 23.5), -0.4),
        (Vec2::new(29.5, 20.6), 4.7),
        (Vec2::new(26.8, 17.6), 7.8),
        (Vec2::new(19.1, 12.3), 8.7),
        (Vec2::new(14.9, 9.6), 11.2),
        (Vec2::new(7.6, 5.3), 12.4),
    ];
    let at = |i: usize, level: usize| {
        let a = TAU * (i % count) as f32 / count as f32;
        let (sin, cos) = a.sin_cos();
        let (extent, y) = rings[level];
        let furrow = (5. * a + 0.45).sin() + 0.6 * (9. * a - 0.3).sin();
        let retreat = 1. + (0.014 + 0.008 * level as f32) * furrow;
        let x = cos.signum() * cos.abs().powf(0.47) * extent.x * retreat;
        let z = sin.signum() * sin.abs().powf(0.47) * extent.y * retreat;
        let crown = if level == 0 { 0. } else { 0.64 * furrow };
        Vec3::new(x, y + crown, z - 6. - 0.42 * level as f32)
    };
    for i in 0..count {
        for level in 0..rings.len() - 1 {
            let p = at(i, level);
            let q = at(i + 1, level);
            let t = at(i, level + 1);
            let u = at(i + 1, level + 1);
            let out = Vec3::new(p.x + q.x, 10., p.z + q.z + 12.);
            let clay = jitter([164, 134, 89], (i * 7 + level) as u32, 4);
            face(m.part(clay), &[p, q, u], out);
            face(m.part(clay), &[p, u, t], out);
        }
        for (level, centre, normal) in [
            (0, Vec3::new(0., -0.4, -6.), Vec3::NEG_Y),
            (rings.len() - 1, Vec3::new(0., 12.9, -8.), Vec3::Y),
        ] {
            face(
                m.part([166, 136, 93]),
                &[at(i, level), at(i + 1, level), centre],
                normal,
            );
        }
    }
    for (level, (extent, top)) in rings.iter().enumerate().skip(1) {
        let centre = Vec2::new(0., -6. - 0.42 * level as f32);
        block_collision(m, centre, 0., *top, *extent * 1.8);
    }
}
fn ur(m: &mut Model, lod: Lod, phase: &str) {
    if phase == "ruin" {
        eroded_ur(m, lod);
        return;
    }
    let clay = [180, 143, 98];
    let standing = phase == "sumerian" || phase == "babylonian";
    let h = 12.;
    let c = Vec2::new(0., -6.);
    taper(m, clay, c, 0., h, Vec2::new(62.5, 44.), Vec2::new(56., 38.));
    taper(
        m,
        clay,
        c + Vec2::new(0., -3.),
        h,
        h + if standing { 6.3 } else { 2.7 },
        Vec2::new(42., 27.),
        Vec2::new(38., 24.),
    );
    if standing {
        taper(
            m,
            clay,
            c + Vec2::new(0., -4.),
            h + 6.3,
            h + 10.,
            Vec2::new(27., 16.),
            Vec2::new(25., 14.),
        );
        block(
            m,
            if phase == "babylonian" {
                [95, 128, 147]
            } else {
                [200, 177, 132]
            },
            c + Vec2::new(0., -4.),
            h + 10.,
            h + 15.,
            Vec2::new(12., 8.),
        );
    }
    let count = if lod == Lod::Full { 42 } else { 14 };
    let high = Vec2::new(0., 21.);
    for low in [
        Vec2::new(-28., 18.),
        Vec2::new(28., 18.),
        Vec2::new(0., 43.),
    ] {
        let delta = high - low;
        let axis = delta.normalize();
        let side = axis.perp() * 2.65;
        for i in 0..count {
            let a = low + delta * (i as f32 / count as f32);
            let b = low + delta * ((i + 1) as f32 / count as f32);
            let y = h * ((i + 1) as f32 / count as f32);
            segment(m, clay, a, b, 0., y, 5.);
            for s in [-1., 1.] {
                segment(m, PALE, a + side * s, b + side * s, 0., y + 0.65, 0.45);
            }
        }
    }
    block(m, clay, high, 0., h, Vec2::new(7.5, 7.));
    if lod == Lod::Full {
        for x in -6..=6 {
            let p = Vec2::new(x as f32 * 4.6, 15.8);
            taper(
                m,
                [169, 130, 89],
                p,
                0.,
                h,
                Vec2::new(1.6, 0.9),
                Vec2::new(1.4, 0.6),
            );
        }
    }
}
fn red_wall(m: &mut Model, p: &Map<String, Value>, lod: Lod) -> Option<()> {
    let runs: Vec<Vec<[f32; 2]>> =
        serde_json::from_str(include_str!("../../assets/landmarks/red-fort-walls.json")).ok()?;
    let grid: Option<super::pagan::GroundGrid> = p
        .get("ground_grid_m")
        .map(|v| serde_json::from_value(v.clone()))
        .transpose()
        .ok()?;
    for run in runs {
        for line in run.windows(2) {
            let a = Vec2::from_array(line[0]);
            let b = Vec2::from_array(line[1]);
            let count = ((b - a).length() / 25.).ceil().max(1.) as usize;
            for i in 0..count {
                let start = a.lerp(b, i as f32 / count as f32);
                let end = a.lerp(b, (i + 1) as f32 / count as f32);
                let centre = (start + end) * 0.5;
                let base = grid.as_ref().map_or(0., |g| g.at(centre.x, centre.y));
                let h = if centre.y > 160. { 16. } else { 22. };
                segment(m, [170, 84, 57], start, end, base - 0.15, base + h, 5.5);
                if lod == Lod::Full {
                    let merlons = ((end - start).length() / 3.).ceil() as usize;
                    for j in 0..merlons {
                        let q = start.lerp(end, (j as f32 + 0.5) / merlons as f32);
                        block(
                            m,
                            [181, 94, 63],
                            q,
                            base + h,
                            base + h + 1.,
                            Vec2::splat(1.35),
                        );
                    }
                }
            }
        }
    }
    Some(())
}
pub fn build(p: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let mut m = Model::default();
    let phase = text(p, "phase")?;
    match text(p, "site")? {
        "red-wall" => red_wall(&mut m, p, lod)?,
        "pont" => aqueduct(&mut m, lod, phase),
        "shwedagon" => shwedagon(&mut m, lod, num(p, "height_m")?, phase),
        "treasury" => treasury(&mut m, lod, phase),
        "ur" => ur(&mut m, lod, phase),
        _ => return None,
    }
    Some(m)
}
