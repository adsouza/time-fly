//! Military aircraft near their home bases, in the years they served there
//! ([`timefly_core::aviation::warplanes`]). Each flight stays aloft, going round its oval by the
//! clock, its aircraft in formation.
#[cfg(test)]
mod tests;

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
    aviation::warplanes::{self, Circuit, Power, Warplane},
    discoveries::Find,
    region::grid::RegionGrid,
    terrain::{blended_surface_m, curvature_drop_m},
};
use timefly_landmarks::aircraft::aloft;

pub struct WarplanesPlugin;

impl Plugin for WarplanesPlugin {
    #[tracing::instrument(name = "WarplanesPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (sync.after(TerrainSceneSystems), turn_blades));
    }
}

/// An aircraft is drawn out to this many of its lengths: a few pixels.
const DRAWN_LENGTHS: f64 = 350.;

fn drawn_within_m(class: Warplane) -> f64 {
    class.frame().length * DRAWN_LENGTHS
}

/// How a flight sounds, its leader's engine for them all. There is no recording of a helicopter:
/// a propeller's, slowed, stands in for its rotor.
fn engine_voice(class: Warplane) -> Voice {
    match class.frame().power {
        Power::Jet => Voice::pitched(Cue::JetEngine, 1.1).at(-3.),
        Power::Propellers => Voice::pitched(Cue::PropPlane, 0.9).at(-2.),
        Power::Rotor => Voice::pitched(Cue::PropPlane, 0.6).at(-2.),
    }
}

/// How fast blades turn: their tips' speed (m/s), slow enough to be seen turning.
const TIP_SPEED: f32 = 60.;

/// Blades that turn about their own axis (rad/s).
#[derive(Component)]
struct Blades {
    axis: Vec3,
    rate: f32,
}

fn turn_blades(time: Res<Time<Virtual>>, mut blades: Query<(&mut Transform, &Blades)>) {
    let now = time.elapsed_secs_f64();
    for (mut t, b) in &mut blades {
        let turn = (now * f64::from(b.rate)).rem_euclid(std::f64::consts::TAU);
        t.rotation = Quat::from_axis_angle(b.axis, turn as f32);
    }
}

/// One flight aloft in the region.
struct Flight {
    circuit: Circuit,
    height_m: f64,
    drawn: Vec<Entity>,
}

/// A look: the class and its paints.
type Look = (Warplane, [[u8; 3]; 3]);

/// One look's meshes and the finish they share.
struct Model {
    material: Handle<StandardMaterial>,
    mesh: Handle<Mesh>,
    body: Body,
    blades: Vec<(Vec3, Handle<Mesh>, Vec3, f32)>,
}

#[derive(Default)]
struct Sky {
    grid: Weak<RegionGrid>,
    flights: Vec<Flight>,
    models: HashMap<Look, Model>,
}

fn sync(
    mut commands: Commands,
    (scene, fly): (Option<Res<TerrainScene>>, FlyEye),
    time: Res<Time<Virtual>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut sky: Local<Sky>,
) {
    let sky = &mut *sky;
    if scene
        .as_ref()
        .is_none_or(|s| !sky.grid.ptr_eq(&Arc::downgrade(&s.grid)))
    {
        sky.enter(scene.as_deref(), &mut commands);
    }
    let Some(fly) = fly.spot() else { return };
    let eye = fly.pos_m.xz();
    let now = time.elapsed_secs_f64();
    let mut flights = std::mem::take(&mut sky.flights);
    for f in &mut flights {
        let pose = f.circuit.pose(now);
        let away = pose.at.distance(eye);
        let sortie = f.circuit.sortie;
        if away > drawn_within_m(sortie.class) {
            for e in f.drawn.drain(..) {
                commands.entity(e).despawn();
            }
            continue;
        }
        if f.drawn.is_empty() {
            let look = (sortie.class, sortie.paint);
            f.drawn = (0..sortie.count)
                .map(|i| sky.launch(look, i == 0, &mut commands, &mut meshes, &mut materials))
                .collect();
        }
        let height = f.height_m - curvature_drop_m(away);
        let turn = Transform::from_rotation(pose.turn().as_quat());
        for (e, place) in f.drawn.iter().zip(f.circuit.places()) {
            let local_m = pose.position(height, place);
            commands
                .entity(*e)
                .insert((ScatterAnchor { local_m }, turn));
        }
    }
    sky.flights = flights;
}

impl Sky {
    /// Forgets the aircraft drawn and takes the flights of `scene`'s region, if any.
    fn enter(&mut self, scene: Option<&TerrainScene>, commands: &mut Commands) {
        for e in self.flights.drain(..).flat_map(|f| f.drawn) {
            commands.entity(e).despawn();
        }
        self.grid = Weak::new();
        let Some(scene) = scene else {
            self.models.clear();
            return;
        };
        self.grid = Arc::downgrade(&scene.grid);
        self.flights = warplanes::circuits(&scene.grid.spec)
            .into_iter()
            .map(|circuit| Flight {
                height_m: circuit.height_m(|p| f64::from(blended_surface_m(&scene.grid, p.x, p.y))),
                circuit,
                drawn: Vec::new(),
            })
            .collect();
        let flights = &self.flights;
        self.models.retain(|had, _| {
            flights
                .iter()
                .any(|f| (f.circuit.sortie.class, f.circuit.sortie.paint) == *had)
        });
    }

    /// A new aircraft, with its blades and the boxes the fly can hit. The leader sounds.
    fn launch(
        &mut self,
        look: Look,
        leads: bool,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
    ) -> Entity {
        let (class, paint) = look;
        let model = self
            .models
            .entry(look)
            .or_insert_with(|| model(class, paint, meshes, materials));
        let material = &model.material;
        let mut craft = commands.spawn((
            Mesh3d(model.mesh.clone()),
            MeshMaterial3d(material.clone()),
            RenderLayers::layer(TERRAIN_LAYER),
            Spottable::flat(Find::warplane(class), class.frame().length as f32),
            model.body.clone(),
        ));
        if leads {
            craft.insert((
                SoundLoop {
                    voice: engine_voice(class),
                    at_m: DVec3::INFINITY,
                },
                Carried,
            ));
        }
        craft
            .with_children(|parts| {
                for (hub, mesh, axis, radius) in &model.blades {
                    parts.spawn((
                        Blades {
                            axis: *axis,
                            rate: TIP_SPEED / radius,
                        },
                        Mesh3d(mesh.clone()),
                        MeshMaterial3d(material.clone()),
                        RenderLayers::layer(TERRAIN_LAYER),
                        Transform::from_translation(*hub),
                    ));
                }
            })
            .id()
    }
}

fn model(
    class: Warplane,
    paint: [[u8; 3]; 3],
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Model {
    let craft = aloft(class, paint);
    let mesh = craft.model.painted();
    let [r, g, b] = paint[0];
    Model {
        // The mesh carries the colours. Seen mostly from below, so the ground lights the shaded
        // side; that light can't follow the colours, and takes the skin's.
        material: materials.add(StandardMaterial {
            perceptual_roughness: 0.5,
            emissive: shade_floor_emissive(Color::srgb_u8(r, g, b)),
            cull_mode: None,
            ..default()
        }),
        body: solid(&mesh),
        mesh: meshes.add(mesh),
        blades: craft
            .spinners
            .iter()
            .map(|s| (s.hub, meshes.add(s.model.painted()), s.axis, s.radius))
            .collect(),
    }
}

/// What the fly hits: the body, each wing, and what stands over the tail.
fn solid(mesh: &Mesh) -> Body {
    Body::grouped::<4>(mesh, |p| {
        if p.z.abs() > 1.2 {
            if p.z > 0. { 1 } else { 2 }
        } else if p.y > 1. && p.x < 0. {
            3
        } else {
            0
        }
    })
}
