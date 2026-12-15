use super::*;
use timefly_core::region::frame::RegionFrame;
use timefly_core::transport::cable::Line;

fn line(id: u32) -> Line {
    lines().find(|l| l.id == id).unwrap()
}

fn fit(l: &Line) -> Car {
    let degrees = |b: &[u8]| f64::from(i32::from_le_bytes(b.try_into().unwrap())) * 1e-7;
    let p = l.out[0];
    let basis = RegionFrame {
        center: geo_to_render(latlon_to_geo(degrees(&p[..4]), degrees(&p[4..8]))),
    }
    .basis();
    let path = |row: &[[u8; 9]]| {
        let points: Vec<_> = row
            .iter()
            .map(|p| (project(&basis, p).unwrap(), p[8]))
            .collect();
        let mut mesh = Structure::default();
        let path = Path::fit(
            &points,
            DVec2::ZERO,
            &mut mesh,
            &mut HashSet::new(),
            l.kind,
            |p| (p.x * 0.1) as f32,
        );
        assert!(path.length() > 35. && path.length() < 6000., "{}", l.id);
        // A return path can be wholly underground (Tsukubasan). The
        // outbound path still needs visible track and a moving car.
        assert_eq!(
            mesh.mesh().is_some(),
            row[1..].iter().any(|p| p[8] != TUNNEL),
            "{}",
            l.id
        );
        path
    };
    Car::new(
        l.kind,
        l.id,
        path(l.out),
        (!l.back.is_empty()).then(|| path(l.back)),
    )
}

#[test]
fn every_baked_line_has_visible_rails_and_a_moving_car() {
    let mut seen = HashSet::new();
    for l in lines() {
        assert!(seen.insert(l.id));
        assert!(l.runs(CalendarYear::PRESENT));
        if l.opened == 0 {
            assert!(!l.runs(CalendarYear(PRESENT_YEAR_CE - 1)));
        }
        let car = fit(&l);
        assert!(
            car.out.knots.windows(2).any(|pair| {
                let distance = (pair[0].0 + pair[1].0) * 0.5;
                (4.0..car.out.length() - 4.).contains(&distance) && !car.out.sample(distance).1
            }),
            "no visible car on {}",
            l.id
        );
        let start = -car.phase * 2. * (car.travel + DWELL);
        let a = car.pose(start).0;
        let b = car.pose(start + car.travel * 0.5).0;
        assert!(a.translation.distance(b.translation) > 1., "{}", l.id);
        for t in [
            start,
            start + 0.5 * car.travel,
            start + car.travel + 5.,
            start + 1.6 * car.travel + DWELL,
        ] {
            let pose = car.pose(t).0;
            assert!(pose.translation.is_finite() && pose.rotation.is_normalized());
        }
    }
    assert_eq!(seen.len(), 650);
}

#[test]
fn dated_cable_lines_open_and_turn_at_their_terminals() {
    for (id, year) in [
        (775883309, 1878),
        (680987097, 1888),
        (680987101, 1957),
        (4338940, 1888),
        (16551175, 1902),
        (27254600, 1901),
        (28555379, 1929),
        (334709716, 1900),
        (1378927509, 1885),
        (1378960265, 1884),
        (1378977865, 1892),
    ] {
        let l = line(id);
        assert!(!l.runs(CalendarYear(year - 1)) && l.runs(CalendarYear(year)));
        let car = fit(&l);
        assert!(car.mesh().count_vertices() > 100);
        let leg = car.travel + DWELL;
        for t in [car.travel, leg, leg + car.travel, 2. * leg] {
            let t = t - 2. * leg * car.phase;
            let before = car.pose(t - 0.001).0;
            let after = car.pose(t + 0.001).0;
            assert!(
                before.translation.distance(after.translation) < 0.02,
                "{id}"
            );
            assert!(before.local_x().dot(*after.local_x()) > 0.999);
        }
    }
}

#[test]
fn shuttle_holds_its_pitch_and_disappears_in_tunnels() {
    let points = [
        (DVec2::ZERO, 0),
        (DVec2::X * 40., 0),
        (DVec2::X * 60., TUNNEL),
        (DVec2::X * 100., 0),
    ];
    let path = Path::fit(
        &points,
        DVec2::ZERO,
        &mut Structure::default(),
        &mut HashSet::new(),
        Kind::Funicular,
        |p| p.x as f32 * 0.25,
    );
    let car = Car::new(Kind::Funicular, 0, path, None);
    let (a, hidden) = car.pose(0.);
    assert!(!hidden && a.local_x().y > 0.2);
    assert!(car.pose(car.travel * 0.5).1);
    assert!(car.pose(car.travel * 1.5 + DWELL).1);
    let b = car.pose(car.travel).0;
    assert!(b.translation.y > a.translation.y + 20.);
    assert_eq!(car.pose(car.travel + 4.).0.translation, b.translation);
    assert!(
        car.pose(car.travel * 2. + DWELL)
            .0
            .translation
            .distance(a.translation)
            < 0.001
    );
}

#[test]
fn shared_tracks_draw_once_and_tunnel_returns_stay_hidden() {
    let mut drawn = HashSet::new();
    for first in [true, false] {
        let mut mesh = Structure::default();
        let mut points = [(DVec2::ZERO, 0), (DVec2::X * 120., 0)];
        if !first {
            points.reverse();
        }
        let path = Path::fit(
            &points,
            DVec2::ZERO,
            &mut mesh,
            &mut drawn,
            Kind::Mason,
            |_| 0.,
        );
        assert_eq!(mesh.mesh().is_some(), first);
        assert_eq!(path.length(), 120.);
    }
    let car = fit(&line(34014835));
    let start = -car.phase * 2. * (car.travel + DWELL);
    assert!(car.pose(start + car.travel * 1.5 + DWELL).1);
}

#[test]
fn cable_car_collision_covers_the_cabin_and_stops_at_the_ends() {
    for kind in [Kind::Funicular, Kind::California, Kind::Hyde, Kind::Mason] {
        let mut boxes = vec![];
        body(&model::car(kind)).publish(default(), GlobalTransform::IDENTITY, 0., &mut boxes);
        let solid = |x| {
            boxes
                .iter()
                .any(|o| o.holds(bevy::math::DVec3::new(x, 1.5, 0.), 0.1))
        };
        assert!(solid(0.) && !solid(5.), "{kind:?}");
    }
}

#[test]
fn supports_clear_both_cable_tracks_but_can_stand_over_tunnels() {
    let path = |z| Path {
        knots: vec![
            (0., Vec3::new(0., 0., z), false),
            (20., Vec3::new(20., 2., z), false),
            (40., Vec3::new(40., 2., z), true),
        ],
    };
    for kind in [Kind::Funicular, Kind::Hyde] {
        let car = Car::new(kind, 1, path(0.), Some(path(20.)));
        let mut beds = urban::Beds::default();
        car.reserve_beds(&mut beds);
        for z in [0., 20.] {
            assert!(!beds.clear(Vec3::new(10., 9., z), 8., 2.6));
            assert!(beds.clear(Vec3::new(30., 9., z), 8., 2.6));
            let road_column = |x| beds.overlaps_box(Vec3::new(x, 5., z), Vec3::new(1., 4., 1.), 0.);
            assert!(road_column(10.));
            assert!(!road_column(30.));
        }
    }
}
