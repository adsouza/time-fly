//! The Three Sisters, on the end of a cliff at Katoomba. `-x` is the way back to everybody else.
use super::*;

const SAND: Colour = [204, 154, 104];
const WARM: Colour = [186, 128, 84];
const GREY: Colour = [160, 142, 122];
const GUM: Colour = [96, 116, 80];

pub(super) fn three(s: &mut Site) {
    let phase = s.phase.unwrap_or("bridge");
    let egg = |c: Vec2, half: [f32; 2], seed: usize| -> Vec<Vec2> {
        shore(half, seed).iter().map(|p| *p + c).collect()
    };
    // The hill of fallen bits, then the cliff, which gets lower where it's been longest.
    let base = Vec2::new(-30., 0.);
    s.crag(
        &[GUM, WARM, SAND, GREY, GUM],
        &[
            (egg(base, [215., 150.], 1), -6.),
            (egg(base, [150., 84.], 2), 58.),
            (egg(base, [132., 50.], 3), 74.),
            (egg(base, [124., 42.], 4), 112.),
            (egg(base, [116., 36.], 5), 118.),
        ],
        14.,
        0.03,
    );
    let tops = [(-6., 222.), (42., 218.), (84., 206.)];
    for (i, (x, top)) in tops.into_iter().enumerate() {
        sister(s, Vec2::new(x, 0.), top, i);
    }
    // The end of the plateau that they've walked away from.
    let end = Vec2::new(-108., 0.);
    s.placed(end, 0., |s| {
        s.crag(
            &[SAND, WARM, SAND, GUM],
            &[
                (shore([46., 52.], 11), 60.),
                (shore([42., 46.], 12), 120.),
                (shore([40., 44.], 13), 176.),
                (shore([36., 40.], 14), 226.),
            ],
            9.,
            0.04,
        );
    });
    for i in 0..s.steps(26, 18, 10) {
        let p = end + Vec2::new(-26. + 48. * odd(i), -28. + 56. * odd(i + 40));
        gum(s, p, 225.8, 8. + 5. * odd(i + 7));
    }
    for i in 0..s.steps(70, 40, 16) {
        let a = TAU * odd(i + 90);
        let p = base + Vec2::new(174. * a.cos(), 108. * a.sin());
        gum(s, p, 24., 13. + 8. * odd(i + 17));
    }
    if phase == "bridge" {
        // The first steps go down the back and over to the nearest sister, who's used to it.
        let [a, b] = [Vec3::new(-68., 176., 6.), Vec3::new(-27., 176., 4.)];
        s.block([150, 146, 138], [-70., 6., 6., 4.], 172., 176.1);
        for z in [-0.8, 0.8] {
            for y in [0., 1.1] {
                let up = Vec3::new(0., y, z);
                s.beam([118, 116, 112], a + up, b + up, 0.12);
            }
        }
        for i in 0..s.steps(20, 10, 5) {
            let t = (i as f32 + 0.5) / 20.;
            let p = a.lerp(b, t);
            s.block([164, 146, 116], [p.x, p.z, 1.9, 1.5], p.y - 0.1, p.y + 0.06);
        }
        folk(s, &[(-58., 5.2), (-44., 4.6), (-40., 4.4)], 176.06);
        // The look-out at Echo Point. You shout and it takes ages.
        s.block([176, 168, 152], [-84., 24., 16., 12.], 222., 226.6);
        s.ring(
            [118, 116, 112],
            Vec2::new(-84., 24.),
            [8.4, 8.7],
            226.5,
            227.7,
        );
        folk(
            s,
            &[(-80., 24.), (-79., 26.), (-81., 21.), (-86., 28.)],
            226.6,
        );
    }
}

/// One sister: a pillar in shelves, with a shoulder, and hair.
fn sister(s: &mut Site, p: Vec2, top: f32, i: usize) {
    let lo = 104.;
    let tall = top - lo;
    let at = |t: f32| lo + t * tall;
    let r = 1. - 0.08 * i as f32;
    let ring = |k: f32, seed: usize| shore([k * r * 19., k * r * 25.], seed + 20 * i);
    s.placed(p, 0.12 * i as f32, |s| {
        s.crag(
            &[WARM, SAND, GREY, SAND, WARM, GUM],
            &[
                (ring(1.16, 30), lo),
                (ring(1., 31), at(0.2)),
                (ring(0.86, 32), at(0.46)),
                (ring(0.88, 33), at(0.6)),
                (ring(0.68, 34), at(0.8)),
                (ring(0.36, 35), at(1.)),
            ],
            5.,
            0.05,
        );
        for (t, k) in [(0.33, 0.95), (0.6, 0.9), (0.8, 0.7)] {
            let shelf: Vec<Vec2> = ring(1.05 * k, 40);
            s.polygon(GREY, &shelf, at(t), at(t) + 1.4);
        }
        for k in 0..s.steps(9, 6, 3) {
            let v = Vec2::from_angle(TAU * k as f32 / 9.);
            let q = v * Vec2::new(14., 18.) * r;
            s.boulder(GUM, q, at(0.8), 2.2 + 1.4 * odd(k + i));
        }
    });
}

/// A gum tree. All its leaves hang down, so it's no good for shade.
fn gum(s: &mut Site, p: Vec2, lo: f32, h: f32) {
    let n = s.steps(7, 5, 4);
    s.post(
        [196, 184, 166],
        p,
        &[(0.04 * h, lo - 1.), (0.025 * h, lo + 0.6 * h)],
        4,
    );
    s.post(
        GUM,
        p,
        &[
            (0.12 * h, lo + 0.42 * h),
            (0.3 * h, lo + 0.62 * h),
            (0.22 * h, lo + 0.86 * h),
            (0., lo + h),
        ],
        n,
    );
}
