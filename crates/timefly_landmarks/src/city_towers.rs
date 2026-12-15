//! Art Deco, Islamic, bamboo and broadcast tower silhouettes in metres.
use super::castles::{block, round, taper};
use super::models::{Lod, Model};
use super::parts::{face, prism, wire};
use crate::prelude::*;
use std::f32::consts::{FRAC_PI_4, TAU};

const STEEL: [u8; 3] = [191, 194, 191];
const GLASS: [u8; 3] = [78, 106, 117];
const PALE: [u8; 3] = [204, 190, 160];
const CONCRETE: [u8; 3] = [181, 177, 162];

fn slices(lod: Lod) -> usize {
    match lod {
        Lod::Full => 24,
        Lod::Mid => 16,
        Lod::Far => 8,
    }
}

pub(super) fn chrysler(lod: Lod, finished: bool) -> Model {
    let mut m = Model::default();
    // The granite base, windowed brick shaft, shoulder with the eagles and narrow crown.
    let tiers = [
        (0., 53., 60., 53.),
        (53., 112., 52., 43.),
        (112., 170., 45., 37.),
        (170., 211., 34., 29.),
    ];
    for (lo, hi, x, z) in tiers {
        block(&mut m, PALE, Vec2::ZERO, lo, hi, Vec2::new(x, z));
        if lod != Lod::Far {
            for side in [-1., 1.] {
                for i in -3..=3 {
                    block(
                        &mut m,
                        GLASS,
                        Vec2::new(x * i as f32 / 8., side * z * 0.5),
                        lo + 1.,
                        hi - 1.,
                        Vec2::new(1.5, 0.4),
                    );
                    block(
                        &mut m,
                        GLASS,
                        Vec2::new(side * x * 0.5, z * i as f32 / 8.),
                        lo + 1.,
                        hi - 1.,
                        Vec2::new(0.4, 1.5),
                    );
                }
            }
        }
    }
    // Seven nested stainless-steel fan arches, on each of the four faces. The
    // opposite faces of each tier share a hip and close against the narrowing core.
    for i in 0..7 {
        let fi = i as f32;
        let low = 208. + fi * 8.4;
        let half = 16.6 - 1.9 * fi;
        let height = 19. - fi * 1.3;
        let inset = half * 0.78;
        for side in 0..4 {
            let spin = Quat::from_rotation_y(side as f32 * std::f32::consts::FRAC_PI_2);
            let cv = |a: f32, d: f32| spin * Vec3::new(half * a.cos(), low + height * a.sin(), d);
            let front = Vec3::new(0., low, inset);
            let n = spin * Vec3::Z;
            let count = if lod == Lod::Far { 6 } else { 12 };
            for j in 0..count {
                let a = std::f32::consts::PI * j as f32 / count as f32;
                let b = std::f32::consts::PI * (j + 1) as f32 / count as f32;
                face(
                    m.part(STEEL),
                    &[spin * front, cv(a, inset), cv(b, inset)],
                    n,
                );
                face(
                    m.part(STEEL),
                    &[cv(a, inset), cv(a, 0.), cv(b, 0.), cv(b, inset)],
                    Vec3::Y,
                );
                if finished && j % 2 == 0 && lod != Lod::Far {
                    let centre = (a + b) * 0.5;
                    let point = |t: f32, f: f32| {
                        spin * Vec3::new(
                            f * half * t.cos(),
                            low + f * height * t.sin(),
                            inset + 0.05,
                        )
                    };
                    face(
                        m.part(GLASS),
                        &[point(a, 0.80), point(b, 0.80), point(centre, 0.98)],
                        n,
                    );
                }
            }
        }
        block(
            &mut m,
            STEEL,
            Vec2::ZERO,
            low,
            low + height * 0.6,
            Vec2::splat(half * 1.3),
        );
    }
    round(
        &mut m,
        STEEL,
        Vec2::ZERO,
        &[(3.5, 264.), (2.3, 283.), (0.15, 318.9)],
        8,
    );
    if !finished {
        // October 1929: the secret vertex had risen, cladding and fit-out still underway.
        for sx in [-1., 1.] {
            for sz in [-1., 1.] {
                let p = Vec2::new(sx * 17.5, sz * 15.5);
                block(&mut m, [96, 82, 69], p, 194., 221., Vec2::splat(0.9));
                wire(
                    m.part([100, 83, 65]),
                    Vec3::new(p.x, 218., p.y),
                    Vec3::new(p.x + sx * 6., 228., p.y),
                    0.8,
                );
            }
        }
    } else if lod != Lod::Far {
        for x in [-1., 1.] {
            for z in [-1., 1.] {
                let root = Vec3::new(x * 17., 184., z * 14.);
                crate::geometry::taper(
                    m.part(STEEL),
                    root,
                    root + Vec3::new(x * 5.2, 1.5, z * 5.2),
                    1.5,
                    0.4,
                );
            }
        }
    }
    m
}

pub(super) fn petronas(lod: Lod) -> Model {
    let mut m = Model::default();
    for side in [-1., 1.] {
        let p = Vec2::new(side * 53.6, 0.);
        // Two rotated squares generate the eight-point Islamic plan. The circular
        // annex lies on the side away from the bridge.
        let mut start = 0.;
        for (top, r) in [
            (102., 27.5),
            (194., 26.),
            (263., 23.5),
            (310., 21.),
            (343., 17.8),
            (367., 14.5),
            (383., 10.5),
        ] {
            let ring: Vec<_> = (0..16)
                .map(|i| {
                    let angle = i as f32 * TAU / 16.;
                    p + Vec2::from_angle(angle) * r * if i % 2 == 0 { 1.0 } else { 0.76 }
                })
                .collect();
            prism(m.part(GLASS), &ring, start, top, true);
            m.collide(
                Vec3::new(p.x, (start + top) / 2., p.y),
                Vec3::new(r * 1.55, top - start, r * 1.55),
            );
            if lod != Lod::Far {
                let step = if lod == Lod::Full { 4.4 } else { 13.2 };
                let mut y = start + step;
                while y < top {
                    let rim: Vec<_> = ring.iter().map(|v| p + (*v - p) * 1.012).collect();
                    prism(m.part(STEEL), &rim, y - 0.5, y, false);
                    y += step;
                }
            }
            start = top;
        }
        round(
            &mut m,
            STEEL,
            p,
            &[
                (10.5, 382.),
                (9., 391.),
                (5., 399.),
                (3.3, 414.),
                (1., 441.),
                (0.15, 451.9),
            ],
            slices(lod),
        );
        round(
            &mut m,
            [149, 158, 158],
            p + Vec2::new(0., -39.),
            &[(13., 0.), (13., 177.), (10., 188.), (3., 194.)],
            slices(lod),
        );
    }
    block(&mut m, STEEL, Vec2::ZERO, 169., 177., Vec2::new(58.4, 7.));
    block(&mut m, GLASS, Vec2::ZERO, 171., 175.5, Vec2::new(58.4, 7.4));
    for side in [-1., 1.] {
        for z in [-2.8, 2.8] {
            crate::geometry::taper(
                m.part(STEEL),
                Vec3::new(side * 24., 142., z),
                Vec3::new(side * 3., 169., z),
                1.15,
                1.15,
            );
        }
    }
    m
}

pub(super) fn cn(lod: Lod) -> Model {
    let mut m = Model::default();
    let n = slices(lod);
    round(
        &mut m,
        CONCRETE,
        Vec2::ZERO,
        &[(12., 0.), (9.5, 140.), (6.8, 334.), (5.5, 446.)],
        n,
    );
    // Three hollow concrete fins form the Y section. Their tips sweep into the shaft.
    for leg in 0..3 {
        let d = Vec2::from_angle(leg as f32 * TAU / 3.);
        let ring = |y: f32, far: f32, side: f32| {
            [d * 2. + d.perp() * side, d * far, d * 2. - d.perp() * side]
                .map(|p| Vec3::new(p.x, y, p.y))
        };
        let tiers = [ring(0., 31., 10.), ring(146., 16., 7.), ring(335., 7.4, 3.)];
        for pair in tiers.windows(2) {
            for i in 0..3 {
                let j = (i + 1) % 3;
                let out = (pair[0][i] + pair[0][j]) * 0.5 - Vec3::new(0., pair[0][i].y, 0.);
                face(
                    m.part(CONCRETE),
                    &[pair[0][i], pair[0][j], pair[1][j], pair[1][i]],
                    out,
                );
            }
        }
        for j in 0..10 {
            let y = 16.5 + j as f32 * 33.;
            let radius = 31. - 24. * (y / 335.).sqrt();
            m.collide(
                Vec3::new(d.x * radius * 0.63, y, d.y * radius * 0.63),
                Vec3::new(9., 33., 9.),
            );
        }
    }
    round(
        &mut m,
        CONCRETE,
        Vec2::ZERO,
        &[
            (8., 328.),
            (21.5, 342.),
            (21.5, 349.),
            (18., 354.),
            (14., 364.),
        ],
        n,
    );
    round(
        &mut m,
        GLASS,
        Vec2::ZERO,
        &[(21., 344.), (22.2, 346.), (20.8, 351.)],
        n,
    );
    round(
        &mut m,
        [224, 220, 201],
        Vec2::ZERO,
        &[(14., 355.), (15.5, 359.), (13., 366.)],
        n,
    );
    round(
        &mut m,
        CONCRETE,
        Vec2::ZERO,
        &[(5.4, 440.), (9., 445.), (8.4, 451.), (4., 455.)],
        n,
    );
    round(
        &mut m,
        [214, 213, 201],
        Vec2::ZERO,
        &[(3.8, 452.), (3.3, 477.), (2.1, 504.), (0.45, 553.33)],
        8,
    );
    for y in [482., 504., 526.] {
        round(
            &mut m,
            [164, 76, 61],
            Vec2::ZERO,
            &[
                (2.35 - (y - 482.) * 0.031, y),
                (2.16 - (y - 482.) * 0.031, y + 6.),
            ],
            8,
        );
    }
    m
}

pub(super) fn taipei(lod: Lod) -> Model {
    let mut m = Model::default();
    let o = Vec2::ZERO;
    taper(
        &mut m,
        GLASS,
        o,
        0.,
        90.,
        Vec2::splat(71.),
        Vec2::splat(53.),
    );
    // Eight eight-storey units flare outward like segments of a bamboo stalk.
    for k in 0..8 {
        let base = 90. + k as f32 * 44.;
        let lower = 51. - k as f32 * 1.1;
        taper(
            &mut m,
            [71, 122, 119],
            o,
            base,
            base + 42.,
            Vec2::splat(lower),
            Vec2::splat(lower + 10.),
        );
        block(
            &mut m,
            [141, 169, 153],
            o,
            base + 41.,
            base + 44.,
            Vec2::splat(lower + 10.5),
        );
        if lod != Lod::Far {
            for side in [-1., 1.] {
                for span in [-0.23, 0., 0.23] {
                    let a = Vec3::new(lower * span, base, side * lower / 2.);
                    let b = Vec3::new((lower + 10.) * span, base + 41., side * (lower + 10.) / 2.);
                    wire(m.part(STEEL), a, b, 0.55);
                    wire(
                        m.part(STEEL),
                        Vec3::new(a.z, a.y, a.x),
                        Vec3::new(b.z, b.y, b.x),
                        0.55,
                    );
                }
            }
        }
    }
    taper(
        &mut m,
        GLASS,
        o,
        442.,
        460.,
        Vec2::splat(26.),
        Vec2::splat(13.),
    );
    round(
        &mut m,
        STEEL,
        o,
        &[(5., 460.), (4., 472.), (1.4, 498.), (0.25, 508.)],
        8,
    );
    m
}

pub(super) fn skytree(lod: Lod) -> Model {
    let mut m = Model::default();
    let n = slices(lod);
    // Three primary legs rise from the tripod. The triangular section rounds
    // above the first observation deck into the circular antenna-bearing shaft.
    let radial = |a: f32, r: f32, y: f32| Vec3::new(a.cos() * r, y, a.sin() * r);
    let profile = [
        (0., 39.),
        (50., 32.),
        (120., 24.),
        (200., 18.),
        (275., 14.),
        (340., 11.),
        (440., 8.),
        (498., 6.),
    ];
    for leg in 0..3 {
        let a = leg as f32 * TAU / 3. + FRAC_PI_4;
        for bands in profile.windows(2) {
            let (lo, l) = bands[0];
            let (hi, h) = bands[1];
            let c = radial(a, l, lo);
            let d = radial(a, h, hi);
            crate::geometry::taper(
                m.part(STEEL),
                c,
                d,
                if lo < 200. { 3.4 } else { 1.8 },
                if hi < 200. { 2.8 } else { 1.3 },
            );
            for j in 0..3 {
                let p = c.lerp(d, (j as f32 + 0.5) / 3.);
                m.collide(p, Vec3::new(7., (hi - lo) / 3., 7.));
            }
            let next = a + TAU / 3.;
            let pieces = if lod == Lod::Full { 5 } else { 2 };
            for i in 0..pieces {
                let point = |angle, t| radial(angle, l + (h - l) * t, lo + (hi - lo) * t);
                let t = i as f32 / pieces as f32;
                let u = (i + 1) as f32 / pieces as f32;
                for (first, last) in [(a, next), (next, a)] {
                    wire(m.part(STEEL), point(first, t), point(last, u), 1.0);
                }
                wire(m.part(STEEL), point(a, u), point(next, u), 1.1);
            }
        }
    }
    round(
        &mut m,
        [164, 168, 164],
        Vec2::ZERO,
        &[(4.8, 0.), (4.6, 343.), (5.8, 500.)],
        n,
    );
    round(
        &mut m,
        GLASS,
        Vec2::ZERO,
        &[(10., 330.), (22., 344.), (22., 351.), (17., 354.)],
        n,
    );
    round(
        &mut m,
        STEEL,
        Vec2::ZERO,
        &[(21., 350.), (22.5, 353.), (16., 357.)],
        n,
    );
    round(
        &mut m,
        GLASS,
        Vec2::ZERO,
        &[(9., 438.), (15., 446.), (15., 451.), (10., 454.)],
        n,
    );
    round(
        &mut m,
        STEEL,
        Vec2::ZERO,
        &[
            (7., 494.),
            (5., 520.),
            (4.5, 590.),
            (1.9, 610.),
            (0.6, 634.),
        ],
        n,
    );
    m
}
