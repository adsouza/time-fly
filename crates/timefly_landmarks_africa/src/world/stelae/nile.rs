//! Two places by the river, one at each end of Egypt.
use super::*;

/// Pelusium, where the river used to come out. The theatre opens along `+z`.
pub(super) fn pelusium(s: &mut Site) {
    let phase = s.phase.unwrap_or("left");
    let high = |p: Vec2| LOW + 0.3 + 0.5 * slow(p, 0.05) * ease(54., 74., p.length());
    ground(s, [132., 112.], [84, 70], high, |p, _, _| {
        // It's salt, mostly. The river's gone to come out somewhere else.
        let c = mix([206, 192, 162], [176, 152, 116], 0.5 + 0.7 * slow(p, 0.06));
        if phase == "left" {
            mix(c, [236, 232, 224], 1.5 * slow(p, 0.09) - 0.5)
        } else {
            mix(c, [142, 148, 92], 0.3)
        }
    });
    let y = LOW + 0.3;
    match phase {
        "cats" => cats(s, y),
        "play" => {
            theatre(s, y, 1.);
            for i in 0..s.steps(36, 24, 12) {
                let p = Vec2::from_angle(TAU * odd(i))
                    * Vec2::new(98., 82.)
                    * (0.72 + 0.24 * odd(i + 20));
                if p.length() > 62. {
                    let c = [[226, 210, 178], [206, 142, 106], [216, 190, 146]][i % 3];
                    s.block(c, [p.x, p.y, 9., 7.], y - 0.5, y + 4. + 3. * odd(i + 40));
                }
            }
            // It's the sad bit. You can tell, because of the faces.
            folk(s, &[(-3., 17.), (3., 17.5), (0., 15.), (8., 18.)], y + 1.2);
        }
        _ => {
            theatre(s, y, 0.3);
            for i in 0..s.steps(30, 18, 8) {
                let p = Vec2::from_angle(TAU * odd(i)) * (18. + 62. * odd(i + 20));
                let c = [[156, 132, 126], [206, 190, 166]][i % 2];
                let v = 1.7 * Vec2::from_angle(TAU * odd(i + 60));
                let h = high(p) + 0.3;
                s.beam(
                    c,
                    Vec3::new(p.x - v.x, h, p.y - v.y),
                    Vec3::new(p.x + v.x, h, p.y + v.y),
                    0.36,
                );
            }
            folk(s, &[(4., 8.), (6., 9.)], y);
        }
    }
}

/// Seats in a half circle, `left` of them, and a wall for the actors to come out of.
fn theatre(s: &mut Site, y: f32, left: f32) {
    let brick: Colour = [186, 112, 82];
    let white: Colour = [226, 216, 196];
    let n = s.steps(28, 18, 10);
    let wedge =
        |s: &mut Site, c: Colour, [r0, r1]: [f32; 2], lo: f32, hi: &dyn Fn(usize) -> f32| {
            for i in 0..n {
                let [a, b] = [i, i + 1].map(|k| Vec2::from_angle(PI + PI * k as f32 / n as f32));
                let o = Vec2::new(0., 8.);
                s.polygon(
                    c,
                    &[o + r0 * a, o + r1 * a, o + r1 * b, o + r0 * b],
                    lo,
                    hi(i),
                );
            }
        };
    let rows = s.steps(12, 6, 3);
    for k in 0..rows {
        let [a, b] = [k, k + 1].map(|k| 14. + 34. * k as f32 / rows as f32);
        let h = 15. * (k as f32 + 1.) / rows as f32;
        let c = if left >= 1. { white } else { tone(brick, 22) };
        let drop = |i: usize| {
            if left >= 1. {
                h
            } else {
                (h * left * (0.6 + 0.8 * odd(i + 31 * k))).max(0.35)
            }
        };
        wedge(s, c, [a, b], y - 0.3, &|i| y + drop(i));
    }
    wedge(s, brick, [48., 51.], y - 0.3, &|i| {
        y + if left >= 1. {
            19.
        } else {
            1.2 + 4. * odd(i + 400) * left * 2.
        }
    });
    wedge(s, [212, 196, 172], [0.2, 13.9], y - 0.3, &|_| y + 0.3);
    s.block([196, 176, 146], [0., 15.5, 64., 8.], y - 0.3, y + 1.2);
    if left < 1. {
        s.broken(brick, [0., 21., 80., 3.], y - 0.2, 1.5);
        return;
    }
    s.block(brick, [0., 22., 84., 4.], y - 0.3, y + 18.);
    for row in 0..2 {
        for i in 0..s.steps(16, 10, 0) {
            let x = -30. + 60. * i as f32 / (s.steps(16, 10, 2) - 1) as f32;
            s.smooth_column(
                [176, 132, 128],
                Vec2::new(x, 18.6),
                y + 1.2 + 8.2 * row as f32,
                [0.45, 7.4],
            );
        }
        let h = y + 8.6 + 8.2 * row as f32;
        s.block(white, [0., 18.9, 63., 2.2], h, h + 0.8);
    }
    for x in [-16., 0., 16.] {
        pane(
            s,
            DARK_DOOR,
            Vec3::new(x, y + 1.2, 20.),
            -Vec2::Y,
            [2.6, 4.6],
        );
    }
}

/// An army with cats. The other side can't do anything about it, because of the cats.
fn cats(s: &mut Site, y: f32) {
    let c: Colour = [176, 138, 100];
    for side in [-1., 1.] {
        s.taper(c, [34. * side, -38., 46., 6.], y - 0.4, y + 11., [45., 4.4]);
        s.taper(c, [56. * side, -56., 6., 36.], y - 0.4, y + 11., [4.4, 35.]);
        s.taper(c, [9. * side, -36., 8., 11.], y - 0.4, y + 15., [6.6, 9.]);
        s.taper(
            c,
            [56. * side, -38., 10., 10.],
            y - 0.4,
            y + 14.,
            [8.4, 8.4],
        );
    }
    s.block(c, [0., -37., 12., 5.], y + 7., y + 12.);
    s.block(DARK_DOOR, [0., -35.5, 9.8, 0.6], y, y + 7.);
    for i in 0..s.steps(16, 10, 0) {
        let x = -52. + 104. * i as f32 / 15.;
        if x.abs() > 14. {
            s.figure([226, 216, 196], Vec2::new(x, -37.), y + 11., 1.65);
        }
    }
    if !s.near() {
        for (x, l) in [(-26., 30.), (26., 30.)] {
            s.block([142, 92, 72], [x, 26., l, 8.], y - 0.2, y + 1.5);
        }
        return;
    }
    for i in 0..66 {
        let p = Vec2::new(
            -44. + 8.1 * (i % 11) as f32 + 1.5 * odd(i),
            20. + 3.1 * (i / 11) as f32,
        );
        s.figure(
            [[162, 72, 56], [92, 112, 142], [196, 156, 76]][i % 3],
            p,
            y,
            1.7,
        );
        s.rod(
            OAK,
            Vec3::new(p.x + 0.4, y, p.y),
            Vec3::new(p.x + 0.4, y + 2.6, p.y),
            0.03,
        );
    }
    for i in 0..44 {
        let p = Vec2::new(-46. + 92. * odd(i + 3), 3. + 13. * odd(i + 103));
        cat(
            s,
            [
                [222, 152, 82],
                [62, 58, 58],
                [232, 226, 216],
                [142, 126, 112],
            ][i % 4],
            p,
            TAU * odd(i + 203),
            y,
        );
    }
}

fn cat(s: &mut Site, c: Colour, p: Vec2, turn: f32, lo: f32) {
    s.placed(p, turn, |s| {
        s.taper(c, [0., 0., 0.42, 0.26], lo - 0.05, lo + 0.42, [0.2, 0.2]);
        s.boulder(c, Vec2::new(0.1, 0.), lo + 0.38, 0.15);
        s.rod(
            c,
            Vec3::new(-0.2, lo + 0.05, 0.),
            Vec3::new(-0.45, lo + 0.5, 0.1),
            0.04,
        );
    });
}

/// Hathor's house at Dendera. The front's at `+z`.
pub(super) fn dendera(s: &mut Site) {
    let phase = s.phase.unwrap_or("clean");
    let sand = |p: Vec2| {
        if phase != "sand" {
            return 0.;
        }
        let q = (p / Vec2::new(72., 84.)).length();
        // It's up to her chins. She's got twenty-four of them.
        9.6 * ease(1., 0.5, q) * (0.86 + 0.14 * slow(p, 0.09)) * ease(-34., 10., p.y).max(0.62)
    };
    let high = |p: Vec2| LOW + 0.2 + sand(p) + 0.2 * slow(p, 0.08);
    ground(s, [136., 142.], [84, 88], high, |p, _, _| sandy(p));
    let y = LOW + 0.2;
    let c: Colour = if phase == "sand" {
        [186, 156, 112]
    } else {
        [216, 190, 142]
    };
    body(s, c, y);
    front(s, c, y, phase == "new");
    enclosure(s, y, phase);
    match phase {
        "sand" => {
            // There's a village on the roof. They've got the best view and the worst stairs.
            for i in 0..s.steps(15, 11, 6) {
                let p = Vec2::new(
                    -12. + 6. * (i % 5) as f32,
                    -32. + 9. * (i / 5) as f32 + 2. * odd(i),
                );
                s.block(
                    tone(MUD, (20. * odd(i)) as i32 - 8),
                    [p.x, p.y, 4.6, 5.],
                    y + 12.5,
                    y + 15. + 1.6 * odd(i + 9),
                );
            }
            let p = Vec2::new(9., 62.);
            folk(s, &[(9., 62.), (12., 60.), (-14., 58.)], high(p));
            s.block(LIME, [9., 61.3, 0.7, 0.06], high(p) + 0.9, high(p) + 1.5);
            for (x, z) in [(22., 66.), (26., 64.)] {
                let p = Vec2::new(x, z);
                beast(
                    s,
                    Beast {
                        coat: [132, 118, 106],
                        size: [1.3, 1., 0.4],
                        horns: 0.,
                    },
                    p,
                    2.,
                    high(p),
                );
            }
        }
        "new" => {
            let all = (0..12)
                .map(|i| (-2.4 + 4.8 * (i % 2) as f32, 48. + 4. * (i / 2) as f32))
                .collect::<Vec<_>>();
            folk(s, &all, y);
            s.block([226, 182, 72], [0., 57., 1.2, 5.], y + 1.5, y + 1.9);
            s.block([226, 182, 72], [0., 56.4, 1.1, 1.8], y + 1.9, y + 3.2);
        }
        _ => folk(
            s,
            &[
                (-4., 52.),
                (-2., 54.),
                (3., 50.),
                (9., 58.),
                (11., 59.),
                (-14., 64.),
            ],
            y,
        ),
    }
}

/// Everything behind the big hall: halls, stairs, twelve secret cupboards, and her.
fn body(s: &mut Site, c: Colour, y: f32) {
    let deep = [-41.5, 14.];
    let z = 0.5 * (deep[0] + deep[1]);
    let l = deep[1] - deep[0];
    for side in [-1., 1.] {
        s.taper(c, [side * 16.2, z, 2.6, l], y - 0.3, y + 13., [2., l - 0.8]);
        for k in 0..s.steps(3, 3, 0) {
            // Lions, leaning out to be sick when it rains.
            let at = Vec3::new(side * 17.4, y + 9.5, -32. + 17. * k as f32);
            s.beam(tone(c, -10), at, at + Vec3::X * side * 1.5, 0.42);
        }
    }
    s.taper(
        c,
        [0., deep[0] + 1.2, 32., 2.4],
        y - 0.3,
        y + 13.,
        [31.4, 1.8],
    );
    s.block(tone(c, -8), [0., z, 31., l - 2.], y + 11.4, y + 12.5);
    s.block(tone(c, 8), [0., z - 0.2, 35.4, l + 0.6], y + 12.4, y + 13.);
    for (x, w) in [(-9.6, 11.), (9.6, 11.)] {
        s.block(tone(c, -5), [x, -4., w, 1.6], y - 0.3, y + 11.4);
    }
    // A little summer house on the roof, for when the sun comes to pick her up.
    for (dx, dz) in [
        (-2.8, -2.8),
        (2.8, -2.8),
        (2.8, 2.8),
        (-2.8, 2.8),
        (0., -2.8),
        (-2.8, 0.),
        (2.8, 0.),
    ] {
        s.block(c, [-10.5 + dx, -35. + dz, 0.8, 0.8], y + 12.4, y + 16.4);
    }
    s.block(tone(c, 8), [-10.5, -35., 7., 7.], y + 16.4, y + 17.2);
}

/// The front: six big columns, and every one of them's got her face on, four times, with cow's ears.
fn front(s: &mut Site, c: Colour, y: f32, bright: bool) {
    let (face, hair): (Colour, Colour) = if bright {
        ([232, 176, 112], [52, 92, 142])
    } else {
        (tone(c, 12), tone(c, -22))
    };
    let top = 18.;
    for side in [-1., 1.] {
        s.taper(c, [side * 20., 26., 3., 25.], y - 0.3, y + top, [2.2, 24.]);
    }
    s.block(tone(c, -8), [0., 25.4, 39., 23.], y + 15.4, y + 16.4);
    s.block(c, [0., 37.2, 43., 2.4], y + 15.2, y + 17.);
    s.taper(
        tone(c, 6),
        [0., 37.2, 43., 2.6],
        y + 17.,
        y + 18.6,
        [44.6, 4.2],
    );
    for row in 0..s.steps(4, 4, 1) {
        let z = 36.8 - 6.4 * row as f32;
        for k in 0..6 {
            let x = [-16.4, -10.4, -4.4, 4.4, 10.4, 16.4][k];
            let p = Vec2::new(x, z);
            s.post(
                c,
                p,
                &[(1.3, y - 0.3), (1.25, y + 10.2), (1.1, y + 10.6)],
                s.steps(14, 8, 6),
            );
            s.block(hair, [x, z, 2.5, 2.5], y + 10.5, y + 13.2);
            s.block(c, [x, z, 2.1, 2.1], y + 13.2, y + 15.4);
            if row > 0 && !s.full() {
                continue;
            }
            for a in 0..4 {
                let v = Vec2::from_angle(0.5 * PI * a as f32);
                let w = Vec2::new(-v.y, v.x);
                let q = p + 1.27 * v;
                let size = if v.x.abs() > 0.5 {
                    [0.24, 1.3]
                } else {
                    [1.3, 0.24]
                };
                s.block(face, [q.x, q.y, size[0], size[1]], y + 10.9, y + 12.8);
                for e in [-1., 1.] {
                    let ear = q + 0.86 * e * w;
                    s.block(face, [ear.x, ear.y, 0.3, 0.3], y + 11.9, y + 12.3);
                }
            }
        }
    }
    // Walls between them, as high as you can't see over. There's a door in the middle.
    for x in [-13.4, -7.4, 7.4, 13.4] {
        s.block(c, [x, 37.2, 3.6, 0.9], y - 0.3, y + 5.6);
    }
    for x in [-2.6, 2.6] {
        s.block(c, [x, 37.4, 1.3, 1.6], y - 0.3, y + 8.);
    }
}

/// The mud wall round all of it, the gate, and the small house where her son was born every year.
fn enclosure(s: &mut Site, y: f32, phase: &str) {
    let worn = phase != "new";
    let mud: Colour = [156, 126, 94];
    let h = if worn { 5. } else { 9. };
    for side in [-1., 1.] {
        for k in 0..s.steps(7, 5, 3) {
            let n = s.steps(7, 5, 3) as f32;
            let z = -84. + 168. * (k as f32 + 0.5) / n;
            let x = side * (84. - 0.0022 * z * z);
            let up = if worn {
                h * (0.5 + 0.8 * odd(k + 9))
            } else {
                h
            };
            s.taper(mud, [x, z, 8., 170. / n], y - 0.3, y + up, [5.6, 166. / n]);
        }
        s.taper(mud, [side * 42., -88., 70., 8.], y - 0.3, y + h, [68., 5.6]);
        s.taper(
            mud,
            [side * 42., 88., 66., 8.],
            y - 0.3,
            y + h * 0.9,
            [64., 5.6],
        );
        s.block(STONE, [side * 4.6, 88., 4.6, 9.], y - 0.3, y + 13.);
    }
    s.block(STONE, [0., 88., 14., 9.], y + 9.6, y + 13.);
    s.taper(STONE, [0., 88., 14.4, 9.4], y + 13., y + 14.2, [15.8, 10.8]);
    let c: Colour = [212, 184, 138];
    let [x, z] = [-44., 50.];
    if phase != "sand" {
        s.block(c, [x, z, 20., 14.], y - 0.3, y + 8.);
        for i in 0..s.steps(8, 6, 0) {
            let u = x - 12. + 24. * i as f32 / 7.;
            for v in [-9.4, 9.4] {
                s.smooth_column(c, Vec2::new(u, z + v), y - 0.2, [0.6, 7.2]);
            }
        }
        s.block(tone(c, 6), [x, z, 27., 21.], y + 7., y + 8.);
        // The lake's got no water in it now. It's got palm trees in it, and they're pleased.
        s.block([172, 146, 108], [-42., -48., 31., 25.], y - 0.3, y + 0.62);
        if worn {
            for i in 0..s.steps(9, 7, 4) {
                let p = Vec2::new(-52. + 9. * (i % 3) as f32, -56. + 8. * (i / 3) as f32);
                palm(s, p, y + 0.5, 9. + 3. * odd(i));
            }
        } else {
            s.block([92, 132, 142], [-42., -48., 27., 21.], y, y + 0.72);
        }
    }
}
