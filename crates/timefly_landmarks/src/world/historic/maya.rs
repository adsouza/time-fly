use super::*;

/// Pyramid of the Magician (Uxmal).
pub(super) fn uxmal_magician(s: &mut Site) {
    let early = s.phase == Some("early");
    let ruin = s.phase == Some("ruin");
    let n = if early { 4 } else { 9 };
    let stone = if matches!(s.phase, Some("early" | "puuc")) {
        [190, 99, 70]
    } else {
        PALE
    };
    s.with_finish(Finish::Stone, |s| {
        for i in 0..n {
            let a = i as f32;
            let r = if early { 22. } else { 34. } - a * 2.6;
            let sides = s.steps(40, 24, 12);
            let ring: Vec<_> = (0..sides)
                .map(|j| radial(j, sides) * Vec2::new(r, 0.72 * r))
                .collect();
            s.polygon(stone, &ring, a * 3., a * 3. + 3.);
            for j in 0..3 {
                let b = j as f32;
                for sign in [-1., 1.] {
                    s.block(
                        PALE,
                        [0., sign * (0.72 * r + 3. - b * 0.64), 9., 6.5],
                        3. * a,
                        3. * a + b + 1.,
                    );
                }
            }
        }
        let h = if early {
            16.
        } else if ruin {
            32.
        } else {
            35.
        };
        s.block(stone, [0., 0., 19., 9.], n as f32 * 3., h);
        s.block(SHADE, [0., -4.5, 3., 0.5], n as f32 * 3., h - 1.);
    });
}

/// Governor’s Palace (Uxmal).
pub(super) fn uxmal_governor(s: &mut Site) {
    let abandoned = s.phase == Some("stone");
    s.with_finish(Finish::Stone, |s| {
        s.taper(STONE, [0., 0., 146., 74.], 0., 11., [126., 52.]);
        for (x, l) in [(-40., 18.), (0., 55.), (40., 18.)] {
            s.block(PALE, [x, 0., l, 12.], 11., 16.);
            s.block(
                SAND,
                [x, 0., l + 1., 13.],
                16.,
                if abandoned { 19. } else { 20. },
            );
            let bays = if x == 0. { 9 } else { 3 };
            for i in 0..bays {
                let u = x + (i as f32 + 0.5) * l / bays as f32 - l * 0.5;
                s.block(SHADE, [u, 6., 2.5, 0.4], 11., 15.);
                if s.near() {
                    s.block(STONE, [u, 6.6, 3.2, 0.6], 16.5, 18.5);
                }
            }
        }
    });
}
