use super::super::{RestorePose, SavedGround, ShotInputs, ShotRestore, load_shot, shot_pose};
use super::*;
use crate::diagnostics::session::UtcTime;
use crate::fly_camera::FlyState;
use bevy::prelude::*;
use proptest::prelude::*;
use timefly_core::geo::RenderDir;
use timefly_core::region::grid::RegionSpec;

/// A pose as the game captures one: the numbers need every bit of their types.
fn captured(region: Option<(RegionSpec, FlyState)>, globe: GlobeFlight, look: f64) -> ShotPose {
    let era = region.map_or(YearsBp(66.0e6 + 1.0 / 3.0), |(spec, _)| spec.snapshot);
    let place = match &region {
        Some((spec, fly)) => region_place(fly, spec),
        None => globe_place(&globe, look, era),
    };
    let camera = Transform::from_xyz(12_000.1, 9_000.2, -97_000.3)
        .looking_at(Vec3::new(12_345.678, 8_100.25, -98_765.43), Vec3::Y);
    shot_pose(ShotInputs {
        place,
        globe,
        look_offset_deg: look,
        region: region.as_ref().map(|(spec, fly)| (spec, *fly)),
        camera: CameraShot::of(&camera),
        utc: UtcTime::from_unix_millis(1_795_703_405_123),
        build: "0.1.0",
        session_id: "0123abcd",
        noise: Some(NoiseShot {
            mode: "adaptive".to_string(),
            reduction: 0.375,
        }),
        render_scale: Some(0.7),
        window: WindowShot {
            width: 2560,
            height: 1440,
            scale_factor: 2.0,
        },
    })
}

fn region_pose(center: DVec3, fly: DVec3, yaw: f32, pitch: f32, age: YearsBp) -> ShotPose {
    let spec = RegionSpec {
        sea_level_anomaly_m: -120.123_456_789_012_34,
        ..RegionSpec::new(
            RenderDir(center.normalize()),
            age,
            crate::region::REGION_SEED,
        )
    };
    let fly = FlyState {
        pos_m: fly,
        yaw,
        pitch,
        ..default()
    };
    captured(Some((spec, fly)), GlobeFlight::start(-33.9, 151.2), 3.0)
}

fn a_region() -> ShotPose {
    let mut pose = region_pose(
        DVec3::new(0.1, 0.7, -0.3),
        DVec3::new(12_345.678, 8_100.25, -98_765.43),
        0.123_456_7,
        -0.333_333_3,
        YearsBp(250.0),
    );
    pose.generation = Some(contract("a"));
    pose
}

fn a_globe() -> ShotPose {
    let mut globe = GlobeFlight::start(-33.912_345_678_9, 151.198_765_432_1);
    globe.altitude_km = 12_345.678_901_234;
    captured(None, globe, -std::f64::consts::PI)
}

fn contract(globe: &str) -> GenerationContract {
    GenerationContract {
        generator: crate::region::GENERATOR_VERSION,
        globe_sha256: globe.repeat(64),
        ..default()
    }
}

/// `packed` with `change` made to its bytes and its checksum made good again.
fn resealed(code: &str, change: impl FnOnce(&mut Vec<u8>)) -> String {
    let packed = code.split('~').next().unwrap();
    let mut bytes = URL_SAFE_NO_PAD.decode(packed).unwrap();
    bytes.truncate(bytes.len() - CHECK_BYTES);
    change(&mut bytes);
    let check = crc32fast::hash(&bytes);
    bytes.extend(check.to_le_bytes());
    URL_SAFE_NO_PAD.encode(bytes)
}

proptest! {
    /// What is restored from a link is, to the bit, what is restored from the sidecar.
    #[test]
    fn a_region_view_comes_back_exactly(
        center in (-1.0f64..1.0, 0.01f64..1.0, -1.0f64..1.0),
        fly in (-150_000.0f64..150_000.0, -500.0f64..60_000.0, -150_000.0f64..150_000.0),
        yaw in -7.0f32..7.0,
        pitch in -1.5f32..1.5,
        years in 0.0f64..540.0e6,
    ) {
        let pose = region_pose(center.into(), fly.into(), yaw, pitch, YearsBp(years));
        let view = decode(&encode(&pose)).unwrap();
        let (back, sent) = (RestorePose::from(view.pose.clone()), RestorePose::from(pose.clone()));
        prop_assert_eq!(back.region, sent.region);
        prop_assert_eq!(back.camera.transform(), sent.camera.transform());
        prop_assert_eq!(back.era, sent.era);
        // The HUD reads the same place, and the globe's fly is over it, above the clouds.
        prop_assert_eq!(view.pose.lat_deg, pose.lat_deg);
        prop_assert_eq!(view.pose.heading_deg, pose.heading_deg);
        let over = globe_place(&back.globe, 0.0, back.era);
        prop_assert!((over.lat_deg - pose.lat_deg).abs() < 1e-6);
        prop_assert_eq!(back.globe.altitude_km, CLOUD_TOP_KM);
    }

    #[test]
    fn a_globe_view_comes_back_exactly(
        lat in -89.0f64..89.0,
        lon in -180.0f64..180.0,
        altitude_km in 400.0f64..40_000.0,
        look in -40.0f64..40.0,
    ) {
        let globe = GlobeFlight { altitude_km, ..GlobeFlight::start(lat, lon) };
        let pose = captured(None, globe, look);
        let view = decode(&encode(&pose)).unwrap();
        prop_assert_eq!(view.ground, None);
        let (back, sent) = (RestorePose::from(view.pose.clone()), RestorePose::from(pose.clone()));
        prop_assert_eq!(back.globe, sent.globe);
        prop_assert_eq!(back.look_offset_deg, sent.look_offset_deg);
        prop_assert_eq!(back.camera.transform(), sent.camera.transform());
        prop_assert_eq!(back.era, sent.era);
        prop_assert_eq!(view.pose.altitude_m, pose.altitude_m);
    }

    /// Any text is refused or read, never a panic.
    #[test]
    fn no_text_breaks_the_reader(text in any::<String>(), bytes in prop::collection::vec(any::<u8>(), 0..220)) {
        let _ = decode(&text);
        let _ = decode(&URL_SAFE_NO_PAD.encode(&bytes));
        // Even one whose checksum is good.
        let _ = decode(&resealed(&URL_SAFE_NO_PAD.encode([bytes, vec![0; 4]].concat()), |b| {
            if let Some(version) = b.first_mut() {
                *version = VERSION;
            }
        }));
    }
}

#[test]
fn a_code_needs_no_escaping_and_reads_as_a_place() {
    for (pose, words) in [
        (a_region(), "_250y_region"),
        (
            a_globe(),
            "33.912S_151.199E_12345679m_h000_p82_66000000y_globe",
        ),
    ] {
        let code = encode(&pose);
        assert!(code.ends_with(words), "{code}");
        assert!(
            code.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-._~".contains(&b)),
            "{code}"
        );
        // Short enough for any chat program and address bar.
        assert!(code.len() < 300, "{}: {code}", code.len());
        // The words are only for reading: without them, or with others, the view is the same.
        let packed = code.split('~').next().unwrap();
        assert_eq!(decode(packed), decode(&code));
        assert_eq!(decode(&format!("{packed}~elsewhere")), decode(&code));
    }
}

#[test]
fn a_whole_link_reads_as_its_code() {
    let code = encode(&a_region());
    let view = decode(&code).unwrap();
    for link in [
        format!("https://example.com/?view={code}"),
        format!("https://example.com/play/?night&view={code}&worker=0#top"),
        format!("  https://example.com/?view={code}\n"),
    ] {
        assert_eq!(decode(&link).as_ref(), Ok(&view), "{link}");
    }
    assert_eq!(code_in("https://example.com/?preview=1&night"), None);
    assert_eq!(code_in("/Users/me/Pictures/Time Fly/shot.json"), None);
    // `--from-shot` takes a link where it takes a file.
    let path = format!("https://example.com/?view={code}");
    assert_eq!(load_shot(std::path::Path::new(&path)).unwrap(), view.pose);
}

#[test]
fn a_damaged_link_is_refused_and_never_misread() {
    let code = encode(&a_region());
    let packed = code.split('~').next().unwrap();
    for cut in 0..packed.len() {
        assert_eq!(
            decode(&packed[..cut]).unwrap_err(),
            LinkError::Damaged,
            "{cut}"
        );
    }
    // One wrong character anywhere past the version.
    for at in 2..packed.len() {
        let mut wrong = packed.as_bytes().to_vec();
        wrong[at] = if wrong[at] == b'A' { b'B' } else { b'A' };
        let wrong = String::from_utf8(wrong).unwrap();
        assert_eq!(decode(&wrong).unwrap_err(), LinkError::Damaged, "{at}");
    }
    assert_eq!(decode("").unwrap_err(), LinkError::Damaged);
    // Bytes left over are not a view of this version.
    assert_eq!(
        decode(&resealed(packed, |b| b.push(0))).unwrap_err(),
        LinkError::Damaged
    );
    // A later version says so, whatever follows its number.
    let newer = resealed(packed, |b| b[0] = VERSION + 1);
    assert_eq!(decode(&newer).unwrap_err(), LinkError::Version(VERSION + 1));
    // A whole link to no place at all: the region's centre is not a direction.
    let nowhere = resealed(packed, |b| b[10..34].fill(0));
    assert!(matches!(decode(&nowhere).unwrap_err(), LinkError::Pose(_)));
}

/// Links already sent must go on opening: this one was made by the first version.
#[test]
fn the_first_versions_links_still_open() {
    let view = decode(FIRST_REGION).unwrap();
    let sent = a_region();
    assert_eq!(view.pose.region, sent.region);
    assert_eq!(view.pose.camera.transform(), sent.camera.transform());
    let view = decode(FIRST_GLOBE).unwrap();
    let sent = a_globe();
    assert_eq!(view.pose.globe, sent.globe);
    assert_eq!(view.pose.era_years, sent.era_years);
}

#[test]
fn a_link_tells_when_the_ground_is_not_what_it_was() {
    let view = decode(&encode(&a_region())).unwrap();
    let restore = ShotRestore::shared(view.clone());
    let ground = restore.pose.ground.expect("a region's ground");
    assert_eq!(
        ground,
        SavedGround::Tag(ground_tag(&contract("a")).unwrap())
    );
    assert!(ground.matches(&contract("a")));
    assert!(!ground.matches(&contract("b")));
    // A sender whose game did not know its ground makes no claim about it.
    let mut unknown = a_region();
    unknown.generation = None;
    let restore = ShotRestore::shared(decode(&encode(&unknown)).unwrap());
    assert_eq!(restore.pose.ground, None);
}

/// What a report needs besides the view: the sender's build, window and terrain quality.
#[test]
fn a_link_says_what_its_sender_saw_it_with() {
    let mut pose = a_region();
    pose.build_sha = "2c3121f5".to_string();
    let back = decode(&encode(&pose)).unwrap().pose;
    assert_eq!(back.build_sha, "2c3121f5");
    assert_eq!(back.window.logical_size(), Some((1280, 720)));
    assert_eq!(back.noise.unwrap().reduction, 0.375);
    assert_eq!(back.render_scale, Some(0.7));
    // The globe has no quality ladder, and a build may have no commit.
    let mut pose = a_globe();
    pose.build_sha = "unknown".to_string();
    let back = decode(&encode(&pose)).unwrap().pose;
    assert_eq!((back.noise, back.render_scale), (None, None));
    assert_eq!(back.build_sha, "00000000");
    assert_eq!(build_number("2c3121f"), 0x2c31_21f0);
}

const FIRST_REGION: &str = "AQEAAAAAAEBvQIh0e70HqsA_7QuYi40p7T_MLjmcC__YvwAAAAAAQG9AvdFNt-YHXsACAB5_AQQAAAECAABYObTI1hzIQAAAAABApL9AFK5H4dYc-MDe1vw9qqqqvt3nV9MAAADADHDHQAAAAKAZlMFAAAAAwISu98CmTmq-Xl_AvfnDtbz4-nc_9SExLAAFAADQAgAAAADAPjMzMz8OUPrt~66.577N_161.844E_8100m_h353_p14_250y_region";
const FIRST_GLOBE: &str = "AQCrqqoCpHiPQaKJYWejltk_DsAPT4Pa4b85bfy1ekXnv6RLLTjlM9E_uEKW2XmO6j_Xy5RDP0rfv59SPObWHMhAGC1EVPshCcAAAADADHDHQAAAAKAZlMFAAAAAwISu98CmTmq-Xl_AvfnDtbz4-nc_9SExLAAFAADQAgAAAAAAAAAAAAC7nmnE~33.912S_151.199E_12345679m_h000_p82_66000000y_globe";
