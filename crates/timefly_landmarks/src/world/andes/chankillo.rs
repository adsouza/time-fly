//! Chankillo, in the desert of Casma: a fort with three rings of wall on a hilltop, and the row of
//! thirteen towers on a ridge that marked the sun's rising and setting through the year.
use super::*;

const FORT: Plan = Plan {
    mid: Vec2::new(-21., 2.),
    yaw: 90.,
};
const STONE: Colour = [186, 164, 130];
/// Fine clay plaster, painted cream and ochre.
const CREAM: Colour = [232, 216, 180];
const OCHRE: Colour = [206, 158, 84];
const SAND: Colour = [204, 182, 144];

/// The three rings' outer faces, east and north, clockwise from the north-west.
const RINGS: [&[[f32; 2]]; 3] = [
    &[
        [-27., 148.],
        [13., 151.],
        [44., 140.],
        [79., 116.],
        [96., 85.],
        [100., -58.],
        [94., -83.],
        [76., -110.],
        [48., -135.],
        [15., -146.],
        [-17., -145.5],
        [-63., -131.],
        [-114., -98.],
        [-136., -68.],
        [-142., -47.],
        [-142., -21.],
        [-134., 8.],
        [-74., 122.],
        [-54., 137.],
    ],
    &[
        [-18., 126.],
        [5., 127.],
        [33., 123.],
        [49., 111.],
        [65., 92.],
        [75., 74.],
        [76., -58.],
        [74., -71.],
        [68., -84.],
        [52., -103.],
        [41., -109.],
        [30., -114.],
        [12., -119.],
        [-19., -118.],
        [-54., -107.],
        [-103., -70.],
        [-116., -54.],
        [-121., -32.],
        [-118., -9.],
        [-59., 101.],
        [-38., 119.],
    ],
    &[
        [-20., 90.],
        [-3., 94.],
        [16., 91.],
        [26., 85.],
        [37., 74.],
        [43., 62.],
        [45., 54.],
        [46., -54.],
        [41., -67.],
        [29., -79.],
        [11., -85.],
        [-16., -82.],
        [-50., -66.],
        [-71., -50.],
        [-77., -42.],
        [-80., -31.],
        [-77., -16.],
        [-30., 79.],
    ],
];
/// Each ring's thickness, its height, and the edges with a gate through them.
const WALLS: [(f32, f32, &[usize]); 3] = [
    (6.4, 8., &[4, 9, 12, 16, 0]),
    (5.8, 7., &[5, 12, 15, 18]),
    (2.6, 6., &[6, 16]),
];
/// The two round keeps: where each stands and its two rings' radii.
const KEEPS: [([f32; 2], [f32; 2]); 2] = [([5.5, 57.], [18., 9.]), ([-16.5, 11.5], [20., 10.])];

pub(super) fn fort(s: &mut Site) {
    let whole = s.phase == Some("whole");
    for (k, (line, (t, h, gates))) in RINGS.into_iter().zip(WALLS).enumerate() {
        let line: Vec<_> = line.iter().map(|p| FORT.at(p[0], p[1])).collect();
        let c = match (whole, k) {
            (false, _) => STONE,
            (_, 1) => OCHRE,
            _ => CREAM,
        };
        circuit(s, c, &line, [t, h], gates, whole);
    }
    for (i, ([e, n], [r, q])) in KEEPS.into_iter().enumerate() {
        let p = FORT.at(e, n);
        let c = if whole { [OCHRE, CREAM][i] } else { STONE };
        let high = if whole { [6., 7.4] } else { [3.4, 3.8] };
        s.round_wall(c, p, [r, 2.2], [0., high[0]], 0.7, 2.4);
        s.round_wall(c, p, [q, 1.6], [0., high[1]], 3.6, 2.);
        if whole && s.near() {
            // Rooms leaned against the inner wall.
            for j in 0..6 {
                let q = p + Vec2::from_angle(1.6 + 0.85 * j as f32) * (r - 4.6);
                s.block(STONE, [q.x, q.y, 3.4, 3.4], 0., 2.6 + 0.1 * j as f32);
            }
        }
    }
    let p = FORT.at(-19.8, -41.);
    s.placed(p, 26_f32.to_radians(), |s| temple(s, whole));
    if !whole {
        for (i, [e, n, l, w]) in [
            [5.5, 57., 30., 28.],
            [-16.5, 11.5, 32., 32.],
            [70., 20., 34., 150.],
            [-90., -20., 40., 90.],
        ]
        .into_iter()
        .enumerate()
        {
            let q = FORT.at(e, n);
            s.strewn(STONE, [q.x, q.y, l, w], 0., s.steps(26, 12, 4) + i, 1.3);
        }
    }
}

/// One ring of wall inside `line`, with doorways under stone lintels through some of its edges.
fn circuit(s: &mut Site, c: Colour, line: &[Vec2], [t, h]: [f32; 2], gates: &[usize], whole: bool) {
    let inner = drawn_in(line, t);
    let n = line.len();
    let (wide, tall) = (0.9, 2.7);
    for i in 0..n {
        let j = (i + 1) % n;
        let long = line[i].distance(line[j]);
        let quad = |a: f32, b: f32| {
            [
                line[i].lerp(line[j], a),
                line[i].lerp(line[j], b),
                inner[i].lerp(inner[j], b),
                inner[i].lerp(inner[j], a),
            ]
        };
        let left = if whole {
            h
        } else {
            h * (0.42 + 0.5 * spread(i * 7 + n))
        };
        let parts = if whole { 1 } else { s.steps(3, 2, 1) };
        if gates.contains(&i) {
            let half = wide / long;
            s.polygon(c, &quad(0., 0.5 - half), 0., left.max(tall + 1.));
            s.polygon(c, &quad(0.5 + half, 1.), 0., left.max(tall + 1.));
            s.polygon(TIMBER, &quad(0.5 - half, 0.5 + half), tall, tall + 0.3);
            s.polygon(
                c,
                &quad(0.5 - half, 0.5 + half),
                tall + 0.3,
                left.max(tall + 1.),
            );
            continue;
        }
        for k in 0..parts {
            let [a, b] = [k, k + 1].map(|k| k as f32 / parts as f32);
            let top = left - h * 0.24 * spread(i * 5 + k * 3) * f32::from(u8::from(!whole));
            s.polygon(c, &quad(a, b), 0., top);
        }
    }
    if whole && s.near() {
        // A low wall along the outer edge of each walk.
        let lip = drawn_in(line, 0.7);
        for i in 0..n {
            let j = (i + 1) % n;
            s.polygon(c, &[line[i], line[j], lip[j], lip[i]], h, h + 1.1);
        }
    }
}

/// The Temple of the Pillars, a court and a raised porch of square pillars.
fn temple(s: &mut Site, whole: bool) {
    let c = if whole { CREAM } else { STONE };
    s.block(c, [6., 0., 26., 36.], 0., 1.6);
    s.climb(c, Vec3::new(-10., 0., 0.), Vec3::new(-7., 1.6, 0.), 5., 0.);
    if whole {
        s.block(c, [18.2, 0., 1.6, 36.], 1.6, 5.8);
        for side in [-1., 1.] {
            s.block(c, [6., side * 17.2, 22.8, 1.6], 1.6, 5.8);
        }
    } else {
        s.rooms_left(STONE, [6., 0., 26., 36.], [2, 3], 1.2, [1.6, 1.]);
    }
    for i in 0..2 {
        for j in 0..7 {
            let (x, z) = (-4. + 6. * i as f32, 4.6 * (j as f32 - 3.));
            let h = if whole {
                3.8
            } else {
                0.5 + 1.5 * spread(i * 9 + j)
            };
            s.block(
                if whole { OCHRE } else { STONE },
                [x, z, 1.2, 1.2],
                1.6,
                1.6 + h,
            );
        }
    }
    if whole {
        s.block(TIMBER, [10.5, 0., 14., 33.], 5.4, 5.7);
        s.block(SAND, [10.3, 0., 15., 32.8], 5.7, 6.);
    }
}

/// The ridge under the towers: metres north of the row's middle, metres east, and the ground's
/// height over the plain. Its last three towers bend toward the south-west.
const RIDGE: [[f32; 3]; 5] = [
    [104., -2., 9.],
    [40., 1., 16.],
    [-24., 2., 27.],
    [-64., 0., 32.],
    [-104., -15., 43.],
];

fn ridge(n: f32) -> [f32; 2] {
    let i = RIDGE
        .partition_point(|r| r[0] > n)
        .clamp(1, RIDGE.len() - 1);
    let (a, b) = (RIDGE[i - 1], RIDGE[i]);
    let t = ((a[0] - n) / (a[0] - b[0])).clamp(0., 1.);
    [a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

/// `+x` runs north along the row, `+z` east.
pub(super) fn towers(s: &mut Site) {
    let whole = s.phase == Some("whole");
    for i in 0..13 {
        let n = 16.2 * (6. - i as f32);
        let [e, base] = ridge(n);
        // The northern towers stand tallest, so that the tops run nearly level.
        let h = 6. - 0.3 * i as f32;
        let turn = if i > 9 { -0.32 } else { 0.02 * (i % 3) as f32 };
        s.placed(Vec2::new(n, e), turn, |s| tower(s, [base, h], i, whole));
    }
}

fn tower(s: &mut Site, [base, h]: [f32; 2], i: usize, whole: bool) {
    let (l, w) = (10.8, 9.4 + 2.2 * spread(i + 3));
    let c = if whole { CREAM } else { STONE };
    let foot = (base - 5.).max(0.);
    let left = if whole {
        h
    } else {
        h * (0.72 + 0.2 * spread(i * 3))
    };
    s.taper(
        STONE,
        [0., 0., l + 0.6, w + 0.6],
        foot,
        base + 0.4,
        [l + 0.2, w + 0.2],
    );
    // Each long side is cut by a stair in a slot.
    let slot = 1.3;
    let run = 3.4;
    s.taper(
        c,
        [0., 0., l - 2. * run, w],
        base,
        base + left,
        [l - 2. * run, w - 0.7],
    );
    for end in [-1., 1.] {
        let x = end * 0.5 * (l - run);
        // The stairs are set to one side of the middle.
        let at = end * 0.12 * w;
        for side in [-1., 1.] {
            let edge = side * 0.5 * (w - 0.35);
            let near = at + side * 0.5 * slot;
            let (z, wide) = (0.5 * (edge + near), (edge - near).abs());
            s.taper(
                c,
                [x, z, run, wide],
                base,
                base + left - 0.02,
                [run - 0.4, wide - 0.1],
            );
        }
        let a = Vec3::new(end * 0.5 * l, base, at);
        s.climb(
            STONE,
            a,
            Vec3::new(end * (0.5 * l - run), base + left - 0.1, at),
            slot,
            base,
        );
    }
    if !whole && s.near() {
        for side in [-1., 1.] {
            let heap = [0., side * (0.5 * w + 1.), 8., 2.6];
            s.strewn(STONE, heap, base - 0.6, s.steps(9, 4, 1), 0.9);
        }
    }
}
