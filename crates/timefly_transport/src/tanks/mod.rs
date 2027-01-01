//! Tanks on their training grounds, in the years they drove there
//! ([`timefly_core::transport::tanks`]). A column goes round and round its circuit by the clock,
//! its tracks turning. Nobody fires.
#[cfg(test)]
mod tests;

use crate::application::flight::FlyEye;
use crate::audio::{Carried, Cue, SoundLoop, Voice};
use crate::scatter::ScatterAnchor;
use crate::scene::obstacles::mobile::Body;
use crate::scene::{TERRAIN_LAYER, shade_floor_emissive};
use crate::spotting::Spottable;
use crate::terrain::{TerrainScene, TerrainSceneSystems};
use bevy::{
    camera::visibility::RenderLayers,
    math::{DVec2, DVec3},
    prelude::*,
};
use std::{
    collections::HashMap,
    sync::{Arc, Weak},
};
use timefly_core::{
    discoveries::Find,
    region::grid::RegionGrid,
    terrain::{LodSettings, curvature_drop_m, drawn_ground_m},
    transport::tanks::{self, Column, Drive, Pattern, Tank},
};
use timefly_landmarks::tanks::{body, camouflaged, gear::STEPS, period_m, running};

pub struct TanksPlugin;

impl Plugin for TanksPlugin {
    #[tracing::instrument(name = "TanksPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.add_systems(Update, sync.after(TerrainSceneSystems));
    }
}

/// A tank is drawn out to this distance (m): a few pixels.
const DRAWN_M: f64 = 3_000.;
/// How deep (m) the tracks press into the dirt.
const PRESSED_M: f64 = 0.04;

/// A tank's engine: a locomotive's, pitched up, as no recording of a tank is free to use. The
/// heavier the tank, the lower it runs.
fn engine_voice(class: Tank) -> Voice {
    let frame = class.frame();
    let light = 7.5 / (frame.hull * 0.5 + frame.width);
    Voice::pitched(Cue::DieselTrain, (1.25 * light as f32).clamp(1.15, 1.7)).at(-4.)
}

/// How much lighter than other things' shade a tank's is: paint this dark would turn black in it.
const SHADE_LIFT: f32 = 2.2;

/// The tracks and wheels of one side.
#[derive(Component)]
struct Gear;

/// One tank of a column.
struct Crew {
    hull: Entity,
    gears: [Entity; 2],
}

/// One column in the region.
struct Convoy {
    drive: Drive,
    drawn: Vec<Option<Crew>>,
}

/// A look: the type, its paints and how they lie.
type Look = (Tank, Vec<[u8; 3]>, Pattern);

/// One look's meshes and the finish they share.
struct Model {
    material: Handle<StandardMaterial>,
    hull: Handle<Mesh>,
    body: Body,
    /// Each side's gear at every step.
    gears: [Vec<Handle<Mesh>>; 2],
    period_m: f64,
}

#[derive(Default)]
struct Grounds {
    grid: Weak<RegionGrid>,
    convoys: Vec<Convoy>,
    models: HashMap<Look, Model>,
}

fn sync(
    mut commands: Commands,
    (scene, fly): (Option<Res<TerrainScene>>, FlyEye),
    time: Res<Time<Virtual>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut gears: Query<&mut Mesh3d, With<Gear>>,
    mut grounds: Local<Grounds>,
) {
    let grounds = &mut *grounds;
    if scene
        .as_ref()
        .is_none_or(|s| !grounds.grid.ptr_eq(&Arc::downgrade(&s.grid)))
    {
        grounds.enter(scene.as_deref(), &mut commands);
    }
    let (Some(fly), Some(scene)) = (fly.spot(), scene) else {
        return;
    };
    let eye = fly.pos_m.xz();
    let now = time.elapsed_secs_f64();
    let settings = LodSettings::region();
    let ground = |p: DVec2| f64::from(drawn_ground_m(&scene.grid, &settings, p.x, p.y, 0));
    for Convoy { drive, drawn } in &mut grounds.convoys {
        for (k, crew) in drawn.iter_mut().enumerate() {
            let away = drive.spot(now, k).distance(eye);
            if away > DRAWN_M {
                if let Some(crew) = crew.take() {
                    commands.entity(crew.hull).despawn();
                }
                continue;
            }
            let model = grounds
                .models
                .entry(look(drive.column))
                .or_insert_with(|| model(drive.column, &mut meshes, &mut materials));
            let pose = drive.pose(now, k, ground);
            let shown = pose.run_m.map(|run| {
                let round = (run / model.period_m).rem_euclid(1.);
                (round * STEPS as f64) as usize % STEPS
            });
            let crew = crew.get_or_insert_with(|| {
                launch(model, drive.column.class, k == 0, shown, &mut commands)
            });
            for (side, step) in shown.into_iter().enumerate() {
                let mesh = &model.gears[side][step];
                if let Ok(mut gear) = gears.get_mut(crew.gears[side])
                    && gear.0 != *mesh
                {
                    gear.0 = mesh.clone();
                }
            }
            let local_m = pose.at - DVec3::Y * (PRESSED_M + curvature_drop_m(away));
            commands.entity(crew.hull).insert((
                ScatterAnchor { local_m },
                Transform::from_rotation(pose.turn.as_quat()),
            ));
        }
    }
}

impl Grounds {
    /// Forgets the tanks drawn and takes the columns of `scene`'s region, if any.
    fn enter(&mut self, scene: Option<&TerrainScene>, commands: &mut Commands) {
        for crew in self.convoys.drain(..).flat_map(|c| c.drawn).flatten() {
            commands.entity(crew.hull).despawn();
        }
        self.grid = Weak::new();
        let Some(scene) = scene else {
            self.models.clear();
            return;
        };
        self.grid = Arc::downgrade(&scene.grid);
        self.convoys = tanks::drives(&scene.grid.spec)
            .into_iter()
            .map(|drive| Convoy {
                drawn: (0..drive.column.count).map(|_| None).collect(),
                drive,
            })
            .collect();
        // A look's gear is eight meshes a side: keep only what this region drives.
        let convoys = &self.convoys;
        self.models
            .retain(|had, _| convoys.iter().any(|c| look(c.drive.column) == *had));
    }
}

/// A new tank with its running gear and the boxes the fly can hit. The column's first sounds.
fn launch(
    model: &Model,
    class: Tank,
    leads: bool,
    shown: [usize; 2],
    commands: &mut Commands,
) -> Crew {
    let gears = [0, 1].map(|side| {
        commands
            .spawn((
                Gear,
                Mesh3d(model.gears[side][shown[side]].clone()),
                MeshMaterial3d(model.material.clone()),
                RenderLayers::layer(TERRAIN_LAYER),
                Transform::IDENTITY,
            ))
            .id()
    });
    let mut tank = commands.spawn((
        Mesh3d(model.hull.clone()),
        MeshMaterial3d(model.material.clone()),
        RenderLayers::layer(TERRAIN_LAYER),
        Spottable::flat(Find::tank(class), class.frame().length as f32),
        model.body.clone(),
    ));
    if leads {
        tank.insert((
            SoundLoop {
                voice: engine_voice(class),
                at_m: DVec3::INFINITY,
            },
            Carried,
        ));
    }
    Crew {
        hull: tank.add_children(&gears).id(),
        gears,
    }
}

fn look(column: &Column) -> Look {
    (column.class, column.paint.clone(), column.pattern)
}

fn model(
    column: &Column,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Model {
    let (class, skin) = (column.class, column.paint[0]);
    let hull = body(class, skin).painted();
    let [r, g, b] = skin;
    Model {
        // The mesh carries the colours; the light in its shade takes the paint's.
        material: materials.add(StandardMaterial {
            perceptual_roughness: 0.85,
            emissive: shade_floor_emissive(Color::srgb_u8(r, g, b)) * SHADE_LIFT,
            cull_mode: None,
            ..default()
        }),
        body: solid(class, &hull),
        hull: meshes.add(camouflaged(hull, &column.paint, column.pattern)),
        gears: [-1., 1.].map(|side| {
            (0..STEPS)
                .map(|step| meshes.add(running(class, skin, side, step).painted()))
                .collect()
        }),
        period_m: f64::from(period_m(class)),
    }
}

/// What the fly hits: the hull with its tracks, the turret, and the gun ahead of the hull.
fn solid(class: Tank, mesh: &Mesh) -> Body {
    let frame = class.frame();
    let nose = frame.hull as f32 / 2.;
    let deck = 0.6 * frame.height as f32;
    let mut body = Body::grouped::<3>(mesh, |p| {
        if p.x > nose && p.y > 0.4 * frame.height as f32 {
            2
        } else {
            usize::from(p.y > deck)
        }
    });
    // The first box comes down to the ground and out over the tracks.
    let mut parts = body.parts.to_vec();
    let top = parts[0].centre.y + parts[0].half.y;
    parts[0].centre.y = top / 2.;
    parts[0].half.y = top / 2.;
    parts[0].half.z = frame.width as f32 / 2.;
    body.parts = parts.into();
    body
}
