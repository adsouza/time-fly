//! Qaryat al-Faw, the capital of the kingdom of Kinda where the roads of the incense met the empty
//! desert: a strong market of three floors with towers at its corners and sides, a well in its
//! court, and round it a town of plastered houses.
//!
//! `+x` is north, `+z` east.
use super::*;

const PALE: Colour = [208, 184, 146];
const EARTH: Colour = [196, 166, 124];
const SAND: Colour = [206, 178, 134];
/// The market's length (east to west) and width.
const HALF: Vec2 = Vec2::new(12.6, 15.4);
const COURT: [f32; 4] = [0., 0., 13., 17.];

pub(super) fn market(s: &mut Site) {
    let whole = s.phase == Some("market");
    s.block(SAND, [0., 0., 128., 128.], 0., LOW);
    if s.phase == Some("sand") {
        mounds(s);
        return;
    }
    if whole {
        hall(s);
    } else {
        dug(s);
    }
    houses(s, whole);
    s.room(PALE, [3., 2., 3., 3.], 0.5, [0., 1.6], [[0., 0.]; 4]);
    s.block([44, 52, 50], [3., 2., 2.2, 2.2], 0., LOW + 0.2);
}

fn towers() -> [Vec2; 7] {
    let (x, z) = (HALF.x, HALF.y);
    [
        Vec2::new(-x, -z),
        Vec2::new(x, -z),
        Vec2::new(-x, z),
        Vec2::new(x, z),
        Vec2::new(-x, 0.),
        Vec2::new(x, 0.),
        Vec2::new(0., z),
    ]
}

/// The market while the caravans came: one narrow door, in the west wall.
fn hall(s: &mut Site) {
    ring(
        s,
        PALE,
        [0., 0., 2. * HALF.x, 2. * HALF.y],
        COURT,
        [0., 9.6],
    );
    let whole = [0., 0., 2. * HALF.x + 0.2, 2. * HALF.y + 0.2];
    s.room(EARTH, whole, 0.6, [9.6, 10.8], [[0., 0.]; 4]);
    for p in towers() {
        s.block(PALE, [p.x, p.y, 4.6, 4.6], 0., 12.4);
        s.teeth(EARTH, [p.x, p.y, 4.6, 4.6], 12.4, 1.1);
    }
    s.panel(TIMBER, Vec2::new(0., -HALF.y), Vec2::NEG_Y, [1.8, 3.], LOW);
    let (l, w) = (0.5 * COURT[2], 0.5 * COURT[3]);
    for f in 0..3 {
        let y = 0.7 + 3.1 * f as f32;
        for side in [-1., 1.] {
            let ends = [Vec2::new(-l, side * w), Vec2::new(l, side * w)];
            s.blind(NIGHT, ends, Vec2::new(0., -side), 4, [y, 1.5, 2.2]);
            let ends = [Vec2::new(side * l, -w), Vec2::new(side * l, w)];
            s.blind(NIGHT, ends, Vec2::new(-side, 0.), 6, [y, 1.5, 2.2]);
            if f > 0 && s.near() {
                for k in 0..5 {
                    let at = Vec2::new(side * HALF.x, 5.2 * (k as f32 - 2.));
                    s.panel(NIGHT, at, Vec2::X * side, [0.4, 1.3], y);
                }
            }
        }
    }
    s.block(FLAGS, COURT, 0., LOW + 0.1);
}

/// As the diggers left it: the shops' walls round the court, and the stumps of the towers.
fn dug(s: &mut Site) {
    let c = EARTH;
    let (x, z) = (HALF.x, HALF.y);
    let corner = [[-x, -z], [x, -z], [x, z], [-x, z]].map(Vec2::from);
    for i in 0..4 {
        worn_wall(s, c, [corner[i], corner[(i + 1) % 4]], 1.8, [2.2, 4.6], i);
    }
    let (l, w) = (0.5 * COURT[2], 0.5 * COURT[3]);
    let inner = [[-l, -w], [l, -w], [l, w], [-l, w]].map(Vec2::from);
    for i in 0..4 {
        worn_wall(
            s,
            PALE,
            [inner[i], inner[(i + 1) % 4]],
            0.7,
            [1.4, 3.],
            i + 9,
        );
        for k in 0..4 {
            let t = (k as f32 + 0.5) / 4.;
            let ends = [
                inner[i].lerp(inner[(i + 1) % 4], t),
                corner[i].lerp(corner[(i + 1) % 4], t),
            ];
            worn_wall(s, PALE, ends, 0.6, [1.2, 2.8], i * 4 + k + 20);
        }
    }
    for (i, p) in towers().into_iter().enumerate() {
        let h = 3.4 + 2.8 * spread(i * 5);
        s.taper(c, [p.x, p.y, 4.8, 4.8], 0., h, [3.8, 3.8]);
    }
}

/// Blocks of houses along straight lanes, and tombs like towers to the east of the town.
fn houses(s: &mut Site, whole: bool) {
    for i in 0..5 {
        for k in 0..5 {
            let seed = i * 5 + k;
            let p = Vec2::new(i as f32 - 2., k as f32 - 2.) * 24. + 3. * spread(seed) - 1.5;
            if p.length() < 25. {
                continue;
            }
            let (l, w) = (13. + 5. * spread(seed * 3), 12. + 5. * spread(seed * 7));
            if whole {
                let h = 3.6 + 3.2 * (spread(seed * 11)).round();
                s.block(PALE, [p.x, p.y, l, w], 0., h);
                s.room(EARTH, [p.x, p.y, l, w], 0.4, [h, h + 0.7], [[0., 0.]; 4]);
                s.block(EARTH, [p.x + 0.2 * l, p.y, 0.4 * l, 0.5 * w], h, h + 2.6);
                if s.near() {
                    s.panel(TIMBER, p + Vec2::Y * 0.5 * w, Vec2::Y, [1.1, 2.1], LOW);
                }
                continue;
            }
            let (x, z) = (0.5 * l, 0.5 * w);
            let q = [[-x, -z], [x, -z], [x, z], [-x, z]].map(|v| p + Vec2::from(v));
            for j in 0..4 {
                worn_wall(s, EARTH, [q[j], q[(j + 1) % 4]], 0.8, [0.9, 2.1], seed + j);
            }
            if s.near() {
                let t = 0.3 + 0.4 * spread(seed);
                let mid = [q[0].lerp(q[1], t), q[3].lerp(q[2], t)];
                worn_wall(s, PALE, mid, 0.6, [0.9, 1.7], seed + 4);
            }
        }
    }
}

/// The market and the bigger houses as humps in the sand, with a few stumps of wall in them.
fn mounds(s: &mut Site) {
    for (i, [x, z, r, h]) in [
        [0., 0., 23., 3.6],
        [-38., 14., 15., 1.9],
        [34., -26., 17., 2.2],
        [26., 38., 14., 1.7],
        [-30., -36., 16., 2.],
        [4., 46., 12., 1.5],
    ]
    .into_iter()
    .enumerate()
    {
        let line = [(r, 0.3), (0.7 * r, 0.6 * h), (0.34 * r, 0.94 * h), (0., h)];
        let p = Vec2::new(x, z);
        s.post(SAND, p, &line, s.steps(16, 10, 7));
        let along = Vec2::from_angle(1.7 * i as f32) * 0.36 * r;
        worn_wall(s, EARTH, [p - along, p + along], 1.4, [h, h + 0.9], i);
    }
}
