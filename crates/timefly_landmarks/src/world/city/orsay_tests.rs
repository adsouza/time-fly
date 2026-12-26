use super::*;
use crate::interiors::probe::{blocked, hits};

const ID: &str = "paris-musee-dorsay";

/// The building in its own frame.
fn built(year: i32, lod: Lod) -> Model {
    use timefly_core::{deep_time::YearsBp, landmarks::standing_at, landmarks::table::shipped};
    let entry = shipped().entries.iter().find(|e| e.id == ID).unwrap();
    let stage = standing_at(entry, YearsBp::of_year(year)).unwrap();
    let built = crate::models::build(&stage.params, &crate::Seat::default(), lod).unwrap();
    let mut m = Model::default();
    m.extend_placed(built, v2(0., QUAY), 0.);
    m
}

fn flight(m: &Model, way: &[[f32; 3]]) -> Option<Vec3> {
    let way: Vec<Vec3> = way.iter().map(|&p| p.into()).collect();
    way.windows(2).find_map(|w| blocked(m, w[0], w[1]))
}

/// In from the quay by any of the seven doors, over the hall, and out to the square under the
/// clock.
#[test]
fn the_fly_crosses_the_hall_from_the_quay_to_the_square() {
    for year in [1900, 1986] {
        for m in [Lod::Full, Lod::Mid].map(|l| built(year, l)) {
            for k in 0..BAYS {
                let x = bay(k);
                let way = [
                    [x, 7.5, 75.],
                    [x, 7.5, 27.],
                    [x, 9., 10.],
                    [x, 24., AXIS],
                    [44., 24., AXIS],
                    [44., 8., -8.6],
                    [72., 8., -8.6],
                    [100., 8., -8.6],
                ];
                assert_eq!(flight(&m, &way), None, "{year}, door {k}");
            }
        }
    }
}

/// The hall is as long, wide and high as the ministry of culture's record gives it: 138, 40, 32 m.
#[test]
fn the_hall_has_its_recorded_size() {
    let m = built(1986, Lod::Full);
    let from = Vec3::new(-20., 20., AXIS);
    let reach = |way: Vec3| {
        (0..2000)
            .map(|i| 0.1 * i as f32)
            .find(|t| hits(&m.colliders, from + way * *t, 0.05))
            .expect("a wall")
    };
    let long = reach(Vec3::X) + reach(Vec3::NEG_X);
    assert!((long - 138.).abs() < 1., "{long}");
    let high = from.y + reach(Vec3::Y) - FLOOR_Y;
    assert!((high - 32.).abs() < 0.7, "{high}");
    assert!((SIDES[1] - SIDES[0] - 40.).abs() < 1e-3);
}

/// No opening shows the sky: every look up and sideways from the hall and the vestibule meets a
/// face of the model.
#[test]
fn the_rooms_are_closed_overhead() {
    let m = built(1900, Lod::Full);
    let triangles: Vec<[Vec3; 3]> = m.triangles().collect();
    let meets = |from: Vec3, way: Vec3| {
        triangles.iter().any(|&[a, b, c]| {
            let (e, f) = (b - a, c - a);
            let h = way.cross(f);
            let k = e.dot(h);
            if k.abs() < 1e-9 {
                return false;
            }
            let o = from - a;
            let u = o.dot(h) / k;
            let q = o.cross(e);
            let w = way.dot(q) / k;
            u >= -1e-4 && w >= -1e-4 && u + w <= 1.0002 && f.dot(q) / k > 0.
        })
    };
    for from in [v(-40., 14., AXIS), v(38., 9., 5.), v(-21., 8., 27.)] {
        for i in 0..24 {
            for j in 1..6 {
                let (a, up) = (TAU * i as f32 / 24., 0.25 * j as f32);
                let way = v(a.cos(), up, a.sin()).normalize();
                assert!(meets(from, way), "from {from} along {way}");
            }
        }
    }
}

/// The trains and platforms go when the museum comes, and its towers stand at the east end.
#[test]
fn the_museum_takes_the_tracks_place() {
    let (station, museum) = (built(1900, Lod::Full), built(1986, Lod::Full));
    let carriage = Vec3::new(-50., 3., AXIS + 2.1);
    assert!(hits(&station.colliders, carriage, 0.1));
    assert!(!hits(&museum.colliders, carriage, 0.1));
    let tower = Vec3::new(-80., 12., AXIS + 5.);
    assert!(hits(&museum.colliders, tower, 0.1));
    assert!(!hits(&station.colliders, tower, 0.1));
    for m in [station, museum] {
        assert!(m.colliders.len() < 1_700, "{}", m.colliders.len());
    }
}
