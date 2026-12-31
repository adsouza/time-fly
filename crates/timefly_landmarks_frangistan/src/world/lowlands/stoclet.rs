//! The Stoclet Palace: a house like a jewel box, white marble with a dark rope of metal along every edge,
//! which climbs in steps to four copper men who hold up a ball of flowers. `+z` is the avenue.
use super::*;

const MARBLE: Colour = [232, 230, 222];
const EDGE: Colour = [66, 70, 62];
const GREEN: Colour = [104, 148, 128];
const GLASS: Colour = [58, 66, 74];

pub(super) fn palace(s: &mut Site) {
    s.block(TURF, [0., 0., 72., 34.], 0., 0.62);
    s.block(FLAGS, [6., 11.5, 50., 9.], 0., 0.74);
    // The house, the wing for the servants, and the wall of the avenue.
    slab(s, [-6., -2., 36., 13.], 0., 10.4);
    slab(s, [-6., -3., 30., 11.], 10.4, 13.2);
    slab(s, [22., -0.5, 20., 11.], 0., 7.6);
    slab(s, [29., 7., 10., 7.], 0., 5.4);
    // The stair rises in a box of its own, with one window as tall as the house.
    slab(s, [-15., 5., 7., 7.], 0., 15.);
    tower(s, Vec2::new(-15., 5.));
    windows(s);
    garden_side(s);
    porch(s);
    for i in 0..s.steps(16, 12, 8) {
        let x = -33. + 4.4 * i as f32;
        if (-20. ..-9.).contains(&x) {
            continue;
        }
        let p = Vec2::new(x, 15.4);
        s.post(LEAVES[0], p, &[(0.8, 0.2), (0.95, 2.), (0., 4.6)], 6);
    }
}

/// A box of thin marble with metal along its edges.
fn slab(s: &mut Site, plan: [f32; 4], lo: f32, hi: f32) {
    let [x, z, l, w] = plan;
    s.with_finish(Finish::Stone, |s| s.block(MARBLE, plan, lo, hi));
    s.block(EDGE, [x, z, l + 0.3, w + 0.3], hi - 0.1, hi + 0.35);
    if !s.near() {
        return;
    }
    for i in 0..4 {
        let sx = if i % 2 == 0 { -0.5 } else { 0.5 };
        let sz = if i < 2 { -0.5 } else { 0.5 };
        let p = Vec2::new(x + sx * l, z + sz * w);
        s.block(EDGE, [p.x, p.y, 0.34, 0.34], lo, hi);
    }
}

/// A window in its own frame of metal.
fn framed(s: &mut Site, at: Vec3, out: Vec2, [w, h]: [f32; 2]) {
    s.light(
        EDGE,
        at - Vec3::Y * 0.2 + point(out * 0.03, 0.),
        out,
        [w + 0.4, h + 0.4],
        false,
    );
    let at = at + point(out * 0.08, 0.);
    s.light(GLASS, at, out, [w, h], false);
    if s.full() {
        let across = point(out.perp(), 0.);
        let bar = at + point(out * 0.05, 0.);
        for k in [-0.17, 0.17] {
            let p = bar + across * k * w;
            s.rod(MARBLE, p, p + Vec3::Y * h, 0.05);
        }
        let y = Vec3::Y * 0.66 * h;
        s.rod(
            MARBLE,
            bar + y - across * 0.5 * w,
            bar + y + across * 0.5 * w,
            0.05,
        );
    }
}

/// Steps of marble, a cage of metal with four men on its corners, and the ball of laurel.
fn tower(s: &mut Site, p: Vec2) {
    let mut y = 15.;
    for (w, h) in [(5.6, 1.4), (4.4, 1.2), (3.4, 1.)] {
        slab(s, [p.x, p.y, w, w], y, y + h);
        y += h;
    }
    for (i, side) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
        .into_iter()
        .enumerate()
    {
        let q = p + Vec2::new(side.0, side.1) * 1.3;
        copper_man(s, q, 17.6 - 0.1 * (i % 2) as f32);
    }
    let n = s.steps(12, 8, 6);
    s.post(EDGE, p, &[(0.9, y), (0.7, y + 1.6)], n);
    let c = y + 2.4;
    let ball: Vec<_> = (0..=6)
        .map(|i| {
            let a = PI * i as f32 / 6.;
            (1.1 * a.sin().max(0.), c - 1.1 * a.cos())
        })
        .collect();
    s.post(GREEN, p, &ball, n);
}

/// Franz Metzner's men look out to the four sides.
fn copper_man(s: &mut Site, p: Vec2, y: f32) {
    s.block(EDGE, [p.x, p.y, 0.9, 0.9], y - 0.6, y);
    let line = [
        (0.3, y),
        (0.26, y + 0.9),
        (0.4, y + 1.5),
        (0.14, y + 1.7),
        (0.2, y + 1.95),
        (0., y + 2.2),
    ];
    s.post(GREEN, p, &line, s.steps(8, 6, 4));
}

fn windows(s: &mut Site) {
    // To the avenue: few and high up on the ground floor, a row that breaks through the cornice above.
    for i in 0..5 {
        let x = -8.6 + 4.4 * i as f32;
        framed(s, Vec3::new(x, 5.4, 4.52), Vec2::Y, [2.2, 3.4]);
        framed(s, Vec3::new(x, 1.6, 4.52), Vec2::Y, [1.8, 2.]);
        if i % 2 == 0 {
            slab(s, [x, 2.6, 2.8, 2.2], 10.4, 13.8);
            framed(s, Vec3::new(x, 11., 3.72), Vec2::Y, [1.7, 2.]);
        }
    }
    framed(s, Vec3::new(-15., 2.8, 8.52), Vec2::Y, [2.6, 10.6]);
    for i in 0..3 {
        let x = 16.6 + 3.8 * i as f32;
        framed(s, Vec3::new(x, 4.4, 5.02), Vec2::Y, [1.8, 2.]);
        framed(
            s,
            Vec3::new(26.4 + 2.6 * i as f32, 1.4, 10.52),
            Vec2::Y,
            [1.5, 2.4],
        );
    }
    for z in [-5.6, -1.4] {
        for y in [1.6, 6.] {
            framed(s, Vec3::new(-24.02, y, z), Vec2::NEG_X, [2.2, 2.8]);
        }
    }
    for z in [-3.4, 2.4] {
        framed(s, Vec3::new(32.02, 2., z), Vec2::X, [1.8, 3.4]);
    }
}

/// To the garden two round bays reach up through both floors, with the hall between them.
fn garden_side(s: &mut Site) {
    let z = -8.5;
    let n = s.steps(14, 10, 6);
    for x in [-17.5, 5.5] {
        s.with_finish(Finish::Stone, |s| {
            s.post(MARBLE, Vec2::new(x, z), &[(3.4, 0.), (3.4, 9.6)], n)
        });
        s.post(EDGE, Vec2::new(x, z), &[(3.55, 9.6), (3.55, 10.)], n);
        for k in -1..=1 {
            let a = 0.75 * k as f32;
            let out = Vec2::new(a.sin(), -a.cos());
            let p = Vec2::new(x, z) + out * 3.34;
            for y in [1.4, 5.8] {
                framed(s, point(p, y), out, [1.7, 3.]);
            }
        }
    }
    for i in 0..4 {
        let x = -11.4 + 3.6 * i as f32;
        framed(s, Vec3::new(x, 1., -8.52), Vec2::NEG_Y, [2.4, 4.]);
        framed(s, Vec3::new(x, 6.2, -8.52), Vec2::NEG_Y, [2.4, 2.8]);
    }
    for i in 0..4 {
        framed(
            s,
            Vec3::new(15.6 + 4. * i as f32, 1.6, -6.02),
            Vec2::NEG_Y,
            [1.8, 3.6],
        );
    }
    s.block(FLAGS, [-6., -12.6, 34., 7.], 0., 0.76);
}

/// A covered way from the avenue to the door, with a goddess on its roof.
fn porch(s: &mut Site) {
    for z in [6.4, 9.8, 13.2] {
        for x in [-6.6, -2.4] {
            s.block(MARBLE, [x, z, 0.6, 0.6], 0.3, 4.2);
        }
    }
    slab(s, [-4.5, 9.4, 5.4, 9.], 4.1, 4.8);
    let p = Vec2::new(-4.5, 13.);
    s.block(MARBLE, [p.x, p.y, 1., 1.], 4.8, 5.6);
    s.post(
        GREEN,
        p,
        &[
            (0.3, 5.6),
            (0.2, 6.6),
            (0.3, 7.2),
            (0.1, 7.4),
            (0.16, 7.65),
            (0., 7.9),
        ],
        6,
    );
}
