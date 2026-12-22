//! Two Japanese Great Buddhas, a Florentine bridge and surveyed European/Asian building groups.
use super::castles::{block, round, taper};
use super::doors::{Door, OAK};
use super::models::{Lod, Model};
use super::parts::{face, prism};
use crate::prelude::*;
use serde::Deserialize;
use std::sync::LazyLock;
use timefly_core::deep_time::CalendarYear;

type Colour = [u8; 3];
const TIMBER: Colour = [114, 69, 46];
const TILE: Colour = [76, 82, 81];
const BRONZE: Colour = [94, 125, 108];

/// Dimensions and local baselines of the two roof tiers, with the eaves sweeping
/// upward towards their corners and a long, narrow raised ridge.
fn hipped(m: &mut Model, colour: Colour, size: Vec2, base: f32, top: f32) {
    let ring = |w: Vec2, y: f32, rise: f32| {
        [
            (-1., -1.),
            (0., -1.),
            (1., -1.),
            (1., 0.),
            (1., 1.),
            (0., 1.),
            (-1., 1.),
            (-1., 0.),
        ]
        .map(|(x, z): (f32, f32)| Vec3::new(x * w.x / 2., y + rise * (x * z).abs(), z * w.y / 2.))
    };
    let lower = ring(size, base, 0.07 * (top - base));
    let middle = ring(size * Vec2::new(0.78, 0.72), base + (top - base) * 0.23, 0.);
    let upper = ring(size * Vec2::new(0.58, 0.065), top, 0.);
    for (a, b) in [(lower, middle), (middle, upper)] {
        for i in 0..8 {
            let j = (i + 1) % 8;
            let mid = (a[i] + a[j]) / 2.;
            face(
                m.part(colour),
                &[a[i], a[j], b[j], b[i]],
                Vec3::new(mid.x, size.y, mid.z),
            );
        }
    }
    face(m.part(colour), &lower, Vec3::NEG_Y);
    face(m.part(colour), &upper, Vec3::Y);
    for i in 0..4 {
        let f = (i as f32 + 0.5) / 4.;
        let w = size.lerp(size * Vec2::new(0.58, 0.065), f);
        m.collide(
            Vec3::new(0., base + f * (top - base), 0.),
            Vec3::new(w.x, (top - base) / 4., w.y),
        );
    }
}

fn statue(m: &mut Model, lod: Lod, nara: bool, damaged: bool) {
    // Bronze figure in seated proportions. Kamakura's hands rest together in
    // meditation; Nara's right hand rises in the gesture of reassurance.
    let h = if nara { 14.98 } else { 11.3 };
    let plinth = if nara { 3.05 } else { 2.05 };
    round(
        m,
        [112, 112, 99],
        Vec2::ZERO,
        &[
            (h * 0.49, 0.),
            (h * 0.53, plinth * 0.55),
            (h * 0.46, plinth),
        ],
        if lod == Lod::Far { 8 } else { 20 },
    );
    let fig = |m: &mut Model, c, p: Vec3, r: Vec3| {
        let centre = Vec3::Y * plinth + p * h;
        crate::geometry::oval(m.part(c), centre, r * h);
        m.collide(centre, r * h * 1.66);
    };
    let c = if nara { [101, 93, 75] } else { BRONZE };
    fig(m, c, Vec3::new(0., 0.16, 0.01), Vec3::new(0.46, 0.16, 0.29));
    fig(
        m,
        c,
        Vec3::new(0., 0.42, -0.04),
        Vec3::new(0.28, 0.34, 0.15),
    );
    for s in [-1., 1.] {
        fig(
            m,
            c,
            Vec3::new(s * 0.235, 0.39, 0.03),
            Vec3::new(0.092, 0.21, 0.11),
        );
        fig(
            m,
            c,
            Vec3::new(s * 0.12, 0.24, 0.18),
            Vec3::new(0.14, 0.077, 0.075),
        );
    }
    if !damaged {
        fig(m, c, Vec3::new(0., 0.79, 0.), Vec3::new(0.14, 0.155, 0.126));
        fig(
            m,
            c,
            Vec3::new(0., 0.916, -0.013),
            Vec3::new(0.12, 0.063, 0.112),
        );
        fig(
            m,
            c,
            Vec3::new(0., 0.968, -0.012),
            Vec3::new(0.052, 0.032, 0.05),
        );
        if lod != Lod::Far {
            fig(
                m,
                c,
                Vec3::new(0., 0.79, 0.112),
                Vec3::new(0.028, 0.047, 0.028),
            );
            for s in [-1., 1.] {
                fig(
                    m,
                    c,
                    Vec3::new(s * 0.129, 0.773, 0.),
                    Vec3::new(0.028, 0.077, 0.03),
                );
            }
        }
        if nara {
            fig(
                m,
                c,
                Vec3::new(-0.26, 0.56, 0.16),
                Vec3::new(0.062, 0.109, 0.04),
            );
        }
    }
}

/// The radius (m) of the columns along the front and back of a Great Buddha's hall.
const DAIBUTSU_COLUMN_M: f32 = 0.67;

pub(super) fn daibutsu(nara: bool, width: f32, damaged: bool, lod: Lod) -> Model {
    let mut m = Model::default();
    statue(&mut m, lod, nara, damaged);
    if width > 0. {
        let h = if nara { 48.742 } else { 28. };
        let depth = if nara { 50.48 } else { 31. };
        let size = Vec2::new(width, depth);
        block(&mut m, [151, 141, 124], Vec2::ZERO, 0., 1.8, size * 0.94);
        let walls = [180, 155, 121];
        let half = size * 0.40;
        let bays = if width > 70. { 11 } else { 7 };
        let bay = size.x * 0.85 / bays as f32;
        // The doors fill the middle bay, between its two columns.
        let door = 0.5 * bay - DAIBUTSU_COLUMN_M;
        for side in [-1., 1.] {
            block(
                &mut m,
                walls,
                Vec2::new(side * half.x, 0.),
                1.8,
                h * 0.40,
                Vec2::new(1.2, 2. * half.y),
            );
            block(
                &mut m,
                walls,
                Vec2::new(side * (half.x + door) * 0.5, half.y),
                1.8,
                h * 0.40,
                Vec2::new(half.x - door, 1.2),
            );
        }
        let doorway = Door {
            at: Vec2::new(0., half.y),
            inward: Vec2::NEG_Y,
            half_m: door,
            y: [1.8, h * 0.31],
            colour: OAK,
        };
        m.hang_door(doorway);
        m.light_doorway(&doorway);
        let corner = Vec3::new(half.x, h * 0.40, half.y);
        let room = [corner.with_y(0.) * Vec3::new(-1., 1., -1.), corner];
        for side in [-0.6, 0.6] {
            let at = Vec3::new(side * half.x, h * 0.28, 0.6 * half.y);
            m.light(at, 16., room);
        }
        block(
            &mut m,
            walls,
            Vec2::new(0., -half.y),
            1.8,
            h * 0.40,
            Vec2::new(2. * half.x, 1.2),
        );
        block(
            &mut m,
            TIMBER,
            Vec2::new(0., half.y),
            h * 0.31,
            h * 0.40,
            Vec2::new(width * 0.27, 1.2),
        );
        hipped(&mut m, TILE, size, h * 0.36, h * 0.69);
        block(
            &mut m,
            TIMBER,
            Vec2::ZERO,
            h * 0.53,
            h * 0.69,
            size * Vec2::new(0.70, 0.57),
        );
        hipped(
            &mut m,
            TILE,
            size * Vec2::new(0.83, 0.71),
            h * 0.62,
            h * 0.98,
        );
        block(
            &mut m,
            [128, 118, 98],
            Vec2::ZERO,
            h * 0.97,
            h,
            Vec2::new(width * 0.49, 1.5),
        );
        if lod != Lod::Far {
            for i in 0..=bays {
                let x = (i as f32 - 0.5 * bays as f32) * bay;
                for side in [-1., 1.] {
                    round(
                        &mut m,
                        TIMBER,
                        Vec2::new(x, side * depth * 0.41),
                        &[(DAIBUTSU_COLUMN_M, 1.8), (DAIBUTSU_COLUMN_M, h * 0.4)],
                        8,
                    );
                }
            }
        }
        if nara {
            for side in [-1., 1.] {
                let x = side * width * 0.235;
                crate::geometry::taper(
                    m.part([197, 159, 60]),
                    Vec3::new(x, h, 0.),
                    Vec3::new(x + 1.6 * side, h + 2.7, 0.),
                    0.9,
                    0.2,
                );
            }
        }
    }
    m
}

pub(super) fn ponte(timber: bool, corridor: bool, lod: Lod) -> Model {
    let mut m = Model::default();
    let stone = [174, 151, 119];
    let deck = 8.2;
    if timber {
        // Reach the same quay faces as the stone bridge. The Arno cuts
        // under the southern edge of the shorter wooden deck.
        let length = 101.;
        block(&mut m, TIMBER, Vec2::ZERO, 6.8, 7.8, Vec2::new(length, 7.));
        for x in [-45., -30., -15., 0., 15., 30., 45.] {
            for z in [-2.5, 2.5] {
                block(
                    &mut m,
                    TIMBER,
                    Vec2::new(x, z),
                    -4.,
                    6.9,
                    Vec2::new(0.8, 0.8),
                );
            }
        }
        for z in [-3.3, 3.3] {
            block(
                &mut m,
                TIMBER,
                Vec2::new(0., z),
                8.3,
                8.5,
                Vec2::new(length, 0.25),
            );
            for i in -10..=10 {
                block(
                    &mut m,
                    TIMBER,
                    Vec2::new(i as f32 * 5., z),
                    7.8,
                    8.3,
                    Vec2::splat(0.2),
                );
            }
        }
        return m;
    }
    // Published clear spans 27, 30 and 27 m. Segmental masonry arches spring
    // below the deck, leaving the broad, shallow river passages flyable.
    for (centre, r, rise) in [(-32., 13.5, 3.5), (0., 15., 4.4), (32., 13.5, 3.5)] {
        let pieces = if lod == Lod::Far { 8 } else { 20 };
        for i in 0..pieces {
            let pt = |k: usize, z: f32| {
                let x = (2. * k as f32 / pieces as f32 - 1.) * r;
                let radius = (r * r + rise * rise) / (2. * rise);
                Vec3::new(
                    centre + x,
                    1.35 + rise - radius + (radius * radius - x * x).sqrt(),
                    z,
                )
            };
            let a = pt(i, -8.5);
            let b = pt(i + 1, -8.5);
            let c = pt(i + 1, 8.5);
            let d = pt(i, 8.5);
            let above = |v: Vec3| Vec3::new(v.x, deck, v.z);
            let mesh = m.part(stone);
            face(mesh, &[a, b, above(b), above(a)], Vec3::NEG_Z);
            face(mesh, &[d, c, above(c), above(d)], Vec3::Z);
            face(mesh, &[a, d, c, b], Vec3::NEG_Y);
            face(mesh, &[above(a), above(b), above(c), above(d)], Vec3::Y);
            let floor = (a.y + b.y) / 2.;
            m.collide(
                Vec3::new((a.x + b.x) / 2., (floor + deck) / 2., 0.),
                Vec3::new(b.x - a.x, deck - floor, 17.),
            );
        }
    }
    for (x, width) in [(-48., 5.), (-16.75, 3.5), (16.75, 3.5), (48., 5.)] {
        block(
            &mut m,
            stone,
            Vec2::new(x, 0.),
            -5.,
            deck,
            Vec2::new(width, 18.),
        );
    }
    for side in [-1., 1.] {
        for j in -6_i32..=6 {
            if j.abs() < 2 {
                continue;
            }
            let x = j as f32 * 7.0;
            let top = 14. + ((j + 7) % 3) as f32;
            let col = if j % 2 == 0 {
                [198, 160, 102]
            } else {
                [186, 132, 87]
            };
            let p = Vec2::new(x, side * (7.4 + (j % 2) as f32 * 0.3));
            block(&mut m, col, p, deck, top, Vec2::new(7., 7.));
            taper(
                &mut m,
                [150, 81, 60],
                p,
                top,
                top + 2.,
                Vec2::new(7.4, 7.7),
                Vec2::new(7.4, 1.),
            );
            if lod != Lod::Far {
                block(
                    &mut m,
                    [74, 65, 53],
                    p + Vec2::Y * side * 3.52,
                    deck + 1.5,
                    top - 1.,
                    Vec2::new(2.6, 0.18),
                );
            }
        }
    }
    if corridor {
        // Enclosed Medici passage on the upstream (east) edge. The centre plaza below stays free.
        for x in [-10., 0., 10.] {
            block(
                &mut m,
                stone,
                Vec2::new(x, 7.1),
                deck,
                15.,
                Vec2::new(1.3, 2.6),
            );
        }
        block(
            &mut m,
            [207, 178, 133],
            Vec2::new(0., 7.2),
            15.,
            18.9,
            Vec2::new(98., 4.5),
        );
        block(
            &mut m,
            [155, 82, 55],
            Vec2::new(0., 7.2),
            18.9,
            19.6,
            Vec2::new(99., 5.),
        );
    }
    m
}

#[derive(Deserialize)]
struct Building {
    start: i32,
    height: f32,
    roof: f32,
    kind: String,
    ring: Vec<[f32; 2]>,
}
#[derive(Deserialize)]
struct Outlines {
    castle: Vec<Building>,
    sands: Vec<Vec<[f32; 2]>>,
}
static OUTLINES: LazyLock<Outlines> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../timefly/assets/landmarks/modern-sites.json"
    ))
    .expect("mapped landmark plans")
});

fn extent(ring: &[Vec2]) -> (Vec2, Vec2) {
    let min = ring
        .iter()
        .copied()
        .fold(Vec2::splat(f32::INFINITY), Vec2::min);
    let max = ring
        .iter()
        .copied()
        .fold(Vec2::splat(f32::NEG_INFINITY), Vec2::max);
    ((min + max) * 0.5, max - min)
}

pub(super) fn castle(year: CalendarYear, lod: Lod) -> Model {
    let mut m = Model::default();
    let mut begun = OUTLINES
        .castle
        .iter()
        .filter(|part| part.start <= year)
        .peekable();
    if begun.peek().is_none() {
        // Two fragmentary predecessor sites occupied the western and eastern
        // ends of the ridge. No reconstructed medieval roofs are implied.
        for (x, z, h) in [
            (-54., -3., 5.8),
            (-44., 4., 3.),
            (20., 0., 4.2),
            (31., -5., 2.8),
        ] {
            block(
                &mut m,
                [135, 131, 110],
                Vec2::new(x, z),
                0.,
                h,
                Vec2::new(11., 2.1),
            );
            block(
                &mut m,
                [129, 124, 104],
                Vec2::new(x - 4., z + 3.),
                0.,
                h * 0.7,
                Vec2::new(2.2, 7.),
            );
        }
        return m;
    }
    for part in begun {
        let ring: Vec<_> = part.ring.iter().copied().map(Vec2::from_array).collect();
        let (p, size) = extent(&ring);
        let wall = if part.kind == "gate" {
            [161, 94, 70]
        } else {
            [221, 214, 195]
        };
        let base = part.height - part.roof;
        prism(m.part(wall), &ring, -0.5, base, true);
        m.collide(
            Vec3::new(p.x, base * 0.5, p.y),
            Vec3::new(size.x * 0.85, base, size.y * 0.85),
        );
        if part.roof > 0. {
            if part.kind == "cone" {
                round(
                    &mut m,
                    TILE,
                    p,
                    &[(size.min_element() * 0.58, base), (0.12, part.height)],
                    if lod == Lod::Far { 8 } else { 16 },
                );
            } else {
                let along_x = size.x > size.y;
                let crown = if along_x {
                    Vec2::new(size.x * 0.80, 0.6)
                } else {
                    Vec2::new(0.6, size.y * 0.8)
                };
                taper(&mut m, TILE, p, base, part.height, size, crown);
            }
        }
        if lod == Lod::Full && size.x > 10. {
            for y in [base * 0.45, base * 0.7] {
                for i in -2..=2 {
                    block(
                        &mut m,
                        [90, 83, 75],
                        p + Vec2::new(i as f32 * size.x * 0.16, size.y * 0.43),
                        y,
                        y + 1.9,
                        Vec2::new(1.0, 0.3),
                    );
                }
            }
        }
    }
    m
}

pub(super) fn sands(lod: Lod) -> Model {
    let mut m = Model::default();
    for (i, raw) in OUTLINES.sands.iter().enumerate() {
        let ring: Vec<_> = raw.iter().copied().map(Vec2::from_array).collect();
        let (p, size) = extent(&ring);
        if i == 3 {
            prism(m.part([179, 188, 181]), &ring, 190., 198., true);
            // The boat-shaped north cantilever and the pool continue past the columns.
            let grass: Vec<_> = ring.iter().map(|v| p + (*v - p) * 0.96).collect();
            prism(m.part([89, 116, 77]), &grass, 198., 198.5, false);
            for edges in ring.windows(2) {
                let (a, b) = (edges[0], edges[1]);
                let delta = b - a;
                if delta.length() > 4. {
                    let steps = (delta.length() / 10.).ceil() as usize;
                    for j in 0..steps {
                        let v = a.lerp(b, (j as f32 + 0.5) / steps as f32);
                        m.collide(Vec3::new(v.x, 194., v.y), Vec3::new(11., 8., 9.));
                    }
                }
            }
            block(
                &mut m,
                [100, 160, 164],
                p + Vec2::new(-25., -4.),
                198.5,
                199.,
                Vec2::new(126., 9.),
            );
            m.collide(
                Vec3::new(p.x, 194., p.y),
                Vec3::new(size.x * 0.86, 8., size.y * 0.42),
            );
            continue;
        }
        // The bay-facing slab is nearly vertical; the paired slab curves out
        // to the city to form the open lower atrium. Their upper floors meet.
        let length = size.x * 0.88;
        for side in [-1., 1.] {
            let offset = if side < 0. { -0.19 } else { 0.34 };
            let mut last = None;
            for (y, scale) in [(0., 1.), (38., 0.72), (75., 0.38), (115., 0.08), (191., 0.)] {
                let z = p.y + size.y * offset * scale + side * 4.;
                if let Some((lo, z0)) = last {
                    let edge = |h: f32, cz: f32| {
                        [
                            Vec3::new(p.x - length / 2., h, cz - 6.),
                            Vec3::new(p.x + length / 2., h, cz - 6.),
                            Vec3::new(p.x + length / 2., h, cz + 6.),
                            Vec3::new(p.x - length / 2., h, cz + 6.),
                        ]
                    };
                    let a = edge(lo, z0);
                    let b = edge(y, z);
                    let mat = m.part([109, 145, 151]);
                    for (j, normal) in [Vec3::NEG_Z, Vec3::X, Vec3::Z, Vec3::NEG_X]
                        .into_iter()
                        .enumerate()
                    {
                        let k = (j + 1) % 4;
                        face(mat, &[a[j], a[k], b[k], b[j]], normal);
                    }
                    face(mat, &b, Vec3::Y);
                    face(mat, &a, Vec3::NEG_Y);
                    for j in 0..4 {
                        let t = (j as f32 + 0.5) / 4.;
                        m.collide(
                            Vec3::new(p.x, lo + (y - lo) * t, z0 + (z - z0) * t),
                            Vec3::new(length, (y - lo) / 4., 12.),
                        );
                    }
                    if lod != Lod::Far {
                        let rows = if lod == Lod::Full { 10 } else { 3 };
                        for k in 0..rows {
                            let t = k as f32 / rows as f32;
                            block(
                                &mut m,
                                [186, 189, 180],
                                Vec2::new(p.x, z0 + (z - z0) * t + 6. * side),
                                lo + (y - lo) * t,
                                lo + (y - lo) * t + 0.55,
                                Vec2::new(length, 0.5),
                            );
                        }
                    }
                }
                last = Some((y, z));
            }
        }
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::deep_time::YearsBp;
    use timefly_core::landmarks::{standing_at, table::shipped};

    fn hits(m: &Model, p: Vec3) -> bool {
        m.colliders
            .iter()
            .any(|c| ((p - c.centre).abs() - c.half).max_element() <= 0.)
    }

    #[test]
    fn timber_deck_reaches_both_quays_and_supports_the_rails() {
        let m = ponte(true, false, Lod::Full);
        for x in [-50., 50.] {
            assert!(hits(&m, Vec3::new(x, 7., 0.)));
            for z in [-3.3, 3.3] {
                assert!(hits(&m, Vec3::new(x, 8., z)));
            }
        }
        assert!(!hits(&m, Vec3::new(7.5, 4., 0.)));
    }

    #[test]
    fn market_bridge_keeps_the_arches_and_street_open() {
        for lod in [Lod::Full, Lod::Mid, Lod::Far] {
            let m = ponte(false, true, lod);
            for x in [-32., 0., 32.] {
                assert!(!hits(&m, Vec3::new(x, 2., 0.)));
                assert!(hits(&m, Vec3::new(x, 7.9, 0.)));
            }
            assert!(!hits(&m, Vec3::new(30., 11., 0.)));
            assert!(hits(&m, Vec3::new(30., 17., 7.2)));
        }
    }

    #[test]
    fn tokyo_towers_resolve_independently_and_nara_loses_its_hall() {
        let stage = |id: &str, year| {
            let e = shipped().entries.iter().find(|e| e.id == id).unwrap();
            standing_at(e, YearsBp::of_year(year))
        };
        assert!(stage("tokyo-tower", 1929).is_none());
        assert!(stage("tokyo-tower", 1991).is_some());
        assert!(stage("tokyo-skytree", 1991).is_none());
        assert!(stage("tokyo-skytree", 2026).is_some());
        for (y, w) in [
            (1026, 88.),
            (1181, 0.),
            (1526, 88.),
            (1568, 0.),
            (1776, 57.012),
        ] {
            let got = f64::from(
                crate::models::typed!(stage("nara-daibutsu", y).unwrap().params, Daibutsu)
                    .hall_width_m,
            );
            assert!((got - w).abs() < 0.01, "{y}: {got}");
        }
        assert!(stage("ponte-vecchio", 1334).is_none());
        assert_eq!(
            stage("chrysler-building", 1929).unwrap().state,
            timefly_core::landmarks::State::Begun
        );
    }

    #[test]
    fn the_skybridge_and_bamboo_spire_have_clear_silhouettes() {
        let petronas = super::super::city_towers::petronas(Lod::Mid);
        assert!(!hits(&petronas, Vec3::new(0., 110., 0.)));
        assert!(hits(&petronas, Vec3::new(0., 173., 0.)));
        let taipei = super::super::city_towers::taipei(Lod::Far);
        let height = taipei.triangles().flatten().map(|p| p.y).fold(0., f32::max);
        assert!((height - 508.).abs() < 0.1);
    }
}
