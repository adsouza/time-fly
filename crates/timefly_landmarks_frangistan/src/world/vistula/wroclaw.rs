//! Max Berg's Centennial Hall in Wrocław, opened in 1913: a concrete dome 69 m across inside, wider than any
//! built before it, that shows itself outside as rings of windows. `+x` runs through one of the four halls.
use super::*;

const WALL: Colour = [204, 188, 154];
const EDGE: Colour = [224, 212, 182];
const ROOF: Colour = [150, 146, 134];

pub(super) fn hall(s: &mut Site) {
    let n = s.steps(48, 32, 20);
    let o = Vec2::ZERO;
    s.with_finish(Finish::Matte, |s| {
        s.post(FLAGS, o, &[(82., 0.), (82., LOW)], n);
        s.post(WALL, o, &[(54., 0.), (54., 12.)], n);
        s.post(EDGE, o, &[(54.8, 11.2), (54.8, 12.2)], n);
        s.post(ROOF, o, &[(54., 12.2), (36., 13.4)], n);
        band(s, [o, o], [54., 3., 7.], 72, [0., TAU]);
        for v in SIDES {
            apse(s, v);
        }
        // Four steps of windows, each ring smaller than the last, then a lantern.
        for (r, lo, hi, k) in [
            (36.5, 13., 20., 64),
            (30., 20., 25.6, 56),
            (23.5, 25.6, 30.8, 44),
            (17., 30.8, 35.6, 32),
            (8., 35.6, 41., 16),
        ] {
            s.post(WALL, o, &[(r, lo), (r, hi)], n);
            s.post(EDGE, o, &[(r + 0.7, hi - 0.6), (r + 0.7, hi + 0.2)], n);
            s.post(ROOF, o, &[(r, hi + 0.2), (0.76 * r, hi + 0.7)], n);
            band(s, [o, o], [r, lo + 1., hi - lo - 2.2], k, [0., TAU]);
        }
        s.post(ROOF, o, &[(7.6, 41.2), (5., 42.), (0.2, 42.6)], n);
    });
}

/// `k` panes with thin posts between them, round part of a ring.
fn band(s: &mut Site, [c, _]: [Vec2; 2], [r, y, high]: [f32; 3], k: usize, [a, b]: [f32; 2]) {
    let step = (b - a) / k as f32;
    let k = if s.near() { k } else { k / 2 };
    let step = if s.near() { step } else { 2. * step };
    for i in 0..k {
        let v = Vec2::from_angle(a + step * (i as f32 + 0.5));
        let wide = 0.78 * r * step;
        s.square_pane(PANE, point(c + v * (r + 0.06), y), v, [wide, high]);
    }
}

/// A half-round hall that opens off the middle, with its own steps of windows and a doorway at its end.
fn apse(s: &mut Site, v: Vec2) {
    let n = s.steps(28, 20, 12);
    let c = v * 34.;
    let a = v.to_angle();
    for (r, lo, hi, k) in [
        (27., 12., 16.4, 22),
        (20., 16.4, 20.6, 16),
        (13., 20.6, 24., 10),
    ] {
        s.post(WALL, c, &[(r, lo - 0.6), (r, hi)], n);
        s.post(EDGE, c, &[(r + 0.5, hi - 0.5), (r + 0.5, hi + 0.2)], n);
        s.post(ROOF, c, &[(r, hi + 0.2), (0.75 * r, hi + 0.6)], n);
        let turn = 0.5 * PI - 0.15;
        band(
            s,
            [c, c],
            [r, lo + 1., hi - lo - 1.9],
            k,
            [a - turn, a + turn],
        );
    }
    s.placed(v * 62., a, |s| {
        s.block(WALL, [-3., 0., 24., 28.], 0., 9.6);
        s.block(EDGE, [-3., 0., 24.8, 28.8], 8.8, 9.8);
        s.block(WALL, [6., 0., 10., 17.], 0., 12.);
        s.block(EDGE, [6., 0., 10.8, 17.8], 11.2, 12.2);
        for z in bays(16., 5) {
            s.square_pane(OAK, Vec3::new(11.06, LOW, z), Vec2::X, [2.2, 3.6]);
            s.square_pane(PANE, Vec3::new(11.06, 5.2, z), Vec2::X, [2.2, 5.]);
        }
        for side in [-1., 1.] {
            let out = Vec2::new(0., side);
            for x in bays(18., 5) {
                let at = Vec3::new(x - 4., 3., side * 14.06);
                s.square_pane(PANE, at, out, [2.2, 4.6]);
            }
        }
    });
}
