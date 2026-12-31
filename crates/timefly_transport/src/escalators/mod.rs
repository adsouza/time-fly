//! Outdoor escalators: each mapped one near the fly is fitted to the ground, and its steps move.
mod model;

use crate::application::flight::FlyEye;
use crate::scatter::ScatterAnchor;
use crate::scene::TERRAIN_LAYER;
use crate::scene::obstacles::SurveyObstacles;
use crate::spotting::Spottable;
use crate::terrain::{TerrainScene, TerrainSceneSystems};
use bevy::{
    camera::visibility::RenderLayers,
    light::NotShadowCaster,
    math::{DVec2, DVec3},
    prelude::*,
};
use std::{
    collections::BTreeMap,
    sync::{Arc, Weak},
};
use timefly_core::{
    discoveries::Find,
    region::grid::RegionGrid,
    settlement::city::{in_building_window, street_detail::KERB_M},
    terrain::{LodSettings, water_stands_over},
    transport::escalator,
};
use timefly_settlement::roads::paved_m;

/// How fast the steps move (m/s along the flight): the usual speed of a public escalator.
const SPEED_M_S: f64 = 0.5;

pub struct EscalatorsPlugin;

impl Plugin for EscalatorsPlugin {
    #[tracing::instrument(name = "EscalatorsPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (sync, move_steps).chain().after(TerrainSceneSystems),
        );
    }
}

/// A flight's steps on the move. Each takes the place of the next, so the whole flight slides
/// one step's length and starts again.
#[derive(Component, Clone, Copy)]
struct Moving {
    from: Vec3,
    pitch: Vec3,
    down: bool,
}

impl Moving {
    fn at(self, seconds: f64) -> Vec3 {
        let on = (seconds * SPEED_M_S / f64::from(self.pitch.length())).fract() as f32;
        self.from + self.pitch * if self.down { 1. - on } else { on }
    }
}

#[derive(Default)]
struct Drawn {
    grid: Weak<RegionGrid>,
    center: DVec2,
    /// Each escalator's flights, by its id.
    flights: BTreeMap<u32, Vec<Entity>>,
    /// Painted metal, and glass.
    materials: Option<[Handle<StandardMaterial>; 2]>,
}

impl Drawn {
    fn clear(&mut self, commands: &mut Commands) {
        for e in std::mem::take(&mut self.flights).into_values().flatten() {
            commands.entity(e).despawn();
        }
        self.grid = Weak::new();
    }
}

fn finishes(materials: &mut Assets<StandardMaterial>) -> [Handle<StandardMaterial>; 2] {
    [
        materials.add(StandardMaterial {
            perceptual_roughness: 0.55,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::WHITE.with_alpha(0.3),
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 0.15,
            ..default()
        }),
    ]
}

/// The height a pavement has at `q`, over the drawn ground: beside a street the escalator stands
/// on one, or the paving would cover its steps (Santander, 2026-12-28). Ground under water is as
/// good as a cliff: nothing stands there.
fn footing(grid: &RegionGrid, settings: &LodSettings, q: DVec2) -> f32 {
    if water_stands_over(grid, q.x, q.y, 0.) {
        f32::INFINITY
    } else {
        paved_m(grid, settings, q) + KERB_M as f32
    }
}

fn sync(
    mut commands: Commands,
    scene: Option<Res<TerrainScene>>,
    fly: FlyEye,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut drawn: Local<Drawn>,
) {
    let current = scene
        .zip(fly.spot())
        .filter(|(s, _)| s.grid.spec.snapshot.year() >= escalator::FIRST_YEAR);
    let Some((scene, fly)) = current else {
        drawn.clear(&mut commands);
        return;
    };
    let eye = fly.pos_m.xz();
    if !drawn.grid.ptr_eq(&Arc::downgrade(&scene.grid)) {
        drawn.clear(&mut commands);
        drawn.grid = Arc::downgrade(&scene.grid);
    } else if drawn.center.distance(eye) < 300. {
        return;
    }
    drawn.center = eye;
    let year = scene.grid.spec.snapshot.year();
    let basis = scene.grid.spec.frame().basis();
    let mut old = std::mem::take(&mut drawn.flights);
    let ground = |q| footing(&scene.grid, &scene.settings, q);
    for e in escalator::running(year, in_building_window) {
        let Some(flights) = e.flights(&basis, eye, escalator::RANGE) else {
            continue;
        };
        if let Some(kept) = old.remove(&e.id) {
            drawn.flights.insert(e.id, kept);
            continue;
        }
        let mut entities = Vec::new();
        for [foot, top] in flights {
            let Some(built) = model::build(foot, top, e.roof, ground) else {
                continue;
            };
            let [metal, glass] = drawn
                .materials
                .get_or_insert_with(|| finishes(&mut materials))
                .clone();
            let layer = RenderLayers::layer(TERRAIN_LAYER);
            let moving = Moving {
                from: built.steps.from,
                pitch: built.steps.pitch,
                down: e.down,
            };
            let mut root = commands.spawn((
                Mesh3d(meshes.add(built.frame)),
                SurveyObstacles::new(built.solids),
                MeshMaterial3d(metal.clone()),
                ScatterAnchor {
                    local_m: DVec3::new(foot.x, 0., foot.y),
                },
                layer.clone(),
            ));
            root.with_child((
                Mesh3d(meshes.add(built.glass)),
                MeshMaterial3d(glass),
                NotShadowCaster,
                layer.clone(),
            ));
            root.with_child((
                Mesh3d(meshes.add(built.steps.mesh)),
                MeshMaterial3d(metal),
                Transform::from_translation(moving.from),
                NotShadowCaster,
                layer,
                Spottable::new(Find::escalator(), 3.),
                moving,
            ));
            entities.push(root.id());
        }
        drawn.flights.insert(e.id, entities);
    }
    for e in old.into_values().flatten() {
        commands.entity(e).despawn();
    }
}

fn move_steps(time: Res<Time<Virtual>>, mut steps: Query<(&Moving, &mut Transform)>) {
    for (moving, mut pose) in &mut steps {
        pose.translation = moving.at(time.elapsed_secs_f64());
    }
}

#[cfg(test)]
mod tests;
