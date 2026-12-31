//! What the fly sees (the region's half): says when an animal, a vehicle on the move, a natural
//! phenomenon or a landmark counts as seen ([`Sighted`]), for the tally
//! ([`crate::discoveries`]).
//!
//! - **Gather:** each feature marks what it draws, where it draws it: [`Spottable`] on the
//!   entity of one thing, [`Sights`] for things drawn many to an entity. The landmarks say
//!   which of them the fly is at ([`AtLandmarks`]).
//! - **Decide** ([`look`], [`LOOKS_PER_S`] times a second): a marked thing is seen when it is
//!   drawn, inside the picture, near enough to recognise ([`recognised_within_m`]) and not
//!   behind the ground ([`hidden_by_ground`]); a landmark, a named volcano or a canyon when the
//!   fly is at it. [`Encounters`] turns glimpses into sightings.
//! - **Apply:** one [`Sighted`] for each new sighting.
//!
//! Under the water only what is in it counts, no farther than the murk lets the nymph see.
//! Over the globe, and behind a transition's cloud, nothing is seen.

use std::collections::HashSet;

use bevy::camera::visibility::VisibilityRange;
use bevy::ecs::system::SystemParam;
use bevy::math::DVec3;
use bevy::prelude::*;
use bevy::transform::TransformSystems;
use timefly_core::deep_time::YearsBp;
use timefly_core::discoveries::watch::{Encounters, Moment, hidden_by_ground, recognised_within_m};
use timefly_core::discoveries::{Find, natural_landmarks};
use timefly_core::geo::{geo_to_render, latlon_to_geo};
use timefly_core::terrain::drawn_ground_m;

use crate::application::dive::DiveState;
use crate::application::flight::FlyEye;
use crate::application::position::{FlyPlace, Place, ShotWorld};
use crate::application::view::{CloudDensity, DrawnRegion};
use crate::diagnostics::session::UtcTime;
use crate::discoveries::Sighted;
use crate::render_origin::RenderOrigin;

/// How often (times a second) the fly takes stock of what is in view.
const LOOKS_PER_S: f64 = 4.0;
/// How far from the picture's middle a thing may be, as a share of the way to its edge.
const IN_PICTURE: f32 = 0.92;
/// Nothing is seen through a cloud denser than this.
const CLOUDED: f32 = 0.5;
/// The fly is at a volcano or down in a canyon while no higher over the ground than this (m).
const OVER_LAND_M: f64 = 1_500.0;

/// One thing to see, where its entity is drawn. A thing on the move counts only while its
/// entity has this.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Spottable {
    pub find: Find,
    /// Its length or height (m), whichever is more: what it is recognised by.
    size_m: f32,
    /// How far over the entity's origin (m) to look for it.
    rise_m: f32,
}

impl Spottable {
    /// A thing whose origin is at its foot.
    pub fn new(find: Find, size_m: f32) -> Spottable {
        Spottable {
            find,
            size_m,
            rise_m: 0.3 * size_m,
        }
    }

    /// A thing that lies in its origin's plane: a lava lake.
    pub fn flat(find: Find, size_m: f32) -> Spottable {
        Spottable {
            find,
            size_m,
            rise_m: 0.5,
        }
    }
}

/// One of many things an entity draws, at a region-local point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sight {
    pub find: Find,
    pub at_m: DVec3,
    pub size_m: f32,
}

/// The things an entity draws many of.
#[derive(Component, Clone, Debug, Default, PartialEq)]
pub struct Sights(pub Vec<Sight>);

/// The landmarks the fly is at this frame, and whether it is inside. Written by the landmarks.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct AtLandmarks(pub Vec<(Find, bool)>);

pub struct SpottingPlugin;

impl Plugin for SpottingPlugin {
    #[tracing::instrument(name = "SpottingPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.init_resource::<AtLandmarks>()
            .add_systems(PostUpdate, look.after(TransformSystems::Propagate));
    }
}

/// The picture on screen: the region drawn, its camera and what stands in it.
#[derive(SystemParam)]
struct Picture<'w, 's> {
    region: Option<Res<'w, DrawnRegion>>,
    cloud: Option<Res<'w, CloudDensity>>,
    origin: Option<Res<'w, RenderOrigin>>,
    dive: Option<Res<'w, DiveState>>,
    cameras: Query<'w, 's, (&'static Camera, &'static GlobalTransform)>,
    things: Query<
        'w,
        's,
        (
            &'static Spottable,
            &'static GlobalTransform,
            &'static InheritedVisibility,
            Option<&'static VisibilityRange>,
        ),
    >,
    sights: Query<'w, 's, (&'static Sights, &'static InheritedVisibility)>,
}

impl Picture<'_, '_> {
    /// Everything recognised in the picture.
    fn recognised(&self) -> HashSet<Find> {
        let mut seen = HashSet::new();
        let Some(region) = self.region.as_deref() else {
            return seen;
        };
        if self.cloud.as_deref().is_some_and(|c| c.0 > CLOUDED) {
            return seen;
        }
        let Ok((camera, view)) = self.cameras.get(region.camera) else {
            return seen;
        };
        let origin = self.origin.as_deref().copied().unwrap_or_default();
        let eye = view.translation();
        let eye_m = origin.to_local(eye);
        let ground = |x, z| f64::from(drawn_ground_m(&region.grid, &region.settings, x, z, 0));
        let water = self.dive.as_deref().and_then(DiveState::view);
        let mut look_at = |find: Find, at: Vec3, within_m: f32| {
            let within_m = match water {
                Some(w) if origin.to_local(at).y > w.level_m => return,
                Some(w) => within_m.min(w.murk.sight_m as f32),
                None => within_m,
            };
            let seen_before = seen.contains(&find);
            if seen_before || eye.distance_squared(at) > within_m * within_m {
                return;
            }
            let in_picture = camera
                .world_to_ndc(view, at)
                .is_some_and(|ndc| ndc.z > 0.0 && ndc.xy().abs().max_element() < IN_PICTURE);
            if in_picture && !hidden_by_ground(eye_m, origin.to_local(at), ground) {
                seen.insert(find);
            }
        };
        let known = |size_m: f32| recognised_within_m(f64::from(size_m)) as f32;
        for (thing, place, visible, drawn) in &self.things {
            if visible.get() {
                // Not past where it has begun to fade out.
                let drawn_m = drawn.map_or(f32::INFINITY, |r| r.end_margin.start);
                let at = place.translation() + Vec3::Y * thing.rise_m;
                look_at(thing.find, at, known(thing.size_m).min(drawn_m));
            }
        }
        for (sights, visible) in &self.sights {
            for s in sights.0.iter().filter(|_| visible.get()) {
                let at = origin.to_render(s.at_m) + Vec3::Y * 0.3 * s.size_m;
                look_at(s.find, at, known(s.size_m));
            }
        }
        seen
    }

    /// How high (m) the region-local point `p` is over the drawn ground.
    fn over_ground_m(&self, p: DVec3) -> f64 {
        self.region.as_deref().map_or(f64::INFINITY, |r| {
            p.y - f64::from(drawn_ground_m(&r.grid, &r.settings, p.x, p.z, 0))
        })
    }
}

/// What the fly has in view, and what it has seen of late.
#[derive(Default)]
struct Watch {
    encounters: Encounters,
    next_s: f64,
}

/// Takes stock of what is in view, and says what is newly seen.
fn look(
    time: Res<Time<Virtual>>,
    picture: Picture,
    place: Res<FlyPlace>,
    fly: FlyEye,
    at: Res<AtLandmarks>,
    mut watch: Local<Watch>,
    mut sighted: MessageWriter<Sighted>,
) {
    let now_s = time.elapsed_secs_f64();
    let here = place.0.filter(|p| p.world == ShotWorld::Region);
    let (Some(here), Some(fly)) = (here, fly.spot()) else {
        return;
    };
    if now_s < watch.next_s {
        return;
    }
    watch.next_s = now_s + 1.0 / LOOKS_PER_S;
    let moment = moment(&here, now_s);
    let mut glimpses: Vec<(Find, bool)> = at.0.clone();
    if picture.over_ground_m(fly.pos_m) < OVER_LAND_M {
        let dir = geo_to_render(latlon_to_geo(here.lat_deg, here.lon_deg));
        glimpses.extend(natural_landmarks(dir, moment.age).map(|find| (find, false)));
    }
    glimpses.extend(picture.recognised().into_iter().map(|find| (find, false)));
    // In the catalogue's order, so the record of a moment does not depend on the hash.
    glimpses.sort_unstable();
    for (find, entered) in glimpses {
        if let Some(sighting) = watch.encounters.note(find, entered, &moment) {
            sighted.write(Sighted(sighting));
        }
    }
}

fn moment(here: &Place, now_s: f64) -> Moment {
    let utc = UtcTime::from_unix_millis(crate::diagnostics::now_unix_millis());
    Moment {
        now_s,
        utc: utc.rfc3339(),
        lat_deg: here.lat_deg,
        lon_deg: here.lon_deg,
        altitude_m: here.altitude_m,
        age: YearsBp(here.era_years),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::camera::{CameraProjection, ComputedCameraValues};
    use bevy::time::TimeUpdateStrategy;
    use std::sync::Arc;
    use std::time::Duration;
    use timefly_core::fauna::Creature;
    use timefly_core::fauna::modern::Animal;
    use timefly_core::region::biome::BiomeClass;
    use timefly_core::region::grid::{Field, RegionGrid, RegionSpec};
    use timefly_core::region::{APRON_SIZE_M, REGION_SIZE_M};
    use timefly_core::terrain::LodSettings;
    use timefly_core::vegetation::continent::Continent;

    use crate::application::dive::WaterHere;
    use crate::application::flight::FlyState;

    /// A flat plain 60 m up, the fly and the camera 20 m over its middle, looking north.
    fn app() -> App {
        let field = |res: u32, size_m: f64| {
            let n = (res * res) as usize;
            let biome = [BiomeClass::HotDesert as u8, 0, 0, 0];
            let mut f = Field::dry(res, size_m, vec![60.0; n], vec![biome; n]);
            for e in f.ecology_mut().iter_mut() {
                *e = [0, Continent::Africa as u8, 60, 255];
            }
            f
        };
        let centre = geo_to_render(latlon_to_geo(-2.3, 34.8));
        let grid = RegionGrid {
            spec: RegionSpec {
                inner_res: 129,
                apron_res: 65,
                ..RegionSpec::new(centre, YearsBp(0.0), 1)
            },
            inner: field(129, REGION_SIZE_M),
            apron: field(65, APRON_SIZE_M),
            boulders: Vec::new(),
        };
        let eye = Vec3::new(0.0, 80.0, 0.0);
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                250,
            )))
            .add_message::<Sighted>()
            .insert_resource(FlyState {
                pos_m: eye.as_dvec3(),
                ..default()
            })
            .insert_resource(FlyPlace(Some(Place {
                world: ShotWorld::Region,
                lat_deg: -2.3,
                lon_deg: 34.8,
                altitude_m: 80.0,
                heading_deg: 0.0,
                look_pitch_deg: 0.0,
                era_years: 0.0,
            })))
            .add_plugins(SpottingPlugin);
        let clip_from_view = PerspectiveProjection {
            aspect_ratio: 1.6,
            ..default()
        }
        .get_clip_from_view();
        let camera = app
            .world_mut()
            .spawn((
                Camera {
                    computed: ComputedCameraValues {
                        clip_from_view,
                        ..default()
                    },
                    ..default()
                },
                GlobalTransform::from(Transform::from_translation(eye)),
            ))
            .id();
        app.insert_resource(DrawnRegion {
            grid: Arc::new(grid),
            camera,
            settings: LodSettings::region(),
            holds_cloud: false,
        });
        app
    }

    fn animal(animal: Animal) -> Find {
        Find::creature(Creature::Living(animal))
    }

    fn put(app: &mut App, find: Find, at: Vec3) -> Entity {
        app.world_mut()
            .spawn((
                Spottable::new(find, 2.5),
                GlobalTransform::from(Transform::from_translation(at)),
                InheritedVisibility::VISIBLE,
            ))
            .id()
    }

    /// The ids seen over the next `frames` frames.
    fn seen(app: &mut App, frames: u32) -> Vec<String> {
        let mut ids = Vec::new();
        for _ in 0..frames {
            app.update();
            let mut messages = app.world_mut().resource_mut::<Messages<Sighted>>();
            ids.extend(messages.drain().map(|s| s.0.find));
        }
        ids
    }

    #[test]
    fn a_thing_counts_once_near_and_in_the_picture() {
        let mut app = app();
        let lion = put(&mut app, animal(Animal::Lion), Vec3::new(5.0, 60.0, -80.0));
        // Too far to know, behind the camera, and not drawn.
        put(
            &mut app,
            animal(Animal::Zebra),
            Vec3::new(0.0, 60.0, -400.0),
        );
        put(
            &mut app,
            animal(Animal::Giraffe),
            Vec3::new(0.0, 60.0, 80.0),
        );
        let hidden = put(&mut app, animal(Animal::Moose), Vec3::new(9.0, 60.0, -80.0));
        app.world_mut()
            .entity_mut(hidden)
            .insert(InheritedVisibility::HIDDEN);
        assert_eq!(seen(&mut app, 4), ["animal/lion"]);
        // Nearer, the zebra is known too; the lion is the same encounter.
        app.world_mut().despawn(lion);
        put(&mut app, animal(Animal::Zebra), Vec3::new(0.0, 60.0, -90.0));
        assert_eq!(seen(&mut app, 4), ["animal/zebra"]);
    }

    #[test]
    fn a_landmark_the_fly_is_at_and_one_of_many_drawn_things_count_too() {
        let mut app = app();
        let taj = Find::by_id("landmark/taj-mahal").unwrap();
        app.world_mut().resource_mut::<AtLandmarks>().0 = vec![(taj, false)];
        app.world_mut().spawn((
            Sights(vec![Sight {
                find: Find::scorpion(),
                at_m: DVec3::new(0.0, 60.0, -60.0),
                size_m: 1.5,
            }]),
            InheritedVisibility::VISIBLE,
        ));
        assert_eq!(seen(&mut app, 4), ["animal/scorpion", "landmark/taj-mahal"]);
        app.world_mut().resource_mut::<AtLandmarks>().0 = vec![(taj, true)];
        assert_eq!(seen(&mut app, 4), ["landmark/taj-mahal"], "gone inside");
    }

    #[test]
    fn under_the_water_only_what_the_murk_lets_through_counts() {
        use timefly_core::flight::dive::Dive;
        use timefly_core::water::{Column, Water};
        let mut app = app();
        // The eye is 2 m down in a lake, where one sees 12 m.
        let lake = Column {
            bed_m: 60.0,
            level_m: 82.0,
        };
        app.insert_resource(DiveState {
            dive: Dive::Under { held_s: 0.0 },
            water: Some(WaterHere::new(lake, Water::Lake, 80.0)),
            ..default()
        });
        put(&mut app, animal(Animal::Moose), Vec3::new(0.0, 80.0, -30.0));
        put(&mut app, animal(Animal::Zebra), Vec3::new(0.0, 82.5, -11.0));
        assert!(
            seen(&mut app, 4).is_empty(),
            "past the murk, and on the bank"
        );
        put(&mut app, animal(Animal::Lion), Vec3::new(0.0, 79.0, -10.0));
        assert_eq!(seen(&mut app, 4), ["animal/lion"]);
    }

    #[test]
    fn nothing_is_seen_over_the_globe_or_through_a_cloud() {
        let mut app = app();
        put(&mut app, animal(Animal::Lion), Vec3::new(5.0, 60.0, -80.0));
        app.insert_resource(CloudDensity(0.9));
        assert!(seen(&mut app, 4).is_empty());
        app.insert_resource(CloudDensity(0.0));
        let mut place = app.world_mut().resource_mut::<FlyPlace>();
        place.0.as_mut().unwrap().world = ShotWorld::Globe;
        assert!(seen(&mut app, 4).is_empty());
        app.world_mut()
            .resource_mut::<FlyPlace>()
            .0
            .as_mut()
            .unwrap()
            .world = ShotWorld::Region;
        assert_eq!(seen(&mut app, 4), ["animal/lion"]);
    }
}
