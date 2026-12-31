//! Eretoka, which people call Hat Island because it is one. Roi Mata is buried on it, and nobody lives there,
//! so all there is to see is stones, trees and sea. `+z` is where a boat would land.
use super::*;

pub(super) fn island(s: &mut Site) {
    let phase = s.phase.unwrap_or("quiet");
    s.polygon([112, 158, 150], &shore([112., 84.], 1.), -34., -1.);
    s.polygon(SAND, &shore([98., 71.], 1.), -34., 1.2);
    s.polygon(TURF, &shore([91., 64.], 1.), 1., 2.4);
    // The crown of the hat.
    s.polygon([92, 128, 74], &shore([44., 31.], 1.), 2.2, 9.);
    s.polygon([84, 120, 68], &shore([39., 27.], 1.), 8.9, 14.);
    let clear = Vec2::new(-52., 22.);
    let n = s.steps(110, 60, 30);
    for i in 0..n {
        let a = TAU * odd(i);
        let r = 0.2 + 0.72 * odd(i + 33).sqrt();
        let p = Vec2::new(86. * r * a.cos(), 60. * r * a.sin());
        if p.distance(clear) < 17.
            || (p / Vec2::new(47., 34.)).length() > 0.86
                && (p / Vec2::new(47., 34.)).length() < 1.04
        {
            continue;
        }
        let up = if (p / Vec2::new(42., 30.)).length() < 0.9 {
            13.8
        } else {
            2.2
        };
        let r = 2.8 + 1.6 * odd(i + 5);
        if i % 5 == 0 && up < 9. {
            palm(s, p, up, 10. + 3. * odd(i));
        } else {
            s.beam(OAK, point(p, up), point(p, up + 1.6 * r), 0.5);
            s.boulder(tone(LEAF, 12 * (i as i32 % 3) - 12), p, up + r, r);
        }
    }
    // Two big stones for him, and little ones for everyone who came with him.
    for (dx, h) in [(-1.3, 2.4), (1.4, 1.9)] {
        s.taper(
            BASALT,
            [clear.x + dx, clear.y - 3., 1., 0.5],
            2.2,
            2.4 + h,
            [0.6, 0.3],
        );
    }
    let rows = if phase == "farewell" { 0 } else { 22 };
    for i in 0..rows {
        let p = clear + Vec2::new(-9. + 18. * odd(i), -0.5 + 9. * odd(i + 12));
        s.boulder(CORAL, p, 2.35, 0.3 + 0.25 * odd(i + 2));
    }
    if phase == "farewell" {
        s.block(SAND, [clear.x, clear.y + 3., 20., 12.], 2.3, 3.06);
        for i in 0..5 {
            s.placed(
                Vec2::new(-66. + 11. * i as f32, 74. - 2. * (i % 2) as f32),
                1.3,
                |s| canoe(s, 11., -1., true),
            );
        }
        folk(
            s,
            &[
                (-60., 20.),
                (-58., 27.),
                (-54., 30.),
                (-49., 31.),
                (-44., 28.),
                (-42., 22.),
                (-61., 24.),
                (-46., 18.),
                (-52., 33.),
                (-57., 17.),
            ],
            2.4,
        );
    }
}
