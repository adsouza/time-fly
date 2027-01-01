//! The church of Christ Pantocrator in Nessebar, of about 1340: stripes, arches, clovers and little green
//! plates pressed into the wall. `+x` is east, where the three apses are.
use super::*;

const GLAZE: Colour = [66, 142, 128];

pub(super) fn church(s: &mut Site) {
    let whole = s.phase == Some("first");
    s.block(FLAGS, [0., 0., 24., 14.], 0., LOW);
    let [l, w] = [14.4, 6.8];
    let top = 6.4;
    s.with_finish(Finish::Brick, |s| {
        banded(s, [0., 0., l, w], [0., top], 0.62);
        for (z, r) in [(-2.2, 0.95), (0., 1.35), (2.2, 0.95)] {
            banded_apse(s, Vec2::new(0.5 * l, z), r, [0., 5.2], 0.62);
            s.steep(TILES, Vec2::new(0.5 * l, z), [r + 0.25, 5.1, 6.], 10);
        }
        // The belfry stands over the porch at the west end; its top has fallen.
        let up = if whole { 11.4 } else { 8.4 };
        banded(s, [-4.9, 0., 3.6, 4.6], [top - 0.4, up], 0.62);
        if whole {
            s.taper(TILES, [-4.9, 0., 4.3, 5.3], up - 0.1, up + 2., [0.3, 0.3]);
            for v in SIDES {
                let half = if v.x == 0. { 2.36 } else { 1.86 };
                s.light(
                    DARK,
                    point(Vec2::new(-4.9, 0.) + v * half, 8.4),
                    v,
                    [1.3, 2.2],
                    false,
                );
            }
        } else {
            s.strewn(STONE, [-4.9, 0., 3., 4.], up - 0.05, s.steps(12, 8, 4), 0.5);
        }
    });
    s.taper(
        TILES,
        [1.4, 0., 11.8, w + 0.7],
        top - 0.05,
        top + 1.5,
        [9., 1.4],
    );
    walls(s, l, w);
    byzantine_dome(s, [BRICKS, TILES], Vec2::new(1.4, 0.), 1.95, [7., 10.4]);
}

fn walls(s: &mut Site, l: f32, w: f32) {
    for side in [-1., 1.] {
        let v = Vec2::new(0., side);
        for (i, u) in bays(l - 0.6, 7).enumerate() {
            let at = Vec2::new(u, side * (0.5 * w + 0.07));
            // A blind arch, a window or a door in it, and plates round its head.
            s.light(BRICKS, point(at, 0.9), v, [1.7, 3.9], false);
            s.light(STONE, point(at + v * 0.05, 1.), v, [1.35, 3.6], false);
            if i % 2 == 1 {
                s.light(PANE, point(at + v * 0.1, 2.2), v, [0.55, 1.7], false);
            }
            if s.near() {
                for k in 0..7 {
                    let a = std::f32::consts::PI * (k as f32 + 0.5) / 7.;
                    let q = at + v.perp() * 1.02 * a.cos() + v * 0.04;
                    s.medal(GLAZE, point(q, 3.95 + 1.02 * a.sin()), v, 0.1);
                }
            }
        }
        frieze(s, Vec2::new(0., side * (0.5 * w + 0.08)), v, l - 0.6, 5.4);
    }
    frieze(s, Vec2::new(-0.5 * l - 0.08, 0.), Vec2::NEG_X, w - 0.6, 5.4);
    let door = Vec3::new(-0.5 * l - 0.1, LOW, 0.);
    s.light(STONE, door, Vec2::NEG_X, [1.7, 3.], false);
    s.light(OAK, door - Vec3::X * 0.05, Vec2::NEG_X, [1.2, 2.5], false);
}

/// A row of brick keys that turn, an old sign for the sun, and a row of green plates above it.
fn frieze(s: &mut Site, mid: Vec2, v: Vec2, long: f32, y: f32) {
    if !s.near() {
        return;
    }
    let n = (long / 0.62) as usize;
    for (i, u) in bays(long, n).enumerate() {
        let p = mid + v.perp() * u;
        s.square_pane(BRICKS, point(p, y + 0.2), v, [0.46, 0.08]);
        s.square_pane(BRICKS, point(p, y), v, [0.08, 0.46]);
        if i % 2 == 0 {
            s.medal(GLAZE, point(p, y + 0.72), v, 0.12);
        }
    }
}
