//! Passenger ropeways. Keep a line together across camera moves so its paired runs,
//! support heights and cabin phase never change at a tile boundary.
mod model;
mod path;

use crate::application::flight::FlyEye;
use crate::scatter::ScatterAnchor;
use crate::scene::TERRAIN_LAYER;
use crate::scene::obstacles::SurveyObstacles;
use crate::spotting::Spottable;
use crate::terrain::{TerrainScene, TerrainSceneSystems};
use bevy::{
    camera::visibility::RenderLayers,
    math::{DVec2, DVec3},
    prelude::*,
};
use path::{Cabin, Run};
use std::{
    collections::BTreeMap,
    sync::{Arc, Weak},
};
use timefly_core::{
    discoveries::Find,
    region::grid::RegionGrid,
    terrain::{blended_surface_m, drawn_ground_m},
    transport::aerial::{self, Line, lines},
};

pub struct AerialwaysPlugin;

impl Plugin for AerialwaysPlugin {
    #[tracing::instrument(name = "AerialwaysPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (sync, move_cabins).chain().after(TerrainSceneSystems),
        );
    }
}

#[derive(Default)]
struct Network {
    grid: Weak<RegionGrid>,
    center: DVec2,
    roots: BTreeMap<u32, Entity>,
    material: Option<Handle<StandardMaterial>>,
}

fn sync(
    mut commands: Commands,
    scene: Option<Res<TerrainScene>>,
    fly: FlyEye,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut network: Local<Network>,
) {
    let fly = fly.spot();
    let state = &mut *network;
    let current = scene
        .zip(fly)
        .filter(|(s, _)| s.grid.spec.snapshot.year() >= aerial::FIRST_YEAR);
    let Some((scene, fly)) = current else {
        for (_, e) in std::mem::take(&mut state.roots) {
            commands.entity(e).despawn();
        }
        state.grid = Weak::new();
        return;
    };
    let eye = fly.pos_m.xz();
    if !state.grid.ptr_eq(&Arc::downgrade(&scene.grid)) {
        for (_, e) in std::mem::take(&mut state.roots) {
            commands.entity(e).despawn();
        }
        state.grid = Arc::downgrade(&scene.grid);
    } else if state.center.distance(eye) < 400. {
        return;
    }
    state.center = eye;
    let year = scene.grid.spec.snapshot.year();
    let basis = scene.grid.spec.frame().basis();
    let mut old = std::mem::take(&mut state.roots);
    for line in lines().filter(|l| l.runs(year)) {
        let Some(points) = line.nearby(&basis, eye) else {
            continue;
        };
        if let Some(root) = old.remove(&line.id) {
            state.roots.insert(line.id, root);
            continue;
        }
        let origin = points[0];
        let fixed = model::build(line, &points, |q| {
            drawn_ground_m(&scene.grid, &scene.settings, q.x, q.y, 0).max(blended_surface_m(
                &scene.grid,
                q.x,
                q.y,
            ))
        });
        let material = state.material.get_or_insert_with(|| {
            materials.add(StandardMaterial {
                perceptual_roughness: 0.65,
                ..default()
            })
        });
        let mut root = commands.spawn((
            Mesh3d(meshes.add(fixed.mesh)),
            SurveyObstacles::new(fixed.solids),
            MeshMaterial3d(material.clone()),
            ScatterAnchor {
                local_m: DVec3::new(origin.x, 0., origin.y),
            },
            RenderLayers::layer(TERRAIN_LAYER),
        ));
        let cabin = model::cabin(line);
        let body = model::cabin_body(&cabin);
        let cabin = meshes.add(cabin);
        // An aerial tram's two big cabins hum and clatter at the towers; a gondola line's many
        // small ones are quieter each (the loudest few are heard).
        let voice = if line.tram {
            crate::audio::Voice::pitched(crate::audio::Cue::CableCar, 0.9)
        } else {
            crate::audio::Voice::pitched(crate::audio::Cue::CableCar, 1.15).at(-8.)
        };
        for car in Run::cars(fixed.wires, line) {
            root.with_child((
                Mesh3d(cabin.clone()),
                MeshMaterial3d(material.clone()),
                RenderLayers::layer(TERRAIN_LAYER),
                body.clone(),
                Spottable::new(
                    Find::aerialway(line.tram),
                    if line.tram { 6.0 } else { 2.5 },
                ),
                car,
                crate::audio::SoundLoop {
                    voice,
                    at_m: DVec3::INFINITY,
                },
                crate::audio::Carried,
            ));
        }
        state.roots.insert(line.id, root.id());
    }
    for (_, e) in old {
        commands.entity(e).despawn();
    }
}

fn move_cabins(time: Res<Time<Virtual>>, mut cars: Query<(&Cabin, &mut Transform)>) {
    for (car, mut pose) in &mut cars {
        *pose = car.pose(time.elapsed_secs_f64());
    }
}

#[cfg(test)]
mod tests;
