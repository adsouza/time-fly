//! Áísínai'pi, where the stones have hats on and the walls have been written on. What's written is left as
//! it is here: marks, and no more. `+z` is the river.
use super::*;

const PALE: Colour = [214, 194, 156];
const WARM: Colour = [198, 168, 126];
const CAP: Colour = [150, 118, 88];
const LOG: Colour = [156, 132, 104];

pub(super) fn valley(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    cliff(s);
    for i in 0..s.steps(26, 26, 18) {
        let t = i as f32;
        let p = Vec2::new(
            -56. + 112. * ((0.618 * t) % 1.),
            -6. + 17. * ((0.414 * t) % 1.),
        );
        if post_ground(p) {
            continue;
        }
        hoodoo(s, p, 3.4 + 1.5 * ((i * 5) % 4) as f32);
    }
    match phase {
        "stones" => {}
        "burnt" => {
            for (x, z, l, w) in [(16., 22., 15., 6.), (36., 24., 12., 6.)] {
                s.broken([70, 62, 58], [x, z, l, w], 0., 1.4);
                s.block([128, 116, 104], [x, z, 1.4, 1.4], 0., 4.);
            }
        }
        _ => post(s, phase == "police"),
    }
    if phase == "now" {
        folk(s, &[(-14., 18.), (-13., 19.), (-20., 17.), (8., 30.)], 0.);
    }
}

fn post_ground(p: Vec2) -> bool {
    p.x > 4. && p.y > 9.
}

/// The sandstone wall behind. It's in shelves, because it was a beach, a lot of times.
fn cliff(s: &mut Site) {
    let n = 9;
    for i in 0..n {
        let x = -56. + 14. * i as f32;
        let back = 2.4 * (1.7 * i as f32).sin();
        let mut y = 0.;
        for (k, h) in [4.2, 3.1, 3.8, 2.3].into_iter().enumerate() {
            let k = k as f32;
            let d = 15. - 1.5 * k;
            let z = -21. + back - 0.7 * k;
            s.taper(
                if (k as usize).is_multiple_of(2) {
                    PALE
                } else {
                    WARM
                },
                [x, z, 16.4 - 0.7 * k, d],
                y - 0.05,
                y + h,
                [15.6 - 0.7 * k, d - 1.],
            );
            y += h;
        }
        s.block(
            [164, 160, 104],
            [x, -23. + back, 14., 10.],
            y - 0.1,
            y + 0.25,
        );
    }
}

/// A neck and a hat. The hat's a harder stone, and it's the only reason there's still a neck.
fn hoodoo(s: &mut Site, p: Vec2, h: f32) {
    let r = 0.3 * h;
    let n = s.steps(11, 8, 6);
    s.post(
        PALE,
        p,
        &[(1.1 * r, 0.), (0.8 * r, 0.34 * h), (0.56 * r, 0.72 * h)],
        n,
    );
    s.post(WARM, p, &[(0.56 * r, 0.7 * h), (0.7 * r, 0.82 * h)], n);
    s.post(
        CAP,
        p + Vec2::new(0.08 * r, 0.),
        &[
            (0.7 * r, 0.8 * h),
            (1.3 * r, 0.86 * h),
            (1.16 * r, 0.97 * h),
            (0., 1.02 * h),
        ],
        n,
    );
}

/// The police: a few men in red coats, who'd come to stop everybody stealing everybody's horses.
fn post(s: &mut Site, busy: bool) {
    for (x, z, l, w) in [(16., 22., 15., 6.), (36., 24., 12., 6.), (50., 16., 6., 8.)] {
        s.block(LOG, [x, z, l, w], 0., 2.8);
        s.ridged([124, 112, 98], [x, z, l + 1., w + 1.2], 2.7, 2.);
        s.block([128, 116, 104], [x + 0.3 * l, z, 1., 1.], 3.4, 5.9);
        pane(
            s,
            OAK,
            Vec3::new(x, 0.1, z + 0.5 * w + 0.03),
            Vec2::Y,
            [1.1, 2.],
        );
        if l > 8. {
            for t in [-0.3, 0.3] {
                sash(
                    s,
                    LIME,
                    Vec3::new(x + t * l, 1., z + 0.5 * w + 0.03),
                    Vec2::Y,
                    [1., 1.],
                );
            }
        }
    }
    s.beam(LIME, Vec3::new(26., 0., 32.), Vec3::new(26., 9., 32.), 0.18);
    s.block([182, 60, 52], [27.5, 32., 2.8, 0.08], 7.2, 8.8);
    for i in 0..8 {
        let a = Vec3::new(40. + 2.6 * i as f32, 1.2, 34.);
        s.rod(LOG, a, a + Vec3::X * 2.6, 0.1);
        s.rod(LOG, a - Vec3::Y * 1.2, a, 0.12);
    }
    if busy && s.near() {
        for (x, z) in [(20., 28.), (22., 28.4), (30., 30.)] {
            s.figure([190, 48, 44], Vec2::new(x, z), 0., 1.75);
        }
    }
}
