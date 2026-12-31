//! SGang Gwaay, a Haida village. The poles are about particular people, so they're only drawn as poles.
//! `-z` is the beach.
use super::*;

const CEDAR: Colour = [158, 136, 112];
const GREY: Colour = [158, 156, 148];
const MOSS: Colour = [96, 126, 72];

pub(super) fn village(s: &mut Site) {
    let phase = s.phase.unwrap_or("watched");
    ground(s);
    let row = |i: usize| {
        let x = -52. + 17.5 * i as f32;
        Vec2::new(x, 2. - 0.006 * x * x)
    };
    for i in 0..7 {
        let p = row(i);
        match phase {
            "village" => {
                house(s, p, 11. + (i % 3) as f32);
                pole(
                    s,
                    p - Vec2::Y * 7.4,
                    10. + 1.4 * ((i * 2) % 4) as f32,
                    0.,
                    CEDAR,
                );
            }
            "empty" => fallen(s, p, i, 1.),
            _ => fallen(s, p, i, 0.),
        }
    }
    let lean = |i: usize| match phase {
        "village" => 0.,
        "empty" => 0.04 * ((i * 5) % 7) as f32 - 0.1,
        _ => 0.07 * ((i * 5) % 7) as f32 - 0.2,
    };
    for i in 0..16 {
        let x = -59. + 7.8 * i as f32;
        let p = Vec2::new(x, -13. - 0.005 * x * x + 1.6 * ((i * 3) % 4) as f32);
        if phase != "village" && i % 5 == 3 {
            s.beam(GREY, point(p, 2.3), point(p + Vec2::new(5., 1.6), 2.4), 0.5);
            continue;
        }
        let c = if phase == "village" { CEDAR } else { GREY };
        pole(s, p, 6. + 0.9 * ((i * 7) % 5) as f32, lean(i), c);
    }
    match phase {
        "village" => {
            for (x, t) in [(-34., 0.1), (-12., -0.12), (14., 0.06), (40., 0.16)] {
                s.placed(Vec2::new(x, -27.), 0.5 * PI + t, canoe);
            }
            folk(
                s,
                &[
                    (-30., -22.),
                    (-29., -21.),
                    (-8., -20.),
                    (2., -8.),
                    (18., -21.),
                    (30., -9.),
                    (44., -20.),
                ],
                2.,
            );
            for i in [1, 4] {
                smoke(s, point(row(i), 9.), 1.1);
            }
        }
        "watched" => {
            // Two of the Watchmen, who live here in summer and look after it.
            folk(s, &[(46., -18.), (47.6, -18.)], 2.);
            for i in 0..18 {
                let x = -56. + 6.4 * i as f32;
                for z in [-19.4, -17.6] {
                    s.boulder([226, 222, 210], Vec2::new(x, z - 0.004 * x * x), 1.9, 0.26);
                }
            }
        }
        _ => {}
    }
}

/// The edge of an island: a beach, a flat bit and a lot of forest.
fn ground(s: &mut Site) {
    let ring = |k: f32| -> Vec<Vec2> {
        [
            (-76., -24.),
            (-50., -34.),
            (-20., -31.),
            (0., -30.),
            (24., -31.),
            (52., -35.),
            (78., -25.),
            (82., 12.),
            (66., 40.),
            (20., 50.),
            (-24., 49.),
            (-68., 38.),
            (-83., 8.),
        ]
        .map(|(x, z)| k * Vec2::new(x, z))
        .to_vec()
    };
    s.polygon([138, 134, 128], &ring(1.05), -34., 0.7);
    s.polygon([196, 188, 172], &ring(0.98), 0.6, 1.3);
    let lawn: Vec<Vec2> = ring(0.95)
        .iter()
        .map(|p| Vec2::new(p.x, p.y.max(-20. - 0.003 * p.x * p.x)))
        .collect();
    s.polygon([108, 138, 84], &lawn, 1.2, 2.);
    for i in 0..s.steps(34, 22, 12) {
        let t = i as f32;
        let x = -66. + 132. * ((0.618 * t) % 1.);
        let z = 17. + 24. * ((0.37 * t) % 1.) * (1. - (x / 84.) * (x / 84.));
        fir(s, Vec2::new(x, z), 1.9, 15. + 3. * (i % 4) as f32);
    }
}

/// A house for thirty people, made of six very big beams and a lot of planks you could take with you.
fn house(s: &mut Site, p: Vec2, w: f32) {
    s.block(CEDAR, [p.x, p.y, w, 12.], 1.9, 5.4);
    s.gabled(CEDAR, [p.x, p.y, w, 12.], [5.3, 8.2]);
    let e = 0.5 * w;
    for z in [-1., 1.] {
        for side in [-1., 1.] {
            s.beam(
                [128, 106, 84],
                Vec3::new(p.x + side * (e + 0.4), 5.3, p.y + 6.3 * z),
                Vec3::new(p.x, 8.4, p.y + 6.3 * z),
                0.5,
            );
            s.block(
                [128, 106, 84],
                [p.x + side * e, p.y + 6.2 * z, 0.8, 0.5],
                1.9,
                5.4,
            );
        }
    }
    for x in [-0.5, 0.5] {
        s.beam(
            [128, 106, 84],
            Vec3::new(p.x + x * w * 0.6, 6.9, p.y - 7.),
            Vec3::new(p.x + x * w * 0.6, 6.9, p.y + 7.),
            0.7,
        );
    }
    pane(
        s,
        DARK,
        Vec3::new(p.x, 2., p.y - 6.03),
        Vec2::NEG_Y,
        [1.2, 1.7],
    );
}

/// A pole with rings cut in it. What's really cut in it isn't mine to tell.
fn pole(s: &mut Site, p: Vec2, h: f32, lean: f32, c: Colour) {
    let top = point(p + Vec2::new(lean * h, 0.4 * lean * h), 2. + h);
    let foot = point(p, 1.8);
    s.beam(c, foot, top, 1.1);
    if s.near() {
        for k in 1..5 {
            let t = k as f32 / 5.;
            let a = foot.lerp(top, t);
            s.beam(tone(c, -26), a, foot.lerp(top, t + 0.04), 1.24);
        }
    }
    if h > 8. && lean == 0. {
        return;
    }
    s.beam(tone(c, -14), top - Vec3::X * 0.9, top + Vec3::X * 0.9, 0.9);
}

/// What's left of a house: big beams with moss on, going back.
fn fallen(s: &mut Site, p: Vec2, i: usize, up: f32) {
    let c = if up > 0.5 { GREY } else { MOSS };
    let e = 5.6;
    for (k, (x, z)) in [(-e, -6.), (e, -6.), (e, 6.), (-e, 6.)]
        .into_iter()
        .enumerate()
    {
        if !(k + i).is_multiple_of(3) {
            let h = if up > 0.5 {
                5.2
            } else {
                3.6 - 0.3 * ((k + i) % 4) as f32
            };
            s.block(c, [p.x + x, p.y + z, 0.9, 0.7], 1.9, h);
        }
    }
    for (k, x) in [-3.4, 3.2].into_iter().enumerate() {
        let hi = if up > 0.5 && (i + k).is_multiple_of(2) {
            5.6
        } else {
            2.5
        };
        s.beam(
            c,
            Vec3::new(p.x + x, 2.4, p.y - 6.6),
            Vec3::new(p.x + x + 1.2, hi, p.y + 6.4),
            0.8,
        );
    }
    s.block(MOSS, [p.x, p.y, 10., 11.], 1.8, 2.3);
}

fn canoe(s: &mut Site) {
    let ring = |k: f32| -> Vec<Vec2> {
        [
            (-1., 0.),
            (-0.7, -0.6),
            (0., -1.),
            (0.7, -0.6),
            (1., 0.),
            (0.7, 0.6),
            (0., 1.),
            (-0.7, 0.6),
        ]
        .map(|(a, b)| Vec2::new(6. * k * a, 0.9 * k * b))
        .to_vec()
    };
    s.polygon([66, 56, 50], &ring(1.), 1.2, 2.2);
    s.polygon([164, 96, 70], &ring(0.86), 2.1, 2.24);
    for e in [-1., 1.] {
        s.beam(
            [66, 56, 50],
            Vec3::new(5.4 * e, 1.8, 0.),
            Vec3::new(7. * e, 2.9, 0.),
            0.3,
        );
    }
}
