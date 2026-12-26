//! Mapungubwe, a flat-topped hill of sandstone over the Limpopo with cliffs all round. From about
//! 1220 a king lived on it, out of sight of the people in the town below.
//!
//! `+x` is east, `+z` south.
use super::*;

const ROCK: Colour = [192, 142, 102];
const SHADE: Colour = [156, 110, 80];
const DEEP: Colour = [112, 80, 62];
/// The ends of the hill's middle line, how far its edge stands from it, and its height.
const LINE: [Vec2; 2] = [Vec2::new(-98., -44.), Vec2::new(98., 46.)];
const WIDE: f32 = 32.;
const HIGH: f32 = 31.;

/// How far along the hill's line `p` lies, from 0 to 1, and how far off it.
fn off_line(p: Vec2) -> (f32, f32) {
    let [a, b] = LINE;
    let u = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0., 1.);
    (u, p.distance(a.lerp(b, u)))
}

/// The height of the flat top at `p`.
fn top(p: Vec2) -> f32 {
    HIGH + 0.7 * bump(p)
}

fn rock(p: Vec3) -> f32 {
    let q = p.xz();
    let (u, off) = off_line(q);
    let ragged = 4. * bump(q * 1.7) + 1.6 * (0.45 * q.x + 0.3 * q.y).sin();
    // Beds of harder stone stand out of the cliff.
    let ledge = 0.9 * (0.75 * p.y).sin();
    let edge = WIDE + ragged - 5. * (2. * u - 1.).powi(2) + ledge;
    let cliff = off - edge - 0.12 * (HIGH - p.y);
    let mut d = -melt(-cliff, top(q) - p.y, 1.8);
    // Fallen rock along the foot.
    let scree = 0.62 * (off - edge - 25. + 2.1 * p.y);
    d = melt(d, scree, 3.);
    // The cleft in the southern side by which people climbed.
    let cleft = (q.x + 14.).abs() - 1.7;
    let floor = STAIR[0].y + (STAIR[0].z - p.z) * climb() - p.y;
    carve(d, cleft.max(floor).max(4. - q.y), 0.6)
}

/// The foot and head of the climb.
const STAIR: [Vec3; 2] = [Vec3::new(-14., 3., 50.), Vec3::new(-14., HIGH - 0.4, 12.)];

/// How steeply the climb rises.
fn climb() -> f32 {
    (STAIR[1].y - STAIR[0].y) / (STAIR[0].z - STAIR[1].z)
}

pub(super) fn hill(s: &mut Site) {
    let cell = [3.2, 5.2, 10.][s.steps(0, 1, 2)];
    let half = Vec2::new(172., 118.);
    s.rock_skin(
        rock,
        [point(-half, -2.), point(half, HIGH + 4.)],
        cell,
        [DEEP, SHADE, ROCK],
        Some((HIGH - 4., [176, 152, 104])),
    );
    s.solid_rock(half, HIGH + 3., 6., rock);
    let stage = s.phase.unwrap_or("now");
    steps(s, stage == "now");
    if stage == "town" {
        court(s);
        town(s);
    }
    walls(s, stage == "town");
    for i in 0..11 {
        let a = 0.57 * i as f32 + 0.2;
        let p = Vec2::from_angle(a) * Vec2::new(150., 98.);
        if off_line(p).1 > WIDE + 24. {
            if i % 4 == 1 {
                baobab(s, point(p, 0.), 13. + 5. * spread(i), 2.6, true);
            } else {
                s.tree(p, 0., 6. + 5. * spread(i));
            }
        }
    }
}

/// Poles across the cleft for steps; today a wooden stair with a rail.
fn steps(s: &mut Site, now: bool) {
    let n = s.steps(34, 17, 0);
    for i in 0..n {
        let p = STAIR[0].lerp(STAIR[1], (i as f32 + 0.5) / n as f32);
        let wide = if now { 1.8 } else { 2.6 };
        s.block(
            POLE,
            [p.x, p.z, wide, if now { 0.7 } else { 0.24 }],
            p.y + 0.1,
            p.y + 0.4,
        );
    }
    if now {
        for x in [-0.95, 0.95] {
            let up = Vec3::new(x, 1.4, 0.);
            s.rod(POLE, STAIR[0] + up, STAIR[1] + up, 0.06);
        }
    }
}

/// The king's houses on the hilltop: his own, those of his wives, and the house where guests waited.
fn court(s: &mut Site) {
    for (i, [x, z, r]) in [
        [-52., -24., 4.6],
        [-64., -34., 3.2],
        [-42., -34., 3.],
        [-68., -20., 2.6],
        [-28., -8., 3.],
        [8., 0., 4.],
        [18., 12., 3.],
        [22., -2., 2.6],
        [52., 22., 3.2],
        [66., 34., 2.8],
        [44., 30., 2.6],
    ]
    .into_iter()
    .enumerate()
    {
        let p = Vec2::new(x, z);
        house(s, p, top(p) - 0.5, r, i);
    }
}

fn house(s: &mut Site, p: Vec2, lo: f32, r: f32, i: usize) {
    let c = if i.is_multiple_of(3) {
        [184, 138, 98]
    } else {
        DAGA
    };
    hut(s, [c, STRAW], p, lo, [r, 2.1, 1.15 * r]);
}

/// The town of five thousand people, in rings round open yards for the cattle.
fn town(s: &mut Site) {
    for i in 0..86 {
        let a = 2.4 * i as f32;
        let p = Vec2::from_angle(a) * Vec2::new(162., 110.) * (0.5 + 0.5 * spread(i * 7)).sqrt();
        let (_, off) = off_line(p);
        if off < WIDE + 29. || (p.x + 14.).abs() < 6. && p.y > 0. {
            continue;
        }
        if (0..i).any(|k| {
            let q = Vec2::from_angle(2.4 * k as f32)
                * Vec2::new(162., 110.)
                * (0.5 + 0.5 * spread(k * 7)).sqrt();
            q.distance(p) < 8.
        }) {
            continue;
        }
        house(s, p, 0., 2.3 + 0.9 * spread(i), i);
    }
}

/// Low curved walls of stone, by the king's house and at the foot of the climb.
fn walls(s: &mut Site, whole: bool) {
    s.with_finish(Finish::Stone, |s| {
        for (at, r, [a, b], ground) in [
            (Vec2::new(-52., -24.), 9.5, [0.3, 3.6], true),
            (Vec2::new(10., 2.), 8., [3.4, 6.2], true),
            (Vec2::new(-26., 66.), 9., [0.6, 3.9], false),
        ] {
            let n = s.steps(14, 9, 5);
            for k in 0..n {
                if !whole && k % 5 == 3 {
                    continue;
                }
                let on = |k: usize| at + Vec2::from_angle(a + (b - a) * k as f32 / n as f32) * r;
                let mid = 0.5 * (on(k) + on(k + 1));
                let lo = if ground { top(mid) - 1. } else { -0.4 };
                let high = if whole { 1.6 } else { 0.7 + 0.6 * spread(k) };
                let up = if ground { lo + 1. } else { 0. };
                segment(&mut s.m, SHADE, on(k), on(k + 1), lo, up + high, 0.9);
            }
        }
    });
}
