//! Goethe's garden house in the park at Weimar: an old vineyard cottage with a very steep roof, which a duke
//! gave to a poet of twenty-six. `+z` is its front, toward the river.
use super::*;

const SHINGLE: Colour = [112, 100, 88];
const TRELLIS: Colour = [170, 156, 128];
const LEAF: Colour = [92, 126, 66];

pub(super) fn cottage(s: &mut Site) {
    let old = s.phase == Some("vineyard");
    let kept = s.phase == Some("now");
    s.with_finish(Finish::Plaster, |s| {
        let plan = [0., -4., 12., 8.];
        let wall = if old { [204, 192, 164] } else { WHITE };
        s.block(wall, plan, 0., 5.6);
        s.block([196, 184, 160], [0., -4., 12.2, 8.2], 0., 0.8);
        s.taper(SHINGLE, [0., -4., 13., 9.], 5.6, 12., [4.6, 0.1]);
        s.block([150, 94, 74], [1.4, -4., 0.9, 0.9], 10.6, 13.);
        windows(s, plan, &[[1.4, 1.4], [3.8, 1.3]], 4, 0.9);
        for end in [-1., 1.] {
            for z in [-6., -2.] {
                for y in [1.4, 3.8] {
                    let at = Vec3::new(6. * end, y, z);
                    s.square_pane(PANE, at, Vec2::new(end, 0.), [0.9, 1.3]);
                }
            }
        }
        s.square_pane(OAK, Vec3::new(0., LOW, 0.04), Vec2::Y, [1.1, 2.1]);
        // Small windows in the roof.
        for x in [-2., 2.] {
            s.block(SHINGLE, [x, -1.6, 1.2, 2.2], 6.4, 7.8);
            s.square_pane(PANE, Vec3::new(x, 6.7, -0.48), Vec2::Y, [0.8, 0.8]);
        }
    });
    if old {
        vines(s);
    } else {
        trellis(s);
        garden(s, kept);
        good_luck(s, Vec2::new(-15., 7.));
    }
}

/// Rows of vines on poles, half of them dead.
fn vines(s: &mut Site) {
    for i in 0..s.steps(6, 6, 3) {
        for j in 0..s.steps(12, 8, 5) {
            let p = Vec2::new(-16. + 2.9 * j as f32, 5. + 2.4 * i as f32);
            s.beam(OAK, point(p, 0.), point(p, 1.7), 0.06);
            if (i * 5 + j * 3) % 4 != 0 {
                s.post(LEAF, p, &[(0.2, 0.4), (0.5, 1.1), (0., 1.6)], 5);
            }
        }
    }
}

/// Laths all over the walls, with roses climbing them.
fn trellis(s: &mut Site) {
    if !s.near() {
        return;
    }
    for i in 0..=10 {
        let x = -5.8 + 1.16 * i as f32;
        s.square_pane(TRELLIS, Vec3::new(x, 0.9, 0.05), Vec2::Y, [0.09, 4.5]);
    }
    for y in [1.1, 3.1, 3.6, 5.3] {
        s.square_pane(TRELLIS, Vec3::new(0., y, 0.05), Vec2::Y, [11.8, 0.09]);
    }
    for (i, x) in [-5.6, -3., -1.2, 1.2, 3., 5.6].into_iter().enumerate() {
        let high = [4.4, 3., 5., 4.6, 2.6, 4.8][i];
        s.post(
            LEAF,
            Vec2::new(x, 0.3),
            &[(0.3, 0.), (0.36, 0.6 * high), (0., high)],
            5,
        );
        if s.full() {
            for k in 0..4 {
                let at = Vec3::new(x + 0.2 * (k % 2) as f32, 1. + 0.7 * k as f32, 0.7);
                s.medal([206, 96, 110], at, Vec2::Y, 0.13);
            }
        }
    }
}

fn garden(s: &mut Site, kept: bool) {
    s.block(SAND, [0., 9., 1.8, 18.], 0., LOW);
    // The white gate and the fence.
    for side in [-1., 1.] {
        s.block(WHITE, [side * 1.3, 18.2, 0.5, 0.5], 0., 2.4);
        s.strip(
            [88, 118, 66],
            [Vec2::new(side * 1.8, 18.2), Vec2::new(side * 19., 18.2)],
            [0., 1.3],
            0.7,
        );
    }
    for i in 0..s.steps(5, 5, 3) {
        s.square_pane(
            WHITE,
            Vec3::new(-0.8 + 0.4 * i as f32, 0.7, 18.2),
            Vec2::Y,
            [0.14, 1.1],
        );
    }
    for i in 0..3 {
        for side in [-1., 1.] {
            let at = [side * 7., 5.6 + 4. * i as f32, 9., 2.4];
            if kept {
                s.block([104, 138, 74], at, 0., LOW);
            } else {
                // Potatoes, strawberries and asparagus.
                s.block([116, 92, 70], at, 0., LOW);
                for x in bays(9., s.steps(8, 5, 0).max(1)) {
                    let p = Vec2::new(at[0] + x, at[1]);
                    s.post(LEAF, p, &[(0.5, LOW), (0.3, 1.05), (0., 1.15)], 5);
                }
            }
        }
    }
    for (i, (x, z)) in [(-12., -8.), (12., -9.), (15., 4.), (-17., 14.), (16., 13.)]
        .into_iter()
        .enumerate()
    {
        tree(
            s,
            Vec2::new(x, z),
            if kept { 11. } else { 5. } + (i % 2) as f32,
            i,
        );
    }
}

/// The Stone of Good Luck of 1777: a ball, which can roll, on a block, which can't.
fn good_luck(s: &mut Site, p: Vec2) {
    const GREY: Colour = [196, 188, 170];
    s.block(GREY, [p.x, p.y, 1.1, 1.1], 0., 1.3);
    let r = 0.42;
    let line: Vec<_> = (0..=6)
        .map(|i| {
            let a = PI * i as f32 / 6.;
            (r * a.sin(), 1.3 + r - r * a.cos())
        })
        .collect();
    s.post(GREY, p, &line, s.steps(14, 10, 6));
}
