//! The brick stations, the gas turbines, the geothermal plants and the powerhouses.

use super::*;

/// A station of before the war: two brick halls side by side, tall round-headed windows along the
/// turbines' and a row of chimneys over the boilers'.
pub(super) fn brick(w: &mut Works) {
    w.m.set_finish(Finish::Brick);
    let half = w.half;
    let big = (w.p.mw / 150.).clamp(0.2, 1.);
    let (low, high) = (13. + 9. * big, 19. + 15. * big);
    let split = -0.05 * half.y;
    let (front, back) = (-half.y, half.y);
    w.hall(
        Vec2::new(-half.x, front),
        Vec2::new(half.x, split),
        low,
        BRICK,
    );
    w.hall(
        Vec2::new(-0.94 * half.x, split),
        Vec2::new(0.94 * half.x, back),
        high,
        BRICK_DARK,
    );
    let bays = (2. * half.x / 9.).round().max(3.) as usize;
    let sign = (0.5 * low).min(0.5 * half.x);
    tall_windows(w, [-half.x, half.x], front, [2.5, 0.72 * low], (bays, sign));
    // The name of its owner stands over the door, and at either end.
    w.piece(
        Vec3::new(-0.75 * sign, 0., front - 0.5),
        Vec3::new(0.75 * sign, low + 0.45 * sign, front + 2.5),
        BRICK,
    );
    w.logo(
        Vec2::new(0., front - 0.5),
        Vec2::NEG_Y,
        low - 0.1 * sign,
        sign,
    );
    for side in [-1., 1.] {
        let at = Vec2::new(side * 0.94 * half.x, (split + back) / 2.);
        w.logo(at, Vec2::X * side, 0.66 * high, sign);
    }
    let chimneys = w.units().clamp(1, 4).max(if half.x > 40. { 2 } else { 1 });
    let tall = high + 26. + 30. * big;
    for k in 0..chimneys {
        let x = 1.5 * half.x * ((k as f32 + 0.5) / chimneys as f32 - 0.5);
        let at = Vec2::new(x, 0.55 * half.y);
        w.chimney(at, tall, 2.4 + 1.4 * big, BRICK, false);
        w.m.plumes.push(Plume {
            foot: Vec3::new(x, YARD_M + tall, at.y),
            width_m: 4.,
            height_m: 110.,
            thick: 0.5,
        });
    }
}

/// Windows with round heads in `bays` along a wall, less those behind the sign in the middle.
fn tall_windows(w: &mut Works, x: [f32; 2], z: f32, y: [f32; 2], (bays, sign): (usize, f32)) {
    if !w.near() {
        return;
    }
    let bay = (x[1] - x[0]) / bays as f32;
    let arc = resolution(w.lod, 6, 2, 1);
    let b = w.m.finished_part(Finish::Matte, GLAZING);
    for k in 0..bays {
        let at = x[0] + bay * (k as f32 + 0.5);
        if at.abs() < 0.75 * sign + 0.3 * bay {
            continue;
        }
        let r = 0.28 * bay;
        let spring = YARD_M + y[1] - r;
        let mut ring = vec![
            Vec3::new(at - r, YARD_M + y[0], z - 0.1),
            Vec3::new(at + r, YARD_M + y[0], z - 0.1),
        ];
        ring.extend((0..=arc).map(|i| {
            let (s, c) = (2. * FRAC_PI_2 * i as f32 / arc as f32).sin_cos();
            Vec3::new(at + r * c, spring + r * s, z - 0.1)
        }));
        face(b, &ring, Vec3::NEG_Z);
    }
}

/// Gas turbines, each with its boiler and chimney, behind the hall of the steam turbine they share.
pub(super) fn combined_cycle(w: &mut Works) {
    let (half, units) = (w.half, w.units());
    let deep = 2. * half.y;
    let z = |t: f32| -half.y + deep * t;
    let bay = 2. * half.x / units as f32;
    let high = (17. + 9. * w.big()).min(0.3 * deep);
    w.hall(
        Vec2::new(-half.x, z(0.)),
        Vec2::new(half.x, z(0.24)),
        high,
        w.clad,
    );
    w.logos(Vec2::new(-half.x, z(0.)), Vec2::new(half.x, z(0.24)), high);
    let wide = (0.3 * bay).min(13.);
    for k in 0..units {
        let x = -half.x + bay * (k as f32 + 0.5);
        // The air comes in over the turbine, and the boiler stands behind it.
        w.hall(
            Vec2::new(x - 0.8 * wide, z(0.24)),
            Vec2::new(x + 0.8 * wide, z(0.44)),
            0.6 * high,
            STEEL,
        );
        w.piece(
            Vec3::new(x - wide, 0.6 * high, z(0.27)),
            Vec3::new(x + wide, 1.25 * high, z(0.36)),
            SILVER,
        );
        let boiler = 1.3 * high;
        w.hall(
            Vec2::new(x - wide, z(0.46)),
            Vec2::new(x + wide, z(0.68)),
            boiler,
            STEEL,
        );
        if w.near() {
            for t in [0.49, 0.56, 0.63] {
                let drum = w.m.part(SILVER);
                wire(
                    drum,
                    Vec3::new(x - 0.9 * wide, YARD_M + boiler + 1.4, z(t)),
                    Vec3::new(x + 0.9 * wide, YARD_M + boiler + 1.4, z(t)),
                    1.3,
                );
            }
        }
        w.logo(
            Vec2::new(x + wide, z(0.57)),
            Vec2::X,
            0.62 * boiler,
            0.16 * deep,
        );
        w.chimney(Vec2::new(x, z(0.74)), 2.3 * high + 8., 3.3, SILVER, false);
    }
    let fits = (2. * half.x / 13.) as usize;
    let cells = (2 * units + 1)
        .max(usize::from(w.p.cells))
        .min(fits)
        .min(12);
    if deep > 100. && cells > 0 && w.p.towers_m.is_empty() {
        w.cells(Vec2::new(-6.5 * cells as f32, half.y - 14.), Vec2::X, cells);
    }
}

/// Gas turbines or engines in a row, with a short chimney each.
pub(super) fn gas_turbines(w: &mut Works) {
    let (half, units) = (w.half, w.units());
    let bay = 2. * half.x / units as f32;
    let deep = 2. * half.y;
    let z = |t: f32| -half.y + deep * t;
    let wide = (0.3 * bay).min(6.);
    for k in 0..units {
        let x = -half.x + bay * (k as f32 + 0.5);
        w.hall(
            Vec2::new(x - wide, z(0.12)),
            Vec2::new(x + wide, z(0.66)),
            8.,
            w.clad,
        );
        w.piece(
            Vec3::new(x - 1.15 * wide, 8., z(0.12)),
            Vec3::new(x + 1.15 * wide, 15., z(0.32)),
            SILVER,
        );
        w.logo(Vec2::new(x, z(0.12)), Vec2::NEG_Y, 11.5, 6.);
        w.logo(Vec2::new(x + 1.15 * wide, z(0.22)), Vec2::X, 11.5, 6.);
        w.chimney(Vec2::new(x, z(0.76)), 24., 2.6, SILVER, false);
    }
    w.hall(
        Vec2::new(-half.x, z(0.9)),
        Vec2::new(-half.x + 0.5 * half.x, z(1.)),
        5.,
        CONCRETE,
    );
}

/// A geothermal plant: a low hall, the separators, and bright pipes from the wells.
pub(super) fn geothermal(w: &mut Works) {
    let half = w.half;
    let z = |t: f32| -half.y + 2. * half.y * t;
    let hall = (
        Vec2::new(-0.7 * half.x, z(0.)),
        Vec2::new(0.7 * half.x, z(0.35)),
    );
    w.hall(hall.0, hall.1, 15., w.clad);
    w.windows([-0.6 * half.x, 0.6 * half.x], z(0.35), [8., 12.], 8);
    w.logos(hall.0, hall.1, 15.);
    let n = (2. * half.x / 22.).clamp(2., 6.) as usize;
    for k in 0..n {
        let x = -0.8 * half.x + 1.6 * half.x * (k as f32 + 0.5) / n as f32;
        w.tank(Vec2::new(x, z(0.47)), 1.8, 11., SILVER);
        w.m.plumes.push(Plume {
            foot: Vec3::new(x, YARD_M + 11., z(0.47)),
            width_m: 3.,
            height_m: 60.,
            thick: 0.5,
        });
        if w.near() {
            pipe(w, x, [z(0.5), z(0.98)]);
        }
    }
    let cells = (2 * w.units())
        .max(usize::from(w.p.cells))
        .min((2. * half.x / 13.) as usize);
    if half.y > 38. {
        w.cells(Vec2::new(-6.5 * cells as f32, z(0.68)), Vec2::X, cells);
    }
}

/// A pipe from a well, with the square loops that take up its growth in the heat.
fn pipe(w: &mut Works, x: f32, [from, to]: [f32; 2]) {
    let y = YARD_M + 1.6;
    let run = (to - from) / 4.;
    let b = w.m.part(SILVER);
    let mut at = Vec3::new(x, y, from);
    for k in 0..4_u8 {
        let aside = if k % 2 == 0 {
            Vec3::X * 2.5
        } else {
            Vec3::NEG_X * 2.5
        };
        for step in [Vec3::Z * run, aside] {
            wire(b, at, at + step, 0.5);
            at += step;
        }
    }
}

/// A powerhouse: a long low hall of concrete with tall windows over the water, the arches the water
/// leaves by, and the crane that lifts the gates.
pub(super) fn hydro(w: &mut Works) {
    let half = w.half;
    let high = (0.5 * half.y + 10.).clamp(12., 26.);
    let (lo, hi) = (
        Vec2::new(-half.x, -0.55 * half.y),
        Vec2::new(half.x, half.y),
    );
    w.hall(lo, hi, high, CONCRETE);
    // The deck over the outlets.
    w.hall(
        Vec2::new(-half.x, -half.y),
        Vec2::new(half.x, lo.y),
        2.5,
        CONCRETE_DARK,
    );
    let bays = (2. * half.x / 14.).round().max(2.) as usize;
    let sign = 0.5 * high;
    for x in [[-half.x + 2., -0.7 * sign], [0.7 * sign, half.x - 2.]] {
        w.windows(x, lo.y, [0.3 * high, 0.85 * high], bays.div_ceil(2));
    }
    w.logo(Vec2::new(0., lo.y), Vec2::NEG_Y, 0.6 * high, sign);
    w.logo(Vec2::new(0., hi.y), Vec2::Y, 0.6 * high, sign);
    for side in [-1., 1.] {
        let middle = (lo.y + hi.y) / 2.;
        w.logo(
            Vec2::new(side * half.x, middle),
            Vec2::X * side,
            0.6 * high,
            sign.min(half.y),
        );
    }
    if !w.near() {
        return;
    }
    let wide = 2. * half.x / bays as f32;
    for k in 0..bays {
        let x = -half.x + wide * (k as f32 + 0.5);
        let b = w.m.part(GLAZING);
        block(
            b,
            Vec3::new(x - 0.32 * wide, YARD_M - FOOTING_M, -half.y - 0.15),
            Vec3::new(x + 0.32 * wide, YARD_M - 0.5, -half.y + 0.15),
        );
    }
    // The gantry crane stands on the deck, somewhere along it.
    let x = half.x * (1.4 * w.chance(3) - 0.7);
    let (near, far) = (-half.y + 1., lo.y - 1.);
    for z in [near, far] {
        for side in [-3., 3.] {
            w.piece(
                Vec3::new(x + side - 0.5, 2.5, z - 0.4),
                Vec3::new(x + side + 0.5, 12., z + 0.4),
                [214, 172, 48],
            );
        }
    }
    w.piece(
        Vec3::new(x - 4., 12., near - 1.5),
        Vec3::new(x + 4., 14., far + 1.),
        [214, 172, 48],
    );
}
