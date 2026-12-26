//! El Tajín: the Pyramid of the Niches, seven tiers of square niches with a stair up the east side,
//! on its plaza with Buildings 2, 3, 4 and 5. `+x` runs along the bearing of 101 degrees.
use super::*;

const PLAN: Plan = Plan {
    mid: Vec2::new(40., -3.),
    yaw: 101.,
};
const RED: Colour = [172, 58, 44];
const BLUE: Colour = [58, 116, 142];
/// Niches on each side of each tier, from the ground up. The seventh had 17 in all.
const NICHES: [usize; 7] = [22, 19, 16, 13, 10, 7, 4];
/// The width of the lowest tier, how far each stands in from the one below, and its height.
const FOOT: f32 = 35.4;
const IN: f32 = 2.15;
const TIER: f32 = 2.6;

/// The colours of a building's walls, its niches and its stair's sides.
type Paint = [Colour; 3];
const PAINTED: Paint = [RED, SHADE, BLUE];
const BARE: Paint = [GREY, SHADE, GREY];

impl Site<'_> {
    /// One tier: a sloping foot, a wall of `n` niches a side and a cornice that leans out.
    fn niched(
        &mut self,
        [wall, dark, _]: Paint,
        [x, z, w, d]: [f32; 4],
        [lo, h]: [f32; 2],
        n: usize,
    ) {
        let y = |t: f32| lo + t * h;
        self.taper(wall, [x, z, w, d], lo, y(0.28), [w - 0.7, d - 0.7]);
        let [w1, d1] = [w - 0.7, d - 0.7];
        if self.near() {
            self.block(dark, [x, z, w1 - 1.4, d1 - 1.4], y(0.28), y(0.8));
            for (long, across, turned) in [(w1, d1, false), (d1, w1, true)] {
                let k = (n as f32 * long / w1.max(d1)).round().max(1.) as usize;
                let bay = long / k as f32;
                for i in 0..=k {
                    let u =
                        (bay * (i as f32) - 0.5 * long).clamp(0.2 - 0.5 * long, 0.5 * long - 0.2);
                    for side in [-1., 1.] {
                        let v = side * (0.5 * across - 0.36);
                        let at = if turned {
                            [x + v, z + u, 0.72, 0.4 * bay]
                        } else {
                            [x + u, z + v, 0.4 * bay, 0.72]
                        };
                        self.block(wall, at, y(0.28), y(0.8));
                    }
                }
            }
        } else {
            self.block(wall, [x, z, w1, d1], y(0.28), y(0.8));
        }
        self.taper(wall, [x, z, w1, d1], y(0.8), y(1.), [w + 0.3, d + 0.3]);
    }

    /// A stair up the `+x` side, from `foot` out to `head` in, between two sloping walls.
    fn east_stair(&mut self, [wall, dark, side]: Paint, [foot, head]: [f32; 2], h: f32, wide: f32) {
        let (a, b) = (Vec3::new(foot, 0., 0.), Vec3::new(head, h, 0.));
        self.climb(wall, a, b, wide, 0.);
        for k in [-1., 1.] {
            let off = Vec3::new(0.5, 0.4, k * (0.5 * wide + 0.6));
            self.climb(side, a + off.with_y(0.), b + off, 1.2, 0.);
        }
        // Five altars up the middle, each with three niches of its own.
        for i in 0..5 {
            let t = (i as f32 + 0.6) / 5.4;
            let p = a.lerp(b, t);
            let at = [p.x + 0.2, 0., 1.6, 3.2];
            self.block(wall, at, 0., p.y + 1.7);
            if self.near() {
                for j in -1..=1 {
                    let mid = Vec3::new(p.x + 1.03, p.y + 0.5, j as f32);
                    self.patch(dark, mid, Vec2::X, [-0.3, 0.3], [0., 0.8]);
                }
            }
        }
    }
}

pub(super) fn plaza(s: &mut Site) {
    match s.phase {
        Some("bright") => {
            niches(s, PAINTED, true);
            neighbours(s, PAINTED);
        }
        Some("wild") => wild(s),
        _ => {
            niches(s, BARE, false);
            neighbours(s, BARE);
        }
    }
}

fn niches(s: &mut Site, paint: Paint, whole: bool) {
    let p = PLAN.at(-7.3, 1.6);
    s.placed(p, 0., |s| {
        for (i, n) in NICHES.into_iter().enumerate() {
            let w = FOOT - 2. * IN * i as f32;
            if i == 6 && !whole {
                // The top tier is broken away behind.
                s.block(paint[0], [0.6, 0., w - 1.2, w - 0.6], 15.6, 17.);
                s.block(paint[0], [2.6, 0., w - 5.2, w - 0.6], 17., 18.2);
                break;
            }
            s.niched(paint, [0., 0., w, w], [TIER * i as f32, TIER], n);
        }
        s.east_stair(paint, [20.4, 5.2], 7. * TIER - 0.05, 9.);
        if whole {
            let room = [[0.; 2], [1.8, 2.6], [0.; 2], [0.; 2]];
            s.room(paint[0], [-0.6, 0., 6., 7.], 0.7, [18.2, 21.2], room);
            s.taper(paint[2], [-0.6, 0., 6., 7.], 21.2, 22.2, [7., 8.]);
        }
    });
}

/// Building 5 with its row of niches, low Building 2, blue Building 3 and Building 4.
fn neighbours(s: &mut Site, paint: Paint) {
    let bare = paint == BARE;
    s.placed(PLAN.at(27.2, -46.5), -10_f32.to_radians(), |s| {
        s.taper(paint[0], [0., 0., 24.4, 32.4], 0., 3.4, [22.6, 30.6]);
        s.niched(paint, [0., 0., 22., 30.], [3.4, 3.2], 12);
        s.niched(paint, [-3., 0., 11., 17.], [6.6, 3.], 7);
        s.climb(
            paint[0],
            Vec3::new(15.4, 0., 0.),
            Vec3::new(10.6, 6.6, 0.),
            6.,
            0.,
        );
        if !bare {
            let room = [[0.; 2], [1.6, 2.2], [0.; 2], [0.; 2]];
            s.room(paint[0], [-3., 0., 7., 10.], 0.6, [9.6, 12.2], room);
            s.taper(paint[2], [-3., 0., 7., 10.], 12.2, 13., [8., 11.]);
        }
    });
    s.placed(PLAN.at(30.9, -22.7), -6_f32.to_radians(), |s| {
        s.taper(paint[0], [0., 0., 14., 12.3], 0., 2.2, [12.6, 11.]);
    });
    s.placed(PLAN.at(85.5, -11.), 0., |s| {
        let blue = if bare { GREY } else { BLUE };
        for i in 0..6 {
            let k = 5.2 * i as f32;
            let [w, d] = [35.8 - k, 38. - k];
            let lo = 2. * i as f32;
            s.taper(blue, [0., 0., w, d], lo, lo + 1.2, [w - 1.2, d - 1.2]);
            s.block(blue, [0., 0., w - 1.1, d - 1.1], lo + 1.2, lo + 2.);
        }
        s.climb(
            blue,
            Vec3::new(20.6, 0., 0.),
            Vec3::new(4.6, 11.95, 0.),
            8.,
            0.,
        );
        if !bare {
            s.block(blue, [0., 0., 7., 8.], 12., 15.2);
            s.taper(CREAM, [0., 0., 7., 8.], 15.2, 16., [8., 9.]);
        }
    });
    s.placed(PLAN.at(47., 29.), 20_f32.to_radians(), |s| {
        if bare {
            // Only its front is dug out.
            s.taper(OVERGROWN, [0., -1., 43., 38.], 0., 10., [18., 15.]);
            s.taper(GREY, [0., 18., 30., 4.], 0., 2.4, [29., 3.]);
        } else {
            for i in 0..4 {
                let k = 7. * i as f32;
                let lo = 2.5 * i as f32;
                s.niched(
                    paint,
                    [0., 0., 44. - k, 40. - k],
                    [lo, 2.5],
                    [18, 15, 12, 9][i],
                );
            }
            s.climb(
                paint[0],
                Vec3::new(0., 0., 22.6),
                Vec3::new(0., 9.95, 9.6),
                9.,
                0.,
            );
        }
    });
}

/// The jungle over it all: steep green hills, with a corner of stone here and there.
fn wild(s: &mut Site) {
    let hills = [
        ([-7.3, 1.6], [34., 34., 16.5, 9.]),
        ([27.2, -46.5], [23., 31., 8., 9.]),
        ([85.5, -11.], [35., 37., 11., 10.]),
        ([47., 29.], [44., 40., 10., 14.]),
    ];
    let mut tops = Vec::new();
    for ([e, n], [l, w, h, cap]) in hills {
        let p = PLAN.at(e, n);
        s.taper(OVERGROWN, [p.x, p.y, l, w], 0., h, [cap, cap]);
        tops.push((p, Vec2::new(l, w) * 0.5, h, 0.5 * cap));
    }
    let p = PLAN.at(-7.3, 1.6);
    for i in 0..5 {
        let y = 2.6 * i as f32;
        s.block(
            GREY,
            [
                p.x + 16. - 2.15 * i as f32,
                p.y + 3. * (i % 3) as f32,
                2.6,
                5.,
            ],
            y,
            y + 2.4,
        );
    }
    s.forest([0., 0., 122., 118.], 190, [9., 19.], |q| {
        let mut lo = 0_f32;
        for &(p, half, h, cap) in &tops {
            let d = (q - p).abs();
            let share = ((half - d) / (half - cap)).min_element();
            lo = lo.max(h * share.clamp(0., 1.));
        }
        Some(lo)
    });
}
