//! Ljubljana's Triple Bridge: a stone bridge of 1842 with two arches, which Jože Plečnik was asked to
//! make wider. He put a small bridge on each side of it instead. `+x` runs across to the old town, and
//! zero is the water.
use super::*;

const LIMESTONE: Colour = [212, 206, 192];
const CONCRETE: Colour = [226, 220, 206];
const QUAY: Colour = [176, 168, 150];
const TOP: f32 = 4.6;

pub(super) fn bridges(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        middle(s);
        for end in [-1., 1.] {
            // The stone banks that the arches spring from.
            let x = end * 15.4 - 1.6;
            s.block(QUAY, [x, 0., 3., 46.], s.foot(-1.), 3.4);
        }
    });
    if s.phase == Some("old") {
        s.with_finish(Finish::PaintedSteel, |s| {
            for side in [-1., 1.] {
                let z = side * 4.8;
                s.block(DARK, [-1.6, z, 30., 0.1], TOP + 1., TOP + 1.1);
                for u in bays(30., 24) {
                    s.block(DARK, [u - 1.6, z, 0.1, 0.1], TOP, TOP + 1.);
                }
            }
        });
        return;
    }
    balusters(s, [Vec2::new(-16.6, -4.8), Vec2::new(13.4, -4.8)], TOP);
    balusters(s, [Vec2::new(-16.6, 4.8), Vec2::new(13.4, 4.8)], TOP);
    for [a, b] in [
        [Vec2::new(-14.4, 13.2), Vec2::new(14.4, 11.1)],
        [Vec2::new(-10.6, -19.4), Vec2::new(15.6, -9.5)],
    ] {
        let along = b - a;
        s.placed(0.5 * (a + b), along.y.atan2(along.x), |s| {
            beside(s, along.length());
        });
    }
}

/// The bridge of 1842: two flat arches on one pier in the river.
fn middle(s: &mut Site) {
    for x in [-8.4, 5.2] {
        s.bay(
            LIMESTONE,
            Vec2::new(x, 0.),
            s.foot(-1.),
            [11.6, TOP - 0.9, TOP],
            [2., 10.],
            false,
        );
    }
    for side in [-1., 1.] {
        let q = Vec2::new(-1.6, side * 5.);
        s.post(LIMESTONE, q, &[(1.3, -1.), (1.3, 3.), (0.3, 3.8)], 10);
    }
    s.block(FLAGS, [-1.6, 0., 34., 9.2], TOP - 0.1, TOP + 0.05);
    s.block(LIMESTONE, [-1.6, 0., 30., 10.4], TOP - 0.7, TOP - 0.4);
}

/// One of the two bridges for people on foot, with a stair down to the terrace by the water.
fn beside(s: &mut Site, long: f32) {
    let wide = 5.;
    s.bay(
        CONCRETE,
        Vec2::ZERO,
        s.foot(-1.),
        [long - 6., TOP - 0.8, TOP],
        [6., wide],
        false,
    );
    s.block(FLAGS, [0., 0., long, wide - 0.8], TOP - 0.1, TOP + 0.05);
    for side in [-1., 1.] {
        let z = side * 0.5 * (wide - 0.3);
        let half = 0.5 * long;
        balusters(s, [Vec2::new(-half, z), Vec2::new(half, z)], TOP);
    }
}

/// A rail of fat stone bottles with a lamp of three globes at each end and in the middle.
fn balusters(s: &mut Site, [a, b]: [Vec2; 2], y: f32) {
    s.strip(CONCRETE, [a, b], [y, y + 0.16], 0.4);
    s.strip(CONCRETE, [a, b], [y + 0.86, y + 1.02], 0.4);
    let n = s.steps(48, 24, 8);
    let r = if s.near() { 0.12 } else { 0.18 };
    for i in 0..n {
        let p = a.lerp(b, (i as f32 + 0.5) / n as f32);
        s.post(
            CONCRETE,
            p,
            &[
                (0.6 * r, y + 0.1),
                (r, y + 0.38),
                (0.5 * r, y + 0.8),
                (0.8 * r, y + 0.9),
            ],
            6,
        );
    }
    for t in [0.02, 0.5, 0.98] {
        let p = a.lerp(b, t);
        s.block(CONCRETE, [p.x, p.y, 0.7, 0.7], y, y + 1.3);
        s.post(CONCRETE, p, &[(0.16, y + 1.3), (0.1, y + 3.4)], 8);
        for (dx, up) in [(-0.5, 0.), (0.5, 0.), (0., 0.5)] {
            let q = p + dx * (b - a).normalize();
            s.cupola(LIME, q, y + 3.2 + up, 0.24, 0.34);
        }
    }
}
