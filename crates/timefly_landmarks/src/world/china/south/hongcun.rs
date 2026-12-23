//! Hongcun's South Lake: a pond in the shape of a drawn bow, dug in 1607 to keep fire from the
//! village, with white houses and the clan school looking at themselves in it. `+x` is east.
use super::*;

const HALF: Vec2 = Vec2::new(104., 86.);
const GRASS: Colour = [116, 132, 80];
const LOTUS: Colour = [96, 134, 84];
/// The lake's mapped shore.
const SHORE: [[f32; 2]; 10] = [
    [-51., -13.],
    [-73., 23.],
    [-93., 67.],
    [5., 58.],
    [34., 68.],
    [87., 50.],
    [65., -15.],
    [27., -7.],
    [20., -16.],
    [-11., -24.],
];
/// Houses north of the lake: `[x, z, length, depth]` and how high their walls go.
const HOUSES: [([f32; 4], f32); 17] = [
    ([12., -38., 13., 11.], 6.6),
    ([28., -35., 12., 11.], 7.),
    ([44., -37., 13., 12.], 6.2),
    ([60., -40., 12., 11.], 6.8),
    ([77., -36., 12., 14.], 6.4),
    ([92., -24., 12., 12.], 6.),
    ([92., 4., 11., 13.], 6.6),
    ([-84., -14., 13., 12.], 6.4),
    ([-88., -34., 13., 12.], 6.8),
    ([12., -56., 13., 12.], 7.2),
    ([29., -55., 13., 12.], 6.6),
    ([46., -58., 13., 12.], 7.),
    ([63., -60., 13., 12.], 6.4),
    ([80., -58., 12., 13.], 6.8),
    ([20., -75., 15., 12.], 6.6),
    ([56., -76., 14., 11.], 7.),
    ([-78., -56., 14., 12.], 6.6),
];

pub(super) fn lake(s: &mut Site) {
    s.block(GRASS, [0., 0., 2. * HALF.x, 2. * HALF.y], 0., LOW - 0.02);
    s.block(YARD, [0., -52., 2. * HALF.x, 68.], 0., LOW);
    let ring = SHORE.map(Vec2::from);
    s.pond(&ring, LOW + 0.02);
    // Fields and grass on the south bank.
    s.block([112, 132, 76], [0., 78., 204., 13.], 0., LOW + 0.2);
    causeway(s);
    for &(at, h) in &HOUSES {
        s.hui_house(at, LOW, h);
    }
    if s.phase == Some("now") {
        school(s);
    } else {
        // Six small schools stood here until they were made into one.
        for i in 0..6 {
            let at = [
                -62. + 13. * (i % 3) as f32,
                -40. - 17. * (i / 3) as f32,
                11.,
                10.,
            ];
            s.hui_house(at, LOW, 5.4);
        }
    }
    let house = |p: Vec2| {
        HOUSES
            .iter()
            .any(|(r, _)| (p.x - r[0]).abs() < 10. && (p.y - r[1]).abs() < 11.)
    };
    s.trees(HALF - 4., 110, LOW, |p| {
        let bank = shore(&ring, p);
        !inside(&ring, p) && bank > 3. && !house(p) && (p.y > -10. || bank < 7.) && p.y > -28.
    });
    if s.near() {
        // Lotus by the shore.
        for i in 0..90 {
            let p = 2. * HALF * (Vec2::new(spread(i * 11 + 2), spread(i * 23 + 9)) - 0.5);
            if inside(&ring, p) && (3. ..12.).contains(&shore(&ring, p)) {
                let r = 0.6 + 0.6 * spread(i);
                s.post(LOTUS, p, &[(r, LOW), (r, LOW + 0.2)], 6);
            }
        }
    }
}

/// The dyke down the middle, which is the arrow on the bow, with the painted bridge in it.
fn causeway(s: &mut Site) {
    let (head, foot) = (Vec2::new(22., -11.), Vec2::new(6., 59.));
    let [a, b] = [0.4, 0.62].map(|t| head.lerp(foot, t));
    s.walling(STONE, [head, a], 3., [0., LOW + 0.9]);
    s.walling(STONE, [b, foot], 3., [0., LOW + 0.9]);
    s.humped_bridge(STONE, [a, b], 3., 1, [LOW + 0.4, 2.6]);
    for t in [0.08, 0.2, 0.32, 0.72, 0.84, 0.95] {
        s.tree(head.lerp(foot, t) + Vec2::X, LOW + 0.8, 7.);
    }
}

/// The South Lake Academy, 1814: a gate with eaves that fly, and hall behind hall.
fn school(s: &mut Site) {
    let x = -37.;
    s.block(STONE, [x, -31., 44., 9.], 0., LOW + 0.3);
    for (z, w, h) in [(-42., 12., 7.4), (-59., 13., 8.4), (-76., 12., 9.)] {
        s.hui_house([x, z, 34., w], LOW, h);
        // Walls join it to the hall behind.
        for side in [-1., 1.].into_iter().filter(|_| z > -70.) {
            s.block(
                WHITE,
                [x + side * 16.6, z - 8.5, 0.6, 6.],
                LOW - 0.6,
                LOW + 4.6,
            );
            s.block(
                SLATE,
                [x + side * 16.6, z - 8.5, 1.1, 6.],
                LOW + 4.6,
                LOW + 4.9,
            );
        }
    }
    for side in [-1., 1.] {
        s.hui_house([x + side * 23.5, -52., 10., 12.], LOW, 6.2);
    }
    // The gate stands out from the first hall in four tiers.
    let front = -35.6;
    for (i, (w, y)) in [(13., 5.), (9.4, 6.8), (6., 8.5)].into_iter().enumerate() {
        s.block(TIMBER, [x, front, w - 1.6, 0.9], LOW + y - 1.8, LOW + y);
        let half = Vec2::new(0.5 * w + 0.6, 1.7);
        s.swept_roof(SLATE, Vec2::new(x, front), half, 0.4 * w, [LOW + y, 0.9]);
        if i == 0 {
            for u in [-5.6, -2.4, 2.4, 5.6] {
                s.block(TIMBER, [x + u, front, 0.6, 0.6], 0., LOW + y);
            }
        }
    }
}
