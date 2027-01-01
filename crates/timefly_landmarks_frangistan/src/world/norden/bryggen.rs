//! Bryggen, the wharf in Bergen where German merchants lived and bought dried fish. They weren't allowed a
//! fire for warmth in the houses, or wives. `+z` looks out over the harbour; the rows run back from it.
use super::*;

const PAINT: [Colour; 7] = [
    [196, 78, 54],
    [226, 168, 72],
    [234, 226, 206],
    [168, 62, 50],
    [214, 142, 66],
    [186, 98, 62],
    [224, 200, 142],
];
const TARRED: Colour = [118, 84, 62];
const PLANKS: Colour = [160, 134, 104];

pub(super) fn wharf(s: &mut Site) {
    let phase = s.phase;
    let old = phase == Some("kontor");
    // The wharf itself, all planks.
    s.block(
        if old { PLANKS } else { FLAGS },
        [0., 9., 96., 18.],
        0.,
        0.63,
    );
    for i in 0..9 {
        let x = -40. + 10. * i as f32;
        let north = i < 4;
        if north && phase == Some("burnt") {
            continue;
        }
        let paint = if old { TARRED } else { PAINT[(i * 3) % 7] };
        row(s, x, paint, old, north && phase == Some("now"));
    }
    match phase {
        Some("burnt") => dig(s),
        Some("now") => {
            folk(
                s,
                &[
                    (-10., 6.),
                    (-9., 7.),
                    (12., 5.),
                    (30., 8.),
                    (31., 7.),
                    (32., 8.6),
                    (-30., 6.),
                ],
                0.63,
            );
            for x in [2., 20.] {
                s.post(
                    OAK,
                    Vec2::new(x, 10.),
                    &[(0.1, 0.5), (0.9, 1.3), (0.9, 1.4), (0., 1.42)],
                    8,
                );
            }
        }
        _ => {
            fish(s);
            folk(
                s,
                &[
                    (-10., 6.),
                    (-9., 7.),
                    (12., 5.),
                    (30., 8.),
                    (31., 7.),
                    (-24., 9.),
                    (4., 12.),
                ],
                0.63,
            );
            // Cranes with a long arm, one before each yard.
            for x in [-25., 5., 35.] {
                s.block(OAK, [x, 13., 0.6, 0.6], 0.4, 7.);
                s.beam(OAK, Vec3::new(x, 6.6, 9.), Vec3::new(x, 9.4, 20.), 0.3);
                s.rod(DARK, Vec3::new(x, 9.3, 19.8), Vec3::new(x, 3., 19.8), 0.05);
            }
        }
    }
}

/// One merchant's house: a painted gable to the harbour, and behind it a long row over a gallery.
fn row(s: &mut Site, x: f32, paint: Colour, old: bool, rebuilt: bool) {
    let w = 7.6;
    let [eaves, ridge] = if old { [7., 11.] } else { [8.6, 13.4] };
    let front = [x, -7., w, 14.];
    s.block(STONE, [x, -29., w + 0.2, 58.2], 0., 0.8);
    s.block(paint, front, 0.7, eaves);
    s.gabled(paint, front, [eaves - 0.05, ridge - 0.3]);
    s.ridged(TILES, [x, -7., w + 0.7, 14.8], eaves, ridge - eaves);
    let back = if rebuilt { [142, 104, 76] } else { TARRED };
    let c = [x - 0.8, -36., w - 1.8, 44.];
    s.block(back, c, 0.7, eaves - 1.4);
    s.gabled(back, c, [eaves - 1.45, ridge - 1.6]);
    s.ridged(
        TILES,
        [x - 0.8, -36., w - 1.2, 44.6],
        eaves - 1.4,
        ridge - eaves - 0.2,
    );
    // The gallery upstairs, over the lane.
    s.block(LOG, [x + 2.9, -36., 1.6, 43.], 3.5, 3.8);
    if s.near() {
        for i in 0..8 {
            s.block(
                OAK,
                [x + 3.5, -56. + 5.8 * i as f32, 0.24, 0.24],
                0.5,
                eaves - 1.4,
            );
        }
        s.beam(
            OAK,
            Vec3::new(x + 3.5, 4.8, -57.),
            Vec3::new(x + 3.5, 4.8, -15.),
            0.12,
        );
        for (k, y) in [1.6, 4.4, 7.].into_iter().enumerate() {
            if old && k == 2 {
                continue;
            }
            for dx in [-2.4, 0., 2.4] {
                if k == 0 && dx == 0. {
                    s.square_pane(OAK, Vec3::new(x, 0.7, 0.04), Vec2::Y, [1.6, 2.7]);
                    continue;
                }
                s.square_pane(
                    WHITE,
                    Vec3::new(x + dx, y - 0.15, 0.03),
                    Vec2::Y,
                    [1.5, 1.8],
                );
                s.square_pane(PANE, Vec3::new(x + dx, y, 0.07), Vec2::Y, [1.1, 1.5]);
            }
        }
    }
    // The hatch under the point of the gable, and the beam to pull things up to it.
    s.square_pane(OAK, Vec3::new(x, eaves + 0.6, 0.05), Vec2::Y, [1.5, 1.9]);
    s.beam(
        OAK,
        Vec3::new(x, ridge - 1.3, -1.),
        Vec3::new(x, ridge - 1.3, 1.8),
        0.22,
    );
}

/// Dried cod in heaps, which is what all this was for.
fn fish(s: &mut Site) {
    for (i, x) in [-34., -16., 14., 24., 42.].into_iter().enumerate() {
        for k in 0..3 {
            s.block(
                [206, 188, 146],
                [
                    x + 0.3 * k as f32,
                    4. + (i % 2) as f32,
                    2.6 - 0.5 * k as f32,
                    1.6,
                ],
                0.5 + 0.7 * k as f32,
                1.3 + 0.7 * k as f32,
            );
        }
        s.post(
            LOG,
            Vec2::new(x + 3., 5.),
            &[(0.45, 0.5), (0.55, 1.1), (0.45, 1.7), (0., 1.71)],
            8,
        );
    }
}

/// The hole after the fire of 1955, where they dug for thirteen years and found letters on sticks.
fn dig(s: &mut Site) {
    s.block([128, 108, 84], [-26., -30., 40., 58.], 0., 0.63);
    for i in 0..6 {
        for j in 0..7 {
            if (i * 5 + j * 3) % 4 == 0 {
                continue;
            }
            let [x, z] = [-42. + 6.4 * i as f32, -54. + 8. * j as f32];
            s.block(TARRED, [x, z, 5.4, 0.4], 0.4, 1.);
            s.block(TARRED, [x - 2.6, z + 3., 0.4, 6.], 0.4, 0.95);
        }
    }
    for x in [-45., -26., -7.] {
        s.block(LOG, [x, 0.5, 0.3, 0.3], 0., 2.6);
    }
    s.block(LOG, [-26., 0.5, 38., 0.16], 1., 2.2);
    folk(
        s,
        &[
            (-30., -20.),
            (-28., -21.),
            (-20., -36.),
            (-36., -44.),
            (12., 6.),
            (14., 7.),
        ],
        0.63,
    );
}
