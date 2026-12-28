//! Dated activity follows the region grid, including swaps between stops.
mod geyser;
mod lava;

use crate::application::flight::FlyEye;
use crate::fly_camera::FlySystems;
use crate::night::Night;
use crate::scatter::ScatterAnchor;
use crate::scene::TERRAIN_LAYER;
use crate::spotting::Spottable;
use crate::terrain::{TerrainScene, TerrainSceneSystems};
use bevy::{
    asset::RenderAssetUsages, camera::visibility::RenderLayers, light::NotShadowCaster,
    math::DVec3, mesh::PrimitiveTopology, prelude::*,
};
use std::sync::{Arc, Weak};
use timefly_core::{
    discoveries::{Find, kinds::Phenomenon},
    region::{
        grid::{RegionGrid, RegionSpec},
        volcano::{ActiveVent, ActivityKind, activity},
        wind::wind_axis,
    },
    terrain::{curvature_drop_m, drawn_ground_m},
};

pub struct VolcanoPlugin;
impl Plugin for VolcanoPlugin {
    #[tracing::instrument(name = "VolcanoPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            sync.after(TerrainSceneSystems).after(FlySystems::Apply),
        );
    }
}

#[derive(Default)]
struct Effects {
    grid: Weak<RegionGrid>,
    vents: Vec<Effect>,
    geysers: Vec<geyser::Geyser>,
}

struct Effect {
    fountain: Option<lava::Fountain>,
    entity: Entity,
    material: Handle<StandardMaterial>,
    light: Option<Entity>,
    night_only: bool,
    point: DVec3,
    /// Radians per second of the lava crust's slow churn (V4); zero otherwise.
    churn: f32,
    /// Seconds between a restless volcano's belches (and their offset), if it belches.
    belch: Option<(f32, f32)>,
}

/// One reusable mesh per approaching spring or vent. Time starts on arrival and
/// resets on departure. During a quiet interval we can release the mesh alone.
struct Spray {
    point: DVec3,
    range_m: f64,
    period_s: f32,
    elapsed_s: f32,
    /// Whether the fly was in range on the last update, and whether it had just come in.
    near: bool,
    arrived: bool,
    /// What it counts as while it is drawn, if it is something to see by itself.
    shows: Option<Spottable>,
    /// The mesh while the cycle has something to draw: nothing during a quiet interval, nor in
    /// a burst's first moments.
    drawing: Option<(Entity, Handle<Mesh>)>,
}

impl Spray {
    fn new(point: DVec3, range_m: f64, period_s: f32) -> Self {
        Self {
            point,
            range_m,
            period_s,
            elapsed_s: 0.,
            near: false,
            arrived: false,
            shows: None,
            drawing: None,
        }
    }

    /// Whether the cycle passed `mark_s` (seconds into it) on the last update, while the fly
    /// was in range: `before_s` is the cycle time before that update. A cycle starts as the fly
    /// arrives, so a mark at its very start passes then.
    fn passed(&self, before_s: f32, mark_s: f32) -> bool {
        let (after, mark) = (self.elapsed_s, mark_s.rem_euclid(self.period_s));
        self.near
            && if self.arrived {
                mark <= after
            } else if after >= before_s {
                before_s < mark && mark <= after
            } else {
                mark > before_s || mark <= after
            }
    }

    fn remove(&mut self, commands: &mut Commands) {
        if let Some((entity, _)) = self.drawing.take() {
            commands.entity(entity).despawn();
        }
    }

    fn update(
        &mut self,
        fly: Option<DVec3>,
        dt: f32,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
        build: impl FnOnce(f32, f32) -> Option<Mesh>,
    ) {
        let Some(offset) = fly
            .map(|p| p - self.point)
            .filter(|d| d.length_squared() < self.range_m * self.range_m)
        else {
            self.elapsed_s = 0.;
            (self.near, self.arrived) = (false, false);
            self.remove(commands);
            return;
        };
        self.arrived = !std::mem::replace(&mut self.near, true);
        let fade = (4. * (1. - offset.length() / self.range_m)).min(1.) as f32;
        self.elapsed_s = (self.elapsed_s + dt) % self.period_s;
        let Some(mesh) = build(self.elapsed_s, fade) else {
            self.remove(commands);
            return;
        };
        let anchor = ScatterAnchor {
            local_m: self.point - DVec3::Y * curvature_drop_m(offset.xz().length()),
        };
        if let Some((entity, handle)) = &self.drawing {
            commands.entity(*entity).insert(anchor);
            if let Some(mut current) = meshes.get_mut(handle) {
                *current = mesh;
            }
        } else {
            let handle = meshes.add(mesh);
            let entity = commands
                .spawn((
                    Mesh3d(handle.clone()),
                    MeshMaterial3d(materials.add(StandardMaterial {
                        unlit: true,
                        alpha_mode: AlphaMode::Blend,
                        cull_mode: None,
                        ..default()
                    })),
                    // The first frame's bounds can be much smaller than the burst.
                    bevy::camera::visibility::NoFrustumCulling,
                    NotShadowCaster,
                    RenderLayers::layer(TERRAIN_LAYER),
                    anchor,
                ))
                .id();
            if let Some(shows) = self.shows {
                commands.entity(entity).insert(shows);
            }
            self.drawing = Some((entity, handle));
        }
    }
}

/// How a vent sounds: a plume's deep rumble (louder with ash), a lava lake's gloop, a
/// fumarole's hiss, a sulfur vent's fainter one.
fn vent_voice(kind: ActivityKind, ash: bool) -> crate::audio::Voice {
    use crate::audio::{Cue, Voice};
    match kind {
        ActivityKind::Plume => Voice::of(Cue::VolcanoRumble).at(if ash { 0. } else { -5. }),
        ActivityKind::LavaLake => Voice::of(Cue::LavaLake),
        ActivityKind::Fumarole => Voice::of(Cue::Fumarole),
        ActivityKind::Sulfur => Voice::pitched(Cue::Fumarole, 1.2).at(-6.),
    }
}

/// A restless volcano's belches: every 25 to 55 s (seconds, offset), steady for one vent.
fn belch_rhythm(id: &str) -> (f32, f32) {
    let seed = id
        .bytes()
        .fold(7_u32, |n, c| n.wrapping_mul(31).wrapping_add(u32::from(c)));
    let period = 25. + (seed % 31) as f32;
    (period, (seed / 31 % 97) as f32 / 97. * period)
}

/// At most eight plumes per region (D5), nearest the region centre first.
/// Lakes and sulfur glow are not plumes and always draw.
const MAX_PLUMES: usize = 8;

fn drawn(vents: &[ActiveVent]) -> Vec<usize> {
    let lake = |v: &ActiveVent| matches!(v.kind, ActivityKind::LavaLake | ActivityKind::Sulfur);
    let mut plumes: Vec<usize> = (0..vents.len()).filter(|&i| !lake(&vents[i])).collect();
    plumes.sort_by(|&a, &b| {
        let d = |i: usize| vents[i].x.hypot(vents[i].z);
        d(a).total_cmp(&d(b)).then(a.cmp(&b))
    });
    plumes.truncate(MAX_PLUMES);
    let mut out: Vec<usize> = (0..vents.len())
        .filter(|&i| lake(&vents[i]) || plumes.contains(&i))
        .collect();
    out.sort_unstable();
    out
}

/// Height and width of a column: fumaroles are low steam, not eruption plumes.
fn plume_size(kind: ActivityKind) -> (f32, f32) {
    if kind == ActivityKind::Fumarole {
        (260., 0.45)
    } else {
        (720., 1.)
    }
}

// A single mesh of softly fading radial fans. Distribute the fans around the
// plume axis in world space so their silhouette survives every approach.
fn plume(wind: Vec2, height: f32, width: f32) -> Mesh {
    let mut positions = Vec::new();
    let mut colors = Vec::new();
    let scale = height / 720.;
    for i in 0..24 {
        let t = i as f32 / 24.;
        let phase = 2.4 * i as f32;
        let drift = (wind * (460. * t * t) + wind.perp() * (phase.sin() * 32. * t)) * scale;
        let center = Vec3::new(drift.x, height * t, drift.y);
        let radius = width * (30. + t * (155. + 34. * phase.cos()));
        for turn in [0., 1.57] {
            let axis = Vec3::new((phase + turn).cos(), 0., (phase + turn).sin());
            let edge = |k: usize| {
                let (s, c) = (std::f32::consts::TAU * k as f32 / 12.).sin_cos();
                center + radius * (axis * c + Vec3::Y * s)
            };
            for k in 0..12 {
                positions.extend([
                    center.to_array(),
                    edge(k).to_array(),
                    edge(k + 1).to_array(),
                ]);
                colors.extend([
                    [1., 1., 1., 0.33 * (1. - t)],
                    [1., 1., 1., 0.],
                    [1., 1., 1., 0.],
                ]);
            }
        }
    }
    let normals = vec![[0_f32, 1., 0.]; positions.len()];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
}

// One unlit, vertex-coloured surface. A stationary pattern of bright seams
// separates dark crust plates. The outer ring fades into the crater floor.
fn lava_surface(radius: f32) -> Mesh {
    const SECTORS: u32 = 128;
    const RINGS: u32 = 48;
    let mut positions = vec![[0., 0., 0.]];
    let mut colors = vec![[0.09, 0.009, 0.002, 1.]];
    let mut indices = Vec::new();
    for ring in 1..=RINGS {
        let t = ring as f32 / RINGS as f32;
        for j in 0..SECTORS {
            let a = std::f32::consts::TAU * j as f32 / SECTORS as f32;
            let edge =
                0.87 + 0.065 * (3. * a).sin() + 0.04 * (7. * a).cos() + 0.022 * (13. * a).sin();
            let (sn, cs) = a.sin_cos();
            let (x, z) = (cs * t * edge, sn * t * edge);
            positions.push([radius * x, 0., radius * z]);
            let u = x * 15. + (z * 7.).sin() + 0.5 * (x * 27. + z * 16.).sin();
            let v = z * 18. + (x * 9.).cos() + 0.4 * (x * 22. - z * 13.).sin();
            let seam = (u.sin() + v.cos() + 0.55 * (u + v).sin()).abs();
            let heat = (1. - seam * 1.75).max(0.).powi(2);
            colors.push([
                0.12 + 5. * heat,
                0.007 + 0.64 * heat * heat,
                0.002 + 0.014 * heat,
                ((1. - t) * 14.).min(1.),
            ]);
            let k = 1 + (ring - 1) * SECTORS;
            let b = k + j;
            let c = k + (j + 1) % SECTORS;
            if ring == 1 {
                indices.extend([0, c, b]);
            } else {
                indices.extend([b - SECTORS, c, b, b - SECTORS, c - SECTORS, c]);
            }
        }
    }
    let normals = vec![[0., 1., 0.]; positions.len()];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(bevy::mesh::Indices::U32(indices))
}

fn sync(
    mut commands: Commands,
    scene: Option<Res<TerrainScene>>,
    fly: FlyEye,
    mut effects: Local<Effects>,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
    (night, mut transforms, time): (Res<Night>, Query<&mut Transform>, Res<Time>),
) {
    let Some(scene) = scene else {
        clear(&mut effects, &mut commands);
        return;
    };
    if !effects.grid.ptr_eq(&Arc::downgrade(&scene.grid)) {
        respawn(
            &mut effects,
            &scene,
            &mut commands,
            &mut meshes,
            &mut materials,
        );
    }
    let frame = VentFrame {
        eye: fly.spot().map(|f| f.pos_m),
        camera: transforms
            .get(scene.camera)
            .map_or(Quat::IDENTITY, |t| t.rotation),
        dusk: night.0 > 0.5,
        now: time.elapsed_secs(),
        dt: time.delta_secs(),
        elapsed_s: time.elapsed_secs_f64(),
    };
    for geyser in &mut effects.geysers {
        geyser.update(
            frame.eye,
            frame.camera,
            frame.dt,
            &mut commands,
            &mut meshes,
            &mut materials,
        );
    }
    for v in &mut effects.vents {
        v.belch(&frame, &mut commands);
        v.erupt(&frame, &mut commands, &mut meshes, &mut materials);
        v.churn(&frame, &mut transforms);
        v.show(&frame, &mut commands, &mut materials);
    }
}

/// Replaces the effects with those of `scene`'s region.
fn respawn(
    effects: &mut Effects,
    scene: &TerrainScene,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    clear(effects, commands);
    effects.grid = Arc::downgrade(&scene.grid);
    let wind = wind_axis(&scene.grid.spec.frame()).0.as_vec2();
    effects.geysers = geyser::in_region(scene, wind, commands);
    effects.vents = spawn_vents(scene, wind, commands, meshes, materials);
}

/// What every vent's update reads this frame: the fly, the camera's turn, dusk and the clock.
struct VentFrame {
    eye: Option<DVec3>,
    camera: Quat,
    dusk: bool,
    now: f32,
    dt: f32,
    elapsed_s: f64,
}

impl Effect {
    /// A restless volcano's belch, when one falls in this frame.
    fn belch(&self, frame: &VentFrame, commands: &mut Commands) {
        if let Some((period, offset)) = self.belch
            && belches(frame.now, frame.dt, period, offset)
        {
            crate::audio::play_at(
                commands,
                crate::audio::SoundAt {
                    voice: crate::audio::Voice::of(crate::audio::Cue::VolcanoBlast),
                    at_m: self.point + DVec3::Y * 150.,
                },
            );
        }
    }

    /// The lava fountain's next burst, near the fly.
    fn erupt(
        &mut self,
        frame: &VentFrame,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
    ) {
        let Some(fountain) = &mut self.fountain else {
            return;
        };
        let before = fountain.spray.elapsed_s;
        let burst = &fountain.burst;
        fountain.spray.update(
            frame.eye,
            frame.dt,
            commands,
            meshes,
            materials,
            |t, fade| burst.mesh(t, frame.camera, fade),
        );
        // Each fountain burst goes off with a boom; a lake's low splashes don't.
        if !fountain.burst.splashes() && fountain.spray.passed(before, 0.) {
            crate::audio::play_at(
                commands,
                crate::audio::SoundAt {
                    voice: crate::audio::Voice::pitched(crate::audio::Cue::VolcanoBlast, 1.2)
                        .at(-4.),
                    at_m: self.point,
                },
            );
        }
    }

    /// Turns a lava lake's crust.
    fn churn(&self, frame: &VentFrame, transforms: &mut Query<&mut Transform>) {
        if self.churn != 0.
            && let Ok(mut transform) = transforms.get_mut(self.entity)
        {
            let turn = (f64::from(self.churn) * frame.elapsed_s) % std::f64::consts::TAU;
            transform.rotation = Quat::from_rotation_y(turn as f32);
        }
    }

    /// Places the vent and its light below the horizon's drop and fades them with distance.
    fn show(
        &self,
        frame: &VentFrame,
        commands: &mut Commands,
        materials: &mut Assets<StandardMaterial>,
    ) {
        let eye = frame.eye.unwrap_or(DVec3::ZERO);
        let distance = eye.xz().distance(self.point.xz());
        let shown = Shown::at(distance, self.night_only, frame.dusk);
        let local_m = self.point - DVec3::Y * curvature_drop_m(distance);
        commands
            .entity(self.entity)
            .insert((ScatterAnchor { local_m }, visibility(shown.vent)));
        if let Some(mut m) = materials.get_mut(&self.material)
            && m.base_color.alpha() != shown.alpha
        {
            m.base_color.set_alpha(shown.alpha);
        }
        if let Some(light) = self.light {
            commands.entity(light).insert((
                ScatterAnchor {
                    local_m: local_m + DVec3::Y * 10.,
                },
                visibility(shown.light),
            ));
        }
    }
}

fn visibility(shown: bool) -> Visibility {
    if shown {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}

/// Despawns the region's vents, their lights and sprays, and its geysers.
fn clear(effects: &mut Effects, commands: &mut Commands) {
    for mut effect in effects.vents.drain(..) {
        if let Some(fountain) = &mut effect.fountain {
            fountain.spray.remove(commands);
        }
        commands.entity(effect.entity).despawn();
        if let Some(light) = effect.light {
            commands.entity(light).despawn();
        }
    }
    for mut geyser in effects.geysers.drain(..) {
        geyser.spray.remove(commands);
        commands.entity(geyser.pool).despawn();
    }
    effects.grid = Weak::new();
}

/// How a vent is drawn: a sulfur flame's blue disc, a lava lake's surface or a plume, its
/// colour, glow and light, and whether its crust churns.
#[derive(Clone, Copy, Debug, PartialEq)]
struct VentLook {
    sulfur: bool,
    /// A lava lake's radius (m), if the vent is one.
    pool: Option<f32>,
    base_color: Color,
    emissive: LinearRgba,
    /// The glow over a lake or a sulfur flame: its colour and range (m).
    light: Option<(Color, f32)>,
    /// Radians per second of the lava crust's slow churn (V4); zero otherwise.
    churn: f32,
}

impl VentLook {
    fn of(v: &ActiveVent) -> VentLook {
        let sulfur = v.kind == ActivityKind::Sulfur;
        let pool = v.lake_radius_m;
        let lake = pool.is_some() || sulfur;
        VentLook {
            sulfur,
            pool,
            base_color: if sulfur {
                Color::srgb(0.07, 0.18, 1.)
            } else if lake {
                Color::WHITE
            } else if v.ash {
                Color::srgb(0.52, 0.5, 0.48)
            } else {
                Color::srgb(0.93, 0.93, 0.92)
            },
            emissive: if sulfur {
                LinearRgba::rgb(0.18, 0.6, 14.)
            } else {
                LinearRgba::BLACK
            },
            light: lake.then(|| {
                let colour = if sulfur {
                    Color::srgb(0.08, 0.2, 1.)
                } else {
                    Color::srgb(1., 0.19, 0.025)
                };
                (colour, pool.unwrap_or(v.radius) * 4.)
            }),
            // About one turn in 25 minutes: the crust drifts without spinning.
            churn: if lake && !sulfur { 0.004 } else { 0. },
        }
    }
}

impl VentLook {
    /// What seeing the vent counts as: a lake or a flame down in its crater, a plume over it.
    fn spottable(&self, v: &ActiveVent) -> Spottable {
        let find = Find::phenomenon(Phenomenon::Vent(v.kind));
        match self.pool {
            Some(radius) => Spottable::flat(find, 2. * radius),
            None if self.sulfur => Spottable::flat(find, 20.),
            None => Spottable::new(find, plume_size(v.kind).0),
        }
    }
}

/// The steam over a landmark's works (Svartsengi's coolers and separators), drawn and heard as a
/// fumarole's. It counts as no sighting: a power plant is no fumarole.
fn works_steam(spec: RegionSpec) -> impl Iterator<Item = ActiveVent> {
    let rising = timefly_core::landmarks::steam(&spec);
    rising.into_iter().map(|(id, at)| ActiveVent {
        id,
        kind: ActivityKind::Fumarole,
        ash: false,
        x: at.x,
        z: at.y,
        radius: 15.,
        lake_radius_m: None,
    })
}

/// Spawns the vents the region draws, each as its [`VentLook`], with its sound and light.
fn spawn_vents(
    scene: &TerrainScene,
    wind: Vec2,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Effect> {
    let mut active = activity(scene.grid.spec);
    let natural = active.len();
    active.extend(works_steam(scene.grid.spec));
    let mut vents = Vec::new();
    for i in drawn(&active) {
        let v = &active[i];
        let look = VentLook::of(v);
        let bed = drawn_ground_m(&scene.grid, &scene.settings, v.x, v.z, 0);
        let point = DVec3::new(v.x, f64::from(bed) + 0.5, v.z);
        let mesh = if look.sulfur {
            meshes.add(Cylinder::new(10., 1.))
        } else if let Some(radius) = look.pool {
            meshes.add(lava_surface(radius))
        } else {
            let (height, width) = plume_size(v.kind);
            meshes.add(plume(wind, height, width))
        };
        let material = materials.add(StandardMaterial {
            base_color: look.base_color,
            emissive: look.emissive,
            unlit: !look.sulfur,
            alpha_mode: AlphaMode::Blend,
            cull_mode: None,
            ..default()
        });
        let entity = commands
            .spawn((
                Mesh3d(mesh),
                MeshMaterial3d(material.clone()),
                NotShadowCaster,
                RenderLayers::layer(TERRAIN_LAYER),
                ScatterAnchor { local_m: point },
                crate::audio::SoundLoop {
                    voice: vent_voice(v.kind, v.ash),
                    at_m: point,
                },
            ))
            .id();
        if i < natural {
            commands.entity(entity).insert(look.spottable(v));
        }
        let light = look.light.map(|(color, range)| {
            commands
                .spawn((
                    PointLight {
                        color,
                        intensity: 2_000_000.,
                        range,
                        ..default()
                    },
                    RenderLayers::layer(TERRAIN_LAYER),
                    ScatterAnchor { local_m: point },
                ))
                .id()
        });
        vents.push(Effect {
            fountain: lava::Fountain::new(v, &active, point, wind),
            entity,
            material,
            point,
            light,
            night_only: look.sulfur,
            churn: look.churn,
            belch: (v.kind == ActivityKind::Plume).then(|| belch_rhythm(v.id)),
        });
    }
    vents
}

/// Whether a belch with `period` and `offset` (s) falls in the frame ending at `now` (s).
fn belches(now: f32, dt: f32, period: f32, offset: f32) -> bool {
    ((now + offset) / period).floor() > ((now - dt + offset) / period).floor()
}

/// How a vent shows from `distance` (m): its opacity, fading out from 30 to 45 km, and
/// whether it and its glow show (a sulfur flame and every glow only at dusk).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Shown {
    alpha: f32,
    vent: bool,
    light: bool,
}

impl Shown {
    fn at(distance: f64, night_only: bool, dusk: bool) -> Shown {
        let alpha = ((45_000. - distance) / 15_000.).clamp(0., 1.) as f32;
        Shown {
            alpha,
            vent: alpha > 0. && (!night_only || dusk),
            light: dusk && alpha > 0.,
        }
    }
}

#[test]
fn vents_fade_with_distance_and_sulfur_shows_only_at_dusk() {
    assert_eq!(Shown::at(10_000., false, false).alpha, 1.);
    assert!((Shown::at(37_500., false, false).alpha - 0.5).abs() < 1e-6);
    let gone = Shown::at(50_000., false, true);
    assert!(!gone.vent && !gone.light);
    let sulfur_day = Shown::at(1_000., true, false);
    assert!(!sulfur_day.vent && !sulfur_day.light);
    let sulfur_dusk = Shown::at(1_000., true, true);
    assert!(sulfur_dusk.vent && sulfur_dusk.light);
}

#[test]
fn a_belch_falls_once_per_period() {
    let mut n = 0;
    let mut t = 0.;
    while t < 60. {
        t += 0.1;
        n += usize::from(belches(t, 0.1, 12., 3.));
    }
    assert_eq!(n, 5);
}

#[test]
fn volcano_plume_follows_wind() {
    let mesh = plume(Vec2::X, 720., 1.);
    let Some(bevy::mesh::VertexAttributeValues::Float32x3(vertices)) =
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("missing plume positions");
    };
    assert!(vertices.iter().all(|p| p.iter().all(|v| v.is_finite())));
    assert!(vertices.iter().any(|p| p[1] > 650. && p[0] > 400.));
}

#[test]
fn volcano_lava_has_a_bounded_irregular_edge_and_cool_crust() {
    use bevy::mesh::VertexAttributeValues;
    let mesh = lava_surface(50.);
    let Some(VertexAttributeValues::Float32x3(points)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("lava positions")
    };
    let Some(VertexAttributeValues::Float32x4(colors)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
    else {
        panic!("lava heat")
    };
    assert_eq!(points.len(), colors.len());
    assert!(points.iter().all(|p| p[0].hypot(p[2]) <= 50.01));
    let edge = points
        .iter()
        .zip(colors)
        .filter(|(_, c)| c[3] == 0.)
        .map(|(p, _)| p[0].hypot(p[2]));
    let (min, max) = edge.fold((50_f32, 0_f32), |(lo, hi), r| (lo.min(r), hi.max(r)));
    assert!(max - min > 4. && min > 35.);
    assert!(colors.iter().any(|c| c[0] > 2. && c[3] == 1.));
    assert!(colors.iter().any(|c| c[0] < 0.15 && c[3] == 1.));
}

#[test]
fn volcano_fumaroles_stay_low_and_plumes_are_capped_nearest_first() {
    let (fumarole, _) = plume_size(ActivityKind::Fumarole);
    let (eruption, _) = plume_size(ActivityKind::Plume);
    assert!(fumarole < eruption * 0.5);
    let vent = |kind, x: f64| ActiveVent {
        id: "test",
        kind,
        ash: false,
        x,
        z: 0.,
        radius: 30.,
        lake_radius_m: None,
    };
    let mut vents: Vec<_> = (0..12)
        .map(|i| vent(ActivityKind::Plume, 1000. * (12 - i) as f64))
        .collect();
    vents.push(vent(ActivityKind::LavaLake, 140_000.));
    let shown = drawn(&vents);
    assert_eq!(shown.len(), MAX_PLUMES + 1);
    // The four farthest plumes drop; the lake always draws.
    assert!(shown.iter().all(|&i| i >= 4));
    assert!(shown.contains(&12));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The anchored entities (vents, glows, sprays and geyser pools) in `app`.
    fn anchored(app: &mut App) -> usize {
        app.world_mut()
            .query_filtered::<(), With<ScatterAnchor>>()
            .iter(app.world())
            .count()
    }

    /// The bursts of fountain drops being drawn in `app`.
    fn sprays(app: &mut App) -> usize {
        app.world_mut()
            .query_filtered::<(), With<bevy::camera::visibility::NoFrustumCulling>>()
            .iter(app.world())
            .count()
    }

    #[test]
    fn sync_draws_each_regions_vents_and_bursts_near_the_fly() {
        use crate::fly_camera::FlyState;
        use crate::terrain::tests::scene::{enter, region, scene_app};
        use bevy::time::TimeUpdateStrategy;
        let nyiragongo = region(-1.52, 29.25, 2026, |_, _| 3000.);
        let mut app = scene_app(&nyiragongo);
        app.init_resource::<FlyState>()
            .init_resource::<Night>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_millis(250),
            ))
            .add_systems(Update, sync);
        app.update();
        // The lake and its glow.
        let lake = anchored(&mut app);
        assert!(lake >= 2, "{lake}");
        let stromboli = region(38.789, 15.213, 2026, |_, _| 900.);
        enter(&mut app, &stromboli);
        app.update();
        let vents = activity(stromboli.spec);
        let crater = vents.iter().find(|v| v.id == "stromboli").unwrap();
        assert_eq!(anchored(&mut app), drawn(&vents).len(), "the lake is gone");
        assert_eq!(sprays(&mut app), 0, "no fly nearby");
        app.world_mut().resource_mut::<FlyState>().pos_m = DVec3::new(crater.x, 1300., crater.z);
        let mut bursts = 0;
        for _ in 0..240 {
            app.update();
            bursts = bursts.max(sprays(&mut app));
        }
        assert_eq!(bursts, 1, "one fountain over the crater");
        app.world_mut()
            .remove_resource::<crate::region::ActiveRegion>();
        for _ in 0..4 {
            app.update();
        }
        assert_eq!(anchored(&mut app), 0);
    }

    /// Every burst of a fountain booms once, the first as the fly arrives included, at any
    /// frame rate: until 2026-12-22 a boom needed fragments already in the air on the very
    /// frame the burst began, so fast screens heard none.
    #[test]
    fn each_burst_booms_at_any_frame_rate() {
        use crate::audio::{Cue, SoundAt};
        use crate::fly_camera::FlyState;
        use crate::terrain::tests::scene::{region, scene_app};
        use bevy::time::TimeUpdateStrategy;
        let stromboli = region(38.789, 15.213, 2026, |_, _| 900.);
        let vents = activity(stromboli.spec);
        let crater = vents.iter().find(|v| v.id == "stromboli").unwrap();
        let near = DVec3::new(crater.x, 1300., crater.z);
        // A boom's distinctive pitch tells it from the plume's own belches.
        let booms = |app: &mut App| {
            app.world_mut()
                .resource_mut::<Messages<SoundAt>>()
                .drain()
                .filter(|s| s.voice.cue == Cue::VolcanoBlast && s.at_m.y < 1050.)
                .count()
        };
        let counts = [10, 30, 144].map(|fps| {
            let mut app = scene_app(&stromboli);
            app.init_resource::<FlyState>()
                .init_resource::<Night>()
                .init_resource::<Messages<SoundAt>>()
                .insert_resource(TimeUpdateStrategy::ManualDuration(
                    std::time::Duration::from_secs_f64(1. / f64::from(fps)),
                ))
                .add_systems(Update, sync);
            app.update();
            app.world_mut().resource_mut::<FlyState>().pos_m = near;
            let first: usize = (0..2)
                .map(|_| {
                    app.update();
                    booms(&mut app)
                })
                .sum();
            assert_eq!(first, 1, "{fps} fps: the burst on arrival");
            (0..60 * fps)
                .map(|_| {
                    app.update();
                    booms(&mut app)
                })
                .sum::<usize>()
        });
        assert!(counts[0] >= 1, "{counts:?}");
        assert!(counts.iter().all(|&n| n == counts[0]), "{counts:?}");
    }

    #[test]
    fn plumes_rumble_and_belch_on_a_steady_rhythm_of_their_own() {
        use crate::audio::Cue;
        assert_eq!(
            vent_voice(ActivityKind::Plume, true).cue,
            Cue::VolcanoRumble
        );
        assert!(vent_voice(ActivityKind::Plume, false).level_db < 0.);
        assert_eq!(vent_voice(ActivityKind::LavaLake, false).cue, Cue::LavaLake);
        assert_eq!(vent_voice(ActivityKind::Fumarole, false).cue, Cue::Fumarole);
        let (a, b) = (belch_rhythm("etna"), belch_rhythm("stromboli"));
        assert_eq!(a, belch_rhythm("etna"));
        assert_ne!(a, b);
        for (period, offset) in [a, b] {
            assert!((25. ..56.).contains(&period) && (0. ..period).contains(&offset));
        }
    }
}
