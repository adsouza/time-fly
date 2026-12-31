//! Cape Race, next door to Mistaken Point, where people kept mistaking it. `+z` is the sea.
use super::*;

const TURF: Colour = [138, 150, 96];
const ROCK: Colour = [112, 110, 106];
const RED: Colour = [186, 56, 48];
const WHITE: Colour = [242, 240, 234];

pub(super) fn light(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let edge = |x: f32| 34. + 5. * (0.07 * x).sin() + 3. * (0.19 * x).sin();
    ground(
        s,
        [110., 90.],
        [80, 68],
        |p| 21. * ease(edge(p.x) + 6., edge(p.x), p.y) * ease(-84., -40., p.y),
        |p, y, steep| {
            if y > 19.6 || p.y < 20. && steep < 1. {
                TURF
            } else {
                layer(
                    &[ROCK, tone(ROCK, -14), tone(ROCK, 10)],
                    y + 0.5 * p.x + 90.,
                    2.6,
                )
            }
        },
    );
    s.block([64, 98, 112], [0., 66., 150., 40.], -1., 1.45);
    for i in 0..s.steps(30, 16, 7) {
        let p = Vec2::new(-66. + 132. * odd(i), 45. + 9. * odd(i + 40));
        s.boulder(ROCK, p, 0.8, 0.8 + 1.4 * odd(i + 80));
        if i.is_multiple_of(3) {
            s.boulder(WHITE, p + Vec2::new(1., 2.6), 1., 0.6);
        }
    }
    let y = 21.4;
    let foot = Vec2::new(0., 16.);
    match phase {
        "iron" => {
            // An iron one, which was too dim. Ships came right up to it to see if it was on.
            tower(s, foot, y, 17., [2.4, 1.8], true);
            house(s, Vec2::new(-15., 4.), y, [12., 7.], RED);
            folk(s, &[(4., 10.), (-6., 12.)], y + 0.3);
        }
        "wireless" => {
            tower(s, foot, y, 29., [3.5, 2.9], false);
            house(s, Vec2::new(-20., 2.), y, [14., 8.], RED);
            hut(s, y);
            folk(s, &[(28., -9.), (31., -8.), (4., 8.)], y + 0.3);
        }
        _ => {
            tower(s, foot, y, 29., [3.5, 2.9], false);
            house(s, Vec2::new(-20., 2.), y, [14., 8.], RED);
            house(s, Vec2::new(-34., -16.), y, [12., 7.], [92, 104, 112]);
            hut(s, y);
            folk(s, &[(7., 20.), (10., 21.), (24., -6.), (3., 9.)], y + 0.3);
            // A whale's come to see what the light's for.
            s.post(
                [52, 60, 68],
                Vec2::new(26., 68.),
                &[(3., 0.9), (2.2, 2.3), (0., 2.9)],
                s.steps(12, 8, 5),
            );
            s.rod(
                WHITE,
                Vec3::new(26.8, 2.6, 68.),
                Vec3::new(27., 6.2, 68.),
                0.3,
            );
        }
    }
}

/// A round tower up to `h` over `y`, lantern and all.
fn tower(s: &mut Site, p: Vec2, y: f32, h: f32, [r, q]: [f32; 2], stripes: bool) {
    let n = s.steps(26, 16, 9);
    let body = h - 7.4;
    let bands = if stripes { 5 } else { 1 };
    for i in 0..bands {
        let at = |k: usize| {
            let t = k as f32 / bands as f32;
            (r + (q - r) * t, y - 0.8 + (body + 0.8) * t)
        };
        let c = if stripes && i % 2 == 0 { RED } else { WHITE };
        s.post(c, p, &[at(i), at(i + 1)], n);
    }
    let top = y + body;
    s.post(
        WHITE,
        p,
        &[(q, top - 1.4), (q + 1.3, top), (q + 1.3, top + 0.4)],
        n,
    );
    if s.near() {
        for i in 0..14 {
            let v = p + (q + 1.15) * Vec2::from_angle(TAU * i as f32 / 14.);
            s.rod(RED, point(v, top + 0.3), point(v, top + 1.5), 0.05);
        }
        s.ring(RED, p, [q + 1.08, q + 1.2], top + 1.4, top + 1.52);
    }
    // A lens so big that you could stand in it, floating in a bath of mercury. It isn't a real bath.
    s.post(
        [246, 226, 156],
        p,
        &[(0.62 * q, top + 0.3), (0.62 * q, top + 4.)],
        s.steps(12, 9, 6),
    );
    for i in 0..s.steps(10, 8, 6) {
        let v = p + 0.86 * q * Vec2::from_angle(TAU * i as f32 / s.steps(10, 8, 6) as f32);
        s.rod(RED, point(v, top + 0.3), point(v, top + 4.4), 0.09);
    }
    s.post(
        RED,
        p,
        &[
            (q, top + 4.2),
            (0.94 * q, top + 4.8),
            (0.24 * q, top + 6.6),
            (0.2 * q, top + 7.1),
            (0., top + 7.4),
        ],
        n,
    );
    for i in 0..4 {
        let at = Vec3::new(
            p.x,
            y + 2.4 + 0.21 * body * i as f32,
            p.y - r + 0.24 * i as f32,
        );
        pane(s, PANE, at - 0.02 * Vec3::Z, Vec2::NEG_Y, [0.8, 1.3]);
    }
}

fn house(s: &mut Site, p: Vec2, y: f32, [l, w]: [f32; 2], roof: Colour) {
    s.block(WHITE, [p.x, p.y, l, w], y - 1., y + 5.4);
    s.ridged(roof, [p.x, p.y, l + 0.8, w + 1.], y + 5.3, 3.2);
    let n = (l / 3.4) as usize;
    for i in 0..n {
        let u = p.x + l * ((i as f32 + 0.5) / n as f32 - 0.5);
        for h in [0.9, 3.4] {
            for d in [-1., 1.] {
                pane(
                    s,
                    PANE,
                    Vec3::new(u, y + h, p.y + d * (0.5 * w + 0.03)),
                    Vec2::Y * d,
                    [1., 1.3],
                );
            }
        }
    }
    s.block([152, 92, 76], [p.x, p.y, 1., 1.], y + 7., y + 9.8);
}

/// Mr Marconi's hut, with a pole. In April 1912 it was the only ear for a long way.
fn hut(s: &mut Site, y: f32) {
    s.block(WHITE, [30., -14., 9., 6.], y - 1., y + 3.4);
    s.ridged([82, 86, 88], [30., -14., 10., 7.2], y + 3.3, 2.2);
    for x in [27.6, 32.4] {
        pane(s, PANE, Vec3::new(x, y + 1.1, -10.96), Vec2::Y, [1.1, 1.3]);
    }
    pane(s, RED, Vec3::new(30., y + 0.3, -10.96), Vec2::Y, [1., 2.2]);
    s.rod(
        OAK,
        Vec3::new(42., y - 0.8, -18.),
        Vec3::new(42., y + 27., -18.),
        0.2,
    );
    for (x, z) in [(34., -16.), (52., -12.), (44., -32.)] {
        s.rod(
            [92, 92, 92],
            Vec3::new(42., y + 26., -18.),
            Vec3::new(x, y + if x < 40. { 5. } else { 0.4 }, z),
            0.04,
        );
    }
}
