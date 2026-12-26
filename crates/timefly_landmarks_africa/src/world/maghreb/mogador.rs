//! The harbour fort of Essaouira: two arms of rampart at a right angle, guns along the seaward one,
//! a round bastion at the corner and a square tower over the way in. The sultan who had it built in
//! the 1760s wanted a port he could see from a long way off.
//!
//! `+x` is east, `+z` south.
use super::*;

const ROCKY: Colour = [198, 164, 118];
const ROCKY_DARK: Colour = [164, 134, 98];
const BRONZE: Colour = [70, 86, 78];
const TOP: f32 = 7.4;
/// The ramparts' outline from the map: the short arm, the round corner, and the long one.
const LINE: [[f32; 2]; 26] = [
    [-42., -46.],
    [-54., -52.],
    [-60., -40.],
    [-64., -32.],
    [-90., 22.],
    [-96., 25.],
    [-99., 30.],
    [-100., 35.],
    [-99., 41.],
    [-95., 45.],
    [-91., 46.],
    [-85., 45.],
    [-81., 42.],
    [-79., 39.],
    [-78., 35.],
    [-78., 28.],
    [-48., -34.],
    [-43., -35.],
    [-19., -22.],
    [-14., -20.],
    [7., -8.],
    [45., 10.],
    [49., 3.],
    [12., -18.],
    [1., -24.],
    [-15., -32.],
];

pub(super) fn fort(s: &mut Site) {
    let now = s.phase == Some("now");
    let line = LINE.map(Vec2::from);
    s.polygon(ROCKY, &line, 0., TOP);
    s.polygon(
        ROCKY_DARK,
        &line.map(|p| p + (p - Vec2::new(-30., 0.)).normalize_or_zero() * 0.9),
        0.,
        2.4,
    );
    each_side(&line, |a, b, out| {
        parapet(s, [a - out * 0.4, b - out * 0.4]);
    });
    // Guns look out to sea from the long arm and the corner.
    for i in 0..s.steps(12, 8, 0) {
        let t = i as f32 / 12.;
        let p = Vec2::new(-46., -29.).lerp(Vec2::new(-80., 26.), t);
        gun(s, p + Vec2::new(-8.6, -3.4), Vec2::new(-0.9, -0.44));
    }
    for i in 0..s.steps(6, 4, 0) {
        let way = Vec2::from_angle(0.7 + 0.62 * i as f32);
        gun(s, Vec2::new(-89., 35.) + way * 7.6, way);
    }
    // The quay in the crook.
    let quay = [
        [-79., 39.],
        [-45., -34.],
        [-14., -20.],
        [45., 10.],
        [60., 20.],
        [60., 50.],
        [-70., 50.],
    ];
    s.polygon(FLAGS, &quay.map(Vec2::from), 0., LOW);
    tower(s);
    gate(s);
    if now {
        boats(s);
    }
}

fn parapet(s: &mut Site, [a, b]: [Vec2; 2]) {
    let way = b - a;
    let long = way.length();
    s.placed(0.5 * (a + b), way.to_angle(), |s| {
        if !s.near() || long < 7. {
            s.block(ROCKY, [0., 0., long, 0.8], TOP, TOP + 1.2);
            return;
        }
        let n = (long / 3.6) as usize;
        for i in 0..n {
            let u = long * ((i as f32 + 0.5) / n as f32 - 0.5);
            s.block(ROCKY, [u, 0., 0.7 * long / n as f32, 0.8], TOP, TOP + 1.3);
        }
    });
}

fn gun(s: &mut Site, p: Vec2, way: Vec2) {
    let y = TOP + 0.8;
    s.beam(
        BRONZE,
        point(p - way * 1.3, y),
        point(p + way * 1.3, y + 0.08),
        0.22,
    );
    s.block(
        TIMBER,
        [p.x - way.x * 0.6, p.y - way.y * 0.6, 1., 1.],
        TOP,
        TOP + 0.6,
    );
}

/// The square tower, a turret like a pepper pot at each corner.
fn tower(s: &mut Site) {
    let at = Vec2::new(-10., -27.);
    s.placed(at, 0.49, |s| {
        s.block(ROCKY, [0., 0., 9.4, 9.4], 0., 15.4);
        s.block(ROCKY_DARK, [0., 0., 9.8, 9.8], 14.2, 14.8);
        s.teeth(ROCKY, [0., 0., 9.4, 9.4], 15.4, 1.7);
        for [x, z] in [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]] {
            let q = Vec2::new(x, z) * 4.5;
            s.post(
                ROCKY,
                q,
                &[(0.3, 12.6), (1., 13.8), (1., 17.), (0., 18.6)],
                s.steps(9, 6, 4),
            );
        }
        for out in WAYS {
            s.panel(NIGHT, out * 4.7, out, [0.9, 1.7], 10.4);
        }
    });
}

/// The Porte de la Marine, with a gable like a temple's.
fn gate(s: &mut Site) {
    s.placed(Vec2::new(62., 14.), 0.47, |s| {
        s.block(ROCKY, [-12., 0., 13., 11.], 0., 8.4);
        s.block(ROCKY, [12., 0., 13., 11.], 0., 8.4);
        s.bay(ROCKY, Vec2::ZERO, 0., [4.6, 6., 9.6], [6.4, 11.], false);
        let gable = [Vec2::new(-5.6, 0.), Vec2::new(5.6, 0.), Vec2::new(0., 2.8)];
        for z in [-1., 1.] {
            for x in [-3.9, 3.9] {
                s.post(
                    ROCKY_DARK,
                    Vec2::new(x, z * 5.7),
                    &[(0.5, 0.), (0.44, 7.6)],
                    s.steps(8, 6, 4),
                );
            }
            s.block(ROCKY_DARK, [0., z * 5.6, 11.4, 0.8], 7.6, 8.4);
            s.relief(ROCKY, Vec3::new(0., 9.6, z * 5.1), Vec2::Y * z, &gable, 0.5);
        }
        s.taper(ROCKY, [0., 0., 11.2, 10.4], 9.6, 12.3, [0.4, 10.4]);
        for x in [-17., 17.] {
            s.post(
                ROCKY,
                Vec2::new(x, 4.),
                &[(1.3, 0.), (1.2, 10.), (0., 12.2)],
                s.steps(10, 7, 5),
            );
        }
    });
}

/// The fishermen's boats, all of them the same blue, along the quay in the crook of the fort.
fn boats(s: &mut Site) {
    for i in 0..s.steps(18, 12, 6) {
        let row = i % 2;
        let p = Vec2::new(-46., -18.).lerp(Vec2::new(24., 22.), (i / 2) as f32 / 9.)
            + Vec2::new(-1.6, 6.4) * row as f32;
        s.placed(p, 2.05 + 0.2 * spread(i * 3), |s| {
            s.taper(BLUE, [0., 0., 3.8, 1.2], LOW, LOW + 0.9, [5., 1.8]);
            s.block([224, 220, 206], [0., 0., 4.6, 1.5], LOW + 0.9, LOW + 1.);
        });
    }
}
