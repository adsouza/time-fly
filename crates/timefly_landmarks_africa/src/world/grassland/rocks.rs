//! Lumps of granite with nothing round them for miles, so everybody has the same idea about where to sit.
use super::beasts::*;
use super::*;

const GRANITE: Colour = [168, 152, 138];

/// A heap of boulders: where each is, how high its middle is and how big it is.
fn heap(s: &mut Site, all: &[(f32, f32, f32, f32)]) {
    for (i, &(x, z, y, r)) in all.iter().enumerate() {
        s.boulder(tone(GRANITE, 9 * (i as i32 % 3) - 9), Vec2::new(x, z), y, r);
    }
}

/// Moru: the kopje with the stone that answers. `+x` is east.
pub(super) fn gong(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    ground(
        s,
        [120., 100.],
        [56, 48],
        |p| 1.6 * ease(70., 20., p.length()),
        |p, _, _| grass(p),
    );
    heap(
        s,
        &[
            (0., 0., 6., 11.),
            (-14., 3., 5., 9.),
            (12., -6., 4., 9.),
            (2., -13., 3., 8.),
            (-6., 12., 3., 8.),
            (19., 6., 2.4, 6.),
            (-24., -6., 2.4, 6.),
            (3., 2., 15., 5.4),
            (-12., 4., 12., 4.4),
        ],
    );
    // A flat one, which is asking for it.
    s.taper(
        tone(GRANITE, 12),
        [-6., 19.6, 14.6, 3.],
        0.,
        6.6,
        [12.6, 3.],
    );
    // The gong, on its own ledge, where you can get at it. Somebody's worn dimples in it.
    s.boulder(tone(GRANITE, 16), Vec2::new(9., 19.), 3., 2.6);
    for i in 0..s.steps(9, 6, 0) {
        let a = Vec2::from_angle(TAU * odd(i)) * 1.5 * odd(i + 20).sqrt();
        s.boulder(
            [104, 92, 84],
            Vec2::new(9., 19.) + a,
            5. - 0.3 * a.length(),
            0.34,
        );
    }
    // Candelabra trees, holding everything up in case it's needed.
    for (x, z, h) in [
        (-19., 12., 8.),
        (15., 13., 7.),
        (-9., -14., 9.),
        (25., -8., 6.),
    ] {
        let c = [96, 122, 82];
        s.post(OAK, Vec2::new(x, z), &[(0.4, 0.8), (0.3, 0.5 * h)], 6);
        for i in 0..s.steps(9, 6, 4) {
            let a = Vec2::from_angle(TAU * i as f32 / 9.);
            let p = Vec2::new(x, z) + a * 1.7;
            s.beam(
                c,
                Vec3::new(x, 0.45 * h, z),
                Vec3::new(p.x, 0.62 * h, p.y),
                0.2,
            );
            s.block(c, [p.x, p.y, 0.36, 0.36], 0.6 * h, h);
        }
    }
    for (x, z, h) in [
        (-62., 30., 8.),
        (54., 44., 7.),
        (70., -28., 9.),
        (-50., -46., 8.),
    ] {
        acacia(s, Vec2::new(x, z), LOW, h);
    }
    let g = LOW + 1.4;
    match phase {
        "lions" => {
            for (x, z, y, t) in [(3., 2., 20.2, 0.6), (-12., 4., 16.2, 2.8)] {
                beast(s, LION, Vec2::new(x, z), t, y);
            }
            for (x, z, t) in [(24., 17., 0.4), (28., 20., 1.4), (-30., 10., 3.)] {
                beast(s, LION, Vec2::new(x, z), t, g - 0.4);
            }
        }
        "moran" => {
            folk(s, &[(11., 23.), (6., 23.), (13., 21.)], g);
            // Shields and elephants, in white and red and black.
            for i in 0..s.steps(7, 5, 0) {
                let c = [[232, 226, 212], [172, 68, 52], [62, 54, 52]][i % 3];
                s.block(
                    c,
                    [-11.5 + 1.8 * i as f32, 21.1, 1., 0.16],
                    3. + odd(i),
                    4.4 + odd(i),
                );
            }
            for i in 0..7 {
                let p = Vec2::new(-48. + 5. * odd(i), 52. + 12. * odd(i + 8));
                let coat = [[142, 88, 62], [232, 224, 206], [84, 66, 56]][i % 3];
                beast(
                    s,
                    Beast {
                        coat,
                        size: [1.8, 1.25, 0.7],
                        horns: 0.5,
                    },
                    p,
                    6. * odd(i + 16),
                    LOW,
                );
            }
        }
        "two" => {
            rhino(s, Vec2::new(-22., 28.), 0.3, g - 0.6);
            rhino(s, Vec2::new(-27., 31.), 1.1, g - 0.7);
        }
        _ => {
            for (x, z, t) in [
                (-22., 28., 0.3),
                (-28., 33., 1.1),
                (36., 22., 3.),
                (40., 27., 4.),
            ] {
                rhino(s, Vec2::new(x, z), t, g - 0.7);
            }
            folk(s, &[(11., 23.), (7., 23.5)], g);
        }
    }
    if phase != "two" {
        for i in 0..s.steps(60, 26, 0) {
            let p = Vec2::new(-74. + 148. * odd(i + 50), -48. - 24. * odd(i + 120));
            beast(s, WILDEBEEST, p, 3.1 + 0.6 * odd(i), LOW - 0.1);
        }
    }
}

/// Koumbala, in the north of the Central African Republic. `+x` is east.
pub(super) fn koumbala(s: &mut Site) {
    let phase = s.phase.unwrap_or("shut");
    let runway = |p: Vec2| (p.y - 44.).abs() < 8. && p.x.abs() < 118.;
    ground(
        s,
        [150., 110.],
        [76, 56],
        |p| 2.2 * ease(80., 24., (p + Vec2::new(30., 34.)).length()),
        |p, _, _| match phase {
            "camp" if runway(p) => [192, 134, 92],
            "shut" if runway(p) => [172, 148, 94],
            _ => tone(grass(p), -10),
        },
    );
    heap(
        s,
        &[
            (-30., -34., 8., 14.),
            (-48., -30., 5., 11.),
            (-14., -40., 5., 11.),
            (-34., -50., 4., 10.),
            (-26., -20., 3., 7.),
            (-32., -34., 19., 6.),
        ],
    );
    for i in 0..s.steps(46, 24, 10) {
        let a = Vec2::from_angle(TAU * odd(i + 3)) * Vec2::new(112., 82.);
        let p = a * odd(i + 63).sqrt();
        let rock = (p + Vec2::new(30., 34.)).length() < 34.;
        if !rock && !(p.y > 6. && p.y < 60.) {
            s.tree(p, LOW, 4. + 4. * odd(i + 123));
        }
    }
    match phase {
        "herd" => {
            for i in 0..s.steps(26, 16, 0) {
                let p = Vec2::new(-80. + 160. * odd(i + 9), 14. + 40. * odd(i + 49));
                let k = 0.5 + 0.5 * odd(i + 89);
                elephant(s, p, 0.3 * odd(i) - 0.2, LOW, k);
            }
            for (x, z, t) in [(20., -8., 2.), (27., -12., 2.4)] {
                rhino(s, Vec2::new(x, z), t, LOW);
            }
        }
        "camp" => {
            for i in 0..6 {
                hut(
                    s,
                    Vec2::new(22. + 9. * i as f32, -14. - 6. * odd(i)),
                    LOW,
                    2.4,
                );
            }
            s.block(LIME, [48., -2., 12., 7.], 0.3, 3.);
            s.hipped(THATCH, [48., -2., 15., 10.], [2.8, 6.]);
            plane(s, Vec2::new(-30., 44.));
            folk(
                s,
                &[(-24., 40.), (-22., 41.), (40., 5.), (47., 5.)],
                LOW + 0.1,
            );
            for i in 0..6 {
                let p = Vec2::new(-86. + 9. * i as f32, 14. + 8. * odd(i));
                elephant(s, p, 0.2, LOW, 0.6 + 0.4 * odd(i + 5));
            }
        }
        _ => {
            for i in 0..6 {
                let p = Vec2::new(22. + 9. * i as f32, -14. - 6. * odd(i));
                s.post(
                    [196, 168, 130],
                    p,
                    &[(2.4, 0.3), (2.4, 1.4 + 1.2 * odd(i + 4))],
                    10,
                );
            }
            s.block([206, 198, 180], [48., -2., 12., 7.], 0.3, 2.2);
            for i in 0..s.steps(14, 8, 0) {
                let p = Vec2::new(-100. + 200. * odd(i + 30), 38. + 12. * odd(i + 60));
                s.tree(p, LOW, 2. + 1.6 * odd(i));
            }
            elephant(s, Vec2::new(-74., 18.), 0.3, LOW, 1.);
            elephant(s, Vec2::new(-81., 21.), 0.1, LOW, 0.5);
        }
    }
}

/// A small aeroplane, with its wing on top, so you can see down.
fn plane(s: &mut Site, p: Vec2) {
    let c = [232, 228, 218];
    s.placed(p, 0., |s| {
        s.beam(c, Vec3::new(-3.6, 2.1, 0.), Vec3::new(2.4, 1.9, 0.), 0.55);
        s.block([196, 62, 54], [0.8, 0., 1.4, 10.6], 2.5, 2.7);
        s.block([196, 62, 54], [-3.6, 0., 0.9, 3.2], 2.2, 2.34);
        s.block([196, 62, 54], [-3.7, 0., 0.9, 0.16], 2.2, 3.7);
        for z in [-1., 1.] {
            s.rod(
                [92, 92, 92],
                Vec3::new(0.8, 1.6, 0.3 * z),
                Vec3::new(0.8, 0.9, 1.1 * z),
                0.07,
            );
            s.block([52, 52, 52], [0.8, 1.1 * z, 0.5, 0.2], 0.62, 1.1);
        }
    });
}
