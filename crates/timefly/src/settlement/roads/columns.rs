//! The road survey has already removed columns over other roads and buildings.
//! Rail beds stream independently. Keep the remaining supports in a separate
//! child per chunk so its concrete and collision boxes change together.
use super::*;
use crate::railways::RailBeds;
use timefly_settlement::roads::columns::Support;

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
            if !tracks
                .is_some_and(|(_, beds)| support.blocked(|c, h, yaw| beds.overlaps_box(c, h, yaw)))
            {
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
                    bevy::camera::visibility::RenderLayers::layer(crate::scene::TERRAIN_LAYER),
                    crate::scene::obstacles::SurveyObstacles::new(obstacles),
                    ChildOf(chunk),
                ))
                .id(),
        );
    }
}
