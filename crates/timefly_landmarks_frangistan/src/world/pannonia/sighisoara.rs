//! The Clock Tower of Sighișoara, over the main gate of the citadel: a gate at first, two brick floors
//! more in the 16th century, and since the fire of 1676 a roof taller than the tower under it.
//! `+x` is south-east; the two passages run along `z`.
use super::*;

const RUBBLE: Colour = [198, 184, 156];
const PLASTER: Colour = [226, 212, 178];
/// The tiles of the roof, in bands.
const TILE_BANDS: [Colour; 3] = [[150, 72, 52], [86, 112, 74], [194, 156, 72]];

const L: f32 = 12.;
const W: f32 = 8.66;

pub(super) fn tower(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    s.block(FLAGS, [0., 0., 26., 26.], 0., LOW);
    s.with_finish(Finish::Stone, |s| {
        // Two passages side by side through the foot.
        s.gateway(
            RUBBLE,
            Vec2::ZERO,
            [0., 9.],
            [L, W],
            &[[-2.9, 3., 4.6], [2.9, 3., 4.6]],
        );
        s.block(RUBBLE, [0., 0., L, W], 9., 15.);
        // Walls run off on both sides.
        for side in [-1., 1.] {
            s.block(RUBBLE, [side * 9.4, 0., 7., 1.6], 0., 6.4);
        }
    });
    if phase == "gate" {
        s.hipped(TILES, [0., 0., L + 1.2, W + 1.2], [15., 21.5]);
        slits(s, &[10.6]);
        return;
    }
    s.block(PLASTER, [0., 0., L - 0.6, W - 0.6], 15., 26.);
    slits(s, &[10.6, 16.6, 21.]);
    // A gallery all round, on brackets.
    s.with_finish(Finish::Timber, |s| {
        s.block(TIMBER, [0., 0., L + 2.4, W + 2.4], 25.6, 26.1);
        for v in SIDES {
            let half = 0.5 * if v.x == 0. { W } else { L };
            let long = if v.x == 0. { L } else { W };
            for u in bays(long + 1.6, 6) {
                let q = v * (half + 1.) + v.perp() * u;
                s.block(TIMBER, [q.x, q.y, 0.25, 0.25], 26., 29.6);
            }
            let q = v * (half + 1.);
            let size = if v.x == 0. {
                [long + 2.2, 0.15]
            } else {
                [0.15, long + 2.2]
            };
            s.block(TIMBER, [q.x, q.y, size[0], size[1]], 26., 27.1);
        }
    });
    s.block(PLASTER, [0., 0., L - 1.4, W - 1.4], 26., 30.);
    if phase == "hall" {
        s.hipped(TILES, [0., 0., L + 3., W + 3.], [29.6, 42.]);
        for u in [-3., 3.] {
            s.post(GOLD, Vec2::new(u, 0.), &[(0.3, 41.6), (0.1, 43.)], 6);
        }
        return;
    }
    roof(s);
    clock(s);
}

fn slits(s: &mut Site, floors: &[f32]) {
    for &y in floors {
        for v in SIDES {
            let half = 0.5 * if v.x == 0. { W } else { L } + 0.05;
            let n: &[f32] = if v.x == 0. { &[-2.8, 2.8] } else { &[0.] };
            for &u in n {
                s.square_pane(DARK, point(v * half + v.perp() * u, y), v, [0.9, 1.5]);
            }
        }
    }
}

/// Thirty-four metres of tiles in bands: a tall skirt, a bulb, an open lantern, a small bulb and a needle.
fn roof(s: &mut Site) {
    let [l, w] = [L + 3., W + 3.];
    let cuts = 7;
    for i in 0..cuts {
        let at = |k: usize| {
            let t = k as f32 / cuts as f32;
            // The skirt swings in like a bell.
            let left = (1. - t).powf(1.35);
            [
                3.4 + (l - 3.4) * left,
                3.4 + (w - 3.4) * left,
                29.6 + 14.4 * t,
            ]
        };
        let [a, b] = [at(i), at(i + 1)];
        s.taper(
            TILE_BANDS[i % 3],
            [0., 0., a[0], a[1]],
            a[2],
            b[2],
            [b[0], b[1]],
        );
    }
    let p = Vec2::ZERO;
    s.post(
        COPPER,
        p,
        &[(1.8, 43.8), (2.7, 45.2), (2.5, 46.8), (1.1, 48.2)],
        8,
    );
    s.post(PLASTER, p, &[(1., 48.), (1., 51.)], 8);
    s.post(
        COPPER,
        p,
        &[
            (1.5, 51.),
            (1.8, 52.),
            (1.3, 53.4),
            (0.5, 54.4),
            (0.1, 61.6),
        ],
        8,
    );
    s.post(GOLD, p, &[(0.05, 61.), (0.5, 61.5), (0.05, 62.)], 10);
    s.beam(DARK, Vec3::new(0., 61.8, 0.), Vec3::new(0., 64., 0.), 0.07);
    for (x, z) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
        // Four little towers at the corners say that the town has a court of its own.
        let q = Vec2::new(x * (0.5 * L - 0.2), z * (0.5 * W - 0.2));
        s.post(PLASTER, q, &[(0.95, 29.6), (0.95, 34.)], 8);
        s.post(
            TILE_BANDS[1],
            q,
            &[(1.3, 34.), (0.7, 36.4), (0.35, 37.6), (0.05, 42.1)],
            8,
        );
    }
}

/// A clock on the town's side and one on the citadel's, each with a box of wooden figures beside it.
fn clock(s: &mut Site) {
    for v in [Vec2::Y, Vec2::NEG_Y] {
        let at = v * (0.5 * W - 0.2);
        s.medal(LIME, point(at, 22.6), v, 1.3);
        s.medal(DARK, point(at + v * 0.06, 22.6), v, 1.15);
        s.medal(LIME, point(at + v * 0.1, 22.6), v, 0.8);
        s.square_pane(GOLD, point(at + v * 0.16, 22.6), v, [0.12, 1.]);
        let q = at + v.perp() * 3.;
        s.square_pane(DARK, point(q + v * 0.06, 20.6), v, [2., 3.4]);
        for (i, c) in [[178, 62, 54], [74, 98, 148], [92, 132, 84]]
            .iter()
            .enumerate()
        {
            let p = q + v * 0.25 + v.perp() * (i as f32 - 1.) * 0.6;
            s.figure(*c, p, 21., 1.1);
        }
    }
}
