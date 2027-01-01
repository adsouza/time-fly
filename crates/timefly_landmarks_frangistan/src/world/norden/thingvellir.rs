//! Þingvellir, where all Iceland met for two weeks every summer from 930 on, on the grass under a cliff.
//! One man stood on a rock and said the laws, all of them, from memory. `+x` is east.
use super::*;

/// The Law Rock's place.
const LAW: Vec2 = Vec2::new(30., -129.);
const LAVA: Colour = [96, 92, 90];
const MOSS: Colour = [112, 122, 80];
const TURF: Colour = [116, 142, 80];

pub(super) fn assembly(s: &mut Site) {
    cliff(s);
    rock(s);
    match s.phase {
        Some("althing") => {
            booths(s, true);
            let mut all = vec![];
            for i in 0..34 {
                let v =
                    Vec2::from_angle(-0.4 + 0.12 * (i % 14) as f32) * (15. + 3.4 * (i / 14) as f32);
                all.push((LAW.x + v.x, LAW.y + v.y));
            }
            folk(s, &all, 0.62);
            for i in 0..4 {
                horse(
                    s,
                    Vec2::new(40. + 6. * i as f32, -34. + 5. * (i % 2) as f32),
                    0.7 * i as f32,
                );
            }
        }
        Some("quiet") => {
            booths(s, false);
            for i in 0..6 {
                sheep(
                    s,
                    Vec2::new(-4. + 6. * i as f32, -40. + 5. * (i % 3) as f32),
                    i,
                );
            }
        }
        other => {
            booths(s, false);
            church(s);
            if other == Some("park") {
                farm(s);
                s.post(WHITE, LAW, &[(0.1, 5.), (0.07, 13.)], 6);
                s.block([44, 84, 156], [LAW.x + 1.4, LAW.y, 2.6, 0.06], 11., 12.9);
                s.block(
                    [238, 236, 230],
                    [LAW.x + 1.4, LAW.y, 2.6, 0.1],
                    11.75,
                    12.15,
                );
                s.block([238, 236, 230], [LAW.x + 1., LAW.y, 0.4, 0.1], 11., 12.9);
                s.block([200, 52, 48], [LAW.x + 1.4, LAW.y, 2.6, 0.14], 11.86, 12.04);
                s.block([200, 52, 48], [LAW.x + 1., LAW.y, 0.2, 0.14], 11., 12.9);
                folk(
                    s,
                    &[
                        (44., -122.),
                        (45., -121.),
                        (43., -120.),
                        (84., 122.),
                        (83., 124.),
                        (20., -30.),
                    ],
                    0.62,
                );
            } else {
                folk(s, &[(84., 122.), (83., 124.), (85., 125.)], 0.62);
            }
        }
    }
}

/// Almannagjá, the edge of America: a wall of black rock with a crack behind it.
fn cliff(s: &mut Site) {
    let line = [
        (-167., 144.),
        (-143., 104.),
        (-109., 57.),
        (-84., 13.),
        (-63., -20.),
        (-45., -46.),
        (-36., -80.),
        (-33., -112.),
        (-28., -142.),
        (-20., -168.),
        (-10., -194.),
    ]
    .map(Vec2::from);
    for (i, w) in line.windows(2).enumerate() {
        let [a, b] = [w[0], w[1]];
        let n = s.steps(5, 3, 2);
        for k in 0..n {
            let j = i * n + k;
            let p = a.lerp(b, (k as f32 + 0.5) / n as f32);
            let l = a.distance(b) / n as f32 + 0.6;
            let h = 12. + 1.5 * ((j * 5) % 4) as f32;
            s.placed(p, (b - a).to_angle(), |s| {
                let out = 0.7 * ((j * 3) % 3) as f32;
                s.taper(
                    if j.is_multiple_of(3) {
                        tone(LAVA, -12)
                    } else {
                        LAVA
                    },
                    [0., 0., l, 9. + out],
                    0.,
                    h,
                    [l, 6. + out],
                );
                s.block(MOSS, [0., -0.4, l, 5.8], h - 0.2, h + 0.4);
            });
            if s.near() {
                let q = p + 7. * (b - a).perp().normalize();
                s.boulder(LAVA, q, 0.2, 0.9 + 0.3 * (j % 3) as f32);
            }
        }
    }
}

/// The Law Rock: a green bump below the cliff.
fn rock(s: &mut Site) {
    let p = LAW;
    s.post(
        TURF,
        p,
        &[(13., 0.), (9., 2.6), (4., 4.8), (0., 5.2)],
        s.steps(14, 10, 7),
    );
    if s.phase == Some("althing") && s.near() {
        s.figure([62, 88, 132], p, 5.1, 1.8);
    }
}

/// The booths: walls of turf that stood all year, with cloth put over them for the two weeks.
fn booths(s: &mut Site, full: bool) {
    for i in 0..15 {
        let p = Vec2::new(
            -12. + 11. * (i % 5) as f32 + 3. * (i / 5) as f32,
            -98. + 17. * (i / 5) as f32 + 2. * (i % 2) as f32,
        );
        s.placed(p, 0.12 * ((i * 5 % 7) as f32 - 3.), |s| {
            let h = if full { 1.7 } else { 0.95 };
            for side in [-1., 1.] {
                s.taper(TURF, [0., 2.6 * side, 8.6, 1.6], 0., h, [8., 0.8]);
                s.taper(
                    TURF,
                    [
                        3.8 * side,
                        if side > 0. { 0. } else { -1.4 },
                        1.4,
                        if side > 0. { 5. } else { 2.4 },
                    ],
                    0.,
                    h,
                    [0.8, if side > 0. { 4.4 } else { 2. }],
                );
            }
            if full {
                let cloth = [
                    [222, 212, 186],
                    [188, 92, 72],
                    [206, 178, 120],
                    [112, 132, 148],
                ][i % 4];
                s.ridged(cloth, [0., 0., 8., 5.4], 1.6, 2.2);
            }
        });
    }
}

/// The small church of 1859, with a tower that came later.
fn church(s: &mut Site) {
    let [x, z] = [92., 127.];
    let c = [x, z, 9., 6.];
    s.block(STONE, [x, z, 9.4, 6.4], 0., 0.8);
    s.block(WHITE, c, 0.7, 3.8);
    s.gabled(WHITE, c, [3.75, 6.8]);
    s.ridged([116, 128, 112], [x, z, 9.6, 6.8], 3.8, 3.3);
    glaze(s, Some(STONE), c, &[1.5], [0.9, 1.4, 2.6]);
    s.block(WHITE, [x - 3.4, z, 2.4, 2.4], 5., 9.);
    s.taper([116, 128, 112], [x - 3.4, z, 3., 3.], 9., 11.6, [0.1, 0.1]);
    s.square_pane(OAK, Vec3::new(x - 4.54, 0.8, z), Vec2::NEG_X, [1.2, 2.1]);
    if s.near() {
        for i in 0..6 {
            s.block(
                STONE,
                [x + 6. + 1.8 * i as f32, z + 6. + (i % 2) as f32, 0.6, 0.2],
                0.,
                1.2,
            );
        }
    }
}

/// The farmhouse, five white gables in a row with grass-green roofs.
fn farm(s: &mut Site) {
    for i in 0..5 {
        let z = 153. + 5.4 * i as f32;
        let c = [90., z, 10., 5.2];
        s.block(WHITE, c, 0., 3.4);
        s.gabled(WHITE, c, [3.35, 7.2]);
        s.ridged([104, 130, 92], [90., z, 10.6, 5.5], 3.4, 4.1);
        s.square_pane(DARK, Vec3::new(84.96, 1., z), Vec2::NEG_X, [1.4, 1.7]);
        s.square_pane(DARK, Vec3::new(84.96, 4., z), Vec2::NEG_X, [0.9, 1.2]);
    }
}

fn horse(s: &mut Site, p: Vec2, turn: f32) {
    if !s.near() {
        return;
    }
    let c = [142, 98, 66];
    s.placed(p, turn, |s| {
        s.block(c, [0., 0., 1.7, 0.6], 1.3, 1.95);
        for (x, z) in [(-0.65, -0.18), (0.65, -0.18), (-0.65, 0.18), (0.65, 0.18)] {
            s.block(c, [x, z, 0.18, 0.18], 0.5, 1.35);
        }
        s.beam(c, Vec3::new(0.75, 1.8, 0.), Vec3::new(1.2, 2.5, 0.), 0.32);
        s.beam(c, Vec3::new(1.1, 2.45, 0.), Vec3::new(1.6, 2.2, 0.), 0.24);
    });
}
