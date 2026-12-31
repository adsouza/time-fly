//! A street in São Luís where the houses have got bathroom tiles on the outside. It keeps the rain off, and
//! it rains here like somebody's emptying something.
use super::*;

const FACES: [[Colour; 2]; 6] = [
    [[92, 134, 184], [234, 238, 240]],
    [[232, 206, 112], [90, 126, 170]],
    [[126, 166, 140], [240, 238, 226]],
    [[112, 148, 190], [226, 190, 98]],
    [[214, 220, 226], [80, 116, 168]],
    [[196, 122, 96], [238, 232, 214]],
];

pub(super) fn street(s: &mut Site) {
    let phase = s.phase.unwrap_or("mended");
    s.block([176, 168, 156], [0., 0., 70., 9.], 0., 0.63);
    for side in [-1., 1.] {
        for i in 0..4 {
            let k = 2 * i + usize::from(side > 0.);
            let [x, z] = [-26.2 + 17.4 * i as f32, 12. * side];
            house(s, [x, z], side, k, phase);
        }
    }
    folk(
        s,
        &[
            (-20., 1.),
            (-19., 2.),
            (-6., -2.),
            (8., 1.),
            (24., -1.),
            (30., 2.),
        ],
        0.63,
    );
    if phase == "tiles" {
        // They came in ships that would've been empty. Cotton went the other way.
        for i in 0..4 {
            s.block(
                [176, 138, 94],
                [2. + 2.2 * i as f32, 2.6, 1.6, 1.3],
                0.6,
                1.5,
            );
            s.block(
                [98, 140, 188],
                [2. + 2.2 * i as f32, 2.6, 1.3, 1.],
                1.5,
                1.62,
            );
        }
        for i in 0..3 {
            s.boulder(
                [238, 234, 224],
                Vec2::new(-14. + 2. * i as f32, -2.6),
                0.6,
                0.8,
            );
        }
    }
}

fn house(s: &mut Site, [x, z]: [f32; 2], side: f32, k: usize, phase: &str) {
    let floors = 2 + (k * 5 % 3).min(1) + usize::from(k == 3);
    let hi = 4. * floors as f32 + 0.4;
    let [l, w] = [16.8, 14.];
    let plain = phase == "lime";
    let wall = if plain {
        tone(LIME, -((k * 7) as i32 % 14))
    } else {
        LIME
    };
    s.block(wall, [x, z, l, w], 0., hi);
    if phase == "falling" && k % 3 == 1 {
        for i in 0..5 {
            s.beam(
                OAK,
                Vec3::new(x - 7. + 3.5 * i as f32, hi, z - 6.6),
                Vec3::new(x - 7. + 3.5 * i as f32, hi + 2.4, z),
                0.16,
            );
        }
    } else {
        s.ridged(TILES, [x, z, l + 0.6, w + 1.4], hi - 0.1, 3.4);
    }
    let v = Vec2::new(0., -side);
    let f = z - 7.03 * side;
    let [c, d] = FACES[k % 6];
    if !plain {
        tiles(
            s,
            [c, d],
            Vec3::new(x, 0.9, f),
            v,
            [l - 0.8, hi - 1.6],
            if phase == "falling" { k + 3 } else { 0 },
        );
    }
    for j in 0..floors {
        for i in 0..5 {
            let q = x - 6.6 + 3.3 * i as f32;
            let y = if j == 0 { 0.6 } else { 4. * j as f32 + 0.6 };
            let g = f - 0.12 * side;
            s.light([188, 176, 158], Vec3::new(q, y, g), v, [1.9, 3.1], false);
            let shut = if phase == "falling" {
                [116, 104, 92]
            } else {
                [[74, 116, 92], [86, 66, 50], [70, 104, 146]][k % 3]
            };
            s.light(
                shut,
                Vec3::new(q, y, g - 0.05 * side),
                v,
                [1.35, 2.7],
                false,
            );
        }
        if j > 0 {
            let y = 4. * j as f32 + 0.4;
            s.block(
                [170, 160, 146],
                [x, f - 0.6 * side, l - 1.2, 1.1],
                y - 0.15,
                y + 0.05,
            );
            if s.near() {
                for i in 0..29 {
                    let q = Vec3::new(x - 7.7 + 0.55 * i as f32, y, f - 1.1 * side);
                    s.rod(DARK, q, q + Vec3::Y, 0.03);
                }
            }
            s.beam(
                DARK,
                Vec3::new(x - 7.8, y + 1., f - 1.1 * side),
                Vec3::new(x + 7.8, y + 1., f - 1.1 * side),
                0.05,
            );
        }
    }
}

/// Tiles in a pattern, on a wall `wide` by `high`. Some have dropped off when `lost` isn't nought.
fn tiles(
    s: &mut Site,
    [c, d]: [Colour; 2],
    at: Vec3,
    out: Vec2,
    [wide, high]: [f32; 2],
    lost: usize,
) {
    pane(s, c, at, out, [wide, high]);
    if !s.near() {
        return;
    }
    let [n, m] = [15, (high / 1.1) as usize];
    let [u, h] = [wide / n as f32, high / m as f32];
    for i in 0..n {
        for j in 0..m {
            let p =
                at + point(
                    ((i as f32 + 0.5) * u - 0.5 * wide) * out.perp(),
                    h * j as f32,
                ) + point(0.03 * out, 0.);
            if lost > 0 && (i * 7 + j * 5 + lost * 3).is_multiple_of(6) {
                pane(s, [188, 170, 146], p, out, [u, h]);
            } else if (i + j) % 2 == 0 {
                pane(s, d, p + Vec3::Y * 0.27 * h, out, [0.46 * u, 0.46 * h]);
            }
        }
    }
}
