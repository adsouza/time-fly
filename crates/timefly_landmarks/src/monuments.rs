//! Round, tapered and open elements rising from the surveyed plans of Karnak, Borobudur
//! and Brasília. Dimensions are in the same east–south frame as the outlines.
use super::models::{Lod, Model};
use super::parts::{face, lathe, prism};
use crate::prelude::*;
use std::sync::LazyLock;
use timefly_core::landmarks::params::phases::Raised;

const SANDSTONE: [u8; 3] = [200, 171, 132];
const ANDESITE: [u8; 3] = [123, 121, 111];
const MARBLE: [u8; 3] = [222, 224, 217];
static STUPAS: LazyLock<Vec<[f32; 4]>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../data/landmarks/sites/borobudur-stupas.json"
    ))
    .expect("Borobudur's mapped stupa centres")
});

pub(super) fn details(
    m: &mut Model,
    site: &str,
    raised: &[Raised],
    lod: Lod,
    shift: impl Fn(f32, f32) -> f32,
) {
    match site {
        "karnak" => karnak(m, raised, lod),
        "borobudur" => borobudur(m, raised, lod),
        "brasilia" => capital(m, lod, shift),
        _ => {}
    }
}

fn karnak(m: &mut Model, raised: &[Raised], lod: Lod) {
    for (c, h, obelisk) in [
        (Vec2::new(19.7, 52.5), 21.8, Raised::ThutmoseObelisk),
        (Vec2::new(48.5, 52.4), 29.5, Raised::HatshepsutObelisk),
    ] {
        if !raised.contains(&obelisk) {
            continue;
        }
        lathe(
            m.part([174, 125, 100]),
            c,
            &[(2.6, 0.), (2.6, 1.1), (1.75, 1.1), (1.1, h - 2.), (0., h)],
            4,
            std::f32::consts::FRAC_PI_4,
        );
        m.collide(Vec3::new(c.x, h / 2., c.y), Vec3::new(2.4, h, 2.4));
    }
    if !raised.contains(&Raised::HypostyleHall) {
        return;
    }
    let along = Vec2::new(0.892, 0.452);
    let across = Vec2::new(-along.y, along.x);
    let centre = Vec2::new(-17.3, 24.7);
    let mut columns = Vec::with_capacity(134);
    for sign in [-1., 1.] {
        for i in 0..6 {
            columns.push((
                centre + along * ((i as f32 - 2.5) * 8.7) + across * (sign * 4.5),
                21.,
                1.64,
                true,
            ));
        }
        for i in 0..7 {
            for j in 0..9 {
                if i == 6 && (j == 0 || j == 8) {
                    continue;
                }
                columns.push((
                    centre
                        + along * ((j as f32 - 4.) * 5.5)
                        + across * (sign * (10.0 + i as f32 * 5.65)),
                    13.8,
                    1.25,
                    false,
                ));
            }
        }
    }
    debug_assert_eq!(columns.len(), 134);
    let b = m.part(SANDSTONE);
    for &(c, h, r, open) in &columns {
        let cap = if open { r * 1.85 } else { r * 1.22 };
        lathe(
            b,
            c,
            &[
                (r * 1.18, 0.),
                (r * 1.18, 0.65),
                (r, 0.72),
                (r * 0.88, h * 0.80),
                (cap, h * 0.94),
                (cap * 0.94, h),
            ],
            if lod == Lod::Full { 12 } else { 8 },
            0.,
        );
    }
    for (c, h, r, _) in columns {
        m.collide(
            Vec3::new(c.x, h * 0.5, c.y),
            Vec3::new(r * 1.75, h, r * 1.75),
        );
    }
    // The raised clerestory supported the central aisle's roof above the lower side aisles.
    if raised.contains(&Raised::Clerestory) {
        let limits = [
            centre - along * 26. - across * 6.,
            centre + along * 26. - across * 6.,
            centre + along * 26. + across * 6.,
            centre - along * 26. + across * 6.,
        ];
        prism(m.part([175, 152, 117]), &limits, 21., 22.4, true);
        m.collide(
            Vec3::new(centre.x, 21.7, centre.y),
            Vec3::new(40., 1.4, 11.),
        );
    }
}

fn borobudur(m: &mut Model, raised: &[Raised], lod: Lod) {
    let whole = !raised.contains(&Raised::BrokenStupas);
    let sides = if lod == Lod::Full { 16 } else { 8 };
    let b = m.part(ANDESITE);
    for (i, &[x, z, y, r]) in STUPAS.iter().enumerate() {
        let r = r * 1.55;
        let h = if whole || i % 4 != 0 { 3.35 } else { 1.5 };
        lathe(
            b,
            Vec2::new(x, z),
            &[
                (r, y),
                (r, y + 0.3),
                (r * 0.95, y + h * 0.34),
                (r * 0.69, y + h * 0.61),
                (r * 0.27, y + h * 0.70),
                (r * 0.25, y + h * 0.85),
                (0., y + h),
            ],
            sides,
            0.,
        );
    }
    let centre = Vec2::new(4.2, 7.8);
    lathe(
        b,
        centre,
        &[
            (8.8, 26.),
            (8.8, 27.),
            (7.4, 27.5),
            (6.8, 30.),
            (5., 32.5),
            (2.8, 34.),
            (2., 34.),
            (1.45, 36.),
            (0.55, 38.),
            (0., 39.),
        ],
        sides * 2,
        0.,
    );
    m.collide(Vec3::new(centre.x, 31., centre.y), Vec3::new(12., 10., 12.));
    for &[x, z, y, r] in STUPAS.iter() {
        m.collide(Vec3::new(x, y + 1.1, z), Vec3::new(r * 2.2, 2.2, r * 2.2));
    }
    if lod == Lod::Full {
        // Dark diamond-shaped perforations follow the circular walls of each bell.
        let hollows = m.part([69, 66, 60]);
        for &[x, z, y, r] in STUPAS.iter() {
            for j in 0..12 {
                let a = std::f32::consts::TAU * j as f32 / 12.;
                let n = Vec3::new(a.cos(), 0., a.sin());
                let side = Vec3::new(-n.z, 0., n.x) * r * 0.19;
                let mid = Vec3::new(x, y + 1.3, z) + n * (r * 1.45);
                face(
                    hollows,
                    &[
                        mid - Vec3::Y * 0.3 + n * 0.09,
                        mid + side,
                        mid + Vec3::Y * 0.3 - n * 0.09,
                        mid - side,
                    ],
                    n,
                );
            }
        }
    }
    if raised.contains(&Raised::Overgrowth) {
        let b = m.part([79, 101, 58]);
        for (i, &[x, z, y, r]) in STUPAS.iter().enumerate().step_by(3) {
            lathe(
                b,
                Vec2::new(x + r * 1.5, z),
                &[
                    (r * 1.8, y),
                    (r * 1.55, y + 2.),
                    (r * 0.9, y + 3.4),
                    (0., y + 4.5 + (i % 4) as f32),
                ],
                7,
                0.,
            );
        }
    }
}

fn capital(m: &mut Model, lod: Lod, shift: impl Fn(f32, f32) -> f32) {
    let n = if lod == Lod::Full { 40 } else { 20 };
    let mut congress = |c: Vec2, profile: &[(f32, f32)]| {
        let floor = shift(c.x, c.y);
        let rings = profile
            .iter()
            .map(|&(r, y)| (r, y + floor))
            .collect::<Vec<_>>();
        lathe(m.part(MARBLE), c, &rings, n, 0.);
        let ymax = rings.last().unwrap().1;
        m.collide(
            Vec3::new(c.x, (floor + 9. + ymax) * 0.5, c.y),
            Vec3::new(27., ymax - floor - 9., 27.),
        );
    };
    congress(
        Vec2::new(2445., 611.),
        &[(20., 9.), (19., 13.), (15., 17.), (9., 20.), (0., 21.)],
    );
    congress(
        Vec2::new(2413., 707.),
        &[(5., 9.), (11., 10.), (17., 13.), (20., 17.)],
    );
}
