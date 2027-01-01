//! Hollókő: two streets of white houses with wooden porches that meet at a tiny church with a tower of
//! wood. The houses stand where the map has them. `+x` is east.
use super::*;

const PORCH: Colour = [128, 92, 62];
const CLAY: Colour = [176, 98, 72];
const STREET: Colour = [158, 150, 138];

/// Middle, length, width and the way each long house lies.
const HOUSES: [[f32; 5]; 25] = [
    [26.8, -34.6, 17.8, 6.1, -66.],
    [39., -20.3, 9.6, 6.6, -60.],
    [15.6, -13.7, 9., 6.4, -66.],
    [30.2, -2.7, 19., 5.8, -66.],
    [40.8, 13.6, 17.6, 7., -61.],
    [33.7, 40.8, 16.3, 7.2, -62.],
    [21.7, 37.1, 19.6, 7., -61.],
    [-5.5, 34.4, 13.5, 6.8, -59.],
    [11.3, 30.6, 19.3, 7., -62.],
    [2.1, 21., 12.7, 6.8, -61.],
    [-10.5, 17.7, 14.1, 7., -64.],
    [-49.8, -4.6, 17.3, 7., 20.],
    [-20.6, 12.4, 14.9, 7.4, -61.],
    [-22.8, -10.8, 10.8, 5.7, -65.],
    [-8.7, -15.8, 10.4, 6.4, 51.],
    [-40.3, -19., 15.9, 6.9, -65.],
    [-55.4, -25.1, 13.4, 6.7, -78.],
    [-29.9, -31.9, 13., 7., -64.],
    [9.2, -35., 15.3, 5.9, -72.],
    [-5.6, -45.4, 15., 5.8, -75.],
    [-20.9, -51.2, 14., 7., -74.],
    [9.2, -58.9, 13.4, 6.7, -78.],
    [-15.9, -71.6, 8.9, 6.5, -73.],
    [46., 44., 8.3, 7.5, -69.],
    [58.5, 28.9, 12.7, 7.3, -63.],
];

pub(super) fn village(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    s.block(GRASS, [2., -8., 134., 142.], 0., 0.62);
    // The upper street and the lower one fork round the church.
    for line in [
        [
            (64., 12.),
            (22., 18.),
            (6., 9.),
            (-14., 0.),
            (-34., -8.),
            (-62., -14.),
        ],
        [
            (6., 9.),
            (8., -8.),
            (4., -26.),
            (1., -44.),
            (0., -60.),
            (-2., -76.),
        ],
    ] {
        for w in line.windows(2) {
            s.strip(
                STREET,
                [Vec2::from(w[0]), Vec2::from(w[1])],
                [0., LOW + 0.03],
                5.,
            );
        }
        for p in line {
            s.post(STREET, Vec2::from(p), &[(2.5, 0.), (2.5, LOW + 0.03)], 10);
        }
    }
    // Shingles burned too well: after the fire of 1909 the roofs were tiles.
    let roof = if phase == "now" { CLAY } else { SHINGLES };
    for (i, &[x, z, l, w, turn]) in HOUSES.iter().enumerate() {
        s.placed(Vec2::new(x, z), turn.to_radians(), |s| {
            house(s, roof, [l, w], i)
        });
    }
    if phase != "first" {
        s.placed(Vec2::ZERO, 26_f32.to_radians(), church);
    } else {
        // A wooden bell post stood where the church is now.
        for x in [-1., 1.] {
            s.beam(
                PORCH,
                Vec3::new(x, 0., 0.),
                Vec3::new(0.3 * x, 6., 0.),
                0.16,
            );
        }
        s.steep(SHINGLES, Vec2::ZERO, [1.3, 6., 8.2], 4);
    }
    for (i, p) in [
        (-30., 26.),
        (52., -8.),
        (-34., -46.),
        (24., -52.),
        (-2., 50.),
        (-58., 14.),
    ]
    .iter()
    .enumerate()
    {
        tree(s, Vec2::from(*p), 7. + (i % 3) as f32, i);
    }
}

/// A Palóc house: a cellar of stone, white walls, and a porch of carved posts along one side and an end.
fn house(s: &mut Site, roof: Colour, [l, w]: [f32; 2], i: usize) {
    let deep = 1.3;
    let foot = 1.5;
    s.with_finish(Finish::Stone, |s| {
        s.block([150, 142, 128], [0., 0., l, w], 0., foot);
    });
    let [rl, rw] = [l - deep, w - deep];
    let [rx, rz] = [-0.5 * deep, -0.5 * deep];
    s.block(LIME, [rx, rz, rl, rw], foot, 4.1);
    let y = foot + 0.02;
    if s.near() {
        let front = Vec3::new(0.5 * l - deep + 0.04, y + 0.7, rz);
        for u in [-0.24, 0.24] {
            s.square_pane(PANE, front + Vec3::Z * u * rw, Vec2::X, [0.8, 1.1]);
        }
        let z = 0.5 * w - deep + 0.04;
        for u in bays(rl - 1., 5) {
            let at = Vec3::new(rx + u, y, z);
            if (u * 10.) as i32 % 3 == 0 {
                s.square_pane(OAK, at, Vec2::Y, [0.9, 1.9]);
            } else {
                s.square_pane(PANE, at + Vec3::Y * 0.7, Vec2::Y, [0.7, 1.]);
            }
        }
    }
    let side = [
        [
            Vec2::new(-0.5 * l + 0.2, 0.5 * w - 0.15),
            Vec2::new(0.5 * l - 0.15, 0.5 * w - 0.15),
        ],
        [
            Vec2::new(0.5 * l - 0.15, 0.5 * w - 0.15),
            Vec2::new(0.5 * l - 0.15, -0.5 * w + 0.15),
        ],
    ];
    s.with_finish(Finish::Timber, |s| {
        for [a, b] in side {
            // Boards with holes cut in them, between the posts.
            s.strip(PORCH, [a, b], [foot, foot + 0.8], 0.08);
            s.strip(PORCH, [a, b], [3.9, 4.1], 0.18);
            let n = ((a.distance(b) / 1.9) as usize).max(2);
            for k in 0..=n {
                let p = a.lerp(b, k as f32 / n as f32);
                s.block(PORCH, [p.x, p.y, 0.17, 0.17], foot, 4.);
            }
        }
        // The gable over the street is boarded, with two holes for the smoke.
        for end in [-1., 1.] {
            let v = Vec2::new(end, 0.);
            let x = end * (0.5 * l - 0.12);
            let line = [
                Vec2::new(-0.36 * w, 0.),
                Vec2::new(0.36 * w, 0.),
                Vec2::new(0., 0.36 * w * 1.12),
            ];
            s.relief(PORCH, Vec3::new(x, 4.9, 0.), v, &line, 0.3);
        }
    });
    let rise = 0.62 * w;
    s.ridged(roof, [0., 0., l + 0.3, w + 0.9], 4., rise);
    // A little hipped apron under each gable.
    for end in [-1., 1.] {
        let x = end * (0.5 * l + 0.1);
        s.taper(roof, [x, 0., 0.9, w + 0.7], 4., 4.8, [0.1, w - 0.8]);
    }
    let q = Vec2::new(-0.15 * l, 0.);
    if i % 5 != 4 {
        s.block(LIME, [q.x, q.y, 0.7, 0.7], 4. + 0.5 * rise, 4. + rise + 1.);
    }
}

fn church(s: &mut Site) {
    s.block(LIME, [0., 0., 11.6, 6.], 0., 4.6);
    s.post(LIME, Vec2::new(5.8, 0.), &[(2.6, 0.), (2.6, 4.6)], 8);
    s.with_finish(Finish::Timber, |s| {
        s.taper(SHINGLES, [0.6, 0., 13., 7.4], 4.5, 8.4, [8.6, 0.2]);
        s.steep(SHINGLES, Vec2::new(5.8, 0.), [3.4, 4.5, 7.4], 8);
        // The tower stands on the roof's west end: boards, an open floor for the bell, a pointed hat.
        let x = -4.2;
        s.block(PORCH, [x, 0., 2.6, 2.6], 5.4, 9.6);
        for (a, b) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
            s.block(PORCH, [x + 1.15 * a, 1.15 * b, 0.25, 0.25], 9.6, 11.2);
        }
        s.taper(SHINGLES, [x, 0., 3.5, 3.5], 11.1, 12.2, [2.2, 2.2]);
        s.taper(SHINGLES, [x, 0., 2.2, 2.2], 12.2, 16.4, [0.1, 0.1]);
    });
    s.post(
        GOLD,
        Vec2::new(-4.2, 0.),
        &[(0.45, 9.9), (0.3, 10.7), (0.05, 11.1)],
        8,
    );
    cross(s, Vec2::new(-4.2, 0.), 16.2, 1.1);
    for side in [-1., 1.] {
        for u in [-1.6, 1.4, 4.] {
            s.light(
                PANE,
                Vec3::new(u, 2., side * 3.04),
                Vec2::new(0., side),
                [0.8, 1.6],
                false,
            );
        }
    }
    s.light(
        OAK,
        Vec3::new(-5.84, LOW, 0.),
        Vec2::NEG_X,
        [1.4, 2.4],
        false,
    );
}
