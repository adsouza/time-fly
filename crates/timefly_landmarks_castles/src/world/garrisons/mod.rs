//! Famous military bases: Egypt's fort at the Second Cataract, a Roman cohort's fort on the
//! German frontier, the Ming pass at the western end of the Great Wall, the shipyard that built
//! Venice's fleet, the fort in Charleston's harbour, the barracks over the Bosphorus, the gold vault
//! at Fort Knox, Pearl Harbor, Area 51, and the museum where tanks retire.
//!
//! The pad under a landmark is level, so a fort's ground stands a little over it, and its ditches
//! go down to the pad between that ground and a bank that slopes away outside.
use super::*;

mod area51;
mod arsenal;
mod bovington;
mod buhen;
mod jiayuguan;
mod knox;
mod pearl;
mod saalburg;
mod selimiye;
mod sumter;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "venice-arsenal-gate" => arsenal::gate(s),
        "venice-arsenal-corderie" => arsenal::rope_walk(s),
        "venice-arsenal-sheds" => arsenal::sheds(s),
        "fort-sumter" => sumter::fort(s),
        "selimiye-barracks" => selimiye::barracks(s),
        "fort-knox-depository" => knox::depository(s),
        "uss-arizona-memorial" => pearl::arizona(s),
        "uss-missouri" => pearl::missouri(s),
        "area-51-first-hangars" => area51::first_hangars(s),
        "area-51-hangar-18" => area51::hangar_18(s),
        "bovington-tank-museum" => bovington::museum(s),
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

/// A block of brick.
fn brickwork(s: &mut Site, c: Colour, rect: [f32; 4], lo: f32, hi: f32) {
    s.with_finish(Finish::Brick, |s| s.block(c, rect, lo, hi));
}

/// Two slopes of tiles that stand out past the walls, open under the eaves.
fn tiled(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], y: f32, rise: f32) {
    let along = if l >= w { Vec2::X } else { Vec2::Y };
    let (long, half) = (0.5 * l.max(w) + 0.5, 0.5 * l.min(w));
    let out = (half + 0.7) / half;
    let p = Vec2::new(x, z);
    for side in [-1., 1.] {
        let across = along.perp() * side * half * out;
        let foot = y + rise * (1. - out);
        let ridge = |u: f32| point(p + along * u * long, y + rise);
        let eave = |u: f32| point(p + along * u * long + across, foot);
        let quad = [ridge(-1.), ridge(1.), eave(1.), eave(-1.)];
        let up = point(along.perp() * side, 1.);
        face(s.m.part(c), &quad, up);
        face(s.m.part(c), &quad.map(|q| q - Vec3::Y * 0.22), -up);
        let edge = [
            eave(-1.),
            eave(1.),
            eave(1.) - Vec3::Y * 0.22,
            eave(-1.) - Vec3::Y * 0.22,
        ];
        face(s.m.part(c), &edge, point(across, 0.));
        for u in [-1., 1.] {
            let end = [
                ridge(u),
                eave(u),
                eave(u) - Vec3::Y * 0.22,
                ridge(u) - Vec3::Y * 0.22,
            ];
            face(s.m.part(c), &end, point(along * u, 0.));
        }
    }
    let (l, w) = if l >= w {
        (2. * long, 2. * half)
    } else {
        (2. * half, 2. * long)
    };
    for (t, k) in [(0., 0.76), (0.34, 0.42), (0.67, 0.14)] {
        let size = if l >= w {
            Vec2::new(l, w * k)
        } else {
            Vec2::new(l * k, w)
        };
        s.m.collide(
            point(p, y + rise * (t + 0.167)),
            Vec3::new(size.x, rise / 3., size.y),
        );
    }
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

    #[test]
    fn the_arsenals_canal_and_land_gate_are_open() {
        for year in [1200, 1526, 1991] {
            let gate = at("venice-arsenal-gate", year);
            for z in [-6., 6.] {
                assert!(open(&gate, [[-20., z], [30., z]], 7.), "{year} {z}");
            }
            // A boat goes under the bridge.
            assert!(open(&gate, [[-20., 0.], [30., 0.]], 2.6), "{year}");
            let land = open(&gate, [[-12., -18.1], [14., -18.1]], 4.6);
            assert_eq!(land, year > 1460, "{year}");
        }
    }

    #[test]
    fn a_fly_can_go_the_length_of_the_rope_walk() {
        for year in [1350, 1600, 1991] {
            let hall = at("venice-arsenal-corderie", year);
            assert!(open(&hall, [[-170., 0.], [170., 0.]], 3.), "{year}");
            assert!(!open(&hall, [[0., -20.], [0., 0.]], 3.), "{year}");
        }
    }

    #[test]
    fn napoleon_empties_the_galley_sheds() {
        let solid = |year| at("venice-arsenal-sheds", year).colliders.len();
        assert!(solid(1600) > 100 + solid(1820));
        // In from the dock, between two hulls.
        let sheds = at("venice-arsenal-sheds", 1600);
        assert!(open(&sheds, [[0.3, 40.], [0.3, -15.]], 3.));
        assert!(!open(&sheds, [[4., 40.], [4., -15.]], 2.));
    }

    #[test]
    fn fort_sumter_is_open_by_its_gate_and_loses_its_top() {
        let top = |year| {
            let m = at("fort-sumter", year);
            // The wall that looks at the sea.
            let near = |p: &Vec3| (p.x - 46.).abs() < 14. && (p.z - 33.).abs() < 20.;
            m.triangles()
                .flatten()
                .filter(near)
                .fold(0f32, |t, p| t.max(p.y))
        };
        assert!(top(1857) > 13. && top(1900) < 10.);
        // In by the wharf, through the quarters.
        let [a, b] = [[-38.7, 63.7], [-3., 5.]];
        assert!(open(&at("fort-sumter", 1857), [a, b], 4.4));
        assert!(!open(&at("fort-sumter", 1900), [a, b], 4.4));
    }

    #[test]
    fn the_barracks_gates_open_on_the_parade() {
        for year in [1857, 2026] {
            let m = at("selimiye-barracks", year);
            assert!(open(&m, [[-140., 0.], [-90., 0.]], 4.), "{year}");
            assert!(open(&m, [[30., 105.], [30., 98.]], 4.), "{year}");
            assert!(!open(&m, [[30., 105.], [30., 60.]], 4.), "{year}");
        }
        assert!(occupied(&at("selimiye-barracks", 1857), 129., 30., 95.));
    }

    #[test]
    fn the_gold_vault_stands_open() {
        let m = at("fort-knox-depository", 2026);
        assert!(open(&m, [[0., 60.], [0., 2.]], 2.6));
        // Not through the wall.
        assert!(!open(&m, [[8., 60.], [8., 2.]], 2.6));
        assert!(m.lamps.len() >= 2);
    }

    #[test]
    fn the_white_bridge_stands_over_the_wreck_from_1962() {
        let inside = |year| {
            let m = at("uss-arizona-memorial", year);
            m.triangles()
                .flatten()
                .filter(|p| p.z.abs() > 20. && p.x.abs() < 6.)
                .fold(0f32, |t, p| t.max(p.y))
        };
        assert!(inside(1950) < 3. && inside(1974) > 7.);
        let m = at("uss-arizona-memorial", 2026);
        assert!(open(&m, [[0., 18.], [0., -18.]], 4.6));
        // The wreck below is not ours: the water over it is clear.
        assert!(!occupied(&m, 40., -2., 0.7));
    }

    #[test]
    fn the_hangars_doors_are_open_and_the_spy_plane_goes_home() {
        let hangar = at("area-51-hangar-18", 1991);
        assert!(open(&hangar, [[0., 80.], [0., 36.]], 8.));
        let solid = |year| at("area-51-first-hangars", year).colliders.len();
        assert!(solid(1964) > solid(1991) && solid(1974) > solid(1991));
    }

    #[test]
    fn the_tank_museum_is_open_and_gains_its_curved_hall() {
        for year in [1950, 1974, 1991, 2026] {
            let m = at("bovington-tank-museum", year);
            // In at a workshop's door and along the aisle between the tanks.
            assert!(open(&m, [[-9., 20.], [-9., 2.]], 4.4), "{year}");
            assert!(!open(&m, [[1.5, 20.], [1.5, -20.]], 4.4), "{year}");
        }
        let hall = |year| occupied(&at("bovington-tank-museum", year), 30., 9.3, 50.);
        assert!(hall(2026) && !hall(1991));
        let m = at("bovington-tank-museum", 2026);
        assert!(open(&m, [[80., 54.], [48., 56.]], 4.));
    }
}
