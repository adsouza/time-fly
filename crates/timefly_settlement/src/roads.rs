//! Dated road centrelines share the settlement stream and its ground reservations.
use std::{collections::HashMap, sync::Arc};
use timefly_core::deep_time::{CalendarYear, PRESENT_YEAR_CE, YearCe};
use timefly_core::landmarks::params::Params;

use crate::paving;
use crate::prelude::*;
use serde::Deserialize;
use timefly_core::{
    geo::{EARTH_RADIUS_KM, geo_to_latlon, geo_to_render, latlon_to_geo, render_to_geo},
    terrain::{blended_height_m, blended_surface_m, drawn_ground_m},
};

use crate::reach::SITE_REACH_M;
use crate::survey::{CHUNK_M, Survey};
use crate::tile_types::{SettlementSource, SettlementTileKey};
use timefly_core::settlement::Style;
use timefly_core::settlement::city::dated_bridges::dated_bridge;
use timefly_core::settlement::city::fabric::{self, Surface};
use timefly_core::settlement::city::paving::{Stone, Walk};
use timefly_core::settlement::city::replanned::{
    CAR_STREETS_FROM_CE, kept_town, lanes_on_foot, opened_by, todays_plan,
};
use timefly_core::settlement::city::stone_streets::paved_in_stone;
use timefly_core::settlement::city::{footprint, street_detail};
use timefly_core::settlement::sites::drawn_water;
use timefly_core::works::Clearance;
use timefly_geom::Builder;

pub mod columns;
pub(crate) mod grades;
pub mod historical;
pub mod openings;
pub mod surface;
pub mod ways;
pub use grades::{Network, paved_m, sidewalks_to_walls};
pub(crate) mod escalators;
pub mod freeway;
pub(crate) mod sights;

#[derive(Clone, Deserialize)]
pub struct Road {
    #[cfg_attr(not(test), allow(dead_code))]
    pub id: u64,
    pub start: f64,
    pub end: f64,
    width: f64,
    surface: u8,
    crossing: u8,
    conjectural: u8,
    path: u8,
    points: Vec<[i32; 2]>,
    /// How high (m) a bridge's deck rises in its middle, where that is above the plain lift.
    #[serde(default)]
    rise: f64,
    #[serde(skip)]
    freeway: Option<Box<freeway::Profile>>,
}

/// Historical frames contain dated JSON rows. MR1 is the compact, Present-only
/// road payload inside the same independently compressed TRD1 frame.
pub fn decode(bytes: &[u8]) -> std::io::Result<Vec<Road>> {
    let (body, extra) = if let Some(body) = bytes.strip_prefix(b"MR1") {
        (body, &[][..])
    } else if let Some([lo, hi, tail @ ..]) = bytes.strip_prefix(b"MR2") {
        let size = u16::from_le_bytes([*lo, *hi]);
        if size == 0 {
            return Err(std::io::ErrorKind::InvalidData.into());
        }
        let (extra, body) = tail
            .split_at_checked(usize::from(size))
            .ok_or(std::io::ErrorKind::InvalidData)?;
        (body, extra)
    } else {
        return Ok(serde_json::from_slice(bytes)?);
    };
    let bad = || std::io::Error::new(std::io::ErrorKind::InvalidData, "invalid modern road frame");
    let (&n, data) = body.split_first().ok_or_else(bad)?;
    if !(1..=128).contains(&n) {
        return Err(bad());
    }
    let n = usize::from(n);
    let (headers, points) = data.split_at_checked(21 * n).ok_or_else(bad)?;
    if !points.len().is_multiple_of(8) || points.len() > 8 * 32 * n {
        return Err(bad());
    }
    // Byte planes group the same byte of each record. Read the two
    // tables directly without allocating a second buffer.
    let count = points.len() / 8;
    let (mut lon, mut lat) = (0_i32, 0_i32);
    let mut cursor = 0;
    let mut roads = Vec::with_capacity(n);
    for i in 0..n {
        let field = |k: usize| headers[k * n + i];
        let id = u64::from_le_bytes(std::array::from_fn(field));
        let width = f64::from_le_bytes(std::array::from_fn(|k| field(8 + k)));
        let length = usize::from(field(20));
        if !(2..=32).contains(&length) || cursor + length > count || !(width > 0. && width <= 100.)
        {
            return Err(bad());
        }
        let mut line = Vec::with_capacity(length);
        for j in cursor..cursor + length {
            let delta = |offset: usize| {
                i32::from_le_bytes(std::array::from_fn(|k| points[(offset + k) * count + j]))
            };
            lon = lon.checked_add(delta(0)).ok_or_else(bad)?;
            lat = lat.checked_add(delta(4)).ok_or_else(bad)?;
            line.push([lon, lat]);
        }
        cursor += length;
        roads.push(Road {
            id,
            start: 2026.,
            end: 2027.,
            width,
            surface: field(16),
            crossing: field(17),
            conjectural: field(18),
            path: field(19),
            points: line,
            rise: 0.,
            freeway: None,
        });
    }
    if cursor != count {
        return Err(bad());
    }
    freeway::read_profiles(extra, &mut roads)?;
    Ok(roads)
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Strip {
    pub corners: [Vec3; 4],
    pub colour: [u8; 3],
}

/// Short conjectural access roads, already split at the survey boundary and
/// water-fitted. They never feed the measured street index or displace a roof.
pub fn access_lane(
    source: &SettlementSource,
    survey: &mut Survey,
    skyline: &timefly_core::settlement::city::survey::SurveyGround<f32>,
    a: DVec2,
    b: DVec2,
    width: f64,
) {
    lane_strip(
        source,
        survey,
        skyline,
        [a, b],
        width,
        ([127, 121, 111], 0.0),
    );
}

/// One stretch of road from `a` to `b` in its colour, `rise` m over the lanes' own height.
fn lane_strip(
    source: &SettlementSource,
    survey: &mut Survey,
    skyline: &timefly_core::settlement::city::survey::SurveyGround<f32>,
    [a, b]: [DVec2; 2],
    width: f64,
    (colour, rise): ([u8; 3], f32),
) {
    if !survey.detail.chunks() {
        return;
    }
    let off_town = [a, b, (a + b) * 0.5].into_iter().any(|p| {
        (source.grid.surveyed_land().at(p.x, p.y))
            .is_some_and(|c| c != timefly_core::region::land_cover::Cover::Urban)
    });
    if !off_town && lane_clear(source, survey, skyline, [a, b], width) {
        lay_lane(source, survey, [a, b], width, (colour, rise));
    }
}

/// Whether nothing mapped, no roof and no works stand on the stretch from `a` to `b`.
fn lane_clear(
    source: &SettlementSource,
    survey: &Survey,
    skyline: &timefly_core::settlement::city::survey::SurveyGround<f32>,
    [a, b]: [DVec2; 2],
    width: f64,
) -> bool {
    let Some(axis) = (b - a).try_normalize() else {
        return false;
    };
    let mid = (a + b) * 0.5;
    let road = timefly_core::settlement::OrientedRect {
        centre: mid.to_array(),
        yaw: (-axis.y).atan2(axis.x),
        half: [a.distance(b) * 0.5, width * 0.5],
    };
    !(survey.ground.overlaps(&road)
        || survey.generated_only.overlaps(&road)
        || survey.planted_only.overlaps(&road)
        || survey.blocks.overlaps(&road)
        || skyline.overlaps(&road)
        || [a, b, mid]
            .into_iter()
            .any(|p| source.works.reserved(p.x, p.y) || source.works.in_precinct(p.x, p.y)))
}

/// Lays the stretch of road from `a` to `b` on the drawn ground.
fn lay_lane(
    source: &SettlementSource,
    survey: &mut Survey,
    [a, b]: [DVec2; 2],
    width: f64,
    (colour, rise): ([u8; 3], f32),
) {
    let mid = (a + b) * 0.5;
    let side = (b - a).normalize_or_zero().perp() * width * 0.5;
    let corners = [a + side, b + side, b - side, a - side].map(|p| {
        let h = drawn_ground_m(&source.grid, &source.settings, p.x, p.y, 0);
        Vec3::new(p.x as f32, h + 0.18 + rise, p.y as f32)
    });
    let cell = (mid / CHUNK_M).floor().as_ivec2();
    Arc::make_mut(&mut survey.chunks)
        .entry((cell.x, cell.y))
        .or_default()
        .roads
        .push(Strip { corners, colour });
}

/// A small modern town's street, laid in stretches this long (m) that follow its ground.
const TOWN_STREET_STEP_M: f64 = 12.0;
/// The carriageway's share of the town's street; the rest is its pavements.
const TOWN_CARRIAGEWAY: f64 = 0.55;
/// The pavements' concrete, and how far (m) the carriageway lies over it, so that a street's
/// pavement never crosses the one it meets.
const TOWN_PAVEMENT: [u8; 3] = [158, 154, 146];
const TOWN_CARRIAGEWAY_RISE_M: f32 = 0.04;

/// How a small town's street is made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TownStreet {
    /// A carriageway between pavements.
    Paved,
    /// Broken stone.
    Stone,
    /// Bare trodden earth from side to side, as in the towns of the American West.
    Dirt,
}

impl TownStreet {
    pub fn of(
        style: timefly_core::settlement::Style,
        year: timefly_core::deep_time::YearCe,
    ) -> Self {
        if style == timefly_core::settlement::Style::Frontier {
            Self::Dirt
        } else if timefly_core::settlement::city::street_detail::sidewalks_in(year) {
            Self::Paved
        } else {
            Self::Stone
        }
    }
}

const TOWN_DIRT: [u8; 3] = [139, 121, 97];

/// The most (m) a piece of an earth street is long or wide.
const TOWN_DIRT_PIECE_M: f64 = 3.0;

/// Lays an earth street from `a` to `b` right up to whatever stands in it: in small pieces, all
/// but those that something mapped is in the way of. The pieces share their corners, so that no
/// crack opens between two on uneven ground. What today's land cover says of the ground does not
/// count, since some of these towns have shrunk (half of Tombstone's street was missing,
/// 2026-12-28).
fn dirt_street(
    source: &SettlementSource,
    survey: &mut Survey,
    skyline: &timefly_core::settlement::city::survey::SurveyGround<f32>,
    [a, b]: [DVec2; 2],
    width: f64,
) {
    if !survey.detail.chunks() {
        return;
    }
    let pieces = |m: f64| (m / TOWN_DIRT_PIECE_M).ceil().max(1.0) as usize;
    let (long, wide) = (pieces(a.distance(b)), pieces(width));
    let across = (b - a).normalize_or_zero().perp() * width;
    for i in 0..long {
        let [p, q] = [i, i + 1].map(|i| a.lerp(b, i as f64 / long as f64));
        for j in 0..wide {
            let off = across * ((j as f64 + 0.5) / wide as f64 - 0.5);
            let piece = ([p + off, q + off], width / wide as f64);
            if lane_clear(source, survey, skyline, piece.0, piece.1) {
                let made = (TOWN_DIRT, TOWN_CARRIAGEWAY_RISE_M);
                lay_lane(source, survey, piece.0, piece.1, made);
            }
        }
    }
}

/// A street of a small modern town off the mapped ones, `width` m wide between its houses' lots:
/// a carriageway between pavements where the years had them, else broken stone or earth alone.
/// These towns' houses stood in open grass (bug shot of Maryland, 2026-12-27).
pub fn town_street(
    source: &SettlementSource,
    survey: &mut Survey,
    skyline: &timefly_core::settlement::city::survey::SurveyGround<f32>,
    [a, b]: [DVec2; 2],
    width: f64,
    made: TownStreet,
) {
    let steps = (a.distance(b) / TOWN_STREET_STEP_M).ceil().max(1.0) as usize;
    let at = |i: usize| a.lerp(b, i as f64 / steps as f64);
    let (carriageway, share) = match made {
        TownStreet::Paved => (ASPHALT, TOWN_CARRIAGEWAY),
        TownStreet::Stone => (STREET, TOWN_CARRIAGEWAY),
        TownStreet::Dirt => {
            dirt_street(source, survey, skyline, [a, b], width);
            return;
        }
    };
    for i in 0..steps {
        let (p, q) = (at(i), at(i + 1));
        if made == TownStreet::Paved {
            lane_strip(
                source,
                survey,
                skyline,
                [p, q],
                width - 1.0,
                (TOWN_PAVEMENT, 0.0),
            );
        }
        lane_strip(
            source,
            survey,
            skyline,
            [p, q],
            width * share,
            (carriageway, TOWN_CARRIAGEWAY_RISE_M),
        );
    }
}

/// A house's driveway or patio ([`timefly_core::settlement::HardStanding`]), by its
/// region-local corners: poured concrete, laid a little under the lanes so a driveway meets its
/// street without the two flickering. None in a works' yard or precinct.
pub fn hard_standing(source: &SettlementSource, survey: &mut Survey, corners: [DVec2; 4]) {
    if !survey.detail.chunks() {
        return;
    }
    if corners
        .iter()
        .any(|p| source.works.reserved(p.x, p.y) || source.works.in_precinct(p.x, p.y))
    {
        return;
    }
    let mid = corners.iter().copied().sum::<DVec2>() / 4.0;
    // Wound to face up, as the lanes' strips are.
    let (a, b, c) = (corners[0], corners[1], corners[2]);
    let up = (b - a).y * (c - a).x - (b - a).x * (c - a).y > 0.0;
    let order = if up { [0, 1, 2, 3] } else { [0, 3, 2, 1] };
    let corners = order.map(|i| {
        let p = corners[i];
        let h = drawn_ground_m(&source.grid, &source.settings, p.x, p.y, 0);
        Vec3::new(p.x as f32, h + HARD_STANDING_RISE_M, p.y as f32)
    });
    let cell = (mid / CHUNK_M).floor().as_ivec2();
    Arc::make_mut(&mut survey.chunks)
        .entry((cell.x, cell.y))
        .or_default()
        .roads
        .push(Strip {
            corners,
            colour: HARD_STANDING_COLOUR,
        });
}

/// Hard standing's rise over the ground (m), under a lane's 0.18, and its colour: a light,
/// warm concrete (a cooler grey read as mauve stains on the lawn).
const HARD_STANDING_RISE_M: f32 = 0.15;
const HARD_STANDING_COLOUR: [u8; 3] = [168, 163, 152];

impl Strip {
    /// Its corners relative to `origin` (region-local, m).
    pub fn corners_from(&self, origin: DVec2) -> [Vec3; 4] {
        let o = Vec3::new(origin.x as f32, 0., origin.y as f32);
        self.corners.map(|v| v - o)
    }

    pub fn draw(&self, origin: DVec2, meshes: &mut HashMap<[u8; 3], Builder>) {
        let p = self.corners_from(origin);
        meshes
            .entry(self.colour)
            .or_default()
            .add(&p, &[[0, 1, 2], [0, 2, 3]]);
    }
}

/// Clip the centreline before tessellation. Half-open ownership keeps a road on a tile
/// boundary in exactly one mesh; an adjacent tile can still reserve its travelled width.
pub fn clip(a: DVec2, b: DVec2, lo: DVec2, hi: DVec2) -> Option<(DVec2, DVec2)> {
    let d = b - a;
    let (mut start, mut end) = (0_f64, 1_f64);
    for i in 0..2 {
        if d[i].abs() < 1e-9 {
            if a[i] < lo[i] || a[i] >= hi[i] {
                return None;
            }
        } else {
            let p = (lo[i] - a[i]) / d[i];
            let q = (hi[i] - a[i]) / d[i];
            start = start.max(p.min(q));
            end = end.min(p.max(q));
        }
    }
    (start < end).then(|| (a + start * d, a + end * d))
}

// Coordinates in the level-14 source tile grid. Split historical lines at the survey edge
// before selecting contemporary geometry, including streets entering and leaving a tile.
pub fn tile_position(lat: f64, lon: f64) -> DVec2 {
    DVec2::new(
        (lon + 180.) / 360. * 16384.,
        (1. - lat.to_radians().tan().asinh() / std::f64::consts::PI) * 8192.,
    )
}
pub fn surveyed(p: DVec2) -> bool {
    let key = (p.x.floor() as u32) << 16 | p.y.floor() as u32;
    timefly_core::settlement::city::survey::modern_street_tiles()
        .binary_search_by_key(&key, |b| u32::from_le_bytes(*b))
        .is_ok()
}
fn outside_modern(a: DVec2, b: DVec2, geo: &impl Fn(DVec2) -> DVec2) -> Vec<(DVec2, DVec2)> {
    let start = geo(a);
    let end = geo(b);
    if start.floor() == end.floor() {
        return if surveyed(start) {
            vec![]
        } else {
            vec![(a, b)]
        };
    }
    let d = end - start;
    let mut ts = vec![0., 1.];
    for i in 0..2 {
        // A dateline crossing is outside all surveyed metro windows.
        if d[i].abs() > 8192. {
            return vec![(a, b)];
        }
        for k in start[i].min(end[i]).floor() as i32 + 1..=start[i].max(end[i]).floor() as i32 {
            let t = (f64::from(k) - start[i]) / d[i];
            if t > 0. && t < 1. {
                ts.push(t);
            }
        }
    }
    ts.sort_unstable_by(f64::total_cmp);
    ts.windows(2)
        .filter(|t| t[0] < t[1] && !surveyed(start + d * ((t[0] + t[1]) * 0.5)))
        .map(|t| (a.lerp(b, t[0]), a.lerp(b, t[1])))
        .collect()
}
/// One clipped segment of a road to project: its ends, direction, paint, the tile's bounds
/// (min, max) and its clearance.
struct Segment {
    ends: [DVec2; 2],
    axis: DVec2,
    colour: [u8; 3],
    bounds: [DVec2; 2],
    clearance: Clearance,
    /// How high (m) a deck that rises in its middle stands at each end.
    rises: [f64; 2],
    detail: Option<grades::Detail>,
}

/// How far (m) from built ground the ends of one of today's bridges may stand for it to be drawn
/// before the Present ([`Road::early`]).
const BRIDGE_BANK_M: f64 = 600.0;

/// The least width (m) of one of today's streets that a city paved as a main street before the
/// Present.
const MAIN_STREET_M: f64 = 8.0;

/// The least width (m) of one of today's streets that parts a city's distant blocks in calendar
/// `year`, before the Present. A narrower one parts only its houses ([`Survey::lanes`]): each
/// street more takes more blocks to draw. The old main streets of a town that cars found built
/// are narrower than those laid since, and in an old town that kept its plan every street
/// counts (Nanjing 1776 renders, 2026-12-25: a made-up grid of blocks hid the real streets).
pub fn block_street_m(lat: f64, lon: f64, year: YearCe) -> f64 {
    if year >= CAR_STREETS_FROM_CE {
        MAIN_STREET_M
    } else if kept_town(lat, lon, 0.0, year) {
        0.0
    } else {
        7.0
    }
}

/// The widths (m) the survey gives a road by its class that only cars brought: a service lane, a
/// slip road and a motorway (`bake_ohm_roads.py`'s `WIDTHS`).
const CAR_AGE_WIDTHS_M: [f64; 3] = [4.0, 5.0, 12.0];

/// Whether a road `width` metres wide is of a class that only cars brought.
pub fn for_cars(width: f64) -> bool {
    CAR_AGE_WIDTHS_M.contains(&width)
}

/// The width (m) of a lane the map has as a footway: two laden mules could just pass.
const LANE_ON_FOOT_M: f64 = 3.0;

/// The longest (m) of today's bridges drawn before [`CAR_STREETS_FROM_CE`]: over a canal or a
/// stream. A great river's were mostly built since, and the older ones are landmarks.
const SHORT_BRIDGE_M: f64 = 80.0;

/// The city whose streets lay at `p`, or within `margin_m` of it, where today's do by the
/// region's date: it had built there, and hasn't been laid out afresh since ([`todays_plan`]).
/// Not Venice or a temple town, which lay out their own streets.
fn built_by_then(
    source: &SettlementSource,
    p: DVec2,
    margin_m: f64,
) -> Option<&footprint::CityFootprint> {
    let dir = source.grid.spec.frame().local_to_dir(p.x, p.y);
    footprint::covering(&source.city_footprints, dir, margin_m).filter(|fp| {
        let (lat, lon) = geo_to_latlon(render_to_geo(dir));
        !matches!(fp.style, Style::Lagoon | Style::TempleTown)
            && todays_plan(lat, lon, source.grid.spec.snapshot.date())
    })
}

/// Whether a town's wall keeps today's street from `a` to `b` out: it runs through the wall, or
/// over the open ground outside it.
fn walled_off(source: &SettlementSource, a: DVec2, b: DVec2) -> bool {
    source.works.walled_across(a, b) || source.works.on_open_ground((a + b) * 0.5)
}

/// Whether the `prior` survey already holds the segment `a`–`b`: it covers the centreline
/// along the segment, in either direction. A crossing is not a duplicate.
fn duplicates(
    prior: Option<&timefly_core::settlement::city::survey::SurveyGround>,
    a: DVec2,
    b: DVec2,
) -> bool {
    prior.is_some_and(|ground| {
        !ground.is_empty()
            && [0.1, 0.5, 0.9].into_iter().all(|t| {
                let p = a.lerp(b, t);
                ground.near(p.x, p.y, 0.01)
            })
    })
}

/// The paints of the roads made of stone in tar: a street known to be asphalt, any other street
/// since 1850 (broken stone at first, then bound with tar), and a freeway.
pub const ASPHALT: [u8; 3] = [91, 91, 89];
pub const STREET: [u8; 3] = [120, 116, 111];
pub const FREEWAY: [u8; 3] = [70, 74, 78];

/// A mapped footway of today.
const FOOTWAY: [u8; 3] = [144, 142, 136];

/// How wide (m) the street packs draw a cycleway. Footways are narrower.
const CYCLEWAY_M: f64 = 2.0;

/// Whether a road painted `colour` is one of those or a coloured cycle path, drawn with their rough
/// texture. Earth tracks, cobbles, flagstones and footways are not.
pub fn tarred(colour: [u8; 3]) -> bool {
    [ASPHALT, STREET, FREEWAY].contains(&colour)
        || crate::street_kit::CYCLE_PAVING.contains(&colour)
}

impl Road {
    /// The road's paint in `year`: conjectural, by surface, a path, or a plain road before or
    /// after 1850.
    fn colour(&self, year: YearCe) -> [u8; 3] {
        match (self.surface, self.path, self.conjectural) {
            (_, _, 1) => [153, 136, 105],
            (1, _, _) => ASPHALT,
            (2, STEPPED_PATH, _) => paving::SLABS,
            (2, _, _) => paving::SETTS,
            (3, _, _) => [156, 147, 129],
            (4, _, _) => [159, 134, 104],
            (0, 1, _) if year >= YearCe(2026.0) => FOOTWAY,
            (_, 1, _) => [159, 134, 104],
            _ if year < YearCe(1850.0) => [157, 136, 111],
            _ => STREET,
        }
    }

    /// Whether it is one of today's streets drawn at `year`, before the Present, where the plan
    /// was today's by then ([`todays_plan`]) and it had been cut ([`opened_by`]). Not a footway, nor a freeway, whose deck would break off
    /// where the city ended.
    pub fn early(&self, year: YearCe) -> bool {
        year < YearCe(self.start)
            && self.start == f64::from(PRESENT_YEAR_CE)
            && self.path == 0
            && self.crossing <= 1
            && self.freeway.is_none()
            && (year >= CAR_STREETS_FROM_CE || !for_cars(self.width))
            && self
                .points
                .first()
                .is_none_or(|&first| opened_by(self.id, first, year))
    }

    /// Today's footway as the street it was in `year`, before the Present, in a town still closed
    /// to cars ([`lanes_on_foot`]). `None` for every other road.
    pub fn lane_on_foot(&self, year: YearCe) -> Option<Road> {
        let on_foot = |p: &[i32; 2]| {
            let [lon, lat] = p.map(|v| f64::from(v) * 1e-7);
            lanes_on_foot(lat, lon, year)
        };
        (self.path != 0
            && self.crossing == 0
            && year < YearCe::PRESENT
            && self.points.first().is_some_and(on_foot))
        .then(|| Road {
            path: 0,
            width: LANE_ON_FOOT_M,
            ..self.clone()
        })
    }

    /// The paint of one of today's streets in a city of `style` in `year`, before the
    /// Present: as the city paved its main streets and its lanes then, once it had asphalt as
    /// the survey says.
    fn early_colour(&self, style: Style, year: YearCe) -> [u8; 3] {
        let (main, lanes) = fabric::surfaces(style, year);
        match if self.width < MAIN_STREET_M {
            lanes
        } else {
            main
        } {
            _ if year >= CAR_STREETS_FROM_CE => self.colour(year),
            Surface::Earth => [157, 136, 111],
            Surface::Cobbles => paving::COBBLES,
            Surface::Setts => paving::SETTS,
            Surface::Stone => paving::SLABS,
            Surface::Plaster => [178, 170, 152],
            _ => STREET,
        }
    }

    /// Whether it is one of today's streets that is paved in stone.
    fn stone(&self) -> bool {
        self.path == 0
            && self.crossing <= 1
            && self.start == f64::from(PRESENT_YEAR_CE)
            && self
                .points
                .first()
                .is_some_and(|&first| paved_in_stone(self.id, first))
    }

    /// Whether it is one of today's footways. The street packs draw a cycleway as a path too, but a
    /// wider one.
    fn footway(&self, year: YearCe) -> bool {
        self.path == 1 && self.width < CYCLEWAY_M && year >= YearCe::PRESENT
    }

    /// Whether it is one of today's paved cycleways that the map draws apart from the streets. An
    /// unpaved one looks the same in the street packs as a bridle path, and stays a path.
    fn cycleway(&self, year: YearCe) -> bool {
        self.path == 1 && self.width == CYCLEWAY_M && self.surface == 1 && year >= YearCe::PRESENT
    }

    /// The paint of a road painted `colour` where its city lays pavements with `walk` and streets
    /// with `stone`: a street in setts is laid the city's way, and so is one in tar that today's map
    /// says is stone (`mapped`), which has been since the city had kerbs; one of today's footways
    /// (`footway`), unless it is of earth or gravel, is laid as the pavements beside it are.
    fn laid(colour: [u8; 3], footway: bool, mapped: bool, walk: Walk, stone: Stone) -> [u8; 3] {
        match colour {
            FOOTWAY | ASPHALT if footway && walk != Walk::Concrete => paving::walk_paint(walk),
            paving::COBBLES if stone == Stone::Klinkers => paving::stone_paint(stone),
            paving::SETTS => paving::stone_paint(stone),
            _ if mapped && tarred(colour) => paving::stone_paint(stone),
            _ => colour,
        }
    }

    /// Its kerbs and one-way direction as a street tagged `sides`, in a town where it is `urban`,
    /// in its place's `style`, with its pavements laid the way of `walk`.
    fn street_detail(
        &self,
        sides: timefly_core::settlement::city::street_detail::Sides,
        urban: bool,
        style: timefly_core::settlement::city::street_detail::Style,
        walk: Walk,
    ) -> Option<grades::Detail> {
        let kerbs =
            crate::street_kit::kerbs(self.width, sides, urban, style).laid(walk, self.width, sides);
        let one_way = match (sides.0 >> 10) & 3 {
            1 => Some(true),
            2 => Some(false),
            _ => None,
        };
        (kerbs.any() || kerbs.walked || one_way.is_some())
            .then_some(grades::Detail::Street(kerbs, one_way, style))
    }

    /// Projects one segment: a street's frontage, the ground it reserves, and its edge in the
    /// network, unless a landmark's deck replaces it.
    fn project_segment(
        &self,
        source: &SettlementSource,
        survey: &mut Survey,
        network: &mut Network,
        edge: Segment,
    ) {
        let [a, b] = edge.ends;
        // A cycleway may be drawn wider than it is mapped.
        let width = if matches!(edge.detail, Some(grades::Detail::Cycleway(_))) {
            grades::cycleways::TWO_WAY_M
        } else {
            self.width
        };
        let side = edge.axis.perp() * (width * 0.5);
        // Both road bakers classify pedestrian streets as streets (path == 0);
        // footways, tracks and steps are paths. Bridges and tunnels do not
        // control the frontage of a building on the ground below.
        let drive = self.path == 0 && self.width <= DRIVE_M;
        let left = beside_crooked_block(source, [a, b], drive);
        let drawn = left == [None; 2];
        if self.path == 0 && self.crossing == 0 && !drawn {
            Arc::make_mut(&mut survey.streets).insert(self.id, a, b, self.width * 0.5);
        }
        // The block's garage drives run in under the fronts of its houses, which would be left out.
        if !(drawn && drive) {
            self.reserve(survey, a, b, side, source.grid.spec.snapshot.date());
        }
        // A hidden generic deck must not also raise the streets at
        // either abutment. Keep its placement reservation above.
        if self.crossing == 1 && replaced_deck(source, a, b, edge.axis) {
            return;
        }
        // A rock modelled larger than the open ground it stands on hides the ways mapped there.
        if drawn || under_rock_art(source, a, b) || (self.path == 0 && through_a_pool(source, a, b))
        {
            return;
        }
        let [lo, hi] = edge.bounds;
        for ends in left.into_iter().flatten() {
            network.add(
                ends,
                self,
                edge.colour,
                [lo, hi],
                edge.clearance,
                edge.detail,
            );
        }
        network.seed(a, edge.rises[0]);
        network.seed(b, edge.rises[1]);
        if self.crossing == 1 {
            for p in [a, b] {
                if let Some(roof) = sights::onto_roof(&source.works, p) {
                    network.seed(p, grades::lift_to(source, p, roof));
                }
            }
        }
        if self.path == STEPPED_PATH && self.crossing == 1 && over_a_broad_canal(source, [a, b]) {
            network.seed(a, BROAD_LIFT_M);
            network.seed(b, BROAD_LIFT_M);
        }
    }

    /// The least width (m) of a street that parts the distant blocks where it runs.
    fn parting_m(&self, year: YearCe) -> f64 {
        let [lon, lat] = self.points.first().map_or([0; 2], |p| *p);
        block_street_m(f64::from(lat) * 1e-7, f64::from(lon) * 1e-7, year)
    }

    fn reserve(&self, survey: &mut Survey, a: DVec2, b: DVec2, side: DVec2, year: YearCe) {
        // A path can lead inside a building or pass under an overhang. Estimated
        // path and bridge widths should still keep generated lots and trees clear.
        let ground = Arc::make_mut(
            if year >= YearCe(2026.0) && (self.path != 0 || self.crossing == 1) {
                &mut survey.generated_only
            } else if self.early(year) && self.width < self.parting_m(year) {
                &mut survey.lanes
            } else {
                &mut survey.ground
            },
        );
        ground.insert([a + side, b - side, a - side]);
        ground.insert([a + side, b + side, b - side]);
        if self.path != 0 && self.crossing == 0 {
            let paths = Arc::make_mut(&mut survey.paths);
            paths.insert([a + side, b - side, a - side]);
            paths.insert([a + side, b + side, b - side]);
        }
    }

    /// The street as Venice walks it ([`timefly_core::settlement::city::venice::on_foot`]): a stone
    /// footway [`CALLE_M`] wide, with no pavements or frontage of its own. The survey gives
    /// every pedestrian street the width of a carriageway, asphalt and (its tags lost where the
    /// tiles join streets) raised pavements, and houses keep off a street's ground: most of
    /// Venice's were left out (Tony's canal shot, 2026-12-23). Its mapped footways go the same,
    /// for their bridges. `None` for every other street: one elsewhere, and the wide roads up to
    /// Piazzale Roma.
    fn calle(&self, year: YearCe) -> Option<Road> {
        let on_foot = |p: &[i32; 2]| {
            let [lon, lat] = p.map(|v| f64::from(v) * 1e-7);
            timefly_core::settlement::city::venice::on_foot(lat, lon, year)
        };
        (self.path != STEPPED_PATH
            && self.freeway.is_none()
            && self.width <= CALLE_FROM_M
            && self.points.first().is_some_and(on_foot))
        .then(|| Road {
            width: if self.crossing == 1 {
                self.width.clamp(PONTE_M, CALLE_M)
            } else {
                self.width.min(CALLE_M)
            },
            surface: 2,
            path: STEPPED_PATH,
            ..self.clone()
        })
    }

    /// Whether this is a stepped bridge over a broad canal, in a `year` before it had one.
    fn before_its_broad_bridge(
        &self,
        source: &SettlementSource,
        local: &impl Fn([i32; 2]) -> Option<DVec2>,
        year: YearCe,
    ) -> bool {
        let end = |p: Option<&[i32; 2]>| p.and_then(|&p| local(p));
        self.path == STEPPED_PATH
            && self.crossing == 1
            && year < BROAD_BRIDGED_FROM_CE
            && end(self.points.first())
                .zip(end(self.points.last()))
                .is_some_and(|(a, b)| over_a_broad_canal(source, [a, b]))
    }

    /// Its length (m).
    fn length_m(&self) -> f64 {
        let at =
            |&[lon, lat]: &[i32; 2]| latlon_to_geo(f64::from(lat) * 1e-7, f64::from(lon) * 1e-7).0;
        let pairs = self.points.array_windows::<2>();
        pairs
            .map(|[a, b]| at(a).distance(at(b)) * EARTH_RADIUS_KM * 1000.)
            .sum()
    }

    /// How high (m) the deck of a bridge `length_m` long stands `along_m` from its start, where it
    /// rises in its middle: up from the plain lift at its ends, at half the steepest grade.
    fn rise_at(&self, along_m: f64, length_m: f64) -> f64 {
        if self.rise <= 0. {
            return 0.;
        }
        let from_end = along_m.min(length_m - along_m).max(0.);
        self.rise
            .min(grades::ROAD_LIFT + from_end * grades::GRADE * 0.5)
    }

    /// Whether one of today's bridges stands at the region's date, before the Present: over
    /// water, between two banks built by then. The others are mostly expressways raised over the
    /// city since.
    fn bridged_by_then(
        &self,
        source: &SettlementSource,
        local: &impl Fn([i32; 2]) -> Option<DVec2>,
    ) -> bool {
        let bank = |p: Option<&[i32; 2]>| {
            p.and_then(|&p| local(p))
                .is_some_and(|p| built_by_then(source, p, BRIDGE_BANK_M).is_some())
        };
        let ends = || Some(local(*self.points.first()?)?.distance(local(*self.points.last()?)?));
        // A bridge with a known opening year is drawn from its own row ([`historical`]).
        let dated = |&first: &[i32; 2]| dated_bridge(self.id, first);
        if self.points.first().is_some_and(dated) {
            return false;
        }
        if source.grid.spec.snapshot.date() < CAR_STREETS_FROM_CE
            && ends().is_none_or(|m| m > SHORT_BRIDGE_M)
        {
            return false;
        }
        let k = self.points.len() / 2;
        let over_water = (k > 0)
            .then(|| Some((local(self.points[k - 1])? + local(self.points[k])?) * 0.5))
            .flatten()
            .is_some_and(|p| drawn_water(&source.grid, p.x, p.y).is_some());
        over_water && bank(self.points.first()) && bank(self.points.last())
    }

    /// The paint of its stretch between `ends` at the region's date, or `None` where it wasn't
    /// there yet: one of today's streets (`early`), on ground not built or walled off then.
    fn stands(
        &self,
        source: &SettlementSource,
        early: bool,
        [start, end]: [DVec2; 2],
        year: YearCe,
    ) -> Option<[u8; 3]> {
        if !early {
            return Some(self.colour(year));
        }
        let bridge = self.crossing == 1;
        let margin = if bridge { BRIDGE_BANK_M } else { 0.0 };
        let city = built_by_then(source, (start + end) * 0.5, margin);
        if bridge {
            return Some(city.map_or(self.colour(year), |c| self.early_colour(c.style, year)));
        }
        city.filter(|_| !walled_off(source, start, end))
            .map(|c| self.early_colour(c.style, year))
    }

    /// Its sides, where they are drawn with it: a present-day street on the ground carries its
    /// kerbs, its tagged sides by its way; an older stop's city street its era's, untagged
    /// ([`timefly_core::settlement::city::street_detail::sidewalks_in`]).
    fn sides_drawn(
        &self,
        survey: &Survey,
        network: &Network,
        year: YearCe,
    ) -> Option<street_detail::Sides> {
        let present = year == YearCe::PRESENT;
        (survey.detail.street()
            && (present || street_detail::sidewalks_in(year))
            && self.path == 0
            && self.crossing == 0
            && !mask_modern_only(self))
        .then(|| {
            if present {
                network.street_sides(self.id)
            } else {
                street_detail::Sides::default()
            }
        })
    }

    pub fn project(
        &self,
        source: &SettlementSource,
        key: SettlementTileKey,
        survey: &mut Survey,
        network: &mut Network,
        mask_modern: bool,
        prior: Option<&timefly_core::settlement::city::survey::SurveyGround>,
    ) {
        if self.crossing == 2 || self.width <= 0. {
            return;
        }
        let year = source.grid.spec.snapshot.date();
        let early = self.early(year);
        if !early && let Some(calle) = self.calle(year) {
            return calle.project(source, key, survey, network, mask_modern, prior);
        }
        let basis = source.grid.spec.frame().basis();
        let local = |p: [i32; 2]| {
            let dir = geo_to_render(latlon_to_geo(
                f64::from(p[1]) * 1e-7,
                f64::from(p[0]) * 1e-7,
            ));
            basis.dir_to_local(dir).map(|(x, z)| DVec2::new(x, z))
        };
        if let Some(profile) = &self.freeway {
            profile.project(source, key, survey, network, self, local);
            return;
        }
        let rect = key.rect();
        let lo = DVec2::from(rect.min_m);
        let hi = lo + rect.size_m;
        let present = source.grid.spec.snapshot.year() == CalendarYear::PRESENT;
        let street = self.sides_drawn(survey, network, year);
        let style = network.street_style();
        // Whether the street runs through a city, at its first segment in reach: once a way, as
        // the footprints test is too dear for every segment of a dense city's streets.
        let urban = std::cell::OnceCell::new();
        // What its pavements and, if it is one of stone, its carriageway are laid with: once a way
        // too, by its first segment in reach.
        let pavings = std::cell::OnceCell::new();
        let town = |a: DVec2, b: DVec2| {
            *urban.get_or_init(|| {
                let mid = (a + b) * 0.5;
                let city = timefly_core::settlement::city::footprint::covering(
                    &source.city_footprints,
                    basis.local_to_dir(mid.x, mid.y),
                    0.,
                );
                // An older city's streets are kerbed where they are paved; a city's lanes take
                // its own colours.
                (
                    city.is_some_and(|fp| present || paved_in(fp.style, year)),
                    city.map_or(style, |fp| style.with_lanes_of(fp.street_style)),
                )
            })
        };
        let cycleway = self.cycleway(year);
        // How far along the way each of its points lies, and how long it is.
        let mut along_m = 0.;
        let length_m = if self.rise > 0. { self.length_m() } else { 0. };
        let mapped_stone = self.stone() && street_detail::sidewalks_in(year);
        if early && self.crossing == 1 && !self.bridged_by_then(source, &local) {
            return;
        }
        if self.before_its_broad_bridge(source, &local, year) {
            return;
        }
        let mut prev = None;
        for (idx, &point) in self.points.iter().enumerate() {
            let next = local(point);
            if let (Some(start), Some(end)) = (prev, next)
                && let Some((a, b)) = clip(start, end, lo - SITE_REACH_M, hi + SITE_REACH_M)
                && let Some(axis) = (b - a).try_normalize()
                && let Some(colour) = self.stands(source, early, [start, end], year)
            {
                let (walk, stone) = *pavings.get_or_init(|| {
                    let mid = (a + b) * 0.5;
                    let dir = render_to_geo(basis.local_to_dir(mid.x, mid.y));
                    let walk = source.paving.walk(dir, Some(self.width));
                    (walk, source.paving.stone(dir))
                });
                let colour = Self::laid(colour, self.footway(year), mapped_stone, walk, stone);
                let segments = if mask_modern {
                    outside_modern(a, b, &|p| {
                        let (lat, lon) = geo_to_latlon(render_to_geo(basis.local_to_dir(p.x, p.y)));
                        tile_position(lat, lon)
                    })
                } else {
                    vec![(a, b)]
                };
                let segments = escalators::beside(self.path, segments, &source.escalators);
                let segments = sights::outside(segments, &source.paved);
                for (a, b) in segments {
                    if duplicates(prior, a, b) {
                        continue;
                    }
                    let clearance = if present && self.crossing != 3 {
                        Clearance::road([self.points[idx - 1], point], start.distance(end))
                            .on_segment([start, end], [a, b])
                    } else {
                        Clearance::default()
                    };
                    let edge = Segment {
                        ends: [a, b],
                        axis,
                        colour,
                        bounds: [lo, hi],
                        clearance,
                        rises: [a, b].map(|p| self.rise_at(along_m + start.distance(p), length_m)),
                        detail: if cycleway {
                            Some(grades::Detail::Cycleway(grades::cycleways::Cycleway {
                                one_way: street_detail::way_of_row(self.id)
                                    .map(|_| network.street_sides(self.id).one_way()),
                                style: town(a, b).1,
                                from_m: along_m + start.distance(a),
                            }))
                        } else if let Some(sides) = street {
                            let (urban, style) = town(a, b);
                            self.street_detail(sides, urban, style, walk)
                        } else if self.footway(year)
                            && self.surface <= 1
                            && walk == Walk::Concrete
                            && self.crossing == 0
                        {
                            Some(grades::Detail::Footway(town(a, b).1))
                        } else {
                            None
                        },
                    };
                    self.project_segment(source, survey, network, edge);
                }
            }
            if let (Some(start), Some(end)) = (prev, next) {
                along_m += start.distance(end);
            }
            prev = next;
        }
    }
}

/// [`Road::path`] of a footway whose bridges are low and stepped ([`grades`]).
const STEPPED_PATH: u8 = 2;
/// A calle's drawn width (m): most of Venice's are 2 to 4 m across.
const CALLE_M: f64 = 3.0;
/// The narrowest (m) a bridge of Venice is drawn: the survey gives most of its footways one
/// guessed width of 1.5 m.
const PONTE_M: f64 = 2.4;
/// The widest (m) surveyed street of Venice drawn as one: the survey's 6 m pedestrian streets,
/// not its roads.
const CALLE_FROM_M: f64 = 6.5;

/// The lift (m) of a stepped bridge over a broad canal, for the boats with cabins and funnels under
/// it: the Accademia's iron one of 1854 left 4.2 m, and was in their way.
const BROAD_LIFT_M: f64 = 3.6;
/// How far across (m) a broad canal of Venice is at the least: the Grand Canal alone.
const BROAD_M: f64 = 33.0;
/// When the Grand Canal's second bridge, the Accademia's, was built; the Rialto (a landmark) was the
/// only one before it.
const BROAD_BRIDGED_FROM_CE: YearCe = YearCe(1854.0);

/// Whether the water that a bridge's piece runs over, or up to, is a broad canal's.
fn over_a_broad_canal(source: &SettlementSource, [a, b]: [DVec2; 2]) -> bool {
    const STEP_M: f64 = 3.0;
    let axis = (b - a).normalize_or_zero();
    let reach = ((a.distance(b) / 2.0 + BROAD_M + 12.0) / STEP_M).ceil() as i32;
    let (mut wet, mut most) = (0, 0);
    for k in -reach..=reach {
        let p = (a + b) / 2.0 + axis * (STEP_M * f64::from(k));
        wet = if drawn_water(&source.grid, p.x, p.y).is_some() {
            wet + 1
        } else {
            0
        };
        most = most.max(wet);
    }
    f64::from(most) * STEP_M >= BROAD_M
}

/// Whether a city of `style`'s main streets are paved with kerbs in calendar `year`
/// ([`timefly_core::settlement::city::fabric::kerbed`]).
fn paved_in(style: timefly_core::settlement::Style, year: YearCe) -> bool {
    use timefly_core::settlement::city::fabric;
    fabric::kerbed(fabric::surfaces(style, year).0, true)
}

/// Whether a row is drawn by its own profile or is a link too short to carry kerbs: none.
fn mask_modern_only(road: &Road) -> bool {
    road.freeway.is_some() || road.width < 4.0
}

// Short footway links between the two sides of these decks are mapped
// across the road. Drawing them at the default path lift hangs a detached
// walkway just above the water. Test the full edge before tile clipping
// so a longer crossing street is never mistaken for a link.
fn deck_walk(source: &SettlementSource, a: DVec2, b: DVec2) -> bool {
    source.works.landmarks().any(|p| {
        if !p.contains(a, 0.) || !p.contains(b, 0.) {
            return false;
        }
        let x = ((a + b) * 0.5 - p.centre).dot(p.axis);
        match p.entry.id.as_str() {
            "sydney-harbour-bridge" => x.abs() <= 280.,
            "tower-bridge" => x.abs() <= 60.,
            "williamsburg-bridge" => x.abs() <= 650.,
            "newyorkcity-george-washington-bridge" => x.abs() <= 560.,
            "paris-pont-neuf" => !(-50.0..=0.0).contains(&x),
            _ => false,
        }
    })
}

// Only discard whole survey edges. Chords that continue past the model
// still need their visible portion and its elevation outside the footprint.
fn replaced_deck(source: &SettlementSource, a: DVec2, b: DVec2, axis: DVec2) -> bool {
    source
        .works
        .landmarks()
        .any(|p| replaces_edge(p, a, b, axis))
}

fn under_rock_art(source: &SettlementSource, a: DVec2, b: DVec2) -> bool {
    source
        .works
        .landmarks()
        .filter(|p| p.entry.category == "rock art")
        .any(|p| [a, b, (a + b) * 0.5].iter().any(|q| p.contains(*q, 0.)))
}

/// How wide (m) today's survey draws a drive or an alley at most.
const DRIVE_M: f64 = 4.0;

/// What is left to draw of the way between `ends` where Lombard Street's crooked block draws its own
/// bends, stairs and drives: the pieces short of the block and beyond it. A street that only crosses
/// is left whole, and of a `drive` that leaves the block for a garage there is nothing.
fn beside_crooked_block(
    source: &SettlementSource,
    ends: [DVec2; 2],
    drive: bool,
) -> [Option<[DVec2; 2]>; 2] {
    let whole = [Some(ends), None];
    let Some(p) = (source.works.landmarks()).find(|p| p.entry.id == "sanfrancisco-lombard-street")
    else {
        return whole;
    };
    if drive && ends.iter().any(|q| p.contains(*q, 1.)) {
        return [None; 2];
    }
    let [a, b] = ends.map(|q| {
        let d = q - p.centre;
        DVec2::new(d.dot(p.axis), d.dot(p.axis.perp()))
    });
    if a.y.abs().max(b.y.abs()) > p.half.y + 1. {
        return whole;
    }
    let at = |x: f64| ends[0].lerp(ends[1], (x - a.x) / (b.x - a.x));
    let outer = |side: f64| {
        let edge = side * p.half.x;
        match [a, b].map(|q| (q.x - edge) * side > 0.) {
            [true, true] => Some(ends),
            [true, false] => Some([ends[0], at(edge)]),
            [false, true] => Some([at(edge), ends[1]]),
            [false, false] => None,
        }
    };
    [outer(-1.), outer(1.)]
}

/// Whether a street of an old map runs through a public pool that has stood there since: its lamps
/// and poles would stand in the water.
fn through_a_pool(source: &SettlementSource, a: DVec2, b: DVec2) -> bool {
    const INSIDE_M: f64 = 3.;
    source
        .works
        .landmarks()
        .filter(|p| p.entry.group == "new-york-pools")
        .any(|p| {
            let within = |share: f64| p.contains(a.lerp(b, share), -INSIDE_M);
            (0..=8).any(|k| within(f64::from(k) / 8.))
        })
}

fn replaces_edge(p: &timefly_core::landmarks::Placed, a: DVec2, b: DVec2, axis: DVec2) -> bool {
    // A dam carries its own road, and the Library of Congress its own stairs over the drive.
    if matches!(p.stage.params, Params::Dam(_)) || p.entry.id == "washingtondc-library-of-congress"
    {
        return p.contains(a, 15.) || p.contains(b, 15.) || p.contains((a + b) * 0.5, 15.);
    }
    // The mapped deck follows a tighter coastal bend at the ends.
    let (margin, alignment) = match p.entry.id.as_str() {
        "crossing-sea-cliff" => (40., 0.6),
        "crossing-bixby" => (14., 0.8),
        "crossing-golden" => (2., 0.3),
        // Offset historical OHM deck (w198571976) drifts ~4 m east and ~19 m past the ends.
        "crossing-old-london" => (22., 0.8),
        _ => return p.contains(a, 2.) && p.contains(b, 2.) && follows_deck(p, (a + b) * 0.5, axis),
    };
    p.axis.dot(axis).abs() > alignment && p.contains(a, margin) && p.contains(b, margin)
}

// Do not hang a second low deck through a purpose-built bridge. Other roads
// crossing its footprint still pass underneath it.
/// Whether a landmark placement represents a bridge, viaduct, or causeway structure.
pub(super) fn is_bridge_landmark(p: &timefly_core::landmarks::Placed) -> bool {
    matches!(
        p.stage.params,
        Params::ArchBridge(_)
            | Params::SuspensionBridge(_)
            | Params::CantileverBridge(_)
            | Params::BasculeBridge(_)
            | Params::MillauViaduct(_)
            | Params::PonteVecchio(_)
            | Params::Causeway(_)
    ) || (matches!(p.stage.params, Params::WorldSite(_))
        && matches!(p.entry.category.as_str(), "bridges" | "bridge"))
        || p.entry.id == "pont-du-gard"
}

fn landmark_span(source: &SettlementSource, mid: DVec2, axis: DVec2) -> bool {
    source.works.landmarks().any(|p| follows_deck(p, mid, axis))
}

fn follows_deck(p: &timefly_core::landmarks::Placed, mid: DVec2, axis: DVec2) -> bool {
    if !p.contains(mid, 0.) {
        return false;
    }
    // The asymmetric footprint extends beyond the island tunnel.
    // Retain the mapped eastern viaduct from the exit onward.
    if p.entry.id == "sanfrancisco-san-franciscooakland-bay-bridge"
        && (mid - p.centre).dot(p.axis) > 1652.
    {
        return false;
    }
    // Compare against the local tangent on curved decks. A single
    // bearing would miss the Coronado bend and erase crossing roads.
    if matches!(
        p.entry.id.as_str(),
        "sandiego-san-diegocoronado-bridge"
            | "mont-saint-michel-causeway"
            | "crossing-maputo"
            | "crossing-montreal-jacques-cartier"
            | "crossing-montreal-champlain"
            | "crossing-montreal-mercier"
    ) {
        let here = mid - p.centre;
        let local = DVec2::new(here.dot(p.axis), here.dot(p.axis.perp()));
        let aligned = |a: DVec2, b: DVec2, width: f64| {
            let d = b - a;
            let t = (local - a).dot(d) / d.length_squared();
            local.distance(a + d * t.clamp(0., 1.)) < width
                && axis.dot(p.axis * d.x + p.axis.perp() * d.y).abs() > 0.8 * d.length()
        };
        if p.entry.id != "mont-saint-michel-causeway" {
            let tolerance = match p.entry.id.as_str() {
                "crossing-maputo" => 54.,
                // Three decks side by side.
                "crossing-montreal-champlain" => 40.,
                _ => 19.,
            };
            return p.cleared_spots().is_some_and(|spots| {
                spots.array_windows().any(|&[[x, z, _], [u, v, _]]| {
                    aligned(DVec2::new(x, z), DVec2::new(u, v), tolerance)
                })
            });
        }
        let Params::Causeway(causeway) = &p.stage.params else {
            return false;
        };
        let point = |[x, z, _]: [f32; 3]| DVec2::new(f64::from(x), f64::from(z));
        return causeway
            .course_m
            .array_windows()
            .any(|&[start, end]| aligned(point(start), point(end), 9.));
    }
    p.axis.dot(axis).abs() > 0.8
        && !matches!(p.stage.params, Params::Causeway(_))
        && is_bridge_landmark(p)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An earth street is laid right up to what stands in it, and on past it.
    #[test]
    fn a_high_deck_climbs_from_its_ends_to_its_middle() {
        let mut deck = road_of_metres(2_000., 15.);
        let length = deck.length_m();
        assert!((length - 2_000.).abs() < 5., "{length}");
        assert_eq!(deck.rise_at(0., length), grades::ROAD_LIFT);
        assert_eq!(deck.rise_at(length, length), grades::ROAD_LIFT);
        assert_eq!(deck.rise_at(length / 2., length), 15.);
        let climbing = deck.rise_at(100., length);
        assert!(climbing > grades::ROAD_LIFT && climbing < 15.);
        deck.rise = 0.;
        assert_eq!(deck.rise_at(length / 2., length), 0.);
    }

    /// A bridge along the equator, `metres` long, whose deck rises `rise` metres.
    fn road_of_metres(metres: f64, rise: f64) -> Road {
        Road {
            id: 1,
            start: 1900.,
            end: 2027.,
            width: 8.,
            surface: 0,
            crossing: 1,
            conjectural: 0,
            path: 0,
            points: vec![[0, 0], [(metres / 111_195. * 1e7) as i32, 0]],
            rise,
            freeway: None,
        }
    }

    #[test]
    fn an_earth_street_closes_round_what_stands_in_it() {
        let source = crate::test_support::flat_source_at(39.4, -76.3, 30.);
        let covered = |mapped: bool| {
            let mut survey = Survey::default();
            if mapped {
                let [a, b, c, d] =
                    [[29., 20.], [31., 20.], [31., 40.], [29., 40.]].map(DVec2::from);
                let ground = Arc::make_mut(&mut survey.ground);
                ground.insert([a, b, c]);
                ground.insert([a, c, d]);
            }
            let ends = [DVec2::new(10., 30.), DVec2::new(58., 30.)];
            let made = TownStreet::Dirt;
            town_street(&source, &mut survey, &Default::default(), ends, 20., made);
            let strips = survey.chunks.values().flat_map(|c| c.roads.clone());
            strips
                .map(|s| {
                    let long = s.corners[0].distance(s.corners[1]);
                    long * s.corners[0].distance(s.corners[3])
                })
                .sum::<f32>()
        };
        let (open, crossed) = (covered(false), covered(true));
        assert!((open - 960.0).abs() < 1.0, "{open}");
        assert!((830.0..=920.0).contains(&crossed), "{crossed}");
    }

    /// A small modern town's street follows its ground in short stretches: asphalt between and
    /// above its pavements, or broken stone alone before there were any.
    #[test]
    fn a_small_towns_street_lies_between_its_pavements() {
        let source = crate::test_support::flat_source_at(39.4, -76.3, 30.);
        let strips = |made| {
            let mut survey = Survey::default();
            let ends = [DVec2::new(10., 30.), DVec2::new(58., 30.)];
            town_street(&source, &mut survey, &Default::default(), ends, 9., made);
            let chunks = survey.chunks.values();
            chunks.flat_map(|c| c.roads.clone()).collect::<Vec<_>>()
        };
        let wide = |s: &Strip| s.corners[0].distance(s.corners[3]);
        let dirt = strips(TownStreet::Dirt);
        assert_eq!(dirt.len(), 16 * 3);
        assert!(
            dirt.iter()
                .all(|s| s.colour == TOWN_DIRT && (wide(s) - 3.0).abs() < 0.01)
        );
        let plain = strips(TownStreet::Stone);
        assert_eq!(plain.len(), 4);
        assert!(plain.iter().all(|s| s.colour == STREET));
        let paved = strips(TownStreet::Paved);
        assert_eq!(paved.len(), 8);
        for pair in paved.chunks(2) {
            let [pavement, carriageway] = pair else {
                unreachable!()
            };
            assert_eq!(
                [pavement.colour, carriageway.colour],
                [TOWN_PAVEMENT, ASPHALT]
            );
            assert!(wide(carriageway) + 2.0 < wide(pavement));
            assert!(carriageway.corners[0].y > pavement.corners[0].y);
        }
    }

    /// A segment within one surveyed tile of the modern road survey is left to it; one within
    /// an unsurveyed tile is kept whole; one leaving the survey is kept from the tile edge on;
    /// one across the dateline is kept whole.
    #[test]
    fn historical_roads_stop_only_where_the_modern_survey_covers_them() {
        let geo = |p: DVec2| p;
        let at = |x: f64| DVec2::new(x, 7193.5);
        assert!(surveyed(at(1005.5)) && surveyed(at(1006.5)) && !surveyed(at(1007.5)));
        assert_eq!(outside_modern(at(1005.2), at(1005.8), &geo), []);
        assert_eq!(
            outside_modern(at(1007.2), at(1007.8), &geo),
            [(at(1007.2), at(1007.8))]
        );
        assert_eq!(
            outside_modern(at(1005.5), at(1007.5), &geo),
            [(at(1007.), at(1007.5))]
        );
        let across = DVec2::new(16_380.5, 7193.5);
        assert_eq!(outside_modern(at(3.5), across, &geo), [(at(3.5), across)]);
    }

    /// Paint by survey class: conjectural, by surface, a path, a plain road before 1850, else
    /// asphalt grey.
    #[test]
    fn a_road_is_painted_by_its_surface_and_date() {
        let road = |surface, path, conjectural| Road {
            id: 1,
            start: 0.,
            end: 0.,
            width: 4.,
            surface,
            crossing: 0,
            conjectural,
            path,
            points: Vec::new(),
            rise: 0.,
            freeway: None,
        };
        assert_eq!(road(1, 0, 1).colour(YearCe(2000.)), [153, 136, 105]);
        assert_eq!(road(1, 0, 0).colour(YearCe(2000.)), [91, 91, 89]);
        assert_eq!(road(2, 0, 0).colour(YearCe(2000.)), paving::SETTS);
        assert_eq!(road(3, 0, 0).colour(YearCe(2000.)), [156, 147, 129]);
        assert_eq!(road(0, 1, 0).colour(YearCe(2000.)), [159, 134, 104]);
        assert_eq!(road(0, 1, 0).colour(YearCe(2026.)), [144, 142, 136]);
        assert_eq!(road(4, 1, 0).colour(YearCe(2026.)), [159, 134, 104]);
        assert_eq!(road(0, 0, 0).colour(YearCe(1800.)), [157, 136, 111]);
        assert_eq!(road(0, 0, 0).colour(YearCe(1900.)), [120, 116, 111]);
    }

    #[test]
    fn a_stone_street_and_a_footway_are_laid_their_citys_way() {
        let laid = |colour, mapped, walk| {
            Road::laid(colour, colour == FOOTWAY, mapped, walk, Stone::Klinkers)
        };
        let bricks = paving::stone_paint(Stone::Klinkers);
        assert_eq!(laid(ASPHALT, true, Walk::Concrete), bricks);
        assert_eq!(laid(STREET, true, Walk::Concrete), bricks);
        assert_eq!(laid(ASPHALT, false, Walk::Panot), ASPHALT);
        for old in [paving::SETTS, paving::COBBLES] {
            assert_eq!(laid(old, false, Walk::Panot), bricks);
        }
        let earth = [157, 136, 111];
        assert_eq!(laid(earth, true, Walk::Panot), earth);
        assert_eq!(laid(paving::SLABS, true, Walk::Panot), paving::SLABS);
        let tiles = paving::walk_paint(Walk::Panot);
        assert_eq!(laid(FOOTWAY, false, Walk::Panot), tiles);
        assert_eq!(laid(FOOTWAY, false, Walk::Concrete), FOOTWAY);
        let cobbled = Road::laid(paving::COBBLES, false, false, Walk::Granite, Stone::Fans);
        assert_eq!(cobbled, paving::COBBLES);
        let tarred = |footway| Road::laid(ASPHALT, footway, false, Walk::Panot, Stone::Setts);
        assert_eq!([tarred(true), tarred(false)], [tiles, ASPHALT]);
    }

    /// A street of Venice is a stone footway between its houses, without pavements, and its
    /// bridge a low one they stand against; the same street in Mestre is asphalt with
    /// pavements, and its ground is kept clear.
    #[test]
    fn venices_streets_are_footways_its_houses_stand_along() {
        let laid = |lat: f64, lon: f64, crossing: u8| {
            let source = crate::test_support::flat_source_at(lat, lon, 2.);
            let at = |east: f64| [((lon + east) * 1e7) as i32, ((lat - 0.0005) * 1e7) as i32];
            let road = Road {
                id: 10,
                start: 2026.,
                end: 2027.,
                width: 6.,
                surface: 1,
                crossing,
                conjectural: 0,
                path: 0,
                points: vec![at(0.0002), at(0.0012)],
                rise: 0.,
                freeway: None,
            };
            let mut survey = Survey::default();
            let mut network = Network::default();
            let key = SettlementTileKey { ix: 0, iz: 0 };
            road.project(&source, key, &mut survey, &mut network, false, None);
            while network.pending() {
                network.step(&source, key, &mut survey);
            }
            survey
        };
        // By the street, 55.6 m south of the region's middle, 2.5 m off its own.
        let beside = timefly_core::settlement::OrientedRect {
            centre: [45., 58.1],
            half: [0.4, 0.4],
            yaw: 0.,
        };
        let width = |s: &Survey| {
            let strips: Vec<&Strip> = s.chunks.values().flat_map(|c| &c.roads).collect();
            assert!(!strips.is_empty());
            let across = strips[0].corners[0].distance(strips[0].corners[3]);
            (across, strips[0].colour)
        };
        let venice = laid(45.4372, 12.3320, 0);
        assert!(!venice.ground.overlaps(&beside));
        let (across, colour) = width(&venice);
        assert!((across - 3.).abs() < 0.01, "{across}");
        assert_eq!(colour, [147, 140, 128]);
        let mestre = laid(45.4900, 12.2420, 0);
        assert!(mestre.ground.overlaps(&beside));
        let (across, colour) = width(&mestre);
        assert!((across - 6.).abs() < 0.01, "{across}");
        assert_eq!(colour, [91, 91, 89]);
        // Bridges: the deck two metres up in Venice, and no viaduct to its houses.
        let deck = |s: &Survey| {
            let spans = s.chunks.values().flat_map(|c| &c.freeways);
            spans
                .flat_map(|s| s.corners)
                .map(|c| c.y)
                .fold(f32::MIN, f32::max)
        };
        let venice = laid(45.4372, 12.3320, 1);
        assert!(venice.viaduct_levels.is_empty());
        assert!((deck(&venice) - 4.).abs() < 0.5, "{}", deck(&venice));
        let mestre = laid(45.4900, 12.2420, 1);
        assert!(!mestre.viaduct_levels.is_empty());
        assert!(deck(&mestre) > 8., "{}", deck(&mestre));
    }

    /// Today's streets stand at 1974 and 1991 where the city had built by then (Bangkok's
    /// centre and Midtown's tower ground, not the rice fields east of it), with a bridge over water between two built banks;
    /// never an expressway raised over the city, a footway, a freeway's profile, or any at a stop
    /// before 1800.
    #[test]
    fn todays_streets_stand_early_on_ground_built_by_then() {
        let street = |lat: f64, lon: f64, path: u8, crossing: u8| {
            let at = |east: f64| [((lon + east) * 1e7) as i32, ((lat - 0.0005) * 1e7) as i32];
            Road {
                id: 10,
                start: 2026.,
                end: 2027.,
                width: 8.,
                surface: 1,
                crossing,
                conjectural: 0,
                path,
                points: vec![at(0.0002), at(0.0012)],
                rise: 0.,
                freeway: None,
            }
        };
        let laid = |(lat, lon): (f64, f64), year: i32, road: Road, height: f32| {
            let flat =
                |height| crate::test_support::flat_source_in(lat, lon, height, CalendarYear(year));
            // The city stands on dry ground; the road may run over water.
            let mut source = flat(2.);
            source.grid = flat(height).grid;
            assert!(road.early(source.grid.spec.snapshot.date()));
            let mut survey = Survey::default();
            let mut network = Network::default();
            let key = SettlementTileKey { ix: 0, iz: 0 };
            road.project(&source, key, &mut survey, &mut network, false, None);
            survey
        };
        let (city, fields) = ((13.75, 100.51), (13.75, 100.95));
        let drawn = |at: (f64, f64), year, crossing, height| {
            let survey = laid(at, year, street(at.0, at.1, 0, crossing), height);
            !survey.ground.is_empty()
        };
        for year in [1974, 1991] {
            assert!(drawn(city, year, 0, 2.), "{year}");
            assert!(drawn(city, year, 1, -4.), "{year}: bridge");
            assert!(!drawn(city, year, 1, 2.), "{year}: raised over the city");
            assert!(!drawn(fields, year, 0, 2.), "{year}: fields");
            assert!(!drawn(fields, year, 1, -4.), "{year}: bridge in the fields");
        }
        // 53rd Street by the Museum of Modern Art runs over ground Midtown's towers hold.
        let midtown = (40.761_52, -73.977_97);
        for year in [1929, 1950, 1974, 1991] {
            assert!(drawn(midtown, year, 0, 2.), "{year}: Midtown");
        }
        // Only the houses keep off a narrow one.
        let lane = Road {
            width: MAIN_STREET_M - 0.1,
            ..street(city.0, city.1, 0, 0)
        };
        let survey = laid(city, 1991, lane, 2.);
        assert!(survey.ground.is_empty() && !survey.lanes.is_empty());
        let early = |r: Road, year: f64| r.early(YearCe(year));
        assert!(early(street(13.75, 100.51, 0, 0), 1800.));
        // A service lane, a slip road and a motorway came with the cars.
        for width in CAR_AGE_WIDTHS_M {
            let road = || Road {
                width,
                ..street(13.75, 100.51, 0, 0)
            };
            assert!(early(road(), 1974.) && !early(road(), 1929.), "{width}");
        }
        assert!(!early(street(13.75, 100.51, 0, 0), 2026.));
        assert!(!early(street(13.75, 100.51, 1, 0), 1991.));
        // A dated source's street keeps its own dates.
        let dated = Road {
            start: 2000.,
            ..street(13.75, 100.51, 0, 0)
        };
        assert!(!dated.early(YearCe(1991.)));
    }

    /// Fez's lanes are footways on today's map. In the past they are its streets, and no footway
    /// elsewhere is one.
    #[test]
    fn a_footway_is_a_lane_of_an_old_town_closed_to_cars() {
        let road = |lat: f64, lon: f64, path| Road {
            id: 10,
            start: 2026.,
            end: 2027.,
            width: 2.,
            surface: 0,
            crossing: 0,
            conjectural: 0,
            path,
            points: vec![[(lon * 1e7) as i32, (lat * 1e7) as i32]],
            rise: 0.,
            freeway: None,
        };
        let at = |lat, lon, year| road(lat, lon, 1).lane_on_foot(YearCe(year));
        for year in [1400., 1776., 1929., 1991.] {
            let lane = at(34.0640, -4.9790, year).expect("a lane");
            assert!(lane.early(YearCe(year)), "{year}");
        }
        for (lat, lon, year) in [
            (34.0640, -4.9790, 1200.),
            (34.0640, -4.9790, 2026.),
            (33.5092, 36.3110, 1776.),
        ] {
            assert!(at(lat, lon, year).is_none(), "{lat}, {lon} in {year}");
        }
        assert!(
            road(34.0640, -4.9790, 0)
                .lane_on_foot(YearCe(1776.))
                .is_none()
        );
    }

    /// Every street parts the blocks of an old town that kept its plan; elsewhere the main
    /// streets do, narrower ones before the cars.
    #[test]
    fn an_old_towns_blocks_part_at_its_narrow_streets() {
        let nanjing = |year| block_street_m(32.052, 118.767, YearCe(year));
        let paris = |year| block_street_m(48.8566, 2.3522, YearCe(year));
        assert!(nanjing(1776.) < 6. && nanjing(1900.) < 6. && nanjing(1991.) == MAIN_STREET_M);
        assert!(paris(1900.) < paris(1974.) && paris(1900.) > 6.);
    }

    /// Before the cars, today's streets stand in the city of the day, paved as it was, and a
    /// town rebuilt since keeps its made-up ones.
    #[test]
    fn an_old_city_takes_todays_streets_as_it_paved_them() {
        let laid = |(lat, lon): (f64, f64), year: i32, crossing: u8, metres: f64| {
            let at = |east: f64| [((lon + east) * 1e7) as i32, (lat * 1e7) as i32];
            let road = Road {
                id: 10,
                start: 2026.,
                end: 2027.,
                width: 8.,
                surface: 1,
                crossing,
                conjectural: 0,
                path: 0,
                points: vec![at(0.0002), at(0.0002 + metres / 111_200.)],
                rise: 0.,
                freeway: None,
            };
            let flat =
                |height| crate::test_support::flat_source_in(lat, lon, height, CalendarYear(year));
            let mut source = flat(2.);
            source.grid = flat(if crossing == 1 { -4. } else { 2. }).grid;
            let mut survey = Survey::default();
            let mut network = Network::default();
            let key = SettlementTileKey { ix: 0, iz: 0 };
            road.project(&source, key, &mut survey, &mut network, false, None);
            !survey.ground.is_empty()
        };
        let (mexico, paris) = ((19.4335, -99.1330), (48.8600, 2.3450));
        // Suzhou kept its plan of 1229; Mexico City's streets are today's from 1800.
        let suzhou = (31.3130, 120.6230);
        for year in [1200, 1450, 1776] {
            assert!(laid(suzhou, year, 0, 60.), "{year}");
            assert!(!laid(mexico, year, 0, 60.), "{year}");
        }
        for year in [1820, 1857, 1900, 1950] {
            assert!(laid(mexico, year, 0, 60.), "{year}");
            assert!(laid(mexico, year, 1, 60.), "{year}: a short bridge");
            assert!(!laid(mexico, year, 1, 200.), "{year}: a long one");
        }
        assert_eq!(
            [1820, 1857, 1900].map(|y| laid(paris, y, 0, 60.)),
            [false, false, true]
        );
        let road = |width| {
            Road {
            width,
            ..serde_json::from_str::<Road>(
                r#"{"id":1,"start":2026,"end":2027,"width":8,"surface":1,"crossing":0,"conjectural":0,"path":0,"points":[]}"#,
            )
            .unwrap()
        }
        };
        let paint = |width, style, year| road(width).early_colour(style, YearCe(year));
        assert_eq!(paint(9., Style::Medina, 1820.), [157, 136, 111]);
        assert_eq!(
            paint(9., Style::Medieval, 1820.),
            paint(6., Style::Medieval, 1900.)
        );
        assert_eq!(paint(9., Style::Medieval, 1900.), [120, 116, 111]);
        assert_eq!(paint(9., Style::Medieval, 1974.), [91, 91, 89]);
    }

    /// The steps of a little bridge of Venice stand at its foot, in short strips, and its
    /// footway runs level along the quay up to them; elsewhere a footbridge has a long ramp.
    /// (The one by the Rialto was a slab along the quay, 2026-12-23.)
    #[test]
    fn venices_bridges_have_steps_at_their_feet() {
        let raised = |lat: f64, lon: f64| {
            let source = crate::test_support::flat_source_at(lat, lon, 2.);
            let way = |crossing: u8, width: f64, from: f64, to: f64| {
                let at = |east: f64| [((lon + east) * 1e7) as i32, ((lat - 0.0005) * 1e7) as i32];
                Road {
                    id: 10,
                    start: 2026.,
                    end: 2027.,
                    width,
                    surface: 1,
                    crossing,
                    conjectural: 0,
                    path: 1,
                    points: vec![at(from), at(to)],
                    rise: 0.,
                    freeway: None,
                }
            };
            let bridge = way(1, 1.5, 0.0010, 0.0011);
            let year = source.grid.spec.snapshot.date();
            let width = bridge.calle(year).map(|r| r.width);
            let mut survey = Survey::default();
            let mut network = Network::default();
            let key = SettlementTileKey { ix: 0, iz: 0 };
            for road in [way(0, 3., 0.0002, 0.0010), bridge] {
                road.project(&source, key, &mut survey, &mut network, false, None);
            }
            while network.pending() {
                network.step(&source, key, &mut survey);
            }
            // How far west of the bridge (its foot 78.0 m east) the footway starts to climb.
            let level = 2. + 0.3;
            let west = survey
                .chunks
                .values()
                .flat_map(|c| &c.freeways)
                .flat_map(|s| s.corners)
                .filter(|c| c.y > level)
                .map(|c| c.x)
                .fold(f32::MAX, f32::min);
            (78.0 - west, width)
        };
        let (steps_m, width) = raised(45.4372, 12.3320);
        assert!((2. ..6.).contains(&steps_m), "{steps_m} m of steps");
        // The survey's guess of 1.5 m is too narrow for a bridge of the city.
        assert_eq!(width, Some(PONTE_M));
        let (ramp_m, width) = raised(45.4900, 12.2420);
        assert!(ramp_m > 1.4 * steps_m, "{ramp_m} m of ramp");
        assert_eq!(width, None);
    }

    /// The Accademia's bridge, mapped in three pieces, stays level from quay to quay over the dug
    /// Grand Canal and its banks (it dipped to each bank, 2026-12-23).
    #[test]
    fn a_stepped_bridge_stays_level_over_a_dug_canal() {
        use timefly_core::region::ground_feature::{GroundFeature, GroundShape};
        let (lat, lon) = (45.4372, 12.3320);
        let mut source = crate::test_support::flat_source_at(lat, lon, 1.25);
        // A canal 40 m wide that runs north and south, 58 to 98 m east of the middle.
        let ends = [[78., -200.], [78., 200.]];
        std::sync::Arc::get_mut(&mut source.grid)
            .unwrap()
            .inner
            .ground_features_mut()
            .extend([
                GroundFeature {
                    centre: [78., 0.],
                    half_span_m: 200.,
                    elevation_m: -3.,
                    shape: GroundShape::Bed {
                        yaw_rad: std::f32::consts::FRAC_PI_2,
                        half_width_m: 16.,
                        shoulder_m: 5.,
                    },
                },
                GroundFeature::gorge_water(ends[0], ends[1], [0.; 2], 26.),
            ]);
        let mut survey = Survey::default();
        let mut network = Network::default();
        let key = SettlementTileKey { ix: 0, iz: 0 };
        for [from, to] in [[50., 62.], [62., 92.], [92., 106.]] {
            let at = |east: f64| {
                let east = east / (111_195. * lat.to_radians().cos());
                [((lon + east) * 1e7) as i32, ((lat - 0.0005) * 1e7) as i32]
            };
            let piece = Road {
                id: 10,
                start: 2026.,
                end: 2027.,
                width: 1.6,
                surface: 1,
                crossing: 1,
                conjectural: 0,
                path: 1,
                points: vec![at(from), at(to)],
                rise: 0.,
                freeway: None,
            };
            piece.project(&source, key, &mut survey, &mut network, false, None);
        }
        while network.pending() {
            network.step(&source, key, &mut survey);
        }
        let heights: Vec<f32> = survey
            .chunks
            .values()
            .flat_map(|c| &c.freeways)
            .flat_map(|s| s.corners)
            .map(|c| c.y)
            .collect();
        assert!(heights.len() > 40, "{} corners", heights.len());
        for y in heights {
            assert!((y - 5.05).abs() < 0.15, "{y}");
        }
    }

    /// A little bridge mapped shorter than its canal is wide carries its footway from quay to quay
    /// (it stopped over the water and dropped into the bed, 2026-12-23).
    #[test]
    fn a_footway_runs_on_over_a_canal_wider_than_its_bridge() {
        use timefly_core::region::ground_feature::{GroundFeature, GroundShape};
        let (lat, lon) = (45.4372, 12.3320);
        let mut source = crate::test_support::flat_source_at(lat, lon, 1.25);
        // A canal 12 m wide that runs north and south, 72 to 84 m east of the middle.
        std::sync::Arc::get_mut(&mut source.grid)
            .unwrap()
            .inner
            .ground_features_mut()
            .extend([
                GroundFeature {
                    centre: [78., 0.],
                    half_span_m: 200.,
                    elevation_m: -2.,
                    shape: GroundShape::Bed {
                        yaw_rad: std::f32::consts::FRAC_PI_2,
                        half_width_m: 6.6,
                        shoulder_m: 0.8,
                    },
                },
                GroundFeature::gorge_water([78., -200.], [78., 200.], [0.; 2], 6.5),
            ]);
        let mut survey = Survey::default();
        let mut network = Network::default();
        let key = SettlementTileKey { ix: 0, iz: 0 };
        for ([from, to], crossing) in [([40., 76.], 0), ([76., 80.], 1), ([80., 116.], 0)] {
            let at = |east: f64| {
                let east = east / (111_195. * lat.to_radians().cos());
                [((lon + east) * 1e7) as i32, ((lat - 0.0005) * 1e7) as i32]
            };
            let piece = Road {
                id: 10,
                start: 2026.,
                end: 2027.,
                width: 1.6,
                surface: 1,
                crossing,
                conjectural: 0,
                path: 1,
                points: vec![at(from), at(to)],
                rise: 0.,
                freeway: None,
            };
            piece.project(&source, key, &mut survey, &mut network, false, None);
        }
        while network.pending() {
            network.step(&source, key, &mut survey);
        }
        let chunks = survey.chunks.values();
        let mut spans: Vec<(f32, f32)> = chunks
            .flat_map(|c| {
                let raised = c.freeways.iter().map(|s| s.corners);
                raised.chain(c.roads.iter().map(|s| s.corners))
            })
            .map(|corners| {
                let lowest = corners.iter().map(|c| c.y).fold(f32::MAX, f32::min);
                assert!(lowest > 1.25, "{corners:?}");
                let easts = corners.map(|c| c.x);
                let [west, east] = [f32::min, f32::max].map(|f| easts.into_iter().reduce(f));
                (west.unwrap(), east.unwrap())
            })
            .collect();
        spans.sort_by(|a, b| a.0.total_cmp(&b.0));
        let walked = spans.iter().fold(45., |to: f32, (west, east)| {
            assert!(*west < to + 0.1, "a gap from {to} to {west}");
            to.max(*east)
        });
        assert!(walked > 110., "{walked}");
    }

    #[test]
    fn no_street_runs_through_a_pool() {
        let source = crate::test_support::flat_source_at(40.672795, -74.003_844_6, 52.);
        let mut landmarks = source.works.landmarks();
        let p = landmarks
            .find(|p| p.entry.id == "newyorkcity-red-hook-pool")
            .unwrap();
        let [x, z] = p.half.to_array();
        let through = |a: [f64; 2], b: [f64; 2]| {
            through_a_pool(&source, p.point(a[0], a[1]), p.point(b[0], b[1]))
        };
        assert!(through([-x - 20., 5.], [x + 20., 5.]));
        assert!(through([0., 0.], [0., z + 90.]));
        // Those round it stay, even if its edge is drawn a little over theirs.
        assert!(!through([-x - 20., z - 1.], [x + 20., z - 1.]));
        assert!(!through([x + 4., -z], [x + 4., z]));
    }

    #[test]
    fn transverse_walks_belong_to_the_deck_but_crossing_routes_do_not() {
        let source = crate::test_support::flat_source_at(-33.852411, 151.210597, 0.);
        let p = source
            .works
            .landmarks()
            .find(|p| p.entry.id == "sydney-harbour-bridge")
            .unwrap();
        for x in [-230., 21., 274.] {
            assert!(deck_walk(&source, p.point(x, 13.), p.point(x, -17.)));
            assert!(!deck_walk(&source, p.point(x, 13.), p.point(x, -30.)));
        }
        assert!(!deck_walk(&source, p.point(450., 13.), p.point(450., -17.)));
    }

    #[test]
    fn lombard_streets_crooked_block_draws_its_own_ways() {
        let source = crate::test_support::flat_source_at(37.80211, -122.418808, 0.);
        let p = source
            .works
            .landmarks()
            .find(|p| p.entry.id == "sanfrancisco-lombard-street")
            .unwrap();
        let left = |ends: [[f64; 2]; 2], drive| {
            let ends = ends.map(|[x, z]| p.point(x, z));
            beside_crooked_block(&source, ends, drive).map(|piece| {
                piece.map(|ends| {
                    ends.map(|q| {
                        let d = q - p.centre;
                        [d.dot(p.axis), d.dot(p.axis.perp())].map(|v| v.round())
                    })
                })
            })
        };
        // A bend and a flight of the stairs are the model's.
        assert_eq!(left([[-20., -5.], [-12., 5.]], false), [None; 2]);
        assert_eq!(left([[40., 9.], [-40., 9.]], false), [None; 2]);
        // The straight street of 1857 stops at the block and goes on beyond it, either way round.
        let [top, foot] = [[[-74., 0.], [-63., 0.]], [[63., 0.], [72., 0.]]];
        let back = |[a, b]: [[f64; 2]; 2]| [b, a];
        assert_eq!(left([top[0], foot[1]], false), [Some(top), Some(foot)]);
        assert_eq!(
            left([foot[1], top[0]], false),
            [Some(back(top)), Some(back(foot))]
        );
        // A drive that ends under a garage's front is the model's too; a street would not be.
        let drive = [[-23., 14.], [-19., -6.]];
        assert_eq!(left(drive, true), [None; 2]);
        assert_eq!(left(drive, false), [Some(drive), None]);
        // Hyde Street runs past the top of the block, and the street goes on uphill of it.
        let hyde = [[-75., -30.], [-75., 30.]];
        assert_eq!(left(hyde, false), [Some(hyde), None]);
        let uphill = [[-73., 0.], [-125., -2.]];
        assert_eq!(left(uphill, false), [Some(uphill), None]);
    }

    #[test]
    fn elevated_roads_yield_only_to_the_custom_crossing_corridor() {
        use crate::test_support::flat_source_at;
        for (id, lat, lon) in [
            ("paris-pont-des-arts", 48.85833, 2.3375),
            ("amsterdam-torensluis", 52.37462, 4.88944),
            ("pont-du-gard", 43.94725, 4.5353),
        ] {
            let source = flat_source_at(lat, lon, 0.);
            let p = source.works.landmarks().find(|p| p.entry.id == id).unwrap();
            assert!(landmark_span(&source, p.centre, p.axis), "{id}");
            assert!(!landmark_span(&source, p.centre, p.axis.perp()), "{id}");
        }
        let source = flat_source_at(37.7988154, -122.3771645, 0.);
        let p = source
            .works
            .landmarks()
            .find(|p| p.entry.id == "sanfrancisco-san-franciscooakland-bay-bridge")
            .unwrap();
        assert!(landmark_span(&source, p.point(1500., -2.), p.axis));
        assert!(!landmark_span(&source, p.point(1660., -2.), p.axis));
        let source = flat_source_at(-25.97306, 32.5576, 0.);
        let p = source
            .works
            .landmarks()
            .find(|p| p.entry.id == "crossing-maputo")
            .unwrap();
        let bend = p.point(1400., -315.);
        assert!(landmark_span(&source, bend, p.axis.perp()));
        assert!(!landmark_span(&source, bend, p.axis));
        let source = flat_source_at(32.692, -117.154, 0.);
        let p = source
            .works
            .landmarks()
            .find(|p| p.entry.id == "sandiego-san-diegocoronado-bridge")
            .unwrap();
        assert!(landmark_span(
            &source,
            p.point(-1037., -152.),
            p.axis.perp()
        ));
        assert!(!landmark_span(&source, p.point(-1037., -152.), p.axis));
        assert!(!landmark_span(&source, p.centre, p.axis));
        let source = flat_source_at(48.626, -1.511, 0.);
        let p = source
            .works
            .landmarks()
            .find(|p| p.entry.id == "mont-saint-michel-causeway")
            .unwrap();
        assert!(landmark_span(&source, p.point(-405., -305.), p.axis));
        assert!(!landmark_span(&source, p.point(-405., 0.), p.axis));
    }

    #[test]
    fn custom_world_bridges_suppress_parallel_decks_only() {
        let source = crate::test_support::flat_source_at(51.909, 4.487, 0.);
        let p = source
            .works
            .landmarks()
            .find(|p| p.entry.id == "crossing-erasmus")
            .unwrap();
        // The surveyed Rotterdam lanes curve up to 54 m off the model
        // axis. A surviving lane used to block the exit under the deck.
        for (x, z) in [(-230., 54.), (-99., 33.), (298., -16.)] {
            let lane = p.point(x, z);
            assert!(landmark_span(&source, lane, p.axis));
            assert!(!landmark_span(&source, lane, p.axis.perp()));
        }
        assert!(landmark_span(&source, p.centre, p.axis));
        assert!(!landmark_span(&source, p.centre, p.axis.perp()));
    }

    #[test]
    fn gateshead_clears_the_outer_bow_of_the_mapped_footway() {
        let source = crate::test_support::flat_source_at(54.9696651, -1.5997484, 0.);
        let p = source
            .works
            .landmarks()
            .find(|p| p.entry.id == "crossing-gateshead")
            .unwrap();
        // A surviving piece of the generic walk blocked the downstream exit.
        let exit = p.point(0., 38.);
        assert!(landmark_span(&source, exit, p.axis));
        assert!(!landmark_span(&source, exit, p.axis.perp()));
    }

    #[test]
    fn no_mapped_deck_climbs_the_library_of_congresss_stairs() {
        let source = crate::test_support::flat_source_at(38.88868, -77.00465, 20.);
        let mut landmarks = source.works.landmarks();
        let library = landmarks
            .find(|p| p.entry.id == "washingtondc-library-of-congress")
            .unwrap();
        let [door, foot, street] = [62., 80., 130.].map(|z| library.point(0., z));
        let out = library.axis.perp();
        assert!(replaced_deck(&source, door, foot, out));
        assert!(replaced_deck(&source, foot, street, out));
        assert!(!replaced_deck(
            &source,
            street,
            library.point(60., 130.),
            library.axis
        ));
    }

    #[test]
    fn aswan_low_dam_suppresses_crossing_bridge_segments() {
        let source = crate::test_support::flat_source_at(24.0361728, 32.8738705, 100.);
        let dam = source
            .works
            .landmarks()
            .find(|p| p.entry.id == "aswan-low-dam")
            .unwrap();
        let a = dam.point(-20., 0.);
        let b = dam.point(20., 0.);
        assert!(replaces_edge(dam, a, b, dam.axis));
        assert!(replaced_deck(&source, a, b, dam.axis));
        let approach = dam.point(0., 25.);
        assert!(replaces_edge(
            dam,
            approach,
            dam.point(0., 45.),
            dam.axis.perp()
        ));
        let far = dam.point(0., 80.);
        assert!(!replaces_edge(
            dam,
            far,
            dam.point(0., 120.),
            dam.axis.perp()
        ));
    }

    #[test]
    fn a_painted_rock_hides_the_ways_mapped_under_it() {
        let source = crate::test_support::flat_source_at(45.05361, 1.17, 100.);
        let mut landmarks = source.works.landmarks();
        let hill = landmarks.find(|p| p.entry.id == "lascaux").unwrap();
        let (inside, outside) = (hill.point(0., 30.), hill.point(0., 60.));
        assert!(under_rock_art(&source, inside, outside));
        assert!(!under_rock_art(&source, outside, hill.point(0., 90.)));
    }

    #[test]
    fn old_london_bridge_suppresses_offset_duplicate_deck() {
        let entry = timefly_core::landmarks::table::shipped()
            .entries
            .iter()
            .find(|e| e.id == "crossing-old-london")
            .unwrap();
        let stage = timefly_core::landmarks::standing_at(
            entry,
            timefly_core::deep_time::YearsBp::of_year(1526),
        )
        .unwrap();
        let bridge = timefly_core::landmarks::Placed {
            entry,
            stage,
            centre: DVec2::ZERO,
            axis: DVec2::X,
            half: DVec2::new(145.5, 14.0),
            precinct: None,
            ruins: None,
        };
        let a = bridge.point(-157.2, 17.9);
        let b = bridge.point(164.6, 11.0);
        assert!(replaces_edge(&bridge, a, b, (b - a).normalize()));
        // Perpendicular streets (e.g. Thames Street) and approaches well beyond the bank stay.
        let cross_a = bridge.point(175.0, -30.0);
        let cross_b = bridge.point(175.0, 30.0);
        assert!(!replaces_edge(&bridge, cross_a, cross_b, DVec2::Y));
        let far_a = bridge.point(200.0, 12.0);
        let far_b = bridge.point(260.0, 12.0);
        assert!(!replaces_edge(&bridge, far_a, far_b, DVec2::X));
    }

    #[test]
    fn modern_road_deltas_cross_rows_and_reset_each_frame() {
        let mut bytes = b"MR1\x02".to_vec();
        let header = |id: u64, width: f64, path| {
            [
                id.to_le_bytes().as_slice(),
                &width.to_le_bytes(),
                &[1, 0, 0, path, 2],
            ]
            .concat()
        };
        let a = header(42, 6., 0);
        let b = header(100_000_000_000, 1.6, 1);
        for (&x, y) in a.iter().zip(b) {
            bytes.extend([x, y]);
        }
        let points = [[100_i32, -500_i32], [1, 2], [-200, 7], [4, -1]];
        for axis in 0..2 {
            for k in 0..4 {
                bytes.extend(points.iter().map(|p| p[axis].to_le_bytes()[k]));
            }
        }
        let rows = decode(&bytes).unwrap();
        assert_eq!(rows[0].points, [[100, -500], [101, -498]]);
        assert_eq!(rows[1].points, [[-99, -491], [-95, -492]]);
        assert_eq!(rows[1].id, 100_000_000_000);
        assert_eq!(rows[1].width, 1.6);
        assert_eq!(rows[1].path, 1);
        assert_eq!(decode(&bytes).unwrap()[0].points, rows[0].points);
        for n in 0..bytes.len() {
            assert!(decode(&bytes[..n]).is_err());
        }
        bytes.extend([0; 8]);
        assert!(decode(&bytes).is_err());
    }

    #[test]
    fn survey_includes_songdo_and_all_new_skyline_district_centres() {
        let districts: serde_json::Value = serde_json::from_str(include_str!(
            "../../../data/buildings/modern/districts.json"
        ))
        .unwrap();
        for district in districts.as_array().unwrap() {
            let lat = district["center"][0].as_f64().unwrap();
            let lon = district["center"][1].as_f64().unwrap();
            assert!(surveyed(tile_position(lat, lon)), "{}", district["name"]);
        }
        assert!(surveyed(tile_position(37.392, 126.642)));
    }

    #[test]
    fn paths_and_bridges_leave_present_day_mapped_roofs_in_place() {
        let reserve = |path, crossing, year| {
            let mut survey = Survey::default();
            let road = Road {
                id: 1,
                start: 1900.,
                end: 2027.,
                width: 2.,
                surface: 1,
                crossing,
                conjectural: 0,
                path,
                points: vec![],
                rise: 0.,
                freeway: None,
            };
            road.reserve(&mut survey, DVec2::ZERO, DVec2::X * 10., DVec2::Y, year);
            assert!(survey.reservations().any(|ground| ground.near(5., 0., 0.1)));
            survey.ground.near(5., 0., 0.1)
        };
        assert!(!reserve(1, 0, YearCe(2026.)));
        assert!(!reserve(0, 1, YearCe(2026.)));
        assert!(reserve(0, 0, YearCe(2026.)));
        assert!(reserve(1, 0, YearCe(1991.)));
    }

    #[test]
    fn a_way_crossing_the_tile_edge_has_two_contiguous_halves() {
        let (a, b) = (DVec2::new(-2., 5.), DVec2::new(22., 5.));
        let l = clip(a, b, DVec2::ZERO, DVec2::splat(10.)).unwrap();
        let r = clip(a, b, DVec2::new(10., 0.), DVec2::new(20., 10.)).unwrap();
        assert!(l.1.distance(r.0) < 1e-8);
        assert!(
            clip(
                DVec2::splat(10.),
                DVec2::new(10., 0.),
                DVec2::ZERO,
                DVec2::splat(10.)
            )
            .is_none()
        );
    }

    mod properties {
        use super::*;
        use proptest::prelude::*;

        type Mr1Row = (u64, f64, u8, u8, u8, u8, Vec<[i32; 2]>);

        fn encode_mr1(rows: &[Mr1Row]) -> Vec<u8> {
            let n = rows.len();
            let mut bytes = Vec::with_capacity(4 + n * 21);
            bytes.extend_from_slice(b"MR1");
            bytes.push(n as u8);
            let mut headers = Vec::with_capacity(n * 21);
            for (id, width, surface, crossing, conjectural, path, pts) in rows {
                headers.extend_from_slice(&id.to_le_bytes());
                headers.extend_from_slice(&width.to_le_bytes());
                headers.extend_from_slice(&[
                    *surface,
                    *crossing,
                    *conjectural,
                    *path,
                    pts.len() as u8,
                ]);
            }
            for field in 0..21 {
                for row in 0..n {
                    bytes.push(headers[row * 21 + field]);
                }
            }
            let total_pts: usize = rows.iter().map(|r| r.6.len()).sum();
            let mut deltas = Vec::with_capacity(total_pts * 8);
            let (mut x, mut y) = (0i32, 0i32);
            for r in rows {
                for &[lon, lat] in &r.6 {
                    deltas.extend_from_slice(&(lon - x).to_le_bytes());
                    deltas.extend_from_slice(&(lat - y).to_le_bytes());
                    x = lon;
                    y = lat;
                }
            }
            for b in 0..8 {
                for i in 0..total_pts {
                    bytes.push(deltas[i * 8 + b]);
                }
            }
            bytes
        }

        fn row_strategy() -> impl Strategy<Value = Mr1Row> {
            (
                any::<u64>(),
                0.5f64..=100.0,
                0u8..8,
                0u8..3,
                0u8..2,
                0u8..2,
                prop::collection::vec(
                    (-500_000i32..500_000, -500_000i32..500_000).prop_map(|(x, y)| [x, y]),
                    2..=12,
                ),
            )
        }

        proptest! {
            #[test]
            fn modern_road_decode_round_trips_mr1_and_never_panics(
                rows in prop::collection::vec(row_strategy(), 1..=24),
                trunc_frac in 0.0f64..1.0,
            ) {
                let bytes = encode_mr1(&rows);
                let decoded = decode(&bytes).expect("valid MR1 frame");
                prop_assert_eq!(decoded.len(), rows.len());
                for (got, (id, width, surface, crossing, conjectural, path, pts)) in
                    decoded.iter().zip(&rows)
                {
                    prop_assert_eq!(got.id, *id);
                    prop_assert_eq!(got.width.to_bits(), width.to_bits());
                    prop_assert_eq!(got.surface, *surface);
                    prop_assert_eq!(got.crossing, *crossing);
                    prop_assert_eq!(got.conjectural, *conjectural);
                    prop_assert_eq!(got.path, *path);
                    prop_assert_eq!(&got.points, pts);
                }
                let cut = (trunc_frac * bytes.len() as f64) as usize;
                prop_assert!(decode(&bytes[..cut]).is_err());
            }

            #[test]
            fn modern_road_decode_never_panics_on_malformed_frames(
                prefix in prop::sample::select(vec![&b"MR1"[..], &b"MR2"[..], &b""[..]]),
                body in prop::collection::vec(any::<u8>(), 0..256),
            ) {
                let mut bytes = prefix.to_vec();
                bytes.extend(body);
                let result = decode(&bytes);
                if !prefix.is_empty() && bytes.len() < 4 {
                    prop_assert!(result.is_err());
                }
            }
        }
    }
}
