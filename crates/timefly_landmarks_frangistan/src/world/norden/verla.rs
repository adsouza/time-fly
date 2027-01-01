//! Verla, a mill that made cardboard out of trees by leaning them on a wet stone. It shut in 1964 and
//! nobody tidied up. `+x` is north-west, and the river's at `+z`.
use super::*;

const BRICK: Colour = [172, 88, 66];
const TRIM: Colour = [206, 146, 112];
const FOAM: Colour = [214, 226, 228];
const WATER: Colour = [84, 116, 130];

pub(super) fn mill(s: &mut Site) {
    let busy = s.phase == Some("busy");
    grinding(s);
    drying(s);
    owner(s);
    river(s);
    if busy {
        chimney_stack(s, true);
        logs(s);
        folk(
            s,
            &[(-4., -8.), (-5., -7.), (6., -9.), (20., -10.), (20., -2.)],
            0.62,
        );
    } else {
        chimney_stack(s, false);
        folk(
            s,
            &[(-4., -8.), (-5., -7.), (-3., -7.6), (6., -9.), (7., -8.4)],
            0.62,
        );
    }
    for (i, (x, z)) in [
        (-50., -28.),
        (-52., -8.),
        (34., -34.),
        (44., -8.),
        (-46., -52.),
        (10., -56.),
        (30., -58.),
    ]
    .into_iter()
    .enumerate()
    {
        if i % 2 == 0 {
            pine(s, Vec2::new(x, z), 17. + (i % 3) as f32, i);
        } else {
            tree(s, Vec2::new(x, z), 14., i);
        }
    }
}

/// The mill with its stepped gables and a tower, dressed up as a small castle.
fn grinding(s: &mut Site) {
    let c = [0., 8., 34., 14.];
    s.block(STONE, [0., 8., 34.6, 14.6], 0., 2.);
    s.block(BRICK, c, 1.9, 10.);
    s.ridged(SHAKES, [0., 8., 33.4, 15.], 10., 5.4);
    for e in [-1., 1.] {
        crown(s, Vec2::new(17. * e, 8.), Vec2::new(e, 0.), 7., [10., 16.6]);
    }
    crown(s, Vec2::new(-6., 1.), Vec2::NEG_Y, 4., [10., 15.4]);
    s.gabled(SHAKES, [-6., 4., 8., 6.4], [10., 14.6]);
    glaze(s, Some(TRIM), c, &[2.8, 6.6], [1.5, 2.3, 3.6]);
    s.block(TRIM, [0., 8., 34.3, 14.3], 5.7, 6.);
    s.square_pane(OAK, Vec3::new(-6., 0.8, 0.94), Vec2::NEG_Y, [2., 3.]);
    // A round-topped tower at the corner.
    let p = Vec2::new(12., 0.6);
    s.block(BRICK, [p.x, p.y, 5.4, 5.4], 0., 16.);
    s.block(TRIM, [p.x, p.y, 6., 6.], 15.4, 16.);
    for v in SIDES {
        s.light(PANE, point(p + 2.7 * v, 11.4), v, [1.6, 3.], false);
    }
    for a in [-1., 1.] {
        for b in [-1., 1.] {
            s.block(BRICK, [p.x + 2.4 * a, p.y + 2.4 * b, 1., 1.], 15.9, 17.6);
        }
    }
    s.hipped(SHAKES, [p.x, p.y, 4.6, 4.6], [16., 19.4]);
}

/// A gable of brick that goes up in steps.
fn crown(s: &mut Site, p: Vec2, out: Vec2, half: f32, [lo, hi]: [f32; 2]) {
    s.placed(p, facing(out), |s| {
        let n = 5;
        let rise = (hi - lo) / n as f32;
        for i in 0..n {
            let w = 2. * half * (1. - 0.88 * i as f32 / n as f32);
            let y = lo + rise * i as f32;
            s.block(BRICK, [0., -0.3, w, 0.8], y - 0.1, y + rise);
            for e in [-1., 1.] {
                s.block(
                    TRIM,
                    [e * (0.5 * w - 0.4), -0.3, 0.9, 1.],
                    y + rise - 0.05,
                    y + rise + 0.2,
                );
            }
        }
        s.light(
            TRIM,
            Vec3::new(0., lo + 0.9, 0.12),
            Vec2::Y,
            [1.9, 2.6],
            false,
        );
        s.light(
            PANE,
            Vec3::new(0., lo + 1.1, 0.16),
            Vec2::Y,
            [1.4, 2.2],
            false,
        );
    });
}

/// The house where the cardboard hung up to dry, four floors of it, like washing.
fn drying(s: &mut Site) {
    let [x, z] = [-20., -36.];
    let c = [x, z, 18., 26.];
    s.block(BRICK, c, 0., 15.);
    s.block(TRIM, [x, z, 18.6, 26.6], 14.6, 15.3);
    s.ridged(SHAKES, [x, z, 19., 27.], 15.2, 5.2);
    s.gabled(BRICK, c, [15., 19.8]);
    glaze(s, Some(TRIM), c, &[1.6, 5.1, 8.6, 12.], [1.2, 2., 2.8]);
    s.square_pane(OAK, Vec3::new(x, 0.6, z + 13.04), Vec2::Y, [2.4, 3.]);
}

/// The stack that took the smoke away from the stoves.
fn chimney_stack(s: &mut Site, smoke: bool) {
    let p = Vec2::new(-4., -30.);
    s.block(BRICK, [p.x, p.y, 3., 3.], 0., 5.);
    s.post(
        BRICK,
        p,
        &[(1.3, 4.9), (0.9, 26.), (1.1, 26.2), (1.1, 27.), (0., 27.)],
        s.steps(10, 8, 6),
    );
    if smoke {
        for i in 0..4 {
            let q = p + Vec2::new(0.8 * i as f32, 0.3 * i as f32);
            let [y, r] = [28. + 1.8 * i as f32, 1. + 0.4 * i as f32];
            s.post([186, 186, 184], q, &[(0., y - r), (r, y), (0., y + r)], 7);
        }
    }
}

/// The boss's house, all carved wood, with a park behind it.
fn owner(s: &mut Site) {
    let cream = [226, 210, 170];
    let [x, z] = [62., -26.];
    let c = [x, z, 14., 24.];
    s.block(STONE, [x, z, 14.4, 24.4], 0., 1.);
    s.block(cream, c, 0.9, 8.);
    s.gabled(cream, c, [7.95, 12.4]);
    s.ridged(TILES, [x, z, 15.4, 25.2], 8., 4.8);
    glaze(s, Some(WHITE), c, &[2., 5.2], [1.1, 1.9, 3.2]);
    s.block(cream, [x - 7.4, z + 4., 5., 6.], 0.9, 11.);
    s.taper(TILES, [x - 7.4, z + 4., 6., 7.], 11., 16., [0.2, 0.2]);
    s.block(WHITE, [x - 8., z - 4., 3., 8.], 4., 4.3);
    for dz in [-7.4, -4., -0.6] {
        s.block(WHITE, [x - 9.2, z + dz, 0.24, 0.24], 0.5, 6.8);
    }
}

/// The rapids that turned the stones, and a dam.
fn river(s: &mut Site) {
    s.block(WATER, [6., 24., 90., 16.], 0., 0.66);
    s.block(STONE, [16., 24., 2., 17.], 0., 3.);
    for i in 0..s.steps(14, 9, 5) {
        let p = Vec2::new(19. + 1.9 * i as f32, 18. + ((i * 5) % 12) as f32);
        s.boulder(STONE, p, 0.3, 0.8 + 0.2 * (i % 3) as f32);
        s.block(FOAM, [p.x + 1., p.y, 2.2, 1.1], 0.4, 0.9);
    }
    s.block(FOAM, [17.6, 24., 1.4, 15.], 0.4, 2.4);
    for z in [15.6, 32.4] {
        s.block(STONE, [6., z, 91., 1.2], 0., 1.);
    }
    // The power house, which does all the work now.
    let c = [-30., 40., 18., 13.];
    s.block(BRICK, c, 0., 8.);
    s.block(TRIM, [-30., 40., 18.6, 13.6], 7.7, 8.2);
    s.hipped(SHAKES, [-30., 40., 18., 13.], [8.2, 11.4]);
    glaze(s, Some(TRIM), c, &[1.6], [2., 4.4, 3.8]);
}

/// Logs waiting to be leaned on a stone.
fn logs(s: &mut Site) {
    for i in 0..3 {
        for k in 0..(4 - i) {
            let z = -8. + 1.1 * k as f32 + 0.55 * i as f32;
            let y = 1. + 0.95 * i as f32;
            s.beam(LOG, Vec3::new(24., y, z), Vec3::new(32., y, z), 0.5);
        }
    }
}
