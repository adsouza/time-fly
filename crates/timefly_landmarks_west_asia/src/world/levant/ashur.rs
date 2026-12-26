//! The temple tower of the god Ashur, in the city that gave Assyria its name.
use super::*;

pub(super) fn ziggurat(s: &mut Site) {
    match s.phase {
        Some("tower") => tower(s),
        Some("ruined") => {
            s.mound(EARTH, &HEAP.map(|(r, y)| (1.06 * r, 1.3 * y)), 5.);
            stumps(s, 7.);
        }
        _ => {
            s.mound(EARTH, &HEAP, 5.);
            stumps(s, 2.2);
            if s.phase == Some("dug") {
                // The diggers' tunnel, and the square foot they cleared round the core.
                let line = arch(2.4, 3., false, s.steps(5, 3, 2));
                for side in [-1., 1.] {
                    let at = Vec3::new(0., 0.62, side * 35.2);
                    s.block(MUD, [0., side * 33.8, 7., 3.], 0., 5.);
                    s.relief(DARK, at + Vec3::Z * side * 0.1, Vec2::Y * side, &line, 0.06);
                }
            }
        }
    }
}

/// Radius and height of what the rain has left.
const HEAP: [(f32, f32); 7] = [
    (38., 0.),
    (33., 3.),
    (25., 11.),
    (17., 17.),
    (11., 23.4),
    (6., 25.6),
    (0., 26.),
];

fn stumps(s: &mut Site, h: f32) {
    for side in [-1., 1.] {
        s.broken(MUD, [0., side * 43., 96., 3.], 0., h);
        s.broken(MUD, [side * 47., 0., 3., 84.], 0., h);
    }
}

fn tower(s: &mut Site) {
    s.with_finish(Finish::Plaster, |s| {
        let mut lo = 0.;
        for (i, h) in [17., 12., 9., 7.].into_iter().enumerate() {
            let size = 62. - 13. * i as f32;
            let c = [MUD, PLASTER, MUD, PLASTER][i];
            s.taper(c, [0., 0., size, size], lo, lo + h, [size - 2., size - 2.]);
            if s.near() {
                // Shallow buttresses all round.
                let n = (size / 5.) as usize;
                for k in 0..n {
                    let u = (size - 4.) * ((k as f32 + 0.5) / n as f32 - 0.5);
                    for side in [-1., 1.] {
                        let out = side * (0.5 * size - 0.3);
                        s.block(c, [u, out, 1.7, 1.2], lo, lo + h);
                        s.block(c, [out, u, 1.2, 1.7], lo, lo + h);
                    }
                }
            }
            lo += h;
            s.teeth(c, [0., 0., size - 2., size - 2.], lo, 2.8);
        }
        // The god's house, in blue glaze, on the top.
        s.block(PLASTER, [0., 0., 15., 12.], lo, lo + 6.);
        s.block([58, 96, 148], [0., 0., 15.3, 12.3], lo + 4.2, lo + 5.2);
        s.block(DARK, [0., -6.05, 2.4, 0.06], lo, lo + 3.4);
        s.teeth(PLASTER, [0., 0., 15., 12.], lo + 6., 2.2);
        // The way up came from a building beside it; the wall round both.
        s.climb(
            MUD,
            Vec3::new(38., 0., 0.),
            Vec3::new(29.5, 17., 0.),
            7.,
            0.,
        );
        for side in [-1., 1.] {
            s.block(MUD, [0., side * 43., 96., 3.], 0., 8.);
            s.block(MUD, [side * 47., 0., 3., 84.], 0., 8.);
            s.teeth(MUD, [0., side * 43., 96., 3.], 8., 3.);
        }
        s.block(DARK, [0., -44.55, 3., 0.06], 0., 4.6);
    });
}
