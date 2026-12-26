//! The memorial at Choeung Ek, as it stands today: a white stupa with sides of glass.
use super::*;

const LIME: Colour = [240, 236, 226];
const GLASS: Colour = [150, 170, 176];
const ROOF: Colour = [206, 172, 104];
const LAWN: f32 = 0.64;

pub(super) fn memorial(s: &mut Site) {
    s.block(TURF, [0., 0., 48., 48.], 0., LAWN);
    s.block(PATH, [0., 0., 18., 18.], 0.3, 0.72);
    for at in [
        [0., 16.5, 5., 15.],
        [0., -16.5, 3., 15.],
        [16.5, 0., 15., 3.],
    ] {
        s.block(PATH, at, 0.3, 0.7);
    }
    // Steps on all sides to a square hall.
    for (i, k) in [13., 12., 11.].into_iter().enumerate() {
        let y = 0.4 + 0.5 * i as f32;
        s.block(LIME, [0., 0., k, k], y, y + 0.5);
    }
    let floor = 1.9;
    for (x, z) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
        s.block(LIME, [4.2 * x, 4.2 * z, 0.7, 0.7], floor, 6.4);
        s.block(LIME, [2.5 * x, 2.5 * z, 0.7, 0.7], floor, 21.);
    }
    s.block(LIME, [0., 0., 9.8, 9.8], 6.4, 7.1);
    // The glass, with a plain shelf at each storey behind it.
    s.block(GLASS, [0., 0., 4.7, 4.7], floor + 0.4, 21.);
    for i in 0..s.steps(10, 10, 5) {
        let y = 3.4 + 1.8 * i as f32 * if s.near() { 1. } else { 2. };
        s.block(LIME, [0., 0., 5.1, 5.1], y, y + 0.16);
    }
    roofs(s);
    // The lawn, its trees and low hedges.
    for i in 0..s.steps(8, 8, 6) {
        let way = Vec2::from_angle(PI * (i as f32 + 0.5) / 4.);
        let p = way * (19. + 2. * spread(i));
        s.tree(p, LAWN - 0.2, 6.5 + 2. * spread(i + 5));
    }
    for at in [
        [-13., 0., 0.5, 9.],
        [-10., 13., 9., 0.5],
        [10., 13., 9., 0.5],
    ] {
        s.block(LEAF, at, LAWN, 1.5);
    }
}

/// Roofs over the porch and the shaft: each a square of gables with curling tips, the last one
/// drawn up into a spire.
fn roofs(s: &mut Site) {
    let tier = |s: &mut Site, w: f32, y: f32, h: f32| {
        s.taper(ROOF, [0., 0., w, w], y, y + 0.5 * h, [0.72 * w; 2]);
        for k in 0..4 {
            let way = radial(k, 4);
            let leaf = [
                Vec2::new(-0.3 * w, 0.),
                Vec2::new(0.3 * w, 0.),
                Vec2::new(0.12 * w, 0.62 * h),
                Vec2::new(0., h),
                Vec2::new(-0.12 * w, 0.62 * h),
            ];
            s.crest(LIME, point(way * 0.44 * w, y + 0.1), way, &leaf, 0.06 * w);
            if !s.full() {
                continue;
            }
            // The tip of the roof at each corner.
            let corner = Vec2::from_angle(PI * (0.5 * k as f32 + 0.25)) * 0.69 * w;
            let a = point(corner * 0.94, y + 0.1);
            s.rod(GOLD, a, point(corner * 1.04, y + 0.45 * h), 0.09);
        }
    };
    tier(s, 10.4, 7.1, 2.6);
    s.block(LIME, [0., 0., 6.6, 6.6], 21., 21.6);
    tier(s, 7.4, 21.6, 2.6);
    s.block(LIME, [0., 0., 4.6, 4.6], 22.6, 24.2);
    tier(s, 5.6, 24.2, 2.2);
    s.block(LIME, [0., 0., 3., 3.], 25.2, 26.6);
    let bell = [
        (1.7, 26.6),
        (1.3, 28.),
        (0.7, 29.2),
        (0.5, 30.4),
        (0.16, 32.6),
        (0., 34.),
    ];
    s.post(GOLD, Vec2::ZERO, &bell, s.steps(12, 9, 6));
}
