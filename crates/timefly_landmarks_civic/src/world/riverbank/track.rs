//! The running track of eight lanes with the football and soccer field inside it.
use super::*;

const RED: Colour = [178, 88, 74];
const TURF: Colour = [74, 122, 66];
const POLE: Colour = [150, 154, 156];
/// The track's middle, half its straights and its outer radius (m).
const AT: Vec2 = Vec2::new(-89., 16.);
const HALF_M: f32 = 49.5;
const OUTER_M: f32 = 40.4;
const LANE_M: f32 = 1.22;
/// The field, `[x0, x1, z0, z1]`.
pub(super) const FIELD: [f32; 4] = [-142., -36., -13., 46.];
const Y: f32 = LAWN_M + 0.1;

/// The oval `r` out from the ends' middles.
fn ring(s: &Site, r: f32) -> Vec<Vec2> {
    let n = s.steps(18, 10, 6);
    let bend = |side: f32| {
        (0..=n).map(move |k| {
            let a = side * 0.5 * PI + PI * k as f32 / n as f32;
            AT + Vec2::new(-side * HALF_M, 0.) + r * Vec2::from_angle(a)
        })
    };
    bend(1.).chain(bend(-1.)).collect()
}

/// A point of the lane `r` out, `t` of the way round.
pub(super) fn on_lane(r: f32, t: f32) -> (Vec2, f32) {
    let bend = PI * r;
    let long = 2. * HALF_M;
    let mut d = t.fract() * 2. * (bend + long);
    for side in [1., -1.] {
        if d < bend {
            let a = side * 0.5 * PI + d / r;
            let at = AT + Vec2::new(-side * HALF_M, 0.) + r * Vec2::from_angle(a);
            return (at, a + 0.5 * PI);
        }
        d -= bend;
        if d < long {
            let at = AT + Vec2::new(-side * (HALF_M - d), -side * r);
            return (at, if side > 0. { 0. } else { PI });
        }
        d -= long;
    }
    (AT, 0.)
}

pub(super) fn draw(s: &mut Site) {
    let outer = ring(s, OUTER_M);
    sheet(s, RED, &outer, Y);
    // The sprints' straight runs on past the bend.
    mat(
        s,
        RED,
        [-40., -8., AT.y - OUTER_M, AT.y - OUTER_M + 9.8],
        Y + 0.02,
    );
    let inner = ring(s, OUTER_M - 8. * LANE_M);
    sheet(s, TURF, &inner, Y + 0.05);
    apron(s);
    field(s);
    if s.full() {
        for k in 0..=8 {
            let edge = ring(s, OUTER_M - k as f32 * LANE_M - 0.03);
            for (a, b) in edge.iter().zip(edge.iter().cycle().skip(1)) {
                line(s, CHALK, [(*a).into(), (*b).into()], 0.1, Y + 0.08);
            }
        }
    }
    for at in [[-124., 63.5], [-55., 63.2], [-121.6, -27.5], [-55.4, -27.6]] {
        mast(s, at, Y, 42.4);
    }
}

/// The red ground behind the south goal, and the long jump's runway and pits at the other end.
fn apron(s: &mut Site) {
    let r = OUTER_M - 8. * LANE_M;
    let n = s.steps(12, 8, 5);
    let mut half: Vec<Vec2> = (0..=n)
        .map(|k| {
            let a = 0.5 * PI + PI * k as f32 / n as f32;
            AT + Vec2::new(-HALF_M, 0.) + r * Vec2::from_angle(a)
        })
        .collect();
    half.push(Vec2::new(-146., AT.y - r));
    half.push(Vec2::new(-146., AT.y + r));
    sheet(s, RED, &half, Y + 0.1);
    mat(s, RED, [-26.6, -23.4, -8., 40.], Y + 0.1);
    for z in [-10., 42.] {
        mat(s, [220, 204, 160], [-27.5, -22.5, z - 3., z + 3.], Y + 0.12);
    }
}

/// The field's lines and goals.
fn field(s: &mut Site) {
    let [x0, x1, z0, z1] = FIELD;
    let y = Y + 0.12;
    if s.near() {
        let edges = [
            [[x0, z0], [x1, z0]],
            [[x0, z1], [x1, z1]],
            [[x0, z0], [x0, z1]],
            [[x1, z0], [x1, z1]],
        ];
        for edge in edges {
            line(s, CHALK, edge, 0.3, y);
        }
        for k in 1..10 {
            let x = x0 + (x1 - x0) * k as f32 / 10.;
            line(s, CHALK, [[x, z0], [x, z1]], 0.14, y);
        }
        let round = oval([0.5 * (x0 + x1), 0.5 * (z0 + z1)], [9.15, 9.15], 24);
        for (a, b) in round.iter().zip(round.iter().cycle().skip(1)) {
            line(
                s,
                [236, 214, 96],
                [(*a).into(), (*b).into()],
                0.14,
                y + 0.02,
            );
        }
    }
    let mid = 0.5 * (z0 + z1);
    for x in [x0 - 1., x1 + 1.] {
        let posts = [-3.66, 3.66].map(|v| Vec2::new(x, mid + v));
        for p in posts {
            s.beam(CHALK, point(p, Y), point(p, Y + 2.5), 0.08);
            if s.near() {
                s.rod(CHALK, point(p, Y + 3.), point(p, Y + 9.), 0.06);
            }
        }
        s.beam(
            CHALK,
            point(posts[0], Y + 2.5),
            point(posts[1], Y + 2.5),
            0.08,
        );
    }
}

/// A floodlight mast from `y` to `top`.
pub(super) fn mast(s: &mut Site, [x, z]: [f32; 2], y: f32, top: f32) {
    let foot = Vec3::new(x, y, z);
    s.beam(POLE, foot, Vec3::new(x, top - 1., z), 0.22);
    for k in 0..2 {
        let lamp = top - 0.8 - 1.2 * k as f32;
        s.block([236, 238, 230], [x, z, 4.4, 0.5], lamp, lamp + 0.8);
    }
}
