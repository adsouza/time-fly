//! Badain Jaran Temple, beside a lake, in between the tallest dunes there are. `+z` is the lake.
use super::*;

const WHITE: Colour = [238, 234, 222];
const RED: Colour = [158, 66, 54];
const TILE: Colour = [106, 112, 116];
const GOLD: Colour = [222, 180, 82];
const SAND: Colour = [216, 172, 112];
const LEE: Colour = [184, 138, 86];
const WATER: Colour = [44, 92, 104];

pub(super) fn temple(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let half = [230., 230.];
    let high = |p: Vec2| {
        let back = ridge(p, -118. + 12. * (0.02 * p.x).sin(), 66., 84., -1.);
        let side = 34. * (1. - (p - Vec2::new(-150., 20.)).length() / 80.).max(0.);
        back.max(side)
    };
    sand(s, half, [80, 80], [SAND, LEE], high);
    let lake: Vec<Vec2> = ring([128., 62.], 21)
        .iter()
        .map(|p| *p + Vec2::new(30., 124.))
        .collect();
    s.polygon([232, 226, 206], &grown(&lake, 1.06), 0.2, 1.3);
    s.polygon(WATER, &lake, 0.3, 2.);
    for i in 0..s.steps(60, 30, 10) {
        let v = Vec2::from_angle(TAU * odd(i));
        let p = Vec2::new(30., 124.) + v * Vec2::new(138., 71.) * (0.96 + 0.08 * odd(i + 70));
        if p.length() < 205. {
            s.boulder([122, 142, 82], p, 1., 0.9 + 1.1 * odd(i + 140));
        }
    }
    if phase == "lake" {
        camel(s, Vec2::new(-10., 48.), 1.2, LOW, None);
        camel(s, Vec2::new(-15., 44.), 1.6, LOW, None);
        return;
    }
    s.block([198, 186, 166], [0., 0., 46., 32.], 0.2, 1.4);
    // A wall all round, with a gate on the lake's side.
    for (x, z, l, w) in [
        (0., -13., 40., 0.9),
        (-20., 0., 0.9, 27.),
        (20., 0., 0.9, 27.),
        (-12., 13., 16.8, 0.9),
        (12., 13., 16.8, 0.9),
    ] {
        s.block(WHITE, [x, z, l, w], 1., 3.9);
        s.block(TILE, [x, z, l + 0.5, w + 0.6], 3.8, 4.2);
    }
    s.block(RED, [0., 13., 7.6, 4.], 1.2, 5.);
    s.block([72, 48, 42], [0., 15.02, 2.8, 0.1], 1.4, 4.2);
    s.hipped(TILE, [0., 13., 10., 6.4], [4.9, 7.4]);
    hall(s);
    for x in [-14., 14.] {
        s.block(WHITE, [x, -2., 6., 14.], 1.2, 4.8);
        s.ridged(TILE, [x, -2., 7.6, 15.6], 4.7, 1.7);
        for z in [-6., -2., 2.] {
            let at = x - 3.03 * x.signum();
            s.block([112, 72, 58], [at, z, 0.1, 1.5], 2., 3.9);
        }
    }
    dagoba(s, Vec2::new(33., 6.));
    if phase == "built" {
        // Every brick's come by camel, two at a time or so. The camels have started counting.
        for i in 0..8 {
            let p = Vec2::new(26. + 6. * i as f32, 27. + 2. * (0.8 * i as f32).sin());
            camel(
                s,
                p,
                PI + 0.1,
                LOW,
                Some([[166, 152, 136], [122, 94, 68]][i % 2]),
            );
        }
        for (x, z) in [(-27., 20.), (-24., 23.)] {
            s.block([166, 152, 136], [x, z, 2.4, 1.6], LOW - 0.1, LOW + 1.1);
        }
        folk(s, &[(-22., 20.), (-29., 23.), (22., 25.)], LOW);
    } else {
        folk(s, &[(-2., 20.), (3., 24.), (6., 23.), (30., 14.)], LOW);
        folk(s, &[(-4., 6.), (4., 8.)], 1.4);
        // Flags, from the dagoba to a pole.
        let [a, b] = [Vec3::new(33., 12.6, 6.), Vec3::new(33., 5., 27.)];
        s.rod(OAK, Vec3::new(33., 0.4, 27.), b, 0.12);
        if s.near() {
            for i in 0..24 {
                let t = (i as f32 + 0.5) / 24.;
                let p = a.lerp(b, t) - Vec3::Y * (5. * t * (1. - t));
                let c = [
                    [62, 108, 168],
                    [236, 234, 228],
                    [198, 62, 52],
                    [78, 142, 86],
                    [230, 190, 66],
                ][i % 5];
                s.m.flags.push(
                    timefly_landmarks_kit::flags::Flag::new(
                        p,
                        0.6,
                        0.6,
                        0.0,
                        timefly_landmarks_kit::flags::Pattern::Solid(c),
                    )
                    .with_shape(timefly_landmarks_kit::flags::Shape::Hanging)
                    .with_way(Vec2::Y),
                );
            }
        }
    }
}

/// `shape` made bigger about its own middle.
fn grown(shape: &[Vec2], k: f32) -> Vec<Vec2> {
    let mid = shape.iter().copied().sum::<Vec2>() / shape.len() as f32;
    shape.iter().map(|p| mid + k * (*p - mid)).collect()
}

/// Two floors: the bottom one from Tibet, more or less, and the top one from China.
fn hall(s: &mut Site) {
    let z = -5.;
    s.block([176, 164, 146], [0., z, 17., 12.6], 1.2, 2.);
    s.taper(WHITE, [0., z, 15.6, 11.], 1.9, 7., [15., 10.4]);
    s.block(RED, [0., z, 15.2, 10.6], 5.9, 7.1);
    s.block(TILE, [0., z, 16.2, 11.6], 7., 7.4);
    s.block(RED, [0., z, 10., 6.6], 7.2, 10.2);
    s.hipped(TILE, [0., z, 13.6, 10.], [10., 13.6]);
    s.post(
        GOLD,
        Vec2::new(0., z),
        &[(0.5, 13.3), (0.6, 13.9), (0.2, 14.3), (0., 15.2)],
        s.steps(9, 7, 5),
    );
    for x in [-5., -1.7, 1.7, 5.] {
        s.block(RED, [x, z + 6.4, 0.45, 0.45], 1.9, 5.6);
    }
    s.block(TILE, [0., z + 5.9, 13., 2.6], 5.5, 5.9);
    s.block([72, 48, 42], [0., z + 5.4, 2.6, 0.2], 2., 4.8);
    for x in [-3.4, 0., 3.4] {
        s.block([92, 116, 128], [x, z + 3.34, 1.7, 0.1], 8., 9.4);
    }
    for x in [-5.6, 5.6] {
        s.block([92, 116, 128], [x, z + 5.44, 1.4, 0.1], 3., 4.6);
    }
}

fn dagoba(s: &mut Site, p: Vec2) {
    for (w, lo, hi) in [(8., 0.2, 1.7), (6.6, 1.6, 3.), (5.2, 2.9, 4.2)] {
        s.block(WHITE, [p.x, p.y, w, w], lo, hi);
    }
    let n = s.steps(16, 11, 7);
    s.post(
        WHITE,
        p,
        &[(1.9, 4.1), (2.5, 6.2), (2.2, 7.4), (0.8, 8.2)],
        n,
    );
    s.block(WHITE, [p.x, p.y, 1.7, 1.7], 8., 8.9);
    s.post(WHITE, p, &[(0.75, 8.8), (0.3, 12.)], s.steps(10, 7, 5));
    s.post(
        GOLD,
        p,
        &[(0.9, 11.9), (0.8, 12.2), (0.15, 12.4), (0., 13.6)],
        s.steps(10, 7, 5),
    );
}
