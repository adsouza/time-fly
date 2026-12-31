//! Where the river under Mount Saint Paul comes out. `+z` is the sea. There's a pool first, so that the river
//! can get used to the light.
use super::*;

const POOL: Colour = [74, 142, 128];
const SAND: Colour = [226, 208, 170];

pub(super) fn mouth(s: &mut Site) {
    let phase = s.phase.unwrap_or("boats");
    // The land the pool's in has come along, since the map draws a hill straight into the sea here.
    let ground: Vec<Vec2> = shore([128., 96.], 1.);
    s.polygon(tone(LEAF, 10), &ground, -34., 0.3);
    let beach: Vec<Vec2> = shore([92., 20.], 1.)
        .iter()
        .map(|p| *p + Vec2::Y * 74.)
        .collect();
    s.polygon(SAND, &beach, -34., 0.5);
    let pool: Vec<Vec2> = shore([34., 24.], 1.)
        .iter()
        .map(|p| *p + Vec2::Y * 22.)
        .collect();
    s.polygon(POOL, &pool, 0.2, LOW);
    s.block(POOL, [0., -26., 15., 66.], 0.2, LOW);
    s.block(POOL, [20., 66., 11., 60.], 0.2, LOW + 0.02);
    for (i, (x, z, a, b, h)) in [
        (-46., -40., 36., 46., 92.),
        (46., -42., 36., 44., 78.),
        (-88., -22., 28., 42., 58.),
        (90., -30., 28., 40., 66.),
        (-72., 28., 22., 20., 30.),
    ]
    .into_iter()
    .enumerate()
    {
        karst(s, Vec2::new(x, z), [a, b], h, 31 * i);
    }
    lid(s);
    for (i, (x, z)) in [(-52., 62.), (-30., 70.), (-8., 74.), (48., 70.), (72., 62.)]
        .into_iter()
        .enumerate()
    {
        palm(s, Vec2::new(x, z), 0.4, 11. + 3. * odd(i));
    }
    // A monitor lizard as long as a bed, who lives here and has right of way.
    if s.near() {
        let p = Vec2::new(-22., 62.);
        let c = [86, 84, 66];
        s.beam(c, point(p, 0.9), point(p + Vec2::X * 1., 0.9), 0.17);
        s.rod(c, point(p, 0.9), point(p - Vec2::new(1.4, 0.3), 0.7), 0.09);
        s.rod(
            c,
            point(p + Vec2::X, 0.95),
            point(p + Vec2::new(1.5, 0.2), 1.05),
            0.1,
        );
    }
    let boats: &[(f32, f32, f32)] = if phase == "boats" {
        &[
            (-8., 26., 0.3),
            (6., 14., 1.4),
            (0., -14., 1.5),
            (-16., 18., 2.8),
        ]
    } else if phase == "canoe" {
        &[(-10., 24., 0.4)]
    } else {
        &[]
    };
    for &(x, z, turn) in boats {
        s.placed(Vec2::new(x, z), turn, |s| {
            canoe(s, 8., LOW - 0.05, phase == "boats");
            folk(
                s,
                if phase == "boats" {
                    &[(-2.4, 0.), (-1.2, 0.), (0., 0.), (1.2, 0.), (2.6, 0.)]
                } else {
                    &[(-1., 0.), (1.4, 0.)]
                },
                LOW,
            );
        });
    }
    if phase == "boats" {
        s.block([176, 148, 110], [-34., 40., 22., 3.], LOW, 1.5);
        folk(
            s,
            &[(-40., 40.), (-38., 40.), (-36., 40.4), (-28., 39.8)],
            1.5,
        );
    }
}

/// The roof over the way in, in steps, so that it's darker the further you look.
fn lid(s: &mut Site) {
    let n = s.steps(6, 5, 3);
    for i in 0..n {
        let t = i as f32 / n as f32;
        let z = -8. - 52. * t;
        let d = 52. / n as f32 + 0.6;
        s.block(
            tone([176, 170, 156], -8 * i as i32),
            [0., z - 0.5 * d, 30., d],
            9.4 - 4. * t,
            40. + 20. * t,
        );
        for side in [-1., 1.] {
            s.beam(
                tone([160, 152, 138], -8 * i as i32),
                Vec3::new(9.4 * side, 7. - 3. * t, z),
                Vec3::new(9.4 * side, 7. - 3. * t, z - d),
                2.8,
            );
        }
        for k in 0..s.steps(5, 3, 0) {
            let x = -6. + 3. * k as f32;
            let l = 0.6 + 2. * odd(i * 5 + k);
            s.post(
                [196, 188, 170],
                Vec2::new(x, z - 0.5 * d),
                &[(0., 9.4 - 4. * t - l), (0.35, 9.8 - 4. * t)],
                5,
            );
        }
    }
    // The front of it has come down in bits, over the years, and what's left hangs.
    for k in 0..s.steps(9, 7, 5) {
        let m = s.steps(9, 7, 5) as f32;
        let w = 31. / m;
        s.taper(
            tone([176, 170, 156], 11 * (k as i32 % 3) - 14),
            [
                w * (k as f32 + 0.5) - 15.5,
                -8.,
                w + 1.4,
                5. + 7. * odd(k + 700),
            ],
            9.2 + 3. * odd(k + 720),
            36. + 7. * odd(k + 740),
            [w - 1., 3.],
        );
    }
    s.block(DARK, [0., -61., 24., 1.], 0.3, 12.);
    for i in 0..s.steps(9, 6, 3) {
        s.boulder(
            tone(LEAF, 9 * (i as i32 % 3)),
            Vec2::new(-14. + 3.6 * i as f32, -14. - 9. * odd(i)),
            41. + 6. * odd(i + 9),
            5.,
        );
    }
}
