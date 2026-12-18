//! Optional, streamed 5° rail tiles. Each contains a directory of 0.1° midpoint
//! cells followed by 12-byte edges (see packaging/bake_railways.py). Published
//! tiles wrap that same byte stream in a single Zstandard frame.
mod approaches;
mod bridge;
#[cfg(test)]
mod build_tests;
mod cable;
mod historical;
use crate::application::flight::FlyEye;
pub(crate) use timefly_core::works::Clearance;
mod mountain;
mod piers;
mod streetcars;
mod traffic;
mod urban;
use crate::scatter::ScatterAnchor;
use crate::scene::TERRAIN_LAYER;
use crate::terrain::material::TerrainMaterial;
use crate::terrain::{TerrainScene, TerrainSceneSystems};
use bevy::render::storage::ShaderBuffer;
use bevy::{
    asset::{AssetLoader, LoadContext, RenderAssetUsages, io::Reader},
    camera::visibility::RenderLayers,
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    math::{DVec2, DVec3},
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use std::{
    collections::{BTreeMap, HashMap},
    io,
    sync::{Arc, Weak},
};
use timefly_core::deep_time::CalendarYear;
use timefly_core::region::frame::FrameBasis;
use timefly_core::{
    deep_time::{PRESENT_YEAR_CE, YearsBp},
    geo::{geo_to_latlon, geo_to_render, latlon_to_geo, render_to_geo},
    region::grid::RegionGrid,
    terrain::{curvature_drop_m, drawn_ground_m},
};
pub(crate) use urban::Beds as RailBeds;

const INDEX: &[u8; 2592] = include_bytes!("../assets/railways/index.bin");
use timefly_core::transport::{MAX_TILE_BYTES, TILE_HEADER as HEADER};
const ZSTD_MAGIC: [u8; 4] = [0x28, 0xb5, 0x2f, 0xfd];
// Largest raw tile in the pinned bake is 3,678,272 bytes.
const RADIUS: f64 = 6000.;
const TRAM_RADIUS: f64 = 2200.;
const BALLAST_LIFT: f64 = 0.12;
const STREET_RAIL_LIFT: f64 = 0.32;
const DISTANCE_LIFT: f64 = 0.0004;

// The ballast texture catches up to street rail height 500 m from the
// mesh centre. Taper the steel into its painted footprint by that point.
fn railhead_rise(distance: f64) -> f32 {
    (STREET_RAIL_LIFT - BALLAST_LIFT - distance * DISTANCE_LIFT).max(0.) as f32
}

// Include the canopy prefetch ring, tile diagonal, and 400 m between rebuilds.
const RESERVE_RADIUS: f64 = 9000.;
// Modern buildings cache whole 4 km tiles within 12 km. Cover the far
// corner, a site's reach and the 400 m between rebuilds.
const BUILDING_RADIUS: f64 = crate::scene::BUILDING_BLOCK_RANGE_M as f64
    + crate::scene::SETTLEMENT_TILE_M * std::f64::consts::SQRT_2
    + crate::scene::SITE_REACH_M
    + 400.;
pub(crate) use timefly_core::works::{RAIL_MAX_HALF_WIDTH as MAX_HALF_WIDTH, RailClearance};

// Published in Update before both tree streams in PostUpdate. Missing tiles
// must resolve before trees can be cached for the lifetime of a region.
#[derive(Resource, Default)]
pub(crate) struct RailReservations {
    grid: Weak<RegionGrid>,
    ready: Option<Arc<RailClearance>>,
}

impl RailReservations {
    pub(crate) fn for_grid(&self, grid: &Arc<RegionGrid>) -> Option<Arc<RailClearance>> {
        if grid.spec.snapshot > YearsBp::of_year(1500) {
            return Some(Arc::default());
        }
        if !self.grid.ptr_eq(&Arc::downgrade(grid)) {
            return None;
        }
        self.ready.clone()
    }
}

pub struct RailwayPlugin;
impl Plugin for RailwayPlugin {
    fn build(&self, app: &mut App) {
        crate::clock::add_load_clock(app);
        // New trains whistle (traffic::drive); the sound plugin plays it when there is one.
        app.add_message::<crate::audio::SoundAt>();
        app.init_resource::<RailReservations>()
            .init_asset::<Tile>()
            .init_asset_loader::<Loader>()
            .add_systems(
                PostUpdate,
                piers::refresh
                    .after(crate::scene::RoadMeshSystems)
                    .before(crate::render_origin::RenderOriginSystems),
            )
            .add_systems(
                Update,
                (
                    sync,
                    traffic::drive::<false>,
                    traffic::drive::<true>,
                    cable::move_cars,
                )
                    .chain()
                    .after(TerrainSceneSystems)
                    .before(crate::scene::obstacles::ObstacleSystems),
            );
    }
}

#[derive(Asset, TypePath)]
struct Tile(Vec<u8>, Vec<u8>);
impl Tile {
    fn offset(&self, i: usize) -> usize {
        u32::from_le_bytes(self.0[4 * i..4 * i + 4].try_into().unwrap()) as usize
    }
    fn parse(bytes: Vec<u8>) -> io::Result<Self> {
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

#[derive(Default, TypePath)]
struct Loader;
impl AssetLoader for Loader {
    type Asset = Tile;
    type Settings = ();
    type Error = io::Error;
    #[tracing::instrument(level = "debug", skip_all, fields(path = %load_context.path()), err)]
    async fn load(
        &self,
        reader: &mut dyn Reader,
        _: &(),
        load_context: &mut LoadContext<'_>,
    ) -> io::Result<Tile> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        Tile::parse(bytes)
    }
    fn extensions(&self) -> &[&str] {
        &["rail"]
    }
}

#[derive(Clone, Copy)]
struct Cell {
    tile: usize,
    slot: usize,
    lon: f64,
    lat: f64,
}
fn nearby(lat: f64, lon: f64, radius: f64) -> Vec<Cell> {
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

use timefly_core::transport::runs as active;

#[derive(Default)]
struct Tracks {
    grid: Weak<RegionGrid>,
    center: DVec2,
    tiles: BTreeMap<usize, crate::asset_retry::SceneryLoad<Tile>>,
    trams: streetcars::Cache,
    loaded: usize,
    entity: Option<Entity>,
    material: Option<Handle<StandardMaterial>>,
    pending: Option<Build>,
    bridge_material: Option<Handle<StandardMaterial>>,
}

// Settlement generation and the rail stream must agree on which dated
// landmarks need clearance beyond the footprint of their model.
pub(crate) fn carries_tracks(p: &timefly_core::landmarks::Placed) -> bool {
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
    ) && p.stage.state != timefly_core::landmarks::State::Begun
}

struct RailCrossing {
    site: timefly_core::landmarks::Placed,
    road: Option<Box<dyn Fn(f32) -> f32 + Send + Sync>>,
}

#[derive(Default)]
struct Build {
    crossings: Vec<RailCrossing>,
    clearance: RailClearance,
    edges: Vec<(DVec2, DVec2, Option<urban::Survey>, u8)>,
    routes: traffic::Networks<false>,
    trams: traffic::Networks<true>,
    decks: streetcars::Decks,
    tram_tracks: streetcars::Decks,
    cars: Vec<cable::Car>,
    profiles: Vec<bridge::Profile>,
    spans: Vec<urban::Span>,
    beds: urban::Beds,
    piers: HashMap<IVec2, piers::Group>,
    structures: bridge::Structure,
    cuts: mountain::Cuts,
    points: Vec<[f32; 3]>,
    uv: Vec<[f32; 2]>,
    indices: Vec<u32>,
}

// The railway tiles store long straight chords. Bring each station onto the
// actual curved span before building track triangles and train routes.
fn crossing_track(id: &str, x: f64, z: f64, direction: f64) -> Option<(f64, f32)> {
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
    let (offset, height, tolerance) = match id {
        // For the three bridges with graded approaches the height is
        // supplied by the model once we identify a matching track.
        "williamsburg-bridge" if x.abs() <= 1113. => (2.2 * direction.signum(), 0., 8.),
        "manhattan-bridge" if x.abs() <= 1044.5 => (z.clamp(-12., 12.), 0., 4.),
        "hell-gate-bridge" if x.abs() <= 450. => (z.clamp(-6., 6.), 0., 48.),
        "forth-bridge" if x.abs() <= 1250. => (2.4 * direction.signum(), 51., 14.),
        "paris-pont-de-bir-hakeim" if x.abs() <= 118.5 => (2. * direction.signum(), 16., 12.),
        "crossing-landwasser" if x.abs() <= 63. => (89. - (10000. - x * x).sqrt(), 65., 28.),
        "crossing-victoria-falls" if x.abs() <= 101. => (0., 128., 6.),
        // Porto's metro runs on the upper deck.
        "crossing-dom-luis" if x.abs() <= 197.5 => (1.8 * direction.signum(), 60., 9.),
        "crossing-erasmus" if x.abs() < 375. => {
            // The tram survey cuts across the road in plan. Join it back to
            // the mapped tracks on land at each end of the two approach ramps.
            let taper = ((x.abs() - 335.) / 40.).clamp(0., 1.);
            let track = 2. * direction.signum();
            let ramp = ((-248. - x) / 153.).max((x - 287.) / 114.).max(0.);
            (track + (z - track) * taper, (16. - 11.3 * ramp) as f32, 60.)
        }
        "crossing-oresund" if (-3540. ..=4270.).contains(&x) => {
            let road = crate::landmarks::oresund_road(x as f32);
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
}

impl Build {
    fn collect<const TRAM: bool>(
        &mut self,
        scene: &TerrainScene,
        center: DVec2,
        year: CalendarYear,
        cell: Cell,
        data: &[u8],
        classes: &[u8],
    ) {
        let basis = scene.grid.spec.frame().basis();
        for (index, raw) in data.as_chunks::<12>().0.iter().enumerate() {
            let class = classes.get(index).copied().unwrap_or(0);
            let Some(edge) = self.decode::<TRAM>(&basis, center, year, cell, raw, class) else {
                continue;
            };
            // Before the present every drawn line keeps the generated buildings off: they have
            // no surveyed rights of way to stand clear of (renders, 2026-12-18: a 1950
            // hospital stood across Footscray's railway).
            let keeps_buildings_off = edge.survey.is_some() || year != PRESENT_YEAR_CE;
            let radius = if keeps_buildings_off {
                BUILDING_RADIUS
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
                self.emit_clear::<TRAM>(center, &edge, lo, hi);
            }
        }
    }

    /// One 12-byte tile edge in the region's frame (relative to `center`), if it runs in
    /// `year` and is long enough to draw: its ends fitted to landmark crossings and, for the
    /// present, its survey opened up over crossings below it.
    fn decode<const TRAM: bool>(
        &self,
        basis: &FrameBasis,
        center: DVec2,
        year: CalendarYear,
        cell: Cell,
        raw: &[u8; 12],
        class: u8,
    ) -> Option<Edge> {
        let word = |i: usize| u16::from_le_bytes([raw[i], raw[i + 1]]);
        if !active(word(8), word(10), year) {
            return None;
        }
        let class = if TRAM {
            class | streetcars::NETWORK
        } else {
            class
        };
        let coord = |i| f64::from(word(i) as i16) * if TRAM { 5e-6 } else { 1e-5 };
        let geo = |i| [cell.lat + coord(i + 2), cell.lon + coord(i)];
        if !TRAM && crate::landmarks::channel_terminals::replaces_track(geo(0), geo(4), year) {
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
        let [a, b] = if TRAM {
            [a, b]
        } else {
            approaches::join(&self.crossings, center, a, b, year == PRESENT_YEAR_CE)
        };
        let length = (b - a).length();
        if length < 0.1 {
            return None;
        }
        let survey = if TRAM {
            Some(urban::Survey::GROUND)
        } else {
            let original = urban::Survey::decode(word(8), word(10), class);
            if year == PRESENT_YEAR_CE {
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

    fn strip(&mut self, scene: &TerrainScene, center: DVec2, profile: bridge::Profile) {
        let year = scene.grid.spec.snapshot.year();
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
                scene,
                center,
                crossings: &self.crossings,
                candidates: &candidates,
                decks: &self.decks,
            };
            let st = station(&plan, &profile, &near, s, index);
            let section = self.lay(&plan, &st, s, base);
            if let Some(from) = walk.previous_rails {
                self.structures.railheads(from, section);
            }
            walk.previous_rails = Some(section);
            walk.contacts.push(section.contact());
            if index <= plan.panels && s >= plan.step * index as f64 {
                self.close_panel(&plan, &profile, &st, index, &mut walk);
                index += 1;
            }
            if index > plan.panels {
                break;
            }
            s = next_station_s(&plan, &profile, &st, s, index);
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
            self.support(plan, profile, st, &panel, walk);
        }
        walk.shared_before = st.shared.is_some();
        walk.fitted_before = st.fitted.is_some();
        walk.last = Some((here, st.elevated, delta));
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
    ) {
        if matches!(profile.class, 0 | traffic::LIGHT_RAIL)
            && plan.mapped.is_some()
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
                style: v.style,
                rise: [v.at((panel.index - 1) as f64 / plan.panels as f64), st.rise],
                pier: panel.index % 3 == 1,
            });
        } else if span && st.shared.is_none() && !walk.shared_before {
            self.bridge_span(plan, profile, st, panel, walk);
        }
        if !span {
            self.earthwork(plan, panel);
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
    ) {
        let end = span_ends(plan, profile, st, panel);
        let pier = pier_under(panel, walk);
        if plan.tram {
            self.spans.push(urban::Span {
                a: panel.prev,
                b: panel.here,
                side: panel.across,
                style: urban::Style::Concrete,
                rise: [crate::scene::SHORE_HEIGHT_M; 2],
                pier,
            });
        } else {
            self.structures
                .span(panel.prev, panel.here, panel.across, panel.wet, pier, end);
        }
    }

    /// A cutting where the graded bed dips under the ground, or a low viaduct where it rises
    /// over it.
    fn earthwork(&mut self, plan: &StripPlan, panel: &Panel) {
        let (prior, delta) = (panel.prior, panel.delta);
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

    fn finish_strip(&mut self, points: Vec<Vec3>, class: u8, style: urban::Style) {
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

    fn mesh(self) -> Mesh {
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
            mapped: profile.survey.filter(|v| v.style != urban::Style::Ground),
            panels,
            step: length / panels as f64,
            year,
        }
    }
}

/// What a station's heights depend on besides the profile: the scene, and the landmark
/// crossings and surveyed decks the track may be fitted to.
struct Near<'a> {
    scene: &'a TerrainScene,
    center: DVec2,
    crossings: &'a [RailCrossing],
    /// Indices into `crossings` of those near this strip.
    candidates: &'a [usize],
    decks: &'a streetcars::Decks,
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
    let lod = ((dist / near.scene.settings.range_m(0)).log2().ceil() as u32).min(9);
    let deck = profile.deck(s);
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
    let lift = (surface + dist * DISTANCE_LIFT - curvature_drop_m(dist)) as f32;
    let ground = [-1., 1.].map(|sign| {
        let q = p + plan.side * sign * width + near.center;
        drawn_ground_m(&near.scene.grid, &near.scene.settings, q.x, q.y, lod)
    });
    let terrain = (ground[0] + ground[1]) * 0.5;
    let (mut heights, elevated) = settle_heights(ground, terrain, rise, shift, deck, || {
        profile.ground[index] + shift
    });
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
) -> f64 {
    let next = plan.step * index as f64;
    let stepped = plan.panels > 1 || profile.panels() == 1;
    if stepped || st.deck.is_some() || profile.deck(next).is_some() {
        next
    } else {
        (s + (st.dist * 0.021).clamp(2., 70.)).min(next)
    }
}

#[allow(clippy::too_many_arguments)]
fn sync(
    clock: Res<crate::clock::LoadClock>,
    mut commands: Commands,
    scene: Option<Res<TerrainScene>>,
    fly: FlyEye,
    server: Res<AssetServer>,
    tiles: Res<Assets<Tile>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut state: Local<Tracks>,
    mut reservations: ResMut<RailReservations>,
    mut terrain: ResMut<Assets<TerrainMaterial>>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
) {
    let fly = fly.spot();
    let st = &mut *state;
    let current = scene
        .as_ref()
        .filter(|s| s.grid.spec.snapshot <= YearsBp::of_year(1500));
    if current.is_none_or(|s| !st.grid.ptr_eq(&Arc::downgrade(&s.grid))) {
        clear_tracks(
            st,
            &mut commands,
            scene.as_deref(),
            &mut terrain,
            &mut buffers,
            &mut reservations,
        );
    }
    let (Some(scene), Some(fly)) = (current, fly) else {
        return;
    };
    let eye = fly.pos_m.xz();
    let loaded = settled_tiles(st, &server, &tiles, clock.elapsed_s);
    let first = st.grid.strong_count() == 0;
    if rebuild_due(first, eye, st.center, loaded, st.loaded) {
        start_build(
            st,
            scene,
            eye,
            (&server, &tiles),
            clock.elapsed_s,
            &mut reservations,
        );
    }
    let Some(build) = st.pending.as_mut() else {
        return;
    };
    if !advance(build, scene, st.center) {
        return;
    }
    let finished = st
        .pending
        .take()
        .expect("a pending build was just advanced");
    show_build(
        st,
        finished,
        &mut commands,
        scene,
        (&mut terrain, &mut buffers),
        (&mut meshes, &mut images, &mut materials),
    );
}

/// Leaves the tracks of a region that is gone (or no longer has railways): despawns them,
/// clears their cuts from the terrain and forgets the rail reservations.
fn clear_tracks(
    st: &mut Tracks,
    commands: &mut Commands,
    scene: Option<&TerrainScene>,
    terrain: &mut Assets<TerrainMaterial>,
    buffers: &mut Assets<ShaderBuffer>,
    reservations: &mut RailReservations,
) {
    if let Some(id) = st.entity.take() {
        commands.entity(id).despawn();
    }
    if st.material.is_some()
        && let Some(mut mat) = scene.and_then(|s| terrain.get_mut(&s.material))
    {
        mat.extension.rail_cuts = buffers.add(crate::terrain::material::no_rail_cuts());
    }
    *st = Tracks::default();
    if reservations.grid.strong_count() > 0 {
        *reservations = RailReservations::default();
    }
}

/// How many of the requested rail tiles have loaded or failed.
fn settled_tiles(st: &mut Tracks, server: &AssetServer, tiles: &Assets<Tile>, now_s: f64) -> usize {
    st.tiles
        .values_mut()
        .map(|load| usize::from(load.settled(server, tiles, now_s)))
        .sum()
}

/// Starts building the tracks round `eye`, and publishes their clearance for the settlements
/// once every tile they need has settled.
fn start_build(
    st: &mut Tracks,
    scene: &TerrainScene,
    eye: DVec2,
    (server, tiles): (&AssetServer, &Assets<Tile>),
    now_s: f64,
    reservations: &mut RailReservations,
) {
    st.grid = Arc::downgrade(&scene.grid);
    st.center = eye;
    let mut build = collect(st, scene, eye, server, tiles, now_s);
    st.loaded = settled_tiles(st, server, tiles, now_s);
    reservations.grid = st.grid.clone();
    reservations.ready =
        (st.loaded == st.tiles.len()).then(|| Arc::new(std::mem::take(&mut build.clearance)));
    st.pending = Some(build);
}

/// Replaces the drawn tracks with a finished build, and its cuttings in the terrain.
fn show_build(
    st: &mut Tracks,
    mut finished: Build,
    commands: &mut Commands,
    scene: &TerrainScene,
    (terrain, buffers): (&mut Assets<TerrainMaterial>, &mut Assets<ShaderBuffer>),
    assets: (
        &mut Assets<Mesh>,
        &mut Assets<Image>,
        &mut Assets<StandardMaterial>,
    ),
) {
    if let Some(id) = st.entity.take() {
        commands.entity(id).despawn();
    }
    if let Some(mut material) = terrain.get_mut(&scene.material) {
        material.extension.rail_cuts =
            buffers.add(std::mem::take(&mut finished.cuts).buffer(st.center));
    }
    if finished.points.is_empty() && finished.cars.is_empty() {
        return;
    }
    st.entity = Some(spawn_tracks(commands, st, finished, assets));
}

/// Whether the tracks round the fly are collected again: on entering a region, once the fly
/// has moved 400 m from where they were collected, or when a tile has loaded (or failed)
/// since.
fn rebuild_due(first: bool, eye: DVec2, center: DVec2, loaded: usize, was_loaded: usize) -> bool {
    first || eye.distance(center) > 400. || loaded != was_loaded
}

/// The tile cells round `lat`, `lon` whose tracks are drawn in `year`: the present's
/// building radius, or the wider reservation radius of a dated stop.
fn cells_for(lat: f64, lon: f64, year: CalendarYear) -> Vec<Cell> {
    nearby(
        lat,
        lon,
        if year == PRESENT_YEAR_CE {
            BUILDING_RADIUS
        } else {
            RESERVE_RADIUS
        },
    )
}

/// Gathers what the tracks round `eye` are built from: the rail tiles (asking for any not yet
/// loaded), cached streetcar networks, cable and dated lines, landmark bridges that carry
/// tracks and airfield strips to keep clear of.
fn collect(
    st: &mut Tracks,
    scene: &TerrainScene,
    eye: DVec2,
    server: &AssetServer,
    tiles: &Assets<Tile>,
    now_s: f64,
) -> Build {
    let (lat, lon) = geo_to_latlon(render_to_geo(
        scene.grid.spec.frame().local_to_dir(eye.x, eye.y),
    ));
    let year = scene.grid.spec.snapshot.year();
    let cells = cells_for(lat, lon, year);
    st.tiles.retain(|id, _| cells.iter().any(|c| c.tile == *id));
    let mut build = Build::default();
    use timefly_core::landmarks;
    build.crossings = landmarks::for_region_in(landmarks::table::shipped(), &scene.grid.spec)
        .into_iter()
        .filter(|p| carries_tracks(p) && p.centre.distance(eye) < RADIUS + p.half.length() + 400.)
        .map(|site| {
            use crate::landmarks::{Seat, arches, bridges, seat};
            use timefly_core::landmarks::params::Params;
            let mut span = RailCrossing { site, road: None };
            let on_bridge = || Seat {
                approach_end_m: seat(&scene.grid, &scene.settings, &span.site).1,
                ground: None,
            };
            span.road = match &span.site.stage.params {
                Params::ArchBridge(a) => {
                    arches::rail_profile(a, &on_bridge()).map(|f| Box::new(f) as _)
                }
                Params::SuspensionBridge(b) => {
                    bridges::rail_profile(b, &on_bridge()).map(|f| Box::new(f) as _)
                }
                _ => None,
            };
            span
        })
        .collect();
    build.clearance.airfields = timefly_core::aviation::strips(&scene.grid.spec)
        .into_iter()
        .filter(|r| r.distance(eye) < RESERVE_RADIUS + 500.)
        .collect();
    st.trams.retain(&cells);
    cable::collect(&mut build, scene, eye, year);
    for cell in cells {
        historical::collect(&mut build, scene, eye, year, cell);
        if year >= timefly_core::transport::FIRST_STREETCARS
            && let Some((data, classes)) = st.trams.get(&cell)
        {
            build.collect::<true>(scene, eye, year, cell, data, classes);
        }
        if INDEX[cell.tile] == 0 {
            continue;
        }
        let handle = st.tiles.entry(cell.tile).or_insert_with(|| {
            crate::asset_retry::SceneryLoad::new(
                server.load(format!("railways/{}.rail", cell.tile)),
                now_s,
            )
        });
        if let Some(tile) = handle.get(tiles) {
            let start = tile.offset(cell.slot);
            let end = tile.offset(cell.slot + 1);
            let data = &tile.0[HEADER + start..HEADER + end];
            let classes = tile.1.get(start / 12..end / 12).unwrap_or_default();
            build.collect::<false>(scene, eye, year, cell, data, classes);
        }
    }
    build
}

/// One frame's share of the track build: sample the edges' ground profiles, lay their strips,
/// then place the urban spans' piers, each within a per-frame budget (single-threaded web
/// builds too). Whether the build is finished.
fn advance(build: &mut Build, scene: &TerrainScene, center: DVec2) -> bool {
    if !build.edges.is_empty() {
        let mut sampled = 0;
        while let Some((a, b, survey, class)) = build.edges.pop() {
            let mut profile = bridge::Profile::sample(&scene.grid, center, a, b, survey);
            // Elevated trams occur in both exports. Keep the surveyed deck,
            // but let the streetcar dispatcher own the overlapping service.
            profile.class = if class == traffic::LIGHT_RAIL
                && build
                    .tram_tracks
                    .height((a + b) * 0.5, (b - a).normalize_or_zero())
                    .is_some()
            {
                0
            } else {
                class
            };
            sampled += profile.panels() + 1;
            build.profiles.push(profile);
            if sampled >= 8192 && !build.edges.is_empty() {
                return false;
            }
        }
        bridge::connect(&mut build.profiles);
        mountain::grade(&mut build.profiles);
        // Profiles are popped from the end. Build surveyed decks before
        // laying streetcar rails, preserving order within each network.
        if build
            .profiles
            .iter()
            .any(|p| p.class & streetcars::NETWORK != 0)
        {
            build
                .profiles
                .sort_by_key(|p| p.class & streetcars::NETWORK == 0);
        }
    }
    let limit = build.points.len() + 2048;
    while let Some(profile) = build.profiles.pop() {
        build.strip(scene, center, profile);
        if build.points.len() >= limit {
            return false;
        }
    }
    // Decide pier placement only after every crossing track has a final
    // height. Keep the extra mesh work bounded per frame on the web.
    for _ in 0..1024 {
        let Some(span) = build.spans.pop() else { break };
        if let Some(support) = build.structures.urban_span(span, &build.beds) {
            piers::group(&mut build.piers, center, support);
        }
    }
    build.spans.is_empty()
}

/// Spawns a finished build: the track mesh with its beds, routes and streetcar networks, the
/// bridge structures and piers, and the cable cars. Returns the track entity.
fn spawn_tracks(
    commands: &mut Commands,
    st: &mut Tracks,
    mut finished: Build,
    (meshes, images, materials): (
        &mut Assets<Mesh>,
        &mut Assets<Image>,
        &mut Assets<StandardMaterial>,
    ),
) -> Entity {
    let mat = st.material.get_or_insert_with(|| {
        materials.add(StandardMaterial {
            base_color_texture: Some(images.add(track_texture())),
            unlit: true,
            cull_mode: None,
            ..default()
        })
    });
    let structure = std::mem::take(&mut finished.structures).mesh();
    let cars = std::mem::take(&mut finished.cars);
    let piers = std::mem::take(&mut finished.piers);
    // Publish the fitted beds with the mesh. Its entity is replaced on a
    // rebuild, so already drawn road columns can recheck exactly once.
    finished.beds.center = st.center;
    let mut track = commands.spawn((
        std::mem::take(&mut finished.beds),
        std::mem::take(&mut finished.routes),
        std::mem::take(&mut finished.trams),
        Transform::default(),
        Visibility::Inherited,
        ScatterAnchor {
            local_m: DVec3::new(st.center.x, 0., st.center.y),
        },
        RenderLayers::layer(TERRAIN_LAYER),
    ));
    if !finished.points.is_empty() {
        track.insert((
            Mesh3d(meshes.add(finished.mesh())),
            MeshMaterial3d(mat.clone()),
        ));
    }
    if let Some(mesh) = structure {
        let material = st.bridge_material.get_or_insert_with(|| {
            materials.add(StandardMaterial {
                unlit: true,
                cull_mode: None,
                ..default()
            })
        });
        for group in piers.into_values() {
            track.with_child((
                group,
                Transform::default(),
                Visibility::Inherited,
                MeshMaterial3d(material.clone()),
                RenderLayers::layer(TERRAIN_LAYER),
            ));
        }
        track.with_child((
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(material.clone()),
            RenderLayers::layer(TERRAIN_LAYER),
        ));
    }
    if !cars.is_empty() {
        let material = materials.add(StandardMaterial {
            perceptual_roughness: 0.7,
            ..default()
        });
        let mut stock = HashMap::new();
        for car in cars {
            let (mesh, body) = stock.entry(car.kind).or_insert_with(|| {
                let mesh = car.mesh();
                let body = cable::body(&mesh);
                (meshes.add(mesh), body)
            });
            track.with_child((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                RenderLayers::layer(TERRAIN_LAYER),
                body.clone(),
                crate::scene::obstacles::mobile::TrackOrigin(st.center),
                car,
                // The cable's hum and the grip's clatter ride with the car.
                crate::audio::SoundLoop {
                    voice: crate::audio::Voice::of(crate::audio::Cue::CableCar),
                    at_m: DVec3::INFINITY,
                },
                crate::audio::Carried,
            ));
        }
    }
    track.id()
}

fn track_uv(monorail: bool, tram: bool, side: usize, distance: f64) -> [f32; 2] {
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

// Left half is 4 m of ballast, right half is 2.4 m of street paving.
// Repeat once per sleeper. Average the mips so
// distant track reads as a single corridor without flickering ties.
fn track_texture() -> Image {
    let mut pixels = Vec::new();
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
            pixels.extend(rgb);
            pixels.push(255);
        }
    }
    let mut img = Image::new(
        Extent3d {
            width: 256,
            height: 16,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    let data = img.data.as_mut().unwrap();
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
        img.texture_descriptor.mip_level_count += 1;
    }
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..default()
    });
    img
}

#[test]
fn surveyed_railways_follow_custom_decks() {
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

/// Whether a bridge's run ends at `panel`: at the strip's last panel, off an elevated station,
/// or where a wet panel's water is not the profile's.
fn span_ends(plan: &StripPlan, profile: &bridge::Profile, st: &Station, panel: &Panel) -> bool {
    panel.index == plan.panels || !st.elevated || (panel.wet && !profile.wet(panel.index))
}

/// Whether a pier stands under `panel`: where support begins, every fifth panel and at each
/// shore.
fn pier_under(panel: &Panel, walk: &Walk) -> bool {
    !walk.supported || panel.index % 5 == 1 || panel.wet != walk.wet_before
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rail tiles are not in the checkout, so the build holds the bridges' crossings only.
    #[test]
    fn sync_builds_round_the_fly_and_forgets_a_region_that_is_gone() {
        use crate::fly_camera::FlyState;
        use crate::terrain::tests::scene::{region, scene_app};
        // Beside the Williamsburg Bridge, which carried trains in 1929.
        let grid = region(40.7134, -73.9722, 1929, |_, _| 5.);
        let mut app = scene_app(&grid);
        crate::clock::add_load_clock(&mut app);
        app.init_resource::<RailReservations>()
            .init_asset::<Tile>()
            .init_asset_loader::<Loader>()
            .add_systems(Update, sync);
        app.update();
        assert!(
            app.world()
                .resource::<RailReservations>()
                .grid
                .strong_count()
                == 0,
            "no fly"
        );
        app.init_resource::<FlyState>();
        app.world_mut().resource_mut::<FlyState>().pos_m = DVec3::new(0., 300., 0.);
        let ready = (0..400).any(|_| {
            app.update();
            std::thread::sleep(std::time::Duration::from_millis(5));
            app.world().resource::<RailReservations>().ready.is_some()
        });
        assert!(
            ready,
            "the missing tiles settle and the clearance is published"
        );
        let ready = app.world().resource::<RailReservations>();
        assert!(ready.grid.strong_count() > 0);
        app.world_mut()
            .remove_resource::<crate::region::ActiveRegion>();
        for _ in 0..4 {
            app.update();
        }
        let gone = app.world().resource::<RailReservations>();
        assert!(gone.ready.is_none() && gone.grid.strong_count() == 0);
    }

    #[test]
    fn tracks_are_collected_again_on_entry_on_moving_and_on_each_load() {
        let at = DVec2::new(100., 0.);
        assert!(rebuild_due(true, at, at, 3, 3));
        assert!(!rebuild_due(false, at, DVec2::ZERO, 3, 3));
        assert!(rebuild_due(false, DVec2::new(401., 0.), DVec2::ZERO, 3, 3));
        assert!(rebuild_due(false, at, DVec2::ZERO, 4, 3));
    }

    #[test]
    fn the_present_reaches_out_to_its_modern_building_tiles() {
        // Present-day buildings cache whole tiles out to 12 km, so their reservations reach
        // further than a dated stop's canopy ring.
        let present = cells_for(51.5, -0.12, CalendarYear(PRESENT_YEAR_CE)).len();
        let dated = cells_for(51.5, -0.12, CalendarYear(1929)).len();
        assert!(present > dated && dated > 0, "{present} {dated}");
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
        let pixels = track_texture().data.unwrap();
        for side in 0..2 {
            let [u, v] = track_uv(true, false, side, 12.);
            assert_eq!(v, 0.);
            let i = (u * 256.) as usize * 4;
            assert_eq!(pixels[i..i + 3], [173, 169, 159]);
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
        let texture = track_texture();
        assert_eq!(texture.texture_descriptor.mip_level_count, 9);
        assert_eq!(
            texture.data.unwrap().len(),
            4 * (4096 + 1024 + 256 + 64 + 16 + 8 + 4 + 2 + 1)
        );
    }

    #[test]
    #[ignore = "requires the worldwide railway bake"]
    fn shipped_network_spans_six_continents_and_both_eras() {
        let baked = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/railways");
        let root = if let Some(path) = std::env::var_os("TIMEFLY_STAGED_RAILWAYS") {
            let staged = std::path::PathBuf::from(path);
            for (id, &used) in INDEX.iter().enumerate() {
                if used == 0 {
                    continue;
                }
                let name = format!("{id}.rail");
                let frame = std::fs::read(staged.join(&name)).unwrap();
                assert!(frame.starts_with(&ZSTD_MAGIC), "{name}");
                let tile = Tile::parse(frame).unwrap();
                assert_eq!(tile.1.len(), (tile.0.len() - HEADER) / 12, "{name}");
                assert!(
                    tile.1.iter().all(|&class| class <= traffic::SUSPENDED),
                    "{name}"
                );
                assert!(
                    tile.0 == std::fs::read(baked.join(&name)).unwrap(),
                    "{name}"
                );
            }
            staged
        } else {
            baked
        };
        // Probe the actual spans in the shipped, compressed tiles. The
        // nearby cell can also contain unrelated surface and dated tracks.
        use traffic::{LIGHT_RAIL, STRADDLE, SUBWAY, SUSPENDED};
        use urban::Style::{Brick, Concrete, Monorail, Steel, Suspended};
        let mut tiles = HashMap::new();
        // Each of these viaducts has a usable conventional line alongside.
        let junctions = [
            (41.79397, -87.73754, Steel, SUBWAY),
            (40.69173, -73.90135, Steel, SUBWAY),
            (49.26353, -123.07009, Concrete, SUBWAY),
        ];
        for (lat, lon, style, expected) in [
            (41.88574, -87.62783, Steel, SUBWAY),
            (40.74766, -73.88370, Steel, SUBWAY),
            (52.52258, 13.40227, Brick, 4),
            // Vancouver's Expo, Millennium and Canada lines, then the KL Monorail.
            (49.25682, -123.06916, Concrete, SUBWAY),
            (49.25984, -123.03810, Concrete, SUBWAY),
            (49.17262, -123.13651, Concrete, SUBWAY),
            (3.15113, 101.71032, Monorail, STRADDLE),
            (3.14344, 101.70282, Concrete, LIGHT_RAIL), // Ampang and Sri Petaling
            (3.09061, 101.74053, Concrete, SUBWAY),     // KL Kajang Line
            // Regional transit outside the detailed city boxes.
            (47.61899, -122.34757, Monorail, STRADDLE), // Seattle
            (29.55330, 106.54732, Monorail, STRADDLE),  // Chongqing
            (51.25590, 7.14844, Suspended, SUSPENDED),  // Wuppertal
            (51.48587, 7.41639, Suspended, SUSPENDED),  // Dortmund
            (51.28068, 6.77588, Suspended, SUSPENDED),  // Düsseldorf
            (35.32857, 139.51611, Suspended, SUSPENDED), // Shonan
            (35.61483, 140.11858, Suspended, SUSPENDED), // Chiba
            (30.47144, 114.48962, Suspended, SUSPENDED), // Wuhan
            (6.24979, -75.56854, Concrete, SUBWAY),     // Medellin
            (8.98722, 38.76001, Concrete, LIGHT_RAIL),  // Addis Ababa
            (22.15414, 113.55178, Concrete, LIGHT_RAIL), // Macau
            // Conventional rail keeps its traffic over the mapped spans.
            (51.50571, -0.08823, Concrete, 1),   // London
            (-37.88656, 145.05973, Concrete, 1), // Melbourne
        ]
        .into_iter()
        .chain(junctions)
        {
            let mut found = false;
            let mut graph = traffic::Networks::<false>::default();
            for c in nearby(lat, lon, 1000.)
                .into_iter()
                .filter(|c| INDEX[c.tile] != 0)
            {
                let t = tiles.entry(c.tile).or_insert_with(|| {
                    Tile::parse(std::fs::read(root.join(format!("{}.rail", c.tile))).unwrap())
                        .unwrap()
                });
                let first = t.offset(c.slot) / 12;
                for (index, e) in t.0[HEADER + t.offset(c.slot)..HEADER + t.offset(c.slot + 1)]
                    .as_chunks::<12>()
                    .0
                    .iter()
                    .enumerate()
                {
                    let class = t.1[first + index];
                    if class == 0 {
                        continue;
                    }
                    let word = |i: usize| u16::from_le_bytes([e[i], e[i + 1]]);
                    let Some(deck) = urban::Survey::decode(word(8), word(10), class) else {
                        continue;
                    };
                    let point = |i| {
                        DVec2::new(
                            (c.lon - lon + f64::from(word(i) as i16) * 1e-5)
                                * lat.to_radians().cos(),
                            c.lat - lat + f64::from(word(i + 2) as i16) * 1e-5,
                        ) * 111_200.
                    };
                    let a = point(0);
                    let b = point(4);
                    let d = b - a;
                    let u = (-a.dot(d) / d.length_squared()).clamp(0., 1.);
                    found |= class == expected
                        && deck.style == style
                        && deck.at(u) >= 6.
                        && (a + u * d).length() < 10.;
                    if expected >= SUBWAY {
                        graph.add(
                            class,
                            vec![
                                Vec3::new(a.x as f32, deck.at(0.), a.y as f32),
                                Vec3::new(b.x as f32, deck.at(1.), b.y as f32),
                            ],
                        );
                    }
                }
            }
            assert!(found, "missing {style:?} service {expected} at {lat},{lon}");
            if expected >= SUBWAY {
                assert_eq!(
                    graph.nearby_service(expected, Vec3::Y * 10.),
                    Some(expected),
                    "no route at {lat},{lon}"
                );
                if junctions.contains(&(lat, lon, style, expected)) {
                    assert!(
                        matches!(graph.nearby_service(1, Vec3::Y * 10.), Some(1 | 3 | 4)),
                        "no concurrent mainline at {lat},{lon}"
                    );
                }
            }
        }
        for (lat, lon) in [
            (38.87, -99.32),
            (51.53, -0.12),
            (28.64, 77.22),
            (-33.87, 151.2),
            (-1.29, 36.82),
            (-34.6, -58.4),
        ] {
            let mut found = [false; 2];
            for c in nearby(lat, lon, RESERVE_RADIUS)
                .into_iter()
                .filter(|c| INDEX[c.tile] != 0)
            {
                let path = root.join(format!("{}.rail", c.tile));
                let t = Tile::parse(std::fs::read(path).unwrap()).unwrap();
                for (i, edge) in t.0[HEADER + t.offset(c.slot)..HEADER + t.offset(c.slot + 1)]
                    .as_chunks::<12>()
                    .0
                    .iter()
                    .enumerate()
                {
                    if t.1[t.offset(c.slot) / 12 + i] == 0 {
                        continue;
                    }
                    let start = u16::from_le_bytes([edge[8], edge[9]]);
                    let end = u16::from_le_bytes([edge[10], edge[11]]);
                    found[0] |= active(start, end, CalendarYear::PRESENT);
                    found[1] |= active(start, end, CalendarYear(1950));
                }
            }
            assert_eq!(found, [true, true], "{lat},{lon}");
        }
    }
}

#[test]
fn original_rail_spans_follow_the_model_and_leave_adjacent_tracks_alone() {
    use crate::landmarks::{arches, bridges};
    use timefly_core::landmarks::params::Params;
    use timefly_core::landmarks::{standing_at, table::shipped};
    for (id, mid, half) in [
        ("williamsburg-bridge", 53., 1113.),
        ("manhattan-bridge", 48.6, 1044.5),
        ("hell-gate-bridge", 45., 450.),
    ] {
        let entry = shipped().entries.iter().find(|p| p.id == id).unwrap();
        let stage = standing_at(entry, timefly_core::deep_time::YearsBp::of_year(2026)).unwrap();
        let seat = crate::landmarks::Seat {
            approach_end_m: Some([4., 7.]),
            ground: None,
        };
        let profile: Box<dyn Fn(f32) -> f32> = match &stage.params {
            Params::ArchBridge(a) => Box::new(arches::rail_profile(a, &seat).unwrap()),
            Params::SuspensionBridge(b) => Box::new(bridges::rail_profile(b, &seat).unwrap()),
            other => panic!("{id}: {}", other.model()),
        };
        assert!((profile(0.) - mid).abs() < 0.01, "{id}");
        assert!((profile(-half) - 4.).abs() < 0.01);
        assert!((profile(half) - 7.).abs() < 0.01);
        assert!(crossing_track(id, 0., 3., -1.).is_some());
        assert!(crossing_track(id, 0., 3., 0.).is_none());
        assert!(crossing_track(id, 0., 95., 1.).is_none());
    }
    assert_eq!(
        crossing_track("forth-bridge", 40., 3., 1.),
        Some((2.4, 51.))
    );
    assert_eq!(
        crossing_track("paris-pont-de-bir-hakeim", 20., -1., -1.),
        Some((-2., 16.))
    );
}
