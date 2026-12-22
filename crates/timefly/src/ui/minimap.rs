//! The regional minimap below the compass rose: a small translucent map of the land and the
//! water round the region the fly is in, heading-up like the rose, toggled with `?`
//! ([`MAP_KEY`]). It helps over a sea or a plain that look the same in every direction.
//!
//! The map shows the [`REGIONS`] × [`REGIONS`] block of regions centred on the current one
//! ([`BLOCK_M`] across, inside the region's 2,400 km apron), drawn once per region from the apron
//! ([`block_rgba`]): water where the apron's water stands above the ground (the sea and lakes;
//! rivers are left out, as at this scale they are threads), land elsewhere, a light coastline
//! between, and a faint outline round the current region, whose edges a hop crosses. A hop's
//! neighbour is centred level with where the fly crosses the edge, not on a lattice
//! (`timefly_core::flight::hop::neighbour_centre`), so the block always follows the region shown.
//!
//! The block turns about its centre so the camera's heading points up ([`map_turn`]); the fly's
//! dot sits where it is in the block, turned the same way ([`marker_offset`]). Only regions
//! have the map: on the globe, the globe itself shows where the fly is.
//!
//! The decisions are pure functions (unit-tested below); the systems gather, call them and
//! apply. The block's image is built only while the map shows, once per region.

use std::sync::Arc;

use bevy::asset::RenderAssetUsages;
use bevy::input::keyboard::Key;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use timefly_core::region::REGION_SIZE_M;
use timefly_core::region::grid::{Field, RegionGrid};

use super::TEXT_COLOR;
use super::altitude::HudColumn;
use super::position::{FlyMotion, ShotWorld, spawn_position};
use crate::terrain::TerrainScene;

/// The key that shows and hides the map: the `?` character, whichever keys type it on the
/// player's layout.
pub const MAP_KEY: &str = "?";

/// Regions across the block: the current one and three on each side (owner's ask for a wider
/// map, 2026-12-03; the 3 × 3 first cut was too close).
pub const REGIONS: u32 = 7;
/// The block's side (m): 2,100 km, inside the apron's 2,400 km.
pub const BLOCK_M: f64 = REGIONS as f64 * REGION_SIZE_M;
// The block lies inside the apron, the data it is drawn from.
const _: () = assert!(BLOCK_M <= timefly_core::region::APRON_SIZE_M);
/// The block's side on screen (logical pixels): 24 px a region.
pub const BLOCK_PX: f32 = 168.0;
/// The map's box: the block's diagonal, so the turned block always fits and the layout never
/// moves as it turns.
pub const CANVAS_PX: f32 = 238.0;
/// The block image's side (texels): twice [`BLOCK_PX`], sharp on a high-density display, and a
/// whole number of texels a region.
pub const TEXELS: u32 = 336;
const _: () = assert!(TEXELS.is_multiple_of(REGIONS));
// The turned block fits the box.
const _: () = assert!(BLOCK_PX * std::f32::consts::SQRT_2 <= CANVAS_PX);
/// The fly's dot (px).
const DOT_PX: f32 = 7.0;

/// Colours of the block image (sRGB, straight alpha).
const WATER: [f32; 4] = [20.0, 72.0, 140.0, 205.0];
const LAND: [f32; 4] = [92.0, 88.0, 72.0, 150.0];
const COAST: [f32; 4] = [238.0, 238.0, 244.0, 230.0];
const LINES: [u8; 4] = [238, 238, 244, 80];
const BORDER: [u8; 4] = [238, 238, 244, 140];

/// Whether the map is shown (toggled by [`MAP_KEY`]; hidden at launch).
#[derive(Resource, Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct MinimapShown(pub bool);

/// The map's box (shown or not).
#[derive(Component)]
pub struct Minimap;

/// The turning block image.
#[derive(Component)]
struct MinimapBlock;

/// The fly's dot.
#[derive(Component)]
struct MinimapDot;

pub(super) struct MinimapPlugin;

impl Plugin for MinimapPlugin {
    #[tracing::instrument(name = "MinimapPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.init_resource::<MinimapShown>()
            .add_systems(Startup, spawn_minimap.after(spawn_position))
            .add_systems(Update, toggle_minimap)
            .add_systems(PostUpdate, update_minimap);
    }
}

/// Whether texel `i` of `field` is drawn as water: the water stands above the ground and it is
/// not a river.
fn is_water(field: &Field, i: usize) -> bool {
    field.water_level_m()[i] > field.elevation_m()[i] && !field.is_river(i)
}

/// The share of water round local `(x, z)` metres (bilinear over [`is_water`], 0 to 1); 0
/// outside the field.
pub fn water_share(field: &Field, x_m: f64, z_m: f64) -> f32 {
    let res = field.res();
    let last = f64::from(res - 1);
    let u = (x_m + field.size_m / 2.0) / field.spacing_m();
    let v = (z_m + field.size_m / 2.0) / field.spacing_m();
    if !(0.0..=last).contains(&u) || !(0.0..=last).contains(&v) {
        return 0.0;
    }
    let (c0, r0) = (u.floor().min(last - 1.0), v.floor().min(last - 1.0));
    let (fu, fv) = ((u - c0) as f32, (v - r0) as f32);
    let (c0, r0, n) = (c0 as usize, r0 as usize, res as usize);
    let w = |r: usize, c: usize| f32::from(u8::from(is_water(field, r * n + c)));
    let top = w(r0, c0) + (w(r0, c0 + 1) - w(r0, c0)) * fu;
    let bottom = w(r0 + 1, c0) + (w(r0 + 1, c0 + 1) - w(r0 + 1, c0)) * fu;
    top + (bottom - top) * fv
}

fn mix(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    std::array::from_fn(|k| a[k] + (b[k] - a[k]) * t)
}

/// The colour of a texel with `share` of water: land, water, and the coastline where the
/// share crosses a half.
pub fn texel_colour(share: f32) -> [u8; 4] {
    let s = share.clamp(0.0, 1.0);
    let t = ((s - 0.35) / 0.3).clamp(0.0, 1.0);
    let base = mix(LAND, WATER, t * t * (3.0 - 2.0 * t));
    let coast = (1.0 - (s - 0.5).abs() / 0.25).clamp(0.0, 1.0);
    mix(base, COAST, coast).map(|c| c.round() as u8)
}

/// The block's image from the region's `apron` ([`TEXELS`] square, row 0 at the north edge,
/// RGBA8 sRGB): [`texel_colour`] at each texel's centre, with an outline round the current
/// region and round the block.
pub fn block_rgba(apron: &Field) -> Vec<u8> {
    let n = TEXELS as usize;
    let cell = n / REGIONS as usize;
    // The current region's texels, the middle cell, and its outline two texels wide.
    let (lo, hi) = (
        cell * (REGIONS as usize / 2),
        cell * (REGIONS as usize / 2 + 1),
    );
    let inside = |k: usize| (lo - 1..=hi).contains(&k);
    let on_edge = |k: usize| k == lo - 1 || k == lo || k == hi - 1 || k == hi;
    let step = BLOCK_M / f64::from(TEXELS);
    let mut out = Vec::with_capacity(n * n * 4);
    for row in 0..n {
        let z = -BLOCK_M / 2.0 + (row as f64 + 0.5) * step;
        for col in 0..n {
            let x = -BLOCK_M / 2.0 + (col as f64 + 0.5) * step;
            let edge = |k: usize| k < 2 || k >= n - 2;
            let outline = (on_edge(row) && inside(col)) || (on_edge(col) && inside(row));
            let texel = if edge(row) || edge(col) {
                BORDER
            } else if outline {
                let under = texel_colour(water_share(apron, x, z));
                std::array::from_fn(|k| under[k].max(LINES[k]))
            } else {
                texel_colour(water_share(apron, x, z))
            };
            out.extend_from_slice(&texel);
        }
    }
    out
}

/// The map's clockwise turn on screen for the fly's `yaw` (radians about `+y` from the
/// region's north, positive west): the camera's heading turned to the top.
pub fn map_turn(yaw: f32) -> Rot2 {
    Rot2::radians(yaw)
}

/// Where the fly's dot sits relative to the map's centre (px, `y` down) for the fly at local
/// `(x, z)` metres with `yaw`, the block [`BLOCK_PX`] across.
pub fn marker_offset(x_m: f64, z_m: f64, yaw: f32) -> Vec2 {
    let scale = f64::from(BLOCK_PX) / BLOCK_M;
    let p = Vec2::new((x_m * scale) as f32, (z_m * scale) as f32);
    map_turn(yaw) * p
}

/// Whether a press of `key` toggles the map.
pub fn is_map_key(key: &Key) -> bool {
    matches!(key, Key::Character(c) if c.as_str() == MAP_KEY)
}

pub(super) fn spawn_minimap(mut commands: Commands, column: Single<Entity, With<HudColumn>>) {
    let map = commands
        .spawn((
            Name::new("Minimap"),
            Minimap,
            Node {
                display: Display::None,
                width: px(CANVAS_PX),
                height: px(CANVAS_PX),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|map| {
            map.spawn((
                MinimapBlock,
                ImageNode::default(),
                Node {
                    width: px(BLOCK_PX),
                    height: px(BLOCK_PX),
                    ..default()
                },
                UiTransform::default(),
                Pickable::IGNORE,
            ));
            map.spawn((
                MinimapDot,
                Node {
                    position_type: PositionType::Absolute,
                    left: px((CANVAS_PX - DOT_PX) / 2.0),
                    top: px((CANVAS_PX - DOT_PX) / 2.0),
                    width: px(DOT_PX),
                    height: px(DOT_PX),
                    border: UiRect::all(px(1.5)),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(TEXT_COLOR),
                BorderColor::all(Color::srgba(0.0, 0.0, 0.0, 0.7)),
                Pickable::IGNORE,
            ));
        })
        .id();
    commands.entity(*column).add_child(map);
}

/// Toggles the map on a press of [`MAP_KEY`].
fn toggle_minimap(keys: Option<Res<ButtonInput<Key>>>, mut shown: ResMut<MinimapShown>) {
    if keys.is_some_and(|k| k.get_just_pressed().any(is_map_key)) {
        shown.0 = !shown.0;
        info!(shown = shown.0, "minimap toggled");
    }
}

/// Shows the map while it is toggled on and a region shows the fly, rebuilds the block's image
/// when the region changes, and turns it and places the dot every frame they move.
#[allow(clippy::type_complexity)]
fn update_minimap(
    (shown, motion, scene): (Res<MinimapShown>, Res<FlyMotion>, Option<Res<TerrainScene>>),
    mut images: ResMut<Assets<Image>>,
    mut drawn: Local<std::sync::Weak<RegionGrid>>,
    mut map: Single<&mut Node, (With<Minimap>, Without<MinimapDot>)>,
    mut block: Single<(&mut ImageNode, &mut UiTransform), With<MinimapBlock>>,
    mut dot: Single<&mut Node, (With<MinimapDot>, Without<Minimap>)>,
) {
    let fly = motion.0.filter(|m| m.world == ShotWorld::Region);
    let grid = scene
        .filter(|_| shown.0 && fly.is_some())
        .map(|s| s.grid.clone());
    let display = if grid.is_some() {
        Display::Flex
    } else {
        Display::None
    };
    if map.display != display {
        map.display = display;
    }
    let (Some(grid), Some(fly)) = (grid, fly) else {
        return;
    };
    let (image, transform) = &mut *block;
    if !drawn.ptr_eq(&Arc::downgrade(&grid)) {
        image.image = images.add(Image::new(
            Extent3d {
                width: TEXELS,
                height: TEXELS,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            block_rgba(&grid.apron),
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        ));
        *drawn = Arc::downgrade(&grid);
    }
    let yaw = fly.yaw();
    let turn = map_turn(yaw);
    if transform.rotation != turn {
        transform.rotation = turn;
    }
    let offset = marker_offset(fly.pos_m.x, fly.pos_m.z, yaw);
    let (left, top) = (
        px((CANVAS_PX - DOT_PX) / 2.0 + offset.x),
        px((CANVAS_PX - DOT_PX) / 2.0 + offset.y),
    );
    if dot.left != left || dot.top != top {
        dot.left = left;
        dot.top = top;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const APRON_M: f64 = 2_400_000.0;
    const RES: u32 = 65;

    /// An apron with water west of `x = 0` (the sea at 0 over ground at −100 m) and land at
    /// +100 m east of it.
    fn half_sea() -> Field {
        let n = RES as usize;
        let mut elevation = vec![0f32; n * n];
        for r in 0..n {
            for c in 0..n {
                elevation[r * n + c] = if c < n / 2 { -100.0 } else { 100.0 };
            }
        }
        let mut field = Field::dry(RES, APRON_M, elevation, vec![[0; 4]; n * n]);
        let elevation = field.elevation_m().to_vec();
        for (level, h) in field.water_level_m_mut().iter_mut().zip(elevation) {
            if h < 0.0 {
                *level = 0.0;
            }
        }
        field
    }

    #[test]
    fn the_water_share_reads_the_apron() {
        let field = half_sea();
        assert_eq!(water_share(&field, -300_000.0, 0.0), 1.0);
        assert_eq!(water_share(&field, 300_000.0, 0.0), 0.0);
        let coast = water_share(&field, -APRON_M / 128.0, 0.0);
        assert!(coast > 0.0 && coast < 1.0, "{coast}");
        assert_eq!(water_share(&field, 2.0 * APRON_M, 0.0), 0.0, "outside");
    }

    #[test]
    fn land_water_and_the_coast_differ() {
        let (land, water, coast) = (texel_colour(0.0), texel_colour(1.0), texel_colour(0.5));
        assert_eq!(land, LAND.map(|c| c as u8));
        assert_eq!(water, WATER.map(|c| c as u8));
        assert_eq!(coast, COAST.map(|c| c as u8));
        assert!(land[3] < 255 && water[3] < 255, "translucent");
    }

    #[test]
    fn the_block_shows_the_sea_west_and_the_land_east() {
        let rgba = block_rgba(&half_sea());
        assert_eq!(rgba.len(), (TEXELS * TEXELS * 4) as usize);
        let at = |row: u32, col: u32| {
            let i = ((row * TEXELS + col) * 4) as usize;
            [rgba[i], rgba[i + 1], rgba[i + 2], rgba[i + 3]]
        };
        let mid = TEXELS / 2;
        assert_eq!(at(mid + 10, 20), texel_colour(1.0), "west is sea");
        assert_eq!(at(mid + 10, TEXELS - 20), texel_colour(0.0), "east is land");
        assert_eq!(at(0, mid), BORDER, "the block's edge");
        // The current region's outline, the middle cell's edges, and nothing beyond it.
        let cell = TEXELS / REGIONS;
        let (lo, hi) = (cell * (REGIONS / 2), cell * (REGIONS / 2 + 1));
        assert_eq!(at(mid - 5, lo)[3], LINES[3].max(texel_colour(1.0)[3]));
        assert_eq!(at(hi, mid + 5)[3], LINES[3].max(LAND[3] as u8));
        assert_eq!(
            at(mid + 10, lo - 10),
            texel_colour(1.0),
            "no line west of it"
        );
        assert_eq!(at(20, lo), texel_colour(1.0), "no line north of it");
    }

    #[test]
    fn the_heading_turns_to_the_top() {
        // Half a region (150 km) on screen.
        let h = BLOCK_PX / REGIONS as f32 / 2.0;
        let near = |a: Vec2, b: Vec2| (a - b).length() < 1e-4;
        // Facing north: north up, east right.
        assert!(near(
            marker_offset(0.0, -150_000.0, 0.0),
            Vec2::new(0.0, -h)
        ));
        assert!(near(marker_offset(150_000.0, 0.0, 0.0), Vec2::new(h, 0.0)));
        // Facing east (yaw −90°, positive west): east is up, north to the left.
        let east = -std::f32::consts::FRAC_PI_2;
        assert!(near(
            marker_offset(150_000.0, 0.0, east),
            Vec2::new(0.0, -h)
        ));
        assert!(near(
            marker_offset(0.0, -150_000.0, east),
            Vec2::new(-h, 0.0)
        ));
        // Facing west: west is up.
        let west = std::f32::consts::FRAC_PI_2;
        assert!(near(
            marker_offset(-150_000.0, 0.0, west),
            Vec2::new(0.0, -h)
        ));
    }

    #[test]
    fn the_question_mark_is_the_map_key() {
        assert!(is_map_key(&Key::Character("?".into())));
        assert!(!is_map_key(&Key::Character("/".into())));
        assert!(!is_map_key(&Key::Escape));
    }

    fn hud_app() -> App {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
            bevy::image::ImagePlugin::default(),
        ))
        .add_plugins((
            super::super::altitude::AltitudeOverlayPlugin,
            super::super::position::PositionOverlayPlugin,
            MinimapPlugin,
        ))
        .init_resource::<crate::fly_camera::FlyState>()
        .init_resource::<crate::globe_flight::GlobeFlightState>()
        .init_resource::<crate::globe_flight::GlobeLook>()
        .init_resource::<crate::time::GlobeTime>()
        .init_resource::<ButtonInput<Key>>();
        app.update();
        app
    }

    #[test]
    fn the_map_sits_below_the_compass_and_toggles_with_the_key() {
        let mut app = hud_app();
        let world = app.world_mut();
        let column = world
            .query_filtered::<&Children, With<HudColumn>>()
            .single(world)
            .unwrap();
        let last = *column.last().unwrap();
        let before = column[column.len() - 2];
        assert!(world.get::<Minimap>(last).is_some(), "the map is last");
        assert_eq!(
            world.get::<Name>(before).map(Name::as_str),
            Some("Compass rose")
        );
        let press = |app: &mut App| {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<Key>>();
            keys.press(Key::Character("?".into()));
            app.update();
            let mut keys = app.world_mut().resource_mut::<ButtonInput<Key>>();
            keys.release(Key::Character("?".into()));
            keys.clear();
            app.update();
        };
        assert!(
            !app.world().resource::<MinimapShown>().0,
            "hidden at launch"
        );
        press(&mut app);
        assert!(app.world().resource::<MinimapShown>().0);
        // No region shows the fly, so the map stays hidden.
        let world = app.world_mut();
        let node = world
            .query_filtered::<&Node, With<Minimap>>()
            .single(world)
            .unwrap();
        assert_eq!(node.display, Display::None);
        press(&mut app);
        assert!(!app.world().resource::<MinimapShown>().0);
    }
}
