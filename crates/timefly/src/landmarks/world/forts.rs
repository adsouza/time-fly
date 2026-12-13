//! Earthworks and masonry. Perimeters follow the plan, including the re-entrant corners.
use super::*;

fn circuit(s: &mut Site, c: Colour, ring: &[Vec2], lo: f32, hi: f32, width: f32) {
    for (&a, &b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
        castles::segment(&mut s.m, c, a, b, lo, hi, width);
        if s.full() {
            castles::segment(&mut s.m, PALE, a, b, hi, hi + 0.6, width * 0.44);
        }
    }
}

pub(super) fn goryokaku(s: &mut Site) {
    // Each projecting point has two flanks and a recessed curtain.
    let star = |r: f32| {
        (0..25)
            .map(|i| {
                let bearing = i / 5;
                let (turn, scale) = [
                    (0., 1.),
                    (0.19, 0.78),
                    (0.16, 0.64),
                    (0.84, 0.64),
                    (0.81, 0.78),
                ][i % 5];
                Vec2::from_angle(TAU * (bearing as f32 + turn) / 5.) * r * scale
            })
            .collect::<Vec<_>>()
    };
    s.polygon(WATER, &star(278.), 0., 0.65);
    s.polygon(GRASS, &star(224.), 0.5, 1.5);
    circuit(s, STONE, &star(221.), 0.6, 6., 9.);
    circuit(s, GRASS, &star(209.), 1.4, 6.4, 13.);
    for i in [0., 2., 3.] {
        let d = Vec2::from_angle((i + 0.5) * TAU / 5.);
        castles::segment(&mut s.m, BRICK, d * 109., d * 175., 1.6, 3., 7.);
        if s.near() {
            for j in 0..9 {
                let p = d * (112. + j as f32 * 7.);
                s.block(DARK, [p.x, p.y, 1.6, 1.6], 0.5, 3.4);
            }
        }
    }
    if s.near() {
        for i in 0..5 {
            let d = radial(i, 5);
            castles::segment(&mut s.m, PALE, d * 34., d * 167., 1.48, 1.64, 5.);
            if s.full() {
                for j in 0..18 {
                    let p = d * (60. + j as f32 * 6.) + d.perp() * 9.;
                    super::super::parts::lathe(
                        s.m.part([74, 112, 62]),
                        p,
                        &[(2., 1.6), (3.8, 5.), (0., 9.)],
                        7,
                        0.,
                    );
                }
            }
        }
    }
    if s.phase != Some("park") {
        for [x, z, l, w] in [
            [0., 0., 53., 24.],
            [-15., 21., 20., 21.],
            [18., -19., 17., 17.],
        ] {
            s.block(PALE, [x, z, l, w], 1.4, 6.);
            s.taper(TILE, [x, z, l + 4., w + 4.], 6., 11., [l - 11., 1.]);
        }
        s.turn(
            WHITE,
            [8., 0.],
            &[(3., 9.), (3., 15.), (4., 15.1), (0., 17.)],
        );
        if s.phase == Some("office") {
            s.block(BRICK, [-15., -34., 31., 12.], 1.5, 7.);
        }
    }
}
pub(super) fn citadelle_laferriere(s: &mut Site) {
    let outer = [
        [-84., 0.],
        [-28., -39.],
        [49., -34.],
        [78., -10.],
        [58., 39.],
        [-29., 44.],
    ]
    .map(Vec2::from);
    s.polygon([117, 103, 83], &outer, 0., 8.);
    circuit(s, STONE, &outer, 7., 24., 9.);
    let prow = [
        [-85., 0.],
        [-28., -39.],
        [-18., -22.],
        [-20., 30.],
        [-29., 44.],
    ]
    .map(Vec2::from);
    s.polygon([158, 132, 102], &prow, 6., 39.);
    s.turn(
        STONE,
        [56., -22.],
        &[(19., 0.), (16., 28.), (17., 29.), (17., 32.)],
    );
    s.block(PALE, [15., -21., 61., 15.], 8., 32.);
    s.taper(RED, [15., -21., 63., 17.], 32., 37., [49., 1.]);
    s.block(STONE, [7., 28., 47., 14.], 8., 19.);
    if s.near() {
        for i in 0..s.steps(13, 7, 0) {
            let t = (i as f32 + 0.5) / s.steps(13, 7, 1) as f32;
            for sign in [-1., 1.] {
                let p = outer[0].lerp(if sign < 0. { outer[1] } else { outer[5] }, t);
                for y in [17., 25., 33.] {
                    s.block(DARK, [p.x, p.y, 1.6, 2.], y, y + 2.);
                }
            }
        }
    }
}
