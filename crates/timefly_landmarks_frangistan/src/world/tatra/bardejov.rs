//! Bardejov's town hall, begun in 1505, alone in the middle of its square: Gothic below, and the first
//! Renaissance windows for a long way round above. `+x` is south, where the knight stands on the gable.
use super::*;

const LIME: Colour = [226, 212, 180];
const STONE: Colour = [186, 170, 140];
const L: f32 = 28.;
const W: f32 = 13.4;
const EAVES: f32 = 9.6;

pub(super) fn hall(s: &mut Site) {
    s.block(FLAGS, [0., 0., 42., 28.], 0., LOW);
    s.with_finish(Finish::Plaster, |s| {
        s.block(LIME, [0., 0., L, W], 0., EAVES);
        s.block(STONE, [0., 0., L + 0.4, W + 0.4], EAVES - 0.5, EAVES);
        s.block(STONE, [0., 0., L + 0.3, W + 0.3], 0., 1.3);
        saddle(s, TILES, [0., 0., L - 1., W + 1.2], [EAVES, EAVES + 11.4]);
        for v in [Vec2::X, Vec2::NEG_X] {
            gable(s, v);
        }
        for side in [-1., 1.] {
            let v = Vec2::new(0., side);
            for u in bays(L - 2., 6) {
                if side < 0. && u.abs() < 4. {
                    continue;
                }
                let at = v * (0.5 * W + 0.05) + Vec2::X * u;
                window(s, at, v, 5.2, [1.9, 2.8]);
                s.square_pane(DARK, point(at, 2.2), v, [1., 1.1]);
            }
        }
        stairs(s);
    });
}

/// A stone frame with a cross in it.
fn window(s: &mut Site, at: Vec2, v: Vec2, y: f32, [w, h]: [f32; 2]) {
    s.square_pane(STONE, point(at, y - 0.25), v, [w + 0.5, h + 0.5]);
    let on = at + v * 0.05;
    for u in [-0.25, 0.25] {
        for (k, high) in [(0., 0.6), (0.64, 0.36)] {
            let p = on + v.perp() * u * w;
            s.square_pane(PANE, point(p, y + k * h), v, [0.44 * w, high * h]);
        }
    }
}

/// The gables stand higher than the roof, with small round tops up their edges.
fn gable(s: &mut Site, v: Vec2) {
    let half = 0.5 * W + 0.2;
    let line = [
        [half, 0.],
        [half, 1.4],
        [0.72 * half, 3.4],
        [0.7 * half, 4.8],
        [0.44 * half, 6.8],
        [0.42 * half, 8.4],
        [0.16 * half, 11.],
        [0.14 * half, 12.4],
    ];
    let right = line.iter().map(|p| Vec2::from(*p));
    let left = line.iter().rev().map(|p| Vec2::new(-p[0], p[1]));
    let all: Vec<_> = right.chain(left).collect();
    let wall = v * (0.5 * L - 0.9);
    standing(s, LIME, point(wall, EAVES - 0.1), v, &all, 0.9);
    for [u, y] in line.into_iter().skip(1).step_by(2) {
        for side in [-1., 1.] {
            let q = wall + v * 0.45 + v.perp() * side * (u - 0.2);
            s.post(
                STONE,
                q,
                &[
                    (0.26, EAVES + y - 0.2),
                    (0.26, EAVES + y + 0.4),
                    (0.03, EAVES + y + 1.3),
                ],
                6,
            );
        }
    }
    let on = v * (0.5 * L + 0.05);
    for u in [-3.6, 0., 3.6] {
        window(s, on + v.perp() * u, v, 5.2, [1.9, 2.8]);
    }
    for u in [-1.6, 1.6] {
        window(s, on + v.perp() * u, v, EAVES + 1., [1.3, 1.8]);
    }
    let south = v.x > 0.;
    // Two painted shields: the town's and the kingdom's.
    for u in if south { [-3.9, 3.9] } else { [0., 0.] } {
        let y = EAVES + if south { 0.9 } else { 4.6 };
        s.square_pane([176, 52, 44], point(on + v.perp() * u, y), v, [1.2, 1.5]);
        s.square_pane(
            GOLD,
            point(on + v * 0.05 + v.perp() * u, y + 0.5),
            v,
            [1.2, 0.4],
        );
    }
    if south {
        let at = point(on, EAVES + 6.2);
        s.medal(GOLD, at, v, 1.3);
        s.medal([240, 236, 222], at + point(v * 0.06, 0.), v, 1.1);
        s.beam(
            DARK,
            at + point(v * 0.14, 0.),
            at + point(v * 0.14, 0.9),
            0.1,
        );
        knight(s, v * (0.5 * L - 0.45), EAVES + 12.3);
    }
    s.light(OAK, point(on + v.perp() * 3.4, LOW), v, [1.7, 3.], true);
}

/// Roland in copper, with a flag on his halberd.
fn knight(s: &mut Site, p: Vec2, y: f32) {
    let c = COPPER;
    for z in [-0.18, 0.18] {
        s.beam(
            c,
            Vec3::new(p.x, y, p.y + z),
            Vec3::new(p.x, y + 0.9, p.y + z),
            0.2,
        );
    }
    s.beam(
        c,
        Vec3::new(p.x, y + 0.9, p.y),
        Vec3::new(p.x, y + 1.7, p.y),
        0.5,
    );
    s.post(
        c,
        p,
        &[(0.2, y + 1.7), (0.24, y + 1.95), (0.05, y + 2.3)],
        6,
    );
    let hand = Vec3::new(p.x + 0.2, y + 1.4, p.y + 0.6);
    s.beam(c, Vec3::new(p.x, y + 1.5, p.y), hand, 0.16);
    s.rod(
        OAK,
        Vec3::new(hand.x, y, hand.z),
        Vec3::new(hand.x, y + 3.2, hand.z),
        0.05,
    );
    s.block(GOLD, [hand.x, hand.z + 0.3, 0.06, 0.6], y + 2.5, y + 2.9);
}

/// A covered flight on the east side leads to a small stone porch with its own roof.
fn stairs(s: &mut Site) {
    let z = -0.5 * W - 1.2;
    s.block(LIME, [1., z, 6.4, 2.4], 0., EAVES - 1.6);
    s.taper(
        TILES,
        [1., z - 0.1, 7.2, 3.],
        EAVES - 1.6,
        EAVES + 1.2,
        [5., 0.3],
    );
    let v = Vec2::NEG_Y;
    for u in [-1.1, 1., 3.1] {
        let at = Vec2::new(u, z - 1.25);
        s.light(STONE, point(at, 4.6), v, [1.7, 2.8], false);
        s.light(PANE, point(at + v * 0.05, 4.8), v, [1.2, 2.4], false);
    }
    s.light(OAK, Vec3::new(1., LOW, z - 1.26), v, [1.8, 3.], false);
}
