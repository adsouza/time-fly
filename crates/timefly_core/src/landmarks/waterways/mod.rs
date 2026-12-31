//! Dated surface waterways from OpenHistoricalMap. Only intersecting frames are inflated.
//! All consumers use the same region projection and half-open calendar intervals.
use crate::deep_time::YearCe;
use crate::geo::{geo_to_latlon, geo_to_render, latlon_to_geo, render_to_geo};
use crate::landmarks::{canals, marks::Mark};
use crate::region::{REGION_SIZE_M, grid::RegionSpec};
use bevy_math::DVec2;
use serde::Deserialize;
use std::io::Read;
use std::sync::OnceLock;

#[derive(Deserialize)]
struct Frame(f64, f64, f64, f64, YearCe, YearCe, usize, usize);

#[derive(Deserialize, PartialEq, Clone, Copy)]
#[serde(rename_all = "lowercase")]
enum Kind {
    River,
    Stream,
    Canal,
    Dam,
    Weir,
    Reservoir,
    Riverbank,
    Displaced,
}

#[derive(Deserialize, PartialEq)]
enum Form {
    Point,
    LineString,
    Polygon,
}

#[derive(Deserialize)]
struct Row(
    String,
    Kind,
    YearCe,
    YearCe,
    f64,
    Form,
    Vec<Vec<[i32; 2]>>,
    Option<f32>,
    bool,
);

#[derive(Default)]
pub struct Waterways {
    pub canals: Vec<canals::Piece>,
    pub rivers: Vec<canals::Piece>,
    barriers: Vec<canals::Piece>,
    denied: Vec<canals::Piece>,
    closed_areas: Vec<ClosedArea>,
    pub displaced: Vec<canals::Piece>,
    pub pools: Vec<Pool>,
}
struct ClosedArea {
    lo: DVec2,
    hi: DVec2,
    rings: Vec<Vec<DVec2>>,
}

pub struct Pool {
    pub rings: Vec<Vec<DVec2>>,
    pub level: Option<f32>,
    pub reservoir: bool,
}

/// Mapped canals that are water mains inside a bridge, and no water on the ground: New York's High
/// Bridge carried the Croton Aqueduct's pipes over the Harlem River. The baker leaves them out too
/// (`_reason` in `tools/bakers/bake_ohm_waterways.py`), so this list can go with the next bake.
const BRIDGE_MAINS: [&str; 1] = ["w198423847"];

/// Bangkok's cuts of the Chao Phraya, which the harbour box draws at their full width from the
/// surveyed banks (`hydrology/harbours.json`), dated by `hydrology/made_land.json`; and the city's
/// canals with their banks, which the terrain paints at their own width
/// (`landmarks/canal_sources/thonburi.json`). Drawn here as well, the river had a ribbon 35 m wide
/// down the middle of its 250 m, and every texel of running water keeps the shore round it coarse.
const DRAWN_FROM_SURVEYS: [&str; 26] = [
    "w124920951",
    "w152017875",
    "w205746282",
    "w205746284",
    "w205746286",
    "w27846938",
    "w198840745",
    "w198840746",
    "w198840747",
    "w198840758",
    "w198840759",
    "w198840760",
    "w198840766",
    "w198840795",
    "w201433148",
    "w201433149",
    "w205746289",
    "w23757723",
    "w124744178",
    "w169343052",
    "w169343780",
    "w169344471",
    "w176792564",
    "w176792565",
    "w176792566",
    "w198840796",
];

/// The two halves of the old Receiving Reservoir in Central Park, which the park's own model digs to
/// its mapped shore. Here they fell on two or three texels, which flooded the lawns, the 79th Street
/// road and Vista Rock's foot round them.
const DUG_BY_THE_PARK: [&str; 2] = ["w198423038", "w198423039"];

const LIMIT: f64 = REGION_SIZE_M / 2.0 + 2000.;
impl Frame {
    fn meets(&self, lat: f64, lon: f64, year: YearCe) -> bool {
        let Frame(west, south, east, north, from, until, _, _) = *self;
        if !(from..until).contains(&year) {
            return false;
        }
        // Spherical cap containing the padded square, including a pole or the date line.
        let radius =
            (LIMIT * std::f64::consts::SQRT_2 / crate::region::frame::EARTH_RADIUS_M).to_degrees();
        if south > lat + radius || north < lat - radius {
            return false;
        }
        if lat.abs() + radius >= 90. {
            return true;
        }
        let dl = (radius.to_radians().sin() / lat.to_radians().cos())
            .asin()
            .to_degrees();
        [-360., 0., 360.]
            .iter()
            .any(|d| west <= lon + d + dl && east >= lon + d - dl)
    }
}

fn archive() -> (&'static [Frame], &'static [u8]) {
    static ARCHIVE: OnceLock<(Vec<Frame>, &'static [u8])> = OnceLock::new();
    let (index, payload) = ARCHIVE.get_or_init(|| {
        let bytes = crate::packed::packed_bytes!("hydrology/ohm/waterways.bin");
        let n = u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize;
        let (header, payload) = bytes[4..].split_at(n);
        (
            serde_json::from_slice(header).expect("OHM frame index"),
            payload,
        )
    });
    (index, payload)
}

fn clip(a: DVec2, b: DVec2) -> Option<(DVec2, DVec2)> {
    let mut enter = 0.0_f64;
    let mut exit = 1.0_f64;
    for (origin, delta) in [(a.x, b.x - a.x), (a.y, b.y - a.y)] {
        if delta == 0. {
            if origin.abs() > LIMIT {
                return None;
            }
        } else {
            let low = (-LIMIT - origin) / delta;
            let high = (LIMIT - origin) / delta;
            enter = enter.max(low.min(high));
            exit = exit.min(low.max(high));
        }
    }
    (enter < exit).then(|| (a.lerp(b, enter), a.lerp(b, exit)))
}

impl Waterways {
    fn insert(&mut self, row: Row, spec: &RegionSpec) {
        let Row(id, kind, start, end, width, form, coords, level, boat_denied) = row;
        let left_out = (BRIDGE_MAINS.iter())
            .chain(&DRAWN_FROM_SURVEYS)
            .chain(&DUG_BY_THE_PARK);
        if !(start..end).contains(&spec.snapshot.date()) || left_out.into_iter().any(|o| *o == id) {
            return;
        }
        let basis = spec.frame().basis();
        let paths: Vec<Vec<DVec2>> = coords
            .into_iter()
            .map(|path| {
                path.into_iter()
                    .filter_map(|[x, y]| {
                        let d =
                            geo_to_render(latlon_to_geo(f64::from(y) * 1e-5, f64::from(x) * 1e-5));
                        basis.dir_to_local(d).map(|(x, z)| DVec2::new(x, z))
                    })
                    .collect()
            })
            .collect();
        let barrier = matches!(kind, Kind::Dam | Kind::Weir);
        if form == Form::Polygon && !barrier {
            let (lo, hi) = paths.iter().flatten().fold(
                (DVec2::splat(f64::INFINITY), DVec2::splat(f64::NEG_INFINITY)),
                |(lo, hi), &p| (lo.min(p), hi.max(p)),
            );
            if lo.max_element() <= LIMIT && hi.min_element() >= -LIMIT {
                if boat_denied {
                    self.closed_areas.push(ClosedArea {
                        lo,
                        hi,
                        rings: paths.clone(),
                    });
                }
                self.pools.push(Pool {
                    rings: paths,
                    level,
                    reservoir: kind == Kind::Reservoir,
                });
            }
            return;
        }
        let target = match kind {
            Kind::River | Kind::Stream => &mut self.rivers,
            Kind::Canal => &mut self.canals,
            Kind::Dam | Kind::Weir => &mut self.barriers,
            Kind::Displaced => &mut self.displaced,
            _ => return,
        };
        let look = canals::Look {
            state: if barrier {
                canals::State::Dry
            } else {
                canals::State::Water
            },
            width_m: width,
            depth_m: 1.,
            level_m: None,
            embanked: false,
            painted: false,
            fields_m: 0.0,
            caption: String::new(),
        };
        let first = target.len();
        for mut path in paths {
            if let [point] = path.as_slice() {
                let p = *point;
                // A small ground symbol locates a point survey, without inferring a dam alignment.
                path = vec![p - DVec2::X, p + DVec2::X];
            }
            let mut points = Vec::new();
            let flush = |points: &mut Vec<DVec2>, target: &mut Vec<canals::Piece>| {
                if points.len() > 1 {
                    target.push(canals::Piece {
                        reach: id.clone(),
                        look: look.clone(),
                        points: std::mem::take(points),
                        half_widths: Vec::new(),
                    });
                }
            };
            for pair in path.windows(2) {
                if let Some((a, b)) = clip(pair[0], pair[1]) {
                    if points
                        .last()
                        .is_some_and(|p: &DVec2| p.distance_squared(a) > 1e-8)
                    {
                        flush(&mut points, target);
                    }
                    if points.is_empty() {
                        points.push(a);
                    }
                    points.push(b);
                    // Bound the footprint of each polyline in the works spatial index.
                    if points.len() >= 16 || a.distance(b) > 5000. {
                        flush(&mut points, target);
                    }
                } else {
                    flush(&mut points, target);
                }
            }
            flush(&mut points, target);
        }
        if boat_denied && !matches!(kind, Kind::Dam | Kind::Weir | Kind::Displaced) {
            self.denied.extend_from_slice(&target[first..]);
        }
    }

    /// Dated physical barriers and channels explicitly closed to boats.
    pub fn boat_barriers(&self) -> impl Iterator<Item = &canals::Piece> {
        self.barriers.iter().chain(&self.denied)
    }

    /// Does the vessel leg cross or lie within a mapped area explicitly closed to boats?
    pub fn boat_area_blocks(&self, a: DVec2, b: DVec2) -> bool {
        self.closed_areas.iter().any(|area| {
            if a.min(b).cmpgt(area.hi).any() || a.max(b).cmplt(area.lo).any() {
                return false;
            }
            let mut inside = false;
            for edge in area.rings.iter().flat_map(|r| r.windows(2)) {
                let (c, d) = (edge[0], edge[1]);
                if (c.y > a.y) != (d.y > a.y) && a.x < c.x + (a.y - c.y) * (d.x - c.x) / (d.y - c.y)
                {
                    inside = !inside;
                }
                let along = b - a;
                let side = d - c;
                let cross = along.perp_dot(side);
                if cross.abs() > 1e-10 {
                    let t = (c - a).perp_dot(side) / cross;
                    let u = (c - a).perp_dot(along) / cross;
                    if (0.0..=1.).contains(&t) && (0.0..=1.).contains(&u) {
                        return true;
                    }
                }
            }
            inside
        })
    }

    /// Physical channels and dam footprints for vegetation, settlements and crossings.
    pub fn works(&self) -> impl Iterator<Item = &canals::Piece> {
        self.canals.iter().chain(&self.rivers).chain(&self.barriers)
    }
    /// The narrow dam crest is a ground mark. Its geometry never supplies a lake outline.
    pub fn marks(&self) -> impl Iterator<Item = Mark> + '_ {
        self.barriers.iter().flat_map(|piece| {
            piece.points.windows(2).map(move |p| Mark::Stroke {
                a: p[0],
                b: p[1],
                half: [piece.look.width_m / 2.; 2],
            })
        })
    }
}

/// Collect dated surface evidence in the local frame. Inflate only intersecting frames.
pub fn for_region(spec: &RegionSpec) -> Waterways {
    let mut water = Waterways::default();
    let (lat, lon) = geo_to_latlon(render_to_geo(spec.center));
    let (index, bytes) = archive();
    let year = spec.snapshot.date();
    let mut json = Vec::new();
    for frame in index.iter().filter(|f| f.meets(lat, lon, year)) {
        let Frame(_, _, _, _, _, _, at, length) = *frame;
        json.clear();
        ruzstd::decoding::StreamingDecoder::new(&bytes[at..at + length])
            .expect("OHM waterways frame")
            .read_to_end(&mut json)
            .expect("OHM waterways payload");
        for row in serde_json::from_slice::<Vec<Row>>(&json).expect("baked OHM waterways") {
            water.insert(row, spec);
        }
    }
    water
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deep_time::YearsBp;

    fn at(lat: f64, lon: f64, year: f64) -> RegionSpec {
        RegionSpec::new(
            geo_to_render(latlon_to_geo(lat, lon)),
            YearsBp(2026. - year),
            7,
        )
    }

    #[test]
    fn date_line_and_polar_regions_find_frames_on_the_other_meridian() {
        let opposite = Frame(-179.9, 0., -179.8, 1., YearCe(1880.), YearCe(1900.), 0, 0);
        assert!(opposite.meets(0., 179.9, YearCe(1880.)));
        assert!(!opposite.meets(0., 179.9, YearCe(1900.)));
        assert!(!opposite.meets(0., 120., YearCe(1890.)));
        assert!(
            Frame(89., 89., 91., 89.5, YearCe(0.), YearCe(2000.), 0, 0).meets(
                89.7,
                -90.,
                YearCe(1900.)
            )
        );
    }

    #[test]
    fn the_water_mains_in_the_high_bridge_are_no_canal() {
        let spec = at(40.8424, -73.9334, 2026.);
        let near = |p: &canals::Piece| p.points.iter().any(|p| p.length() < 1000.);
        assert!(!for_region(&spec).canals.iter().any(near));
    }

    #[test]
    fn central_parks_old_reservoir_is_left_to_the_parks_own_model() {
        let spec = at(40.7808, -73.9675, 1900.);
        let water = for_region(&spec);
        let over = |p: &Pool| p.reservoir && p.rings.iter().flatten().any(|p| p.length() < 300.);
        assert!(!water.pools.iter().any(over));
        assert!(!crate::landmarks::pools::for_region(&spec).is_empty());
    }

    #[test]
    fn channel_crosses_two_region_edges_even_when_both_endpoints_are_outside() {
        let line = |spec: &RegionSpec| {
            let mut w = Waterways::default();
            w.insert(
                Row(
                    "w123".into(),
                    Kind::Canal,
                    YearCe(1880.),
                    YearCe(1890.),
                    30.,
                    Form::LineString,
                    vec![vec![[-250000, 0], [250000, 0]]],
                    None,
                    false,
                ),
                spec,
            );
            w
        };
        for lon in [-0.3, 0.3] {
            let s = at(0., lon, 1880.);
            let w = line(&s);
            let p = &w.canals[0].points;
            assert!((p[0].x + LIMIT).abs() < 1e-6 && (p[1].x - LIMIT).abs() < 1e-6);
            let origin = s
                .frame()
                .dir_to_local(geo_to_render(latlon_to_geo(0., 0.)))
                .unwrap();
            assert!(origin.0 > p[0].x && origin.0 < p[1].x && origin.1.abs() < 1e-6);
            assert_eq!(line(&at(0., lon, 1890.)).works().count(), 0);
        }
    }

    #[test]
    fn adjacent_fields_draw_the_same_channel_across_their_shared_edge() {
        let shared = geo_to_render(latlon_to_geo(0., 0.));
        let step = 100.;
        for x in [-900., 900.] {
            let mut spec = at(0., 0., 1881.);
            spec.center = spec.frame().local_to_dir(x, 0.);
            let mut water = Waterways::default();
            water.insert(
                Row(
                    "w42".into(),
                    Kind::Canal,
                    YearCe(1880.),
                    YearCe(1900.),
                    40.,
                    Form::LineString,
                    vec![vec![[-2000, 0], [2000, 0]]],
                    None,
                    false,
                ),
                &spec,
            );
            let mut f =
                crate::region::grid::Field::dry(21, 20. * step, vec![30.; 441], vec![[0; 4]; 441]);
            canals::grade_pieces(&mut f, &water.canals);
            let (px, pz) = spec.frame().dir_to_local(shared).unwrap();
            let idx =
                (((pz / step).round() as i32 + 10) * 21 + (px / step).round() as i32 + 10) as usize;
            let [ribbon, _, _, offset] = crate::region::grid::decode_river(f.river()[idx]);
            assert!((ribbon - 20.).abs() < 0.01 && offset.abs() < 0.01);
            assert!(f.water_level_m()[idx] > f.elevation_m()[idx]);
        }
    }

    #[test]
    fn point_dam_reserves_ground_without_a_water_claim() {
        let mut w = Waterways::default();
        w.insert(
            Row(
                "n1".into(),
                Kind::Dam,
                YearCe(1770.),
                YearCe(1810.),
                10.,
                Form::Point,
                vec![vec![[0, 0]]],
                None,
                false,
            ),
            &at(0., 0., 1800.),
        );
        assert!(w.rivers.is_empty() && w.canals.is_empty() && w.pools.is_empty());
        assert_eq!(w.works().count(), 1);
        assert!(matches!(w.marks().next(), Some(Mark::Stroke { .. })));
    }

    #[test]
    fn boat_exclusion_uses_the_whole_leg_and_only_the_mapped_interval() {
        let row = || {
            Row(
                "w1".into(),
                Kind::Reservoir,
                YearCe(1850.),
                YearCe(1900.),
                0.,
                Form::Polygon,
                vec![vec![[-20, -20], [20, -20], [20, 20], [-20, 20], [-20, -20]]],
                None,
                true,
            )
        };
        let mut w = Waterways::default();
        w.insert(row(), &at(0., 0., 1880.));
        assert!(w.boat_area_blocks(DVec2::new(-100., 0.), DVec2::new(100., 0.)));
        assert!(w.boat_area_blocks(DVec2::ZERO, DVec2::X));
        assert!(!w.boat_area_blocks(DVec2::new(0., 60.), DVec2::new(100., 60.)));
        let mut later = Waterways::default();
        later.insert(row(), &at(0., 0., 1900.));
        assert!(!later.boat_area_blocks(DVec2::ZERO, DVec2::X));
    }
    #[test]
    fn shipped_calendar_selects_the_hagneck_opening_and_replaces_the_trave_bend() {
        let has = |lat, lon, year, id| {
            for_region(&at(lat, lon, year))
                .works()
                .any(|p| p.reach == id)
        };
        assert!(!has(47.046, 7.217, 1878.60, "w26659117"));
        assert!(has(47.046, 7.217, 1878.63, "w26659117"));
        for (year, active, absent) in [
            (1881., "w202002349", "w202002348"),
            (1882., "w202002348", "w202002349"),
        ] {
            let w = for_region(&at(53.905, 10.705, year));
            assert!(w.rivers.iter().any(|p| p.reach == active));
            assert!(!w.rivers.iter().any(|p| p.reach == absent));
            assert!(w.displaced.iter().any(|p| p.reach == absent));
        }
    }
}
