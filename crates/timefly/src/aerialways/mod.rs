//! Passenger ropeways. Keep a line together across camera moves so its paired runs,
//! support heights and cabin phase never change at a tile boundary.
mod model;
mod path;

use crate::{
    fly_camera::FlyState,
    scatter::ScatterAnchor,
    terrain::{TERRAIN_LAYER, TerrainScene, TerrainSceneSystems},
};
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
use timefly_core::deep_time::CalendarYear;
use timefly_core::{
    deep_time::PRESENT_YEAR_CE,
    geo::{geo_to_render, latlon_to_geo},
    region::frame::FrameBasis,
    terrain::{blended_surface_m, drawn_ground_m},
    worldgen::generate::RegionGrid,
};

pub struct AerialwaysPlugin;

impl Plugin for AerialwaysPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (sync, move_cabins).chain().after(TerrainSceneSystems),
        );
    }
}

const RANGE: f64 = 3200.;
const DATABASE: &[u8] = include_bytes!("../../../../data/aerialways/lines.bin");

#[derive(Clone, Copy)]
struct Line {
    id: u32,
    opened: u16,
    tram: bool,
    colour: [u8; 3],
    speed: f32,
    points: &'static [[u8; 9]],
}

// The embedded bake is validated in tests. Borrow the records directly, even on wasm.
fn lines() -> impl Iterator<Item = Line> {
    let mut data = DATABASE;
    std::iter::from_fn(move || {
        if data.is_empty() {
            return None;
        }
        let (header, rest) = data.split_at(12);
        let (points, next) = rest.split_at(9 * usize::from(header[11]));
        data = next;
        Some(Line {
            id: u32::from_le_bytes(header[..4].try_into().unwrap()),
            opened: u16::from_le_bytes(header[4..6].try_into().unwrap()),
            tram: header[6] != 0,
            colour: header[7..10].try_into().unwrap(),
            speed: f32::from(header[10]) / 10.,
            points: points.as_chunks::<9>().0,
        })
    })
}

impl Line {
    fn active(self, year: CalendarYear) -> bool {
        year == PRESENT_YEAR_CE || (self.opened != 0 && year >= i32::from(self.opened))
    }

    fn nearby(self, basis: &FrameBasis, eye: DVec2) -> Option<Vec<DVec2>> {
        let project = |p: &[u8; 9]| {
            let degrees = |b: &[u8]| f64::from(i32::from_le_bytes(b.try_into().unwrap())) * 1e-7;
            let dir = geo_to_render(latlon_to_geo(degrees(&p[..4]), degrees(&p[4..8])));
            basis.dir_to_local(dir).map(|(x, z)| DVec2::new(x, z))
        };
        // Longest path in this bake is under 14 km, including bends.
        if project(&self.points[0])?.distance(eye) > RANGE + 15000. {
            return None;
        }
        let points: Vec<_> = self.points.iter().map(project).collect::<Option<_>>()?;
        points
            .windows(2)
            .any(|p| {
                let d = p[1] - p[0];
                let t = ((eye - p[0]).dot(d) / d.length_squared()).clamp(0., 1.);
                (p[0] + d * t).distance_squared(eye) < RANGE * RANGE
            })
            .then_some(points)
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
    fly: Option<Res<FlyState>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut network: Local<Network>,
) {
    let state = &mut *network;
    let current = scene
        .zip(fly)
        .filter(|(s, _)| s.grid.spec.snapshot.calendar_year() >= 1912.);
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
    for line in lines().filter(|l| l.active(year)) {
        let Some(points) = line.nearby(&basis, eye) else {
            continue;
        };
        if let Some(root) = old.remove(&line.id) {
            state.roots.insert(line.id, root);
            continue;
        }
        let origin = points[0];
        let (fixed, run) = model::build(line, &points, |q| {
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
            Mesh3d(meshes.add(fixed)),
            MeshMaterial3d(material.clone()),
            ScatterAnchor {
                local_m: DVec3::new(origin.x, 0., origin.y),
            },
            RenderLayers::layer(TERRAIN_LAYER),
        ));
        let cabin = meshes.add(model::cabin(line));
        // An aerial tram's two big cabins hum and clatter at the towers; a gondola line's many
        // small ones are quieter each (the loudest few are heard).
        let voice = if line.tram {
            crate::audio::Voice::pitched(crate::audio::Cue::CableCar, 0.9)
        } else {
            crate::audio::Voice::pitched(crate::audio::Cue::CableCar, 1.15).at(-8.)
        };
        for car in Run::cars(run, line) {
            root.with_child((
                Mesh3d(cabin.clone()),
                MeshMaterial3d(material.clone()),
                RenderLayers::layer(TERRAIN_LAYER),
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
