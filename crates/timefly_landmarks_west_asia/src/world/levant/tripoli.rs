//! Oscar Niemeyer's fair at Tripoli, left unfinished in 1975: the domed theatre, and the arch
//! before the open-air stage. `+x` is north-east.
use super::*;

const CONCRETE: Colour = [196, 192, 182];
const CONCRETE_DARK: Colour = [150, 146, 136];

/// The middles of the dome and of the arch.
const DOME: Vec2 = Vec2::new(26., 91.);
const ARCH: Vec2 = Vec2::new(-32., -30.);

pub(super) fn fair(s: &mut Site) {
    s.with_finish(Finish::Matte, |s| {
        dome(s);
        great_arch(s);
        stage(s);
    });
}

/// A bare shell 62 m across. Its door is a low slot, and any sound inside comes back many times.
fn dome(s: &mut Site) {
    let (r, rise) = (30.6_f32, 14.6_f32);
    let round = (r * r + rise * rise) / (2. * rise);
    let steep = (r / round).asin();
    s.ring(CONCRETE_DARK, DOME, [r - 0.6, r + 0.5], 0., 0.7);
    // From the crown out: `u` runs down the side and `v` round it.
    let at = move |t: f32, a: f32| {
        let (sin, cos) = (steep * t).sin_cos();
        point(
            DOME + Vec2::from_angle(a) * round * sin,
            round * cos - round + rise,
        )
    };
    let cols = s.steps(40, 24, 12);
    let lip = 0.8;
    s.shell(CONCRETE, s.steps(9, 6, 3), cols, |u, v| {
        at(lip * u, TAU * v)
    });
    // The door faces the arch.
    let door = (ARCH - DOME).to_angle();
    let gap = 0.13;
    s.shell(CONCRETE, s.steps(3, 2, 1), cols, |u, v| {
        at(lip + (1. - lip) * u, door + gap + (TAU - 2. * gap) * v)
    });
    let way = Vec2::from_angle(door);
    for side in [-1., 1.] {
        let p = DOME + way * (r + 2.) + way.perp() * side * 4.;
        segment(&mut s.m, CONCRETE, p, p - way * 6., 0., 4.4, 0.6);
    }
    let from = DOME + way * (r + 14.);
    segment(
        &mut s.m,
        CONCRETE_DARK,
        from,
        DOME + way * (r - 2.),
        0.,
        0.64,
        7.,
    );
    // The round stage was poured, but its machinery never came.
    s.turn(CONCRETE_DARK, DOME.into(), &[(9., 0.), (9., 1.3)]);
    s.ring(CONCRETE_DARK, DOME, [13., 26.], 0., 0.66);
}

/// A thin parabola, 29 m wide at its feet, with the ramp that climbs through it.
fn great_arch(s: &mut Site) {
    let h = 34.;
    let n = s.steps(24, 14, 8);
    // Thick at the feet and thin at the crown.
    let line = |half: f32, top: f32| -> Vec<Vec2> {
        (0..=n)
            .map(|i| {
                let u = 1. - 2. * i as f32 / n as f32;
                Vec2::new(half * u, top * (1. - u.abs().powf(2.4)))
            })
            .collect()
    };
    let (outer, inner) = (line(14.3, h), line(11.7, h - 1.3));
    let mut outline = outer.clone();
    outline.extend(inner.iter().rev());
    s.pierced(CONCRETE, point(ARCH, 0.), Vec2::X, &outline, 3.4);
    for i in 0..n {
        let corners = [outer[i], outer[i + 1], inner[i], inner[i + 1]];
        let lo = corners.into_iter().reduce(Vec2::min).unwrap();
        let hi = corners.into_iter().reduce(Vec2::max).unwrap();
        let (mid, size) = (0.5 * (lo + hi), (hi - lo).max(Vec2::splat(0.3)));
        s.m.collide(
            Vec3::new(ARCH.x + mid.x, mid.y, ARCH.y),
            Vec3::new(size.x, size.y, 3.4),
        );
    }
    // The ramp rises toward the seats.
    let steps = s.steps(18, 9, 5);
    for i in 0..steps {
        let t = (i as f32 + 0.5) / steps as f32;
        let z = ARCH.y + 44. - 56. * t;
        let hi = 0.62 + 4.6 * t;
        s.block(CONCRETE_DARK, [ARCH.x, z, 9., 56. / steps as f32], 0., hi);
    }
}

/// Seats in a wedge that narrows down to a stage on an island in a pool.
fn stage(s: &mut Site) {
    let rows = s.steps(22, 11, 5);
    for i in 0..rows {
        let t = (i as f32 + 0.5) / rows as f32;
        let z = -45. - 46. * t;
        let wide = 50. - 14. * t;
        let hi = 5. - 4.3 * t;
        s.block(CONCRETE, [ARCH.x, z, wide, 46. / rows as f32], 0., hi);
    }
    s.block(CONCRETE_DARK, [ARCH.x, -106.5, 36., 30.], 0., 0.62);
    s.block(WATER, [ARCH.x, -106.5, 34., 28.], 0.6, 0.7);
    s.block(CONCRETE, [ARCH.x, -108., 20., 13.], 0.6, 1.9);
    // A curved shell behind the players throws the sound forward.
    let z = -114.;
    s.shell(CONCRETE, s.steps(8, 5, 3), s.steps(12, 8, 4), |u, v| {
        let across = 2. * v - 1.;
        let lean = 9. * u * u;
        let bow = 3.6 * across * across;
        Vec3::new(
            ARCH.x + 10. * across,
            1.9 + 7.4 * u,
            z + lean * (1. - 0.4 * across.abs()) + bow,
        )
    });
}
