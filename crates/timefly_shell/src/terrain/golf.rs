//! Golf courses in the terrain's paint ([`timefly_core::settlement::city::golf`]): their mown
//! rough, fairways, greens, tees, bunkers and ponds.
//!
//! The settlements hand over the strokes of the tiles they show ([`TerrainGolf`]). They ride in
//! the patch buffer after the ground marks' section ([`super::marks`]), in [`GOLF_SLOTS`] slots
//! of the patch stride, read by `golf_ground` in `terrain.wesl`:
//!
//! | slots | content |
//! |---|---|
//! | 1 | header: `cells = [strokes, refs, 1 if the fairways are striped, 0]`, `morph = [window min x, window min z, bucket m, buckets a side]` |
//! | [`GOLF_BUCKET_SLOTS`] | the window's buckets, four `u32`s a slot: `first ref << 16 \| ref count` |
//! | [`GOLF_REF_SLOTS`] | the references, four stroke indices a slot |
//! | [`MAX_GOLF_STROKES`] | the strokes: `cells = [half-width at a, half-width at b, rough past the edge (m), shape]` (`f32` bits but the last), `morph = [a x, a z, b x, b z]` |
//!
//! The marks' own buckets are too wide for a course, which has a few hundred strokes: a pixel
//! would walk eighty of them. Here a bucket holds about ten. Far from the camera only what shows
//! there is kept (fairways, greens and ponds), so the courses to the window's edge fit.

use bevy::math::DVec2;
use bevy::prelude::*;
use timefly_core::settlement::city::golf::{Shape, Stroke};

use super::marks::{MARK_EDGE_M, MARK_RECENTRE_M};
use super::material::PatchInstance;

/// The most strokes the paint knows (the nearest are kept).
pub const MAX_GOLF_STROKES: usize = 8_192;
/// Buckets along each side of the window.
pub const GOLF_BUCKETS: usize = 128;
/// A bucket's side (m): the window is 25.6 km wide, as the marks' is.
pub const GOLF_BUCKET_M: f32 = 200.0;
/// The most references (a `u16` first reference in a bucket's entry).
pub const MAX_GOLF_REFS: usize = 65_536;
pub const GOLF_BUCKET_SLOTS: usize = GOLF_BUCKETS * GOLF_BUCKETS / 4;
pub const GOLF_REF_SLOTS: usize = MAX_GOLF_REFS / 4;
/// The section's slots: the header, the buckets, the references and the strokes.
pub const GOLF_SLOTS: usize = 1 + GOLF_BUCKET_SLOTS + GOLF_REF_SLOTS + MAX_GOLF_STROKES;
/// Tees and bunkers further than this (m) from the window's middle are left out: a few pixels.
const SMALL_SHAPES_M: f64 = 5_000.0;

/// The golf courses' strokes on the shown settlement tiles, region-local, whether a mower stripes
/// their fairways, and a version bumped whenever they change (the terrain rewrites the buffer's section then).
#[derive(Resource, Debug, Default)]
pub struct TerrainGolf {
    strokes: Vec<Stroke>,
    striped: bool,
    version: u64,
}

impl TerrainGolf {
    pub fn set(&mut self, strokes: Vec<Stroke>, striped: bool) {
        self.strokes = strokes;
        self.striped = striped;
        self.version += 1;
    }

    pub fn strokes(&self) -> &[Stroke] {
        &self.strokes
    }

    /// The buffer section with the window round `middle` ([`golf_slots`]).
    pub fn slots(&self, middle: DVec2) -> Vec<PatchInstance> {
        let mut slots = golf_slots(&self.strokes, middle);
        slots[0].cells[2] = u32::from(self.striped && slots[0].cells[0] > 0);
        slots
    }

    pub fn version(&self) -> u64 {
        self.version
    }
}

/// The buffer section for `strokes` (module docs) with the window round `middle` (region-local
/// m): always [`GOLF_SLOTS`] slots, all zeros without a stroke.
pub fn golf_slots(strokes: &[Stroke], middle: DVec2) -> Vec<PatchInstance> {
    let mut slots = vec![PatchInstance::default(); GOLF_SLOTS];
    let side = f64::from(GOLF_BUCKET_M);
    let n = GOLF_BUCKETS as i64;
    let min = ((middle / side).round() - n as f64 / 2.0) * side;
    // The buckets a stroke, its rough and a pixel's soft edge come into.
    let reach = |s: &Stroke| -> Vec<u32> {
        let past = s.shape.rough_m() + MARK_EDGE_M;
        let (lo, hi) = s.bounds(past);
        let lo = ((lo - min) / side).floor().max(DVec2::ZERO);
        let hi = ((hi - min) / side)
            .floor()
            .min(DVec2::splat((n - 1) as f64));
        let mut out = Vec::new();
        for z in lo.y as i64..=hi.y as i64 {
            for x in lo.x as i64..=hi.x as i64 {
                let centre = min + (DVec2::new(x as f64, z as f64) + 0.5) * side;
                if s.distance(centre) <= side * std::f64::consts::FRAC_1_SQRT_2 + past {
                    out.push((z * n + x) as u32);
                }
            }
        }
        out
    };
    let mut near: Vec<(f64, &Stroke)> = strokes
        .iter()
        .map(|s| (s.distance(middle), s))
        .filter(|(d, s)| *d < SMALL_SHAPES_M || !matches!(s.shape, Shape::Tee | Shape::Bunker))
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut buckets = vec![Vec::new(); GOLF_BUCKETS * GOLF_BUCKETS];
    let (mut kept, mut refs) = (0, 0);
    let stroke0 = 1 + GOLF_BUCKET_SLOTS + GOLF_REF_SLOTS;
    for (_, s) in near {
        let list = reach(s);
        if list.is_empty() {
            continue;
        }
        if kept == MAX_GOLF_STROKES || refs + list.len() > MAX_GOLF_REFS {
            break;
        }
        slots[stroke0 + kept] = PatchInstance {
            cells: [
                s.half[0].to_bits(),
                s.half[1].to_bits(),
                (s.shape.rough_m() as f32).to_bits(),
                s.shape as u32,
            ],
            morph: [s.a.x as f32, s.a.y as f32, s.b.x as f32, s.b.y as f32],
        };
        refs += list.len();
        for b in list {
            buckets[b as usize].push(kept as u32);
        }
        kept += 1;
    }
    if kept == 0 {
        return slots;
    }
    slots[0] = PatchInstance {
        cells: [kept as u32, refs as u32, 0, 0],
        morph: [min.x as f32, min.y as f32, GOLF_BUCKET_M, n as f32],
    };
    let mut next = 0;
    for (b, list) in buckets.iter().enumerate() {
        if list.is_empty() {
            continue;
        }
        slots[1 + b / 4].cells[b % 4] = ((next as u32) << 16) | list.len() as u32;
        for &k in list {
            slots[1 + GOLF_BUCKET_SLOTS + next / 4].cells[next % 4] = k;
            next += 1;
        }
    }
    slots
}

const _: () = assert!(
    (GOLF_BUCKETS as f64 / 2.0) * GOLF_BUCKET_M as f64 > 5.0 * MARK_RECENTRE_M,
    "the window reaches well past the camera wherever it stands in its square"
);

#[cfg(test)]
mod tests {
    use super::*;

    /// The shapes over a point, as the shader's walk of its bucket finds them.
    fn shapes_at(slots: &[PatchInstance], p: DVec2) -> Vec<u32> {
        let head = slots[0];
        if head.cells[0] == 0 {
            return vec![];
        }
        let n = head.morph[3] as i64;
        let min = DVec2::new(f64::from(head.morph[0]), f64::from(head.morph[1]));
        let at = ((p - min) / f64::from(head.morph[2])).floor();
        assert!(at.min_element() >= 0.0 && at.max_element() < n as f64);
        let b = (at.y as i64 * n + at.x as i64) as usize;
        let entry = slots[1 + b / 4].cells[b % 4];
        let first = (entry >> 16) as usize;
        (first..first + (entry & 0xffff) as usize)
            .map(|r| slots[1 + GOLF_BUCKET_SLOTS + r / 4].cells[r % 4] as usize)
            .map(|k| slots[1 + GOLF_BUCKET_SLOTS + GOLF_REF_SLOTS + k])
            .filter(|s| {
                let a = DVec2::new(f64::from(s.morph[0]), f64::from(s.morph[1]));
                let b = DVec2::new(f64::from(s.morph[2]), f64::from(s.morph[3]));
                let t = ((p - a).dot(b - a) / (b - a).length_squared().max(1e-6)).clamp(0., 1.);
                p.distance(a.lerp(b, t)) <= f64::from(f32::from_bits(s.cells[0]))
            })
            .map(|s| s.cells[3])
            .collect()
    }

    fn stroke(shape: Shape, a: [f64; 2], b: [f64; 2], half: f32) -> Stroke {
        Stroke {
            shape,
            a: a.into(),
            b: b.into(),
            half: [half; 2],
        }
    }

    #[test]
    fn the_shader_reads_the_section_where_it_lies() {
        use crate::terrain::{MAX_TERRAIN_PATCHES, clearings::CLEARING_SLOTS, marks::MARK_SLOTS};
        let src = include_str!("../../../timefly/assets/shaders/terrain.wesl");
        for (name, v) in [
            (
                "GOLF_SLOT",
                MAX_TERRAIN_PATCHES + CLEARING_SLOTS + MARK_SLOTS,
            ),
            ("GOLF_BUCKET_SLOTS", GOLF_BUCKET_SLOTS),
            ("GOLF_REF_SLOTS", GOLF_REF_SLOTS),
        ] {
            let line = format!("const {name}: u32 = {v}u;");
            assert!(src.contains(&line), "terrain.wesl lacks `{line}`");
        }
        // `golf_ground` tells the shapes apart by their numbers.
        let shapes = [
            Shape::Fairway,
            Shape::Green,
            Shape::Tee,
            Shape::Bunker,
            Shape::Water,
            Shape::Meadow,
            Shape::Dirt,
        ];
        assert_eq!(shapes.map(|s| s as u32), [0, 1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn no_courses_leave_the_section_empty() {
        let slots = golf_slots(&[], DVec2::ZERO);
        assert_eq!(slots.len(), GOLF_SLOTS);
        assert!(slots.iter().all(|s| *s == PatchInstance::default()));
    }

    #[test]
    fn only_a_mown_course_is_striped() {
        let mut golf = TerrainGolf::default();
        for striped in [true, false] {
            golf.set(
                vec![stroke(Shape::Fairway, [0., 0.], [90., 0.], 18.)],
                striped,
            );
            assert_eq!(golf.slots(DVec2::ZERO)[0].cells[2], u32::from(striped));
        }
        golf.set(vec![], true);
        assert_eq!(golf.slots(DVec2::ZERO)[0], PatchInstance::default());
    }

    #[test]
    fn a_pixel_finds_the_strokes_over_it() {
        let strokes = [
            stroke(Shape::Fairway, [-300., 10.], [250., 40.], 18.),
            stroke(Shape::Green, [300., 40.], [310., 40.], 12.),
            stroke(Shape::Bunker, [320., 60.], [322., 60.], 4.),
        ];
        let slots = golf_slots(&strokes, DVec2::ZERO);
        assert_eq!(slots[0].cells[0], 3);
        for s in &strokes {
            for p in [s.a, s.b, s.middle()] {
                assert_eq!(shapes_at(&slots, p), [s.shape as u32], "{p}");
            }
        }
        assert!(shapes_at(&slots, DVec2::new(0., 80.)).is_empty());
    }

    #[test]
    fn a_strokes_rough_is_in_every_bucket_it_reaches() {
        let green = stroke(Shape::Green, [190., 100.], [190., 101.], 9.);
        let slots = golf_slots(&[green], DVec2::ZERO);
        // The rough crosses into the bucket to the east.
        let bucket = |x: f64| {
            let b = (64 + (100. / 200.) as usize) * GOLF_BUCKETS + 64 + (x / 200.) as usize;
            slots[1 + b / 4].cells[b % 4] & 0xffff
        };
        assert_eq!((bucket(190.), bucket(210.), bucket(410.)), (1, 1, 0));
    }

    #[test]
    fn far_courses_keep_their_fairways_and_lose_their_bunkers() {
        let far = 9_000.;
        let slots = golf_slots(
            &[
                stroke(Shape::Fairway, [far, 0.], [far + 200., 0.], 18.),
                stroke(Shape::Bunker, [far, 50.], [far + 2., 50.], 4.),
            ],
            DVec2::ZERO,
        );
        assert_eq!(
            shapes_at(&slots, DVec2::new(far, 0.)),
            [Shape::Fairway as u32]
        );
        assert!(shapes_at(&slots, DVec2::new(far, 50.)).is_empty());
    }

    #[test]
    fn a_county_of_courses_fits() {
        // 120 courses' worth: more strokes than are kept, the nearest first.
        let many: Vec<_> = (0..30_000)
            .map(|i| {
                let at = [
                    f64::from(i % 200) * 110. - 11_000.,
                    f64::from(i / 200) * 140. - 10_500.,
                ];
                stroke(Shape::Fairway, at, [at[0] + 90., at[1]], 15.)
            })
            .collect();
        let slots = golf_slots(&many, DVec2::ZERO);
        assert!(slots[0].cells[0] as usize <= MAX_GOLF_STROKES);
        assert!(slots[0].cells[1] as usize <= MAX_GOLF_REFS);
        assert!(slots[0].cells[0] > 4_000, "{:?}", slots[0].cells);
        assert!(!shapes_at(&slots, many[15_100].middle()).is_empty());
    }
}
