//! The road survey has already removed columns over other roads and buildings.
//! Rail beds stream independently. Keep the remaining supports in a separate
//! child per chunk so its concrete and collision boxes change together.
use super::*;
use crate::railways::RailBeds;
use timefly_core::flight::obstacles::Obstacle;

pub(in crate::settlement) struct Support {
    // Centre and half extents of the shaft and the wider cap, in region metres.
    parts: [(Vec3, Vec3); 2],
    yaw: f32,
}

impl Support {
    pub(super) fn new(top: Vec3, floor: f32, width: f32, depth: f32, yaw: f32) -> Self {
        let h = (top.y - floor).max(2.);
        let scale = (width / 6.).clamp(0.4, 1.);
        Self {
            parts: [
                (
                    top - Vec3::Y * (h * 0.5 + depth * 0.8),
                    Vec3::new(2.1 * scale, h, 1.7 * scale) * 0.5,
                ),
                (
                    top - Vec3::Y * (depth + 0.39 * scale),
                    Vec3::new(width * 0.76, scale, 1.9 * scale) * 0.5,
                ),
            ],
            yaw,
        }
    }

    pub(super) fn blocked(&self, rails: &RailBeds) -> bool {
        self.parts
            .iter()
            .any(|&(center, half)| rails.overlaps_box(center, half, self.yaw))
    }

    pub(in crate::settlement) fn draw(
        &self,
        origin: DVec2,
        mesh: &mut Builder,
        obstacles: &mut Vec<Obstacle>,
    ) {
        let offset = Vec3::new(origin.x as f32, 0., origin.y as f32);
        for (center, half) in self.parts {
            mesh.cuboid(center - offset, half * 2., Quat::from_rotation_y(self.yaw));
            obstacles.push(Obstacle::OrientedBox {
                centre_m: center.as_dvec3(),
                half_m: half,
                yaw: self.yaw,
            });
        }
    }
}

#[derive(Component)]
pub(in crate::settlement) struct Columns {
    origin: DVec2,
    supports: Vec<Support>,
    concrete: Handle<StandardMaterial>,
    visible: Vec<usize>,
    child: Option<Entity>,
}

impl Columns {
    pub(in crate::settlement) fn new(
        origin: DVec2,
        supports: Vec<Support>,
        concrete: Handle<StandardMaterial>,
    ) -> Self {
        Self {
            origin,
            supports,
            concrete,
            visible: Vec::new(),
            child: None,
        }
    }
}

pub(in crate::settlement) fn refresh(
    mut commands: Commands,
    mut chunks: Query<(Entity, &mut Columns)>,
    rails: Query<(Entity, &RailBeds)>,
    mut previous: Local<Option<Entity>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let tracks = rails.single().ok();
    let current = tracks.map(|(entity, _)| entity);
    let changed = current != *previous;
    *previous = current;
    let mut visible = Vec::new();
    for (chunk, mut columns) in &mut chunks {
        if !changed && !columns.is_added() {
            continue;
        }
        visible.clear();
        for (index, support) in columns.supports.iter().enumerate() {
            if !tracks.is_some_and(|(_, beds)| support.blocked(beds)) {
                visible.push(index);
            }
        }
        if columns.visible == visible {
            continue;
        }
        columns.visible.clone_from(&visible);
        // The nearby obstacle cache fingerprints survey entities by ID.
        if let Some(old) = columns.child.take() {
            commands.entity(old).despawn();
        }
        if visible.is_empty() {
            continue;
        }
        let mut mesh = Builder::default();
        let mut obstacles = Vec::new();
        for &index in &visible {
            columns.supports[index].draw(columns.origin, &mut mesh, &mut obstacles);
        }
        columns.child = Some(
            commands
                .spawn((
                    Mesh3d(meshes.add(concrete::mesh(&mesh))),
                    MeshMaterial3d(columns.concrete.clone()),
                    bevy::camera::visibility::RenderLayers::layer(crate::terrain::TERRAIN_LAYER),
                    crate::plants::obstacles::SurveyObstacles::new(obstacles),
                    ChildOf(chunk),
                ))
                .id(),
        );
    }
}
