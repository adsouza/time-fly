//! The rotunda: eight piers, each with a pair of columns on its outside and one inside, eight
//! arches between them, and the dome over them all.
use super::order::{Pose, column, urn, woman};
use super::*;
use crate::parts::{lathe_sides, shell_collide};
use crate::world::facade::{Head, Opening, Wall, bays};

const CENTRE: Vec2 = Vec2::new(-11.54, -1.68);
/// The bearing of the first pier; the others stand an eighth of a turn apart.
const TURN: f32 = 0.232;
const EIGHTH: f32 = TAU / 8.;

/// The planters round its foot, and how high (m) over the paving each stands.
const PLANTERS: [(&[[f32; 2]], f32); 8] = [
    (
        &[
            [-29.8, -21.2],
            [-25., -24.9],
            [-25.6, -26.6],
            [-27., -28.7],
            [-28.9, -30.5],
            [-30.8, -31.6],
            [-32.9, -32.2],
            [-33.8, -26.5],
            [-31.2, -25.1],
            [-30.2, -23.6],
        ],
        5.1,
    ),
    (
        &[
            [-0.8, -37.2],
            [-2.7, -35.9],
            [-3.9, -34.5],
            [-5.2, -32.4],
            [-6.1, -29.3],
            [-6., -27.9],
            [-0.1, -26.3],
            [-0.5, -28.2],
            [-0.1, -30.3],
            [1.6, -32.],
        ],
        5.1,
    ),
    (
        &[
            [-22.9, 23.3],
            [-22.6, 25.3],
            [-23., 27.2],
            [-23.8, 28.5],
            [-24.8, 29.3],
            [-22.1, 34.6],
            [-19.2, 32.2],
            [-18.1, 30.3],
            [-16.9, 27.3],
            [-17., 25.1],
        ],
        5.1,
    ),
    (
        &[
            [1.9, 22.3],
            [2.6, 24.5],
            [3.8, 26.1],
            [5.1, 27.5],
            [8.2, 29.1],
            [9.9, 29.6],
            [10.8, 23.7],
            [9.4, 23.1],
            [8., 21.8],
            [7., 18.7],
        ],
        5.1,
    ),
    (
        &[
            [13.8, -13.1],
            [14.4, -14.4],
            [15.5, -15.7],
            [17.2, -16.9],
            [13.1, -22.6],
            [12.5, -21.5],
            [11.2, -20.5],
            [8.7, -20.1],
        ],
        5.1,
    ),
    (
        &[
            [19.4, 10.1],
            [20.5, 4.7],
            [17.8, 3.7],
            [16.5, 2.6],
            [15.8, 1.3],
            [13.4, 10.],
            [16.1, 9.7],
            [18.7, 11.2],
        ],
        5.1,
    ),
    (
        &[
            [-29.7, 17.7],
            [-34.2, 13.],
            [-36.7, 6.9],
            [-37.9, 6.5],
            [-37.3, 11.3],
            [-36.6, 14.3],
            [-34.2, 16.1],
            [-32.5, 15.6],
            [-30.4, 18.8],
        ],
        3.65,
    ),
    (
        &[
            [-37.4, -8.],
            [-34.8, -13.8],
            [-35.9, -14.6],
            [-37.5, -12.5],
            [-40., -8.6],
            [-40.1, -6.],
            [-39.1, -0.5],
            [-37.7, -0.7],
        ],
        3.65,
    ),
];

/// The arches: half their width, their springing, and the walls' two faces from the middle.
const ARCH: f32 = 5.4;
const SPRING: f32 = 16.4;
const INNER: f32 = 15.1;
const OUTER: f32 = 20.6;
/// The top of the capitals, of the cornice over them, and of the attic.
const CAPITAL: f32 = 24.7;
const CORNICE: f32 = 28.3;
const ATTIC: f32 = 35.3;

pub(super) fn draw(s: &mut Site, paint: &Paint) {
    floor(s, paint);
    planters(s, paint);
    for k in 0..8 {
        let at = TURN + k as f32 * EIGHTH;
        s.placed(CENTRE, at, |s| pier(s, paint, k));
        s.placed(CENTRE, at + EIGHTH / 2., |s| arch(s, paint, k));
    }
    crown(s, paint);
    ceiling::draw(s, paint, CENTRE, TURN);
    if paint.age == Age::Now {
        fountain(s);
    }
}

/// The small fountain in the lagoon's south arm.
fn fountain(s: &mut Site) {
    for (n, order) in [(3, 0.05), (9, 0.35)] {
        s.m.jets
            .extend((0..n).map(|k| timefly_landmarks_kit::fountains::Jet {
                foot: v(70., 0.35, 84.),
                nozzle: timefly_landmarks_kit::fountains::Nozzle::Fan,
                order,
                sways: radial(k, n),
            }));
    }
}

/// The paving, with a star of coloured stone in the middle.
fn floor(s: &mut Site, paint: &Paint) {
    let n = s.steps(48, 24, 16);
    let disc: Vec<Vec2> = (0..n).map(|k| CENTRE + radial(k, n) * 27.).collect();
    s.polygon(PAVING, &disc, 0., FLOOR);
    if !s.near() {
        return;
    }
    let y = FLOOR + 0.02;
    let on = |r: f32, a: f32| point(CENTRE + Vec2::from_angle(a) * r, y);
    let b = s.m.part(paint.panel);
    for (r0, r1) in [(5.6, 6.2), (13., 13.5)] {
        for k in 0..32 {
            let (a, c) = (k as f32 * TAU / 32., (k + 1) as f32 * TAU / 32.);
            face(b, &[on(r0, a), on(r1, a), on(r1, c), on(r0, c)], Vec3::Y);
        }
    }
    for k in 0..8 {
        let a = TURN + k as f32 * EIGHTH;
        let star = [on(0.6, a), on(2.6, a - 0.3), on(5.4, a), on(2.6, a + 0.3)];
        face(b, &star, Vec3::Y);
    }
}

fn planters(s: &mut Site, paint: &Paint) {
    for (ring, high) in PLANTERS {
        let ring: Vec<Vec2> = ring.iter().map(|&p| p.into()).collect();
        let top = up(high);
        s.polygon(paint.wall, &ring, 0., top);
        if !s.near() {
            continue;
        }
        courses(
            s,
            paint.trim,
            &ring,
            &[[0.14, FLOOR, 1.3], [0.16, top - 0.5, top + 0.02]],
        );
        // What grows in it, when it is tended.
        let deep = if paint.age == Age::Ruin { 0.25 } else { 0.8 };
        let b = s.m.part(LEAVES);
        crate::parts::prism(b, &grown(&ring, -0.55), top, top + deep, false);
    }
}

/// One pier, its length along `+x`, away from the middle.
fn pier(s: &mut Site, paint: &Paint, k: usize) {
    let podium = [
        v2(17.3, -2.6),
        v2(21.5, -4.25),
        v2(24.3, -4.25),
        v2(24.3, 4.25),
        v2(21.5, 4.25),
        v2(17.3, 2.6),
    ];
    s.polygon(paint.wall, &podium, 0., up(5.1));
    s.block(paint.wall, [22.9, 0., 2.8, 8.4], up(5.1), up(6.9));
    let body = [v2(16., -0.78), v2(21.6, -3.1), v2(21.6, 3.1), v2(16., 0.78)];
    s.polygon(paint.wall, &body, up(5.1), up(CAPITAL));
    // Over the arches the pier's own columns carry the cornice forward.
    let over = corners([19.5, 24., -3.2, 3.2]);
    s.polygon(paint.wall, &over, up(CAPITAL), up(27.2));
    let cornice = corners([19.5, 25.7, -4.2, 4.2]);
    s.polygon(paint.trim, &cornice, up(27.3), up(CORNICE));
    let pavilion = corners([18., 23.4, -3.3, 3.3]);
    s.polygon(paint.wall, &pavilion, up(CORNICE), up(ATTIC));
    s.block(paint.wall, [20.8, 0., 4., 5.2], up(ATTIC), up(36.1));
    if s.near() {
        let y = up(5.1);
        courses(
            s,
            paint.trim,
            &podium,
            &[[0.12, FLOOR, up(0.6)], [0.14, y - 0.4, y + 0.02]],
        );
        let stand = corners([21.5, 24.3, -4.2, 4.2]);
        courses(s, paint.trim, &stand, &[[0.12, up(6.55), up(6.92)]]);
        courses(s, paint.trim, &body, &[[0.16, up(15.7), up(16.4)]]);
        courses(
            s,
            paint.trim,
            &over,
            &[
                [0.14, up(25.5), up(25.9)],
                [0.3, up(27.), up(27.3)],
                [0.02, up(CAPITAL) - 0.02, up(CAPITAL) + 0.3],
            ],
        );
        courses(
            s,
            paint.trim,
            &pavilion,
            &[
                [0.35, up(CORNICE), up(29.7)],
                [0.25, up(34.2), up(34.6)],
                [0.7, up(34.6), up(ATTIC)],
            ],
        );
        s.block(paint.trim, [21.4, 0., 2., 1.6], up(36.1), up(36.9));
        niche(s, paint, k);
    }
    for (i, z) in [-2., 2.].into_iter().enumerate() {
        let colours = [paint.shaft, paint.trim];
        column(s, colours, v2(22.9, z), 0.95, [up(6.9), up(CAPITAL)]);
        if !s.near() {
            continue;
        }
        let side = z / 2.;
        if !paint.lost(k * 2 + i) {
            urn(s, paint.trim, v2(20.3, 4.9 * side), 0.62, up(ATTIC), 2.5);
        }
        s.block(paint.wall, [25.9, 5.4 * side, 1.9, 1.9], 0., up(5.1));
        urn(s, paint.trim, v2(25.9, 5.4 * side), 0.85, up(5.1), 3.4);
        s.block(paint.wall, [20.4, 3.2 * side, 1.4, 1.4], up(5.1), up(6.9));
        urn(s, paint.trim, v2(20.4, 3.2 * side), 0.62, up(6.9), 3.4);
    }
    inside(s, paint, k);
}

/// The figure before the attic, between two pilasters.
fn niche(s: &mut Site, paint: &Paint, k: usize) {
    let wall = Wall::new([23.4, 0.], [1., 0.], s.lod);
    let b = s.m.part(paint.panel);
    wall.rib(b, [-1.5, 1.5], [up(29.7), up(34.2)], 0.04);
    let b = s.m.part(paint.trim);
    for u in [-2.4, 2.4] {
        for f in [-0.5, 0., 0.5] {
            wall.rib(b, [u + f - 0.19, u + f + 0.19], [up(29.7), up(34.2)], 0.22);
        }
        wall.rib(b, [u - 0.85, u + 0.85], [up(33.6), up(34.2)], 0.3);
    }
    if !paint.lost(k + 3) {
        let at = v(23.95, up(29.7), 0.);
        woman(s, paint.figure, at, 0., 4., Pose::Upright);
    }
}

/// The column before the pier's inner edge, and the winged figure it carries.
fn inside(s: &mut Site, paint: &Paint, k: usize) {
    s.block(paint.wall, [15., 0., 2., 2.], 0., up(2.2));
    let colours = [paint.shaft, paint.trim];
    column(s, colours, v2(15., 0.), 0.8, [up(2.2), up(17.)]);
    s.block(paint.trim, [15.4, 0., 2.6, 2.3], up(17.), up(18.4));
    if !s.near() {
        return;
    }
    let block = corners([14.1, 16.7, -1.15, 1.15]);
    courses(s, paint.wall, &block, &[[0.2, up(18.), up(18.38)]]);
    if !paint.lost(k + 1) {
        let at = v(14.9, up(18.4), 0.);
        woman(s, paint.figure, at, PI, 3.5, Pose::Winged);
    }
}

/// One arch between two piers, its way out along `+x`.
fn arch(s: &mut Site, paint: &Paint, k: usize) {
    let n = 2 * s.steps(6, 4, 2);
    let line: Vec<Vec2> = (0..=n)
        .map(|i| Vec2::from_angle(PI * i as f32 / n as f32) * ARCH + v2(0., up(SPRING)))
        .collect();
    let b = s.m.part(paint.wall);
    for w in line.windows(2) {
        let on = |x: f32, p: Vec2| v(x, p.y, p.x);
        let high = |x: f32, p: Vec2, y: f32| v(x, y, p.x);
        let [p, q] = [w[0], w[1]];
        for (x, top, out) in [
            (OUTER, up(CAPITAL), Vec3::X),
            (INNER, up(22.8), Vec3::NEG_X),
        ] {
            face(
                b,
                &[on(x, p), on(x, q), high(x, q, top), high(x, p, top)],
                out,
            );
        }
        let mid = (p + q) / 2. - v2(0., up(SPRING));
        let under = [on(INNER, p), on(OUTER, p), on(OUTER, q), on(INNER, q)];
        face(b, &under, v(0., -mid.y, -mid.x));
    }
    for w in line.windows(2) {
        let low = w[0].y.max(w[1].y);
        let mid = (w[0].x + w[1].x) / 2.;
        let size = v(
            OUTER - INNER,
            up(CAPITAL) - low,
            (w[0].x - w[1].x).abs() + 0.02,
        );
        let at = v((INNER + OUTER) / 2., (low + up(CAPITAL)) / 2., mid);
        s.m.collide(at, size);
    }
    // The solid ring over the arches, round the dome inside.
    let solid = [
        (15.7, 21., CAPITAL, 26.),
        (15.7, 22.3, 26., CORNICE),
        (15., 20.6, CORNICE, ATTIC),
        (14.5, 20., ATTIC, 36.7),
    ];
    for (x0, x1, lo, hi) in solid {
        let size = v(x1 - x0, hi - lo, 2. * x1 * (EIGHTH / 2.).tan());
        s.m.collide(v((x0 + x1) / 2., up((lo + hi) / 2.), 0.), size);
    }
    if s.near() {
        mouldings(s, paint);
    }
    if s.full() {
        frieze(s, paint, k);
    }
}

/// The band round an arch's edge, and the coffers under it.
fn mouldings(s: &mut Site, paint: &Paint) {
    let crown = up(SPRING) + ARCH;
    let o = Opening::new(0., 2. * ARCH, up(SPRING) - 0.4, crown, Head::Round);
    let front = Wall::new([OUTER, 0.], [1., 0.], s.lod);
    let back = Wall::new([INNER, 0.], [-1., 0.], s.lod);
    let b = s.m.part(paint.trim);
    front.frame(b, o, 0.7, 0.16);
    back.frame(b, o, 0.5, 0.1);
    front.bar(b, [-0.6, 0.6], [crown - 0.1, crown + 1.5], [0., 0.4]);
    if !s.full() {
        return;
    }
    let b = s.m.part(paint.panel);
    for i in 0..9 {
        for j in 0..3 {
            let x = INNER + 0.95 + j as f32 * 1.8;
            let a = PI * (i as f32 + 0.5) / 9.;
            let on = |x: f32, a: f32| {
                let p = Vec2::from_angle(a) * (ARCH - 0.12);
                v(x, up(SPRING) + p.y, p.x)
            };
            let half = 0.125;
            let quad = [
                on(x - 0.65, a - half),
                on(x + 0.65, a - half),
                on(x + 0.65, a + half),
                on(x - 0.65, a + half),
            ];
            face(b, &quad, v(0., -a.sin(), -a.cos()));
        }
    }
}

/// The blocks under the cornice, and the procession in relief on the attic.
fn frieze(s: &mut Site, paint: &Paint, k: usize) {
    let wall = Wall::new([20.95, 0.], [1., 0.], s.lod);
    let b = s.m.part(paint.trim);
    for u in bays(10.4, 13) {
        wall.rib(b, [u - 0.2, u + 0.2], [up(27.), up(27.55)], 0.9);
    }
    let attic = Wall::new([20.3, 0.], [1., 0.], s.lod);
    let b = s.m.part(paint.panel);
    attic.rib(b, [-4.7, 4.7], [up(29.8), up(34.)], 0.05);
    let (at, out) = (v(20.35, up(29.9), 0.), Vec2::X);
    for i in 0..11 {
        if paint.lost(3 * k + i) {
            continue;
        }
        let tall = 3.3 + 0.35 * ((i * 5 + k * 3) % 4) as f32 / 3.;
        let lean = 0.12 * ((i * 3 + k) % 3) as f32 - 0.12;
        let way = if (i + k).is_multiple_of(3) { -1. } else { 1. };
        let line = [
            (-0.3, 0.),
            (0.32, 0.),
            (0.24, 0.42),
            (0.27, 0.6),
            (0.52, 0.72),
            (0.5, 0.78),
            (0.2, 0.8),
            (0.1, 0.84),
            (0.13, 0.93),
            (0.02, 1.),
            (-0.11, 0.94),
            (-0.09, 0.84),
            (-0.24, 0.8),
            (-0.27, 0.58),
        ];
        let line = line.map(|(u, h)| v2((u + lean * h) * way, h * tall));
        let step = Vec3::Z * (i as f32 - 5.) * 0.86;
        s.relief(paint.figure, at + step, out, &line, 0.2);
    }
}

/// The cornice and attic round the eight sides, and the dome on them.
fn crown(s: &mut Site, paint: &Paint) {
    let eight = |list: &[(f32, f32)]| -> Vec<(f32, f32)> {
        let out = (EIGHTH / 2.).cos();
        list.iter().map(|&(a, y)| (a / out, up(y))).collect()
    };
    let trim = eight(&[
        (OUTER, CAPITAL),
        (20.75, 25.),
        (20.75, 25.5),
        (20.95, 25.6),
        (20.95, 25.9),
        (20.6, 25.95),
    ]);
    let wall = eight(&[(20.6, 25.95), (20.6, 27.)]);
    let cornice = eight(&[
        (20.95, 27.),
        (21., 27.5),
        (22.3, 27.65),
        (22.4, 28.1),
        (22., CORNICE),
        (20.9, CORNICE),
        (20.9, 29.5),
        (20.3, 29.7),
    ]);
    let attic = eight(&[(20.3, 29.7), (20.3, 34.2)]);
    let top = eight(&[
        (20.6, 34.3),
        (21.2, 34.7),
        (21.2, ATTIC),
        (19.6, ATTIC),
        (19.6, 36.7),
        (16., 36.7),
    ]);
    for (c, line) in [
        (paint.trim, trim),
        (paint.wall, wall),
        (paint.trim, cornice),
        (paint.wall, attic),
        (paint.trim, top),
    ] {
        lathe_sides(s.m.part(c), CENTRE, &line, 8, TURN);
    }
    let n = s.steps(48, 28, 14);
    let at = CENTRE.into();
    s.turn(
        paint.wall,
        at,
        &[(18., up(36.7)), (18., up(39.4)), (18.3, up(39.7))],
    );
    s.turn(paint.trim, at, &[(16.9, up(39.7)), (16.9, up(40.9))]);
    let dome = [
        (15.7, 40.9),
        (14., 43.1),
        (12., 45.1),
        (10., 46.5),
        (8., 47.5),
        (4., 48.6),
        (0., 48.8),
    ]
    .map(|(r, y)| (r, up(y)));
    lathe_sides(s.m.round_part(paint.dome), CENTRE, &dome, n, 0.);
    for w in dome.windows(2) {
        for k in 0..8 {
            let a = k as f32 * EIGHTH;
            let foot = |(r, y): (f32, f32)| (0., r.max(0.4), y);
            shell_collide(&mut s.m, CENTRE, [a, a + EIGHTH], foot(w[0]), foot(w[1]));
        }
    }
}
