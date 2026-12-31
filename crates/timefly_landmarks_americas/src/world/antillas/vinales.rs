//! A mogote at Viñales, which is a hill with straight sides like a tooth, and the tobacco farms round it.
//! In 1961 they painted a snail and two dinosaurs on one. `-x` is the painted side.
use super::*;

const CLIFF: Colour = [174, 164, 144];
const BUSH: Colour = [84, 122, 66];
const RED_EARTH: Colour = [168, 92, 62];

pub(super) fn mogote(s: &mut Site) {
    let painted = s.phase == Some("painted");
    hill(s);
    if painted {
        mural(s);
    }
    // Fields of red earth with rows of tobacco, and tall barns full of leaves drying.
    for (i, (x, z)) in [(-118., -62.), (-118., 52.), (-160., -20.), (-160., 40.)]
        .into_iter()
        .enumerate()
    {
        s.block(RED_EARTH, [x, z, 36., 44.], 0., 0.66);
        let n = s.steps(12, 8, 4);
        for k in 0..n {
            s.block(
                [112, 152, 74],
                [x, z - 20. + 40. * k as f32 / (n - 1) as f32, 33., 1.4],
                0.6,
                1.3 + 0.2 * (i % 2) as f32,
            );
        }
    }
    for (x, z) in [(-116., -10.), (-186., 4.), (-90., 84.)] {
        barn(s, Vec2::new(x, z));
    }
    hut(s, [-134., 14., 9., 6.], 0., 2.6);
    for (x, z, h) in [
        (-140., 6., 14.),
        (-128., -34., 15.),
        (-104., 20., 13.),
        (-182., -20., 16.),
        (-150., 70., 14.),
    ] {
        palm(s, Vec2::new(x, z), 0., h);
    }
    ox(s, Vec2::new(-138., -44.));
    folk(
        s,
        &[(-141.4, -44.), (-124., 20.), (-122., 44.), (-164., -8.)],
        0.63,
    );
}

/// Straight sides with holes in, and a wood on top that nobody can get to.
fn hill(s: &mut Site) {
    let ring = |a: f32, b: f32| -> Vec<Vec2> {
        (0..36)
            .map(|i| {
                let t = TAU * (i as f32 + 0.37) / 36.;
                Vec2::new(a * t.cos(), b * t.sin())
                    * (1. + 0.05 * (3. * t).sin() + 0.04 * (5. * t + 1.).cos())
            })
            .collect()
    };
    let rings = [
        (ring(74., 116.), 0.),
        (ring(60., 102.), 14.),
        (ring(55., 97.), 62.),
        (ring(44., 84.), 82.),
        (ring(20., 44.), 96.),
    ];
    s.crag(&[BUSH, CLIFF, CLIFF, BUSH, BUSH], &rings, 8., 0.02);
    let n = s.steps(70, 34, 14);
    for i in 0..n {
        let t = 2.4 * i as f32;
        let r = i as f32 / n as f32;
        let p = Vec2::new(38. * t.cos(), 74. * t.sin()) * r.sqrt();
        s.boulder(
            tone(BUSH, (i % 4) as i32 * 7 - 12),
            p,
            95. - 11. * r,
            5. + (i % 3) as f32,
        );
    }
    for i in 0..s.steps(9, 6, 0) {
        let t = TAU * (i as f32 + 0.3) / 9.;
        let v = Vec2::new(t.cos(), t.sin());
        if v.x > -0.5 {
            let out = Vec2::new(v.x / 57., v.y / 99.).normalize();
            s.light(
                DARK,
                point(Vec2::new(59.6 * v.x, 101. * v.y), 18. + 9. * (i % 3) as f32),
                out,
                [6., 9.],
                false,
            );
        }
    }
}

/// 120 metres of paint: a big snail, two dinosaurs and some people, in stripes, by eighteen painters.
fn mural(s: &mut Site) {
    let x = -62.6;
    let out = Vec2::NEG_X;
    s.block([206, 198, 180], [x + 4., 0., 7., 112.], 8., 56.);
    let mut spot = |c: Colour, z: f32, y: f32, w: f32, h: f32| {
        s.light(c, Vec3::new(x + 0.45, y, z), out, [w, h], false)
    };
    const BLUE: Colour = [70, 110, 170];
    const RED_PAINT: Colour = [196, 74, 58];
    const GREEN: Colour = [96, 150, 90];
    const OCHRE: Colour = [222, 172, 82];
    // The first dinosaur: a body, a neck, a head, a tail and legs.
    for (c, z, y, w, h) in [
        (GREEN, -22., 18., 22., 14.),
        (GREEN, -34., 24., 6., 22.),
        (GREEN, -38., 42., 9., 6.),
        (GREEN, -8., 20., 10., 6.),
        (GREEN, -29., 9., 4.5, 12.),
        (GREEN, -16., 9., 4.5, 12.),
        (BLUE, 14., 16., 18., 16.),
        (BLUE, 4., 26., 7., 16.),
        (BLUE, 0., 38., 9., 6.),
        (BLUE, 26., 16., 9., 7.),
        (BLUE, 9., 9., 4.5, 10.),
        (BLUE, 19., 9., 4.5, 10.),
    ] {
        spot(c, z, y, w, h);
    }
    for (z, h) in [(36., 20.), (41., 22.), (46., 19.), (50., 13.)] {
        spot(RED_PAINT, z, 9., 3.4, 0.76 * h);
        spot(RED_PAINT, z, 9. + 0.74 * h, 2.6, 0.24 * h);
    }
    for (r, c) in [(9., OCHRE), (6.4, RED_PAINT), (3.8, OCHRE), (1.6, BLUE)] {
        s.medal(c, Vec3::new(x + 0.3 - 0.02 * (9. - r), 19., -48.), out, r);
    }
    s.light(OCHRE, Vec3::new(x + 0.45, 9., -48.), out, [16., 5.], false);
    // Stripes, across everything.
    for i in 0..s.steps(16, 10, 4) {
        s.block(
            [236, 226, 200],
            [x + 0.32, 0., 0.3, 112.],
            10. + 2.9 * i as f32,
            10.24 + 2.9 * i as f32,
        );
    }
}

/// A *casa de tabaco*: a roof right down to the ground, with a door at each end.
fn barn(s: &mut Site, p: Vec2) {
    let [l, w, h] = [17., 10., 9.];
    s.gabled(THATCH, [p.x, p.y, l, w], [0.6, h]);
    for side in [-1., 1.] {
        pane(
            s,
            OAK,
            Vec3::new(p.x + side * (0.5 * l + 0.03), 0.1, p.y),
            Vec2::new(side, 0.),
            [2.6, 3.4],
        );
    }
    // Leaves on poles, drying in front.
    for k in 0..3 {
        let z = p.y + 8. + 2. * k as f32;
        s.beam(
            OAK,
            Vec3::new(p.x - 6., 2., z),
            Vec3::new(p.x + 6., 2., z),
            0.06,
        );
        for x in [-6., 6.] {
            s.beam(
                OAK,
                Vec3::new(p.x + x, 0., z),
                Vec3::new(p.x + x, 2.1, z),
                0.06,
            );
        }
        s.block([134, 128, 62], [p.x, z, 11., 0.3], 1., 1.96);
    }
}

/// An ox with a plough.
fn ox(s: &mut Site, p: Vec2) {
    let c = [200, 176, 142];
    s.block(c, [p.x, p.y, 2.2, 0.9], 1.4, 2.4);
    s.block(c, [p.x + 1.5, p.y, 0.9, 0.6], 1.8, 2.6);
    for side in [-1., 1.] {
        s.rod(
            LIME,
            Vec3::new(p.x + 1.6, 2.5, p.y + 0.2 * side),
            Vec3::new(p.x + 1.8, 3., p.y + 0.6 * side),
            0.06,
        );
        for x in [-0.9, 0.9] {
            s.block(c, [p.x + x, p.y + 0.3 * side, 0.26, 0.26], 0.6, 1.5);
        }
    }
    s.beam(
        OAK,
        Vec3::new(p.x - 1., 1.4, p.y),
        Vec3::new(p.x - 3., 0.8, p.y),
        0.09,
    );
}
