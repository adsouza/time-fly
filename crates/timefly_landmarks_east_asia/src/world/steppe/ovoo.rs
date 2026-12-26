//! The Threshold Pass, on the only road to Burkhan Khaldun: heaps of poles and stones where you
//! stop, walk round three times, and tie on something blue.
use super::*;

const BLUE: Colour = [58, 112, 196];
const POLE: Colour = [134, 112, 86];

pub(super) fn pass(s: &mut Site) {
    let new = s.phase == Some("now");
    s.block(STEPPE, [0., 0., 56., 48.], 0., LOW);
    s.block(DUST, [0., 19., 56., 3.4], 0., LOW + 0.08);
    // The ring that feet have worn, going round with the sun.
    let n = s.steps(28, 18, 10);
    for k in 0..n {
        let [a, b] = [k, k + 1].map(|k| radial(k, n) * 7.6 + Vec2::new(-7., -3.));
        s.walling(DUST, [a, b], 1.2, [0., LOW + 0.1]);
    }
    ovoo(s, Vec2::new(-7., -3.), 7.2, if new { 90 } else { 12 });
    if new {
        ovoo(s, Vec2::new(12., -7.), 4.6, 45);
        // A rail for horses.
        for x in [8., 12., 16.] {
            s.block(POLE, [x, 10., 0.22, 0.22], 0., LOW + 1.5);
        }
        s.block(POLE, [12., 10., 9., 0.16], LOW + 1.2, LOW + 1.38);
    }
    for i in 0..s.steps(16, 12, 7) {
        let u = i as f32 * 2.4;
        let p = Vec2::from_angle(u) * Vec2::new(25., 21.) * (0.88 + 0.12 * spread(i));
        if p.y < 12. {
            s.larch(p, LOW, 8. + 4. * spread((i % 7) * 5 + 1));
        }
    }
}

/// Poles stacked on end round a heap of stones, `h` high, with `scarves` tied to them.
fn ovoo(s: &mut Site, p: Vec2, h: f32, scarves: usize) {
    let r = 0.42 * h;
    let stones = [(1.15 * r, 0.3), (0.9 * r, LOW + 0.5), (0.4 * r, LOW + 1.)];
    s.post(GREY, p, &stones, s.steps(16, 10, 7));
    for i in 0..s.steps(60, 24, 0) {
        let q = p + Vec2::from_angle(2.4 * i as f32) * r * (0.6 + 0.6 * spread(i * 3));
        s.boulder(GREY, q, LOW + 0.1, 0.25 + 0.2 * spread(i));
    }
    let tip = point(p, LOW + 0.86 * h);
    let foot = |i: usize| {
        let way = Vec2::from_angle(2.399 * i as f32);
        point(p + way * r * (0.8 + 0.25 * spread(i * 7)), LOW)
    };
    for i in 0..s.steps(56, 34, 18) {
        let a = foot(i);
        let long = if i == 0 {
            1.16
        } else {
            0.86 + 0.28 * spread(i * 5 + 1)
        };
        s.rod(POLE, a, a + (tip - a) * long, 0.07);
    }
    for k in 0..6 {
        let t = (k as f32 + 0.5) / 6.;
        let wide = 1.9 * r * (1. - t) + 0.3;
        s.m.collide(
            point(p, LOW + 0.86 * h * t),
            Vec3::new(wide, 0.145 * h, wide),
        );
    }
    // Silk, tied on in bands and left to blow.
    for i in 0..s.steps(scarves, scarves * 2 / 3, scarves / 3) {
        let a = foot(i * 3 + 1);
        let t = 0.12 + 0.62 * spread(i * 11 + 2);
        let knot = a.lerp(tip, t) + (a - tip).with_y(0.).normalize_or_zero() * 0.12;
        let blow = Vec3::new(0.5, -0.5 - 0.6 * spread(i), 0.3) * (0.6 + 0.8 * spread(i * 5));
        let wide = Vec3::new(-0.1, 0., 0.16);
        let quad = [
            knot - wide,
            knot + wide,
            knot + blow + wide,
            knot + blow - wide,
        ];
        let c = if i % 9 == 4 { [226, 196, 84] } else { BLUE };
        face(s.m.part(c), &quad, Vec3::X);
        face(s.m.part(c), &quad, Vec3::NEG_X);
    }
}
