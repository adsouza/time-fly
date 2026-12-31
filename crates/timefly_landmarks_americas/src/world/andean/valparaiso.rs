//! The Concepción lift: two cars on one rope, up a hill that's too steep for a street. When one goes up
//! the other one has to come down. `-x` is the bottom.
use super::*;

const HALF: Vec2 = Vec2::new(64., 42.);
const TOP: f32 = 47.;
const TIN: [Colour; 7] = [
    [212, 92, 76],
    [234, 186, 82],
    [98, 154, 178],
    [128, 166, 112],
    [226, 214, 190],
    [184, 118, 158],
    [226, 138, 84],
];

/// The hill. It's the edge of a much bigger one.
fn hill(p: Vec2) -> f32 {
    let ease = |t: f32| t.clamp(0., 1.);
    let wave = 1.6 * (0.23 * p.x + 1.).sin() * (0.19 * p.y).cos();
    let side = ease((HALF.y - 1. - p.y.abs()) / 13.);
    let back = ease((HALF.x - 1. - p.x) / 13.);
    let up = ease((p.x + 25.) / 49.);
    let bumps = if p.y.abs() > 7. && p.x.abs() < 24. {
        wave
    } else {
        0.
    };
    (TOP * up + bumps * up.min(1. - up) * 4.) * side.min(back)
}

pub(super) fn funicular(s: &mut Site) {
    let old = s.phase == Some("water");
    s.land(HALF, [64, 42], hill, |p, steep| {
        let h = hill(p);
        Some(if h < 0.4 {
            [168, 162, 150]
        } else if steep > 1.2 {
            [170, 138, 104]
        } else if h > 0.97 * TOP {
            [184, 176, 160]
        } else {
            [128, 142, 92]
        })
    });
    s.heap(HALF, 4., hill);
    track(s);
    // Where the two cars have got to.
    let wood = if old { [150, 98, 62] } else { [204, 72, 58] };
    for (z, t) in [(-2.1, 0.72), (2.1, 0.28)] {
        car(s, wood, z, t, old);
    }
    stations(s, old);
    houses(s, old);
    folk(
        s,
        &[
            (-40., 2.),
            (-41., 3.),
            (-43., -6.),
            (-38., 10.),
            (-46., 14.),
        ],
        0.,
    );
    folk(s, &[(42., 14.), (43., 16.), (40., -14.), (44., -10.)], TOP);
}

/// A point `t` of the way up the rails.
fn way(t: f32, z: f32) -> Vec3 {
    Vec3::new(-25. + 49. * t, 1.3 + TOP * t, z)
}

fn track(s: &mut Site) {
    for z in [-2.1, 2.1] {
        for r in [-0.8, 0.8] {
            s.beam([116, 92, 78], way(0., z + r), way(1., z + r), 0.16);
        }
        s.rod(
            DARK,
            way(0., z) + 0.2 * Vec3::Y,
            way(1., z) + 0.2 * Vec3::Y,
            0.05,
        );
    }
    for i in 0..s.steps(33, 16, 8) {
        let t = i as f32 / (s.steps(33, 16, 8) - 1) as f32;
        s.beam(
            OAK,
            way(t, -3.4) - 0.3 * Vec3::Y,
            way(t, 3.4) - 0.3 * Vec3::Y,
            0.15,
        );
        if i % 2 == 0 {
            for z in [-3.2, 0., 3.2] {
                let p = way(t, z);
                s.beam(OAK, p - 0.3 * Vec3::Y, Vec3::new(p.x, p.y - 2.2, z), 0.15);
            }
        }
    }
}

/// A box for seven people, flat on a frame that's a wedge.
fn car(s: &mut Site, c: Colour, z: f32, t: f32, water: bool) {
    let p = way(t, z);
    let [x, y] = [p.x, p.y];
    let up = TOP / 49.;
    for side in [-1.1, 1.1] {
        let q = |a: f32, h: f32| Vec3::new(x + a, y + h, z + side);
        s.beam(DARK, q(-1.7, 0.2 - 1.7 * up), q(1.7, 0.2 + 1.7 * up), 0.14);
        s.beam(DARK, q(-1.7, 0.2 - 1.7 * up), q(-1.7, 2.), 0.14);
        s.beam(DARK, q(-1.7, 2.), q(1.7, 2.), 0.14);
    }
    if water {
        // The tank. They filled the top one up and it pulled the other one.
        s.block(ZINC, [x - 0.8, z, 1.5, 2.], y + 0.8, y + 1.9);
    }
    s.block(c, [x, z, 3.4, 2.7], y + 2., y + 4.6);
    s.block(tone(c, -34), [x, z, 3.8, 3.], y + 4.5, y + 4.8);
    for v in SIDES {
        let half = if v.x == 0. { 1.36 } else { 1.71 };
        for k in [-0.6, 0.6] {
            pane(
                s,
                PANE,
                Vec3::new(x, y + 3.2, z) + point(half * v + k * v.perp(), 0.),
                v,
                [0.85, 1.],
            );
        }
    }
}
const ZINC: Colour = [152, 158, 160];

fn stations(s: &mut Site, old: bool) {
    let c = if old {
        [196, 176, 140]
    } else {
        [236, 208, 120]
    };
    s.block(c, [-31., 0., 10., 11.], 0., 6.);
    s.ridged(ZINC, [-31., 0., 11.4, 12.4], 5.9, 2.4);
    s.light(DARK, Vec3::new(-25.97, 0.4, 0.), Vec2::X, [8., 5.], false);
    s.light(
        OAK,
        Vec3::new(-36.04, 0.2, -2.6),
        Vec2::NEG_X,
        [2.4, 3.6],
        false,
    );
    s.light(
        PANE,
        Vec3::new(-36.04, 1.4, 2.6),
        Vec2::NEG_X,
        [2.4, 2.4],
        false,
    );
    pane(s, LIME, Vec3::new(-36.06, 4.5, 0.), Vec2::NEG_X, [7., 0.9]);
    s.block(c, [31., 0., 12., 12.], TOP - 0.4, TOP + 6.);
    s.ridged(ZINC, [31., 0., 13.4, 13.4], TOP + 5.9, 2.6);
    s.light(
        DARK,
        Vec3::new(24.96, TOP + 0.6, 0.),
        Vec2::NEG_X,
        [8., 4.8],
        false,
    );
    // The walk along the edge, where people look at the ships.
    for z in [-19., 19.] {
        s.block([176, 168, 152], [27., z, 5., 22.], TOP - 3., TOP + 0.3);
        for i in 0..s.steps(12, 6, 3) {
            let q = z - 10.5 + 21. * i as f32 / (s.steps(12, 6, 3) - 1) as f32;
            s.block(LIME, [24.7, q, 0.24, 0.24], TOP + 0.3, TOP + 1.4);
        }
        s.beam(
            LIME,
            Vec3::new(24.7, TOP + 1.4, z - 10.6),
            Vec3::new(24.7, TOP + 1.4, z + 10.6),
            0.1,
        );
    }
}

/// The houses, in tin off the ships' floors and whatever paint was left over from the ships.
fn houses(s: &mut Site, old: bool) {
    for j in 0..4 {
        for i in 0..4 {
            for side in [-1., 1.] {
                let k = i * 3 + j * 5 + usize::from(side > 0.);
                let p = Vec2::new(
                    -17. + 11.4 * i as f32 + (k % 3) as f32,
                    side * (11.4 + 7.6 * j as f32),
                );
                if j == 3 || (old && k % 4 == 1) || (i == 3 && j > 1) {
                    continue;
                }
                let [l, w] = [7. + (k % 2) as f32, 6.2];
                let lo = hill(p - Vec2::X * 4.).min(hill(p + Vec2::new(-4., 3. * side)));
                let hi = hill(p + Vec2::X * 3.) + 4.2 + (k % 3) as f32;
                let c = if old {
                    tone(TIN[(k + 4) % 7], -8)
                } else {
                    TIN[k % 7]
                };
                s.block(c, [p.x, p.y, l, w], lo - 1., hi);
                s.ridged(
                    tone(ZINC, -10 * (k % 3) as i32),
                    [p.x, p.y, l + 0.8, w + 0.8],
                    hi - 0.1,
                    1.5,
                );
                let mut y = hi - 2.3;
                while y > lo + 0.6 {
                    for q in [-1.6, 1.6] {
                        sash(
                            s,
                            LIME,
                            Vec3::new(p.x - 0.5 * l - 0.03, y, p.y + q),
                            Vec2::NEG_X,
                            [1., 1.5],
                        );
                    }
                    y -= 3.1;
                }
            }
        }
    }
}
