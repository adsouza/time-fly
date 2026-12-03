//! Journey routes, surveyed stops and their flight and terrain checks.

use super::*;

/// The Alps at the present: high relief and a present-day snapshot (M3's first journey region).
pub const JOURNEY_REGION: BenchRegion = BenchRegion {
    name: "Alps",
    arg: RegionArg {
        lat_deg: 46.5,
        lon_deg: 10.0,
        years: 0.0,
    },
    pan_from_previous: false,
    flight_gated: true,
};
/// The globe's fly is over the region once within this arc of it (degrees): wider than a frame's
/// travel at the top of globe flight (the track's 30°/s cap is 1° a frame at 30 fps), so it never
/// overshoots, and well inside the region's own field of view from the dive altitude. Inside
/// it the fly descends.
pub const ARRIVE_DEG: f64 = 2.0;
/// Inside [`ARRIVE_DEG`] the fly keeps steering toward the region while it descends, until it
/// is within this arc (degrees): a route's hops have to reach what the route is chosen for (a
/// cube corner, a coast, a site), one or two hops from wherever the dive lands.
pub const SETTLE_DEG: f64 = 0.25;
/// The region fly's headings (yaw about `+y` from north, positive west).
pub const EAST_YAW: f32 = -std::f32::consts::FRAC_PI_2;
pub const WEST_YAW: f32 = std::f32::consts::FRAC_PI_2;
pub const NORTH_YAW: f32 = 0.0;
/// The hop a corner route checks (Mt Fuji's second) must centre the neighbour within this of a
/// cube-face corner
/// (km): the inner field's half-width, so the corner lies in or at the edge of the neighbour's
/// inner field, where the generator's lattice spans three cube faces.
pub const CORNER_REACH_KM: f64 = 150.0;
/// The hop a coast route checks (Mt Fuji's first) must give the neighbour's inner field a land
/// share in this range.
pub const COAST_LAND_SHARE: (f32, f32) = (0.05, 0.95);

/// What a route's hop is chosen to cross, checked at run time (gated).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Crossing {
    /// Land and sea: the neighbour's inner field has a land share within [`COAST_LAND_SHARE`].
    Coast,
    /// A cube-face corner of the terrain's cube sphere: the neighbour's centre within
    /// [`CORNER_REACH_KM`] of one ([`corner_km`]).
    Corner,
}

/// A landform a route's hop lands on, read from the neighbour's grid (reported only).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Site {
    /// The hop (from 1) whose neighbour holds it.
    pub hop: u32,
    pub name: &'static str,
    pub lat_deg: f64,
    pub lon_deg: f64,
    pub kind: SiteKind,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SiteKind {
    /// A north-south profile: the floor at the site and the highest ground on either side.
    Canyon,
    /// The height at the site against the highest ground near it and a ring around it.
    Peak,
}

/// One route of the journey bench: where it dives, the heading of its hops, and what its hops
/// are chosen to cross or land on (owner, 2026-11-25: geographic diversity, a cube corner, a
/// coastline, the Grand Canyon, the Andes and Mt Fuji).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct JourneyRoute {
    pub region: BenchRegion,
    pub yaw: f32,
    pub heading: &'static str,
    /// `(hop from 1, what it crosses)`, checked at run time (gated).
    pub crosses: &'static [(u32, Crossing)],
    pub site: Option<Site>,
    /// Whether its flight frames gate the run. Pangaea's are reported only (owner,
    /// 2026-11-25): its sand seas run near the interval at 2560 x 1440 and fail the uncapped
    /// rule whenever the display doesn't pace the run.
    pub flight_gated: bool,
    /// Time steps after the hops (M5 Task 5): each a press of the younger key to the next stop,
    /// held at full cover until the stop's region shows, its hold timed and gated as the hops'
    /// are. 0 for none.
    pub time_steps: u32,
}

/// The Alps east: M3's first journey route, now only the headless tests' (the tiny fixture).
pub const ALPS_ROUTE: JourneyRoute = JourneyRoute {
    region: JOURNEY_REGION,
    yaw: EAST_YAW,
    heading: "east",
    crosses: &[],
    site: None,
    flight_gated: true,
    time_steps: 0,
};

/// The routes, in the order a run flies them ([`JOURNEY_ORDER`]):
/// - **Andes** north from Aconcagua (32.65° S, 70.01° W; 6,040 m in the 1′ data), present day:
///   both hops stay over the range (35% and 43% of their inner fields above 3,000 m in the 1′
///   data, against 11% and 1% flying south).
/// - **Pangaea interior** north (a bench region): deep time, 250 Ma.
/// - **Grand Canyon** north from central Arizona, present day: the first hop's neighbour is
///   centred on the canyon at 36.1° N, 112.1° W (1′ data: floor about 1,030 m, rims 2,150 and
///   2,450 m).
/// - **Mt Fuji** west from the Pacific east of the Bōsō peninsula, present day: the first hop
///   flies from the sea over the Kantō coast onto Fuji (35.36° N, 138.73° E; 3,164 m in the 1′
///   data, the local high point), and the second lands 104–106 km from the cube corner at
///   35.26° N, 135° E (measured; render direction `(1, 1, −1) / √3`, with geo `(x, y, z)` = render
///   `(z, x, y)`), where the generator's lattice spans three cube faces.
/// - **Indus** north from Mohenjo-daro (27.33° N, 68.14° E) at the 2260 BCE cultural stop, then
///   [`TIME_STEPS_PER_LEG`] time steps younger through consecutive cultural stops, 1930 BCE to
///   630 BCE (M5 Task 5): each stop runs its own continental pass.
pub const JOURNEY_ROUTES: [JourneyRoute; 5] = [
    JourneyRoute {
        region: BenchRegion {
            name: "Andes",
            arg: RegionArg {
                lat_deg: -32.65,
                lon_deg: -70.01,
                years: 0.0,
            },
            pan_from_previous: false,
            flight_gated: true,
        },
        yaw: NORTH_YAW,
        heading: "north",
        crosses: &[],
        site: None,
        flight_gated: true,
        time_steps: 0,
    },
    JourneyRoute {
        region: BENCH_REGIONS[0],
        yaw: NORTH_YAW,
        heading: "north",
        crosses: &[],
        site: None,
        flight_gated: false,
        time_steps: 0,
    },
    JourneyRoute {
        region: BenchRegion {
            name: "Grand Canyon",
            arg: RegionArg {
                lat_deg: 33.85,
                lon_deg: -112.1,
                years: 0.0,
            },
            pan_from_previous: false,
            flight_gated: true,
        },
        yaw: NORTH_YAW,
        heading: "north",
        crosses: &[],
        site: Some(Site {
            hop: 1,
            name: "Grand Canyon",
            lat_deg: 36.1,
            lon_deg: -112.1,
            kind: SiteKind::Canyon,
        }),
        flight_gated: true,
        time_steps: 0,
    },
    JourneyRoute {
        region: BenchRegion {
            name: "Mt Fuji",
            arg: RegionArg {
                lat_deg: 35.36,
                lon_deg: 141.48,
                years: 0.0,
            },
            pan_from_previous: false,
            flight_gated: true,
        },
        yaw: WEST_YAW,
        heading: "west",
        crosses: &[(1, Crossing::Coast), (2, Crossing::Corner)],
        site: Some(Site {
            hop: 1,
            name: "Mt Fuji",
            lat_deg: 35.36,
            lon_deg: 138.73,
            kind: SiteKind::Peak,
        }),
        flight_gated: true,
        time_steps: 0,
    },
    JourneyRoute {
        region: BenchRegion {
            name: "Indus",
            arg: RegionArg {
                lat_deg: 27.33,
                lon_deg: 68.14,
                years: 4285.0,
            },
            pan_from_previous: false,
            flight_gated: true,
        },
        yaw: NORTH_YAW,
        heading: "north",
        crosses: &[],
        site: None,
        flight_gated: true,
        time_steps: TIME_STEPS_PER_LEG,
    },
];
/// The journeys of a run, by route: every route once, then the Andes again, so the memory
/// cycles compare the Andes with itself (about 8 minutes natively).
pub const JOURNEY_ORDER: [usize; 6] = [0, 1, 2, 3, 4, 0];

/// The great-circle distance (km) from an era-frame direction to the nearest corner of the
/// terrain's cube sphere (the render frame's `(±1, ±1, ±1) / √3`, `crate::cube`'s face planes).
pub fn corner_km(dir: RenderDir) -> f64 {
    let d = dir.0.normalize();
    let cos = (d.x.abs() + d.y.abs() + d.z.abs()) / 3f64.sqrt();
    cos.clamp(-1.0, 1.0).acos() * EARTH_RADIUS_M / 1000.0
}

/// The share of a grid's inner field above sea level.
pub fn land_share(grid: &RegionGrid) -> f32 {
    let h = grid.inner.elevation_m();
    h.iter().filter(|&&e| e > 0.0).count() as f32 / h.len().max(1) as f32
}

/// A route's check of one of its hops (the hop [`JourneyRoute::crosses`] names): `(pass, text)`.
/// A hop not measured fails.
pub fn crossing_check(c: Crossing, hop: &HopRecord) -> (bool, String) {
    match c {
        Crossing::Corner => match hop.centre {
            Some(centre) => {
                let km = corner_km(centre);
                (
                    km <= CORNER_REACH_KM,
                    format!(
                        "cube corner {km:.0} km from the neighbour's centre (<= {CORNER_REACH_KM:.0} km)"
                    ),
                )
            }
            None => (false, "cube corner: not measured".to_string()),
        },
        Crossing::Coast => match hop.land_share {
            Some(share) => {
                let (lo, hi) = COAST_LAND_SHARE;
                (
                    (lo..=hi).contains(&share),
                    format!(
                        "coast: land {:.0}% of the neighbour's inner field ({:.0}-{:.0}%)",
                        share * 100.0,
                        lo * 100.0,
                        hi * 100.0
                    ),
                )
            }
            None => (false, "coast: not measured".to_string()),
        },
    }
}

/// One route's flight outside the cloud, judged.
#[derive(Clone, Debug, PartialEq)]
pub struct RouteFlight {
    pub route: usize,
    pub frames: Vec<f32>,
    pub pacing: Pacing,
    pub pass: bool,
    /// Whether the verdict gates the run ([`JourneyRoute::flight_gated`]).
    pub gated: bool,
}

/// Judges each route's flight frames (`flight_ms`, the journey of each in `flight_cycle`) at
/// `fps`, all under one pacing for the run: the one `classify` finds for every flight frame
/// pooled. A heavy route whose own median sits near the interval in an uncapped run is judged
/// by the uncapped rule; classified alone, it would flip itself into the lenient paced rule.
pub fn judge_flight_by_route(
    config: &JourneyBenchConfig,
    flight_ms: &[f32],
    flight_cycle: &[u32],
    fps: u32,
    classify: impl Fn(&[f32]) -> Pacing,
) -> Vec<RouteFlight> {
    let pacing = classify(flight_ms);
    config
        .routes
        .iter()
        .enumerate()
        .map(|(r, route)| {
            let frames: Vec<f32> = flight_ms
                .iter()
                .zip(flight_cycle)
                .filter(|&(_, &c)| config.journeys[c as usize] == r)
                .map(|(&ms, _)| ms)
                .collect();
            RouteFlight {
                route: r,
                pass: passes(&frames, fps, pacing),
                frames,
                pacing,
                gated: route.flight_gated,
            }
        })
        .collect()
}

/// The flight gate over the routes' verdicts: every gated route passes (an ungated route's
/// verdict is reported only).
pub fn flight_by_route_passes(verdicts: &[RouteFlight]) -> bool {
    verdicts.iter().all(|v| v.pass || !v.gated)
}

/// A site read from the grid it lies in (`None` outside the inner field): the text of the
/// summary's site line.
pub fn read_site(site: &Site, grid: &RegionGrid, frame: &RegionFrame) -> Option<String> {
    let dir = geo_to_render(latlon_to_geo(site.lat_deg, site.lon_deg));
    let (x, z) = frame.dir_to_local(dir)?;
    let half = grid.inner.size_m / 2.0;
    if x.abs() > half || z.abs() > half {
        return None;
    }
    let h = |dx: f64, dz: f64| blended_height_m(grid, x + dx, z + dz);
    let at = h(0.0, 0.0);
    Some(match site.kind {
        SiteKind::Canyon => {
            // North-south through the site, 500 m steps: the floor within 3 km, the highest
            // ground 3-15 km to either side (`-z` is north).
            let steps = |from: i32, to: i32| (from..=to).map(|k| h(0.0, f64::from(k) * 500.0));
            let floor = steps(-6, 6).fold(f32::INFINITY, f32::min);
            let north = steps(-30, -6).fold(f32::NEG_INFINITY, f32::max);
            let south = steps(6, 30).fold(f32::NEG_INFINITY, f32::max);
            format!(
                "floor {floor:.0} m (at the site {at:.0} m), rims {north:.0} m north and {south:.0} m south within 15 km: {:.0} m deep",
                north.min(south) - floor
            )
        }
        SiteKind::Peak => {
            let ring = |r: f64| -> Vec<f32> {
                (0..36)
                    .map(|k| {
                        let a = f64::from(k).to_radians() * 10.0;
                        h(r * a.sin(), r * a.cos())
                    })
                    .collect()
            };
            let near = (1..=20)
                .flat_map(|r| ring(f64::from(r) * 500.0))
                .fold(at, f32::max);
            let around = ring(20_000.0);
            let mean = around.iter().sum::<f32>() / around.len() as f32;
            format!(
                "{at:.0} m at the site; the highest within 10 km {near:.0} m; the 20 km ring {mean:.0} m on average"
            )
        }
    })
}
