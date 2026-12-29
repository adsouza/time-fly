//! Ground marks in the terrain's paint (landmark plan Task 12): the Nazca lines' figures and
//! cleared fields ([`timefly_core::landmarks::marks`]) drawn as paler ground, and the painted
//! canals' water with its quay edges (Amsterdam's;
//! [`timefly_core::landmarks::canals::water_marks`]).
//!
//! The marks ride in the patch buffer after the clearings' section ([`super::clearings`]), in a
//! section of [`MARK_SLOTS`] slots of the patch stride, read by `ground_marks` in
//! `terrain.wesl`:
//!
//! | slots | content |
//! |---|---|
//! | 1 | header: `cells = [marks, refs, 0, 0]`, `morph = [window min x, window min z, bucket m, buckets a side]` |
//! | [`MARK_BUCKET_SLOTS`] | the window's buckets, four `u32`s a slot: `first ref << 16 \| ref count`, or `sub-table << 16 \| 0xffff` for a busy bucket split into [`MARK_SUB`]² sub-buckets |
//! | [`MARK_SUB_SLOTS`] | the sub-tables, [`MARK_SUB`]² entries each (`first ref << 16 \| ref count`), rows from the bucket's minimum corner |
//! | [`MARK_REF_SLOTS`] | the references, four mark indices a slot |
//! | [`MAX_MARKS`] | the marks: a stroke `cells = [half-width at a, half-width at b, strength, 0]` (`f32` bits but the last), `morph = [a x, a z, b x, b z]`; a fill `cells = [c x, c z, strength, 1]`, `morph = [a x, a z, b x, b z]`; a canal's water `cells = [half-width at a, quay edge width, half-width at b, 2]`, `morph = [a x, a z, b x, b z]` |
//!
//! The window is [`MARK_BUCKETS`]² buckets of [`MARK_BUCKET_M`] round the camera's ground, snapped
//! to [`MARK_RECENTRE_M`] ([`window_focus`]): the marks are fixed for a region and a date, so the
//! section is written when the region changes or the camera crosses into another snapped cell. A
//! region's painted canals can run 100 km and more (the Rideau's), past any one window, so the
//! window follows the fly, as the clearings do, and holds the marks nearest it. A
//! bucket references every mark that comes within [`MARK_EDGE_M`] of it; one holding more than
//! [`SUBDIVIDE_OVER`] (a figure: the Spiral packs 363 strokes into 54 m) is split, so a pixel
//! walks tens of strokes, not hundreds (the first renders: +12 ms a frame over the Spiral).

use bevy::math::DVec2;
use timefly_core::landmarks::marks::{Mark, QUAY_EDGE_M};

use super::material::PatchInstance;

/// The most marks the paint knows (the nearest the window's middle are kept).
pub const MAX_MARKS: usize = 4_096;
/// Buckets along each side of the window.
pub const MARK_BUCKETS: usize = 64;
/// A bucket's side (m): small, since a figure packs a few hundred strokes into 100 m, yet
/// the window (25.6 km) holds the Nazca figures from the Hummingbird to the Whale.
pub const MARK_BUCKET_M: f32 = 400.0;
/// The most references (sub-buckets' included).
pub const MAX_MARK_REFS: usize = 32_768;
/// Sub-buckets along each side of a split bucket (6.25 m each).
pub const MARK_SUB: usize = 64;
/// The most split buckets.
pub const MAX_SUB_TABLES: usize = 16;
/// A sub-bucket references the marks within this (m) of it: the soft edge of a pixel a few
/// metres across, past which a 1.2 m line covers too little of it to show.
pub const SUB_EDGE_M: f64 = 1.5;
/// A bucket referencing more marks than this is split.
pub const SUBDIVIDE_OVER: usize = 48;
/// Slots holding the bucket table.
pub const MARK_BUCKET_SLOTS: usize = MARK_BUCKETS * MARK_BUCKETS / 4;
/// Slots holding the sub-tables.
pub const MARK_SUB_SLOTS: usize = MAX_SUB_TABLES * MARK_SUB * MARK_SUB / 4;
/// Slots holding the references.
pub const MARK_REF_SLOTS: usize = MAX_MARK_REFS / 4;
/// The section's slots: the header, the buckets, the sub-tables, the references and the marks.
pub const MARK_SLOTS: usize = 1 + MARK_BUCKET_SLOTS + MARK_SUB_SLOTS + MARK_REF_SLOTS + MAX_MARKS;
/// How strongly a fill (a cleared field) pales the ground, against a stroke's 1: a whole field
/// lifted as far as a line read near white from 600 m.
pub const FILL_STRENGTH: f32 = 0.55;
/// The paint's soft edge reaches this far (m) outside a mark (a pixel's footprint at the range
/// where a 1 m line still shows), so a bucket references every mark within it.
pub const MARK_EDGE_M: f64 = 4.0;

/// The window re-centres on the camera's ground when the camera moves into another square of
/// this side (m): the window's 25.6 km keep every mark within 10 km of the camera.
pub const MARK_RECENTRE_M: f64 = 2_000.0;

/// The window's centre for a camera at region-local `x`, `z` (m): snapped to
/// [`MARK_RECENTRE_M`], so it moves only every few kilometres.
pub fn window_focus(x: f64, z: f64) -> [f64; 2] {
    [
        (x / MARK_RECENTRE_M).round() * MARK_RECENTRE_M,
        (z / MARK_RECENTRE_M).round() * MARK_RECENTRE_M,
    ]
}

/// The buffer section for `marks` (module docs) with the window round the marks' middle.
pub fn mark_slots(marks: &[Mark]) -> Vec<PatchInstance> {
    let (lo, hi) = marks.iter().fold(
        (DVec2::splat(f64::INFINITY), DVec2::splat(f64::NEG_INFINITY)),
        |(lo, hi), m| {
            let (a, b) = m.bounds();
            (lo.min(a), hi.max(b))
        },
    );
    mark_slots_at(marks, (lo + hi) / 2.0)
}

/// The buffer section for `marks` (module docs) with the window round `middle` (region-local
/// m), keeping the marks nearest it: always [`MARK_SLOTS`] slots, all zeros without a mark.
pub fn mark_slots_at(marks: &[Mark], middle: DVec2) -> Vec<PatchInstance> {
    let mut slots = vec![PatchInstance::default(); MARK_SLOTS];
    if marks.is_empty() {
        return slots;
    }
    let side = f64::from(MARK_BUCKET_M);
    let n = MARK_BUCKETS as i64;
    let min = ((middle / side).round() - n as f64 / 2.0) * side;
    // Each mark's buckets: those in its bounds, widened by the edge, that come within the edge
    // of it (a long line passes a thin diagonal of its bounds).
    let half_diagonal = side * std::f64::consts::FRAC_1_SQRT_2;
    let reach = |m: &Mark| -> Vec<u32> {
        let (a, b) = m.bounds();
        let i0 = (((a - MARK_EDGE_M - min) / side).floor()).max(DVec2::ZERO);
        let i1 = (((b + MARK_EDGE_M - min) / side).floor()).min(DVec2::splat((n - 1) as f64));
        let mut out = Vec::new();
        for z in i0.y as i64..=i1.y as i64 {
            for x in i0.x as i64..=i1.x as i64 {
                let centre = min + (DVec2::new(x as f64, z as f64) + 0.5) * side;
                if m.distance(centre) <= half_diagonal + MARK_EDGE_M {
                    out.push((z * n + x) as u32);
                }
            }
        }
        out
    };
    let mut order: Vec<(f64, usize, Vec<u32>)> = marks
        .iter()
        .enumerate()
        .map(|(i, m)| (m.distance(middle), i, reach(m)))
        .filter(|(_, _, b)| !b.is_empty())
        .collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut buckets: Vec<Vec<u32>> = vec![Vec::new(); MARK_BUCKETS * MARK_BUCKETS];
    let (mut kept, mut refs) = (Vec::new(), 0usize);
    for (_, i, list) in order {
        if kept.len() == MAX_MARKS || refs + list.len() > MAX_MARK_REFS {
            break;
        }
        let k = kept.len() as u32;
        kept.push(i);
        refs += list.len();
        for b in list {
            buckets[b as usize].push(k);
        }
    }
    if kept.is_empty() {
        return slots;
    }
    // Split the busiest buckets first, while the sub-tables and the references last.
    let sub_side = side / MARK_SUB as f64;
    let sub_reach = sub_side * std::f64::consts::FRAC_1_SQRT_2 + SUB_EDGE_M;
    let mut busy: Vec<usize> = (0..buckets.len())
        .filter(|&b| buckets[b].len() > SUBDIVIDE_OVER)
        .collect();
    busy.sort_by_key(|&b| std::cmp::Reverse(buckets[b].len()));
    let mut split: Vec<(usize, Vec<Vec<u32>>)> = Vec::new();
    for b in busy {
        if split.len() == MAX_SUB_TABLES {
            break;
        }
        let corner = min + DVec2::new((b as i64 % n) as f64, (b as i64 / n) as f64) * side;
        let subs: Vec<Vec<u32>> = (0..MARK_SUB * MARK_SUB)
            .map(|s| {
                let centre = corner
                    + (DVec2::new((s % MARK_SUB) as f64, (s / MARK_SUB) as f64) + 0.5) * sub_side;
                buckets[b]
                    .iter()
                    .copied()
                    .filter(|&k| marks[kept[k as usize]].distance(centre) <= sub_reach)
                    .collect()
            })
            .collect();
        let added: usize = subs.iter().map(Vec::len).sum::<usize>();
        if refs - buckets[b].len() + added > MAX_MARK_REFS {
            continue;
        }
        refs = refs - buckets[b].len() + added;
        split.push((b, subs));
    }
    slots[0] = PatchInstance {
        cells: [kept.len() as u32, refs as u32, 0, 0],
        morph: [
            min.x as f32,
            min.y as f32,
            MARK_BUCKET_M,
            MARK_BUCKETS as f32,
        ],
    };
    let (bucket0, sub0) = (1, 1 + MARK_BUCKET_SLOTS);
    let ref0 = sub0 + MARK_SUB_SLOTS;
    let mark0 = ref0 + MARK_REF_SLOTS;
    let mut next = 0usize;
    let mut put = |slots: &mut [PatchInstance], list: &[u32]| -> u32 {
        let first = next as u32;
        for &k in list {
            slots[ref0 + next / 4].cells[next % 4] = k;
            next += 1;
        }
        (first << 16) | list.len() as u32
    };
    for (b, list) in buckets.iter().enumerate() {
        let entry = match split.iter().position(|(sb, _)| *sb == b) {
            Some(t) => {
                for (s, sub) in split[t].1.iter().enumerate() {
                    let e = t * MARK_SUB * MARK_SUB + s;
                    slots[sub0 + e / 4].cells[e % 4] = put(&mut slots, sub);
                }
                ((t as u32) << 16) | 0xffff
            }
            None => put(&mut slots, list),
        };
        slots[bucket0 + b / 4].cells[b % 4] = entry;
    }
    for (k, &i) in kept.iter().enumerate() {
        slots[mark0 + k] = match marks[i] {
            Mark::Stroke { a, b, half } => PatchInstance {
                cells: [
                    (half[0] as f32).to_bits(),
                    (half[1] as f32).to_bits(),
                    1.0f32.to_bits(),
                    0,
                ],
                morph: [a.x as f32, a.y as f32, b.x as f32, b.y as f32],
            },
            Mark::Fill { a, b, c } | Mark::Chalk { a, b, c } => PatchInstance {
                cells: [
                    (c.x as f32).to_bits(),
                    (c.y as f32).to_bits(),
                    if matches!(marks[i], Mark::Chalk { .. }) {
                        1.0f32
                    } else {
                        FILL_STRENGTH
                    }
                    .to_bits(),
                    if matches!(marks[i], Mark::Chalk { .. }) {
                        3
                    } else {
                        1
                    },
                ],
                morph: [a.x as f32, a.y as f32, b.x as f32, b.y as f32],
            },
            Mark::Water { a, b, half } => PatchInstance {
                cells: [
                    (half[0] as f32).to_bits(),
                    (QUAY_EDGE_M as f32).to_bits(),
                    (half[1] as f32).to_bits(),
                    2,
                ],
                morph: [a.x as f32, a.y as f32, b.x as f32, b.y as f32],
            },
        };
    }
    slots
}

/// Says in the section's first slot (`cells[2]`) whether its canals are a lagoon city's, which the
/// paint draws in the lagoon's green (`LAGOON_WATER` in `terrain.wesl`).
pub fn set_lagoon(slots: &mut [PatchInstance], lagoon: bool) {
    slots[0].cells[2] = u32::from(lagoon);
}

/// How much `(x, z)` is marked, as the shader reads `slots` for a pixel `footprint` metres
/// across (the tests' mirror of `ground_marks`'s paler ground).
#[cfg(test)]
pub fn marked_at(slots: &[PatchInstance], x: f32, z: f32, footprint: f32) -> f32 {
    covers_at(slots, x, z, footprint)[0]
}

/// How much of `(x, z)` a painted canal's water and its quay edges cover, as `ground_marks`
/// reads them.
#[cfg(test)]
pub fn water_at(slots: &[PatchInstance], x: f32, z: f32, footprint: f32) -> [f32; 2] {
    let [_, water, quay, _] = covers_at(slots, x, z, footprint);
    [water, quay]
}

/// Ground-mark coverage in shader order: paler ground, canal water, quay edge, chalk.
#[cfg(test)]
fn covers_at(slots: &[PatchInstance], x: f32, z: f32, footprint: f32) -> [f32; 4] {
    let head = slots[0];
    if head.cells[0] == 0 {
        return [0.0; 4];
    }
    let n = head.morph[3] as i64;
    let bx = ((x - head.morph[0]) / head.morph[2]).floor() as i64;
    let bz = ((z - head.morph[1]) / head.morph[2]).floor() as i64;
    if bx < 0 || bz < 0 || bx >= n || bz >= n {
        return [0.0; 4];
    }
    let b = (bz * n + bx) as usize;
    let sub0 = 1 + MARK_BUCKET_SLOTS;
    let ref0 = sub0 + MARK_SUB_SLOTS;
    let mark0 = ref0 + MARK_REF_SLOTS;
    let mut packed = slots[1 + b / 4].cells[b % 4];
    if packed & 0xffff == 0xffff {
        let sub_m = head.morph[2] / MARK_SUB as f32;
        let corner = [
            head.morph[0] + bx as f32 * head.morph[2],
            head.morph[1] + bz as f32 * head.morph[2],
        ];
        let sx = (((x - corner[0]) / sub_m).floor() as usize).min(MARK_SUB - 1);
        let sz = (((z - corner[1]) / sub_m).floor() as usize).min(MARK_SUB - 1);
        let e = (packed >> 16) as usize * MARK_SUB * MARK_SUB + sz * MARK_SUB + sx;
        packed = slots[sub0 + e / 4].cells[e % 4];
    }
    let (start, count) = ((packed >> 16) as usize, (packed & 0xffff) as usize);
    let aa = (0.5 * footprint).max(0.05);
    let p = Vec2::new(x, z);
    let mut cover = [0.0f32; 4];
    let mut fill = 0.0f32;
    for r in start..start + count {
        let k = slots[ref0 + r / 4].cells[r % 4] as usize;
        let m = slots[mark0 + k];
        let a = Vec2::new(m.morph[0], m.morph[1]);
        let b = Vec2::new(m.morph[2], m.morph[3]);
        let strength = f32::from_bits(m.cells[2]);
        if m.cells[3] == 2 {
            let ab = b - a;
            let t = ((p - a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
            let d = (p - (a + ab * t)).length();
            let half = f32::from_bits(m.cells[0])
                + (f32::from_bits(m.cells[2]) - f32::from_bits(m.cells[0])) * t;
            let edge = f32::from_bits(m.cells[1]);
            let band = |h: f32| ((h + aa - d) / (2.0 * aa)).clamp(0.0, 1.0) * (h / aa).min(1.0);
            let water = band(half);
            cover[1] = cover[1].max(water);
            cover[2] = cover[2].max((band(half + edge) - water).max(0.0));
            continue;
        }
        let c = strength
            * if m.cells[3] == 0 {
                let ab = b - a;
                let t = ((p - a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
                let half = f32::from_bits(m.cells[0])
                    + (f32::from_bits(m.cells[1]) - f32::from_bits(m.cells[0])) * t;
                let d = (p - (a + ab * t)).length();
                ((half + aa - d) / (2.0 * aa)).clamp(0.0, 1.0) * (half / aa).min(1.0)
            } else {
                let c = Vec2::new(f32::from_bits(m.cells[0]), f32::from_bits(m.cells[1]));
                let out = [(a, b), (b, c), (c, a)]
                    .iter()
                    .map(|&(p0, p1)| {
                        let e = p1 - p0;
                        (p - p0).dot(Vec2::new(e.y, -e.x)) / e.length().max(1e-6)
                    })
                    .fold(f32::MIN, f32::max);
                ((aa - out) / (2.0 * aa)).clamp(0.0, 1.0)
            };
        if m.cells[3] == 0 {
            cover[0] = cover[0].max(c);
        } else if m.cells[3] == 3 {
            cover[3] = (cover[3] + c).min(1.0);
        } else {
            fill = (fill + c).min(strength);
        }
    }
    cover[0] = cover[0].max(fill);
    // A quay edge never paints over another canal's water.
    cover[2] = cover[2].min(1.0 - cover[1]);
    cover
}

#[cfg(test)]
use bevy::math::Vec2;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chalk_and_subsoil_have_independent_coverage() {
        let (a, b, c) = (DVec2::ZERO, DVec2::X * 20., DVec2::Y * 20.);
        let chalk = mark_slots(&[Mark::Chalk { a, b, c }]);
        assert_eq!(covers_at(&chalk, 3., 3., 0.5), [0., 0., 0., 1.]);
        assert_eq!(covers_at(&chalk, 16., 16., 0.5), [0.; 4]);
        let subsoil = mark_slots(&[Mark::Fill { a, b, c }]);
        assert_eq!(
            covers_at(&subsoil, 3., 3., 0.5),
            [FILL_STRENGTH, 0., 0., 0.]
        );
    }

    #[test]
    fn an_empty_section_is_zeros() {
        let slots = mark_slots(&[]);
        assert_eq!(slots.len(), MARK_SLOTS);
        assert_eq!(slots[0].cells[0], 0);
        assert_eq!(marked_at(&slots, 0.0, 0.0, 1.0), 0.0);
    }

    #[test]
    fn canal_water_paints_its_width_and_quays() {
        // A canal 25 m wide running east along z = 100.
        let marks = [Mark::Water {
            a: DVec2::new(-500.0, 100.0),
            b: DVec2::new(500.0, 100.0),
            half: [12.5; 2],
        }];
        let slots = mark_slots(&marks);
        assert_eq!(slots[0].cells[0], 1);
        // Mid-channel, close up: water, no quay, and no paler ground.
        assert_eq!(water_at(&slots, 0.0, 100.0, 0.5), [1.0, 0.0]);
        assert_eq!(marked_at(&slots, 0.0, 100.0, 0.5), 0.0);
        // On the quay's stone edge, just past the water; past the edge, nothing.
        let [water, quay] = water_at(&slots, 0.0, 100.0 + 12.5 + 0.75, 0.2);
        assert!(water < 0.01 && quay > 0.99, "{water} {quay}");
        assert_eq!(water_at(&slots, 0.0, 100.0 + 12.5 + 3.0, 0.2), [0.0, 0.0]);
        // From afar (a pixel 100 m across) the canal is a quarter of a pixel's colour.
        let [far, _] = water_at(&slots, 0.0, 100.0, 100.0);
        assert!((0.15..0.35).contains(&far), "{far}");
    }

    #[test]
    fn strokes_and_fills_paint_where_they_lie() {
        let marks = [
            Mark::Stroke {
                a: DVec2::new(-3_000.0, 100.0),
                b: DVec2::new(3_000.0, 900.0),
                half: [0.6, 0.6],
            },
            Mark::Fill {
                a: DVec2::new(500.0, -500.0),
                b: DVec2::new(700.0, -500.0),
                c: DVec2::new(500.0, -300.0),
            },
        ];
        let slots = mark_slots(&marks);
        assert_eq!(slots[0].cells[0], 2);
        // On the line, close up: fully marked; 3 m off it: not at all.
        assert!(marked_at(&slots, 0.0, 500.0, 0.2) > 0.99);
        assert_eq!(marked_at(&slots, 0.0, 503.0, 0.2), 0.0);
        // Far off, a pixel 10 m across sees the 1.2 m line as a faint share.
        let far = marked_at(&slots, 0.0, 500.0, 10.0);
        assert!(far > 0.05 && far < 0.2, "{far}");
        // Inside the triangle and outside it.
        assert!(marked_at(&slots, 550.0, -450.0, 0.5) > 0.99 * FILL_STRENGTH);
        assert_eq!(marked_at(&slots, 690.0, -310.0, 0.5), 0.0);
        // The long line touches only the buckets along it, not its whole bounds.
        let refs = slots[0].cells[1] as usize;
        assert!(refs < 6_000 / 250 * 3, "{refs}");
    }

    #[test]
    fn a_filled_geoglyph_has_no_seam_between_its_triangles() {
        let p = DVec2::new;
        let slots = mark_slots(&[
            Mark::Fill {
                a: p(0., 0.),
                b: p(10., 0.),
                c: p(10., 10.),
            },
            Mark::Fill {
                a: p(0., 0.),
                b: p(10., 10.),
                c: p(0., 10.),
            },
        ]);
        for x in [4.75, 5., 5.25] {
            assert!((marked_at(&slots, x, 5., 1.) - FILL_STRENGTH).abs() < 1e-5);
        }
        assert_eq!(marked_at(&slots, 12., 5., 1.), 0.);
    }

    /// The marks round the region's centre: one town's canals, without those of another in reach
    /// (Bruges' from Amsterdam, Wuzhen's and Nanxun's from Suzhou), which the window never holds
    /// with them.
    fn round_the_town(mut marks: Vec<Mark>) -> Vec<Mark> {
        marks.retain(|m| m.distance(DVec2::ZERO) < 12_000.0);
        marks
    }

    #[test]
    fn amsterdams_canals_fit_the_section() {
        use timefly_core::deep_time::YearsBp;
        use timefly_core::geo::{geo_to_render, latlon_to_geo};
        use timefly_core::landmarks::canals::{for_region, water_marks};
        use timefly_core::region::grid::RegionSpec;
        // The canal ring at Present, from a region centred on the Dam.
        let spec = RegionSpec::new(
            geo_to_render(latlon_to_geo(52.3731, 4.8932)),
            YearsBp::of_year(2026),
            7,
        );
        let marks = round_the_town(water_marks(&for_region(
            crate::region::canals::courses(),
            &spec,
        )));
        assert!(marks.len() > 200, "{}", marks.len());
        let slots = mark_slots(&marks);
        assert_eq!(slots[0].cells[0] as usize, marks.len());
        assert!((slots[0].cells[1] as usize) < MAX_MARK_REFS / 2);
        // Water mid-channel on the Herengracht at the Golden Bend (its course crosses 4.8932 E
        // at 52.36512 N), and none on the houses' side of the quay street 50 m north of it.
        let basis = spec.frame().basis();
        let local = |lat, lon| {
            let (x, z) = basis
                .dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))
                .unwrap();
            (x as f32, z as f32)
        };
        let on_canal = (0..16)
            .map(|k| local(52.36505 + 0.00001 * f64::from(k), 4.8932))
            .map(|(x, z)| water_at(&slots, x, z, 0.5)[0])
            .fold(0.0, f32::max);
        assert!(on_canal > 0.99, "{on_canal}");
        let (x, z) = local(52.36557, 4.8932);
        assert_eq!(water_at(&slots, x, z, 0.5), [0.0, 0.0]);
        // In 1526 the ring wasn't dug: no water there.
        let old = RegionSpec {
            snapshot: YearsBp::of_year(1526),
            ..spec
        };
        let old_slots = mark_slots(&water_marks(&for_region(
            crate::region::canals::courses(),
            &old,
        )));
        let dry = (0..16)
            .map(|k| local(52.36505 + 0.00001 * f64::from(k), 4.8932))
            .map(|(x, z)| water_at(&old_slots, x, z, 0.5)[0])
            .fold(0.0, f32::max);
        assert_eq!(dry, 0.0);
    }

    /// Venice's rii and Grand Canal, painted from a region centred on the Rialto: water under
    /// the bridge and on the Rio Novo at Present; the Rio Novo not yet dug in 1929, and the Rio
    /// Terà Lista di Spagna a rio in 1776, filled by 1929.
    #[test]
    fn venices_canals_fit_the_section() {
        use timefly_core::deep_time::YearsBp;
        use timefly_core::geo::{geo_to_render, latlon_to_geo};
        use timefly_core::landmarks::canals::{for_region, water_marks};
        use timefly_core::region::grid::RegionSpec;
        let spec = RegionSpec::new(
            geo_to_render(latlon_to_geo(45.4381, 12.3359)),
            YearsBp::of_year(2026),
            7,
        );
        let basis = spec.frame().basis();
        let local = |lat, lon| {
            let (x, z) = basis
                .dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))
                .unwrap();
            (x as f32, z as f32)
        };
        let slots_at = |year: i32| {
            let at = RegionSpec {
                snapshot: YearsBp::of_year(year),
                ..spec
            };
            let marks = water_marks(&for_region(crate::region::canals::courses(), &at));
            let slots = mark_slots(&marks);
            assert_eq!(slots[0].cells[0] as usize, marks.len());
            assert!((slots[0].cells[1] as usize) < MAX_MARK_REFS / 2);
            (marks.len(), slots)
        };
        let water = |slots: &[PatchInstance], lat, lon| {
            let (x, z) = local(lat, lon);
            water_at(slots, x, z, 0.5)[0]
        };
        let (count, now) = slots_at(2026);
        assert!(count > 500, "{count}");
        assert!(water(&now, 45.4381, 12.3359) > 0.99);
        assert!(water(&now, 45.438036, 12.3359744) > 0.99);
        // The narrowed Grand Canal leaves both Rialto bridge landings (±24 m along 129°) dry.
        let (cx, cz) = local(45.438036, 12.3359744);
        let yaw = 129.0f64.to_radians();
        let (ax, az) = (yaw.sin() as f32, -yaw.cos() as f32);
        for side in [-24.0f32, 24.0] {
            assert_eq!(
                water_at(&now, cx + ax * side, cz + az * side, 0.5)[0],
                0.0,
                "landing at {side}"
            );
        }
        assert!(water(&now, 45.436228, 12.320655) > 0.99);
        // A house's yard between the Rio Novo and the Grand Canal: dry.
        assert_eq!(water(&now, 45.4378, 12.3225), 0.0);
        let (_, then) = slots_at(1929);
        assert_eq!(water(&then, 45.436228, 12.320655), 0.0);
        assert_eq!(water(&then, 45.441845, 12.323017), 0.0);
        let (_, old) = slots_at(1776);
        assert!(water(&old, 45.441845, 12.323017) > 0.99);
    }

    #[test]
    fn suzhous_canals_fit_the_section() {
        use timefly_core::deep_time::YearsBp;
        use timefly_core::geo::{geo_to_render, latlon_to_geo};
        use timefly_core::landmarks::canals::{for_region, water_marks};
        use timefly_core::region::grid::RegionSpec;
        let spec = RegionSpec::new(
            geo_to_render(latlon_to_geo(31.3108, 120.6211)),
            YearsBp::of_year(1229),
            7,
        );
        let marks = round_the_town(water_marks(&for_region(
            crate::region::canals::courses(),
            &spec,
        )));
        let slots = mark_slots(&marks);
        assert!(marks.len() > 200, "{}", marks.len());
        assert_eq!(slots[0].cells[0] as usize, marks.len());
        assert!((slots[0].cells[1] as usize) < MAX_MARK_REFS / 2);
    }

    /// The Rideau Canal's Ottawa cut and the Rideau River, painted from a region centred on
    /// Ottawa: both water at Present, the cut not yet dug in 1776 while the river runs. The
    /// canal runs 125 km, past one window, so the window follows the camera: the river at
    /// Smiths Falls, 60 km off, paints only once the camera is over it.
    #[test]
    fn the_rideau_canal_fits_the_section() {
        use timefly_core::deep_time::YearsBp;
        use timefly_core::geo::{geo_to_render, latlon_to_geo};
        use timefly_core::landmarks::canals::{for_region, water_marks};
        use timefly_core::region::grid::RegionSpec;
        let spec = RegionSpec::new(
            geo_to_render(latlon_to_geo(45.4215, -75.6972)),
            YearsBp::of_year(2026),
            7,
        );
        let basis = spec.frame().basis();
        let local = |lat, lon| {
            let (x, z) = basis
                .dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))
                .unwrap();
            DVec2::new(x, z)
        };
        // Water at `at` with the camera over `camera`.
        let water = |year: i32, at: (f64, f64), camera: (f64, f64)| {
            let when = RegionSpec {
                snapshot: YearsBp::of_year(year),
                ..spec
            };
            let c = local(camera.0, camera.1);
            let focus = window_focus(c.x, c.y);
            let slots = mark_slots_at(
                &water_marks(&for_region(crate::region::canals::courses(), &when)),
                DVec2::from(focus),
            );
            let p = local(at.0, at.1);
            water_at(&slots, p.x as f32, p.y as f32, 0.5)[0]
        };
        let (cut, river, dry) = (
            (45.399_05, -75.679_75),
            (45.405_23, -75.669_33),
            (45.4015, -75.6745),
        );
        assert!(water(2026, cut, cut) > 0.99);
        assert!(water(2026, river, cut) > 0.99);
        assert_eq!(water(2026, dry, cut), 0.0);
        assert_eq!(water(1776, cut, cut), 0.0);
        assert!(water(1776, river, cut) > 0.99);
        // The Rideau River below Smiths Falls (its course crosses 75.9643 W at 44.8705 N).
        let smiths = (44.870_48, -75.964_67);
        assert!(water(2026, smiths, smiths) > 0.99);
        assert_eq!(water(2026, smiths, cut), 0.0);
    }

    #[test]
    fn the_nazca_figures_fit_the_section() {
        use timefly_core::deep_time::YearsBp;
        use timefly_core::geo::{geo_to_render, latlon_to_geo};
        use timefly_core::region::grid::RegionSpec;
        let spec = RegionSpec::new(
            geo_to_render(latlon_to_geo(-14.69724, -75.12634)),
            YearsBp::of_year(2026),
            7,
        );
        let marks = timefly_core::landmarks::marks::for_region(&spec);
        let slots = mark_slots(&marks);
        // Every mark is kept, and the Condor's line passes near the region's centre.
        assert_eq!(slots[0].cells[0] as usize, marks.len());
        let (count, refs) = (slots[0].cells[0], slots[0].cells[1]);
        assert!(
            (refs as usize) < MAX_MARK_REFS / 2,
            "{count} marks, {refs} refs"
        );
        // A pixel reads one bucket's or sub-bucket's marks: within a hundred everywhere (the
        // unsplit Spiral bucket held 363).
        let entry = |e: usize, at: usize| slots[at + e / 4].cells[e % 4];
        let plain = (0..MARK_BUCKETS * MARK_BUCKETS)
            .map(|b| entry(b, 1) & 0xffff)
            .filter(|&c| c != 0xffff);
        let subs = (0..MAX_SUB_TABLES * MARK_SUB * MARK_SUB)
            .map(|e| entry(e, 1 + MARK_BUCKET_SLOTS) & 0xffff);
        let busiest = plain.chain(subs).max().unwrap();
        // The Spiral's centre, where its coil runs 0.77 m apart, is the densest 6 m.
        assert!(busiest <= 100, "{busiest}");
        let hits = (-70..=70)
            .flat_map(|x| (-70..=70).map(move |z| (x as f32, z as f32)))
            .filter(|&(x, z)| marked_at(&slots, x, z, 0.3) > 0.5)
            .count();
        assert!(hits > 50, "{hits}");
    }
}
