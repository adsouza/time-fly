use bevy::asset::RenderAssetUsages;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use super::*;

const R: f32 = EARTH_RADIUS_KM as f32;

#[test]
fn only_the_hemisphere_under_the_eye_faces_it() {
    let eye = Vec3::Z * 2.0 * R;
    assert!(faces(eye, Vec3::Z * R));
    assert!(faces(eye, (Vec3::Z + Vec3::X).normalize() * R));
    assert!(!faces(eye, Vec3::X * R));
    assert!(!faces(eye, -Vec3::Z * R));
}

fn image(data: Option<Vec<u8>>) -> Image {
    let size = Extent3d {
        width: 2,
        height: 2,
        depth_or_array_layers: 1,
    };
    let mut image = Image::new_fill(
        size,
        TextureDimension::D2,
        &[0, 0, 0, 255],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.data = data;
    image
}

#[test]
fn a_viewport_point_reads_the_nearest_pixel_on_the_image() {
    let data: Vec<u8> = (0..16).collect();
    let image = image(Some(data));
    assert_eq!(rgba_at(&image, Vec2::new(0.2, 0.3)), Some([0, 1, 2, 3]));
    assert_eq!(rgba_at(&image, Vec2::new(1.0, 0.0)), Some([4, 5, 6, 7]));
    assert_eq!(rgba_at(&image, Vec2::new(0.6, 1.4)), Some([12, 13, 14, 15]));
    assert_eq!(rgba_at(&image, Vec2::new(2.0, 0.0)), None);
    assert_eq!(rgba_at(&image, Vec2::new(0.0, 1.6)), None);
}

#[test]
fn an_image_without_its_data_reads_nothing() {
    assert_eq!(rgba_at(&image(None), Vec2::ZERO), None);
}

#[test]
fn dark_pixels_are_space_blue_ones_water_and_the_rest_land() {
    assert_eq!(classify_rgba([10, 20, 25, 255]), Pixel::Other);
    assert_eq!(classify_rgba([30, 60, 120, 255]), Pixel::Water);
    // Blue must lead red by more than 10 and come within 10 of green.
    assert_eq!(classify_rgba([100, 100, 110, 255]), Pixel::Land);
    assert_eq!(classify_rgba([40, 140, 120, 255]), Pixel::Land);
    assert_eq!(classify_rgba([120, 100, 60, 255]), Pixel::Land);
}

/// Directions on a ring of the sphere at `colat` from the view, every 10°.
fn ring(view: Vec3, colat: f32) -> Vec<Vec3> {
    let t1 = Vec3::Y.cross(view).normalize();
    let t2 = view.cross(t1);
    (0..36)
        .map(|i| {
            let a = (i as f32 * 10.0).to_radians();
            view * colat.cos() + (t1 * a.cos() + t2 * a.sin()) * colat.sin()
        })
        .collect()
}

/// Land east of the meridian x = 0, plate 7.
fn east(d: Vec3) -> Option<u32> {
    (d.x > 0.0).then_some(7)
}

#[test]
fn a_capture_that_matches_the_cpu_agrees_away_from_its_coasts() {
    let dirs = ring(Vec3::Z, 0.5);
    let stats = compare_dirs(Vec3::Z, dirs, |d| Some(east(d)), east, 0.05, 1.0);
    // The ring crosses the coast twice; those two directions sit on it.
    assert_eq!(stats.near_boundary, 2);
    assert_eq!(stats.compared, 34);
    assert_eq!(stats.mask_agree, 34);
    assert_eq!(stats.plate_agree, 34);
    assert!(stats.mismatches.is_empty());
    assert_eq!(stats.compared_dirs.len(), 34);
}

#[test]
fn directions_off_the_face_or_unreadable_are_left_out() {
    let mut dirs = ring(Vec3::Z, 1.2);
    dirs.extend(ring(Vec3::Z, 0.3));
    // The wide ring lies past the view angle; the GPU reads nothing on the narrow ring's south
    // half (with the two points on its equator).
    let stats = compare_dirs(
        Vec3::Z,
        dirs,
        |d| (d.y > 0.0).then_some(east(d)),
        east,
        0.01,
        1.0,
    );
    assert_eq!(stats.unreadable, 19);
    assert_eq!(stats.compared + stats.near_boundary, 17);
}

#[test]
fn a_wrong_plate_is_a_mismatch_but_still_agrees_on_land() {
    let d = Vec3::new(0.3, 0.1, 1.0).normalize();
    let stats = compare_dirs(Vec3::Z, [d], |_| Some(Some(3)), east, 0.01, 1.0);
    assert_eq!(stats.compared, 1);
    assert_eq!(stats.mask_agree, 1);
    assert_eq!(stats.plate_agree, 0);
    assert_eq!(stats.mismatches, vec![(d, Some(7), Some(3))]);
    let ocean = compare_dirs(Vec3::Z, [d], |_| Some(None), east, 0.01, 1.0);
    assert_eq!(ocean.mask_agree, 0);
}

#[test]
fn a_sliver_inside_the_tolerance_marks_its_neighbours_as_boundary() {
    // A thin strip of land between the inner and outer probe rings.
    let d = Vec3::Z;
    let strip = |q: Vec3| (q.angle_between(d) > 0.018 && q.angle_between(d) < 0.022).then_some(1);
    assert!(near_boundary(d, 0.03, None, &mut { strip }));
    assert!(!near_boundary(d, 0.01, None, &mut { strip }));
    // Near the pole the probes use another tangent and still find the coast.
    let pole = Vec3::new(0.001, 1.0, 0.0).normalize();
    assert!(near_boundary(pole, 0.05, east(pole), &mut east));
}

#[test]
fn parity_stats_add_up() {
    let mut a = ParityStats::default();
    a.tally(Vec3::X, Some(1), Some(1));
    let mut b = ParityStats::default();
    b.tally(Vec3::Y, None, Some(2));
    b.unreadable = 2;
    b.near_boundary = 1;
    a.add(&b);
    assert_eq!(
        (
            a.compared,
            a.mask_agree,
            a.plate_agree,
            a.unreadable,
            a.near_boundary
        ),
        (2, 1, 1, 2, 1)
    );
    assert_eq!(a.mismatches, vec![(Vec3::Y, None, Some(2))]);
    assert_eq!(a.compared_dirs, vec![Vec3::X, Vec3::Y]);
}

#[test]
fn place_camera_orients_camera_and_sun() {
    let dir = std::env::temp_dir();
    let mut session = CaptureSession {
        app: App::new(),
        target: Handle::default(),
        interactive: false,
        assets: AssetFolder::new(&dir),
        game_sun: false,
    };
    let cam = session
        .app
        .world_mut()
        .spawn((GlobeCamera, Transform::default()))
        .id();
    let eye = Vec3::new(EARTH_RADIUS_KM as f32 + 1_000.0, 0.0, 0.0);

    // Without DirectionalLight, returns false and still positions camera + GlobeExaggeration.
    assert!(!session.place_camera(eye, Vec3::ZERO));
    assert!(
        session
            .app
            .world()
            .get_resource::<GlobeExaggeration>()
            .is_some()
    );
    assert_eq!(
        session
            .app
            .world()
            .get::<Transform>(cam)
            .unwrap()
            .translation,
        eye
    );

    // With DirectionalLight, game_sun true/false and target == ZERO vs oblique.
    let light = session
        .app
        .world_mut()
        .spawn((DirectionalLight::default(), Transform::default()))
        .id();
    session.game_sun = true;
    assert!(session.place_camera(eye, Vec3::ZERO));
    let sun_zero = session
        .app
        .world()
        .get::<Transform>(light)
        .unwrap()
        .translation;
    let target = Vec3::new(0.0, EARTH_RADIUS_KM as f32, 0.0);
    assert!(session.place_camera(eye, target));
    let sun_oblique = session
        .app
        .world()
        .get::<Transform>(light)
        .unwrap()
        .translation;
    assert_ne!(sun_zero, sun_oblique);
    session.game_sun = false;
    assert!(session.place_camera(eye, target));
}
