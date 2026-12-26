//! The barracks of Umm al-Jimal, built like the whole town of black basalt, doors, beams, floors
//! and all. `+x` runs north by east; the chapel leans on the east side, beside the tall tower.
use super::*;

const BASALT: Colour = [94, 92, 92];
const PALE_BASALT: Colour = [112, 109, 106];
const SHADOW: Colour = [38, 38, 40];
const HALF: Vec2 = Vec2::new(26.5, 15.5);
const DEEP: f32 = 5.2;
const STOREY: f32 = 3.7;
/// The tower in the south-east corner.
const TOWER: [f32; 4] = [-22.8, 11.8, 5.6, 5.6];

pub(super) fn barracks(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| match s.phase {
        Some("barracks") => whole(s, false),
        Some("monastery") => whole(s, true),
        _ => ruin(s, s.phase == Some("now")),
    });
}

fn whole(s: &mut Site, chapel: bool) {
    let hi = 2. * STOREY;
    ranges(s, [hi; 4]);
    tower(s, 6, true);
    // The north-west corner has a lower tower.
    s.block(BASALT, [23.7, -12.7, 5.6, 5.6], 0., 3. * STOREY);
    s.teeth(BASALT, [23.7, -12.7, 5.6, 5.6], 3. * STOREY, 1.4);
    if chapel {
        let at = [-4., 25., 12.6, 18.];
        s.room(BASALT, at, 0.8, [0., 6.], [[1.4, 2.4], NONE, NONE, NONE]);
        s.block(PATCH, [at[0], at[1], 11., 16.4], 0., 0.64);
        for i in -1..=1 {
            // Basalt arches stand across the hall and carry the roof's slabs.
            s.bay(
                BASALT,
                Vec2::new(at[0], at[1] + 4.6 * i as f32),
                0.6,
                [8.6, 5.2, 6.],
                [2., 0.7],
                false,
            );
        }
        s.block(PALE_BASALT, [at[0], at[1], 13., 18.4], 6., 6.45);
        s.roundel(
            BASALT,
            [at[0], 34.],
            &[(3., 0.), (3., 4.4), (1.9, 5.5), (0., 5.9)],
        );
        s.lights(
            SHADOW,
            Vec3::new(2.3, 3.4, 25.),
            Vec2::X,
            [3., 4.4],
            [0.8, 1.4],
        );
    }
}

/// Rooms two storeys high round a court, each side `tops` high: `-x`, `+x`, `-z`, `+z`.
fn ranges(s: &mut Site, tops: [f32; 4]) {
    for (i, hi) in tops.into_iter().enumerate() {
        let side = if i % 2 == 0 { -1. } else { 1. };
        if i < 2 {
            let x = side * (HALF.x - 0.5 * DEEP);
            // The gate is in the middle of the south side's range.
            if i == 0 {
                for k in [-1., 1.] {
                    let long = HALF.y - 1.3;
                    s.block(BASALT, [x, k * (1.3 + 0.5 * long), DEEP, long], 0., hi);
                }
                s.block(BASALT, [x, 0., DEEP, 2.6], 2.8, hi);
            } else {
                s.block(BASALT, [x, 0., DEEP, 2. * HALF.y], 0., hi);
            }
            openings(
                s,
                Vec2::new(x - side * 0.5 * DEEP, 0.),
                Vec2::X * -side,
                4,
                hi,
            );
            openings(
                s,
                Vec2::new(x + side * 0.5 * DEEP, 0.),
                Vec2::X * side,
                4,
                hi,
            );
        } else {
            let z = side * (HALF.y - 0.5 * DEEP);
            s.block(BASALT, [0., z, 2. * (HALF.x - DEEP), DEEP], 0., hi);
            openings(
                s,
                Vec2::new(0., z - side * 0.5 * DEEP),
                Vec2::Y * -side,
                7,
                hi,
            );
            openings(
                s,
                Vec2::new(0., z + side * 0.5 * DEEP),
                Vec2::Y * side,
                7,
                hi,
            );
        }
    }
    // The court's stone stair and cistern.
    s.climb(
        PALE_BASALT,
        Vec3::new(-12., 0., -8.9),
        Vec3::new(-3., STOREY, -8.9),
        1.4,
        0.,
    );
    s.block(SHADOW, [8., 2., 3., 3.], 0., 0.62);
    s.ring(PALE_BASALT, Vec2::new(8., 2.), [1.6, 2.1], 0., 0.9);
}

/// Doors below and small windows above, along a wall's face at `p`, and the slabs that stick out
/// over them.
fn openings(s: &mut Site, p: Vec2, out: Vec2, n: usize, hi: f32) {
    if !s.near() {
        return;
    }
    let inner = p.dot(out) < 0.;
    let gap = 5.2;
    let lay = |u: f32, w: f32, deep: f32| {
        let at = p + out.perp() * u + out * 0.5 * deep;
        let size = (out * deep + out.perp() * w).abs();
        [at.x, at.y, size.x, size.y]
    };
    for i in 0..n {
        let u = gap * (i as f32 - 0.5 * (n as f32 - 1.));
        if inner && u.abs() > 0.1 {
            s.block(SHADOW, lay(u, 1., 0.06), 0., 2.);
            s.block(PALE_BASALT, lay(u, 1.7, 0.16), 2., 2.4);
        }
        if hi > STOREY + 2.6 {
            let y = STOREY + 1.3;
            s.block(SHADOW, lay(u, 0.7, 0.06), y, y + 1.);
            s.block(PALE_BASALT, lay(u, 1.3, 0.14), y + 1., y + 1.3);
        }
    }
    if hi > STOREY + 2.6 {
        let long = gap * n as f32;
        s.block(PALE_BASALT, lay(0., long, 0.3), STOREY + 0.1, STOREY + 0.35);
    }
}

/// `n` storeys, each with a window to every side and a boxed-out slot over the ground.
fn tower(s: &mut Site, n: usize, whole: bool) {
    let [x, z, l, w] = TOWER;
    let step = 2.75;
    s.block(BASALT, TOWER, 0., step * n as f32);
    for i in 1..n {
        let y = step * i as f32;
        s.block(PALE_BASALT, [x, z, l + 0.3, w + 0.3], y, y + 0.22);
        if s.near() {
            for out in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
                let at = Vec3::new(x, y + 0.8, z) + point(out * 0.5 * l, 0.);
                s.lights(SHADOW, at, out, [2., 2.], [0.6, 1.1]);
            }
        }
    }
    let y = step * (n as f32 - 1.);
    for side in [-1., 1.] {
        s.block(
            BASALT,
            [x + side * (0.5 * l + 0.4), z, 0.8, 1.5],
            y - 0.6,
            y + 1.5,
        );
    }
    if whole {
        s.teeth(BASALT, TOWER, step * n as f32, 1.4);
    }
}

fn ruin(s: &mut Site, propped: bool) {
    // The outer walls stand high; the rooms' inner walls and floors have mostly come down.
    let t = 1.;
    for side in [-1., 1.] {
        let z = side * (HALF.y - 0.5 * t);
        s.broken(BASALT, [0., z, 2. * HALF.x, t], 0., 5.6);
        let x = side * (HALF.x - 0.5 * t);
        if side < 0. {
            for k in [-1., 1.] {
                let long = HALF.y - 1.3;
                s.broken(BASALT, [x, k * (1.3 + 0.5 * long), t, long], 0., 5.4);
            }
            s.block(PALE_BASALT, [x, 0., t, 3.6], 2.8, 3.3);
        } else {
            s.broken(BASALT, [x, 0., t, 2. * HALF.y], 0., 4.6);
        }
        let z = side * (HALF.y - DEEP + 0.4);
        s.broken(PALE_BASALT, [0., z, 2. * (HALF.x - DEEP), 0.8], 0., 2.6);
        for i in 0..7 {
            let u = -18. + 6. * i as f32;
            s.broken(
                BASALT,
                [u, side * (HALF.y - 0.5 * DEEP), 0.8, DEEP - 1.8],
                0.,
                2.8,
            );
        }
    }
    tower(s, 5, false);
    let [x, z, l, _] = TOWER;
    s.block(BASALT, [x - 1.4, z, l - 2.8, l], 13.75, 14.8);
    let chapel = [-4., 25., 12.6, 18.];
    s.rooms_broken(BASALT, chapel, 0.8, 3.);
    s.block(PATCH, [-4., 25., 10.8, 16.2], 0., 0.62);
    if !propped {
        s.strewn(BASALT, [2., 0., 34., 18.], 0., s.steps(70, 30, 8), 1.3);
    }
    s.strewn(BASALT, [4., 0., 72., 66.], 0., s.steps(150, 60, 16), 1.2);
    if propped {
        // Grey cement holds the wall by the gate.
        for k in [-1., 1.] {
            let c = [150, 148, 142];
            s.taper(c, [-HALF.x - 0.7, 3.4 * k, 1.6, 1.2], 0., 4., [0.4, 1.]);
        }
    }
}
