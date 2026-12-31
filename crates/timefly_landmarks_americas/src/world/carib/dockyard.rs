//! The naval dockyard at English Harbour. They tipped ships over here to scrape the bottoms. `+z` is the
//! water.
use super::*;

const HULL: Colour = [82, 64, 50];

pub(super) fn yard(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let left = phase == "left";
    s.block([188, 176, 150], [0., 0., 104., 74.], 0., 0.63);
    s.block([150, 144, 134], [0., 38., 104., 3.], 0., 0.8);
    store(s, left);
    sail_loft(s, phase);
    capstans(s, phase == "work");
    // The house with the pitch and tar in the bottom and the engineer in the top.
    s.block(BRICK, [36., -20., 18., 11.], 0., 7.6);
    louvres(
        s,
        [92, 122, 138],
        [Vec2::new(27.4, -14.5), Vec2::new(44.6, -14.5)],
        Vec2::Y,
        4.6,
        5,
        [1.3, 2.],
    );
    for i in 0..4 {
        s.light(
            OAK,
            Vec3::new(29.4 + 4.4 * i as f32, 0.6, -14.46),
            Vec2::Y,
            [2.2, 3.],
            false,
        );
    }
    if left {
        s.block(DARK, [36., -20., 15., 8.], 7.5, 7.7);
        for i in 0..5 {
            s.beam(
                OAK,
                Vec3::new(28.6 + 3.6 * i as f32, 7.4, -25.6),
                Vec3::new(28.6 + 3.6 * i as f32, 10.6, -20.),
                0.14,
            );
        }
    } else {
        s.hipped(SHINGLE, [36., -20., 20., 13.], [7.4, 11.4]);
    }
    match phase {
        "work" => work(s),
        "left" => {
            for i in 0..9 {
                let v = Vec2::from_angle(2.4 * i as f32) * (10. + 3.6 * i as f32);
                s.boulder([106, 134, 78], Vec2::new(v.x, 0.7 * v.y + 6.), 0.4, 1.3);
            }
            s.placed(Vec2::new(-30., 24.), 0.5, |s| boat(s, 7., 0.6));
        }
        _ => {
            for (x, z, h) in [
                (-46., 28., 11.),
                (10., -30., 12.),
                (47., 6., 12.),
                (22., 30., 10.),
            ] {
                palm(s, Vec2::new(x, z), 0.6, h);
            }
            for i in 0..4 {
                gun(s, Vec2::new(-34. + 16. * i as f32, 35.), 0.8, Vec2::Y);
            }
            folk(
                s,
                &[
                    (-20., 12.),
                    (-19., 13.),
                    (0., 20.),
                    (14., 4.),
                    (30., -8.),
                    (31., -9.),
                    (-40., 16.),
                ],
                0.63,
            );
        }
    }
}

/// The Copper and Lumber Store: arches below, plain brick above, and a yard in the middle.
fn store(s: &mut Site, left: bool) {
    let c = [-22., -14., 30., 28.];
    let high = 9.6;
    for w in [
        [-22., -25.5, 30., 5.],
        [-22., -2.5, 30., 5.],
        [-34.5, -14., 5., 28.],
        [-9.5, -14., 5., 28.],
    ] {
        s.block(BRICK, w, 0., high);
        if !left {
            s.ridged(SHINGLE, [w[0], w[1], w[2] + 1., w[3] + 1.], high - 0.1, 2.4);
        }
    }
    if left {
        s.broken(BRICK, [c[0], c[1] + 11.5, 28., 4.6], high, 1.2);
    }
    for i in 0..7 {
        let x = -34. + 4. * i as f32;
        s.light(LIME, Vec3::new(x, 0.6, 0.03), Vec2::Y, [2.8, 3.5], false);
        s.light(DARK, Vec3::new(x, 0.6, 0.08), Vec2::Y, [2.2, 3.1], false);
        pane(s, LIME, Vec3::new(x, 5.6, 0.03), Vec2::Y, [1.8, 2.4]);
        pane(
            s,
            if left { DARK } else { [92, 122, 138] },
            Vec3::new(x, 5.8, 0.09),
            Vec2::Y,
            [1.4, 2.],
        );
    }
    louvres(
        s,
        [92, 122, 138],
        [Vec2::new(-7., -27.), Vec2::new(-7., -1.)],
        Vec2::X,
        5.8,
        6,
        [1.4, 2.],
    );
}

/// The boat house with the sail loft over it. A boat could float in underneath. All that's left is the legs.
fn sail_loft(s: &mut Site, phase: &str) {
    const FAT: Colour = [198, 184, 156];
    let [x, z] = [22., 16.];
    s.block(SEA, [x, z + 5., 9., 32.], 0.6, 0.66);
    for i in 0..7 {
        for side in [-1., 1.] {
            let p = Vec2::new(x + 6.6 * side, z - 9. + 4.6 * i as f32);
            s.post(
                FAT,
                p,
                &[(1.1, 0.), (0.95, 0.9), (0.9, 5.2), (1.2, 5.3), (1.2, 5.8)],
                10,
            );
        }
    }
    if phase == "work" {
        s.block([176, 158, 130], [x, z + 4.8, 16.4, 31.], 5.7, 10.);
        s.placed(Vec2::new(x, z + 4.8), 0.5 * PI, |s| {
            s.hipped(SHINGLE, [0., 0., 33., 18.4], [9.8, 14.6])
        });
        louvres(
            s,
            [92, 122, 138],
            [Vec2::new(x - 8.2, z - 10.), Vec2::new(x - 8.2, z + 20.)],
            Vec2::NEG_X,
            7.,
            7,
            [1.6, 2.],
        );
        louvres(
            s,
            [92, 122, 138],
            [Vec2::new(x - 7., z + 20.3), Vec2::new(x + 7., z + 20.3)],
            Vec2::Y,
            7.,
            3,
            [1.6, 2.],
        );
        s.placed(Vec2::new(x, z + 12.), 0.5 * PI, |s| boat(s, 8., 0.6));
    }
}

/// Three winches as big as roundabouts. You need twenty people for each one.
fn capstans(s: &mut Site, work: bool) {
    for i in 0..3 {
        let p = Vec2::new(-40. + 13. * i as f32, 26.);
        s.post(
            OAK,
            p,
            &[
                (1.5, 0.6),
                (1., 1.1),
                (0.8, 2.1),
                (1.2, 2.2),
                (1.2, 2.8),
                (0., 2.85),
            ],
            10,
        );
        for k in 0..6 {
            let v = Vec2::from_angle(TAU * k as f32 / 6. + 0.4 * i as f32);
            s.beam(OAK, point(p + 1. * v, 2.45), point(p + 4.4 * v, 2.45), 0.09);
            if work {
                folk(
                    s,
                    &[(p.x + 3.4 * v.x + 0.5 * v.y, p.y + 3.4 * v.y - 0.5 * v.x)],
                    0.63,
                );
            }
        }
        if work {
            s.beam(
                [172, 150, 110],
                point(p, 1.4),
                Vec3::new(p.x, 1.2, 39.),
                0.1,
            );
        }
    }
}

/// Spars, barrels, and people from the plantations who didn't get asked.
fn work(s: &mut Site) {
    for i in 0..5 {
        s.beam(
            [184, 150, 104],
            Vec3::new(-6., 1., 7. + 1.2 * i as f32),
            Vec3::new(10., 1., 7. + 1.2 * i as f32),
            0.36,
        );
    }
    for i in 0..10 {
        let p = Vec2::new(33. + 2. * (i % 5) as f32, -9. + 2. * (i / 5) as f32);
        s.post(
            [120, 84, 56],
            p,
            &[(0.5, 0.6), (0.7, 1.2), (0.5, 1.9), (0., 1.92)],
            8,
        );
    }
    s.beam(LIME, Vec3::new(2., 0.6, 32.), Vec3::new(2., 16., 32.), 0.16);
    s.block([34, 50, 110], [4.2, 32., 4.4, 0.08], 13., 15.8);
    s.block([196, 48, 48], [4.2, 32., 4.4, 0.12], 14.1, 14.7);
    s.block([196, 48, 48], [4.2, 32., 0.6, 0.12], 13., 15.8);
    folk(
        s,
        &[
            (4., 5.),
            (7., 5.4),
            (-2., 14.),
            (30., -6.),
            (43., -4.),
            (-10., 8.),
            (46., 20.),
        ],
        0.63,
    );
}

/// A rowing boat `long` metres from end to end along `x`.
pub(in crate::world) fn boat(s: &mut Site, long: f32, lo: f32) {
    let h = 0.5 * long;
    let ring: Vec<Vec2> = [
        (-1., -0.2),
        (-0.4, -0.34),
        (0.4, -0.32),
        (1., 0.),
        (0.4, 0.32),
        (-0.4, 0.34),
        (-1., 0.2),
    ]
    .map(|(a, b)| h * Vec2::new(a, b))
    .to_vec();
    s.polygon(HULL, &ring, lo, lo + 0.9);
    let inside: Vec<Vec2> = ring.iter().map(|p| 0.84 * *p).collect();
    s.polygon([176, 142, 100], &inside, lo + 0.8, lo + 0.94);
    for x in [-0.4, 0., 0.4] {
        s.block(OAK, [x * h, 0., 0.3, 0.6 * h], lo + 0.9, lo + 1.02);
    }
}
