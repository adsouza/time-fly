//! Cinema Impero, on Asmara's main street: dark red, with forty-five round lights in three columns
//! and its name in letters that stand one over another. It opened in 1937 and still shows films.
//!
//! `+z` is the front, to the south.
use super::*;

const RED: Colour = [148, 62, 50];
const DEEP: Colour = [116, 46, 40];
const TRIM: Colour = [226, 206, 172];
const LIGHT: Colour = [250, 236, 190];
const HALL: Colour = [204, 176, 136];
const BRASS: Colour = [196, 164, 92];

const L: f32 = 20.4;
const D: f32 = 45.;
const FRONT: f32 = 0.5 * D;
const HIGH: f32 = 16.;

/// The letters of the name, on a grid three wide and five high, row by row from the top.
const NAME: [[u8; 5]; 12] = [
    [7, 4, 4, 4, 7],
    [2, 2, 2, 2, 2],
    [6, 5, 5, 5, 5],
    [7, 4, 6, 4, 7],
    [5, 7, 7, 5, 5],
    [2, 5, 7, 5, 5],
    [2, 2, 2, 2, 2],
    [5, 7, 7, 5, 5],
    [6, 5, 6, 4, 4],
    [7, 4, 6, 4, 7],
    [6, 5, 6, 5, 5],
    [2, 5, 5, 5, 2],
];

pub(super) fn cinema(s: &mut Site) {
    s.with_finish(Finish::Plaster, |s| {
        // The hall behind is a plain long box.
        s.block(HALL, [0., -4., L, D - 8.], 0., 12.6);
        s.taper([150, 112, 88], [0., -4., L, D - 8.], 12.6, 14.4, [L, 0.4]);
        s.block(RED, [0., FRONT - 4., L, 8.], 4.4, HIGH);
        s.block(TRIM, [0., FRONT - 4., L + 0.3, 8.3], HIGH, HIGH + 0.4);
        entrance(s);
        tower(s);
        for (x, far) in [(-7.6, 1), (-5.3, 2), (7.6, 3)] {
            lights(s, x, far);
        }
        flats(s);
    });
}

/// Steps, five pairs of doors with round handles, and a long canopy over the pavement.
fn entrance(s: &mut Site) {
    s.block(DEEP, [0., FRONT - 5., L, 6.], 0., 4.4);
    for x in [-9.6, 9.6] {
        s.block(DEEP, [x, FRONT - 1., 1.2, 2.], 0., 4.4);
    }
    for i in 0..3 {
        let z = FRONT - 1.7 + 0.4 * i as f32;
        s.block(TRIM, [0., z, 17.6, 0.5], 0., LOW + 0.45 - 0.15 * i as f32);
    }
    s.block(TRIM, [0., FRONT + 0.6, L, 3.2], 4.1, 4.6);
    for i in 0..5 {
        let x = 3.5 * (i as f32 - 2.);
        pane(
            s,
            DARK,
            Vec3::new(x, 2.5, FRONT - 1.98),
            Vec2::Y,
            [2.7, 2.8],
        );
        if s.near() {
            s.block(BRASS, [x, FRONT - 1.94, 0.1, 0.1], 1.2, 3.9);
            let n = s.steps(12, 8, 4);
            for k in 0..n {
                let on = |k: usize| {
                    let r = radial(k, n) * 0.55;
                    Vec3::new(x + r.x, 2.4 + r.y, FRONT - 1.86)
                };
                s.rod(BRASS, on(k), on(k + 1), 0.05);
            }
        }
    }
}

/// The name on its fin, with a letter for each of the three-by-five squares.
fn tower(s: &mut Site) {
    let x = 1.;
    s.block(DEEP, [x, FRONT + 0.2, 3.2, 0.9], 4.6, HIGH + 1.4);
    for side in [-1., 1.] {
        s.block(
            TRIM,
            [x + 1.7 * side, FRONT + 0.2, 0.2, 1.],
            4.6,
            HIGH + 1.6,
        );
    }
    let step = 0.98;
    for (i, letter) in NAME.iter().enumerate() {
        let top = HIGH + 0.9 - step * i as f32 - if i > 5 { 0.35 } else { 0. };
        if !s.near() {
            if i % 2 == 0 {
                s.block(LIGHT, [x, FRONT + 0.68, 0.7, 0.1], top - 0.7, top);
            }
            continue;
        }
        for (r, &row) in letter.iter().enumerate() {
            for c in 0..3 {
                if row & (4 >> c) != 0 {
                    let at = [x + 0.24 * (c as f32 - 1.), FRONT + 0.7, 0.24, 0.12];
                    s.block(
                        LIGHT,
                        at,
                        top - 0.16 * (r + 1) as f32,
                        top - 0.16 * r as f32,
                    );
                }
            }
        }
    }
}

/// Fifteen round lamps, one over another.
fn lights(s: &mut Site, x: f32, _seed: usize) {
    s.block(DEEP, [x, FRONT + 0.05, 1.3, 0.2], 5., HIGH - 0.4);
    if !s.near() {
        s.block(LIGHT, [x, FRONT + 0.1, 0.5, 0.2], 5.4, HIGH - 0.8);
        return;
    }
    let n = s.steps(10, 6, 4);
    for k in 0..15 {
        let at = Vec3::new(x, 5.5 + 0.7 * k as f32, FRONT + 0.14);
        let line: Vec<Vec2> = (0..n).map(|j| radial(j, n) * 0.24).collect();
        s.relief(LIGHT, at, Vec2::Y, &line, 0.12);
    }
}

/// Windows of the offices beside the lamps, and along the hall.
fn flats(s: &mut Site) {
    for y in [6.4, 9.6, 12.8] {
        for x in [-2.9, 4.6] {
            pane(
                s,
                DARK,
                Vec3::new(x, y + 0.7, FRONT + 0.02),
                Vec2::Y,
                [1.5, 1.6],
            );
        }
        for side in [-1., 1.] {
            for z in [FRONT - 2.4, FRONT - 5.4] {
                pane(
                    s,
                    DARK,
                    Vec3::new(side * (0.5 * L + 0.02), y + 0.7, z),
                    Vec2::new(side, 0.),
                    [1.4, 1.5],
                );
            }
        }
    }
    for i in 0..6 {
        for side in [-1., 1.] {
            let p = Vec2::new(side * 0.5 * L, -20. + 5.6 * i as f32);
            s.block(TRIM, [p.x, p.y, 0.5, 0.7], 0., 12.4);
        }
    }
}
