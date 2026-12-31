//! Lobster Cove Head Lighthouse. It's an iron tower, bolted together, with a house next to it, and a covered
//! way in between so that you don't get wet going to work. `-z` is the sea.
use super::*;

const WHITE: Colour = [238, 236, 228];
const RED: Colour = [186, 52, 44];
const TOWER: Vec2 = Vec2::new(-8., -3.);

pub(super) fn light(s: &mut Site) {
    let phase = s.phase.unwrap_or("museum");
    s.polygon(TURF, &shore([42., 32.], 5), 0., LOW);
    for i in 0..s.steps(24, 14, 6) {
        let x = -38. + 76. * odd(i + 3);
        s.boulder(
            tone([134, 128, 120], 9 * (i as i32 % 3) - 9),
            Vec2::new(x, -27. - 4. * odd(i + 40)),
            0.5,
            1.2 + 1.6 * odd(i + 80),
        );
    }
    tower(s, phase == "lit");
    house(s);
    let y = LOW + 0.1;
    match phase {
        "lit" => {
            // The person who keeps the light, and a boat's worth of oil to carry up.
            folk(s, &[(-4., 5.)], LOW);
            for i in 0..4 {
                let p = Vec2::new(-12. + 1.1 * i as f32, 3.);
                s.post(
                    [98, 70, 50],
                    p,
                    &[(0.36, LOW - 0.1), (0.42, LOW + 0.5), (0.36, LOW + 1.)],
                    9,
                );
            }
        }
        "family" => {
            // Washing day. There were always a lot of socks.
            for x in [16., 28.] {
                s.rod(OAK, Vec3::new(x, y - 0.2, 6.), Vec3::new(x, 3.2, 6.), 0.08);
            }
            s.rod(LIME, Vec3::new(16., 3., 6.), Vec3::new(28., 3., 6.), 0.02);
            for i in 0..9 {
                let c = [[196, 72, 62], [236, 230, 214], [72, 106, 150]][i % 3];
                let l = 0.6 + 0.8 * odd(i);
                s.block(c, [17.2 + 1.2 * i as f32, 6., 0.7, 0.05], 3. - l, 3.);
            }
            folk(s, &[(20., 7.4), (24., 9.), (6., 12.), (8., 13.)], LOW);
        }
        _ => {
            s.strip(
                [178, 164, 142],
                [Vec2::new(4., 30.), Vec2::new(3., 5.2)],
                [LOW - 0.1, LOW + 0.04],
                2.,
            );
            // Two red chairs. They're all over the park, and there's always someone in them.
            for x in [-20., -17.6] {
                s.block(RED, [x, -14., 0.9, 0.9], LOW + 0.3, LOW + 0.45);
                s.block(RED, [x, -13.55, 0.9, 0.12], LOW, LOW + 1.4);
                for q in [-0.5, 0.5] {
                    s.block(RED, [x + q, -14., 0.12, 1.], LOW - 0.1, LOW + 0.7);
                }
            }
            folk(s, &[(-20., -14.1), (3., 14.), (4., 16.)], LOW + 0.05);
        }
    }
}

fn tower(s: &mut Site, bare: bool) {
    let n = s.steps(20, 14, 9);
    s.post([150, 144, 136], TOWER, &[(3.1, 0.2), (3.1, 1.2)], n);
    s.post(WHITE, TOWER, &[(2.3, 1.1), (1.75, 7.6)], n);
    // The joins, where the plates are bolted.
    if s.full() {
        for i in 1..4 {
            let y = 1.1 + 1.63 * i as f32;
            let r = 2.3 - 0.137 * i as f32;
            s.post(
                tone(WHITE, -14),
                TOWER,
                &[(r + 0.02, y - 0.06), (r + 0.05, y), (r, y + 0.06)],
                n,
            );
        }
    }
    s.post(
        if bare { [92, 92, 96] } else { RED },
        TOWER,
        &[(1.8, 7.5), (2.5, 7.8), (2.5, 8.)],
        n,
    );
    for i in 0..n {
        let v = Vec2::from_angle(TAU * i as f32 / n as f32);
        let w = Vec2::from_angle(TAU * (i + 1) as f32 / n as f32);
        let [a, b] = [v, w].map(|v| point(TOWER + 2.4 * v, 8.9));
        s.rod(WHITE, a, b, 0.04);
        s.rod(WHITE, point(TOWER + 2.4 * v, 8.), a, 0.03);
    }
    s.post(PANE, TOWER, &[(1.3, 7.9), (1.3, 10.)], 10);
    s.post(
        [248, 226, 142],
        TOWER,
        &[(0.5, 8.4), (0.7, 9.), (0.5, 9.6)],
        8,
    );
    for i in 0..10 {
        let v = 1.31 * Vec2::from_angle(TAU * i as f32 / 10.);
        s.rod(WHITE, point(TOWER + v, 7.9), point(TOWER + v, 10.), 0.05);
    }
    s.post(
        RED,
        TOWER,
        &[
            (1.6, 9.9),
            (1.3, 10.4),
            (0.3, 11.2),
            (0.3, 11.5),
            (0., 11.8),
        ],
        10,
    );
    pane(
        s,
        PANE,
        point(TOWER, 4.4) + Vec3::Z * 2.06,
        Vec2::Y,
        [0.7, 1.1],
    );
}

/// The keeper's house and the dry way to it.
fn house(s: &mut Site) {
    s.block([146, 140, 132], [4., 0., 12.4, 9.4], 0.2, 1.1);
    s.block(WHITE, [4., 0., 12., 9.], 1., 6.4);
    s.gable([112, 60, 52], [4., 0., 13., 10.], 6.3, 3.4);
    s.block([156, 92, 74], [6.6, 0., 0.9, 0.9], 8., 11.);
    s.block(WHITE, [-4.2, -2.4, 5., 1.9], 0.4, 3.2);
    s.gable([112, 60, 52], [-4.2, -2.4, 5.4, 2.5], 3.1, 0.9);
    for y in [1.9, 4.3] {
        for x in [0., 4., 8.] {
            if y < 2. && x == 4. {
                continue;
            }
            for (z, out) in [(4.5, Vec2::Y), (-4.5, Vec2::NEG_Y)] {
                sash(s, LIME, Vec3::new(x, y, z), out, [1., 1.5]);
            }
        }
        for z in [-2.2, 2.2] {
            sash(s, LIME, Vec3::new(10., y, z), Vec2::X, [1., 1.5]);
        }
    }
    s.block(WHITE, [4., 5.3, 2.4, 1.8], 0.4, 3.8);
    s.gable([112, 60, 52], [4., 5.4, 2.9, 2.2], 3.7, 1.);
    pane(s, RED, Vec3::new(4., 1.1, 6.2), Vec2::Y, [1., 2.1]);
    s.block([150, 144, 136], [4., 6.8, 2., 1.2], 0.3, 1.1);
}
