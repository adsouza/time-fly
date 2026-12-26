//! Koutammakou, where the Batammariba, "those who shape the earth", build each family a small
//! castle: rooms below for the cows, a terrace above to sleep on, granaries for towers.
//!
//! `+x` is east, `+z` south.
use super::*;

const EARTH: Colour = [176, 122, 84];
const DARK: Colour = [146, 98, 68];

/// Each house: where it stands, and which way its door looks, in degrees from `+x` toward `+z`.
const HOMES: [[f32; 3]; 6] = [
    [0., 0., 190.],
    [-31., 24., 172.],
    [28., 27., 184.],
    [-27., -33., 176.],
    [33., -23., 195.],
    [5., 45., 180.],
];

pub(super) fn hamlet(s: &mut Site) {
    let n = if s.phase == Some("early") {
        4
    } else {
        HOMES.len()
    };
    s.with_finish(Finish::Plaster, |s| {
        for (i, [x, z, way]) in HOMES.into_iter().take(n).enumerate() {
            s.placed(Vec2::new(x, z), way.to_radians(), |s| castle(s, i));
        }
        // Baobabs, and heaps of stalks after the harvest.
        for (i, [x, z]) in [[-8., -22.], [20., 5.], [-44., -4.]]
            .into_iter()
            .enumerate()
        {
            baobab(s, Vec2::new(x, z), 11. + 2.5 * spread(i * 7));
        }
        for i in 0..8 {
            let p = radial(i, 8) * (18. + 10. * spread(i * 5)) + Vec2::new(2., 4.);
            let r = 0.9 + 0.5 * spread(i);
            s.post(
                STRAW,
                p,
                &[(r, 0.), (0.7 * r, 1.6), (0., 2.6)],
                s.steps(8, 6, 4),
            );
        }
    });
}

/// One takienta, its door toward `+x`: towers joined by a wall, a terrace inside, two granaries
/// with straw hats in front.
fn castle(s: &mut Site, seed: usize) {
    let n = 8;
    let around =
        |i: usize| Vec2::from_angle(TAU * (i as f32 + 0.5) / n as f32) * Vec2::new(4.5, 4.9);
    let sides = s.steps(14, 9, 6);
    let deck = 2.5;
    for i in 0..n {
        let p = around(i);
        let front = i == 0 || i == n - 1;
        let r = if front {
            1.35
        } else {
            1.05 + 0.35 * spread(seed * 11 + i)
        };
        let h = if front {
            4.5
        } else {
            2.9 + 1.3 * spread(seed * 5 + i * 3)
        };
        let line = [
            (1.06 * r, 0.),
            (0.9 * r, 0.7 * h),
            (r, 0.86 * h),
            (0.7 * r, h),
        ];
        s.post(EARTH, p, &line, sides);
        if front {
            s.post(
                STRAW,
                p,
                &[(1.5 * r, h - 0.45), (0.7 * r, h + 0.8), (0., h + 1.9)],
                sides,
            );
        } else if i % 3 == 1 {
            s.post(STRAW_DARK, p, &[(1.35 * r, h - 0.3), (0., h + 1.2)], sides);
        }
        if s.near() {
            s.post(DARK, p, &[(1.12 * r, 0.), (1.08 * r, 0.75)], sides);
        }
        if i + 1 < n {
            mudwall(s, EARTH, [p, around(i + 1)], 0.45, [0., deck + 0.55]);
        }
    }
    // The terrace, with a hole to crawl through and pots in a row.
    let ring: Vec<_> = (0..n).map(|i| around(i) * 0.95).collect();
    s.polygon(DARK, &ring, 0., deck);
    if s.near() {
        s.post(
            SOOT,
            Vec2::new(-0.8, 0.6),
            &[(0.35, deck), (0.35, deck + 0.05)],
            8,
        );
        for k in 0..3 {
            let p = Vec2::new(-2., -1.6 + k as f32);
            s.post(
                DARK,
                p,
                &[(0.2, deck), (0.32, deck + 0.3), (0.2, deck + 0.55)],
                sides,
            );
        }
        s.rod(
            PALM,
            Vec3::new(1.4, deck, 2.6),
            Vec3::new(2.6, 4.2, 3.2),
            0.12,
        );
    }
    door(s, around(0).x);
    altars(s, seed);
}

/// The front between the two granaries: a door with a brow of earth, and lines scratched in it by
/// hand, the same ones the people wear on their skin.
fn door(s: &mut Site, x: f32) {
    s.block(EARTH, [x, 0., 0.7, 2.6], 0., 3.5);
    s.panel(
        NIGHT,
        Vec2::new(x + 0.35, 0.),
        Vec2::X,
        [0.9, 1.6],
        LOW - 0.4,
    );
    if !s.near() {
        return;
    }
    s.block(DARK, [x + 0.5, 0., 0.5, 1.7], 2., 2.25);
    for k in 0..4 {
        s.block(
            DARK,
            [x + 0.37, 0., 0.06, 2.3],
            2.45 + 0.24 * k as f32,
            2.53 + 0.24 * k as f32,
        );
    }
}

/// Cones of earth before the door for the family's dead.
fn altars(s: &mut Site, seed: usize) {
    for k in 0..4 {
        let p = Vec2::new(7.6 + 0.8 * spread(seed + k), -2.4 + 1.6 * k as f32);
        let h = 0.7 + 0.7 * spread(seed * 3 + k);
        s.post(
            EARTH,
            p,
            &[(0.5, 0.), (0.34, 0.6 * h), (0., h)],
            s.steps(8, 6, 4),
        );
    }
}

/// A fat grey trunk with hardly any leaves.
fn baobab(s: &mut Site, p: Vec2, h: f32) {
    let bark = [142, 126, 114];
    let r = 0.13 * h;
    let line = [
        (1.2 * r, 0.),
        (r, 0.2 * h),
        (0.8 * r, 0.5 * h),
        (0.3 * r, 0.62 * h),
    ];
    s.post(bark, p, &line, s.steps(12, 8, 5));
    for i in 0..s.steps(7, 6, 4) {
        let way = Vec2::from_angle(2.4 * i as f32);
        let a = point(p + way * 0.3 * r, 0.46 * h + 0.02 * h * i as f32);
        let b = point(p + way * 0.3 * h, (0.74 + 0.03 * i as f32) * h);
        s.rod(bark, a, b, 0.26 * r);
        let leaf = [
            (0.02 * h, b.y - 0.05 * h),
            (0.11 * h, b.y),
            (0., b.y + 0.08 * h),
        ];
        s.post([110, 124, 72], b.xz(), &leaf, s.steps(7, 5, 4));
    }
}
