//! Saint Elijah's in Yaroslavl, which two brothers who sold furs paid for: green onions, two stone tents and
//! covered walks. `+x` is where the apses look.
use super::*;

const ONION: Colour = [70, 122, 92];

pub(super) fn elijah(s: &mut Site) {
    s.block(GRASS, [-4., 2., 58., 66.], 0., 0.62);
    s.block(FLAGS, [-24., 0., 12., 12.], 0., LOW + 0.02);
    let two = [WHITE, ONION];
    // The walk and the chapels round it, on a low floor of arches.
    s.block(WHITE, [-0.5, 0.5, 27., 34.], 0., 6.6);
    s.taper(ONION, [-0.5, 0.5, 28., 35.], 6.5, 9.4, [19., 20.]);
    for v in [Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
        let (half, long) = if v.x != 0. { (13.5, 34.) } else { (17., 27.) };
        let c = Vec2::new(-0.5, 0.5) + half * v;
        for t in bays(long, 6) {
            s.light(CREAM, point(c + t * v.perp(), 2.2), v, [2.8, 3.6], false);
            s.light(
                PANE,
                point(c + t * v.perp() + 0.05 * v, 2.4),
                v,
                [2., 3.],
                false,
            );
        }
    }
    white_box(s, two, [0., 0., 17., 18.], 15.4, [3, 4]);
    apses(
        s,
        two,
        8.4,
        &[(-5.8, 2.6, 8.6), (0., 3.2, 9.6), (5.8, 2.6, 8.6)],
    );
    s.block(WHITE, [0., 0., 12.6, 13.6], 15.3, 17.4);
    drum(s, two, Vec2::ZERO, 2.4, [17.3, 25.4], Cap::Onion);
    for (x, z) in [(-4.6, -5.), (-4.6, 5.), (4.6, -5.), (4.6, 5.)] {
        drum(s, two, Vec2::new(x, z), 1.8, [17.3, 23.2], Cap::Onion);
    }
    porch(s, Vec2::new(-19., 0.));
    // The bell tower north-west, and the chapel of the Robe south-west, both with tents.
    let bells = Vec2::new(-19., -15.);
    s.block(WHITE, [bells.x, bells.y, 7.4, 7.4], 0., 11.);
    s.post(
        WHITE,
        bells,
        &[
            (4.1, 10.9),
            (4.1, 22.),
            (4.6, 22.2),
            (4.6, 22.8),
            (0., 22.8),
        ],
        8,
    );
    for i in 0..8 {
        let v = Vec2::from_angle(std::f32::consts::FRAC_PI_4 * (i as f32 + 0.5));
        s.light(DARK, point(bells + 3.8 * v, 17.4), v, [1.9, 3.8], false);
        s.light(CREAM, point(bells + 3.8 * v, 12.), v, [1.2, 3.], false);
    }
    windows(s, bells, 4.4, [22.7, 35.]);
    tent(s, [WHITE, ONION], bells, 4.4, [22.7, 35.], 8);
    let robe = Vec2::new(-12., 22.5);
    s.block(WHITE, [robe.x, robe.y, 8.8, 8.8], 0., 8.6);
    for v in SIDES {
        let side = 4.4 * v.perp();
        scallops(
            s,
            two,
            [robe + 4.4 * v - side, robe + 4.4 * v + side],
            v,
            8.6,
            3,
            2.4,
        );
        s.light(DARK, point(robe + 4.4 * v, 3.), v, [1., 3.], false);
    }
    s.post(WHITE, robe, &[(3.7, 8.5), (3.7, 13.4)], 8);
    windows(s, robe, 3.9, [13.3, 27.]);
    tent(s, [WHITE, ONION], robe, 3.9, [13.3, 27.], 8);
    let south = Vec2::new(5., 20.);
    drum(s, two, south, 1.2, [6.6, 11.], Cap::Onion);
    for i in 0..6 {
        let p = Vec2::from_angle(0.9 + 1.02 * i as f32) * Vec2::new(27., 31.) + Vec2::new(-4., 2.);
        if p.x > -18. || p.y.abs() > 20. {
            tree(s, p, 8., i);
        }
    }
}

/// Small windows in the sides of a tent, so that the bells can be heard.
fn windows(s: &mut Site, p: Vec2, r: f32, [lo, hi]: [f32; 2]) {
    if !s.near() {
        return;
    }
    for i in 0..4 {
        let v = Vec2::from_angle(
            std::f32::consts::FRAC_PI_4 * (2 * i) as f32 + std::f32::consts::FRAC_PI_8,
        );
        for t in [0.12, 0.42] {
            let at = p + (0.97 * r * (1. - t) + 0.1) * v;
            let y = lo + t * (hi - lo);
            let size = if v.x.abs() > v.y.abs() {
                [0.5, 1.]
            } else {
                [1., 0.5]
            };
            s.block(WHITE, [at.x, at.y, size[0], size[1]], y, y + 1.6);
            s.light(DARK, point(at + 0.26 * v, y + 0.2), v, [0.5, 1.1], false);
        }
    }
}

/// The way in: steps under a small roof on fat round posts.
fn porch(s: &mut Site, p: Vec2) {
    s.climb(
        WHITE,
        Vec3::new(p.x - 4., 0.6, p.y),
        Vec3::new(p.x + 5., 2.4, p.y),
        5.,
        0.,
    );
    for x in [-3., 1.5] {
        for z in [-2.9, 2.9] {
            let q = p + Vec2::new(x, z);
            s.post(
                WHITE,
                q,
                &[(0.6, 0.), (0.6, 2.), (0.9, 2.6), (0.6, 3.2), (0.6, 5.)],
                8,
            );
        }
    }
    s.block(WHITE, [p.x, p.y, 8., 7.4], 4.9, 5.8);
    s.gabled(ONION, [p.x, p.y, 8.8, 8.2], [5.7, 8.4]);
}
