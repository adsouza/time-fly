//! Pattadakal, where the Chalukya kings were crowned: temples of the north and the south side by
//! side. `+x` runs east.
use super::*;

const PLAN: Plan = Plan {
    mid: Vec2::new(-10., 168.),
    yaw: 90.,
};

pub(super) fn cluster(s: &mut Site) {
    let now = s.phase == Some("now");
    let c = if now { WEATHERED } else { SANDSTONE };
    // Virupaksha and Mallikarjuna, built by two queens who were sisters.
    southern(s, c, [-16., 108., 13.6, 13.], [0.6, 108., 17.4, 18.6], 17.6);
    southern(
        s,
        c,
        [-53.4, 128.6, 12., 13.],
        [-40.6, 129., 16.4, 16.4],
        16.,
    );
    southern(
        s,
        c,
        [-10.8, 173.6, 13.4, 11.4],
        [4., 173.4, 15., 17.6],
        15.,
    );
    bull_porch(s, c);
    yard(s, c, now);
    // Kashi Vishwanatha, Galaganatha, Jambulinga and Kadasiddheshwara have curved towers.
    for ([e, n], [l, w], [hall, wide], top) in [
        ([-46.4, 145.8], [7., 5.4], [5.4, 8.], 12.4),
        ([-13.6, 211.4], [9., 11.6], [3.4, 6.], 14.6),
        ([-33.4, 215.4], [4.6, 4.2], [3.4, 4.], 8.6),
        ([-26.8, 246.6], [4.4, 4.4], [3.4, 4.2], 8.4),
    ] {
        let p = PLAN.at(e, n);
        let side = f32::min(l, w);
        s.block(c, [p.x, p.y, l + 0.8, w + 0.8], 0., 0.8);
        s.block(c, [p.x, p.y, l, w], 0.8, 0.34 * top);
        s.curved_spire(c, p, 0.34 * top, [0.92 * side, 0.66 * top]);
        let x = p.x + 0.5 * (l + hall);
        s.block(c, [x, p.y, hall, wide], 0., 0.3 * top);
        s.block(
            SHADE,
            [x + 0.5 * hall, p.y, 0.1, 1.1],
            0.8,
            0.8 + 0.18 * top,
        );
    }
    let p = PLAN.at(-5.6, 192.3);
    s.block(c, [p.x, p.y, 8., 5.], 0., 3.6);
    if !now {
        return;
    }
    // Mown lawns and a few trees since the houses were moved away.
    s.forest([0., 0., 108., 160.], s.steps(24, 18, 10), [5., 9.], |p| {
        let near = |e: f32, n: f32, r: f32| p.distance(PLAN.at(e, n)) < r;
        let busy = near(-4., 108., 36.)
            || near(22., 108., 26.)
            || near(-46., 130., 27.)
            || near(-3., 173., 22.)
            || near(-13., 205., 20.)
            || near(-30., 215., 12.)
            || near(-26., 246., 12.);
        (!busy).then_some(0.)
    });
}

const WEATHERED: Colour = [176, 134, 104];

/// A temple with a storeyed tower at the back and a wide hall with three porches in front.
fn southern(s: &mut Site, c: Colour, back: [f32; 4], hall: [f32; 4], top: f32) {
    let p = PLAN.at(back[0], back[1]);
    let q = PLAN.at(hall[0], hall[1]);
    s.block(c, [p.x, p.y, back[2] + 0.8, back[3] + 0.8], 0., 1.6);
    s.block(c, [p.x, p.y, back[2], back[3]], 1.6, 6.);
    s.storeyed_tower(c, p, [0.74 * back[2], 0.74 * back[2]], [6., top], 3);
    let [l, w] = [hall[2], hall[3]];
    s.block(c, [q.x, q.y, l + 0.8, w + 0.8], 0., 1.6);
    s.block(c, [q.x, q.y, l, w], 1.6, 5.8);
    s.block(c, [q.x, q.y, l + 1., w + 1.], 5.8, 6.6);
    s.block(c, [q.x, q.y, 0.7 * l, 0.7 * w], 6.6, 7.4);
    if s.near() {
        for side in [-1., 1.] {
            for i in 0..4 {
                let u = q.x + l * (0.25 * i as f32 - 0.375);
                let v = q.y + side * 0.5 * w;
                s.block(SHADE, [u, v, 1., 0.12], 2.8, 4.6);
                s.block(c, [u + 0.125 * l, v, 0.6, 0.6], 1.6, 5.8);
            }
        }
        s.little_shrines(c, q, [l, w], [6.6, 1.3]);
    }
    for (x, z, l, w) in [
        (0.5 * l + 2., 0., 4.4, 5.4),
        (0., 0.5 * w + 1.8, 5.4, 4.),
        (0., -0.5 * w - 1.8, 5.4, 4.),
    ] {
        s.pillared(c, [q.x + x, q.y + z, l, w], [1.6, 5.4], [2, 2]);
    }
}

fn bull_porch(s: &mut Site, c: Colour) {
    let p = PLAN.at(23., 110.);
    s.pillared(c, [p.x, p.y, 7.4, 8.6], [1.6, 5.8], [3, 3]);
    s.bull([60, 58, 58], p, Vec2::NEG_X, 1.6, 2.2);
}

/// The wall round Virupaksha, with its gate toward the river.
fn yard(s: &mut Site, c: Colour, now: bool) {
    let at = PLAN.span([-32., 41.], [92., 126.]);
    let [x, z, l, w] = at;
    for side in [-1., 1.] {
        let v = z + side * 0.5 * (w - 1.);
        let u = x + side * 0.5 * (l - 1.);
        if now {
            s.broken(c, [x, v, l, 1.], 0., 2.2);
        } else {
            s.block(c, [x, v, l, 1.], 0., 3.6);
        }
        if side < 0. {
            s.block(c, [u, z, 1., w], 0., 2.8);
        } else {
            for half in [-1., 1.] {
                let part = 0.5 * (w - 8.);
                let v = z + half * 0.5 * (8. + part);
                s.block(c, [u, v, 1., part], 0., 2.8);
            }
            s.pillared(c, [u, z, 5., 8.], [0.8, 4.6], [2, 3]);
        }
    }
}
