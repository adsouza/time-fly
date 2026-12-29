use super::*;
use bevy_mesh::VertexAttributeValues;
use timefly_core::landuse::crops::Crop;
use timefly_core::settlement::farm_work::{Combine, Left, Tractor};

const TRACTORS: [Tractor; 4] = [Tractor::Steel, Tractor::Open, Tractor::Cab, Tractor::Modern];
const COMBINES: [Combine; 4] = [Combine::Open, Combine::Cab, Combine::Large, Combine::Paddy];

fn vectors(mesh: &Mesh, attribute: bevy_mesh::MeshVertexAttribute) -> Vec<Vec3> {
    match mesh.attribute(attribute) {
        Some(VertexAttributeValues::Float32x3(v)) => v.iter().map(|v| Vec3::from(*v)).collect(),
        _ => panic!("no vectors"),
    }
}

fn points(mesh: &Mesh) -> Vec<Vec3> {
    vectors(mesh, Mesh::ATTRIBUTE_POSITION)
}

fn machines() -> Vec<(String, Model)> {
    let driver = Driver::at(42., -93., CalendarYear(1950), 0.3);
    let tractors = TRACTORS.map(|kind| {
        (
            format!("{kind:?} tractor"),
            tractor(kind, TRACTOR_PAINTS[0], driver),
        )
    });
    let combines = COMBINES.into_iter().flat_map(|kind| {
        HEADERS.map(|crop| {
            (
                format!("{kind:?} combine for {crop:?}"),
                combine(kind, crop, 0.4, driver),
            )
        })
    });
    tractors.into_iter().chain(combines).collect()
}

#[test]
fn machines_stand_on_their_wheels() {
    for (name, model) in machines() {
        for wheels in &model.wheels {
            let low = points(&wheels.mesh)
                .iter()
                .fold(f32::MAX, |low, p| low.min(p.y));
            assert!(
                (low + wheels.at.y).abs() < 0.05,
                "{name}: {low} {}",
                wheels.at.y
            );
        }
        for mesh in [&model.body, &model.tool] {
            let low = points(mesh).iter().fold(f32::MAX, |low, p| low.min(p.y));
            assert!(low > -0.09, "{name}: {low}");
        }
        assert!((1.5..12.).contains(&model.length), "{name}");
        assert!(model.base.abs() > 1.2 && model.track > 0.4, "{name}");
    }
}

#[test]
fn every_vertex_has_a_colour_and_a_normal() {
    for (name, model) in machines() {
        let spinning = model.wheels.iter().chain(&model.reel).map(|s| &s.mesh);
        for mesh in spinning.chain([&model.body, &model.tool]) {
            let n = mesh.count_vertices();
            assert!(n > 100 && n.is_multiple_of(3) && n < 90_000, "{name}: {n}");
            let Some(VertexAttributeValues::Float32x4(colours)) =
                mesh.attribute(Mesh::ATTRIBUTE_COLOR)
            else {
                panic!("{name}: no colours");
            };
            assert_eq!(colours.len(), n);
            assert!(
                vectors(mesh, Mesh::ATTRIBUTE_NORMAL)
                    .iter()
                    .all(|v| (v.length() - 1.).abs() < 1e-3 || *v == Vec3::ZERO)
            );
        }
    }
}

#[test]
fn the_solid_boxes_hold_the_model() {
    for (name, model) in machines() {
        let near = |p: Vec3| {
            model
                .solid
                .iter()
                .any(|(middle, half)| (p - *middle).abs().cmple(*half + 0.35).all())
        };
        let all = points(&model.body);
        let out = all.iter().filter(|p| !near(**p)).count();
        assert!(out * 50 < all.len(), "{name}: {out} of {}", all.len());
    }
}

/// The room each machine takes on its field holds all of it, whichever way it turns.
#[test]
fn machines_fit_the_room_they_ask_for() {
    let driver = Driver::at(0., 0., CalendarYear(1950), 0.);
    for kind in COMBINES {
        let model = combine(kind, Crop::Wheat, 0., driver);
        let reach = combine_reach(kind);
        let header = points(&model.tool)
            .iter()
            .fold(0f32, |w, p| w.max(p.z.abs()));
        let width = f64::from(header) * 2.;
        assert!(
            (0. ..0.6).contains(&(width - reach.width)),
            "{kind:?}: {width} {reach:?}"
        );
        assert!(
            f64::from(points(&model.tool)[0].x) < knife_m(kind) + 1.,
            "{kind:?}"
        );
        assert!(model.reel.is_some());
        assert!(combine(kind, Crop::Corn, 0., driver).reel.is_none());
    }
    for kind in TRACTORS {
        let model = tractor(kind, TRACTOR_PAINTS[1], driver);
        let harrow = points(&model.tool)
            .iter()
            .fold(0f32, |w, p| w.max(p.z.abs()));
        let width = f64::from(harrow) * 2.;
        assert!((width - tractor_reach(kind).width).abs() < 0.6, "{kind:?}");
        // It hangs behind the wheels.
        assert!(points(&model.tool).iter().all(|p| p.x < 0.), "{kind:?}");
    }
}

#[test]
fn drivers_dress_for_the_sun() {
    let brim = |lat, lon| {
        matches!(
            Driver::at(lat, lon, CalendarYear(1950), 0.1).worn.hat,
            Hat::Wide(_)
        )
    };
    assert!(brim(30.8, 75.8) && !brim(52., 0.5));
    let shirt = |roll| Driver::at(52., 0.5, CalendarYear(1950), roll).shirt;
    assert_ne!(shirt(0.1), shirt(0.5));
    assert_eq!(shirt(1.), shirt(0.));
}

/// Machines without a cab have someone at the wheel, in their seat.
#[test]
fn those_in_the_open_are_driven() {
    for (name, model) in machines() {
        let open = ["Steel", "Open", "Paddy"]
            .iter()
            .any(|k| name.starts_with(k));
        assert_eq!(model.driver.is_some(), open, "{name}");
        let Some(Figure { body, head }) = model.driver else {
            continue;
        };
        let body = points(&body);
        let low = body.iter().fold(f32::MAX, |low, p| low.min(p.y));
        assert!((0.9..1.2).contains(&(head.neck.y - low)), "{name}: {low}");
        assert!(
            body.iter().all(|p| (p.z - head.neck.z).abs() < 0.5),
            "{name}"
        );
    }
}

#[test]
fn bales_are_as_big_as_they_say_and_face_outward() {
    for left in Left::ALL {
        for hay in [false, true] {
            let place = Transform::from_xyz(3., 2., -5.).with_rotation(Quat::from_rotation_y(0.7));
            let mesh = bales::pile(left, hay, &[(place, 4)], 11);
            let back = place.compute_affine().inverse();
            let own: Vec<Vec3> = points(&mesh)
                .iter()
                .map(|p| back.transform_point3(*p))
                .collect();
            let (low, high) = own
                .iter()
                .fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(l, h), p| {
                    (l.min(*p), h.max(*p))
                });
            let size = high - low;
            assert!(
                (size - left.size()).abs().max_element() < 0.4,
                "{left:?}: {size} {}",
                left.size()
            );
            assert!((-0.1..0.02).contains(&low.y), "{left:?}: {}", low.y);
            let normals = vectors(&mesh, Mesh::ATTRIBUTE_NORMAL);
            for (p, n) in points(&mesh)
                .as_chunks::<3>()
                .0
                .iter()
                .zip(normals.as_chunks::<3>().0)
            {
                let face = (p[1] - p[0]).cross(p[2] - p[0]);
                if face.length() > 1e-5 {
                    assert!(face.normalize().dot(n[0]) > 0.2, "{left:?}: {face} {n:?}");
                }
            }
        }
    }
}

#[test]
fn a_field_of_bales_stays_cheap() {
    let places: Vec<_> = (0..220)
        .map(|k| (Transform::from_xyz(k as f32 * 4., 0., 0.), k))
        .collect();
    for left in Left::ALL {
        let corners = bales::pile(left, false, &places, 1).count_vertices();
        assert!(corners / 3 < 160_000, "{left:?}: {corners}");
    }
}

#[test]
fn straw_lies_in_a_low_ridge() {
    let line: Vec<Vec3> = (0..20).map(|k| Vec3::new(k as f32 * 2., 1., 4.)).collect();
    let mesh = bales::windrows(&[line], 0.7);
    for (p, n) in points(&mesh)
        .iter()
        .zip(vectors(&mesh, Mesh::ATTRIBUTE_NORMAL))
    {
        assert!(p.y < 1.35 && p.y > 0.9 && (p.z - 4.).abs() < 1.1, "{p}");
        assert!(n.y > 0.);
    }
    assert_eq!(mesh.count_vertices(), 19 * 4 * 6);
}

#[test]
fn the_straws_texture_is_neither_flat_nor_dark() {
    let shades: Vec<f32> = (0..64 * 64)
        .map(|k| bales::straw_texel((k % 64) as f32 / 64., (k / 64) as f32 / 64.).shade[0])
        .collect();
    let mean = shades.iter().sum::<f32>() / shades.len() as f32;
    let spread = shades.iter().map(|s| (s - mean).powi(2)).sum::<f32>() / shades.len() as f32;
    assert!((0.6..0.9).contains(&mean), "{mean}");
    assert!(spread.sqrt() > 0.05, "{spread}");
}
