use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
use bevy::math::DVec3;
use bevy::time::TimeUpdateStrategy;
use timefly_core::deep_time::{MAX_YEARS_BP, YearsBp};
use timefly_core::flight::globe::GlobeFlight;
use timefly_core::geo::RenderDir;
use timefly_core::region::grid::RegionSpec;

use super::*;
use crate::application::position::{globe_place, region_place};
use crate::diagnostics::DiagnosticsContext;
use crate::fly_camera::{FlyChase, FlyState};
use crate::globe_flight::{GlobeFlightPlugin, GlobeFlightState, GlobeLook};
use crate::scene::GlobeCamera;
use crate::session::snapshot::link::SharedView;
use crate::session::snapshot::{
    CameraShot, HeldCamera, RestoreKind, RestoreStage, ShotInputs, ShotRestorePlugin, WindowShot,
    shot_pose,
};
use crate::time::GlobeTime;

const STEP: Duration = Duration::from_micros(16_667);

fn temp_file() -> PathBuf {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let dir = std::env::temp_dir().join(format!(
        "timefly-resume-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    dir.join("state").join(RESUME_FILE)
}

fn inputs(place: Place, globe: GlobeFlight, region: Option<(&RegionSpec, FlyState)>) -> ShotPose {
    let camera = Transform::from_xyz(1.0, 2.0, 3.0).looking_at(Vec3::ZERO, Vec3::Y);
    shot_pose(ShotInputs {
        place,
        globe,
        look_offset_deg: 3.0,
        region,
        camera: CameraShot::of(&camera),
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

fn globe_flight() -> GlobeFlight {
    let mut flight = GlobeFlight::start(-22.0, -18.0);
    flight.altitude_km = 3_000.0;
    flight
}

fn globe_pose() -> ShotPose {
    let flight = globe_flight();
    inputs(globe_place(&flight, 3.0, YearsBp(250.0e6)), flight, None)
}

fn region_pose() -> ShotPose {
    let spec = RegionSpec::new(
        RenderDir(DVec3::new(0.1, 0.7, -0.3).normalize()),
        YearsBp(21_000.0),
        crate::region::REGION_SEED,
    );
    let fly = FlyState {
        pos_m: DVec3::new(12_345.0, 2_100.0, -98_765.0),
        yaw: 0.5,
        pitch: -0.2,
        ..Default::default()
    };
    inputs(
        region_place(&fly, &spec),
        globe_flight(),
        Some((&spec, fly)),
    )
}

#[test]
fn only_play_saves_and_only_a_plain_launch_resumes() {
    let plain = LaunchArgs::default();
    assert!(saves_flight(&plain) && resumes_flight(&plain));
    // `--region` and `--new-flight` are play: they save, but start where they say.
    for args in [
        LaunchArgs {
            region: crate::args::parse_region("36.1,-112.1,0"),
            ..default()
        },
        LaunchArgs {
            view: Some("code".to_string()),
            ..default()
        },
        LaunchArgs {
            new_flight: true,
            ..default()
        },
    ] {
        assert!(saves_flight(&args) && !resumes_flight(&args), "{args:?}");
    }
    // The automated modes and a repro neither save nor resume.
    for args in [
        LaunchArgs {
            scrub_bench: true,
            ..default()
        },
        LaunchArgs {
            region_bench: true,
            ..default()
        },
        LaunchArgs {
            low_flight_bench: true,
            ..default()
        },
        LaunchArgs {
            journey_bench: true,
            ..default()
        },
        LaunchArgs {
            diagnostics_probe: Some(crate::diagnostics::ProbeMode::Clean),
            ..default()
        },
        LaunchArgs {
            check_data: Some(crate::args::DataCheck::default()),
            ..default()
        },
        LaunchArgs {
            hydro_check: Some(crate::args::HydroCheck::default()),
            ..default()
        },
        LaunchArgs {
            from_shot: Some("shot.json".to_string()),
            ..default()
        },
    ] {
        assert!(!saves_flight(&args) && !resumes_flight(&args), "{args:?}");
    }
}

#[test]
fn a_saved_flight_round_trips_through_its_file() {
    let path = temp_file();
    let store = ResumeStore::File(path.clone());
    // Nothing saved yet: nothing to resume, and no error.
    assert_eq!(load(&store).unwrap(), None);
    let mut last = None;
    for pose in [globe_pose(), region_pose()] {
        store
            .write(&serde_json::to_string_pretty(&pose).unwrap())
            .unwrap();
        assert_eq!(load(&store).unwrap(), Some(pose.clone()));
        assert!(!path.with_extension("json.tmp").exists());
        last = Some(pose);
    }
    // The file is a sidecar: `--from-shot` reads it too.
    assert_eq!(crate::session::snapshot::load_shot(&path).ok(), last);
}

#[test]
fn a_damaged_or_foreign_saved_flight_is_refused() {
    let store = ResumeStore::File(temp_file());
    let refused = |text: &str| {
        store.write(text).unwrap();
        load(&store).expect_err(text)
    };
    refused("");
    refused("{\"version\": 1}");
    assert!(matches!(
        refused("not json at all"),
        ResumeError::Snapshot(crate::session::snapshot::SnapshotError::Decode(_))
    ));
    let mut invalid = globe_pose();
    invalid.globe.heading = [0.0; 3];
    assert!(matches!(
        refused(&serde_json::to_string(&invalid).unwrap()),
        ResumeError::InvalidPose(PoseError::Direction("the globe heading"))
    ));
    let newer = serde_json::to_string(&ShotPose {
        version: crate::session::snapshot::SIDECAR_VERSION + 1,
        ..globe_pose()
    })
    .unwrap();
    assert!(matches!(
        refused(&newer),
        ResumeError::Snapshot(crate::session::snapshot::SnapshotError::Version(_))
    ));
}

#[test]
fn implausible_poses_are_refused() {
    let mut invalid = globe_pose();
    invalid.lat_deg = 90.01;
    assert_eq!(plausible(&invalid), Err(PoseError::Coordinates));
    assert_eq!(plausible(&globe_pose()), Ok(()));
    assert_eq!(plausible(&region_pose()), Ok(()));
    type Spoil = fn(&mut ShotPose);
    let bad: [(&str, Spoil); 10] = [
        ("NaN latitude", |p| p.lat_deg = f64::NAN),
        ("era past the oldest", |p| p.era_years = MAX_YEARS_BP * 2.0),
        ("negative era", |p| p.era_years = -1.0),
        ("zero globe direction", |p| p.globe.dir = [0.0; 3]),
        ("long heading", |p| p.globe.heading = [2.0, 0.0, 0.0]),
        ("infinite altitude", |p| p.globe.altitude_km = f64::INFINITY),
        ("NaN camera", |p| p.camera.eye[1] = f64::NAN),
        ("zero rotation", |p| p.camera.rotation = [0.0; 4]),
        ("fly far outside its region", |p| {
            p.region.as_mut().unwrap().fly_pos_m[0] = 10.0 * timefly_core::region::REGION_SIZE_M
        }),
        ("NaN fly", |p| {
            p.region.as_mut().unwrap().fly_pos_m[1] = f64::NAN
        }),
    ];
    for (name, spoil) in bad {
        let mut pose = region_pose();
        spoil(&mut pose);
        assert!(plausible(&pose).is_err(), "{name}");
    }
}

#[test]
fn only_a_settled_world_is_saved() {
    use ShotWorld::{Globe, Region};
    let diving = NavPhase::Diving {
        target: RenderDir(DVec3::Y),
        snapshot: YearsBp(0.0),
        since_s: 0.0,
        started: true,
    };
    // Over the interactive globe.
    assert!(settled(
        Globe,
        Some(&NavPhase::Globe),
        Some(RegionState::Globe),
        true
    ));
    assert!(!settled(
        Globe,
        Some(&NavPhase::Globe),
        Some(RegionState::Globe),
        false
    ));
    assert!(!settled(
        Globe,
        Some(&diving),
        Some(RegionState::Generating),
        true
    ));
    assert!(!settled(
        Globe,
        Some(&NavPhase::Globe),
        Some(RegionState::Generating),
        true
    ));
    // Flying in a region.
    assert!(settled(
        Region,
        Some(&NavPhase::Flying),
        Some(RegionState::InRegion),
        true
    ));
    assert!(!settled(
        Region,
        Some(&diving),
        Some(RegionState::InRegion),
        true
    ));
    assert!(!settled(
        Region,
        Some(&NavPhase::Flying),
        Some(RegionState::Generating),
        true
    ));
    // A test app without the navigation.
    assert!(settled(Region, None, None, false));
}

mod apps {
    use super::*;

    /// The globe flight, the HUD's place and the restore, with a globe camera, at 60 fps.
    pub(super) fn globe_app(store: Option<ResumeStore>) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(STEP))
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<AccumulatedMouseMotion>()
            .init_resource::<AccumulatedMouseScroll>()
            .init_resource::<DiagnosticsContext>()
            .init_resource::<GlobeTime>()
            .init_resource::<FlyState>()
            .init_resource::<FlyChase>()
            .add_plugins(GlobeFlightPlugin)
            .add_plugins(ShotRestorePlugin);
        crate::application::position::install(&mut app);
        if let Some(store) = store {
            app.add_plugins(ResumePlugin { store });
        }
        app.world_mut().spawn((
            GlobeCamera,
            Camera::default(),
            Projection::Perspective(PerspectiveProjection::default()),
            Transform::default(),
        ));
        app
    }

    fn saved(path: &std::path::Path) -> Option<ShotPose> {
        load(&ResumeStore::File(path.to_path_buf())).unwrap()
    }

    #[test]
    fn exit_retries_a_failed_save_without_moving() {
        let path = temp_file();
        std::fs::create_dir_all(&path).unwrap(); // A directory blocks the rename.
        let mut app = globe_app(Some(ResumeStore::File(path.clone())));
        app.insert_resource(GlobeRenderStatus::Interactive { first_frame: 1 })
            .insert_resource(GlobeTime::at(YearsBp(250.0e6)));
        app.world_mut().resource_mut::<GlobeFlightState>().0 = globe_flight();
        app.update();
        assert!(app.world().resource::<ResumeSaver>().warned);
        std::fs::remove_dir(&path).unwrap();
        app.update();
        assert!(!path.exists(), "retry respects the save interval");
        app.world_mut().write_message(AppExit::Success);
        app.update();
        assert_eq!(saved(&path).unwrap().globe.altitude_km, 3_000.0);
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn the_flight_saves_as_it_moves_and_resumes_where_it_was() {
        let path = temp_file();
        let store = ResumeStore::File(path.clone());
        let mut app = globe_app(Some(store.clone()));
        app.insert_resource(GlobeRenderStatus::Interactive { first_frame: 1 })
            .insert_resource(GlobeTime::at(YearsBp(250.0e6)));
        app.world_mut().resource_mut::<GlobeFlightState>().0 = globe_flight();
        app.world_mut().resource_mut::<GlobeLook>().offset_deg = 4.5;
        app.update();
        let first = saved(&path).expect("the first settled frame saves");
        assert_eq!(first.world, ShotWorld::Globe);
        assert_eq!(first.file, RESUME_FILE_FIELD);
        assert_eq!(first.era_years, 250.0e6);
        assert_eq!(first.globe.dir, globe_flight().dir.to_array());
        assert_eq!(first.globe.look_offset_deg, 4.5);

        // A move is saved once the interval has passed, not before.
        let mut moved = globe_flight();
        moved.altitude_km = 2_500.0;
        app.world_mut().resource_mut::<GlobeFlightState>().0 = moved;
        app.update();
        assert_eq!(saved(&path).unwrap().globe.altitude_km, 3_000.0);
        let frames = (SAVE_INTERVAL_S / STEP.as_secs_f64()).ceil() as usize + 1;
        for _ in 0..frames {
            app.update();
        }
        let last = saved(&path).unwrap();
        assert_eq!(last.globe.altitude_km, 2_500.0);

        // An exit saves at once.
        let mut turned = moved;
        turned.altitude_km = 2_000.0;
        app.world_mut().resource_mut::<GlobeFlightState>().0 = turned;
        app.update();
        app.world_mut().write_message(AppExit::Success);
        app.update();
        let last = saved(&path).unwrap();
        assert_eq!(last.globe.altitude_km, 2_000.0);

        // The next launch: nothing is saved over the flight while it is restored, and then
        // the fly is where it was.
        let mut app = globe_app(Some(store));
        app.insert_resource(GlobeRenderStatus::PreparingGpu)
            .insert_resource(ShotRestore::resume(last.clone()));
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(saved(&path).unwrap(), last, "saved over while restoring");
        *app.world_mut().resource_mut::<GlobeRenderStatus>() =
            GlobeRenderStatus::Interactive { first_frame: 1 };
        app.update();
        let restore = app.world().resource::<ShotRestore>();
        assert_eq!(
            (restore.kind, restore.stage),
            (RestoreKind::Resume, RestoreStage::Placed)
        );
        let f = app.world().resource::<GlobeFlightState>().0;
        assert_eq!(
            (f.dir.to_array(), f.heading.to_array(), f.altitude_km),
            (last.globe.dir, last.globe.heading, 2_000.0)
        );
        assert_eq!(app.world().resource::<GlobeLook>().offset_deg, 4.5);
        assert_eq!(
            app.world().resource::<GlobeTime>().years(),
            YearsBp(250.0e6)
        );
        assert!(app.world().get_resource::<HeldCamera>().is_some());
    }

    #[test]
    fn a_region_that_never_loads_resumes_over_the_globe() {
        let mut pose = region_pose();
        pose.globe.altitude_km = timefly_core::flight::altitudes::DIVE_ALTITUDE_KM;
        let mut app = globe_app(None);
        app.init_resource::<crate::application::ReplayTrace>();
        app.insert_resource(GlobeRenderStatus::Interactive { first_frame: 1 })
            .insert_resource(ShotRestore::resume(pose.clone()))
            .insert_resource(State::new(RegionState::Globe));
        app.update();
        let stage = |app: &App| app.world().resource::<ShotRestore>().stage;
        assert_eq!(stage(&app), RestoreStage::Requested);
        // A stale failure cannot abort this restore. Its own rejection is immediate.
        let id = app.world().resource::<ShotRestore>().pending.id.unwrap();
        let rejected = |id| crate::region::RegionOutcome {
            id,
            purpose: crate::region::RequestPurpose::Enter,
            result: crate::region::RegionResult::Rejected(
                crate::region::RegionJobError::InvalidDirection,
            ),
        };
        app.world_mut()
            .write_message(rejected(timefly_flow::RequestId(id.0 + 1)));
        app.update();
        assert_eq!(stage(&app), RestoreStage::Requested);
        app.world_mut().write_message(rejected(id));
        app.update();
        assert_eq!(stage(&app), RestoreStage::GaveUp);
        let trace = app.world().resource::<crate::application::ReplayTrace>();
        assert!(!trace.truncated());
        let json = serde_json::to_string(trace.events()).unwrap();
        let events: Vec<timefly_flow::replay::Event> = serde_json::from_str(&json).unwrap();
        let decisions = timefly_flow::replay::replay(&events);
        assert_eq!(
            decisions.last(),
            Some(&timefly_flow::replay::Decision::Restore(
                timefly_flow::RestoreAction::GiveUp
            ))
        );
        let f = app.world().resource::<GlobeFlightState>().0;
        assert_eq!(f.dir.to_array(), pose.globe.dir);
        assert!(f.altitude_km > pose.globe.altitude_km);
        assert_eq!(
            app.world().resource::<GlobeTime>().years(),
            YearsBp(pose.era_years)
        );
        assert!(app.world().get_resource::<HeldCamera>().is_none());
    }

    /// A shared link whose region never comes leaves the fly over the globe. The player's own
    /// flight stays saved until they touch the controls there.
    #[test]
    fn a_link_that_fails_keeps_the_saved_flight_until_the_player_flies_on() {
        let path = temp_file();
        let store = ResumeStore::File(path.clone());
        let own = globe_pose();
        store.write(&serde_json::to_string(&own).unwrap()).unwrap();
        let mut app = globe_app(Some(store));
        app.init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(GlobeRenderStatus::Interactive { first_frame: 1 })
            .insert_resource(ShotRestore::shared(SharedView {
                pose: region_pose(),
                ground: None,
            }))
            .insert_resource(State::new(RegionState::Globe));
        app.update();
        let id = app.world().resource::<ShotRestore>().pending.id.unwrap();
        app.world_mut().write_message(crate::region::RegionOutcome {
            id,
            purpose: crate::region::RequestPurpose::Enter,
            result: crate::region::RegionResult::Rejected(
                crate::region::RegionJobError::InvalidDirection,
            ),
        });
        for _ in 0..200 {
            app.update();
        }
        let stage = app.world().resource::<ShotRestore>().stage;
        assert_eq!(stage, RestoreStage::GaveUp);
        assert_eq!(saved(&path).unwrap(), own, "saved over with no input");
        // Copying the address is not flying; `W` is.
        for (key, kept) in [(KeyCode::ControlLeft, true), (KeyCode::KeyW, false)] {
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(key);
            app.update();
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .clear();
            for _ in 0..200 {
                app.update();
            }
            assert_eq!(saved(&path).unwrap() == own, kept, "{key:?}");
        }
    }
}

mod regions {
    use std::sync::Arc;

    use timefly_core::region::grid::{Field, RegionGrid};
    use timefly_core::region::{APRON_SIZE_M, REGION_SIZE_M};

    use super::*;
    use crate::region::{ActiveRegion, RegionRequested};

    /// The region pipeline's stand-in: an enter request becomes a region at its centre, with
    /// this build's `snapshot` (another than the saved one when the snapshots moved).
    #[derive(Resource)]
    struct BuildSnapshot(YearsBp);

    fn enter_requested(
        mut requests: MessageReader<RegionRequested>,
        snapshot: Res<BuildSnapshot>,
        restore: Res<ShotRestore>,
        mut commands: Commands,
    ) {
        let saved = restore.pose.region.unwrap().0;
        for (request, id) in requests.read_with_id() {
            let spec = RegionSpec {
                center: request.era_dir,
                snapshot: snapshot.0,
                ..saved
            };
            let field = |size_m| Field::dry(2, size_m, vec![0.0; 4], vec![[0; 4]; 4]);
            commands.write_message(crate::region::shown_fixture(id.id, spec));
            commands.insert_resource(ActiveRegion {
                grid: Arc::new(RegionGrid {
                    spec,
                    inner: field(REGION_SIZE_M),
                    apron: field(APRON_SIZE_M),
                    boulders: Vec::new(),
                }),
                frame: spec.frame(),
            });
        }
    }

    fn resumed_pose(snapshot: YearsBp, pose: ShotPose) -> App {
        restored(snapshot, ShotRestore::resume(pose))
    }

    fn restored(snapshot: YearsBp, restore: ShotRestore) -> App {
        let mut app = super::apps::globe_app(None);
        app.insert_resource(GlobeRenderStatus::Interactive { first_frame: 1 })
            .insert_resource(BuildSnapshot(snapshot))
            .insert_resource(restore)
            .add_systems(Last, enter_requested);
        for _ in 0..10 {
            app.update();
        }
        app
    }

    fn resumed(snapshot: YearsBp) -> App {
        resumed_pose(snapshot, region_pose())
    }

    #[test]
    fn recovered_hydrology_releases_the_saved_camera() {
        let mut pose = region_pose();
        let age = YearsBp(pose.region.as_ref().unwrap().snapshot_years);
        let mut saved = crate::region::GenerationContract::default();
        saved.hydrology_missing.climate_grids.push("rain".into());
        pose.generation = Some(saved);
        let pose = parse_shot(&serde_json::to_string(&pose).unwrap()).unwrap();
        let app = resumed_pose(age, pose);
        assert!(app.world().resource::<ShotRestore>().placed());
        assert!(app.world().get_resource::<HeldCamera>().is_none());
    }

    #[test]
    fn a_changed_generation_digest_releases_the_saved_camera() {
        let mut pose = region_pose();
        let age = YearsBp(pose.region.as_ref().unwrap().snapshot_years);
        pose.generation = Some(crate::region::GenerationContract {
            generation_digest: Some("before vegetation update".into()),
            ..Default::default()
        });
        let pose = parse_shot(&serde_json::to_string(&pose).unwrap()).unwrap();
        let app = resumed_pose(age, pose);
        assert!(app.world().resource::<ShotRestore>().placed());
        assert!(app.world().get_resource::<HeldCamera>().is_none());
    }

    /// Most updates change what a region is generated from: a shared view outlasts them, but not
    /// ground that has risen over its camera (the stand-in's is flat, at 0 m).
    #[test]
    fn a_shared_view_keeps_its_camera_over_changed_ground_unless_buried() {
        for (eye_m, held) in [(120.0, true), (0.1, false), (-40.0, false)] {
            let mut pose = region_pose();
            pose.camera.eye[1] = eye_m;
            let camera = pose.camera;
            let age = YearsBp(pose.region.as_ref().unwrap().snapshot_years);
            let view = SharedView {
                pose,
                ground: Some(1),
            };
            let app = restored(age, ShotRestore::shared(view));
            let restore = app.world().resource::<ShotRestore>();
            assert!(restore.placed() && restore.ground_changed());
            let kept = app.world().get_resource::<HeldCamera>().map(|h| h.camera);
            assert_eq!(kept, held.then_some(camera), "an eye at {eye_m} m");
        }
    }

    #[test]
    fn a_changed_manifest_releases_the_camera_even_for_the_same_spec() {
        let mut pose = region_pose();
        let age = YearsBp(pose.region.as_ref().unwrap().snapshot_years);
        pose.generation = Some(crate::region::GenerationContract {
            terrain_sha256: Some("old terrain".into()),
            ..Default::default()
        });
        let app = resumed_pose(age, pose);
        assert!(app.world().resource::<ShotRestore>().placed());
        assert!(app.world().get_resource::<HeldCamera>().is_none());
    }

    #[test]
    fn a_region_resumes_with_its_fly_and_camera() {
        let pose = region_pose();
        let saved = pose.region.clone().unwrap();
        let app = resumed(YearsBp(saved.snapshot_years));
        assert!(app.world().resource::<ShotRestore>().placed());
        assert_eq!(*app.world().resource::<FlyState>(), saved.fly());
        assert_eq!(
            app.world().resource::<HeldCamera>().camera,
            pose.camera,
            "the same region: the saved view is held"
        );
    }

    #[test]
    fn a_region_whose_snapshot_moved_still_resumes_without_the_saved_camera() {
        let saved = region_pose().region.unwrap();
        let app = resumed(YearsBp(saved.snapshot_years + 500.0));
        assert!(app.world().resource::<ShotRestore>().placed());
        assert_eq!(*app.world().resource::<FlyState>(), saved.fly());
        assert!(
            app.world().get_resource::<HeldCamera>().is_none(),
            "other ground could bury the saved camera"
        );
    }
}

#[test]
fn high_flight_round_trips_as_a_resume_and_a_shot() {
    use timefly_core::flight::altitudes::{REGION_CLOUD_BASE_M, REGION_EMERGE_TO_M};
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(RESUME_FILE);
    let store = ResumeStore::File(path.clone());
    let mut pose = region_pose();
    for y in [100_001., REGION_EMERGE_TO_M, REGION_CLOUD_BASE_M] {
        pose.altitude_m = y;
        pose.fly_position[1] = y;
        pose.region.as_mut().unwrap().fly_pos_m[1] = y;
        store.write(&serde_json::to_string(&pose).unwrap()).unwrap();
        assert_eq!(load(&store).unwrap().as_ref(), Some(&pose));
        assert_eq!(crate::session::snapshot::load_shot(&path).unwrap(), pose);
    }
    pose.region.as_mut().unwrap().fly_pos_m[1] += 1.;
    assert!(plausible(&pose).is_err());
}

#[test]
fn globe_heading_must_be_tangent_even_near_the_pole() {
    let mut pose = globe_pose();
    pose.globe.dir = DVec3::Y.to_array();
    for heading in [DVec3::Y, -DVec3::Y] {
        pose.globe.heading = heading.to_array();
        assert!(parse_shot(&serde_json::to_string(&pose).unwrap()).is_err());
    }
    pose.globe.heading = [1., 0.00001, 0.];
    let restored = ShotRestore::new(parse_shot(&serde_json::to_string(&pose).unwrap()).unwrap());
    assert_eq!(restored.pose.globe.heading, DVec3::X);
}
