//! Alamut, the eagle's nest, on a rock 200 m over its valley: a castle of 860 that Hassan-i
//! Sabbah took in 1090 without a fight, and where his people kept stores for years, water in
//! tanks cut from the rock, and the best library in the mountains. The Mongols burned it in 1256.
//!
//! `+x` runs down the ridge to the south-east, `+z` looks over the valley to the south-west.
use super::castles::segment;
use super::masonry::TURQUOISE;
use super::*;

const ROCK: Colour = [142, 122, 98];
const ROCK_DARK: Colour = [118, 100, 82];
const STONEWORK: Colour = [168, 146, 116];
/// The upper castle's floor and the lower one's.
const UPPER: f32 = 5.4;
const LOWER: f32 = 1.4;
const RIDGE: [[f32; 2]; 14] = [
    [-62., -5.],
    [-48., -13.],
    [-20., -12.],
    [-6., -8.],
    [14., -10.],
    [40., -13.],
    [61., -7.],
    [62., 5.],
    [44., 12.],
    [18., 9.],
    [2., 10.],
    [-22., 14.],
    [-47., 13.],
    [-61., 6.],
];

pub(super) fn castle(s: &mut Site) {
    let line = RIDGE.map(Vec2::from);
    s.with_finish(Finish::Stone, |s| {
        s.polygon(ROCK, &line, 0., LOWER);
        let top: Vec<_> = line[..4]
            .iter()
            .chain(&line[10..])
            .map(|&p| Vec2::new(p.x + 1.4, p.y * 0.86))
            .collect();
        s.polygon(ROCK_DARK, &top, 0., UPPER);
        crags(s);
    });
    match s.phase {
        Some("fort") => whole(s, false),
        Some("assassins") => whole(s, true),
        Some("dug") => ruin(s, true),
        _ => ruin(s, false),
    }
}

/// Broken rock standing out round the castle's foot.
fn crags(s: &mut Site) {
    let n = s.steps(26, 14, 7);
    for i in 0..n {
        let at = i as f32 / n as f32 * RIDGE.len() as f32;
        let (k, t) = (at as usize, at.fract());
        let a = Vec2::from(RIDGE[k % RIDGE.len()]);
        let b = Vec2::from(RIDGE[(k + 1) % RIDGE.len()]);
        let p = a.lerp(b, t) * Vec2::new(0.97, 0.96);
        let h = if p.x < 0. { 5. } else { 2.2 } * (0.6 + 0.7 * spread(i * 3));
        let r = 2.4 + 1.6 * spread(i * 7);
        let c = if i % 2 == 0 { ROCK } else { ROCK_DARK };
        s.post(
            c,
            p,
            &[(r, 0.), (0.7 * r, 0.7 * h), (0.24 * r, h)],
            5 + i % 2,
        );
    }
}

/// The outline of the walls, a little in from the edge of the rock.
fn walls(s: &mut Site, high: f32, gaps: bool) {
    let line = RIDGE.map(|p| Vec2::new(0.93 * p[0], 0.84 * p[1]));
    for (i, &a) in line.iter().enumerate() {
        let b = line[(i + 1) % line.len()];
        let foot = if a.x + b.x < 4. { UPPER } else { LOWER };
        let pieces = if gaps { s.steps(5, 3, 1) } else { 1 };
        for k in 0..pieces {
            let share = if gaps { spread(i * 7 + k * 3) } else { 1. };
            if gaps && share < 0.3 {
                continue;
            }
            let at = |k: usize| a.lerp(b, k as f32 / pieces as f32);
            segment(
                &mut s.m,
                STONEWORK,
                at(k),
                at(k + 1),
                0.6,
                foot + high * share,
                1.9,
            );
        }
        if !gaps && s.full() {
            let n = (a.distance(b) / 2.4) as usize;
            for k in 0..n {
                let p = a.lerp(b, (k as f32 + 0.5) / n as f32);
                s.block(
                    STONEWORK,
                    [p.x, p.y, 1.1, 1.1],
                    foot + high,
                    foot + high + 1.,
                );
            }
        }
    }
}

fn whole(s: &mut Site, rich: bool) {
    s.with_finish(Finish::Stone, |s| {
        walls(s, 5.4, false);
        for (x, z, foot, h) in [
            (-55., 0., UPPER, 12.),
            (-4., 7., UPPER, 11.),
            (54., 0., LOWER, 12.5),
        ] {
            let tower = [
                (4.6, 0.4),
                (4.2, foot + h),
                (4.6, foot + h),
                (4.6, foot + h + 1.2),
            ];
            s.post(STONEWORK, Vec2::new(x, z), &tower, s.steps(14, 9, 6));
        }
    });
    s.with_finish(Finish::Plaster, |s| {
        s.room(
            PLASTER,
            [-34., 0., 20., 14.],
            1.,
            [UPPER, UPPER + 6.4],
            [[0., 0.], [2.2, 3.4], [0., 0.], [2.2, 3.4]],
        );
        s.block(MUD, [-34., 0., 20.6, 14.6], UPPER + 6.4, UPPER + 7.);
        for [x, z, l, w, h] in [
            [-14., -4., 13., 7., 4.2],
            [16., -3., 14., 8., 4.],
            [34., 2., 12., 9., 4.6],
            [27., -7., 9., 5., 3.6],
        ] {
            let foot = if x < 0. { UPPER } else { LOWER };
            s.block(PLASTER, [x, z, l, w], foot, foot + h);
            s.block(MUD, [x, z, l + 0.5, w + 0.5], foot + h, foot + h + 0.5);
            s.slits(x, z, [l, w], foot + 1.4);
        }
        if rich {
            // The library, and a small dome of tiles for the prayers.
            s.block(PLASTER, [-34., 0., 11., 10.], UPPER + 7., UPPER + 11.6);
            s.block(MUD, [-34., 0., 11.6, 10.6], UPPER + 11.6, UPPER + 12.2);
            s.slits(-34., 0., [11., 10.], UPPER + 8.4);
            s.onion(
                TURQUOISE,
                Vec2::new(-14., -4.),
                UPPER + 4.7,
                [3., 3.6],
                0.06,
            );
        }
    });
    tanks(s);
}

/// Tanks cut out of the rock, which filled with snow and never ran dry.
fn tanks(s: &mut Site) {
    for [x, z] in [[-24., 9.4], [8., 4.6]] {
        let foot = if x < 0. { UPPER } else { LOWER };
        s.block(ROCK, [x, z, 6.6, 3.4], 0., foot + 0.6);
        s.block(WATER, [x, z, 5.6, 2.4], 0., foot + 0.66);
    }
}

fn ruin(s: &mut Site, dug: bool) {
    s.with_finish(Finish::Stone, |s| {
        walls(s, 4., true);
        for (x, z, foot, h) in [
            (-55., 0., UPPER, 5.6),
            (-4., 7., UPPER, 2.4),
            (54., 0., LOWER, 3.4),
        ] {
            let stump = [(4.5, 0.4), (4.1, foot + h), (0.8, foot + h + 0.7)];
            s.post(STONEWORK, Vec2::new(x, z), &stump, s.steps(11, 8, 5));
        }
        for (i, at) in [
            [-34., -6.4, 19., 1.],
            [-34., 6.4, 19., 1.],
            [-43.4, 0., 1., 12.],
            [-24.6, 0., 1., 12.],
            [-14., -5., 11., 0.9],
            [17., -5., 12., 0.9],
            [33., 3., 11., 0.9],
        ]
        .into_iter()
        .enumerate()
        {
            let foot = if at[0] < 0. { UPPER } else { LOWER };
            let mean = if dug { 1.9 } else { 0.8 };
            s.broken(STONEWORK, at, foot - 0.2, mean + 0.5 * spread(i));
        }
    });
    tanks(s);
    if dug {
        shelter(s);
    }
}

/// The roof of sheets on poles that the diggers put over what they found.
fn shelter(s: &mut Site) {
    let metal = [156, 160, 158];
    for i in 0..5 {
        for side in [-1., 1.] {
            let p = Vec2::new(-45. + 5.5 * i as f32, side * 7.9);
            s.rod(metal, point(p, UPPER), point(p, UPPER + 5.4), 0.09);
        }
    }
    for side in [-1., 1.] {
        let at = [-34., side * 4.2, 25., 8.6];
        s.block(
            [150, 116, 84],
            at,
            UPPER + 5.4 + 0.3 * side,
            UPPER + 5.6 + 0.3 * side,
        );
    }
    // A stair of iron on the valley side.
    for k in 0..s.steps(14, 7, 3) {
        let n = s.steps(14, 7, 3) as f32;
        let t = (k as f32 + 0.5) / n;
        let y = LOWER + (UPPER - LOWER) * t;
        s.block(metal, [4. - 8. * t, 1., 8. / n, 1.8], y - 0.2, y);
    }
}

impl Site<'_> {
    /// Small dark windows on the two long sides of a house.
    fn slits(&mut self, x: f32, z: f32, [l, w]: [f32; 2], lo: f32) {
        for side in [-1., 1.] {
            let u = z + side * 0.5 * w;
            let ends = [Vec2::new(x - 0.5 * l, u), Vec2::new(x + 0.5 * l, u)];
            self.blind(NIGHT, ends, Vec2::new(0., side), 4, [lo, 1., 1.7]);
        }
    }
}
