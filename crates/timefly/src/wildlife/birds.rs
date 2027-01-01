//! A small pool of birds and tree mammals. Cache the eligible branches on the
//! owning tile, so a region or snapshot change also discards its perches.
mod crown;
mod mammals;
mod owl;
mod parrot;
pub(super) mod raptor;

use super::attention::{Response, Style};
use crate::plants::PlantTiles;
use crate::plants::material::{SWAY_AMPLITUDE, sway_offset};
use crate::plants::meshes::perch_ring;
use crate::plants::tiles::PlantAssets;
use crate::render_origin::{RenderOrigin, RenderOriginSystems};
use crate::scene::{PlantTileSystems, PlantView};
use crate::scene::{TERRAIN_LAYER, shade_floor_emissive};
use crate::spotting::Spottable;
use bevy::{
    camera::visibility::{RenderLayers, VisibilityRange},
    math::DVec3,
    prelude::*,
    transform::TransformSystems,
};
use timefly_core::{
    discoveries::Find,
    fauna::ranges::{PerchedAnimal, Spot, has_perched_animals},
    geo::{geo_to_latlon, render_to_geo},
    region::grid::RegionGrid,
    vegetation::{
        kinds::plant_variant,
        place::{Plant, continent_at_plant as at_plant},
    },
};
use timefly_landmarks::geometry::{Builder, oval, taper};

const SONGBIRDS: usize = 16;
const RAPTORS: usize = 4;
const PARROTS: usize = 6;
// Owls and tree mammals share a pool since their habitat boxes rarely overlap.
const OTHER: usize = 6;
const FIRST_PARROT: usize = SONGBIRDS + RAPTORS;
const FIRST_OTHER: usize = FIRST_PARROT + PARROTS;
const SLOTS: usize = FIRST_OTHER + OTHER;
const RANGE: f64 = 42.;
const HEAD: Vec3 = Vec3::new(0.063, 0.213, 0.);
const NEST: Vec3 = Vec3::new(-0.37, 0.049, 0.);

pub(crate) fn install(app: &mut App) {
    // Birds call when they notice the fly; registered here too for apps that add only birds.
    app.add_message::<crate::audio::SoundAt>();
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
    seat: Seat,
}

#[derive(Clone, Copy)]
enum Seat {
    Songbird {
        nest: bool,
    },
    /// Length of the supporting limb from the highest wood to the fork.
    Crown {
        rise: f32,
        width: f32,
        species: PerchedAnimal,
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
        let owl = owl::eligible(p);
        let mammal = mammals::eligible(p);
        if song.is_none() && !raptor && !parrot && !owl && !mammal {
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
            && let Some(species) = PerchedAnimal::PARROTS
                .into_iter()
                .find(|bird| bird.occurs(spot))
        {
            return crown::perch(p, assets, meshes, species);
        }
        if song.is_some() && PerchedAnimal::Songbird.occurs(spot) {
            return song;
        }
        if owl && PerchedAnimal::AfricanScopsOwl.occurs(spot) {
            return crown::perch(p, assets, meshes, PerchedAnimal::AfricanScopsOwl);
        }
        if mammal && let Some(species) = mammals::choose(p, spot) {
            return crown::perch(p, assets, meshes, species);
        }
        if !raptor {
            return None;
        }
        let species = [PerchedAnimal::BaldEagle, PerchedAnimal::Raptor]
            .into_iter()
            .find(|bird| bird.occurs(spot))?;
        crown::perch(p, assets, meshes, species)
    }

    fn species(&self) -> PerchedAnimal {
        match self.seat {
            Seat::Songbird { .. } => PerchedAnimal::Songbird,
            Seat::Crown { species, .. } => species,
        }
    }

    fn songbird(p: &Plant) -> Option<Self> {
        if !(6.0..=26.).contains(&p.height_m) || !p.seed.is_multiple_of(7) {
            return None;
        }
        let (ring, weight) = perch_ring(p.kind, plant_variant(p.seed))?;
        let nest = (p.seed / 7).is_multiple_of(4);
        Some(Self::at(p, ring, weight, Seat::Songbird { nest }))
    }

    pub(crate) fn has_nest(&self) -> bool {
        matches!(self.seat, Seat::Songbird { nest: true })
    }

    /// The eagle or hawk that perches here, where its feet are (region-local, m), and how far (m)
    /// the wind moves it.
    pub(super) fn raptor(&self) -> Option<(PerchedAnimal, DVec3, f32)> {
        let bird = self.species();
        matches!(bird, PerchedAnimal::Raptor | PerchedAnimal::BaldEagle)
            .then_some((bird, self.root, self.sway))
    }

    #[cfg(test)]
    pub(crate) fn raptor_fork(&self) -> Option<DVec3> {
        self.raptor().map(|(_, root, _)| root)
    }

    #[cfg(test)]
    pub(crate) fn fork_for(&self, species: PerchedAnimal) -> Option<DVec3> {
        (self.species() == species).then_some(self.root)
    }

    fn at(p: &Plant, ring: Vec3, weight: f32, seat: Seat) -> Self {
        let root = p.local_m + (Quat::from_rotation_y(p.yaw) * ring * p.height_m).as_dvec3();
        Self {
            root,
            yaw: p.yaw,
            seed: p.seed,
            sway: weight * weight * p.height_m,
            seat,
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
    assets: Option<Res<PlantAssets>>,
    meshes: Res<Assets<Mesh>>,
) {
    let (Some(view), Some(assets)) = (view, assets) else {
        return;
    };
    if !has_perched_animals(view.grid.spec.snapshot) {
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
    HeadFor(PerchedAnimal),
    BodyFor(PerchedAnimal),
}
#[derive(Component)]
pub(crate) struct Slot(usize, Part);

#[cfg(test)]
impl Slot {
    pub(crate) fn raptor_head(&self) -> Option<bool> {
        match self.1 {
            Part::HeadFor(PerchedAnimal::Raptor) => Some(false),
            Part::HeadFor(PerchedAnimal::BaldEagle) => Some(true),
            _ => None,
        }
    }

    pub(crate) fn is_body_for(&self, species: PerchedAnimal) -> bool {
        matches!(self.1, Part::BodyFor(bird) if bird == species)
    }
    pub(crate) fn is_raptor_body(&self) -> bool {
        self.0 >= SONGBIRDS && matches!(self.1, Part::Body)
    }

    pub(crate) fn is_nest(&self) -> bool {
        matches!(self.1, Part::Nest)
    }
}

/// The animal that `part` in slot `slot` is drawn for alone, so that seeing it is seeing one.
fn shows(slot: usize, part: Part) -> Option<PerchedAnimal> {
    match part {
        Part::Body if slot < SONGBIRDS => Some(PerchedAnimal::Songbird),
        // The two raptors share a body.
        Part::HeadFor(animal) | Part::BodyFor(animal) => Some(animal),
        _ => None,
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
            .then(|| crate::scene::obstacles::mobile::animal_body(&mesh));
        let mesh = meshes.add(mesh);
        let paint = materials.add(StandardMaterial {
            base_color: colour,
            emissive: shade_floor_emissive(shade),
            alpha_mode: crate::scene::FADES,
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
            if let Some(animal) = shows(i, part) {
                let size_m = if animal == PerchedAnimal::Songbird {
                    0.35
                } else {
                    0.6
                };
                entity.insert(Spottable::new(Find::perched(animal), size_m));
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
    for species in PerchedAnimal::PARROTS {
        for (mesh, part) in parrot::model(species) {
            add_crown(mesh, part, FIRST_PARROT..FIRST_OTHER);
        }
    }
    for (mesh, part) in owl::model() {
        add_crown(mesh, part, FIRST_OTHER..SLOTS);
    }
    for species in mammals::SPECIES {
        for (mesh, part) in mammals::model(species) {
            add_crown(mesh, part, FIRST_OTHER..SLOTS);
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

/// Pick perches independently of tile arrival order. Each group has its own
/// slot budget so distant raptors cannot be crowded out by nearby songbirds.
fn select_perches<'a>(
    camera_m: DVec3,
    perches: impl IntoIterator<Item = &'a Perch>,
) -> [Option<&'a Perch>; SLOTS] {
    let mut songs = Vec::new();
    let mut raptors = Vec::new();
    let mut parrots = Vec::new();
    let mut other = Vec::new();
    for p in perches {
        let d = p.root.distance_squared(camera_m);
        match p.species() {
            PerchedAnimal::Songbird if d < (RANGE + 2.).powi(2) => songs.push((d, p)),
            PerchedAnimal::Songbird => {}
            _ if d >= (crown::RANGE + 1.).powi(2) => {}
            PerchedAnimal::Raptor | PerchedAnimal::BaldEagle => raptors.push((d, p)),
            bird if PerchedAnimal::PARROTS.contains(&bird) => parrots.push((d, p)),
            _ => other.push((d, p)),
        }
    }
    for (near, cap) in [
        (&mut songs, SONGBIRDS),
        (&mut raptors, RAPTORS),
        (&mut parrots, PARROTS),
        (&mut other, OTHER),
    ] {
        near.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.seed.cmp(&b.1.seed)));
        near.truncate(cap);
    }
    let mut selected = [None; SLOTS];
    for (start, near) in [
        (0, songs),
        (SONGBIRDS, raptors),
        (FIRST_PARROT, parrots),
        (FIRST_OTHER, other),
    ] {
        for (slot, (_, p)) in selected[start..].iter_mut().zip(near) {
            *slot = Some(p);
        }
    }
    selected
}

type Responses = std::collections::HashMap<u32, Response>;

/// Advance each response once even when a bird has several paint layers.
fn perch_frame(
    selected: [Option<&Perch>; SLOTS],
    mut watching: Responses,
    origin: &RenderOrigin,
    camera: Vec3,
    clock: f32,
    dt: f32,
) -> ([Option<Pose>; SLOTS], Responses) {
    watching.retain(|seed, _| selected.iter().flatten().any(|p| p.seed == *seed));
    let poses = selected.map(|p| {
        p.map(|p| {
            p.pose(
                origin,
                camera,
                clock,
                dt,
                watching.entry(p.seed).or_default(),
            )
        })
    });
    (poses, watching)
}

#[allow(clippy::too_many_arguments)]
fn draw(
    view: Option<Res<PlantView>>,
    tiles: Res<PlantTiles>,
    origin: Res<RenderOrigin>,
    time: Res<Time>,
    cached: Query<&Perches>,
    mut watching: Local<Responses>,
    mut calls: MessageWriter<crate::audio::SoundAt>,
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
    let selected = if let Some(view) = view
        && has_perched_animals(view.grid.spec.snapshot)
    {
        let perches = tiles
            .placed()
            .filter(|t| t.nearby_tree(&view, crown::RANGE))
            .filter_map(|tile| cached.get(tile.entity).ok())
            .flat_map(|perches| &perches.0);
        select_perches(view.camera_local_m, perches)
    } else {
        [None; SLOTS]
    };
    let (poses, next) = perch_frame(
        selected,
        std::mem::take(&mut *watching),
        &origin,
        camera,
        time.elapsed_secs_wrapped(),
        time.delta_secs(),
    );
    *watching = next;
    for pose in poses.iter().flatten().filter(|pose| pose.called) {
        if let Some(voice) = super::voices::of_perched(pose.species) {
            calls.write(crate::audio::SoundAt {
                voice,
                at_m: pose.root,
            });
        }
    }
    for (Slot(i, part), mut transform, mut visibility, collider) in &mut slots {
        let Some((pose, t)) = poses[*i].and_then(|p| p.part(*part).map(|t| (p, t))) else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        if let Some(mut collider) = collider {
            collider.assign(pose.root);
        }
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
    species: PerchedAnimal,
    nest: bool,
    /// The animal has just noticed the fly (its call plays now).
    called: bool,
}

impl Pose {
    fn part(self, part: Part) -> Option<Transform> {
        Some(match part {
            Part::Nest if !self.nest => return None,
            Part::HeadFor(bird) | Part::BodyFor(bird) if bird != self.species => return None,
            Part::Head | Part::HeadFor(_) => self.head,
            Part::Body | Part::BodyFor(_) | Part::Fork => self.body,
            Part::Wing(wing) => wing.pose(self.body, self.spread),
            _ => self.branch,
        })
    }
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
        let (pivot, style, rate) = if let Seat::Crown {
            rise,
            width,
            species,
        } = self.seat
        {
            branch.scale = Vec3::new(width, rise, width);
            body.translation += Vec3::Y * crown::GRIP;
            if species == PerchedAnimal::AfricanScopsOwl {
                (owl::HEAD, Style::Owl, 0.92)
            } else if mammals::SPECIES.contains(&species) {
                mammals::pose(species)
            } else if PerchedAnimal::PARROTS.contains(&species) {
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
        let called = response.step(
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
            called,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn architecture_perch_selection_is_stable_and_caps_groups_separately() {
        let song = |seed| Perch {
            seed,
            root: DVec3::X,
            yaw: 0.,
            sway: 0.,
            seat: Seat::Songbird { nest: false },
        };
        let mut birds: Vec<_> = (1..=SONGBIRDS as u32 + 2).map(song).collect();
        birds.push(Perch {
            root: DVec3::X * (RANGE + 2.),
            ..song(0)
        });
        birds.push(Perch {
            seat: Seat::Crown {
                rise: 1.,
                width: 1.,
                species: PerchedAnimal::Raptor,
            },
            ..song(100)
        });
        let picked = select_perches(DVec3::ZERO, &birds);
        assert_eq!(picked[0].unwrap().seed, 1);
        assert_eq!(picked[SONGBIRDS - 1].unwrap().seed, SONGBIRDS as u32);
        assert_eq!(picked[SONGBIRDS].unwrap().seed, 100);
        let seeds = |xs: [Option<&Perch>; SLOTS]| xs.map(|p| p.map(|p| p.seed));
        assert_eq!(
            seeds(picked),
            seeds(select_perches(DVec3::ZERO, birds.iter().rev()))
        );
        let (poses, watching) = perch_frame(
            picked,
            Responses::default(),
            &RenderOrigin::default(),
            Vec3::ZERO,
            1.,
            0.1,
        );
        assert_eq!(watching.len(), SONGBIRDS + 1);
        assert!(poses[0].unwrap().part(Part::Nest).is_none());
        assert!(
            poses[SONGBIRDS]
                .unwrap()
                .part(Part::HeadFor(PerchedAnimal::BaldEagle))
                .is_none()
        );
        let (_, watching) = perch_frame(
            [None; SLOTS],
            watching,
            &RenderOrigin::default(),
            Vec3::ZERO,
            1.,
            0.1,
        );
        assert!(watching.is_empty());
    }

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
