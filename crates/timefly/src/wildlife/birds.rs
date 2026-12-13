//! A small pool of perched birds. Cache the eligible trunk rings on the
//! owning tile, so a region or snapshot change also discards its perches.
use super::attention::{Response, Style};
use crate::geometry::{Builder, oval, taper};
use crate::plants::{
    PlantTiles, PlantView,
    material::{SWAY_AMPLITUDE, sway_offset},
    meshes::perch_ring,
    tiles::PlantTileSystems,
};
use crate::{
    render_origin::{RenderOrigin, RenderOriginSystems},
    ships::shade_floor_emissive,
    terrain::TERRAIN_LAYER,
};
use bevy::{
    camera::visibility::{RenderLayers, VisibilityRange},
    math::DVec3,
    prelude::*,
    transform::TransformSystems,
};
use timefly_core::vegetation::{kinds::plant_variant, place::Plant};

const CAP: usize = 16;
/// Songbirds were rare outside Australia until the Oligocene radiation.
const SONGBIRDS_FROM: f64 = 35e6;
const RANGE: f64 = 42.;
const HEAD: Vec3 = Vec3::new(0.063, 0.213, 0.);
const NEST: Vec3 = Vec3::new(-0.37, 0.049, 0.);

pub(crate) fn install(app: &mut App) {
    app.add_systems(Startup, setup).add_systems(
        PostUpdate,
        (
            cache.after(PlantTileSystems),
            draw.after(RenderOriginSystems),
        )
            .chain()
            .before(TransformSystems::Propagate),
    );
}

#[derive(Clone, Copy)]
pub(crate) struct Perch {
    root: DVec3,
    yaw: f32,
    seed: u32,
    sway: f32,
    pub(crate) nest: bool,
}

impl Perch {
    pub(crate) fn new(p: &Plant) -> Option<Self> {
        if !(6.0..=26.).contains(&p.height_m) || !p.seed.is_multiple_of(7) {
            return None;
        }
        let (ring, weight) = perch_ring(p.kind, plant_variant(p.seed))?;
        let root = p.local_m + (Quat::from_rotation_y(p.yaw) * ring * p.height_m).as_dvec3();
        Some(Self {
            root,
            yaw: p.yaw,
            seed: p.seed & 0xffffff,
            sway: weight * weight * p.height_m,
            nest: (p.seed / 7).is_multiple_of(4),
        })
    }
}

#[derive(Component)]
struct Perches(Vec<Perch>);

fn cache(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    tiles: Res<PlantTiles>,
    known: Query<(), With<Perches>>,
) {
    let Some(view) = view else { return };
    if view.grid.spec.snapshot.0 > SONGBIRDS_FROM {
        return;
    }
    for t in tiles
        .placed()
        .filter(|t| t.nearby_tree(&view, RANGE) && !known.contains(t.entity))
    {
        commands
            .entity(t.entity)
            .insert(Perches(t.plants.iter().filter_map(Perch::new).collect()));
    }
}

#[derive(Clone, Copy)]
enum Part {
    Branch,
    Body,
    Head,
    Nest,
}
#[derive(Component)]
pub(crate) struct Slot(usize, Part);

#[cfg(test)]
impl Slot {
    pub(crate) fn is_nest(&self) -> bool {
        matches!(self.1, Part::Nest)
    }
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut add = |b: Builder, [r, g, blue]: [u8; 3], part| {
        let mesh = b.mesh();
        let body = matches!(part, Part::Body | Part::Head).then(|| super::animal_body(&mesh));
        let mesh = meshes.add(mesh);
        let colour = Color::srgb_u8(r, g, blue);
        let paint = materials.add(StandardMaterial {
            base_color: colour,
            emissive: shade_floor_emissive(colour),
            perceptual_roughness: 0.9,
            ..default()
        });
        for i in 0..CAP {
            let mut entity = commands.spawn((
                Slot(i, part),
                Mesh3d(mesh.clone()),
                MeshMaterial3d(paint.clone()),
                Visibility::Hidden,
                bevy::light::NotShadowCaster,
                RenderLayers::layer(TERRAIN_LAYER),
                VisibilityRange {
                    start_margin: 0.0..0.0,
                    end_margin: 32.0..RANGE as f32,
                    use_aabb: false,
                },
            ));
            if let Some(body) = &body {
                entity.insert(body.clone());
            }
        }
    };
    // Origin at the toes. The thicker end penetrates the trunk centre.
    let mut branch = Builder::default();
    let fork = Vec3::new(-0.7, -0.032, 0.);
    taper(&mut branch, Vec3::new(-1.85, -0.23, 0.), fork, 0.1, 0.052);
    taper(&mut branch, fork, Vec3::new(0.28, -0.026, 0.), 0.052, 0.019);
    taper(
        &mut branch,
        fork,
        Vec3::new(-0.19, 0.038, 0.143),
        0.042,
        0.012,
    );
    add(branch, [104, 72, 46], Part::Branch);

    let mut breast = Builder::default();
    oval(
        &mut breast,
        Vec3::new(0., 0.138, 0.),
        Vec3::new(0.126, 0.089, 0.078),
    );
    add(breast, [227, 134, 57], Part::Body);
    let (mut wings, mut feet, mut eyes) =
        (Builder::default(), Builder::default(), Builder::default());
    for side in [-1., 1.] {
        oval(
            &mut wings,
            Vec3::new(-0.038, 0.161, 0.054 * side),
            Vec3::new(0.109, 0.056, 0.034),
        );
        taper(
            &mut wings,
            Vec3::new(-0.08, 0.156, 0.026 * side),
            Vec3::new(-0.263, 0.135, 0.042 * side),
            0.036,
            0.014,
        );
        let toe = Vec3::new(0.012, 0., side * 0.034);
        feet.prism(toe, toe + Vec3::new(-0.028, 0.087, 0.), 0.009);
        feet.prism(toe - Vec3::X * 0.033, toe + Vec3::X * 0.039, 0.008);
        oval(
            &mut eyes,
            HEAD + Vec3::new(0.042, 0.012, side * 0.053),
            Vec3::splat(0.012),
        );
    }
    add(wings, [43, 99, 147], Part::Body);
    add(feet, [55, 39, 29], Part::Body);
    let mut crown = Builder::default();
    oval(&mut crown, HEAD, Vec3::new(0.077, 0.072, 0.069));
    taper(
        &mut eyes,
        HEAD + Vec3::X * 0.063,
        HEAD + Vec3::new(0.136, -0.012, 0.),
        0.021,
        0.002,
    );
    add(crown, [43, 103, 155], Part::Head);
    add(eyes, [29, 25, 23], Part::Head);

    let (mut twigs, mut eggs) = (Builder::default(), Builder::default());
    oval(&mut twigs, NEST, Vec3::new(0.132, 0.054, 0.132));
    for layer in 0..5 {
        let point = |i: f32| {
            let (s, c) = (i * std::f32::consts::TAU / 12. + layer as f32 * 0.43).sin_cos();
            let radius = 0.11 + 0.012 * layer as f32;
            NEST + Vec3::new(
                s * radius,
                0.019 * layer as f32 + 0.007 * (i * 2.).sin(),
                c * radius,
            )
        };
        for i in 0..12 {
            twigs.prism(point(i as f32), point(i as f32 + 1.24), 0.014);
        }
    }
    for (x, z) in [(-0.044, 0.), (0.032, 0.042), (0.033, -0.042)] {
        oval(
            &mut eggs,
            NEST + Vec3::new(x, 0.082, z),
            Vec3::new(0.035, 0.049, 0.035),
        );
    }
    add(twigs, [151, 104, 56], Part::Nest);
    add(eggs, [190, 225, 218], Part::Nest);
}

fn draw(
    view: Option<Res<PlantView>>,
    tiles: Res<PlantTiles>,
    origin: Res<RenderOrigin>,
    time: Res<Time>,
    cached: Query<&Perches>,
    mut watching: Local<std::collections::HashMap<u32, Response>>,
    mut slots: Query<(
        &Slot,
        &mut Transform,
        &mut Visibility,
        Option<&mut super::Body>,
    )>,
) {
    let camera = view
        .as_ref()
        .map(|v| origin.to_render(v.camera_local_m))
        .unwrap_or_default();
    let mut near = Vec::new();
    if let Some(view) = view
        && view.grid.spec.snapshot.0 <= SONGBIRDS_FROM
    {
        for tile in tiles.placed().filter(|t| t.nearby_tree(&view, RANGE)) {
            let Ok(perches) = cached.get(tile.entity) else {
                continue;
            };
            for p in &perches.0 {
                let d = p.root.distance_squared(view.camera_local_m);
                if d < (RANGE + 2.).powi(2) {
                    near.push((d, p));
                }
            }
        }
        near.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.seed.cmp(&b.1.seed)));
    }
    watching.retain(|seed, _| near.iter().take(CAP).any(|(_, p)| p.seed == *seed));
    let clock = time.elapsed_secs_wrapped();
    // Advance each response once, even though a head has several paint layers.
    let mut poses = [(
        Transform::IDENTITY,
        Transform::IDENTITY,
        Transform::IDENTITY,
    ); CAP];
    for (i, &(_, p)) in near.iter().take(CAP).enumerate() {
        let bend = sway_offset(clock, p.seed, 1., SWAY_AMPLITUDE * p.sway);
        let yaw = Quat::from_rotation_y(p.yaw);
        let mut t = Transform::from_translation(
            origin.to_render(p.root) + yaw * Vec3::new(1.85 + bend.x, 0.23, bend.y),
        )
        .with_rotation(yaw);
        let branch = t;
        t.rotation *= Quat::from_rotation_y(if p.seed & 256 == 0 { 1.2 } else { -1.2 });
        let body = t;
        let phase = clock * 1.85 + (p.seed % 627) as f32 * 0.01;
        let idle = Quat::from_rotation_y(0.72 * phase.sin().powi(3))
            * Quat::from_rotation_z(0.16 * (phase * 2.).sin());
        let response = watching.entry(p.seed).or_default();
        response.step(
            Style::Bird,
            t.rotation.inverse() * (camera - t.translation) - HEAD,
            time.delta_secs(),
        );
        let turn = response.turn(Style::Bird)
            * idle.slerp(Quat::IDENTITY, response.weight)
            * Quat::from_rotation_x(0.24 * response.weight * (phase * 1.4).sin());
        t.translation += t.rotation * (HEAD - turn * HEAD);
        t.rotation *= turn;
        poses[i] = (branch, body, t);
    }
    for (Slot(i, part), mut transform, mut visibility, collider) in &mut slots {
        let Some((_, perch)) = near
            .get(*i)
            .filter(|(_, p)| p.nest || !matches!(part, Part::Nest))
        else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        if let Some(mut collider) = collider {
            collider.assign(perch.root);
        }
        let (branch, body, head) = poses[*i];
        let t = match part {
            Part::Head => head,
            Part::Body => body,
            _ => branch,
        };
        transform.set_if_neq(t);
        visibility.set_if_neq(Visibility::Inherited);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_perched_bird_bodies_and_heads_are_solid() {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .add_systems(Startup, setup);
        app.update();
        let w = app.world_mut();
        let mut slots = w.query::<(&Slot, Option<&super::super::Body>)>();
        assert!(slots.iter(w).count() >= CAP);
        for (slot, collider) in slots.iter(w) {
            assert_eq!(
                collider.is_some(),
                matches!(slot.1, Part::Body | Part::Head)
            );
        }
    }
}
