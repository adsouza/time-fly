//! Dated globe linework, projected settlement labels and the active flight's caption tile. The
//! labels name the biggest cities in view on the globe, and in a region seen from straight above
//! while its minimap shows ([`region_names`]).
use bevy::{
    asset::{AssetLoader, LoadContext, io::Reader},
    camera::visibility::RenderLayers,
    input::keyboard::Key,
    prelude::*,
};
use std::{io, sync::LazyLock};
use timefly_core::deep_time::YearCe;
use timefly_core::{
    culture::{
        districts::{self, DistrictTile},
        political::{
            BorderStyle, CaptionTile, GlobeBorders, LocationCaption, cell, has_regional_history,
        },
    },
    deep_time::YearsBp,
    geo::{geo_to_render, latlon_to_geo},
    region::tiles::TileSet,
    settlement::city_names::{CityNames, NamedCity},
};

use super::{EARTH_RADIUS_KM, GlobeExaggeration, RECENT_LAYER};
use crate::application::position::{FlyPlace, Place, ShotWorld};
use crate::asset_retry::LateLoads;
use crate::region::tiles::TileCache;
use crate::render_origin::RenderOrigin;
use crate::scene::GlobeCamera;
use crate::scene::fonts::map_font;
use region_names::{RegionCities, RegionLabels, find_region_cities};

mod region_names;

static CELLS: LazyLock<Vec<(u16, f64, f64)>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../data/culture/political/cells.json"
    ))
    .expect("the shipped political cell directory")
});

#[derive(Asset, TypePath)]
pub(crate) struct Tile(CaptionTile);
/// Today's districts in one cell, which a close caption adds where the survey has none.
#[derive(Asset, TypePath)]
struct Districts(DistrictTile);
#[derive(Asset, TypePath)]
struct Borders {
    survey: GlobeBorders,
    names: CityNames,
}

impl Borders {
    fn decode(bytes: &[u8]) -> io::Result<Self> {
        let survey = GlobeBorders::decode(bytes)?;
        let names = CityNames::new(&survey);
        Ok(Self { survey, names })
    }
}

#[derive(TypePath, Default)]
struct TileLoader;
#[derive(TypePath, Default)]
struct DistrictLoader;
#[derive(TypePath, Default)]
struct BorderLoader;

impl AssetLoader for TileLoader {
    type Asset = Tile;
    type Settings = ();
    type Error = io::Error;
    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn load(
        &self,
        reader: &mut dyn Reader,
        _: &(),
        _: &mut LoadContext<'_>,
    ) -> io::Result<Tile> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        Ok(Tile(CaptionTile::decode(&bytes)?))
    }
    fn extensions(&self) -> &[&str] {
        &["opm"]
    }
}

impl AssetLoader for DistrictLoader {
    type Asset = Districts;
    type Settings = ();
    type Error = io::Error;
    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn load(
        &self,
        reader: &mut dyn Reader,
        _: &(),
        _: &mut LoadContext<'_>,
    ) -> io::Result<Districts> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        Ok(Districts(DistrictTile::decode(&bytes)?))
    }
    fn extensions(&self) -> &[&str] {
        &["tdp"]
    }
}

impl AssetLoader for BorderLoader {
    type Asset = Borders;
    type Settings = ();
    type Error = io::Error;
    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn load(
        &self,
        reader: &mut dyn Reader,
        _: &(),
        _: &mut LoadContext<'_>,
    ) -> io::Result<Borders> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        Borders::decode(&bytes)
    }
    fn extensions(&self) -> &[&str] {
        &["opg"]
    }
}

#[derive(Resource, Default)]
pub struct PoliticalMap {
    pub language: String,
    show_borders: bool,
    tile: Option<((u16, u16), Handle<Tile>)>,
    /// The pack of today's districts under a close view, by its number.
    districts: Option<(usize, Handle<Districts>)>,
    globe: Option<Handle<Borders>>,
}

/// Current dated names of the caption line (`crate::ui::caption`).
#[derive(Resource, Default)]
pub struct FlightCaption {
    pub place: Option<String>,
    pub jurisdictions: String,
    /// Each earlier occupier of the line's occupation, oldest first, for a
    /// line of its own below it.
    pub history: Vec<String>,
}

#[derive(SystemSet, Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub struct PoliticalCaptionUpdate;

fn update_flight_caption(
    fly: Res<FlyPlace>,
    map: Res<PoliticalMap>,
    tiles: Res<Assets<Tile>>,
    districts: Res<Assets<Districts>>,
    time: Res<Time<Real>>,
    mut last: Local<(Option<CaptionKey>, f64)>,
    mut caption: ResMut<FlightCaption>,
) {
    let current = fly.0.and_then(|p| Some((p, tile_under(&map, &tiles, p)?)));
    let Some((p, tile)) = current else {
        if last.0.take().is_some() {
            *caption = FlightCaption::default();
        }
        return;
    };
    let local = close(p);
    let today = districts_under(&map, &districts, p);
    let detail = u8::from(local) + u8::from(today.is_some());
    let key = (p.lon_deg, p.lat_deg, p.era_years, detail);
    let now = time.elapsed_secs_f64();
    if caption_is_current(last.0, key, now - last.1) {
        return;
    }
    *last = (Some(key), now);
    let geo = tile.0.at(
        p.lon_deg,
        p.lat_deg,
        YearsBp(p.era_years).date(),
        &map.language,
        local,
    );
    let geo = with_districts(geo, today, p);
    let (jurisdictions, history) = geo.lines();
    *caption = FlightCaption {
        place: geo.place,
        jurisdictions,
        history,
    };
}

/// The loaded caption tile of the cell under `p`, if the map holds that cell's.
fn tile_under<'a>(map: &PoliticalMap, tiles: &'a Assets<Tile>, p: Place) -> Option<&'a Tile> {
    let (key, h) = map.tile.as_ref()?;
    (*key == cell(p.lon_deg, p.lat_deg)).then_some(())?;
    tiles.get(h)
}

/// Whether the fly is low enough for a caption to name local divisions.
fn close(p: Place) -> bool {
    p.world == ShotWorld::Region || p.altitude_m < 2_500_000.
}

/// The number of the pack of today's districts that a caption at `p` reads, if it reads one.
fn district_pack(map: &PoliticalMap, p: Place) -> Option<usize> {
    close(p).then_some(())?;
    let year = YearsBp(p.era_years).date();
    districts::pack(cell(p.lon_deg, p.lat_deg), year, &map.language)
}

/// Today's districts under `p`, once their pack has loaded.
fn districts_under<'a>(
    map: &PoliticalMap,
    packs: &'a Assets<Districts>,
    p: Place,
) -> Option<&'a DistrictTile> {
    let (number, h) = map.districts.as_ref()?;
    (Some(*number) == district_pack(map, p)).then_some(())?;
    packs.get(h).map(|d| &d.0)
}

fn with_districts(geo: LocationCaption, today: Option<&DistrictTile>, p: Place) -> LocationCaption {
    match today {
        Some(tile) => tile.fill(geo, p.lon_deg, p.lat_deg, YearsBp(p.era_years).date()),
        None => geo,
    }
}

/// Where and how a caption was read: longitude, latitude, era, and detail (0 from high up, 1
/// close, 2 close with today's districts).
type CaptionKey = (f64, f64, f64, u8);

/// Whether the caption read at `previous` still stands at
/// `key`: the same spot, or the same cell, era and detail read under `since_s` (s) ago.
fn caption_is_current(previous: Option<CaptionKey>, key: CaptionKey, since_s: f64) -> bool {
    let (lon, lat, era, detail) = key;
    previous == Some(key)
        || previous.is_some_and(|(x, y, age, d)| {
            age == era && d == detail && cell(x, y) == cell(lon, lat) && since_s < 0.25
        })
}

/// Whether the political pack has a caption tile for cell `key` (at `lon`, `lat`) in `year`:
/// the cell's dated span holds it, or the place has regional history then.
fn tile_available(
    key: (u16, u16),
    lon: f64,
    lat: f64,
    year: timefly_core::deep_time::YearCe,
) -> bool {
    CELLS
        .binary_search_by_key(&(key.1 * 36 + key.0), |c| c.0)
        .ok()
        .is_some_and(|i| {
            (year >= YearCe(CELLS[i].1) && year < YearCe(CELLS[i].2))
                || has_regional_history(lon, lat, year)
        })
}

pub struct PoliticalMapPlugin;
impl Plugin for PoliticalMapPlugin {
    #[tracing::instrument(name = "PoliticalMapPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.init_asset::<Tile>()
            .init_asset::<Districts>()
            .init_asset::<Borders>()
            .init_asset_loader::<TileLoader>()
            .init_asset_loader::<DistrictLoader>()
            .init_asset_loader::<BorderLoader>()
            .init_resource::<PoliticalMap>()
            .init_resource::<FlightCaption>()
            .init_resource::<DrawnMap>()
            .init_resource::<RegionCities>()
            .add_systems(Startup, spawn_labels)
            .add_systems(Update, toggle_borders)
            .add_systems(
                PostUpdate,
                (
                    request_map,
                    request_districts,
                    retry_map,
                    update_flight_caption.in_set(PoliticalCaptionUpdate),
                    build_lines,
                    find_region_cities,
                    position_labels,
                )
                    .chain()
                    .before(bevy::ui::UiSystems::Prepare),
            );
    }
}

fn toggle_borders(keys: Res<ButtonInput<Key>>, fly: Res<FlyPlace>, mut map: ResMut<PoliticalMap>) {
    if fly.0.is_some_and(|p| p.world == ShotWorld::Globe)
        && keys
            .get_just_pressed()
            .any(|key| matches!(key, Key::Character(ch) if ch.eq_ignore_ascii_case("b")))
    {
        map.show_borders = !map.show_borders;
    }
}

fn map_path(file: &str) -> String {
    pack_path(&format!("ohm-political/{file}"))
}

fn pack_path(file: &str) -> String {
    let prefix = if cfg!(target_arch = "wasm32") {
        "ohm://"
    } else {
        ""
    };
    format!("{prefix}{file}")
}

fn request_map(
    place: Res<FlyPlace>,
    region: RegionLabels,
    server: Res<AssetServer>,
    mut map: ResMut<PoliticalMap>,
) {
    let Some(p) = place.0.filter(|p| !p.in_a_past_frame()) else {
        map.tile = None;
        return;
    };
    let key = cell(p.lon_deg, p.lat_deg);
    let year = YearsBp(p.era_years).date();
    if !tile_available(key, p.lon_deg, p.lat_deg, year) {
        map.tile = None;
    } else if map.tile.as_ref().map(|(k, _)| *k) != Some(key) {
        map.tile = Some((
            key,
            server.load(map_path(&format!("{}-{}.opm", key.0, key.1))),
        ));
    }
    let names_shown = p.world == ShotWorld::Globe || region.minimap().is_some();
    if names_shown && map.globe.is_none() {
        map.globe = Some(server.load(map_path("globe.opg")));
    }
}

/// Loads today's districts under a close view of a modern stop. The caption shows the survey's own
/// line until they arrive.
fn request_districts(
    place: Res<FlyPlace>,
    server: Res<AssetServer>,
    mut map: ResMut<PoliticalMap>,
) {
    let place = place.0.filter(|p| !p.in_a_past_frame());
    let wanted = place.and_then(|p| district_pack(&map, p));
    if map.districts.as_ref().map(|(number, _)| *number) == wanted {
        return;
    }
    map.districts = wanted.map(|number| {
        let path = pack_path(&format!("today-districts/{number}.tdp"));
        (number, server.load(path))
    });
}

/// Asks again for a survey that failed for a passing reason: without it the borders and names stay
/// off, and nothing else waits for it.
fn retry_map(
    map: Res<PoliticalMap>,
    server: Res<AssetServer>,
    time: Res<Time<Real>>,
    mut late: Local<LateLoads>,
) {
    let now_s = time.elapsed_secs_f64();
    late.retry(&server, map.tile.iter().map(|(_, tile)| tile), now_s);
    late.retry(&server, map.districts.iter().map(|(_, pack)| pack), now_s);
    late.retry(&server, map.globe.iter(), now_s);
}

/// What the drawn map depends on: the year (its bits) and detail, whether the ground has loaded,
/// and the exaggeration (its bits).
type MapKey = (u64, bool, bool, u32);

#[derive(Resource, Default)]
struct DrawnMap {
    key: Option<MapKey>,
    lines: Option<Entity>,
    show_borders: bool,
    active: Vec<(usize, BorderStyle)>,
    cities: Vec<(NamedCity, Vec3)>,
}

fn surface(lon: f64, lat: f64, tiles: &TileSet, exaggeration: f32) -> Vec3 {
    let elev = tiles
        .sample_overview(lat, lon)
        .map_or(0., |(e, _)| e.max(0.));
    geo_to_render(latlon_to_geo(lat, lon)).0.as_vec3()
        * (EARTH_RADIUS_KM as f32 + elev * exaggeration / 1000. + 1.5)
}

#[expect(
    clippy::too_many_arguments,
    reason = "globe survey, flight pose and retained line assets"
)]
fn build_lines(
    mut commands: Commands,
    place: Res<FlyPlace>,
    map: Res<PoliticalMap>,
    surveys: Res<Assets<Borders>>,
    overview: Option<Res<TileCache>>,
    exaggeration: Option<Res<GlobeExaggeration>>,
    mut drawn: ResMut<DrawnMap>,
    mut assets: ResMut<Assets<GizmoAsset>>,
) {
    let Some((p, survey)) = place
        .0
        .filter(|p| p.world == ShotWorld::Globe && !p.in_a_past_frame())
        .zip(map.globe.as_ref().and_then(|h| surveys.get(h)))
    else {
        if let Some(entity) = drawn.lines.take() {
            commands.entity(entity).despawn();
        }
        drawn.key = None;
        drawn.cities.clear();
        return;
    };
    let year = YearsBp(p.era_years).date();
    let detail = p.altitude_m < 2_500_000.;
    let overview = overview.as_ref().and_then(|t| t.overview());
    let exaggeration = exaggeration.map_or(20., |e| e.0);
    let key = (
        year.0.to_bits(),
        detail,
        overview.is_some(),
        exaggeration.to_bits(),
    );
    let same_view = drawn.key == Some(key);
    if same_view && drawn.show_borders == map.show_borders {
        return;
    }
    let same_surface = drawn
        .key
        .is_some_and(|old| old.2 == key.2 && old.3 == key.3);
    drawn.key = Some(key);
    drawn.show_borders = map.show_borders;
    let mut ground = TileSet::new();
    if let Some(grid) = overview {
        let _ = ground.set_overview(grid.clone());
    }
    if !same_view {
        let cities = survey.names.at(&survey.survey, year, detail);
        drawn.cities = cities
            .into_iter()
            .map(|c| {
                let at = surface(c.lon, c.lat, &ground, exaggeration);
                (c, at)
            })
            .collect();
    }
    let active = if map.show_borders {
        survey.survey.active(year, detail).collect()
    } else {
        Vec::new()
    };
    if same_surface && drawn.active == active {
        return;
    }
    drawn.active = active;
    if let Some(entity) = drawn.lines.take() {
        commands.entity(entity).despawn();
    }
    if drawn.active.is_empty() {
        return;
    }
    let mut mesh = GizmoAsset::default();
    for &(i, style) in &drawn.active {
        let color = match style {
            BorderStyle::Disputed => Color::srgba(1.0, 0.50, 0.17, 0.95),
            BorderStyle::Sovereign => Color::srgba(0.99, 0.87, 0.61, 0.88),
            BorderStyle::Division => Color::srgba(0.89, 0.84, 0.69, 0.43),
        };
        for ring in &survey.survey.polygons[i] {
            // Subdivide long edges so their chords follow the relief and globe curvature.
            let mut path = Vec::new();
            for (a, b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
                let [x, y] = a.map(|v| f64::from(v) * 1e-5);
                let [u, v] = b.map(|v| f64::from(v) * 1e-5);
                let dx = (u - x + 180.).rem_euclid(360.) - 180.;
                let steps = (dx.abs().max((v - y).abs()) / 0.3).ceil().max(1.) as usize;
                for j in 0..steps {
                    let t = j as f64 / steps as f64;
                    path.push(surface(x + dx * t, y + (v - y) * t, &ground, exaggeration));
                }
            }
            mesh.lineloop(path, color);
        }
    }
    drawn.lines = Some(
        commands
            .spawn((
                Name::new("Historical borders"),
                Gizmo {
                    handle: assets.add(mesh),
                    line_config: GizmoLineConfig {
                        width: 1.4,
                        ..default()
                    },
                    ..default()
                },
                RenderLayers::layer(RECENT_LAYER),
            ))
            .id(),
    );
}

/// The most names the globe shows at once, and from high up.
const GLOBE_LABELS: usize = 6;
const HIGH_LABELS: usize = 3;
/// The most a region shows.
const LABELS: usize = 24;
#[derive(Component)]
struct MapLabel(usize);

fn spawn_labels(mut commands: Commands) {
    for i in 0..LABELS {
        commands.spawn((
            MapLabel(i),
            Text::default(),
            map_font(14.),
            TextColor(Color::srgb(1., 0.97, 0.88)),
            BackgroundColor(Color::srgba(0.04, 0.06, 0.07, 0.78)),
            Node {
                position_type: PositionType::Absolute,
                padding: UiRect::axes(px(5), px(1)),
                ..default()
            },
            GlobalZIndex(-2),
            Visibility::Hidden,
            Pickable::IGNORE,
        ));
    }
}

/// Which list of cities a selection was made from: the globe's map, or a region's by its count.
#[derive(Copy, Clone, Debug, PartialEq)]
enum Source {
    Globe(Option<MapKey>),
    Region(u32),
}

// Selecting non-overlapping names requires comparing visible candidates. Reuse the
// selection briefly while flying and reproject its anchors at the camera frame rate.
#[derive(Default)]
struct LabelSelection {
    source: Option<Source>,
    size: Vec2,
    next: f64,
    anchors: Vec<(Vec3, String)>,
}

impl LabelSelection {
    /// Whether to choose again: the cities or the viewport changed, or the selection is stale.
    fn due(&mut self, source: Source, size: Vec2, now: f64) -> bool {
        if self.source == Some(source) && size == self.size && now < self.next {
            return false;
        }
        self.source = Some(source);
        self.size = size;
        self.next = now + 0.16;
        true
    }

    fn reset(&mut self) {
        self.source = None;
        self.anchors.clear();
    }
}

/// The view labels are placed in: its camera, viewport size (logical pixels), the cities it may
/// name and how many, and what of the HUD they keep clear of.
struct LabelView<'a> {
    camera: &'a Camera,
    pose: GlobalTransform,
    size: Vec2,
    limit: usize,
    source: Source,
    cities: &'a [(NamedCity, Vec3)],
    /// A region's render origin, which its cities' places are taken from before they are drawn.
    origin: Option<RenderOrigin>,
    /// The part of the viewport the minimap and the readouts over it take (logical pixels).
    hud: Option<Rect>,
}

impl LabelView<'_> {
    /// Where `at` shows in the viewport. On the globe, only if it is on the eye's side by more
    /// than 100 m (`strict`) or at least 100 m.
    fn project(&self, at: Vec3, strict: bool) -> Option<Vec2> {
        let world = match self.origin {
            Some(origin) => origin.to_render(at.as_dvec3()),
            None => {
                let facing = at.normalize().dot(self.pose.translation() - at);
                if facing < 100. || strict && facing == 100. {
                    return None;
                }
                at
            }
        };
        self.camera.world_to_viewport(&self.pose, world).ok()
    }
}

/// The view while the fly is over the present globe with an active globe camera.
fn globe_view<'a>(
    place: &FlyPlace,
    drawn: &'a DrawnMap,
    cameras: &'a Query<(&Camera, &GlobalTransform), With<GlobeCamera>>,
) -> Option<LabelView<'a>> {
    let p = place
        .0
        .filter(|p| p.world == ShotWorld::Globe && !p.in_a_past_frame())?;
    let (camera, pose) = cameras.single().ok().filter(|(c, _)| c.is_active)?;
    Some(LabelView {
        camera,
        pose: *pose,
        size: camera.logical_viewport_size()?,
        limit: if p.altitude_m < 2_500_000. {
            GLOBE_LABELS
        } else {
            HIGH_LABELS
        },
        source: Source::Globe(drawn.key),
        cities: &drawn.cities,
        origin: None,
        hud: None,
    })
}

/// Whether a label at `pos` sits clear of the HUD: off the side margins, the top bar and the
/// bottom panel.
fn in_label_frame(pos: Vec2, size: Vec2) -> bool {
    pos.x > size.x * 0.08 && pos.x < size.x * 0.85 && pos.y > 65. && pos.y < size.y - 105.
}

/// The view's cities in the label frame with where they show, best first: the biggest, then of
/// those of unknown size cities before towns and the nearest the centre (in table order on ties).
fn ranked_cities<'a>(view: &LabelView<'a>) -> Vec<(&'a NamedCity, Vec2, Vec3)> {
    let mut ranked: Vec<_> = view
        .cities
        .iter()
        .filter_map(|(city, at)| {
            // Exclude the far hemisphere and the limb, where labels bunch together.
            let pos = view.project(*at, false)?;
            in_label_frame(pos, view.size).then_some((city, pos, *at))
        })
        .collect();
    let off_centre = |pos: Vec2| (pos - view.size * 0.5).length_squared();
    ranked.sort_by(|(a, a_pos, _), (b, b_pos, _)| {
        b.people
            .total_cmp(&a.people)
            .then(b.city.cmp(&a.city))
            .then(b.prominence.cmp(&a.prominence))
            .then(off_centre(*a_pos).total_cmp(&off_centre(*b_pos)))
    });
    ranked
}

/// Up to the view's limit of names from its cities, each once, none running off the right edge,
/// over the minimap or crowding a name already chosen. `scale` is the HUD's.
fn pick_labels(
    view: &LabelView,
    survey: &GlobeBorders,
    language: &str,
    scale: f32,
) -> Vec<(Vec3, String)> {
    let mut chosen: Vec<(Vec2, f32)> = Vec::new();
    let mut anchors: Vec<(Vec3, String)> = Vec::new();
    for (city, pos, at) in ranked_cities(view) {
        let Some(name) = city.label(survey, language) else {
            continue;
        };
        let width = (name.chars().count() as f32 * 9. + 12.) * scale;
        let (apart, line) = (12. * scale, 30. * scale);
        let crowded = chosen.iter().any(|(q, w)| {
            (q.y - pos.y).abs() < line && pos.x < q.x + w + apart && q.x < pos.x + width + apart
        });
        let label = Rect::from_corners(pos, pos + Vec2::new(width, line));
        let under_hud = view.hud.is_some_and(|hud| !hud.intersect(label).is_empty());
        if crowded
            || under_hud
            || pos.x + width > view.size.x - 8.
            || anchors.iter().any(|(_, s)| s == &name)
        {
            continue;
        }
        chosen.push((pos, width));
        anchors.push((at, name));
        if chosen.len() == view.limit {
            break;
        }
    }
    anchors
}

#[expect(
    clippy::too_many_arguments,
    reason = "project the dated map labels into the active viewport"
)]
fn position_labels(
    place: Res<FlyPlace>,
    map: Res<PoliticalMap>,
    surveys: Res<Assets<Borders>>,
    (drawn, region_cities): (Res<DrawnMap>, Res<RegionCities>),
    cameras: Query<(&Camera, &GlobalTransform), With<GlobeCamera>>,
    region: RegionLabels,
    mut labels: Query<(&MapLabel, &mut Text, &mut Node, &mut Visibility)>,
    (clock, scale): (Res<Time<Real>>, Option<Res<UiScale>>),
    mut selection: Local<LabelSelection>,
) {
    let survey = map.globe.as_ref().and_then(|h| surveys.get(h));
    let scale = scale.map_or(1., |s| s.0);
    let view = globe_view(&place, &drawn, &cameras)
        .or_else(|| region.view(&place, &region_cities))
        .filter(|_| survey.is_some());
    if let (Some(view), Some(survey)) = (&view, survey) {
        if selection.due(view.source, view.size, clock.elapsed_secs_f64()) {
            selection.anchors = pick_labels(view, &survey.survey, &map.language, scale);
        }
    } else {
        selection.reset();
    }
    for (label, mut text, mut node, mut vis) in &mut labels {
        let shown = selection.anchors.get(label.0).and_then(|(at, name)| {
            let pos = view.as_ref()?.project(*at, true)?;
            Some((pos, name))
        });
        let Some((pos, name)) = shown else {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        };
        if text.0 != *name {
            text.0.clone_from(name);
        }
        // The HUD's scale multiplies a node's place as well as its size.
        node.left = px(pos.x / scale);
        node.top = px(pos.y / scale);
        vis.set_if_neq(Visibility::Visible);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::position::Place;

    fn leipzig(world: ShotWorld, altitude_m: f64) -> Place {
        Place {
            world,
            lat_deg: 51.34,
            lon_deg: 12.37,
            altitude_m,
            heading_deg: 0.,
            look_pitch_deg: 0.,
            era_years: 36.,
        }
    }

    #[test]
    fn a_caption_stands_at_its_spot_and_briefly_within_its_cell() {
        let key = (12.37, 51.34, 36., 1);
        assert!(caption_is_current(Some(key), key, 10.));
        let nudged = (12.38, 51.34, 36., 1);
        assert!(caption_is_current(Some(key), nudged, 0.1));
        assert!(!caption_is_current(Some(key), nudged, 0.3));
        assert!(!caption_is_current(Some(key), (12.38, 51.34, 136., 1), 0.1));
        assert!(!caption_is_current(Some(key), (12.38, 51.34, 36., 0), 0.1));
        assert!(!caption_is_current(Some(key), (30.0, 51.34, 36., 1), 0.1));
        assert!(!caption_is_current(None, key, 0.0));
    }

    #[test]
    fn caption_tiles_exist_on_land_with_history_not_mid_ocean() {
        let at = |lon: f64, lat: f64, year: f64| {
            tile_available(
                cell(lon, lat),
                lon,
                lat,
                timefly_core::deep_time::YearCe(year),
            )
        };
        assert!(at(12.37, 51.34, 2000.));
        assert!(!at(-150.0, -40.0, 2000.));
    }

    #[test]
    fn the_flight_caption_reads_the_tile_under_the_fly_and_clears_off_it() {
        let file = |name: &str| {
            std::fs::read(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../timefly/assets/ohm-political")
                    .join(name),
            )
            .expect("fetch historical packs with packaging/fetch_historical.py")
        };
        let key = cell(12.37, 51.34);
        let mut tiles = Assets::<Tile>::default();
        let tile = tiles.add(Tile(
            CaptionTile::decode(&file(&format!("{}-{}.opm", key.0, key.1))).unwrap(),
        ));
        let mut app = App::new();
        app.insert_resource(tiles)
            .init_resource::<Assets<Districts>>()
            .init_resource::<Time<Real>>()
            .init_resource::<FlightCaption>()
            .insert_resource(PoliticalMap {
                language: "en".into(),
                tile: Some((key, tile)),
                ..default()
            })
            .insert_resource(FlyPlace(Some(leipzig(ShotWorld::Region, 500.))))
            .add_systems(Update, update_flight_caption);
        app.update();
        let caption = app.world().resource::<FlightCaption>();
        assert!(
            caption.jurisdictions.contains("Germany"),
            "{}",
            caption.jurisdictions
        );
        // Off the tile's cell the caption clears.
        app.world_mut().resource_mut::<FlyPlace>().0 = Some(Place {
            lon_deg: 40.0,
            ..leipzig(ShotWorld::Globe, 3_000_000.)
        });
        app.update();
        let caption = app.world().resource::<FlightCaption>();
        assert_eq!(
            (caption.place.clone(), caption.jurisdictions.as_str()),
            (None, "")
        );
    }

    #[test]
    fn a_close_caption_opens_with_the_district_once_its_pack_loads() {
        let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../timefly/assets");
        let suzhou = Place {
            lat_deg: 31.31,
            lon_deg: 120.62,
            era_years: 0.,
            ..leipzig(ShotWorld::Region, 500.)
        };
        let key = cell(suzhou.lon_deg, suzhou.lat_deg);
        let mut tiles = Assets::<Tile>::default();
        let survey = std::fs::read(assets.join(format!("ohm-political/{}-{}.opm", key.0, key.1)))
            .expect("fetch historical packs with packaging/fetch_historical.py");
        let tile = tiles.add(Tile(CaptionTile::decode(&survey).unwrap()));
        let mut map = PoliticalMap {
            language: "en".into(),
            tile: Some((key, tile)),
            ..default()
        };
        let number = district_pack(&map, suzhou).unwrap();
        let packs = Assets::<Districts>::default();
        let handle = packs.reserve_handle();
        map.districts = Some((number, handle.clone()));
        let high = Place {
            altitude_m: 3_000_000.,
            ..leipzig(ShotWorld::Globe, 0.)
        };
        assert_eq!(district_pack(&map, high), None);
        let mut app = App::new();
        app.insert_resource(tiles)
            .insert_resource(packs)
            .init_resource::<Time<Real>>()
            .init_resource::<FlightCaption>()
            .insert_resource(map)
            .insert_resource(FlyPlace(Some(suzhou)))
            .add_systems(Update, update_flight_caption);
        let line = |app: &App| {
            app.world()
                .resource::<FlightCaption>()
                .jurisdictions
                .clone()
        };
        app.update();
        assert_eq!(line(&app), "Jiangsu · China");
        let pack = std::fs::read(assets.join(format!("today-districts/{number}.tdp")))
            .expect("fetch modern packs with packaging/fetch_historical.py");
        let districts = Districts(DistrictTile::decode(&pack).unwrap());
        let mut packs = app.world_mut().resource_mut::<Assets<Districts>>();
        packs.insert(&handle, districts).unwrap();
        app.update();
        assert_eq!(line(&app), "Suzhou · Jiangsu · China");
    }

    pub(super) fn shipped() -> Borders {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let pack = std::fs::read(root.join("../timefly/assets/ohm-political/globe.opg"))
            .expect("fetch historical packs with packaging/fetch_historical.py");
        Borders::decode(&pack).unwrap()
    }

    #[test]
    fn borders_start_hidden_and_b_toggles_only_the_linework() {
        let mut app = App::new();
        let mut surveys = Assets::<Borders>::default();
        let atlas = surveys.add(shipped());
        app.insert_resource(surveys)
            .init_resource::<Assets<GizmoAsset>>()
            .init_resource::<ButtonInput<Key>>()
            .init_resource::<DrawnMap>()
            .insert_resource(PoliticalMap {
                globe: Some(atlas),
                ..default()
            })
            .insert_resource(FlyPlace(Some(Place {
                world: ShotWorld::Globe,
                lat_deg: 51.34,
                lon_deg: 12.37,
                altitude_m: 1_400_000.,
                heading_deg: 0.,
                look_pitch_deg: 0.,
                era_years: 36.,
            })))
            .add_systems(Update, toggle_borders)
            .add_systems(PostUpdate, build_lines);
        app.update();
        let view = app.world().resource::<DrawnMap>();
        assert!(view.lines.is_none());
        let cities = view.cities.clone();
        assert!(!cities.is_empty());

        let key = Key::Character("b".into());
        let press = |app: &mut App| {
            app.world_mut()
                .resource_mut::<ButtonInput<Key>>()
                .press(key.clone());
            app.update();
            let mut keys = app.world_mut().resource_mut::<ButtonInput<Key>>();
            keys.clear();
            keys.release(key.clone());
        };
        press(&mut app);
        let enabled = app.world().resource::<DrawnMap>().lines.unwrap();
        assert!(app.world().get::<Gizmo>(enabled).is_some());
        app.update();
        assert_eq!(app.world().resource::<DrawnMap>().lines, Some(enabled));
        press(&mut app);
        let view = app.world().resource::<DrawnMap>();
        assert!(view.lines.is_none());
        assert!(app.world().get_entity(enabled).is_err());
        assert_eq!(view.cities, cities);
    }

    /// A camera without a window, given its field of view (radians) and a 1280 × 800 viewport.
    pub(super) fn camera(fov: f32) -> Camera {
        use bevy::camera::{CameraProjection, ComputedCameraValues, RenderTargetInfo};
        let lens = PerspectiveProjection {
            fov,
            aspect_ratio: 1.6,
            near: 0.1,
            ..default()
        };
        Camera {
            computed: ComputedCameraValues {
                clip_from_view: lens.get_clip_from_view(),
                target_info: Some(RenderTargetInfo {
                    physical_size: UVec2::new(1280, 800),
                    scale_factor: 1.,
                }),
                ..default()
            },
            ..default()
        }
    }

    /// The labels over a place on the globe in a year: a globe camera looking straight down,
    /// without a window, given its viewport.
    fn labels_over(place: Place) -> App {
        let mut app = App::new();
        let mut surveys = Assets::<Borders>::default();
        let atlas = surveys.add(shipped());
        app.insert_resource(surveys)
            .init_resource::<Assets<GizmoAsset>>()
            .init_resource::<DrawnMap>()
            .init_resource::<RegionCities>()
            .init_resource::<Time<Real>>()
            .insert_resource(PoliticalMap {
                globe: Some(atlas),
                language: "en".into(),
                ..default()
            })
            .insert_resource(FlyPlace(Some(place)))
            .add_systems(Update, (build_lines, position_labels).chain());
        app.update();
        let cities = &app.world().resource::<DrawnMap>().cities;
        let radius = cities[0].1.length();
        let over = geo_to_render(latlon_to_geo(place.lat_deg, place.lon_deg));
        let up = 1. + place.altitude_m / (EARTH_RADIUS_KM * 1_000.);
        let eye = over.0.as_vec3() * radius * up as f32;
        app.world_mut().spawn((
            GlobeCamera,
            camera(0.9),
            GlobalTransform::from(Transform::from_translation(eye).looking_at(Vec3::ZERO, Vec3::Y)),
        ));
        spawn_labels(&mut app);
        app.update();
        app
    }

    /// The labels, empty and hidden, as the game spawns them.
    pub(super) fn spawn_labels(app: &mut App) {
        for i in 0..LABELS {
            app.world_mut().spawn((
                MapLabel(i),
                Text::default(),
                Node::default(),
                Visibility::Hidden,
            ));
        }
    }

    fn globe_place(lat_deg: f64, lon_deg: f64, altitude_km: f64, era_years: f64) -> Place {
        Place {
            world: ShotWorld::Globe,
            lat_deg,
            lon_deg,
            altitude_m: altitude_km * 1_000.,
            heading_deg: 0.,
            look_pitch_deg: 0.,
            era_years,
        }
    }

    /// The names on show, the first chosen first.
    pub(super) fn shown(app: &mut App) -> Vec<String> {
        let mut labels: Vec<_> = app
            .world_mut()
            .query::<(&MapLabel, &Text, &Visibility)>()
            .iter(app.world())
            .filter(|(.., v)| **v == Visibility::Visible)
            .map(|(label, text, _)| (label.0, text.0.clone()))
            .collect();
        labels.sort();
        labels.into_iter().map(|(_, name)| name).collect()
    }

    #[test]
    fn labels_name_the_biggest_cities_in_view_without_crowding() {
        // Leipzig in 1991, France in 1776, and India, Java and Japan today.
        for (lat, lon, km, era_years, expected) in [
            (
                51.34,
                12.37,
                1_400.,
                36.,
                &["Paris", "London", "Berlin"][..],
            ),
            (48., 5., 2_000., 251., &["London", "Paris", "Amsterdam"]),
            (23., 79., 2_000., 0., &["Mumbai", "Delhi", "Kolkata"]),
            (-5., 108., 1_400., 0., &["Jakarta"]),
            (36., 137., 6_000., 0., &["Tokyo", "Mumbai", "Delhi"]),
        ] {
            let names = shown(&mut labels_over(globe_place(lat, lon, km, era_years)));
            let most = if km < 2_500. {
                GLOBE_LABELS
            } else {
                HIGH_LABELS
            };
            assert!(names.len() <= most, "{names:?}");
            let once: std::collections::HashSet<_> = names.iter().collect();
            assert_eq!(once.len(), names.len(), "each name once: {names:?}");
            for name in expected {
                assert!(names.iter().any(|n| n == name), "{name}: {names:?}");
            }
        }
    }

    #[test]
    fn labels_hide_off_the_globe() {
        let place = globe_place(51.34, 12.37, 1_400., 36.);
        let mut app = labels_over(place);
        assert!(!shown(&mut app).is_empty());
        app.insert_resource(FlyPlace(Some(Place {
            world: ShotWorld::Region,
            ..place
        })));
        app.update();
        assert!(shown(&mut app).is_empty());
    }

    #[test]
    fn request_map_loads_tile_and_globe_as_needed() {
        use bevy::asset::AssetPlugin;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Tile>()
            .init_asset::<Borders>()
            .init_resource::<PoliticalMap>()
            .init_resource::<FlyPlace>()
            .add_systems(Update, request_map);

        // FlyPlace(None) clears tile.
        app.update();
        assert!(app.world().resource::<PoliticalMap>().tile.is_none());

        // Past-frame era clears tile.
        app.insert_resource(FlyPlace(Some(Place {
            era_years: 100e6,
            ..leipzig(ShotWorld::Region, 500.0)
        })));
        app.update();
        assert!(app.world().resource::<PoliticalMap>().tile.is_none());

        // Mid-ocean (!tile_available) clears tile and leaves globe unset.
        app.insert_resource(FlyPlace(Some(Place {
            lon_deg: -150.0,
            lat_deg: -40.0,
            era_years: 0.0,
            ..leipzig(ShotWorld::Region, 500.0)
        })));
        app.update();
        assert!(app.world().resource::<PoliticalMap>().tile.is_none());
        assert!(app.world().resource::<PoliticalMap>().globe.is_none());

        // Leipzig in Region loads tile; second tick keeps same handle.
        app.insert_resource(FlyPlace(Some(leipzig(ShotWorld::Region, 500.0))));
        app.update();
        assert!(app.world().resource::<PoliticalMap>().tile.is_some());
        assert!(app.world().resource::<PoliticalMap>().globe.is_none());
        app.update();
        assert!(app.world().resource::<PoliticalMap>().tile.is_some());

        // Minimap in Region requests globe.opg.
        use crate::ui_bridge::Minimap;
        let node = ComputedNode {
            size: Vec2::splat(200.0),
            inverse_scale_factor: 1.0,
            ..Default::default()
        };
        app.world_mut()
            .spawn((Minimap, node, UiGlobalTransform::default()));
        app.update();
        assert!(app.world().resource::<PoliticalMap>().globe.is_some());

        // Reset and verify ShotWorld::Globe also loads globe.opg.
        app.world_mut().resource_mut::<PoliticalMap>().globe = None;
        app.insert_resource(FlyPlace(Some(leipzig(ShotWorld::Globe, 1_400_000.0))));
        app.update();
        assert!(app.world().resource::<PoliticalMap>().globe.is_some());
    }
}
