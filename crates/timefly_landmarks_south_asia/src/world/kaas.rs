//! The Kaas plateau in Maharashtra after the rains: sheets of dark rock with flowers in every hollow.
use super::*;
use timefly_landmarks_kit::world::greek::order::spread;
use timefly_landmarks_kit::world::rain_forest::{LOW, forest_tree, waves};

/// Kaas after the rains: sheets of dark rock with a skin of soil, and flowers in every hollow.
pub(super) fn flowers(s: &mut Site) {
    let half = 58.;
    s.block([126, 130, 78], [0., 0., 2. * half, 2. * half], 0., LOW);
    let blot = |i: usize, r: f32| -> (Vec2, Vec<Vec2>) {
        let p = Vec2::new(spread(i * 19 + 3), spread(i * 31 + 8)) - 0.5;
        let p = p * 2. * (half - r - 1.);
        let ring = (0..14).map(|k| {
            let way = radial(k, 14);
            p + way * r * (0.72 + 0.28 * waves(way * 2.4 + i as f32)) * Vec2::new(1., 0.7)
        });
        (p, ring.collect())
    };
    for i in 0..13 {
        let (_, ring) = blot(i, 7. + 6. * spread(i * 3));
        s.polygon([92, 82, 74], &ring, 0.3, 0.74 + 0.004 * i as f32);
    }
    for i in 13..19 {
        let (_, ring) = blot(i, 3.6 + 2. * spread(i));
        s.polygon(WATER, &ring, 0.3, 0.77 + 0.002 * i as f32);
    }
    // Balsam, pipewort, yellow smithia and bladderwort, each in crowds of its own.
    let kinds: [Colour; 4] = [
        [206, 112, 178],
        [240, 240, 228],
        [236, 200, 60],
        [116, 92, 190],
    ];
    let crowds = 34;
    for i in 0..crowds {
        let r = 5. + 4.5 * spread(i * 5 + 2);
        let (mid, ring) = blot(i + 40, r);
        let c = kinds[i % 4];
        let tint: Colour =
            std::array::from_fn(|k| ((c[k] as u16 * 2 + [104, 124, 66][k] as u16 * 3) / 5) as u8);
        s.polygon(tint, &ring, 0.3, 0.68 + 0.0012 * i as f32);
        for k in 0..s.steps(110, 26, 0) {
            let far = radial(k * 7 + i, 23) * r * 0.86 * spread(k * 13 + i).sqrt();
            let p = mid + far * Vec2::new(1., 0.7);
            let h = [0.34, 0.2, 0.26, 0.16][i % 4] * (0.8 + 0.5 * spread(k * 3 + i));
            flower(s, c, p, h);
        }
    }
    // One thorn bush, bent by the wind.
    for (i, p) in [[-40., 31.], [36., -44.], [47., 22.]]
        .into_iter()
        .enumerate()
    {
        forest_tree(&mut s.0, p.into(), 0.5, 3.4 - 0.4 * i as f32, i);
    }
}

/// A stalk and an open head, four petals round.
fn flower(s: &mut Site, c: Colour, p: Vec2, h: f32) {
    let head = point(p, 0.7 + h);
    let r = 0.045 + 0.13 * h;
    let ring = |i: usize| head + point(radial(i, 4) * r, 0.3 * r);
    for i in 0..4 {
        for up in [Vec3::Y, Vec3::NEG_Y] {
            face(s.m.part(c), &[head, ring(i), ring(i + 1)], up);
        }
    }
    let wide = Vec3::X * 0.012;
    let foot = point(p, 0.66);
    for out in [Vec3::Z, Vec3::NEG_Z] {
        let stalk = [foot - wide, foot + wide, head + wide, head - wide];
        face(s.m.part([92, 122, 60]), &stalk, out);
    }
}
