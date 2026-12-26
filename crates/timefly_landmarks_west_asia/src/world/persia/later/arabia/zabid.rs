//! The Great Mosque of Zabid, the heart of a town of scholars on the hot plain by the Red Sea: long
//! halls of brick arches round a court, all washed white, and a stout minaret with eight sides.
//!
//! `+x` runs east (a little south), `+z` south. The faithful look north, to Mecca.
use super::*;

const HALF: Vec2 = Vec2::new(36., 33.);
const COURT: [f32; 4] = [2., 4., 30., 24.];
const ROOF: f32 = 6.4;

pub(super) fn mosque(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    let white = stage == "now";
    let c = if white { GYPSUM } else { [190, 150, 110] };
    s.block(DUST, [0., 0., 84., 78.], 0., LOW);
    s.with_finish(
        if white {
            Finish::Plaster
        } else {
            Finish::Brick
        },
        |s| {
            let whole = [0., 0., 2. * HALF.x, 2. * HALF.y];
            ring(s, c, whole, COURT, [0., ROOF]);
            s.teeth(c, whole, ROOF, 1.7);
            let (l, w) = (0.5 * COURT[2], 0.5 * COURT[3]);
            let mid = Vec2::new(COURT[0], COURT[1]);
            for side in [-1., 1.] {
                let z = mid.y + side * w;
                let ends = [Vec2::new(mid.x - l, z), Vec2::new(mid.x + l, z)];
                s.blind(NIGHT, ends, Vec2::new(0., -side), 8, [LOW, 2.7, 4.6]);
                let x = mid.x + side * l;
                let ends = [Vec2::new(x, mid.y - w), Vec2::new(x, mid.y + w)];
                s.blind(NIGHT, ends, Vec2::new(-side, 0.), 6, [LOW, 2.7, 4.6]);
                let u = side * HALF.x;
                let ends = [Vec2::new(u, -HALF.y), Vec2::new(u, HALF.y)];
                s.blind(TIMBER, ends, Vec2::new(side, 0.), 7, [LOW, 1.6, 2.8]);
            }
            let ends = [Vec2::new(-HALF.x, HALF.y), Vec2::new(HALF.x, HALF.y)];
            s.blind(TIMBER, ends, Vec2::Y, 6, [LOW, 1.8, 3.]);
            if stage != "court" {
                // Domes over the way to the prayer niche and the corners of the great hall.
                let place = [
                    [2., -28., 3.4],
                    [2., -20., 2.6],
                    [-29., -27., 3.],
                    [30., -27., 3.],
                ];
                for [x, z, r] in place {
                    s.post(
                        c,
                        Vec2::new(x, z),
                        &[(r, ROOF), (r, ROOF + 1.)],
                        s.steps(12, 8, 5),
                    );
                    s.onion(c, Vec2::new(x, z), ROOF + 1., [r, 0.9 * r], 0.);
                }
                s.cupolas(c, [2., -20., 62., 22.], ROOF + 0.02, 7.4, |p| {
                    place
                        .iter()
                        .any(|q| p.distance(Vec2::new(q[0], q[1])) < q[2] + 3.)
                });
                minaret(s, c);
            }
        },
    );
    s.block(FLAGS, COURT, 0., LOW + 0.14);
    s.block(WATER, [mid_x(), COURT[1], 4., 4.], 0., LOW + 0.4);
}

const fn mid_x() -> f32 {
    COURT[0]
}

/// A square foot, a shaft of eight sides with rows of blind arches, and a cap like a pine cone.
fn minaret(s: &mut Site, c: Colour) {
    let p = Vec2::new(-14., HALF.y + 1.);
    s.block(c, [p.x, p.y, 7., 7.], 0., 9.);
    s.post(c, p, &[(3.2, 9.), (2.9, 19.6), (3.3, 20.2), (3.3, 20.8)], 8);
    s.post(
        c,
        p,
        &[
            (2.3, 20.8),
            (2.2, 23.6),
            (1.9, 25.2),
            (1.2, 27.4),
            (0., 29.),
        ],
        8,
    );
    if !s.near() {
        return;
    }
    for i in 0..8 {
        let out = Vec2::from_angle(TAU * (i as f32 + 0.5) / 8.);
        for (y, r) in [(10., 2.94), (14.6, 2.82)] {
            s.panel([206, 190, 162], p + out * r, out, [1.5, 3.8], y);
        }
        s.panel(NIGHT, p + out * 2.09, out, [0.9, 1.7], 21.1);
    }
}
