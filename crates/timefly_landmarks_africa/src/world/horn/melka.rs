//! Melka Kunture, on the upper Awash, where people of three or four kinds stopped to make tools for
//! well over a million years. Round houses hold what was found, and one thatched roof covers the floor
//! of a dig, left as it was with the bones and the stones in place.
//!
//! `+x` is east, `+z` south.
use super::*;

const WHITE: Colour = [222, 212, 190];
const SOIL: Colour = [168, 146, 112];
const BONE: Colour = [226, 218, 196];
const PATH: Colour = [186, 164, 128];

pub(super) fn park(s: &mut Site) {
    let now = s.phase == Some("now");
    if now {
        for (i, (x, z)) in [(-17., -17.), (-3., -22.), (10., -17.), (15., -4.)]
            .into_iter()
            .enumerate()
        {
            let r = 4.6 + 0.5 * (i % 2) as f32;
            hall(s, Vec2::new(x, z), r);
        }
        s.with_finish(Finish::Stone, |s| {
            for (a, b) in [
                ((-17., -11.), (0., -9.)),
                ((0., -9.), (0., 6.)),
                ((0., -9.), (12., -9.)),
            ] {
                segment(&mut s.m, PATH, a.into(), b.into(), 0., LOW, 1.5);
            }
        });
        shelter(s);
    } else {
        dig(s, [0., 12., 20., 12.], 0.);
        for (x, z) in [(-20., -8.), (-20., -14.), (-13., -17.)] {
            tent(s, [x, z, 4.6, 3.6], 0., [196, 188, 160]);
        }
        dig(s, [14., -12., 7., 7.], 0.);
    }
    for i in 0..9 {
        let p = Vec2::from_angle(0.3 + 0.7 * i as f32) * Vec2::new(29., 28.);
        s.tree(p, 0., 5. + 4. * spread(i));
    }
}

/// A round house with white walls under thatch.
fn hall(s: &mut Site, p: Vec2, r: f32) {
    let n = s.steps(20, 13, 8);
    s.with_finish(Finish::Plaster, |s| {
        s.post(BASALT, p, &[(r + 0.12, 0.), (r + 0.12, 0.8)], n);
        s.post(WHITE, p, &[(r, 0.8), (r, 3.)], n);
        s.post(THATCH, p, &[(1.28 * r, 2.6), (0.66 * r, 4.7), (0., 7.)], n);
        s.post(WOOD, p, &[(0.12, 6.9), (0.1, 7.6)], 6);
        let out = (Vec2::new(0., -4.) - p).normalize_or(Vec2::Y);
        s.panel(DARK, p + out * (r + 0.1), out, [1.2, 2.1], LOW - 0.2);
        if s.near() {
            for turn in [-1.2, 1.2, 2.4] {
                let way = Vec2::from_angle(turn).rotate(out);
                pane(s, DARK, point(p + way * (r + 0.02), 1.9), way, [0.9, 0.8]);
            }
        }
    });
}

/// The roof over the floor of Gombore II, open at the sides.
fn shelter(s: &mut Site) {
    let [x, z, l, w] = [0., 14., 22., 13.];
    dig(s, [x, z, l - 3., w - 3.], 0.);
    for i in 0..5 {
        for side in [-1., 1.] {
            let p = Vec2::new(x + 0.24 * l * (i as f32 - 2.), z + side * 0.48 * w);
            s.rod(WOOD, point(p, 0.), point(p, 3.), 0.14);
        }
    }
    s.taper(THATCH, [x, z, l + 2.4, w + 2.6], 2.8, 6.4, [l - 7., 0.4]);
    s.taper(WOOD, [x, z, l + 1.8, w + 2.], 2.7, 2.8, [l + 1.8, w + 2.]);
}

/// A floor of a dig: soil with a step round it, stones and bones, and a string on pegs.
fn dig(s: &mut Site, [x, z, l, w]: [f32; 4], lo: f32) {
    s.with_finish(Finish::Plaster, |s| {
        s.block(SOIL, [x, z, l, w], lo, lo + LOW);
        for (u, v, a, b) in [
            (0., 0.5, l, 0.6),
            (0., -0.5, l, 0.6),
            (0.5, 0., 0.6, w),
            (-0.5, 0., 0.6, w),
        ] {
            s.block(
                EARTH,
                [x + u * l, z + v * w, a + 0.6, b + 0.6],
                lo,
                lo + LOW + 0.45,
            );
        }
        for i in 0..s.steps(60, 26, 8) {
            let p = Vec2::new(
                x + (0.88 * l) * (spread(i * 7 + 1) - 0.5),
                z + (0.86 * w) * (spread(i * 3 + 2) - 0.5),
            );
            let r = 0.1 + 0.2 * spread(i);
            let c = if i % 4 == 0 { BONE } else { BASALT };
            s.placed(p, 6. * spread(i * 5), |s| {
                s.block(c, [0., 0., 2.4 * r, r], lo + LOW - 0.02, lo + LOW + 0.6 * r)
            });
        }
        // A hippopotamus' jaw and ribs.
        for i in 0..s.steps(6, 4, 0) {
            let p = Vec2::new(x + 0.2 * l + 0.34 * i as f32, z);
            s.rod(
                BONE,
                point(p, lo + LOW),
                point(p + Vec2::new(0.1, 0.9), lo + LOW + 0.3),
                0.06,
            );
        }
    });
}
