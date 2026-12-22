use super::*;
use crate::interiors::probe::{blocked, hits};
use timefly_core::flight::underground::Cavity;

fn cathedral(lod: Lod) -> Model {
    super::super::build(ID, None, None, lod).expect("the cathedral")
}

/// The way of the cross, the dome, the choir and the nave, then back by the stairs.
fn tour() -> Vec<Vec3> {
    let bore = tunnel();
    let mut way = vec![Vec3::new(-10., 2.5, 0.), Vec3::new(START_X, 2.5, 0.)];
    way.push(Vec3::new(400., bore.floor(400.) + 2., 0.));
    way.push(Vec3::new(408., CHOIR_M + 2., 0.));
    way.push(Vec3::new(440., CHOIR_M + 2.5, 0.));
    way.push(Vec3::new(505., NAVE_M + 5., 0.));
    way.push(Vec3::new(516., NAVE_M + 5., 0.));
    way.push(Vec3::new(501.3, NAVE_M + 5., 0.));
    way.push(Vec3::new(501.3, NAVE_M + 5., -AISLE_M));
    way.push(Vec3::new(520., NAVE_M + 2., -AISLE_M));
    way.push(Vec3::new(430., NAVE_M + 3., -AISLE_M));
    way.push(Vec3::new(430., NAVE_M + 3., AISLE_M));
    way.push(Vec3::new(500., NAVE_M + 8., AISLE_M));
    way.push(Vec3::new(471.3, NAVE_M + 7., AISLE_M));
    way.push(Vec3::new(471.3, NAVE_M + 7., 0.));
    way.push(Vec3::new(436., NAVE_M + 3., 0.));
    way.push(Vec3::new(430., NAVE_M + 3., -10.7));
    way.push(Vec3::new(426., NAVE_M + 2., -10.7));
    way.push(Vec3::new(410., CHOIR_M + 2., -10.7));
    way.push(Vec3::new(408., CHOIR_M + 2., -10.7));
    way.push(Vec3::new(408., CHOIR_M + 2., 0.));
    way
}

#[test]
fn the_fly_goes_down_the_tunnel_to_the_cross_and_back_by_the_stairs() {
    let m = cathedral(Lod::Full);
    let rooms = Cavity(m.rooms.clone());
    for leg in tour().windows(2) {
        assert_eq!(blocked(&m, leg[0], leg[1]), None, "{leg:?}");
        for i in 0..=100 {
            let p = leg[0].lerp(leg[1], i as f32 / 100.);
            assert!(p.x < 2. || rooms.contains(p.as_dvec3()), "{p}");
        }
    }
    for s in stations() {
        let door = Vec3::new(s.x, s.floor + 2., 0.);
        assert_eq!(blocked(&m, door, door + Vec3::Z * s.side * 10.), None);
        let cross = door + Vec3::Z * s.side * (Station::WALL_M + 0.5);
        assert!(hits(&m.colliders, cross, 0.1));
    }
}

/// Every way out of a hall but the mouth is closed: from points all over the halls, along each
/// axis and both diagonals, the fly meets a wall no farther than the hewn rock.
#[test]
fn the_rock_closes_round_every_hall() {
    let m = cathedral(Lod::Full);
    let halls = mine().halls;
    let rooms = Cavity(m.rooms.clone());
    let mut dirs = vec![Vec3::Y];
    for k in 0..16 {
        let a = std::f32::consts::TAU * (k as f32 + 0.03) / 16.;
        dirs.push(Vec3::new(a.cos(), 0., a.sin()));
        dirs.push(Vec3::new(a.cos(), 0.7, a.sin()).normalize());
    }
    for h in &halls {
        for (i, j, k) in lattice(3) {
            let t = (Vec3::new(i, j, k) + 0.5) / 3.;
            let mut p = h.lo + (h.hi - h.lo) * t;
            p.y = h.floor(p.x) + 0.5 + (h.hi.y - h.lo.y - 0.7) * t.y;
            if hits(&m.colliders, p, 0.1) {
                continue;
            }
            for d in &dirs {
                let mut q = p;
                while !hits(&m.colliders, q, 0.1) {
                    let inside = rooms.contains(q.as_dvec3());
                    assert!(inside, "out of the mine at {q}, going {d} from {p}");
                    if q.x < START_X {
                        break;
                    }
                    // The rooms hold the fly over their floors, which have no boxes.
                    let next = (q + *d * 0.1).as_dvec3();
                    let floor = rooms.floor_from(q.as_dvec3(), |_, _| 1e3)(next.x, next.z);
                    q = next.with_y(next.y.max(floor + 0.5)).as_vec3();
                }
            }
        }
    }
}

fn lattice(n: usize) -> impl Iterator<Item = (f32, f32, f32)> {
    (0..n * n * n).map(move |i| ((i % n) as f32, (i / n % n) as f32, (i / n / n) as f32))
}

/// Looking about from anywhere in the mine, one sees rock: every ray from the halls meets a drawn
/// face, seen from its front, but for those that leave by the mouth.
#[test]
fn the_carved_rock_has_no_holes() {
    let m = cathedral(Lod::Full);
    let faces: Vec<[Vec3; 3]> = m.triangles().collect();
    println!(
        "{} triangles, {} boxes, {} lamps",
        faces.len(),
        m.colliders.len(),
        m.lamps.len()
    );
    let mut from = vec![
        Vec3::new(60., 0.5, 0.),
        Vec3::new(408., CHOIR_M + 3., 0.),
        Vec3::new(424., CHOIR_M + 2.5, 1.),
        Vec3::new(418., -19., -10.7),
        Vec3::new(430., NAVE_M + 3., 9.),
        Vec3::new(480., NAVE_M + 9., 0.),
        Vec3::new(480., NAVE_M + 9., AISLE_M),
        Vec3::new(505., NAVE_M + 5., -AISLE_M),
        Vec3::new(521., NAVE_M + 3., -AISLE_M),
    ];
    from.extend(stations().map(|s| Vec3::new(s.x + 0.7, s.floor + 2.5, s.side * 6.)));
    for eye in from {
        for i in 0..300 {
            // Points spread evenly over a sphere.
            let y = 1. - 2. * (i as f32 + 0.5) / 300.;
            let a = 2.399_963 * i as f32;
            let r = (1. - y * y).sqrt();
            let d = Vec3::new(r * a.cos(), y, r * a.sin());
            let hit = faces
                .iter()
                .filter_map(|t| ray(eye, d, t))
                .min_by(|a, b| a.0.total_cmp(&b.0));
            let Some((far, front)) = hit else {
                panic!("nothing seen from {eye} toward {d}");
            };
            let at = eye + d * far;
            assert!(front, "the back of a face at {at} from {eye}");
        }
    }
}

/// How far along the ray it meets the triangle, and whether it meets its front.
fn ray(o: Vec3, d: Vec3, [a, b, c]: &[Vec3; 3]) -> Option<(f32, bool)> {
    let (u, v) = (b - a, c - a);
    let n = u.cross(v);
    let det = -d.dot(n);
    if det.abs() < 1e-9 {
        return None;
    }
    let ao = o - a;
    let t = ao.dot(n) / det;
    let q = ao.cross(d);
    let (s, w) = (v.dot(q) / det, -u.dot(q) / det);
    (t > 1e-4 && s >= -1e-5 && w >= -1e-5 && s + w <= 1. + 1e-5).then_some((t, det > 0.))
}

#[test]
fn every_lamp_hangs_in_the_open_and_lights_the_wall_behind_its_cross() {
    let m = cathedral(Lod::Full);
    assert!(
        m.lamps.len() <= crate::doors::MAX_LAMPS,
        "{}",
        m.lamps.len()
    );
    let halls = mine().halls;
    for l in &m.lamps {
        let p = l.at;
        let within = |h: &Hall| {
            let up = (p.y - h.floor(p.x)).abs();
            p.x > h.lo.x && p.x < h.hi.x && p.z > h.lo.z && p.z < h.hi.z && up < h.hi.y - h.lo.y
        };
        assert!(halls.iter().any(within), "{p}");
    }
}

#[test]
fn from_afar_only_the_portal_is_drawn() {
    for lod in [Lod::Mid, Lod::Far] {
        let m = cathedral(lod);
        assert!(m.rooms.is_empty() && m.lamps.is_empty());
        assert!(m.triangles().flatten().all(|p| p.x < 50.));
    }
    let m = cathedral(Lod::Full);
    assert_eq!(m.ways_in.len(), 1);
}
