//! The great mosque of Agadez, whose minaret of mud, 27 m high, has thirteen rows of wood through
//! it: the last tall thing before the Sahara.
//!
//! `+x` bears 68°, `+z` 158°. Places in the plan are given from the map, east and north.
use super::*;

const YAW: f32 = 67.5;

fn map(e: f32, n: f32) -> Vec2 {
    laid([e - 5., n - 2.], YAW)
}

pub(super) fn mosque(s: &mut Site) {
    let now = s.phase == Some("now");
    s.with_finish(Finish::Plaster, |s| {
        let foot = map(-7.5, -8.);
        minaret(s, BANCO, foot, [0., 26.2], [10.6, 3.4], 13);
        s.taper(BANCO, [foot.x, foot.y, 3.4, 3.4], 26.2, 27., [2.4, 2.4]);
        if s.near() {
            for y in [6., 11., 16., 21.] {
                for out in WAYS {
                    let half = 0.5 * (10.6 - 7.2 * y / 26.2);
                    pane(
                        s,
                        NIGHT,
                        point(foot + out * (half + 0.12), y),
                        out,
                        [0.5, 1.1],
                    );
                }
            }
        }
        // The hall is low, in long naves, and wraps the tower on two sides.
        let main = map(1., 6.);
        naves(
            s,
            [main.x + 1.5, main.y - 4., 30., 22.],
            if now { 4.4 } else { 3.6 },
        );
        let side = map(9.5, -13.);
        naves(
            s,
            [side.x, side.y + 2., 12., 22.],
            if now { 4.2 } else { 3.4 },
        );
        fence(s, now);
    });
}

fn naves(s: &mut Site, [x, z, l, w]: [f32; 4], h: f32) {
    s.block(BANCO, [x, z, l, w], 0., h);
    s.room(BANCO_DARK, [x, z, l, w], 0.5, [h, h + 0.6], [[0.; 2]; 4]);
    if !s.near() {
        return;
    }
    let n = (l / 4.2).round() as usize;
    for i in 0..n {
        let u = x + l * ((i as f32 + 0.5) / n as f32 - 0.5);
        s.block([182, 138, 94], [u, z, 0.5, w - 1.2], h, h + 0.3);
        for side in [-1., 1.] {
            let at = Vec2::new(u, z + side * 0.5 * w);
            s.panel(PALM, at, Vec2::Y * side, [1.2, 2.1], LOW);
            torons(s, point(at, h - 0.4), Vec2::Y * side, 3., 3, 0.4);
        }
    }
    let n = (w / 4.4).round() as usize;
    for i in 0..n {
        let u = z + w * ((i as f32 + 0.5) / n as f32 - 0.5);
        for side in [-1., 1.] {
            s.panel(
                PALM,
                Vec2::new(x + side * 0.5 * l, u),
                Vec2::X * side,
                [1.1, 2.],
                LOW,
            );
        }
    }
    for (i, k) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        let q = [x + i * (0.5 * l - 0.6), z + k * (0.5 * w - 0.6), 1.3, 1.3];
        s.taper(BANCO, q, h, h + 1.7, [0.4, 0.4]);
    }
}

/// The wall round the holy ground, as the map has it.
fn fence(s: &mut Site, now: bool) {
    let line = [
        [-34.9, 6.8],
        [-20.7, 22.6],
        [6.3, 31.3],
        [13.6, 33.8],
        [18.8, 39.6],
        [27.9, 39.4],
        [43.4, 38.6],
        [45.4, 18.4],
        [38.8, 6.6],
        [33.3, -31.4],
        [-3.5, -38.5],
        [-24.6, -17.2],
    ]
    .map(|[e, n]| map(e, n));
    let h = if now { 2.6 } else { 2. };
    for i in 0..line.len() {
        let (a, b) = (line[i], line[(i + 1) % line.len()]);
        if i == 8 {
            // The gate from the square.
            let way = (b - a).normalize();
            let mid = (a + b) * 0.5;
            mudwall(s, BANCO, [a, mid - way * 1.6], 0.6, [0., h]);
            mudwall(s, BANCO, [mid + way * 1.6, b], 0.6, [0., h]);
            for t in [-2.4, 2.4] {
                let q = mid + way * t;
                s.taper(BANCO, [q.x, q.y, 1.6, 1.6], 0., h + 2., [0.8, 0.8]);
            }
        } else {
            mudwall(s, BANCO, [a, b], 0.6, [0., h]);
        }
    }
    s.tree(map(30., 20.), 0., 6.);
    s.tree(map(-20., 9.), 0., 5.);
}
