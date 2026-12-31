//! The Bailong Elevator. Three glass boxes that go up a cliff in about a minute and a half, half of it in the
//! dark. `+z` is away from the cliff.
use super::*;

const SAND: Colour = [172, 142, 116];
const STEEL: Colour = [206, 208, 206];
const TOP: f32 = 326.;
/// Where the lifts come out of the rock.
const OUT: f32 = 154.;

pub(super) fn elevator(s: &mut Site) {
    let phase = s.phase.unwrap_or("lift");
    // The cliff, which is really a lot of pillars that haven't come apart yet.
    let n = s.steps(11, 9, 7);
    for i in 0..n {
        let x = -190. + 380. * i as f32 / (n - 1) as f32;
        let z = -62. - 12. * odd(i + 5);
        if x.abs() < 24. {
            continue;
        }
        tower(
            s,
            tone(SAND, 8 * (i as i32 % 2) - 4),
            Vec2::new(x, z),
            [30., 44.],
            TOP - 14. + 18. * odd(i),
            0.86,
            31 * i,
        );
    }
    s.block(tone(SAND, 4), [0., -64., 56., 78.], -3., TOP - 1.);
    s.block(LEAF, [0., -68., 56., 70.], TOP - 1.2, TOP);
    // The face the lift's on, in slabs. In the middle they only go up to where it comes out.
    let slabs = s.steps(12, 9, 6);
    for i in 0..slabs {
        let w = 56. / slabs as f32;
        let x = w * (i as f32 + 0.5) - 28.;
        let top = if x.abs() < 13. && phase == "lift" {
            OUT - 12. - 14. * odd(i + 60)
        } else {
            TOP - 3. - 26. * odd(i + 60)
        };
        s.taper(
            tone(SAND, 9 * (i as i32 % 3) - 12),
            [x, -25., w + 0.6, 5. + 9. * odd(i + 80)],
            -3.,
            top,
            [w - 0.4, 3.],
        );
    }
    // The ones that have.
    for (i, (x, z, r, h)) in [
        (-150., 60., 17., 214.),
        (-104., 96., 13., 178.),
        (-62., 40., 14., 246.),
        (92., 62., 16., 262.),
        (138., 24., 18., 236.),
        (146., 98., 12., 152.),
        (60., 118., 11., 128.),
    ]
    .into_iter()
    .enumerate()
    {
        tower(
            s,
            tone(SAND, 6 * (i as i32 % 3) - 6),
            Vec2::new(x, z),
            [r, 0.9 * r],
            h,
            0.8,
            17 * i + 400,
        );
    }
    for i in 0..s.steps(50, 26, 10) {
        let p = Vec2::new(-180. + 360. * odd(i + 40), -10. + 140. * odd(i + 140));
        if p.x.abs() < 18. {
            continue;
        }
        s.tree(p, -0.5, 13. + 9. * odd(i + 240));
    }
    if phase == "lift" {
        shaft(s);
    }
}

fn shaft(s: &mut Site) {
    let front = -25.;
    // The way in at the bottom, and a hall to stand in a line in.
    s.block([196, 190, 178], [0., -12., 34., 26.], 0., 7.);
    s.block(GREY_TILE, [0., -12., 37., 29.], 6.9, 8.);
    for x in [-9., 0., 9.] {
        s.block(SHADE, [x, 1., 4., 0.12], 0.7, 5.3);
    }
    let all: Vec<(f32, f32)> = (0..12)
        .map(|i| (-9. + 1.7 * i as f32, 4. + 2.4 * odd(i)))
        .collect();
    s.block([188, 182, 170], [0., 6., 30., 10.], 0.1, LOW);
    folk(s, &all, LOW);
    for (i, x) in [-8., 0., 8.].into_iter().enumerate() {
        // Rails and rungs, from where they come out up to the top.
        for (dx, dz) in [(-2.6, 0.), (2.6, 0.), (-2.6, 5.), (2.6, 5.)] {
            s.beam(
                STEEL,
                Vec3::new(x + dx, OUT - 3., front + dz),
                Vec3::new(x + dx, TOP + 4., front + dz),
                0.35,
            );
        }
        let m = s.steps(24, 14, 6);
        for k in 0..=m {
            let y = OUT + (TOP - OUT) * k as f32 / m as f32;
            for dz in [0., 5.] {
                s.beam(
                    STEEL,
                    Vec3::new(x - 2.6, y, front + dz),
                    Vec3::new(x + 2.6, y, front + dz),
                    0.22,
                );
            }
            if s.full() && k < m {
                let up = (TOP - OUT) / m as f32;
                let s2 = if k.is_multiple_of(2) { 1. } else { -1. };
                s.beam(
                    STEEL,
                    Vec3::new(x - 2.6 * s2, y, front + 5.),
                    Vec3::new(x + 2.6 * s2, y + up, front + 5.),
                    0.14,
                );
            }
        }
        // One's going up, one's going down, and one's nearly there.
        let y = [196., 286., 238.][i];
        s.block([122, 168, 178], [x, front + 5.4, 4.4, 3.6], y, y + 5.6);
        s.block([232, 230, 224], [x, front + 5.4, 4.7, 3.9], y + 2.6, y + 3.);
        s.block([196, 66, 56], [x, front + 5.4, 4.7, 3.9], y - 0.4, y);
    }
    s.block(SHADE, [0., front - 0.1, 24., 1.], OUT - 7., OUT);
    s.block(
        [212, 206, 192],
        [0., front + 1., 27., 11.],
        TOP - 0.5,
        TOP + 1.,
    );
    s.block(
        [196, 190, 178],
        [0., front - 9., 27., 12.],
        TOP - 0.5,
        TOP + 6.,
    );
    s.swept_roof(
        GREY_TILE,
        Vec2::new(0., front - 9.),
        Vec2::new(16., 8.),
        10.,
        [TOP + 6., 4.],
    );
    folk(
        s,
        &[
            (-12., front + 5.),
            (-4.5, front + 5.6),
            (4.4, front + 5.4),
            (12., front + 5.),
        ],
        TOP + 1.,
    );
}
