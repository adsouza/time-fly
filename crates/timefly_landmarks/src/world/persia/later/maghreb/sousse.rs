//! The ribat of Sousse: a small square fort where men prayed and kept watch for ships, with a round
//! tower from 821 to signal the next fort along the coast.
//!
//! `+x` is east, `+z` south, where the only gate is.
use super::*;

const SEASTONE: Colour = [206, 176, 130];
const SEASTONE_OLD: Colour = [180, 152, 114];
const PLASTERED: Colour = [222, 206, 176];
const HALF: f32 = 19.;
const ROOF_Y: f32 = 8.4;
const TOP: f32 = 11.;

pub(super) fn ribat(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    let worn = stage == "worn";
    let c = if worn { SEASTONE_OLD } else { SEASTONE };
    s.block(FLAGS, [0., 1.5, 48., 50.], 0., LOW);
    s.with_finish(Finish::Stone, |s| {
        // The walls, and two floors of cells against them.
        s.room(
            c,
            [0., 0., 38., 38.],
            1.4,
            [0., TOP - 1.],
            [[0.; 2], [0.; 2], [0.; 2], [3., 4.]],
        );
        cells(s, worn);
        towers(s, c, stage != "fort", worn);
        gate(s, c);
    });
    if !worn {
        for (i, out) in WAYS.into_iter().enumerate() {
            s.placed(out * (HALF - 0.5), facing(out), |s| merlons(s, c, 38., i));
        }
    }
}

/// Teeth with round heads.
fn merlons(s: &mut Site, c: Colour, long: f32, side: usize) {
    if !s.near() {
        s.block(c, [0., 0., long, 0.8], TOP - 1., TOP);
        return;
    }
    let n = 18;
    for i in 0..n {
        let x = long * ((i as f32 + 0.5) / n as f32 - 0.5);
        if side == 1 && x.abs() < 5. {
            continue;
        }
        s.block(c, [x, 0., 1.3, 0.7], TOP - 1., TOP + 0.3);
        s.taper(c, [x, 0., 1.3, 0.7], TOP + 0.3, TOP + 0.9, [0.5, 0.7]);
    }
}

fn cells(s: &mut Site, worn: bool) {
    let court = [0., -1., 20., 19.];
    let whole = [0., 0., 35.4, 35.4];
    ring(
        s,
        PLASTERED,
        whole,
        [0., -1., 25., 24.],
        [0., if worn { 6. } else { ROOF_Y }],
    );
    // The hall of prayer over the gate, and the walk before the cells.
    s.block(PLASTERED, [0., 13.6, 35.4, 8.], ROOF_Y - 1., ROOF_Y + 0.4);
    ring(s, PLASTERED, [0., -1., 25.2, 24.2], court, [4., 4.7]);
    if !s.near() {
        return;
    }
    for (i, out) in WAYS.into_iter().enumerate() {
        let (long, deep) = if i % 2 == 0 { (19., 20.) } else { (20., 19.) };
        s.placed(Vec2::new(0., -1.) + out * 0.5 * deep, facing(-out), |s| {
            for k in 0..5 {
                let gap = long / 5.;
                let u = gap * (k as f32 - 2.);
                s.bay(
                    PLASTERED,
                    Vec2::new(u, -0.4),
                    0.,
                    [gap - 1.2, 3.3, 4.2],
                    [1.2, 0.8],
                    false,
                );
            }
            for k in 0..6 {
                let u = 3.6 * (k as f32 - 2.5);
                s.panel(NIGHT, Vec2::new(u, -2.42), Vec2::Y, [0.9, 1.8], 5.);
                s.panel(NIGHT, Vec2::new(u, -2.42), Vec2::Y, [0.9, 1.9], LOW);
            }
        });
    }
    // Steps up to the walk.
    s.climb(
        FLAGS,
        Vec3::new(-8., 0.6, 7.6),
        Vec3::new(-2., 4.7, 7.6),
        1.6,
        0.,
    );
}

fn towers(s: &mut Site, c: Colour, tall: bool, worn: bool) {
    let n = s.steps(16, 10, 6);
    for [x, z] in [
        [-1., -1.],
        [0., -1.],
        [1., -1.],
        [-1., 0.],
        [1., 0.],
        [-1., 1.],
    ] {
        let p = Vec2::new(x, z) * HALF;
        let h = if worn { 9.4 } else { 12. };
        s.post(c, p, &[(2.9, 0.), (2.7, h - 0.8), (2.7, h)], n);
        if !worn {
            for k in 0..s.steps(6, 4, 0) {
                let q = p + radial(k, 6) * 2.3;
                s.block(c, [q.x, q.y, 0.9, 0.9], h, h + 0.9);
            }
        }
    }
    let p = Vec2::new(HALF, HALF);
    s.block(c, [p.x, p.y, 7.6, 7.6], 0., 12.6);
    if !tall {
        s.teeth(c, [p.x, p.y, 7.6, 7.6], 12.6, 1.8);
        return;
    }
    s.post(
        c,
        p,
        &[(2.6, 12.6), (2.25, 25.), (2.55, 25.2), (2.55, 26.6)],
        n,
    );
    s.post(c, p, &[(1.1, 26.6), (1.1, 28.4)], s.steps(10, 7, 5));
    s.cupola(PLASTERED, p, 28.4, 1.2, 1.1);
    s.panel(NIGHT, p + Vec2::NEG_X * 2.5, Vec2::NEG_X, [0.8, 1.8], 12.7);
    for y in [15.5, 19., 22.4] {
        s.panel(NIGHT, p + Vec2::Y * 2.4, Vec2::Y, [0.34, 0.9], y);
    }
}

/// The gate stands out from the wall, a little dome over the room above it.
fn gate(s: &mut Site, c: Colour) {
    let z = HALF + 1.6;
    s.bay(c, Vec2::new(0., z), 0., [3., 4., 10.6], [6., 5.6], false);
    s.panel(NIGHT, Vec2::new(0., HALF - 3.), Vec2::Y, [2.8, 3.8], 0.6);
    for x in [-2.1, 2.1] {
        s.post(
            [214, 208, 196],
            Vec2::new(x, z + 3.),
            &[(0.3, 0.), (0.26, 3.6), (0.42, 4.)],
            s.steps(9, 6, 4),
        );
    }
    s.block(c, [0., z - 1.6, 7.2, 7.2], 10.6, 12.);
    s.cupola(PLASTERED, Vec2::new(0., z - 1.8), 12., 2.5, 2.2);
}
