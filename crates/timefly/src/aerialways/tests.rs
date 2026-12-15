use super::*;

fn line(id: u32) -> Line {
    lines().find(|l| l.id == id).unwrap()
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
