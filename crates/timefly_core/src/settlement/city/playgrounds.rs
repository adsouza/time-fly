//! Playgrounds in the cities (Tony asked, 2026-12-14): a small park in some of a city's
//! districts, a lawn round a play area of sand or rubber where the shell stands the swings,
//! slides and climbing frames.
//!
//! - **When:** from [`PLAYGROUNDS_FROM_CE`], the playground movement's public sand gardens and
//!   playgrounds (Boston's sand gardens of 1885–86, Chicago's and New York's municipal
//!   playgrounds of the 1890s–1900s, the German Spielplätze), so the slider's
//!   stops have them from 1929 on. Before [`COMMON_FROM_CE`] they were few and mostly in the
//!   industrial world's cities ([`EARLY_STYLES`], [`EARLY_SHARE`]); afterwards nearly every
//!   neighbourhood has one ([`MODERN_SHARE`]).
//! - **Look ([`Era`]):** timber frames and a sand pit on sand and gravel before
//!   [`PAINTED_FROM_CE`]; painted steel tube and moulded plastic on a rubber safety surface
//!   after (the post-and-deck play systems and poured rubber came in the 1970s–80s).
//! - **Where:** at most one to a district ([`hosts`]), in one of its blocks: the block's houses
//!   keep off the park, which opens onto the streets ([`super::fabric`]); in a present-day suburb,
//!   between its lanes (the shell's infill). The park is its play area ([`pad`](Playground::pad))
//!   with a lawn [`LAWN_M`] wide round it, concentric, so the paint can tell the lawn from the
//!   play area by the distance from the park's edge alone ([`Playground::code`]).
//!
//! Like every layout it reads no ground: the water fit leaves out a wet park, and the shell
//! keeps a park off mapped buildings, works and railways before it stands anything in it.

use super::fabric::{STREET_OVER, Surface};
use crate::deep_time::YearCe;
use crate::settlement::Style;
use crate::settlement::layout::OrientedRect;
use crate::settlement::sites::seed_unit_at;

/// The first year a city has public playgrounds.
pub const PLAYGROUNDS_FROM_CE: YearCe = YearCe(1890.0);
/// The year painted steel and plastic replace timber.
pub const PAINTED_FROM_CE: YearCe = YearCe(1960.0);
/// The year playgrounds become a neighbourhood's ordinary furniture (after the Second World
/// War's housing estates and the post-war park building), rather than a reformer's showpiece.
pub const COMMON_FROM_CE: YearCe = YearCe(1950.0);
/// The share of a city's districts with a playground before [`COMMON_FROM_CE`] (New York had
/// about 120 municipal playgrounds for seven million people in 1934, before Moses built hundreds
/// more; school and settlement-house yards add to that) and after it (Berlin keeps about 1,850
/// public playgrounds for 3.7 million, one for every 2,000 people; a district of 25 ha holds
/// some 3,000 to 6,000).
pub const EARLY_SHARE: f64 = 0.22;
pub const MODERN_SHARE: f64 = 0.7;
/// The city styles with playgrounds before [`COMMON_FROM_CE`]: Europe's and the Americas'
/// industrial cities and their colonial grids.
pub const EARLY_STYLES: [Style; 6] = [
    Style::Medieval,
    Style::Modern,
    Style::Metro,
    Style::Colonial,
    Style::Grid,
    Style::Plain,
];
/// The lawn's width (m) round the play area, at most and at least.
pub const LAWN_M: f64 = 9.0;
pub const MIN_LAWN_M: f64 = 4.0;
/// A park's houses keep this far (m) off it.
pub const PARK_CLEAR_M: f64 = 1.0;
/// The paint code's bits (above [`STREET_OVER`]) holding the play area's tone, one of
/// [`TONES`]: the rubber's colour (or the sand's shade).
pub const TONE_SHIFT: u32 = 17;
pub const TONES: u32 = 3;

const SEED: u32 = 0x9A7_6A0D;
const STREAM_HOSTS: u32 = 1;
const STREAM_TONE: u32 = 2;

/// How a playground is built ([`era`]).
#[derive(Copy, Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Era {
    /// Timber posts and beams, plank seats on ropes or chains, a sand pit, a picket fence, on
    /// sand and gravel.
    Timber,
    /// Painted steel tube and moulded plastic: a play tower with a slide, swings, a roundabout,
    /// spring riders, a climbing dome, a railing, on a rubber safety surface.
    Painted,
    /// No play equipment: a city core's plaza where a mapped car park was (Tony, 2026-12-18:
    /// "use plazas over parking lots in city cores", "adding benches to them would be a nice
    /// touch"), its whole park paved ([`super::mapped_grounds`] paints it), the shell's trees in
    /// rows with benches beside them; also a 20th-century town's square
    /// ([`super::fabric::SQUARES_FROM_CE`]). [`era`] never returns it.
    Plaza,
}

impl Era {
    /// The play area's length and width (m).
    pub fn pad_m(self) -> [f64; 2] {
        match self {
            Era::Timber => [22.0, 15.0],
            Era::Painted => [28.0, 18.0],
            Era::Plaza => [0.0, 0.0],
        }
    }

    /// What the play area is laid with.
    pub fn ground(self) -> Surface {
        match self {
            Era::Timber => Surface::Sand,
            Era::Painted => Surface::Rubber,
            Era::Plaza => Surface::Plaza,
        }
    }
}

/// How the playgrounds of calendar `year` are built; `None` before there were any.
pub fn era(year: YearCe) -> Option<Era> {
    if year < PLAYGROUNDS_FROM_CE {
        None
    } else if year < PAINTED_FROM_CE {
        Some(Era::Timber)
    } else {
        Some(Era::Painted)
    }
}

/// The share of a city's districts with a playground in `year`, for a city of `style`.
pub fn share(style: Style, year: YearCe) -> f64 {
    if year < PLAYGROUNDS_FROM_CE {
        0.0
    } else if year < COMMON_FROM_CE {
        if EARLY_STYLES.contains(&style) {
            EARLY_SHARE
        } else {
            0.0
        }
    } else if matches!(style, Style::Lagoon | Style::TempleTown) {
        // Venice's are in its campi, which the paint draws as stone; a temple town's districts
        // are rings and bazaars.
        0.0
    } else {
        MODERN_SHARE
    }
}

/// Whether the district whose site has `seed`, of a city of `style`, has a playground in
/// `year`, and how it is built.
pub fn hosts(style: Style, year: YearCe, seed: u32) -> Option<Era> {
    let era = era(year)?;
    (seed_unit_at(seed ^ SEED, STREAM_HOSTS, 0) < share(style, year)).then_some(era)
}

/// A playground (module docs), in its site's frame.
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Playground {
    /// The whole park: the play area and the lawn round it.
    pub park: OrientedRect,
    /// The lawn's width (m) round the play area.
    pub lawn_m: f64,
    pub era: Era,
    /// For the shell's equipment.
    pub seed: u32,
}

impl Playground {
    /// The play area: the park less its lawn, on the same centre and axes.
    pub fn pad(&self) -> OrientedRect {
        OrientedRect {
            half: self.park.half.map(|h| h - self.lawn_m),
            ..self.park
        }
    }

    /// The tone of its play area's ground, one of [`TONES`].
    pub fn tone(&self) -> u32 {
        (seed_unit_at(self.seed ^ SEED, STREAM_TONE, 0) * f64::from(TONES)) as u32 % TONES
    }

    /// The paint's code for the park ([`Surface::code`]): the lawn as the "main street" along
    /// its edge, as wide as twice the lawn (the paint lays the main surface within half the
    /// main street's width of the edge), the play area's ground as the "lanes" within, laid over
    /// the district it lies in ([`STREET_OVER`]), and its [`tone`](Self::tone).
    pub fn code(&self) -> u32 {
        Surface::code(Surface::Lawn, self.era.ground(), 2.0 * self.lawn_m)
            | STREET_OVER
            | self.tone() << TONE_SHIFT
    }

    /// The same playground carried to another frame: its park's centre at `centre`, turned by
    /// `turn` more.
    pub fn moved(&self, centre: [f64; 2], turn: f64) -> Playground {
        Playground {
            park: OrientedRect {
                centre,
                yaw: self.park.yaw + turn,
                ..self.park
            },
            ..*self
        }
    }
}

/// The park of an `era` playground on ground `room` long and wide (halves, m): its half extents
/// and its lawn's width, the play area turned along the room's longer side. `None` where even the
/// narrowest lawn leaves no room.
pub fn fit(era: Era, room: [f64; 2]) -> Option<([f64; 2], f64)> {
    let [a, b] = era.pad_m().map(|m| m / 2.0);
    let pad = if room[0] >= room[1] { [a, b] } else { [b, a] };
    let lawn = (room[0] - pad[0]).min(room[1] - pad[1]).min(LAWN_M);
    (lawn >= MIN_LAWN_M).then_some(([pad[0] + lawn, pad[1] + lawn], lawn))
}

/// Whether two rects overlap (by their separating axes), the first grown by `margin` (m).
pub fn overlaps(a: &OrientedRect, b: &OrientedRect, margin: f64) -> bool {
    let axes = |r: &OrientedRect| {
        let (s, c) = r.yaw.sin_cos();
        // `OrientedRect::corners`' axes: x along (cos, −sin), z along (sin, cos).
        [[c, -s], [s, c]]
    };
    let half = [a.half[0] + margin, a.half[1] + margin];
    let grown = OrientedRect { half, ..*a };
    let ca = grown.corners();
    let cb = b.corners();
    for axis in axes(a).into_iter().chain(axes(b)) {
        let project = |cs: &[[f64; 2]; 4]| {
            cs.iter()
                .map(|p| p[0] * axis[0] + p[1] * axis[1])
                .fold((f64::MAX, f64::MIN), |(lo, hi), x| (lo.min(x), hi.max(x)))
        };
        let (a0, a1) = project(&ca);
        let (b0, b1) = project(&cb);
        if a1 < b0 || b1 < a0 {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn playgrounds_come_in_with_the_playground_movement_and_turn_to_painted_steel() {
        assert_eq!(era(YearCe(1857.0)), None);
        assert_eq!(era(YearCe(1776.0)), None);
        assert_eq!(era(YearCe(1929.0)), Some(Era::Timber));
        assert_eq!(era(YearCe(1991.0)), Some(Era::Painted));
        assert_eq!(era(YearCe(2026.0)), Some(Era::Painted));
        // Few before the war, and only in the industrial world's cities.
        assert_eq!(share(Style::Medina, YearCe(1929.0)), 0.0);
        assert!(share(Style::Modern, YearCe(1929.0)) < share(Style::Modern, YearCe(1991.0)));
        assert!(share(Style::Medina, YearCe(1991.0)) > 0.0);
        assert_eq!(share(Style::Lagoon, YearCe(2026.0)), 0.0);
    }

    #[test]
    fn about_the_share_of_districts_host_one() {
        let n = 4000;
        let count = |style, year| {
            (0..n)
                .filter(|&s| hosts(style, year, s * 7919 + 13).is_some())
                .count() as f64
                / n as f64
        };
        assert!((count(Style::Modern, YearCe(1929.0)) - EARLY_SHARE).abs() < 0.03);
        assert!((count(Style::Metro, YearCe(2026.0)) - MODERN_SHARE).abs() < 0.03);
        assert_eq!(count(Style::Modern, YearCe(1857.0)), 0.0);
    }

    #[test]
    fn the_park_fits_its_room_with_the_play_area_along_its_length() {
        let (half, lawn) = fit(Era::Painted, [40.0, 30.0]).unwrap();
        assert_eq!(lawn, LAWN_M);
        assert_eq!(half, [14.0 + LAWN_M, 9.0 + LAWN_M]);
        // A narrow block turns it and thins the lawn.
        let (half, lawn) = fit(Era::Timber, [12.5, 30.0]).unwrap();
        assert_eq!(lawn, 5.0);
        assert_eq!(half, [12.5, 16.0]);
        assert_eq!(fit(Era::Painted, [12.0, 30.0]), None);
    }

    #[test]
    fn its_code_lays_a_lawn_round_the_play_area_over_the_district() {
        let p = Playground {
            park: OrientedRect {
                centre: [0.0, 0.0],
                half: [23.0, 18.0],
                yaw: 0.3,
            },
            lawn_m: 9.0,
            era: Era::Painted,
            seed: 7,
        };
        let code = p.code();
        assert_eq!(code & 0xf, Surface::Lawn as u32);
        assert_eq!(code >> 4 & 0xf, Surface::Rubber as u32);
        assert_eq!(code >> 8 & 0xff, 18);
        assert_ne!(code & STREET_OVER, 0);
        assert!(code >> TONE_SHIFT < TONES);
        assert_eq!(p.pad().half, [14.0, 9.0]);
    }

    #[test]
    fn rects_overlap_only_where_they_meet() {
        let r = |x: f64, z: f64, yaw: f64| OrientedRect {
            centre: [x, z],
            half: [5.0, 2.0],
            yaw,
        };
        assert!(overlaps(&r(0.0, 0.0, 0.0), &r(9.0, 0.0, 0.0), 0.0));
        assert!(!overlaps(&r(0.0, 0.0, 0.0), &r(11.0, 0.0, 0.0), 0.0));
        assert!(overlaps(&r(0.0, 0.0, 0.0), &r(11.0, 0.0, 0.0), 1.5));
        // Turned a quarter, the second reaches only 2 m along x.
        assert!(!overlaps(
            &r(0.0, 0.0, 0.0),
            &r(7.5, 0.0, std::f64::consts::FRAC_PI_2),
            0.0
        ));
        assert!(overlaps(
            &r(0.0, 0.0, 0.0),
            &r(6.5, 0.0, std::f64::consts::FRAC_PI_2),
            0.0
        ));
    }

    /// Playgrounds' ground comes in every tone, about evenly, whatever the seeds' pattern, and
    /// its paint code carries it.
    #[test]
    fn playground_tones_vary() {
        let mut counts = vec![0; TONES as usize];
        for seed in 0..600 {
            let p = Playground {
                park: OrientedRect {
                    centre: [0.0, 0.0],
                    half: [20.0, 20.0],
                    yaw: 0.0,
                },
                lawn_m: 3.0,
                era: Era::Painted,
                seed,
            };
            counts[p.tone() as usize] += 1;
            assert_eq!(p.code() >> TONE_SHIFT & 3, p.tone());
        }
        let even = 600 / TONES as usize;
        assert!(counts.iter().all(|&c| c > even / 2), "{counts:?}");
    }
}
