//! Nuclear plants: a reactor under its dome, or in its box, for each unit.

use super::*;

pub(super) fn nuclear(w: &mut Works, boxed: bool) {
    let (half, units) = (w.half, w.units());
    let deep = 2. * half.y;
    let z = |t: f32| -half.y + deep * t;
    let bay = 2. * half.x / units as f32;
    let high = 26. + 10. * w.big();
    w.hall(
        Vec2::new(-half.x, z(0.)),
        Vec2::new(half.x, z(0.27)),
        high,
        w.clad,
    );
    w.logos(Vec2::new(-half.x, z(0.)), Vec2::new(half.x, z(0.27)), high);
    let panes = (half.x / 6.).ceil() as usize;
    for x in [[-half.x + 3., -0.5 * high], [0.5 * high, half.x - 3.]] {
        w.windows(x, z(0.), [0.7 * high, 0.84 * high], panes / 2);
    }
    for k in 0..units {
        let x = -half.x + bay * (k as f32 + 0.5);
        let wide = 0.44 * bay;
        w.hall(
            Vec2::new(x - wide, z(0.27)),
            Vec2::new(x + wide, z(0.42)),
            0.72 * high,
            CONCRETE,
        );
        let radius = (0.2 * deep).min(0.34 * bay).clamp(11., 24.) * (0.8 + 0.2 * w.big());
        let at = Vec2::new(x, z(0.42) + radius + 1.);
        if boxed {
            reactor_box(w, at, radius);
        } else {
            dome(w, at, radius);
        }
        let fuel = z(0.42) + 2. * radius + 2.;
        let back = (fuel + 0.16 * deep).min(half.y - 2.);
        if back > fuel + 6. {
            w.hall(
                Vec2::new(x - 0.3 * bay, fuel),
                Vec2::new(x + 0.2 * bay, back),
                0.8 * high,
                CONCRETE,
            );
        }
        if k % 2 == 0 {
            let side = at + Vec2::new((radius + 5.).min(0.46 * bay), 0.);
            w.chimney(
                side,
                if boxed { 110. } else { 2.9 * radius + 18. },
                2.4,
                SILVER,
                boxed,
            );
        }
    }
    if w.near() {
        // The water for the steam, in a row of tanks along the back.
        for k in 0..3_u8 {
            let x = -half.x + 9. + 15. * f32::from(k);
            w.tank(Vec2::new(x, half.y - 9.), 6., 10., WHITE);
        }
    }
    let cells = usize::from(w.p.cells).min(8);
    if cells > 0 && half.x > 60. {
        w.cells(
            Vec2::new(half.x - 13. * cells as f32, half.y - 13.),
            Vec2::X,
            cells,
        );
    }
}

/// A containment of concrete with a round dome, and the logo on its side.
fn dome(w: &mut Works, at: Vec2, radius: f32) {
    let wall = 2.05 * radius;
    let n = resolution(w.lod, 40, 24, 10);
    let rings = resolution(w.lod, 8, 5, 2);
    let mut profile = vec![(radius, YARD_M - FOOTING_M), (radius, YARD_M + wall)];
    profile.extend((1..=rings).map(|k| {
        let (s, c) = (FRAC_PI_2 * k as f32 / rings as f32).sin_cos();
        ((radius * c).max(0.), YARD_M + wall + 0.72 * radius * s)
    }));
    profile.last_mut().expect("rings").0 = 0.;
    lathe(w.m.round_part(WHITE), at, &profile, n, 0.);
    if w.near() {
        let ring = [
            (radius, YARD_M + wall - 2.),
            (radius + 0.8, YARD_M + wall - 1.6),
            (radius + 0.8, YARD_M + wall - 0.4),
            (radius, YARD_M + wall),
        ];
        lathe_sides(w.m.round_part(CONCRETE), at, &ring, n, 0.);
    }
    round_colliders(
        &mut w.m,
        at,
        &[
            (radius, YARD_M),
            (radius, YARD_M + wall),
            (0.5 * radius, YARD_M + wall + 0.72 * radius),
        ],
    );
    for facing in [0., 2. * FRAC_PI_2, FRAC_PI_2] {
        w.m.round_logo(at, YARD_M + 0.72 * wall, facing, 0.8 * radius, |_| radius);
    }
}

fn reactor_box(w: &mut Works, at: Vec2, radius: f32) {
    let (lo, hi) = (at - radius, at + radius);
    let high = 2.5 * radius;
    w.hall(lo, hi, high, w.clad);
    w.piece(
        Vec3::new(lo.x - 0.3, 0.72 * high, lo.y - 0.3),
        Vec3::new(hi.x + 0.3, 0.8 * high, hi.y + 0.3),
        STEEL_DARK,
    );
    let size = 0.9 * radius;
    for out in [Vec2::X, Vec2::NEG_X, Vec2::Y] {
        w.logo(at + out * radius, out, 0.48 * high, size);
    }
}
