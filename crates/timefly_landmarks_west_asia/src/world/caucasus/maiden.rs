//! The Maiden Tower of Baku: a barrel of banded stone with a long solid beak, and nobody knows
//! what for. Its foot is older than its top, and the sea once came up to it.
//!
//! `+x` is the beak's end, a little south of east.
use super::*;

const LIMESTONE: Colour = [206, 184, 142];
const BAND: Colour = [178, 154, 114];
const R: f32 = 8.25;

pub(super) fn tower(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    let top = if stage == "foot" { 13.7 } else { 28.4 };
    s.block(FLAGS, [0., 0., 44., 32.], 0., LOW);
    s.with_finish(Finish::Stone, |s| {
        let n = s.steps(36, 24, 12);
        s.post(
            LIMESTONE,
            Vec2::ZERO,
            &[(R, 0.), (0.985 * R, 13.7), (0.985 * R, top)],
            n,
        );
        beak(s, top);
        if s.near() {
            bands(s, top, n);
        }
        // The door is two metres up, on the west side; slits let in the light.
        s.panel(
            NIGHT,
            Vec2::new(-R + 0.05, 0.),
            Vec2::NEG_X,
            [1.4, 2.4],
            1.8,
        );
        s.block(BAND, [-R - 1.4, 0., 2.6, 2.2], 0., 1.7);
        for i in 0..s.steps(7, 5, 0) {
            let way = Vec2::from_angle(0.5 * PI + 0.16 * i as f32);
            let y = 6. + 3.2 * i as f32;
            if y < top - 2. {
                s.panel(NIGHT, way * R, way, [0.5, 1.4], y);
            }
        }
        match stage {
            "foot" => {}
            "now" => {
                s.ring(LIMESTONE, Vec2::ZERO, [R - 0.9, R], top, top + 1.1);
                let glass = [150, 186, 192];
                s.post(
                    glass,
                    Vec2::new(-2., 0.),
                    &[(2.6, top), (2.6, top + 1.4), (0., top + 2.6)],
                    s.steps(12, 8, 6),
                );
            }
            _ => {
                s.ring(LIMESTONE, Vec2::ZERO, [R - 1.1, R], top, top + 0.6);
                for i in 0..s.steps(16, 12, 8) {
                    let n = s.steps(16, 12, 8);
                    let way = radial(i, n);
                    s.placed(way * (R - 0.55), facing(way), |s| {
                        s.block(LIMESTONE, [0., 0., 1.7, 1.], top + 0.6, top + 1.7);
                    });
                }
            }
        }
    });
    if stage == "now" {
        ruins(s);
    }
}

/// The solid spur on the side toward the sea, as high as the tower.
fn beak(s: &mut Site, top: f32) {
    let line = [[4., -6.8], [18.4, -2.5], [19.6, 0.], [18.4, 1.7], [6., 5.6]].map(Vec2::from);
    s.polygon(LIMESTONE, &line, 0., top);
}

/// Every other course stands out from the wall, and grows finer toward the top.
fn bands(s: &mut Site, top: f32, n: usize) {
    let count = s.steps(26, 13, 0);
    for i in 0..count {
        let y = 9. + (28. - 9.) * i as f32 / count as f32;
        if y > top - 0.6 {
            break;
        }
        let high = 0.36 * 26. / count as f32;
        let r = R + 0.14;
        s.post(BAND, Vec2::ZERO, &[(r, y), (r, y + high)], n);
        let line = [
            [4., -6.95],
            [18.5, -2.62],
            [19.75, 0.],
            [18.5, 1.84],
            [6., 5.75],
        ]
        .map(Vec2::from);
        s.polygon(BAND, &line, y, y + high);
    }
}

/// The arcades and graves dug up beside it.
fn ruins(s: &mut Site) {
    for i in 0..6 {
        let x = -14. + 3.3 * i as f32;
        s.bay(
            LIMESTONE,
            Vec2::new(x, 13.4),
            0.,
            [2.3, 2.6, 3.6],
            [1., 0.9],
            true,
        );
    }
    s.block(BAND, [12., 11., 9., 4.], 0., 1.3);
    s.block(LIMESTONE, [12., 11., 7.6, 2.8], 0., 1.9);
}
