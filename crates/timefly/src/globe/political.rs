//! Dated globe linework, projected settlement labels and the active flight's caption tile.
use bevy::{
    asset::{AssetLoader, LoadContext, io::Reader},
    camera::visibility::RenderLayers,
    input::keyboard::Key,
    prelude::*,
};
use std::{io, sync::LazyLock};
use timefly_core::{
    culture::political::{BorderStyle, CaptionTile, GlobeBorders, cell, has_regional_history},
    deep_time::YearsBp,
    geo::{geo_to_render, latlon_to_geo},
    region::tiles::TileSet,
};

use super::{EARTH_RADIUS_KM, GlobeExaggeration, RECENT_LAYER};
use crate::application::position::{FlyPlace, ShotWorld};
use crate::region::tiles::TileCache;
use crate::scene::GlobeCamera;
use crate::scene::fonts::map_font;

static CELLS: LazyLock<Vec<(u16, f64, f64)>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../data/culture/political/cells.json"
    ))
    .expect("the shipped political cell directory")
});

#[derive(Asset, TypePath)]
pub(crate) struct Tile(CaptionTile);
#[derive(Asset, TypePath)]
struct Borders(GlobeBorders);
#[derive(TypePath, Default)]
struct TileLoader;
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
        Ok(Borders(GlobeBorders::decode(&bytes)?))
    }
    fn extensions(&self) -> &[&str] {
        &["opg"]
    }
}

#[derive(Resource, Default)]
pub(crate) struct PoliticalMap {
    pub(crate) language: String,
    show_borders: bool,
    tile: Option<((u16, u16), Handle<Tile>)>,
    globe: Option<Handle<Borders>>,
}

/// Current dated names shared by the position HUD and the regional caption line.
#[derive(Resource, Default)]
pub(crate) struct FlightCaption {
    pub place: Option<String>,
    pub jurisdictions: String,
}

#[derive(SystemSet, Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub(crate) struct PoliticalCaptionUpdate;

fn update_flight_caption(
    fly: Res<FlyPlace>,
    map: Res<PoliticalMap>,
    tiles: Res<Assets<Tile>>,
    time: Res<Time<Real>>,
    mut previous: Local<Option<(f64, f64, f64, bool)>>,
    mut last: Local<f64>,
    mut caption: ResMut<FlightCaption>,
) {
    let current = fly.0.and_then(|p| {
        let (key, h) = map.tile.as_ref()?;
        (*key == cell(p.lon_deg, p.lat_deg)).then_some((p, tiles.get(h)?))
    });
    let Some((p, tile)) = current else {
        if previous.take().is_some() {
            *caption = FlightCaption::default();
        }
        return;
    };
    let local = p.world == ShotWorld::Region || p.altitude_m < 2_500_000.;
    let key = (p.lon_deg, p.lat_deg, p.era_years, local);
    let now = time.elapsed_secs_f64();
    if *previous == Some(key)
        || previous.is_some_and(|(x, y, age, l)| {
            age == p.era_years
                && l == local
                && cell(x, y) == cell(p.lon_deg, p.lat_deg)
                && now - *last < 0.25
        })
    {
        return;
    }
    *last = now;
    *previous = Some(key);
    let geo = tile.0.at(
        p.lon_deg,
        p.lat_deg,
        YearsBp(p.era_years).calendar_year(),
        &map.language,
        local,
    );
    *caption = FlightCaption {
        place: geo.place,
        jurisdictions: geo.jurisdictions.join(" · "),
    };
}

pub struct PoliticalMapPlugin;
impl Plugin for PoliticalMapPlugin {
    fn build(&self, app: &mut App) {
        app.init_asset::<Tile>()
            .init_asset::<Borders>()
            .init_asset_loader::<TileLoader>()
            .init_asset_loader::<BorderLoader>()
            .init_resource::<PoliticalMap>()
            .init_resource::<FlightCaption>()
            .init_resource::<DrawnMap>()
            .add_systems(Startup, spawn_labels)
            .add_systems(Update, toggle_borders)
            .add_systems(
                PostUpdate,
                (
                    request_map,
                    update_flight_caption.in_set(PoliticalCaptionUpdate),
                    build_lines,
                    position_labels,
                )
                    .chain(),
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
    let prefix = if cfg!(target_arch = "wasm32") {
        "ohm://"
    } else {
        ""
    };
    format!("{prefix}ohm-political/{file}")
}

fn request_map(place: Res<FlyPlace>, server: Res<AssetServer>, mut map: ResMut<PoliticalMap>) {
    let Some(p) = place.0.filter(|p| !p.in_a_past_frame()) else {
        map.tile = None;
        return;
    };
    let key = cell(p.lon_deg, p.lat_deg);
    let year = YearsBp(p.era_years).calendar_year();
    let available = CELLS
        .binary_search_by_key(&(key.1 * 36 + key.0), |c| c.0)
        .ok()
        .is_some_and(|i| {
            (CELLS[i].1 <= year && year < CELLS[i].2)
                || has_regional_history(p.lon_deg, p.lat_deg, year)
        });
    if !available {
        map.tile = None;
    } else if map.tile.as_ref().map(|(k, _)| *k) != Some(key) {
        map.tile = Some((
            key,
            server.load(map_path(&format!("{}-{}.opm", key.0, key.1))),
        ));
    }
    if p.world == ShotWorld::Globe && map.globe.is_none() {
        map.globe = Some(server.load(map_path("globe.opg")));
    }
}

#[derive(Resource, Default)]
struct DrawnMap {
    key: Option<(usize, bool, bool, u32)>,
    lines: Option<Entity>,
    show_borders: bool,
    active: Vec<(usize, BorderStyle)>,
    cities: Vec<(usize, Vec3)>,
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
    let year = YearsBp(p.era_years).calendar_year();
    let detail = p.altitude_m < 2_500_000.;
    let overview = overview.as_ref().and_then(|t| t.overview());
    let exaggeration = exaggeration.map_or(20., |e| e.0);
    let key = (
        survey.0.epoch(year),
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
        drawn.cities = survey
            .0
            .active_cities(year, detail)
            .map(|(i, p)| (i, surface(p.lon, p.lat, &ground, exaggeration)))
            .collect();
    }
    let active = if map.show_borders {
        survey.0.active(year, detail).collect()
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
        for ring in &survey.0.polygons[i] {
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

const LABELS: usize = 6;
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

// Selecting non-overlapping names requires comparing visible candidates. Reuse the
// selection briefly while flying and reproject its anchors at the camera frame rate.
#[derive(Default)]
struct LabelSelection {
    epoch: Option<(usize, bool, bool, u32)>,
    size: Vec2,
    next: f64,
    anchors: Vec<(Vec3, String)>,
}

#[expect(
    clippy::too_many_arguments,
    reason = "project the dated map labels into the active viewport"
)]
fn position_labels(
    place: Res<FlyPlace>,
    map: Res<PoliticalMap>,
    surveys: Res<Assets<Borders>>,
    drawn: Res<DrawnMap>,
    cameras: Query<(&Camera, &GlobalTransform), With<GlobeCamera>>,
    mut labels: Query<(&MapLabel, &mut Text, &mut Node, &mut Visibility)>,
    clock: Res<Time<Real>>,
    mut selection: Local<LabelSelection>,
) {
    let mut view = None;
    if let Some(p) = place
        .0
        .filter(|p| p.world == ShotWorld::Globe && !p.in_a_past_frame())
        && let Some(survey) = map.globe.as_ref().and_then(|h| surveys.get(h))
        && let Ok((camera, pose)) = cameras.single()
        && camera.is_active
        && let Some(size) = camera.logical_viewport_size()
    {
        view = Some((camera, pose));
        let now = clock.elapsed_secs_f64();
        if selection.epoch != drawn.key || size != selection.size || now >= selection.next {
            selection.epoch = drawn.key;
            selection.size = size;
            selection.next = now + 0.16;
            selection.anchors.clear();
            let mut chosen: Vec<(Vec2, f32)> = Vec::new();
            let eye = pose.translation();
            let mut candidates = Vec::new();
            for &(i, world) in &drawn.cities {
                // Exclude the far hemisphere and the limb, where labels bunch together.
                if world.normalize().dot(eye - world) < 100. {
                    continue;
                }
                if let Ok(pos) = camera.world_to_viewport(pose, world)
                    && pos.x > size.x * 0.08
                    && pos.x < size.x * 0.85
                    && pos.y > 65.
                    && pos.y < size.y - 105.
                {
                    let city = &survey.0.cities[i];
                    candidates.push((
                        i,
                        pos,
                        city.city,
                        city.population,
                        (pos - size * 0.5).length_squared(),
                        world,
                    ));
                }
            }
            candidates.sort_by(|a, b| {
                b.2.cmp(&a.2)
                    .then(b.3.cmp(&a.3))
                    .then(a.4.total_cmp(&b.4))
                    .then(a.0.cmp(&b.0))
            });
            for (i, pos, _, _, _, world) in candidates {
                let Some(name) = survey.0.cities[i].label(&map.language) else {
                    continue;
                };
                let width = name.chars().count() as f32 * 9. + 12.;
                if pos.x + width > size.x - 8.
                    || selection.anchors.iter().any(|(_, s)| s == &name)
                    || chosen.iter().any(|(q, w)| {
                        (q.y - pos.y).abs() < 30.
                            && pos.x < q.x + w + 12.
                            && q.x < pos.x + width + 12.
                    })
                {
                    continue;
                }
                chosen.push((pos, width));
                selection.anchors.push((world, name));
                if chosen.len() == if p.altitude_m < 2_500_000. { LABELS } else { 3 } {
                    break;
                }
            }
        }
    } else {
        selection.epoch = None;
        selection.anchors.clear();
    }
    for (label, mut text, mut node, mut vis) in &mut labels {
        if let Some((world, name)) = selection.anchors.get(label.0)
            && let Some((camera, pose)) = view
            && world.normalize().dot(pose.translation() - *world) > 100.
            && let Ok(pos) = camera.world_to_viewport(pose, *world)
        {
            if text.0 != *name {
                text.0.clone_from(name);
            }
            node.left = px(pos.x);
            node.top = px(pos.y);
            vis.set_if_neq(Visibility::Visible);
        } else {
            vis.set_if_neq(Visibility::Hidden);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::position::Place;

    #[test]
    fn borders_start_hidden_and_b_toggles_only_the_linework() {
        let mut app = App::new();
        let mut surveys = Assets::<Borders>::default();
        let atlas = surveys.add(Borders(
            GlobeBorders::decode(
                &std::fs::read(
                    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                        .join("assets/ohm-political/globe.opg"),
                )
                .expect("fetch historical packs with packaging/fetch_historical.py"),
            )
            .unwrap(),
        ));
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
}
