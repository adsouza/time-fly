//! The Pier 26 Science Playground in Tribeca (OLIN and Monstrum, 2024): the two sturgeons of the
//! Hudson, thirty times life size. The Atlantic sturgeon lies on the ground, open inside from its
//! snout to the slide in its tail; the shortnose sturgeon stands beside it on slanting posts.
//!
//! The game's pier deck lies 2.25 m over the river; the landmark's entry seats this a little over it.
//!
//! Local `+x` points along the pier to the shore, from the fishes' heads to their tails, and `+z`
//! to its south side.
use super::hull::down_the_side;
use super::*;

const NAVY: Colour = [32, 44, 84];
const BLUE: Colour = [92, 146, 190];
const PALE_BLUE: Colour = [150, 190, 214];
const DEEP_BLUE: Colour = [52, 84, 134];
const CREAM: Colour = [224, 218, 200];
const FIN: Colour = [120, 116, 114];
const FIN_SHADE: Colour = [98, 95, 95];
const RIB: Colour = [190, 70, 42];
const DECK: Colour = [168, 132, 90];
const ORANGE: Colour = [204, 100, 38];
const RUST: Colour = [158, 72, 36];
const BROWN: Colour = [112, 66, 46];
const TAN: Colour = [180, 150, 122];
const SHRIMP: Colour = [196, 38, 30];
const BENCH: Colour = [222, 220, 214];
const CONCRETE: Colour = [150, 148, 142];
const SAND: Colour = [194, 170, 112];
const GOLD: Colour = [220, 160, 44];
const EARTH: Colour = [148, 112, 70];

/// How far down the slab goes where the shore lies lower than the pier (m).
const FOOTING: f32 = -2.8;

/// Bearing of `+x` (degrees), as in the landmark's own entry.
const BEARING: f32 = 98.;

/// The play surface's outline on the map: metres east and north of the landmark's anchor.
#[rustfmt::skip]
const OUTLINE: [[f32; 2]; 48] = [
    [-5.2, 8.7], [-7.4, 10.2], [-8.6, 11.0], [-10.2, 11.0], [-11.7, 10.3], [-13.1, 9.1],
    [-13.6, 7.9], [-13.4, 6.4], [-13.6, 5.2], [-14.5, 4.6], [-15.5, 3.7], [-15.5, 2.1],
    [-15.0, 0.6], [-14.5, -0.3], [-14.4, -2.6], [-13.2, -4.0], [-11.4, -5.7], [-9.8, -6.9],
    [-8.0, -7.1], [-6.2, -6.8], [-5.2, -7.9], [4.4, -8.3], [5.8, -8.8], [6.5, -9.8],
    [7.0, -10.7], [8.3, -11.4], [10.6, -11.6], [12.7, -11.3], [14.0, -10.5], [15.0, -8.6],
    [15.6, -6.7], [15.3, -5.5], [14.3, -4.1], [13.8, -3.0], [13.9, -2.1], [15.6, 3.0],
    [15.5, 4.4], [14.8, 5.8], [9.5, 9.8], [8.3, 10.2], [6.7, 9.6], [5.1, 8.6],
    [3.6, 8.1], [2.3, 8.6], [1.0, 8.9], [-0.4, 8.7], [-1.5, 8.1], [-2.5, 8.4],
];

/// A place read off Monstrum's plan of the playground, in tens of the drawing's pixels, 2.6 of
/// them to the metre.
fn plan(x: f32, y: f32) -> Vec2 {
    Vec2::new((x - 52.1) / 2.6 + 0.7, (y - 62.2) / 2.6 + 8.1)
}

fn outline() -> Vec<Vec2> {
    let (sin, cos) = BEARING.to_radians().sin_cos();
    let turned = |[e, n]: [f32; 2]| Vec2::new(e * sin + n * cos, e * cos - n * sin);
    OUTLINE.map(turned).to_vec()
}

pub fn atlantic() -> Hull {
    Hull::new(
        &[
            station([-13.0, 3.1, -2.4], [0.12, 0.10, 0.10]),
            station([-11.7, 2.7, -2.35], [0.62, 0.36, 0.34]),
            station([-9.8, 2.35, -2.2], [1.25, 0.90, 0.85]),
            station([-7.8, 2.2, -2.0], [1.65, 1.30, 1.40]),
            station([-5.0, 2.1, -1.7], [1.80, 1.50, 1.60]),
            station([-1.0, 2.1, -1.5], [1.80, 1.50, 1.60]),
            station([2.5, 2.1, -1.55], [1.65, 1.40, 1.55]),
            station([5.0, 2.4, -2.0], [1.35, 1.20, 1.30]),
            station([7.0, 3.2, -2.8], [1.00, 0.95, 0.95]),
            station([8.7, 4.6, -3.8], [0.66, 0.70, 0.66]),
            station([9.8, 6.1, -4.7], [0.36, 0.44, 0.40]),
            station([10.3, 7.1, -5.2], [0.14, 0.24, 0.22]),
        ],
        GROUND,
    )
}

pub fn shortnose() -> Hull {
    Hull::new(
        &[
            station([-10.0, 5.0, 6.1], [0.16, 0.14, 0.14]),
            station([-9.2, 4.6, 5.55], [0.55, 0.42, 0.42]),
            station([-7.8, 3.9, 4.8], [0.85, 0.74, 0.72]),
            station([-5.6, 3.3, 3.8], [1.05, 0.95, 0.90]),
            station([-3.1, 3.1, 3.4], [1.05, 0.95, 0.90]),
            station([-0.4, 3.1, 3.4], [0.90, 0.82, 0.76]),
            station([2.2, 3.2, 3.9], [0.60, 0.56, 0.50]),
            station([4.2, 3.35, 4.6], [0.28, 0.32, 0.28]),
            station([5.2, 3.5, 5.0], [0.10, 0.20, 0.18]),
        ],
        GROUND,
    )
}

/// The arched door in the Atlantic sturgeon's south side, by its share of the way along and round.
fn door(share: f32, turn: f32) -> bool {
    (0.31..0.38).contains(&share) && (0.24..0.5).contains(&turn)
}
/// The way out of its tail, where the slide begins.
fn tail_door(share: f32, turn: f32) -> bool {
    (0.80..0.85).contains(&share) && (0.12..0.42).contains(&turn)
}
/// The hatch in the shortnose sturgeon's north side, over the steps.
fn hatch(share: f32, turn: f32) -> bool {
    (0.60..0.68).contains(&share) && (0.62..0.86).contains(&turn)
}
/// The way out under its chin.
fn chin(share: f32, turn: f32) -> bool {
    (0.17..0.24).contains(&share) && (0.36..0.64).contains(&turn)
}

fn blue_plank(turn: f32, tone: f32) -> Colour {
    match down_the_side(turn) {
        f if f < 0.22 => [NAVY, DEEP_BLUE][usize::from(tone > 0.86)],
        f if f < 0.36 => [NAVY, BLUE, DEEP_BLUE][(tone * 2.99) as usize],
        f if f < 0.60 => [BLUE, PALE_BLUE, BLUE, DEEP_BLUE][(tone * 3.99) as usize],
        f if f < 0.72 => [CREAM, PALE_BLUE, BLUE][(tone * 2.99) as usize],
        _ => CREAM,
    }
}

fn rust_plank(turn: f32, tone: f32) -> Colour {
    match down_the_side(turn) {
        f if f < 0.30 => [BROWN, RUST, BROWN, TAN][(tone * 3.99) as usize],
        f if f < 0.62 => [ORANGE, RUST, ORANGE][(tone * 2.99) as usize],
        f if f < 0.74 => [CREAM, ORANGE, RUST][(tone * 2.99) as usize],
        _ => CREAM,
    }
}

pub fn sturgeons(s: &mut Site) {
    ground(s);
    let mut paints = Paints::default();
    draw_atlantic(s, &mut paints);
    draw_shortnose(s, &mut paints);
    nets(&mut paints);
    slides(s, &mut paints);
    shrimps(s);
    paints.lay(s);
    reeds(s);
}

fn ground(s: &mut Site) {
    let edge = outline();
    // It stands on the pier's deck, and past the deck's end on footings down to the shore.
    s.polygon(CONCRETE, &edge, FOOTING, GROUND - 0.1);
    prism(s.m.part(SAND), &edge, GROUND - 0.1, GROUND, false);
    if s.near() {
        let around = |points: &[[f32; 2]]| {
            let through: Vec<Vec2> = points.iter().map(|[x, y]| plan(*x, *y)).collect();
            let mut line = curved(&through, 4);
            for p in &mut line {
                *p = kept_in(*p, &edge);
            }
            line
        };
        s.rubber(
            EARTH,
            &around(&[
                [13., 30.],
                [27., 31.],
                [42., 40.],
                [44., 47.],
                [31., 47.],
                [29., 60.],
                [22., 62.],
                [12., 54.],
                [9., 44.],
                [10., 35.],
            ]),
            1,
        );
        s.rubber(
            GOLD,
            &around(&[
                [34., 44.],
                [52., 43.],
                [66., 42.],
                [86., 37.],
                [87., 47.],
                [78., 50.],
                [68., 47.],
                [60., 55.],
                [50., 50.],
                [38., 49.],
            ]),
            2,
        );
        s.rubber(
            GOLD,
            &around(&[
                [17., 24.],
                [34., 29.],
                [52., 30.],
                [62., 32.],
                [50., 34.],
                [30., 34.],
                [20., 28.],
            ]),
            2,
        );
        s.rubber(
            EARTH,
            &around(&[
                [60., 19.],
                [68., 13.],
                [77., 16.],
                [85., 21.],
                [76., 22.],
                [66., 20.],
            ]),
            1,
        );
        s.rubber(
            GOLD,
            &around(&[
                [73., 56.],
                [79., 57.],
                [88., 56.],
                [87., 62.],
                [79., 63.],
                [75., 60.],
            ]),
            1,
        );
        s.rubber(
            GOLD,
            &around(&[
                [49., 54.],
                [58., 58.],
                [68., 58.],
                [70., 60.],
                [60., 60.],
                [52., 60.],
            ]),
            1,
        );
    }
    // The wavy white seats round the edge, a step in from it, open to the paths at the west end.
    let seat = |s: &mut Site, from: usize, to: usize| {
        for i in from..to {
            let way = |a: usize, b: usize| (edge[b] - edge[a]).normalize().perp() * 0.7;
            // The outline runs with the playground on its right hand.
            let inner = |i: usize| edge[i] - way(i - 1, i + 1);
            s.bench(BENCH, [inner(i), inner(i + 1)]);
        }
    };
    seat(s, 9, 14);
    seat(s, 20, 32);
    seat(s, 35, 46);
    // Half-sunk rubber balls to hop between, past the shortnose's tail.
    #[rustfmt::skip]
    let balls = [
        [68.6, 53.5], [70.2, 54.7], [72.1, 53.2], [72.0, 55.2], [74.1, 53.8], [74.1, 55.2],
        [74.4, 57.4], [76.4, 56.8], [75.8, 58.7], [77.9, 58.3], [76.4, 59.4], [78.0, 60.4],
    ];
    for (i, [x, y]) in balls.into_iter().enumerate() {
        let r = 0.26 + 0.16 * chance(i, 9);
        s.half_ball(RUBBER, point(plan(x, y), GROUND), r);
    }
}

fn draw_atlantic(s: &mut Site, paints: &mut Paints) {
    let fish = atlantic();
    let laid = Planking {
        round: s.steps(28, 20, 12),
        along: s.steps(60, 36, 18),
        fill: 1.,
    };
    let open = |share, turn| door(share, turn) || tail_door(share, turn);
    let run = s.steps(4, 3, 1);
    fish.plank(paints, &laid, |row, col| {
        let turn = (row as f32 + 0.5) / laid.round as f32;
        let share = (col as f32 + 0.5) / laid.along as f32;
        (!open(share, turn)).then(|| blue_plank(turn, dash(row, col, run)))
    });
    fish.wall(&mut s.m, [18, 8], |share, turn| !open(share, turn));

    // A deck to walk on, and the red hoops that hold the planks.
    for k in 0..14 {
        let at = |k: usize| fish.frame(0.2 + 0.62 * k as f32 / 14.);
        let across = |f: hull::Frame| {
            let low = f.at.y - 0.62 * (f.at.y - fish.skin(0.5, 0.5, 0.).y).min(1.6);
            [-0.8, 0.8].map(|w| (f.at + f.side * w).with_y(low.max(GROUND + 0.12)))
        };
        let ([a, b], [d, e]) = (across(at(k)), across(at(k + 1)));
        paints.board(DECK, [a, b, e, d]);
    }
    if s.near() {
        for k in 0..10 {
            fish.hoop(paints, RIB, 0.18 + 0.065 * k as f32, 0.16, -0.1);
        }
        for turn in [0.21, 0.79] {
            fish.badge(paints, FIN, [0.135, turn], [0.62, 0.46, 0.06, 0.04], 10);
            fish.badge(paints, RUBBER, [0.135, turn], [0.36, 0.26, 0.06, 0.08], 10);
            for k in 0..15 {
                let at = [0.22 + 0.04 * k as f32, turn];
                fish.badge(paints, FIN, at, [0.62, 0.62, 0.06, 0.03], 4);
                fish.badge(paints, BLUE, at, [0.36, 0.36, 0.06, 0.05], 4);
            }
        }
    }
    // Keeled plates along the back.
    for k in 0..13 {
        let share = 0.25 + 0.04 * k as f32;
        let foot = |d: f32| fish.skin(share + d, 0., -0.05);
        let peak = fish.skin(share + 0.012, 0., 0.32);
        paints.plate(FIN, &[foot(-0.012), foot(0.016), peak], 0.12);
    }
    // The dorsal and anal fins stand on the rising tail, which ends in a tall lobe and a short.
    let along_back = |share: f32, turn: f32, out: f32| fish.skin(share, turn, out);
    paints.plate(
        FIN,
        &[
            along_back(0.70, 0., -0.1),
            along_back(0.80, 0., -0.1),
            along_back(0.815, 0., 0.9),
            along_back(0.80, 0., 1.7),
            along_back(0.76, 0., 1.6),
        ],
        0.16,
    );
    paints.plate(
        FIN_SHADE,
        &[
            along_back(0.72, 0.5, -0.1),
            along_back(0.80, 0.5, -0.1),
            along_back(0.84, 0.5, 0.7),
            along_back(0.82, 0.5, 0.9),
        ],
        0.14,
    );
    let tail = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    paints.plate(
        FIN,
        &[
            tail(9.9, 5.9, -4.8),
            tail(10.6, 6.7, -5.4),
            tail(9.9, 8.1, -5.4),
            tail(8.2, 9.2, -5.1),
            tail(8.6, 7.6, -4.9),
        ],
        0.16,
    );
    paints.plate(
        FIN,
        &[
            tail(9.9, 5.9, -4.8),
            tail(11.1, 6.6, -5.6),
            tail(12.0, 7.5, -6.3),
            tail(11.3, 7.6, -5.9),
            tail(10.4, 7.2, -5.4),
        ],
        0.16,
    );
    // The breast fins sweep down and back to the ground, the belly fins lie behind them.
    for (turn, way) in [(0.30, 1.), (0.70, -1.)] {
        for (root, long, wide) in [(0.225, 3.4, 1.5), (0.60, 1.9, 0.9)] {
            let a = fish.skin(root, turn, -0.1);
            let b = fish.skin(root + 0.055 * long / 3.4, turn, -0.1);
            let tip = Vec3::new(a.x + long, GROUND + 0.25, a.z + way * wide);
            let heel = Vec3::new(a.x + long * 0.6, GROUND + 0.7, a.z + way * wide * 1.15);
            paints.plate(FIN_SHADE, &[a, b, tip], 0.12);
            paints.plate(FIN, &[a, tip, heel], 0.12);
        }
    }
}

fn draw_shortnose(s: &mut Site, paints: &mut Paints) {
    let fish = shortnose();
    let laid = Planking {
        round: s.steps(24, 16, 10),
        along: s.steps(44, 28, 14),
        fill: 1.,
    };
    let open = |share, turn| hatch(share, turn) || chin(share, turn);
    let run = s.steps(4, 3, 1);
    fish.plank(paints, &laid, |row, col| {
        let turn = (row as f32 + 0.5) / laid.round as f32;
        let share = (col as f32 + 0.5) / laid.along as f32;
        // The nose is one solid orange cap.
        let nose = share < 0.07;
        (!open(share, turn)).then(|| {
            if nose {
                ORANGE
            } else {
                rust_plank(turn, dash(row + 40, col, run))
            }
        })
    });
    fish.wall(&mut s.m, [12, 6], |share, turn| !open(share, turn));
    if s.near() {
        for k in 0..7 {
            fish.hoop(paints, RIB, 0.2 + 0.085 * k as f32, 0.14, -0.08);
        }
        for turn in [0.17, 0.83] {
            fish.badge(paints, CREAM, [0.15, turn], [0.36, 0.26, 0.05, 0.03], 10);
            fish.badge(paints, RUBBER, [0.15, turn], [0.22, 0.17, 0.05, 0.06], 10);
            for k in 0..17 {
                let at = [0.25 + 0.038 * k as f32, turn];
                fish.badge(paints, TAN, at, [0.2, 0.34, 0.05, 0.03], 4);
            }
        }
    }
    for k in 0..8 {
        let share = 0.3 + 0.065 * k as f32;
        let edge = |d: f32, out: f32| fish.skin(share + d, 0., out);
        let fin = [
            edge(-0.014, -0.05),
            edge(0.016, -0.05),
            edge(0.02, 0.24),
            edge(0.004, 0.3),
        ];
        paints.plate(TAN, &fin, 0.08);
    }
    // The dorsal fin, and the tail: a long lobe up, a broad one down almost to the ground.
    let back = |share: f32, turn: f32, out: f32| fish.skin(share, turn, out);
    let dorsal = [
        back(0.74, 0., -0.1),
        back(0.82, 0., -0.1),
        back(0.87, 0., 0.75),
        back(0.83, 0., 1.),
    ];
    paints.plate(TAN, &dorsal, 0.1);
    let anal = [
        back(0.78, 0.5, -0.1),
        back(0.84, 0.5, -0.1),
        back(0.88, 0.5, 0.6),
        back(0.86, 0.5, 0.75),
    ];
    paints.plate(TAN, &anal, 0.1);
    let tail = |x: f32, y: f32| Vec3::new(x, y, 5.0 + 0.4 * (x - 5.2));
    paints.plate(
        TAN,
        &[
            tail(4.6, 3.3),
            tail(5.3, 3.3),
            tail(7.4, 5.2),
            tail(7.0, 5.3),
            tail(5.6, 4.4),
        ],
        0.1,
    );
    paints.plate(
        TAN,
        &[
            tail(4.6, 3.6),
            tail(5.4, 3.9),
            tail(6.2, 2.7),
            tail(6.7, 1.5),
            tail(5.9, 1.7),
        ],
        0.1,
    );
    for (turn, way) in [(0.30, 1.), (0.70, -1.)] {
        for (root, long) in [(0.25, 2.2), (0.63, 1.1)] {
            let a = back(root, turn, -0.1);
            let b = back(root + 0.03 * long, turn, -0.1);
            let out = Vec3::new(0.75, -0.3, way * 0.55).normalize() * long;
            paints.plate(TAN, &[a, b, b + out * 0.8, a + out], 0.1);
        }
    }
    // The steps up to its hatch, between tall posts.
    let door = fish.frame(0.64).at;
    for k in 0..6 {
        let up = GROUND + 0.35 + 0.33 * k as f32;
        let z = door.z - 3.1 + 0.4 * k as f32;
        s.block(BROWN, [door.x, z, 1.0, 0.36], up - 0.08, up);
        for x in [-0.4, 0.4] {
            s.rod(
                REED,
                Vec3::new(door.x + x, GROUND, z),
                Vec3::new(door.x + x, up - 0.08, z),
                0.07,
            );
        }
    }
    for x in [-0.62, 0.62] {
        for (z, high) in [(-2.9, 2.0), (-1.9, 3.2), (-1.0, 4.2)] {
            let foot = Vec3::new(door.x + x, GROUND - 0.1, door.z + z);
            s.beam(DARK_REED, foot, foot.with_y(high + GROUND), 0.09);
        }
    }
}

fn nets(paints: &mut Paints) {
    let fish = atlantic();
    let low = |x: f32, y: f32, high: f32| point(plan(x, y), GROUND + high);
    // Under the head on both sides, then up to the tail from the north and the south.
    let head = |share: f32, turn: f32| fish.skin(share, turn, 0.02);
    paints.net(
        [
            low(15., 27., 1.2),
            low(31., 27.5, 0.9),
            head(0.24, 0.75),
            head(0.04, 0.75),
        ],
        [14, 7],
    );
    paints.net(
        [
            low(15., 42.8, 1.2),
            low(30., 42., 0.9),
            head(0.24, 0.25),
            head(0.04, 0.25),
        ],
        [14, 7],
    );
    paints.net(
        [
            low(64., 30., 0.1),
            low(67.5, 21., 1.2),
            low(74.5, 24., 2.),
            head(0.80, 0.78),
        ],
        [9, 9],
    );
    paints.net(
        [
            low(66., 42., 0.1),
            low(74., 42., 0.1),
            head(0.79, 0.3),
            head(0.71, 0.3),
        ],
        [8, 9],
    );
}

/// A steel slide along `stations`: a tube for the first `closed` of its length, then a trough.
fn slide(s: &mut Site, paints: &mut Paints, stations: &[hull::Station], closed: f32) {
    let run = Hull::new(stations, GROUND + 0.1);
    let laid = Planking {
        round: s.steps(12, 8, 6),
        along: s.steps(28, 16, 8),
        fill: 1.,
    };
    let steel = |share: f32, turn: f32| share < closed || down_the_side(turn) > 0.5;
    run.plank(paints, &laid, |row, col| {
        let share = (col as f32 + 0.5) / laid.along as f32;
        steel(share, (row as f32 + 0.5) / laid.round as f32).then_some(STEEL)
    });
    run.wall(&mut s.m, [8, 4], steel);
    for share in [0.72, 0.94] {
        let p = run.skin(share, 0.5, 0.);
        s.rod(STEEL, p.with_y(GROUND), p, 0.05);
    }
}

fn slides(s: &mut Site, paints: &mut Paints) {
    let round = [0.42; 3];
    let tail = [
        station([8.3, 4.1, -3.4], round),
        station([9.0, 3.8, -2.4], round),
        station([10.2, 3.1, -1.0], round),
        station([10.0, 2.2, 0.9], round),
        station([10.4, 1.5, 2.8], round),
        station([11.7, 1.25, 4.5], round),
    ];
    slide(s, paints, &tail, 0.45);
    let chin = [
        station([-7.6, 3.6, 4.7], round),
        station([-8.3, 2.7, 5.4], round),
        station([-9.0, 1.6, 6.3], round),
        station([-9.7, 1.25, 7.2], round),
    ];
    slide(s, paints, &chin, 0.55);
}

/// Red river shrimps, one to each post, by the heads.
fn shrimps(s: &mut Site) {
    for (i, (at, high)) in [
        (plan(13.7, 36.), 1.9),
        (plan(17.5, 46.5), 2.3),
        (plan(16.5, 49.2), 1.3),
    ]
    .into_iter()
    .enumerate()
    {
        let way = Vec2::from_angle(0.5 + 1.4 * i as f32);
        let spine = |t: f32| {
            let bend = (t - 0.35).max(0.);
            point(
                at + way * (1.5 * t - 0.75),
                GROUND + high + 0.18 * t - 1.5 * bend * bend,
            )
        };
        s.beam(REED, point(at, GROUND - 0.1), spine(0.5), 0.08);
        let n = s.steps(7, 5, 3);
        for k in 0..n {
            let t = |k: usize| k as f32 / n as f32;
            let r = 0.2 - 0.12 * t(k);
            s.m.part(SHRIMP).prism(spine(t(k)), spine(t(k + 1)), r);
        }
        if s.near() {
            for side in [-1., 1.] {
                let out = way.perp() * side;
                let feeler = spine(0.) - point(way * 0.9 - out * 0.35, -0.35);
                s.rod(SHRIMP, spine(0.), feeler, 0.025);
                for k in 0..4 {
                    let hip = spine(0.12 + 0.12 * k as f32);
                    s.rod(SHRIMP, hip, hip + point(out * 0.3, -0.34), 0.03);
                }
            }
        }
    }
}

fn reeds(s: &mut Site) {
    // Round the Atlantic sturgeon, in the thicket between the two, and beside the paths.
    #[rustfmt::skip]
    let grove = [
        [14.8, 26.7, 3.2], [20.3, 26.3, 3.8], [30.4, 26.5, 3.4], [38., 29., 4.6], [44., 30., 3.0],
        [51., 29.5, 4.2], [67.4, 20.3, 4.0], [74.8, 22.8, 5.2], [80.6, 26.6, 6.5], [81.4, 29.8, 5.4],
        [78.4, 31.6, 4.2], [78.6, 38., 6.8], [79.4, 34.5, 3.6], [13.2, 34., 2.8], [14.2, 40.4, 3.4],
        [15., 44.2, 4.6], [20.6, 44.4, 5.4], [27., 45., 3.6], [31.5, 44., 6.2], [44.5, 43.4, 3.2],
        [60.4, 44.6, 3.4], [62.4, 43., 4.6], [63., 46.4, 2.8], [65.2, 44.4, 5.6], [65.6, 48., 3.8],
        [68., 46., 4.4], [70., 44., 3.0], [70.4, 47.6, 5.0], [72.4, 45.2, 3.6], [58., 46.6, 4.8],
        [56.4, 44.6, 3.0], [27.4, 48.6, 3.6], [34., 47.6, 5.2], [44., 57.4, 4.2], [53.6, 55.2, 3.4],
        [60.4, 56.6, 4.4], [64.4, 52., 2.6],
    ];
    s.reeds(grove.map(|[x, y, high]| {
        let at = plan(x, y);
        [at.x, at.y, high]
    }));
    // The shortnose's own legs, in pairs that lean apart.
    let fish = shortnose();
    for k in 0..6 {
        let share = 0.2 + 0.12 * k as f32;
        for (turn, way) in [(0.40, 1.), (0.60, -1.)] {
            if chin(share, turn) {
                continue;
            }
            let head = fish.skin(share, turn, -0.05);
            let foot = Vec3::new(
                head.x + 0.5 - chance(k, 5),
                GROUND - 0.1,
                head.z + way * 0.45,
            );
            s.beam(if k % 3 == 1 { DARK_REED } else { REED }, foot, head, 0.11);
        }
    }
}
