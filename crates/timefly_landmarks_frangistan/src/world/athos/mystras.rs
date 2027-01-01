//! The Pantanassa at Mystras, of 1428: a Byzantine church with five domes, and a bell tower and pointed
//! frills that a mason must have seen in the West. `+x` is where the altars are.
use super::*;

pub(super) fn church(s: &mut Site) {
    s.block(GRASS, [0., 0., 44., 36.], 0., 0.62);
    s.block(FLAGS, [0., 8., 24., 6.], 0., LOW + 0.02);
    let [l, w, low, high] = [15., 9.4, 6.4, 9.6];
    s.with_finish(Finish::Stone, |s| {
        s.block(STONE, [0., 0., l, w], 0., 2.6);
        banded(s, [0., 0., l, w], [2.6, low], 0.7);
        banded(s, [0.4, 0., 12.6, 3.6], [low - 0.2, high], 0.7);
        banded(s, [0.4, 0., 3.8, w], [low - 0.2, high], 0.7);
        for (z, r) in [(-3., 1.2), (0., 1.7), (3., 1.2)] {
            banded_apse(s, Vec2::new(0.5 * l, z), r, [0., low - 0.4], 0.7);
            s.steep(
                TILES,
                Vec2::new(0.5 * l, z),
                [r + 0.3, low - 0.5, low + 0.6],
                8,
            );
        }
    });
    s.taper(
        TILES,
        [0., 0., l + 0.7, w + 0.7],
        low - 0.1,
        low + 1.,
        [l - 3., 3.6],
    );
    s.ridged(TILES, [0.4, 0., 13.2, 4.3], high - 0.1, 1.4);
    s.ridged(TILES, [0.4, 0., 4.5, w + 0.6], high - 0.1, 1.4);
    let c = Vec2::new(0.4, 0.);
    byzantine_dome(s, [BRICKS, TILES], c, 2.1, [high + 0.4, high + 3.6]);
    for (x, z) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
        let p = c + Vec2::new(4.4 * x, 3. * z);
        byzantine_dome(s, [BRICKS, TILES], p, 1., [low + 0.4, low + 2.2]);
    }
    frills(s, l, low);
    for side in [-1., 1.] {
        let v = Vec2::new(0., side);
        for u in [-5., -2.4, 3.2, 5.8] {
            s.light(PANE, Vec3::new(u, 3.2, side * 4.76), v, [0.8, 2.], true);
        }
    }
    porch(s, w);
    belfry(s, Vec2::new(-9.6, -2.4));
    let door = Vec3::new(-0.5 * l - 0.06, LOW, 1.6);
    s.light(OAK, door, Vec2::NEG_X, [1.4, 2.6], false);
    // The nuns' house and the terrace with cypress trees.
    s.block(LIME, [-6., 13.4, 20., 4.4], 0., 4.4);
    s.ridged(TILES, [-6., 13.4, 20.8, 5.2], 4.3, 1.5);
    let side = [Vec2::new(-15., 11.15), Vec2::new(3., 11.15)];
    panes(s, side, Vec2::NEG_Y, &[[2., 1.3]], 6, 0.9);
    for (x, z, h) in [
        (13., -11., 12.),
        (16., 9., 10.),
        (-15., -12., 11.),
        (9., 14.6, 9.),
    ] {
        s.cypress(Vec2::new(x, z), 0., h);
    }
}

/// Pointed frames of stone round the apses, with a flower at every tip.
fn frills(s: &mut Site, l: f32, low: f32) {
    if !s.near() {
        return;
    }
    let x = 0.5 * l;
    for (z, r) in [(-3., 1.2), (0., 1.7), (3., 1.2)] {
        let p = Vec2::new(x, z);
        for a in [-0.79, 0., 0.79_f32] {
            let v = Vec2::from_angle(a);
            let at = p + v * (0.98 * r + 0.05);
            for y in [1.2, low - 2.9] {
                s.light(LIME, point(at, y), v, [0.62 * r, 2.], true);
                s.light(PANE, point(at + v * 0.05, y + 0.1), v, [0.4 * r, 1.6], true);
            }
            s.medal(LIME, point(at + v * 0.05, low - 0.75), v, 0.16);
        }
    }
}

/// The open porch along the side with the view over the plain.
fn porch(s: &mut Site, w: f32) {
    let z = 0.5 * w + 1.8;
    s.block(STONE, [0., z, 13., 3.4], 0., 1.);
    for u in bays(12.4, 6).chain([6.2]) {
        let x = u - if u < 6. { 1.03 } else { 0. };
        s.post(
            LIME,
            Vec2::new(x, z + 1.4),
            &[(0.24, 1.), (0.2, 3.6), (0.34, 4.)],
            8,
        );
    }
    for u in bays(12.4, 6) {
        s.arch_bay(STONE, [u, z + 1.4, 2.07, 0.5], 4., 0.8, 5.3);
    }
    s.block(STONE, [6.2, z, 0.5, 3.2], 4., 5.3);
    s.block(STONE, [-6.2, z, 0.5, 3.2], 4., 5.3);
    s.taper(TILES, [0., z, 13.6, 4.], 5.2, 6.2, [13., 1.6]);
}

/// Four floors: a room, two floors with triple windows, and a little dome between four turrets.
fn belfry(s: &mut Site, p: Vec2) {
    s.with_finish(Finish::Stone, |s| {
        banded(s, [p.x, p.y, 4., 4.], [0., 14.], 0.7);
    });
    for y in [5.2, 9.8, 13.8] {
        s.block(LIME, [p.x, p.y, 4.4, 4.4], y, y + 0.25);
    }
    for v in SIDES {
        for y in [6., 10.4] {
            let at = p + v * 2.06;
            s.light(LIME, point(at, y), v, [3., 3.2], true);
            for k in [-0.85, 0., 0.85] {
                s.light(
                    DARK,
                    point(at + v * 0.05 + v.perp() * k, y + 0.3),
                    v,
                    [0.62, 1.7],
                    true,
                );
            }
            s.medal(DARK, point(at + v * 0.05, y + 2.45), v, 0.26);
        }
    }
    s.light(
        DARK,
        point(p + Vec2::NEG_X * 2.06, LOW),
        Vec2::NEG_X,
        [2., 3.2],
        true,
    );
    s.post(
        TILES,
        p,
        &[(2., 14.), (1.8, 14.9), (1.1, 15.8), (0.1, 16.3)],
        8,
    );
    for (x, z) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
        let q = p + 1.75 * Vec2::new(x, z);
        s.post(STONE, q, &[(0.36, 14.), (0.36, 15.), (0.02, 16.)], 6);
    }
    cross(s, p, 16.2, 0.9);
}
