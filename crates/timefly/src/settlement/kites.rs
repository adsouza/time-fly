//! Rooftop kites. The tile owns the lines and paper sails, so streaming and
//! render-origin changes move them with the buildings they belong to.
use super::tiles::TileLayout;
use crate::terrain::TERRAIN_LAYER;
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::{RenderLayers, VisibilityRange},
    light::NotShadowCaster,
    math::DVec3,
    mesh::PrimitiveTopology,
    prelude::*,
};
use std::sync::LazyLock;
use timefly_core::{
    geo::{geo_to_latlon, render_to_geo},
    worldgen::generate::RegionGrid,
};

// See data/culture/kites.md for the historical evidence and geographic limits.
// Index the edges once so a roof only tests crossings in its latitude band.
#[derive(serde::Deserialize)]
struct Tradition {
    start_ce: i32,
    rings: Vec<Vec<[f64; 2]>>,
}

struct Band {
    start_ce: i32,
    west: f64,
    east: f64,
    edges: Vec<[[f64; 2]; 2]>,
}

type Atlas = std::collections::BTreeMap<i32, Vec<Band>>;
static ATLAS: LazyLock<Atlas> = LazyLock::new(|| {
    let countries: std::collections::BTreeMap<String, Tradition> =
        serde_json::from_str(include_str!("../../../../data/culture/kites.json")).unwrap();
    let mut atlas = Atlas::new();
    for country in countries.values() {
        for ring in &country.rings {
            assert_eq!(ring.first(), ring.last());
            let mut bands = std::collections::BTreeMap::new();
            for pair in ring.windows(2) {
                let [[x, y], [u, v]] = [pair[0], pair[1]];
                for lat in y.min(v).floor() as i32..=y.max(v).floor() as i32 {
                    let band = bands.entry(lat).or_insert_with(|| Band {
                        start_ce: country.start_ce,
                        west: x,
                        east: x,
                        edges: Vec::new(),
                    });
                    band.west = band.west.min(x).min(u);
                    band.east = band.east.max(x).max(u);
                    band.edges.push([pair[0], pair[1]]);
                }
            }
            for (lat, band) in bands {
                atlas.entry(lat).or_default().push(band);
            }
        }
    }
    atlas
});

fn eligible(lat: f64, lon: f64, year: f64) -> bool {
    ATLAS.get(&(lat.floor() as i32)).is_some_and(|bands| {
        bands.iter().any(|band| {
            year >= f64::from(band.start_ce)
                && (band.west..=band.east).contains(&lon)
                && band
                    .edges
                    .iter()
                    .filter(|&&[[x, y], [u, v]]| {
                        (y > lat) != (v > lat) && lon < x + (lat - y) * (u - x) / (v - y)
                    })
                    .count()
                    % 2
                    == 1
        })
    })
}

#[derive(Resource)]
pub(super) struct KiteAssets {
    roofs: Vec<Option<Vec3>>,
    sails: [Handle<Mesh>; 3],
    paper: Handle<StandardMaterial>,
}

#[derive(Component)]
pub(super) struct Kite(f32);

// One mesh pivots at the roof. A bowed cross spar separates the contrasting
// paper panels. The narrow line ends at the bridle even as the kite banks.
fn sail(height: f32, colour: [f32; 4]) -> Mesh {
    let mut positions = Vec::new();
    let mut colours = Vec::new();
    let mut tri = |points: [Vec3; 3], c: [f32; 4]| {
        positions.extend(points.map(|p| p.to_array()));
        colours.extend([c; 3]);
    };
    let hub = Vec3::Y * height;
    let top = hub + Vec3::Y * 0.91;
    let bottom = hub - Vec3::Y * 1.12;
    let cream = [1., 0.88, 0.55, 1.];
    let dark = [0.028, 0.035, 0.09, 1.];
    for sign in [-1., 1.] {
        let wing = hub + Vec3::new(sign * 1.02, -0.12, -0.09);
        let shoulder = hub + Vec3::new(sign * 0.48, 0.24, -0.04);
        tri([top, shoulder, wing], colour);
        tri([top, hub, shoulder], cream);
        tri([hub, wing, shoulder], dark);
        tri([hub, bottom, wing], colour);
        tri(
            [
                bottom,
                bottom + Vec3::new(sign * 0.19, -0.18, 0.),
                bottom - Vec3::Y * 0.11,
            ],
            dark,
        );
    }
    let w = Vec3::X * 0.005;
    tri([-w, w, hub + w], dark);
    tri([-w, hub + w, hub - w], dark);
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
}

// Use an interior point on the highest upward-facing roof facet. The
// footprint centre can be open sky, and the parapet sits above the deck.
fn roof_point(mesh: &Mesh) -> Option<Vec3> {
    use bevy::mesh::VertexAttributeValues::{Float32x3, Float32x4};
    let Float32x3(pos) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)? else {
        return None;
    };
    let Float32x4(col) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)? else {
        return None;
    };
    let indices = mesh.indices()?.iter().collect::<Vec<_>>();
    indices
        .as_chunks::<3>()
        .0
        .iter()
        .filter_map(|tri| {
            if col[tri[0]][0] != super::meshes::Part::Roof as u8 as f32 / 255. {
                return None;
            }
            let [a, b, c] = tri.map(|i| Vec3::from(pos[i]));
            let centre = (a + b + c) / 3.;
            ((b - a).cross(c - a).y > 0. && centre.y > 0.5).then_some(centre)
        })
        .max_by(|a, b| a.y.total_cmp(&b.y))
}

pub(super) fn load(
    buildings: Res<super::SettlementAssets>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(KiteAssets {
        roofs: buildings
            .forms
            .iter()
            .map(|h| meshes.get(h).and_then(roof_point))
            .collect(),
        sails: [
            (38., [0.95, 0.04, 0.025, 1.]),
            (56., [0.01, 0.42, 0.78, 1.]),
            (73., [1., 0.56, 0.015, 1.]),
        ]
        .map(|(h, c)| meshes.add(sail(h, c))),
        paper: materials.add(StandardMaterial {
            unlit: true,
            cull_mode: None,
            ..default()
        }),
    });
}

pub(super) fn roofs(
    assets: &KiteAssets,
    grid: &RegionGrid,
    anchor: DVec3,
    layout: &TileLayout,
) -> std::collections::BTreeMap<usize, Vec3> {
    let year = f64::from(timefly_core::deep_time::PRESENT_YEAR_CE) - grid.spec.snapshot.0;
    if year < 1000. || layout.buildings.is_empty() {
        return Default::default();
    }
    let frame = grid.spec.frame();
    let coords = |x, z| geo_to_latlon(render_to_geo(frame.local_to_dir(x, z)));
    // A 4 km tile fits comfortably inside this padded search at these latitudes.
    let (lat, lon) = coords(anchor.x, anchor.z);
    if !ATLAS
        .range((lat - 0.1).floor() as i32..=(lat + 0.1).floor() as i32)
        .flat_map(|(_, bands)| bands)
        .any(|b| year >= f64::from(b.start_ce) && lon >= b.west - 0.2 && lon <= b.east + 0.2)
    {
        return Default::default();
    }
    let mut cells = std::collections::BTreeMap::new();
    for (index, b) in layout.buildings.iter().enumerate() {
        let Some(point) = assets.roofs[usize::from(b.mesh)] else {
            continue;
        };
        let [x, z] = b.building.footprint.centre;
        let cell = ((x / 400.).floor() as i32, (z / 400.).floor() as i32);
        let (lat, lon) = coords(x, z);
        if !eligible(lat, lon, year) {
            continue;
        }
        let height = point.y * b.building.height_m;
        let entry = cells.entry(cell).or_insert((height, index, point));
        if height > entry.0 {
            *entry = (height, index, point);
        }
    }
    cells
        .into_values()
        .map(|(_, index, point)| (index, point))
        .collect()
}

pub(super) fn launch(
    commands: &mut Commands,
    assets: &KiteAssets,
    building: Entity,
    b: &super::tiles::PlacedBuilding,
    roof: Vec3,
) {
    // Inherit the building's visibility and lifetime. Undo its nonuniform
    // scale before animating the lines so their lengths remain in metres.
    let scale = super::meshes::building_transform(&b.building, b.ground_m).scale;
    let pivot = commands
        .spawn((
            Transform::from_translation(roof).with_scale(scale.recip()),
            Visibility::Inherited,
            ChildOf(building),
        ))
        .id();
    for (i, mesh) in assets.sails.iter().enumerate() {
        let phase = (b.seed % 1000) as f32 * std::f32::consts::TAU / 1000.0 + i as f32 * 2.1;
        commands.spawn((
            Kite(phase),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(assets.paper.clone()),
            Transform::default(),
            ChildOf(pivot),
            NotShadowCaster,
            RenderLayers::layer(TERRAIN_LAYER),
            VisibilityRange {
                start_margin: 0.0..0.0,
                end_margin: 500.0..550.0,
                use_aabb: false,
            },
        ));
    }
}

pub(super) fn fly(
    time: Res<Time<Virtual>>,
    mut kites: Query<(&Kite, &ViewVisibility, &mut Transform)>,
) {
    let t = time.elapsed_secs();
    for (Kite(phase), visible, mut transform) in &mut kites {
        if !visible.get() {
            continue;
        }
        let drift = 0.22 * phase.sin() + 0.085 * (t * 0.81 + phase).sin();
        let lift = 0.32 + 0.09 * (t * 0.57 + phase).cos();
        transform.rotation = Quat::from_rotation_z(drift)
            * Quat::from_rotation_x(-lift)
            * Quat::from_rotation_y(0.33 * (t * 1.6 + phase).sin());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn launch_points_land_on_roofs_instead_of_open_courtyards() {
        let forms = super::super::meshes::form_meshes();
        let courtyard = roof_point(&forms[0]).unwrap();
        assert!(
            courtyard.x.abs().max(courtyard.z.abs()) > super::super::meshes::COURTYARD_SHARE / 2.
        );
        let deck = roof_point(&forms[1]).unwrap();
        assert!(deck.y < 1. && deck.y > 0.5);
        assert!(roof_point(&forms[5]).is_none());
    }
    #[test]
    fn each_tradition_starts_at_its_own_cutoff() {
        for (city, lat, lon, year) in [
            ("Kabul", 34.55, 69.21, 1900),
            ("Dhaka", 23.81, 90.41, 1740),
            ("Santiago", -33.45, -70.67, 1800),
            ("Kaifeng", 34.8, 114.3, 1000),
            ("London", 51.51, -0.12, 1801),
            ("Delhi", 28.61, 77.21, 1300),
            ("Tokyo", 35.68, 139.69, 1656),
            ("Seoul", 37.56, 126.98, 1776),
            ("Pyongyang", 39.04, 125.76, 1776),
            ("Lahore", 31.55, 74.34, 1839),
            ("Bangkok", 13.75, 100.5, 1703),
        ] {
            assert!(eligible(lat, lon, f64::from(year)), "{city}");
            assert!(!eligible(lat, lon, f64::from(year - 1)), "{city}");
        }
    }
    #[test]
    fn nearby_countries_and_sea_stay_clear() {
        for (lat, lon) in [
            (38.56, 68.77),
            (48.86, 2.35),
            (35., 145.8),
            (27.7, 85.32),
            (0., 0.),
        ] {
            assert!(!eligible(lat, lon, 2026.));
        }
    }
}
