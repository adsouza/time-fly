//! St John's, Lunenburg. It's wood, and it's been changing what it thinks it is ever since. `-x` is the front.
use super::*;

const WHITE: Colour = [240, 240, 236];
const BLACK: Colour = [52, 54, 58];
const SLATE: Colour = [92, 92, 98];

pub(super) fn church(s: &mut Site) {
    let phase = s.phase.unwrap_or("gothic");
    fence(s);
    if phase != "gothic" {
        meeting(s);
        if phase == "tower" {
            tower(s, -11.4, false);
        }
        folk(s, &[(-22., 3.), (-23., 4.), (-19., -5.), (-21., 0.)], 0.);
        return;
    }
    tower(s, -13., true);
    // The nave has been cut up, turned round, stretched and widened. Most of the wood's still the first lot.
    s.block(WHITE, [1.6, 0., 24., 11.], 0., 8.4);
    s.ridged(SLATE, [1.8, 0., 24.6, 12.], 8.3, 6.4);
    for side in [-1., 1.] {
        s.block(WHITE, [1.6, 7.4 * side, 24., 4.], 0., 4.6);
        s.taper(SLATE, [1.6, 7.4 * side, 24.6, 4.6], 4.5, 6.6, [24.6, 1.6]);
        let v = Vec2::new(0., side);
        for i in 0..5 {
            let x = -8. + 4.8 * i as f32;
            gothic(s, Vec3::new(x, 1.2, 9.43 * side), v, [1.3, 2.6]);
            gothic(s, Vec3::new(x, 6.3, 5.53 * side), v, [1., 1.7]);
        }
        for i in 0..6 {
            let p = Vec2::new(-10.4 + 4.8 * i as f32, 9.7 * side);
            s.block(BLACK, [p.x, p.y, 0.5, 0.7], 0., 5.2);
            s.post(BLACK, p, &[(0.32, 5.1), (0.2, 6.2), (0., 7.9)], 4);
        }
    }
    // Where the altar is.
    s.block(WHITE, [16.2, 0., 6., 8.], 0., 6.6);
    s.ridged(SLATE, [16.4, 0., 6.6, 9.], 6.5, 4.8);
    for z in [-2., 0., 2.] {
        gothic(s, Vec3::new(19.23, 2.6, z), Vec2::X, [1.1, 3.]);
    }
    folk(
        s,
        &[(-22., 3.), (-23., 4.), (-20., -6.), (-24., 0.), (4., 14.)],
        0.,
    );
}

/// How it began: a big plain box, like the ones in New England, because it came from there.
fn meeting(s: &mut Site) {
    s.block(WHITE, [0., 0., 18., 12.], 0., 7.4);
    s.ridged(SLATE, [0., 0., 19., 13.2], 7.3, 5.);
    for side in [-1., 1.] {
        let v = Vec2::new(0., side);
        for i in 0..5 {
            for (y, h) in [(1.2, 2.), (4.6, 1.6)] {
                sash(
                    s,
                    BLACK,
                    Vec3::new(-7. + 3.5 * i as f32, y, 6.03 * side),
                    v,
                    [1.1, h],
                );
            }
        }
    }
    for z in [-3.8, 3.8] {
        for y in [1.2, 4.6] {
            sash(s, BLACK, Vec3::new(-9.03, y, z), Vec2::NEG_X, [1.1, 1.7]);
        }
    }
    pane(s, OAK, Vec3::new(-9.03, 0.1, 0.), Vec2::NEG_X, [1.9, 3.]);
}

fn tower(s: &mut Site, x: f32, gothic_door: bool) {
    let high = 17.;
    s.block(WHITE, [x, 0., 6., 6.], 0., high);
    for y in [6., 11.4, high] {
        s.block(BLACK, [x, 0., 6.4, 6.4], y - 0.4, y);
    }
    for a in [-1., 1.] {
        for b in [-1., 1.] {
            let p = Vec2::new(x + 3. * a, 3. * b);
            s.block(BLACK, [p.x, p.y, 0.6, 0.6], 0., high + 1.);
            s.post(
                BLACK,
                p,
                &[(0.5, high + 0.9), (0.34, high + 2.6), (0., high + 5.)],
                4,
            );
        }
    }
    for v in SIDES {
        let p = Vec2::new(x, 0.) + 3.03 * v;
        gothic(s, point(p, 12.2), v, [1.8, 3.6]);
        gothic(s, point(p, 7.2), v, [1.2, 2.6]);
        for t in [-1.5, 0., 1.5] {
            let q = Vec2::new(x, 0.) + 3. * v + t * v.perp();
            s.block(BLACK, [q.x, q.y, 0.4, 0.4], high - 0.1, high + 1.2);
        }
    }
    let front = Vec3::new(x - 3.05, 0.1, 0.);
    if gothic_door {
        s.light(BLACK, front, Vec2::NEG_X, [2.6, 4.2], true);
    }
    s.light(OAK, front - Vec3::X * 0.06, Vec2::NEG_X, [2., 3.6], true);
}

fn gothic(s: &mut Site, at: Vec3, out: Vec2, [w, h]: [f32; 2]) {
    s.light(BLACK, at, out, [w + 0.5, h + 0.4], true);
    s.light(PANE, at + point(0.06 * out, 0.15), out, [w, h], true);
}

fn fence(s: &mut Site) {
    for z in [-17., 17.] {
        for i in 0..s.steps(24, 12, 6) {
            let n = s.steps(24, 12, 6) as f32;
            s.block(
                WHITE,
                [-22. + 44. * (i as f32 + 0.5) / n, z, 0.2, 0.12],
                0.,
                1.3,
            );
        }
        s.block(WHITE, [0., z, 44., 0.1], 0.8, 0.95);
    }
    for (x, z) in [(14., 12.), (18., -11.), (-18., 13.)] {
        s.tree(Vec2::new(x, z), 9., 3.);
    }
}
