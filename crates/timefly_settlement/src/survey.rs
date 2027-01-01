//! Stream building and road packs intersecting a settlement tile. Placement and planting read
//! the same roof triangles the renderer uses, including the gaps around courtyard wings.
use std::{
    collections::HashMap,
    io::{self, Read},
    sync::Arc,
};

use crate::prelude::*;
use serde::Deserialize;
use timefly_core::cell_map::CellMap;
use timefly_core::deep_time::{YearCe, YearsBp};
use timefly_core::geo::{geo_to_latlon, geo_to_render, latlon_to_geo, render_to_geo};
use timefly_core::region::frame::FrameBasis;
use timefly_core::region::grid::RegionGrid;
use timefly_core::settlement::Tier;
use timefly_core::settlement::chimneys::{self, HOUSE_M2, HOUSE_TOP_M};
use timefly_core::settlement::city::survey::{
    MAPPED_CELL_M, MAPPED_SUPPORT_M, MappedBlocks, SurveyGround, nearby_frames, nearby_road_frames,
};
use timefly_core::settlement::coverage::family_at;
use timefly_core::settlement::europe;
use timefly_core::settlement::sites::drawn_water;
use timefly_core::settlement::styles::style_at;
use timefly_core::terrain::{blended_water, drawn_ground_m, river_taps_near};

use crate::industry::PIER_SHORE;
use crate::meshes::SurveyWalls;
use crate::reach::SITE_REACH_M;
use crate::tile_types::{SettlementSource, SettlementTileKey};
use timefly_core::flight::obstacles::{Obstacle, SlabBottom};
use timefly_geom::Builder;

mod attic;
mod corrections;
mod home;
pub use home::Alone;
pub mod modern;
#[cfg(test)]
mod newer_packs_tests;
#[cfg(test)]
mod step_tests;

type Rings = Vec<Vec<[i32; 2]>>;
#[derive(Deserialize)]
struct Row {
    id: u64,
    start: f64,
    end: f64,
    lon: i32,
    lat: i32,
    polygons: Vec<Rings>,
    caps: Vec<Vec<[usize; 3]>>,
    height: f32,
    min_height: f32,
    form: u8,
    _source: u32,
    part: u8,
    width: f64,
    length: f64,
    #[serde(default)]
    roof_shape: u8,
    #[serde(default)]
    roof_height: f32,
    #[serde(default)]
    inactive: u8,
    #[serde(default)]
    group: u64,
    #[serde(default)]
    style_only: bool,
}

impl Row {
    /// The largest of its polygons' areas, courtyards included.
    fn area_m2(&self) -> f64 {
        // Local offsets in units of 1e-7 degrees.
        let unit_m = timefly_core::region::frame::EARTH_RADIUS_M * 1e-7_f64.to_radians();
        let east = (f64::from(self.lat) * 1e-7).to_radians().cos();
        let outer = self.polygons.iter().filter_map(|rings| rings.first());
        let twice = |ring: &Vec<[i32; 2]>| {
            let next = ring.iter().cycle().skip(1);
            let cross = ring.iter().zip(next).map(|(p, q)| {
                f64::from(p[0]) * f64::from(q[1]) - f64::from(q[0]) * f64::from(p[1])
            });
            cross.sum::<f64>().abs()
        };
        outer.map(twice).fold(0., f64::max) * 0.5 * unit_m * unit_m * east
    }

    fn top(&self, form: u8) -> f32 {
        if self.height > self.min_height {
            return self.height;
        }
        let fallback = match form {
            // Ordinary footprints without a height or floor count used to
            // form a continuous 5 m shelf. Keep stacked parts aligned.
            0 if self.part == 0 && self.min_height == 0. => {
                if let Some(height_m) = corrections::old_paris_m(self) {
                    return height_m;
                }
                if since(self, BROAD_FROM_CE) && self.area_m2() >= BROAD_M2 {
                    return BROAD_HEIGHT_M;
                }
                let seed = (self.id ^ (self.id >> 32)) as u32;
                4. + 2. * timefly_core::settlement::sites::seed_unit_at(seed, 0, 0) as f32
            }
            9 => 4.,
            10 | 16 => 7.,
            11 => 11.,
            12 => 8.,
            1 => 2.,
            2 => 3.,
            3 => 3.4,
            4 => 17.,
            5 => 12.,
            6 => 8.,
            _ => 5.,
        };
        self.min_height + fallback
    }
}

pub const FRAMES_PER_PACK: usize = 32;
type CachedRows<T> = std::sync::OnceLock<io::Result<Vec<T>>>;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct FrameFailure {
    pub pack: Arc<str>,
    pub index: usize,
    pub reason: String,
}

pub struct Frame {
    pub bounds: Option<[f64; 6]>,
    pack: Arc<str>,
    index: usize,
    roads: CachedRows<crate::roads::Road>,
    modern: CachedRows<modern::Wing>,
    streets:
        std::sync::OnceLock<io::Result<timefly_core::settlement::city::street_detail::FrameDetail>>,
    golf: CachedRows<timefly_core::settlement::city::golf::Course>,
    power: CachedRows<timefly_core::settlement::power::Run>,
    compressed: Vec<u8>,
    decoded: CachedRows<Row>,
}

/// A frame as it crosses to the worker, which decodes it itself.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct FrameParts {
    pack: Arc<str>,
    index: usize,
    bounds: Option<[f64; 6]>,
    compressed: Vec<u8>,
}

impl Frame {
    pub fn parts(&self) -> FrameParts {
        FrameParts {
            pack: self.pack.clone(),
            index: self.index,
            bounds: self.bounds,
            compressed: self.compressed.clone(),
        }
    }

    pub fn from_parts(parts: FrameParts) -> Frame {
        let FrameParts {
            pack,
            index,
            bounds,
            compressed,
        } = parts;
        Frame {
            pack,
            index,
            bounds,
            compressed,
            decoded: default(),
            roads: default(),
            modern: default(),
            streets: default(),
            golf: default(),
            power: default(),
        }
    }

    fn failure(&self, error: &io::Error) -> FrameFailure {
        FrameFailure {
            pack: self.pack.clone(),
            index: self.index,
            reason: error.to_string(),
        }
    }

    fn rows(&self) -> Result<&[Row], &io::Error> {
        self.decoded
            .get_or_init(|| {
                let mut rows = serde_json::from_slice::<Vec<Row>>(&self.inflate()?)?;
                for row in &mut rows {
                    row.validate()?;
                    corrections::correct(row);
                }
                Ok(rows)
            })
            .as_deref()
    }

    pub fn road_rows(&self) -> Result<&[crate::roads::Road], &io::Error> {
        self.roads
            .get_or_init(|| crate::roads::decode(&self.inflate()?))
            .as_deref()
    }
    /// A street pack frame's detail ([`Layer::ModernStreetDetails`]).
    pub fn street_detail(
        &self,
    ) -> Result<&timefly_core::settlement::city::street_detail::FrameDetail, &io::Error> {
        self.streets
            .get_or_init(|| {
                timefly_core::settlement::city::street_detail::decode_frame(&self.inflate()?)
                    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
            })
            .as_ref()
    }

    /// A golf pack frame's courses ([`Layer::Golf`]).
    pub fn golf_courses(
        &self,
    ) -> Result<&[timefly_core::settlement::city::golf::Course], &io::Error> {
        self.golf
            .get_or_init(|| {
                timefly_core::settlement::city::golf::decode_frame(&self.inflate()?)
                    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
            })
            .as_deref()
    }

    /// A power line pack frame's runs ([`Layer::Power`]).
    pub fn power_runs(&self) -> Result<&[timefly_core::settlement::power::Run], &io::Error> {
        self.power
            .get_or_init(|| {
                timefly_core::settlement::power::decode_frame(&self.inflate()?)
                    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
            })
            .as_deref()
    }

    fn inflate(&self) -> io::Result<Vec<u8>> {
        let mut bytes = Vec::new();
        ruzstd::decoding::StreamingDecoder::new(&self.compressed[..])
            .map_err(io::Error::other)?
            .read_to_end(&mut bytes)?;
        Ok(bytes)
    }
}

impl Row {
    fn validate(&self) -> io::Result<()> {
        let invalid = |why| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("building {}: {why}", self.id),
            )
        };
        if self.polygons.len() != self.caps.len() {
            return Err(invalid("polygon and cap counts differ"));
        }
        for (rings, caps) in self.polygons.iter().zip(&self.caps) {
            if rings.is_empty() || rings.iter().any(|r| r.len() < 3) {
                return Err(invalid("incomplete ring"));
            }
            let vertices = rings.iter().map(Vec::len).sum::<usize>();
            if caps.iter().flatten().any(|&i| i >= vertices) {
                return Err(invalid("triangle outside polygon"));
            }
        }
        Ok(())
    }
}

/// A survey pack: its frames, as the shell's asset loader parses them.
pub struct Pack(pub Vec<Arc<Frame>>);

impl Pack {
    pub fn parse(bytes: &[u8]) -> io::Result<Self> {
        Self::parse_named(bytes, "in-memory survey")
    }

    pub fn parse_named(bytes: &[u8], name: &str) -> io::Result<Self> {
        let pack: Arc<str> = name.into();
        let bad = || io::Error::new(io::ErrorKind::InvalidData, "invalid OHM pack directory");
        let bounded = bytes.starts_with(b"TRD1") || bytes.starts_with(b"TMB2");
        let mut data = if bounded { &bytes[4..] } else { bytes };
        let count = u32::from_le_bytes(
            *data
                .split_off(..4)
                .ok_or_else(bad)?
                .first_chunk::<4>()
                .ok_or_else(bad)?,
        ) as usize;
        if !(1..=FRAMES_PER_PACK).contains(&count) {
            return Err(bad());
        }
        let lengths = data.split_off(..4 * count).ok_or_else(bad)?;
        let mut frames = Vec::with_capacity(count);
        for len in lengths.as_chunks::<4>().0 {
            let frame = data
                .split_off(..u32::from_le_bytes(*len) as usize)
                .ok_or_else(bad)?;
            let (bounds, frame) = if bounded {
                let (head, body) = frame.split_at_checked(32).ok_or_else(bad)?;
                let mut b = [0.; 6];
                for (i, entry) in head[..16].as_chunks::<4>().0.iter().enumerate() {
                    b[i] = f64::from(i32::from_le_bytes(*entry));
                }
                for (i, entry) in head[16..].as_chunks::<8>().0.iter().enumerate() {
                    b[4 + i] = f64::from_le_bytes(*entry);
                }
                (Some(b), body)
            } else {
                (None, frame)
            };
            frames.push(Arc::new(Frame::from_parts(FrameParts {
                pack: pack.clone(),
                index: frames.len(),
                bounds,
                compressed: frame.to_vec(),
            })));
        }
        if !data.is_empty() {
            return Err(bad());
        }
        Ok(Pack(frames))
    }
}

/// The Present stop's year, the first that today's surveys are dated.
const PRESENT_YEAR: YearCe = YearCe::PRESENT;

fn present(source: &SettlementSource) -> bool {
    source.grid.spec.snapshot.date() >= PRESENT_YEAR
}

fn active(start: f64, end: f64, year: YearCe) -> bool {
    YearCe(start) <= year && year < YearCe(end)
}

/// How far a drawn shore can stand from the mapped one (m): New Amsterdam's coves and the IJ's
/// bank at Amsterdam run 100 to 250 m off between the terrain's texels.
const SHORE_SLACK_M: f64 = 250.;

/// Whether a mapped house of a stop before 1900 stands in the sea or a lake just off a drawn shore,
/// with half its corners or more over the water: its ground is a strip too fine for the terrain, so
/// it would float. A house far from any shore stands on an islet of its own, and one in a river on
/// a bridge or a river island; both stay, but for a house in a river's mouth, with open water
/// beside it: the Amstel's runs over the quays at the IJ. So do forts, mills, towers and works,
/// which did stand in the water. From 1900 on a building over the water gets a quay ([`on_quay`]).
fn afloat(grid: &RegionGrid, form: u8, year: YearCe, outline: &Outline) -> bool {
    let wet = |p: DVec2| drawn_water(grid, p.x, p.y).is_some();
    let river = |p: DVec2| river_taps_near(grid, p.x, p.y);
    if form != 0 || year >= QUAYS_FROM_CE {
        return false;
    }
    if !mostly_wet(grid, outline) {
        return false;
    }
    let middle = (outline.min + outline.max) * 0.5;
    round_about(middle).any(|p| !wet(p))
        && (!river(middle) || round_about(middle).any(|p| wet(p) && !river(p)))
}

/// Whether half of `outline`'s corners or more stand in drawn water.
fn mostly_wet(grid: &RegionGrid, outline: &Outline) -> bool {
    // Most outlines are ashore: stop once too many corners are dry.
    let spare = outline.flat.len() / 2;
    let dry = |p: &&DVec2| drawn_water(grid, p.x, p.y).is_none();
    outline.flat.iter().filter(dry).take(spare + 1).count() <= spare
}

/// Points round `middle`, out to [`SHORE_SLACK_M`].
fn round_about(middle: DVec2) -> impl Iterator<Item = DVec2> {
    (1..=5).flat_map(move |ring| {
        let r = SHORE_SLACK_M * f64::from(ring) / 5.;
        (0..16).map(move |k| {
            let turn = std::f64::consts::TAU * f64::from(k) / 16.;
            middle + DVec2::from_angle(turn) * r
        })
    })
}

/// What a mapped building stands on.
#[derive(Clone, Copy, Debug)]
enum Footing {
    /// The drawn ground.
    Ground,
    /// Level ground of its own, a quay's deck or a narrow island: its height, and how far down the
    /// walls reach (both m above the sea).
    Level(f32, f32),
}

/// The first stop whose buildings over the water stand on quays. Before it a house there is left
/// out ([`afloat`]).
const QUAYS_FROM_CE: YearCe = YearCe(1900.);

/// The water level under a mapped building that needs a quay: from 1900 on, one with half its
/// corners or more in the sea, a lake or a river's mouth. Manhattan's Pier A stands 60 m off the
/// shore drawn for 1974, and its hall rose straight out of the Hudson. One up a river stands on a
/// bridge or a river island and stays as it is.
fn on_quay(grid: &RegionGrid, year: YearCe, outline: &Outline) -> Option<f32> {
    if year < QUAYS_FROM_CE || !mostly_wet(grid, outline) {
        return None;
    }
    let river = |p: DVec2| river_taps_near(grid, p.x, p.y);
    let middle = (outline.min + outline.max) * 0.5;
    if river(middle)
        && !round_about(middle).any(|p| drawn_water(grid, p.x, p.y).is_some() && !river(p))
    {
        return None;
    }
    let corners = outline.flat.iter().map(|p| blended_water(grid, p.x, p.y));
    pier_level(corners)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Layer {
    Buildings,
    Industry,
    OsmBuildings,
    OsmRoads,
    ModernPiers,
    HistoricalRoads,
    ModernRoads,
    ModernBuildings,
    /// The present-day streets' close detail, one pack per [`Self::ModernRoads`] pack, frame for
    /// frame ([`timefly_core::settlement::city::street_detail`]).
    ModernStreetDetails,
    /// Golf courses ([`timefly_core::settlement::city::golf`]), each with its own years.
    Golf,
    /// Power lines ([`timefly_core::settlement::power`]), each with its own years.
    Power,
}
impl Layer {
    #[cfg(test)]
    const ALL: [Layer; 11] = [
        Self::Buildings,
        Self::Industry,
        Self::OsmBuildings,
        Self::OsmRoads,
        Self::ModernPiers,
        Self::HistoricalRoads,
        Self::ModernRoads,
        Self::ModernBuildings,
        Self::ModernStreetDetails,
        Self::Golf,
        Self::Power,
    ];

    pub fn is_road(self) -> bool {
        matches!(
            self,
            Self::HistoricalRoads | Self::ModernRoads | Self::OsmRoads
        )
    }
    /// Whether a tile reads every frame of the layer's packs that covers it (by the frames'
    /// bounds), not one numbered frame.
    pub fn covering(self) -> bool {
        self.is_road()
            || matches!(
                self,
                Self::ModernBuildings
                    | Self::OsmBuildings
                    | Self::ModernStreetDetails
                    | Self::Golf
                    | Self::Power
            )
    }
    /// The extension of the layer's pack files.
    pub fn extension(self) -> &'static str {
        match self {
            Self::ModernStreetDetails => "sds",
            Self::Golf => "glf",
            Self::Power => "pwl",
            _ if self.is_road() => "rds",
            _ => "ohb",
        }
    }
    pub fn web_prefix(self) -> &'static str {
        match self {
            Self::OsmBuildings | Self::OsmRoads => "osm://",
            Self::ModernBuildings
            | Self::ModernRoads
            | Self::ModernPiers
            | Self::ModernStreetDetails
            | Self::Golf
            | Self::Power => "modern://",
            Self::Buildings | Self::Industry | Self::HistoricalRoads => "ohm://",
        }
    }
    pub fn directory(self) -> &'static str {
        match self {
            Self::Industry => "ohm-industry",
            Self::ModernPiers => "modern-piers",
            Self::Buildings => "ohm-buildings",
            Self::OsmBuildings => "osm-buildings",
            Self::OsmRoads => "osm-roads",
            Self::ModernBuildings => "modern-buildings",
            Self::ModernRoads => "modern-roads",
            Self::ModernStreetDetails => "modern-streets",
            Self::Golf => "modern-golf",
            Self::Power => "modern-power",
            Self::HistoricalRoads => "historical-roads",
        }
    }
}
// A mapped polygon's first vertex can fall outside the curated base, as in Shanghai and Carthage.
static CURATED: std::sync::LazyLock<HashMap<u64, String>> = std::sync::LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../data/landmarks/ohm/curated_buildings.json"
    ))
    .expect("baked building associations")
});

fn covered_by_landmark<'a>(
    layer: Layer,
    key: u64,
    mut active: impl Iterator<Item = &'a timefly_core::landmarks::Placed>,
) -> bool {
    layer == Layer::Buildings
        && CURATED
            .get(&key)
            .is_some_and(|id| active.any(|p| p.entry.id == *id))
}

// Neighboring outlines beyond the furthest generated lot may still be evidence for its block.
const SURVEY_REACH_M: f64 = SITE_REACH_M + MAPPED_SUPPORT_M + MAPPED_CELL_M;

pub fn neighbourhood(source: &SettlementSource, key: SettlementTileKey) -> (f64, f64, f64, YearCe) {
    let rect = key.rect();
    let mid = DVec2::from(rect.min_m) + rect.size_m / 2.;
    let dir = source.grid.spec.frame().local_to_dir(mid.x, mid.y);
    let (lat, lon) = geo_to_latlon(render_to_geo(dir));
    let year = source.grid.spec.snapshot.date();
    // Circumscribe the tile plus the sites that can extend into its neighbours.
    let dy = (rect.size_m / 2. + SURVEY_REACH_M + 80.) * std::f64::consts::SQRT_2 / 110_000.;
    (lat, lon, dy, year)
}
pub fn needed(source: &SettlementSource, key: SettlementTileKey) -> Vec<(Layer, usize)> {
    let (lat, lon, dy, year) = neighbourhood(source, key);
    // Inputs are consumed from the back. Resolve OHM first, then dated
    // OSM buildings and roads against the occupied ground at this date.
    let (buildings, roads) =
        timefly_core::settlement::city::survey::nearby_osm_packs(lat, lon, dy, year);
    let mut frames: Vec<_> = roads
        .into_iter()
        .map(|id| (Layer::OsmRoads, id * FRAMES_PER_PACK))
        .collect();
    frames.extend(
        buildings
            .into_iter()
            .map(|id| (Layer::OsmBuildings, id * FRAMES_PER_PACK)),
    );
    frames.extend(
        nearby_frames(lat, lon, dy, year)
            .into_iter()
            .map(|id| (Layer::Buildings, id)),
    );
    frames.extend(
        nearby_road_frames(lat, lon, dy, year)
            .into_iter()
            .map(|id| (Layer::HistoricalRoads, id * FRAMES_PER_PACK)),
    );
    let modern_roads =
        timefly_core::settlement::city::survey::nearby_modern_road_frames(lat, lon, dy, year);
    let present = year >= PRESENT_YEAR;
    let roads = modern_roads
        .iter()
        .map(|&id| (Layer::ModernRoads, id * FRAMES_PER_PACK));
    if present {
        frames.extend(roads);
    } else {
        // Before the Present its streets come last, to fill in round everything dated.
        frames.splice(0..0, roads);
    }
    frames.extend(
        timefly_core::settlement::city::survey::nearby_industry_frames(lat, lon, dy, year)
            .into_iter()
            .map(|id| (Layer::Industry, id)),
    );
    // Inputs::step consumes frames from the back. Project the surveyed
    // shoreline before roads sample their grade.
    frames.extend(
        timefly_core::settlement::city::survey::nearby_pier_frames(lat, lon, dy, year)
            .into_iter()
            .map(|id| (Layer::ModernPiers, id)),
    );
    frames.extend(
        timefly_core::settlement::city::survey::nearby_modern_building_packs(lat, lon, dy, year)
            .into_iter()
            .map(|id| (Layer::ModernBuildings, id * FRAMES_PER_PACK)),
    );
    // The street detail pairs the street packs one for one; it is read before any street, so
    // each street finds its tagged sides.
    if present {
        frames.extend(
            modern_roads
                .into_iter()
                .map(|id| (Layer::ModernStreetDetails, id * FRAMES_PER_PACK)),
        );
    }
    // Read before anything is laid out, so no made-up house or lane stands on a course.
    frames.extend(
        timefly_core::settlement::city::survey::nearby_golf_packs(lat, lon, dy, year)
            .into_iter()
            .map(|id| (Layer::Golf, id * FRAMES_PER_PACK)),
    );
    // Nor under a power line.
    frames.extend(
        timefly_core::settlement::city::survey::nearby_power_packs(lat, lon, dy, year)
            .into_iter()
            .map(|id| (Layer::Power, id * FRAMES_PER_PACK)),
    );
    frames
}

/// The frames of `pack` a tile reads: every frame covering the tile for roads and mapped
/// buildings, otherwise the one frame `i` names.
pub fn take_frames(
    inputs: &mut Inputs,
    layer: Layer,
    i: usize,
    pack: &Pack,
    at: (f64, f64, f64, YearCe),
) {
    if layer.covering() {
        take_covering(inputs, layer, pack, at);
    } else if let Some(frame) = pack.0.get(i % FRAMES_PER_PACK) {
        inputs.frames.push((layer, frame.clone()));
    }
}

fn take_covering(
    inputs: &mut Inputs,
    layer: Layer,
    pack: &Pack,
    (lat, lon, dy, year): (f64, f64, f64, YearCe),
) {
    // Today's streets serve earlier stops too, but their frames are dated at the Present.
    let year = if layer == Layer::ModernRoads {
        year.max(YearCe::PRESENT)
    } else {
        year
    };
    let covers = |b| timefly_core::settlement::city::survey::frame_covers(&b, lat, lon, dy, year);
    for frame in pack.0.iter().filter(|f| f.bounds.is_some_and(covers)) {
        if layer == Layer::ModernBuildings {
            inputs.modern.push(frame.clone());
        } else {
            inputs.frames.push((layer, frame.clone()));
        }
    }
}

#[derive(Clone, Default)]
pub struct Inputs {
    pub failures: Vec<FrameFailure>,
    pub roads: crate::roads::Network,
    pub approaches: Vec<&'static crate::roads::Road>,
    pub frames: Vec<(Layer, Arc<Frame>)>,
    // Project only after OHM, streets and existing skyline roofs are indexed.
    pub modern: Vec<Arc<Frame>>,
    next: usize,
    styles: CellMap<u64, (u8, u8)>,
    // Freeze the ground supplied by higher priority sources before adding OSM.
    prior: Option<Arc<SurveyGround>>,
    // Before the Present, the ground every dated source supplies, before today's streets.
    dated: Option<Arc<SurveyGround>>,
    // A terminal and its deck can be projected in separate batches of a frame.
    pier_levels: CellMap<u64, Pier>,
    /// The mapped docks near the tile, whose marinas [`crate::marina`] fills with boats.
    pub docks: timefly_core::settlement::marinas::Basin,
    /// The marinas' outlines that come with their docks ([`MARINA`]).
    pub marinas: Vec<Vec<DVec2>>,
}

#[derive(Default, Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Survey {
    pub streets: Arc<crate::frontages::StreetFrontages>,
    pub ground: Arc<SurveyGround>,
    // Today's narrow streets before the Present, which houses keep off but distant blocks don't.
    pub lanes: Arc<SurveyGround>,
    // Reserve these for vegetation and generated lots, without displacing mapped skylines.
    pub generated_only: Arc<SurveyGround>,
    // Reserve these for generated lots and roads only: ground that keeps its trees (a mapped
    // cemetery, `Surface::Graves`). Not a vegetation reservation ([`Self::reservations`]):
    // in `generated_only`, Green-Wood stood treeless (round 3 renders, 2026-12-18).
    pub planted_only: Arc<SurveyGround>,
    /// The turbines and windmills that stand in the tile ([`crate::wind`]).
    pub wind: Vec<crate::wind::Placed>,
    /// The pylons that stand in the tile, with their wires ([`crate::power`]).
    pub power: Vec<crate::power::Placed>,
    /// The ground of the tile under wires, where no tree grows.
    pub under_lines: Vec<timefly_core::settlement::field::Round>,
    /// The strips under the wires, where no made-up house stands but a road may pass, until the
    /// tile is laid out.
    pub wayleaves: Arc<SurveyGround>,
    /// The windmills' ground, until the mapped buildings are placed: one there is the mill.
    pub mills: Arc<SurveyGround>,
    // The mapped footways, tracks and steps alone (also reserved above), which a mapped
    // playground's play area keeps off (Governors Island bug shot, 2026-12-18: a footpath ran
    // corner to corner through one, under its play tower).
    pub paths: Arc<SurveyGround>,
    // Temporary column clearance index, released before streaming meshes.
    pub freeway_levels: Arc<SurveyGround<f32>>,
    /// Retained copy of elevated road levels (`-lift`) for vertical building-viaduct checks;
    /// cleared in `TileJob::finish()` once modern buildings have been seated.
    pub viaduct_levels: Arc<SurveyGround<f32>>,
    // The road surfaces that raised roads' walls and edge lines keep off, released before streaming meshes.
    pub carriageways: Arc<Vec<crate::roads::openings::Carriageway>>,
    /// The named streets' crossings and the places for signs over highways, until the signs
    /// go up ([`crate::street_signs`]).
    pub crossings: Vec<crate::street_signs::corners::Crossing>,
    pub highway_spots: Vec<crate::street_signs::highways::Spot>,
    /// The highways and slip roads drawn, for the trucks.
    pub highways: Arc<Vec<timefly_core::transport::trucks::Stretch>>,
    /// The sides of streets with room for trees, until they are planted
    /// ([`crate::street_trees`]).
    pub tree_rows: Vec<crate::street_trees::Row>,
    /// The streets that carts drive, where the year had any ([`crate::roads::ways`]).
    pub ways: Arc<Vec<timefly_core::transport::buses::laid::Way>>,
    /// Where people ride bicycles: today's cycle lanes, tracks and paths, near the fly.
    pub rides: Arc<Vec<timefly_core::transport::bikes::Lane>>,
    /// Sidewalk stretches where kids ride kick scooters in both directions.
    pub sidewalks: Arc<Vec<timefly_core::transport::scooters::Walk>>,
    pub blocks: Arc<MappedBlocks>,
    pub factory_zones: crate::industry::FactoryZones,
    pub decks: Arc<SurveyGround>,
    // Pier deck top elevations (m) for suppressing ground footpaths and seating pier roads.
    pub pier_decks: Arc<SurveyGround<f32>>,
    // Only the rendered land triangles, never the deck or its bounding box.
    pub shore: Arc<SurveyGround<f32>>,
    pub ports: Arc<Vec<(u64, timefly_core::maritime::harbours::Shore)>>,
    pub chunks: Arc<CellMap<(i32, i32), Chunk>>,
    pub detail: crate::reach::TileDetail,
    pub roofs: Arc<crate::mapped_roofs::RoofPages>,
    /// The golf courses' strokes whose middles lie in the tile, for the ground's paint.
    pub golf: Arc<Vec<timefly_core::settlement::city::golf::Stroke>>,
    painted_blocks: timefly_core::settlement::city::survey::MappedCoverage,
    /// The roofs whose ground is paved however thinly they stand ([`Self::pave_round`]).
    paved_blocks: timefly_core::settlement::city::survey::MappedCoverage,
}

impl Survey {
    /// Lays a street detail piece into the chunk under it.
    pub fn lay_street_piece(&mut self, piece: crate::street_detail::Piece) {
        if !self.detail.street() {
            return;
        }
        let at = piece.anchor();
        let cell = (DVec2::new(f64::from(at.x), f64::from(at.z)) / CHUNK_M)
            .floor()
            .as_ivec2();
        Arc::make_mut(&mut self.chunks)
            .entry((cell.x, cell.y))
            .or_default()
            .street
            .push(piece);
    }

    pub fn reserve_building(&mut self, face: [DVec2; 3], point: bool) {
        Arc::make_mut(&mut self.ground).insert(face);
        // Point proxies have no outline in blocks. Keep a pier clear on
        // either side of a tile boundary, including the non-owning tile.
        if point {
            Arc::make_mut(&mut self.freeway_levels).insert_with(face, 0.);
        }
    }
    pub fn paint_skyline_roof(
        &mut self,
        rect: &timefly_core::settlement::OrientedRect,
        roof: Vec3,
    ) {
        let corners = rect.corners().map(DVec2::from);
        self.paint_mapped_roof(corners, roof);
    }

    /// Paints the ground under a mapped building in its `roof`'s mean colour (linear).
    pub fn paint_mapped_roof(&mut self, corners: [DVec2; 4], roof: Vec3) {
        self.painted_blocks.insert_outline(&corners);
        let roof = srgb(roof);
        let raster = Arc::make_mut(&mut self.roofs);
        for tri in [[0, 1, 2], [0, 2, 3]] {
            raster.triangle(tri.map(|i| corners[i]), roof, true);
        }
    }

    /// Paves the ground round a mapped house with these corners, as Venice's is from wall to
    /// wall: a house standing loose there stood on a pad of brown earth.
    pub fn pave_round(&mut self, corners: [DVec2; 4]) {
        self.paved_blocks.insert_outline(&corners);
    }

    pub fn finish_roof_paint(&mut self) {
        crate::roads::freeway::check_columns(self);
        crate::roads::openings::open_edges(self);
        self.prune_orphan_elevated_solids();
        let highways = std::mem::take(&mut self.highways);
        self.highways = Arc::new(timefly_core::transport::trucks::strung(
            Arc::unwrap_or_clone(highways),
        ));
        let raster = Arc::make_mut(&mut self.roofs);
        // Reservations include unplaced modern proxies and neighbouring tiles.
        // Only the owners of actual roofs contribute ground colour and infill.
        attic::cut_all(Arc::make_mut(&mut self.chunks), &self.blocks);
        self.blocks = Default::default();
        for (x, z) in std::mem::take(&mut self.painted_blocks).covered_cells() {
            raster.cover(x, z);
        }
        for (x, z) in std::mem::take(&mut self.paved_blocks).covered_cells() {
            raster.pave(x, z);
        }
        raster.mark_paved();
        raster.mark_streets(&self.streets);
    }

    /// Drops OHM `min_height > 0` solids that have no lower solid overlapping their 2D bounds
    /// and reaching up to their base.
    fn prune_orphan_elevated_solids(&mut self) {
        fn bounds(s: &Solid) -> Option<(DVec2, DVec2)> {
            let ring = s.rings.first()?;
            let mut it = ring.iter().copied();
            let first = it.next()?;
            Some(it.fold((first, first), |(lo, hi), p| (lo.min(p), hi.max(p))))
        }
        let has_elevated = self
            .chunks
            .values()
            .any(|c| c.buildings.iter().any(|s| s.base > 0.0));
        if !has_elevated {
            return;
        }
        let supports: Vec<((DVec2, DVec2), f32)> = self
            .chunks
            .values()
            .flat_map(|c| c.buildings.iter())
            .filter_map(|s| Some((bounds(s)?, s.ground_m + s.top)))
            .collect();
        for chunk in Arc::make_mut(&mut self.chunks).values_mut() {
            chunk.buildings.retain(|s| {
                if s.base <= 0.0 {
                    return true;
                }
                let Some((lo, hi)) = bounds(s) else {
                    return false;
                };
                let needed = s.foundation_m;
                supports.iter().any(|&((slo, shi), stop)| {
                    stop >= needed - 1.5
                        && stop < s.ground_m + s.top - 0.1
                        && slo.x <= hi.x
                        && shi.x >= lo.x
                        && slo.y <= hi.y
                        && shi.y >= lo.y
                })
            });
        }
    }

    pub fn reservations(&self) -> impl Iterator<Item = &Arc<SurveyGround>> {
        [
            &self.ground,
            &self.lanes,
            &self.generated_only,
            &self.factory_zones.area,
        ]
        .into_iter()
        .filter(|g| !g.is_empty())
    }
}

#[derive(Clone, Default, Debug, serde::Serialize, serde::Deserialize)]
pub struct Chunk {
    pub buildings: Vec<Solid>,
    pub surfaces: Vec<crate::industry::Surface>,
    pub roads: Vec<crate::roads::Strip>,
    pub freeways: Vec<crate::roads::freeway::Span>,
    /// The present-day streets' close detail ([`crate::street_detail`]).
    pub street: Vec<crate::street_detail::Piece>,
    /// The small craft of the marinas ([`crate::marina`]).
    pub boats: Vec<crate::marina::Moored>,
}

/// A mapped building's windowed walls: the seed they vary by, their material, and the kit whose
/// town houses they belong with (`None`: the metro's modern facades).
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
struct Facade {
    seed: u32,
    material: u16,
    kit: Option<timefly_core::settlement::KitId>,
}

/// The windowed walls of a chunk's mapped buildings, by the kit that draws them ([`Facade`]).
pub type Facades = HashMap<Option<timefly_core::settlement::KitId>, SurveyWalls>;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Solid {
    rings: Vec<Vec<DVec2>>,
    triangles: Vec<[usize; 3]>,
    base: f32,
    top: f32,
    ground_m: f32,
    foundation_m: f32,
    form: u8,
    point: bool,
    roof_shape: u8,
    roof_rise: f32,
    /// Its sloping roof round any outline, before every other roof.
    attic: Option<attic::Attic>,
    facade: Option<Facade>,
    wall: [u8; 3],
    roof: [u8; 3],
    chimney: Option<crate::chimneys::Mapped>,
}

impl Solid {
    /// Outer ground-level ring, ground height (m), and top height (m) for walls eligible to host
    /// streetfront commercial shopfronts.
    pub(crate) fn streetfront_outline(&self) -> Option<(&[DVec2], f32, f32)> {
        (self.base <= 0.15
            && self.top >= 4.0
            && self.form == 0
            && !self.point
            && !self.rings.is_empty()
            && self.rings[0].len() >= 3)
            .then(|| (self.rings[0].as_slice(), self.ground_m, self.top))
    }
}

impl Inputs {
    pub fn pending(&self) -> bool {
        !self.frames.is_empty() || !self.approaches.is_empty() || self.roads.pending()
    }
    /// Project at most one batch per placement step, also on the browser main thread.
    pub fn step(
        &mut self,
        source: &SettlementSource,
        key: SettlementTileKey,
        survey: &mut Survey,
        placed: &mut Vec<crate::tile_types::PlacedBuilding>,
    ) {
        let Some((layer, frame)) = self.frames.last() else {
            self.finish_roads(source, key, survey);
            return;
        };
        let (layer, frame) = (*layer, frame.clone());
        if layer == Layer::ModernStreetDetails {
            match frame.street_detail() {
                Ok(detail) => self
                    .roads
                    .add_street_detail(&source.grid.spec.frame().basis(), detail),
                Err(error) => self.failures.push(frame.failure(error)),
            }
            self.frames.pop();
            return;
        }
        if layer == Layer::Golf {
            match frame.golf_courses() {
                Ok(courses) => crate::golf::lay(source, key, survey, courses),
                Err(error) => self.failures.push(frame.failure(error)),
            }
            self.frames.pop();
            return;
        }
        if layer == Layer::Power {
            match frame.power_runs() {
                Ok(runs) => crate::power::lay(source, key, survey, runs),
                Err(error) => self.failures.push(frame.failure(error)),
            }
            self.frames.pop();
            return;
        }
        if matches!(layer, Layer::OsmBuildings | Layer::OsmRoads) && self.prior.is_none() {
            self.prior = Some(survey.ground.clone());
        }
        if layer == Layer::ModernRoads && self.dated.is_none() && !present(source) {
            self.dated = Some(survey.ground.clone());
        }
        let done = if layer.is_road() {
            self.step_roads(source, key, survey, layer, &frame)
        } else {
            let batch = Batch::new(source, key, layer);
            self.step_buildings(&batch, &frame, survey, placed)
        };
        if done {
            // Road frames never hold pier levels.
            self.pier_levels.clear();
            self.frames.pop();
            self.next = 0;
        }
    }

    /// Resolve the sparse reconstructions last. Both OHM and dated
    /// OSM take priority, including when no other road frame loaded. At the Present these are the
    /// bridges outside today's street tiles, which draw the rest.
    fn finish_roads(
        &mut self,
        source: &SettlementSource,
        key: SettlementTileKey,
        survey: &mut Survey,
    ) {
        if !self.approaches.is_empty() {
            let prior = survey.ground.clone();
            let present = source.grid.spec.snapshot.date() == YearCe::PRESENT;
            for road in self.approaches.drain(..) {
                road.project(source, key, survey, &mut self.roads, present, Some(&prior));
            }
        }
        self.roads.step(source, key, survey);
    }

    /// Project the next batch of a road frame: whether the frame is done.
    fn step_roads(
        &mut self,
        source: &SettlementSource,
        key: SettlementTileKey,
        survey: &mut Survey,
        layer: Layer,
        frame: &Frame,
    ) -> bool {
        let year = source.grid.spec.snapshot.date();
        let present = layer == Layer::HistoricalRoads && year >= YearCe(2026.0);
        let rows = frame.road_rows().unwrap_or_else(|error| {
            self.failures.push(frame.failure(error));
            &[]
        });
        let end = (self.next + 64).min(rows.len());
        for road in &rows[self.next..end] {
            let lane = road.lane_on_foot(year);
            let road = lane.as_ref().unwrap_or(road);
            if !active(road.start, road.end, year) && !road.early(year) {
                continue;
            }
            let prior = self.dated.as_deref().or(self.prior.as_deref());
            road.project(source, key, survey, &mut self.roads, present, prior);
        }
        self.next = end;
        end == rows.len()
    }

    /// Project the next batch of a building frame: whether the frame is done.
    fn step_buildings(
        &mut self,
        batch: &Batch,
        frame: &Frame,
        survey: &mut Survey,
        placed: &mut Vec<crate::tile_types::PlacedBuilding>,
    ) -> bool {
        let rows = frame.rows().unwrap_or_else(|error| {
            self.failures.push(frame.failure(error));
            &[]
        });
        let end = (self.next + 64).min(rows.len());
        for row in rows[self.next..end]
            .iter()
            .filter(|r| active(r.start, r.end, batch.year))
            .filter(|r| {
                !corrections::misdated(batch.layer, r, batch.year)
                    && !corrections::earthwork(batch.layer, r)
            })
        {
            self.project_row(batch, row, survey, placed);
        }
        self.next = end;
        end == rows.len()
    }

    fn project_row(
        &mut self,
        batch: &Batch,
        row: &Row,
        survey: &mut Survey,
        placed: &mut Vec<crate::tile_types::PlacedBuilding>,
    ) {
        if row.style_only {
            self.styles.insert(row.id, (row.form, row.inactive));
            return;
        }
        if covered_by_landmark(batch.layer, row.id, batch.source.works.landmarks()) {
            return;
        }
        let Some(site) = batch.site(row, self.style_of(row)) else {
            return;
        };
        for p in 0..row.polygons.len().max(1) {
            if let Some(outline) = batch.outline(row, &site, p) {
                self.place(batch, row, &site, outline, survey, placed);
            }
        }
    }

    /// The form and disuse of `row`, from a style-only entry for plain outlines and towers.
    fn style_of(&self, row: &Row) -> (u8, u8) {
        let own = (row.form, row.inactive);
        if matches!(row.form, 0 | 4) {
            self.styles.get(&row.id).copied().unwrap_or(own)
        } else {
            own
        }
    }

    fn place(
        &mut self,
        batch: &Batch,
        row: &Row,
        site: &Site,
        outline: Outline,
        survey: &mut Survey,
        placed: &mut Vec<crate::tile_types::PlacedBuilding>,
    ) {
        if self.hidden(batch, row, &outline) {
            return;
        }
        // Surveyed land behind a pier can be narrower than a terrain texel.
        // Its low surface excludes boats but leaves dry buildings in place.
        // Only full building outlines covered by measured decks are in
        // this layer. Old houses still pass the water test below ([`afloat`]).
        if batch.layer == Layer::ModernPiers && row.form == MARINA {
            self.marinas.extend(outline.rings.into_iter().next());
            return;
        }
        if batch.layer == Layer::ModernPiers && row.form == DOCK_GROUP {
            let wet = |p: DVec2| {
                timefly_core::maritime::drawn::drawn_water_at(&batch.source.grid, p)
                    != timefly_core::maritime::drawn::DrawnWater::Dry
            };
            if let Some(ring) = crate::quays::gangway_ashore(&outline.rings[0], wet) {
                self.place_pier(batch, row, site, Outline::quad(ring), survey);
            }
            return;
        }
        if batch.layer == Layer::ModernPiers && row.form != PIER_SHORE {
            self.place_pier(batch, row, site, outline, survey);
            return;
        }
        let form = site.form;
        if matches!(form, 7 | 8 | 13..=15)
            || (batch.layer == Layer::ModernPiers && form == PIER_SHORE)
        {
            let Outline {
                rings,
                triangles,
                flat,
                ..
            } = &outline;
            let (inactive, area) = (site.inactive != 0, !site.point);
            crate::industry::project(
                batch.source,
                batch.key,
                survey,
                form,
                inactive,
                area,
                row.group,
                rings,
                flat,
                triangles,
            );
            return;
        }
        let island_m = batch
            .source
            .works
            .island_ground_m((outline.min + outline.max) * 0.5);
        if self.crowded_out(batch, row, form, &outline, island_m.is_some())
            || stands_a_mill(batch, row, site, &outline, survey)
        {
            return;
        }
        let quay_m = (!site.point && island_m.is_none())
            .then(|| on_quay(&batch.source.grid, batch.year, &outline))
            .flatten();
        if quay_m.is_some()
            && row.min_height == 0.
            && let Some(outer) = outline.rings.first()
        {
            crate::industry::project_quay(batch.source, batch.key, survey, outer);
        }
        let footing = match (island_m, quay_m) {
            (Some(top), _) => Footing::Level(top, top - 0.35),
            // A quay's hall keeps its walls down into the water, deck round it or not.
            (None, Some(level)) => Footing::Level(level + crate::quays::DECK_M, level - 1.),
            (None, None) => Footing::Ground,
        };
        for t in &outline.triangles {
            survey.reserve_building(t.map(|i| outline.flat[i]), site.point);
        }
        // A site can extend beyond its owner's tile. Every relevant job needs these
        // real outlines; only their mesh is exclusive to the anchor's owning tile.
        if !site.point
            && let Some(outer) = outline.rings.first()
        {
            Arc::make_mut(&mut survey.blocks).insert_outline(outer);
        }
        if !site.owns {
            return;
        }
        if site.factory_point {
            placed.push(batch.factory(row, site));
        } else {
            let solid = batch.solid(row, site, outline, footing, survey);
            push_solid(survey, site.anchor, solid);
        }
    }

    /// Whether other things have this building's place: a landmark, open water, tracks at its
    /// level or a newer survey's outlines. `on_island`: it stands on a made island's ground.
    fn crowded_out(
        &self,
        batch: &Batch,
        row: &Row,
        form: u8,
        outline: &Outline,
        on_island: bool,
    ) -> bool {
        if outline.on_landmark(batch.source)
            || !on_island && afloat(&batch.source.grid, form, batch.year, outline)
        {
            return true;
        }
        if row.min_height < 6.0
            && batch.source.rails.as_ref().is_some_and(|r| {
                r.overlaps_footprint(
                    ((outline.min + outline.max) * 0.5).to_array(),
                    ((outline.max - outline.min) * 0.5).to_array(),
                    0.0,
                )
            })
        {
            return true;
        }
        // In the present day, heightless generic OHM outlines fall back to 4-6 m and block real
        // Overture / mapped skyline skyscrapers underneath them (e.g. FiDi and Midtown Manhattan).
        // Ellis Island's halls have no newer outlines, so there they stay.
        batch.layer == Layer::Buildings
            && !on_island
            && batch.source.grid.spec.snapshot.0 <= 0.5
            && self.has_modern()
            && form == 0
            && row.height <= row.min_height
    }

    /// Whether a street landing or an earlier source already claims this outline.
    fn hidden(&self, batch: &Batch, row: &Row, outline: &Outline) -> bool {
        let Outline {
            triangles,
            flat,
            min,
            max,
            ..
        } = outline;
        if matches!(batch.layer, Layer::Buildings | Layer::OsmBuildings)
            && row.min_height == 0.
            && self.roads.covers_landing(*min, *max, flat, triangles)
        {
            return true;
        }
        // Test interior samples, avoiding mere contact at shared walls.
        batch.layer == Layer::OsmBuildings
            && (outline.on_landmark(batch.source)
                || self.prior.as_ref().is_some_and(|g| {
                    !g.is_empty() && outline.centroids().any(|p| g.near(p.x, p.y, 0.01))
                }))
    }

    fn place_pier(
        &mut self,
        batch: &Batch,
        row: &Row,
        site: &Site,
        outline: Outline,
        survey: &mut Survey,
    ) {
        let deck = matches!(row.form, 15 | DOCK_GROUP | BREAKWATER);
        let pier = if deck {
            let samples = outline.flat.iter().copied().chain(outline.centroids());
            let water = samples.map(|p| blended_water(&batch.source.grid, p.x, p.y));
            // No resolved water here. Leave dry lots and streets intact.
            let Some(level) = pier_level(water) else {
                return;
            };
            let kind = match in_canal_city(batch.source, site.anchor) {
                _ if row.form == BREAKWATER => PierKind::Breakwater,
                true if outline.area_m2() < STAGE_AREA_M2 => PierKind::Stage,
                true => PierKind::Quay,
                false => PierKind::Deck,
            };
            let pier = Pier { level, kind };
            self.pier_levels.insert(row.id, pier);
            pier
        } else if let Some(&pier) = self.pier_levels.get(&row.group) {
            pier
        } else {
            return;
        };
        for t in &outline.triangles {
            let face = t.map(|i| outline.flat[i]);
            Arc::make_mut(&mut survey.ground).insert(face);
            if deck {
                let top = pier.level + pier.freeboard_m();
                Arc::make_mut(&mut survey.decks).insert(face);
                Arc::make_mut(&mut survey.pier_decks).insert_with(face, top);
            }
        }
        if row.form == 15 && survey.detail.chunks() {
            // Named by its corner, so that no two docks' boats rank alike: a row's number is only
            // its place in its frame.
            let corner = u64::from(row.lon.cast_unsigned()) << 32;
            let id = (corner | u64::from(row.lat.cast_unsigned())) + outline.part as u64;
            self.docks.add(id, &outline.rings);
        }
        if site.owns {
            let solid = Solid::pier(
                row.id,
                outline.rings,
                outline.triangles,
                deck,
                row.height,
                pier,
            );
            push_solid(survey, site.anchor, solid);
        }
    }
}

/// Whether `outline` is a windmill's, which stands there already or else is stood there now.
fn stands_a_mill(
    batch: &Batch,
    row: &Row,
    site: &Site,
    outline: &Outline,
    survey: &mut Survey,
) -> bool {
    let ends = [outline.min, outline.max];
    if crate::wind::is_a_mills(survey, outline.min, outline.max) {
        return true;
    }
    let whole = row.min_height == 0. && outline.part == 0;
    let seed = (row.id ^ (row.id >> 32)) as u32;
    site.form == WINDMILL
        && site.inactive == 0
        && whole
        && crate::wind::stand_surveyed(batch.source, site.owns, survey, ends, seed)
}

/// The form of a windmill.
const WINDMILL: u8 = 11;
/// The form of a marina's outline among the docks of the world's other harbours
/// (`tools/bakers/bake_marina_docks.py`): nothing is drawn of it.
const MARINA: u8 = 19;
/// The form of the corners of docks joined by walkways there, from which a gangway runs to the
/// drawn shore ([`crate::quays::gangway_ashore`]).
const DOCK_GROUP: u8 = 20;
/// The form of a harbour's breakwaters and moles there: the land too narrow for the shore tables.
const BREAKWATER: u8 = 21;
/// How high (m) a breakwater stands over the sea.
const BREAKWATER_M: f32 = 4.;
/// The largest (m²) mapped pier of a city of canals that is a boats' landing stage.
const STAGE_AREA_M2: f64 = 600.;
/// How high (m) a landing stage floats over the still water of a canal: a step up from a boat.
const STAGE_FREEBOARD_M: f32 = 0.8;

/// A mapped pier as it is drawn: the water's level (m) under it, and what it is.
#[derive(Clone, Copy, Debug)]
struct Pier {
    level: f32,
    kind: PierKind,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum PierKind {
    /// A harbour's deck.
    Deck,
    /// A canal's quay of pale stone (Venice's fondamente).
    Quay,
    /// A harbour's breakwater or mole of stone, higher than its docks.
    Breakwater,
    /// A wooden landing stage afloat on a canal (Venice's for its water buses and gondolas).
    Stage,
}

impl Pier {
    /// How far (m) its deck stands over the water.
    fn freeboard_m(self) -> f32 {
        match self.kind {
            PierKind::Stage => STAGE_FREEBOARD_M,
            PierKind::Breakwater => BREAKWATER_M,
            PierKind::Deck | PierKind::Quay => crate::quays::DECK_M,
        }
    }

    /// The colours of its deck's sides and top.
    fn colours(self) -> ([u8; 3], [u8; 3]) {
        match self.kind {
            PierKind::Deck => ([84, 79, 73], [157, 149, 134]),
            PierKind::Quay | PierKind::Breakwater => (crate::industry::QUAY_STONE, [157, 149, 134]),
            PierKind::Stage => ([74, 57, 41], [134, 109, 80]),
        }
    }
}

fn push_solid(survey: &mut Survey, anchor: DVec2, solid: Solid) {
    if !survey.detail.chunks() {
        return;
    }
    let cell = (anchor / CHUNK_M).floor().as_ivec2();
    Arc::make_mut(&mut survey.chunks)
        .entry((cell.x, cell.y))
        .or_default()
        .buildings
        .push(solid);
}

/// How far (m) a canal's quay stands over the paving behind it, so that the ground's mesh doesn't
/// show through, and over a mapped pier's deck or shore it edges; and how far its foot is under water.
const QUAY_RISE_M: f32 = 0.12;
const QUAY_OVER_DECK_M: f32 = 0.02;
const QUAY_FOOT_M: f32 = 2.;
/// How far (m) into the canal a quay may run on to edge a mapped shore that juts out over it, and in
/// what steps.
const QUAY_JUT_M: f64 = 2.5;
const QUAY_JUT_STEP_M: f64 = 0.5;

/// Lays the quays of the walled canals ([`SettlementSource::canal_quays`]) whose middles `key`'s
/// tile holds, once its mapped piers are in.
pub fn lay_canal_quays(source: &SettlementSource, key: SettlementTileKey, survey: &mut Survey) {
    let rect = key.rect();
    let lo = DVec2::from(rect.min_m);
    for quay in source.canal_quays.iter() {
        let middle = quay.ring.iter().sum::<DVec2>() / 4.;
        if middle.cmplt(lo).any() || middle.cmpge(lo + rect.size_m).any() {
            continue;
        }
        let level = quay.level_m as f32;
        let street = quay.ring[2..].iter();
        let ground = street
            .map(|p| timefly_core::terrain::blended_height_m(&source.grid, p.x, p.y) as f32)
            .fold(f32::MIN, f32::max);
        // Out in the lagoon the canal is a channel between shoals.
        if ground <= level {
            continue;
        }
        let paved = ground + QUAY_RISE_M;
        let top = [&survey.pier_decks, &survey.shore]
            .into_iter()
            .filter_map(|decks| decks.height_near(middle.x, middle.y, 1.))
            .fold(paved, |top, deck| top.max(deck + QUAY_OVER_DECK_M))
            - level;
        let [a, b, c, d] = quay.ring;
        let water = -(b - a).perp().normalize_or_zero();
        // Corner by corner, so that a slab meets the next.
        let [a, b] = [a, b].map(|p| {
            let covered = (0..(QUAY_JUT_M / QUAY_JUT_STEP_M) as usize)
                .map(|k| p + water * (k as f64 * QUAY_JUT_STEP_M + 0.1))
                .take_while(|p| survey.shore.near(p.x, p.y, 0.));
            p + water * (covered.count() as f64 * QUAY_JUT_STEP_M)
        });
        let ring = [a, b, c, d];
        push_solid(survey, middle, Solid::quay(ring, level, top));
    }
}

/// One batch of a building frame: its tile, date and the kit its rows are drawn with.
struct Batch<'a> {
    source: &'a SettlementSource,
    key: SettlementTileKey,
    layer: Layer,
    lo: DVec2,
    hi: DVec2,
    basis: FrameBasis,
    age: YearsBp,
    year: YearCe,
    style: timefly_core::settlement::Style,
    kit: timefly_core::settlement::KitId,
    family: &'a crate::kits::KitFamily,
    /// What its houses' chimneys go by, in the lands that have them.
    raising: Option<crate::chimneys::Raising<'a>>,
    /// Whether its houses stand under France's mansards and hips.
    boulevard: bool,
}

/// Where a row stands: its anchor, solid form and half extents as a point.
struct Site {
    anchor: DVec2,
    point: bool,
    form: u8,
    inactive: u8,
    factory_point: bool,
    w: f64,
    l: f64,
    owns: bool,
}

/// One polygon of a row (or a point's square) in tile coordinates.
struct Outline {
    /// Which of the row's polygons it is.
    part: usize,
    rings: Vec<Vec<DVec2>>,
    triangles: Vec<[usize; 3]>,
    flat: Vec<DVec2>,
    min: DVec2,
    max: DVec2,
}

impl Outline {
    /// A deck with four corners, in order round it.
    fn quad(ring: [DVec2; 4]) -> Self {
        Self {
            part: 0,
            triangles: vec![[0, 1, 2], [0, 2, 3]],
            flat: ring.to_vec(),
            min: ring.into_iter().fold(DVec2::INFINITY, DVec2::min),
            max: ring.into_iter().fold(DVec2::NEG_INFINITY, DVec2::max),
            rings: vec![ring.to_vec()],
        }
    }

    fn centroids(&self) -> impl Iterator<Item = DVec2> + '_ {
        self.triangles
            .iter()
            .map(|t| (self.flat[t[0]] + self.flat[t[1]] + self.flat[t[2]]) / 3.)
    }

    fn area_m2(&self) -> f64 {
        let twice = |t: &[usize; 3]| {
            let [a, b, c] = t.map(|i| self.flat[i]);
            (b - a).perp_dot(c - a).abs()
        };
        self.triangles.iter().map(twice).sum::<f64>() * 0.5
    }

    fn on_landmark(&self, source: &SettlementSource) -> bool {
        source.works.displaces_outline(
            [self.min, self.max],
            self.triangles.iter().map(|t| t.map(|i| self.flat[i])),
        )
    }
}

/// Whether `p` lies in a city of canals ([`timefly_core::settlement::city::venice`]).
pub fn in_canal_city(source: &SettlementSource, p: DVec2) -> bool {
    let spec = &source.grid.spec;
    let geo = render_to_geo(spec.frame().basis().local_to_dir(p.x, p.y));
    let (lat, lon) = geo_to_latlon(geo);
    timefly_core::settlement::city::venice::on_foot(lat, lon, spec.snapshot.date())
}

impl<'a> Batch<'a> {
    fn new(source: &'a SettlementSource, key: SettlementTileKey, layer: Layer) -> Self {
        let rect = key.rect();
        let lo = DVec2::from(rect.min_m);
        let basis = source.grid.spec.frame().basis();
        let age = source.grid.spec.snapshot;
        let centre = lo + rect.size_m / 2.;
        let centre_geo = render_to_geo(basis.local_to_dir(centre.x, centre.y));
        let style = style_at(centre_geo, age, Tier::Village);
        // A mapped building in a land of town houses stands in a town of them: the farms round
        // about are seldom mapped.
        let family = |tier, style| family_at(centre_geo, age, tier, style);
        let town_style = style_at(centre_geo, age, Tier::Town);
        let mut town = family(Tier::Town, town_style);
        // Before the present-day survey the mapped buildings are the old ones, among which
        // Europe's cities still stood after 1970.
        let (lat, lon) = geo_to_latlon(centre_geo);
        if town_style == timefly_core::settlement::Style::Metro
            && age.date() < OLD_TOWNS_UNTIL
            && let Some(kept) = europe::kept_at(lat, lon, age.date())
        {
            town = kept.family();
        }
        let kit = source.kits.kits.for_family(if europe::town_family(town) {
            town
        } else {
            family(Tier::Village, style)
        });
        Batch {
            source,
            key,
            layer,
            lo,
            hi: lo + rect.size_m,
            basis,
            age,
            year: age.date(),
            style,
            kit,
            family: source.kits.family(kit),
            raising: crate::chimneys::Raising::at(source, centre),
            boulevard: europe::kept_at(lat, lon, age.date()) == Some(europe::TownHouses::Boulevard),
        }
    }

    /// `row`'s location offset by `delta` quantization units, in the region frame.
    fn project(&self, row: &Row, delta: [i32; 2]) -> Option<DVec2> {
        let geo = latlon_to_geo(
            (f64::from(row.lat) + f64::from(delta[1])) * 1e-7,
            (f64::from(row.lon) + f64::from(delta[0])) * 1e-7,
        );
        self.basis
            .dir_to_local(geo_to_render(geo))
            .map(|(x, z)| DVec2::new(x, z))
    }

    /// Where `row` stands, unless it is out of this tile's reach or on a landmark.
    fn site(&self, row: &Row, (form, inactive): (u8, u8)) -> Option<Site> {
        let anchor = self.project(row, [0, 0])?;
        let point = row.polygons.is_empty();
        let factory_point = point
            && form == 12
            && self.year >= crate::industry::FACTORY_FROM_CE
            && inactive == 0
            && row.min_height == 0.;
        let (w, l) = point_half_extents(row, form, factory_point);
        let reach = if point {
            w.hypot(l)
        } else {
            polygon_reach(row)
        };
        // Curated models already occupy their landmark footprint, and an excavated site's
        // mapped foundations are no houses.
        if self.key.distance_m(anchor) > SURVEY_REACH_M + reach
            || self
                .source
                .works
                .displaces_mapped(anchor, DVec2::X, DVec2::splat(0.1))
            || self.source.works.in_ruins(anchor)
        {
            return None;
        }
        Some(Site {
            anchor,
            point,
            form,
            inactive,
            factory_point,
            w,
            l,
            owns: anchor.cmpge(self.lo).all() && anchor.cmplt(self.hi).all(),
        })
    }

    /// Polygon `p` of `row`, or a point's square, unless it lies beyond the tile's reach.
    fn outline(&self, row: &Row, site: &Site, p: usize) -> Option<Outline> {
        let (rings, triangles) = if site.point {
            let (a, w, l) = (site.anchor, site.w, site.l);
            (
                vec![vec![
                    a + DVec2::new(-w, -l),
                    a + DVec2::new(w, -l),
                    a + DVec2::new(w, l),
                    a + DVec2::new(-w, l),
                ]],
                vec![[0, 1, 2], [0, 2, 3]],
            )
        } else {
            let rings: Option<Vec<Vec<_>>> = row.polygons[p]
                .iter()
                .map(|r| r.iter().map(|&v| self.project(row, v)).collect())
                .collect();
            (rings?, row.caps[p].clone())
        };
        let flat: Vec<_> = rings.iter().flatten().copied().collect();
        let min = flat
            .iter()
            .copied()
            .fold(DVec2::splat(f64::INFINITY), DVec2::min);
        let max = flat
            .iter()
            .copied()
            .fold(DVec2::splat(f64::NEG_INFINITY), DVec2::max);
        if min.cmpgt(self.hi + SURVEY_REACH_M).any() || max.cmplt(self.lo - SURVEY_REACH_M).any() {
            return None;
        }
        Some(Outline {
            part: p,
            rings,
            triangles,
            flat,
            min,
            max,
        })
    }

    /// A works building drawn from the kit for a point mapped as a factory.
    fn factory(&self, row: &Row, site: &Site) -> crate::tile_types::PlacedBuilding {
        use timefly_core::settlement::{
            Building, OrientedRect, architecture::Design, layout::MATERIAL_BAKED_BRICK,
        };
        let (source, anchor) = (self.source, site.anchor);
        let form = Design::Factory.form();
        let seed = (row.id ^ (row.id >> 32)) as u32;
        let climate =
            timefly_core::settlement::climate_at(&source.grid, self.age, anchor.x, anchor.y, seed);
        let footprint = OrientedRect {
            centre: anchor.to_array(),
            half: [site.w, site.l],
            yaw: 0.,
        };
        let mesh = self.family.mesh(form, climate);
        let (ground_m, platform_base_m) =
            crate::tile_types::works_levels(mesh, &footprint, |[x, z]| {
                drawn_ground_m(&source.grid, &source.settings, x, z, 0)
            });
        crate::tile_types::PlacedBuilding {
            building: Building {
                form,
                material: MATERIAL_BAKED_BRICK,
                footprint,
                height_m: if row.height > 0. { row.height } else { 12. },
            },
            ground_m,
            seed,
            kit: self.kit,
            mesh,
            platform_base_m,
            platform: crate::tile_types::PlatformFace::Foundation,
            temperate: climate == timefly_core::settlement::Climate::Temperate,
            band: crate::tile_types::Band::Any,
            block_offset: [0.0; 3],
            chimney: None,
        }
    }

    /// The mapped solid for an owned outline, painting its roof into the survey.
    fn solid(
        &self,
        row: &Row,
        site: &Site,
        outline: Outline,
        footing: Footing,
        survey: &mut Survey,
    ) -> Solid {
        let outline_m2 = outline.area_m2();
        let Outline {
            rings,
            triangles,
            flat,
            min,
            max,
            ..
        } = outline;
        let (form, point) = (site.form, site.point);
        let family = self.family;
        let town = europe::town_family(&family.id);
        let material = if matches!(form, 3 | 6) {
            family.material(timefly_core::settlement::layout::MATERIAL_STONE)
        } else if form == 5 && !town {
            family.material(timefly_core::settlement::layout::MATERIAL_BAKED_BRICK)
        } else if matches!(form, 4 | 5) {
            family.material(timefly_core::settlement::layout::MATERIAL_MONUMENT)
        } else {
            // The layout materials and the monument, not the early towers' dressed stone (a
            // surveyed building's age is unknown). A town of town houses keeps its dressed
            // stone for its churches.
            let mixed = crate::kits::MATERIAL_NAMES.len() + usize::from(!town);
            &family.materials[(row.id as usize / 4) % mixed]
        };
        let seed = (row.id ^ (row.id >> 32)) as u32;
        let broad = Broad::of(row, form, outline_m2, rings[0].len());
        // A house of a town of town houses stands under a pitched roof, whatever its century.
        let shape = match (row.roof_shape, form) {
            (0, 0) if broad.is_some() => 0,
            (0, 0) if town => 2,
            (mapped, _) => roof_shape(mapped, point, form, self.style),
        };
        let top = row.top(form);
        let roof_rise = if row.roof_height > 0. {
            row.roof_height
        } else {
            (top - row.min_height) * 0.25
        };
        let sample = |p: DVec2| match footing {
            Footing::Level(top, _) => top,
            Footing::Ground => {
                drawn_ground_m(&self.source.grid, &self.source.settings, p.x, p.y, 0)
            }
        };
        let base = sample((min + max) * 0.5);
        let (foundation_m, ground_m) = if row.min_height > 0. {
            (base + row.min_height, base)
        } else {
            let lo = flat.iter().map(|&p| sample(p)).fold(base, f32::min);
            let hi = flat.iter().map(|&p| sample(p)).fold(base, f32::max);
            let foot = match footing {
                Footing::Level(_, foot) => foot,
                Footing::Ground => lo - 0.35,
            };
            (foot, hi)
        };
        let shed = broad.is_some_and(|b| b.shed);
        let wall = if shed {
            SHED_WALL
        } else {
            wall_colour(form, site.inactive, self.year, material)
        };
        let roof = if point && form == 3 {
            wall
        } else if let Some(broad) = broad.filter(|_| shape == 0) {
            srgb(broad.covering(seed))
        } else {
            srgb(crate::finishes::roof_mean(material, seed, shape == 0))
        };
        if !point {
            survey.painted_blocks.insert_outline(&rings[0]);
            let raster = Arc::make_mut(&mut survey.roofs);
            for triangle in &triangles {
                raster.triangle(triangle.map(|i| flat[i]), roof, false);
            }
        }
        let mut solid = Solid {
            rings,
            triangles,
            base: row.min_height,
            top,
            ground_m,
            foundation_m,
            form,
            point,
            roof_shape: shape,
            roof_rise: roof_rise.min((top - row.min_height) * 0.9),
            attic: self.attic(row, site, broad, seed),
            facade: if shed {
                None
            } else if town && (matches!(form, 0 | 5) || (form == 6 && self.year >= PALACES_FROM_CE))
            {
                // Among town houses, a mapped block has their storeys of sashes, and a church,
                // alone in the kit's church stone, its tall round-headed lights.
                Some(Facade {
                    seed,
                    material: material.id.0,
                    kit: Some(self.kit),
                })
            } else {
                survey_facade(row, form, self.age, top, material.wall)
            },
            wall,
            roof,
            chimney: None,
        };
        if outline_m2 <= HOUSE_M2 {
            solid.chimney = self.chimney(&solid, seed);
        }
        solid
    }

    /// The chimney of a mapped house of `seed`, where its land and year have them.
    fn chimney(&self, solid: &Solid, seed: u32) -> Option<crate::chimneys::Mapped> {
        let raising = self.raising.as_ref()?;
        // An attic's roof is cut once its neighbours are known, too late to seat a stack on it.
        let house = solid.form == 0
            && solid.attic.is_none()
            && !solid.point
            && solid.base == 0.
            && (2.6..=HOUSE_TOP_M).contains(&solid.top)
            && solid.facade.is_some();
        let (ridge, fall) = house.then(|| solid.ridge())??;
        raising.of_mapped(self.kit, seed, ridge, [solid.top, fall])
    }
}

/// Ordinary buildings this broad (m²) since [`BROAD_FROM_CE`] are works, stores, depots and
/// schools under flat roofs, never houses under tile.
const BROAD_M2: f64 = 2500.;
const BROAD_FROM_CE: YearCe = YearCe(1880.);
/// The height (m) of one mapped without any: the median of the 117 with a height in the packs
/// round Staten Island.
const BROAD_HEIGHT_M: f32 = 10.5;
/// From this area (m²) and year, one of plain outline and under this height (m) is a warehouse:
/// windowless walls of pale panels.
const SHED_M2: f64 = 10_000.;
const SHED_FROM_CE: YearCe = YearCe(1950.);
const SHED_CORNERS: usize = 12;
const SHED_TOP_M: f32 = 20.;
const SHED_WALL: [u8; 3] = [198, 200, 198];
/// Large roofs are white membrane from here on.
const MEMBRANE_FROM_CE: YearCe = YearCe(1990.);

/// A mapped building far too broad for a house.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Broad {
    shed: bool,
    membrane: bool,
}

impl Broad {
    /// `row`, drawn as `form` on an outline of `area_m2` with `corners`, if it is broad.
    fn of(row: &Row, form: u8, area_m2: f64, corners: usize) -> Option<Broad> {
        if form != 0 || area_m2 < BROAD_M2 || !since(row, BROAD_FROM_CE) {
            return None;
        }
        Some(Broad {
            shed: area_m2 >= SHED_M2
                && corners <= SHED_CORNERS
                && row.top(form) < SHED_TOP_M
                && since(row, SHED_FROM_CE),
            membrane: YearCe(row.start) >= MEMBRANE_FROM_CE,
        })
    }

    /// Its flat roof's colour (linear).
    fn covering(self, seed: u32) -> Vec3 {
        if self.membrane {
            crate::finishes::MEMBRANE
        } else {
            crate::finishes::flat_covering(seed)
        }
    }
}

/// Whether `row` was built in or after `year`, or at an unknown date: a start of 0, drawn from
/// 1960 on only ([`corrections::misdated`]).
fn since(row: &Row, year: YearCe) -> bool {
    YearCe(row.start) >= year || row.start == 0.
}

/// Half the width and length of a point's square: measured, a factory's, or by form.
fn point_half_extents(row: &Row, form: u8, factory_point: bool) -> (f64, f64) {
    let half = match form {
        3 => 0.65,
        4 => 3.,
        5 => 6.,
        6 => 10.,
        _ => 4.,
    };
    let side = |measured: f64, factory: f64| {
        if measured > 0. {
            measured / 2.
        } else if factory_point {
            factory
        } else {
            half
        }
    };
    (side(row.width, 10.), side(row.length, 6.))
}

/// How far `row`'s polygons reach from its anchor, in metres (over-estimated).
fn polygon_reach(row: &Row) -> f64 {
    // One quantization unit is at most 1.12 cm at the equator.
    row.polygons
        .iter()
        .flatten()
        .flatten()
        .map(|p| (f64::from(p[0]).abs() + f64::from(p[1]).abs()) * 0.0113)
        .fold(0., f64::max)
}

/// The calendar year from which a palace or a castle in a town has a house's windows: the
/// Renaissance's, no longer built to be held.
const PALACES_FROM_CE: YearCe = YearCe(1600.);

/// The mapped buildings of a present-day town before this year are its old houses.
const OLD_TOWNS_UNTIL: YearCe = YearCe(2000.);

/// The roof drawn for a mapped `shape` (0 when unmapped) of `form`.
fn roof_shape(shape: u8, point: bool, form: u8, style: timefly_core::settlement::Style) -> u8 {
    use timefly_core::settlement::Style;
    match (shape, point, form) {
        (0, _, 9..=12 | 16) => 2,
        (0, true, 3) => 0,
        (0, true, 4) => 4,
        (0, _, 5) => 2,
        (0, _, 0) if matches!(style, Style::Medieval | Style::Colonial) => 2,
        (shape, _, _) => shape,
    }
}

/// Wall colour: grey for disused works, brick for industrial-age factories, else the kit's.
fn wall_colour(
    form: u8,
    inactive: u8,
    year: YearCe,
    material: &crate::kits::KitMaterial,
) -> [u8; 3] {
    match (form, inactive, year >= YearCe(1800.0)) {
        (9..=12 | 16, 1, _) => [122, 119, 110],
        (12, _, true) => [156, 98, 77],
        _ => tinted(material.wall, material.wall_tint),
    }
}

pub const CHUNK_M: f64 = 400.;
pub const MESH_RANGE_M: f64 = 3200.;
/// `surface` under `tint`, as the shader multiplies them (in linear light), in sRGB.
fn tinted(surface: crate::textures::Surface, tint: [f32; 3]) -> [u8; 3] {
    srgb(crate::textures::mean_linear(surface, tint))
}

fn srgb(linear: Vec3) -> [u8; 3] {
    linear.to_array().map(timefly_texgen::linear_to_srgb)
}

fn convex_quad(points: &[Vec2]) -> bool {
    let turns: [f32; 4] = std::array::from_fn(|i| {
        (points[(i + 1) % 4] - points[i]).perp_dot(points[(i + 2) % 4] - points[(i + 1) % 4])
    });
    turns.iter().all(|&t| t > 0.) || turns.iter().all(|&t| t < 0.)
}

// Sample water within the actual deck, including its interior. At a mixed
// land/water edge prefer the deepest sample over a marginal bank texel.
fn pier_level(samples: impl Iterator<Item = timefly_core::terrain::WaterSample>) -> Option<f32> {
    samples
        .filter(|w| w.ribbon_m >= 0. && w.thickness_m > 0.)
        .max_by(|a, b| a.thickness_m.total_cmp(&b.thickness_m))
        .map(|w| w.level_m)
}

/// Only ordinary, mapped buildings in the metro era. Older surviving
/// masonry gets punched windows even when it rises above the tower cutoff.
fn survey_facade(
    row: &Row,
    form: u8,
    age: YearsBp,
    top: f32,
    wall: crate::textures::Surface,
) -> Option<Facade> {
    use timefly_core::settlement::city::skyline::TOWER_M;
    use timefly_core::settlement::layout::{
        MATERIAL_BAKED_BRICK, MATERIAL_MONUMENT, MATERIAL_MUD_BRICK,
    };
    use timefly_core::settlement::styles::METRO_FROM;
    if age > METRO_FROM
        || !matches!(form, 0 | 4..=6)
        || row.polygons.is_empty()
        || row.start < 1800.
    {
        return None;
    }
    let seed = (row.id ^ (row.id >> 32)) as u32;
    let material = if form == 6 {
        timefly_core::settlement::layout::MATERIAL_STONE
    } else if form == 5 {
        MATERIAL_BAKED_BRICK
    } else if top >= TOWER_M && row.start >= 1970. {
        MATERIAL_MONUMENT
    } else if matches!(
        wall,
        crate::textures::Surface::BakedBrick | crate::textures::Surface::Timber
    ) {
        MATERIAL_BAKED_BRICK
    } else {
        MATERIAL_MUD_BRICK
    };
    Some(Facade {
        seed,
        material: material.0,
        kit: None,
    })
}

impl Solid {
    /// A common freeboard keeps joined deck fingers and attached structures
    /// level even where the terrain grid smooths a narrow pier into open sea.
    fn pier(
        id: u64,
        rings: Vec<Vec<DVec2>>,
        triangles: Vec<[usize; 3]>,
        deck: bool,
        height: f32,
        pier: Pier,
    ) -> Self {
        let (level, freeboard) = (pier.level, pier.freeboard_m());
        let (side, top) = pier.colours();
        let facade = (!deck).then_some(Facade {
            seed: (id ^ (id >> 32)) as u32,
            material: timefly_core::settlement::layout::MATERIAL_MUD_BRICK.0,
            kit: None,
        });
        Self {
            rings,
            triangles,
            base: if deck { 0. } else { freeboard },
            top: if deck { freeboard } else { freeboard + height },
            ground_m: level,
            foundation_m: level + if deck { -0.25 } else { freeboard },
            form: if deck { 15 } else { 0 },
            point: false,
            roof_shape: 0,
            roof_rise: 0.,
            attic: None,
            facade,
            wall: if deck { side } else { [138, 134, 128] },
            roof: if deck { top } else { [128, 130, 126] },
            chimney: None,
        }
    }

    /// A slab of a canal's stone quay, its top `top` (m) over the water at `level`.
    fn quay(ring: [DVec2; 4], level: f32, top: f32) -> Self {
        let deck = Pier {
            level,
            kind: PierKind::Quay,
        };
        Self {
            top,
            foundation_m: level - QUAY_FOOT_M,
            ..Self::pier(
                0,
                vec![ring.to_vec()],
                vec![[0, 1, 2], [0, 2, 3]],
                true,
                0.,
                deck,
            )
        }
    }

    /// Whether it stands under a pitched roof.
    fn pitched(&self) -> bool {
        matches!(self.roof_shape, 2..=4)
            && self.rings.len() == 1
            && self.rings[0].len() == 4
            && !matches!(self.form, 1 | 2)
            && {
                let from = self.rings[0][0];
                let flat = self.rings[0].iter().map(|p| (*p - from).as_vec2());
                convex_quad(&flat.collect::<Vec<_>>())
            }
    }

    /// The height (m) of its walls' tops over its ground.
    fn wall_top(&self) -> f32 {
        if self.attic.is_some() || self.pitched() {
            self.top - self.roof_rise
        } else {
            self.top
        }
    }

    pub fn draw(
        &self,
        origin: DVec2,
        meshes: &mut HashMap<[u8; 3], Builder>,
        facades: &mut Facades,
        obstacles: &mut Vec<Obstacle>,
    ) {
        let flat: Vec<_> = self
            .rings
            .iter()
            .flatten()
            .map(|p| (*p - origin).as_vec2())
            .collect();
        let centre = flat.iter().copied().sum::<Vec2>() / flat.len() as f32;
        let taper = if self.point && self.form == 3 {
            0.72
        } else {
            1.
        };
        let (pitched, eaves) = (self.pitched(), self.wall_top());
        let d = SolidDraw {
            solid: self,
            flat,
            centre,
            offset_m: Vec3::new(origin.x as f32, 0., origin.y as f32),
            taper,
            eaves,
        };
        match self.form {
            16 => d.wheel(meshes.entry([93, 71, 51]).or_default(), obstacles),
            9 => d.shaft_frame(meshes.entry([95, 78, 60]).or_default(), obstacles),
            WINDMILL => d.sails(meshes.entry([105, 83, 60]).or_default(), obstacles),
            _ => {}
        }
        d.walls(meshes, facades, obstacles);
        if matches!(self.form, 1 | 2) {
            return;
        }
        if let Some(attic) = &self.attic {
            d.attic_roof(attic, meshes, obstacles);
            return;
        }
        let roof = meshes.entry(self.roof).or_default();
        if pitched {
            d.pitched_roof(roof, obstacles);
        } else {
            d.flat_roof(roof, obstacles);
        }
        if let Some(chimney) = &self.chimney {
            chimney.draw(origin, self.ground_m, meshes);
            obstacles.push(chimney.obstacle(self.ground_m));
        }
    }

    /// The middle of its chimney's mouth in the region, and when that smokes.
    pub fn chimney_mouth(&self) -> Option<(bevy_math::DVec3, chimneys::Smoke)> {
        let c = self.chimney.as_ref()?;
        Some((c.mouth(self.ground_m), c.chimney.smoke))
    }

    /// The ends of its ridge (region-local) and how far (m) its roof falls for each metre from
    /// it; for a flat roof, of a line along its longest wall through its broadest part.
    fn ridge(&self) -> Option<([DVec2; 2], f32)> {
        let ring = self.rings.first()?;
        if self.pitched() {
            let mut corners: [DVec2; 4] = ring[..].try_into().ok()?;
            if corners[0].distance_squared(corners[1]) > corners[1].distance_squared(corners[2]) {
                corners.rotate_left(1);
            }
            let [a, b, c, d] = corners;
            let mid = corners.iter().sum::<DVec2>() / 4.;
            let inset = ridge_inset(self.roof_shape);
            let end = |p: DVec2, q: DVec2| ((p + q) * 0.5).lerp(mid, f64::from(inset));
            let across = (a.distance(b) + c.distance(d)) as f32 / 4.;
            return Some(([end(a, b), end(c, d)], self.roof_rise / across.max(0.1)));
        }
        let points: Vec<DVec2> = self.rings.iter().flatten().copied().collect();
        let area = |t: &[usize; 3]| {
            let [a, b, c] = t.map(|i| points[i]);
            (b - a).perp_dot(c - a).abs()
        };
        let broad = (self.triangles.iter()).max_by(|s, t| area(s).total_cmp(&area(t)))?;
        let [a, b, c] = broad.map(|i| points[i]);
        let walls = ring.iter().zip(ring.iter().cycle().skip(1));
        let long = walls
            .map(|(p, q)| *q - *p)
            .max_by(|p, q| p.length_squared().total_cmp(&q.length_squared()))?;
        let mid = (a + b + c) / 3.;
        Some(([mid - long / 8., mid + long / 8.], 0.))
    }
}

/// How far a pitched roof's ridge ends short of the ends of the house, as a share of the way to
/// its middle.
fn ridge_inset(roof_shape: u8) -> f32 {
    match roof_shape {
        4 => 1.,
        3 => 0.4,
        _ => 0.,
    }
}

/// A box obstacle round the member `a`–`b` of `radius`, offset into the region by `offset_m`.
/// Ruins and construction frames have no closed roof: their interiors stay open, including the
/// space between unfinished posts.
fn member(out: &mut Vec<Obstacle>, offset_m: Vec3, a: Vec3, b: Vec3, radius: f32) {
    let d = b - a;
    out.push(Obstacle::OrientedBox {
        centre_m: ((a + b) * 0.5 + offset_m).as_dvec3(),
        half_m: Vec3::new(
            (d.xz().length() * 0.5).max(radius),
            (d.y.abs() * 0.5).max(radius),
            radius,
        ),
        yaw: (-d.z).atan2(d.x),
    });
}

/// A [`Solid`] being drawn at a chunk's origin: its footprint's points (chunk-local), their
/// centre, the chunk's offset, how far its walls taper toward the top, and its eaves' height.
struct SolidDraw<'a> {
    solid: &'a Solid,
    flat: Vec<Vec2>,
    centre: Vec2,
    offset_m: Vec3,
    taper: f32,
    eaves: f32,
}

impl SolidDraw<'_> {
    fn vec3(&self, v: Vec2, h: f32) -> Vec3 {
        Vec3::new(v.x, self.solid.ground_m + h, v.y)
    }

    /// A footprint point at the eaves, tapered toward the centre.
    fn top(&self, p: Vec2) -> Vec3 {
        self.vec3(self.centre + (p - self.centre) * self.taper, self.eaves)
    }

    fn bottom(&self, p: Vec2) -> Vec3 {
        Vec3::new(p.x, self.solid.foundation_m, p.y)
    }

    /// A timber drawn as a prism, collided as boxes along it: slender diagonal mill and mine
    /// timbers must leave the surrounding air clear, so the overhang of each upright box is
    /// bounded along the shorter axis.
    fn timber(&self, mesh: &mut Builder, out: &mut Vec<Obstacle>, a: Vec3, b: Vec3, radius: f32) {
        mesh.prism(a, b, radius);
        let d = b - a;
        let run = d.xz().length();
        let steps = (d.y.abs().min(run) / (2. * radius)).ceil().clamp(1., 64.) as usize;
        let pad = radius / d.length().max(0.001);
        let extra = d.xz().normalize_or_zero() * (pad * d.y.abs());
        let extra = Vec3::new(extra.x, pad * run * d.y.signum(), extra.y);
        for i in 0..steps {
            member(
                out,
                self.offset_m,
                a.lerp(b, i as f32 / steps as f32) - extra,
                a.lerp(b, (i + 1) as f32 / steps as f32) + extra,
                radius,
            );
        }
    }

    /// A vertical timber wheel on the outer wall of a documented watermill.
    fn wheel(&self, mesh: &mut Builder, out: &mut Vec<Obstacle>) {
        let radius = (self.solid.top * 0.35).clamp(1., 3.5);
        let east = self
            .flat
            .iter()
            .map(|v| v.x)
            .fold(f32::NEG_INFINITY, f32::max);
        let hub = self.vec3(Vec2::new(east + 0.5, self.centre.y), radius);
        let spoke = |i: usize| {
            let angle = std::f32::consts::TAU * i as f32 / 12.;
            hub + radius * Vec3::new(0., angle.cos(), angle.sin())
        };
        for i in 0..12 {
            self.timber(mesh, out, hub, spoke(i), 0.10);
            self.timber(mesh, out, spoke(i), spoke(i + 1), 0.22);
        }
    }

    /// The timber A-frame over a shaft entrance, at the scale of the mapped building.
    fn shaft_frame(&self, mesh: &mut Builder, out: &mut Vec<Obstacle>) {
        let top = self.solid.top;
        let span = self
            .flat
            .iter()
            .map(|p| p.distance(self.centre))
            .fold(0., f32::max)
            .clamp(1., 4.);
        let beam = |x, z, h| self.vec3(self.centre + Vec2::new(x, z), h);
        for z in [-span * 0.5, span * 0.5] {
            let crown = beam(0., z, top + span);
            for x in [-span, span] {
                self.timber(mesh, out, beam(x, z, top * 0.65), crown, 0.18);
            }
        }
        self.timber(
            mesh,
            out,
            beam(0., -span * 0.5, top + span),
            beam(0., span * 0.5, top + span),
            0.22,
        );
    }

    /// Four timber sails attached to the mill tower just below its cap.
    fn sails(&self, mesh: &mut Builder, out: &mut Vec<Obstacle>) {
        let top = self.solid.top;
        let north = self
            .flat
            .iter()
            .map(|v| v.y)
            .fold(f32::NEG_INFINITY, f32::max);
        let hub = self.vec3(Vec2::new(self.centre.x, north + 0.4), top * 0.82);
        for i in 0..4 {
            let angle = 0.45 + i as f32 * std::f32::consts::FRAC_PI_2;
            let axis = Vec3::new(angle.cos(), angle.sin(), 0.) * top * 0.57;
            self.timber(mesh, out, hub, hub + axis, 0.18);
            self.timber(mesh, out, hub + axis * 0.45, hub + axis, 0.46);
        }
    }

    /// A slab under an upward-facing face: the upward-facing walls of a tapered tower cover
    /// the footprint between its wide base and narrow roof, so those faces are extruded too.
    fn fill(&self, out: &mut Vec<Obstacle>, face: [Vec3; 3]) {
        let top = face.map(|v| v + self.offset_m);
        if (top[1] - top[0]).cross(top[2] - top[0]).y > 1e-6
            && self.solid.foundation_m < self.solid.ground_m + self.eaves
        {
            out.push(Obstacle::Slab {
                top,
                bottom: SlabBottom::Foundation(self.solid.foundation_m),
            });
        }
    }

    /// Every ring's walls, wound outward on the outer ring and inward round holes.
    fn walls(
        &self,
        meshes: &mut HashMap<[u8; 3], Builder>,
        facades: &mut Facades,
        out: &mut Vec<Obstacle>,
    ) {
        let mut offset = 0;
        for (r, ring) in self.solid.rings.iter().enumerate() {
            let slice = &self.flat[offset..offset + ring.len()];
            let positive = slice
                .iter()
                .zip(slice.iter().cycle().skip(1))
                .map(|(a, b)| a.perp_dot(*b))
                .sum::<f32>()
                > 0.;
            for i in 0..slice.len() {
                let (mut a, mut b) = (slice[i], slice[(i + 1) % slice.len()]);
                if positive != (r == 0) {
                    std::mem::swap(&mut a, &mut b);
                }
                self.wall(meshes, facades, out, a, b);
            }
            offset += ring.len();
        }
    }

    /// The wall from `a` to `b`: a facade where one is surveyed and the wall is a storey high,
    /// open posts and beams for a construction phase, a broken remnant for a ruin, else a
    /// plain wall.
    fn wall(
        &self,
        meshes: &mut HashMap<[u8; 3], Builder>,
        facades: &mut Facades,
        out: &mut Vec<Obstacle>,
        a: Vec2,
        b: Vec2,
    ) {
        let s = self.solid;
        if self.taper < 1. {
            self.fill(out, [self.bottom(a), self.top(a), self.top(b)]);
            self.fill(out, [self.bottom(a), self.top(b), self.bottom(b)]);
        }
        if !matches!(s.form, 1 | 2)
            && let Some(facade) = s.facade
            && self.eaves - s.base >= 2.6
        {
            facades.entry(facade.kit).or_default().push(
                [self.bottom(a), self.top(a), self.top(b), self.bottom(b)],
                s.ground_m + s.base,
                facade.seed,
                facade.material,
            );
            return;
        }
        let walls = meshes.entry(s.wall).or_default();
        match s.form {
            2 => self.frame(walls, out, a, b),
            1 => self.remnant(walls, out, a, b),
            _ => walls.add(
                &[self.bottom(a), self.top(a), self.top(b), self.bottom(b)],
                &[[0, 1, 2], [0, 2, 3]],
            ),
        }
    }

    /// Open posts and beams distinguish a construction phase from a finished wall.
    fn frame(&self, walls: &mut Builder, out: &mut Vec<Obstacle>, a: Vec2, b: Vec2) {
        let s = self.solid;
        let beam = ((s.top - s.base) * 0.035).clamp(0.12, 0.45);
        member(out, self.offset_m, self.bottom(a), self.top(a), beam);
        member(out, self.offset_m, self.top(a), self.top(b), beam);
        walls.prism(self.bottom(a), self.top(a), beam);
        walls.prism(self.top(a), self.top(b), beam);
    }

    /// A ruin's wall, broken off at an uneven height, collided in steps along its top.
    fn remnant(&self, walls: &mut Builder, out: &mut Vec<Obstacle>, a: Vec2, b: Vec2) {
        let s = self.solid;
        let remnant = |p: Vec2| {
            let fraction = 0.45 + 0.55 * (p.x * 0.65 + p.y * 0.27).sin().abs();
            self.vec3(p, s.base + (s.top - s.base) * fraction)
        };
        let height = remnant(a).y - remnant(b).y;
        let steps = (height.abs() / 0.4).ceil().clamp(1., 32.) as usize;
        for j in 0..steps {
            let t = j as f32 / steps as f32;
            let end = (j + 1) as f32 / steps as f32;
            let h = remnant(a).y.lerp(remnant(b).y, (t + end) * 0.5);
            member(
                out,
                self.offset_m,
                self.bottom(a.lerp(b, t)),
                self.bottom(a.lerp(b, end)).with_y(h),
                0.1,
            );
        }
        walls.add(
            &[self.bottom(a), remnant(a), remnant(b), self.bottom(b)],
            &[[0, 1, 2], [0, 2, 3], [0, 2, 1], [0, 3, 2]],
        );
    }

    /// A roof panel, drawn and extruded: exactly the triangulation used for drawing, so holes
    /// in the polygon remain courtyards and gable end faces have no footprint.
    fn panel(&self, roof: &mut Builder, out: &mut Vec<Obstacle>, [a, b, c]: [Vec3; 3]) {
        roof.add(&[a, b, c], &[[0, 1, 2]]);
        self.fill(out, [a, b, c]);
    }

    /// A pitched roof over a quad: ridge endpoints sit above the midpoints of the two short
    /// edges. A hipped roof sets them back; a pyramid brings both to the centre.
    fn pitched_roof(&self, roof: &mut Builder, out: &mut Vec<Obstacle>) {
        let mut corners: [Vec2; 4] = self.flat[..].try_into().expect("quad roof");
        if corners[0].distance_squared(corners[1]) > corners[1].distance_squared(corners[2]) {
            corners.rotate_left(1);
        }
        let inset = ridge_inset(self.solid.roof_shape);
        let ridge =
            |a: Vec2, b: Vec2| self.vec3(((a + b) * 0.5).lerp(self.centre, inset), self.solid.top);
        let [a, b, c, d] = corners;
        let points = [
            self.top(a),
            self.top(b),
            self.top(c),
            self.top(d),
            ridge(a, b),
            ridge(c, d),
        ];
        let middle = self.vec3(self.centre, self.eaves);
        for tri in [
            [0, 1, 4],
            [1, 2, 5],
            [1, 5, 4],
            [2, 3, 5],
            [3, 0, 4],
            [3, 4, 5],
        ] {
            let [a, mut b, mut c] = tri.map(|i| points[i]);
            // Include the inward-wound gable end on either orientation of a mapped ring.
            let normal = (b - a).cross(c - a);
            if normal.y.abs() < 0.0001 {
                if normal.dot(a - middle) < 0. {
                    std::mem::swap(&mut b, &mut c);
                }
            } else if normal.y < 0. {
                std::mem::swap(&mut b, &mut c);
            }
            self.panel(roof, out, [a, b, c]);
        }
    }

    /// A flat roof over the footprint's triangulation, every panel facing up.
    fn flat_roof(&self, roof: &mut Builder, out: &mut Vec<Obstacle>) {
        let points: Vec<_> = self.flat.iter().map(|&v| self.top(v)).collect();
        self.lid(roof, out, &points);
    }

    /// The footprint's triangulation over `points`, its points at the top.
    fn lid(&self, roof: &mut Builder, out: &mut Vec<Obstacle>, points: &[Vec3]) {
        for t in &self.solid.triangles {
            let [a, mut b, mut c] = t.map(|i| points[i]);
            if (b - a).cross(c - a).y < 0. {
                std::mem::swap(&mut b, &mut c);
            }
            self.panel(roof, out, [a, b, c]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quay(level: f32) -> Pier {
        Pier {
            level,
            kind: PierKind::Deck,
        }
    }

    /// Each layer has its own directory, and roads are told apart from buildings.
    #[test]
    fn each_layer_reads_its_own_directory() {
        let all = Layer::ALL;
        // `ALL` holds each variant once: the last one's number is its length less one.
        assert_eq!(Layer::Power as usize + 1, all.len());
        assert!(all.iter().enumerate().all(|(i, l)| *l as usize == i));
        let dirs: std::collections::HashSet<_> = all.iter().map(|l| l.directory()).collect();
        assert_eq!(dirs.len(), all.len());
        for l in all {
            assert_eq!(l.is_road(), l.directory().ends_with("roads"), "{l:?}");
        }
    }

    #[test]
    fn tapered_walls_and_exposed_timbers_follow_their_mesh() {
        let mut solid = Solid::pier(
            1,
            vec![vec![
                DVec2::new(-5., -5.),
                DVec2::new(5., -5.),
                DVec2::new(5., 5.),
                DVec2::new(-5., 5.),
            ]],
            vec![[0, 1, 2], [0, 2, 3]],
            false,
            10.,
            quay(0.),
        );
        solid.top = 10.;
        solid.foundation_m = 0.;
        solid.point = true;
        let mut hit = |form, at: Vec3| {
            solid.form = form;
            let mut out = vec![];
            solid.draw(
                DVec2::ZERO,
                &mut HashMap::new(),
                &mut Facades::default(),
                &mut out,
            );
            out.iter().any(|o| o.holds(at.as_dvec3(), 0.1))
        };
        for x in [-2.9, 2.9] {
            assert!(hit(3, Vec3::new(x, 5., 0.)));
            assert!(hit(3, Vec3::new(x, 8., 0.)));
        }
        for x in [-4.2, 4.2] {
            assert!(!hit(3, Vec3::new(x, 8., 0.)));
        }
        assert!(hit(9, Vec3::new(0., 14., 0.)));
        assert!(hit(16, Vec3::new(5.5, 7., 0.)));
        assert!(hit(11, Vec3::new(4.5, 10.38, 5.4)));
        assert!(!hit(11, Vec3::new(4.5, 8., 5.4)));
    }

    #[test]
    fn surveyed_roofs_follow_the_pitch_and_leave_the_raised_floor_open() {
        let origin = DVec2::new(400., -800.);
        let corners =
            [(0., 0.), (12., 0.), (12., 6.), (0., 6.)].map(|(x, z)| origin + DVec2::new(x, z));
        let mut solid = Solid::pier(
            1,
            vec![corners.to_vec()],
            vec![[0, 1, 2], [0, 2, 3]],
            false,
            10.,
            quay(0.),
        );
        solid.foundation_m = 4.;
        solid.base = 4.;
        solid.top = 12.;
        solid.roof_shape = 2;
        solid.roof_rise = 3.;
        let boxes = |s: &Solid| {
            let mut out = Vec::new();
            s.draw(
                origin,
                &mut HashMap::new(),
                &mut Facades::default(),
                &mut out,
            );
            out
        };
        let hit = |obs: &[Obstacle], x, y, z| {
            obs.iter()
                .any(|o| o.holds(bevy_math::DVec3::new(origin.x + x, y, origin.y + z), 0.1))
        };
        let roof = boxes(&solid);
        assert!(!hit(&roof, 5., 3., 3.));
        assert!(hit(&roof, 5., 4.1, 3.) && hit(&roof, 5., 11., 3.));
        assert!(!hit(&roof, 5., 11., 0.25));
        for form in [1, 2] {
            solid.form = form;
            let open = boxes(&solid);
            assert!(hit(&open, 0., 5., 0.));
            assert!(!hit(&open, 5., 5., 3.));
            assert_eq!(hit(&open, 5., 5., 0.), form == 1);
        }
    }

    #[test]
    fn survey_collision_keeps_holes_in_the_roof_triangulation() {
        let rings = [5., 2.].map(|r| {
            vec![
                DVec2::new(-r, -r),
                DVec2::new(r, -r),
                DVec2::new(r, r),
                DVec2::new(-r, r),
            ]
        });
        let triangles = (0..4)
            .flat_map(|a| {
                let b = (a + 1) % 4;
                [[a, b, b + 4], [a, b + 4, a + 4]]
            })
            .collect();
        let solid = Solid::pier(1, rings.to_vec(), triangles, false, 10., quay(0.));
        let mut out = Vec::new();
        solid.draw(
            DVec2::ZERO,
            &mut HashMap::new(),
            &mut Facades::default(),
            &mut out,
        );
        for x in [0., 3., -4., 6.] {
            let p = bevy_math::DVec3::new(x, 5., 0.);
            assert_eq!(out.iter().any(|o| o.holds(p, 0.1)), x == 3. || x == -4.);
        }
    }

    #[test]
    fn generated_height_varies_only_for_unmeasured_whole_houses() {
        let mut row: Row = serde_json::from_str(
            "[37,1900,2027,0,0,[[[[0,0],[1,0],[0,1]]]],[[[0,1,2]]],0,0,0,0,0,0,0]",
        )
        .unwrap();
        let first = row.top(0);
        assert!((4.0..=6.0).contains(&first));
        row.id += 4;
        assert_ne!(row.top(0), first);
        row.id -= 4;
        assert_eq!(row.top(0), first);
        assert_eq!(row.top(4), 17.);
        row.part = 1;
        assert_eq!(row.top(0), 5.);
        row.part = 0;
        row.height = 5.;
        assert_eq!(row.top(0), 5.);
        // A house of 1754 on the Île de la Cité, 10 m by 11, and the shed in its yard.
        let mut row: Row = serde_json::from_str(
            "[37,1754,1850,23480000,488550000,[[[[0,0],[1400,0],[1400,1000],[0,1000]]]],[[[0,1,2],[0,2,3]]],0,0,0,0,0,0,0]",
        )
        .unwrap();
        assert!((13.0..=18.0).contains(&row.top(0)));
        row.polygons = vec![vec![vec![[0, 0], [300, 0], [300, 200], [0, 200]]]];
        assert!(row.top(0) <= 6.);
    }

    #[test]
    fn metro_windows_are_only_for_completed_building_polygons() {
        use crate::textures::Surface;
        use timefly_core::settlement::layout::{
            MATERIAL_BAKED_BRICK, MATERIAL_MONUMENT, MATERIAL_MUD_BRICK,
        };
        let mut row: Row = serde_json::from_str(
            "[37,1990,2027,0,0,[[[[0,0],[1,0],[0,1]]]],[[[0,1,2]]],60,0,0,0,0,0,0]",
        )
        .unwrap();
        let facade = |r: &Row| {
            survey_facade(r, 0, YearsBp(0.), 60., Surface::BakedBrick).map(|f| f.material)
        };
        assert_eq!(facade(&row), Some(MATERIAL_MONUMENT.0));
        assert_eq!(
            survey_facade(&row, 0, YearsBp(0.), 12., Surface::Whitewash),
            Some(Facade {
                seed: 37,
                material: MATERIAL_MUD_BRICK.0,
                kit: None
            })
        );
        for form in (1..=3).chain(7..=16) {
            assert_eq!(
                survey_facade(&row, form, YearsBp(0.), 60., Surface::BakedBrick),
                None
            );
        }
        for form in 4..=6 {
            assert!(
                survey_facade(&row, form, YearsBp(0.), 60., Surface::BakedBrick).is_some(),
                "form {form} should get a textured facade"
            );
        }
        row.start = 1900.;
        assert_eq!(facade(&row), Some(MATERIAL_BAKED_BRICK.0));
        assert_eq!(
            survey_facade(&row, 0, YearsBp(90.), 60., Surface::BakedBrick),
            None
        );
        row.start = 1650.;
        assert_eq!(facade(&row), None);
        row.start = 2000.;
        row.polygons.clear();
        assert_eq!(facade(&row), None);
    }

    #[test]
    fn only_active_landmarks_replace_their_mapped_building() {
        let (&key, _) = CURATED
            .iter()
            .find(|(_, id)| id.as_str() == "space-needle")
            .unwrap();
        let covered = |year, layer, key| {
            let spec = timefly_core::region::grid::RegionSpec::new(
                geo_to_render(latlon_to_geo(47.6205063, -122.3493036)),
                YearsBp::of_year(year),
                7,
            );
            let placed = timefly_core::landmarks::for_region(&spec);
            covered_by_landmark(layer, key, placed.iter())
        };
        assert!(!covered(1961, Layer::Buildings, key));
        assert!(covered(1962, Layer::Buildings, key));
        assert!(!covered(1962, Layer::Industry, key));
        assert!(!covered(1962, Layer::Buildings, 0));
    }

    #[test]
    #[ignore = "requires the pinned OSM packs from packaging/fetch_osm_history.py"]
    fn dated_osm_adds_a_chapel_and_a_road_only_during_their_intervals() {
        use timefly_core::settlement::city::survey::nearby_osm_packs;
        let at = |year| nearby_osm_packs(43.732, 7.421, 0.005, year);
        assert_eq!(at(YearCe(2026.)), (vec![], vec![]));
        let (buildings, roads) = at(YearCe(1991.));
        let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../timefly/assets");
        let load = |name: String| Pack::parse(&std::fs::read(assets.join(name)).unwrap()).unwrap();
        // Monaco's Chapelle de la Miséricorde and the Serravalle tunnel.
        assert!(buildings.into_iter().any(|id| {
            let pack = load(format!("osm-buildings/{id}.ohb"));
            pack.0.iter().any(|frame| {
                frame.rows().unwrap().iter().any(|row| {
                    row.id == (1 << 48) + 196_838_577
                        && !row.polygons.is_empty()
                        && !active(row.start, row.end, YearCe(1638.))
                        && active(row.start, row.end, YearCe(1776.))
                })
            })
        }));
        assert!(roads.into_iter().any(|id| {
            let pack = load(format!("osm-roads/{id}.rds"));
            pack.0.iter().any(|frame| {
                frame.road_rows().unwrap().iter().any(|row| {
                    row.id == (1 << 48) + 372_365_257
                        && !active(row.start, row.end, YearCe(1929.))
                        && active(row.start, row.end, YearCe(1991.))
                })
            })
        }));
    }

    #[test]
    fn shipped_frames_select_the_courtyard_and_the_dated_point() {
        let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../timefly/assets/ohm-buildings");
        let cases = [
            (47.6039244, -122.3307039, 1888., 8331253620, true),
            (20.9664359, -89.623144, 1900., 11747018, false),
        ];
        for (lat, lon, year, id, point) in cases {
            let mut found = false;
            for i in nearby_frames(lat, lon, 0.001, YearCe(year)) {
                let bytes =
                    std::fs::read(assets.join(format!("{}.ohb", i / FRAMES_PER_PACK))).unwrap();
                let pack = Pack::parse(&bytes).unwrap();
                if let Some(row) = pack.0[i % FRAMES_PER_PACK]
                    .rows()
                    .unwrap()
                    .iter()
                    .find(|row| row.id == id)
                {
                    assert!(active(row.start, row.end, YearCe(year)));
                    if point {
                        assert!(row.polygons.is_empty());
                        assert!(!active(row.start, row.end, YearCe(1890.)));
                    } else {
                        let rings = &row.polygons[0];
                        assert!(rings.len() > 1);
                        // The documented Mérida courtyard has no roof or physical obstacle.
                        // Its surrounding building still excludes arbitrary houses inside it.
                        let metres = |p: &[i32; 2]| {
                            DVec2::new(
                                f64::from(p[0]) * 0.011132 * lat.to_radians().cos(),
                                f64::from(p[1]) * 0.011132,
                            )
                        };
                        let flat: Vec<_> = rings.iter().flatten().map(metres).collect();
                        let yard =
                            rings[1].iter().map(metres).sum::<DVec2>() / rings[1].len() as f64;
                        let mut roofs = SurveyGround::default();
                        for t in &row.caps[0] {
                            roofs.insert(t.map(|v| flat[v]));
                        }
                        assert!(!roofs.near(yard.x, yard.y, 2.));
                        let mut blocks = MappedBlocks::default();
                        blocks.insert_outline(&flat[..rings[0].len()]);
                        assert!(blocks.overlaps(&timefly_core::settlement::OrientedRect {
                            centre: yard.to_array(),
                            half: [2.; 2],
                            yaw: 0.4
                        }));
                        assert!(!active(row.start, row.end, YearCe(1876.)));
                    }
                    found = true;
                    break;
                }
            }
            assert!(found, "missing OHM feature {id}");
        }
        assert!(nearby_frames(0., -145., 0.04, YearCe(1500.)).is_empty());
    }

    #[test]
    fn web_surveys_select_their_own_data_revision() {
        for layer in [
            Layer::ModernBuildings,
            Layer::ModernRoads,
            Layer::ModernPiers,
        ] {
            assert_eq!(layer.web_prefix(), "modern://");
        }
        for layer in [Layer::OsmBuildings, Layer::OsmRoads] {
            assert_eq!(layer.web_prefix(), "osm://");
        }
        for layer in [Layer::Buildings, Layer::Industry, Layer::HistoricalRoads] {
            assert_eq!(layer.web_prefix(), "ohm://");
        }
    }

    #[test]
    fn modern_pier_pilots_remain_present_day_only() {
        use timefly_core::settlement::city::survey::nearby_pier_frames;
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../timefly/assets/modern-piers/0.ohb");
        let pack = Pack::parse(&std::fs::read(path).unwrap()).unwrap();
        assert_eq!(pack.0.len(), FRAMES_PER_PACK);
        for (i, lat, lon, decks, buildings) in [
            (0, 25.324, 51.541, 77, 1),
            (1, 32.716, -117.175, 116, 12),
            (2, -6.826, 39.295, 18, 0),
            (3, -36.84, 174.765, 216, 13),
            (4, 29.39, 47.98, 21, 0),
        ] {
            // A frame with the harbour's breakwaters may lie there too.
            assert_eq!(nearby_pier_frames(lat, lon, 0.001, YearCe(2026.))[0], i);
            for year in [1900., 2025., 2027.] {
                assert!(!nearby_pier_frames(lat, lon, 0.001, YearCe(year)).contains(&i));
            }
            let rows = pack.0[i].rows().unwrap();
            let shores = rows.iter().filter(|r| r.form == PIER_SHORE).count();
            assert!(shores > 0);
            assert_eq!(rows.len(), decks + buildings + shores);
            assert_eq!(rows.iter().filter(|r| r.form == 15).count(), decks);
            assert!(rows.iter().all(|r| !r.polygons.is_empty()
                && active(r.start, r.end, YearCe(2026.))
                && !active(r.start, r.end, YearCe(2025.))
                && (matches!(r.form, 15 | PIER_SHORE) || (r.form == 0 && r.height > 0.))));
        }
        assert!(nearby_pier_frames(0., 0., 0.1, YearCe(2026.)).is_empty());
    }

    #[test]
    fn waterfront_index_finds_lake_and_ocean_decks_across_multiple_packs() {
        use timefly_core::settlement::city::survey::nearby_pier_frames;
        let assets =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../timefly/assets/modern-piers");
        let mut packs = std::collections::HashSet::new();
        for (lat, lon) in [
            (41.887, -87.610),
            (43.638, -79.384),
            (37.810, -122.410),
            (22.295, 114.166),
            (45.432, 12.338),
            (35.458, 139.643),
        ] {
            assert!(nearby_pier_frames(lat, lon, 0.001, YearCe(1973.)).is_empty());
            let nearby = nearby_pier_frames(lat, lon, 0.001, YearCe(2026.));
            assert!(!nearby.is_empty(), "{lat}, {lon}");
            for i in nearby {
                let id = i / FRAMES_PER_PACK;
                packs.insert(id);
                let bytes = std::fs::read(assets.join(format!("{id}.ohb"))).unwrap();
                let pack = Pack::parse(&bytes).unwrap();
                let rows = pack.0[i % FRAMES_PER_PACK].rows().unwrap();
                assert!(rows.iter().any(|r| matches!(r.form, 15 | BREAKWATER)));
                for building in rows.iter().filter(|r| r.form == 0) {
                    let deck = &rows[building.group as usize];
                    assert_eq!(deck.form, 15);
                    assert!(deck.id < building.id);
                }
            }
        }
        assert!(packs.len() > 1);
    }

    #[test]
    fn some_countries_marinas_come_before_the_present() {
        use timefly_core::settlement::city::survey::nearby_pier_frames;
        let stands = |lat, lon| {
            [1929., 1974., 1991., 2026.]
                .map(|year| !nearby_pier_frames(lat, lon, 0.02, YearCe(year)).is_empty())
        };
        // Sausalito, Antibes; Lymington; San Francisco, a surveyed city; and Dubai.
        assert_eq!(stands(37.860, -122.482), [false, true, true, true]);
        assert_eq!(stands(43.588, 7.132), [false, true, true, true]);
        assert_eq!(stands(50.753, -1.529), [false, false, true, true]);
        assert_eq!(stands(37.807, -122.435), [false, true, true, true]);
        assert_eq!(stands(25.078, 55.138), [false, false, false, true]);
    }

    #[test]
    fn a_pier_uses_local_water_and_ignores_dry_samples_outside_rivers() {
        let sample = |level_m, thickness_m, ribbon_m| timefly_core::terrain::WaterSample {
            level_m,
            thickness_m,
            ribbon_m,
            half_width_m: ribbon_m,
            flow: [0.; 2],
        };
        let dry = [sample(400., -64., 20.), sample(0., 20., -1.)];
        assert_eq!(pier_level(dry.into_iter()), None);
        assert_eq!(
            pier_level(
                dry.into_iter()
                    .chain([sample(80., 0.1, 1.), sample(75., 3., 10.)])
            ),
            Some(75.)
        );
    }

    #[test]
    fn industrial_features_close_at_the_mapped_date() {
        use timefly_core::settlement::city::survey::nearby_industry_frames;
        let assets =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../timefly/assets/ohm-industry");
        for (lat, lon, id, end, form) in [
            (54.606584, -2.104774, 805035957, 1917., 7),
            (19.08417, -155.55061, 803951517, 1946., 15),
        ] {
            for (year, expected) in [(end - 1., true), (end, false)] {
                let count = nearby_industry_frames(lat, lon, 0.008, YearCe(year))
                    .into_iter()
                    .map(|i| {
                        let pack = Pack::parse(
                            &std::fs::read(assets.join(format!("{}.ohb", i / FRAMES_PER_PACK)))
                                .unwrap(),
                        )
                        .unwrap();
                        pack.0[i % FRAMES_PER_PACK]
                            .rows()
                            .unwrap()
                            .iter()
                            .filter(|r| {
                                r.id == id
                                    && r.form == form
                                    && !r.style_only
                                    && active(r.start, r.end, YearCe(year))
                            })
                            .count()
                    })
                    .sum::<usize>();
                assert_eq!(count, usize::from(expected));
            }
        }
        assert!(nearby_industry_frames(0., -145., 0.05, YearCe(1500.)).is_empty());
        assert!(nearby_industry_frames(-17.817, 177.449, 0.05, YearCe(1750.)).is_empty());
    }

    #[test]
    fn todays_streets_load_from_1800() {
        use timefly_core::settlement::city::survey::nearby_modern_road_frames;
        let assets =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../timefly/assets/modern-roads");
        let at = |year| nearby_modern_road_frames(37.392, 126.642, 0.01, year);
        // Today's streets serve the stops from 1800 too, on the ground built by then.
        for year in [1820., 1950., 1991.] {
            assert_eq!(at(YearCe(year)), at(YearCe(2026.)));
        }
        assert!(at(YearCe(1776.)).is_empty());
        let mut count = 0;
        for id in at(YearCe(2026.)) {
            let bytes = std::fs::read(assets.join(format!("{id}.rds"))).unwrap();
            for frame in Pack::parse(&bytes).unwrap().0 {
                if timefly_core::settlement::city::survey::frame_covers(
                    &frame.bounds.unwrap(),
                    37.392,
                    126.642,
                    0.01,
                    YearCe(2026.),
                ) {
                    let rows = frame.road_rows().unwrap();
                    assert!(!rows.is_empty());
                    assert!(rows.iter().all(|r| (r.start, r.end) == (2026., 2027.)));
                    count += rows.len();
                }
            }
        }
        assert!(count > 100);
    }

    #[test]
    fn shipped_road_intervals_keep_realignments_and_footpaths_separate() {
        let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../timefly/assets/historical-roads");
        for (lat, lon, year, id, expected) in [
            (51.5157, -0.129, 1961., 199895443, true),
            (51.5157, -0.129, 1963., 199895443, false),
            (51.5157, -0.129, 1963., 198179345, true),
            (51.51346, -0.11847, 1900., 198543608, true),
            (51.51346, -0.11847, 1906., 198543608, false),
            (40.639427, -74.143184, 1929., 198409602, false),
            (40.639427, -74.143184, 1935., 198409602, true),
        ] {
            let found = nearby_road_frames(lat, lon, 0.002, YearCe(year))
                .into_iter()
                .any(|i| {
                    let bytes = std::fs::read(assets.join(format!("{i}.rds"))).unwrap();
                    let pack = Pack::parse(&bytes).unwrap();
                    pack.0.iter().any(|f| {
                        f.bounds.is_some_and(|b| {
                            timefly_core::settlement::city::survey::frame_covers(
                                &b,
                                lat,
                                lon,
                                0.002,
                                YearCe(year),
                            )
                        }) && f
                            .road_rows()
                            .unwrap()
                            .iter()
                            .any(|r| r.id == id && active(r.start, r.end, YearCe(year)))
                    })
                });
            assert_eq!(found, expected, "OHM way {id}, year {year}");
        }
    }

    #[test]
    fn replacement_changes_at_documented_boundary() {
        assert!(active(1850., 1906.5, YearCe(1906.49)));
        assert!(!active(1850., 1906.5, YearCe(1906.5)));
        assert!(active(1906.5, 2027., YearCe(1906.5)));
    }

    #[test]
    fn modern_deck_and_terminal_share_a_level_above_the_water() {
        for level in [0., 75., 176., -12.] {
            let deck = Solid::pier(1, vec![], vec![], true, 0., quay(level));
            let terminal = Solid::pier(2, vec![], vec![], false, 12., quay(level));
            assert!(deck.foundation_m < level);
            assert!(deck.ground_m + deck.top > level + crate::reach::SHORE_HEIGHT_M);
            assert_eq!(deck.ground_m + deck.top, terminal.foundation_m);
            assert_eq!(terminal.top - terminal.base, 12.);
            assert!(deck.facade.is_none());
            assert!(terminal.facade.is_some());
        }
    }

    #[test]
    fn unmeasured_point_monuments_render_as_stone_pedestals() {
        let row = Row {
            id: 8_378_778_472,
            start: 1856.5,
            end: 2027.,
            lon: 0,
            lat: 0,
            polygons: vec![],
            caps: vec![],
            height: 0.,
            min_height: 0.,
            form: 3,
            _source: 0,
            part: 0,
            width: 0.,
            length: 0.,
            roof_shape: 0,
            roof_height: 0.,
            inactive: 0,
            group: 0,
            style_only: false,
        };
        assert!(row.top(3) <= 4.0);
        let (hx, hz) = point_half_extents(&row, 3, false);
        assert!(2.0 * hx <= 1.5 && 2.0 * hz <= 1.5);
        assert_eq!(
            roof_shape(0, true, 3, timefly_core::settlement::Style::Modern),
            0
        );
    }

    #[test]
    fn prune_orphan_elevated_solids_keeps_supported_and_drops_orphans() {
        let make = |x0: f64, z0: f64, x1: f64, z1: f64, base: f32, top: f32| {
            let ring = vec![
                DVec2::new(x0, z0),
                DVec2::new(x1, z0),
                DVec2::new(x1, z1),
                DVec2::new(x0, z1),
            ];
            let mut s = Solid::pier(
                1,
                vec![ring],
                vec![[0, 1, 2], [0, 2, 3]],
                false,
                10.,
                quay(10.),
            );
            s.base = base;
            s.top = top;
            s.foundation_m = 10. + base;
            s
        };

        let mut survey = Survey::default();
        let ground = make(0., 0., 10., 10., 0., 12.);
        Arc::make_mut(&mut survey.chunks)
            .entry((0, 0))
            .or_default()
            .buildings
            .push(ground.clone());
        survey.prune_orphan_elevated_solids();
        assert_eq!(survey.chunks[&(0, 0)].buildings.len(), 1);

        let supported = make(2., 2., 8., 8., 12., 20.);
        let disjoint = make(50., 50., 60., 60., 12., 20.);
        let too_high = make(2., 2., 8., 8., 30., 40.);
        let mut empty_ring = make(2., 2., 8., 8., 12., 20.);
        empty_ring.rings.clear();

        Arc::make_mut(&mut survey.chunks)
            .entry((0, 0))
            .or_default()
            .buildings
            .extend([supported, disjoint, too_high, empty_ring]);
        survey.prune_orphan_elevated_solids();
        let bases: Vec<f32> = survey.chunks[&(0, 0)]
            .buildings
            .iter()
            .map(|s| s.base)
            .collect();
        assert_eq!(bases, vec![0.0, 12.0]);
    }
}
