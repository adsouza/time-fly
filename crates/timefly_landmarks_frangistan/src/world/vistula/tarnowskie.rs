//! The silver and lead mine at Tarnowskie Góry. A steam engine from Britain pumped it dry from January 1788, and
//! visitors have gone down since 1976. `+x` is east.
use super::*;

const WALL: Colour = [186, 120, 88];
const STEEL: Colour = [70, 92, 84];
const PALE_WALL: Colour = [226, 218, 200];
const HEAP: Colour = [164, 150, 126];
const RUST: Colour = [122, 70, 48];

pub(super) fn mine(s: &mut Site) {
    if s.phase == Some("works") {
        works(s);
    } else {
        visit(s);
    }
}

/// A tall engine house with a beam that nods, a chimney, heaps of stone, and winches under small roofs.
fn works(s: &mut Site) {
    s.block(SAND, [0., 0., 70., 56.], 0., LOW);
    s.with_finish(Finish::Brick, |s| {
        s.block(WALL, [0., 0., 9., 12.], 0., 13.);
        s.taper(TILES, [0., 0., 10., 13.], 13., 18., [0.3, 13.]);
        windows_round(s, [0., 0., 9., 12.], &[[1.6, 2.2], [7., 2.2]], [3.6, 1.2]);
        s.block(WALL, [-9., 0., 9., 9.], 0., 5.);
        s.ridged(TILES, [-9., 0., 9.8, 9.8], 5., 3.);
        s.post(WALL, Vec2::new(-12., 7.), &[(1.5, 0.), (1., 19.)], 10);
    });
    smoke(s, [120, 116, 112], Vec3::new(-12., 19., 7.), 12.);
    // The beam sticks out over the shaft and lifts the pump rods.
    s.beam(OAK, Vec3::new(1., 12.4, 0.), Vec3::new(10.4, 10.8, 0.), 0.9);
    s.rod(OAK, Vec3::new(10., 10.6, 0.), Vec3::new(10., LOW, 0.), 0.16);
    s.ring(OAK, Vec2::new(10., 0.), [1.6, 2.1], LOW, LOW + 0.9);
    for (x, z) in [(22., -14.), (-22., -16.), (24., 15.)] {
        winch(s, Vec2::new(x, z));
    }
    for (x, z, r) in [
        (28., 0., 5.),
        (14., 20., 4.4),
        (-26., 14., 6.),
        (4., -21., 4.),
    ] {
        s.post(
            HEAP,
            Vec2::new(x, z),
            &[(r, 0.), (0.6 * r, 0.4 * r), (0.2, 0.62 * r)],
            9,
        );
    }
}

fn winch(s: &mut Site, p: Vec2) {
    for (x, z) in [(-1.8, -1.8), (1.8, -1.8), (1.8, 1.8), (-1.8, 1.8)] {
        s.rod(
            OAK,
            point(p + Vec2::new(x, z), 0.),
            point(p + Vec2::new(x, z), 3.),
            0.14,
        );
    }
    s.steep(OAK, p, [3.4, 3., 5.6], 4);
    s.beam(
        OAK,
        point(p - Vec2::X * 1.8, 1.7),
        point(p + Vec2::X * 1.8, 1.7),
        0.36,
    );
    s.ring(OAK, p, [0.8, 1.2], LOW, LOW + 0.7);
}

/// The museum, the steel frame over the Angel Shaft, old engines, and a little train for visitors.
fn visit(s: &mut Site) {
    s.block(FLAGS, [0., 0., 84., 66.], 0., LOW);
    s.with_finish(Finish::Plaster, |s| {
        for (at, top) in [([-10., -9., 34., 14.], 6.4), ([-14., 7., 18., 18.], 4.6)] {
            s.block(PALE_WALL, at, 0., top);
            s.block(
                STEEL,
                [at[0], at[1], at[2] + 0.8, at[3] + 0.8],
                top - 0.2,
                top + 0.4,
            );
            windows_round(s, at, &[[1.4, 2.6]], [3.4, 2.4]);
        }
        s.block(PALE_WALL, [12., -4., 11., 11.], 0., 8.);
        s.ridged(TILES, [12., -4., 12., 12.], 8., 3.);
        windows_round(
            s,
            [12., -4., 11., 11.],
            &[[1.6, 3.], [5.6, 1.4]],
            [3.6, 1.4],
        );
    });
    frame(s, Vec2::new(12., -4.));
    for (x, z) in [(26., -20.), (31., -8.), (30., 4.)] {
        old_engine(s, Vec2::new(x, z));
    }
    let n = s.steps(28, 18, 10);
    let at = |k: usize, r: f32| {
        let v = Vec2::from_angle(TAU * k as f32 / n as f32);
        Vec2::new(16. + (17. + r) * v.x, 20. + (8. + r) * v.y)
    };
    for k in 0..n {
        for r in [-0.35, 0.35] {
            s.beam(
                RUST,
                point(at(k, r), LOW + 0.1),
                point(at(k + 1, r), LOW + 0.1),
                0.1,
            );
        }
    }
    for (i, x) in [10., 13.6, 17.2].into_iter().enumerate() {
        let c = [[176, 58, 44], [212, 168, 60], [66, 110, 84]][i];
        s.block(
            c,
            [x, 28., 3., 1.3],
            LOW + 0.5,
            LOW + if i == 0 { 1.9 } else { 1.1 },
        );
        s.block(DARK, [x, 28., 2.4, 0.9], LOW + 0.1, LOW + 0.5);
    }
    for (x, z) in [(-36., -26.), (-34., 24.), (36., 26.), (38., -26.)] {
        tree(s, Vec2::new(x, z), 9., 0);
    }
}

/// Four legs of steel, two slanted ones against the pull, and two wheels on top.
fn frame(s: &mut Site, p: Vec2) {
    let foot = |x: f32, z: f32, y: f32, k: f32| point(p + k * Vec2::new(x, z), y);
    for (x, z) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        s.beam(STEEL, foot(x, z, 8., 2.6), foot(x, z, 21., 1.7), 0.32);
    }
    for (i, y) in [11., 14., 17., 20.].into_iter().enumerate() {
        let k = 2.4 - 0.2 * i as f32;
        for (a, b) in [
            ((-1., -1.), (1., -1.)),
            ((1., -1.), (1., 1.)),
            ((1., 1.), (-1., 1.)),
            ((-1., 1.), (-1., -1.)),
        ] {
            s.beam(STEEL, foot(a.0, a.1, y, k), foot(b.0, b.1, y, k), 0.2);
            s.rod(
                STEEL,
                foot(a.0, a.1, y - 3., k + 0.2),
                foot(b.0, b.1, y, k),
                0.08,
            );
        }
    }
    for z in [-1., 1.] {
        let a = point(p + Vec2::new(-14., 2.4 * z), LOW);
        s.beam(STEEL, a, point(p + Vec2::new(-1.4, 1.4 * z), 20.6), 0.36);
        let c = p + Vec2::new(0., 0.7 * z);
        let n = s.steps(16, 12, 8);
        let on = |k: usize| {
            let a = TAU * k as f32 / n as f32;
            Vec3::new(c.x + 1.5 * a.cos(), 22.2 + 1.5 * a.sin(), c.y)
        };
        for k in 0..n {
            s.beam(DARK, on(k), on(k + 1), 0.18);
            if k % 4 == 0 {
                s.rod(DARK, Vec3::new(c.x, 22.2, c.y), on(k), 0.06);
            }
        }
    }
    s.block(STEEL, [p.x, p.y, 4.2, 4.2], 20.4, 20.8);
}

/// An engine on wheels with a tall chimney, put out to grass.
fn old_engine(s: &mut Site, p: Vec2) {
    let axle = |x: f32, r: f32, y: f32| Vec3::new(p.x + x, y, p.y + r);
    for i in 0..6 {
        let x = -2.4 + 0.8 * i as f32;
        s.beam(
            DARK,
            axle(x, 0., LOW + 2.),
            axle(x + 0.82, 0., LOW + 2.),
            1.4,
        );
    }
    s.post(
        DARK,
        p + Vec2::new(-2.2, 0.),
        &[(0.26, LOW + 2.4), (0.22, LOW + 4.8), (0.4, LOW + 5.1)],
        8,
    );
    s.block(
        [140, 48, 40],
        [p.x + 2.8, p.y, 1.6, 1.8],
        LOW + 0.8,
        LOW + 3.2,
    );
    let n = s.steps(14, 10, 8);
    for (x, r) in [(-1.8, 0.7), (1.8, 0.95)] {
        for z in [-1.1, 1.1] {
            for k in 0..n {
                let on = |k: usize| {
                    let a = TAU * k as f32 / n as f32;
                    axle(x + r * a.cos(), z, LOW + r + 0.05 + r * a.sin())
                };
                s.beam(RUST, on(k), on(k + 1), 0.14);
            }
        }
    }
}
