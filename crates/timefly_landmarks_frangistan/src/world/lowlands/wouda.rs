//! The Wouda pumping station: the largest one still run by steam. When the sea and the rain are both too
//! high for Friesland the boilers are lit again, and it throws four million litres a minute over the
//! dike. `+x` runs along the hall away from the boilers; `+z` is the lake.
use super::*;

const BAND: Colour = [206, 196, 172];
const PANE: Colour = [84, 98, 108];
const ROOF: Colour = [84, 86, 92];
const WATER: Colour = [82, 104, 104];

pub(super) fn station(s: &mut Site) {
    s.block(TURF, [0., 0., 112., 62.], 0., 0.62);
    s.with_finish(Finish::Glass, |s| {
        s.block(WATER, [10., 23., 74., 15.], 0., 0.8);
        s.block(WATER, [10., -23., 74., 15.], 0., 0.74);
    });
    for z in [15., -15., 30.7, -30.7] {
        s.block(FLAGS, [10., z, 76., 1.], 0., 1.5);
    }
    // The hall of the engines: pillars of brick with a tall window in each gap.
    hall(s, [12., 0., 62., 15.6], [13., 19.], 9);
    // The boiler house stands crosswise.
    s.placed(Vec2::new(-28., -10.), 0.5 * PI, |s| {
        hall(s, [0., 0., 32., 17.], [11., 17.], 5);
    });
    chimney(s, Vec2::new(-43.5, -8.));
    // Eight pipes, two for each engine, go out under the hall to the lake.
    if s.near() {
        for i in 0..8 {
            let x = -14. + 7.4 * i as f32;
            s.light(DARK, Vec3::new(x, 1.5, 15.6), Vec2::Y, [2.4, 1.6], true);
            s.post(
                STEEL,
                Vec2::new(x, 11.6),
                &[(0.9, 0.6), (0.9, 2.2)],
                s.steps(10, 8, 6),
            );
        }
    }
    s.block(BRICK, [-44., 22., 11., 8.], 0., 4.);
    s.gabled(ROOF, [-44., 22., 11.6, 8.6], [4., 6.8]);
}
const STEEL: Colour = [96, 110, 104];

fn hall(s: &mut Site, [x, z, l, w]: [f32; 4], [eaves, ridge]: [f32; 2], bays: usize) {
    s.with_finish(Finish::Stone, |s| {
        s.block(BAND, [x, z, l + 0.8, w + 0.8], 0., 1.2);
        s.block(BRICK, [x, z, l, w], 1.2, eaves);
        s.block(BAND, [x, z, l + 0.9, w + 0.9], eaves - 0.5, eaves);
    });
    s.taper(
        ROOF,
        [x, z, l + 1.6, w + 1.6],
        eaves,
        ridge - 1.4,
        [l - 1., 4.6],
    );
    // A long lantern along the ridge lets the steam out.
    s.with_finish(Finish::Glass, |s| {
        s.block(PANE, [x, z, l - 6., 3.6], ridge - 1.5, ridge - 0.4);
    });
    s.taper(
        ROOF,
        [x, z, l - 5., 4.6],
        ridge - 0.4,
        ridge + 0.5,
        [l - 6., 0.2],
    );
    let step = l / bays as f32;
    for i in 0..bays {
        let u = x + step * (i as f32 + 0.5 - 0.5 * bays as f32);
        for side in [-1., 1.] {
            let at = Vec3::new(u, 2.4, z + side * 0.5 * w);
            tracery(s, BAND, at, Vec2::new(0., side), [0.52 * step, eaves - 4.6]);
            s.block(
                BRICK_DARK,
                [u + 0.5 * step, z + side * 0.5 * w, 1.1, 1.],
                0.,
                eaves - 0.6,
            );
        }
    }
    for side in [-1., 1.] {
        for k in [-0.26, 0.26] {
            let at = Vec3::new(x + side * 0.5 * l, 2.4, z + k * w);
            tracery(s, BAND, at, Vec2::new(side, 0.), [0.24 * w, eaves - 4.6]);
        }
    }
}

fn chimney(s: &mut Site, p: Vec2) {
    let n = s.steps(16, 10, 6);
    s.block(BRICK, [p.x, p.y, 6.4, 6.4], 0., 6.);
    s.post(BRICK, p, &[(2.7, 6.), (1.7, 58.)], n);
    s.post(BAND, p, &[(2., 57.), (2.1, 60.)], n);
    s.post(DARK, p, &[(1.5, 60.), (1.4, 60.2)], n);
}
