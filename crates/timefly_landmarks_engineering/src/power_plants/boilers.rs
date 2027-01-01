//! Plants that burn something under boilers: coal, oil, gas, wood and rubbish.

use super::*;

/// The turbine hall at the front, the boiler houses behind it, the filters, the chimneys and, where
/// there is room, the yard with the coal or the oil.
pub(super) fn steam(w: &mut Works, coal: bool) {
    let (half, units, big) = (w.half, w.units(), w.big());
    let yard = match (coal, 2. * half.y) {
        (true, d) if d >= 240. => 120.,
        (false, d) if d > 192. => 60.,
        _ => 0.,
    };
    let deep = 2. * half.y - yard;
    let front = -half.y;
    let z = |t: f32| front + deep * t;
    let boilers = (40. + 52. * big.sqrt()).min(0.7 * deep) * if coal { 1. } else { 0.72 };
    let turbines = (0.42 * boilers).clamp(14., 34.);

    w.hall(
        Vec2::new(-half.x, z(0.)),
        Vec2::new(half.x, z(0.22)),
        turbines,
        w.clad,
    );
    let panes = (half.x / 5.).ceil() as usize;
    let high = [0.72 * turbines, 0.88 * turbines];
    w.windows([-half.x + 3., -0.5 * turbines], front, high, panes / 2);
    w.windows([0.5 * turbines, half.x - 3.], front, high, panes / 2);
    w.logos(
        Vec2::new(-half.x, z(0.)),
        Vec2::new(half.x, z(0.22)),
        turbines,
    );
    // The bunkers over the mills.
    let bunkers = if coal { 0.66 * boilers } else { 0.8 * turbines };
    w.hall(
        Vec2::new(-half.x, z(0.22)),
        Vec2::new(half.x, z(0.31)),
        bunkers,
        CONCRETE,
    );

    let bay = 2. * half.x / units as f32;
    for k in 0..units {
        let x = -half.x + bay * (k as f32 + 0.5);
        unit_of(w, x, bay, &z, boilers);
    }
    let chimneys = if coal { units.div_ceil(2) } else { units };
    let height = if coal {
        90. + 150. * big
    } else {
        70. + 90. * big
    };
    let banded = w.chance(1) < 0.6;
    for k in 0..chimneys {
        let x = -half.x + 2. * half.x * (k as f32 + 0.5) / chimneys as f32;
        let foot = (0.032 * height + 1.5).min(0.085 * deep);
        w.chimney(Vec2::new(x, z(0.91)), height, foot, CONCRETE, banded);
        w.m.plumes.push(Plume {
            foot: Vec3::new(x, YARD_M + height, z(0.91)),
            width_m: foot,
            height_m: 130.,
            thick: 0.35,
        });
    }
    match (yard > 0., coal) {
        (true, true) => coal_yard(w, z(1.), bunkers, z(0.27)),
        (true, false) => oil_tanks(w, z(1.)),
        _ => {}
    }
    let cells = usize::from(w.p.cells)
        .min((2. * half.x / 13.) as usize)
        .min(10);
    if cells > 0 && yard > 0. && !coal {
        w.cells(Vec2::new(-half.x, half.y - 13.), Vec2::X, cells);
    }
}

/// One boiler house with its ducts and filters.
fn unit_of(w: &mut Works, x: f32, bay: f32, z: &impl Fn(f32) -> f32, high: f32) {
    let wide = (0.78 * bay).min(64.) / 2.;
    let (lo, hi) = (Vec2::new(x - wide, z(0.31)), Vec2::new(x + wide, z(0.58)));
    w.hall(lo, hi, high, w.clad);
    if w.near() {
        // The steelwork shows round the top, and a lift shaft runs up the side.
        w.piece(
            Vec3::new(lo.x + 0.15 * wide, high, lo.y + 2.),
            Vec3::new(hi.x - 0.15 * wide, high + 5., hi.y - 2.),
            STEEL,
        );
        w.piece(
            Vec3::new(lo.x - 3.5, 0., hi.y - 9.),
            Vec3::new(lo.x, high + 3., hi.y - 2.),
            CONCRETE,
        );
        for t in [0.3, 0.6] {
            let band = w.m.part(STEEL_DARK);
            block(
                band,
                Vec3::new(lo.x - 0.2, YARD_M + t * high, lo.y),
                Vec3::new(hi.x + 0.2, YARD_M + t * high + 1.4, hi.y + 0.2),
            );
        }
    }
    let size = (0.3 * high).min(1.2 * wide);
    w.logo(Vec2::new(x, hi.y + 0.25), Vec2::Y, 0.82 * high, size);
    // The filters, on legs, with the ducts to and from them.
    let (a, b) = (z(0.62), z(0.8));
    let filters = (0.3 * high).clamp(12., 24.);
    w.piece(
        Vec3::new(x - 0.9 * wide, 0.35 * filters, a),
        Vec3::new(x + 0.9 * wide, filters, b),
        STEEL,
    );
    if w.near() {
        let n = 3;
        for k in 0..n {
            let at = x + wide * (1.8 * (k as f32 + 0.5) / n as f32 - 0.9);
            let hopper = wide * 0.5 / n as f32;
            w.hall(
                Vec2::new(at - hopper, a + 2.),
                Vec2::new(at + hopper, b - 2.),
                0.35 * filters,
                STEEL_DARK,
            );
        }
        for side in [-0.5, 0.5] {
            let at = x + side * wide;
            w.piece(
                Vec3::new(at - 2.5, 0.55 * filters, z(0.57)),
                Vec3::new(at + 2.5, 0.55 * filters + 5., z(0.89)),
                SILVER,
            );
        }
    }
}

/// The coal in two long heaps behind `back`, and the conveyor from them over the plant to the
/// bunkers, `high` up at `to`.
fn coal_yard(w: &mut Works, back: f32, high: f32, to: f32) {
    let half = w.half;
    let middle = (back + half.y) / 2. + 6.;
    for side in [-1., 1.] {
        let z = middle + side * 24.;
        heap(w, [-0.94 * half.x, 0.8 * half.x], z, 19., 13.);
    }
    let x = half.x - 5.;
    w.hall(
        Vec2::new(x - 7., middle - 6.),
        Vec2::new(x + 5., middle + 6.),
        14.,
        STEEL,
    );
    w.conveyor(
        Vec3::new(-0.94 * half.x, 9., middle),
        Vec3::new(x - 4., 9., middle),
        4.,
    );
    w.conveyor(Vec3::new(x, 12., middle), Vec3::new(x, high + 2., to), 4.5);
    w.hall(
        Vec2::new(x - 6., to - 6.),
        Vec2::new(x + 5., to + 6.),
        high + 7.,
        CONCRETE,
    );
}

/// A long heap of coal along `x`, `wide` metres to each side of `z`.
fn heap(w: &mut Works, x: [f32; 2], z: f32, wide: f32, high: f32) {
    let n = resolution(w.lod, 18, 8, 3);
    let seed = w.p.seed;
    let ridge = |k: usize| {
        let t = k as f32 / n as f32;
        let ends = (t.min(1. - t) * (x[1] - x[0]) / (1.6 * high)).min(1.);
        let h = high * ends * (0.8 + 0.2 * unit(seed, 40 + k as u32));
        (x[0] + (x[1] - x[0]) * t, h)
    };
    let b = w.m.part(COAL);
    for k in 0..n {
        let ((x0, h0), (x1, h1)) = (ridge(k), ridge(k + 1));
        let top = |x: f32, h: f32| Vec3::new(x, YARD_M + h, z);
        for side in [-1., 1.] {
            let foot = |x: f32, h: f32| {
                Vec3::new(x, YARD_M - 0.5, z + side * wide * (0.3 + 0.7 * h / high))
            };
            let out = Vec3::new(0., wide, side * high);
            face(b, &[top(x0, h0), top(x1, h1), foot(x1, h1)], out);
            face(b, &[top(x0, h0), foot(x1, h1), foot(x0, h0)], out);
        }
    }
    let middle = (x[0] + x[1]) / 2.;
    for (share, tall) in [(1.7, 0.35), (0.9, 0.75)] {
        w.m.collide(
            Vec3::new(middle, YARD_M + tall * high / 2., z),
            Vec3::new(0.92 * (x[1] - x[0]), tall * high, share * wide),
        );
    }
}

/// Oil in round tanks behind `back`.
fn oil_tanks(w: &mut Works, back: f32) {
    let half = w.half;
    let radius = 15_f32.min(0.28 * half.x);
    let n = ((2. * half.x) / (2.6 * radius)).floor().clamp(1., 5.) as usize;
    for k in 0..n {
        let x = half.x - radius * (1.1 + 2.5 * k as f32);
        w.tank(Vec2::new(x, back + radius + 4.), radius, 13., WHITE);
    }
}

/// A plant that burns wood or the town's rubbish: the hall where it is tipped, the boiler house,
/// and the filters stepping down to one slim chimney.
pub(super) fn biomass(w: &mut Works) {
    let (half, big) = (w.half, (w.p.mw / 120.).clamp(0.3, 1.));
    let x = |t: f32| -half.x + 2. * half.x * t;
    let high = (26. + 24. * big).min(1.1 * half.y.max(20.));
    let (front, back) = (-half.y, half.y);
    w.hall(
        Vec2::new(x(0.), 0.8 * front),
        Vec2::new(x(0.3), 0.8 * back),
        0.45 * high,
        CONCRETE,
    );
    // The taller halls hide the boiler house's end, so the sign stands on this one's.
    w.logo(
        Vec2::new(x(0.), 0.),
        Vec2::NEG_X,
        0.22 * high,
        (0.32 * high).min(0.8 * half.y),
    );
    w.hall(
        Vec2::new(x(0.3), 0.9 * front),
        Vec2::new(x(0.42), 0.9 * back),
        0.85 * high,
        CONCRETE,
    );
    let (lo, hi) = (Vec2::new(x(0.42), front), Vec2::new(x(0.66), back));
    w.hall(lo, hi, high, w.clad);
    w.windows([lo.x + 2., hi.x - 2.], back, [0.3 * high, 0.9 * high], 5);
    w.logos(lo, hi, high);
    w.hall(
        Vec2::new(x(0.66), 0.8 * front),
        Vec2::new(x(0.86), 0.8 * back),
        0.55 * high,
        STEEL,
    );
    w.hall(
        Vec2::new(x(0.66), 0.8 * back),
        Vec2::new(x(0.95), back),
        0.3 * high,
        CONCRETE,
    );
    let tall = 60. + 45. * big;
    let at = Vec2::new(x(0.93), 0.2 * front);
    w.chimney(at, tall, 2.6, SILVER, false);
    w.m.plumes.push(Plume {
        foot: Vec3::new(at.x, YARD_M + tall, at.y),
        width_m: 3.,
        height_m: 80.,
        thick: 0.4,
    });
    if w.near() {
        for k in 0..3 {
            let t = at + Vec2::new(0., (k as f32 + 1.) * 0.24 * half.y + 3.);
            w.tank(t, 2.8, 0.5 * high, WHITE);
        }
    }
}
