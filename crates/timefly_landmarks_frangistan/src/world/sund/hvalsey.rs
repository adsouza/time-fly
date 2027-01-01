//! Hvalsey, a Norse church of flat granite stones by a fjord in Greenland. There was a wedding in it in
//! September 1408, and after that nobody wrote anything down. `+x` is the east, where the altar was.
use super::*;

const GRANITE: Colour = [152, 146, 138];
const TURFY: Colour = [110, 134, 78];
const T: f32 = 1.5;
const L: f32 = 16.;
const W: f32 = 8.;

pub(super) fn church(s: &mut Site) {
    let whole = s.phase == Some("wedding");
    s.with_finish(Finish::Stone, |s| {
        walls(s, whole);
        hall(s, whole);
    });
    if whole {
        party(s);
    } else {
        folk(s, &[(-13., 3.), (-14., 1.6)], 0.62);
        for i in 0..5 {
            sheep(
                s,
                Vec2::new(12. + 3.4 * i as f32, 9. + 2.6 * ((i * 3) % 4) as f32),
                i,
            );
        }
    }
    for i in 0..s.steps(26, 14, 6) {
        let v = Vec2::from_angle(2.4 * i as f32) * (15. + 0.55 * i as f32);
        s.boulder(GRANITE, v, 0.2, 0.5 + 0.16 * (i % 5) as f32);
    }
}

/// Walls a metre and a half thick, with the arched window that everybody photographs.
fn walls(s: &mut Site, whole: bool) {
    let hi = 4.4;
    for side in [-1., 1.] {
        let z = side * 0.5 * (W - T);
        if side > 0. {
            // The small door on the south side.
            let [a, b] = [-0.5 * L, 0.5 * L];
            s.block(GRANITE, [0.5 * (a + 3.), z, 3. - a, T], 0., hi);
            s.block(GRANITE, [0.5 * (4.2 + b), z, b - 4.2, T], 0., hi);
            s.block(GRANITE, [3.6, z, 1.4, T], 2.7, hi);
        } else {
            s.block(GRANITE, [0., z, L, T], 0., hi);
        }
        if s.near() {
            for x in [-4., 0.5] {
                s.square_pane(
                    DARK,
                    Vec3::new(x, 2.2, side * (0.5 * W + 0.03)),
                    Vec2::new(0., side),
                    [0.5, 1.2],
                );
            }
        }
    }
    for e in [-1., 1.] {
        let x = e * 0.5 * (L - T);
        let wide = if e > 0. { 1.5 } else { 1.3 };
        let inner = 0.5 * (W - wide);
        for side in [-1., 1.] {
            s.block(GRANITE, [x, side * 0.5 * (wide + inner), T, inner], 0., hi);
        }
        let [sill, head]: [f32; 2] = if e > 0. { [1.7, 3.6] } else { [0., 2.7] };
        s.block(GRANITE, [x, 0., T, wide], 0., sill.max(0.3));
        s.block(GRANITE, [x, 0., T, wide], head, hi);
        for (i, w) in [6.6, 4.8, 3.].into_iter().enumerate() {
            let y = hi + 0.9 * i as f32;
            if !whole && e < 0. && i == 2 {
                continue;
            }
            s.block(GRANITE, [x, 0., T, w], y - 0.05, y + 0.9);
        }
        // A slit high in the gable.
        s.square_pane(
            DARK,
            Vec3::new(e * (0.5 * L + 0.03), 5., 0.),
            Vec2::new(e, 0.),
            [0.5, 1.1],
        );
    }
    s.block(
        if whole { FLAGS } else { TURFY },
        [0., 0., L - 2. * T, W - 2. * T],
        0.,
        LOW,
    );
    if whole {
        s.ridged(TURFY, [0., 0., L + 0.6, W + 1.], hi, 3.8);
        s.block(OAK, [5., 0., 1., 2.], 0.6, 1.7);
        cross(s, Vec2::new(-7.4, 0.), 8.1, 1.2);
    }
}

/// The hall where they ate, and a barn.
fn hall(s: &mut Site, whole: bool) {
    for (p, turn, l, w) in [
        (Vec2::new(-38., -14.), 0.5, 14., 7.),
        (Vec2::new(-46., 8.), 0.1, 12., 6.),
        (Vec2::new(-24., -24.), -0.2, 8., 5.),
    ] {
        s.placed(p, turn, |s| {
            if whole {
                s.block(GRANITE, [0., 0., l, w], 0., 2.8);
                s.ridged(TURFY, [0., 0., l + 0.8, w + 0.8], 2.7, 2.6);
                for e in [-1., 1.] {
                    s.roof_end(GRANITE, e * (0.5 * l - 0.2), 0.5 * w, [2.7, 5.], 0.5);
                }
                s.square_pane(
                    DARK,
                    Vec3::new(1., 0.6, 0.5 * w + 0.04),
                    Vec2::Y,
                    [1.2, 1.9],
                );
            } else {
                s.block(TURFY, [0., 0., l - 2., w - 2.], 0., LOW);
                s.rooms_broken(GRANITE, [0., 0., l, w], 1.3, 2.);
            }
        });
    }
}

/// Sigrid and Thorstein, and everybody who came by boat.
fn party(s: &mut Site) {
    let guests = [
        (-11., 0.6),
        (-11., -0.8),
        (-14., 2.6),
        (-14.6, -2.6),
        (-16., 3.4),
        (-16.4, -3.),
        (-18., 2.4),
        (-18.6, -2.2),
        (-15., 5.),
        (-20., 4.),
    ];
    folk(s, &guests, 0.62);
    for i in 0..4 {
        sheep(
            s,
            Vec2::new(14. + 3. * i as f32, 10. + 2. * (i % 2) as f32),
            i,
        );
    }
}

fn sheep(s: &mut Site, p: Vec2, i: usize) {
    if !s.near() {
        return;
    }
    s.placed(p, 0.9 * i as f32, |s| {
        s.block([224, 218, 204], [0., 0., 1.1, 0.6], 0.95, 1.55);
        s.block(DARK, [0.68, 0., 0.36, 0.3], 1.25, 1.65);
        for (x, z) in [(-0.4, -0.2), (0.4, -0.2), (-0.4, 0.2), (0.4, 0.2)] {
            s.block(DARK, [x, z, 0.1, 0.1], 0.5, 1.);
        }
    });
}
