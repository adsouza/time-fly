use super::*;
use timefly_core::landmarks::lines::{Era, Look};

fn piece(build: Build, condition: Condition, towers: bool) -> Piece {
    Piece {
        section: 3,
        era: Era::Ming,
        build,
        look: Look {
            condition,
            towers,
            caption: "Ming wall, built from 1474".into(),
        },
        // East along x for 200 m, from x = 100: the outer side faces north (-z).
        points: vec![DVec2::new(100.0, 0.0), DVec2::new(300.0, 0.0)],
        start_m: 100.0,
    }
}

fn flat(_: DVec2) -> f64 {
    50.0
}

fn triangles(m: &Model) -> Vec<[Vec3; 3]> {
    m.triangles().collect()
}

#[test]
fn faces_point_away_from_the_core() {
    let p = piece(Build::Masonry, Condition::Standing, true);
    let origin = DVec3::new(100.0, 50.0, 0.0);
    let (m, _) = piece_model(&p, Lod::Mid, origin, &flat);
    let mut checked = 0;
    for [a, b, c] in triangles(&m) {
        let n = (b - a).cross(c - a);
        if n.length() < 1e-6 {
            continue;
        }
        let centroid = (a + b + c) / 3.0;
        // Skip the towers (their own boxes) and the caps: a point whose x lies inside a tower's
        // footprint or at the ends.
        let x = centroid.x + 100.0;
        if (x - 160.0).abs() < 6.0 || (x - 320.0).abs() < 6.0 || x < 101.0 || x > 299.0 {
            continue;
        }
        // Outward means away from the wall's centre line (z = 0) or up.
        let away = Vec3::new(0.0, 0.0, centroid.z).normalize_or_zero();
        let up = Vec3::Y;
        let n = n.normalize();
        assert!(
            n.dot(away) > 0.3 || n.dot(up) > 0.3 || n.dot(away) < -0.3,
            "face {centroid} normal {n}"
        );
        // A face on the body's outer flank points north, the inner flank south.
        if centroid.y < 6.0 && centroid.z.abs() > 2.8 && n.y.abs() < 0.5 {
            assert!(n.z * centroid.z > 0.0, "flank {centroid} faces {n}");
        }
        checked += 1;
    }
    assert!(checked > 50, "{checked}");
}

#[test]
fn the_outer_parapet_faces_north() {
    let p = piece(Build::Masonry, Condition::Standing, false);
    let origin = DVec3::new(100.0, 50.0, 0.0);
    let (m, _) = piece_model(&p, Lod::Mid, origin, &flat);
    // The tallest parapet points (outer, 1.8 m over the 7 m top) are on the north side.
    let top = triangles(&m)
        .into_iter()
        .flatten()
        .filter(|v| v.y > 8.5)
        .collect::<Vec<_>>();
    assert!(!top.is_empty());
    assert!(top.iter().all(|v| v.z < 0.0 || (v.x - 60.0).abs() < 6.0));
}

#[test]
fn full_detail_adds_merlons_and_windows() {
    let p = piece(Build::Masonry, Condition::Standing, true);
    let origin = DVec3::new(100.0, 50.0, 0.0);
    let full = triangles(&piece_model(&p, Lod::Full, origin, &flat).0).len();
    let mid = triangles(&piece_model(&p, Lod::Mid, origin, &flat).0).len();
    let far = triangles(&piece_model(&p, Lod::Far, origin, &flat).0).len();
    assert!(full > 2 * mid, "{full} {mid}");
    assert!(mid > 2 * far, "{mid} {far}");
    let (m, _) = piece_model(&p, Lod::Full, origin, &flat);
    assert!(m.meshes().iter().any(|(c, _)| *c == OPENING));
}

#[test]
fn towers_stand_every_spacing_along_the_section() {
    // The piece runs from 100 m to 300 m along its section: one tower at 160 m.
    let p = piece(Build::Masonry, Condition::Standing, true);
    let (_, boxes) = piece_model(&p, Lod::Mid, DVec3::new(100.0, 50.0, 0.0), &flat);
    let towers: Vec<_> = boxes
        .iter()
        .filter_map(|o| match o {
            Obstacle::OrientedBox {
                centre_m, half_m, ..
            } if half_m.x == half_m.z => Some(*centre_m),
            _ => None,
        })
        .collect();
    assert_eq!(towers.len(), 1, "{towers:?}");
    assert!((towers[0].x - 160.0).abs() < 0.5, "{}", towers[0].x);
    // Earth walls have none.
    let e = piece(Build::Earth, Condition::Standing, false);
    let (_, boxes) = piece_model(&e, Lod::Mid, DVec3::new(100.0, 50.0, 0.0), &flat);
    assert!(
        boxes
            .iter()
            .all(|o| matches!(o, Obstacle::OrientedBox { half_m, .. } if half_m.x != half_m.z))
    );
}

#[test]
fn the_fly_cannot_pass_through_the_wall() {
    let p = piece(Build::Masonry, Condition::Standing, true);
    let (_, boxes) = piece_model(&p, Lod::Full, DVec3::new(100.0, 50.0, 0.0), &flat);
    for x in [110.0, 200.0, 290.0] {
        let inside = DVec3::new(x, 53.0, 0.5);
        assert!(
            boxes.iter().any(|o| o.contact(inside, 0.25).is_some()),
            "{x}"
        );
        let beside = DVec3::new(x, 53.0, 12.0);
        assert!(
            boxes.iter().all(|o| o.contact(beside, 0.25).is_none()),
            "{x}"
        );
        let above = DVec3::new(x, 70.0, 0.0);
        assert!(
            boxes.iter().all(|o| o.contact(above, 0.25).is_none()),
            "{x}"
        );
    }
}

#[test]
fn the_wall_climbs_with_the_ground() {
    let p = piece(Build::Masonry, Condition::Standing, false);
    let slope = |q: DVec2| 50.0 + 0.3 * (q.x - 100.0);
    let origin = DVec3::new(100.0, 50.0, 0.0);
    let (m, _) = piece_model(&p, Lod::Mid, origin, &slope);
    for v in triangles(&m).into_iter().flatten() {
        let g = slope(DVec2::new(f64::from(v.x) + 100.0, 0.0)) - 50.0;
        // Nothing hangs more than the sink below, or stands more than the wall and parapet
        // (plus a tower's lift) above, the ground under it.
        assert!(f64::from(v.y) > g - 2.0 - 3.5 * 0.3, "{v} over {g}");
        assert!(f64::from(v.y) < g + 7.0 + 1.8 + 3.0, "{v} over {g}");
    }
}

#[test]
fn ruins_are_lower_and_broken() {
    let standing = piece(Build::Masonry, Condition::Standing, true);
    let ruin = piece(Build::Masonry, Condition::Ruin, true);
    let origin = DVec3::new(100.0, 50.0, 0.0);
    let top = |p: &Piece| {
        let s = samples(p, &profile(p.build, p.look.condition), 4.0, SINK_M, &flat);
        s.iter().map(|x| x.top - x.ground).collect::<Vec<_>>()
    };
    let (a, b) = (top(&standing), top(&ruin));
    assert!(a.iter().all(|h| (h - 7.0).abs() < 1e-9));
    assert!(b.iter().all(|h| *h < 5.0));
    let spread = b.iter().cloned().fold(f64::NEG_INFINITY, f64::max)
        - b.iter().cloned().fold(f64::INFINITY, f64::min);
    assert!(spread > 0.5, "{spread}");
    // And deterministic.
    let m1 = triangles(&piece_model(&ruin, Lod::Full, origin, &flat).0);
    let m2 = triangles(&piece_model(&ruin, Lod::Full, origin, &flat).0);
    assert_eq!(m1, m2);
}
