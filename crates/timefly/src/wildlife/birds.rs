//! A small pool of perched birds. Cache the eligible branches on the
//! owning tile, so a region or snapshot change also discards its perches.
mod crown;
mod parrot;
mod raptor;

use super::attention::{Response, Style};
use crate::geometry::{Builder, oval, taper};
use crate::plants::{
    PlantTiles, PlantView,
    material::{SWAY_AMPLITUDE, sway_offset},
    meshes::perch_ring,
    tiles::{PlantAssets, PlantTileSystems},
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
use timefly_core::{
    fauna::ranges::{PerchedBird, Spot, has_perched_birds},
    geo::{geo_to_latlon, render_to_geo},
    region::grid::RegionGrid,
    vegetation::{continent::at_plant, kinds::plant_variant, place::Plant},
};

const SONGBIRDS: usize = 16;
const RAPTORS: usize = 4;
const PARROTS: usize = 6;
const FIRST_PARROT: usize = SONGBIRDS + RAPTORS;
const SLOTS: usize = FIRST_PARROT + PARROTS;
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
    bird: Bird,
}

#[derive(Clone, Copy)]
enum Bird {
    Songbird {
        nest: bool,
    },
    /// Length of the supporting limb from the highest wood to the fork.
    Crown {
        rise: f32,
        width: f32,
        species: PerchedBird,
    },
}

impl Perch {
    pub(crate) fn new(
        p: &Plant,
        grid: &RegionGrid,
        assets: &PlantAssets,
        meshes: &Assets<Mesh>,
    ) -> Option<Self> {
        // Only sample geography for candidate trees, once when caching the tile.
        let song = Self::songbird(p);
        let raptor = raptor::eligible(p);
        let parrot = parrot::eligible(p);
        if song.is_none() && !raptor && !parrot {
            return None;
        }
        let (lat, lon) = geo_to_latlon(render_to_geo(
            grid.spec.frame().local_to_dir(p.local_m.x, p.local_m.z),
        ));
        let spot = Spot {
            age: grid.spec.snapshot,
            continent: at_plant(grid, p),
            lat,
            lon,
            biome: p.biome,
            elevation: p.local_m.y,
        };
        if parrot
            && let Some(species) = PerchedBird::PARROTS
                .into_iter()
                .find(|bird| bird.occurs(spot))
        {
            return crown::perch(p, assets, meshes, species);
        }
        if song.is_some() && PerchedBird::Songbird.occurs(spot) {
            return song;
        }
        if !raptor {
            return None;
        }
        let species = [PerchedBird::BaldEagle, PerchedBird::Raptor]
            .into_iter()
            .find(|bird| bird.occurs(spot))?;
        crown::perch(p, assets, meshes, species)
    }

    fn species(&self) -> PerchedBird {
        match self.bird {
            Bird::Songbird { .. } => PerchedBird::Songbird,
            Bird::Crown { species, .. } => species,
        }
    }

    fn songbird(p: &Plant) -> Option<Self> {
        if !(6.0..=26.).contains(&p.height_m) || !p.seed.is_multiple_of(7) {
            return None;
        }
        let (ring, weight) = perch_ring(p.kind, plant_variant(p.seed))?;
        let nest = (p.seed / 7).is_multiple_of(4);
        Some(Self::at(p, ring, weight, Bird::Songbird { nest }))
    }

    pub(crate) fn has_nest(&self) -> bool {
        matches!(self.bird, Bird::Songbird { nest: true })
    }

    #[cfg(test)]
    pub(crate) fn raptor_fork(&self) -> Option<DVec3> {
        matches!(self.species(), PerchedBird::Raptor | PerchedBird::BaldEagle).then_some(self.root)
    }

    #[cfg(test)]
    pub(crate) fn macaw_fork(&self) -> Option<DVec3> {
        (self.species() == PerchedBird::ScarletMacaw).then_some(self.root)
    }

    fn at(p: &Plant, ring: Vec3, weight: f32, bird: Bird) -> Self {
        let root = p.local_m + (Quat::from_rotation_y(p.yaw) * ring * p.height_m).as_dvec3();
        Self {
            root,
            yaw: p.yaw,
            seed: p.seed,
            sway: weight * weight * p.height_m,
            bird,
        }
    }
}

#[derive(Component)]
struct Perches(Vec<Perch>);

fn cache(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    tiles: Res<PlantTiles>,
    known: Query<(), With<Perches>>,
    assets: Res<PlantAssets>,
    meshes: Res<Assets<Mesh>>,
) {
    let Some(view) = view else { return };
    if !has_perched_birds(view.grid.spec.snapshot) {
        return;
    }
    for t in tiles
        .placed()
        .filter(|t| t.nearby_tree(&view, crown::RANGE) && !known.contains(t.entity))
    {
        commands.entity(t.entity).insert(Perches(
            t.plants
                .iter()
                .filter_map(|p| Perch::new(p, &view.grid, &assets, &meshes))
                .collect(),
        ));
    }
}

#[derive(Clone, Copy)]
enum Part {
    Branch,
    Body,
    Head,
    Nest,
    Wing(raptor::Wing),
    Fork,
    HeadFor(PerchedBird),
    BodyFor(PerchedBird),
}
#[derive(Component)]
pub(crate) struct Slot(usize, Part);

#[cfg(test)]
impl Slot {
    pub(crate) fn raptor_head(&self) -> Option<bool> {
        match self.1 {
            Part::HeadFor(PerchedBird::Raptor) => Some(false),
            Part::HeadFor(PerchedBird::BaldEagle) => Some(true),
            _ => None,
        }
    }

    pub(crate) fn is_macaw(&self) -> bool {
        matches!(self.1, Part::BodyFor(PerchedBird::ScarletMacaw))
    }
    pub(crate) fn is_raptor_body(&self) -> bool {
        self.0 >= SONGBIRDS && matches!(self.1, Part::Body)
    }

    pub(crate) fn is_nest(&self) -> bool {
        matches!(self.1, Part::Nest)
    }
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut spawn = |mesh: Mesh,
                     colour: Color,
                     shade: Color,
                     part,
                     slots: std::ops::Range<usize>,
                     fade: std::ops::Range<f32>| {
        let body = (!matches!(part, Part::Branch | Part::Nest | Part::Fork))
            .then(|| super::animal_body(&mesh));
        let mesh = meshes.add(mesh);
        let paint = materials.add(StandardMaterial {
            base_color: colour,
            emissive: shade_floor_emissive(shade),
            perceptual_roughness: 0.9,
            ..default()
        });
        for i in slots {
            let mut entity = commands.spawn((
                Slot(i, part),
                Mesh3d(mesh.clone()),
                MeshMaterial3d(paint.clone()),
                Visibility::Hidden,
                bevy::light::NotShadowCaster,
                RenderLayers::layer(TERRAIN_LAYER),
                VisibilityRange {
                    start_margin: 0.0..0.0,
                    end_margin: fade.clone(),
                    use_aabb: false,
                },
            ));
            if let Some(body) = &body {
                entity.insert(body.clone());
            }
        }
    };
    let mut add_crown = |mesh, part, slots| {
        spawn(
            mesh,
            Color::WHITE,
            Color::srgb(0.38, 0.30, 0.22),
            part,
            slots,
            65.0..crown::RANGE as f32,
        );
    };
    for (mesh, part) in crown::model() {
        add_crown(mesh, part, SONGBIRDS..SLOTS);
    }
    for (mesh, part) in raptor::model() {
        add_crown(mesh, part, SONGBIRDS..FIRST_PARROT);
    }
    for species in PerchedBird::PARROTS {
        for (mesh, part) in parrot::model(species) {
            add_crown(mesh, part, FIRST_PARROT..SLOTS);
        }
    }
    let mut add = |b: Builder, [r, g, blue]: [u8; 3], part| {
        let colour = Color::srgb_u8(r, g, blue);
        spawn(
            b.mesh(),
            colour,
            colour,
            part,
            0..SONGBIRDS,
            32.0..RANGE as f32,
        );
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
    let mut songs = Vec::new();
    let mut raptors = Vec::new();
    let mut parrots = Vec::new();
    if let Some(view) = view
        && has_perched_birds(view.grid.spec.snapshot)
    {
        for tile in tiles
            .placed()
            .filter(|t| t.nearby_tree(&view, crown::RANGE))
        {
            let Ok(perches) = cached.get(tile.entity) else {
                continue;
            };
            for p in &perches.0 {
                let d = p.root.distance_squared(view.camera_local_m);
                match p.species() {
                    PerchedBird::Songbird if d < (RANGE + 2.).powi(2) => songs.push((d, p)),
                    PerchedBird::Songbird => {}
                    _ if d >= (crown::RANGE + 1.).powi(2) => {}
                    PerchedBird::Raptor | PerchedBird::BaldEagle => raptors.push((d, p)),
                    _ => parrots.push((d, p)),
                }
            }
        }
    }
    for (near, cap) in [
        (&mut songs, SONGBIRDS),
        (&mut raptors, RAPTORS),
        (&mut parrots, PARROTS),
    ] {
        near.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.seed.cmp(&b.1.seed)));
        near.truncate(cap);
    }
    watching.retain(|seed, _| {
        songs
            .iter()
            .chain(&raptors)
            .chain(&parrots)
            .any(|(_, p)| p.seed == *seed)
    });
    let clock = time.elapsed_secs_wrapped();
    // Advance each response once, even though a head has several paint layers.
    let mut poses = [None; SLOTS];
    for (start, near) in [(0, songs), (SONGBIRDS, raptors), (FIRST_PARROT, parrots)] {
        for (i, (_, p)) in near.into_iter().enumerate() {
            let response = watching.entry(p.seed).or_default();
            poses[start + i] = Some(p.pose(&origin, camera, clock, time.delta_secs(), response));
        }
    }
    for (Slot(i, part), mut transform, mut visibility, collider) in &mut slots {
        let Some(pose) = poses[*i].filter(|p| match *part {
            Part::Nest => p.nest,
            Part::HeadFor(bird) | Part::BodyFor(bird) => bird == p.species,
            _ => true,
        }) else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        if let Some(mut collider) = collider {
            collider.assign(pose.root);
        }
        let t = match part {
            Part::Head | Part::HeadFor(_) => pose.head,
            Part::Body | Part::BodyFor(_) | Part::Fork => pose.body,
            Part::Wing(wing) => wing.pose(pose.body, pose.spread),
            _ => pose.branch,
        };
        transform.set_if_neq(t);
        visibility.set_if_neq(Visibility::Inherited);
    }
}

#[derive(Clone, Copy)]
struct Pose {
    root: DVec3,
    branch: Transform,
    body: Transform,
    head: Transform,
    spread: f32,
    species: PerchedBird,
    nest: bool,
}

impl Perch {
    fn pose(
        &self,
        origin: &RenderOrigin,
        camera: Vec3,
        clock: f32,
        dt: f32,
        response: &mut Response,
    ) -> Pose {
        let bend = sway_offset(clock, self.seed & 0xffffff, 1., SWAY_AMPLITUDE * self.sway);
        let yaw = Quat::from_rotation_y(self.yaw);
        let base = origin.to_render(self.root) + yaw * Vec3::new(bend.x, 0., bend.y);
        let mut branch = Transform::from_translation(base).with_rotation(yaw);
        let mut body = branch;
        let (pivot, style, rate) = if let Bird::Crown {
            rise,
            width,
            species,
        } = self.bird
        {
            branch.scale = Vec3::new(width, rise, width);
            body.translation += Vec3::Y * crown::GRIP;
            if PerchedBird::PARROTS.contains(&species) {
                (parrot::HEAD, Style::Parrot, 1.45)
            } else {
                (raptor::HEAD, Style::Raptor, 0.85)
            }
        } else {
            branch.translation += yaw * Vec3::new(1.85, 0.23, 0.);
            body = branch;
            body.rotation *= Quat::from_rotation_y(if self.seed & 256 == 0 { 1.2 } else { -1.2 });
            (HEAD, Style::Bird, 1.85)
        };
        let phase = clock * rate + ((self.seed & 0xffffff) % 627) as f32 * 0.01;
        let idle = Quat::from_rotation_y(0.72 * phase.sin().powi(3))
            * Quat::from_rotation_z(0.16 * (phase * 2.).sin());
        response.step(
            style,
            body.rotation.inverse() * (camera - body.translation) - pivot,
            dt,
        );
        let turn = response.turn(style)
            * idle.slerp(Quat::IDENTITY, response.weight)
            * Quat::from_rotation_x(0.24 * response.weight * (phase * 1.4).sin());
        let mut head = body;
        head.translation += body.rotation * (pivot - turn * pivot);
        head.rotation *= turn;
        Pose {
            root: self.root,
            branch,
            body,
            head,
            spread: response.wing_spread(),
            species: self.species(),
            nest: self.has_nest(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perched_birds_include_animated_wings_but_skip_branches_and_nests() {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .add_systems(Startup, setup);
        app.update();
        let w = app.world_mut();
        let mut slots = w.query::<(&Slot, Option<&super::super::Body>)>();
        assert!(slots.iter(w).count() >= SLOTS);
        for (slot, collider) in slots.iter(w) {
            assert_eq!(
                collider.is_some(),
                matches!(
                    slot.1,
                    Part::Body | Part::Head | Part::BodyFor(_) | Part::HeadFor(_) | Part::Wing(_)
                )
            );
        }
    }
}
