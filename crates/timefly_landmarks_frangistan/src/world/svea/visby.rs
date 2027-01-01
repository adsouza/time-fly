//! The wall round Visby, by its north gate. The farmers of Gotland were outside it and the merchants inside.
//! `+x` is east and `+z` south; the town is to the south-west. The ground really falls to the north-west, so
//! every piece stands at its own height.
use super::*;

const LIME: Colour = [196, 186, 164];
const PALE: Colour = [212, 204, 184];
/// The middle of the wall, from the mapped line of it, from the south to the sea.
const LINE: [[f32; 2]; 16] = [
    [11., 162.],
    [17., 129.],
    [15., 93.],
    [13., 62.],
    [-3., 42.],
    [0., 25.],
    [0., 0.],
    [-9., -3.],
    [-27., -15.],
    [-45., -32.],
    [-63., -52.],
    [-88., -78.],
    [-119., -110.],
    [-150., -138.],
    [-164., -155.],
    [-176., -164.],
];

/// How high the ground is over the gate's.
fn ground(p: Vec2) -> f32 {
    0.027 * p.x + 0.018 * p.y
}

pub(super) fn wall(s: &mut Site) {
    let high = s.phase == Some("high");
    let top = if high { 9.4 } else { 5.6 };
    s.with_finish(Finish::Stone, |s| {
        for w in LINE.windows(2) {
            let [a, b] = [w[0], w[1]].map(Vec2::from);
            if a == Vec2::new(0., 25.) {
                gate(s, high, top);
                continue;
            }
            curtain(s, [a, b], top, high);
        }
        for (p, half, h) in [
            ([25., 129.], 4.6, 20.),
            ([20., 62.], 4., 17.),
            ([4., 40.], 3.6, 18.),
            ([-42., -36.], 4.2, 19.),
            ([-90., -82.], 4., 17.),
            ([-147., -142.], 4., 18.),
        ] {
            tower(s, p.into(), half, if high { h } else { 11. });
        }
        if high {
            // Small ones that sit on the wall as if on a horse.
            for (a, b) in [(1, 2), (9, 10), (11, 12)] {
                let [a, b] = [LINE[a], LINE[b]].map(Vec2::from);
                let p = 0.5 * (a + b);
                let g = ground(p);
                s.placed(p, (b - a).to_angle(), |s| {
                    s.block(PALE, [0., -0.6, 5., 3.6], g + 6.4, g + 14.5);
                    merlons(s, [0., -2.1, 5.], g + 14.5);
                });
            }
        }
    });
    let near = [(-6., 12.), (-7., 13.4), (12., 10.), (14., 12.), (-20., 6.)];
    for (i, &(x, z)) in near.iter().enumerate() {
        if s.near() {
            s.figure(
                [[168, 74, 58], [72, 98, 136], [204, 170, 92]][i % 3],
                Vec2::new(x, z),
                ground(Vec2::new(x, z)) + 0.1,
                1.7,
            );
        }
    }
    if s.phase == Some("high") {
        for (x, z) in [
            (-30., 40.),
            (-24., 74.),
            (-20., 110.),
            (-70., -10.),
            (-110., -50.),
            (40., 40.),
            (46., 96.),
        ]
        .into_iter()
        {
            let p = Vec2::new(x, z);
            let g = ground(p);
            s.post(OAK, p, &[(0.4, g - 1.), (0.3, g + 4.)], 5);
            s.post(
                [92, 126, 68],
                p,
                &[(1.2, g + 2.8), (3.4, g + 5.), (2.4, g + 8.), (0., g + 9.6)],
                s.steps(8, 6, 5),
            );
        }
    }
}

/// A straight piece of the wall with a walk along the inside of it.
fn curtain(s: &mut Site, [a, b]: [Vec2; 2], top: f32, high: bool) {
    let long = a.distance(b);
    let n = (long / 14.).ceil() as usize;
    let turn = (b - a).to_angle();
    for i in 0..n {
        let p = a.lerp(b, (i as f32 + 0.5) / n as f32);
        let g = ground(p);
        let l = long / n as f32 + 0.5;
        s.placed(p, turn, |s| {
            s.block(LIME, [0., 0., l, 2.], g - 4., g + 5.6);
            if high {
                // The part they added, thinner, with arches behind it to hold the walk.
                s.block(PALE, [0., -0.5, l, 1.], g + 5.5, g + top);
                if s.full() {
                    for x in [-0.25, 0.25] {
                        s.light(
                            DARK,
                            Vec3::new(x * l, g + 2., 1.02),
                            Vec2::Y,
                            [2.6, 3.],
                            false,
                        );
                    }
                }
            } else {
                s.block(OAK, [0., 1.6, l, 1.2], g + 3.7, g + 3.9);
            }
            merlons(s, [0., -0.7, l], g + top);
        });
    }
}

/// The square teeth along a wall `l` long.
fn merlons(s: &mut Site, [x, z, l]: [f32; 3], y: f32) {
    if !s.near() {
        s.block(PALE, [x, z, l, 0.6], y - 0.05, y + 0.6);
        return;
    }
    let n = (l / 2.6).round().max(1.) as usize;
    for t in crate::world::facade::bays(l, n) {
        s.block(PALE, [x + t, z, 1.4, 0.6], y - 0.05, y + 1.);
    }
}

/// A tower open to the town, so that nobody could hide in it from the people who paid for it.
fn tower(s: &mut Site, p: Vec2, half: f32, h: f32) {
    let g = ground(p);
    let turn = if p.y > 0. { 0.5 * PI } else { 0.75 };
    s.placed(p, turn, |s| {
        let d = 2. * half;
        for x in [-1., 1.] {
            s.block(PALE, [x * (half - 0.6), 0., 1.2, d], g - 4., g + h);
        }
        s.block(PALE, [0., half - 0.6, d, 1.2], g - 4., g + h);
        s.block(PALE, [0., 0.6 - half, d, 1.2], g - 4., g + h);
        s.block(DARK, [0., 0., d - 0.4, d - 0.4], g + h - 1.2, g + h - 0.6);
        merlons(s, [0., half - 0.3, d], g + h);
        merlons(s, [0., 0.3 - half, d], g + h);
        for y in [0.35, 0.6, 0.82] {
            for v in SIDES {
                s.square_pane(DARK, point((half + 0.02) * v, g + y * h), v, [0.6, 1.6]);
            }
        }
    });
}

/// The North Gate: a tower with a pointed way through it.
fn gate(s: &mut Site, high: bool, top: f32) {
    let h = if high { 21. } else { 12. };
    let p = Vec2::new(0., 12.5);
    let g = ground(p);
    s.placed(p, -0.5 * PI, |s| {
        for x in [-1., 1.] {
            s.block(LIME, [x * 8.7, 0., 8., 2.], g - 4., g + 5.6);
            s.block(PALE, [x * 8.7, -0.5, 8., 1.], g + 5.5, g + top);
            merlons(s, [x * 8.7, -0.7, 8.], g + top);
            s.block(PALE, [x * 3.4, 0., 3.2, 9.], g - 4., g + h);
        }
        s.block(PALE, [0., 0., 3.8, 9.], g + 5., g + h);
        s.arch_bay(PALE, [0., 0., 3.6, 9.], g + 2.8, 2., g + 5.2);
        for side in [-1., 1.] {
            merlons(s, [0., 4.2 * side, 10.], g + h);
            let v = Vec2::new(0., side);
            for (x, y) in [
                (-2.6, 0.5),
                (2.6, 0.5),
                (0., 0.7),
                (-2.6, 0.84),
                (2.6, 0.84),
            ] {
                s.square_pane(DARK, Vec3::new(x, g + y * h, 4.52 * side), v, [0.7, 1.7]);
            }
        }
        if high {
            s.ridged(TILES, [0., 0., 9., 7.], g + h, 4.);
        }
    });
}
