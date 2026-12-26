//! Diy-Gid-Biy, "the ruins of the chief's place": strongholds of dry stone on the ridges of the
//! Mandara Mountains, built before 1500 by nobody knows whom. This is the largest: platforms filled
//! with rubble and set one against another, stairs, a court, and passages.
//!
//! `+x` is east, `+z` south.
use super::*;

const FACE: Colour = [156, 140, 122];
const COURSE: Colour = [128, 114, 100];
const TOP: Colour = [172, 150, 118];
const GRASS: Colour = [150, 144, 88];

/// Each platform's middle, half its size, and its height.
const PLATFORMS: [([f32; 2], [f32; 2], f32); 9] = [
    ([12., -9.], [11., 8.], 5.6),
    ([23., 3.], [8., 9.], 4.6),
    ([16., 14.], [9., 7.], 3.6),
    ([2., 17.], [8., 5.5], 2.8),
    ([-12., 14.], [9., 7.], 3.4),
    ([-22., 3.], [8., 8.5], 4.2),
    ([-13., -10.], [10., 7.5], 5.),
    ([0., -15.], [6., 5.], 6.6),
    ([-1., -21.], [12., 4.], 2.2),
];

pub(super) fn ruins(s: &mut Site) {
    let old = s.phase == Some("now");
    s.with_finish(Finish::Stone, |s| {
        for (i, &(mid, half, high)) in PLATFORMS.iter().enumerate() {
            platform(
                s,
                mid.into(),
                half.into(),
                if old { high - 0.7 } else { high },
                i,
                old,
            );
        }
        court(s);
        stairs(s);
        terraces(s, old);
        if old {
            fallen(s);
        }
    });
    if !old {
        for [x, z, h] in [[13., -9., 5.6], [-14., -10., 5.], [22., 4., 4.6]] {
            hut(s, [FACE, STRAW], Vec2::new(x, z), h - 0.1, [2.3, 1.8, 2.5]);
        }
    }
    for i in 0..6 {
        let p = Vec2::from_angle(0.4 + 1.05 * i as f32) * Vec2::new(38., 32.);
        s.tree(p, 0., 4. + 3. * spread(i));
    }
}

/// A platform with a smooth face that leans in a little, course over course.
fn platform(s: &mut Site, mid: Vec2, half: Vec2, high: f32, seed: usize, old: bool) {
    let n = s.steps(26, 16, 10);
    let line = oval(half, n, 0.07, seed + 1);
    let rows = if s.near() {
        (high / 0.85).ceil() as usize
    } else {
        2
    };
    for k in 0..rows {
        let lean = 1. - 0.012 * k as f32 * 6. / rows as f32;
        let ring: Vec<_> = line.iter().map(|p| mid + *p * lean).collect();
        let c = if k % 2 == 0 { FACE } else { COURSE };
        let at = |k: usize| high * k as f32 / rows as f32;
        s.polygon(c, &ring, at(k), at(k + 1));
    }
    let cap: Vec<_> = line.iter().map(|p| mid + *p * 0.82).collect();
    s.polygon(
        if old { GRASS } else { TOP },
        &cap,
        high - 0.05,
        high + 0.15,
    );
    // A breast of stones round the edge.
    for (i, &a) in line.iter().enumerate() {
        let b = line[(i + 1) % line.len()];
        let h = if old {
            0.75 * spread(seed * 13 + i * 3)
        } else {
            0.75
        };
        if h > 0.2 {
            mudwall(
                s,
                COURSE,
                [mid + a * 0.89, mid + b * 0.89],
                0.6,
                [high - 0.1, high + h],
            );
        }
    }
    if s.near() && seed.is_multiple_of(2) {
        // A passage runs in under the platform.
        let way = -mid.normalize_or(Vec2::Y);
        let at = mid + way * half * 0.9;
        s.panel(SHADE, at + way * 0.6, way, [1., 1.5], 0.1);
        s.block(
            COURSE,
            [at.x + way.x * 0.5, at.y + way.y * 0.5, 1.9, 1.9],
            1.7,
            2.1,
        );
    }
}

/// The yard in the middle with its altar.
fn court(s: &mut Site) {
    s.post(
        FACE,
        Vec2::new(-1., 1.),
        &[(1.3, 0.), (1.2, 0.8), (0.9, 0.9)],
        s.steps(12, 8, 6),
    );
    for k in 0..3 {
        s.post(
            TOP,
            Vec2::new(-1.4 + 0.5 * k as f32, 1.),
            &[(0.16, 0.9), (0.22, 1.1), (0.1, 1.35)],
            s.steps(8, 5, 4),
        );
    }
    mudwall(
        s,
        FACE,
        [Vec2::new(-9., 5.), Vec2::new(-3., 9.)],
        0.8,
        [0., 1.7],
    );
    mudwall(
        s,
        FACE,
        [Vec2::new(9., 4.), Vec2::new(5., 9.)],
        0.8,
        [0., 1.7],
    );
}

/// The great stair up the north side, and a small one out of the court.
fn stairs(s: &mut Site) {
    s.climb(
        TOP,
        Vec3::new(0., 0., -31.),
        Vec3::new(0., 5.8, -18.5),
        3.4,
        0.,
    );
    for x in [-2.3, 2.3] {
        for (z, h) in [(-28., 1.7), (-24.5, 3.3), (-21., 5.)] {
            s.block(COURSE, [x, z, 0.9, 3.5], 0., h);
        }
    }
    s.climb(
        TOP,
        Vec3::new(-6., 0., 1.),
        Vec3::new(-14.6, 4., 1.),
        1.6,
        0.,
    );
}

/// Low walls that hold the slope round the stronghold.
fn terraces(s: &mut Site, old: bool) {
    let n = s.steps(40, 26, 14);
    for (k, r) in [Vec2::new(34., 27.), Vec2::new(39., 33.)]
        .into_iter()
        .enumerate()
    {
        let line = oval(r, n, 0.05, k + 9);
        for (i, &a) in line.iter().enumerate() {
            let b = line[(i + 1) % n];
            if a.y < 0. && a.x.abs() < 5. || old && spread(i * 7 + k) < 0.3 {
                continue;
            }
            mudwall(
                s,
                if i % 2 == 0 { FACE } else { COURSE },
                [a, b],
                0.8,
                [0., 0.9 + 0.3 * spread(i)],
            );
        }
    }
}

/// Stones that have slid off the north-east wall.
fn fallen(s: &mut Site) {
    for i in 0..s.steps(46, 26, 10) {
        let p = Vec2::new(18., -15.)
            + Vec2::from_angle(-1.9 + 1.9 * spread(i * 3)) * (3. + 8. * spread(i * 7));
        let r = 0.35 + 0.6 * spread(i);
        s.post(
            COURSE,
            p,
            &[(r, 0.), (0.8 * r, 0.6 * r), (0., r)],
            s.steps(6, 5, 4),
        );
    }
}
