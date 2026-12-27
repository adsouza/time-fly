//! Which painted canal the fly in the air is shown it can dive into
//! ([`timefly_core::flight::plunge`]). `landmarks::eyes` draws the sign, a blue eye over a bouncing
//! arrow that points down at the water. And the tiny ships that float over the famous wrecks
//! ([`timefly_core::landmarks::wrecks`]), and lead the nymph to them under the water.

use bevy::math::{DVec2, DVec3, Vec3Swizzles};
use bevy::prelude::*;

use timefly_core::flight::plunge::{seek, strength};
use timefly_core::landmarks::wrecks::{Wreck, lying, place as wreck_place};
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

/// Under the water a wreck's ship shows from this far off (m), and from there in clearly.
const WRECK_CALLS_M: [f32; 2] = [5_000.0, 4_000.0];
/// It is held out this far (m) before the nymph, or a rise in the bed would hide it.
const HELD_OUT_M: f64 = 10.0;
/// It leads to this height (m) over the bed at the wreck, or halfway up the water if that is less.
const WRECK_MIDST_M: f64 = 4.0;
/// It goes once the wreck's side can be made out: between these shares of how far one sees.
const WRECK_SEEN: [f32; 2] = [0.5, 0.8];

/// The sign that leads the nymph at `eye`, who sees `sight_m` in the water, to `wreck`, whose
/// middle is at `middle`.
fn lead(wreck: &Wreck, middle: DVec2, eye: DVec3, sight_m: f64) -> Beckon {
    // To the part of the wreck nearest to the nymph: a ship is far longer than one sees.
    let half_m = wreck.length_m / 2.0;
    let along_m = (eye.xz() - middle)
        .dot(wreck.ahead())
        .clamp(-half_m, half_m);
    let at = middle + wreck.ahead() * along_m;
    let bed_m = wreck.bed_m(along_m);
    let away = DVec3::new(at.x, bed_m + WRECK_MIDST_M.min(-0.5 * bed_m), at.y) - eye;
    let away_m = away.length();
    let sights = ((away_m - wreck.beam_m / 2.0) / sight_m) as f32;
    let calls = 1.0 - smoothstep(WRECK_CALLS_M[1], WRECK_CALLS_M[0], away_m as f32);
    Beckon {
        at: eye + away.normalize_or_zero() * away_m.min(HELD_OUT_M),
        shows: calls * smoothstep(WRECK_SEEN[0], WRECK_SEEN[1], sights),
        arrow: 1.0,
        sign: sign_of(wreck),
    }
}

/// A ship for a wreck, a statue for sculpture.
fn sign_of(wreck: &Wreck) -> Sign {
    if wreck.ship.is_art() {
        Sign::Statue
    } else {
        Sign::Wreck
    }
}

/// A famous wreck of the region, its middle there and the water's level (m) over it.
type Float = (&'static Wreck, DVec2, f64);

/// Floats a ship over each famous wreck of the region, and a statue over its sculptures, for the fly to see from any height. The
/// nymph is led by it until it sees the wreck (owner's request, 2026-12-24).
pub(super) fn show_wrecks(
    fly: FlyEye,
    dive: Option<Res<DiveState>>,
    region: Option<Res<DrawnRegion>>,
    mut held: Local<Option<(RegionSpec, Vec<Float>)>>,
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
            Some((wreck, at, level_m))
        });
        *held = Some((spec, floats.collect()));
    }
    let floats = held.iter().flat_map(|(_, floats)| floats);
    let under = dive.and_then(|d| d.view());
    let now = floats.map(|&(wreck, middle, level_m)| {
        if let Some(water) = under {
            return lead(wreck, middle, spot.pos_m, water.murk.sight_m);
        }
        let at = DVec3::new(middle.x, level_m, middle.y);
        let away = at - spot.pos_m;
        let t = away.length() as f32;
        // The Earth curves away under it.
        let drop_m = curvature_drop_m(away.xz().length());
        Beckon {
            at: at - DVec3::Y * drop_m,
            shows: 1.0,
            arrow: 1.0 - smoothstep(WRECK_ARROW_M[1], WRECK_ARROW_M[0], t),
            sign: sign_of(wreck),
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
    use timefly_core::deep_time::YearsBp;
    use timefly_core::flight::dive::{Column, Dive, Water};
    use timefly_core::landmarks::canals::{State, for_region, shipped_courses};
    use timefly_core::landmarks::wrecks::Ship;
    use timefly_core::region::frame::RegionFrame;
    use timefly_core::terrain::LodSettings;

    use super::*;
    use crate::application::dive::WaterHere;
    use crate::application::flight::FlyState;
    use crate::region::ActiveRegion;
    use crate::region::canals::trace_channels;
    use crate::underwater::scene_tests::region;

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
    fn a_ship_floats_over_the_president_coolidge_from_the_year_she_sank() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<WreckBeckons>()
            .add_systems(Update, show_wrecks);
        let mut signs = |year: i32, off_m: f64| {
            let mut grid = region(-15.5242, 167.2352, year, |_, _| -30.0);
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
            panic!("no other wreck lies near her");
        };
        assert_eq!((near.sign, near.shows, near.arrow), (Sign::Wreck, 1.0, 1.0));
        assert!(near.at.length() < 1.0, "on the water over her: {near:?}");
        let far = signs(2026, 40_000.0)[0];
        assert_eq!((far.shows, far.arrow), (1.0, 0.0));
        assert!(far.at.y < -100.0, "under the curve of the Earth: {far:?}");
    }

    #[test]
    fn under_the_water_the_ship_leads_to_the_wreck_until_it_is_in_sight() {
        let thistlegorm = lying(YearsBp::of_year(2026))
            .map(|(wreck, _)| wreck)
            .find(|w| w.ship == Ship::Thistlegorm)
            .unwrap();
        let middle = DVec2::new(100.0, -50.0);
        let (ahead, sight_m) = (thistlegorm.ahead(), 30.0);
        let beside = |along_m: f64, off_m: f64| {
            let at = middle + ahead * along_m + ahead.perp() * off_m;
            DVec3::new(at.x, thistlegorm.bed_m(0.0) + 6.0, at.y)
        };
        let sign = |eye: DVec3| lead(thistlegorm, middle, eye, sight_m);
        // From far off it stands before the nymph, toward her, and shows in full.
        let far = beside(0.0, 800.0);
        let led = sign(far);
        assert_eq!((led.sign, led.shows, led.arrow), (Sign::Wreck, 1.0, 1.0));
        assert!((led.at.distance(far) - HELD_OUT_M).abs() < 1e-6);
        assert!((led.at - far).xz().normalize().dot(-ahead.perp()) > 0.99);
        assert_eq!(sign(beside(0.0, 35.0)).shows, 1.0, "still in the murk");
        assert_eq!(sign(beside(0.0, 20.0)).shows, 0.0, "she is in sight");
        assert_eq!(sign(beside(55.0, 20.0)).shows, 0.0, "and so is her bow");
        assert_eq!(sign(beside(0.0, 6_000.0)).shows, 0.0, "too far to swim");
    }

    #[test]
    fn the_nymph_is_led_where_the_fly_saw_the_ship_float() {
        let mut grid = region(-15.5242, 167.2352, 2026, |_, _| -30.0);
        let sea = std::sync::Arc::get_mut(&mut grid).unwrap();
        sea.inner.water_level_m_mut().fill(0.0);
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<WreckBeckons>()
            .insert_resource(DrawnRegion {
                grid,
                camera: Entity::PLACEHOLDER,
                settings: LodSettings::region(),
                holds_cloud: false,
            })
            .insert_resource(FlyState {
                pos_m: DVec3::new(400.0, -10.0, 0.0),
                ..FlyState::default()
            })
            .add_systems(Update, show_wrecks);
        let mut sign = |dive: Dive| {
            let column = Column {
                bed_m: -30.0,
                level_m: 0.0,
            };
            app.insert_resource(DiveState {
                dive,
                water: Some(WaterHere::new(column, Water::Sea, -10.0)),
                ..default()
            });
            app.update();
            app.world().resource::<WreckBeckons>().0[0]
        };
        assert!(sign(Dive::default()).at.xz().length() < 1.0);
        let led = sign(Dive::Under { held_s: 0.0 });
        assert!(led.shows == 1.0 && led.at.x < 395.0 && led.at.y < -10.0);
    }
}
