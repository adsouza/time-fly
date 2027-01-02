//! Rooftop kites. The tile owns the lines and paper sails, so streaming and
//! render-origin changes move them with the buildings they belong to.
use super::tiles::TileLayout;
use crate::scene::TERRAIN_LAYER;
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::{RenderLayers, VisibilityRange},
    light::NotShadowCaster,
    math::DVec3,
    mesh::PrimitiveTopology,
    prelude::*,
};
use timefly_core::culture::kites;
use timefly_core::{
    geo::{geo_to_latlon, render_to_geo},
    region::grid::RegionGrid,
};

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
    mut turn: Option<ResMut<crate::scene::RegionAssetTurn>>,
    frame: Option<Res<bevy::diagnostic::FrameCount>>,
) {
    if !crate::scene::claim_region_asset_turn(turn.as_deref_mut(), frame.map(|f| f.0)) {
        return;
    }
    let timer = crate::scene::AssetLoadTimer::start();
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
            alpha_mode: crate::scene::FADES,
            ..default()
        }),
    });
    timer.finish("kite_assets");
}

pub(super) fn roofs(
    assets: &KiteAssets,
    grid: &RegionGrid,
    anchor: DVec3,
    layout: &TileLayout,
) -> std::collections::BTreeMap<usize, Vec3> {
    let age = grid.spec.snapshot;
    if layout.buildings.is_empty() {
        return Default::default();
    }
    let frame = grid.spec.frame();
    let coords = |x, z| geo_to_latlon(render_to_geo(frame.local_to_dir(x, z)));
    // A 4 km tile fits comfortably inside this padded search at these latitudes.
    let (lat, lon) = coords(anchor.x, anchor.z);
    if !kites::might_overlap(lat, lon, 0.1, 0.2, age) {
        return Default::default();
    }
    let mut cells = TallestRoofs::new();
    for (index, b) in layout.buildings.iter().enumerate() {
        let Some(point) = assets.roofs[usize::from(b.mesh)] else {
            continue;
        };
        let [x, z] = b.building.footprint.centre;
        let cell = ((x / 400.).floor() as i32, (z / 400.).floor() as i32);
        let (lat, lon) = coords(x, z);
        if !kites::eligible(lat, lon, age) {
            continue;
        }
        let height = point.y * b.building.height_m;
        keep_tallest(&mut cells, cell, (height, index, point));
    }
    cells
        .into_values()
        .map(|(_, index, point)| (index, point))
        .collect()
}

/// A roof in each 400 m cell: the tallest (its height, building index and kite point), the
/// first of equals.
type TallestRoofs = std::collections::BTreeMap<(i32, i32), (f32, usize, Vec3)>;

/// Keeps `roof` as its `cell`'s roof if it is the tallest there yet.
fn keep_tallest(cells: &mut TallestRoofs, cell: (i32, i32), roof: (f32, usize, Vec3)) {
    let entry = cells.entry(cell).or_insert(roof);
    if roof.0 > entry.0 {
        *entry = roof;
    }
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
    fn each_cell_keeps_its_tallest_roof_the_first_of_equals() {
        let mut cells = TallestRoofs::new();
        keep_tallest(&mut cells, (0, 0), (10.0, 1, Vec3::X));
        keep_tallest(&mut cells, (0, 0), (8.0, 2, Vec3::Y));
        keep_tallest(&mut cells, (0, 0), (10.0, 3, Vec3::Z));
        keep_tallest(&mut cells, (1, 0), (4.0, 4, Vec3::Y));
        keep_tallest(&mut cells, (1, 0), (12.0, 5, Vec3::Z));
        assert_eq!(cells[&(0, 0)], (10.0, 1, Vec3::X));
        assert_eq!(cells[&(1, 0)], (12.0, 5, Vec3::Z));
    }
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
}
