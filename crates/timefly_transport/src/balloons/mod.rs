//! Balloons over the places they flew, in their years
//! ([`timefly_core::aviation::balloons`]). Each drifts round its box by the clock, a
//! hot-air balloon's burner roaring in bursts.
mod model;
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
    aviation::balloons::{Balloon, BalloonClass, balloons},
    discoveries::Find,
    region::grid::RegionGrid,
    terrain::{blended_surface_m, curvature_drop_m},
};

pub struct BalloonsPlugin;

impl Plugin for BalloonsPlugin {
    #[tracing::instrument(name = "BalloonsPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.add_systems(Update, sync.after(TerrainSceneSystems));
    }
}

/// A balloon is drawn out to this many of its heights (a few pixels).
const DRAWN_HEIGHTS: f64 = 320.;

fn drawn_within_m(class: BalloonClass) -> f64 {
    f64::from(model::Shape::of(class).height()) * DRAWN_HEIGHTS
}

/// The share of the light on the envelope that passes through its thin nylon.
const CLOTH_TRANSMISSION: f32 = 0.45;

/// The burner's roar: a fumarole's hiss, pitched up.
const BURNER: Voice = Voice::pitched(Cue::Fumarole, 1.45).at(-3.);

/// The burner's flame, shown while it burns.
#[derive(Component)]
struct Flame;

/// One balloon up in the region.
struct Aloft {
    balloon: Balloon,
    top_ground_m: f64,
    /// The balloon and its flame, if it has one, while drawn.
    drawn: Option<(Entity, Option<Entity>)>,
}

#[derive(Default)]
struct Fleet {
    grid: Weak<RegionGrid>,
    aloft: Vec<Aloft>,
    models: HashMap<(BalloonClass, usize), Handle<Mesh>>,
    flames: HashMap<BalloonClass, Handle<Mesh>>,
    cloth: Option<Handle<StandardMaterial>>,
    fire: Option<Handle<StandardMaterial>>,
}

fn sync(
    mut commands: Commands,
    (scene, fly): (Option<Res<TerrainScene>>, FlyEye),
    time: Res<Time<Virtual>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut flames: Query<&mut Visibility, With<Flame>>,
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
    let now = time.elapsed_secs_f64();
    let mut aloft = std::mem::take(&mut fleet.aloft);
    for a in &mut aloft {
        let mut at = a.balloon.position(now, a.top_ground_m);
        let away = at.xz().distance(fly.pos_m.xz());
        let class = a.balloon.site.class;
        if away > drawn_within_m(class) {
            if let Some((balloon, _)) = a.drawn.take() {
                commands.entity(balloon).despawn();
            }
            continue;
        }
        // The model hangs from its widest ring; the core gives the basket's floor.
        at.y -= curvature_drop_m(away) + f64::from(model::Shape::of(class).floor_y());
        let (balloon, flame) = *a.drawn.get_or_insert_with(|| {
            fleet.launch(&a.balloon, &mut commands, &mut meshes, &mut materials)
        });
        commands.entity(balloon).insert((
            ScatterAnchor { local_m: at },
            Transform::from_rotation(Quat::from_rotation_y(a.balloon.yaw(now) as f32)),
        ));
        if let Some(mut shown) = flame.and_then(|flame| flames.get_mut(flame).ok()) {
            shown.set_if_neq(lit(&a.balloon, now));
        }
    }
    fleet.aloft = aloft;
}

fn lit(balloon: &Balloon, now: f64) -> Visibility {
    if balloon.burning(now) {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}

impl Fleet {
    /// Forgets the balloons drawn and takes those of `scene`'s region, if any.
    fn enter(&mut self, scene: Option<&TerrainScene>, commands: &mut Commands) {
        for (balloon, _) in self.aloft.drain(..).filter_map(|a| a.drawn) {
            commands.entity(balloon).despawn();
        }
        self.grid = Weak::new();
        let Some(scene) = scene else {
            self.models.clear();
            self.flames.clear();
            self.cloth = None;
            self.fire = None;
            return;
        };
        self.grid = Arc::downgrade(&scene.grid);
        self.aloft = balloons(&scene.grid.spec)
            .into_iter()
            .map(|balloon| Aloft {
                top_ground_m: balloon
                    .top_ground_m(|p| f64::from(blended_surface_m(&scene.grid, p.x, p.y))),
                balloon,
                drawn: None,
            })
            .collect();
        let aloft = &self.aloft;
        self.models.retain(|&(class, look), _| {
            aloft.iter().any(|a| {
                a.balloon.site.class == class
                    && a.balloon.look as usize % model::looks(class).len() == look
            })
        });
        self.flames
            .retain(|&class, _| aloft.iter().any(|a| a.balloon.site.class == class));
    }

    /// A new balloon with what the fly can hit, and its flame if it has a burner. Gives the
    /// entities.
    fn launch(
        &mut self,
        balloon: &Balloon,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
    ) -> (Entity, Option<Entity>) {
        let class = balloon.site.class;
        let look = balloon.look as usize % model::looks(class).len();
        let mesh = self
            .models
            .entry((class, look))
            .or_insert_with(|| meshes.add(model::balloon(class, look)))
            .clone();
        let cloth = self.cloth.get_or_insert_with(|| {
            materials.add(StandardMaterial {
                perceptual_roughness: 0.75,
                double_sided: true,
                cull_mode: None,
                // The sun shines through the cloth, so the far side glows in its own colours.
                diffuse_transmission: CLOTH_TRANSMISSION,
                emissive: shade_floor_emissive(Color::srgb(0.24, 0.23, 0.21)),
                ..default()
            })
        });
        let (envelope, (basket, basket_half)) = model::solids(class);
        let layer = RenderLayers::layer(TERRAIN_LAYER);
        let height = model::Shape::of(class).height();
        let ship = commands
            .spawn((
                Mesh3d(mesh),
                MeshMaterial3d(cloth.clone()),
                layer.clone(),
                Spottable::flat(Find::balloon(class.is_gas()), height),
                Body::boxes(envelope),
            ))
            .with_child((
                Transform::from_translation(basket),
                Visibility::default(),
                Body::boxes([basket_half]),
            ))
            .id();
        if class.is_gas() {
            return (ship, None);
        }
        let flame = self
            .flames
            .entry(class)
            .or_insert_with(|| meshes.add(model::flame(class)))
            .clone();
        let fire = self.fire.get_or_insert_with(|| {
            materials.add(StandardMaterial {
                unlit: true,
                ..default()
            })
        });
        let flame = commands
            .spawn((
                Flame,
                Mesh3d(flame),
                MeshMaterial3d(fire.clone()),
                layer,
                Visibility::Hidden,
                SoundLoop {
                    voice: BURNER,
                    at_m: DVec3::INFINITY,
                },
                Carried,
                ChildOf(ship),
            ))
            .id();
        (ship, Some(flame))
    }
}
