//! Pure railway geometry, tile decoding, bridge/approach fitting, urban beds, terrain cuts,
//! cable-car paths, and train route/model builders.
//!
//! No ECS, audio, landmark-model, or settlement dependencies: the shell supplies the region
//! grid, LOD settings, landmark crossing profiles, and `BuildConfig`, then spawns meshes and
//! runs train/cable-car traffic.

pub mod approaches;
pub mod bridge;
pub mod cable;
pub mod elevated;
pub mod historical;
pub mod mountain;
mod mouths;
pub mod piers;
mod ramps;
pub mod streetcars;
pub mod subway;
pub mod traffic;
pub mod urban;

use std::{
    collections::{BTreeMap, HashMap},
    io,
};

use bevy_asset::RenderAssetUsages;
use bevy_math::{DVec2, IVec2, Vec3};
use bevy_mesh::{Indices, Mesh, PrimitiveTopology};
pub use mountain::Cuts;
use timefly_core::deep_time::CalendarYear;
use timefly_core::geo::{geo_to_render, latlon_to_geo};
use timefly_core::hydrology::bankside;
use timefly_core::region::frame::FrameBasis;
use timefly_core::region::grid::RegionGrid;
use timefly_core::terrain::{LodSettings, curvature_drop_m, drawn_ground_m};
pub use timefly_core::transport::{MAX_TILE_BYTES, TILE_HEADER as HEADER, runs as active};
pub use timefly_core::works::{Clearance, RAIL_MAX_HALF_WIDTH as MAX_HALF_WIDTH, RailClearance};

/// Minimal Bevy math/mesh/transform prelude matching what moved submodules imported.
mod prelude {
    pub use bevy_math::*;
    pub use bevy_mesh::*;
    pub use bevy_transform::components::Transform;
}

pub const ZSTD_MAGIC: [u8; 4] = [0x28, 0xb5, 0x2f, 0xfd];
/// Largest raw tile in the pinned bake is 3,956,924 bytes.
pub const RADIUS: f64 = 6000.;
pub const TRAM_RADIUS: f64 = 2200.;
pub const RESERVE_RADIUS: f64 = 9000.;
const BALLAST_LIFT: f64 = 0.12;
const STREET_RAIL_LIFT: f64 = 0.32;
const DISTANCE_LIFT: f64 = 0.0004;

/// Constants and callbacks supplied by the shell so this crate stays free of
/// `timefly_landmarks` and `timefly_settlement` dependencies.
#[derive(Clone, Copy)]
pub struct BuildConfig {
    pub building_radius: f64,
    pub shore_height_m: f32,
    pub replaces_track: fn([f64; 2], [f64; 2], CalendarYear) -> bool,
}

// The ballast texture catches up to street rail height 500 m from the
// mesh centre. Taper the steel into its painted footprint by that point.
fn railhead_rise(distance: f64) -> f32 {
    (STREET_RAIL_LIFT - BALLAST_LIFT - distance * DISTANCE_LIFT).max(0.) as f32
}

/// A parsed 5° railway tile and its per-edge traffic class bytes.
pub struct Tile(pub Vec<u8>, pub Vec<u8>);

impl Tile {
    pub fn offset(&self, i: usize) -> usize {
        u32::from_le_bytes(self.0[4 * i..4 * i + 4].try_into().unwrap()) as usize
    }

    pub fn parse(bytes: Vec<u8>) -> io::Result<Self> {
        // A raw local bake always starts with a zero directory offset.
        let bytes = if bytes.starts_with(&ZSTD_MAGIC) {
            use std::io::Read;
            let mut decoder = ruzstd::decoding::StreamingDecoder::new_with_max_window_size(
                bytes.as_slice(),
                MAX_TILE_BYTES,
            )
            .map_err(io::Error::other)?;
            let mut raw = Vec::new();
            decoder
                .by_ref()
                .take(MAX_TILE_BYTES + 1)
                .read_to_end(&mut raw)?;
            if raw.len() as u64 > MAX_TILE_BYTES || !decoder.into_inner().is_empty() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "oversized railway tile or trailing frame data",
                ));
            }
            raw
        } else {
            bytes
        };
        let mut t = Self(bytes, Vec::new());
        if t.0.len() < HEADER
            || t.offset(0) != 0
            || t.offset(2500) != t.0.len() - HEADER
            || (0..2500)
                .any(|i| t.offset(i) > t.offset(i + 1) || !t.offset(i + 1).is_multiple_of(12))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "bad railway directory",
            ));
        }
        t.1 = traffic::classes(&t.0);
        Ok(t)
    }
}

#[derive(Clone, Copy)]
pub struct Cell {
    pub tile: usize,
    pub slot: usize,
    pub lon: f64,
    pub lat: f64,
}

impl Cell {
    /// The end (`[lat, lon]`) of a railway's tile edge `raw` whose coordinates start at byte `at`.
    fn point(&self, raw: &[u8; 12], at: usize) -> [f64; 2] {
        let word = |i: usize| f64::from(i16::from_le_bytes([raw[i], raw[i + 1]]));
        [self.lat + word(at + 2) * 1e-5, self.lon + word(at) * 1e-5]
    }
}

pub fn nearby(lat: f64, lon: f64, radius: f64) -> Vec<Cell> {
    // No mapped railways above 85 degrees. Pad the search by half an edge.
    if lat.abs() > 85. {
        return vec![];
    }
    let dy = radius / 110000.;
    let dx = dy / (lat.abs() + dy).to_radians().cos();
    let span = |p: f64, r: f64| {
        ((p - r - 0.05) * 10.).floor() as i32..=((p + r + 0.05) * 10.).floor() as i32
    };
    let mut result = vec![];
    for y in span(lat, dy) {
        for x in span(lon, dx) {
            let col = (x + 1800).rem_euclid(3600) as usize;
            let row = (y + 900) as usize;
            let tile = row / 50 * 72 + col / 50;
            result.push(Cell {
                tile,
                slot: row % 50 * 50 + col % 50,
                lon: x as f64 / 10.,
                lat: y as f64 / 10.,
            });
        }
    }
    result
}

/// Settlement generation and the rail stream must agree on which dated
/// landmarks need clearance beyond the footprint of their model.
pub fn carries_tracks(p: &timefly_core::landmarks::Placed) -> bool {
    matches!(
        p.entry.id.as_str(),
        "williamsburg-bridge"
            | "manhattan-bridge"
            | "hell-gate-bridge"
            | "sydney-harbour-bridge"
            | "forth-bridge"
            | "paris-pont-de-bir-hakeim"
            | "crossing-landwasser"
            | "crossing-victoria-falls"
            | "crossing-oresund"
            | "crossing-erasmus"
            | "crossing-dom-luis"
            | "long-bien-bridge"
            | "edmonton-high-level-bridge"
            | "crossing-old-yamuna"
            | "veresk-bridge"
            | "crossing-montreal-victoria"
            | "crossing-montreal-champlain"
            | "crossing-montreal-saint-laurent"
    ) && p.stage.state != timefly_core::landmarks::State::Begun
}

pub struct RailCrossing {
    pub site: timefly_core::landmarks::Placed,
    /// The height (m) the model stands at.
    pub base_m: f32,
    pub road: Option<Box<dyn Fn(f32) -> f32 + Send + Sync>>,
}

#[derive(Default)]
pub struct Build {
    pub crossings: Vec<RailCrossing>,
    pub clearance: RailClearance,
    pub edges: Vec<(DVec2, DVec2, Option<urban::Survey>, u8)>,
    /// Where the edges run into tunnels.
    pub mouths: Vec<mouths::Mouth>,
    pub routes: traffic::Networks<false>,
    pub trams: traffic::Networks<true>,
    pub decks: streetcars::Decks,
    pub tram_tracks: streetcars::Decks,
    pub cars: Vec<cable::Car>,
    pub profiles: Vec<bridge::Profile>,
    pub spans: Vec<urban::Span>,
    pub beds: urban::Beds,
    pub piers: HashMap<IVec2, piers::Group>,
    pub structures: bridge::Structure,
    pub cuts: Cuts,
    /// New York's elevated lines, where they are near.
    pub elevated: elevated::Lines,
    pub points: Vec<[f32; 3]>,
    pub uv: Vec<[f32; 2]>,
    pub indices: Vec<u32>,
}

/// A level span whose tracks run straight along its deck, in metres in the bridge's own frame.
struct Straight {
    id: &'static str,
    half: f64,
    /// Each direction's track from the middle; none where one track serves both.
    apart: f64,
    height: f32,
    /// How far off its track a surveyed line may lie.
    tolerance: f64,
}

const fn straight(
    id: &'static str,
    half: f64,
    apart: f64,
    height: f32,
    tolerance: f64,
) -> Straight {
    Straight {
        id,
        half,
        apart,
        height,
        tolerance,
    }
}

const STRAIGHT: [Straight; 9] = [
    // The model supplies its height, as its approaches are graded.
    straight("williamsburg-bridge", 1113., 2.2, 0., 8.),
    straight("forth-bridge", 1250., 2.4, 51., 14.),
    straight("paris-pont-de-bir-hakeim", 118.5, 2., 16., 12.),
    straight("crossing-victoria-falls", 101., 0., 128., 6.),
    // Porto's metro runs on the upper deck.
    straight("crossing-dom-luis", 197.5, 1.8, 60., 9.),
    // One track up the middle, over the river and both stone approaches.
    straight("long-bien-bridge", 929., 0., 12., 25.),
    // Two tracks over the girders, the road between them.
    straight("crossing-old-yamuna", 425., 2.2, 14., 25.),
    // One track over the arch.
    straight("veresk-bridge", 57.5, 0., 110., 6.),
    // Two single-track bridges side by side.
    straight("crossing-montreal-saint-laurent", 557., 3.8, 17., 9.),
];

/// The railway tiles store long straight chords. Bring each station onto the
/// actual curved span before building track triangles and train routes.
pub fn crossing_track(id: &str, x: f64, z: f64, direction: f64) -> Option<(f64, f32)> {
    // The next chord turns sharply along the face of the Landwasser
    // cliff. Continue along the tangent through the portal, then curve
    // back to the surveyed exit inside the rock.
    if id == "crossing-landwasser"
        && direction.abs() < 0.3
        && (60. ..=92.).contains(&x)
        && (7. ..=210.).contains(&z)
        && (x - 62. - 0.14 * (z - 9.)).abs() < 3.
    {
        let t = ((x - 62.) / 28.).clamp(0., 1.);
        return Some((10.9 + 23. * t + 174.1 * t * t * t, 65.));
    }
    // The south bank chord turns almost perpendicular at the last
    // surveyed vertex. Keep its shared section seated on the same rail.
    if id == "crossing-victoria-falls" && (99. ..101.).contains(&x) && z.abs() < 3. {
        return Some((0., 128.));
    }
    if direction.abs() < 0.6 {
        return None;
    }
    if let Some(span) = STRAIGHT.iter().find(|s| s.id == id) {
        let offset = span.apart * direction.signum();
        let on = x.abs() <= span.half && (z - offset).abs() < span.tolerance;
        return on.then_some((offset, span.height));
    }
    let (offset, height, tolerance) = match id {
        // These two are graded as well.
        "manhattan-bridge" if x.abs() <= 1044.5 => (z.clamp(-12., 12.), 0., 4.),
        "hell-gate-bridge" if x.abs() <= 450. => (z.clamp(-6., 6.), 0., 48.),
        "crossing-landwasser" if x.abs() <= 63. => (89. - (10000. - x * x).sqrt(), 65., 28.),
        "crossing-erasmus" if x.abs() < 375. => {
            // The tram survey cuts across the road in plan. Join it back to
            // the mapped tracks on land at each end of the two approach ramps.
            let taper = ((x.abs() - 335.) / 40.).clamp(0., 1.);
            let track = 2. * direction.signum();
            let ramp = ((-248. - x) / 153.).max((x - 287.) / 114.).max(0.);
            (track + (z - track) * taper, (16. - 11.3 * ramp) as f32, 60.)
        }
        // One track left on the top deck, already turning at either end.
        "edmonton-high-level-bridge" if x.abs() <= 388.5 => {
            let turning = ((x.abs() - 330.) / 40.).clamp(0., 1.);
            (z * turning, 47.5, 6.)
        }
        // Two tracks between the trusses, a road outside each.
        "crossing-montreal-victoria" if x.abs() <= 1007.9 => (
            2.3 * direction.signum(),
            timefly_core::landmarks::victoria_rail(x as f32),
            9.,
        ),
        // The trains of 2023 between the two roads.
        "crossing-montreal-champlain" => {
            let deck = timefly_core::landmarks::champlain_deck(x as f32)?;
            (
                f64::from(deck.z) + 2.2 * direction.signum(),
                deck.y + 0.15,
                14.,
            )
        }
        "crossing-oresund" if (-3540. ..=4270.).contains(&x) => {
            let road = timefly_core::landmarks::oresund_road(x as f32);
            (
                f64::from(road.z) + 2.2 * direction.signum(),
                road.y - 8.5,
                125.,
            )
        }
        _ => return None,
    };
    ((z - offset).abs() < tolerance).then_some((offset, height))
}

/// A decoded tile edge, relative to the eye: from `a` along `unit` for `length` metres.
struct Edge {
    a: DVec2,
    b: DVec2,
    unit: DVec2,
    length: f64,
    survey: Option<urban::Survey>,
    class: u8,
    /// Whether its line runs into a tunnel at its first end, and at its last.
    mouths: [bool; 2],
}

impl Edge {
    fn at(&self, along: f64) -> DVec2 {
        self.a + self.unit * along
    }

    /// How far the edge passes from the eye (the origin).
    fn distance_from_eye(&self) -> f64 {
        self.at((-self.a.dot(self.unit)).clamp(0., self.length))
            .length()
    }

    /// The stretch of the edge within `range` of the eye, in metres along it.
    fn within(&self, range: f64) -> Option<(f64, f64)> {
        let along = -self.a.dot(self.unit);
        let half = (range * range - self.at(along).length_squared()).sqrt();
        if !half.is_finite() {
            return None;
        }
        let (lo, hi) = ((along - half).max(0.), (along + half).min(self.length));
        (hi > lo).then_some((lo, hi))
    }

    /// The edge led along `line` (`[lat, lon]`) in place of its chord ([`bankside`]).
    fn led<'a>(
        &'a self,
        line: &[[f64; 2]],
        basis: &'a FrameBasis,
        center: DVec2,
    ) -> impl Iterator<Item = Self> + 'a {
        let points: Vec<DVec2> = line
            .iter()
            .filter_map(|&[lat, lon]| basis.dir_to_local(geo_to_render(latlon_to_geo(lat, lon))))
            .map(|(x, z)| DVec2::new(x, z) - center)
            .collect();
        let last = points.len().saturating_sub(2);
        (0..=last).filter_map(move |i| {
            let (&a, &b) = (points.get(i)?, points.get(i + 1)?);
            let length = a.distance(b);
            (length >= 0.1).then(|| Self {
                a,
                b,
                unit: (b - a) / length,
                length,
                survey: None,
                class: self.class,
                mouths: [self.mouths[0] && i == 0, self.mouths[1] && i == last],
            })
        })
    }
}

impl Build {
    #[allow(clippy::too_many_arguments)]
    pub fn collect<const TRAM: bool>(
        &mut self,
        grid: &RegionGrid,
        center: DVec2,
        year: CalendarYear,
        cell: Cell,
        data: &[u8],
        classes: &[u8],
        config: &BuildConfig,
    ) {
        let basis = grid.spec.frame().basis();
        for (index, raw) in data.as_chunks::<12>().0.iter().enumerate() {
            let class = classes.get(index).copied().unwrap_or(0);
            let Some(edge) = self.decode::<TRAM>(&basis, center, year, cell, raw, class, config)
            else {
                continue;
            };
            if !TRAM
                && edge.survey.is_none()
                && let Some(line) =
                    bankside::round(cell.point(raw, 0), cell.point(raw, 4), year.into())
            {
                for piece in edge.led(&line, &basis, center) {
                    self.lay_out::<TRAM>(center, year, &piece, config);
                }
                continue;
            }
            self.lay_out::<TRAM>(center, year, &edge, config);
        }
    }

    /// Reserves the ground of `edge` and queues what the eye sees of it for strips.
    fn lay_out<const TRAM: bool>(
        &mut self,
        center: DVec2,
        year: CalendarYear,
        edge: &Edge,
        config: &BuildConfig,
    ) {
        // Keep ground-level buildings clear of every non-tram rail line (and all dated or
        // surveyed lines) so tracks do not run through blocks without a survey box.
        let keeps_buildings_off = !TRAM || edge.survey.is_some() || year != CalendarYear::PRESENT;
        let radius = if keeps_buildings_off {
            config.building_radius
        } else {
            RESERVE_RADIUS
        };
        if edge.distance_from_eye() <= radius {
            approaches::reserve_track(
                &mut self.clearance,
                &self.crossings,
                edge.a + center,
                edge.b + center,
                year,
                TRAM,
                keeps_buildings_off,
            );
        }
        let range = if TRAM { TRAM_RADIUS } else { RADIUS };
        if let Some((lo, hi)) = edge.within(range) {
            self.emit_clear::<TRAM>(center, edge, lo, hi);
            self.mouths.extend(mouths::of(edge, lo, hi));
        }
    }

    /// One 12-byte tile edge in the region's frame (relative to `center`), if it runs in
    /// `year` and is long enough to draw: its ends fitted to landmark crossings and, for the
    /// present, its survey opened up over crossings below it.
    #[allow(clippy::too_many_arguments)]
    fn decode<const TRAM: bool>(
        &self,
        basis: &FrameBasis,
        center: DVec2,
        year: CalendarYear,
        cell: Cell,
        raw: &[u8; 12],
        class: u8,
        config: &BuildConfig,
    ) -> Option<Edge> {
        let word = |i: usize| u16::from_le_bytes([raw[i], raw[i + 1]]);
        if !active(word(8), word(10), year) {
            return None;
        }
        let (class, raised, mouths) = if TRAM {
            (class | streetcars::NETWORK, None, [false; 2])
        } else {
            let dated = urban::Survey::dated(class).filter(|_| word(8) != 0);
            let mouths = [traffic::MOUTH_FIRST, traffic::MOUTH_LAST].map(|m| class & m != 0);
            (class & !traffic::MARKS, dated, mouths)
        };
        let coord = |i| f64::from(word(i) as i16) * if TRAM { 5e-6 } else { 1e-5 };
        let geo = |i| [cell.lat + coord(i + 2), cell.lon + coord(i)];
        if !TRAM && (config.replaces_track)(geo(0), geo(4), year) {
            return None;
        }
        let point = |i| {
            let [lat, lon] = geo(i);
            let dir = geo_to_render(latlon_to_geo(lat, lon));
            basis
                .dir_to_local(dir)
                .map(|(x, z)| DVec2::new(x, z) - center)
        };
        let (a, b) = (point(0)?, point(4)?);
        if !TRAM && elevated::may_replace(class) {
            let (from, to) = (a + center, b + center);
            let mut near = self.crossings.iter();
            let bridge = near.any(|c| c.nearby(from, to, year, false));
            if self.elevated.replaces(from, to, bridge) {
                return None;
            }
        }
        let [a, b] = if TRAM {
            [a, b]
        } else {
            approaches::join(&self.crossings, center, a, b, year == CalendarYear::PRESENT)
        };
        let length = (b - a).length();
        if length < 0.1 {
            return None;
        }
        let survey = if TRAM {
            Some(urban::Survey::GROUND)
        } else if raised.is_some() {
            raised
        } else {
            let original = urban::Survey::decode(word(8), word(10), class);
            if year == CalendarYear::PRESENT {
                urban::Survey::adjust(original, Clearance::rail([geo(0), geo(4)], length))
            } else {
                original
            }
        };
        Some(Edge {
            a,
            b,
            unit: (b - a) / length,
            length,
            survey,
            class,
            mouths,
        })
    }

    /// Queues the part `lo..hi` (metres along `edge`) for a strip. Surface tracks stop at the
    /// airfield boundary: long spans are checked in 40 m pieces so rail tunnels never paint over
    /// a runway.
    fn emit_clear<const TRAM: bool>(&mut self, center: DVec2, edge: &Edge, lo: f64, hi: f64) {
        if self.clearance.airfields.is_empty() {
            self.emit::<TRAM>(edge, lo, hi);
            return;
        }
        let mut start = None;
        let parts = ((hi - lo) / 40.).ceil() as usize;
        for i in 0..parts {
            let x = lo + (hi - lo) * i as f64 / parts as f64;
            let y = lo + (hi - lo) * (i + 1) as f64 / parts as f64;
            let middle = center + edge.at((x + y) * 0.5);
            if self.clearance.airfields.iter().any(|r| r.reserve(middle)) {
                if let Some(begin) = start.take() {
                    self.emit::<TRAM>(edge, begin, x);
                }
            } else {
                start.get_or_insert(x);
            }
        }
        if let Some(begin) = start {
            self.emit::<TRAM>(edge, begin, hi);
        }
    }

    /// Queues `x..y` (metres along `edge`) for a strip, and as streetcar track.
    fn emit<const TRAM: bool>(&mut self, edge: &Edge, x: f64, y: f64) {
        let (a, b) = (edge.at(x), edge.at(y));
        if TRAM {
            let point = |p: DVec2| Vec3::new(p.x as f32, 0., p.y as f32);
            self.tram_tracks.add(point(a), point(b));
        }
        let survey = edge
            .survey
            .map(|s| s.clip(x / edge.length, y / edge.length));
        self.edges.push((a, b, survey, edge.class));
    }

    /// One frame's share of the track build: sample the edges' ground profiles, lay their strips,
    /// then place the urban spans' piers, each within a per-frame budget (single-threaded web
    /// builds too). Whether the build is finished.
    pub fn advance(
        &mut self,
        grid: &RegionGrid,
        settings: &LodSettings,
        center: DVec2,
        shore_height_m: f32,
    ) -> bool {
        if !self.edges.is_empty() {
            let mut sampled = 0;
            while let Some((a, b, survey, class)) = self.edges.pop() {
                let mut profile = bridge::Profile::sample(grid, center, a, b, survey);
                // Elevated trams occur in both exports. Keep the surveyed deck,
                // but let the streetcar dispatcher own the overlapping service.
                profile.class = if class == traffic::LIGHT_RAIL
                    && self
                        .tram_tracks
                        .height((a + b) * 0.5, (b - a).normalize_or_zero())
                        .is_some()
                {
                    0
                } else {
                    class
                };
                if survey.is_some_and(|s| s.level(0.).is_some()) {
                    // It has its height over the water already.
                    profile.samples.fill(None);
                }
                sampled += profile.panels() + 1;
                self.profiles.push(profile);
                if sampled >= 8192 && !self.edges.is_empty() {
                    return false;
                }
            }
            ramps::bank(&mut self.profiles);
            let drop_wet = bridge::connect(&mut self.profiles);
            let mut k = 0;
            self.profiles.retain(|_| {
                let keep = !drop_wet[k];
                k += 1;
                keep
            });
            mountain::grade(&mut self.profiles);
            let bores = mouths::sink(&mut self.profiles, &std::mem::take(&mut self.mouths));
            self.profiles.extend(bores.into_iter().map(|bore| {
                bore.profile(|a, b| bridge::Profile::sample(grid, center, a, b, None))
            }));
            bridge::prune_orphan_yard_edges(&mut self.profiles);
            // Profiles are popped from the end. Build surveyed decks before
            // laying streetcar rails, preserving order within each network.
            if self
                .profiles
                .iter()
                .any(|p| p.class & streetcars::NETWORK != 0)
            {
                self.profiles
                    .sort_by_key(|p| p.class & streetcars::NETWORK == 0);
            }
        }
        let limit = self.points.len() + 2048;
        while let Some(profile) = self.profiles.pop() {
            self.strip(grid, settings, center, profile, shore_height_m);
            if self.points.len() >= limit {
                return false;
            }
        }
        // Decide pier placement only after every crossing track has a final
        // height. Keep the extra mesh work bounded per frame on the web.
        for _ in 0..1024 {
            let Some(span) = self.spans.pop() else { break };
            if let Some(support) = self.structures.urban_span(span, &self.beds) {
                piers::group(&mut self.piers, center, support);
            }
        }
        if !self.spans.is_empty() {
            return false;
        }
        let ground = |p: DVec2| drawn_ground_m(grid, settings, p.x, p.y, 0);
        for _ in 0..256 {
            match self.next_bent(center, ground) {
                Some(Some(support)) => piers::group(&mut self.piers, center, support),
                Some(None) => {}
                None => break,
            }
        }
        let done = self.elevated.is_done();
        if done {
            self.routes.finish();
        }
        done
    }

    fn strip(
        &mut self,
        grid: &RegionGrid,
        settings: &LodSettings,
        center: DVec2,
        profile: bridge::Profile,
        shore_height_m: f32,
    ) {
        // The elevated lines' table has today's tracks for every year.
        let own = profile.survey.and_then(|s| s.deck);
        let year = own.map_or(grid.spec.snapshot.year(), |_| CalendarYear::PRESENT);
        let tram = profile.class & streetcars::NETWORK != 0;
        // A long chord can pass several bridges in the East River.
        // Test the individual station against all nearby spans.
        let candidates: Vec<usize> = (0..self.crossings.len())
            .filter(|&i| {
                self.crossings[i].nearby(profile.a + center, profile.b + center, year, tram)
            })
            .collect();
        let fine = !candidates.is_empty() || (tram && !self.decks.is_empty());
        let plan = StripPlan::new(&profile, year, fine);
        let base = self.points.len() as u32;
        let mut walk = Walk {
            contacts: Vec::with_capacity(plan.panels + 1),
            ..Walk::default()
        };
        let mut s = 0.;
        let mut index = 0;
        loop {
            let near = Near {
                grid,
                settings,
                center,
                crossings: &self.crossings,
                candidates: &candidates,
                decks: &self.decks,
                shore_height_m,
            };
            let st = station(&plan, &profile, &near, s, index);
            let section = self.lay(&plan, &st, s, base);
            if let Some(from) = walk.previous_rails {
                self.structures.railheads(from, section);
            }
            walk.previous_rails = Some(section);
            walk.contacts.push(section.contact());
            if index <= plan.panels && s >= plan.step * index as f64 {
                self.close_panel(&plan, &profile, &st, index, &mut walk, shore_height_m);
                index += 1;
            }
            if index > plan.panels {
                break;
            }
            s = next_station_s(&plan, &profile, &st, s, index, shore_height_m);
        }
        if let (true, Some(&end)) = (profile.sunk == mouths::Sunk::Bore, walk.contacts.last()) {
            self.routes.bury(profile.class, end);
        }
        if let Some(deck) = own {
            self.elevated.laid.insert(deck.piece, walk.contacts.clone());
        }
        self.finish_strip(
            walk.contacts,
            profile.class,
            profile.survey.unwrap_or(urban::Survey::GROUND).style,
        );
    }

    /// Lays a station's two rail points, and the quad back to the strip's previous station,
    /// returning the rails' section for the railheads and the traffic contact.
    fn lay(&mut self, plan: &StripPlan, st: &Station, s: f64, base: u32) -> bridge::RailSection {
        for (k, h) in st.heights.into_iter().enumerate() {
            let q = st.p + plan.side * (2. * k as f64 - 1.) * st.width;
            self.points.push([q.x as f32, h + st.lift, q.y as f32]);
            self.uv.push(track_uv(plan.monorail, plan.tram, k, s));
            if let (Some(uv), true) = (self.uv.last_mut(), plan.level) {
                // The same ballast, cut off where the next track's begins.
                uv[0] = 0.25 + (uv[0] - 0.25) * (st.width / 2.) as f32;
            }
        }
        let i = self.points.len() as u32 - 2;
        if i > base {
            self.indices.extend([i - 2, i - 1, i, i, i - 1, i + 1]);
        }
        // At level crossings the steel continues through the paving,
        // while the sleepers and gravel stay underneath it.
        let [left, right] = [i, i + 1].map(|idx| Vec3::from(self.points[idx as usize]));
        let ground_level =
            !plan.tram && plan.mapped.is_none() && st.deck.is_none() && st.shared.is_none();
        let steel = if ground_level {
            railhead_rise(st.dist)
        } else {
            0.
        };
        bridge::RailSection { left, right, steel }
    }

    /// Closes the panel ending at station `index` (the strip's first station only starts one).
    fn close_panel(
        &mut self,
        plan: &StripPlan,
        profile: &bridge::Profile,
        st: &Station,
        index: usize,
        walk: &mut Walk,
        shore_height_m: f32,
    ) {
        let here = Vec3::new(
            st.p.x as f32,
            (st.heights[0] + st.heights[1]) * 0.5 + st.lift,
            st.p.y as f32,
        );
        // How far a graded bed sits above (or below) the ground here.
        let delta = if st.shift == 0. || st.deck.is_some() {
            0.
        } else {
            here.y - st.lift - st.terrain
        };
        if let Some((prev, raised, prior)) = walk.last {
            let panel = Panel {
                prev,
                here,
                across: Vec3::new(plan.side.x as f32, 0., plan.side.y as f32),
                wet: profile.wet(index - 1) || profile.wet(index),
                index,
                raised,
                prior,
                delta,
            };
            self.support(plan, profile, st, &panel, walk, shore_height_m);
        }
        walk.shared_before = st.shared.is_some();
        walk.fitted_before = st.fitted.is_some();
        walk.last = Some((here, st.elevated, delta));
        walk.rise_before = st.rise;
    }

    /// What carries the track over a panel: a surveyed deck's span, a bridge span, or (for a
    /// panel on the ground) a cutting or low viaduct where the graded bed leaves the ground.
    fn support(
        &mut self,
        plan: &StripPlan,
        profile: &bridge::Profile,
        st: &Station,
        panel: &Panel,
        walk: &mut Walk,
        shore_height_m: f32,
    ) {
        if matches!(profile.class, 0 | traffic::LIGHT_RAIL)
            && plan.mapped.is_some_and(|v| !v.early && v.deck.is_none())
            && !plan.monorail
            && st.dist < TRAM_RADIUS + 20.
        {
            self.decks.add(panel.prev, panel.here);
        }
        let custom = st.fitted.is_some() || walk.fitted_before;
        let span = panel.raised || st.elevated || plan.mapped.is_some() || custom;
        let surveyed = plan
            .mapped
            .filter(|v| !custom && (!panel.wet || v.style != urban::Style::Earth));
        if let Some(v) = surveyed {
            self.spans.push(urban::Span {
                a: panel.prev,
                b: panel.here,
                side: panel.across,
                style: if plan.level {
                    elevated::style(walk.rise_before.min(st.rise))
                } else {
                    v.style
                },
                rails: v.deck.map_or([true; 2], |d| d.rails),
                bent: None,
                // The deck runs level over a dip, so its supports there are the taller.
                rise: [walk.rise_before, st.rise],
                // An early elevated railway stood on closely set columns.
                // The elevated lines' own decks stand on bents, which come after them.
                pier: v.style == urban::Style::Elevated || (panel.index % 3 == 1 && !plan.level),
            });
        } else if span && st.shared.is_none() && !walk.shared_before {
            self.bridge_span(plan, profile, st, panel, walk, shore_height_m);
        }
        if !span {
            self.earthwork(plan, profile, panel);
        }
        walk.supported = span;
        walk.wet_before = panel.wet;
    }

    /// A raised panel's own span: concrete under an elevated streetcar, else a bridge span with
    /// a pier where support begins, every fifth panel and at each shore.
    fn bridge_span(
        &mut self,
        plan: &StripPlan,
        profile: &bridge::Profile,
        st: &Station,
        panel: &Panel,
        walk: &Walk,
        shore_height_m: f32,
    ) {
        let end = span_ends(plan, profile, st, panel);
        let pier = pier_under(panel, walk);
        if plan.tram {
            self.spans.push(urban::Span {
                a: panel.prev,
                b: panel.here,
                side: panel.across,
                style: urban::Style::Concrete,
                rise: [shore_height_m; 2],
                pier,
                rails: [true; 2],
                bent: None,
            });
        } else {
            self.structures
                .span(panel.prev, panel.here, panel.across, panel.wet, pier, end);
        }
    }

    /// A cutting where the graded bed dips under the ground, or a low viaduct where it rises
    /// over it.
    fn earthwork(&mut self, plan: &StripPlan, profile: &bridge::Profile, panel: &Panel) {
        let (prior, delta) = (panel.prior, panel.delta);
        if profile.sunk != mouths::Sunk::No {
            self.structures
                .trench(&mut self.cuts, profile, panel, [-prior, -delta]);
            return;
        }
        if prior.min(delta) < -0.05 {
            self.structures.cutting(
                &mut self.cuts,
                panel.prev,
                panel.here,
                panel.across,
                [-prior, -delta],
            );
        } else if prior.max(delta) > 0.05 {
            self.structures.viaduct(
                panel.prev,
                panel.here,
                panel.across,
                [prior, delta],
                panel.index == 1 || prior <= 0.05 || panel.index % 4 == 1,
                panel.index == plan.panels || delta <= 0.05,
            );
        }
    }

    pub fn finish_strip(&mut self, points: Vec<Vec3>, class: u8, style: urban::Style) {
        // Traffic and clearance both follow the top of the steel, even when
        // the sleepers are buried in the road and only the heads are visible.
        for &[a, b] in points.array_windows() {
            self.beds.add_track(a, b, style);
        }
        if class != 0 {
            if class & streetcars::NETWORK != 0 {
                self.trams.add(class & !streetcars::NETWORK, points);
            } else {
                self.routes.add(class, points);
            }
        }
    }

    pub fn mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_NORMAL,
            vec![[0., 1., 0.]; self.points.len()],
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.points)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uv)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}

/// What stays the same along one strip: its ends and direction, its kind of track, any
/// surveyed raised deck, and how many panels it is laid in.
struct StripPlan {
    a: DVec2,
    delta: DVec2,
    length: f64,
    side: DVec2,
    tram: bool,
    monorail: bool,
    /// One of the elevated lines' decks, at a height of its own.
    level: bool,
    /// The survey's deck, unless it lies on the ground.
    mapped: Option<urban::Survey>,
    panels: usize,
    step: f64,
    year: CalendarYear,
}

impl StripPlan {
    /// `fine`: lay every sampled panel (near a landmark crossing, or a streetcar beside surveyed
    /// decks) rather than the coarser render panels.
    fn new(profile: &bridge::Profile, year: CalendarYear, fine: bool) -> Self {
        let delta = profile.b - profile.a;
        let length = delta.length();
        let panels = if fine {
            profile.panels()
        } else {
            profile.render_panels()
        };
        StripPlan {
            a: profile.a,
            delta,
            length,
            side: (delta / length).perp(),
            tram: profile.class & streetcars::NETWORK != 0,
            monorail: profile.survey.is_some_and(|v| {
                matches!(v.style, urban::Style::Monorail | urban::Style::Suspended)
            }),
            level: profile.survey.is_some_and(|v| v.level(0.).is_some()),
            mapped: profile.survey.filter(|v| v.style != urban::Style::Ground),
            panels,
            step: length / panels as f64,
            year,
        }
    }
}

/// What a station's heights depend on besides the profile: the grid/LOD settings, and the
/// landmark crossings and surveyed decks the track may be fitted to.
struct Near<'a> {
    grid: &'a RegionGrid,
    settings: &'a LodSettings,
    center: DVec2,
    crossings: &'a [RailCrossing],
    /// Indices into `crossings` of those near this strip.
    candidates: &'a [usize],
    decks: &'a streetcars::Decks,
    shore_height_m: f32,
}

/// One station of a strip: where the track runs, how wide, and its two rails' heights (before
/// `lift`).
struct Station {
    p: DVec2,
    dist: f64,
    width: f64,
    deck: Option<f32>,
    /// The graded bed's offset from the ground (0 where the strip isn't graded).
    shift: f32,
    /// A surveyed deck's rise above the ground.
    rise: f32,
    /// The deck height of a landmark crossing the station was fitted to.
    fitted: Option<f32>,
    /// The deck the rails sit on: `fitted`, or a surveyed streetcar deck.
    shared: Option<f32>,
    heights: [f32; 2],
    terrain: f32,
    elevated: bool,
    lift: f32,
}

/// What a strip carries from one station to the next.
#[derive(Default)]
struct Walk {
    /// The previous panel end: its centre point, whether it was elevated, and its bed offset.
    last: Option<(Vec3, bool, f32)>,
    shared_before: bool,
    fitted_before: bool,
    previous_rails: Option<bridge::RailSection>,
    contacts: Vec<Vec3>,
    supported: bool,
    wet_before: bool,
    /// How far the surveyed deck stood above the ground at the previous panel end.
    rise_before: f32,
}

/// One panel between two stations.
struct Panel {
    prev: Vec3,
    here: Vec3,
    across: Vec3,
    wet: bool,
    index: usize,
    /// Whether the panel's start was elevated.
    raised: bool,
    /// The bed offsets at its start and end.
    prior: f32,
    delta: f32,
}

/// The station `s` metres along the strip (station `index` of its panels).
fn station(
    plan: &StripPlan,
    profile: &bridge::Profile,
    near: &Near,
    s: f64,
    index: usize,
) -> Station {
    let unit = plan.delta / plan.length;
    let mut p = plan.a + plan.delta * (s / plan.length);
    let fitted = near
        .candidates
        .iter()
        .find_map(|&i| near.crossings[i].fit(p + near.center, unit, plan.year, plan.tram))
        .and_then(|(point, height)| {
            p = point - near.center;
            height
        });
    let dist = p.length();
    let lod = ((dist / near.settings.range_m(0)).log2().ceil() as u32).min(9);
    let level = plan.mapped.and_then(|v| v.level(s / plan.length));
    let deck = profile.deck(s, near.shore_height_m);
    let graded = plan.panels > 1 || profile.panels() == 1;
    let shift = if graded { profile.grade[index] } else { 0. };
    let rise = plan.mapped.map_or(0., |v| v.at(s / plan.length));
    let width = half_width(
        plan,
        profile.survey.is_some() || deck.is_some() || shift != 0.,
        dist,
    );
    let surface = if plan.tram {
        STREET_RAIL_LIFT
    } else {
        BALLAST_LIFT
    };
    // A deck has no ground to stand clear of from afar.
    let clear = if level.is_some() {
        0.
    } else {
        dist * DISTANCE_LIFT
    };
    let lift = (surface + clear - curvature_drop_m(dist)) as f32;
    let ground = [-1., 1.].map(|sign| {
        let q = p + plan.side * sign * width + near.center;
        drawn_ground_m(near.grid, near.settings, q.x, q.y, lod)
    });
    let terrain = (ground[0] + ground[1]) * 0.5;
    // Span surveyed concrete, steel, and stone viaducts level between their abutment ends
    // instead of draping them down into steep coastal valleys.
    let rise = match plan.mapped {
        _ if level.is_some() => level.unwrap_or_default() - terrain,
        Some(v)
            if rise > 0.
                && plan.panels > 1
                && matches!(
                    v.style,
                    urban::Style::Concrete
                        | urban::Style::Steel
                        | urban::Style::Brick
                        | urban::Style::Elevated
                ) =>
        {
            let t = (s / plan.length).clamp(0., 1.) as f32;
            let g0 = profile.ground[0] + v.at(0.);
            let g1 = profile.ground[plan.panels] + v.at(1.);
            let chord = g0 + (g1 - g0) * t;
            (terrain + rise).max(chord) - terrain
        }
        _ => rise,
    };
    let (mut heights, elevated) = settle_heights(ground, terrain, rise, shift, deck, || {
        profile.ground[index] + shift
    });
    if let Some(level) = level {
        heights = [level; 2];
    }
    // A surveyed tram viaduct already has a bed and supports. Lay the
    // street rails on it, following the actual ramp and water clearance.
    let shared = if plan.tram && fitted.is_none() {
        near.decks.height(p, unit)
    } else {
        fitted
    };
    if let Some(h) = shared {
        heights = [h + 0.04 - lift; 2];
    }
    Station {
        p,
        dist,
        width,
        deck,
        shift,
        rise,
        fitted,
        shared,
        heights,
        terrain,
        elevated,
        lift,
    }
}

/// The half width of the track bed: narrow for a monorail beam or street rails, standard where
/// the track is surveyed, decked or graded (`fixed`), else widening with distance so far
/// tracks stay visible.
fn half_width(plan: &StripPlan, fixed: bool, dist: f64) -> f64 {
    if plan.monorail {
        0.44
    } else if plan.level {
        // The tracks on one deck lie closer than their beds are wide.
        1.76
    } else if plan.tram {
        1.2
    } else if fixed {
        2.
    } else {
        (2. + dist / 1800.).min(MAX_HALF_WIDTH)
    }
}

/// The two rails' heights at a station from the ground under each (`heights`, `terrain` their
/// mean): raised by a surveyed deck's `rise`, blended toward the graded `bed` by its `shift`,
/// and lifted onto a bridge `deck` that stands clear of the ground. Whether the track is
/// elevated on that deck.
fn settle_heights(
    mut heights: [f32; 2],
    terrain: f32,
    rise: f32,
    shift: f32,
    deck: Option<f32>,
    bed: impl FnOnce() -> f32,
) -> ([f32; 2], bool) {
    if rise > 0. {
        heights = [terrain + rise; 2];
    }
    if shift != 0. && deck.is_none() {
        let bed = bed();
        let blend = (shift.abs() / 1.5).min(1.);
        heights = heights.map(|h| h + (bed - h) * blend);
    }
    let elevated = deck.is_some_and(|h| h > heights[0].min(heights[1]) + 0.15);
    if let Some(h) = deck.filter(|_| elevated) {
        heights = [h.max(heights[0]).max(heights[1]); 2];
    }
    (heights, elevated)
}

/// How far along the strip its next station falls: the next panel end where panels are laid
/// one by one (graded, single-panel or decked), else closer in near the eye, 2 to 70 m apart.
fn next_station_s(
    plan: &StripPlan,
    profile: &bridge::Profile,
    st: &Station,
    s: f64,
    index: usize,
    shore_height_m: f32,
) -> f64 {
    let next = plan.step * index as f64;
    let stepped = plan.panels > 1 || profile.panels() == 1;
    if stepped || st.deck.is_some() || profile.deck(next, shore_height_m).is_some() {
        next
    } else {
        (s + (st.dist * 0.021).clamp(2., 70.)).min(next)
    }
}

/// Whether a bridge's run ends at `panel`: at the strip's last panel, off an elevated station,
/// or where a wet panel's water is not the profile's.
fn span_ends(plan: &StripPlan, profile: &bridge::Profile, st: &Station, panel: &Panel) -> bool {
    (panel.index == plan.panels && !(panel.wet && profile.connected_wet_end))
        || !st.elevated
        || (panel.wet && !profile.wet(panel.index))
}

/// Whether a pier stands under `panel`: where support begins, every fifth panel and at each
/// shore.
fn pier_under(panel: &Panel, walk: &Walk) -> bool {
    !walk.supported || panel.index % 5 == 1 || panel.wet != walk.wet_before
}

pub fn track_uv(monorail: bool, tram: bool, side: usize, distance: f64) -> [f32; 2] {
    if monorail {
        // Sample the plain metal stripe in the ballast half across the guideway.
        return [0.68 * 0.5, 0.];
    }
    let offset = if tram { 128. } else { 0. };
    [
        (offset + 0.5 + 127. * side as f32) / 256.,
        (distance / 0.65) as f32,
    ]
}

/// Raw mip-mapped RGBA8 sRGB texture bytes for the track atlas (256 × 16, 9 mip levels).
pub struct TrackAtlas {
    pub width: u32,
    pub height: u32,
    pub mip_level_count: u32,
    pub data: Vec<u8>,
}

// Left half is 4 m of ballast, right half is 2.4 m of street paving.
// Repeat once per sleeper. Average the mips so
// distant track reads as a single corridor without flickering ties.
pub fn track_atlas() -> TrackAtlas {
    let mut data = Vec::new();
    for y in 0..16 {
        for x in 0i32..256 {
            let d = (2 * (x % 128) - 127).abs();
            let rgb = if x >= 128 {
                match d {
                    73..=81 => [194, 191, 180],
                    65..=72 => [45, 43, 41],
                    _ => [112, 110, 105],
                }
            } else if (43..=49).contains(&d) {
                [173, 169, 159]
            } else if d < 84 && (5..11).contains(&y) {
                [74, 58, 44]
            } else {
                let v = 88 + ((x * 73 + y * 29 + x * y * 7) % 33) as u8;
                [v, v - 5, v - 12]
            };
            data.extend(rgb);
            data.push(255);
        }
    }
    let mut mip_level_count = 1u32;
    let (mut w, mut h, mut offset) = (256usize, 16usize, 0usize);
    while w > 1 {
        let next = data.len();
        for y in 0..(h / 2).max(1) {
            for x in 0..w / 2 {
                for c in 0..4 {
                    let i = offset + 4 * (2 * y * w + 2 * x) + c;
                    let j = if h > 1 { i + 4 * w } else { i };
                    let sum = [i, i + 4, j, j + 4]
                        .map(|k| u16::from(data[k]))
                        .iter()
                        .sum::<u16>();
                    data.push((sum / 4) as u8);
                }
            }
        }
        offset = next;
        w /= 2;
        h = (h / 2).max(1);
        mip_level_count += 1;
    }
    TrackAtlas {
        width: 256,
        height: 16,
        mip_level_count,
        data,
    }
}

#[cfg(test)]
mod newer_tiles_tests;
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surveyed_railways_follow_custom_decks() {
        assert_eq!(
            crossing_track("long-bien-bridge", 900., 9., -1.),
            Some((0., 12.))
        );
        assert_eq!(
            crossing_track("veresk-bridge", -50., 0.4, 1.),
            Some((0., 110.))
        );
        // Montreal's trains climb with their bridges, and keep between the roads.
        let [(z, y), (_, bank)] =
            [0., -1000.].map(|x| crossing_track("crossing-montreal-victoria", x, 1., 1.).unwrap());
        assert!((z, y) == (2.3, 19.4) && bank < 12.5);
        let (z, y) = crossing_track("crossing-montreal-champlain", 594., -54., 1.).unwrap();
        assert!((z + 54.3).abs() < 0.01 && (y - 42.15).abs() < 0.01);
        assert!(crossing_track("crossing-montreal-champlain", 594., 5., 1.).is_none());
        assert!(crossing_track("crossing-montreal-champlain", 1700., 0., 1.).is_none());
        // Edmonton's one track keeps to the middle of its deck, then turns off either end.
        assert_eq!(
            crossing_track("edmonton-high-level-bridge", 100., 2., 1.),
            Some((0., 47.5))
        );
        assert_eq!(
            crossing_track("edmonton-high-level-bridge", -380., 4.6, 1.),
            Some((4.6, 47.5))
        );
        // The line's lower loop passes the bridge's foot.
        assert!(crossing_track("veresk-bridge", -57., -80., 0.98).is_none());
        assert_eq!(
            crossing_track("crossing-dom-luis", 0., 3., -1.),
            Some((-1.8, 60.))
        );
        assert_eq!(
            crossing_track("crossing-erasmus", -204., 52., 1.),
            Some((2., 16.))
        );
        assert_eq!(
            crossing_track("crossing-landwasser", 0., 10., -1.),
            Some((-11., 65.))
        );
        assert_eq!(
            crossing_track("crossing-victoria-falls", 0., 1., 1.),
            Some((0., 128.))
        );
        assert_eq!(
            crossing_track("crossing-oresund", 0., 22., 1.),
            Some((2.2, 58.5))
        );
        assert_eq!(
            crossing_track("crossing-oresund", 4270., -384., -1.)
                .unwrap()
                .1,
            4.5
        );
        assert_eq!(
            crossing_track("crossing-landwasser", 62., 9., 0.14),
            Some((10.9, 65.))
        );
        assert!(crossing_track("crossing-landwasser", 34., 9., 0.1).is_none());
        assert!(crossing_track("crossing-oresund", 0., 300., 1.).is_none());
    }

    #[test]
    fn compressed_tiles_preserve_edges_and_validate_the_frame_and_directory() {
        let compress = |bytes: &[u8]| {
            ruzstd::encoding::compress_to_vec(bytes, ruzstd::encoding::CompressionLevel::Fastest)
        };
        let mut raw = vec![0; HEADER + 12];
        raw[HEADER - 4] = 12;
        raw[HEADER + 8..HEADER + 10].copy_from_slice(&1880_u16.to_le_bytes());
        let mut frame = compress(&raw);
        assert_eq!(Tile::parse(frame.clone()).unwrap().0, raw);
        assert!(Tile::parse(frame[..frame.len() - 1].to_vec()).is_err());
        frame.push(0);
        assert!(Tile::parse(frame).is_err());
        raw[4] = 1;
        assert!(Tile::parse(compress(&raw)).is_err());
    }

    #[test]
    fn rejects_oversized_frames_even_with_a_valid_directory() {
        let body = ((MAX_TILE_BYTES as usize - HEADER) / 12 + 1) * 12;
        let mut raw = vec![0; HEADER + body];
        raw[HEADER - 4..HEADER].copy_from_slice(&(body as u32).to_le_bytes());
        let frame = ruzstd::encoding::compress_to_vec(
            raw.as_slice(),
            ruzstd::encoding::CompressionLevel::Fastest,
        );
        assert!(Tile::parse(frame).is_err());
    }

    #[test]
    fn track_atlas_keeps_the_monorail_on_metal_and_trams_on_paving() {
        let atlas = track_atlas();
        for side in 0..2 {
            let [u, v] = track_uv(true, false, side, 12.);
            assert_eq!(v, 0.);
            let i = (u * 256.) as usize * 4;
            assert_eq!(atlas.data[i..i + 3], [173, 169, 159]);
            assert!(track_uv(false, false, side, 0.)[0] < 0.5);
            assert!(track_uv(false, true, side, 0.)[0] > 0.5);
        }
    }

    #[test]
    fn validates_directory_and_mip_chain() {
        assert!(Tile::parse(vec![0; HEADER - 1]).is_err());
        let mut bytes = vec![0; HEADER + 12];
        bytes[HEADER - 4] = 12;
        assert!(Tile::parse(bytes.clone()).is_ok());
        bytes[4] = 1;
        assert!(Tile::parse(bytes).is_err());
        let atlas = track_atlas();
        assert_eq!(atlas.mip_level_count, 9);
        assert_eq!(
            atlas.data.len(),
            4 * (4096 + 1024 + 256 + 64 + 16 + 8 + 4 + 2 + 1)
        );
    }

    #[test]
    fn road_columns_check_every_rendered_strip_even_without_service() {
        for (class, style, height) in [
            (0, urban::Style::Ground, 0.),
            (1, urban::Style::Ground, 0.),
            (streetcars::NETWORK | 1, urban::Style::Ground, 0.3),
            (traffic::SUBWAY, urban::Style::Steel, 8.),
            (traffic::SUSPENDED, urban::Style::Suspended, 14.),
        ] {
            let mut build = Build::default();
            build.beds.center = DVec2::new(400., -800.);
            let points = vec![Vec3::new(129., height, -10.), Vec3::new(129., height, 10.)];
            build.finish_strip(points, class, style);
            // The shaft is in the adjacent bin and reaches 11 m, high enough
            // to touch a suspended car even though its beam is above the road.
            let column = |y| {
                build
                    .beds
                    .overlaps_box(Vec3::new(527., y, -800.), Vec3::new(1., 5., 1.), 0.)
            };
            assert!(column(6.), "missed {style:?} class {class}");
            assert!(!column(30.));
            assert!(!column(-10.));
        }
    }

    /// The build of one track at Present, from (`lat`, `lon`) to `to` degrees north and east of it, in
    /// a dry region about its start.
    fn one_track(lat: f64, lon: f64, to: [f64; 2]) -> (RegionGrid, Build) {
        use timefly_core::region::grid::{Field, RegionSpec};
        let spec = RegionSpec {
            inner_res: 3,
            apron_res: 3,
            ..RegionSpec::new(
                geo_to_render(latlon_to_geo(lat, lon)),
                CalendarYear::PRESENT.age(),
                1,
            )
        };
        let field = Field::dry(3, 30_000., vec![75.; 9], vec![[0; 4]; 9]);
        let grid = RegionGrid {
            spec,
            inner: field.clone(),
            apron: field,
            boulders: Default::default(),
        };
        // Start and end years 0: always active.
        let mut raw = [0u8; 12];
        let coord = |degrees: f64| ((degrees * 1e5).round() as i16).to_le_bytes();
        raw[4..6].copy_from_slice(&coord(to[1]));
        raw[6..8].copy_from_slice(&coord(to[0]));
        let mut build = Build::default();
        let config = BuildConfig {
            building_radius: 1000.,
            shore_height_m: 0.,
            replaces_track: |_, _, _| false,
        };
        let cell = Cell {
            tile: 0,
            slot: 0,
            lon,
            lat,
        };
        let year = CalendarYear::PRESENT;
        build.collect::<false>(&grid, DVec2::ZERO, year, cell, &raw, &[0], &config);
        (grid, build)
    }

    #[test]
    fn a_riverfront_track_rounds_the_bend_on_its_bank() {
        // The French Quarter's, whose chord cuts across the Mississippi.
        let (_, build) = one_track(29.95306, -90.06319, [0.0084, 0.00768]);
        let (first, last) = (build.edges[0], build.edges[build.edges.len() - 1]);
        assert!(build.edges.len() > 20, "{} pieces", build.edges.len());
        assert!(
            build
                .edges
                .windows(2)
                .all(|w| w[0].1.distance(w[1].0) < 1e-6)
        );
        let middle = first.0.midpoint(last.1);
        let off = |e: &(DVec2, DVec2, Option<urban::Survey>, u8)| e.0.distance(middle);
        assert!(build.edges.iter().all(|e| off(e) > 100.));
        // On the other side of town it is one straight track.
        let (_, inland) = one_track(29.99306, -90.06319, [0.0084, 0.00768]);
        assert_eq!(inland.edges.len(), 1);
    }

    #[test]
    fn non_tram_present_day_tracks_reserve_building_clearance() {
        // About 160 m of track, going east.
        let (grid, build) = one_track(43.645, -79.38, [0., 0.002]);
        let mid = grid
            .spec
            .frame()
            .basis()
            .dir_to_local(geo_to_render(latlon_to_geo(43.645, -79.379)))
            .unwrap();
        assert!(
            build
                .clearance
                .overlaps_footprint([mid.0, mid.1], [4., 4.], 0.),
            "present-day non-tram rail must keep ground buildings clear even without survey box"
        );
    }

    #[test]
    fn span_ends_tracks_last_panel_elevation_and_water() {
        let plan = StripPlan {
            a: DVec2::ZERO,
            delta: DVec2::new(40., 0.),
            length: 40.,
            side: DVec2::Y,
            tram: false,
            monorail: false,
            level: false,
            mapped: None,
            panels: 4,
            step: 10.,
            year: CalendarYear(2026),
        };
        let mut profile = bridge::Profile {
            survey: None,
            class: 0,
            a: DVec2::ZERO,
            b: DVec2::new(40., 0.),
            samples: vec![
                None,
                None,
                Some(bridge::Level {
                    water: 0.,
                    distance: 0.,
                }),
                Some(bridge::Level {
                    water: 0.,
                    distance: 10.,
                }),
                Some(bridge::Level {
                    water: 0.,
                    distance: 0.,
                }),
            ],
            ground: vec![0.; 5],
            grade: vec![0.; 5],
            step: 10.,
            connected_wet_end: false,
            sunk: mouths::Sunk::No,
            open: Vec::new(),
        };
        let station = |elevated| Station {
            p: DVec2::ZERO,
            dist: 0.,
            width: 2.,
            deck: None,
            shift: 0.,
            rise: 0.,
            fitted: None,
            shared: None,
            heights: [0.; 2],
            terrain: 0.,
            elevated,
            lift: 0.,
        };
        let panel = |index, wet| Panel {
            prev: Vec3::ZERO,
            here: Vec3::X * 10.,
            across: Vec3::Z,
            wet,
            index,
            raised: false,
            prior: 0.,
            delta: 0.,
        };
        assert!(!span_ends(
            &plan,
            &profile,
            &station(true),
            &panel(1, false)
        ));
        assert!(span_ends(
            &plan,
            &profile,
            &station(false),
            &panel(1, false)
        ));
        assert!(!span_ends(&plan, &profile, &station(true), &panel(2, true)));
        assert!(span_ends(&plan, &profile, &station(true), &panel(3, true)));
        assert!(span_ends(&plan, &profile, &station(true), &panel(4, false)));
        assert!(span_ends(&plan, &profile, &station(true), &panel(4, true)));
        profile.connected_wet_end = true;
        assert!(!span_ends(&plan, &profile, &station(true), &panel(4, true)));
    }

    mod properties {
        use super::*;
        use proptest::prelude::*;

        proptest! {
            #[test]
            fn tile_parse_never_panics_on_arbitrary_bytes(
                zstd_prefix in any::<bool>(),
                body in prop::collection::vec(any::<u8>(), 0..512),
            ) {
                let mut bytes = if zstd_prefix { ZSTD_MAGIC.to_vec() } else { Vec::new() };
                bytes.extend(body);
                let _ = Tile::parse(bytes);
            }

            #[test]
            fn tile_parse_round_trips_valid_directories_and_rejects_corrupted_ones(
                gaps in prop::collection::vec(0u32..4, 2500),
                corrupt_slot in 0usize..2500,
                corrupt_kind in 0u8..4,
            ) {
                let mut offsets = Vec::with_capacity(2501);
                let mut cur = 0u32;
                offsets.push(0);
                for g in gaps {
                    cur += g * 12;
                    offsets.push(cur);
                }
                let mut bytes = Vec::with_capacity(HEADER + cur as usize);
                for &o in &offsets {
                    bytes.extend_from_slice(&o.to_le_bytes());
                }
                bytes.resize(HEADER + cur as usize, 0);
                let parsed = Tile::parse(bytes.clone()).expect("valid directory");
                for (i, &o) in offsets.iter().enumerate() {
                    prop_assert_eq!(parsed.offset(i), o as usize);
                }

                // Corrupt one rule at a time and confirm rejection.
                let mut bad = bytes;
                match corrupt_kind {
                    0 => bad[0..4].copy_from_slice(&12u32.to_le_bytes()), // offset(0) != 0
                    1 => {
                        let wrong = cur.wrapping_add(12);
                        bad[2500 * 4..2501 * 4].copy_from_slice(&wrong.to_le_bytes());
                    }
                    2 => {
                        // Break mod-12 alignment.
                        let slot = (corrupt_slot % 2499) + 1;
                        let val = offsets[slot] + 1;
                        bad[slot * 4..(slot + 1) * 4].copy_from_slice(&val.to_le_bytes());
                    }
                    _ => {
                        // Break monotonicity or payload length.
                        bad.push(0);
                    }
                }
                prop_assert!(Tile::parse(bad).is_err());
            }
        }
    }
}
