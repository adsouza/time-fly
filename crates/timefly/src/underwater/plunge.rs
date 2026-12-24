//! Which painted canal the fly in the air is shown it can dive into
//! ([`timefly_core::flight::plunge`]). `landmarks::eyes` draws the sign, a blue eye over a bouncing
//! arrow that points down at the water. And the tiny ships that float over the famous wrecks
//! ([`timefly_core::landmarks::wrecks`]).

use bevy::math::{DVec2, DVec3, Vec3Swizzles};
use bevy::prelude::*;

use timefly_core::flight::plunge::{seek, strength};
use timefly_core::landmarks::wrecks::{lying, place as wreck_place};
use timefly_core::region::grid::RegionSpec;
use timefly_core::terrain::curvature_drop_m;
use timefly_landmarks::beckon::Sign;

use crate::application::dive::{DiveState, Waters};
use crate::application::flight::FlyEye;
use crate::application::view::{Canals, DrawnRegion};
use crate::landmarks::eyes::{Beckon, WaterBeckon, WreckBeckons};
use crate::scene::RegionCamera;

/// It looks for its place this often (s).
const LOOK_S: f32 = 0.2;

/// Where the sign stands: in the region, and the water's level (m) there.
#[derive(Default)]
pub(super) struct Shown {
    at: Option<(DVec2, f64)>,
    looked_s: f32,
}

/// The place for the sign over a canal near the fly at `fly`, which looks along `forward`, and
/// the water's level (m) there.
fn place(
    waters: &Waters,
    (fly, forward): (DVec3, DVec2),
    held: Option<DVec2>,
) -> Option<(DVec2, f64)> {
    let high_m = fly.y - waters.ground_m(fly.xz());
    let at = seek(fly.xz(), forward, high_m, held, |p| {
        let (place, _) = waters.channel(p)?;
        let deep = waters.column(p).is_some_and(|c| c.divable());
        deep.then_some(place.inside_m)
    })?;
    Some((at, waters.column(at)?.level_m))
}

/// Puts the sign over the canal ahead while the fly is in the air near one it can dive into.
pub(super) fn show_canal(
    time: Res<Time>,
    dive: Res<DiveState>,
    fly: FlyEye,
    (region, canals): (Option<Res<DrawnRegion>>, Option<Res<Canals>>),
    eyes: Query<&Transform, With<RegionCamera>>,
    mut shown: Local<Shown>,
    sign: Option<ResMut<WaterBeckon>>,
) {
    let Some(mut sign) = sign else {
        return;
    };
    let there = region.zip(canals).filter(|(_, c)| !c.channels.is_empty());
    let looking = fly.spot().zip(eyes.single().ok()).zip(there);
    let Some(((spot, eye), (region, canals))) = looking.filter(|_| !dive.holds_navigation()) else {
        *shown = Shown::default();
        if sign.0.is_some() {
            sign.0 = None;
        }
        return;
    };
    shown.looked_s += time.delta_secs();
    if shown.looked_s >= LOOK_S {
        shown.looked_s = 0.0;
        let waters = Waters::new(&region.grid, None, spot.pos_m.xz()).with_canals(Some(&canals));
        let ahead = eye.forward().xz().normalize_or(Vec2::NEG_Y).as_dvec2();
        shown.at = place(&waters, (spot.pos_m, ahead), shown.at.map(|(at, _)| at));
    }
    sign.0 = shown.at.and_then(|(at, level_m)| {
        let away_m = at.distance(spot.pos_m.xz());
        let shows = strength(away_m, spot.pos_m.y - level_m) as f32;
        (shows > 0.0).then(|| Beckon {
            at: DVec3::new(at.x, level_m, at.y),
            shows,
            arrow: shows,
            sign: Sign::Water,
        })
    });
}

/// Its arrow bounces over a wreck's ship once the fly is within this distance (m).
const WRECK_ARROW_M: [f32; 2] = [2_500.0, 1_500.0];

/// Floats a ship over each famous wreck of the region, for the fly to see from any height.
pub(super) fn show_wrecks(
    fly: FlyEye,
    region: Option<Res<DrawnRegion>>,
    mut held: Local<Option<(RegionSpec, Vec<DVec3>)>>,
    signs: Option<ResMut<WreckBeckons>>,
) {
    let Some(mut signs) = signs else {
        return;
    };
    let Some((spot, region)) = fly.spot().zip(region) else {
        *held = None;
        if !signs.0.is_empty() {
            signs.0.clear();
        }
        return;
    };
    let spec = region.grid.spec;
    if held.as_ref().is_none_or(|(of, _)| *of != spec) {
        let floats = lying(spec.snapshot).filter_map(|(wreck, _)| {
            let at = wreck_place(wreck, &spec)?;
            let level_m = Waters::new(&region.grid, None, at).column(at)?.level_m;
            Some(DVec3::new(at.x, level_m, at.y))
        });
        *held = Some((spec, floats.collect()));
    }
    let floats = held.iter().flat_map(|(_, floats)| floats);
    let now = floats.map(|&at| {
        let away = at - spot.pos_m;
        let t = away.length() as f32;
        // The Earth curves away under it.
        let drop_m = curvature_drop_m(away.xz().length());
        Beckon {
            at: at - DVec3::Y * drop_m,
            shows: 1.0,
            arrow: 1.0 - smoothstep(WRECK_ARROW_M[1], WRECK_ARROW_M[0], t),
            sign: Sign::Wreck,
        }
    });
    signs.0 = now.collect();
}

fn smoothstep(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;
    use timefly_core::flight::dive::Dive;
    use timefly_core::landmarks::canals::{State, for_region, shipped_courses};
    use timefly_core::region::frame::RegionFrame;
    use timefly_core::terrain::LodSettings;

    use super::*;
    use crate::application::flight::FlyState;
    use crate::region::ActiveRegion;
    use crate::region::canals::trace_channels;
    use crate::terrain::tests::scene::region;

    #[test]
    fn a_blue_eye_stands_over_amsterdams_canal_while_the_fly_is_near() {
        let grid = region(52.3745, 4.8845, 2026, |_, _| 1.0);
        let pieces = for_region(shipped_courses(), &grid.spec);
        let canal = pieces.iter().find(|p| p.look.state == State::Water);
        let points = &canal.expect("Amsterdam has canals").points;
        let over = points[points.len() / 2];

        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                250,
            )))
            .init_resource::<WaterBeckon>()
            .init_resource::<DiveState>()
            .init_resource::<Canals>()
            .add_systems(Update, (trace_channels, show_canal).chain());
        let camera = app
            .world_mut()
            .spawn((RegionCamera, Transform::default()))
            .id();
        app.insert_resource(ActiveRegion {
            frame: RegionFrame {
                center: grid.spec.center,
            },
            grid: grid.clone(),
        })
        .insert_resource(DrawnRegion {
            grid: grid.clone(),
            camera,
            settings: LodSettings::region(),
            holds_cloud: false,
        });
        let mut sign = |high_m: f64, dive: Dive| {
            let pos_m = DVec3::new(over.x, high_m, over.y);
            app.insert_resource(FlyState {
                pos_m,
                ..FlyState::default()
            })
            .insert_resource(DiveState { dive, ..default() });
            for _ in 0..3 {
                app.update();
            }
            app.world().resource::<WaterBeckon>().0
        };

        let shown = sign(12.0, Dive::default()).expect("a sign over the canal");
        assert_eq!((shown.sign, shown.at.y), (Sign::Water, 1.0));
        assert_eq!((shown.shows, shown.arrow), (1.0, 1.0));
        assert!(shown.at.xz().distance(over) < 60.0, "{shown:?}");
        let mut world = World::new();
        world.insert_resource(ActiveRegion {
            frame: RegionFrame {
                center: grid.spec.center,
            },
            grid: grid.clone(),
        });
        world.init_resource::<Canals>();
        bevy::ecs::system::RunSystemOnce::run_system_once(&mut world, trace_channels).unwrap();
        let waters = Waters::new(&grid, None, over).with_canals(world.get_resource::<Canals>());
        assert!(waters.column(shown.at.xz()).unwrap().divable());

        assert_eq!(sign(300.0, Dive::default()), None, "too high to matter");
        assert_eq!(sign(12.0, Dive::Under { held_s: 0.0 }), None);
        assert!(sign(12.0, Dive::default()).is_some(), "back in the air");
    }

    #[test]
    fn a_ship_floats_over_the_thistlegorm_from_the_year_she_sank() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<WreckBeckons>()
            .add_systems(Update, show_wrecks);
        let mut signs = |year: i32, off_m: f64| {
            let mut grid = region(27.814167, 33.92, year, |_, _| -30.0);
            let sea = std::sync::Arc::get_mut(&mut grid).unwrap();
            sea.inner.water_level_m_mut().fill(0.0);
            app.insert_resource(FlyState {
                pos_m: DVec3::new(off_m, 200.0, 0.0),
                ..FlyState::default()
            })
            .insert_resource(DrawnRegion {
                grid,
                camera: Entity::PLACEHOLDER,
                settings: LodSettings::region(),
                holds_cloud: false,
            });
            app.update();
            app.world().resource::<WreckBeckons>().0.clone()
        };
        assert_eq!(signs(1929, 0.0), []);
        let [near] = signs(2026, 0.0)[..] else {
            panic!("one wreck here");
        };
        assert_eq!((near.sign, near.shows, near.arrow), (Sign::Wreck, 1.0, 1.0));
        assert!(near.at.length() < 1.0, "on the water over her: {near:?}");
        let far = signs(2026, 40_000.0)[0];
        assert_eq!((far.shows, far.arrow), (1.0, 0.0));
        assert!(far.at.y < -100.0, "under the curve of the Earth: {far:?}");
    }
}
