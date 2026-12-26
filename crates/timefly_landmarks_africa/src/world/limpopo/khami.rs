//! The Hill Complex at Khami, home of the Torwa kings after Great Zimbabwe: platforms held up by
//! walls of small stones laid in patterns, one over another, with the king's houses on the highest.
//!
//! `+x` is east, `+z` south.
use super::*;

/// Each platform's middle, its half widths and its floor's height, from the lowest.
const TIERS: [([f32; 2], [f32; 2], f32); 4] = [
    ([2., 0.], [44., 33.], 3.2),
    ([-2., -3.], [33., 24.], 6.2),
    ([-4., -5.], [23., 16.5], 9.4),
    ([-7., -6.], [14.5, 11.], 11.8),
];

/// The outline of a platform: an oval pushed in and out.
fn outline(i: usize, n: usize, grow: f32) -> Vec<Vec2> {
    let ([x, z], [a, b], _) = TIERS[i];
    (0..n)
        .map(|k| {
            let u = radial(k, n);
            let w = 1. + 0.07 * (3. * u.to_angle() + 1.7 * i as f32).sin();
            Vec2::new(x, z) + u * (Vec2::new(a, b) * w + grow)
        })
        .collect()
}

pub(super) fn hill(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    let n = s.steps(44, 26, 14);
    s.with_finish(Finish::Stone, |s| {
        for (i, (_, _, y)) in TIERS.into_iter().enumerate() {
            let lo = if i == 0 { -3. } else { TIERS[i - 1].2 - 0.3 };
            let face = if i % 2 == 0 { GRANITE } else { [160, 150, 134] };
            s.polygon(face, &outline(i, n, 0.), lo, y - 0.05);
            s.polygon([176, 152, 116], &outline(i, n, -0.9), y - 0.1, y + 0.06);
            courses(s, i, y, stage != "built");
        }
        passage(s);
    });
    if stage == "built" {
        houses(s);
    } else {
        stumps(s);
    }
    if stage == "now" {
        cross(s);
    }
    for i in 0..10 {
        let p = Vec2::from_angle(0.63 * i as f32 + 0.3) * Vec2::new(55., 44.);
        if (p.y - 6.).abs() > 9. || p.x < 0. {
            s.tree(p, 0., 5. + 4. * spread(i));
        }
    }
}

/// The patterns in the top courses: two rows of checks and a line of dark stones, and a low wall
/// over them that has lost stones here and there.
fn courses(s: &mut Site, i: usize, y: f32, worn: bool) {
    let n = s.steps(132, 44, 14);
    let line = outline(i, n, 0.05);
    for k in 0..n {
        let (a, b) = (line[k], line[(k + 1) % n]);
        if in_passage(0.5 * (a + b)) {
            continue;
        }
        if s.near() && s.full() {
            for row in 0..2 {
                if (k + row) % 2 == 0 {
                    let lo = y - 0.75 - 0.34 * row as f32;
                    segment(&mut s.m, DOLERITE, a, b, lo - 0.3, lo, 0.14);
                }
            }
            segment(&mut s.m, DOLERITE, a, b, y - 1.62, y - 1.5, 0.12);
        } else {
            segment(&mut s.m, DOLERITE, a, b, y - 1.4, y - 0.75, 0.12);
        }
        let stump = worn && spread(k / 3 + 11 * i) > 0.62;
        if !stump {
            let (u, v) = (a - a.normalize() * 0.4, b - b.normalize() * 0.4);
            segment(&mut s.m, GRANITE, u, v, y - 0.2, y + 0.75, 0.7);
        }
    }
}

/// Where the way up cuts through the platforms' edges, on the west side.
fn in_passage(p: Vec2) -> bool {
    p.x < 0. && (p.y + 2.).abs() < 1.9
}

/// The narrow stair between walls by which one came to the king.
fn passage(s: &mut Site) {
    let (foot, head) = (Vec3::new(-48., 0., -2.), Vec3::new(-19., 11.9, -2.));
    let n = s.steps(36, 18, 9);
    for i in 0..n {
        let at = |i: usize| foot.lerp(head, i as f32 / n as f32);
        let (a, b) = (at(i), at(i + 1));
        s.block(
            [170, 160, 142],
            [0.5 * (a.x + b.x), a.z, b.x - a.x, 2.4],
            -3.,
            b.y.max(0.6),
        );
        if i % 3 == 0 {
            let c = at((i + 3).min(n));
            for z in [-1.6, 1.6] {
                let x = 0.5 * (a.x + c.x);
                s.block(GRANITE, [x, a.z + z, c.x - a.x, 0.9], -3., c.y + 1.5);
            }
        }
    }
}

/// Where the king and his household lived: `[platform, x, z, radius]`.
const HOUSES: [[f32; 4]; 12] = [
    [3., -5., -7., 4.4],
    [3., -14., -10., 2.6],
    [3., 3., -11., 2.4],
    [2., -8., 8., 2.6],
    [2., 12., -8., 2.8],
    [1., 24., 2., 2.8],
    [1., 12., 14., 3.],
    [1., -20., 13., 2.6],
    [0., 38., -8., 2.6],
    [0., 24., 23., 2.9],
    [0., 0., 28., 2.6],
    [0., 20., -25., 2.6],
];

fn houses(s: &mut Site) {
    s.with_finish(Finish::Plaster, |s| {
        for [i, x, z, r] in HOUSES {
            let y = TIERS[i as usize].2;
            hut(
                s,
                [DAGA, STRAW],
                Vec2::new(x, z),
                y - 0.1,
                [r, 2.2, 1.2 * r],
            );
        }
    });
}

/// The houses' clay floors, which is all that is left of them.
fn stumps(s: &mut Site) {
    for [i, x, z, r] in HOUSES {
        let y = TIERS[i as usize].2;
        let n = s.steps(16, 10, 6);
        s.post(
            DAGA,
            Vec2::new(x, z),
            &[(r, y - 0.1), (0.9 * r, y + 0.35), (0., y + 0.36)],
            n,
        );
    }
}

/// The cross of stones laid flat on a rock on a platform of its own, by a missionary people say.
fn cross(s: &mut Site) {
    let p = Vec2::new(30., -12.);
    let y = TIERS[0].2;
    s.block([186, 178, 164], [p.x, p.y, 0.7, 3.2], y, y + 0.35);
    s.block([186, 178, 164], [p.x, p.y - 0.6, 2.2, 0.7], y, y + 0.37);
}
