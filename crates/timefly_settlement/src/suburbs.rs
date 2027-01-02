//! Present-day procedural infill. A measured street supplies both the lot and
//! its front door direction. Only beyond the survey do we infer a street plan.
use std::{f64::consts::FRAC_PI_2, sync::LazyLock};
use timefly_core::deep_time::YearCe;

use bevy_math::DVec2;
use timefly_core::geo::{geo_to_latlon, render_to_geo};
use timefly_core::region::frame::FrameBasis;
use timefly_core::region::noise::hash3;
use timefly_core::settlement::architecture::{Design, brownstone_share, rowhouse_at};
use timefly_core::settlement::city::fabric::{District, Surface};
use timefly_core::settlement::city::playgrounds::{self, Era, Playground};
use timefly_core::settlement::city::replanned::todays_streets;
use timefly_core::settlement::city::survey::SurveyGround;
use timefly_core::settlement::city::{civic, water_tower, worship};
use timefly_core::settlement::layout::{
    FORM_HOUSE, MATERIAL_BAKED_BRICK, MATERIAL_MUD_BRICK, MATERIAL_REED,
};
use timefly_core::settlement::sites::seed_unit_at;
use timefly_core::settlement::{
    Building, HardStanding, Layout, OrientedRect, Path, Site, SiteCarry, SiteOrigin,
};

use crate::{
    roads::{surveyed, tile_position},
    survey::Survey,
};

/// Where in a suburb its playground's park may go: this many tries, the seed's streams.
const PARK_TRIES: u64 = 24;
const PARK_STREAM: u32 = 40;
/// Where in a suburb its civic lots may go ([`civic`]): this many tries each, the seed's
/// streams, and how far out from the middle (a share of the district's side) the schools and
/// churches may lie, the shops and filling stations (nearer its edges, on its main streets).
const LOT_TRIES: u64 = 24;
const LOT_STREAM: u32 = 44;
const LOT_SPREAD: [f64; 2] = [0.55, 0.8];
/// A lane is left out where it would come within this much (m) of a civic lot.
const LOT_LANE_CLEAR_M: f64 = 2.0;
/// A civic lot on a mapped street stands this far (m) back from the street's edge; on one of
/// the suburb's own lanes, a little farther, clear of [`LOT_LANE_CLEAR_M`].
const LOT_SETBACK_M: f64 = 2.0;
const LOT_LANE_SETBACK_M: f64 = LOT_LANE_CLEAR_M + 1.0;
/// A lane's half width (m), as `prepare_lanes` reserves it.
const LANE_HALF_M: f64 = 4.0;
/// A house's driveway ([`HardStanding`]): one car's width or two (m), the share with two, and
/// the shortest laid (m); a patio's least half width and depth (m) and the share of houses with
/// one. A turning head's houses stand this far (m) out from its middle, their driveways
/// running on this far (m) past its edge.
const DRIVEWAY_M: [f64; 2] = [3.0, 5.4];
const DOUBLE_DRIVEWAY_SHARE: f64 = 0.35;
const DRIVEWAY_MIN_M: f64 = 2.0;
const PATIO_M: [f64; 2] = [1.8, 1.5];
const PATIO_SHARE: f64 = 0.6;
const HEAD_HOUSE_M: f64 = 22.0;
const HEAD_RUN_ON_M: f64 = 3.0;

pub fn district(site: &Site) -> Option<District> {
    match site.origin {
        SiteOrigin::Fabric(d) if d.lanes == Surface::Garden => Some(d),
        _ => None,
    }
}

// z14 x, y, bearing modulo 90°, aligned street length %, weaker axis %.
// See tools/bakers/bake_suburban_streets.py. Never use downtown streets to
// extrapolate a grid past a differently aligned fringe.
static FRINGE: LazyLock<Vec<[u16; 5]>> = LazyLock::new(|| {
    serde_json::from_str(timefly_core::settlement::city::survey::modern_street_fringe())
        .expect("suburban street grids")
});

#[derive(Clone, Copy)]
struct Plan {
    grid: bool,
    yaw: f64,
    seed: u32,
    offset: DVec2,
}

impl Plan {
    fn nearest(tile: DVec2, metres: f64, seed: u32) -> Self {
        let mut best = 15_000_f64.powi(2);
        let mut plan = Self {
            grid: false,
            yaw: seed_unit_at(seed, 29, 0) * FRAC_PI_2,
            seed,
            offset: DVec2::ZERO,
        };
        for &[x, y, degrees, share, weak] in FRINGE.iter() {
            let mut delta = tile - DVec2::new(f64::from(x), f64::from(y)) - 0.5;
            delta.x -= 16384. * (delta.x / 16384.).round();
            let d = (delta * metres).length_squared();
            if d < best {
                best = d;
                let yaw = -f64::from(degrees).to_radians();
                plan = Self {
                    grid: share >= 60 && weak >= 15,
                    yaw,
                    seed: u32::from(x) << 16 | u32::from(y),
                    offset: DVec2::from_angle(yaw).rotate(delta * metres),
                }
            }
        }
        plan
    }

    /// Work in a common street frame across adjacent districts. Each run
    /// supplies lots on both sides. Spokes at a turning head face its centre.
    fn lanes(self, side: f64, mut run: impl FnMut(DVec2, DVec2, bool)) {
        let dir = DVec2::from_angle(-self.yaw);
        let point = |x, y| dir.rotate(DVec2::new(x, y) - self.offset);
        let rows = |centre: f64, pitch: f64| {
            let n = (side * 0.71 / pitch).ceil() as i32 + 1;
            let mid = (centre / pitch).round() as i32;
            mid - n..=mid + n
        };
        if self.grid {
            for j in rows(self.offset.y, 84.) {
                for i in rows(self.offset.x, 168.) {
                    let (x, y) = (168. * f64::from(i), 84. * f64::from(j));
                    run(point(x, y), point(x + 168., y), false);
                    run(point(x, y), point(x, y + 84.), false);
                }
            }
        } else {
            // Meandering collectors, with short staggered branches. Keep some
            // through streets connecting adjacent collectors.
            for j in rows(self.offset.y, 292.) {
                let y = 292. * f64::from(j);
                let bend = |x: f64| y + 27. * (x / 156. + f64::from(j)).sin();
                for i in rows(self.offset.x, 96.) {
                    let x = 96. * f64::from(i);
                    let start = point(x, bend(x));
                    let end = point(x + 96., bend(x + 96.));
                    run(start, end, false);
                    if i.rem_euclid(5) == 0 {
                        run(
                            start,
                            point(x, y + 292. + 27. * (x / 156. + f64::from(j + 1)).sin()),
                            false,
                        );
                        continue;
                    }
                    for sign in [-1., 1.] {
                        let seed = hash3([i, j, sign as i32], self.seed);
                        let stagger = if sign > 0. { 0.16 } else { 0.48 };
                        let base = start.lerp(end, stagger + 0.22 * seed_unit_at(seed, 2, 0));
                        let length = 74. + seed_unit_at(seed, 0, 0) * 28.;
                        let tip = base
                            + dir.rotate(DVec2::new(
                                30. * (seed_unit_at(seed, 1, 0) - 0.5),
                                sign * length,
                            ));
                        run(base, tip, true);
                    }
                }
            }
        }
    }
}

#[derive(Clone)]
struct Lots {
    district: District,
    seed: u32,
    brownstones: f64,
    rowhouse: Design,
    modern_coverage: Vec<[DVec2; 2]>,
    region_origin: DVec2,
    region_rot: DVec2,
    occupied: SurveyGround,
    layout: Layout,
}

impl Lots {
    fn modern_covered(&self, p: DVec2) -> bool {
        let q = self.region_origin + self.region_rot.rotate(p);
        self.modern_coverage
            .iter()
            .any(|&[lo, hi]| q.cmpge(lo).all() && q.cmple(hi).all())
    }

    fn inside(&self, p: DVec2) -> bool {
        let d = self.district;
        let q = DVec2::from_angle(f64::from(d.turn)).rotate(p);
        d.built_at(q.x, q.y) && q.abs().max_element() < d.side_m() * 0.5 - 10.
    }

    /// A detached house at `p`, its porch towards `front` (unit), `reach` metres from its
    /// centre to the street's edge; with its driveway out to the street and, behind most, a
    /// patio ([`HardStanding`]).
    fn house(&mut self, p: DVec2, front: DVec2, k: u64, reach: f64) {
        if !self.inside(p) {
            return;
        }
        let seed = self.seed;
        let unit = move |stream| seed_unit_at(seed, stream, k);
        let footprint = OrientedRect {
            centre: p.to_array(),
            half: [4.6 + unit(1) * 2.6, 4.3 + unit(2) * 2.4],
            // Local +z is the porch. It must face the street on either side.
            yaw: front.x.atan2(front.y),
        };
        if self.occupied.overlaps(&footprint) {
            return;
        }
        let guard = OrientedRect {
            half: footprint.half.map(|h| h + 3.),
            ..footprint
        };
        let [a, b, c, d] = guard.corners().map(DVec2::from);
        self.occupied.insert([a, b, c]);
        self.occupied.insert([a, c, d]);
        let material = match unit(3) {
            f if f < 0.31 => MATERIAL_MUD_BRICK,
            f if f < 0.79 => MATERIAL_REED,
            _ => MATERIAL_BAKED_BRICK,
        };
        self.layout.buildings.push(Building {
            footprint,
            form: FORM_HOUSE,
            material,
            height_m: (4.4 + unit(4) * 1.2 + if unit(5) < 0.48 { 2.8 } else { 0. }) as f32,
        });
        self.hard_standing(&footprint, front, reach);
    }

    /// The house's driveway, from its front to the street's edge along one side of it (a
    /// garage's width, or two), and its patio behind.
    fn hard_standing(&mut self, house: &OrientedRect, front: DVec2, reach: f64) {
        let p = DVec2::from(house.centre);
        // Keyed by where the house stands: a house's own `k` repeats from lane to lane.
        let seed = hash3([p.x.round() as i32, p.y.round() as i32, 0x9ad], self.seed);
        let unit = |stream| seed_unit_at(seed, stream, 0);
        // The house's own +x (`OrientedRect::corners`).
        let right = DVec2::new(front.y, -front.x);
        let [hx, hz] = house.half;
        let side = if unit(21) < 0.5 { -1. } else { 1. };
        let mut pad = |centre: DVec2, half: [f64; 2]| {
            self.layout.hard_standing.push(HardStanding {
                house: house.centre,
                rect: OrientedRect {
                    centre: centre.to_array(),
                    half,
                    yaw: house.yaw,
                },
            });
        };
        let length = reach - hz;
        if length >= DRIVEWAY_MIN_M {
            let width = if unit(20) < DOUBLE_DRIVEWAY_SHARE {
                DRIVEWAY_M[1]
            } else {
                DRIVEWAY_M[0]
            }
            .min(2. * hx);
            let centre = p + front * (hz + 0.5 * length) + right * side * (hx - 0.5 * width);
            pad(centre, [0.5 * width, 0.5 * length]);
        }
        if unit(22) < PATIO_SHARE {
            let half = [
                (PATIO_M[0] + 1.2 * unit(23)).min(hx),
                PATIO_M[1] + 0.8 * unit(24),
            ];
            let across = (2. * unit(25) - 1.) * (hx - half[0]);
            pad(p - front * (hz + half[1]) + right * across, half);
        }
    }

    /// A common building line, depth and roofline along each side of a
    /// street. Keep the stair and landing inside the plot. Reserve individual
    /// houses so a crossing or measured roof can interrupt a row.
    fn row_house(&mut self, p: DVec2, front: DVec2, pitch: f64, height_m: f32) {
        let footprint = OrientedRect {
            centre: p.to_array(),
            half: [0.5 * pitch - 0.01, 8.],
            yaw: front.x.atan2(front.y),
        };
        if !self.inside(p) || self.occupied.overlaps(&footprint) {
            return;
        }
        let [a, b, c, d] = footprint.corners().map(DVec2::from);
        self.occupied.insert([a, b, c]);
        self.occupied.insert([a, c, d]);
        self.layout.buildings.push(Building {
            footprint,
            form: self.rowhouse.form(),
            material: MATERIAL_BAKED_BRICK,
            height_m,
        });
    }

    fn frontage(
        &mut self,
        a: DVec2,
        b: DVec2,
        half: f64,
        head: bool,
        mapped: bool,
        covered: &impl Fn(DVec2) -> bool,
    ) {
        let Some(axis) = (b - a).try_normalize() else {
            return;
        };
        let length = a.distance(b);
        let seed = hash3(
            [
                a.x.round() as i32,
                a.y.round() as i32,
                length.round() as i32,
            ],
            self.seed,
        );
        let row = !head
            && length >= 12.
            && self.brownstones > 0.
            && seed_unit_at(seed, 12, 0) < self.brownstones;
        let pitch = if row {
            6.3
        } else {
            28. - 7. * f64::from(self.district.core) / 255.
        };
        let count = (length / pitch).round().max(1.) as usize;
        for i in 0..count {
            let mid = a.lerp(b, (i as f64 + 0.5) / count as f64);
            let step = (b - a) * 0.5 / count as f64;
            if !mapped
                && (!self.inside(mid) || covered(mid) || covered(mid - step) || covered(mid + step))
            {
                continue;
            }
            for (j, side) in [axis.perp(), -axis.perp()].into_iter().enumerate() {
                if row {
                    let p = mid + side * (half + 10.5);
                    if mapped || !covered(p) {
                        let height = 11.5 + 1.6 * seed_unit_at(seed, 13, j as u64) as f32;
                        self.row_house(p, -side, length / count as f64, height);
                    }
                    continue;
                }
                let k = (u64::from(seed) << 32) | (i * 2 + j) as u64;
                let setback = 9. + 4. * seed_unit_at(self.seed, 9, k);
                let p = mid
                    + side * (half + setback)
                    + step * (0.38 * seed_unit_at(self.seed, 7, k) - 0.19);
                if mapped && self.modern_covered(p) {
                    continue;
                }
                if mapped || !covered(p) {
                    self.house(p, -side, k, setback);
                }
            }
            if !mapped {
                self.layout.paths.push(Path {
                    points: vec![(mid - step).to_array(), (mid + step).to_array()],
                    width_m: half * 2.,
                });
            }
        }
        if head
            && self.inside(b)
            && !covered(b)
            && !covered(b + axis * 6.)
            && !covered(b - axis * 6.)
        {
            self.layout.paths.push(Path {
                points: vec![(b - axis * 6.).to_array(), (b + axis * 6.).to_array()],
                width_m: 13.,
            });
            for i in -1..=1 {
                let face = DVec2::from_angle(f64::from(i) * 0.98).rotate(axis);
                let p = b + face * HEAD_HOUSE_M;
                if !covered(p) {
                    // Out along `face` to the head's edge (6 m along it, 6.5 across); a
                    // driveway off to one side of a slanted house meets that edge farther out,
                    // so it runs on under the head.
                    let turn = f64::from(i) * 0.98;
                    let edge = (6. / turn.cos().abs()).min(6.5 / turn.sin().abs().max(1e-6));
                    let k = u64::from(seed) + (i + 1) as u64;
                    self.house(p, -face, k, HEAD_HOUSE_M - edge + HEAD_RUN_ON_M);
                }
            }
        }
    }
}

/// Keep street fitting incremental, like the other tile jobs on the browser's
/// main thread. Reserve inferred lanes only after placing the measured lots.
#[derive(Clone)]
pub struct Infill {
    pub site: Site,
    basis: FrameBasis,
    lots: Lots,
    tile: DVec2,
    metres: f64,
    /// Whether the modern survey's own buildings stand (the Present): its tiles are left to
    /// them. At a past stop they hold none, so the suburb lays its houses there too.
    survey_stands: bool,
    /// Whether today's mapped streets stand ([`todays_streets`]): in the survey's tiles
    /// the suburb's houses line them, and it lays no lanes of its own (Toronto 1991 renders,
    /// 2026-12-23: two street grids lay one over the other).
    streets_stand: bool,
    streets: std::vec::IntoIter<(DVec2, DVec2, f64)>,
    /// The mapped streets again, for the playground's park to keep off.
    mapped: Vec<(DVec2, DVec2, f64)>,
    lanes: Option<std::vec::IntoIter<(DVec2, DVec2, bool)>>,
    /// Whether its shops are a strip mall ([`civic::car_suburbs`]).
    car: bool,
    lat: f64,
    lon: f64,
    year: YearCe,
    /// Its civic lots' outlines, once laid (before the houses along the mapped streets).
    lots_laid: Option<Vec<OrientedRect>>,
}

impl Infill {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        d: District,
        site: Site,
        basis: &FrameBasis,
        carry: &SiteCarry,
        survey: &Survey,
        present: bool,
        year: YearCe,
    ) -> Self {
        let (lat, lon) = geo_to_latlon(render_to_geo(site.centre));
        let radius = d.side_m() * 0.71 + 36.;
        let centre = DVec2::from(basis.dir_to_local(site.centre).unwrap());
        let rotation = DVec2::from_angle(carry.turn);
        let local = |p: DVec2| rotation.rotate(p - centre);
        let streets: Vec<_> = survey
            .streets
            .nearby(centre, radius)
            .map(|(a, b, half)| (local(a), local(b), half))
            .collect();
        Self {
            site,
            basis: *basis,
            tile: tile_position(lat, lon),
            metres: 40_030_174. / 16384. * lat.to_radians().cos(),
            survey_stands: present,
            streets_stand: present || todays_streets(lat, lon, 0.0, year),
            lots: Lots {
                district: d,
                seed: site.seed,
                brownstones: brownstone_share(lat, lon, YearCe::PRESENT),
                rowhouse: rowhouse_at(lat, lon),
                modern_coverage: Vec::new(),
                region_origin: DVec2::ZERO,
                region_rot: DVec2::X,
                occupied: SurveyGround::default(),
                layout: Layout::default(),
            },
            mapped: streets.clone(),
            streets: streets.into_iter(),
            lanes: None,
            car: civic::car_suburbs(lat, lon),
            lat,
            lon,
            year,
            lots_laid: None,
        }
    }

    /// Limits skipping detached houses along mapped streets to loaded `ModernBuildings`
    /// coverage boxes (in region coordinates), so gaps in pack coverage keep street infill.
    pub fn with_modern_coverage(
        mut self,
        coverage: &[[DVec2; 2]],
        region_origin: DVec2,
        turn: f64,
    ) -> Self {
        self.lots.modern_coverage = coverage.to_vec();
        self.lots.region_origin = region_origin;
        self.lots.region_rot = DVec2::from_angle(-turn);
        self
    }

    /// Whether district-local `p` lies in a tile the modern survey's buildings stand in. The
    /// survey of an old city's middle is of its streets alone.
    fn surveyed(&self, p: DVec2) -> bool {
        if !self.survey_stands || !surveyed(self.tile + p / self.metres) {
            return false;
        }
        if self.lots.modern_covered(p) {
            return true;
        }
        if self.lots.modern_coverage.is_empty() {
            return false;
        }
        let q = self.lots.region_origin + self.lots.region_rot.rotate(p);
        let (lat, lon) = geo_to_latlon(render_to_geo(self.basis.local_to_dir(q.x, q.y)));
        timefly_core::settlement::city::survey::in_building_window(lat, lon)
    }

    /// Whether district-local `p` lies in a tile whose streets are today's mapped ones.
    fn mapped_streets(&self, p: DVec2) -> bool {
        self.streets_stand && surveyed(self.tile + p / self.metres)
    }

    fn prepare_lanes(&mut self) {
        let d = self.lots.district;
        let plan = Plan::nearest(self.tile, self.metres, self.site.seed);
        let lots = self.lots_laid.clone().unwrap_or_default();
        let mut lanes = Vec::new();
        plan.lanes(d.side_m(), |a, b, head| {
            let mid = (a + b) * 0.5;
            if mid.abs().max_element() > d.side_m() * 0.5 + a.distance(b) * 0.5 {
                return;
            }
            let along = b - a;
            let strip = OrientedRect {
                centre: mid.to_array(),
                half: [along.length() * 0.5, if head { 12. } else { 4. }],
                yaw: -along.y.atan2(along.x),
            };
            if lots
                .iter()
                .any(|lot| playgrounds::overlaps(lot, &strip, LOT_LANE_CLEAR_M))
            {
                return;
            }
            let side = (b - a).normalize().perp() * 4.;
            self.lots.occupied.insert([a + side, b + side, b - side]);
            self.lots.occupied.insert([a + side, b - side, a - side]);
            if head {
                let u = side * 1.9;
                let v = u.perp();
                self.lots.occupied.insert([b - u - v, b + u - v, b + u + v]);
                self.lots.occupied.insert([b - u - v, b + u + v, b - u + v]);
            }
            lanes.push((a, b, head));
        });
        self.lanes = Some(lanes.into_iter());
        if let Some(era) = d.play {
            self.park(era, plan.yaw);
        }
    }

    /// The district's civic lots ([`civic::chosen`]): each a school, shops, a church, a
    /// filling station or a hospital, where it finds room inside the district, clear of the mapped streets,
    /// the surveyed tiles and each other. Laid first: the houses along the mapped streets and
    /// the lanes keep off them. Their outlines.
    ///
    /// Where the district has mapped streets, a lot fronts one, set back from its edge, as
    /// shops, schools and churches do; the shops, filling stations and hospitals prefer the
    /// wider streets. Real suburbs have a mapped street every 100 m or so, which leaves no room
    /// between them for a lot laid anywhere (Katy, Naperville and Bromley renders, 2026-12-17:
    /// 0–2 lots a view). A school too deep for its block keeps its classrooms and yard but not
    /// its field, a hospital its wards but not its garden.
    /// Without mapped streets (or a lot that finds no room on them), a lot fronts one of the
    /// suburb's own through lanes (not a cul-de-sac), which are laid round it: a strip mall
    /// stood in open lawn with no street to its car park (Katy render, 2026-12-17). Failing
    /// that, it lies square to the lanes anywhere in the district.
    fn civic(&mut self, plan: Plan) -> Vec<OrientedRect> {
        let mut lanes = Vec::new();
        plan.lanes(self.lots.district.side_m(), |a, b, head| {
            let mid = (a + b) * 0.5;
            if !head && self.lots.inside(mid) && !self.mapped_streets(mid) {
                lanes.push((a, b, LANE_HALF_M));
            }
        });
        let mut outlines: Vec<OrientedRect> = Vec::new();
        let water_towers = water_tower::municipal_region(self.lat, self.lon, self.year);
        for (n, kind) in civic::chosen(self.site.seed, water_towers)
            .into_iter()
            .enumerate()
        {
            // Each try deep, then (a school) shallow.
            let tries = (0..LOT_TRIES)
                .flat_map(|k| [(k, true), (k, false)])
                .filter(|&(_, deep)| {
                    deep || matches!(kind, civic::Kind::School | civic::Kind::Hospital)
                })
                .map(|(k, deep)| (n as u64 * LOT_TRIES + k, deep));
            let fitted = tries
                .clone()
                .find_map(|(k, deep)| {
                    self.on_street(kind, deep, k, &outlines, &self.mapped, LOT_SETBACK_M)
                })
                .or_else(|| {
                    tries.clone().find_map(|(k, deep)| {
                        self.on_street(kind, deep, k, &outlines, &lanes, LOT_LANE_SETBACK_M)
                    })
                })
                .or_else(|| {
                    (0..LOT_TRIES).find_map(|k| {
                        self.in_lanes(kind, plan.yaw, n as u64 * LOT_TRIES + k, &outlines)
                    })
                });
            let Some(lot) = fitted else {
                continue;
            };
            let [a, b, c, e] = lot.outline.corners().map(DVec2::from);
            self.lots.occupied.insert([a, b, c]);
            self.lots.occupied.insert([a, c, e]);
            self.lots.layout.buildings.extend(lot.buildings);
            self.lots.layout.grounds.extend(lot.grounds);
            outlines.push(lot.outline);
        }
        outlines
    }

    /// Lot `kind`'s try `k` fronting one of `streets` (each its ends and half width), set back
    /// `setback` m from its edge: a point along the streets (by length, the shops' and filling
    /// stations' by length and width), the lot on one side of it, its front toward it.
    fn on_street(
        &self,
        kind: civic::Kind,
        deep: bool,
        k: u64,
        outlines: &[OrientedRect],
        streets: &[(DVec2, DVec2, f64)],
        setback: f64,
    ) -> Option<civic::Lot> {
        let main = matches!(
            kind,
            civic::Kind::Shops
                | civic::Kind::Fuel
                | civic::Kind::Hospital
                | civic::Kind::FireStation
                | civic::Kind::PoliceStation
        );
        let weight = |&(a, b, w): &(DVec2, DVec2, f64)| a.distance(b) * if main { w } else { 1.0 };
        let total: f64 = streets.iter().map(weight).sum();
        if total <= 0.0 {
            return None;
        }
        let unit = |stream| seed_unit_at(self.site.seed, LOT_STREAM + stream, k);
        let mut pick = unit(0) * total;
        let &(a, b, w) = streets.iter().find(|s| {
            pick -= weight(s);
            pick <= 0.0
        })?;
        let axis = (b - a).try_normalize()?;
        let side = if unit(1) < 0.5 {
            axis.perp()
        } else {
            -axis.perp()
        };
        let half = civic::half_of(
            kind,
            self.car,
            deep,
            civic::size_unit(self.site.seed ^ k as u32),
        );
        // Along the street, within the segment where the lot fits between its ends (the
        // crossings, in a grid), else anywhere on it: the street may run on straight.
        let length = a.distance(b);
        let end = (half[0] + w) / length;
        let t = if end <= 0.5 {
            end + unit(2) * (1.0 - 2.0 * end)
        } else {
            unit(2)
        };
        let at = a.lerp(b, t) + side * (w + setback + half[1]);
        // `OrientedRect`'s local +z is (sin yaw, cos yaw): its front, toward the street.
        let front = -side;
        let lot_seed = self.site.seed ^ k as u32;
        let faith = worship::faith_at(self.lat, self.lon, self.year, lot_seed);
        let lot = civic::lay(
            kind,
            self.car,
            deep,
            faith,
            self.lat,
            self.lon,
            at.to_array(),
            front.x.atan2(front.y),
            lot_seed,
        );
        self.fits(&lot.outline, outlines).then_some(lot)
    }

    /// Lot `kind`'s try `k` anywhere in the district, square to its lanes (`yaw`).
    fn in_lanes(
        &self,
        kind: civic::Kind,
        yaw: f64,
        k: u64,
        outlines: &[OrientedRect],
    ) -> Option<civic::Lot> {
        let spread = match kind {
            civic::Kind::School
            | civic::Kind::Church
            | civic::Kind::Hospital
            | civic::Kind::WaterTower => LOT_SPREAD[0],
            civic::Kind::Shops
            | civic::Kind::Fuel
            | civic::Kind::FireStation
            | civic::Kind::PoliceStation => LOT_SPREAD[1],
        };
        let unit = |stream| seed_unit_at(self.site.seed, LOT_STREAM + 4 + stream, k);
        let dir = DVec2::from_angle(-yaw);
        let at = dir.rotate(
            DVec2::new(unit(0) - 0.5, unit(1) - 0.5) * self.lots.district.side_m() * spread,
        );
        // Its front toward one of the lanes' four ways.
        let turn = yaw + (unit(2) * 4.).floor() * std::f64::consts::FRAC_PI_2;
        let lot_seed = self.site.seed ^ k as u32;
        let faith = worship::faith_at(self.lat, self.lon, self.year, lot_seed);
        let lot = civic::lay(
            kind,
            self.car,
            true,
            faith,
            self.lat,
            self.lon,
            at.to_array(),
            turn,
            lot_seed,
        );
        (self.fits(&lot.outline, outlines) && !self.mapped_streets(at)).then_some(lot)
    }

    /// Whether a lot's `outline` lies inside the district, off the surveyed tiles, the ground
    /// taken, the other lots and the mapped streets.
    fn fits(&self, outline: &OrientedRect, outlines: &[OrientedRect]) -> bool {
        let street = |&(a, b, w): &(DVec2, DVec2, f64)| {
            let mid = (a + b) * 0.5;
            let along = b - a;
            OrientedRect {
                centre: mid.to_array(),
                half: [along.length() * 0.5, w],
                yaw: -along.y.atan2(along.x),
            }
        };
        std::iter::once(outline.centre)
            .chain(outline.corners())
            .all(|p| {
                let p = DVec2::from(p);
                self.lots.inside(p) && !self.surveyed(p)
            })
            && !self.lots.occupied.overlaps(outline)
            && !outlines
                .iter()
                .any(|o| playgrounds::overlaps(o, outline, 6.0))
            && !self
                .mapped
                .iter()
                .any(|s| playgrounds::overlaps(outline, &street(s), 0.0))
    }

    /// The district's playground: a park square to its lanes, near its middle, clear of the
    /// lanes, the mapped streets and the houses along them ([`timefly_core::settlement::city::playgrounds`]).
    /// Its ground is reserved before the lanes' houses, which keep off it.
    fn park(&mut self, era: Era, yaw: f64) {
        let Some((half, lawn_m)) = playgrounds::fit(era, [1e3, 1e3]) else {
            return;
        };
        let d = self.lots.district;
        let dir = DVec2::from_angle(-yaw);
        let street = |&(a, b, w): &(DVec2, DVec2, f64)| {
            let mid = (a + b) * 0.5;
            let along = b - a;
            OrientedRect {
                centre: mid.to_array(),
                half: [along.length() * 0.5, w],
                yaw: -along.y.atan2(along.x),
            }
        };
        for k in 0..PARK_TRIES {
            let unit = |stream| seed_unit_at(self.site.seed, stream, k);
            let at = dir.rotate(
                DVec2::new(unit(PARK_STREAM) - 0.5, unit(PARK_STREAM + 1) - 0.5) * d.side_m() * 0.6,
            );
            let park = OrientedRect {
                centre: at.to_array(),
                half,
                yaw,
            };
            if !std::iter::once(park.centre)
                .chain(park.corners())
                .all(|p| self.lots.inside(DVec2::from(p)))
                || self.lots.occupied.overlaps(&park)
                || self
                    .mapped
                    .iter()
                    .any(|s| playgrounds::overlaps(&park, &street(s), 0.0))
            {
                continue;
            }
            let [a, b, c, e] = park.corners().map(DVec2::from);
            self.lots.occupied.insert([a, b, c]);
            self.lots.occupied.insert([a, c, e]);
            self.lots.layout.playgrounds.push(Playground {
                park,
                lawn_m,
                era,
                seed: self.site.seed ^ k as u32,
            });
            return;
        }
    }

    pub fn step(&mut self, budget: usize) -> Option<Layout> {
        if self.lots_laid.is_none() {
            let plan = Plan::nearest(self.tile, self.metres, self.site.seed);
            self.lots_laid = Some(self.civic(plan));
            return None;
        }
        if self.streets.len() > 0 {
            for (a, b, half) in self.streets.by_ref().take(budget) {
                self.lots.frontage(a, b, half, false, true, &|_| false);
            }
            return None;
        }
        if self.lanes.is_none() {
            self.prepare_lanes();
        }
        let (stands, tile, metres) = (self.streets_stand, self.tile, self.metres);
        let covered = move |p: DVec2| stands && surveyed(tile + p / metres);
        let lanes = self.lanes.as_mut().unwrap();
        for (a, b, head) in lanes.by_ref().take(budget) {
            self.lots.frontage(a, b, 3., head, false, &covered);
        }
        (lanes.len() == 0).then(|| std::mem::take(&mut self.lots.layout))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use timefly_core::{
        geo::{geo_to_render, latlon_to_geo},
        region::frame::RegionFrame,
        settlement::{KitId, Setting, Style, Tier},
    };

    fn scene(lat: f64, lon: f64, survey: &Survey) -> Layout {
        scene_with(lat, lon, survey, None)
    }

    fn scene_with(lat: f64, lon: f64, survey: &Survey, play: Option<Era>) -> Layout {
        scene_seeded(lat, lon, survey, play, 55)
    }

    fn scene_seeded(lat: f64, lon: f64, survey: &Survey, play: Option<Era>, seed: u32) -> Layout {
        scene_at(lat, lon, survey, play, seed, YearCe::PRESENT)
    }

    fn scene_at(
        lat: f64,
        lon: f64,
        survey: &Survey,
        play: Option<Era>,
        seed: u32,
        year: YearCe,
    ) -> Layout {
        let d = District {
            mask: (1 << 25) - 1,
            core: 180,
            cell_m: 100.,
            turn: 0.,
            per_ha: 100.,
            main: Surface::Garden,
            lanes: Surface::Garden,
            temple: None,
            bazaars: 0,
            port: false,
            carthage: false,
            atlas: None,
            play,
            hospital: None,
            school: None,
            worship: None,
            station: None,
            water_tower: false,
            homesteads: false,
            compact: false,
            town: None,
        };
        let site = Site {
            origin: SiteOrigin::Fabric(d),
            tier: Tier::Town,
            kit: KitId(0),
            centre: geo_to_render(latlon_to_geo(lat, lon)),
            seed,
            buildings: 300,
            city: false,
            farming: false,
            platform_top_m: None,
            setting: Setting::OPEN,
            style: Style::Metro,
            room_m: None,
        };
        let basis = RegionFrame {
            center: site.centre,
        }
        .basis();
        let carry = SiteCarry::new(&basis, &site).unwrap();
        let mut job = Infill::new(
            d,
            site,
            &basis,
            &carry,
            survey,
            year == YearCe::PRESENT,
            year,
        );
        loop {
            if let Some(layout) = job.step(4) {
                return layout;
            }
        }
    }

    #[test]
    fn surveyed_area_uses_only_street_frontages_and_faces_the_road_on_both_sides() {
        let mut survey = Survey::default();
        let render = |s: &Survey| scene(32.716, -117.161, s);
        assert_eq!(render(&survey), Layout::default());
        let axis = DVec2::new(3., 4.).normalize();
        Arc::make_mut(&mut survey.streets).insert(1, -axis * 110., axis * 110., 4.);
        let lots = render(&survey);
        assert!(lots.paths.is_empty() && lots.masses.is_empty());
        assert!(lots.buildings.len() >= 14);
        let mut sides = [0, 0];
        for b in lots.buildings {
            let p = DVec2::from(b.footprint.centre);
            let side = axis.perp().dot(p);
            sides[usize::from(side > 0.)] += 1;
            assert!((13.0..=17.0).contains(&side.abs()));
            let (s, c) = b.footprint.yaw.sin_cos();
            assert!(DVec2::new(s, c).dot(axis.perp()) * side.signum() < -0.9999);
        }
        assert!(sides.iter().all(|&n| n > 0));
    }

    /// At a past stop the modern survey's buildings don't stand. Before today's streets are
    /// drawn, a suburb inside a surveyed tile lays its own lanes and houses there; after, its
    /// houses line those alone (Toronto 1991 renders, 2026-12-23: two grids of streets).
    #[test]
    fn a_surveyed_tile_lays_lanes_only_before_todays_streets() {
        let mut survey = Survey::default();
        let axis = DVec2::new(3., 4.).normalize();
        Arc::make_mut(&mut survey.streets).insert(1, -axis * 110., axis * 110., 4.);
        let at = |year| scene_at(32.716, -117.161, &survey, None, 55, YearCe(year));
        let (old, then, now) = (at(1776.), at(1991.), at(2026.));
        assert!(now.paths.is_empty() && then.paths.is_empty());
        assert!(!old.paths.is_empty());
        assert!(then.buildings.len() >= now.buildings.len());
        assert!(
            old.buildings.len() > 4 * now.buildings.len(),
            "{} against {}",
            old.buildings.len(),
            now.buildings.len()
        );
        // Outside the survey it lays its lanes at every stop.
        let beyond = scene_at(44.37, -100.35, &survey, None, 55, YearCe(1991.));
        assert!(!beyond.paths.is_empty());
    }

    /// A suburb with a playground lays its park clear of its lanes and the mapped streets,
    /// and its houses keep off it.
    #[test]
    fn a_suburbs_playground_keeps_off_its_lanes_and_houses() {
        let mut survey = Survey::default();
        let axis = DVec2::new(1., 0.);
        Arc::make_mut(&mut survey.streets).insert(1, axis * -240., axis * 240., 4.);
        // A grid fringe (Phoenix) and a meandering one (rural South Dakota).
        for (lat, lon) in [(33.45, -112.07), (44.37, -100.35)] {
            let without = scene(lat, lon, &survey);
            assert!(without.playgrounds.is_empty());
            let layout = scene_with(lat, lon, &survey, Some(Era::Painted));
            assert_eq!(layout.playgrounds.len(), 1, "{lat} {lon}");
            let park = layout.playgrounds[0].park;
            for b in &layout.buildings {
                assert!(
                    !playgrounds::overlaps(&park, &b.footprint, 0.0),
                    "{lat} {lon}"
                );
            }
            // Off the mapped street along x through the middle.
            let corners = park.corners();
            assert!(corners.iter().all(|c| c[1] > 4.0) || corners.iter().all(|c| c[1] < -4.0));
            assert!(layout.buildings.len() > 20, "{}", layout.buildings.len());
        }
    }

    /// Suburbs lay their schools, shops, churches and filling stations (`civic`): strip malls
    /// in a South Dakota town, parades in a British suburb; each lot's buildings clear of the houses and of
    /// each other, its grounds clear of the houses, and the park clear of them all.
    #[test]
    fn suburbs_lay_civic_lots_clear_of_their_houses() {
        let survey = Survey::default();
        for (lat, lon, car) in [(44.37, -100.35, true), (52.95, -0.9, false)] {
            let mut seen = std::collections::HashSet::new();
            for seed in 0..160 {
                let layout = scene_seeded(lat, lon, &survey, Some(Era::Painted), seed * 977 + 5);
                let civic: Vec<_> = layout
                    .buildings
                    .iter()
                    .filter(|b| b.form != timefly_core::settlement::layout::FORM_HOUSE)
                    .filter(|b| b.form != Design::Brownstone.form())
                    .collect();
                for b in &civic {
                    seen.insert(Design::from_form(b.form).unwrap());
                    for other in &layout.buildings {
                        if std::ptr::eq(*b, other) {
                            continue;
                        }
                        assert!(
                            !playgrounds::overlaps(&b.footprint, &other.footprint, -0.1),
                            "{lat} {lon} seed {seed}"
                        );
                    }
                }
                for g in &layout.grounds {
                    for b in layout
                        .buildings
                        .iter()
                        .filter(|b| b.form == timefly_core::settlement::layout::FORM_HOUSE)
                    {
                        assert!(
                            !playgrounds::overlaps(&g.rect, &b.footprint, -0.1),
                            "{lat} {lon} seed {seed}"
                        );
                    }
                    for p in &layout.playgrounds {
                        assert!(
                            !playgrounds::overlaps(&g.rect, &p.park, -0.1),
                            "{lat} {lon} seed {seed}"
                        );
                    }
                }
                // Strip malls stand back behind a deep car park, parades on the street line.
                for b in civic.iter().filter(|b| b.form == Design::StripMall.form()) {
                    assert_eq!(b.height_m < 7.0, car, "{lat} {lon}");
                }
            }
            for d in [
                Design::School,
                Design::StripMall,
                Design::FuelStation,
                Design::FireStation,
                Design::PoliceStation,
            ] {
                assert!(seen.contains(&d), "{lat} {lon}: no {d:?} in 60 districts");
            }
            assert!(
                seen.contains(&Design::Chapel)
                    || seen.contains(&Design::Synagogue)
                    || seen.contains(&Design::Mosque)
                    || seen.contains(&Design::TempleHall),
                "{lat} {lon}: no place of worship in 60 districts"
            );
        }
    }

    /// Real suburbs have a mapped street every 100 m or so (Katy, Naperville, Bromley): the
    /// lots front those streets, clear of them and of the houses along them, and nearly every
    /// lot a district chooses finds room.
    #[test]
    fn civic_lots_front_mapped_streets_a_block_apart() {
        let mut survey = Survey::default();
        let mut streets = Vec::new();
        for i in -3..=3 {
            let line = f64::from(i) * 100.0;
            // An arterial every fourth line, the rest residential.
            let w = if i == 0 { 7.0 } else { 4.0 };
            for j in -3..3 {
                let (from, to) = (f64::from(j) * 100.0, f64::from(j + 1) * 100.0);
                streets.push((DVec2::new(line, from), DVec2::new(line, to), w));
                streets.push((DVec2::new(from, line), DVec2::new(to, line), w));
            }
        }
        for (k, &(a, b, w)) in streets.iter().enumerate() {
            Arc::make_mut(&mut survey.streets).insert(k as u64 + 1, a, b, w);
        }
        let rect = |&(a, b, w): &(DVec2, DVec2, f64)| OrientedRect {
            centre: ((a + b) * 0.5).to_array(),
            half: [a.distance(b) * 0.5, w],
            yaw: -(b - a).y.atan2((b - a).x),
        };
        for (lat, lon) in [(44.37, -100.35), (52.95, -1.2)] {
            let (mut chosen, mut laid) = (0, 0);
            for seed in 0..60 {
                let seed = seed * 977 + 5;
                let wt = water_tower::municipal_region(lat, lon, YearCe::PRESENT);
                chosen += civic::chosen(seed, wt).len();
                let layout = scene_seeded(lat, lon, &survey, None, seed);
                let lots: Vec<_> = layout
                    .buildings
                    .iter()
                    .filter(|b| b.form != timefly_core::settlement::layout::FORM_HOUSE)
                    .filter(|b| b.form != Design::Brownstone.form())
                    .collect();
                // One building a lot.
                laid += lots.len();
                for b in &lots {
                    for s in &streets {
                        assert!(
                            !playgrounds::overlaps(&b.footprint, &rect(s), 0.0),
                            "{lat} {lon} seed {seed}"
                        );
                    }
                    for h in layout
                        .buildings
                        .iter()
                        .filter(|h| h.form == timefly_core::settlement::layout::FORM_HOUSE)
                    {
                        assert!(
                            !playgrounds::overlaps(&b.footprint, &h.footprint, -0.1),
                            "{lat} {lon} seed {seed}"
                        );
                    }
                }
                for g in &layout.grounds {
                    for s in &streets {
                        assert!(
                            !playgrounds::overlaps(&g.rect, &rect(s), 0.0),
                            "{lat} {lon} seed {seed}"
                        );
                    }
                }
            }
            assert!(chosen > 20, "{chosen}");
            assert!(
                laid * 10 >= chosen * 9,
                "{lat} {lon}: {laid} of {chosen} lots laid"
            );
        }
    }

    /// Without mapped streets, a lot fronts one of the suburb's own lanes: its outline comes
    /// within a few metres of a laid lane (Katy's strip mall stood in open lawn).
    #[test]
    fn civic_lots_front_their_own_lanes_without_mapped_streets() {
        let survey = Survey::default();
        for (lat, lon) in [(44.37, -100.35), (52.95, -0.9)] {
            let (mut lots, mut fronting) = (0, 0);
            for seed in 0..60 {
                let layout = scene_seeded(lat, lon, &survey, None, seed * 977 + 5);
                let lanes: Vec<OrientedRect> = layout
                    .paths
                    .iter()
                    .flat_map(|p| p.points.windows(2).map(move |w| (w[0], w[1], p.width_m)))
                    .map(|(a, b, width)| {
                        let (a, b) = (DVec2::from(a), DVec2::from(b));
                        OrientedRect {
                            centre: ((a + b) * 0.5).to_array(),
                            half: [a.distance(b) * 0.5, width * 0.5],
                            yaw: -(b - a).y.atan2((b - a).x),
                        }
                    })
                    .collect();
                for b in layout.buildings.iter().filter(|b| {
                    b.form != timefly_core::settlement::layout::FORM_HOUSE
                        && b.form != Design::Brownstone.form()
                }) {
                    lots += 1;
                    // The lot's ground or building reaches to within its setback of a lane (a
                    // school's classrooms and tarmac stand a few metres back from its front).
                    let near = |r: &OrientedRect| {
                        lanes
                            .iter()
                            .any(|l| playgrounds::overlaps(r, l, LOT_LANE_SETBACK_M + 6.0))
                    };
                    if near(&b.footprint)
                        || layout.grounds.iter().any(|g| {
                            playgrounds::overlaps(&g.rect, &b.footprint, 30.0) && near(&g.rect)
                        })
                    {
                        fronting += 1;
                    }
                }
            }
            assert!(lots > 20, "{lots}");
            assert!(
                fronting * 10 >= lots * 8,
                "{lat} {lon}: {fronting} of {lots} lots front a lane"
            );
        }
    }

    #[test]
    fn brownstones_form_continuous_rows_on_both_sides_of_a_street() {
        let mut survey = Survey::default();
        let axis = DVec2::new(3., 4.).normalize();
        Arc::make_mut(&mut survey.streets).insert(1, -axis * 110., axis * 110., 4.);
        for (lat, lon) in [(40.667, -73.981), (40.747, -73.947), (42.342, -71.074)] {
            let layout = scene(lat, lon, &survey);
            let mut sides = [Vec::new(), Vec::new()];
            for b in layout.buildings {
                if b.form != Design::Brownstone.form() {
                    continue;
                }
                let f = b.footprint;
                let p = DVec2::from(f.centre);
                let side = axis.perp().dot(p);
                if (side.abs() - 14.5).abs() > 0.001 {
                    continue;
                }
                assert_eq!(f.half[1], 8.);
                assert!(f.to_local(0., 0.)[1] > 14.);
                sides[usize::from(side > 0.)].push((p.dot(axis), f.half[0]));
            }
            for row in sides {
                assert!(row.len() >= 28, "{lat}, {lon} has {} houses", row.len());
                for pair in row.windows(2) {
                    let gap = pair[1].0 - pair[0].0 - pair[0].1 - pair[1].1;
                    assert!((0.01..0.03).contains(&gap));
                }
            }
        }
    }

    #[test]
    fn edge_bearings_drive_grids_only_with_support_for_both_axes() {
        for (grid, weak_axis) in [(true, false), (false, true), (false, false)] {
            let &[x, y, degrees, _, _] = FRINGE
                .iter()
                .find(|&&[_, _, _, s, w]| {
                    if grid {
                        s >= 60 && w >= 15
                    } else if weak_axis {
                        s >= 60 && w < 15
                    } else {
                        s < 45
                    }
                })
                .unwrap();
            let plan = Plan::nearest(DVec2::new(f64::from(x), f64::from(y)) + 0.5, 2000., 123);
            assert_eq!(plan.grid, grid);
            assert_eq!(plan.yaw, -f64::from(degrees).to_radians());
            let mut heads = 0;
            plan.lanes(500., |a, b, head| {
                heads += usize::from(head);
                if grid {
                    let delta = DVec2::from_angle(plan.yaw).rotate(b - a);
                    assert!(delta.abs().min_element() < 0.001);
                }
            });
            assert_eq!(heads > 0, !grid);
        }
    }

    /// Each house has its driveway out to its lane, most a patio behind; no pad reaches
    /// another house.
    #[test]
    fn houses_have_driveways_to_their_lanes_and_pads_keep_off_other_houses() {
        let survey = Survey::default();
        let lots = scene(0., 0., &survey);
        let mut houses = SurveyGround::default();
        for b in &lots.buildings {
            let [a, b, c, d] = b.footprint.corners().map(DVec2::from);
            houses.insert([a, b, c]);
            houses.insert([a, c, d]);
        }
        let lane_edge_m = |p: DVec2| {
            lots.paths
                .iter()
                .map(|path| {
                    let (a, b) = (DVec2::from(path.points[0]), DVec2::from(path.points[1]));
                    let t = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0., 1.);
                    p.distance(a.lerp(b, t)) - 0.5 * path.width_m
                })
                .fold(f64::INFINITY, f64::min)
        };
        let (mut driveways, mut reaching) = (0, 0);
        for pad in &lots.hard_standing {
            let house = lots
                .buildings
                .iter()
                .find(|b| b.footprint.centre == pad.house)
                .expect("its house")
                .footprint;
            // Off every house, its own but for the edge it meets.
            let inner = OrientedRect {
                half: pad.rect.half.map(|h| h - 0.05),
                ..pad.rect
            };
            assert!(!houses.overlaps(&inner), "{pad:?}");
            let front = DVec2::new(house.yaw.sin(), house.yaw.cos());
            let out = (DVec2::from(pad.rect.centre) - DVec2::from(house.centre)).dot(front);
            if out > 0. {
                driveways += 1;
                let end = DVec2::from(pad.rect.centre) + front * pad.rect.half[1];
                // On a lane, or at most a step short of one: one laid over a lane runs under it.
                if lane_edge_m(end) < 0.5 {
                    reaching += 1;
                }
            }
        }
        let n = lots.buildings.len();
        assert_eq!(driveways, n, "a driveway each");
        assert!(
            reaching * 20 >= driveways * 19,
            "{reaching} of {driveways} reach a lane"
        );
        let patios = lots.hard_standing.len() - driveways;
        assert!(
            patios * 2 > n && patios * 4 < n * 3,
            "{patios} patios of {n}"
        );
    }

    #[test]
    fn fallback_houses_keep_yards_clear_of_each_other_and_access_lanes() {
        let survey = Survey::default();
        let lots = scene(0., 0., &survey);
        assert_eq!(lots, scene(0., 0., &survey));
        assert!(lots.buildings.len() > 100 && !lots.paths.is_empty());
        assert!(lots.masses.is_empty());
        let mut occupied = SurveyGround::default();
        for path in lots.paths {
            let a = DVec2::from(path.points[0]);
            let b = DVec2::from(path.points[1]);
            let side = (b - a).normalize().perp() * path.width_m * 0.5;
            occupied.insert([a + side, b + side, b - side]);
            occupied.insert([a + side, b - side, a - side]);
        }
        for b in lots.buildings {
            assert!(b.height_m < 9. && b.footprint.half.iter().all(|h| *h < 7.5));
            assert!(!occupied.overlaps(&b.footprint));
            let [a, b, c, d] = b.footprint.corners().map(DVec2::from);
            occupied.insert([a, b, c]);
            occupied.insert([a, c, d]);
        }
    }

    #[test]
    fn mapped_infill_only_skips_inside_modern_coverage_boxes() {
        let centre = geo_to_render(latlon_to_geo(0., 0.));
        let d = District {
            mask: (1 << 25) - 1,
            core: 100,
            cell_m: 100.,
            turn: 0.,
            per_ha: 25.,
            main: Surface::Garden,
            lanes: Surface::Garden,
            temple: None,
            bazaars: 0,
            port: false,
            carthage: false,
            atlas: None,
            play: None,
            hospital: None,
            school: None,
            worship: None,
            station: None,
            water_tower: false,
            homesteads: false,
            compact: false,
            town: None,
        };
        let site = Site {
            origin: SiteOrigin::Fabric(d),
            tier: Tier::Town,
            kit: KitId(0),
            centre,
            seed: 7,
            buildings: 300,
            city: false,
            farming: false,
            platform_top_m: None,
            setting: Setting::OPEN,
            style: Style::Metro,
            room_m: None,
        };
        let basis = RegionFrame {
            center: site.centre,
        }
        .basis();
        let mut survey = Survey::default();
        Arc::make_mut(&mut survey.streets).insert(
            1,
            DVec2::new(-120., 0.),
            DVec2::new(120., 0.),
            4.,
        );
        let carry = SiteCarry::new(&basis, &site).unwrap();
        // Cover only the west half (x < 0); east half (x > 0) stays uncovered.
        let mut infill = Infill::new(d, site, &basis, &carry, &survey, true, YearCe(2026.))
            .with_modern_coverage(
                &[[DVec2::new(-200., -200.), DVec2::new(0., 200.)]],
                DVec2::ZERO,
                0.,
            );
        infill.lots.frontage(
            DVec2::new(-120., 0.),
            DVec2::new(120., 0.),
            4.,
            false,
            true,
            &|_| false,
        );
        assert!(
            !infill.lots.layout.buildings.is_empty(),
            "uncovered east side of mapped street must still receive detached infill"
        );
        assert!(
            infill
                .lots
                .layout
                .buildings
                .iter()
                .all(|b| b.footprint.centre[0] > 0.),
            "covered west side must not receive duplicate detached infill"
        );
    }

    #[test]
    fn unsurveyed_gap_between_building_windows_is_not_treated_as_surveyed() {
        let gap_centre = geo_to_render(latlon_to_geo(40.660, -74.172));
        let d = District {
            mask: (1 << 25) - 1,
            core: 200,
            cell_m: 100.,
            turn: 0.,
            per_ha: 100.,
            main: Surface::Garden,
            lanes: Surface::Garden,
            temple: None,
            bazaars: 0,
            port: false,
            carthage: false,
            atlas: None,
            play: None,
            hospital: None,
            school: None,
            worship: None,
            station: None,
            water_tower: false,
            homesteads: false,
            compact: false,
            town: None,
        };
        let site = Site {
            origin: SiteOrigin::Fabric(d),
            tier: Tier::Town,
            kit: KitId(0),
            centre: gap_centre,
            seed: 7,
            buildings: 300,
            city: false,
            farming: false,
            platform_top_m: None,
            setting: Setting::OPEN,
            style: Style::Metro,
            room_m: None,
        };
        let basis = RegionFrame {
            center: site.centre,
        }
        .basis();
        let survey = Survey::default();
        let carry = SiteCarry::new(&basis, &site).unwrap();
        let to_local = |lat: f64, lon: f64| {
            DVec2::from(
                basis
                    .dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))
                    .unwrap(),
            )
        };
        // Approximate the Newark (north of 40.692) and Jersey City/Bayonne (east of -74.168) frames.
        let north_lo = to_local(40.692, -74.209);
        let north_hi = to_local(40.781, -74.091);
        let east_lo = to_local(40.647, -74.168);
        let east_hi = to_local(40.773, -74.002);
        let infill = Infill::new(d, site, &basis, &carry, &survey, true, YearCe(2026.))
            .with_modern_coverage(
                &[
                    [north_lo.min(north_hi), north_lo.max(north_hi)],
                    [east_lo.min(east_hi), east_lo.max(east_hi)],
                ],
                DVec2::ZERO,
                0.,
            );
        // ~330 m west of the Jersey City/Bayonne building window (covered by streets, not buildings).
        assert!(!infill.surveyed(DVec2::ZERO));
        // Inside the adjacent Jersey City/Bayonne building window.
        assert!(infill.surveyed(to_local(40.660, -74.160)));
        // Open park ground inside a building window (Central Park) remains suppressed.
        let park_centre = geo_to_render(latlon_to_geo(40.771, -73.974));
        let park_site = Site {
            centre: park_centre,
            ..site
        };
        let park_basis = RegionFrame {
            center: park_centre,
        }
        .basis();
        let park_carry = SiteCarry::new(&park_basis, &park_site).unwrap();
        let park_infill = Infill::new(
            d,
            park_site,
            &park_basis,
            &park_carry,
            &survey,
            true,
            YearCe(2026.),
        )
        .with_modern_coverage(
            &[[DVec2::new(5000., 5000.), DVec2::new(6000., 6000.)]],
            DVec2::ZERO,
            0.,
        );
        assert!(park_infill.surveyed(DVec2::ZERO));
    }
}
