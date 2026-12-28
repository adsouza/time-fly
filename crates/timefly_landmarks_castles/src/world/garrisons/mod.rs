//! Famous military bases: Egypt's fort at the Second Cataract, a Roman cohort's fort on the
//! German frontier, and the Ming pass at the western end of the Great Wall.
//!
//! The pad under a landmark is level, so a fort's ground stands a little over it, and its ditches
//! go down to the pad between that ground and a bank that slopes away outside.
use super::*;

mod buhen;
mod jiayuguan;
mod saalburg;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "buhen-fortress" => buhen::fortress(s),
        "saalburg-fort" => saalburg::fort(s),
        "jiayuguan-fort" => jiayuguan::fort(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A course round a corner: each point, and the way its walls grow outward.
type Course = Vec<(Vec2, Vec2)>;

/// The course from `a` on the side that looks along `n0`, round `corner` in an arc of radius `r`
/// (0 for a sharp one), to `b` on the side that looks along `n1`.
fn round_corner([a, corner, b]: [Vec2; 3], [n0, n1]: [Vec2; 2], r: f32, n: usize) -> Course {
    let mut course = vec![(a, n0)];
    if r <= 0. {
        course.push((corner, n0 + n1));
    } else {
        let centre = corner - r * (n0 + n1);
        for i in 0..=n {
            let turn = 0.5 * PI * i as f32 / n as f32;
            let way = n0 * turn.cos() + n1 * turn.sin();
            course.push((centre + r * way, way));
        }
    }
    course.push((b, n1));
    course
}

/// The four courses of a rectangle `half` across, each round one corner from gate to gate. The
/// gates lie on `+x`, `+z`, `-x` and `-z`, each `[where along its side, half its width]`.
fn quarters(half: Vec2, gates: [[f32; 2]; 4], r: f32, n: usize) -> [Course; 4] {
    let ways = [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y];
    [0, 1, 2, 3].map(|i| {
        let (n0, n1) = (ways[i], ways[(i + 1) % 4]);
        let corner = half * (n0 + n1);
        // Along the first side toward the corner, and along the next away from it.
        let on = |n: Vec2, toward: Vec2, [at, wide]: [f32; 2], end: f32| {
            half * n + toward.abs() * at + toward * end * wide
        };
        let a = on(n0, n1, gates[i], 1.);
        let b = on(n1, n0, gates[(i + 1) % 4], 1.);
        round_corner([a, corner, b], [n0, n1], r, n)
    })
}

/// A wall, bank or ditch along `course`, seen from its end: `[outward, height]` points from its
/// inner foot over the top to its outer foot. `ends` closes it, where the shape is convex.
fn swath(s: &mut Site, c: Colour, course: &[(Vec2, Vec2)], shape: &[[f32; 2]], ends: bool) {
    let at = |(p, out): (Vec2, Vec2), [d, y]: [f32; 2]| point(p + out * d, y);
    for step in course.windows(2) {
        let (a, b) = (step[0], step[1]);
        if a.0.distance_squared(b.0) < 1e-4 {
            continue;
        }
        let out = (a.1 + b.1).normalize_or_zero();
        for edge in shape.windows(2) {
            let (e, f) = (edge[0], edge[1]);
            let quad = [at(a, e), at(b, e), at(b, f), at(a, f)];
            let up = Vec3::new(out.x * (e[1] - f[1]), f[0] - e[0], out.y * (e[1] - f[1]));
            face(s.m.part(c), &quad, up);
            if f[0] - e[0] < 0.05 {
                continue;
            }
            // A slope is solid in slices.
            let n = ((f[1] - e[1]).abs() / 1.2).ceil().max(1.) as usize;
            for i in 0..n {
                let [u, v] = [i, i + 1].map(|k| {
                    let t = k as f32 / n as f32;
                    [e[0] + (f[0] - e[0]) * t, e[1] + (f[1] - e[1]) * t]
                });
                let top = 0.5 * (u[1] + v[1]);
                if top < 0.1 {
                    continue;
                }
                let ring = [at(a, u), at(b, u), at(b, v), at(a, v)];
                let lo = ring.iter().copied().reduce(Vec3::min).unwrap();
                let hi = ring.iter().copied().reduce(Vec3::max).unwrap();
                let mid = 0.5 * (lo + hi);
                let size = Vec3::new(hi.x - lo.x, top, hi.z - lo.z).max(Vec3::splat(0.05));
                s.m.collide(Vec3::new(mid.x, 0.5 * top, mid.z), size);
            }
        }
    }
    let (Some(&first), Some(&last)) = (course.first(), course.last()) else {
        return;
    };
    if ends {
        for (end, next) in [(first, course[1]), (last, course[course.len() - 2])] {
            let ring: Vec<Vec3> = shape.iter().map(|&q| at(end, q)).collect();
            face(s.m.part(c), &ring, point(end.0 - next.0, 0.));
        }
    }
}

/// Teeth `[wide, high, thick]` along a course, `d` out from it, on a wall's top at `y`.
fn toothed(s: &mut Site, c: Colour, course: &[(Vec2, Vec2)], [d, y]: [f32; 2], size: [f32; 3]) {
    if !s.near() {
        return;
    }
    let gap = if s.full() { 1.75 } else { 3.5 } * size[0];
    for step in course.windows(2) {
        let [a, b] = [0, 1].map(|i| step[i].0 + step[i].1 * d);
        if a.distance(b) > size[0] {
            s.merlons(c, [a, b], y, gap, size);
        }
    }
}

/// Moves what `f` builds to `at`, turned so that its `+z` looks along `out`.
fn fronting(s: &mut Site, at: Vec2, out: Vec2, f: impl FnOnce(&mut Site)) {
    s.placed(at, (-out.x).atan2(out.y), f);
}

#[cfg(test)]
mod tests {
    use super::super::tests::{at, at_lod, occupied};
    use super::*;

    /// Whether a fly can go straight from one point to another, `y` up.
    fn open(m: &Model, [a, b]: [[f32; 2]; 2], y: f32) -> bool {
        let (a, b) = (Vec2::from(a), Vec2::from(b));
        let n = (a.distance(b) / 0.4).ceil() as usize;
        (0..=n).all(|i| {
            let p = a.lerp(b, i as f32 / n as f32);
            m.colliders.iter().all(|b| {
                let away = Vec3::new(p.x, y, p.y) - b.centre;
                let across = Vec2::from_angle(b.yaw).rotate(away.xz());
                let away = Vec3::new(across.x, away.y, across.y).abs();
                away.cmpge(b.half).any()
            })
        })
    }

    #[test]
    fn a_rectangles_quarters_run_from_gate_to_gate() {
        let half = Vec2::new(50., 30.);
        let gates = [[4., 2.], [-6., 3.], [0., 2.], [1., 5.]];
        let sides = quarters(half, gates, 10., 4);
        let v = Vec2::new;
        assert_eq!(sides[0][0], (v(50., 6.), Vec2::X));
        assert_eq!(*sides[0].last().unwrap(), (v(-3., 30.), Vec2::Y));
        assert_eq!(sides[1][0].0, v(-9., 30.));
        assert_eq!(sides[3][0].0, v(6., -30.));
        assert_eq!(sides[3].last().unwrap().0, v(50., 2.));
        // The round corner stays within the rectangle and touches both sides.
        assert!((sides[0][1].0 - v(50., 20.)).length() < 1e-3);
        assert!((sides[0][5].0 - v(40., 30.)).length() < 1e-3);
    }

    #[test]
    fn a_fly_can_go_in_at_the_romans_front_gate() {
        for year in [250, 1929] {
            let fort = at("saalburg-fort", year);
            for z in [-5., 0.] {
                assert!(open(&fort, [[135., z], [98., z]], 4.), "{year} {z}");
            }
            // But not through the wall beside it.
            assert!(!open(&fort, [[135., 30.], [98., 30.]], 4.), "{year}");
        }
    }

    #[test]
    fn jiayuguans_gates_open_on_the_desert_and_the_barbicans_turn_you_aside() {
        let fort = at("jiayuguan-fort", 1600);
        assert!(
            open(&fort, [[-145., 2.], [-104., 2.]], 3.),
            "the front gate"
        );
        assert!(!open(&fort, [[-104., 2.], [-84., 2.]], 3.), "the barbican");
        assert!(open(&fort, [[-87.5, 27.], [-87.5, 4.]], 3.), "its own gate");
        assert!(
            open(&fort, [[-87.5, 2.5], [-45., 2.5]], 3.),
            "the inner gate"
        );
    }

    #[test]
    fn jiayuguans_front_tower_burns_and_comes_back() {
        let top = |year| {
            let m = at("jiayuguan-fort", year);
            let near = |p: &Vec3| (p.x + 122.).abs() < 9.;
            m.triangles()
                .flatten()
                .filter(near)
                .fold(0f32, |t, p| t.max(p.y))
        };
        assert!(top(1450) < 1.);
        assert!(top(1929) > 26.);
        assert!(top(1950) < 15.);
        assert!(top(1991) > 26.);
    }

    #[test]
    fn buhen_grows_a_wall_and_a_temple_and_falls_down() {
        let long = |year| {
            let m = at_lod("buhen-fortress", year, Lod::Far);
            m.triangles().flatten().fold(0f32, |t, p| t.max(p.z))
        };
        assert!(long(-1929) < 100. && long(-1619) > 200.);
        let temple = |year| occupied(&at("buhen-fortress", year), 27., 5., 43.);
        assert!(temple(-1339) && !temple(-1929));
        let wall = |year| occupied(&at("buhen-fortress", year), -20., 11., -72.5);
        assert!(wall(-1619) && !wall(250));
        // In by the west gate, over the ditch.
        let fort = at("buhen-fortress", -1619);
        assert!(open(&fort, [[-108., 0.], [-90., 0.]], 5.));
    }
}
