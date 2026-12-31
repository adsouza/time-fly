//! The King's Hall at Lorsch: a small gate of three arches, checked in red and white like a mosaic, that
//! stood before one of the great abbeys of Charlemagne's empire and is almost all that is left of it.
//! `+x` runs east from the hall to the church.
use super::*;

const WHITE: Colour = [226, 212, 186];
const CLAY: Colour = [178, 98, 76];
/// Half the hall's depth and length, and the height of the room over the arches.
const DEEP: f32 = 3.6;
const LONG: f32 = 5.6;
const UPPER: f32 = 5.6;

pub(super) fn hall(s: &mut Site) {
    let abbey = matches!(s.phase, Some("abbey" | "steep"));
    s.block(GRAVEL, [0., 0., 15., 24.], 0., 0.62);
    gate(s, s.phase == Some("abbey"));
    s.with_finish(Finish::Stone, |s| church(s, abbey));
}

fn gate(s: &mut Site, low: bool) {
    let top = if low { 8.6 } else { 9. };
    s.with_finish(Finish::Stone, |s| {
        // Three arches right through, on piers as thick as the hall is deep.
        for i in -1..=1 {
            s.placed(Vec2::new(0., 3.5 * i as f32), 0.5 * PI, |s| {
                s.bay(
                    WHITE,
                    Vec2::ZERO,
                    0.,
                    [2.4, 4.7, UPPER],
                    [1.1, 2. * DEEP],
                    false,
                );
            });
        }
        for side in [-1., 1.] {
            s.block(WHITE, [0., side * 5.5, 2. * DEEP, 0.5], 0., UPPER);
        }
        s.block(WHITE, [0., 0., 2. * DEEP, 2. * LONG], UPPER, top);
        for side in [-1., 1.] {
            front(s, side);
            // A round stair at each end.
            let p = Vec2::new(0., side * (LONG + 1.4));
            s.post(WHITE, p, &[(2., 0.), (2., 8.)], s.steps(16, 10, 6));
            s.steep(CLAY, p, [2.3, 8., 11.], s.steps(16, 10, 6));
        }
    });
    let ridge = if low { 12.4 } else { 17.4 };
    let roof = if low { CLAY } else { SLATE };
    s.gabled(
        roof,
        [0., 0., 2. * DEEP + 0.8, 2. * LONG + 0.7],
        [top, ridge],
    );
    if s.phase == Some("chapel") {
        s.block(SLATE, [0., 0., 1.3, 1.3], ridge - 0.6, ridge + 1.6);
        s.steep(SLATE, Vec2::ZERO, [1.1, ridge + 1.6, ridge + 3.6], 6);
    }
}

/// The columns, the flutes over them, the pleated band, and the checks of red and white stone.
fn front(s: &mut Site, side: f32) {
    let x = side * DEEP;
    let out = Vec2::new(side, 0.);
    let half = LONG - 0.1;
    if !s.near() {
        s.patch(
            CLAY,
            Vec3::new(x + side * 0.05, 0., 0.),
            out,
            [-half, half],
            [5.9, 7.],
        );
        return;
    }
    let size = if s.full() { 0.42 } else { 0.84 };
    let n = (2. * half / size) as i32;
    let rows = (1.7 / (0.8 * size)) as i32;
    for j in 0..rows {
        for i in (0..n).filter(|i| (i + j) % 2 == 0) {
            let u = -half + size * i as f32;
            let y = 6.3 + 0.8 * size * j as f32;
            s.patch(
                CLAY,
                Vec3::new(x + side * 0.05, 0., 0.),
                out,
                [u, u + size],
                [y, y + 0.8 * size],
            );
            let y = 4.4 + 0.8 * size * j as f32;
            // Beside the arches, not over them.
            let far = ((u + 0.5 * size + 1.75).rem_euclid(3.5) - 1.75).abs();
            let clear = far > 1.3 || y > 3.6 + (1.3_f32.powi(2) - far * far).max(0.).sqrt();
            if clear && y + 0.8 * size < UPPER {
                s.patch(
                    CLAY,
                    Vec3::new(x + side * 0.05, 0., 0.),
                    out,
                    [u, u + size],
                    [y, y + 0.8 * size],
                );
            }
        }
    }
    for i in 0..4 {
        let z = 3.5 * (i as f32 - 1.5);
        let p = Vec2::new(x + side * 0.16, z);
        s.post(
            WHITE,
            p,
            &[(0.36, 0.6), (0.3, 1.), (0.27, 4.9), (0.42, 5.5)],
            s.steps(12, 8, 6),
        );
    }
    s.block(WHITE, [x, 0., 0.5, 2. * LONG], 5.56, 5.9);
    // Ten thin pilasters carry nine small gables instead of arches.
    for i in 0..10 {
        let z = 2. * (half - 0.2) * (i as f32 / 9. - 0.5);
        let at = Vec3::new(x + side * 0.12, 5.9, z);
        s.rod(WHITE, at, at + Vec3::Y * 1.7, 0.09);
        if i < 9 {
            let next = 2. * (half - 0.2) / 9.;
            let peak = at + Vec3::new(0., 2.3, 0.5 * next);
            s.rod(WHITE, at + Vec3::Y * 1.7, peak, 0.08);
            s.rod(WHITE, peak, at + Vec3::new(0., 1.7, next), 0.08);
        }
    }
    for z in [-3.5, 0., 3.5] {
        s.light(
            PANE,
            Vec3::new(x + side * 0.08, 6.4, z),
            out,
            [0.7, 1.2],
            false,
        );
    }
}

/// The abbey's church: whole until it burnt in 1621, and then three bays of its fore-church.
fn church(s: &mut Site, whole: bool) {
    let stone = SAND;
    if whole {
        s.block(stone, [82., 0., 44., 22.], 0., 8.);
        s.block(stone, [82., 0., 44., 11.], 8., 17.);
        s.taper(CLAY, [82., 0., 44.6, 12.], 17., 22., [44.6, 0.3]);
        for side in [-1., 1.] {
            s.taper(CLAY, [82., side * 8.4, 44.4, 6.], 8., 11., [44.4, 5.]);
            for i in 0..9 {
                let x = 62.6 + 4.8 * i as f32;
                let out = Vec2::new(0., side);
                s.light(PANE, Vec3::new(x, 12., side * 5.5), out, [1.3, 3.4], false);
                s.light(PANE, Vec3::new(x, 3., side * 11.), out, [1.3, 3.], false);
            }
            s.block(stone, [55., side * 8., 8., 8.], 0., 25.);
            s.louvres(Vec2::new(55., side * 8.), 4., [2., 1.3, 19., 3.8], false);
            s.taper(CLAY, [55., side * 8., 8.6, 8.6], 25., 33., [0.2, 0.2]);
        }
        s.block(stone, [55., 0., 7., 8.], 0., 19.);
        s.light(
            DARK,
            Vec3::new(51.5, LOW, 0.),
            Vec2::NEG_X,
            [3.4, 6.],
            false,
        );
        return;
    }
    s.block(stone, [62., 0., 19., 9.], 0., 9.);
    s.taper(CLAY, [62., 0., 19.6, 9.8], 9., 15., [19.6, 0.3]);
    for side in [-1., 1.] {
        for i in 0..3 {
            let at = Vec3::new(56.4 + 5.6 * i as f32, LOW, side * 4.5);
            let out = Vec2::new(0., side);
            s.light(tone(stone, -26), at, out, [3.4, 5.4], false);
            s.light(PANE, at + Vec3::Y * 6., out, [1.1, 1.9], false);
        }
    }
    s.light(
        tone(stone, -26),
        Vec3::new(52.5, LOW, 0.),
        Vec2::NEG_X,
        [3.4, 6.4],
        false,
    );
}
