//! Golf courses (Tony, 2026-12-26: "We should add golf courses to the game"): every course
//! OpenStreetMap maps, where it is, with its fairways, greens, tees, bunkers and ponds, and holes
//! laid out inside the outline of a course mapped as that alone.
//!
//! They stream by area as the surveys do (`modern-golf` packs; `tools/bakers/bake_golf_courses.py`
//! writes them and documents the layout). Each shape is one or more [`Stroke`]s, a capsule with
//! its own half width at each end, which the terrain paints.
//!
//! **When**: a course with a known opening year stands from then on. Only about one in thirty has
//! one, so [`first_year`] says when the others appear. © OpenStreetMap contributors (ODbL 1.0);
//! years also from Wikidata (CC0).

use bevy_math::DVec2;

use crate::deep_time::YearCe;
use crate::geo::{geo_to_render, latlon_to_geo};
use crate::region::frame::FrameBasis;
use crate::table_read::Fault;

/// A golf pack frame's payload (after its Zstandard inflate) starts with this.
pub const FRAME_MAGIC: &[u8; 3] = b"GC1";
/// Fairways show a mower's stripes from about when gangs of mowers were first drawn over them;
/// sheep, rabbits and scythes kept the older links short.
pub const STRIPED_FROM_CE: YearCe = YearCe(1900.0);
const COURSE_BYTES: usize = 16;
const STROKE_BYTES: usize = 11;
/// The bake's metres to a degree, which its strokes' offsets are measured with.
const M_PER_DEG: f64 = 111_320.0;

/// How early a country's courses were built, by the courses there with a known year.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Cohort {
    /// Most of today's stood by 1974 (the United States, Britain, Australia).
    By1974,
    /// Most stood by 1991 (Japan, France, Sweden).
    By1991,
    /// The rest.
    Later,
}

/// The first year an undated course is drawn, by its country's [`Cohort`]: from the stop by which
/// most of the country's courses stood. This is the one place the rule lives. The packs' index
/// dates undated courses from 1900 (`UNDATED_FROM` in the bake), so an earlier year here needs a
/// new bake too.
pub fn undated_from(cohort: Cohort) -> YearCe {
    YearCe(match cohort {
        Cohort::By1974 => 1974.0,
        Cohort::By1991 => 1991.0,
        Cohort::Later => YearCe::PRESENT.0,
    })
}

/// What a stroke paints.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Shape {
    Fairway,
    Green,
    Tee,
    Bunker,
    Water,
    /// A strip of a paddock's grass ([`crate::fauna::paddocks`]), which is no part of a course: rough
    /// alone, with nothing mown. No course's record holds one.
    Meadow,
    /// The dirt of a tank circuit ([`crate::transport::tanks`]), churned by tracks: no part of a
    /// course either.
    Dirt,
}

impl Shape {
    const ALL: [Shape; 5] = [
        Shape::Fairway,
        Shape::Green,
        Shape::Tee,
        Shape::Bunker,
        Shape::Water,
    ];

    /// How far (m) past the shape's edge the course's rough reaches. A bunker or a pond has
    /// none: it lies beside a fairway or a green, or out in the scrub.
    pub fn rough_m(self) -> f64 {
        match self {
            Shape::Fairway | Shape::Green => 45.0,
            Shape::Tee => 14.0,
            Shape::Meadow => 10.0,
            Shape::Bunker | Shape::Water | Shape::Dirt => 0.0,
        }
    }
}

/// A part of a course: a capsule from `a` to `b`, `half` (m) wide at each end to each side.
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Stroke {
    pub shape: Shape,
    pub a: DVec2,
    pub b: DVec2,
    pub half: [f32; 2],
}

impl Stroke {
    pub fn middle(&self) -> DVec2 {
        (self.a + self.b) * 0.5
    }

    /// The box round it, its edges `past` m out.
    pub fn bounds(&self, past: f64) -> (DVec2, DVec2) {
        let r = f64::from(self.half[0].max(self.half[1])) + past;
        (self.a.min(self.b) - r, self.a.max(self.b) + r)
    }

    /// The distance (m) from `p` to its edge, negative inside.
    pub fn distance(&self, p: DVec2) -> f64 {
        let run = self.b - self.a;
        let t = ((p - self.a).dot(run) / run.length_squared().max(1e-6)).clamp(0.0, 1.0);
        let half = f64::from(self.half[0]) + f64::from(self.half[1] - self.half[0]) * t;
        p.distance(self.a + run * t) - half
    }

    /// The corners of a quadrilateral over it, its sides and ends `past` m out.
    pub fn quad(&self, past: f64) -> [DVec2; 4] {
        let ahead = (self.b - self.a).try_normalize().unwrap_or(DVec2::X);
        let across = ahead.perp();
        let [p, q] = self.half.map(|h| f64::from(h) + past);
        let (a, b) = (self.a - ahead * p, self.b + ahead * q);
        [
            a - across * p,
            b - across * q,
            b + across * q,
            a + across * p,
        ]
    }
}

/// A course's row: its middle, its years and its strokes (metres east and north of the middle).
#[derive(Clone, Debug, PartialEq)]
pub struct Course {
    pub lat: f64,
    pub lon: f64,
    /// The first and the last year it is known by.
    pub opened: Option<i16>,
    pub closed: Option<i16>,
    pub cohort: Cohort,
    /// Its holes are laid out by the bake, not mapped.
    pub laid_out: bool,
    strokes: Vec<Stroke>,
}

impl Course {
    pub fn first_year(&self) -> YearCe {
        self.opened
            .map_or_else(|| undated_from(self.cohort), |y| YearCe(f64::from(y)))
    }

    pub fn stands(&self, year: YearCe) -> bool {
        self.first_year() <= year && self.closed.is_none_or(|end| year < YearCe(f64::from(end)))
    }

    /// Its strokes in the region of `basis` (local metres, east and south): none past its edge.
    pub fn place<'a>(&'a self, basis: &'a FrameBasis) -> impl Iterator<Item = Stroke> + 'a {
        let east = M_PER_DEG * self.lat.to_radians().cos();
        let point = move |p: DVec2| {
            let (lat, lon) = (self.lat + p.y / M_PER_DEG, self.lon + p.x / east);
            let (x, z) = basis.dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))?;
            Some(DVec2::new(x, z))
        };
        self.strokes.iter().filter_map(move |s| {
            Some(Stroke {
                a: point(s.a)?,
                b: point(s.b)?,
                ..*s
            })
        })
    }
}

/// Reads an inflated golf pack frame (the bake's docs give its layout).
pub fn decode_frame(raw: &[u8]) -> Result<Vec<Course>, Fault> {
    let body = raw
        .strip_prefix(FRAME_MAGIC)
        .ok_or(Fault::Header("golf courses"))?;
    let (Some(head), Some(rows)) = (body.get(..8), body.get(8..)) else {
        return Err(Fault::Truncated { at: raw.len() });
    };
    let [courses, strokes] = [0, 4]
        .map(|k| u32::from_le_bytes([head[k], head[k + 1], head[k + 2], head[k + 3]]) as usize);
    let expected = courses * COURSE_BYTES + strokes * STROKE_BYTES;
    if rows.len() != expected {
        return Err(Fault::Length {
            found: rows.len(),
            expected,
        });
    }
    let (course_rows, columns) = rows.split_at(courses * COURSE_BYTES);
    let quarter = |column: usize, k: usize| {
        let at = strokes * (1 + 2 * column) + 2 * k;
        f64::from(i16::from_le_bytes([columns[at], columns[at + 1]])) * 0.25
    };
    let half = |column: usize, k: usize| f32::from(columns[strokes * (9 + column) + k]) * 0.5;
    let stroke = |k: usize| {
        let shape = *Shape::ALL
            .get(usize::from(columns[k]))
            .ok_or(Fault::rule("a stroke of an unknown shape"))?;
        let a = DVec2::new(quarter(0, k), quarter(1, k));
        Ok(Stroke {
            shape,
            a,
            b: a + DVec2::new(quarter(2, k), quarter(3, k)),
            half: [half(0, k), half(1, k)],
        })
    };
    let mut next = 0;
    let read = course_rows
        .as_chunks::<COURSE_BYTES>()
        .0
        .iter()
        .map(|r| {
            let degrees = |k: usize| {
                f64::from(i32::from_le_bytes([r[k], r[k + 1], r[k + 2], r[k + 3]])) * 1e-7
            };
            let year = |k: usize| Some(i16::from_le_bytes([r[k], r[k + 1]])).filter(|&y| y != 0);
            let count = usize::from(u16::from_le_bytes([r[14], r[15]]));
            let own = next..next + count;
            next += count;
            if next > strokes {
                return Err(Fault::rule("more strokes in the rows than in the frame"));
            }
            Ok(Course {
                lat: degrees(0),
                lon: degrees(4),
                opened: year(8),
                closed: year(10),
                cohort: match r[12] {
                    0 => Cohort::By1974,
                    1 => Cohort::By1991,
                    _ => Cohort::Later,
                },
                laid_out: r[13] & 1 != 0,
                strokes: own.map(stroke).collect::<Result<_, Fault>>()?,
            })
        })
        .collect::<Result<Vec<_>, Fault>>()?;
    if next != strokes {
        return Err(Fault::rule("fewer strokes in the rows than in the frame"));
    }
    Ok(read)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(
        rows: &[([i32; 2], [i16; 2], u8, u16)],
        strokes: &[(u8, [i16; 4], [u8; 2])],
    ) -> Vec<u8> {
        let mut out = FRAME_MAGIC.to_vec();
        out.extend((rows.len() as u32).to_le_bytes());
        out.extend((strokes.len() as u32).to_le_bytes());
        for (at, years, cohort, count) in rows {
            out.extend(at.iter().flat_map(|v| v.to_le_bytes()));
            out.extend(years.iter().flat_map(|v| v.to_le_bytes()));
            out.extend([*cohort, 0]);
            out.extend(count.to_le_bytes());
        }
        out.extend(strokes.iter().map(|s| s.0));
        for c in 0..4 {
            out.extend(strokes.iter().flat_map(|s| s.1[c].to_le_bytes()));
        }
        for c in 0..2 {
            out.extend(strokes.iter().map(|s| s.2[c]));
        }
        out
    }

    fn two_courses() -> Vec<Course> {
        let raw = frame(
            &[
                ([563_520_000, -28_170_000], [1552, 0], 0, 1),
                ([350_000_000, 1_390_000_000], [0, 2008], 1, 2),
            ],
            &[
                (0, [400, 800, 1200, 0], [40, 20]),
                (1, [0, 0, 8, 0], [20, 20]),
                (3, [40, 40, 4, 4], [6, 6]),
            ],
        );
        decode_frame(&raw).unwrap()
    }

    #[test]
    fn a_frame_reads_back_its_courses() {
        let read = two_courses();
        assert_eq!(read.len(), 2);
        assert_eq!((read[0].opened, read[0].closed), (Some(1552), None));
        let s = read[0].strokes[0];
        assert_eq!(
            (s.shape, s.a, s.b),
            (
                Shape::Fairway,
                DVec2::new(100., 200.),
                DVec2::new(400., 200.)
            )
        );
        assert_eq!(s.half, [20., 10.]);
        assert_eq!(read[1].strokes.len(), 2);
        assert_eq!(read[1].strokes[1].shape, Shape::Bunker);
    }

    #[test]
    fn a_damaged_frame_is_refused() {
        let whole = frame(&[([0, 0], [0, 0], 0, 1)], &[(0, [0; 4], [1; 2])]);
        assert!(decode_frame(&whole).is_ok());
        assert!(decode_frame(&whole[..whole.len() - 1]).is_err());
        assert!(decode_frame(&whole[..6]).is_err());
        assert!(decode_frame(b"MS1").is_err());
        assert!(decode_frame(&frame(&[([0, 0], [0, 0], 0, 2)], &[(0, [0; 4], [1; 2])])).is_err());
        assert!(decode_frame(&frame(&[([0, 0], [0, 0], 0, 0)], &[(0, [0; 4], [1; 2])])).is_err());
        assert!(decode_frame(&frame(&[([0, 0], [0, 0], 0, 1)], &[(9, [0; 4], [1; 2])])).is_err());
    }

    #[test]
    fn a_course_stands_from_its_own_year_or_its_countrys() {
        let read = two_courses();
        let years = |c: &Course| {
            [1550., 1600., 1950., 1974., 1991., 2010., 2026.].map(|y| c.stands(YearCe(y)))
        };
        assert_eq!(years(&read[0]), [false, true, true, true, true, true, true]);
        // Undated in Japan, and gone in 2008.
        assert_eq!(
            years(&read[1]),
            [false, false, false, false, true, false, false]
        );
        assert_eq!(undated_from(Cohort::Later), YearCe::PRESENT);
        assert!(undated_from(Cohort::By1974) < undated_from(Cohort::By1991));
    }

    #[test]
    fn strokes_land_where_the_course_is() {
        let spec = crate::region::grid::RegionSpec::new(
            geo_to_render(latlon_to_geo(56.352, -2.817)),
            crate::deep_time::YearsBp(0.0),
            1,
        );
        let basis = spec.frame().basis();
        let course = &two_courses()[0];
        let placed: Vec<_> = course.place(&basis).collect();
        // 100 m east and 200 m north of the region's middle; south is positive.
        assert!(
            placed[0].a.distance(DVec2::new(100., -200.)) < 2.0,
            "{:?}",
            placed[0]
        );
        assert!((placed[0].a.distance(placed[0].b) - 300.).abs() < 1.5);
    }

    #[test]
    fn a_strokes_distance_and_corners_follow_its_taper() {
        let s = Stroke {
            shape: Shape::Fairway,
            a: DVec2::ZERO,
            b: DVec2::new(100., 0.),
            half: [20., 10.],
        };
        assert!((s.distance(DVec2::new(50., 15.))).abs() < 1e-6);
        assert!((s.distance(DVec2::new(110., 0.))).abs() < 1e-6);
        assert!(s.distance(DVec2::ZERO) < -19.9);
        let [a, b, c, d] = s.quad(5.);
        assert_eq!((a, d), (DVec2::new(-25., -25.), DVec2::new(-25., 25.)));
        assert_eq!((b, c), (DVec2::new(115., -15.), DVec2::new(115., 15.)));
        assert_eq!(s.bounds(1.), (DVec2::splat(-21.), DVec2::new(121., 21.)));
    }
}
