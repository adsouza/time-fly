//! Porzhensky Pogost by Lake Kenozero: a church of logs, a bell tower, and a fence with small gate towers
//! round them both, where no one lives any more. `+x` is where the altar looks.
use super::*;

pub(super) fn pogost(s: &mut Site) {
    let old = s.phase == Some("now");
    s.block(GRASS, [0., 0., 56., 48.], 0., 0.62);
    let foot = 0.5;
    // The church: the tall middle, the altar, the dining room.
    log_box(s, [2., 0., 8.4, 8.4], [foot, 9.]);
    log_box(s, [8.6, 0., 4.6, 5.6], [foot, 5.]);
    log_box(s, [-7., 0., 9.2, 8.8], [foot, 4.6]);
    s.gabled(SHAKES, [2., 0., 10.4, 10.4], [8.9, 14.]);
    s.gabled(SHAKES, [8.8, 0., 6., 7.], [4.9, 7.6]);
    s.gabled(SHAKES, [-7.2, 0., 11., 10.8], [4.5, 8.2]);
    for (p, lo, r) in [
        (Vec2::new(2., 0.), 13.4, 0.9),
        (Vec2::new(8.6, 0.), 7.2, 0.6),
    ] {
        s.post(LOG, p, &[(0.62 * r, lo), (0.62 * r, lo + 1.7)], 8);
        s.onion(SHAKES, p, lo + 1.6, [r, 2.4 * r], 0.42);
        cross(s, p, lo + 1.5 + 2.4 * r, 1.3);
    }
    // The bell tower: a box, eight sides, an open floor and a tent.
    let b = Vec2::new(-15., 0.);
    log_box(s, [b.x, b.y, 5.6, 5.6], [foot, 7.]);
    s.post(
        LOG,
        b,
        &[(3., 6.9), (3., 11.), (3.5, 11.6), (3.5, 12.), (0., 12.)],
        8,
    );
    for i in 0..8 {
        let v = Vec2::from_angle(std::f32::consts::FRAC_PI_4 * i as f32);
        s.post(LOG, b + 2.8 * v, &[(0.2, 11.9), (0.2, 14.4)], 6);
    }
    s.post(SHAKES, b, &[(3.9, 14.2), (0.4, 20.4)], 8);
    s.onion(SHAKES, b, 20.2, [0.62, 1.5], 0.42);
    cross(s, b, 21.5, 1.2);
    for (at, v) in [
        (Vec2::new(2., 4.2), Vec2::Y),
        (Vec2::new(-6., 4.4), Vec2::Y),
        (Vec2::new(2., -4.2), Vec2::NEG_Y),
    ] {
        for y in [2.4, 6.4] {
            if y > 5. && at.x < 0. {
                continue;
            }
            s.square_pane(DARK, point(at + 0.25 * v, y), v, [0.8, 1.]);
        }
    }
    s.square_pane(OAK, Vec3::new(b.x - 3.06, 0.8, 0.), Vec2::NEG_X, [1.5, 2.2]);
    // The fence: logs laid on boulders, with a small roof all the way and a gate tower in three sides.
    let [hx, hz] = [23., 18.];
    let line = [(-hx, -hz), (hx, -hz), (hx, hz), (-hx, hz)].map(Vec2::from);
    for i in 0..4 {
        let [a, p] = [line[i], line[(i + 1) % 4]];
        let mid = 0.5 * (a + p);
        let u = (p - a).normalize();
        for (k, [a, p]) in [[a, mid - 3. * u], [mid + 3. * u, p]]
            .into_iter()
            .enumerate()
        {
            // Two hundred years later a bit of it has fallen over.
            if old && i == 2 && k == 1 {
                logs(s, [a, a.lerp(p, 0.4)], [0.7, 1.4]);
                continue;
            }
            logs(s, [a, p], [0.7, 2.4]);
            s.strip(SHAKES, [a, p], [2.3, 2.6], 1.5);
        }
        if i == 1 {
            logs(s, [mid - 3. * u, mid + 3. * u], [0.7, 2.4]);
            continue;
        }
        for k in [-2.6, 2.6] {
            let q = mid + k * u;
            s.block(LOG, [q.x, q.y, 1., 1.], 0.4, 4.2);
        }
        let size = if u.x.abs() > 0.5 {
            [7.6, 4.]
        } else {
            [4., 7.6]
        };
        s.taper(
            SHAKES,
            [mid.x, mid.y, size[0], size[1]],
            4.1,
            7.6,
            [0.8, 0.8],
        );
        s.onion(SHAKES, mid, 7.5, [0.5, 1.2], 0.42);
        cross(s, mid, 8.5, 0.9);
    }
    let firs = if old { 9 } else { 4 };
    for i in 0..firs {
        let v = Vec2::from_angle(0.5 + 0.69 * i as f32);
        s.tree(
            Vec2::new(26. * v.x.clamp(-0.98, 0.98), 22. * v.y),
            0.5,
            9. + 2. * (i % 3) as f32,
        );
    }
    if !old {
        for i in 0..7 {
            let c = [[176, 74, 60], [236, 232, 220], [86, 112, 150]][i % 3];
            s.figure(
                c,
                Vec2::new(-20. + 1.3 * i as f32, 9. + (i % 2) as f32),
                LOW,
                1.6,
            );
        }
    }
}
