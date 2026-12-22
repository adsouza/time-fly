//! Checks every mine's model passes.
use super::*;
use crate::doors::MAX_LAMPS;
use crate::interiors::probe::hits;
use timefly_core::flight::underground::Cavity;

/// Every way out of a hall but the mouth (`out`) is closed: from points all over the halls, along
/// each axis and both diagonals, the fly meets a wall no farther than the hewn rock.
pub(crate) fn closed(m: &Model, halls: &[Hall], out: impl Fn(Vec3) -> bool) {
    let rooms = Cavity(m.rooms.clone());
    let mut dirs = vec![Vec3::Y];
    for k in 0..16 {
        let a = std::f32::consts::TAU * (k as f32 + 0.03) / 16.;
        dirs.push(Vec3::new(a.cos(), 0., a.sin()));
        dirs.push(Vec3::new(a.cos(), 0.7, a.sin()).normalize());
    }
    for h in halls {
        for t in lattice(3) {
            let t = (t + 0.5) / 3.;
            let mut p = h.lo + (h.hi - h.lo) * t;
            p.y = h.floor(p.x) + 0.5 + (h.height() - 0.7) * t.y;
            // A dome or a leaning wall takes in less than the hall's box.
            if hits(&m.colliders, p, 0.1) || !rooms.contains(p.as_dvec3()) {
                continue;
            }
            for d in &dirs {
                let mut q = p;
                while !hits(&m.colliders, q, 0.1) {
                    let inside = rooms.contains(q.as_dvec3());
                    assert!(inside, "out of the mine at {q}, going {d} from {p}");
                    if out(q) {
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

fn lattice(n: usize) -> impl Iterator<Item = Vec3> {
    (0..n * n * n).map(move |i| Vec3::new((i % n) as f32, (i / n % n) as f32, (i / n / n) as f32))
}

/// Looking about from each point of `from`, one sees rock: every ray meets a drawn face, seen
/// from its front.
pub(crate) fn whole(m: &Model, from: &[Vec3]) {
    let faces: Vec<[Vec3; 3]> = m.triangles().collect();
    for &eye in from {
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

/// The mine has no more lamps than its shader takes, and each hangs in a hall (or in the picture
/// of one in its water).
pub(crate) fn lamps_hang(m: &Model, halls: &[Hall]) {
    assert!(m.lamps.len() <= MAX_LAMPS, "{}", m.lamps.len());
    for l in &m.lamps {
        let p = l.at;
        let within = |h: &Hall| {
            let up = (p.y - h.floor(p.x)).abs();
            p.x > h.lo.x && p.x < h.hi.x && p.z > h.lo.z && p.z < h.hi.z && up < h.height()
        };
        assert!(halls.iter().any(within), "{p}");
    }
}

#[test]
fn beds_cut_the_rock_and_share_their_corners_with_the_floor_beside_them() {
    const BEDS: [[u8; 3]; 4] = [[1; 3], [2; 3], [3; 3], [4; 3]];
    const FLOOR: [u8; 3] = [9; 3];
    let paint = Paint {
        tone: |_, n: Vec3| {
            if n.y > 0.8 {
                Tone::Plain(FLOOR)
            } else {
                Tone::Beds(BEDS)
            }
        },
        bed: |p: Vec3| p.x,
        ends: [0.2, 0.5, 0.7],
        water: None,
    };
    let area = |ring: &[Vec3]| {
        (1..ring.len() - 1)
            .map(|k| (ring[k] - ring[0]).cross(ring[k + 1] - ring[0]))
            .sum::<Vec3>()
            .length()
            / 2.
    };
    let wall = [Vec3::ZERO, Vec3::X, Vec3::new(0., 1., 0.)];
    let floor = [Vec3::X, Vec3::ZERO, Vec3::new(0., 0., 1.)];
    let beds = pieces(wall, Vec3::Z, [true; 3], &paint);
    // Four beds in one triangle, each up to its own end.
    assert_eq!(beds.iter().map(|(c, _)| *c).collect::<Vec<_>>(), BEDS);
    let whole: f32 = beds.iter().map(|(_, ring)| area(ring)).sum();
    assert!((whole - 0.5).abs() < 1e-5, "{whole}");
    let floors = pieces(floor, Vec3::Y, [true, false, false], &paint);
    let [(FLOOR, ring)] = &floors[..] else {
        panic!("the floor is one piece: {floors:?}");
    };
    let on_side = |ring: &[Vec3]| {
        let on = ring.iter().filter(|p| p.y == 0. && p.z == 0.);
        let mut x: Vec<f32> = on.map(|p| p.x).collect();
        x.sort_by(f32::total_cmp);
        x.dedup();
        x
    };
    let all: Vec<Vec3> = beds.into_iter().flat_map(|(_, ring)| ring).collect();
    assert_eq!(on_side(&all), on_side(ring));
    assert_eq!(on_side(ring).len(), 5);
    // Filled with no sliver along the side its corners lie on.
    let mut part = Builder::default();
    fan(&mut part, ring);
    let mut m = Model::default();
    *m.part(FLOOR) = part;
    let filled: Vec<f32> = m.triangles().map(|t| area(&t)).collect();
    assert!((filled.iter().sum::<f32>() - 0.5).abs() < 1e-5);
    assert!(filled.iter().all(|&a| a > 0.01), "{filled:?}");
}
