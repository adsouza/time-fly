//! Rabat-i Malik, the king's inn on the dry steppe between Bukhara and Samarkand, 1079: a wall 12 m
//! high like a row of organ pipes, a tall carved gate, and a round hall inside. Two centuries of
//! people taking its bricks, a road and an earthquake left only the gate.
//!
//! `+z` looks south, out of the gate.
use super::*;

const HALF: f32 = 43.;
const FRONT: f32 = 12.;
const REST: f32 = 7.4;

pub(super) fn inn(s: &mut Site) {
    let stage = s.phase.unwrap_or("gate");
    s.block(LOESS, [0., 0., 98., 98.], 0., LOW);
    s.with_finish(Finish::Brick, |s| match stage {
        "new" => {
            organ_wall(s, true);
            rooms(s);
        }
        "robbed" => {
            organ_wall(s, false);
            remains(s, [1., 5.4]);
        }
        _ => remains(s, [0.8, 1.3]),
    });
    s.with_finish(Finish::Brick, gate);
}

/// The gate: an arch in a frame of eight-pointed stars.
fn gate(s: &mut Site) {
    let z = HALF + 1.;
    s.bay(
        BUFF,
        Vec2::new(0., z),
        0.,
        [5.8, 9.6, 15.],
        [6.2, 2.8],
        true,
    );
    if !s.near() {
        return;
    }
    let y = |k: usize| 1.6 + 1.62 * k as f32;
    for side in [-1., 1.] {
        for k in 0..8 {
            let p = Vec3::new(side * 5., y(k), z + 1.4);
            star(s, p, 0.72);
        }
    }
    for k in 0..7 {
        star(s, Vec3::new(1.66 * (k as f32 - 3.), 13.4, z + 1.4), 0.72);
    }
    for (x, l) in [(-3.6, 0.3), (3.6, 0.3), (-5.94, 0.24), (5.94, 0.24)] {
        s.block(CREAM, [x, z + 1.45, l, 0.2], LOW, 12.4);
    }
    s.block(CREAM, [0., z + 1.45, 12., 0.2], 12.3, 12.6);
    s.block(CREAM, [0., z + 1.45, 12., 0.2], 14.3, 14.6);
}

/// A flat star of eight points on the wall.
fn star(s: &mut Site, p: Vec3, r: f32) {
    let line: Vec<_> = (0..16)
        .map(|i| radial(i, 16) * r * if i % 2 == 0 { 1. } else { 0.72 })
        .collect();
    s.relief(FIRED, p, Vec2::Y, &line, 0.1);
}

/// The front, half round pillars joined by little arches at the top, and a tower at each end.
fn organ_wall(s: &mut Site, new: bool) {
    for side in [-1., 1.] {
        let (from, to) = (6.4, HALF - 2.);
        s.block(
            BUFF,
            [side * 0.5 * (from + to), HALF - 0.6, to - from, 2.4],
            0.,
            FRONT,
        );
        let n = s.steps(12, 12, 6);
        let gap = (to - from) / n as f32;
        for i in 0..n {
            let x = side * (from + (i as f32 + 0.5) * gap);
            let p = Vec2::new(x, HALF + 0.5);
            s.post(
                BUFF,
                p,
                &[(0.42 * gap, 0.), (0.42 * gap, FRONT - 1.6)],
                s.steps(10, 6, 4),
            );
        }
        s.block(
            FIRED,
            [side * 0.5 * (from + to), HALF + 0.7, to - from, 2.2],
            FRONT - 1.6,
            FRONT,
        );
        let p = Vec2::new(side * HALF, HALF);
        // One of the two towers fell in 1875; the traveller of 1841 still saw both.
        let h = if new || side < 0. { 18. } else { 13. };
        banded(
            s,
            [BUFF, FIRED],
            p,
            [(4., 0.), (3., h - 2.)],
            8,
            s.steps(18, 12, 8),
        );
        let cap = if new { 3.4 } else { 2.4 };
        s.post(BUFF, p, &[(cap, h - 2.), (cap, h)], s.steps(18, 12, 8));
    }
}

/// The inn behind: rooms round a small court, stables on each side, a round hall at the back.
fn rooms(s: &mut Site) {
    for side in [-1., 1.] {
        s.block(
            BUFF,
            [side * (HALF - 1.), 0., 2., 2. * HALF - 2.],
            0.,
            REST + 1.,
        );
        let p = Vec2::new(side * HALF, -HALF);
        s.post(BUFF, p, &[(3.4, 0.), (3., REST + 3.)], s.steps(16, 10, 6));
        // Stables with a vault over each bay.
        for i in 0..s.steps(9, 9, 3) {
            let n = s.steps(9, 9, 3) as f32;
            let z = -38. + 76. * (i as f32 + 0.5) / n;
            s.taper(
                ADOBE,
                [side * 32., z, 18., 76. / n],
                0.,
                REST,
                [17., 76. / n - 0.6],
            );
        }
    }
    s.block(BUFF, [0., 1. - HALF, 2. * HALF - 2., 2.], 0., REST + 1.);
    let court = [0., 22., 22.5, 22.5];
    s.slab_round(BUFF, [0., 19., 42., 42.], &[court], 0., REST);
    s.block(FLAGS, court, 0., LOW + 0.1);
    for out in [Vec2::X, Vec2::NEG_X] {
        let x = -out.x * 11.25;
        let ends = [12., 32.].map(|z| Vec2::new(x, z));
        s.blind(NIGHT, ends, out, 5, [LOW, 2.8, 4.6]);
    }
    let ends = [-10., 10.].map(|x| Vec2::new(x, 10.75));
    s.blind(NIGHT, ends, Vec2::Y, 5, [LOW, 2.8, 4.6]);
    s.cupolas(WORN, [0., 19., 41., 41.], REST - 0.1, 4.8, |p| {
        (p - Vec2::new(0., 22.)).abs().max_element() < 12.6
    });
    // The round hall, a dome on eight pillars with a ring of small ones round it.
    let p = Vec2::new(0., -20.);
    s.block(BUFF, [p.x, p.y, 38., 34.], 0., REST);
    s.post(BUFF, p, &[(10.4, REST), (10., 11.)], s.steps(16, 8, 8));
    s.onion(FIRED, p, 11., [9.6, 7.4], 0.);
    for i in 0..8 {
        let q = p + radial(2 * i + 1, 16) * 14.6;
        s.cupola(WORN, q, REST - 0.1, 2.3, 2.1);
    }
}

/// Lines of brick in the ground, and more of them where the walls were thick.
fn remains(s: &mut Site, high: [f32; 2]) {
    for (i, side) in [-1., 1.].into_iter().enumerate() {
        stub(
            s,
            WORN,
            [side * (HALF - 1.), -2., 2.2, 82.],
            high,
            i * 7 + 1,
        );
        stub(s, WORN, [side * 21., 8., 1.6, 64.], high, i * 7 + 3);
        if high[1] < 2. {
            stub(
                s,
                WORN,
                [side * 24.5, HALF - 0.6, 36., 2.4],
                high,
                i * 7 + 5,
            );
        }
    }
    stub(s, WORN, [0., 1. - HALF, 84., 2.2], high, 19);
    stub(s, WORN, [0., 10., 42., 1.6], high, 23);
    stub(s, WORN, [0., 33.6, 40., 1.4], [0.8, 1.2], 29);
    let n = s.steps(8, 8, 4);
    for i in 0..n {
        let q = Vec2::new(0., -18.) + radial(2 * i + 1, 2 * n) * 10.;
        s.block(
            WORN,
            [q.x, q.y, 2.6, 2.6],
            0.,
            high[0] + (high[1] - high[0]) * spread(i * 3),
        );
    }
}
