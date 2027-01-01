//! A hop warehouse in the Prague Suburb of Žatec, where the hops of half of Bohemia were dried, smoked with
//! sulphur and pressed into sacks. `+x` runs along the longest one.
use super::*;

const BRICK: Colour = [176, 104, 80];
const PALE: Colour = [226, 208, 170];
const ROOF: Colour = [140, 80, 62];

pub(super) fn warehouse(s: &mut Site) {
    let now = s.phase == Some("now");
    s.block([172, 166, 156], [0., 26., 84., 22.], 0., LOW);
    s.with_finish(Finish::Brick, |s| {
        store(s, [0., 0., 44., 16.], 15., 5);
        store(s, [-32., 8., 16., 30.], 12., 4);
        store(s, [34., 6., 18., 26.], 17., 5);
        for (x, z, h, live) in [
            (-10., -11., 30., true),
            (24., -8., 34., true),
            (-40., -10., 26., false),
        ] {
            chimney(s, Vec2::new(x, z), h);
            if live && !now {
                smoke(s, [232, 224, 176], Vec3::new(x, h - 0.4, z), 16.);
            }
        }
    });
    if now {
        lighthouse(s);
        hop_poles(s);
    } else {
        sacks(s);
    }
}

/// Rows of small windows, kept shut, for sun spoils hops. Little hatted vents ride on the roof.
fn store(s: &mut Site, [x, z, l, w]: [f32; 4], top: f32, floors: usize) {
    s.block(BRICK, [x, z, l, w], 0., top);
    let along = l > w;
    s.placed(Vec2::new(x, z), if along { 0. } else { FRAC_PI_2 }, |s| {
        let [l, w] = if along { [l, w] } else { [w, l] };
        s.taper(
            ROOF,
            [0., 0., l + 0.4, w + 1.2],
            top,
            top + 0.42 * w,
            [l + 0.2, 0.3],
        );
        let line = [
            Vec2::new(-0.5 * w, 0.),
            Vec2::new(0.5 * w, 0.),
            Vec2::new(0., 0.42 * w + 0.6),
        ];
        for side in [-1., 1.] {
            let v = Vec2::new(side, 0.);
            s.relief(
                BRICK,
                Vec3::new(side * (0.5 * l + 0.1), top, 0.),
                v,
                &line,
                0.5,
            );
        }
        let high = (top - 1.) / floors as f32;
        for (v, far, long) in [
            (Vec2::Y, 0.5 * w, l),
            (Vec2::NEG_Y, 0.5 * w, l),
            (Vec2::X, 0.5 * l, w),
            (Vec2::NEG_X, 0.5 * l, w),
        ] {
            let on = |u: f32, k: f32, y: f32| point(v * (far + k) + v.perp() * u, y);
            let n = (long / 3.4).round() as usize;
            for f in 0..floors {
                let y = high * f as f32;
                s.placed(v * far, v.to_angle(), |s| {
                    s.block(
                        PALE,
                        [0.06, 0., 0.3, long + 0.3],
                        y + high - 0.2,
                        y + high + 0.1,
                    );
                });
                for (i, u) in bays(long - 1., n).enumerate() {
                    let gate = f == 0 && i == n / 2;
                    if gate {
                        s.light(PALE, on(u, 0.05, LOW), v, [3., 3.], false);
                        s.light(OAK, on(u, 0.11, LOW), v, [2.3, 2.6], false);
                    } else {
                        s.light(PALE, on(u, 0.05, y + 0.8), v, [1.6, 1.7], false);
                        let c = if i % 3 == 0 { PANE } else { [96, 82, 64] };
                        s.light(c, on(u, 0.11, y + 1.), v, [1., 1.2], false);
                    }
                }
            }
        }
        for u in bays(l, (l / 7.) as usize) {
            let y = top + 0.42 * w;
            s.block(OAK, [u, 0., 1.6, 1.6], y - 0.8, y + 1.3);
            s.taper(ROOF, [u, 0., 2.4, 2.4], y + 1.3, y + 2.4, [0.2, 0.2]);
        }
        // A beam with a pulley lifts the sacks to the loft.
        let p = Vec3::new(0.5 * l, top + 1.6, 0.);
        s.beam(OAK, p, p + Vec3::X * 2., 0.16);
        s.rod(
            DARK,
            p + Vec3::X * 1.8,
            p + Vec3::new(1.8, 2. - top, 0.),
            0.04,
        );
    });
}

fn chimney(s: &mut Site, p: Vec2, h: f32) {
    s.block(BRICK, [p.x, p.y, 3.4, 3.4], 0., 6.);
    s.block(PALE, [p.x, p.y, 3.8, 3.8], 6., 6.5);
    s.post(BRICK, p, &[(1.4, 6.5), (0.9, h)], 8);
    s.post(PALE, p, &[(1.2, h - 1.4), (1.3, h - 0.4), (1., h)], 8);
}

/// The Hop Lighthouse of 2010: 42 m of steel for looking at hop fields, a very long way from any sea.
fn lighthouse(s: &mut Site) {
    const STEEL: Colour = [150, 158, 152];
    let p = Vec2::new(4., 24.);
    let half = 3.05;
    s.with_finish(Finish::PaintedSteel, |s| {
        let c =
            [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)].map(|(x, z)| p + Vec2::new(x, z) * half);
        for i in 0..4 {
            let [a, b] = [c[i], c[(i + 1) % 4]];
            s.beam(STEEL, point(a, 0.), point(a, 38.), 0.2);
            for k in 0..9 {
                let y = 4.2 * k as f32;
                s.beam(STEEL, point(a, y + 4.2), point(b, y + 4.2), 0.12);
                let [u, v] = if k % 2 == 0 { [a, b] } else { [b, a] };
                s.beam(STEEL, point(u, y), point(v, y + 4.2), 0.09);
            }
        }
        s.block(STEEL, [p.x, p.y, 2.6, 2.6], 0., 36.);
        s.block([112, 146, 84], [p.x, p.y, 8.2, 8.2], 33.6, 34.2);
        s.block([112, 146, 84], [p.x, p.y, 7.4, 7.4], 38., 38.6);
        s.taper([112, 146, 84], [p.x, p.y, 7., 7.], 38.6, 42., [0.5, 0.5]);
    });
}

/// A small hop garden, with the plants climbing up strings.
fn hop_poles(s: &mut Site) {
    for i in 0..5 {
        for j in 0..3 {
            let p = Vec2::new(-34. + 5. * i as f32, 31. + 4. * j as f32);
            s.beam(OAK, point(p, 0.), point(p, 7.), 0.1);
            for k in [-1., 1.] {
                let q = p + Vec2::X * k;
                s.post([98, 140, 58], q, &[(0.2, LOW), (0.5, 4.), (0.16, 6.8)], 5);
            }
        }
    }
    for j in 0..3 {
        let z = 31. + 4. * j as f32;
        s.rod(DARK, Vec3::new(-35., 7., z), Vec3::new(-13., 7., z), 0.04);
    }
}

/// Sacks as long as a bed, each with the town's seal, waiting for a cart.
fn sacks(s: &mut Site) {
    for i in 0..14 {
        let row = (i / 5) as f32;
        let x = -8. + 1.5 * (i % 5) as f32 + 0.7 * row;
        let y = LOW + 0.6 + 1. * row;
        s.beam(
            [214, 198, 158],
            Vec3::new(x, y, 20.),
            Vec3::new(x, y, 22.6),
            0.56,
        );
    }
    s.placed(Vec2::new(8., 23.), 0.2, |s| {
        s.block(OAK, [0., 0., 5., 2.], LOW + 1., LOW + 1.3);
        for (x, z) in [(-1.7, 1.2), (1.7, 1.2), (-1.7, -1.2), (1.7, -1.2)] {
            let at = Vec3::new(x, LOW + 0.75, z);
            s.beam([90, 68, 48], at - Vec3::Z * 0.1, at + Vec3::Z * 0.1, 0.75);
        }
        s.beam(
            [214, 198, 158],
            Vec3::new(-1.6, LOW + 1.9, 0.),
            Vec3::new(1.4, LOW + 1.9, 0.),
            0.6,
        );
    });
}
