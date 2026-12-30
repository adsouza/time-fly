//! The zoo behind the Arsenal: the menagerie's sheds of the 1860s, the brick zoo of 1934 round its
//! sea lion pool, and the zoo of 1988 in its place, with a glazed walk round the same pool.
//!
//! Laid out from the middle of the pool: `+x` is uptown and `+z` toward the Arsenal.
use super::figures::{flowers, horse, limb, person};
use super::ranges::Range;
use super::*;

const BRICK: (Colour, Finish) = ([158, 92, 72], Finish::Brick);
const TAN: (Colour, Finish) = ([176, 128, 100], Finish::Brick);
/// Plain, because the texture of fired tiles would turn the grey of slate green.
const SLATE: (Colour, Finish) = ([116, 122, 128], Finish::Matte);
const BOARDS: (Colour, Finish) = ([178, 150, 104], Finish::Timber);
const SHINGLE: (Colour, Finish) = ([108, 90, 76], Finish::Timber);
const LIME: Colour = [212, 202, 182];
const PANE: Colour = [70, 92, 98];
const GLASS: Colour = [140, 168, 168];
const BARS: Colour = [52, 58, 60];
const PAVING: Colour = [158, 140, 122];
const POOL: Colour = [62, 110, 112];
const ROCK: Colour = [134, 128, 120];
const TRELLIS: Colour = [118, 92, 68];
const BRONZE: Colour = [96, 104, 88];
const SEAL: Colour = [72, 64, 60];
const VINE: Colour = [86, 116, 62];

pub(super) fn zoo(s: &mut Site) {
    s.with_finish(Finish::Asphalt, |s| {
        s.block(PAVING, [0., -4., 120., 74.], 0., GROUND + 0.05);
    });
    match s.phase {
        Some("menagerie") => menagerie(s),
        Some("new") => old_zoo(s),
        Some("clock") => {
            old_zoo(s);
            clock(s);
        }
        _ => {
            new_zoo(s);
            clock(s);
        }
    }
}

/// Wooden houses in rows, with yards behind bars.
fn menagerie(s: &mut Site) {
    let y = GROUND;
    for (i, at) in [
        [-34., 14.],
        [-4., 14.],
        [27., 14.],
        [-34., -20.],
        [-4., -20.],
        [27., -20.],
    ]
    .into_iter()
    .enumerate()
    {
        let [x, z] = at;
        let half = if i % 2 == 0 { 9. } else { 11. };
        let line = [[x - half, z], [x + half, z]];
        let house = Range {
            line: &line,
            half: 3.4,
            foot: 0.,
            eaves: y + 3.4,
            ridge: y + 5.6,
            over: 0.7,
        };
        house.draw(s, [BOARDS, SHINGLE]);
        house.windows(s, [PANE, LIME], 3., [1.1, y + 1.3, y + 2.7], Head::Flat);
        // A lantern on the ridge lets the smell out.
        s.block(BOARDS.0, [x, z, 5., 1.2], y + 5.1, y + 6.5);
        s.gabled(SHINGLE.0, [x, z, 5.6, 1.9], [y + 6.5, y + 7.1]);
        let out = if z > 0. { -1. } else { 1. };
        yard(s, [x, z + out * 8.2, 2. * half, 8.]);
        horse(
            s,
            Vec2::new(x - 3., z + out * 8.),
            y + 0.05,
            0.62,
            [[122, 92, 62], [122, 92, 62]],
        );
        horse(
            s,
            Vec2::new(x + 3.4, z + out * 7.),
            y + 0.05,
            0.78,
            [[88, 66, 50], [88, 66, 50]],
        );
    }
    crowd(
        s,
        &[
            [-18., 2.],
            [-16.6, 2.4],
            [10., -3.],
            [14., 1.],
            [15.4, 0.4],
            [40., -3.],
        ],
    );
}

/// A yard behind bars, `[x, z, l, w]`.
fn yard(s: &mut Site, [x, z, l, w]: [f32; 4]) {
    let y = GROUND;
    s.block([140, 124, 92], [x, z, l, w], 0., y + 0.07);
    let ring = [[-0.5, -0.5], [0.5, -0.5], [0.5, 0.5], [-0.5, 0.5]]
        .map(|[u, v]| Vec2::new(x + u * l, z + v * w));
    for i in 0..4 {
        let [a, b] = [ring[i], ring[(i + 1) % 4]];
        for up in [0.2, 1.1, 2.] {
            s.rod(BARS, point(a, y + up), point(b, y + up), 0.03);
        }
        let n = s.steps(
            (a.distance(b) / 0.35) as usize,
            (a.distance(b) / 1.2) as usize,
            2,
        );
        for k in 0..n {
            let p = point(a.lerp(b, k as f32 / n as f32), y);
            s.rod(BARS, p, p + 2.1 * Vec3::Y, 0.02);
        }
        s.m.collide(
            point(0.5 * (a + b), y + 1.),
            (point(b - a, 0.).abs() + Vec3::new(0.1, 2., 0.1)).abs(),
        );
    }
}

/// Aymar Embury's houses of 1934: red brick with bands of limestone, low round the pool.
fn old_zoo(s: &mut Site) {
    pool(s, false);
    let y = GROUND;
    let lines: [([[f32; 2]; 2], f32, f32); 5] = [
        ([[-51., -26.], [-51., 24.]], 4.6, 0.),
        ([[50., -26.], [50., 24.]], 4.6, 0.),
        ([[-34., -36.], [-9., -36.]], 5., 0.),
        ([[9., -36.], [34., -36.]], 5., 0.),
        ([[-8., -37.], [8., -37.]], 6.2, 1.6),
    ];
    for (line, half, more) in &lines {
        let house = Range {
            line,
            half: *half,
            foot: 0.,
            eaves: y + 5. + more,
            ridge: y + 8.4 + 1.4 * more,
            over: 0.4,
        };
        house.draw(s, [BRICK, SLATE]);
        house.windows(s, [PANE, LIME], 4., [1.7, y + 1.6, y + 4.1], Head::Round);
        for (lo, hi) in [(0., 0.7), (4.5 + more, 4.8 + more)] {
            Range {
                half: half + 0.05,
                foot: y + lo,
                eaves: y + hi,
                ridge: y + hi + 0.01,
                over: 0.,
                ..house
            }
            .band(s, LIME);
        }
    }
    // The cages along the fronts, a lion's among them.
    for x in [-29., -14., 14., 29.] {
        yard(s, [x, -26.8, 10., 6.]);
        big_cat(
            s,
            [x - 1.5, -26.5],
            if x < 0. {
                [186, 142, 86]
            } else {
                [168, 120, 70]
            },
        );
    }
    wings(s, BRICK);
    crowd(
        s,
        &[
            [-14., 9.],
            [-12.6, 9.6],
            [13., -12.],
            [14.6, -11.],
            [3., 15.],
            [-20., -16.],
            [24., 4.],
        ],
    );
}

/// The two brick wings that flank the Arsenal.
fn wings(s: &mut Site, brick: (Colour, Finish)) {
    let y = GROUND;
    for x in [-51.5, 51.5] {
        let line = [[x, 42.], [x, 66.]];
        let wing = Range {
            line: &line,
            half: 4.8,
            foot: 0.,
            eaves: y + 5.2,
            ridge: y + 8.6,
            over: 0.4,
        };
        wing.draw(s, [brick, SLATE]);
        wing.windows(s, [PANE, LIME], 4., [1.6, y + 1.6, y + 4.1], Head::Flat);
    }
}

fn big_cat(s: &mut Site, [x, z]: [f32; 2], coat: Colour) {
    let y = GROUND + 0.07;
    let body = [
        (Vec3::new(x - 0.75, y + 0.72, z), 0.2),
        (Vec3::new(x - 0.3, y + 0.74, z), 0.26),
        (Vec3::new(x + 0.4, y + 0.78, z), 0.3),
        (Vec3::new(x + 0.72, y + 0.88, z), 0.24),
    ];
    limb(s, &body, coat);
    limb(
        s,
        &[
            (Vec3::new(x + 0.72, y + 1., z), 0.3),
            (Vec3::new(x + 0.95, y + 1.02, z), 0.2),
            (Vec3::new(x + 1.16, y + 0.96, z), 0.1),
        ],
        coat.map(|v| v - 24),
    );
    for (u, v) in [(-0.6, -0.14), (-0.55, 0.14), (0.45, -0.16), (0.55, 0.16)] {
        s.rod(
            coat,
            Vec3::new(x + u, y + 0.7, z + v),
            Vec3::new(x + u, y, z + v),
            0.08,
        );
    }
    s.rod(
        coat,
        Vec3::new(x - 0.85, y + 0.75, z),
        Vec3::new(x - 1.5, y + 0.3, z),
        0.04,
    );
}

/// The sea lions' pool, with their rock in the middle and, since 1988, walls of glass.
fn pool(s: &mut Site, glass: bool) {
    let y = GROUND;
    let ring = |r: f32| -> Vec<Vec2> {
        (0..8)
            .map(|k| Vec2::from_angle(PI * (k as f32 + 0.5) / 4.) * r)
            .collect()
    };
    s.with_finish(Finish::Stone, |s| {
        s.polygon(LIME, &ring(12.6), 0., y + 0.3);
        if !glass {
            s.polygon(LIME, &ring(11.8), 0., y + 0.7);
        }
    });
    let high = if glass { 1.35 } else { 0.76 };
    if glass {
        s.with_finish(Finish::Glass, |s| {
            s.polygon([116, 158, 160], &ring(11.4), 0., y + 1.3)
        });
        for p in ring(11.5) {
            s.block(LIME, [p.x, p.y, 0.7, 0.7], 0., y + 1.7);
        }
    } else {
        let [a, n] = [ring(11.8), ring(12.)];
        for i in 0..8 {
            s.rod(
                BARS,
                point(n[i], y + 1.5),
                point(n[(i + 1) % 8], y + 1.5),
                0.04,
            );
            s.rod(BARS, point(a[i], y), point(n[i], y + 1.5), 0.05);
        }
    }
    let finish = s.m.set_finish(Finish::Pond);
    s.polygon(POOL, &ring(11.1), y, y + high);
    s.m.set_finish(finish);
    let tiers: [(f32, f32, [f32; 2]); 3] = [
        (4.2, 0.35, [0., 0.]),
        (2.8, 1., [-0.6, 0.3]),
        (1.5, 1.8, [-0.9, 0.2]),
    ];
    for (r, up, at) in tiers {
        s.roundel(
            ROCK,
            at,
            &[
                (r * 1.1, y),
                (r, y + high + up - 0.3),
                (0.8 * r, y + high + up),
                (0., y + high + up + 0.05),
            ],
        );
    }
    for (at, way, up) in [
        ([2.6, 0.9], 0.4, 0.38),
        ([-0.6, 2.2], 1.9, 1.02),
        ([-1., 0.], -2.4, 1.82),
        ([6.6, -4.], 2.6, -0.25),
        ([-7., 3.4], -0.7, -0.25),
    ] {
        s.placed(Vec2::from(at), way, |s| {
            let y = y + high + up;
            let body = [
                (Vec3::new(-1.1, y + 0.08, 0.), 0.07),
                (Vec3::new(-0.5, y + 0.2, 0.), 0.2),
                (Vec3::new(0.1, y + 0.32, 0.), 0.28),
                (Vec3::new(0.45, y + 0.62, 0.), 0.22),
                (Vec3::new(0.6, y + 0.98, 0.), 0.14),
                (Vec3::new(0.86, y + 1.1, 0.), 0.07),
            ];
            limb(s, &body, SEAL);
            for z in [-1., 1.] {
                s.rod(
                    SEAL,
                    Vec3::new(0.25, y + 0.3, 0.2 * z),
                    Vec3::new(0.45, y + 0.02, 0.55 * z),
                    0.06,
                );
            }
        });
    }
}

/// Kevin Roche's zoo of 1988: a glazed walk on brick piers round the court, the rain forest's house
/// at its south-west corner, the penguins' house to the north and planting beds between.
fn new_zoo(s: &mut Site) {
    let y = GROUND;
    pool(s, true);
    for (at, l, w) in [
        ([-26., -13.], 18., 12.),
        ([26., -13.], 18., 12.),
        ([-26., 14.], 18., 11.),
        ([26., 14.], 18., 11.),
    ] {
        s.block(VINE, [at[0], at[1], l, w], 0., y + 0.35);
        beds(s, at, [l, w]);
    }
    for line in [
        [[-46., 22.], [-46., -26.]],
        [[-46., -26.], [-31., -40.]],
        [[-31., -40.], [31., -40.]],
        [[31., -40.], [46., -26.]],
        [[46., -26.], [46., 22.]],
        [[-46., 22.], [-30., 22.]],
        [[46., 22.], [30., 22.]],
    ] {
        walk(s, line.map(Vec2::from));
    }
    // The rain forest, under a stepped pyramid of skylights.
    let [x, z] = [-51.5, -44.];
    s.with_finish(TAN.1, |s| s.block(TAN.0, [x, z, 25., 25.], 0., y + 6.6));
    s.block(LIME, [x, z, 25.4, 25.4], y + 6.2, y + 6.8);
    s.with_finish(Finish::Glass, |s| {
        s.taper(GLASS, [x, z, 21., 21.], y + 6.8, y + 8.8, [14., 14.]);
        s.block(GLASS, [x, z, 11., 11.], y + 8.8, y + 9.8);
        s.taper(GLASS, [x, z, 12., 12.], y + 9.8, y + 12.4, [0.4, 0.4]);
    });
    // The penguins' and puffins' house.
    let house = [59., 0., 17., 36.];
    s.with_finish(TAN.1, |s| s.block(TAN.0, house, 0., y + 5.6));
    s.block(LIME, [59., 0., 17.4, 36.4], y + 5.2, y + 5.9);
    s.with_finish(Finish::Glass, |s| {
        s.gabled(GLASS, [59., 0., 8., 24.], [y + 5.9, y + 8.6])
    });
    let west = Range {
        line: &[[-56.5, -9.], [-56.5, 21.]],
        half: 4.2,
        foot: 0.,
        eaves: y + 3.8,
        ridge: y + 5.6,
        over: 0.3,
    };
    west.draw(s, [TAN, SLATE]);
    west.windows(s, [PANE, LIME], 4., [2.2, y + 0.8, y + 3.], Head::Flat);
    wings(s, TAN);
    crowd(
        s,
        &[
            [-14., 9.],
            [-12.6, 9.6],
            [13., -12.],
            [14.6, -11.],
            [3., 15.],
            [4.2, 15.4],
            [-15., -3.],
            [16., 3.],
            [0., -20.],
        ],
    );
}

/// Loose drifts of flowers over a planted square of `size`.
fn beds(s: &mut Site, at: [f32; 2], [l, w]: [f32; 2]) {
    const LEAF: Colour = [98, 130, 70];
    const FLOWERS: [Colour; 6] = [
        [196, 84, 96],
        LEAF,
        [226, 196, 88],
        [74, 108, 58],
        [204, 140, 176],
        LEAF,
    ];
    let [n, m] = [s.steps(13, 8, 4), s.steps(8, 5, 3)];
    for (i, u) in bays(l - 1., n).enumerate() {
        for (j, v) in bays(w - 1., m).enumerate() {
            // Each stands a little off its place, and next to others of its kind.
            let k = i * 7 + j * 13;
            let off = Vec2::from_angle(2.4 * k as f32) * 0.35;
            let c = FLOWERS[(i / 2 + 2 * (j / 2) + k % 5 / 4) % FLOWERS.len()];
            let size = [0.75, 0.5 + 0.12 * (k % 5) as f32];
            flowers(
                s,
                c,
                Vec2::from(at) + Vec2::new(u, v) + off,
                GROUND + 0.33,
                size,
            );
        }
    }
}

/// A bay-long glazed roof over a walk between brick piers, with vines on its trellis.
fn walk(s: &mut Site, [a, b]: [Vec2; 2]) {
    let y = GROUND;
    let long = a.distance(b);
    let way = (b - a) / long;
    let side = way.perp() * 1.9;
    let n = (long / 4.4).round().max(1.) as usize;
    for i in 0..=n {
        let p = a.lerp(b, i as f32 / n as f32);
        for q in [p - side, p + side] {
            s.with_finish(TAN.1, |s| s.block(TAN.0, [q.x, q.y, 0.8, 0.8], 0., y + 3.1));
            if s.near() {
                s.block(LIME, [q.x, q.y, 1., 1.], y + 3., y + 3.25);
                s.roundel(
                    VINE,
                    [q.x, q.y],
                    &[
                        (0.5, y + 0.05),
                        (0.62, y + 1.3),
                        (0.5, y + 2.6),
                        (0.2, y + 3.),
                    ],
                );
            }
        }
    }
    let over = side * 1.25;
    let rise = |p: Vec2, up: f32| point(p, y + up);
    s.with_finish(Finish::Glass, |s| {
        for out in [-1., 1.] {
            let quad = [
                rise(a + out * over, 3.3),
                rise(b + out * over, 3.3),
                rise(b, 4.7),
                rise(a, 4.7),
            ];
            face(s.m.part(GLASS), &quad, Vec3::Y);
            face(s.m.part(GLASS), &quad, Vec3::NEG_Y);
        }
    });
    for out in [-1., 1.] {
        s.strip(
            TRELLIS,
            [a + out * side, b + out * side],
            [y + 3.2, y + 3.4],
            0.3,
        );
    }
    let n = (long / 2.).ceil() as usize;
    for i in 0..n {
        let p = a.lerp(b, (i as f32 + 0.5) / n as f32);
        s.m.collide(rise(p, 4.), Vec3::new(3.6, 1.2, 3.6));
    }
}

/// George Delacorte's musical clock of 1965, on a triple arch of brick between the two zoos: bronze
/// animals dance round it, and two monkeys strike its bell.
fn clock(s: &mut Site) {
    s.placed(Vec2::new(52., 31.), 0.5 * PI, |s| {
        let y = GROUND;
        let wall = Wall::new([0., 1.7], [0., 1.], s.lod);
        let back = Wall::new([0., -1.7], [0., -1.], s.lod);
        s.with_finish(BRICK.1, |s| {
            for u in [-7.2, -2.4, 2.4, 7.2] {
                s.block(BRICK.0, [u, 0., 1.4, 3.4], 0., y + 3.);
            }
            for u in [-4.8, 0., 4.8] {
                let hole = Opening::new(u, 3.4, 0., y + 4.6, Head::Round);
                for w in [&wall, &back] {
                    w.arch(s.m.part(BRICK.0), hole, [4.8, y + 5.4], [-3.4, 0.]);
                }
                s.m.collide(Vec3::new(u, y + 5.1, 0.), Vec3::new(4.8, 0.7, 3.4));
            }
            s.block(BRICK.0, [0., 0., 4., 3.], y + 5.4, y + 8.6);
        });
        s.block(LIME, [0., 0., 16.2, 3.8], y + 5.4, y + 5.75);
        s.block(LIME, [0., 0., 4.4, 3.4], y + 8.6, y + 8.9);
        for w in [
            Wall::new([0., 1.52], [0., 1.], s.lod),
            Wall::new([0., -1.52], [0., -1.], s.lod),
        ] {
            let dial: Vec<Vec2> = (0..20)
                .map(|k| Vec2::from_angle(TAU * k as f32 / 20.) * 0.95)
                .collect();
            let at = |p: Vec2, proud: f32| w.point(p.x, y + 7.2 + p.y, proud);
            let quad: Vec<Vec3> = dial.iter().map(|&p| at(p, 0.05)).collect();
            face(
                s.m.part([232, 226, 206]),
                &quad,
                at(Vec2::ZERO, 1.) - at(Vec2::ZERO, 0.),
            );
            s.rod(
                BARS,
                at(Vec2::ZERO, 0.09),
                at(Vec2::new(0.35, 0.45), 0.09),
                0.04,
            );
            s.rod(
                BARS,
                at(Vec2::ZERO, 0.09),
                at(Vec2::new(-0.1, 0.78), 0.09),
                0.03,
            );
        }
        // The bell in its frame, and a monkey with a hammer on either side.
        for z in [-1.1, 1.1] {
            s.beam(
                BRONZE,
                Vec3::new(0., y + 8.9, z),
                Vec3::new(0., y + 11.1, 0.4 * z),
                0.09,
            );
        }
        s.roundel(
            BRONZE,
            [0., 0.],
            &[
                (0.72, y + 9.5),
                (0.55, y + 9.8),
                (0.42, y + 10.5),
                (0.1, y + 10.8),
                (0.08, y + 11.2),
            ],
        );
        for x in [-1.3, 1.3] {
            s.roundel(
                BRONZE,
                [x, 0.],
                &[
                    (0.32, y + 8.9),
                    (0.26, y + 9.6),
                    (0.3, y + 9.95),
                    (0.1, y + 10.15),
                    (0.2, y + 10.35),
                    (0., y + 10.6),
                ],
            );
            s.rod(
                BRONZE,
                Vec3::new(x, y + 9.9, 0.),
                Vec3::new(0.6 * x, y + 10.2, 0.1),
                0.06,
            );
        }
        // Six animals with their instruments, over the arches.
        for (i, x) in [-7., -5.2, -3.4, 3.4, 5.2, 7.].into_iter().enumerate() {
            let (r, h) = [
                (0.55, 1.5),
                (0.36, 1.7),
                (0.34, 1.4),
                (0.36, 1.5),
                (0.5, 1.35),
                (0.58, 1.6),
            ][i];
            let y = y + 5.75;
            s.roundel(
                BRONZE,
                [x, 0.],
                &[
                    (0.8 * r, y),
                    (r, y + 0.4 * h),
                    (0.7 * r, y + 0.68 * h),
                    (0.5 * r, y + 0.74 * h),
                    (0.58 * r, y + 0.88 * h),
                    (0., y + h),
                ],
            );
            for z in [-1., 1.] {
                s.rod(
                    BRONZE,
                    Vec3::new(x, y + 0.62 * h, 0.6 * r * z),
                    Vec3::new(x + 0.2, y + 0.6 * h, (r + 0.3) * z),
                    0.08,
                );
            }
        }
    });
}

fn crowd(s: &mut Site, at: &[[f32; 2]]) {
    if !s.near() {
        return;
    }
    let coats: [Colour; 5] = [
        [178, 64, 58],
        [64, 96, 146],
        [218, 186, 92],
        [92, 122, 82],
        [206, 198, 184],
    ];
    for (i, &p) in at.iter().enumerate() {
        person(
            s,
            Vec2::from(p),
            GROUND + 0.05,
            1.7 * i as f32,
            [coats[i % 5], [58, 62, 74]],
        );
    }
}
