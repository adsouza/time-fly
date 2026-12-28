use super::*;
use crate::terrain::tests::scene;
use timefly_core::{terrain::drawn_ground_m, transport::escalator::Roof};

const FOOT: DVec2 = DVec2::new(1_000., -2_000.);

fn hill(slope: f64) -> impl Fn(DVec2) -> f32 {
    move |p| (40. + (p.x - FOOT.x) * slope) as f32
}

fn flight(slope: f64, roof: Roof) -> Option<model::Built> {
    model::build(FOOT, FOOT + DVec2::X * 20., roof, hill(slope))
}

fn points(mesh: &Mesh) -> Vec<Vec3> {
    let points = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
    let points = points.as_float3().unwrap();
    points.iter().copied().map(Vec3::from).collect()
}

#[test]
fn an_escalator_needs_a_slope_and_dry_even_ground() {
    assert!(flight(0.25, Roof::Open).is_some());
    assert!(flight(0.02, Roof::Open).is_none(), "level");
    assert!(flight(-0.25, Roof::Open).is_none(), "downhill");
    assert!(flight(1.4, Roof::Open).is_none(), "a cliff");
    let built = |ground: &dyn Fn(DVec2) -> f32| {
        model::build(FOOT, FOOT + DVec2::X * 20., Roof::Open, ground).is_some()
    };
    let bump = |p: DVec2| {
        hill(0.25)(p)
            + if (p.x - FOOT.x - 10.).abs() < 2. {
                3.
            } else {
                0.
            }
    };
    assert!(!built(&bump), "a knoll in its way");
    let pond = |p: DVec2| {
        if p.x < FOOT.x + 5. {
            f32::INFINITY
        } else {
            hill(0.25)(p)
        }
    };
    assert!(!built(&pond), "its foot in water");
}

/// Through a whole step's travel the steps cover the climb without a gap, stay over the ground
/// and never rise through a plate.
#[test]
fn the_steps_fill_the_climb_and_slip_under_the_plates() {
    let ground = hill(0.3);
    let built = flight(0.3, Roof::Open).unwrap();
    let steps = points(&built.steps.mesh);
    let (low, high) = (built.steps.from.y, (20. + model::TREAD_M) * 0.3 + 40.);
    for part in 0..20 {
        let moving = Moving {
            from: built.steps.from,
            pitch: built.steps.pitch,
            down: false,
        };
        let shift = moving.pitch * (part as f32 / 20.) + moving.from;
        let at: Vec<_> = steps.iter().map(|&p| p + shift).collect();
        let first = at.iter().map(|p| p.x).fold(f32::MAX, f32::min);
        let last = at.iter().map(|p| p.x).fold(f32::MIN, f32::max);
        assert!(first <= moving.from.x + 0.01, "a gap at the foot");
        // The upper plate starts a step's length before the climb ends.
        assert!(
            last >= 20. - 1.1 - model::TREAD_M - 0.01,
            "a gap at the top"
        );
        for p in &at {
            if p.x < moving.from.x {
                assert!(p.y < low, "{p} over the lower plate");
            }
            assert!(p.y < high + 0.06, "{p} over the upper plate");
        }
        // The front edge of each tread stands clear of the hillside.
        let treads = at.iter().filter(|p| p.x > moving.from.x + 0.5 && p.x < 18.);
        for column in treads.map(|p| p.x) {
            let top = at.iter().filter(|p| (p.x - column).abs() < 0.01);
            let top = top.map(|p| p.y).fold(f32::MIN, f32::max);
            let floor = ground(FOOT + DVec2::X * f64::from(column));
            assert!(top > floor, "{column}: {top} under {floor}");
        }
    }
}

#[test]
fn the_steps_go_their_way_at_an_even_speed() {
    let mut moving = Moving {
        from: Vec3::new(1., 2., 3.),
        pitch: Vec3::new(0.4, 0.2, 0.),
        down: false,
    };
    let climb = |m: Moving, t| (m.at(t + 0.1) - m.at(t)).y;
    assert!(climb(moving, 0.2) > 0.);
    let speed = (moving.at(0.3) - moving.at(0.2)).length() / 0.1;
    assert!((f64::from(speed) - SPEED_M_S).abs() < 1e-3, "{speed}");
    moving.down = true;
    assert!(climb(moving, 0.2) < 0.);
}

/// The fly lands on the steps and is stopped by the balustrades and a roof, but flies between
/// them.
#[test]
fn an_escalator_is_solid_under_foot_and_open_above() {
    let floor = f64::from(hill(0.3)(FOOT + DVec2::X * 10.));
    for roof in [Roof::Open, Roof::Glass, Roof::Orange] {
        let built = flight(0.3, roof).unwrap();
        let hit = |y: f64, z: f64| {
            let p = DVec3::new(FOOT.x + 10., floor + y, FOOT.y + z);
            built.solids.iter().any(|o| o.holds(p, 0.05))
        };
        assert!(hit(-0.2, 0.), "the steps");
        assert!(hit(0.6, 0.7) && hit(0.6, -0.7), "the balustrades");
        assert!(!hit(1.5, 0.), "over the steps");
        let roofed = (270..320).any(|y| hit(f64::from(y) / 100., 0.));
        assert_eq!(roofed, roof != Roof::Open, "the roof");
        assert!(!hit(1., 1.5), "beside it");
    }
}

/// A ramp leads down to the grass from a plate that stands at a pavement's height, and none
/// into water.
#[test]
fn ramps_lead_from_the_plates_to_the_ground() {
    let paved = hill(0.3);
    let bare = |x: f64| f64::from(paved(FOOT + DVec2::X * x)) - 0.38;
    let on = |built: &model::Built, x: f64, y: f64| {
        let p = DVec3::new(FOOT.x + x, y, FOOT.y);
        built.solids.iter().any(|o| o.holds(p, 0.02))
    };
    let built = flight(0.3, Roof::Open).unwrap();
    for (x, name) in [(-1.5, "the foot"), (21.5, "the top")] {
        assert!(!on(&built, x, bare(x) + 0.25), "a step up at {name}");
    }
    assert!(on(&built, -0.1, bare(0.) + 0.3) && on(&built, 20.1, bare(20.) + 0.3));

    let pond = |p: DVec2| {
        if p.x < FOOT.x {
            f32::INFINITY
        } else {
            hill(0.3)(p)
        }
    };
    let built = model::build(FOOT, FOOT + DVec2::X * 20., Roof::Open, pond).unwrap();
    assert!(!on(&built, -0.2, bare(0.) + 0.3), "a ramp over water");
}

/// Beside a street the pavement hid the steps (render of Santander, 2026-12-28).
#[test]
fn an_escalator_stands_on_the_pavement() {
    let settings = LodSettings::region();
    let grid = scene::region(43.46, -3.8, 2026, |x, _| (60. + x * 0.2) as f32);
    let q = DVec2::new(30., 3.);
    let over = footing(&grid, &settings, q) - drawn_ground_m(&grid, &settings, q.x, q.y, 0);
    assert!((0.38..0.84).contains(&over), "{over}");
}

/// Dry ground a little uneven underfoot was taken for water, and nearly no escalator stood
/// (renders of Barcelona and Hong Kong, 2026-12-27).
#[test]
fn uneven_dry_ground_is_no_water() {
    let settings = LodSettings::region();
    let mut grid = scene::region(41.42, 2.155, 2026, |x, _| (200. + x * 0.2) as f32);
    let dry = Arc::get_mut(&mut grid).unwrap();
    dry.inner.ecology_mut().fill([0, 0, 255, 255]);
    let spots = || (0..200).map(|i| DVec2::new(f64::from(i) * 0.7, 3.));
    assert!(spots().all(|q| footing(&grid, &settings, q).is_finite()));

    let wet = Arc::get_mut(&mut grid).unwrap();
    wet.inner.water_level_m_mut().fill(250.);
    assert!(spots().all(|q| footing(&grid, &settings, q) == f32::INFINITY));
}
