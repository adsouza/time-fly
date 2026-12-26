//! The Shrine of the Báb on Mount Carmel. `+x` runs downhill, north by east, toward the bay.
use super::*;

const STONE: Colour = [226, 212, 182];
const CREAM: Colour = [238, 228, 204];
const ROSE: Colour = [196, 140, 124];
const PANE: Colour = [78, 98, 118];
const GRAVEL: Colour = [206, 150, 120];
/// Half the arcade's side; seven bays run along each.
const SIDE: f32 = 13.6;
const BAY: f32 = 2. * SIDE / 7.;
const CORNICE: f32 = 8.;
const DRUM: [f32; 2] = [17., 28.];

pub(super) fn shrine(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        rooms(s);
        if s.phase != Some("rooms") {
            arcade(s);
        }
        if matches!(s.phase, Some("dome" | "gardens")) {
            crown(s);
        }
    });
    garden(s, s.phase == Some("gardens"));
}

/// The first building: nine rooms in a square of plain stone.
fn rooms(s: &mut Site) {
    s.block(CREAM, [0., 0., 30., 30.], 0., 0.66);
    s.block(STONE, [0., 0., 18.6, 18.6], 0.66, 6.6);
    s.block(CREAM, [0., 0., 19.2, 19.2], 6.6, 7.);
    s.room(STONE, [0., 0., 18.6, 18.6], 0.4, [7., 7.7], [NONE; 4]);
    for out in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
        let at = point(out * 9.3, 0.7);
        s.lights(TIMBER, at, out, [3., 5.6], [1.5, 3.2]);
        s.lights(PANE, at + Vec3::Y * 1.1, out, [2., 5.6], [1.1, 2.1]);
    }
}

/// Twenty-eight columns of rose granite under pointed arches.
fn arcade(s: &mut Site) {
    let n = s.steps(12, 8, 5);
    for k in 0..4 {
        s.placed(Vec2::ZERO, 0.5 * PI * k as f32, |s| {
            for i in 0..7 {
                let x = -SIDE + BAY * i as f32;
                let line = [
                    (0.52, 0.66),
                    (0.42, 1.),
                    (0.36, 1.2),
                    (0.33, 4.4),
                    (0.56, 5.),
                ];
                s.post(ROSE, Vec2::new(x, SIDE), &line, n);
                let p = Vec2::new(x + 0.5 * BAY, SIDE);
                s.bay(CREAM, p, 5., [BAY - 0.8, 7., 7.6], [0.8, 0.8], true);
            }
            s.block(CREAM, [0., SIDE + 0.1, 2. * SIDE + 1.4, 1.2], 7.6, CORNICE);
            // The balustrade, with a green and gold panel in its middle.
            s.block(
                CREAM,
                [0., SIDE, 2. * SIDE + 0.6, 0.4],
                CORNICE,
                CORNICE + 0.25,
            );
            s.block(
                CREAM,
                [0., SIDE, 2. * SIDE + 0.6, 0.4],
                CORNICE + 0.95,
                CORNICE + 1.2,
            );
            for i in 0..s.steps(35, 15, 0) {
                let m = s.steps(35, 15, 2) as f32;
                let x = 2. * SIDE * ((i as f32 + 0.5) / m - 0.5);
                s.block(CREAM, [x, SIDE, 0.22, 0.26], CORNICE + 0.25, CORNICE + 0.95);
            }
            s.block(
                [60, 112, 92],
                [0., SIDE + 0.24, 3., 0.12],
                CORNICE + 0.1,
                CORNICE + 1.9,
            );
            s.block(
                GILT,
                [0., SIDE + 0.32, 1.2, 0.1],
                CORNICE + 0.5,
                CORNICE + 1.5,
            );
            s.taper(
                CREAM,
                [SIDE, SIDE, 0.9, 0.9],
                CORNICE,
                CORNICE + 2.6,
                [0.2, 0.2],
            );
        });
    }
    // The roof over the walk.
    s.block(STONE, [0., 0., 2. * SIDE, 2. * SIDE], 7.75, CORNICE - 0.05);
}

/// The octagon with its eight pinnacles, the drum of eighteen windows and the golden dome.
fn crown(s: &mut Site) {
    let eight = |r: f32| -> Vec<Vec2> {
        (0..8)
            .map(|i| Vec2::from_angle(0.25 * PI * (i as f32 + 0.5)) * r)
            .collect()
    };
    let lo = CORNICE - 0.05;
    s.polygon(STONE, &eight(9.4), lo, lo + 1.);
    s.polygon(CREAM, &eight(8.7), lo + 1., 15.4);
    s.polygon(CREAM, &eight(9.2), 15.4, 16.);
    for i in 0..8 {
        let out = Vec2::from_angle(0.25 * PI * i as f32);
        let face_at = out * (8.7 * (0.125 * PI).cos());
        s.lights(PANE, point(face_at, 10.4), out, [3., 2.], [1.1, 3.6]);
        let p = Vec2::from_angle(0.25 * PI * (i as f32 + 0.5)) * 8.7;
        let slim = [
            (0.5, 14.),
            (0.42, 17.4),
            (0.6, 17.6),
            (0.16, 19.6),
            (0., 21.),
        ];
        s.post(CREAM, p, &slim, s.steps(8, 6, 4));
        s.post(
            GILT,
            p,
            &[(0.17, 20.), (0.2, 20.5), (0., 21.6)],
            s.steps(6, 4, 3),
        );
        // An iron railing on the octagon's edge.
        let q = Vec2::from_angle(0.25 * PI * (i as f32 + 1.5)) * 8.7;
        s.beam(GILT, point(p, 16.9), point(q, 16.9), 0.06);
    }
    let [lo, hi] = DRUM;
    s.turn(
        CREAM,
        [0., 0.],
        &[(7., 16.), (7., lo), (6.3, lo), (6.3, hi - 0.8)],
    );
    for i in 0..18 {
        let out = radial(i, 18);
        if s.near() {
            s.lights(PANE, point(out * 6.27, 18.6), out, [1., 1.], [1., 6.6]);
        }
        let p = Vec2::from_angle(TAU * (i as f32 + 0.5) / 18.) * 6.35;
        s.post(CREAM, p, &[(0.2, lo), (0.18, 26.4)], s.steps(6, 4, 3));
    }
    s.turn(
        CREAM,
        [0., 0.],
        &[(6.9, hi - 0.8), (7.1, hi - 0.2), (6.7, hi)],
    );
    // The dome swells a little over its foot, and carries a lantern.
    let tiles: Vec<_> = (0..=s.steps(12, 8, 5))
        .map(|i| {
            let t = i as f32 / s.steps(12, 8, 5) as f32;
            let (sin, cos) = (0.5 * PI * t).sin_cos();
            (
                6.4 * cos.max(0.).powf(0.86) + 0.75 * (1. - t),
                hi + 8.3 * sin.powf(1.1),
            )
        })
        .collect();
    s.with_finish(Finish::Matte, |s| {
        s.turn(GILT, [0., 0.], &tiles);
        for i in 0..s.steps(24, 12, 0) {
            // Raised ribs, from the rim up to the lantern.
            let out = radial(i, s.steps(24, 12, 1));
            for w in tiles[..tiles.len() - 1].windows(2) {
                let (a, b) = (out * (w[0].0 + 0.02), out * (w[1].0 + 0.02));
                s.rod(GILT, point(a, w[0].1), point(b, w[1].1), 0.07);
            }
        }
    });
    let slim = [
        (0.95, 36.),
        (0.95, 36.7),
        (0.7, 36.8),
        (0.7, 38.),
        (0.95, 38.1),
        (0., 39.2),
    ];
    s.post(CREAM, Vec2::ZERO, &slim, s.steps(10, 8, 5));
    s.post(GILT, Vec2::ZERO, &[(0.2, 38.9), (0.24, 39.3), (0., 40.)], 6);
}

fn garden(s: &mut Site, terraces: bool) {
    // Paths of crushed tile round beds of lawn, clipped hedges and cypresses.
    s.block(GRAVEL, [0., 0., 58., 58.], 0., 0.6);
    for (x, z) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
        s.block(GRASS, [22.4 * x, 14.6 * z, 10., 23.], 0.55, 0.68);
        s.block(GRASS, [8. * x, 22.4 * z, 13., 10.], 0.55, 0.69);
        for (u, v) in [
            (18.4, 4.6),
            (18.4, 24.6),
            (26.4, 24.6),
            (2.6, 18.4),
            (26.4, 4.6),
        ] {
            let p = [u * x, v * z];
            let h = if terraces { 8.6 } else { 5.5 };
            s.roundel(LEAF, p, &[(0.5, 0.6), (0.95, 2.), (0.7, 0.7 * h), (0., h)]);
        }
        if terraces {
            s.block(LEAF, [22.4 * x, 14.6 * z, 6., 0.8], 0.6, 1.5);
            s.block(LEAF, [22.4 * x, 14.6 * z, 0.8, 16.], 0.6, 1.52);
            s.roundel(
                [196, 62, 58],
                [22.4 * x, 14.6 * z],
                &[(2., 0.6), (1.7, 1.1), (0., 1.3)],
            );
        }
    }
    if terraces {
        // The stair and its two rills run on down the hill on the axis of the shrine.
        for side in [-1., 1.] {
            s.block(CREAM, [22.5, side * 2.4, 13., 0.5], 0.6, 1.3);
            s.block(WATER, [22.5, side * 1.7, 13., 0.7], 0.6, 0.72);
            s.roundel(
                CREAM,
                [28., side * 3.6],
                &[(0.5, 0.6), (0.3, 1.4), (0.8, 1.9), (0.9, 2.3)],
            );
        }
    }
}
