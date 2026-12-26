//! A resumed flight into a region (the owner, 2026-12-14): the view descends over the globe to
//! the saved place while the region loads, the caption names it, and the region swaps in only
//! under the opaque cloud, with the fly already at its saved place.

use super::*;
use timefly_flow::navigate::World as NavWorld;

use crate::application::position::region_place;
use crate::diagnostics::session::UtcTime;
use crate::scene::GlobeRenderStatus;
use crate::session::snapshot::{
    CameraShot, ShotInputs, ShotRestore, ShotRestorePlugin, WindowShot, shot_pose,
};
use crate::ui::notices::{DescendingCaptionText, ReconstructLine, ReconstructLineText};

/// The saved fly: low over the region, off its centre.
fn saved_fly() -> FlyState {
    FlyState {
        pos_m: DVec3::new(20_000.0, 3_000.0, -40_000.0),
        yaw: 0.7,
        pitch: -0.2,
        ..default()
    }
}

fn saved_spec() -> RegionSpec {
    grid(RenderDir(ON_PLATE), YearsBp(0.0), 500.0).spec
}

/// A flight saved in the region at `saved_spec`.
fn saved_pose() -> crate::session::snapshot::ShotPose {
    let spec = saved_spec();
    let fly = saved_fly();
    let globe = GlobeFlight::start(20.0, 60.0);
    shot_pose(ShotInputs {
        place: region_place(&fly, &spec),
        globe,
        look_offset_deg: 0.0,
        region: Some((&spec, fly)),
        camera: CameraShot::of(&Transform::from_xyz(0.0, 3_100.0, 0.0)),
        utc: UtcTime::from_unix_millis(1_795_703_405_123),
        build: "test",
        session_id: "test",
        window: WindowShot {
            width: 1280,
            height: 720,
            scale_factor: 1.0,
        },
        noise: None,
        render_scale: None,
    })
}

/// The region job's stand-in for the restore's request: `after` updates later it inserts the
/// region, enters `InRegion` and sends `RegionEntered` and the request's outcome.
#[derive(Resource)]
struct ResumeJob {
    after: u32,
    pending: Option<(RegionRequested, usize)>,
}

fn resume_job(
    mut job: ResMut<ResumeJob>,
    mut requests: MessageReader<RegionRequested>,
    mut commands: Commands,
    mut entered: MessageWriter<RegionEntered>,
    mut next: ResMut<NextState<RegionState>>,
) {
    if let Some((&r, id)) = requests.read_with_id().last() {
        job.pending = Some((r, id.id));
        next.set(RegionState::Generating);
    }
    let Some((r, id)) = job.pending else { return };
    if job.after > 0 {
        job.after -= 1;
        return;
    }
    let g = grid(r.era_dir, r.snapshot, 500.0);
    commands.insert_resource(ActiveRegion {
        grid: g.clone(),
        frame: g.spec.frame(),
    });
    entered.write(RegionEntered {
        spec: g.spec,
        fallback: false,
    });
    commands.write_message(crate::region::shown_fixture(id, g.spec));
    next.set(RegionState::InRegion);
    job.pending = None;
}

/// A launch that resumes the saved flight, its region `after` updates (0.1 s each) coming.
fn resume_app(after: u32) -> App {
    let mut app = worlds_app();
    // The dive's stand-in never finishes; the resume's job answers the request.
    app.insert_resource(FakeJob {
        water_m: None,
        after: u32::MAX,
        ground_m: 500.0,
        pending: None,
    })
    .insert_resource(ResumeJob {
        after,
        pending: None,
    })
    .add_systems(Update, resume_job.in_set(crate::region::RegionSystems))
    .add_plugins(ShotRestorePlugin)
    .insert_resource(GlobeRenderStatus::Interactive { first_frame: 1 })
    .insert_resource(ShotRestore::resume(saved_pose()));
    app
}

/// One frame: the phase, the globe's altitude, the drawn cloud, the region's fly, the caption's
/// text if it shows (at the bottom, or centred as the line), and whether the hourglass shows.
type Seen = (NavPhase, f64, f32, FlyState, Option<String>, bool);

/// Each frame's [`Seen`].
fn run(app: &mut App, frames: usize) -> Vec<Seen> {
    let mut seen = Vec::new();
    for _ in 0..frames {
        app.update();
        let world = app.world_mut();
        let shown = world
            .query_filtered::<&Node, With<DescendingCaption>>()
            .single(world)
            .unwrap()
            .display
            == Display::Flex;
        let line = world
            .query_filtered::<&Node, With<ReconstructLine>>()
            .single(world)
            .unwrap()
            .display
            == Display::Flex;
        let caption = if shown {
            Some(
                world
                    .query_filtered::<&Text, With<DescendingCaptionText>>()
                    .single(world)
                    .unwrap()
                    .0
                    .clone(),
            )
        } else if line {
            world
                .query::<(&ReconstructLineText, &Text)>()
                .iter(world)
                .find(|(part, _)| matches!(part, ReconstructLineText::Lead))
                .map(|(_, text)| text.0.clone())
        } else {
            None
        };
        let hourglass = world.resource::<NavigationNotices>().resume_held.is_some();
        let drawn = world.resource::<DrawnFrames>().0.last().unwrap();
        seen.push((
            drawn.phase,
            drawn.flight.altitude_km,
            drawn.density,
            drawn.fly,
            caption,
            hourglass,
        ));
        if world.resource::<ShotRestore>().placed() {
            break;
        }
    }
    seen
}

fn swap_frame(seen: &[Seen]) -> usize {
    seen.iter()
        .position(|(p, ..)| {
            matches!(
                p,
                NavPhase::Emerging {
                    world: NavWorld::Region,
                    ..
                }
            )
        })
        .unwrap_or_else(|| panic!("never swapped: {:?}", seen.last()))
}

fn assert_resumed(app: &App, seen: &[Seen]) {
    assert!(
        app.world().resource::<ShotRestore>().placed(),
        "{:?}",
        seen.last()
    );
    assert!(app.world().get_resource::<ResumeDescent>().is_none());
    assert!(
        seen.iter()
            .all(|(p, ..)| !matches!(p, NavPhase::Diving { .. })),
        "a dive started under the resume"
    );
    let swap = swap_frame(seen);
    // Down all the way to the swap, from the opening altitude to the opaque cloud.
    let globe: Vec<f64> = seen[..swap].iter().map(|s| s.1).collect();
    assert!(globe.windows(2).all(|w| w[1] <= w[0] + 1e-9), "{globe:?}");
    assert!(globe[0] > 5_000.0, "{globe:?}");
    assert_eq!(*globe.last().unwrap(), DIVE_ALTITUDE_KM);
    // The region appears under the opaque cloud, after a frame drawn opaque, with the fly where
    // it was saved.
    assert_eq!(seen[swap].2, 1.0, "{:?}", seen[swap]);
    assert_eq!(seen[swap - 1].2, 1.0, "{:?}", seen[swap - 1]);
    assert_eq!(seen[swap].3, saved_fly());
    // Over the saved place at the end of the descent.
    let to = app.world().resource::<GlobeFlightState>().0;
    let (dir, _) = fly_on_globe(
        &saved_spec().frame(),
        saved_fly().pos_m.x,
        saved_fly().pos_m.z,
        saved_fly().yaw,
    );
    assert!(to.dir.angle_between(dir.0) < 1e-6);
}

/// A region slower than the descent's pace (the owner, 2026-12-15: a descent that ended and
/// then waited in the cloud felt like waiting twice): the descent eases on above the cloud, the
/// caption naming the place, and goes down through the cloud only once the region is in.
#[test]
fn a_late_region_keeps_the_descent_going_above_the_cloud_until_it_is_in() {
    let mut app = resume_app(80);
    let seen = run(&mut app, 200);
    assert_resumed(&app, &seen);
    let swap = swap_frame(&seen);
    assert!(swap > 80, "swapped at {swap}");
    // The caption names the place from a second into the descent (which starts once the globe
    // is up and the region asked for), until the swap; never the plain "Descending...".
    let captions: Vec<_> = seen[..swap].iter().map(|s| s.4.as_deref()).collect();
    assert!(captions[..9].iter().all(Option::is_none), "{captions:?}");
    assert!(
        captions.iter().flatten().all(|c| *c == RESUME_CAPTION_TEXT),
        "{captions:?}"
    );
    assert!(
        captions[15..]
            .iter()
            .all(|c| *c == Some(RESUME_CAPTION_TEXT)),
        "{captions:?}"
    );
    // Until the region is in, the view stays clear of the cloud and keeps going down.
    let waiting = &seen[..80];
    assert!(waiting.iter().all(|s| s.2 == 0.0), "{waiting:?}");
    assert!(
        waiting.windows(2).all(|w| w[1].1 < w[0].1),
        "{:?}",
        waiting.iter().map(|s| s.1).collect::<Vec<_>>()
    );
    // Close above the cloud by then.
    assert!(waiting[79].1 < 1.5 * CLOUD_TOP_KM, "{:?}", waiting[79]);
    // Then down through the cloud within about a second, never waiting at its bottom.
    assert!(swap <= 80 + 14, "swapped at {swap}");
    let held = seen[..swap]
        .iter()
        .filter(|s| s.1 == DIVE_ALTITUDE_KM && s.2 == 1.0)
        .count();
    assert!(held <= 3, "{held}");
    // Once the descent outlasts its pace, the caption is the centred line over the hourglass,
    // while the globe is still in view; not before.
    let pace = (timefly_core::flight::resume::RESUME_DESCENT_S_NATIVE * 10.0) as usize;
    for (k, s) in seen[..swap].iter().enumerate() {
        assert!(!s.5 || k + 2 >= pace, "{k}: {s:?}");
        assert!(!s.5 || s.4.as_deref() == Some(RESUME_CAPTION_TEXT), "{s:?}");
    }
    assert!(seen[..80].iter().filter(|s| s.5).count() > 15);
}

/// A region ready early: the rest of the descent takes about a second, then it swaps.
#[test]
fn a_resume_whose_region_is_ready_early_finishes_the_descent_quickly() {
    let mut app = resume_app(3);
    let seen = run(&mut app, 200);
    assert_resumed(&app, &seen);
    let swap = swap_frame(&seen);
    assert!(swap < 20, "swapped at {swap}");
}

/// A flight to the player's own place (the owner, 2026-12-22) takes the resume's way down, from
/// the middle of play: an approach under way is dropped, and the fly comes out over the place at
/// the height asked for, over ground nobody knew before the region was in.
#[test]
fn a_flight_to_the_players_own_place_ends_over_it_at_the_height_asked_for() {
    const AGL_M: f64 = 3_000.0;
    let mut app = resume_app(20);
    let from = *app.world().resource::<GlobeFlightState>();
    app.insert_resource(ShotRestore::to_own_place(saved_spec(), AGL_M, from.0));
    app.world_mut().resource_mut::<Navigation>().approach = Some(Approach {
        centre: RenderDir(DVec3::Y),
        snapshot: YearsBp(0.0),
        since_s: 0.0,
    });
    let seen = run(&mut app, 200);
    assert!(app.world().resource::<ShotRestore>().placed());
    assert!(app.world().get_resource::<ResumeDescent>().is_none());
    assert_eq!(app.world().resource::<Navigation>().approach, None);
    let swap = swap_frame(&seen);
    let captions: Vec<_> = seen[..swap].iter().filter_map(|s| s.4.as_deref()).collect();
    assert!(!captions.is_empty());
    assert!(
        captions.iter().all(|c| *c == OWN_PLACE_CAPTION_TEXT),
        "{captions:?}"
    );
    assert_eq!((seen[swap - 1].2, seen[swap].2), (1.0, 1.0));
    let to = app.world().resource::<GlobeFlightState>().0;
    assert!(to.dir.angle_between(saved_spec().center.0) < 1e-6);
    // From the swap on, over the centre: 500 m of ground and the height asked for.
    for (_, _, _, fly, ..) in &seen[swap..] {
        assert!((fly.pos_m.x, fly.pos_m.z) == (0.0, 0.0), "{fly:?}");
        assert!((fly.pos_m.y - (500.0 + AGL_M)).abs() < 1.0, "{fly:?}");
    }
    // No camera is held: the flight is the player's.
    assert!(
        app.world()
            .get_resource::<crate::session::snapshot::HeldCamera>()
            .is_none()
    );
}

/// The land round the place never comes: the fly is left over it, above the cloud.
#[test]
fn a_flight_to_a_place_that_will_not_load_is_left_over_it() {
    let mut app = resume_app(u32::MAX);
    let to = GlobeFlight {
        altitude_km: 2_000.0,
        ..GlobeFlight::start(-33.9, 151.2)
    };
    app.insert_resource(ShotRestore::to_own_place(saved_spec(), 200.0, to));
    run(&mut app, 5);
    let id = app.world().resource::<ShotRestore>().pending.id.unwrap();
    app.world_mut().write_message(RegionOutcome {
        id,
        purpose: RequestPurpose::Enter,
        result: crate::region::RegionResult::Rejected(crate::region::RegionJobError::Superseded),
    });
    run(&mut app, 1);
    assert_eq!(
        app.world().resource::<ShotRestore>().stage,
        timefly_flow::RestoreStage::GaveUp
    );
    assert_eq!(app.world().resource::<GlobeFlightState>().0, to);
}

/// The player calls the flight off part of the way down: it stops there, above the cloud, and
/// its region never comes in.
#[test]
fn a_flight_called_off_stops_where_it_has_got_to() {
    let mut app = resume_app(100);
    run(&mut app, 30);
    let id = app.world().resource::<ShotRestore>().pending.id;
    assert!(id.is_some());
    let before = app.world().resource::<GlobeFlightState>().0;
    let saved = saved_pose().globe.altitude_km;
    assert!(app.world().resource::<ShotRestore>().can_cancel());
    app.world_mut().resource_mut::<ShotRestore>().cancel();
    app.update();
    let world = app.world();
    assert!(world.resource::<ShotRestore>().cancelled());
    assert!(!world.resource::<ShotRestore>().restoring());
    assert!(!world.resource::<ShotRestore>().can_cancel());
    assert!(world.get_resource::<ResumeDescent>().is_none());
    let sent: Vec<_> = world
        .resource::<Messages<crate::region::RegionCancelRequested>>()
        .iter_current_update_messages()
        .map(|c| Some(c.0))
        .collect();
    assert_eq!(sent, [id]);
    let stopped = world.resource::<GlobeFlightState>().0;
    assert!(
        stopped.dir.angle_between(before.dir) < 0.05,
        "{stopped:?} {saved}"
    );
    assert!((stopped.altitude_km - before.altitude_km).abs() < 0.1 * before.altitude_km);
    assert!(stopped.altitude_km >= timefly_core::flight::altitudes::CLOUD_TOP_KM);
    // It stays there, in the player's hands.
    app.world_mut().resource_mut::<ResumeJob>().after = u32::MAX;
    run(&mut app, 30);
    assert_eq!(app.world().resource::<GlobeFlightState>().0, stopped);
    assert_eq!(app.world().resource::<Navigation>().phase, NavPhase::Globe);
}
