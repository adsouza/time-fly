//! Charaideo, where the Ahom kings lie: brick vaults under round hills of earth, each with a
//! small open pavilion on top and an eight-sided wall about it. `+x` runs east.
use super::*;

const PLAN: Plan = Plan {
    mid: Vec2::new(-26., -374.),
    yaw: 90.,
};
const MOWN: Colour = [120, 148, 80];
/// Each mound: east, north, radius and height. The first is open to the west.
const MOUNDS: [[f32; 4]; 5] = [
    [-26., -317., 24., 13.],
    [-44., -438., 27., 15.],
    [22., -372., 17., 9.],
    [-88., -372., 15., 8.],
    [30., -444., 13., 7.],
];

pub(super) fn field(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let count = if phase == "early" { 3 } else { MOUNDS.len() };
    let first = MOUNDS.len() - count;
    for (i, &[e, n, r, h]) in MOUNDS.iter().enumerate() {
        // The first kings' mounds are the smaller ones, over vaults of timber.
        if i < first {
            continue;
        }
        s.placed(PLAN.at(e, n), 0., |s| moidam(s, i, [r, h], phase));
    }
    if phase == "grown" {
        s.forest([0., 0., 146., 180.], s.steps(150, 90, 40), [8., 17.], |p| {
            let clear = MOUNDS
                .iter()
                .all(|m| p.distance(PLAN.at(m[0], m[1])) > 0.8 * m[2]);
            clear.then_some(0.)
        });
    }
}

fn moidam(s: &mut Site, i: usize, [r, h]: [f32; 2], phase: &str) {
    let c = if phase == "grown" { TURF } else { MOWN };
    let open = i == 0 && phase == "now";
    if open {
        opened(s, c, [r, h]);
    } else {
        let line: Vec<_> = (0..=s.steps(8, 5, 3))
            .map(|k| {
                let a = 0.5 * PI * k as f32 / s.steps(8, 5, 3) as f32;
                (r * a.cos().max(0.).powf(0.8), h * a.sin())
            })
            .collect();
        s.mound(c, &line, 4.);
    }
    if phase == "grown" {
        for k in 0..s.steps(9, 6, 3) {
            let p = radial(k, 9) * r * 0.55;
            let tall = if k == 0 {
                9.
            } else {
                5. + 4. * spread(k * 3 + i)
            };
            s.tree(p, 0.72 * h, tall);
        }
        // Robbers came in through the top.
        s.block(SHADE, [0., 0., 2.4, 2.4], h - 0.4, h + 0.14);
        return;
    }
    if !open {
        shrine(s, h);
    }
    eight_sides(s, r + 5., phase);
}

/// The pavilion on the top, thatched at first and of brick later.
fn shrine(s: &mut Site, h: f32) {
    s.block(OLD_BRICK, [0., 0., 5., 5.], h - 1., h + 0.5);
    for k in 0..4 {
        let p = Vec2::from_angle(0.25 * PI + 0.5 * PI * k as f32) * 2.4;
        s.block(OLD_BRICK, [p.x, p.y, 0.7, 0.7], h + 0.5, h + 3.);
    }
    s.block(OLD_BRICK, [0., 0., 4.6, 4.6], h + 3., h + 3.4);
    s.taper(BRICK, [0., 0., 5.2, 5.2], h + 3.4, h + 5.6, [1., 1.]);
    s.post(GOLD, Vec2::ZERO, &[(0.3, h + 5.6), (0., h + 7.)], 6);
}

/// The low wall, with its gate on the west.
fn eight_sides(s: &mut Site, r: f32, phase: &str) {
    let c = if phase == "now" { OLD_BRICK } else { BRICK };
    let turn = PI / 8.;
    for k in 0..8 {
        let [a, b] = [k, k + 1].map(|j| Vec2::from_angle(turn + 0.25 * PI * j as f32) * r);
        if k == 3 {
            let gate = 1.8 / a.distance(b);
            s.strip(c, [a, a.lerp(b, 0.5 - gate)], [0., 1.5], 0.8);
            s.strip(c, [a.lerp(b, 0.5 + gate), b], [0., 1.5], 0.8);
            for t in [0.5 - gate, 0.5 + gate] {
                let p = a.lerp(b, t);
                s.block(c, [p.x, p.y, 1.1, 1.1], 0., 2.8);
            }
        } else {
            s.strip(c, [a, b], [0., 1.5], 0.8);
        }
    }
}

/// The mound that was dug out: earth cleared from the west, and the arched way in to a domed room.
fn opened(s: &mut Site, c: Colour, [r, h]: [f32; 2]) {
    let n = s.steps(28, 18, 10);
    let m = s.steps(6, 4, 3);
    // A wedge is left out toward the west.
    let gap = 0.34;
    let at = |i: usize, j: usize| {
        let a = PI + gap + (TAU - 2. * gap) * i as f32 / n as f32;
        let t = 0.5 * PI * j as f32 / m as f32;
        point(
            Vec2::from_angle(a) * r * t.cos().max(0.).powf(0.8),
            h * t.sin(),
        )
    };
    for i in 0..n {
        for j in 0..m {
            let quad = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
            let tris: &[[usize; 3]] = if j + 1 == m {
                &[[0, 1, 2]]
            } else {
                &[[0, 1, 2], [0, 2, 3]]
            };
            let out = 0.25 * (quad[0] + quad[1] + quad[2] + quad[3]);
            for t in tris {
                face(s.m.part(c), &t.map(|k| quad[k]), out);
            }
        }
    }
    // The cut's two earth faces.
    for side in [0, n] {
        let line: Vec<_> = (0..=m).map(|j| at(side, j)).collect();
        let way = Vec2::from_angle(PI + if side == 0 { gap } else { -gap });
        let out = point(way.perp(), 0.) * if side == 0 { -1. } else { 1. };
        for w in line.windows(2) {
            let foot = [w[0].with_y(0.), w[1].with_y(0.)];
            face(s.m.part(MUD_CUT), &[foot[0], foot[1], w[1], w[0]], out);
        }
    }
    let inside = |p: Vec2| {
        let t = p.length() / r;
        let west = (-p.x).atan2(p.y.abs()) > 0.5 * PI - gap;
        // The vault and the way to it stay clear.
        if t >= 1. || west || (p.x.abs() < 7.4 && p.y.abs() < 6.4) {
            0.
        } else {
            h * (1. - t * t).sqrt()
        }
    };
    s.heap(Vec2::splat(r), 2., inside);
    vault(s);
}

const MUD_CUT: Colour = [158, 118, 84];

/// The burial room: thick brick walls, an arched door to the west and a dome.
fn vault(s: &mut Site) {
    let doors = [[1.8, 2.6], [0., 0.], [0., 0.], [0., 0.]];
    s.room(BRICK, [0., 0., 12.6, 11.], 1.5, [0., 4.8], doors);
    let n = s.steps(20, 12, 8);
    let m = s.steps(6, 4, 2);
    s.shell(BRICK, m, n, |u, v| {
        let (up, flat) = (0.5 * PI * u).sin_cos();
        let way = Vec2::from_angle(TAU * v);
        point(way * 6.6 * flat, 4.4 + 4.4 * up)
    });
    s.block(OLD_BRICK, [2.2, 0., 3.4, 5.], 0., 0.8);
}
