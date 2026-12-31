//! Hedeby, for two hundred years the greatest market of the Vikings, at the end of a long arm of the
//! Baltic. It was burnt in 1066. Seven of its houses stand again where they were dug up. `+x` is the
//! water.
use super::*;

const DAUB: Colour = [206, 182, 142];
const WOOD: Colour = [118, 90, 64];
const REED: Colour = [156, 134, 94];
const PATH: Colour = [150, 122, 88];

/// The houses of today: middle, bearing, length and width, and what they are thatched or boarded with.
const TODAY: [([f32; 2], f32, [f32; 2], bool); 8] = [
    ([-8., -19.], -0.25, [13., 5.], true),
    ([-9., -9.], 0., [16., 6.6], true),
    ([-8.5, -1.5], 0., [14., 6.], true),
    ([-7., 5.], 0., [6., 4.], false),
    ([6., 3.], 0., [5., 3.4], false),
    ([11.5, -6.], -0.17, [16., 7.], true),
    ([-10., 21.], -0.4, [12., 7.], true),
    ([12., -24.], 0.3, [8., 4.], false),
];

pub(super) fn town(s: &mut Site) {
    match s.phase {
        Some("town") => busy(s),
        Some("burnt") => ashes(s),
        _ => today(s),
    }
}

fn today(s: &mut Site) {
    paths(s, &[-13.8, 11.4]);
    for (at, turn, size, reed) in TODAY {
        s.placed(at.into(), turn, |s| hall(s, size, reed));
    }
    fence(s, [Vec2::new(-20., -5.4), Vec2::new(-1., -5.4)]);
    boat(s, Vec2::new(19., 14.), 0.3);
}

/// Lanes of planks laid on the wet ground.
fn paths(s: &mut Site, lanes: &[f32]) {
    for &z in lanes {
        s.block(PATH, [0., z, 54., 2.2], 0., LOW);
        for i in 0..s.steps(30, 0, 0) {
            let x = -26. + 1.8 * i as f32;
            s.block(WOOD, [x, z, 0.12, 2.2], LOW, LOW + 0.03);
        }
    }
    s.block(PATH, [2., 0., 2.2, 50.], 0., LOW);
}

/// A house of posts and wattle plastered with mud, held up by slanting props along its walls.
fn hall(s: &mut Site, [long, wide]: [f32; 2], reed: bool) {
    let (wall, ridge) = (2.2, 0.72 * wide + 2.2);
    let c = if reed { DAUB } else { WOOD };
    s.block(c, [0., 0., long, wide], 0., wall);
    let roof = if reed { REED } else { [128, 110, 88] };
    s.ridged(
        roof,
        [0., 0., long + 0.8, wide + 1.4],
        wall - 0.2,
        ridge - 2.,
    );
    for end in [-1., 1.] {
        s.roof_end(
            c,
            end * (0.5 * long - 0.1),
            0.5 * wide,
            [wall, ridge - 0.5],
            0.3,
        );
        if s.near() {
            // Crossed boards at the ends of the ridge.
            for side in [-1., 1.] {
                let x = end * (0.5 * long + 0.45);
                s.beam(
                    WOOD,
                    Vec3::new(x, wall - 0.2, side * (0.5 * wide + 0.7)),
                    Vec3::new(x, ridge + 0.7, -side * 0.5),
                    0.09,
                );
            }
        }
    }
    if s.near() {
        let n = (long / 2.) as usize;
        for x in bays(long, n) {
            for side in [-1., 1.] {
                let z = side * 0.5 * wide;
                s.beam(
                    WOOD,
                    Vec3::new(x, 0., z + side * 1.1),
                    Vec3::new(x, wall, z + side * 0.05),
                    0.1,
                );
                s.beam(
                    WOOD,
                    Vec3::new(x + 0.9, 0., z),
                    Vec3::new(x + 0.9, wall, z),
                    0.1,
                );
            }
        }
    }
    let door = Vec3::new(0.12 * long, 0.1, 0.5 * wide);
    s.square_pane(WOOD, door, Vec2::Y, [1.3, 1.95]);
    s.square_pane(DARK, door + Vec3::new(0., 0.1, 0.05), Vec2::Y, [0.9, 1.7]);
    // A hole for the smoke.
    s.block(DARK, [-0.1 * long, 0., 0.9, 0.5], ridge - 0.3, ridge + 0.1);
}

fn fence(s: &mut Site, [a, b]: [Vec2; 2]) {
    let n = s.steps(24, 10, 0);
    for i in 0..n {
        let p = a.lerp(b, i as f32 / (n - 1) as f32);
        s.beam(WOOD, point(p, 0.), point(p, 1.2), 0.06);
    }
    if n > 0 {
        for y in [0.4, 0.9] {
            s.rod(WOOD, point(a, y), point(b, y), 0.06);
        }
    }
}

/// A trader's boat pulled up on the shore, long and low with a high end fore and aft.
fn boat(s: &mut Site, p: Vec2, turn: f32) {
    s.placed(p, turn, |s| {
        let half = |t: f32| 1.2 * (1. - t.abs().powf(2.4));
        let lift = |t: f32| 0.5 + 1.5 * t.abs().powi(3);
        for side in [-1., 1.] {
            s.shell(WOOD, s.steps(3, 2, 1), s.steps(12, 8, 5), move |u, v| {
                let t = 2. * v - 1.;
                let w = half(t) * (0.3 + 0.7 * u.sqrt());
                Vec3::new(5.4 * t, 0.2 + (lift(t) + 0.3) * u, side * w)
            });
        }
        s.block(PATH, [0., 0., 7.6, 1.6], 0.2, 0.6);
        s.beam(WOOD, Vec3::new(0.3, 0.4, 0.), Vec3::new(0.3, 7., 0.), 0.1);
        s.beam(
            WOOD,
            Vec3::new(0.3, 6., -1.9),
            Vec3::new(0.3, 6., 1.9),
            0.09,
        );
        s.beam(
            [198, 178, 140],
            Vec3::new(0.3, 5.7, -1.8),
            Vec3::new(0.3, 5.7, 1.8),
            0.24,
        );
    });
}

/// About 965: houses gable to gable along the lanes, a brook between planks, boats and goods.
fn busy(s: &mut Site) {
    paths(s, &[-13.8, 0., 14.]);
    let mut i = 0;
    for z in [-20.5, -7.2, 7., 20.6] {
        for x in [-22., -12., -4.6, 9., 18.] {
            i += 1;
            let long = 6. + (i * 5 % 4) as f32;
            let wide = 4.6 + 0.4 * (i % 3) as f32;
            let turn = 0.5 * PI + 0.07 * ((i * 7 % 5) as f32 - 2.);
            s.placed(Vec2::new(x, z), turn, |s| hall(s, [long, wide], i % 4 != 0));
        }
    }
    for (x, z, t) in [(26., -9., 0.2), (26., 6., -0.3), (25., 24., 0.1)] {
        boat(s, Vec2::new(x, z), t);
    }
    for i in 0..s.steps(14, 7, 0) {
        let p = Vec2::new(-24. + 3.6 * i as f32, [-12., 1.8, 12.2][i % 3]);
        let c = [[142, 96, 62], [176, 150, 104], [120, 128, 132]][i % 3];
        s.post(c, p, &[(0.34, 0.), (0.42, 0.45), (0.34, 0.9)], 7);
    }
}

/// 1066: black posts and heaps, and here and there a gable that has not fallen yet.
fn ashes(s: &mut Site) {
    const COAL: Colour = [62, 56, 52];
    paths(s, &[-13.8, 14.]);
    for i in 0..s.steps(16, 12, 6) {
        let p = Vec2::new(-22. + 11. * (i % 5) as f32, -20. + 13. * (i / 5) as f32);
        let t = (i * 7 % 5) as f32 * 0.2;
        s.placed(p, 0.5 * PI + 0.2 * t, |s| {
            s.block([92, 80, 70], [0., 0., 6.6, 4.4], 0., 0.7 + 0.3 * t);
            for k in 0..s.steps(8, 5, 3) {
                let u = -3. + 0.9 * k as f32;
                let h = 0.8 + 1.9 * ((k * 3 + i) % 5) as f32 / 4.;
                for side in [-1., 1.] {
                    let a = Vec3::new(u, 0., side * 2.2);
                    s.beam(COAL, a, a + Vec3::new(0.2 * t, h, -0.3 * side), 0.11);
                }
            }
            let end = Vec3::new(-3.2, 0., 0.);
            s.beam(COAL, end, end + Vec3::new(1.2, 3.4, 0.6), 0.12);
        });
    }
}
