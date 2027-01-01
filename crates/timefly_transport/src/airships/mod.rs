//! Airships over their home towns, in the years they flew
//! ([`timefly_core::aviation::airships`]). Each stays aloft, flying its round by the clock.
mod model;
#[cfg(test)]
mod tests;

use crate::airports::{Propeller, propeller};
use crate::application::flight::FlyEye;
use crate::audio::{Carried, Cue, SoundLoop, Voice};
use crate::scatter::ScatterAnchor;
use crate::scene::obstacles::mobile::Body;
use crate::scene::{TERRAIN_LAYER, shade_floor_emissive};
use crate::spotting::Spottable;
use crate::terrain::{TerrainScene, TerrainSceneSystems};
use bevy::{camera::visibility::RenderLayers, math::DVec3, prelude::*};
use std::{
    collections::HashMap,
    sync::{Arc, Weak},
};
use timefly_core::{
    aviation::airships::{self, AirshipClass, AirshipFrame, Drive, Round},
    discoveries::Find,
    region::grid::RegionGrid,
    terrain::{blended_surface_m, curvature_drop_m},
};

pub struct AirshipsPlugin;

impl Plugin for AirshipsPlugin {
    #[tracing::instrument(name = "AirshipsPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.add_systems(Update, sync.after(TerrainSceneSystems));
    }
}

/// An airship is drawn out to this many of its lengths (a few pixels), but no farther than
/// [`DRAWN_MAX_M`].
const DRAWN_LENGTHS: f64 = 250.;
const DRAWN_MAX_M: f64 = 40_000.;

fn drawn_within_m(frame: &AirshipFrame) -> f64 {
    (frame.length * DRAWN_LENGTHS).min(DRAWN_MAX_M)
}

/// How an airship sounds: a slow drone, lower for a bigger ship; electric motors only hum.
fn engine_voice(frame: &AirshipFrame) -> Voice {
    let rate = (30. / frame.length).sqrt().clamp(0.55, 1.1) as f32;
    let level = if frame.drive == Drive::Rows {
        -14.
    } else {
        -5.
    };
    Voice::pitched(Cue::PropPlane, rate).at(level)
}

/// One airship aloft in the region.
struct Aloft {
    round: Round,
    height_m: f64,
    drawn: Option<Entity>,
}

/// A look: the class and its trim's paint.
type Look = (AirshipClass, Option<[u8; 3]>);

#[derive(Default)]
struct Fleet {
    grid: Weak<RegionGrid>,
    aloft: Vec<Aloft>,
    models: HashMap<Look, (Handle<Mesh>, Vec<model::Hub>)>,
    rotor: Option<Handle<Mesh>>,
    material: Option<Handle<StandardMaterial>>,
}

fn sync(
    mut commands: Commands,
    (scene, fly): (Option<Res<TerrainScene>>, FlyEye),
    time: Res<Time<Virtual>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut fleet: Local<Fleet>,
) {
    let fleet = &mut *fleet;
    if scene
        .as_ref()
        .is_none_or(|s| !fleet.grid.ptr_eq(&Arc::downgrade(&s.grid)))
    {
        fleet.enter(scene.as_deref(), &mut commands);
    }
    let Some(fly) = fly.spot() else { return };
    let eye = fly.pos_m.xz();
    let now = time.elapsed_secs_f64();
    let mut aloft = std::mem::take(&mut fleet.aloft);
    for a in &mut aloft {
        let pose = a.round.pose(now);
        let away = pose.at.distance(eye);
        let frame = a.round.ship.class.frame();
        if away > drawn_within_m(frame) {
            if let Some(e) = a.drawn.take() {
                commands.entity(e).despawn();
            }
            continue;
        }
        let place = (
            ScatterAnchor {
                local_m: pose.position(a.height_m - curvature_drop_m(away)),
            },
            Transform::from_rotation(
                Quat::from_rotation_y(pose.yaw as f32) * Quat::from_rotation_z(pose.pitch as f32),
            ),
        );
        match a.drawn {
            Some(e) => {
                commands.entity(e).insert(place);
            }
            None => {
                let look = (a.round.ship.class, a.round.ship.accent);
                let e = fleet.launch(look, &mut commands, &mut meshes, &mut materials);
                commands.entity(e).insert(place);
                a.drawn = Some(e);
            }
        }
    }
    fleet.aloft = aloft;
}

impl Fleet {
    /// Forgets the airships drawn and takes those of `scene`'s region, if any.
    fn enter(&mut self, scene: Option<&TerrainScene>, commands: &mut Commands) {
        for e in self.aloft.drain(..).filter_map(|a| a.drawn) {
            commands.entity(e).despawn();
        }
        self.grid = Weak::new();
        let Some(scene) = scene else {
            self.models.clear();
            self.rotor = None;
            self.material = None;
            return;
        };
        self.grid = Arc::downgrade(&scene.grid);
        self.aloft = airships::rounds(&scene.grid.spec)
            .into_iter()
            .map(|round| Aloft {
                height_m: round.height_m(|p| f64::from(blended_surface_m(&scene.grid, p.x, p.y))),
                round,
                drawn: None,
            })
            .collect();
        let aloft = &self.aloft;
        self.models.retain(|had, _| {
            aloft
                .iter()
                .any(|a| (a.round.ship.class, a.round.ship.accent) == *had)
        });
    }

    /// A new airship, with its propellers and the stretches of its hull the fly can hit.
    fn launch(
        &mut self,
        look: Look,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
    ) -> Entity {
        let (class, accent) = look;
        let frame = class.frame();
        let (mesh, hubs) = self.models.entry(look).or_insert_with(|| {
            let (mesh, hubs) = model::airship(frame, accent);
            (meshes.add(mesh), hubs)
        });
        let rotor = self
            .rotor
            .get_or_insert_with(|| meshes.add(propeller()))
            .clone();
        let material = self
            .material
            .get_or_insert_with(|| {
                materials.add(StandardMaterial {
                    perceptual_roughness: 0.6,
                    // Seen mostly from below: the ground's light on the hull's shaded side.
                    emissive: shade_floor_emissive(Color::srgb(0.8, 0.79, 0.75)),
                    cull_mode: None,
                    ..default()
                })
            })
            .clone();
        commands
            .spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                RenderLayers::layer(TERRAIN_LAYER),
                Spottable::flat(Find::airship(class), frame.length as f32),
                SoundLoop {
                    voice: engine_voice(frame),
                    at_m: DVec3::INFINITY,
                },
                Carried,
            ))
            .with_children(|ship| {
                for hub in hubs {
                    ship.spawn((
                        Propeller,
                        Mesh3d(rotor.clone()),
                        MeshMaterial3d(material.clone()),
                        RenderLayers::layer(TERRAIN_LAYER),
                        Transform::from_translation(hub.at)
                            .with_scale(Vec3::splat(hub.radius / PROPELLER_RADIUS_M)),
                    ));
                }
                for (at, boxes) in model::solid_stretches(frame) {
                    ship.spawn((
                        Transform::from_translation(at),
                        Visibility::default(),
                        Body::boxes(boxes),
                    ));
                }
            })
            .id()
    }
}

/// The shared propeller's radius (m) at scale 1.
const PROPELLER_RADIUS_M: f32 = 1.125;
