//! Wengji on Jingmai mountain: the Blang people's houses on stilts, where they have grown tea
//! under the forest trees for a thousand years. Its houses stand where the mapped ones do. `+x` is
//! east.
use super::*;

const BOARD: Colour = [122, 88, 62];
const DARK_TILE: Colour = [86, 80, 76];
const THATCH: Colour = [140, 118, 80];
const PATH: Colour = [150, 140, 122];
const UNDER: Colour = [96, 104, 58];
const HALF: Vec2 = Vec2::new(94., 108.);

/// `[x, z, length, depth, turn in degrees]`.
const HOUSES: [[f32; 5]; 21] = [
    [-28., 50., 18., 14., 60.],
    [73., 23., 22., 11., -70.],
    [-48., 9., 15., 12., 64.],
    [19., 41., 17., 9., -58.],
    [39., 57., 12., 11., 40.],
    [-63., -59., 19., 7., 68.],
    [36., 94., 13., 10., -55.],
    [-26., -55., 13., 9., -10.],
    [17., -12., 14., 8., -8.],
    [69., -4., 11., 9., 0.],
    [68., -22., 11., 9., 0.],
    [20., -31., 13., 8., 0.],
    [54., -3., 10., 8., -10.],
    [-33., -1., 10., 8., -20.],
    [9., 57., 10., 8., -45.],
    [-4., -13., 8., 7., 0.],
    [8., 3., 8., 6., -30.],
    [3., 88., 10., 6., -20.],
    [-13., -41., 9., 6., 15.],
    [42., 22., 14., 10., -10.],
    [47., 36., 12., 9., 20.],
];
/// The temple's place, and the heart of the village.
const TEMPLE_AT: Vec2 = Vec2::new(-52., -86.);
const HEART: Vec2 = Vec2::new(-6., 20.);
const CYPRESS: Vec2 = Vec2::new(-32., -98.);

pub(super) fn village(s: &mut Site) {
    s.block(UNDER, [0., 0., 2. * HALF.x, 2. * HALF.y], 0., LOW);
    for (a, b) in [
        ([-60., -76.], [-14., -26.]),
        ([-14., -26.], HEART.to_array()),
        (HEART.to_array(), [30., 78.]),
        ([-6., 20.], [58., 8.]),
        ([-14., -26.], [50., -18.]),
        ([-6., 20.], [-60., 24.]),
    ] {
        s.walling(PATH, [a.into(), b.into()], 3., [0., LOW + 0.14]);
    }
    let thatched = s.phase == Some("thatched");
    for (i, &[x, z, l, w, turn]) in HOUSES.iter().enumerate() {
        s.placed(Vec2::new(x, z), turn.to_radians(), |s| {
            stilt_house(s, [l, w], thatched, i);
        });
    }
    // A post with offerings marks the village's heart.
    s.post(
        STONE,
        HEART,
        &[(3.4, 0.), (3.4, LOW + 0.5), (2., LOW + 0.5), (2., LOW + 1.)],
        8,
    );
    s.block(TIMBER, [HEART.x, HEART.y, 0.5, 0.5], LOW + 0.9, LOW + 4.6);
    s.taper(
        TIMBER,
        [HEART.x, HEART.y, 0.9, 0.9],
        LOW + 4.6,
        LOW + 5.6,
        [0.1, 0.1],
    );
    if !thatched {
        shrine(s);
    }
    // The old cypress, taller than anything else here.
    let top = LOW + 27.;
    s.post(
        BARK,
        CYPRESS,
        &[(1.5, 0.), (0.7, LOW + 12.)],
        s.steps(9, 7, 5),
    );
    let crown = [
        (2.6, LOW + 5.),
        (5.4, LOW + 9.),
        (3.6, LOW + 18.),
        (0., top),
    ];
    s.post(PINE, CYPRESS, &crown, s.steps(10, 8, 6));
    let clear = |p: Vec2, by: f32| {
        HOUSES
            .iter()
            .all(|h| p.distance(Vec2::new(h[0], h[1])) > 0.62 * h[2] + by)
            && p.distance(TEMPLE_AT) > 16.
            && p.distance(HEART) > 8.
            && p.distance(CYPRESS) > 9.
    };
    s.trees(HALF - 4., 190, LOW, |p| {
        clear(p, 5.) && (p.length() > 74. || spread((p.x + 200.) as usize) > 0.6)
    });
    // Tea, in the shade.
    for i in 0..s.steps(240, 110, 40) {
        let p = 2. * (HALF - 3.) * (Vec2::new(spread(i * 19 + 3), spread(i * 37 + 8)) - 0.5);
        if clear(p, 3.) && p.length() > 60. {
            let r = 0.6 + 0.4 * spread(i);
            s.post(
                [74, 108, 54],
                p,
                &[(0.5 * r, LOW - 0.2), (r, LOW + 0.8), (0., LOW + 1.5)],
                5,
            );
        }
    }
}

/// A house whose people live upstairs, under a roof that comes down nearly to the ground floor.
fn stilt_house(s: &mut Site, [l, w]: [f32; 2], thatched: bool, i: usize) {
    let c = if thatched { THATCH } else { DARK_TILE };
    let finish = if thatched {
        Finish::Matte
    } else {
        Finish::RoofTile
    };
    let floor = LOW + 2.;
    let [n, m] = [l, w].map(|d| (d / 3.4).ceil().max(2.) as usize);
    for a in 0..=n {
        for b in 0..=m {
            let edge = a % n == 0 || b % m == 0;
            if edge && (s.near() || (a % n == 0 && b % m == 0)) {
                let p = Vec2::new(l * a as f32 / n as f32, w * b as f32 / m as f32);
                let p = 0.94 * (p - 0.5 * Vec2::new(l, w));
                s.block(TIMBER, [p.x, p.y, 0.3, 0.3], 0., floor);
            }
        }
    }
    s.block(BOARD, [0., 0., l, w], floor, floor + 0.3);
    let room = [0., 0., l - 1.8, w - 1.8];
    s.block(BOARD, room, floor + 0.3, floor + 2.6);
    s.block(
        SHADE,
        [0.2 * l, 0.5 * w - 0.86, 1.1, 0.1],
        floor + 0.3,
        floor + 2.2,
    );
    let steep = 0.62 * w;
    s.with_finish(finish, |s| {
        s.taper(
            c,
            [0., 0., l + 2.2, w + 2.4],
            floor + 1.7,
            floor + 2.9,
            [l - 0.4, w - 1.],
        );
        s.taper(
            c,
            [0., 0., l - 0.4, w - 1.],
            floor + 2.9,
            floor + 2.6 + steep,
            [0.6 * l, 0.2],
        );
    });
    if s.near() && !thatched {
        // "One bud and two leaves" of tea at each end of the ridge.
        for side in [-1., 1.] {
            let at = Vec3::new(side * 0.3 * l, floor + 2.5 + steep, 0.);
            for lean in [-0.7, 0., 0.7] {
                s.beam(TIMBER, at, at + Vec3::new(lean, 1.1, 0.), 0.07);
            }
        }
    }
    let side = if i.is_multiple_of(2) { 1. } else { -1. };
    let foot = Vec3::new(side * (0.5 * l + 2.8), LOW, 0.);
    s.climb(
        TIMBER,
        foot,
        Vec3::new(side * 0.48 * l, floor + 0.3, 0.),
        1.5,
        0.,
    );
}

/// The temple: red walls and three roofs, one out of another.
fn shrine(s: &mut Site) {
    let look = Look {
        post: [150, 64, 46],
        wall: [196, 120, 78],
        tile: [150, 84, 58],
    };
    s.placed(TEMPLE_AT, 0.68, |s| {
        s.block(STONE, [0., 0., 20., 15.], 0., LOW + 0.9);
        s.block(look.wall, [0., 0., 15., 10.], LOW + 0.9, LOW + 4.6);
        for (x, z) in [
            (-1., -1.),
            (0., -1.),
            (1., -1.),
            (-1., 1.),
            (0., 1.),
            (1., 1.),
        ] {
            let p = Vec2::new(x * 8.4, z * 6.2);
            s.post(
                look.post,
                p,
                &[(0.26, LOW + 0.8), (0.22, LOW + 4.2)],
                s.steps(7, 5, 4),
            );
        }
        for (k, (l, w)) in [(20., 15.), (15., 10.6), (10., 6.6)]
            .into_iter()
            .enumerate()
        {
            let y = LOW + 4. + 2.2 * k as f32;
            s.block(look.wall, [0., 0., 0.74 * l, 0.68 * w], y, y + 2.4);
            let half = 0.5 * Vec2::new(l, w);
            s.swept_roof(look.tile, Vec2::ZERO, half, 0.36 * l, [y, 2.6]);
        }
        s.block(GILDED, [0., 0., 0.3, 0.3], LOW + 10.8, LOW + 12.6);
    });
}
