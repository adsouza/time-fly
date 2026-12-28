//! The south end of Chelsea Waterside Park's play area (Michael Van Valkenburgh Associates and
//! Monstrum, 2018): a striped pipefish some 25 m long, open between its slats, that winds round
//! three timber bollards with its head on a rubber hill; the slides from both; and the sand with
//! its giant oyster.
//!
//! Local `+x` points along Eleventh Avenue to West 24th Street and `+z` to the avenue.
use super::*;

const YELLOW: Colour = [240, 190, 26];
const NAVY: Colour = [38, 40, 70];
const CORAL: Colour = [208, 78, 44];
const TEAL: Colour = [28, 138, 140];
const TIMBER: Colour = [128, 92, 68];
const DARK_TIMBER: Colour = [100, 72, 54];
const MOSS: Colour = [104, 118, 58];
const SHADE: Colour = [52, 40, 34];
const PANE: Colour = [176, 210, 226];
const CHUTE: Colour = [112, 78, 62];
const EYE: Colour = [206, 226, 206];
const TERRACOTTA: Colour = [204, 102, 50];
const SAND: Colour = [222, 206, 170];
const KERB: Colour = [170, 168, 162];
const LAWN: Colour = [104, 136, 72];
const LEDGE: Colour = [160, 158, 150];
const SHELL: [Colour; 3] = [[206, 204, 200], [150, 144, 138], [112, 102, 94]];

/// A place read off the park's plan by its architects, in tens of the drawing's pixels, 1.82 of
/// them to the metre.
fn plan(x: f32, y: f32) -> Vec2 {
    Vec2::new((x - 33.5) / 1.82, (y - 26.2) / 1.82)
}

fn line(points: &[[f32; 2]], per_point: usize) -> Vec<Vec2> {
    let through: Vec<Vec2> = points.iter().map(|[x, y]| plan(*x, *y)).collect();
    curved(&through, per_point)
}

/// The hill's middle, its reach along `x` and `z`, and its height (m).
const HILL: Vec2 = Vec2::new(1.4, 6.4);
const HILL_REACH: Vec2 = Vec2::new(6.2, 4.4);
const HILL_M: f32 = 1.5;

/// The rubber ground's height at `p`: level but for the hill.
fn ground_y(p: Vec2) -> f32 {
    let far = ((p - HILL) / HILL_REACH).length().min(1.);
    GROUND + HILL_M * (1. - far * far * (3. - 2. * far))
}

/// The pipefish from the root of its fan tail to the tip of its snout. Heights are above the
/// ground under each station.
pub fn fish() -> Hull {
    #[rustfmt::skip]
    let spine = [
        ([26.6, 19.8], 0.70, [0.20, 0.20, 0.20]),
        ([30.0, 23.4], 0.75, [0.34, 0.34, 0.32]),
        ([34.0, 25.0], 0.90, [0.52, 0.52, 0.48]),
        ([38.5, 24.2], 1.15, [0.76, 0.74, 0.70]),
        ([41.4, 23.0], 1.35, [0.92, 0.90, 0.84]),
        ([44.2, 24.2], 1.45, [1.00, 0.98, 0.92]),
        ([45.2, 27.2], 1.50, [1.02, 1.00, 0.94]),
        ([43.2, 30.6], 1.45, [1.02, 1.00, 0.94]),
        ([40.4, 33.6], 1.30, [1.00, 1.00, 0.94]),
        ([38.9, 36.8], 1.12, [0.98, 1.00, 0.92]),
        ([37.0, 39.0], 1.06, [1.06, 1.06, 0.94]),
        ([34.8, 39.9], 0.98, [0.92, 0.94, 0.84]),
        ([33.2, 39.8], 0.82, [0.42, 0.44, 0.40]),
        ([31.6, 39.2], 0.70, [0.21, 0.20, 0.20]),
        ([29.0, 38.2], 0.66, [0.17, 0.16, 0.16]),
    ];
    let stations = spine.map(|([x, y], over, half)| {
        let at = plan(x, y);
        station([at.x, ground_y(at) + over, at.y], half)
    });
    Hull::new(&stations, GROUND)
}

/// Where the solid yellow head begins and where the dark cap before the snout does.
const HEAD: f32 = 0.775;
const CAP: f32 = 0.87;
const SNOUT: f32 = 0.905;
/// The bands of slats between tail and head.
const BANDS: usize = 18;

fn band(share: f32) -> Colour {
    match share {
        s if s > SNOUT => YELLOW,
        s if s > CAP => NAVY,
        s if s > HEAD => YELLOW,
        s => [NAVY, YELLOW][(s / HEAD * BANDS as f32) as usize % 2],
    }
}

/// The doors: one by the black slide, one into the bollard it winds round, one by the net.
fn door(share: f32, turn: f32) -> bool {
    [
        (0.36..0.40, 0.14..0.42),
        (0.47..0.51, 0.60..0.86),
        (0.66..0.70, 0.58..0.84),
    ]
    .iter()
    .any(|(along, round)| along.contains(&share) && round.contains(&turn))
}

pub fn pipefish(s: &mut Site) {
    ground(s);
    let mut paints = Paints::default();
    draw_fish(s, &mut paints);
    draw_bollards(s, &mut paints);
    slides(s, &mut paints);
    oyster(s, &mut paints, plan(22.4, 7.4), 1.);
    oyster(s, &mut paints, plan(22.6, 11.6), 0.55);
    paints.lay(s);
}

fn ground(s: &mut Site) {
    #[rustfmt::skip]
    let rubber = line(&[
        [13., 16.4], [19., 15.2], [27.4, 12.4], [37.4, 15.6], [46.8, 20.8], [54.6, 22.6],
        [55.6, 30.], [55.4, 38.], [55.4, 46.4], [44., 47.2], [33., 45.0], [23.6, 41.6],
        [22.6, 35.], [22.4, 27.], [16., 22.4],
    ], 3);
    s.polygon(TERRACOTTA, &rubber, 0., GROUND);
    #[rustfmt::skip]
    let sand = line(&[
        [16.2, 5.6], [21.4, 3.8], [31., 3.6], [42., 3.6], [48.6, 6.4], [49., 13.], [53., 18.4],
        [52.6, 22.6], [46.6, 21.2], [37.2, 16.], [27.2, 12.8], [19., 15.6], [15.4, 12.6],
    ], 3);
    s.polygon(SAND, &sand, 0., GROUND - 0.04);
    if s.near() {
        for i in 0..sand.len() {
            let [a, b] = [sand[i], sand[(i + 1) % sand.len()]];
            let side = (b - a).normalize_or_zero().perp() * 0.1;
            let edge = [a - side, b - side, b + side, a + side];
            prism(s.m.part(KERB), &edge, 0.2, GROUND + 0.1, false);
        }
    }
    // The planted island in the sand.
    let bed = line(
        &[
            [27.4, 8.],
            [32., 5.8],
            [36.8, 8.4],
            [37.2, 13.4],
            [34., 15.],
            [28., 12.],
        ],
        3,
    );
    s.polygon(LAWN, &bed, 0.2, GROUND + 0.12);
    for ([x, y], high) in [([29.6, 9.8], 5.2), ([33.8, 8.2], 6.0), ([34.8, 12.4], 5.4)] {
        s.tree(plan(x, y), GROUND, high);
    }

    // The hill, and the ledges of rough stone up its west side.
    let (rings, sides) = (s.steps(10, 6, 3), s.steps(36, 24, 12));
    let on = |i: usize, k: usize| {
        let p = HILL + radial(k, sides) * HILL_REACH * (i as f32 / rings as f32);
        point(p, ground_y(p) + 0.02 - if i == rings { 0.05 } else { 0. })
    };
    let hill = s.m.smooth_part(TERRACOTTA);
    for i in 0..rings {
        for k in 0..sides {
            face(
                hill,
                &[on(i, k), on(i + 1, k), on(i + 1, k + 1), on(i, k + 1)],
                Vec3::Y,
            );
        }
    }
    for (share, top) in [(0.62, 0.55), (0.45, 0.95), (0.27, 1.3)] {
        let size = HILL_REACH * share * 1.7;
        s.m.collide(
            point(HILL, GROUND + top / 2.),
            Vec3::new(size.x, top, size.y),
        );
    }
    #[rustfmt::skip]
    let ledges = [
        [23.8, 25.2], [25.4, 27.2], [27., 29.2], [28.6, 31.], [26.8, 32.8], [24.6, 34.6],
        [23.4, 36.8], [25., 30.6], [26., 35.4],
    ];
    for (i, [x, y]) in ledges.into_iter().enumerate() {
        let (at, high) = (plan(x, y), 0.4 + 0.5 * chance(i, 11));
        let (long, deep) = (1.3 + 0.5 * chance(i, 12), 0.8 + 0.3 * chance(i, 13));
        let turn = Vec2::from_angle(0.8 + 0.5 * chance(i, 14));
        let ring = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
            .map(|(u, v)| at + turn * u * long / 2. + turn.perp() * v * deep / 2.);
        prism(s.m.part(LEDGE), &ring, GROUND - 0.1, GROUND + high, false);
        s.m.collide(point(at, GROUND + high / 2.), Vec3::new(long, high, long));
    }
    #[rustfmt::skip]
    let weeds = [
        [41.4, 33.6, 3.0], [42.4, 34.4, 3.8], [43.4, 33.6, 2.6], [42.9, 32.6, 3.3],
        [31., 21.4, 1.9], [31.8, 20.6, 2.6], [36.4, 27.0, 2.2], [35.6, 27.8, 2.9],
        [18.4, 9.4, 2.0], [19.2, 10.2, 2.7], [18.2, 10.9, 1.6],
    ];
    s.reeds(weeds.map(|[x, y, high]| {
        let at = plan(x, y);
        [at.x, at.y, high]
    }));
}

fn draw_fish(s: &mut Site, paints: &mut Paints) {
    let fish = fish();
    // Slats with gaps between them on the body, whole boards on head and snout.
    let columns = s.steps(5, 3, 1);
    let laid = Planking {
        round: s.steps(24, 16, 10),
        along: s.steps(93, 70, 46),
        fill: 0.76,
    };
    let share = |col: usize| (col as f32 + 0.5) / laid.along as f32;
    let turn = |row: usize| (row as f32 + 0.5) / laid.round as f32;
    fish.plank(paints, &laid, |row, col| {
        (share(col) <= HEAD && !door(share(col), turn(row))).then(|| band(share(col)))
    });
    let whole = Planking { fill: 1., ..laid };
    fish.plank(paints, &whole, |_, col| {
        (share(col) > HEAD).then(|| band(share(col)))
    });
    fish.wall(&mut s.m, [30, 6], |share, turn| !door(share, turn));
    if s.near() {
        // The frames the slats are nailed to, and the floor inside.
        for k in 0..=BANDS {
            let at = HEAD * k as f32 / BANDS as f32;
            fish.hoop(paints, band((at - 0.01).max(0.)), at, 0.12, -0.05);
        }
        for k in 0..12 * columns {
            let edge = |k: usize| {
                let share = 0.2 + 0.56 * k as f32 / (12 * columns) as f32;
                [0.40, 0.60].map(|turn| fish.skin(share, turn, -0.12))
            };
            let ([a, b], [d, e]) = (edge(k), edge(k + 1));
            paints.board(TIMBER, [a, b, e, d]);
        }
    }
    // Eyes, the round breast fins behind the head, and the fan of the tail.
    for turn in [0.15, 0.85] {
        fish.badge(paints, EYE, [0.838, turn], [0.62, 0.62, 0.1, 0.03], 10);
        fish.badge(paints, TEAL, [0.838, turn], [0.36, 0.36, 0.1, 0.07], 10);
        fish.badge(paints, RUBBER, [0.838, turn], [0.2, 0.2, 0.1, 0.1], 8);
    }
    for way in [1., -1.] {
        let f = fish.frame(HEAD - 0.012);
        let hub = f.at + f.side * way * 1.02;
        let fan: Vec<Vec3> = (0..12)
            .map(|k| {
                let p = radial(k, 12);
                hub - f.along * (0.3 + p.x * 0.75)
                    + f.up * p.y * 0.85
                    + f.side * way * (0.22 - 0.2 * p.x)
            })
            .collect();
        paints.plate(CORAL, &fan, 0.1);
    }
    let f = fish.frame(0.);
    let fan = [
        (0.1, 0.18),
        (-0.95, 0.72),
        (-1.12, 0.3),
        (-1.12, -0.25),
        (-0.95, -0.5),
        (0.1, -0.18),
    ]
    .map(|(back, high)| f.at + f.along * back + Vec3::Y * high);
    paints.plate(CORAL, &fan, 0.1);
    // Teal posts wherever its belly is off the ground.
    for k in 0..15 {
        let at = 0.03 + 0.052 * k as f32;
        for side in [0.44, 0.56] {
            let head = fish.skin(at, side, -0.02);
            let foot = ground_y(head.xz()) - 0.1;
            s.beam(TEAL, head.with_y(foot), head, 0.07);
        }
    }
}

/// The three bollards: where each stands, how high and how wide it is (m).
fn bollards() -> [(Vec2, f32, f32); 3] {
    [
        (plan(41.1, 26.1), 7.0, 0.74),
        (plan(41.3, 28.8), 6.4, 0.7),
        (plan(43.0, 27.6), 3.4, 0.62),
    ]
}

fn draw_bollards(s: &mut Site, paints: &mut Paints) {
    for (n, (at, high, r)) in bollards().into_iter().enumerate() {
        let sides = s.steps(20, 14, 8);
        let ring = |k: usize, r: f32, y: f32| point(at + radial(k, sides) * r, GROUND + y);
        // Dark within, so the slots between the staves read as openings.
        let core: Vec<Vec2> = (0..sides)
            .map(|k| at + radial(k, sides) * (r - 0.12))
            .collect();
        prism(s.m.part(SHADE), &core, GROUND, GROUND + high - 0.35, false);
        let roof: Vec<Vec3> = (0..sides).map(|k| ring(k, r - 0.13, high - 0.3)).collect();
        paints.plate(PANE, &roof, 0.04);
        for k in 0..sides {
            // Moss climbs higher on some staves than others.
            let moss = 0.9 + 1.5 * chance(k, 20 + n);
            let wood = [TIMBER, DARK_TIMBER][usize::from(chance(k, 30 + n) > 0.6)];
            let slot = if k % 2 == 0 { 0.7 } else { 1.5 };
            for (c, lo, hi) in [
                (MOSS, 0., moss),
                (wood, moss, high - slot),
                (wood, high - slot + 0.4, high),
            ] {
                paints.board(
                    c,
                    [
                        ring(k, r, lo),
                        ring(k + 1, r, lo),
                        ring(k + 1, r, hi),
                        ring(k, r, hi),
                    ],
                );
            }
        }
        if s.near() {
            for y in [high - 1.75, high - 1.6, high - 0.42] {
                for k in 0..sides {
                    let hoop = [(k, y), (k + 1, y), (k + 1, y + 0.08), (k, y + 0.08)];
                    paints.board(RUBBER, hoop.map(|(k, y)| ring(k, r + 0.03, y)));
                }
            }
        }
        s.m.collide(
            point(at, GROUND + high / 2.),
            Vec3::new(1.75 * r, high, 1.75 * r),
        );
    }
    // The net up to the lowest of them, on the side away from the fish.
    let low = |x: f32, y: f32| point(plan(x, y), GROUND + 0.05);
    let high = |x: f32, y: f32, up: f32| point(plan(x, y), GROUND + up);
    paints.net(
        [
            low(37.4, 27.6),
            low(38.8, 31.2),
            high(41.9, 30.1, 3.),
            high(40.3, 28.6, 3.),
        ],
        [8, 9],
    );
}

/// A trough `wide` across with sides `lip` high, along a line of points.
fn trough(s: &mut Site, paints: &mut Paints, c: Colour, at: &[Vec3], [wide, lip]: [f32; 2]) {
    let stations: Vec<hull::Station> = at
        .iter()
        .map(|p| station(p.to_array(), [wide / 2., lip, 0.05]))
        .collect();
    let bed = Hull::new(&stations, GROUND);
    let n = s.steps(30, 18, 9);
    let across = |k: usize| {
        let f = bed.frame(k as f32 / n as f32);
        let out = f.side * wide / 2.;
        [
            f.at - out + f.up * lip,
            f.at - out,
            f.at + out,
            f.at + out + f.up * lip,
        ]
    };
    for k in 0..n {
        let (a, b) = (across(k), across(k + 1));
        for i in 0..3 {
            paints.board(c, [a[i], a[i + 1], b[i + 1], b[i]]);
        }
        if k % 3 == 0 {
            let reach = b[1] - a[2];
            s.m.collide(
                (a[1] + b[2]) / 2.,
                reach.abs() * Vec3::new(1.5, 1., 1.5) + Vec3::Y * 0.1,
            );
        }
    }
    for share in [0.35, 0.62, 0.86] {
        let p = bed.frame(share).at;
        s.beam(REED, p.with_y(GROUND - 0.2), p, 0.07);
    }
}

fn slides(s: &mut Site, paints: &mut Paints) {
    // The tall brown one rolls from the highest bollard down to the sand.
    let from = |t: f32, up: f32| point(plan(41.4, 24.6).lerp(plan(44.0, 9.6), t), GROUND + up);
    let brown = [
        (0., 5.0),
        (0.16, 4.75),
        (0.34, 3.7),
        (0.5, 2.55),
        (0.62, 2.1),
        (0.78, 1.3),
        (0.9, 0.45),
        (1., 0.35),
    ];
    trough(
        s,
        paints,
        CHUTE,
        &brown.map(|(t, up)| from(t, up)),
        [1.25, 0.42],
    );
    // The black one leaves the fish's side.
    let from = |t: f32, up: f32| point(plan(46.4, 28.0).lerp(plan(51.6, 28.6), t), GROUND + up);
    let black = [(0., 1.65), (0.2, 1.5), (0.6, 0.65), (0.85, 0.3), (1., 0.28)];
    trough(
        s,
        paints,
        RUBBER,
        &black.map(|(t, up)| from(t, up)),
        [0.75, 0.3],
    );
}

/// A half-open oyster of layered boards leaning on green posts, `size` times the full 2.6 m.
fn oyster(s: &mut Site, paints: &mut Paints, at: Vec2, size: f32) {
    let way = Vec2::from_angle(0.6);
    let layers = s.steps(9, 6, 3);
    for k in 0..layers {
        let t = k as f32 / (layers - 1) as f32;
        // Each board is a wavy oval, smaller and higher than the one below.
        let grow = size * (1.3 - 0.95 * t * t);
        let outline: Vec<Vec3> = (0..14)
            .map(|i| {
                let p = radial(i, 14) * (1. + 0.08 * (chance(i, k + 50) - 0.5));
                let along = p.x * grow - 0.15 * t * size;
                let flat = at + way * along + way.perp() * p.y * grow * 0.72;
                let up = 1.15 * size + 0.55 * along + 0.42 * size * t;
                point(flat, GROUND + up)
            })
            .collect();
        paints.plate(
            SHELL[(chance(k, 60) * 2.99) as usize],
            &outline,
            0.5 * size / layers as f32,
        );
    }
    s.m.collide(
        point(at, GROUND + 1.3 * size),
        Vec3::new(1.9, 1.3, 1.8) * size,
    );
    for (along, side) in [
        (0.7, 0.4),
        (0.7, -0.4),
        (0.1, 0.45),
        (0.1, -0.45),
        (-0.8, 0.),
    ] {
        let foot = at + (way * along + way.perp() * side) * size;
        let up = (1.05 + 0.55 * along) * size;
        s.rod(REED, point(foot, 0.4), point(foot, GROUND + up), 0.08);
    }
}
