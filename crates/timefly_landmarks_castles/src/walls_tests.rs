use super::*;
use timefly_core::landmarks::lines::{Era, Look};

fn piece(build: Build, condition: Condition, towers: bool) -> Piece {
    Piece {
        section: 3,
        era: Era::Ming,
        build,
        look: Look {
            era: Era::Ming,
            condition,
            towers,
            caption: "Ming wall, built from 1474".into(),
        },
        // East along x for 200 m, from x = 100: the outer side faces north (-z).
        points: vec![DVec2::new(100.0, 0.0), DVec2::new(300.0, 0.0)],
        start_m: 100.0,
        before: None,
        after: None,
        inside: None,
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
fn a_city_walls_outer_parapet_faces_away_from_its_town() {
    // The town lies north of the run, so the outer parapet is on the south (+z), whichever way
    // the run is traced; with no town it faces north.
    for (points, inside, south) in [
        (
            vec![DVec2::new(100.0, 0.0), DVec2::new(300.0, 0.0)],
            Some(DVec2::new(200.0, -500.0)),
            true,
        ),
        (
            vec![DVec2::new(300.0, 0.0), DVec2::new(100.0, 0.0)],
            Some(DVec2::new(200.0, -500.0)),
            true,
        ),
        (
            vec![DVec2::new(300.0, 0.0), DVec2::new(100.0, 0.0)],
            Some(DVec2::new(200.0, 500.0)),
            false,
        ),
        (
            vec![DVec2::new(300.0, 0.0), DVec2::new(100.0, 0.0)],
            None,
            false,
        ),
    ] {
        let p = Piece {
            points,
            inside,
            build: Build::Rampart,
            era: Era::City,
            ..piece(Build::Masonry, Condition::Standing, false)
        };
        let origin = DVec3::new(100.0, 50.0, 0.0);
        let (m, _) = piece_model(&p, Lod::Mid, origin, &flat);
        let tall = triangles(&m)
            .into_iter()
            .flatten()
            .fold(0.0f32, |a, v| a.max(v.y));
        let top: Vec<_> = triangles(&m)
            .into_iter()
            .flatten()
            .filter(|v| v.y > tall - 0.3)
            .collect();
        assert!(!top.is_empty());
        let mean_z = top.iter().map(|v| v.z).sum::<f32>() / top.len() as f32;
        assert_eq!(mean_z > 0.0, south, "{inside:?}: mean z {mean_z}");
    }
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

/// The vertex positions of `m`'s meshes in `colour`.
fn positions(m: &Model, colour: [u8; 3]) -> Vec<Vec3> {
    use bevy_mesh::VertexAttributeValues;
    m.meshes()
        .iter()
        .filter(|(c, _)| *c == colour)
        .flat_map(|(_, mesh)| match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
            Some(VertexAttributeValues::Float32x3(v)) => v.iter().map(|p| Vec3::from(*p)).collect(),
            _ => Vec::new(),
        })
        .collect()
}

#[test]
fn hollow_towers_open_onto_the_walkway_even_worn() {
    let origin = DVec3::new(100.0, 50.0, 0.0);
    for (condition, walk) in [(Condition::Standing, 7.0), (Condition::Worn, 6.4)] {
        let p = piece(Build::Masonry, condition, true);
        let (m, _) = piece_model(&p, Lod::Full, origin, &flat);
        let open = positions(&m, OPENING);
        // The tower at 160 m along (x = 60 in mesh space), half-size 5: a doorway's sill on
        // each face the walkway runs into, at the walkway's height.
        for face in [55.0, 65.0] {
            assert!(
                open.iter()
                    .any(|v| (v.x - face).abs() < 0.1 && (v.y - walk).abs() < 0.01),
                "{condition:?} door at x {face}"
            );
        }
        // And windows beside them, worn or not.
        assert!(
            open.iter().any(|v| v.y > walk + 2.0),
            "{condition:?} windows"
        );
    }
}

#[test]
fn solid_platforms_have_steps_up_from_the_walkway() {
    let p = piece(Build::Masonry, Condition::Standing, false);
    let origin = DVec3::new(100.0, 50.0, 0.0);
    let (m, _) = piece_model(&p, Lod::Full, origin, &flat);
    // Over the walkway's middle (the parapets stand at |z| > 2.2) and outside the platform's
    // 4 m half-size, only steps rise above the walkway.
    let steps: Vec<_> = triangles(&m)
        .into_iter()
        .flatten()
        .filter(|v| v.z.abs() < 1.0 && v.y > 7.1 && (v.x - 60.0).abs() > 4.05)
        .collect();
    assert!(!steps.is_empty());
    assert!(
        steps
            .iter()
            .all(|v| (v.x - 60.0).abs() < 4.0 + 0.7 * 4.0 + 0.01)
    );
    let mid = piece_model(&p, Lod::Mid, origin, &flat).0;
    assert!(
        triangles(&mid)
            .into_iter()
            .flatten()
            .all(|v| !(v.z.abs() < 1.0 && v.y > 7.1 && (v.x - 60.0).abs() > 4.05))
    );
}

#[test]
fn the_ditch_slopes_from_the_crest_to_the_ground_beyond() {
    let origin = DVec3::new(100.0, 50.0, 0.0);
    for (lod, lift) in [(Lod::Full, 0.05), (Lod::Mid, 0.3), (Lod::Far, 1.0)] {
        let p = piece(Build::Trench, Condition::Ruin, false);
        let (m, _) = piece_model(&p, lod, origin, &flat);
        let ditch = positions(&m, DITCH);
        assert!(!ditch.is_empty(), "{lod:?}");
        // On the outer (north) side only, out to 6 m past the bank's 4 m half-foot.
        assert!(ditch.iter().all(|v| v.z < 0.0), "{lod:?}");
        let far = ditch.iter().map(|v| -v.z).fold(0.0, f32::max);
        assert!((far - 10.0).abs() < 0.01, "{lod:?} {far}");
        // Its far edge just over the ground; its near edge on the 0.9 m crest.
        assert!(
            ditch
                .iter()
                .any(|v| (v.z + 10.0).abs() < 0.01 && (f64::from(v.y) - lift).abs() < 1e-3),
            "{lod:?}"
        );
        assert!(ditch.iter().any(|v| (v.y - 0.9).abs() < 1e-3), "{lod:?}");
    }
}

#[test]
fn pieces_meeting_at_a_bend_share_a_mitred_cross_section() {
    let corner = DVec2::new(300.0, 0.0);
    let a = Piece {
        after: Some(DVec2::new(400.0, 100.0)),
        ..piece(Build::Earth, Condition::Standing, false)
    };
    let b = Piece {
        points: vec![corner, DVec2::new(400.0, 100.0)],
        start_m: 300.0,
        before: Some(DVec2::new(100.0, 0.0)),
        after: None,
        ..piece(Build::Earth, Condition::Standing, false)
    };
    let prof = profile(Build::Earth, Condition::Standing);
    let (sa, sb) = (
        samples(&a, &prof, 4.0, SINK_M, &flat),
        samples(&b, &prof, 4.0, SINK_M, &flat),
    );
    let (end, start) = (sa.last().unwrap(), sb.first().unwrap());
    assert_eq!(end.p, start.p);
    assert!(end.n.distance(start.n) < 1e-12, "{} {}", end.n, start.n);
    // Turned 45°: the normal bisects the bend, lengthened so both faces keep their width.
    let want = 1.0 / (std::f64::consts::PI / 8.0).cos();
    assert!((end.n.length() - want).abs() < 1e-9, "{}", end.n.length());
    // A free end stays square.
    assert!((sa[0].n.length() - 1.0).abs() < 1e-12);
}

#[test]
fn a_city_rampart_stands_twelve_metres_with_wide_bastions() {
    let p = Piece {
        era: Era::City,
        ..piece(Build::Rampart, Condition::Standing, false)
    };
    let origin = DVec3::new(100.0, 50.0, 0.0);
    let (m, boxes) = piece_model(&p, Lod::Mid, origin, &flat);
    let top = triangles(&m)
        .iter()
        .flatten()
        .map(|v| v.y)
        .fold(f32::MIN, f32::max);
    // The parapet stands on the 12 m walkway; the bastions rise a metre past it.
    assert!((13.0..15.5).contains(&top), "{top}");
    // The bastions' boxes are 20 m square, wider than the 15 m foot.
    assert!(boxes.iter().any(|b| matches!(
        b,
        timefly_core::flight::obstacles::Obstacle::OrientedBox { half_m, .. } if half_m.x >= 9.0 && half_m.z >= 9.0
    )));
    assert_eq!(
        timefly_core::works::wall_reserve_m(Build::Rampart),
        timefly_core::works::RAMPART_RESERVE_M
    );
}

/// A standing Roman curtain at full detail is faced with coursed sandstone on both flanks,
/// between its battered faces, and capped with stones across its top; nearer tiers than full
/// show only the core.
#[test]
fn a_roman_curtain_is_faced_with_coursed_stone_at_full_detail() {
    let mut p = piece(Build::RomanCurtain, Condition::Standing, true);
    p.era = Era::Roman;
    p.look.era = Era::Roman;
    let origin = DVec3::new(100.0, 50.0, 0.0);
    let facing = [
        [118, 115, 100],
        [133, 128, 110],
        [143, 136, 117],
        [124, 122, 107],
    ];
    let stones = |lod| -> Vec<Vec3> {
        let (m, _) = piece_model(&p, lod, origin, &flat);
        facing.iter().flat_map(|&c| positions(&m, c)).collect()
    };
    let full = stones(Lod::Full);
    assert!(full.len() > 1000, "{}", full.len());
    // The curtain stands 4.4 m; its faces lean in from 1.55 m to 1.13 m.
    let flank = |z: f32| full.iter().filter(|q| q.z * z > 1.1 && q.y < 4.4).count();
    assert!(flank(1.0) > 100 && flank(-1.0) > 100);
    for q in &full {
        assert!(q.z.abs() < 1.6 && (-0.01..4.5).contains(&q.y), "{q}");
        assert!(
            q.z.abs() > 1.1 || q.y > 4.39,
            "a stone inside the core at {q}"
        );
    }
    assert!(full.iter().any(|q| q.y > 4.42), "no cap stones");
    assert!(stones(Lod::Mid).is_empty());
}
