//! The governor's palace at Grand-Bassam, sent from France in pieces and put up on the sand in 1893,
//! when the town was the capital: rooms inside a deep veranda, up out of the heat, with two flights of
//! steps to the door. It is a museum of dress now.
//!
//! `+z` is the front, to the south.
use super::*;

const CREAM_WALL: Colour = [232, 214, 170];
const TRIM: Colour = [244, 238, 224];
const SHUTTER: Colour = [94, 120, 112];
const SHEET: Colour = [150, 146, 140];
const RUST: Colour = [156, 104, 78];

const L: f32 = 23.;
const W: f32 = 14.6;
const FLOOR: f32 = 3.5;
const EAVES: f32 = 8.4;

pub(super) fn palace(s: &mut Site) {
    let now = s.phase == Some("now");
    s.with_finish(Finish::Plaster, |s| {
        s.block(CREAM_WALL, [0., 0., L - 4.6, W - 4.6], 0., EAVES);
        s.block(TRIM, [0., 0., L, W], FLOOR - 0.4, FLOOR);
        for (i, out) in WAYS.into_iter().enumerate() {
            let (long, deep) = if i % 2 == 0 { (W, L) } else { (L, W) };
            s.placed(Vec2::ZERO, facing(out), |s| {
                side(s, long, deep, i == 1 || out == Vec2::Y)
            });
        }
        let roof = if now { RUST } else { SHEET };
        s.block(TRIM, [0., 0., L + 1.4, W + 1.4], EAVES - 0.25, EAVES);
        s.taper(
            roof,
            [0., 0., L + 1.8, W + 1.8],
            EAVES,
            EAVES + 1.5,
            [L - 4., W - 4.],
        );
        s.taper(
            roof,
            [0., 0., L - 4., W - 4.],
            EAVES + 1.5,
            EAVES + 4.4,
            [L - W, 0.6],
        );
        // A ridge vent lets the hot air out.
        s.block(TRIM, [0., 0., L - W + 1., 1.4], EAVES + 4., EAVES + 4.9);
        s.taper(
            roof,
            [0., 0., L - W + 2., 2.6],
            EAVES + 4.9,
            EAVES + 5.6,
            [L - W + 1., 0.2],
        );
        flights(s);
    });
    for (x, z) in [
        (-17., 12.),
        (17., 13.),
        (-19., -5.),
        (19., -9.),
        (-9., 17.),
        (10., 17.5),
    ] {
        palm(s, Vec2::new(x, z), 9. + 4. * spread((x + 40.) as usize));
    }
}

/// One side of the veranda in a frame that looks along `+z`: piers with arches below, thin columns and
/// a railing above, and doors with shutters in the wall behind.
fn side(s: &mut Site, long: f32, deep: f32, front: bool) {
    let n = (long / 3.3).round() as usize;
    let gap = (long - 0.5) / n as f32;
    let z = 0.5 * deep - 0.3;
    for k in 0..=n {
        let x = gap * (k as f32 - 0.5 * n as f32);
        s.block(CREAM_WALL, [x, z, 0.6, 0.6], 0., FLOOR - 0.4);
        let line = [(0.12, FLOOR), (0.1, EAVES - 0.3)];
        s.post(TRIM, Vec2::new(x, z), &line, s.steps(8, 5, 4));
        if k == n {
            continue;
        }
        let mid = x + 0.5 * gap;
        if s.near() {
            let door = front && (mid.abs() < 0.5 * gap + 0.1);
            if !door {
                s.block(TRIM, [mid, z, gap - 0.2, 0.08], FLOOR + 0.95, FLOOR + 1.05);
                for i in 0..s.steps(7, 0, 0) {
                    let u = mid + (gap - 0.4) * ((i as f32 + 0.5) / 7. - 0.5);
                    s.rod(
                        TRIM,
                        Vec3::new(u, FLOOR, z),
                        Vec3::new(u, FLOOR + 1., z),
                        0.03,
                    );
                }
            }
            for lean in [-1., 1.] {
                let a = Vec3::new(mid + lean * (0.5 * gap - 0.1), EAVES - 1.2, z);
                s.rod(TRIM, a, Vec3::new(mid + lean * 0.4, EAVES - 0.3, z), 0.05);
            }
        }
        if mid.abs() < 0.5 * long - 2.6 {
            let at = Vec2::new(mid, 0.5 * deep - 2.3);
            s.panel(SHUTTER, at, Vec2::Y, [1.4, 2.8], FLOOR + 0.1);
            s.panel(SHADE, at, Vec2::Y, [1.4, 2.4], LOW - 0.5);
        }
    }
}

/// Two flights from the sand to one landing before the door.
fn flights(s: &mut Site) {
    let z = 0.5 * W + 1.4;
    s.block(CREAM_WALL, [0., z, 3.2, 2.6], 0., FLOOR);
    for side in [-1., 1.] {
        let a = Vec3::new(side * 7.4, 0., z + 0.4);
        s.climb(
            CREAM_WALL,
            a,
            Vec3::new(side * 1.6, FLOOR, z + 0.4),
            1.7,
            0.,
        );
        if s.near() {
            let foot = Vec3::new(side * 7.2, 1.3, z + 1.3);
            s.rod(TRIM, foot, Vec3::new(side * 1.6, FLOOR + 1., z + 1.3), 0.08);
            s.block(TRIM, [side * 7.3, z + 1.3, 0.4, 0.4], 0., 1.5);
        }
    }
    s.panel(
        SHADE,
        Vec2::new(0., z + 1.3),
        Vec2::Y,
        [1.5, 2.3],
        LOW - 0.5,
    );
}
