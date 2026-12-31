//! The opera house at Manaus, in the middle of the biggest forest there is. All of it came by ship but the
//! wood, and the wood went to Europe first to get polished. `-x` is the front.
use super::*;

const PINK: Colour = [222, 150, 138];
const TRIM: Colour = [246, 240, 228];
const GREY: Colour = [142, 160, 176];

pub(super) fn theatre(s: &mut Site) {
    // It stands up on its own terrace.
    s.block([196, 186, 168], [0., 0., 86., 52.], 0., 3.6);
    s.block(TRIM, [0., 0., 87., 53.], 3.3, 3.8);
    let wall = if s.phase == Some("grey") { GREY } else { PINK };
    let y = 3.8;
    for side in [-1., 1.] {
        s.placed(Vec2::new(-44., 12. * side), 0., |s| {
            s.stairs([-4., 0., 9., 8.], 0., 3.7)
        });
    }
    s.block(wall, [4., 0., 66., 32.], 0., y + 15.);
    s.block(TRIM, [4., 0., 67., 33.], y + 7., y + 7.8);
    s.block(TRIM, [4., 0., 67.4, 33.4], y + 14.4, y + 15.4);
    s.block(wall, [16., 0., 34., 24.], y + 15., y + 21.);
    s.ridged([150, 96, 78], [22., 0., 24., 25.], y + 20.9, 4.);
    for side in [-1., 1.] {
        let v = Vec2::new(0., side);
        for i in 0..11 {
            let x = -25. + 5.8 * i as f32;
            for k in [0., 7.6] {
                s.light(
                    TRIM,
                    Vec3::new(x, y + 1. + k, 16.04 * side),
                    v,
                    [2.9, 5.4],
                    false,
                );
                s.light(
                    PANE,
                    Vec3::new(x, y + 1.3 + k, 16.1 * side),
                    v,
                    [2., 4.6],
                    false,
                );
            }
            if i < 10 {
                s.block(TRIM, [x + 2.9, 16.2 * side, 0.7, 0.7], y, y + 14.6);
            }
        }
    }
    dome(s, y + 15.);
    front(s, wall, y);
    for i in 0..9 {
        for side in [-1., 1.] {
            let p = Vec2::new(-40. + 10. * i as f32, 25. * side);
            s.post(
                TRIM,
                p,
                &[(0.5, 3.8), (0.3, 4.4), (0.3, 5.2), (0.7, 5.8), (0., 6.)],
                7,
            );
        }
    }
    folk(s, &[(-39., 2.), (-38., 3.), (-37., -6.), (-40., 9.)], y);
    folk(s, &[(-56., 2.), (-57., 3.), (-60., -9.), (-55., 14.)], 0.);
}

/// Green and yellow and blue, 36,000 tiles of it.
fn dome(s: &mut Site, y: f32) {
    let p = Vec2::new(4., 0.);
    let n = s.steps(24, 16, 12);
    let r = 9.6;
    s.post(
        TRIM,
        p,
        &[(r + 0.6, y), (r + 0.6, y + 3.4), (r, y + 3.6)],
        n,
    );
    let c: [Colour; 4] = [[46, 126, 84], [238, 196, 62], [46, 96, 164], [238, 196, 62]];
    let m = s.steps(8, 5, 3);
    let at = |i: usize, k: usize| {
        let t = 0.5 * PI * k as f32 / m as f32 * 0.92;
        point(
            p + r * t.cos() * Vec2::from_angle(TAU * i as f32 / n as f32),
            y + 3.6 + 11. * t.sin(),
        )
    };
    for i in 0..n {
        for k in 0..m {
            let out = point(
                Vec2::from_angle(TAU * (i as f32 + 0.5) / n as f32),
                0.4 + k as f32 / m as f32,
            );
            face(
                s.m.part(c[(i + 2 * k) % 4]),
                &[at(i, k), at(i + 1, k), at(i + 1, k + 1), at(i, k + 1)],
                out,
            );
        }
    }
    s.m.collide(point(p, y + 7.), Vec3::new(1.5 * r, 14., 1.5 * r));
    s.post(
        TRIM,
        p,
        &[
            (1.7, y + 14.1),
            (1.7, y + 14.6),
            (1., y + 14.8),
            (0.9, y + 17.),
            (1.3, y + 17.2),
            (0., y + 19.),
        ],
        8,
    );
    s.beam(LIME, point(p, y + 18.6), point(p, y + 23.), 0.1);
    s.block(
        [46, 126, 84],
        [p.x + 1.4, p.y, 2.6, 0.08],
        y + 21.2,
        y + 23.,
    );
    s.block(
        [238, 196, 62],
        [p.x + 1.4, p.y, 1.3, 0.12],
        y + 21.7,
        y + 22.5,
    );
}

fn front(s: &mut Site, wall: Colour, y: f32) {
    let x = -32.;
    let out = Vec2::NEG_X;
    s.block(wall, [x, 0., 8., 20.], 0., y + 15.);
    s.block(TRIM, [x, 0., 9., 21.], y + 7., y + 7.8);
    s.block(TRIM, [x, 0., 9., 21.], y + 14.6, y + 15.6);
    s.taper(TRIM, [x - 3., 0., 2.4, 18.], y + 15.6, y + 20.6, [2., 4.]);
    s.figure(LIME, Vec2::new(x - 3., 0.), y + 20.5, 2.6);
    let f = x - 4.;
    for i in 0..5 {
        let z = -7.2 + 3.6 * i as f32;
        s.light(
            TRIM,
            Vec3::new(f - 0.03, y + 0.2, z),
            out,
            [2.6, 5.8],
            false,
        );
        s.light(
            DARK,
            Vec3::new(f - 0.09, y + 0.2, z),
            out,
            [1.9, 5.1],
            false,
        );
        s.light(
            PANE,
            Vec3::new(f - 0.09, y + 8.6, z),
            out,
            [1.9, 4.8],
            false,
        );
    }
    for i in 0..6 {
        let z = -9. + 3.6 * i as f32;
        for (a, b) in [(y, y + 7.), (y + 7.8, y + 14.6)] {
            s.post(
                TRIM,
                Vec2::new(f - 1., z),
                &[(0.5, a), (0.38, a + 0.6), (0.34, b - 0.5), (0.56, b)],
                8,
            );
        }
    }
    s.block(TRIM, [f - 0.8, 0., 2., 20.4], y + 7., y + 7.7);
    s.block(TRIM, [f - 0.8, 0., 2., 20.4], y + 14.5, y + 15.4);
}
