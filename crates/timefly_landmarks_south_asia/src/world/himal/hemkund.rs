//! Hemkund Sahib. A star with six points that sits by a lake at 4,572 m. `+x` is the lake.
use super::*;

const LAKE: Colour = [86, 132, 142];
const SNOW: Colour = [236, 240, 244];
const SLATE: Colour = [112, 124, 136];

pub(super) fn star(s: &mut Site) {
    let phase = s.phase.unwrap_or("star");
    s.polygon([128, 134, 96], &ring([66., 58.], 3), 0., LOW);
    let lake: Vec<Vec2> = ring([30., 46.], 9)
        .iter()
        .map(|p| *p + Vec2::X * 46.)
        .collect();
    s.polygon(LAKE, &lake, 0.2, LOW + 0.05);
    for i in 0..s.steps(60, 32, 12) {
        let v = TAU * odd(i + 100);
        let p = Vec2::new(46. + 32. * v.cos(), 47. * v.sin());
        let r = 0.7 + 1.7 * odd(i + 300);
        if p.x > 72. || p.length() > 64. {
            continue;
        }
        let c = if i.is_multiple_of(5) {
            SNOW
        } else {
            tone(ROCK, 10 * (i as i32 % 3) - 12)
        };
        s.boulder(c, p, LOW, r);
    }
    // The small temple that was here first, which is Lakshman's.
    s.block(ROCK, [-2., 42., 5., 5.], 0.2, 3.6);
    s.hipped([176, 74, 60], [-2., 42., 6., 6.], [3.6, 6.4]);
    pane(
        s,
        [52, 40, 38],
        Vec3::new(0.5, 0.8, 42.),
        Vec2::X,
        [1.1, 1.9],
    );
    match phase {
        "lake" => folk(s, &[(6., 38.)], LOW),
        "hut" => {
            // Three metres by three. Everybody who came could get in, since it was both of them.
            s.block(ROCK, [-8., 2., 3.6, 3.6], 0.2, 3.2);
            s.ridged([120, 112, 104], [-8., 2., 4.6, 4.8], 3.1, 1.);
            pane(
                s,
                [52, 40, 38],
                Vec3::new(-6.2, 0.7, 2.),
                Vec2::X,
                [1., 1.8],
            );
            pole(s, Vec2::new(-3., 6.), 8.4);
            folk(s, &[(-3., 1.), (0., 3.)], LOW);
        }
        _ => {
            temple(s);
            pole(s, Vec2::new(3., -21.), 19.);
            pole(s, Vec2::new(3., 21.), 19.);
            // Down the steps and into the lake. It's as cold as it looks, and then it's colder.
            for i in 0..4 {
                let t = i as f32;
                s.block(LIME, [12. + 1.6 * t, 0., 1.8, 26.], 0.2, 1.5 - 0.22 * t);
            }
            folk(s, &[(9., -7.), (9.6, 2.), (8.8, 8.), (8.4, -3.)], LOW + 0.9);
            folk(s, &[(22., -4.), (21.4, 3.), (23., 6.)], LOW - 0.8);
            folk(
                s,
                &[(-28., 20.), (-31., 22.), (-34., 23.), (-38., 26.)],
                LOW,
            );
            s.strip(
                [170, 160, 146],
                [Vec2::new(-52., 32.), Vec2::new(-20., 14.)],
                [0.3, LOW + 0.06],
                3.,
            );
        }
    }
}

/// Two floors, six sides, and a roof that goes up and down like a folded napkin, so the snow has to choose.
fn temple(s: &mut Site) {
    let at = Vec2::new(-8., 0.);
    let v = |i: usize, r: f32| at + r * Vec2::from_angle(TAU * (i as f32 / 12. + 1. / 24.));
    let wall: Vec<Vec2> = (0..12)
        .map(|i| v(i, if i.is_multiple_of(2) { 17. } else { 14.2 }))
        .collect();
    s.polygon(ROCK, &wall, 0.2, 1.6);
    s.polygon(LIME, &wall, 1.5, 7.6);
    for i in 0..12 {
        let [a, b] = [wall[i], wall[(i + 1) % 12]];
        let out = -(b - a).normalize().perp();
        let out = if out.dot(0.5 * (a + b) - at) < 0. {
            -out
        } else {
            out
        };
        let mid = 0.5 * (a + b);
        for (y, h) in [(1.7, 2.3), (4.8, 1.7)] {
            pane(s, [92, 128, 150], point(mid, y), out, [4., h]);
        }
    }
    // The roof: a ridge to every other corner and a valley between, and a second, steeper one on top.
    for (r0, r1, lo, hi, dip) in [(19.4, 6.4, 7.9, 12.2, 1.5), (7.2, 0.4, 12., 17.4, 0.9)] {
        for i in 0..12 {
            let edge = |k: usize| {
                let out = k.is_multiple_of(2);
                let r = r0 * if out { 1. } else { 0.86 };
                point(v(k, r), if out { lo + dip } else { lo - 0.5 * dip })
            };
            let top = |k: usize| point(v(k, r1), hi);
            let q = [edge(i), edge(i + 1), top(i + 1), top(i)];
            let c = tone(SLATE, if i.is_multiple_of(2) { 10 } else { -8 });
            for t in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
                face(s.m.part(c), &t, Vec3::Y);
                face(s.m.part(c), &[t[2], t[1], t[0]], Vec3::NEG_Y);
            }
        }
    }
    s.block(SLATE, [at.x, at.y, 10., 10.], 7., 11.4);
    s.post(
        GOLD,
        at,
        &[(0.9, 17.), (1.2, 18.), (0.3, 18.9), (0., 20.6)],
        s.steps(10, 7, 5),
    );
}

/// A flagpole with an orange coat on, all the way up.
fn pole(s: &mut Site, p: Vec2, h: f32) {
    let c = [232, 138, 44];
    s.post(
        c,
        p,
        &[(0.34, LOW - 0.1), (0.26, h - 0.6), (0., h)],
        s.steps(8, 6, 4),
    );
    s.m.flags.push(
        timefly_landmarks_kit::flags::Flag::new(
            point(p, h - 1.),
            3.6,
            2.6,
            0.27,
            timefly_landmarks_kit::flags::Pattern::Solid([52, 74, 132]),
        )
        .with_shape(timefly_landmarks_kit::flags::Shape::Pennant),
    );
}
