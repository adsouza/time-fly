//! Dinosaur Park: stripes, holes, and more dinosaurs than anybody's got shelves for. `+z` is the river.
use super::*;

const BANDS: [Colour; 5] = [
    [190, 176, 150],
    [156, 138, 118],
    [204, 192, 168],
    [140, 112, 96],
    [182, 166, 142],
];
const GRASS: Colour = [156, 158, 104];

/// The hills: round ones, with creases down them, all cut from the same flat top.
fn hills(p: Vec2) -> f32 {
    let mut high = 0_f32;
    for i in 0..22 {
        let c = Vec2::new(-150. + 300. * odd(i), -118. + 150. * odd(i + 40));
        let r = 17. + 18. * odd(i + 80);
        let d = p - c;
        let crease = 1. + 0.16 * (7. * d.to_angle() + i as f32).sin();
        let t = d.length() / (r * crease);
        if t < 1. {
            high = high.max((12. + 15. * odd(i + 120)) * (1.5 * (1. - t)).min(1.).powf(0.8));
        }
    }
    let back = 26. * ease(-88., -112., p.y + 9. * (0.06 * p.x).sin());
    let clear = ease(24., 40., (p - Vec2::new(10., 16.)).length());
    high.max(back) * clear * ease(66., 40., p.y)
}

pub(super) fn badlands(s: &mut Site) {
    let phase = s.phase.unwrap_or("park");
    ground(s, [190., 150.], [96, 80], hills, |_, y, _| {
        if y < 1. {
            GRASS
        } else if y > 25.4 {
            tone(GRASS, 10)
        } else {
            layer(&BANDS, y, 3.2)
        }
    });
    let river: Vec<Vec2> = (0..=12)
        .map(|i| {
            let x = -140. + 23.3 * i as f32;
            Vec2::new(x, 80. + 6. * (0.03 * x).sin())
        })
        .chain((0..=12).rev().map(|i| {
            let x = -110. + 18.3 * i as f32;
            Vec2::new(x, 108. + 4. * (0.03 * x).sin())
        }))
        .collect();
    s.polygon([134, 142, 124], &river, 0.2, 1.5);
    for i in 0..s.steps(22, 13, 6) {
        let p = Vec2::new(-110. + 220. * odd(i + 9), 66. + 6. * odd(i + 60));
        s.tree(p, 0.6, 7. + 5. * odd(i + 90));
    }
    hoodoo(s, Vec2::new(-26., 34.), 6.4);
    hoodoo(s, Vec2::new(-20., 38.), 5.);
    hoodoo(s, Vec2::new(-31., 40.), 4.2);
    s.placed(Vec2::new(12., 14.), 0.3, |s| centrosaurus(s));
    match phase {
        "barge" => {
            barge(s, Vec2::new(20., 93.));
            folk(s, &[(5., 12.), (8., 19.), (17., 20.), (24., 60.)], LOW);
            // Whoever's done goes home in a plaster coat.
            for (x, z) in [(26., 22.), (29., 24.), (27., 26.)] {
                s.boulder([236, 232, 222], Vec2::new(x, z), LOW, 0.8);
            }
            for (x, z) in [(40., 60.), (46., 58.)] {
                s.ridged([226, 218, 196], [x, z, 4., 5.], LOW - 0.1, 2.6);
            }
        }
        "park" => {
            cabin(s, Vec2::new(-56., 52.));
            s.strip(
                [196, 184, 160],
                [Vec2::new(-46., 54.), Vec2::new(6., 24.)],
                [0.3, LOW + 0.12],
                2.,
            );
            folk(
                s,
                &[(-30., 46.), (-12., 34.), (0., 28.), (3., 26.), (6., 22.)],
                LOW,
            );
            for i in 0..9 {
                let a = PI * (0.1 + 0.8 * i as f32 / 8.);
                let p = Vec2::new(12., 14.) + Vec2::new(-9. * a.cos(), 8. * a.sin());
                s.block(OAK, [p.x, p.y, 0.14, 0.14], 0.4, LOW + 1.);
            }
        }
        _ => {}
    }
}

/// A stalk of soft stone with a hard hat on.
fn hoodoo(s: &mut Site, p: Vec2, h: f32) {
    s.post(
        BANDS[0],
        p,
        &[
            (0.32 * h, LOW - 0.2),
            (0.16 * h, 0.5 * h),
            (0.13 * h, 0.86 * h),
        ],
        s.steps(10, 7, 5),
    );
    s.post(
        BANDS[3],
        p,
        &[
            (0.12 * h, 0.8 * h),
            (0.31 * h, 0.86 * h),
            (0.27 * h, 0.96 * h),
            (0., 1.02 * h),
        ],
        s.steps(9, 7, 5),
    );
}

/// Centrosaurus, on its side, where it lay down: six metres, with one horn.
fn centrosaurus(s: &mut Site) {
    let y = LOW + 0.12;
    let n = s.steps(22, 14, 6);
    for i in 0..n {
        let t = i as f32 / n as f32;
        let p = Vec2::new(1.6 - 4.6 * t, 0.5 * (3. * t).sin());
        let w = 0.3 - 0.2 * t;
        s.block(
            tone(BONE, 6 * (i as i32 % 2)),
            [p.x, p.y, 0.16, w],
            0.3,
            y + 0.1,
        );
        if t < 0.4 && s.near() {
            for side in [-1., 1.] {
                let q = p + Vec2::new(-0.35, side * (0.95 - t));
                s.rod(BONE, point(p, y), point(q, y - 0.06), 0.05);
            }
        }
    }
    // The frill, and the horn that did the talking.
    s.placed(Vec2::new(2.4, 0.3), 0., |s| {
        s.ring(BONE, Vec2::ZERO, [0.5, 0.85], 0.3, y + 0.12);
        s.taper(BONE, [0.9, 0., 1.5, 0.7], 0.3, y + 0.3, [0.7, 0.3]);
        s.rod(
            tone(BONE, 14),
            Vec3::new(1.1, y + 0.2, 0.),
            Vec3::new(1.5, y + 0.9, 0.),
            0.09,
        );
    });
    for (x, z) in [(0.9, -1.), (0.7, 1.2), (-0.9, -0.9), (-1.1, 1.1)] {
        s.rod(
            BONE,
            Vec3::new(x, y, 0.3 * z),
            Vec3::new(x + 0.3, y, z),
            0.09,
        );
        s.rod(
            BONE,
            Vec3::new(x + 0.3, y, z),
            Vec3::new(x - 0.3, y, 1.6 * z),
            0.07,
        );
    }
}

/// Barnum Brown's barge: a floor, a tent, a stove, and two very long oars.
fn barge(s: &mut Site, p: Vec2) {
    s.block(OAK, [p.x, p.y, 10., 4.2], 1., 2.5);
    s.block([226, 218, 196], [p.x - 1., p.y, 5.4, 3.], 2.4, 3.8);
    s.ridged([226, 218, 196], [p.x - 1., p.y, 5.8, 3.4], 3.7, 1.4);
    s.block([62, 60, 60], [p.x + 2.8, p.y, 0.7, 0.7], 2.4, 3.4);
    s.rod(
        [62, 60, 60],
        Vec3::new(p.x + 2.8, 3.3, p.y),
        Vec3::new(p.x + 2.8, 5.4, p.y),
        0.09,
    );
    for d in [-1., 1.] {
        s.rod(
            OAK,
            Vec3::new(p.x + 3.4 * d, 3., p.y),
            Vec3::new(p.x + 9. * d, 1.6, p.y + 1.),
            0.09,
        );
    }
    folk(s, &[(p.x + 3.8, p.y + 0.8), (p.x - 4.4, p.y - 0.8)], 2.5);
}

/// John Ware's cabin. He was the best rider for a very long way, and this was his house.
fn cabin(s: &mut Site, p: Vec2) {
    s.block([146, 116, 84], [p.x, p.y, 7.6, 5.4], 0.3, 3.4);
    s.ridged([112, 92, 76], [p.x, p.y, 8.6, 6.8], 3.3, 2.);
    pane(
        s,
        [82, 60, 46],
        Vec3::new(p.x, 0.8, p.y + 2.72),
        Vec2::Y,
        [1., 2.],
    );
    for x in [-2.3, 2.3] {
        pane(
            s,
            PANE,
            Vec3::new(p.x + x, 1.5, p.y + 2.72),
            Vec2::Y,
            [0.9, 1.],
        );
    }
    s.block([132, 122, 112], [p.x + 3., p.y, 0.8, 0.8], 3.6, 6.2);
}
