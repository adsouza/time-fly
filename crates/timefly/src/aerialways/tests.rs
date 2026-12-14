use super::*;
use timefly_core::region::frame::RegionFrame;

fn line(id: u32) -> Line {
    lines().find(|l| l.id == id).unwrap()
}

fn frame(lat: f64, lon: f64) -> FrameBasis {
    RegionFrame {
        center: geo_to_render(latlon_to_geo(lat, lon)),
    }
    .basis()
}

#[test]
fn database_is_well_formed_and_unknown_dates_are_present_only() {
    let mut ids = std::collections::BTreeSet::new();
    for l in lines() {
        assert!(ids.insert(l.id));
        assert!(l.points.len() >= 2 && l.speed > 0.);
        assert_eq!(l.points[0][8], 0);
        assert_eq!(l.points.last().unwrap()[8], 0);
        assert!(l.active(CalendarYear::PRESENT));
        assert!(!l.active(CalendarYear(1911)));
        if l.opened == 0 {
            assert!(!l.active(CalendarYear(PRESENT_YEAR_CE - 1)));
        }
        let mut length = 0.;
        for pair in l.points.windows(2) {
            let pos = |p: &[u8; 9]| {
                let deg = |b: &[u8]| f64::from(i32::from_le_bytes(b.try_into().unwrap())) * 1e-7;
                latlon_to_geo(deg(&p[..4]), deg(&p[4..8])).0
            };
            let d = pos(&pair[0]).distance(pos(&pair[1])) * 6371000.;
            assert!(d > 1.);
            length += d;
        }
        assert!(length < 15000., "way {} beyond search margin", l.id);
    }
    assert_eq!(ids.len(), 3141);
    assert!(!ids.contains(&1383312630)); // under construction
}

#[test]
fn six_cities_open_in_stages_and_project_into_the_right_region() {
    for (lat, lon, openings) in [
        (40.759, -73.959, &[(22886820, 1976)][..]),
        (-22.951, -43.162, &[(29189291, 1912), (29189293, 1913)]),
        (4.603, -74.059, &[(360392328, 1955)]),
        (4.56, -74.15, &[(1383308360, 2018)]),
        (22.24, 114.174, &[(949698608, 1977), (949698609, 1977)]),
        (22.27, 113.91, &[(26351045, 2006)]),
        (19.51, -99.13, &[(732032987, 2021)]),
        (19.336, -99.019, &[(733415474, 2021), (971830671, 2021)]),
        (19.4, -99.21, &[(1185737684, 2024)]),
        (
            -16.50,
            -68.14,
            &[
                (303448772, 2014),
                (525274552, 2017),
                (656749456, 2018),
                (675876725, 2019),
            ],
        ),
    ] {
        for &(id, year) in openings {
            let l = line(id);
            assert!(
                !l.active(CalendarYear(year - 1)) && l.active(CalendarYear(year)),
                "{id}"
            );
            assert!(l.nearby(&frame(lat, lon), DVec2::ZERO).is_some(), "{id}");
            assert!(l.nearby(&frame(0., 0.), DVec2::ZERO).is_none());
        }
    }
}

#[test]
fn sugarloaf_span_sags_but_raises_both_ends_over_a_ridge() {
    let l = line(29189293);
    let ridge = |p: DVec2| (75. - (p.x - 300.).abs()).max(0.) as f32;
    let (mesh, wire) = model::build(l, &[DVec2::ZERO, DVec2::X * 600.], ridge);
    assert!(mesh.count_vertices() > 100);
    assert!(wire[wire.len() / 2][0].y < wire[0][0].y - 10.);
    for pair in &wire {
        for p in pair {
            assert!(p.y >= ridge(p.xz().as_dvec2()) + 10.);
        }
    }
}

#[test]
fn trams_reverse_in_pairs_and_gondolas_turn_without_jumping() {
    let wires = vec![
        [Vec3::new(-3., 0., 0.), Vec3::new(3., 0., 0.)],
        [Vec3::new(-3., 60., 80.), Vec3::new(3., 60., 80.)],
    ];
    let mut l = line(22886820);
    l.id = 0;
    l.speed = 5.;
    let cars = Run::cars(wires.clone(), l);
    assert_eq!(cars.len(), 2);
    for (t, z) in [(0., 0.), (16., 40.), (32., 80.), (48., 40.), (64., 0.)] {
        let a = cars[0].pose(t);
        let b = cars[1].pose(t);
        assert!((a.translation.z - z).abs() < 0.01);
        assert!((b.translation.z - (80. - z)).abs() < 0.01);
        assert_eq!(a.translation.x, -3.);
        assert_eq!(b.translation.x, 3.);
        assert_eq!(a.rotation * Vec3::Y, Vec3::Y);
    }
    l.tram = false;
    let cars = Run::cars(wires, l);
    let mut prev = cars[0].pose(0.).translation;
    let mut returned = false;
    for i in 1..=500 {
        let p = cars[0].pose(i as f64 * 0.1).translation;
        assert!(p.distance(prev) <= 0.501);
        returned |= p.x > 2.99 && p.z < 20.;
        prev = p;
    }
    assert!(returned);
}
