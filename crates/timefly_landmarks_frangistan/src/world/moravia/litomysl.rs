//! Litomyšl's castle, with 8,000 little pictures scratched into its plaster and no two the same. `+x` is
//! the long way, east-north-east.
use super::*;

const WALL: Colour = [232, 222, 194];
const GREY: Colour = [150, 142, 130];
const TRIM: Colour = [246, 240, 222];
const L: f32 = 71.;
const W: f32 = 62.;
const EAVES: f32 = 14.;
const COURT: [f32; 4] = [5., 8., 32., 32.];

pub(super) fn castle(s: &mut Site) {
    s.block(SAND, [0., 0., L + 14., W + 14.], 0., LOW);
    s.with_finish(Finish::Plaster, |s| {
        let [cx, cz, cl, cw] = COURT;
        // Four wings round the big court; the west and the north ones are thick.
        let west = cx - 0.5 * cl + 0.5 * L;
        let east = 0.5 * L - cx - 0.5 * cl;
        let north = cz - 0.5 * cw + 0.5 * W;
        let south = 0.5 * W - cz - 0.5 * cw;
        wing(s, [-0.5 * L + 0.5 * west, 0., west, W], false);
        wing(s, [0.5 * L - 0.5 * east, 0., east, W], false);
        wing(s, [cx, -0.5 * W + 0.5 * north, cl, north], true);
        wing(s, [cx, 0.5 * W - 0.5 * south, cl, south], true);
        court(s);
        for (v, far, long) in [
            (Vec2::X, 0.5 * L, W),
            (Vec2::NEG_X, 0.5 * L, W),
            (Vec2::Y, 0.5 * W, L),
            (Vec2::NEG_Y, 0.5 * W, L),
        ] {
            side(s, v, far, long);
        }
        gate(s);
    });
}

fn wing(s: &mut Site, [x, z, l, w]: [f32; 4], along: bool) {
    s.block(WALL, [x, z, l, w], 0., EAVES);
    let top = if along { [l, 0.3] } else { [0.3, w - 6.] };
    s.taper(TILES, [x, z, l, w], EAVES, EAVES + 6.6, top);
}

/// Letters scratched in the plaster, windows, a hollow cornice, and tall gables over it all.
fn side(s: &mut Site, v: Vec2, far: f32, long: f32) {
    let on = |u: f32, k: f32, y: f32| point(v * (far + k) + v.perp() * u, y);
    let n = (long / 5.2).round() as usize;
    letters(s, v, far, long);
    for u in bays(long, n) {
        for (y, h) in [(1.6, 1.8), (5.8, 2.6), (10., 2.2)] {
            s.square_pane(TRIM, on(u, 0.1, y - 0.3), v, [2.1, h + 0.6]);
            s.square_pane(PANE, on(u, 0.16, y), v, [1.3, h]);
        }
    }
    s.placed(v * far, v.to_angle(), |s| {
        s.block(TRIM, [0.1, 0., 0.7, long + 0.6], EAVES - 1., EAVES);
        s.block(GREY, [0.4, 0., 1., long + 1.2], EAVES, EAVES + 0.4);
    });
    let k = (long / 11.).round() as usize;
    for (i, u) in bays(long, k).enumerate() {
        let at = on(u, -0.1, EAVES + 0.3);
        curly(s, WALL, at, v, [4.4, 7.4]);
        if s.near() {
            s.light(PANE, on(u, 0.6, EAVES + 1.6), v, [1.1, 1.8], false);
            s.medal(GREY, on(u, 0.6, EAVES + 5.), v, 0.6);
            for q in [-3.8, 3.8] {
                s.steep(
                    GREY,
                    (v * far) + v.perp() * (u + q),
                    [0.36, EAVES + 1.3, EAVES + 3.],
                    6,
                );
            }
        }
        if i > 0 {
            let q = v * (far - 3.) + v.perp() * (u - 0.5 * long / k as f32);
            s.block([170, 108, 84], [q.x, q.y, 1.2, 1.2], EAVES + 2., EAVES + 8.);
        }
    }
}

/// Each square of plaster is dark with a light picture or the other way round. People call them envelopes.
fn letters(s: &mut Site, v: Vec2, far: f32, long: f32) {
    let step = if s.full() {
        1.4
    } else if s.near() {
        2.8
    } else {
        return;
    };
    let rows = ((EAVES - 2.) / step) as usize;
    let n = (long / step) as usize;
    for r in 0..rows {
        for (i, u) in bays(long, n).enumerate() {
            if (i + r) % 2 == 0 {
                let p = v * (far + 0.04) + v.perp() * u;
                s.square_pane(
                    GREY,
                    point(p, LOW + 0.2 + step * r as f32),
                    v,
                    [0.86 * step, 0.86 * step],
                );
            }
        }
    }
}

/// Arches on three sides of the court, on all three floors. The fourth has big battles scratched on it.
fn court(s: &mut Site) {
    let [cx, cz, cl, cw] = COURT;
    let o = Vec2::new(cx, cz);
    s.block(FLAGS, [cx, cz, cl, cw], 0., LOW);
    for (v, far, long) in [
        (Vec2::X, 0.5 * cl, cw),
        (Vec2::NEG_X, 0.5 * cl, cw),
        (Vec2::Y, 0.5 * cw, cl),
        (Vec2::NEG_Y, 0.5 * cw, cl),
    ] {
        let on = |u: f32, k: f32, y: f32| point(o + v * (far - k) + v.perp() * u, y);
        if v == Vec2::NEG_Y {
            for u in bays(long, 5) {
                s.square_pane(GREY, on(u, 0.05, 5.4), -v, [5., 2.8]);
                s.square_pane(GREY, on(u, 0.05, 9.8), -v, [5., 2.8]);
                s.square_pane(PANE, on(u, 0.12, 6.), -v, [1.2, 1.8]);
            }
            continue;
        }
        for u in bays(long, 8) {
            for (y, h) in [(LOW, 3.7), (5.2, 3.4), (9.6, 3.2)] {
                s.light(TRIM, on(u, 0.05, y), -v, [3.5, h + 0.3], false);
                s.light(DARK, on(u, 0.12, y), -v, [2.7, h - 0.1], false);
            }
            if s.near() {
                let p = o + v * (far - 0.4) + v.perp() * (u + 0.5 * long / 8.);
                for y in [LOW, 5., 9.4] {
                    s.post(TRIM, p, &[(0.28, y), (0.24, y + 3.6)], 6);
                }
            }
        }
    }
}

fn gate(s: &mut Site) {
    let at = Vec3::new(0.5 * L + 0.2, LOW, 8.);
    s.square_pane(GREY, at, Vec2::X, [6.4, 6.2]);
    s.light(TRIM, at + Vec3::X * 0.06, Vec2::X, [4.4, 5.4], false);
    s.light(OAK, at + Vec3::X * 0.12, Vec2::X, [3.4, 4.8], false);
}
