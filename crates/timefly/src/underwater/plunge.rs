//! Which painted canal the fly in the air is shown it can dive into
//! ([`timefly_core::flight::plunge`]). `landmarks::eyes` draws the sign, a blue eye over a bouncing
//! arrow that points down at the water.

use bevy::math::{DVec2, DVec3, Vec3Swizzles};
use bevy::prelude::*;
use timefly_core::flight::plunge::{seek, strength};
use timefly_landmarks::beckon::Sign;

use crate::application::dive::{DiveState, Waters};
use crate::application::flight::FlyEye;
use crate::application::view::{Canals, DrawnRegion};
use crate::landmarks::eyes::{Beckon, WaterBeckon};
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
}
