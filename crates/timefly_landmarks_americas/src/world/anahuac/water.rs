//! Two works for water: Padre Tembleque's arcade over the ravine at Tepeyahualco, and the Purrón
//! Dam in the desert valley of Tehuacán.
use super::*;

/// The arcade's length, its number of arches and the height of its channel over the ravine's bed.
/// `+x` runs along the bearing of 6 degrees.
const LONG: f32 = 905.;
const ARCHES: usize = 68;
const CHANNEL: f32 = 38.75;
const RUBBLE: Colour = [178, 152, 122];
const LINED: Colour = [206, 188, 160];
const RAN: Colour = [70, 128, 146];

/// The ground above the ravine's bed at distances along the arcade from its middle.
const GROUND: [(f32, f32); 15] = [
    (-453., 41.),
    (-410., 36.),
    (-350., 28.),
    (-290., 21.),
    (-230., 15.),
    (-170., 10.),
    (-110., 4.),
    (-50., 5.),
    (10., 12.),
    (70., 19.),
    (130., 23.),
    (190., 26.),
    (310., 33.),
    (370., 35.),
    (453., 39.),
];

fn ground(u: f32) -> f32 {
    let i = GROUND
        .partition_point(|g| g.0 < u)
        .clamp(1, GROUND.len() - 1);
    let [(a, y), (b, z)] = [GROUND[i - 1], GROUND[i]];
    y + (z - y) * ((u - a) / (b - a)).clamp(0., 1.)
}

pub(super) fn aqueduct(s: &mut Site) {
    let pitch = LONG / ARCHES as f32;
    let (pier, thick) = (3.2, 1.9);
    let span = pitch - pier;
    let crown = CHANNEL - 1.9;
    // How deep the piers go: below the ground wherever the game draws it a little lower.
    let foot = |u: f32| (ground(u) - 7.).max(0.);
    for i in 0..ARCHES {
        let x = pitch * (i as f32 + 0.5) - 0.5 * LONG;
        let spring = crown - 0.5 * span;
        if foot(x) > spring - 0.5 {
            s.block(RUBBLE, [x, 0., pitch, thick], foot(x), CHANNEL - 0.6);
            continue;
        }
        s.arch_bay(
            RUBBLE,
            [x, 0., span, thick],
            spring,
            0.5 * span,
            CHANNEL - 0.6,
        );
        // The tallest arches have a second one part of the way up.
        let deep = spring - foot(x);
        if deep > 23. {
            let y = foot(x) + 0.42 * deep;
            s.arch_bay(RUBBLE, [x, 0., span, 0.8 * thick], y, 3.6, y + 5.);
        }
        for side in [-1., 1.] {
            let u = x + side * 0.25 * (pitch + span);
            let lo = foot(x + side * 0.5 * pitch);
            // Each pier stands out a little toward its foot.
            let (l, mid) = (0.5 * pier, 0.55 * (spring - lo) + lo);
            s.taper(RUBBLE, [u, 0., l, thick + 1.5], lo, mid, [l, thick + 0.4]);
            s.block(RUBBLE, [u, 0., l, thick + 0.02], mid, CHANNEL - 0.6);
        }
    }
    // The channel along the top, between two low walls.
    let wet = s.phase == Some("water");
    let bed = if wet { RAN } else { LINED };
    let n = 24;
    let l = LONG / n as f32;
    for i in 0..n {
        let x = l * (i as f32 + 0.5) - 0.5 * LONG;
        s.block(bed, [x, 0., l, 0.6], CHANNEL - 0.6, CHANNEL - 0.2);
        for side in [-1., 1.] {
            s.block(LINED, [x, side * 0.7, l, 0.6], CHANNEL - 0.6, CHANNEL);
        }
    }
    if s.phase == Some("dry") && s.near() {
        // Prickly pear and grass have taken root in the mortar.
        for i in 0..90 {
            let x = LONG * (spread(i * 7 + 2) - 0.5);
            let z = 0.6 * (spread(i * 5) - 0.5);
            let h = 0.4 + 0.9 * spread(i + 60);
            s.taper(
                GRASS,
                [x, z, 1. + h, 1.1],
                CHANNEL - 0.3,
                CHANNEL - 0.3 + h,
                [0.3, 0.3],
            );
        }
    }
}

/// The dam's length and its full width, across the valley. `+x` runs upstream, to the east.
const DAM: [f32; 2] = [104., 396.];
const PEBBLE: Colour = [142, 134, 118];
const SLAB: Colour = [198, 190, 170];
const RED_STONE: Colour = [162, 104, 80];
const EARTHEN: Colour = [170, 146, 110];
const POND: Colour = [96, 128, 120];
const CACTUS: Colour = [88, 116, 78];

pub(super) fn dam(s: &mut Site) {
    match s.phase {
        Some("first") => {
            // The first bank closed only part of the valley.
            s.taper(EARTHEN, [0., -40., 9., 175.], 0., 2.8, [4., 172.]);
            s.taper(PEBBLE, [-3.4, -40., 5., 175.2], 0., 2.5, [2.4, 172.2]);
            s.taper(POND, [26., -40., 42., 150.], 0., 0.7, [40., 146.]);
        }
        Some("high") => {
            for i in 0..4 {
                let (k, lo) = (13. * i as f32, 4.5 * i as f32);
                let at = [2. + 0.2 * k, 0., DAM[0] - 6. - k, DAM[1] - 0.5 * k];
                let c = if i % 2 == 0 { SLAB } else { RED_STONE };
                s.taper(c, at, lo, lo + 4.5, [at[2] - 4., at[3] - 2.]);
            }
            s.block(EARTHEN, [8., 0., 34., 360.], 18., 18.3);
            // The cells of stacked cobbles, waiting for their fill, at the south end.
            for j in 0..9 {
                let z = 60. + 14. * j as f32;
                s.rooms_left(PEBBLE, [8., z, 30., 12.], [4, 1], 0.7, [18.3, 1.1]);
            }
        }
        Some("pyramid") => {
            bank(s, [-198., 198.]);
            for i in 0..3 {
                let k = 5. * i as f32;
                let lo = 21. + 1.6 * i as f32;
                s.taper(
                    SLAB,
                    [2., -30., 22. - k, 26. - k],
                    lo,
                    lo + 1.7,
                    [20.6 - k, 24.6 - k],
                );
            }
            s.climb(
                SLAB,
                Vec3::new(-11., 21., -30.),
                Vec3::new(-3., 25.85, -30.),
                5.,
                20.5,
            );
            for z in [-62., 14., 40., 71.] {
                let door = [[0.9, 1.6], [0.; 2], [0.; 2], [0.; 2]];
                s.room(EARTH, [2., z, 5., 6.], 0.3, [21., 23.2], door);
                s.thatched([2., z, 6.4, 7.4], [23.1, 2.4]);
            }
        }
        _ => {
            // A stream has cut the bank in two and laid its layers bare.
            bank(s, [-198., -72.]);
            bank(s, [-54., 198.]);
            s.taper(SLAB, [2., -30., 20., 24.], 21., 25., [5., 6.]);
        }
    }
    cacti(s);
}

/// The whole bank between two distances along it: layers of cobble, lime, slabs and gravel, with
/// thorn grown over all but the ends.
fn bank(s: &mut Site, [a, b]: [f32; 2]) {
    let layers = [
        (0., 8., PEBBLE),
        (8., 9.4, SLAB),
        (9.4, 14., RED_STONE),
        (14., 18.4, SLAB),
        (18.4, 21., EARTHEN),
    ];
    let wide = |y: f32| DAM[0] - 3.6 * y;
    let (mid, long) = (0.5 * (a + b), b - a);
    for (lo, hi, c) in layers {
        s.taper(c, [0., mid, wide(lo), long], lo, hi, [wide(hi), long]);
    }
    // The growth is a skin over the layers, short of their ends.
    let skin = long - 3.;
    s.taper(
        THORN,
        [0., mid, wide(0.) + 1.2, skin],
        0.,
        20.9,
        [wide(20.9) + 1.2, skin],
    );
}

/// Columns of cactus up to 10 m tall over the valley floor, some with arms.
fn cacti(s: &mut Site) {
    let trees = s.steps(150, 90, 40);
    for i in 0..trees {
        let west = i % 5 < 3;
        let x = if west {
            -58. - 24. * spread(i * 3)
        } else {
            60. + 22. * spread(i * 3)
        };
        let p = Vec2::new(x, 400. * (spread(i * 7 + 4) - 0.5));
        let h = 4.5 + 5.5 * spread(i * 5 + 9);
        let r = 0.2 + 0.02 * h;
        s.post(CACTUS, p, &[(0.8 * r, 0.), (r, 0.5 * h), (0.3 * r, h)], 5);
        if i % 4 == 0 && s.near() {
            for side in [-1., 1.] {
                let q = p + Vec2::new(0.2, 0.9 * side);
                s.rod(CACTUS, point(p, 0.4 * h), point(q, 0.48 * h), 0.16);
                s.rod(CACTUS, point(q, 0.47 * h), point(q, 0.8 * h), 0.18);
            }
        }
    }
}
