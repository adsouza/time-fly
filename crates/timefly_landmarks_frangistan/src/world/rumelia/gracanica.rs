//! Gračanica, King Milutin's last church: brick and stone in stripes, piled up step by step to five
//! domes, the middle one high over the other four.
//!
//! `+x` is the altar's end, `+z` the south side.
use super::*;

const SAND: Colour = [214, 184, 142];
const BRICKS: Colour = [184, 100, 74];
const LEADEN: Colour = [120, 132, 134];

pub(super) fn church(s: &mut Site) {
    let porch = s.phase != Some("milutin");
    s.block(GRASS, [0., 0., 52., 40.], 0., LOW);
    s.block(FLAGS, [0., 0., 34., 19.], 0., LOW + 0.1);
    let x = 3.6;
    s.with_finish(Finish::Stone, |s| {
        s.block(SAND, [x, 0., 17., 12.8], 0., 7.);
        apse(s, SAND, LEADEN, Vec2::new(x + 8.5, 0.), [2.3, 6.4]);
        for z in [-4.2, 4.2] {
            apse(s, SAND, LEADEN, Vec2::new(x + 8.5, z), [1.4, 5.2]);
        }
    });
    let mid = Vec2::new(x + 0.6, 0.);
    s.taper(LEADEN, [x, 0., 17.8, 13.6], 7., 7.9, [15., 10.6]);
    // Two crosses of vaults, a higher one within a lower.
    vaults(s, mid, [15.6, 12.4, 4.6], 7.2, 3.);
    vaults(s, mid, [10.8, 10., 4.2], 10., 3.4);
    s.block(SAND, [mid.x, 0., 5., 5.], 10., 16.4);
    s.taper(LEADEN, [mid.x, 0., 5.6, 5.6], 16.4, 17., [4., 4.]);
    lantern(s, SAND, LEADEN, mid, [2.1, 16.6, 21.8, 24.2]);
    cross(s, mid, 24.1, 1.4);
    for [u, z] in [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]] {
        let p = mid + Vec2::new(5.2 * u, 4. * z);
        s.block(SAND, [p.x, p.y, 3.3, 3.3], 7.2, 10.4);
        lantern(s, SAND, LEADEN, p, [1.36, 10.2, 14.2, 15.9]);
        cross(s, p, 15.8, 0.9);
    }
    stripes(s, [x, 17., 12.8], 7.);
    lights(s, x);
    if porch {
        narthex(s, x - 8.5);
    } else {
        s.panel(
            BEAM,
            Vec2::new(x - 8.5, 0.),
            Vec2::NEG_X,
            [1.7, 3.],
            LOW + 0.1,
        );
    }
}

/// Four arms under round roofs, `[length, width, arm]`, with an arch at the end of each.
fn vaults(s: &mut Site, p: Vec2, [l, w, arm]: [f32; 3], lo: f32, h: f32) {
    for (turn, long) in [(0., l), (0.5 * PI, w)] {
        s.placed(p, turn, |s| {
            let half = 0.5 * arm;
            s.block(SAND, [0., 0., long, arm], lo, lo + h - half + 0.2);
            let n = s.steps(8, 5, 3);
            let line: Vec<_> = (0..=n)
                .map(|i| Vec2::from_angle(PI * i as f32 / n as f32) * half)
                .collect();
            let rise = point(Vec2::ZERO, lo + h - half);
            s.pierced(SAND, rise, Vec2::Y, &line, long - 0.1);
            let roof: Vec<_> = line.iter().map(|p| *p * 1.08).collect();
            s.pierced(LEADEN, rise + Vec3::Y * 0.06, Vec2::Y, &roof, long - 0.5);
            s.m.collide(
                rise + Vec3::Y * 0.4 * half,
                Vec3::new(long, 0.8 * half, 1.4 * half),
            );
            if s.near() {
                for side in [-1., 1.] {
                    let at = Vec2::new(0.5 * long * side, 0.);
                    s.panel(BRICKS, at, Vec2::X * side, [0.7 * arm, h - 0.4], lo + 0.1);
                    let at = at + Vec2::X * 0.08 * side;
                    s.panel(NIGHT, at, Vec2::X * side, [0.3 * arm, h - 1.], lo + 0.2);
                }
            }
        });
    }
}

/// Bricks between the stones.
fn stripes(s: &mut Site, [x, l, w]: [f32; 3], top: f32) {
    if !s.near() {
        return;
    }
    let n = s.steps(9, 5, 0);
    for i in 0..n {
        let y = 1.2 + (top - 1.6) * i as f32 / n as f32;
        s.block(BRICKS, [x, 0., l + 0.08, w + 0.08], y, y + 0.2);
    }
}

fn lights(s: &mut Site, x: f32) {
    if !s.near() {
        return;
    }
    for z in [-1., 1.] {
        for u in [-6., -2.6, 0.8, 4.2, 7.] {
            s.panel(
                NIGHT,
                Vec2::new(x + u, 6.46 * z),
                Vec2::Y * z,
                [0.8, 2.6],
                3.,
            );
        }
    }
    s.panel(NIGHT, Vec2::new(x + 10.8, 0.), Vec2::X, [0.9, 2.4], 2.8);
}

/// The outer porch, once open and then walled up, with wide round arches.
fn narthex(s: &mut Site, end: f32) {
    let l = 9.4;
    let x = end - 0.5 * l;
    s.block(SAND, [x, 0., l, 12.8], 0., 6.4);
    s.taper(LEADEN, [x, 0., l + 0.6, 13.6], 6.4, 8., [l - 1., 6.]);
    lantern(s, SAND, LEADEN, Vec2::new(x, 0.), [1.7, 7.4, 9.4, 11.]);
    stripes(s, [x, l, 12.8], 6.4);
    if !s.near() {
        return;
    }
    for z in [-1., 1.] {
        for u in [-2.2, 2.2] {
            s.panel(
                BRICKS,
                Vec2::new(x + u, 6.46 * z),
                Vec2::Y * z,
                [3.4, 4.6],
                LOW,
            );
            s.panel(
                NIGHT,
                Vec2::new(x + u, 6.54 * z),
                Vec2::Y * z,
                [1.1, 2.4],
                2.,
            );
        }
    }
    let front = x - 0.5 * l - 0.06;
    for z in [-4., 4.] {
        s.panel(BRICKS, Vec2::new(front, z), Vec2::NEG_X, [3.2, 4.6], LOW);
        s.panel(
            NIGHT,
            Vec2::new(front - 0.08, z),
            Vec2::NEG_X,
            [1.1, 2.4],
            2.,
        );
    }
    s.panel(BEAM, Vec2::new(front, 0.), Vec2::NEG_X, [1.9, 3.2], LOW);
}
