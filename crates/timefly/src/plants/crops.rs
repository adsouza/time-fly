//! Short, instanced runs of crop rows. Each block uses the terrain's rotated
//! coordinates, so tile boundaries neither restart nor double up the rows.
mod mesh;

use super::{
    PlantSurface, PlantTiles, PlantView,
    tiles::{PlantAssets, PlantTileSystems},
};
use crate::{render_origin::RenderOriginSystems, scatter::ScatterAnchor, terrain::TERRAIN_LAYER};
use bevy::{
    camera::visibility::{RenderLayers, VisibilityRange},
    math::{DVec2, DVec3},
    mesh::MeshTag,
    prelude::*,
};
use timefly_core::{
    deep_time::PRESENT_YEAR_CE,
    geo::{geo_to_latlon, render_to_geo},
    landuse::parcels::{parcel_at, planted_row, row_angle, unit_hash},
    settlement::FieldPatch,
    spatial::TileRect,
    terrain::{blended_water, drawn_ground_m, swash::swash_crest_m},
    vegetation::{kinds::SizeClass, place::cropland},
};

const LENGTH: f32 = 3.2;
const SPACING: f32 = 0.8; // Five rows per four-metre band in fields_at.
const WIND: u32 = 0x65ac71;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Component)]
pub(super) enum Crop {
    Wheat,
    Corn,
    Rice,
}
use Crop::*;

#[derive(Resource)]
struct Models([[Handle<Mesh>; 2]; 3]);
#[derive(Component)]
struct Checked;

pub(super) fn install(app: &mut App) {
    app.add_systems(Startup, setup).add_systems(
        PostUpdate,
        attach.after(PlantTileSystems).before(RenderOriginSystems),
    );
}
fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>) {
    commands.insert_resource(Models(
        [Wheat, Corn, Rice].map(|crop| [false, true].map(|ripe| meshes.add(mesh::row(crop, ripe)))),
    ));
}

// Where native maize farming had reached by `age`, in the Americas: Mexico and
// Central America from about 9 ka, the Andes and lowland South America from
// 7 ka, the US Southwest from 4.1 ka and eastern North America from 2.1 ka.
fn native_maize(age: f64, lat: f64, lon: f64) -> bool {
    let inside = |s: f64, n: f64, w: f64, e: f64| (s..=n).contains(&lat) && (w..=e).contains(&lon);
    age <= 9000. && inside(7., 26., -118., -77.)
        || age <= 7000. && (-40.0..7.).contains(&lat)
        || age <= 4100. && inside(26., 40., -118., -100.)
        || age <= 2100. && inside(26., 50., -100., -60.)
}

// Where paddy rice had reached by `age`: the Yangtze and South China from
// 9 ka, the Ganges plain and Southeast Asia from 4.5 ka, southern India from
// 3.5 ka and Korea and Japan from 3 ka. The Indus, the Yellow River and the
// Deccan's dry farms grew wheat, barley and millet.
fn paddy(age: f64, lat: f64, lon: f64) -> bool {
    let inside = |s: f64, n: f64, w: f64, e: f64| (s..=n).contains(&lat) && (w..=e).contains(&lon);
    age <= 9000. && inside(18., 33., 97., 123.)
        || age <= 4500. && (inside(20., 30., 78., 92.5) || inside(-10., 22., 92.5, 126.))
        || age <= 3500. && inside(8., 20., 76., 87.)
        || age <= 3000. && inside(31., 42., 124., 142.)
}

// Stylised regional mixes on land already cultivated in this snapshot. Wheat
// stands in for the other small grains (barley, millet, sorghum).
fn choose(age: f64, lat: f64, lon: f64, roll: f32) -> Option<Crop> {
    let year = f64::from(PRESENT_YEAR_CE) - age;
    let america = (-169.0..=-34.).contains(&lon);
    if age > 11000. || lat.abs() > 65. {
        return None;
    }
    if america {
        // European wheat joins maize only once colonial farming spread.
        let colonial = year >= 1550.;
        if colonial && lat.abs() >= 18. && roll >= 0.65 {
            return Some(Wheat);
        }
        return (native_maize(age, lat, lon) || colonial && (-40.0..=50.).contains(&lat))
            .then_some(Corn);
    }
    if lat < -12. && lon > 110. && year < 1788. {
        return None;
    }
    if paddy(age, lat, lon) && (roll < 0.72 || lat.abs() < 24.) {
        return Some(Rice);
    }
    if year >= 1550. && lat.abs() < 52. && roll < 0.3 {
        return Some(Corn);
    }
    (lat.abs() >= 18. || (20.0..=55.).contains(&lon)).then_some(Wheat)
}

fn rows(rect: TileRect, mut visit: impl FnMut(DVec2, DVec2, f32, [i32; 2], bool)) {
    let min = DVec2::from_array(rect.min_m);
    let max = min + rect.size_m;
    let mut blocks = Vec::new();
    for p in [min, max, DVec2::new(min.x, max.y), DVec2::new(max.x, min.y)] {
        let block = parcel_at(p.as_vec2().to_array()).block;
        if blocks.contains(&block) {
            continue;
        }
        blocks.push(block);
        let angle = row_angle(block);
        let axis = Vec2::from_angle(angle).as_dvec2();
        runs(rect, DVec2::ZERO, axis, |at, _, _| {
            let xz = at.as_vec2().to_array();
            if let Some((key, ripe)) = planted_row(xz, block, LENGTH * 0.5) {
                visit(at, axis, angle, key, ripe);
            }
        });
    }
}

fn runs(rect: TileRect, origin: DVec2, axis: DVec2, mut visit: impl FnMut(DVec2, f64, f64)) {
    let min = DVec2::from_array(rect.min_m);
    let max = min + rect.size_m;
    let side = axis.perp();
    let mid = (min + max) * 0.5 - origin;
    let radius = rect.size_m * 0.5 * (axis.x.abs() + axis.y.abs());
    let indices = |v: f64, step: f64| {
        ((v - radius) / step).floor() as i32..=((v + radius) / step).ceil() as i32
    };
    for i in indices(mid.dot(axis), LENGTH.into()) {
        for j in indices(mid.dot(side), SPACING.into()) {
            let u = i as f64 * LENGTH as f64;
            let v = j as f64 * SPACING as f64;
            let at = origin + (axis * u + side * v);
            if !rect.contains(at.x, at.y) {
                continue;
            }
            visit(at, u, v);
        }
    }
}

// Match the strip coordinates and ripeness in terrain.wesl, including
// negative strip indices on the other side of the access lane.
fn farm_rows(
    rect: TileRect,
    farm: &FieldPatch,
    mut visit: impl FnMut(DVec2, DVec2, f32, [i32; 2], bool),
) {
    let area = farm.area;
    let origin = DVec2::from_array(area.centre);
    let angle = -area.yaw;
    let axis = DVec2::from_angle(angle);
    let mid = DVec2::from_array(rect.min_m) + rect.size_m * 0.5;
    if !area.contains(mid.x, mid.y, rect.size_m) {
        return;
    }
    runs(rect, origin, axis, |at, u, v| {
        if u.abs() + f64::from(LENGTH) * 0.5 >= area.half[0]
            || v.abs() >= area.half[1]
            || v.abs() < farm.lane_m * 0.5 + 0.5
        {
            return;
        }
        let strip = v / farm.strip_m;
        if (strip - strip.round()).abs() * farm.strip_m < 0.75 {
            return;
        }
        let key = [strip.floor() as i32, (origin.x as f32 / 10.).floor() as i32];
        let kind = unit_hash(key, 0x51a7e9);
        if kind >= 0.33 {
            visit(at, axis, angle as f32, key, kind >= 0.66);
        }
    });
}

fn attach(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    tiles: Res<PlantTiles>,
    checked: Query<(), With<Checked>>,
    models: Res<Models>,
    art: Res<PlantAssets>,
    settlements: Option<Res<crate::settlement::SettlementTiles>>,
) {
    let Some(v) = view else { return };
    let g = &v.grid;
    let age = g.spec.snapshot.0;
    if age > 11000.
        || !tiles
            .grid()
            .is_some_and(|grid| std::sync::Arc::ptr_eq(g, grid))
    {
        return;
    }
    let Some(rail) = tiles.rail_clearance.as_ref() else {
        return;
    };
    for tile in tiles
        .placed()
        .filter(|t| t.shown && t.key.class == SizeClass::Ground && !checked.contains(t.entity))
    {
        let rect = tile.key.rect();
        let centre = tile.key.centre();
        if centre.distance(v.camera_local_m.xz()) > 32. {
            continue;
        }
        let ground = |p: DVec2| drawn_ground_m(g, &v.settings, p.x, p.y, 0);
        if (f64::from(ground(centre)) - v.camera_local_m.y).abs() > 32. {
            continue;
        }
        // Wait while a settlement tile that reaches this one is not placed.
        let field = match settlements.as_ref().map(|s| s.field_for(rect, g)) {
            None => None,
            Some(Some(field)) => field,
            Some(None) => continue,
        };
        commands.entity(tile.entity).insert(Checked);
        let (lat, lon) = geo_to_latlon(render_to_geo(
            g.spec.frame().local_to_dir(centre.x, centre.y),
        ));
        let mut plant = |p: DVec2, axis: DVec2, angle: f32, key, ripe: bool, district: bool| {
            let Some(crop) = choose(age, lat, lon, unit_hash(key, 0xa7cc91)) else {
                return;
            };
            let foot = |q: DVec2| {
                let (x, z) = (q.x, q.y);
                if field
                    .as_ref()
                    .is_some_and(|f| f.cleared(x, z) || f.reserved(x, z))
                    || (!district
                        && (field.as_ref().is_some_and(|f| f.cultivated(x, z))
                            || !cropland(g, x, z)))
                {
                    return None;
                }
                let y = ground(q);
                let w = blended_water(g, x, z);
                if w.ribbon_m >= 0. && (w.level_m >= y || swash_crest_m(g, x, z) > 0.)
                    || !rail.allows(DVec3::new(x, y.into(), z), 2.2)
                {
                    return None;
                }
                Some(y)
            };
            let r = axis * (LENGTH as f64 * 0.5);
            let Some(y) = foot(p) else { return };
            let (Some(a), Some(b)) = (foot(p - r), foot(p + r)) else {
                return;
            };
            let slope = (b - a) / LENGTH;
            if slope.abs() > 0.23 || ((a + b) * 0.5 - y).abs() > 0.045 {
                return;
            }
            let rotation = Quat::from_rotation_y(-angle) * Quat::from_rotation_z(slope.atan());
            commands.spawn((
                ChildOf(tile.entity),
                crop,
                ScatterAnchor {
                    local_m: DVec3::new(p.x, f64::from(y) - 0.035, p.y),
                },
                Mesh3d(models.0[crop as usize][ripe as usize].clone()),
                MeshMaterial3d(
                    art.material(SizeClass::Ground, PlantSurface::Foliage)
                        .clone(),
                ),
                MeshTag::new(WIND),
                // Ground scale, like the scatter: thousands of rows near the fly.
                bevy::light::NotShadowCaster,
                Transform::from_rotation(rotation).with_scale(Vec3::new(slope.hypot(1.), 1., 1.)),
                RenderLayers::layer(TERRAIN_LAYER),
                VisibilityRange {
                    start_margin: 0.0..0.0,
                    end_margin: 12.0..18.0,
                    use_aabb: false,
                },
            ));
        };
        rows(rect, |p, a, y, k, r| plant(p, a, y, k, r, false));
        if let Some(f) = &field {
            for farm in f.farms() {
                farm_rows(rect, farm, |p, a, y, k, r| plant(p, a, y, k, r, true));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn regional_crops_follow_the_snapshot() {
        assert_eq!(choose(1000., 35., -90., 0.9), Some(Corn));
        assert_eq!(choose(1000., 48., 3., 0.1), Some(Wheat));
        assert_eq!(choose(0., 24., 101., 0.3), Some(Rice));
        assert_eq!(choose(15000., 35., -90., 0.1), None);
    }

    #[test]
    fn maize_and_rice_follow_their_spread() {
        let all = |age, lat, lon| [0.1, 0.5, 0.9].map(|r| choose(age, lat, lon, r));
        // The 1526 stop, before colonial wheat: Tenochtitlan, Cahokia, Cusco.
        for (lat, lon) in [(19.4, -99.1), (38.6, -90.1), (-13.5, -72.)] {
            assert_eq!(all(500., lat, lon), [Some(Corn); 3], "({lat}, {lon})");
        }
        // Mexico at 9 ka, but not yet the Ohio valley or the Andes.
        assert_eq!(choose(9000., 19.4, -99.1, 0.5), Some(Corn));
        assert_eq!(choose(5000., 40., -83., 0.5), None);
        assert_eq!(choose(8000., -13.5, -72., 0.5), None);
        assert_eq!(choose(1000., 40., -83., 0.5), Some(Corn));
        // Colonial wheat after 1550 in temperate America.
        assert_eq!(choose(97., 40., -95., 0.9), Some(Wheat));
        // Harappan, Yellow River and Jomon fields are not paddies.
        for (age, lat, lon) in [
            (4500., 23.9, 70.2),
            (4500., 30.6, 72.9),
            (6000., 34.8, 111.2),
            (5000., 35.7, 139.7),
        ] {
            assert!(!all(age, lat, lon).contains(&Some(Rice)), "({lat}, {lon})");
        }
        // The Yangtze at 8 ka, the Ganges at 3 ka and Japan at 1 ka are.
        for (age, lat, lon) in [
            (8000., 30.5, 114.3),
            (3000., 25.6, 85.1),
            (1000., 35., 135.8),
        ] {
            assert_eq!(choose(age, lat, lon, 0.1), Some(Rice), "({lat}, {lon})");
        }
    }

    #[test]
    fn farm_rows_follow_the_lane_and_skip_bare_strips() {
        let farm = FieldPatch {
            area: timefly_core::settlement::OrientedRect {
                centre: [-12., 3.],
                half: [80., 65.],
                yaw: 0.72,
            },
            strip_m: 13.,
            lane_m: 3.,
        };
        let mut count = 0;
        farm_rows(
            TileRect {
                min_m: [-128.; 2],
                size_m: 256.,
            },
            &farm,
            |at, axis, _, key, ripe| {
                let [u, v] = farm.area.to_local(at.x, at.y);
                assert!(u.abs() + f64::from(LENGTH) / 2. < 80. && v.abs() < 65. && v.abs() > 1.5);
                assert!(axis.dot(DVec2::from_angle(-farm.area.yaw)) > 0.999);
                assert_eq!(key, [(v / 13.).floor() as i32, -2]);
                let kind = unit_hash(key, 0x51a7e9);
                assert!(kind >= 0.33);
                assert_eq!(ripe, kind >= 0.66);
                count += 1;
            },
        );
        assert!(count > 500);
    }

    #[test]
    fn rows_join_across_tiles_even_at_block_boundaries() {
        let collect = |offset: f64, size: f64| {
            let mut points = Vec::new();
            for i in 0..(96. / size) as i32 {
                for j in 0..(96. / size) as i32 {
                    rows(
                        TileRect {
                            min_m: [offset + i as f64 * size, offset + j as f64 * size],
                            size_m: size,
                        },
                        |at, _, angle, _, _| {
                            assert_eq!(angle, row_angle(parcel_at(at.as_vec2().to_array()).block));
                            points.push((at.x.to_bits(), at.y.to_bits()));
                        },
                    );
                }
            }
            points.sort_unstable();
            points
        };
        let mut total = 0;
        for offset in [-48., 650., -740.] {
            let small = collect(offset, 16.);
            assert_eq!(small, collect(offset, 96.));
            total += small.len();
        }
        assert!(total > 500);
    }

    #[test]
    fn shared_breeze_keeps_roots_fixed_and_ripe_corn_has_golden_cobs() {
        use bevy::mesh::VertexAttributeValues::Float32x4;
        for crop in [Wheat, Corn, Rice] {
            let mut heights = Vec::new();
            for ripe in [false, true] {
                let mesh = mesh::row(crop, ripe);
                let pos = mesh
                    .attribute(Mesh::ATTRIBUTE_POSITION)
                    .unwrap()
                    .as_float3()
                    .unwrap();
                let Some(Float32x4(colours)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR) else {
                    panic!()
                };
                let mut roots = 0;
                for (p, c) in pos.iter().zip(colours) {
                    if p[1] == 0. {
                        assert_eq!(c[1], 0.);
                        roots += 1;
                    } else {
                        assert!(c[1] > 0.);
                    }
                }
                assert!(roots > 0);
                heights.push(pos.iter().map(|p| p[1]).fold(0., f32::max));
                if crop == Corn {
                    let Some(bevy::mesh::VertexAttributeValues::Float32x2(uv)) =
                        mesh.attribute(Mesh::ATTRIBUTE_UV_0)
                    else {
                        panic!()
                    };
                    assert_eq!(
                        pos.iter()
                            .zip(uv)
                            .any(|(p, c)| (0.8..1.5).contains(&p[1]) && c[0] > 0.95),
                        ripe
                    );
                }
            }
            assert!(heights[1] > heights[0]);
        }
    }
}
