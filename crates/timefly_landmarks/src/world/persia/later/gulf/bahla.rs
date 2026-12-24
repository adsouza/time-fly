//! Bahla Fort: a triangle of mud brick on a rock over the oasis, seat of the Banu Nebhan. The oldest
//! part, the citadel, stands tall in the south-east corner; two palaces of later rulers lean on the
//! long walls.
//!
//! `+x` is east, `+z` south. The outline follows the map.
use super::*;

const MUD: Colour = [190, 156, 116];
const MUD_OLD: Colour = [176, 142, 104];
const ROCK: Colour = [148, 122, 94];
/// The curtain wall, from the west corner round by the south.
const LINE: [[f32; 2]; 12] = [
    [-65., 22.],
    [-41., 42.],
    [1., 60.],
    [2., 69.],
    [35., 77.],
    [57., 26.],
    [54., 20.],
    [55., -12.],
    [51., -37.],
    [17., -46.],
    [-12., -28.],
    [-46., -3.],
];
/// Where the rock's top is.
const DECK: f32 = 6.;

pub(super) fn fort(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    let line = LINE.map(Vec2::from);
    let foot = line.map(|p| p * 1.09);
    s.polygon(DUST, &foot, 0., 1.4);
    s.polygon(ROCK, &line.map(|p| p * 1.045), 0., 3.6);
    s.polygon(ROCK, &line, 0., DECK);
    let ruined = stage == "ruin";
    let c = if ruined { MUD_OLD } else { MUD };
    if ruined {
        let mut k = 0;
        each_side(&line, |a, b, _| {
            k += 1;
            worn_wall(s, c, [a, b], 2.2, [DECK + 1.5, DECK + 7.], k);
        });
    } else {
        each_side(&line, |a, b, _| {
            rampart(s, c, [a, b], [2., DECK + 7.], 2.4, 0.9);
        });
    }
    for (i, [x, z, r, h]) in [
        [-41., 45., 4., 17.],
        [-65., 20., 3.4, 15.],
        [51., -36., 5., 18.],
        [17., -45., 3.6, 16.],
    ]
    .into_iter()
    .enumerate()
    {
        let h = if ruined { 0.6 * h + 3. * spread(i) } else { h };
        drum(s, c, Vec2::new(x, z), r, [0., h]);
    }
    citadel(s, c, ruined);
    if stage != "citadel" {
        palaces(s, c, ruined);
    }
    for i in 0..s.steps(14, 8, 0) {
        let p = Vec2::new(
            -62. + 6. * i as f32 + 3. * spread(i),
            74. + 6. * spread(i * 3),
        );
        if p.x < 0. {
            palm(s, p, 0.3, 7. + 4. * spread(i * 5));
        }
    }
}

/// The qasabah: high blocks on the highest rock, with a tower at each outer corner.
fn citadel(s: &mut Site, c: Colour, ruined: bool) {
    let top = if ruined { 0.62 } else { 1. };
    s.placed(Vec2::new(28., 48.), -0.42, |s| {
        for (i, [x, z, l, w, h]) in [
            [0., 0., 34., 30., 13.],
            [-8., 4., 16., 18., 20.],
            [9., -5., 13., 15., 23.],
            [6., 9., 14., 10., 17.],
        ]
        .into_iter()
        .enumerate()
        {
            let hi = DECK + h * top + if ruined { 2. * spread(i * 3) } else { 0. };
            s.taper(c, [x, z, l, w], DECK - 1., hi, [0.96 * l, 0.96 * w]);
            if !ruined {
                s.teeth(c, [x, z, 0.96 * l, 0.96 * w], hi, 1.6);
            }
            slits(s, [x, z, l, w], [DECK + 3., hi - 2.]);
        }
        let hi = DECK + 25. * top;
        drum(s, c, Vec2::new(16., -13.), 5.2, [DECK - 1., hi]);
        drum(s, c, Vec2::new(-16., 13.), 4.4, [DECK - 1., 0.86 * hi]);
    });
}

/// Rows of small dark openings on the four sides of a block.
fn slits(s: &mut Site, [x, z, l, w]: [f32; 4], [lo, hi]: [f32; 2]) {
    if !s.full() {
        return;
    }
    for (out, long, deep) in [
        (Vec2::X, w, l),
        (Vec2::NEG_X, w, l),
        (Vec2::Y, l, w),
        (Vec2::NEG_Y, l, w),
    ] {
        let rows = ((hi - lo) / 3.6).max(1.) as usize;
        let n = (long / 3.4) as usize;
        for r in 0..rows {
            for i in 0..n {
                let u = 0.9 * long * ((i as f32 + 0.5) / n as f32 - 0.5);
                let p = Vec2::new(x, z) + out * 0.5 * deep + out.perp() * u;
                pane(s, NIGHT, point(p, lo + 3.6 * r as f32), out, [0.6, 1.1]);
            }
        }
    }
}

/// Bayt al-Hadith on the north-east side and Bayt al-Jabal on the north, with their courts.
fn palaces(s: &mut Site, c: Colour, ruined: bool) {
    let keep = if ruined { 0.6 } else { 1. };
    for [x, z, l, w, h, turn] in [
        [40., -20., 20., 24., 11., 0.05],
        [43., 2., 15., 18., 8., 0.],
        [0., -20., 34., 15., 10., -0.6],
        [-28., 2., 24., 12., 7., -0.72],
    ] {
        s.placed(Vec2::new(x, z), turn, |s| {
            let hi = DECK + h * keep;
            s.block(c, [0., 0., l, w], DECK - 0.5, hi);
            if !ruined {
                s.teeth(c, [0., 0., l, w], hi, 1.7);
            }
            slits(s, [0., 0., l, w], [DECK + 2.4, hi - 1.]);
        });
    }
    // The inner gate and low walls between the courts.
    for [a, b] in [
        [[-18., 26.], [12., 34.]],
        [[-18., 26.], [-24., 8.]],
        [[14., 6.], [36., 14.]],
    ] {
        let ends = [Vec2::from(a), Vec2::from(b)];
        if ruined {
            worn_wall(s, c, ends, 1., [DECK + 0.8, DECK + 3.], 77);
        } else {
            rampart(s, c, ends, [DECK - 0.4, DECK + 4.4], 1.2, 0.);
        }
    }
}
