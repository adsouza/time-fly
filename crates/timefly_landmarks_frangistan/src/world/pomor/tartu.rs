//! The Old Observatory of Tartu, on a hill: a white house like a cross with a round tower on its middle,
//! where Struve began to measure how big the Earth is. `+x` is east, `+z` south.
use super::*;

const TIN: Colour = [198, 204, 208];
const PLASTER: Colour = [240, 236, 224];

pub(super) fn observatory(s: &mut Site) {
    let first = s.phase == Some("first");
    s.block(GRASS, [0., 0., 58., 46.], 0., 0.62);
    s.block(EARTH, [0., 16., 58., 3.], 0., LOW);
    // Two low wings, and the tall middle.
    for x in [-10., 10.] {
        s.block(PLASTER, [x, 0., 12., 9.6], 0., 5.4);
        s.taper(TIN, [x, 0., 12.8, 10.4], 5.3, 8., [8., 0.4]);
        for v in [Vec2::Y, Vec2::NEG_Y] {
            for t in [-3.2, 0., 3.2] {
                s.square_pane(
                    PANE,
                    point(Vec2::new(x + t, 0.) + 4.8 * v, 1.6),
                    v,
                    [1.3, 2.6],
                );
            }
        }
        // The slot in the roof through which one telescope looks straight up and down the map.
        s.block(DARK, [x, 0., 0.7, 10.5], 5.2, 5.6);
        let v = Vec2::new(x.signum(), 0.);
        s.square_pane(PANE, point(Vec2::new(x, 0.) + 6. * v, 1.6), v, [1.4, 2.6]);
    }
    s.block(PLASTER, [0., 0., 9., 16.4], 0., 7.6);
    s.gabled(TIN, [0., 0., 9.8, 17.2], [7.5, 10.4]);
    s.stairs([0., 9.4, 5., 2.6], 0., 1.2);
    s.square_pane(OAK, Vec3::new(0., 1.2, 8.22), Vec2::Y, [1.8, 3.]);
    for x in [-2.8, 2.8] {
        s.square_pane(PANE, Vec3::new(x, 1.8, 8.22), Vec2::Y, [1.2, 2.6]);
    }
    let k = s.steps(20, 14, 10);
    let p = Vec2::ZERO;
    s.post(
        PLASTER,
        p,
        &[(4.2, 7.), (4.2, 14.4), (4.6, 14.6), (4.6, 15.), (0., 15.)],
        k,
    );
    for i in 0..8 {
        let v = Vec2::from_angle(std::f32::consts::FRAC_PI_4 * (i as f32 + 0.5));
        s.light(DARK, point(4.16 * v, 11.), v, [1., 2.4], false);
    }
    if first {
        s.post(TIN, p, &[(4.4, 14.9), (3., 16.2), (0., 17.2)], k);
    } else {
        // The turning top that was put on for the biggest telescope in the world.
        s.post(
            TIN,
            p,
            &[
                (3.9, 14.9),
                (3.9, 17.6),
                (4.2, 17.7),
                (3.2, 19.4),
                (0., 20.4),
            ],
            k,
        );
        s.block(DARK, [0., 2.2, 0.9, 3.6], 17.8, 19.);
        s.rod(OAK, Vec3::new(0., 17.4, 1.), Vec3::new(0., 20.6, 4.6), 0.34);
        for i in 0..k {
            let v = Vec2::from_angle(std::f32::consts::TAU * i as f32 / k as f32);
            s.beam(DARK, point(4.5 * v, 14.9), point(4.5 * v, 16.), 0.1);
        }
        // The stone with the arc's first point.
        s.block(STONE, [-6., 12., 1.6, 1.], 0., 2.);
        s.block(GOLD, [-6., 12.54, 1., 0.08], 1., 1.5);
    }
    for (i, p) in [
        (-24., -16.),
        (-20., 12.),
        (22., -16.),
        (24., 10.),
        (6., -19.),
        (-8., -18.),
    ]
    .into_iter()
    .enumerate()
    {
        tree(s, Vec2::from(p), 8. + (i % 3) as f32, i);
    }
    s.figure([64, 72, 96], Vec2::new(4., 14.), LOW, 1.75);
}
