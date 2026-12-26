//! Hor Nang U-sa on Phu Phrabat: a rock like a mushroom ten metres high, with a small walled room
//! under its cap and boundary stones set round it. `+x` runs east.
use super::*;

const ROCK: Colour = [140, 120, 102];
const DARKER: Colour = [104, 92, 82];
const LOW: f32 = 0.66;
/// The floor of the room, and the underside of the cap.
const FLOOR: f32 = 5.6;
const CAP: f32 = 7.9;

pub(super) fn tower(s: &mut Site) {
    let look = Look::of(s);
    s.block(TURF, [0., 0., 48., 48.], 0., 0.62);
    // The bare sandstone it stands on, worn in low steps.
    for (k, y) in [(20., LOW), (13., 1.05), (7., 1.4)] {
        s.polygon(ROCK, &worn(k, 0.86 * k, k as usize), 0.2, y);
    }
    rock(s);
    room(s, look);
    sema(s);
    let many = if look == Look::Now { 22 } else { 40 };
    s.jungle([0., 0., 44., 44.], many, |p| {
        (p.length() > 13.5).then_some(0.62)
    });
    // Other rocks lie about, tumbled off the same ledge.
    for (x, z, k) in [(-15., 12., 4.2), (16., 8., 3.2), (12., -16., 3.8)] {
        s.placed(Vec2::new(x, z), 0.4 * k, |s| {
            s.taper(ROCK, [0., 0., k, 0.7 * k], 0.3, 0.5 * k, [1.2 * k, 0.8 * k]);
            s.taper(
                DARKER,
                [0., 0., 1.2 * k, 0.8 * k],
                0.5 * k,
                0.7 * k,
                [k, 0.6 * k],
            );
        });
    }
    if look == Look::Now {
        s.block(PATH, [0., 19.6, 3., 8.], 0.3, 0.72);
        s.block(TIMBER, [3.6, 14.6, 1.6, 0.2], 1.4, 2.2);
        s.block(TIMBER, [3.6, 14.7, 0.16, 0.16], 0.5, 1.6);
    } else if look == Look::New {
        // Lamps before the holy rock.
        for side in [-1., 1.] {
            s.post(
                BRICK,
                Vec2::new(side * 3., 7.4),
                &[(0.3, 1.), (0.2, 1.7), (0.3, 1.8)],
                8,
            );
        }
    }
}

/// An uneven outline round the origin, `a` by `b`.
fn worn(a: f32, b: f32, seed: usize) -> Vec<Vec2> {
    (0..14)
        .map(|i| radial(i, 14) * Vec2::new(a, b) * (0.86 + 0.14 * spread(i * 3 + seed)))
        .collect()
}

/// The stem and its cap, in beds of softer and harder stone.
fn rock(s: &mut Site) {
    let n = 14;
    let bed = |half: [f32; 2], y: f32, seed: usize| -> Vec<Vec3> {
        (0..n)
            .map(|i| {
                let k = 0.9 + 0.1 * spread(i * 5 + seed);
                point(radial(i, n) * Vec2::from(half) * k, y)
            })
            .collect()
    };
    let stem = [
        ([3.5, 2.7], 1.),
        ([2.7, 2.1], 1.9),
        ([1.9, 1.5], 3.2),
        ([1.7, 1.4], 4.2),
        ([2.3, 1.9], 4.9),
        ([3.1, 2.5], 5.2),
        ([3.2, 2.6], FLOOR),
    ];
    let cap = [
        ([2.7, 2.2], CAP),
        ([3.6, 2.6], CAP + 0.4),
        ([3.7, 2.7], CAP + 1.3),
        ([3.3, 2.3], CAP + 1.9),
        ([2., 1.4], CAP + 2.3),
    ];
    for (beds, seed) in [(&stem[..], 1), (&cap[..], 30)] {
        for (i, w) in beds.windows(2).enumerate() {
            let c = if i % 3 == 1 { DARKER } else { ROCK };
            let [a, b] = [w[0], w[1]].map(|(half, y)| bed(half, y, seed + i / 2));
            for k in 0..n {
                let j = (k + 1) % n;
                let out = (a[k] + a[j]) * Vec3::new(1., 0., 1.);
                face(s.m.part(c), &[a[k], a[j], b[j], b[k]], out);
            }
            let half = Vec2::from(w[0].0).min(w[1].0.into()) * 1.8;
            let (lo, hi) = (w[0].1, w[1].1);
            let size = Vec3::new(half.x, hi - lo, half.y);
            s.m.collide(Vec3::new(0., 0.5 * (lo + hi), 0.), size);
        }
        let last = beds.len() - 1;
        let lid = |i: usize| bed(beds[i].0, beds[i].1, seed + i.saturating_sub(1) / 2);
        face(s.m.part(ROCK), &lid(last), Vec3::Y);
        face(s.m.part(ROCK), &lid(0), Vec3::NEG_Y);
    }
}

/// The room between stem and cap: walls of stacked blocks with a door and small windows.
fn room(s: &mut Site, look: Look) {
    let c = if look == Look::New { SANDSTONE } else { DARKER };
    let door = [0.8, 1.5];
    let window = [0.7, 1.1];
    let at = [0., 0., 4.4, 3.4];
    let y = [FLOOR, CAP];
    s.room(c, at, 0.35, y, [window, window, window, door]);
    // The sills of the windows.
    for side in [-1., 1.] {
        s.block(c, [side * 2.02, 0., 0.35, 0.7], FLOOR, FLOOR + 0.6);
    }
    s.block(c, [0., -1.52, 0.7, 0.35], FLOOR, FLOOR + 0.6);
    if look != Look::Lost {
        // A ladder up to the door.
        for side in [-1., 1.] {
            let x = 0.34 * side;
            s.beam(
                TIMBER,
                Vec3::new(x, 1.2, 4.),
                Vec3::new(x, FLOOR + 0.2, 2.5),
                0.06,
            );
        }
        for i in 0..s.steps(11, 11, 5) {
            let t = (i as f32 + 0.5) / s.steps(11, 11, 5) as f32;
            let (y, z) = (1.2 + (FLOOR - 1.2) * t, 4. - 1.5 * t);
            s.block(TIMBER, [0., z, 0.7, 0.07], y, y + 0.07);
        }
    }
}

/// Eight tall stones that mark out holy ground.
fn sema(s: &mut Site) {
    for k in 0..8 {
        let way = Vec2::from_angle(TAU * (k as f32 + 0.5) / 8.);
        let h = 1.7 + 1.1 * spread(k + 4);
        let leaf = [
            Vec2::new(-0.42, 0.),
            Vec2::new(0.42, 0.),
            Vec2::new(0.5, 0.7 * h),
            Vec2::new(0., h),
            Vec2::new(-0.5, 0.7 * h),
        ];
        let p = way * 9.6;
        s.crest(ROCK, point(p, 0.9), way, &leaf, 0.24);
        s.m.collide(point(p, 0.9 + 0.5 * h), Vec3::new(0.7, h, 0.7));
    }
}
