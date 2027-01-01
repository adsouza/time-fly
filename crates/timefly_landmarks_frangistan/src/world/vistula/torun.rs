//! Toruń's Old Town Hall: four wings of dark brick round a yard, 52 m by 44, with a tower that was begun in
//! 1274. `+x` is south-south-east.
use super::super::moravia::standing;
use super::*;

const WALL: Colour = [158, 80, 58];
const DEEPER: Colour = [126, 62, 46];
const PALE: Colour = [214, 190, 156];
const L: f32 = 52.;
const W: f32 = 44.;
const DEEP: f32 = 12.;

pub(super) fn hall(s: &mut Site) {
    let old = s.phase == Some("gothic");
    let top = if old { 11.5 } else { 17. };
    s.block(FLAGS, [0., 0., L + 12., W + 12.], 0., LOW);
    s.with_finish(Finish::Brick, |s| {
        for side in [-1., 1.] {
            let z = side * 0.5 * (W - DEEP);
            s.block(WALL, [0., z, L, DEEP], 0., top);
            s.ridged(TILES, [0., z, L + 0.8, DEEP + 0.8], top, 6.4);
            let x = side * 0.5 * (L - DEEP);
            s.block(WALL, [x, 0., DEEP, W - 2. * DEEP], 0., top);
            s.taper(
                TILES,
                [x, 0., DEEP + 0.8, W - DEEP],
                top,
                top + 6.4,
                [0.3, W - DEEP],
            );
        }
        for v in SIDES {
            let [far, long] = if v.x == 0. { [W, L] } else { [L, W] };
            front(s, v, [0.5 * far, long], top, old);
        }
        tower(s, old);
    });
}

/// Tall hollows run from the ground to the roof, with the windows set deep in them.
fn front(s: &mut Site, v: Vec2, [far, long]: [f32; 2], top: f32, old: bool) {
    let n = (long / 4.).round() as usize;
    let on = |u: f32, k: f32, y: f32| point(v * (far + k) + v.perp() * u, y);
    let rows: &[[f32; 2]] = if old {
        &[[1.6, 2.6], [6.4, 3.2]]
    } else {
        &[[1.6, 2.4], [6., 3.2], [11.8, 2.8]]
    };
    for (i, u) in bays(long - 2., n).enumerate() {
        let gate = i == n / 2;
        s.light(DEEPER, on(u, 0.05, 0.7), v, [2.6, top - 1.6], true);
        for [y, h] in rows {
            if !(gate && *y < 5.) {
                s.square_pane(PALE, on(u, 0.1, *y - 0.15), v, [2., h + 0.3]);
                s.square_pane(PANE, on(u, 0.16, *y), v, [1.6, *h]);
            }
        }
        if gate {
            s.light(PALE, on(u, 0.12, LOW), v, [3.4, 4.8], true);
            s.light(OAK, on(u, 0.18, LOW), v, [2.6, 4.2], true);
        }
    }
    if old {
        return;
    }
    // The gables and the corner turrets came between 1602 and 1605.
    let at = on(0., -0.7, top - 0.3);
    let steps = [
        [6., 0.],
        [6., 2.],
        [4.4, 3.],
        [4.4, 5.],
        [2.6, 6.2],
        [2.6, 8.],
        [1., 9.],
        [0., 10.6],
    ];
    let right = steps.iter().map(|p| Vec2::from(*p));
    let left = steps[..7].iter().rev().map(|p| Vec2::new(-p[0], p[1]));
    let line: Vec<_> = right.chain(left).collect();
    standing(s, PALE, at, v, &line, 0.9);
    for (u, y) in [(-2.6, 0.9), (0., 0.9), (2.6, 0.9), (0., 5.)] {
        s.square_pane(PANE, on(u, 0.24, top + y), v, [1.3, 2.4]);
    }
    let p = v * far + v.perp() * 0.5 * long;
    s.post(WALL, p, &[(0.2, 8.6), (1.7, 11.), (1.7, top + 3.)], 8);
    s.post(PALE, p, &[(2., top + 2.6), (2., top + 3.2)], 8);
    s.steep(COPPER, p, [2., top + 3.2, top + 9.6], 8);
}

/// The tower looks along the main street from the south-east corner. Its tall spire burnt in 1703.
fn tower(s: &mut Site, old: bool) {
    let p = Vec2::new(0.5 * L - 5., -0.5 * W + 5.);
    s.block(WALL, [p.x, p.y, 8.4, 8.4], 0., 38.);
    for v in SIDES {
        for y in [18.6, 23.4, 28.2, 33.] {
            for u in [-2.4, 0., 2.4] {
                let at = p + v * 4.25 + v.perp() * u;
                s.light(PALE, point(at, y), v, [1.8, 4.2], true);
                s.light(DARK, point(at + v * 0.07, y + 0.2), v, [1.2, 3.6], true);
            }
        }
        s.medal(PALE, point(p + v * 4.45, 31.), v, 1.7);
        s.medal(DARK, point(p + v * 4.52, 31.), v, 1.4);
    }
    for (x, z) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
        let q = p + 4. * Vec2::new(x, z);
        s.post(WALL, q, &[(0.3, 33.6), (1.3, 35.4), (1.3, 40.6)], 6);
        s.steep(TILES, q, [1.5, 40.6, 43.4], 6);
    }
    s.block(PALE, [p.x, p.y, 9., 9.], 37.6, 38.2);
    if s.phase == Some("spire") {
        let cap = [
            (4.8, 38.2),
            (4., 42.),
            (2.2, 44.),
            (2., 48.),
            (2.6, 48.6),
            (1.4, 51.),
            (0.1, 66.),
        ];
        s.post(COPPER, p, &cap, 8);
        s.post(GOLD, p, &[(0.1, 65.6), (0.5, 66.2), (0.1, 66.8)], 6);
    } else {
        let hi = if old { 46. } else { 42. };
        s.steep(TILES, p, [6., 38.2, hi], 4);
    }
}
