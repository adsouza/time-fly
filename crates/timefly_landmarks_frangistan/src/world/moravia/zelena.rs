//! The pilgrims' church of St John of Nepomuk on Zelená hora, by Jan Santini Aichel. The saint was drowned
//! and five stars came up on the water, so everything here is in fives.
use super::*;

const WALL: Colour = [240, 234, 218];
const TRIM: Colour = [214, 204, 180];
const ROOF: Colour = [134, 84, 68];

fn spoke(i: usize, half: f32) -> Vec2 {
    Vec2::from_angle(TAU * (i as f32 + half) / 5.)
}

pub(super) fn church(s: &mut Site) {
    s.with_finish(Finish::Plaster, |s| {
        star(s);
        ring(s);
    });
    s.with_finish(Finish::Matte, |s| graves(s));
}

/// The church: five tall wedges with pointed windows, and five rounder, lower chapels between them.
fn star(s: &mut Site) {
    let mut line = Vec::new();
    for i in 0..5 {
        for (t, r) in [
            (-0.13, 8.6),
            (0.0, 14.4),
            (0.13, 8.6),
            (0.3, 8.2),
            (0.7, 8.2),
        ] {
            line.push(spoke(i, t) * r);
        }
    }
    s.polygon(WALL, &line, 0., 15.6);
    let wide: Vec<Vec2> = line.iter().map(|p| *p * 1.035).collect();
    s.polygon(TRIM, &wide, 14.8, 15.8);
    let n = line.len();
    for (k, y) in [(1.05, [15.8, 19.4, 0.62]), (0.65, [19.1, 26., 0.1])] {
        for i in 0..n {
            let [a, b] = [line[i], line[(i + 1) % n]];
            let quad = [
                point(a * k, y[0]),
                point(b * k, y[0]),
                point(b * y[2], y[1]),
                point(a * y[2], y[1]),
            ];
            face(s.m.part(ROOF), &quad, point((a + b).normalize() * 0.6, 1.));
        }
    }
    for i in 0..5 {
        let v = spoke(i, 0.5);
        let m = s.steps(14, 10, 8);
        s.post(WALL, v * 8.4, &[(4., 0.), (4., 9.)], m);
        s.post(ROOF, v * 8.4, &[(4.4, 9.), (3.2, 11.4), (0.4, 13.)], m);
        // A pointed window with three sides over each chapel.
        s.light(TRIM, point(v * 7.7, 10.6), v, [3., 3.8], true);
        s.light(PANE, point(v * 7.78, 10.9), v, [2.2, 3.2], true);
        s.light(TRIM, point(v * 12.36, 2.6), v, [2., 4.4], true);
        s.light(PANE, point(v * 12.44, 2.9), v, [1.4, 3.7], true);
        let u = spoke(i, 0.);
        for side in [-1., 1.] {
            let e = spoke(i, side * 0.13) * 8.6;
            let mid = 0.5 * (e + u * 14.4);
            let out = (u * 14.4 - e).perp().normalize() * side;
            s.light(TRIM, point(mid + out * 0.04, 3.), out, [2., 9.], true);
            s.light(PANE, point(mid + out * 0.1, 3.3), out, [1.3, 8.2], true);
        }
    }
    s.post(
        COPPER,
        Vec2::ZERO,
        &[(1.2, 25.2), (1., 27.), (0.2, 29.)],
        10,
    );
    for i in 0..5 {
        let v = spoke(i, 0.);
        s.rod(
            GOLD,
            point(Vec2::ZERO, 30.4),
            point(v * 1.1, 30.4 + 0.4),
            0.14,
        );
    }
    s.rod(GOLD, point(Vec2::ZERO, 28.4), point(Vec2::ZERO, 32.), 0.1);
}

/// The walk round it, in ten bent parts, with five gates and five chapels.
fn ring(s: &mut Site) {
    let corner = |i: usize| {
        let r = if i.is_multiple_of(2) { 35. } else { 30.5 };
        Vec2::from_angle(TAU * i as f32 / 10.) * r
    };
    for i in 0..10 {
        let [a, b] = [corner(i), corner((i + 1) % 10)];
        let mid = 0.5 * (a + b);
        let long = a.distance(b);
        let yaw = (b - a).to_angle();
        let out = mid.normalize();
        s.placed(mid, yaw, |s| {
            // The outer wall is closed; arches open to the church.
            let side = if (b - a).perp().dot(out) > 0. {
                1.
            } else {
                -1.
            };
            s.block(WALL, [0., side * 1.9, long, 0.6], 0., 4.6);
            s.block(WALL, [0., 0., long, 4.2], 4.1, 4.9);
            s.taper(ROOF, [0., 0., long + 0.6, 5.4], 4.9, 8., [long, 0.2]);
            for u in bays(long, 5) {
                s.block(WALL, [u + 0.1 * long, -side * 1.9, 0.7, 0.6], 0., 4.4);
            }
        });
        let gate = i % 2 == 1;
        s.placed(a, a.to_angle(), |s| {
            let [half, top, tip] = if gate {
                [3.2, 6.6, 13.]
            } else {
                [3.8, 7.6, 16.4]
            };
            let n = if gate { 4 } else { 5 };
            s.placed(Vec2::ZERO, 0.25 * PI, |s| {
                s.post(
                    WALL,
                    Vec2::ZERO,
                    &[(1.35 * half, 0.), (1.35 * half, top)],
                    n,
                );
                let roof = [(1.5 * half, top), (0.8 * half, top + 2.6), (0.1, tip)];
                s.post(ROOF, Vec2::ZERO, &roof, n);
            });
            if gate {
                let at = Vec3::new(half + 0.05, LOW, 0.);
                s.light(TRIM, at - Vec3::X * 0.02, Vec2::X, [3.2, 4.6], false);
                s.light(OAK, at + Vec3::X * 0.06, Vec2::X, [2.4, 4.], false);
            }
            for k in 0..5 {
                let v = Vec2::from_angle(TAU * k as f32 / 5.);
                s.rod(
                    GOLD,
                    Vec3::new(0., tip + 0.6, 0.),
                    point(v * 0.7, tip + 0.8),
                    0.08,
                );
            }
            s.rod(
                GOLD,
                Vec3::new(0., tip - 0.3, 0.),
                Vec3::new(0., tip + 1.6, 0.),
                0.06,
            );
        });
    }
}

fn graves(s: &mut Site) {
    if !s.near() {
        return;
    }
    for i in 0..40 {
        let a = TAU * i as f32 / 40.;
        let r = 21. + 3.4 * (i % 2) as f32;
        let v = Vec2::from_angle(a + 0.05);
        s.placed(v * r, a, |s| {
            s.block([150, 148, 146], [0., 0., 1.9, 0.9], 0., LOW + 0.1);
            s.block([110, 108, 108], [-1., 0., 0.24, 0.9], LOW, 1.6);
        });
    }
}
