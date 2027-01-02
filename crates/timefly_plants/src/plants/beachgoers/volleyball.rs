//! Animated 2v2 beach volleyball games on warm, populated sandy shores
//! ([`timefly_plant_models::beach::volleyball`]): each court's poles, tapes and net sheet sit with
//! its beach square; when the camera nears, four barefoot bathers and the ball appear, play an
//! endless no-drop rally, and emit soft thump sounds on every touch.

use std::collections::HashMap;
use std::sync::Arc;

use bevy::{
    camera::visibility::{RenderLayers, VisibilityRange},
    math::DVec2,
    prelude::*,
    transform::TransformSystems,
};
use timefly_core::region::grid::RegionGrid;
use timefly_people::Head;
use timefly_people::bathers::{Crowd, Design, Shape};
use timefly_people::figure::BONES;
use timefly_people::motion::Posed;
use timefly_plant_models::beach::volleyball::{
    Game, PLAYERS, TouchKind, court_net_mesh, court_solid_mesh, facing, volleyball_mesh,
};
use timefly_shell::audio::{Cue, SoundAt, Voice, play_at};
use timefly_shell::people::{daylit, head_on};
use timefly_shell::render_origin::{RenderOrigin, RenderOriginSystems};
use timefly_shell::textures::{TEXTURE_PX, linear_mip, mip_chain, rgba_layer, texture_array};

use crate::scene::{PlantView, TERRAIN_LAYER};

use super::Cloth;
use super::shore::PlacedCourt;

/// Within how far (m) players and the ball appear, past how far they despawn, and draw fade range.
const COME_M: f32 = 175.0;
const GO_M: f32 = 200.0;
const DRAWN_M: std::ops::Range<f32> = 170.0..185.0;
/// Most games brought in per frame and most cached player mesh sets.
const NEW_A_FRAME: usize = 2;
const MOST_KEPT: usize = 120;
/// Square openings across one repeat of the netting texture (matches `NET_TILE_M = 0.8`).
const MESH_CELLS: usize = 8;
/// Ball distance-scaling thresholds so the ball stays legible from the air.
const BALL_FROM_M: f32 = 20.0;
const BALL_MOST: f32 = 2.2;

pub(super) fn install(app: &mut App) {
    app.add_systems(Startup, setup)
        .add_systems(Update, come_and_go)
        .add_systems(
            PostUpdate,
            (
                play.after(RenderOriginSystems)
                    .before(TransformSystems::Propagate),
                sound,
            ),
        );
}

#[derive(Resource, Clone)]
pub(super) struct VolleyballLook {
    net_mat: Handle<StandardMaterial>,
    net_mesh: Handle<Mesh>,
    ball_mesh: Handle<Mesh>,
}

#[derive(Component)]
pub(super) struct VolleyballCourt {
    game: Game,
    world_xz: DVec2,
    pub(super) drawn: Option<Drawn>,
}

pub(super) struct Drawn {
    root: Entity,
    pub(super) ball: Entity,
    players: [DrawnPlayer; PLAYERS],
}

struct DrawnPlayer {
    neck: Vec3,
    parts: Vec<(Entity, Part)>,
}

#[derive(Clone, Copy, Debug)]
enum Part {
    Trunk,
    Neck,
    Arm(usize, usize),
    Leg(usize, usize),
    Foot(usize),
}

impl Part {
    fn place(self, p: &Posed, neck: Vec3) -> Transform {
        let limb = |(at, long): (Isometry3d, f32)| {
            Transform::from_isometry(at).with_scale(Vec3::new(long, 1.0, 1.0))
        };
        match self {
            Part::Trunk => Transform::from_isometry(p.trunk),
            Part::Neck => Transform::from_translation(neck).with_rotation(p.neck),
            Part::Arm(side, half) => limb(p.arms[side][half]),
            Part::Leg(side, half) => limb(p.legs[side][half]),
            Part::Foot(side) => Transform::from_isometry(p.shoes[side]),
        }
    }
}

#[derive(Default)]
pub(super) struct Kit {
    people: HashMap<Design, Arc<Shape<Handle<Mesh>>>>,
}

pub(super) fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let cords = images.add(netting_image());
    let net_mat = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(30, 32, 36),
        base_color_texture: Some(cords),
        alpha_mode: AlphaMode::Blend,
        double_sided: true,
        cull_mode: None,
        perceptual_roughness: 0.9,
        ..default()
    });
    commands.insert_resource(VolleyballLook {
        net_mat,
        net_mesh: meshes.add(court_net_mesh()),
        ball_mesh: meshes.add(volleyball_mesh()),
    });
}

fn netting_image() -> Image {
    let cell = TEXTURE_PX as usize / MESH_CELLS;
    let pixels = rgba_layer(|x, y| {
        let cord = |k: u32| (k as usize) % cell < cell / 8;
        [255, 255, 255, if cord(x) || cord(y) { 255 } else { 0 }]
    });
    texture_array(
        &[mip_chain(&pixels, linear_mip)],
        bevy::render::render_resource::TextureFormat::Rgba8Unorm,
    )
}

/// Spawns the static court (poles, tapes, antennas, guy lines, boundary tape, net sheet) as a
/// child of `beach`, carrying [`VolleyballCourt`] so players appear when the camera nears.
pub(super) fn spawn_court(
    commands: &mut Commands,
    beach: Entity,
    grid: &RegionGrid,
    cloth: &Cloth,
    look: &VolleyballLook,
    meshes: &mut Assets<Mesh>,
    court: &PlacedCourt,
) {
    let crowd = crowd_at(grid, court.world_xz);
    let game = Game::new(court.seed, crowd, court.slope);
    let solid = meshes.add(court_solid_mesh(court.slope));
    let entity = commands
        .spawn((
            VolleyballCourt {
                game,
                world_xz: court.world_xz,
                drawn: None,
            },
            Mesh3d(solid),
            MeshMaterial3d(cloth.0.clone()),
            Transform::from_translation(court.at).with_rotation(Quat::from_rotation_y(court.yaw)),
            Visibility::Inherited,
            RenderLayers::layer(TERRAIN_LAYER),
            VisibilityRange::abrupt(0.0, DRAWN_M.end),
            ChildOf(beach),
        ))
        .id();
    commands.spawn((
        Mesh3d(look.net_mesh.clone()),
        MeshMaterial3d(look.net_mat.clone()),
        Transform::IDENTITY,
        Visibility::Inherited,
        RenderLayers::layer(TERRAIN_LAYER),
        VisibilityRange::abrupt(0.0, DRAWN_M.end),
        ChildOf(entity),
    ));
}

fn crowd_at(grid: &RegionGrid, p: DVec2) -> Crowd {
    use timefly_core::{geo::render_to_geo, settlement::skins::peoples_at};
    use timefly_people::{Skins, bathers::Fashion};
    let snapshot = grid.spec.snapshot;
    let place = render_to_geo(grid.spec.frame().local_to_dir(p.x, p.y));
    Crowd {
        fashion: Fashion::of(snapshot.year()),
        skins: Skins(peoples_at(place, snapshot)),
    }
}

pub(super) fn come_and_go(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    look: Option<Res<VolleyballLook>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut courts: Query<(Entity, &mut VolleyballCourt)>,
    mut kit: Local<Kit>,
) {
    let Some((view, look)) = view.zip(look) else {
        return;
    };
    let eye = DVec2::new(view.camera_local_m.x, view.camera_local_m.z);
    let mut new = 0;
    for (entity, mut court) in &mut courts {
        let court = court.bypass_change_detection();
        let far = court.world_xz.distance(eye) as f32;
        match &court.drawn {
            Some(drawn) if far > GO_M => {
                commands.entity(drawn.root).try_despawn();
                court.drawn = None;
            }
            None if far < COME_M && new < NEW_A_FRAME => {
                new += 1;
                let drawn = put_on(
                    &mut commands,
                    &mut meshes,
                    &mut kit,
                    &look,
                    entity,
                    &court.game,
                );
                court.drawn = Some(drawn);
            }
            _ => {}
        }
    }
}

fn put_on(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    kit: &mut Kit,
    look: &VolleyballLook,
    court: Entity,
    game: &Game,
) -> Drawn {
    let vis = (
        daylit(),
        RenderLayers::layer(TERRAIN_LAYER),
        VisibilityRange::abrupt(0.0, DRAWN_M.end),
    );
    let root = commands
        .spawn((Transform::IDENTITY, Visibility::Inherited, ChildOf(court)))
        .id();
    let ball = commands
        .spawn((
            Mesh3d(look.ball_mesh.clone()),
            vis.clone(),
            Transform::from_translation(game.ball(0.0)),
            ChildOf(root),
        ))
        .id();
    if kit.people.len() > MOST_KEPT {
        kit.people.clear();
    }
    let designs = game.players();
    let players = std::array::from_fn(|p| {
        let who = designs[p];
        let shape = kit
            .people
            .entry(who)
            .or_insert_with(|| Arc::new(who.shape().map(|m| meshes.add(m))));
        spawn_player(
            commands,
            root,
            facing(p / 2),
            shape,
            game.pose(p, 0.0),
            &vis,
        )
    });
    Drawn {
        root,
        ball,
        players,
    }
}

fn spawn_player(
    commands: &mut Commands,
    root: Entity,
    turn: Quat,
    shape: &Arc<Shape<Handle<Mesh>>>,
    pose: Posed,
    vis: &(impl Bundle + Clone),
) -> DrawnPlayer {
    let neck = shape.head.neck;
    let own = commands
        .spawn((
            Transform::from_rotation(turn),
            Visibility::Inherited,
            ChildOf(root),
        ))
        .id();
    let mut parts = Vec::with_capacity(12);
    let mut add = |on: Entity, part: Part, mesh: Option<&Handle<Mesh>>| {
        let mut ent = commands.spawn((part.place(&pose, neck), Visibility::Inherited, ChildOf(on)));
        if let Some(m) = mesh {
            ent.insert((Mesh3d(m.clone()), vis.clone()));
        }
        parts.push((ent.id(), part));
        ent.id()
    };
    let trunk = add(own, Part::Trunk, Some(&shape.trunk));
    let on_trunk = add(trunk, Part::Neck, None);
    for side in [0, 1] {
        for half in 0..BONES.len() {
            add(own, Part::Arm(side, half), Some(&shape.arms[half]));
            add(own, Part::Leg(side, half), Some(&shape.legs[half]));
        }
        add(own, Part::Foot(side), Some(&shape.foot));
    }
    let head = Head {
        neck: Vec3::ZERO,
        ..shape.head
    };
    commands.spawn((head_on(on_trunk, head), vis.clone()));
    DrawnPlayer { neck, parts }
}

pub(super) fn play(
    time: Res<Time<Virtual>>,
    view: Option<Res<PlantView>>,
    courts: Query<&VolleyballCourt>,
    seen: Query<&ViewVisibility>,
    mut places: Query<&mut Transform>,
) {
    let t = time.elapsed_secs();
    let eye = view.map(|v| DVec2::new(v.camera_local_m.x, v.camera_local_m.z));
    for court in &courts {
        let Some(drawn) = &court.drawn else {
            continue;
        };
        let far = eye.map_or(0.0, |e| e.distance(court.world_xz)) as f32;
        let scale = (far / BALL_FROM_M).clamp(1.0, BALL_MOST);
        if let Ok(mut place) = places.get_mut(drawn.ball) {
            place.set_if_neq(
                Transform::from_translation(court.game.ball(t)).with_scale(Vec3::splat(scale)),
            );
        }
        for (p, player) in drawn.players.iter().enumerate() {
            let trunk = player.parts[0].0;
            if seen.get(trunk).is_ok_and(|s| !s.get()) {
                continue;
            }
            let pose = court.game.pose(p, t);
            for &(entity, part) in &player.parts {
                if let Ok(mut place) = places.get_mut(entity) {
                    place.set_if_neq(part.place(&pose, player.neck));
                }
            }
        }
    }
}

fn hit_voice(kind: TouchKind) -> Voice {
    match kind {
        TouchKind::Spike => Voice::pitched(Cue::VolleyballHit, 1.04).at(-2.5),
        TouchKind::Bump => Voice::pitched(Cue::VolleyballHit, 0.94).at(-4.5),
        TouchKind::Set => Voice::pitched(Cue::VolleyballHit, 1.12).at(-8.0),
    }
}

pub(super) fn sound(
    mut commands: Commands,
    time: Res<Time<Virtual>>,
    origin: Option<Res<RenderOrigin>>,
    courts: Query<&VolleyballCourt>,
    places: Query<(&GlobalTransform, &InheritedVisibility)>,
) {
    let (now, step) = (time.elapsed_secs(), time.delta_secs());
    let origin = origin.as_deref().copied().unwrap_or_default();
    for court in &courts {
        let Some(drawn) = &court.drawn else {
            continue;
        };
        let Some((kind, at)) = court.game.noise(now - step, now) else {
            continue;
        };
        let Ok((root, shown)) = places.get(drawn.root) else {
            continue;
        };
        if !shown.get() {
            continue;
        }
        let voice = hit_voice(kind);
        let at_m = origin.to_local(root.transform_point(at));
        play_at(&mut commands, SoundAt { voice, at_m });
    }
}

#[cfg(test)]
pub(super) fn active_count(courts: &Query<&VolleyballCourt>) -> usize {
    courts.iter().filter(|c| c.drawn.is_some()).count()
}
