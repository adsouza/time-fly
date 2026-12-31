//! The parish church of San Miguel. It was an ordinary one until a stonemason was sent some postcards of
//! churches in Europe and built all of them at once on the front.
use super::*;

const PINK: Colour = [214, 144, 118];
const DEEP: Colour = [190, 118, 94];
const PLAIN: Colour = [206, 180, 148];
const FRONT: f32 = -34.;

pub(super) fn parish(s: &mut Site) {
    let gothic = s.phase == Some("pink");
    let c = [PLAIN, tone(PLAIN, 16)];
    body(s, c, [FRONT + 6., 37.], [0., 7.], 15.);
    body(s, c, [8., 20.], [0., 14.], 14.);
    dome(
        s,
        [PLAIN, [200, 164, 104]],
        Vec2::new(14., 0.),
        6.,
        [15.6, 4., 6.],
    );
    s.block(PLAIN, [-4., 14., 20., 13.], 0., 9.);
    cornice(s, tone(PLAIN, 16), [-4., 14., 20., 13.], 9.);
    s.block(PAVING, [FRONT - 8., 0., 20., 44.], 0., 0.9);
    if gothic {
        front(s);
    } else {
        s.block(PLAIN, [FRONT + 5., 0., 3., 16.], 0., 17.);
        Front {
            x: FRONT + 3.5,
            z: 0.,
            wide: 4.4,
            rows: &[8., 14.4],
            stone: PINK,
            columns: 2,
        }
        .build(s);
        for (i, z) in [-10.8, 10.8].into_iter().enumerate() {
            let p = Vec2::new(FRONT + 7., z);
            if i == 0 || s.phase == Some("two") {
                Tower {
                    at: p,
                    half: 3.4,
                    foot: 16.,
                    wall: PLAIN,
                    trim: PINK,
                    tiers: &[Tier(3., 6., 1), Tier(2.4, 5., 1)],
                    bells: true,
                    cap: (PINK, 3.),
                }
                .build(s);
            } else {
                s.block(PLAIN, [p.x, p.y, 6.8, 6.8], 0., 15.);
            }
        }
    }
    for z in [-20., 20.] {
        laurel(s, Vec2::new(FRONT - 6., z), 6.);
    }
    folk(s, &[(-46., 4.), (-47., 5.), (-44., -9.), (-45., 12.)], 0.9);
}

/// The front of 1880 and after: a tall tower in the middle, two on each side of it, and points on everything.
fn front(s: &mut Site) {
    let x = FRONT + 4.;
    s.block(PINK, [x + 1., 0., 6., 26.], 0., 12.);
    s.block(PINK, [x, 0., 9., 9.], 0., 18.);
    // The door, under one pointed arch in another.
    for (k, [w, h]) in [[7., 14.], [5.8, 12.6], [4.6, 11.2]]
        .into_iter()
        .enumerate()
    {
        let c = if k % 2 == 0 { DEEP } else { PINK };
        s.light(
            c,
            Vec3::new(x - 4.52 - 0.05 * k as f32, 0.8, 0.),
            Vec2::NEG_X,
            [w, h],
            true,
        );
    }
    s.light(
        OAK,
        Vec3::new(x - 4.7, 0.8, 0.),
        Vec2::NEG_X,
        [3.2, 6.6],
        true,
    );
    s.light(
        PANE,
        Vec3::new(x - 4.7, 8., 0.),
        Vec2::NEG_X,
        [1.8, 3.4],
        true,
    );
    storeys(
        s,
        Vec2::new(x, 0.),
        4.5,
        18.,
        &[[4., 8.], [3.2, 7.], [2.3, 5.4]],
        9.,
    );
    for side in [-1., 1.] {
        let p = Vec2::new(x + 0.4, 9.6 * side);
        s.block(PINK, [p.x, p.y, 7., 7.], 0., 15.);
        s.light(
            DEEP,
            point(p - 3.52 * Vec2::X, 0.8),
            Vec2::NEG_X,
            [4., 8.4],
            true,
        );
        s.light(
            PANE,
            point(p - 3.6 * Vec2::X, 2.6),
            Vec2::NEG_X,
            [1.8, 5.4],
            true,
        );
        storeys(s, p, 3.5, 15., &[[3., 6.6], [2.2, 5.2]], 6.4);
        let q = Vec2::new(x + 1., 15. * side);
        s.block(PINK, [q.x, q.y, 4., 4.], 0., 11.);
        s.light(
            DEEP,
            point(q - 2.02 * Vec2::X, 1.),
            Vec2::NEG_X,
            [2.4, 6.],
            true,
        );
        storeys(s, q, 2., 11., &[[1.6, 4.4]], 4.6);
    }
}

/// Open storeys with pointed arches, each smaller than the last, with a point at every corner and a spire.
fn storeys(s: &mut Site, p: Vec2, half: f32, lo: f32, all: &[[f32; 2]], tip: f32) {
    let mut y = lo;
    let mut last = half;
    cornice(s, DEEP, [p.x, p.y, 2. * half, 2. * half], y);
    for &[h, high] in all {
        pinnacles(s, p, last - 0.2, y + 0.5, 0.62 * high);
        s.block(PINK, [p.x, p.y, 2. * h, 2. * h], y + 0.5, y + high);
        for v in SIDES {
            let q = p + h * v;
            s.light(DEEP, point(q, y + 0.9), v, [1.3 * h, 0.82 * high], true);
            s.light(
                DARK,
                point(q + 0.05 * v, y + 1.1),
                v,
                [0.95 * h, 0.72 * high],
                true,
            );
            // A little roof over each arch.
            let up = point(q + 0.1 * v, y + high + 0.5 * h);
            let w = 0.95 * h * v.perp();
            let foot = |t: f32| point(q + 0.1 * v + t * w, y + 0.86 * high);
            s.rod(DEEP, foot(-1.), up, 0.05 * h);
            s.rod(DEEP, foot(1.), up, 0.05 * h);
        }
        cornice(s, DEEP, [p.x, p.y, 2. * h, 2. * h], y + high);
        y += high;
        last = h;
    }
    pinnacles(s, p, last - 0.2, y + 0.5, 0.45 * tip);
    s.post(
        PINK,
        p,
        &[
            (0.95 * last, y + 0.4),
            (0.6 * last, y + 0.35 * tip),
            (0.12 * last, y + 0.94 * tip),
            (0., y + tip),
        ],
        8,
    );
    cross(s, p, y + 0.95 * tip, 0.2 * tip);
}

fn pinnacles(s: &mut Site, p: Vec2, h: f32, y: f32, high: f32) {
    for a in [-1., 1.] {
        for b in [-1., 1.] {
            let q = p + h * Vec2::new(a, b);
            let r = 0.13 * h + 0.16;
            s.post(
                DEEP,
                q,
                &[
                    (r, y),
                    (r, y + 0.5 * high),
                    (1.4 * r, y + 0.54 * high),
                    (0., y + high),
                ],
                4,
            );
        }
    }
}
