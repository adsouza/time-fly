//! The brick bridge over the Venta at Kuldīga: seven arches, wide enough for two carriages to pass, as the
//! rules of 1874 asked. `+x` runs along it.
use super::*;

const LONG: f32 = 164.;
const WIDE: f32 = 8.;
const N: usize = 7;
const RED: Colour = [170, 88, 66];
const PALER: Colour = [184, 104, 80];

pub(super) fn bridge(s: &mut Site) {
    let mended = s.phase == Some("now");
    let step = LONG / N as f32;
    let (span, spring, rise, top) = (18.4, 1.6, 5., 7.8);
    for i in 0..N {
        let x = (i as f32 + 0.5 - 0.5 * N as f32) * step;
        // The two in the middle were blown up in the first war, and are a little newer.
        let c = if mended && (i == 2 || i == 3) {
            PALER
        } else {
            RED
        };
        s.arch_bay(c, [x, 0., span, WIDE], spring, rise, top);
        for side in [-1., 1.] {
            let z = side * (0.5 * WIDE - 0.2);
            let k = s.steps(14, 8, 5);
            let at = |i: usize| {
                let (sin, cos) = (PI * i as f32 / k as f32).sin_cos();
                Vec3::new(
                    x + 0.51 * span * cos,
                    spring + (rise + 0.25) * sin,
                    z + side * 0.24,
                )
            };
            if s.near() {
                for i in 0..k {
                    s.beam(tone(RED, -26), at(i), at(i + 1), 0.46);
                }
            }
        }
    }
    for i in 0..=N {
        let x = (i as f32 - 0.5 * N as f32) * step;
        let end = i == 0 || i == N;
        let l = if end { 9. } else { step - span + 0.2 };
        let x = if i == 0 {
            x - 2.
        } else if end {
            x + 2.
        } else {
            x
        };
        s.block(RED, [x, 0., l, WIDE], -2., top);
        if !end {
            // The feet are boulders, pointed against the ice.
            for side in [-1., 1.] {
                s.post(
                    STONE,
                    Vec2::new(x, side * (0.5 * WIDE + 0.2)),
                    &[(3.3, -2.), (3., 1.8), (0.4, 3.4), (0., 3.4)],
                    6,
                );
            }
            s.block(STONE, [x, 0., l + 1.4, WIDE + 0.4], -2., 1.8);
        }
    }
    let l = LONG + 13.;
    s.block(COBBLES, [0., 0., l, WIDE - 1.], top - 0.2, top + 0.12);
    for side in [-1., 1.] {
        let z = side * (0.5 * WIDE - 0.25);
        s.block(RED, [0., z, l, 0.5], top - 0.1, top + 1.);
        s.block(STONE, [0., z, l, 0.7], top + 1., top + 1.15);
        s.block(
            tone(RED, -26),
            [0., z + side * 0.26, l, 0.3],
            top - 0.7,
            top - 0.3,
        );
        if mended {
            for t in bays(LONG, s.steps(8, 8, 0).max(1)) {
                let p = Vec2::new(t, z);
                s.rod(DARK, point(p, top + 1.), point(p, top + 4.2), 0.07);
                s.post(
                    GOLD,
                    p,
                    &[(0.2, top + 4.2), (0.28, top + 4.7), (0., top + 5.)],
                    6,
                );
            }
        }
    }
    folk(
        s,
        &[
            (-40., 1.),
            (-38.6, 1.4),
            (12., -2.),
            (55., 0.6),
            (56., -0.4),
        ],
        top + 0.12,
    );
    if !mended {
        cart(s, Vec2::new(-12., -1.6), top + 0.12);
        cart(s, Vec2::new(24., 1.8), top + 0.12);
    }
}

fn cart(s: &mut Site, p: Vec2, y: f32) {
    if !s.near() {
        return;
    }
    s.block(LOG, [p.x, p.y, 3., 1.5], y + 0.8, y + 1.5);
    s.block([198, 172, 96], [p.x, p.y, 2.8, 1.4], y + 1.5, y + 2.4);
    for x in [-1., 1.] {
        for z in [-0.85, 0.85] {
            let c = Vec3::new(p.x + x, y + 0.6, p.y + z);
            s.rod(OAK, c - Vec3::Z * 0.06, c + Vec3::Z * 0.06, 0.6);
        }
    }
    let h = p.x + 3.6;
    s.block(EARTH, [h, p.y, 1.9, 0.6], y + 0.9, y + 1.7);
    for x in [-0.8, 0.8] {
        for z in [-0.2, 0.2] {
            s.block(EARTH, [h + x, p.y + z, 0.18, 0.18], y, y + 1.);
        }
    }
    let neck = [
        Vec3::new(h + 0.8, y + 1.5, p.y),
        Vec3::new(h + 1.4, y + 2.4, p.y),
    ];
    s.beam(EARTH, neck[0], neck[1], 0.4);
    s.beam(EARTH, neck[1], neck[1] + Vec3::new(0.7, -0.2, 0.), 0.3);
}
