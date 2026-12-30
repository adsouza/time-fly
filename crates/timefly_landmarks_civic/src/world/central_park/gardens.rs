//! The Conservatory Garden and the glass houses that stood there before it, and the Shakespeare
//! Garden beside the castle's rock.
use super::figures::{flowers, limb};
use super::*;
use timefly_core::landmarks::vista_rock;

const HEDGE: Colour = [62, 88, 48];
const YEW: Colour = [50, 76, 46];
const LAWN: Colour = [92, 132, 62];
const SPIREA: Colour = [132, 152, 72];
const FLAGS: Colour = [168, 158, 142];
const GRAVEL: Colour = [186, 166, 138];
const WATER: Colour = [72, 116, 120];
const COPING: Colour = [190, 180, 162];
const BRONZE: Colour = [88, 112, 98];
const IRON: Colour = [44, 50, 48];
const BARK: Colour = [92, 74, 62];
const WHITE_BLOOM: Colour = [240, 228, 226];
const PINK_BLOOM: Colour = [226, 150, 172];
const GLASS: Colour = [168, 192, 190];
const FRAME: Colour = [232, 234, 226];
const TULIPS: [Colour; 5] = [
    [214, 62, 58],
    [236, 190, 66],
    [226, 122, 60],
    [196, 84, 136],
    [118, 58, 112],
];

/// The three gardens' middles, uptown of the landmark's own, and their line across.
const NORTH: Vec2 = Vec2::new(73., 6.);
const SOUTH: Vec2 = Vec2::new(-62., 6.);

/// `+x` is uptown and `+z` toward Fifth Avenue.
pub(super) fn conservatory(s: &mut Site) {
    if s.phase == Some("glass") {
        return glass_houses(s);
    }
    let y = GROUND;
    s.with_finish(Finish::Stone, |s| {
        s.block(FLAGS, [4., 7., 52., 84.], 0., y + 0.05);
    });
    italian(s);
    french(s);
    english(s);
    gate(s);
}

/// The middle garden: a lawn between hedges and crabapples, and a jet before rising half rounds of
/// yew under a wisteria walk.
fn italian(s: &mut Site) {
    let y = GROUND;
    s.block(LAWN, [4., 11., 28., 40.], 0., y + 0.12);
    for x in [-11.2, 19.2] {
        s.block(YEW, [x, 11., 1.4, 42.], 0., y + 0.95);
    }
    for z in [-10., 32.] {
        for x in [-5.6, 13.6] {
            s.block(YEW, [x, z, 11., 1.3], 0., y + 0.95);
        }
    }
    for x in [-19.4, -14.6, 22.6, 27.4] {
        for (i, z) in bays(56., 9).map(|u| u + 14.).enumerate() {
            let c = if x < -17. || x > 25. {
                PINK_BLOOM
            } else {
                WHITE_BLOOM
            };
            crabapple(
                s,
                Vec2::new(x + 0.4 * (i % 2) as f32, z),
                1. + 0.12 * (i % 3) as f32,
                c,
            );
        }
    }
    let at = Vec2::new(4., -25.);
    basin(s, at, 4.7);
    s.roundel(
        [222, 236, 240],
        at.into(),
        &[
            (0.34, y + 0.5),
            (0.22, y + 2.6),
            (0.1, y + 3.9),
            (0., y + 4.3),
        ],
    );
    // The half rounds step up the slope behind the jet.
    let n = s.steps(26, 16, 8);
    for i in 0..4 {
        let r = 9.5 + 3. * i as f32;
        let up = y + 0.55 * i as f32;
        let c = if i % 2 == 0 { SPIREA } else { YEW };
        s.arc(FLAGS, at, [r - 1.5, 1.5], [PI, TAU], n, [0., up + 0.06]);
        s.arc(c, at, [r, 1.5], [PI, TAU], n, [0., up + 0.9]);
    }
    // The wisteria on its iron arbour.
    let r = 21.4;
    let posts = s.steps(17, 13, 7);
    let spot =
        |i: usize, r: f32| at + Vec2::from_angle(PI + PI * i as f32 / (posts - 1) as f32) * r;
    s.arc(FLAGS, at, [19.8, 4.4], [PI, TAU], n, [0., y + 2.1]);
    for i in 0..posts {
        for r in [r - 1.3, r + 1.9] {
            let foot = point(spot(i, r), y + 2.1);
            s.beam(IRON, foot, foot + 3. * Vec3::Y, 0.07);
        }
        if i + 1 < posts {
            for (k, c) in [(0.2, 0.), (0.8, 1.)] {
                let p = spot(i, r).lerp(spot(i + 1, r), k) + Vec2::splat(0.3 * c);
                let bloom = if i % 2 == 0 {
                    [150, 132, 190]
                } else {
                    [104, 134, 76]
                };
                s.roundel(
                    bloom,
                    p.into(),
                    &[
                        (0.8, y + 4.6),
                        (1.7, y + 5.05),
                        (1.5, y + 5.5),
                        (0., y + 5.75),
                    ],
                );
            }
        }
    }
}

fn crabapple(s: &mut Site, at: Vec2, size: f32, bloom: Colour) {
    let y = GROUND;
    let fork = point(at, y + 1.5 * size);
    s.rod(BARK, point(at, y), fork, 0.17 * size);
    for k in 0..3 {
        let out = radial(k, 3) * 1.15 * size;
        let head = at + out;
        s.rod(BARK, fork, point(head, y + 2.5 * size), 0.09 * size);
        let c = if k == 1 { bloom.map(|v| v - 14) } else { bloom };
        let y = y + (2. + 0.25 * k as f32) * size;
        s.roundel(
            c,
            head.into(),
            &[
                (0.7 * size, y),
                (1.55 * size, y + 0.7 * size),
                (1.3 * size, y + 1.5 * size),
                (0., y + 2.1 * size),
            ],
        );
    }
}

fn basin(s: &mut Site, at: Vec2, r: f32) {
    let y = GROUND;
    s.with_finish(Finish::Stone, |s| {
        s.ring(COPING, at, [r - 0.6, r], 0., y + 0.45)
    });
    let finish = s.m.set_finish(Finish::Pond);
    s.ring(WATER, at, [0., r - 0.55], y, y + 0.33);
    s.m.set_finish(finish);
}

/// The north garden: rings of tulips round three dancing maidens.
fn french(s: &mut Site) {
    let y = GROUND;
    s.with_finish(Finish::Stone, |s| {
        s.ring(FLAGS, NORTH, [0., 19.8], 0., y + 0.06)
    });
    basin(s, NORTH, 6.);
    let n = s.steps(14, 9, 5);
    for quarter in 0..4 {
        let mid = 0.5 * PI * quarter as f32 + 0.25 * PI;
        // The knots of santolina inside, and the tulips outside them.
        let inner = [mid - 0.62, mid + 0.62];
        s.arc([134, 146, 116], NORTH, [8.4, 3.4], inner, n, [0., y + 0.32]);
        let outer = [mid - 0.68, mid + 0.68];
        s.arc([72, 104, 52], NORTH, [15., 4.4], outer, n, [0., y + 0.3]);
        for (row, r) in [15.6, 16.7, 17.8, 18.8].into_iter().enumerate() {
            let c = TULIPS[(row + quarter) % TULIPS.len()];
            s.arc(c, NORTH, [r - 0.28, 0.56], outer, n, [y + 0.3, y + 0.62]);
        }
        s.arc(
            HEDGE,
            NORTH,
            [21.4, 1.3],
            [mid - 0.7, mid + 0.7],
            n,
            [0., y + 0.9],
        );
    }
    let foot = y + 0.33;
    s.with_finish(Finish::Stone, |s| {
        s.roundel(
            COPING,
            NORTH.into(),
            &[
                (2.2, y),
                (2., foot + 0.7),
                (1.6, foot + 0.9),
                (0., foot + 0.95),
            ],
        );
    });
    // Walter Schott's three maidens, hand in hand round the jet.
    for k in 0..3 {
        let at = NORTH + radial(k, 3) * 1.05;
        let y = foot + 0.9;
        s.roundel(
            BRONZE,
            at.into(),
            &[
                (0.42, y),
                (0.36, y + 0.5),
                (0.2, y + 0.95),
                (0.25, y + 1.3),
                (0.09, y + 1.48),
                (0.14, y + 1.62),
                (0., y + 1.8),
            ],
        );
        let next = NORTH + radial(k + 1, 3) * 1.05;
        let mid = 0.5 * (at + next) + (0.5 * (at + next) - NORTH) * 0.5;
        s.rod(BRONZE, point(at, y + 1.28), point(mid, y + 1.2), 0.055);
        s.rod(BRONZE, point(mid, y + 1.2), point(next, y + 1.28), 0.055);
    }
    s.roundel(
        [222, 236, 240],
        NORTH.into(),
        &[(0.1, foot + 0.9), (0.06, foot + 3.), (0., foot + 3.4)],
    );
}

/// The south garden: horseshoes of hedge and flowers round Mary and Dickon, of The Secret Garden,
/// with their birdbath.
fn english(s: &mut Site) {
    let y = GROUND;
    let n = s.steps(26, 16, 8);
    s.with_finish(Finish::Stone, |s| {
        s.ring(FLAGS, SOUTH, [0., 28.], 0., y + 0.05);
        s.block(FLAGS, [SOUTH.x + 14., SOUTH.y, 26., 50.], 0., y + 0.05);
    });
    let turn = [0.5 * PI, 1.5 * PI];
    for (i, r) in [9., 14.5, 20.].into_iter().enumerate() {
        s.arc([84, 112, 58], SOUTH, [r, 3.], turn, n, [0., y + 0.35]);
        s.arc(HEDGE, SOUTH, [r + 3., 0.7], turn, n, [0., y + 1.05]);
        for side in [-1., 1.] {
            let z = SOUTH.y + side * (r + 1.5);
            s.block([84, 112, 58], [SOUTH.x + 9., z, 18., 3.], 0., y + 0.35);
            s.block(
                HEDGE,
                [SOUTH.x + 9., z + side * 1.85, 18., 0.7],
                0.,
                y + 1.05,
            );
        }
        if !s.near() {
            continue;
        }
        let clumps = 14 + 6 * i;
        for k in 0..clumps {
            let a = 0.5 * PI + PI * (k as f32 + 0.5) / clumps as f32;
            bloom(
                s,
                SOUTH + Vec2::from_angle(a) * (r + 0.9 + 1.1 * (k % 2) as f32),
                k + 3 * i,
            );
        }
        for side in [-1., 1.] {
            for k in 0..8 {
                let x = SOUTH.x + 1.2 + 2.2 * k as f32;
                bloom(
                    s,
                    Vec2::new(x, SOUTH.y + side * (r + 0.9 + 1.1 * (k % 2) as f32)),
                    k + i,
                );
            }
        }
    }
    let at = SOUTH + Vec2::new(-3., 0.);
    basin(s, at, 3.4);
    let foot = y + 0.33;
    s.roundel(
        COPING,
        at.into(),
        &[(1.1, y), (1., foot + 0.5), (0., foot + 0.55)],
    );
    let y = foot + 0.5;
    // The girl stands with the bowl; the boy plays his flute at her feet.
    s.roundel(
        BRONZE,
        [at.x, at.y - 0.3],
        &[
            (0.2, y),
            (0.24, y + 0.75),
            (0.16, y + 1.05),
            (0.2, y + 1.3),
            (0.07, y + 1.45),
            (0.12, y + 1.6),
            (0., y + 1.74),
        ],
    );
    s.rod(
        BRONZE,
        Vec3::new(at.x, y + 1.3, at.y - 0.3),
        Vec3::new(at.x + 0.45, y + 1.5, at.y - 0.1),
        0.05,
    );
    s.roundel(
        BRONZE,
        [at.x + 0.5, at.y - 0.05],
        &[(0.05, y + 1.46), (0.34, y + 1.6), (0., y + 1.56)],
    );
    s.roundel(
        BRONZE,
        [at.x + 0.1, at.y + 0.5],
        &[
            (0.4, y),
            (0.3, y + 0.35),
            (0.2, y + 0.72),
            (0.07, y + 0.82),
            (0.13, y + 0.98),
            (0., y + 1.12),
        ],
    );
    for z in [-11., 23.] {
        for x in [-52., -45., -38.] {
            crabapple(s, Vec2::new(x, z + 0.4), 1.15, PINK_BLOOM);
        }
    }
}

fn bloom(s: &mut Site, at: Vec2, k: usize) {
    const COLOURS: [Colour; 6] = [
        [214, 116, 150],
        [150, 104, 168],
        [232, 200, 92],
        [236, 232, 222],
        [196, 78, 74],
        [112, 140, 72],
    ];
    let y = GROUND + 0.3;
    let high = 0.45 + 0.13 * (k % 4) as f32;
    flowers(s, COLOURS[k % COLOURS.len()], at, y, [0.75, high]);
}

/// The Vanderbilts' wrought-iron gate, from their house on Fifth Avenue.
fn gate(s: &mut Site) {
    let y = GROUND;
    let z = 49.4;
    for x in [-3.2, 1.2, 6.8, 11.2] {
        s.with_finish(Finish::Stone, |s| {
            s.block(COPING, [x, z, 1., 1.], 0., y + 4.4)
        });
        s.block(COPING, [x, z, 1.3, 1.3], y + 4.4, y + 4.7);
        s.roundel(
            COPING,
            [x, z],
            &[
                (0.3, y + 4.7),
                (0.44, y + 5.1),
                (0.16, y + 5.4),
                (0., y + 5.8),
            ],
        );
    }
    for (a, b, top) in [(-2.7, 0.7, 3.4), (7.3, 10.7, 3.4)] {
        let n = s.steps(12, 6, 3);
        for i in 0..=n {
            let x = a + (b - a) * i as f32 / n as f32;
            s.rod(IRON, Vec3::new(x, y, z), Vec3::new(x, y + top, z), 0.035);
        }
        for up in [0.3, 1.5, top - 0.2] {
            s.rod(IRON, Vec3::new(a, y + up, z), Vec3::new(b, y + up, z), 0.05);
        }
        s.m.collide(
            Vec3::new(0.5 * (a + b), y + 1.7, z),
            Vec3::new(b - a, 3.4, 0.2),
        );
    }
    // The leaves stand open; the crest goes over the way in.
    let n = s.steps(14, 8, 4);
    let bow = |i: usize, r: f32| {
        let a = PI * i as f32 / n as f32;
        Vec3::new(4. - (2.3 + r) * a.cos(), y + 4.2 + (1.4 + r) * a.sin(), z)
    };
    for i in 0..n {
        for r in [0., 0.45] {
            s.rod(IRON, bow(i, r), bow(i + 1, r), 0.05);
        }
        s.rod(IRON, bow(i, 0.), bow(i + 1, 0.45), 0.03);
    }
    for (x, way) in [(1.7, 0.4), (6.3, 2.74)] {
        let far = Vec2::new(x, z) - Vec2::from_angle(way) * Vec2::new(-1., 1.) * 2.1;
        for up in [0.3, 1.6, 3.4] {
            s.rod(IRON, Vec3::new(x, y + up, z), point(far, y + up), 0.045);
        }
        for i in 0..7 {
            let p = Vec2::new(x, z).lerp(far, i as f32 / 6.);
            s.rod(IRON, point(p, y + 0.1), point(p, y + 3.5), 0.03);
        }
    }
    // Hedges close the garden off from the street.
    for x in [-26., 34.] {
        s.block(HEDGE, [x, z - 0.6, 40., 1.4], 0., y + 1.5);
    }
}

/// The glass conservatory of 1899: a palm house under a dome of glass between long wings.
fn glass_houses(s: &mut Site) {
    let y = GROUND;
    s.with_finish(Finish::Asphalt, |s| {
        s.block(GRAVEL, [0., 7., 150., 60.], 0., y + 0.05)
    });
    for x in [-43., 43.] {
        greenhouse(s, [x, 4., 52., 9.], 3., 6.6);
    }
    for x in [-66., -22., 22., 66.] {
        greenhouse(s, [x, 4., 10., 24.], 3.4, 8.);
    }
    let hall = [0., 4., 26., 20.];
    s.with_finish(Finish::Stone, |s| s.block(COPING, hall, 0., y + 0.9));
    s.with_finish(Finish::Glass, |s| {
        s.block(GLASS, [0., 4., 25.4, 19.4], y + 0.9, y + 6.4);
        s.taper(GLASS, [0., 4., 26., 20.], y + 6.4, y + 10.2, [15., 11.]);
        s.block(GLASS, [0., 4., 14.4, 10.4], y + 10.2, y + 11.8);
        s.taper(GLASS, [0., 4., 15., 11.], y + 11.8, y + 15., [6., 2.]);
    });
    if s.near() {
        for x in bays(25.4, 9) {
            for z in [-5.75, 13.75] {
                s.block(FRAME, [x, z, 0.14, 0.12], y + 0.9, y + 6.4);
            }
        }
        for up in [6.3, 10.1, 11.7] {
            let half = if up < 7. { [13., 10.] } else { [7.4, 5.4] };
            for z in [-1., 1.] {
                s.block(
                    FRAME,
                    [0., 4. + z * half[1], 2. * half[0], 0.2],
                    y + up,
                    y + up + 0.2,
                );
            }
        }
    }
    // Beds of flowers in patterns before the doors, as the plates of the time show them.
    for (i, x) in [-54., -36., -14., 14., 36., 54.].into_iter().enumerate() {
        s.turn(
            [84, 120, 58],
            [x, 27.],
            &[(5.2, y + 0.08), (4.8, y + 0.3), (0., y + 0.42)],
        );
        for (k, r) in [4., 2.7, 1.3].into_iter().enumerate() {
            let c = TULIPS[(i + k) % TULIPS.len()];
            s.ring(c, Vec2::new(x, 27.), [r - 0.5, r], y + 0.3, y + 0.58);
        }
    }
}

/// A house of glass on a low wall, `[x, z, l, w]`, with white ribs.
fn greenhouse(s: &mut Site, at: [f32; 4], eaves: f32, ridge: f32) {
    let y = GROUND;
    let [x, z, l, w] = at;
    s.with_finish(Finish::Stone, |s| s.block(COPING, at, 0., y + 0.8));
    s.with_finish(Finish::Glass, |s| {
        s.block(GLASS, [x, z, l - 0.3, w - 0.3], y + 0.8, y + eaves);
        s.gabled(GLASS, at, [y + eaves, y + ridge]);
    });
    if !s.near() {
        return;
    }
    let along = l > w;
    let (long, deep) = if along { (l, w) } else { (w, l) };
    for u in bays(long, (long / 2.4) as usize) {
        for side in [-1., 1.] {
            let p = |out: f32, up: f32| {
                let [a, b] = if along { [u, out] } else { [out, u] };
                Vec3::new(x + a, y + up, z + b)
            };
            let edge = side * (0.5 * deep + 0.03);
            s.rod(FRAME, p(edge, 0.8), p(edge, eaves), 0.06);
            s.rod(FRAME, p(edge, eaves + 0.03), p(0., ridge + 0.03), 0.05);
        }
    }
}

/// Where the Shakespeare Garden's middle lies in the park.
const SHAKESPEARE: Vec2 = Vec2::new(-444., -171.);

/// How high the slope of the castle's rock is in the garden's model.
fn slope(p: Vec2) -> f32 {
    GROUND + vista_rock::lift_m((SHAKESPEARE + p).into())
}

/// Paths of broken stone, rustic fences and beds of the flowers of the plays, up the slope toward
/// the castle; and the Swedish Cottage, a schoolhouse from the Philadelphia fair of 1876.
///
/// `+x` is uptown and `-z` toward Central Park West.
pub(super) fn shakespeare(s: &mut Site) {
    cottage(s);
    let flowers = match s.phase {
        Some("cottage") => return,
        Some("overgrown") => 0,
        _ => 5,
    };
    const PATHS: [&[[f32; 2]]; 4] = [
        &[
            [-9.3, -23.6],
            [-9.1, -20.5],
            [-8.7, -16.8],
            [-8., -12.],
            [-6.6, -11.5],
            [-3.8, -9.4],
            [-3.2, -8.3],
            [-3.6, -6.6],
            [-5.6, -4.4],
            [-7.8, -2.7],
            [-8.7, 3.4],
            [-9.6, 7.6],
            [-6.4, 9.2],
            [-3.9, 9.3],
            [1., 8.],
            [5.3, 6.1],
        ],
        &[[5.3, 6.1], [5., -1.3], [1.1, -9.6], [-3.2, -8.3]],
        &[[1.1, -9.6], [10.4, -13.4]],
        &[[5.3, 6.1], [11., 13.], [16., 21.], [18.1, 26.6]],
    ];
    for (n, path) in PATHS.iter().enumerate() {
        for pair in path.windows(2) {
            let [a, b] = [Vec2::from(pair[0]), Vec2::from(pair[1])];
            let long = a.distance(b);
            let way = (b - a) / long;
            let side = way.perp();
            let steps = (long / 0.9).ceil() as usize;
            for i in 0..steps {
                let p = a.lerp(b, (i as f32 + 0.5) / steps as f32);
                let up = slope(p);
                let half = way * 0.5 * long / steps as f32;
                let ring = [
                    p - half - side * 0.95,
                    p + half - side * 0.95,
                    p + half + side * 0.95,
                    p - half + side * 0.95,
                ];
                s.with_finish(Finish::Stone, |s| {
                    prism(s.m.part(FLAGS), &ring, up - 0.5, up + 0.12, false)
                });
            }
            let posts = (long / 2.4).ceil() as usize;
            for out in [-1.4, 1.4] {
                let foot = |i: usize| {
                    let p = a.lerp(b, i as f32 / posts as f32) + side * out;
                    point(p, slope(p))
                };
                for i in 0..posts {
                    if s.near() {
                        fence(s, foot(i), foot(i + 1));
                    }
                    let p = a.lerp(b, (i as f32 + 0.5) / posts as f32);
                    for k in 0..flowers {
                        let at = p
                            + side * out * (1.3 + 0.36 * k as f32)
                            + way * (0.5 * (k % 3) as f32 - 0.5);
                        tuft(s, at, i + k + 3 * n);
                    }
                    if flowers == 0 {
                        let at = p + side * out * 1.5;
                        shrub(s, at, 0.9 + 0.3 * (i % 3) as f32);
                    }
                }
            }
        }
    }
    for at in [
        [13., -5.],
        [15.5, 4.],
        [-13., -14.],
        [-14.5, -6.],
        [-12., 4.],
        [0., 15.],
        [7., 19.],
        [-1., 1.],
        [9., 1.],
    ] {
        shrub(s, Vec2::from(at), 1.5);
    }
}

fn tuft(s: &mut Site, at: Vec2, k: usize) {
    const COLOURS: [Colour; 7] = [
        [186, 74, 128],
        [236, 188, 72],
        [112, 64, 130],
        [92, 128, 60],
        [224, 98, 70],
        [240, 232, 222],
        [92, 128, 60],
    ];
    let y = slope(at) - 0.05;
    let high = 0.4 + 0.1 * (k % 4) as f32;
    if s.near() {
        flowers(s, COLOURS[k % COLOURS.len()], at, y, [0.36, high]);
    }
}

fn shrub(s: &mut Site, at: Vec2, r: f32) {
    let y = slope(at) - 0.3;
    s.roundel(
        HEDGE,
        at.into(),
        &[
            (0.8 * r, y),
            (r, y + 0.7 * r),
            (0.75 * r, y + 1.3 * r),
            (0., y + 1.6 * r),
        ],
    );
}

/// One bay of fence, of boughs with their bark on.
fn fence(s: &mut Site, a: Vec3, b: Vec3) {
    let up = Vec3::Y;
    s.rod(BARK, a - 0.2 * up, a + 1.05 * up, 0.075);
    s.rod(BARK, a + 0.95 * up, b + 0.95 * up, 0.055);
    s.rod(BARK, a + 0.2 * up, b + 0.2 * up, 0.05);
    s.rod(BARK, a + 0.2 * up, b + 0.95 * up, 0.04);
    s.rod(BARK, a + 0.95 * up, b + 0.2 * up, 0.04);
}

fn cottage(s: &mut Site) {
    const PINE: Colour = [104, 70, 48];
    const TRIM: Colour = [142, 104, 70];
    const SHINGLE: Colour = [86, 80, 76];
    const PANE: Colour = [66, 82, 84];
    let y = GROUND;
    s.placed(Vec2::new(-0.6, -35.5), 0.23, |s| {
        s.with_finish(Finish::Timber, |s| {
            s.block(PINE, [0., 0., 14.6, 12.], 0., y + 4.2);
            s.block(PINE, [0., -9., 9.6, 7.], 0., y + 3.6);
        });
        s.with_finish(Finish::RoofTile, |s| {
            s.gabled(SHINGLE, [0., 0., 16.2, 13.6], [y + 4.1, y + 8.1]);
            s.hipped(SHINGLE, [0., -9., 11., 8.], [y + 3.5, y + 6.]);
        });
        // The gabled porch over the door, with its carved boards.
        s.with_finish(Finish::Timber, |s| {
            s.block(PINE, [0., 7.1, 4., 2.6], y + 2.9, y + 3.3)
        });
        s.gabled(SHINGLE, [0., 7.2, 5., 3.4], [y + 3.3, y + 5.2]);
        for x in [-1.8, 1.8] {
            s.block(TRIM, [x, 8.2, 0.24, 0.24], 0., y + 3.);
        }
        s.windows(
            [PANE, TRIM],
            [0., 0., 14.6, 12.],
            &[(y + 1.3, y + 3., Head::Flat)],
            [2.9, 1.3],
        );
        let front = Wall::new([0., 6.], [0., 1.], s.lod);
        front.pane(
            s.m.part([72, 46, 32]),
            Opening::new(0., 1.6, y + 0.1, y + 2.5, Head::Flat),
            0.05,
        );
        s.block(TRIM, [0., 0., 14.8, 12.2], y + 3.2, y + 3.4);
        s.with_finish(Finish::Brick, |s| {
            s.block([140, 84, 66], [3.4, -1.4, 1.2, 0.9], y + 5.5, y + 9.2)
        });
    });
    // A log to sit on, by the path.
    limb(
        s,
        &[
            (Vec3::new(4., y + 0.42, -26.4), 0.16),
            (Vec3::new(6.2, y + 0.42, -26.4), 0.16),
        ],
        BARK,
    );
}
