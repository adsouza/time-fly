//! Sumhuram at Khor Rori, the walled port of the kings of Hadramawt: frankincense from the hills went
//! out by the lagoon below to Rome and India. One steep, bent gate, a temple of the moon god, and
//! storerooms built like a fort.
//!
//! `+x` is east, `+z` south, over the lagoon. The walls follow the map.
use super::*;

const GREY_STONE: Colour = [190, 176, 146];
const OLD_STONE: Colour = [172, 156, 126];
const LINE: [[f32; 2]; 14] = [
    [-67., -24.],
    [-52., -46.],
    [-40., -56.],
    [-8., -50.],
    [24., -54.],
    [38., -42.],
    [44., -20.],
    [76., -3.],
    [68., 20.],
    [50., 30.],
    [28., 49.],
    [6., 42.],
    [-14., 24.],
    [-40., 6.],
];

pub(super) fn port(s: &mut Site) {
    let whole = s.phase == Some("port");
    let c = if whole { GREY_STONE } else { OLD_STONE };
    let line = LINE.map(Vec2::from);
    s.polygon(GRAVEL, &line.map(|p| p * 1.06), 0., 0.9);
    s.polygon(GRAVEL, &line, 0., 1.6);
    let mut k = 0;
    each_side(&line, |a, b, _| {
        k += 1;
        if whole {
            rampart(s, c, [a, b], [0., 8.], 2.8, 0.);
        } else {
            worn_wall(s, c, [a, b], 2.6, [2., 4.4], k);
        }
    });
    gate(s, c, whole);
    houses(s, c, whole);
    temple(s, c, whole);
}

/// Three doors one behind the other on a steep way in, between towers, with the founders' writing
/// on the wall.
fn gate(s: &mut Site, c: Colour, whole: bool) {
    let h = if whole { 1. } else { 0.42 };
    for [x, z, l, w, high] in [
        [-46., -62., 11., 9., 11.],
        [-31., -61., 9., 10., 10.],
        [-46., -46., 6., 14., 9.],
        [-34., -44., 5., 12., 9.],
    ] {
        s.taper(c, [x, z, l, w], 0., high * h, [0.94 * l, 0.94 * w]);
        if whole {
            s.teeth(c, [x, z, 0.94 * l, 0.94 * w], high, 1.6);
        }
    }
    s.climb(
        c,
        Vec3::new(-38.4, 0.5, -69.),
        Vec3::new(-38.4, 1.7, -56.),
        4.2,
        0.,
    );
    if whole {
        for z in [-59., -50., -41.] {
            s.bay(
                c,
                Vec2::new(-39., z),
                0.,
                [2.4, 5.2, 7.4],
                [4.8, 1.2],
                false,
            );
        }
    }
    if s.near() {
        s.block([214, 200, 168], [-35.4, -55.8, 0.2, 3.], 2., 3.4);
    }
}

fn houses(s: &mut Site, c: Colour, whole: bool) {
    for (i, [x, z, l, w, turn]) in [
        [-24., -34., 15., 11., 0.3],
        [-6., -36., 14., 12., 0.1],
        [12., -38., 14., 12., 0.05],
        [28., -36., 10., 13., -0.1],
        [-46., -18., 12., 9., 0.6],
        [-30., -12., 13., 9., 0.6],
        [16., -14., 17., 15., 0.3],
        [36., -4., 10., 12., 0.3],
        [54., 2., 12., 12., 0.4],
        [38., 16., 13., 11., 0.6],
        [18., 26., 13., 12., 0.5],
        [2., 16., 14., 11., 0.6],
    ]
    .into_iter()
    .enumerate()
    {
        s.placed(Vec2::new(x, z), turn, |s| {
            if whole {
                let h = 1.6 + 3.2 * (1. + (spread(i * 5) + 0.3).floor());
                s.block(c, [0., 0., l, w], 0., h);
                s.room(PALE, [0., 0., l, w], 0.5, [h, h + 0.7], [[0., 0.]; 4]);
                s.panel(TIMBER, Vec2::Y * 0.5 * w, Vec2::Y, [1.1, 2.1], 1.6);
                return;
            }
            // Rooms side by side, dug out to their floors.
            let (a, b) = (0.5 * l, 0.5 * w);
            let p = |x: f32, z: f32| Vec2::new(x, z);
            for (k, ends) in [
                [p(-a, -b), p(a, -b)],
                [p(-a, b), p(a, b)],
                [p(-a, -b), p(-a, b)],
                [p(a, -b), p(a, b)],
                [p(-0.3 * a, -b), p(-0.3 * a, b)],
                [p(0.4 * a, -b), p(0.4 * a, b)],
                [p(-a, 0.1 * b), p(0.4 * a, 0.1 * b)],
            ]
            .into_iter()
            .enumerate()
            {
                worn_wall(s, c, ends, 0.8, [2.4, 3.7], i * 7 + k);
            }
        });
    }
}

/// The temple of Sin, thick walled, close by the north wall, and the deep well.
fn temple(s: &mut Site, c: Colour, whole: bool) {
    let at = [-15., -20., 12.5, 11.];
    if whole {
        s.block(c, at, 0., 7.6);
        s.block(PALE, [at[0], at[1], at[2] + 0.5, at[3] + 0.5], 7., 7.6);
    } else {
        s.room(
            c,
            at,
            1.6,
            [0., 3.9],
            [[1.4, 3.9], [0., 0.], [0., 0.], [0., 0.]],
        );
        s.block(PALE, [-14., -20., 1.4, 1.4], 0., 2.6);
    }
    s.room(PALE, [-2., 2., 4., 4.], 0.9, [0., 2.7], [[0., 0.]; 4]);
    s.block(NIGHT, [-2., 2., 2.4, 2.4], 0., 1.75);
}
