//! Forest edge buildings in South Asia: Kasara hunting lodge at Chitwan and Shangchul Mahadev.
use super::*;
use timefly_landmarks_kit::world::greek::order::spread;
use timefly_landmarks_kit::world::rain_forest::{BARK, DARK, GRASS, LOW, forest_tree};

/// The Kasara hunting lodge, now the seat of the park at Chitwan. `+z` is the back.
pub(super) fn lodge(s: &mut Site) {
    let now = s.phase == Some("now");
    let lawn: Colour = if now { GRASS } else { [122, 128, 74] };
    s.block(lawn, [0., 0., 64., 70.], 0., LOW);
    s.block([178, 164, 134], [0., -24., 5., 22.], 0.3, 0.72);
    let wall: Colour = [234, 228, 208];
    let roof: Colour = if now { [150, 74, 56] } else { [138, 128, 112] };
    let trim: Colour = if now { [108, 66, 44] } else { [92, 84, 70] };
    s.block([172, 164, 148], [0., -7.6, 32., 17.2], 0.3, 1.3);
    s.block([172, 164, 148], [-1.4, 11.4, 16.4, 22.], 0.3, 1.3);
    // Two storeys behind a two-storeyed veranda, and a wing for the kitchen and the servants.
    let front = [-0.3, -5.6, 30., 11.2];
    s.block(wall, front, 1.2, 8.8);
    s.block(wall, [-1.45, 11.5, 14.9, 19.6], 1.2, 7.2);
    s.block(wall, [5., 1.6, 13.8, 7.2], 1.2, 7.2);
    s.four_sided(roof, [-0.3, -7.6, 32., 17.4], 8.8, 3.6);
    s.four_sided(roof, [-1.45, 11.7, 16.6, 21.4], 7.2, 2.6);
    let bays = 9;
    for i in 0..=bays {
        let x = -15. + 29.4 * i as f32 / bays as f32;
        s.block(wall, [x, -14.8, 0.6, 0.6], 1.2, 8.8);
    }
    s.block(trim, [-0.3, -13., 30., 4.2], 4.7, 5.);
    s.block(wall, [-0.3, -14.9, 30., 0.4], 8.1, 8.8);
    if s.near() {
        for y in [2.1, 5.9] {
            s.beam(
                trim,
                Vec3::new(-15., y, -14.8),
                Vec3::new(14.4, y, -14.8),
                0.06,
            );
        }
        for i in 0..bays {
            let x = -13.4 + 29.4 * i as f32 / bays as f32;
            for y in [1.4, 5.1] {
                let tall = if i == 4 { 2.7 } else { 2.3 };
                s.block(trim, [x, -11.22, 1.3, 0.12], y, y + tall);
            }
        }
        for i in 0..6 {
            let z = 4.4 + 3. * i as f32;
            for side in [-1., 1.] {
                for y in [2.2, 5.] {
                    s.block(trim, [-1.45 + side * 7.48, z, 0.12, 1.2], y, y + 1.5);
                }
            }
        }
    }
    for (i, p) in [
        [-25., -26.],
        [25., -28.],
        [-26., 24.],
        [24., 26.],
        [27., 2.],
    ]
    .into_iter()
    .enumerate()
    {
        // Sal and silk-cotton trees, small when the hunters came.
        let h = if now { 19. - i as f32 } else { 13. - i as f32 };
        forest_tree(&mut s.0, p.into(), 0.5, h, i);
    }
    if !now {
        // The hunters' tents.
        for i in 0..4 {
            let at = [-21. + 7. * i as f32, -27., 4.4, 3.4];
            if i != 3 {
                s.taper([214, 206, 178], at, 0.6, 3.2, [4.4, 0.1]);
            }
        }
    }
}

impl Site<'_> {
    /// A roof that slopes at all four sides over `[x, z, l, w]`, its ridge along the longer.
    fn four_sided(&mut self, c: Colour, [x, z, l, w]: [f32; 4], eaves: f32, rise: f32) {
        self.block(c, [x, z, l, w], eaves - 0.2, eaves);
        let ridge = |a: f32, b: f32| if a > b { a - 0.8 * b } else { 0.1 * b };
        let cap = [ridge(l, w), ridge(w, l)];
        self.taper(c, [x, z, l, w], eaves, eaves + rise, cap);
    }
}

/// Shangchul Mahadev's house at Shangarh: beams of cedar and courses of stone, under three roofs
/// of slate. `+z` looks over the meadow.
pub(super) fn temple(s: &mut Site) {
    let stone: Colour = [150, 146, 136];
    let cedar: Colour = [118, 78, 50];
    let slate: Colour = [94, 98, 104];
    s.block([112, 132, 74], [0., 0., 56., 46.], 0., LOW);
    s.block(stone, [0., 0., 15., 11.4], 0.3, 1.5);
    s.block(stone, [0., 6.4, 4., 1.6], 0.3, 1.05);
    // Dry stone and timber, course upon course, so that an earthquake shakes it and no more.
    let courses = 8;
    for i in 0..courses {
        let y = 1.4 + 0.42 * i as f32;
        let c = if i % 2 == 0 { stone } else { cedar };
        let out = if i % 2 == 0 { 0. } else { 0.12 };
        s.block(c, [0., 0., 8.6 + out, 5.4 + out], y, y + 0.42);
    }
    let gallery = 1.4 + 0.42 * courses as f32;
    s.block(cedar, [0., 0., 11.4, 7.6], gallery - 0.2, gallery);
    for i in 0..12 {
        let p = radial(i, 12);
        let p = p / p.abs().max_element() * Vec2::new(5.4, 3.5);
        s.block(cedar, [p.x, p.y, 0.22, 0.22], 1.4, gallery + 2.);
    }
    let mut lo = gallery;
    for (k, (l, w)) in [(8., 5.), (5.6, 3.6), (3.4, 2.4)].into_iter().enumerate() {
        let hi = lo + 2.1 - 0.2 * k as f32;
        s.block(cedar, [0., 0., l, w], lo - 0.3, hi);
        for side in [-1., 1.] {
            let n = 4 - k;
            let ends = [-0.42, 0.42].map(|t| Vec2::new(t * l, side * 0.5 * w));
            for i in 0..n {
                let p = ends[0].lerp(ends[1], (i as f32 + 0.5) / n as f32);
                s.block(DARK, [p.x, p.y, 0.7, 0.1], lo + 0.5, lo + 1.3);
            }
        }
        // Roofs that sweep out far, hung with little wooden bells.
        let (reach, rise) = (4.6 - 0.7 * k as f32, if k == 2 { 2.4 } else { 1.7 });
        let cap = if k == 2 {
            [0.5, 0.2]
        } else {
            [0.62 * l, 0.62 * w]
        };
        s.taper(slate, [0., 0., l + reach, w + reach], hi, hi + rise, cap);
        s.block(
            cedar,
            [0., 0., l + reach - 0.1, w + reach - 0.1],
            hi - 0.16,
            hi,
        );
        lo = hi + 0.72 * rise;
    }
    let top = lo + 0.7;
    s.post(
        [206, 170, 82],
        Vec2::ZERO,
        &[(0.24, top - 0.4), (0.3, top + 0.2), (0., top + 1.3)],
        6,
    );
    s.block(DARK, [0., 2.78, 1.2, 0.1], 1.5, 3.3);
    // The standing stones that the Pandavas are said to have left, and cedars round the back.
    for i in 0..5 {
        let x = -16. + 8. * i as f32;
        s.taper(
            stone,
            [x, 17. + 2. * spread(i), 0.7, 0.4],
            0.5,
            1.9,
            [0.4, 0.2],
        );
    }
    for i in 0..15 {
        let p = Vec2::new(
            -25. + 3.5 * i as f32,
            -19. + 7. * spread(i * 3) * if i % 2 == 0 { 1. } else { 0.2 },
        );
        cedar_tree(
            s,
            p,
            if i == 4 {
                24.
            } else {
                14. + 8. * spread(i * 5)
            },
        );
    }
}

/// A deodar: level boughs in tiers.
fn cedar_tree(s: &mut Site, p: Vec2, h: f32) {
    let n = s.steps(8, 6, 4);
    s.post(
        BARK,
        p,
        &[(0.022 * h, 0.4), (0.008 * h, 0.9 * h)],
        s.steps(6, 5, 3),
    );
    let tiers = 6;
    for i in 0..tiers {
        let t = i as f32 / tiers as f32;
        let (y, r) = (LOW + h * (0.2 + 0.66 * t), 0.2 * h * (1. - 0.82 * t));
        let up = if i + 1 == tiers {
            LOW + h
        } else {
            y + 0.15 * h
        };
        let c = if i % 2 == 0 {
            [62, 88, 66]
        } else {
            [72, 98, 70]
        };
        s.post(c, p, &[(0.2 * r, y - 0.01 * h), (r, y), (0., up)], n);
    }
}
