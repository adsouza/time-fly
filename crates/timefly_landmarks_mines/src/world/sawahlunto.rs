//! Sawahlunto's three silos, where the sorted coal waited for the train. `+x` runs along the
//! row, to the south-south-east.
use super::*;

const PATH: Colour = [188, 172, 144];

const HIGH: f32 = 40.;
const RADIUS: f32 = 6.9;

pub(super) fn silos(s: &mut Site) {
    let idle = s.phase == Some("now");
    let c = if idle {
        [176, 172, 160]
    } else {
        [204, 200, 188]
    };
    let stain: Colour = if idle {
        [112, 104, 94]
    } else {
        [150, 146, 136]
    };
    s.block(PATH, [0., 0., 58., 30.], 0., LOW);
    let n = s.steps(36, 20, 12);
    for x in [-17.4, 0., 17.4] {
        let p = Vec2::new(x, 0.);
        // The coal ran out of a funnel, between legs a wagon could stand under.
        for i in 0..8 {
            let q = p + radial(i, 8) * (RADIUS - 0.8);
            s.block(c, [q.x, q.y, 1.1, 1.1], 0.4, 6.4);
        }
        let shell = [
            (1.2, 4.4),
            (RADIUS, 6.4),
            (RADIUS, HIGH - 1.),
            (RADIUS + 0.35, HIGH - 1.),
            (RADIUS + 0.35, HIGH),
            (0., HIGH),
        ];
        s.post(c, p, &shell, n);
        for (i, y) in [14., 22., 30.].into_iter().enumerate() {
            if s.full() || i == 1 {
                s.post(
                    stain,
                    p,
                    &[(RADIUS + 0.06, y), (RADIUS + 0.06, y + 0.35)],
                    n,
                );
            }
        }
    }
    // A gallery on the roofs, fed by a sloping belt from the washing plant.
    let iron: Colour = if idle { [142, 88, 58] } else { [108, 112, 112] };
    s.block(iron, [0., 0., 42., 3.4], HIGH, HIGH + 3.6);
    s.gable(iron, [0., 0., 43., 4.4], HIGH + 3.6, 1.4);
    for i in 0..s.steps(12, 6, 0) {
        let x = -19. + 38. * i as f32 / 11.;
        for z in [-1.72, 1.72] {
            s.block(DARK, [x, z, 1.4, 0.1], HIGH + 1.4, HIGH + 2.6);
        }
    }
    let (a, b) = (
        Vec3::new(-20., HIGH + 1.8, 0.),
        Vec3::new(-28., HIGH - 3., 0.),
    );
    s.beam(iron, a, b, 1.3);
    s.block(iron, [-27.4, 0., 0.8, 0.8], 0.4, HIGH - 3.4);
    // Rails under the funnels.
    for z in [-0.6, 0.6] {
        s.block(DARK, [0., z, 57., 0.14], 0.5, 0.84);
    }
    if idle {
        for i in 0..s.steps(12, 8, 5) {
            let p = Vec2::new(-26. + 4.6 * i as f32, if i % 2 == 0 { 12. } else { -12. });
            s.tree(p, 0.4, 3. + 4. * spread(i));
        }
    } else {
        for x in [-22., -13., 9., 21.] {
            s.block(TIMBER, [x, 0., 7., 2.2], 1.3, 2.9);
            s.block(DARK, [x, 0., 6.6, 1.9], 2.9, 3.3);
            for w in [-2.4, 2.4] {
                s.block(DARK, [x + w, 0., 1., 1.6], 0.8, 1.4);
            }
        }
    }
}
