//! Kronborg, on the point where the Sound is narrowest. Every ship that passed had to stop and pay, and the
//! money went into the roof. Shakespeare called it Elsinore. `+x` is the east, a little south.
use super::*;

const SANDS: Colour = [206, 188, 152];
const PALE_STONE: Colour = [226, 214, 186];
/// The outside of the four wings, and the yard: from and to along `x`, then along `z`.
const OUT: [f32; 4] = [-40., 40., -41., 41.];
const YARD: [f32; 4] = [-24., 31., -28., 22.];

pub(super) fn castle(s: &mut Site) {
    s.block(FLAGS, [3.5, -3., 55., 50.], 0., LOW);
    if s.phase == Some("krogen") {
        krogen(s);
        return;
    }
    let burnt = s.phase == Some("burnt");
    let [x0, x1, z0, z1] = OUT;
    let [a0, a1, b0, b1] = YARD;
    let wings = [
        [0.5 * (x0 + x1), 0.5 * (z0 + b0), x1 - x0, b0 - z0],
        [0.5 * (x0 + x1), 0.5 * (b1 + z1), x1 - x0, z1 - b1],
        [0.5 * (x0 + a0), 0.5 * (b0 + b1), a0 - x0, b1 - b0],
        [0.5 * (a1 + x1), 0.5 * (b0 + b1), x1 - a1, b1 - b0],
    ];
    for (i, plan) in wings.into_iter().enumerate() {
        let eaves = if i == 3 { 12.6 } else { 17. };
        wing(s, plan, eaves, burnt);
    }
    towers(s, burnt);
    // The gate in the west wing, and the well in the yard.
    let at = Vec3::new(x0 - 0.05, 0.6, -6.);
    s.square_pane(PALE_STONE, at, Vec2::NEG_X, [7., 9.]);
    s.light(DARK, at - Vec3::X * 0.06, Vec2::NEG_X, [3.6, 5.2], false);
    let well = Vec2::new(4., -2.);
    s.post(
        PALE_STONE,
        well,
        &[(1.8, 0.6), (1.8, 1.7), (1.3, 1.7), (1.3, 1.), (0., 1.)],
        8,
    );
    if burnt {
        return;
    }
    // The guns that asked the ships to stop.
    for i in 0..7 {
        let p = Vec2::new(-30. + 10. * i as f32, -49.);
        s.block(OAK, [p.x, p.y, 0.9, 1.8], 0.6, 1.2);
        s.beam(
            DARK,
            point(p + Vec2::Y * 0.9, 1.3),
            point(p - Vec2::Y * 1.6, 1.7),
            0.5,
        );
    }
    folk(
        s,
        &[
            (0., 8.),
            (1.4, 8.4),
            (-10., -12.),
            (14., 10.),
            (-46., -6.),
            (-47., -3.),
            (20., -14.),
        ],
        LOW,
    );
}

/// A wing of three floors in pale sandstone, under a copper roof with gables on it.
fn wing(s: &mut Site, [x, z, l, w]: [f32; 4], eaves: f32, burnt: bool) {
    s.block(SANDS, [x, z, l, w], 0., eaves);
    let floors: &[f32] = if eaves > 15. {
        &[2., 7.4, 12.4]
    } else {
        &[2., 7.4]
    };
    glaze(s, Some(PALE_STONE), [x, z, l, w], floors, [1.5, 3., 4.6]);
    for &y in &floors[1..] {
        s.block(PALE_STONE, [x, z, l + 0.4, w + 0.4], y - 1.2, y - 0.8);
    }
    s.block(
        PALE_STONE,
        [x, z, l + 0.7, w + 0.7],
        eaves - 0.5,
        eaves + 0.05,
    );
    if burnt {
        // Nothing left on top but a few black beams.
        s.block(DARK, [x, z, l - 2., w - 2.], eaves, eaves + 0.3);
        let long = l.max(w);
        for t in bays(long - 6., s.steps(9, 6, 3)) {
            let c = if l > w {
                Vec2::new(x + t, z)
            } else {
                Vec2::new(x, z + t)
            };
            let v = if l > w { Vec2::Y } else { Vec2::X } * (0.5 * l.min(w) - 1.);
            let tip = point(c + 0.2 * v, eaves + 3. + 0.24 * (t.abs() % 11.));
            s.beam(DARK, point(c - v, eaves), tip, 0.45);
        }
        return;
    }
    let rise = 0.62 * l.min(w);
    s.placed(Vec2::new(x, z), if l > w { 0. } else { 0.5 * PI }, |s| {
        let [long, wide] = if l > w { [l, w] } else { [w, l] };
        s.ridged(COPPER, [0., 0., long, wide + 0.8], eaves, rise);
        for side in [-1., 1.] {
            for t in bays(long - 12., (long / 13.) as usize) {
                // Small stone gables that look out of the roof.
                let q = Vec2::new(t, side * (0.5 * wide - 1.6));
                s.block(SANDS, [q.x, q.y, 3.4, 3.4], eaves - 0.1, eaves + 3.2);
                let v = Vec2::new(0., side);
                steps_up(
                    s,
                    [SANDS, PALE_STONE],
                    [q + 1.75 * v, v],
                    1.7,
                    [eaves + 3.1, eaves + 5.6],
                    3,
                );
                s.square_pane(PANE, point(q + 1.8 * v, eaves + 0.8), v, [1.3, 1.9]);
            }
        }
        for t in bays(long, 3) {
            s.block(
                BRICK,
                [t, 0., 2., 1.2],
                eaves + rise - 1.5,
                eaves + rise + 2.4,
            );
        }
    });
}

fn towers(s: &mut Site, burnt: bool) {
    let [x0, x1, z0, z1] = OUT;
    // At the corners, and the Trumpeter's in the south wing, which is the tallest.
    for (x, z, half, top, tip) in [
        (x0 + 3., z0 + 3., 4.4, 23., 40.),
        (x1 - 4., z0 + 4., 5.2, 25., 45.),
        (x1 - 4., z1 - 4., 5., 24., 38.),
        (x0 + 4., z1 - 4., 5., 24., 38.),
        (-8., 24.5, 4.2, 33., 57.),
    ] {
        let p = Vec2::new(x, z);
        s.block(SANDS, [x, z, 2. * half, 2. * half], 0., top);
        glaze(
            s,
            Some(PALE_STONE),
            [x, z, 2. * half, 2. * half],
            &[7.4, 12.4, top - 4.4],
            [1.4, 2.6, 4.4],
        );
        s.block(
            PALE_STONE,
            [x, z, 2. * half + 0.8, 2. * half + 0.8],
            top - 0.5,
            top,
        );
        if burnt {
            continue;
        }
        let k = tip - top;
        s.taper(
            COPPER,
            [x, z, 2. * half + 0.6, 2. * half + 0.6],
            top,
            top + 0.22 * k,
            [1.1 * half, 1.1 * half],
        );
        s.post(
            COPPER,
            p,
            &[
                (0.5 * half, top + 0.2 * k),
                (0.5 * half, top + 0.4 * k),
                (0., top + 0.4 * k),
            ],
            8,
        );
        s.steep(COPPER, p, [0.66 * half, top + 0.4 * k, tip], 8);
        s.rod(GOLD, point(p, tip - 0.4), point(p, tip + 2.), 0.08);
    }
}

/// The first castle: a square wall with a house in every corner.
fn krogen(s: &mut Site) {
    let [x0, x1, z0, z1] = OUT;
    let [a, b, c, d] = [(x0, z0), (x1, z0), (x1, z1), (x0, z1)].map(Vec2::from);
    s.block(GRASS, [0., 0., 78., 80.], 0., 0.62);
    for (p, q) in [(a, b), (b, c), (c, d), (d, a)] {
        s.strip(BRICK, [p, q], [0., 10.], 1.8);
        s.merlons(BRICK, [p, q], 10., 2.4, [1.4, 1.2, 0.7]);
    }
    for (x, z, l, w, hi) in [
        (-29., -33., 20., 14., 11.),
        (28., -33., 22., 14., 13.),
        (29., 33., 20., 14., 11.),
        (-28., 33., 22., 14., 10.),
    ] {
        s.block(BRICK, [x, z, l, w], 0., hi);
        s.ridged(TILES, [x, z, l, w + 0.8], hi, 7.);
        for e in [-1., 1.] {
            let v = Vec2::new(e, 0.);
            steps_up(
                s,
                [BRICK, BRICK],
                [Vec2::new(x, z) + 0.5 * l * v, v],
                0.5 * w,
                [hi, hi + 8.4],
                6,
            );
        }
        glaze(s, None, [x, z, l, w], &[2., 6.4], [0.9, 2., 4.6]);
    }
    s.block(BRICK, [x0, -6., 6., 9.], 0., 14.);
    s.taper(TILES, [x0, -6., 7., 10.], 13.9, 18., [0.4, 3.]);
    s.light(
        DARK,
        Vec3::new(x0 - 3.05, 0.6, -6.),
        Vec2::NEG_X,
        [3.4, 5.],
        true,
    );
    folk(s, &[(0., 4.), (2., 5.), (-46., -5.), (-14., -10.)], LOW);
}
