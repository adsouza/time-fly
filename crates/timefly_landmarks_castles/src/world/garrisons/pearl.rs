//! Pearl Harbor: the white memorial across the wreck of the battleship Arizona, and the battleship
//! Missouri, moored to watch over her. The wreck itself is one of the game's shipwrecks
//! (`data/landmarks/wrecks.json`). `+x` is north-east along Battleship Row, and `+z` out over the
//! channel.
use super::*;

const WHITEWASH: Colour = [240, 240, 236];
const RUST: Colour = [122, 74, 54];
const QUAY: Colour = [214, 210, 198];
const HAZE: Colour = [140, 149, 154];
const DECK: Colour = [172, 146, 110];
const BOOT: Colour = [52, 55, 58];
const KEEL: Colour = [112, 58, 50];
const STRIPE: Colour = [178, 42, 52];
const LINEN: Colour = [236, 232, 222];
const CANTON: Colour = [44, 58, 110];

const BED: f32 = -9.;

/// A cut across a hull: along the ship, half the deck's width, half the width at the waterline and
/// at the bilge, and the deck's height.
type Rib = [f32; 5];

/// A hull through `ribs` from stern to bow, `draught` deep, with its paint from the keel up.
fn hull(s: &mut Site, ribs: &[Rib], draught: f32, paint: [Colour; 3], deck: Colour) {
    let line = |r: &Rib, k: usize, side: f32| {
        let [x, top, water, bilge, high] = *r;
        let (z, y) = [(bilge, -draught), (water, -0.6), (water, 0.6), (top, high)][k];
        Vec3::new(x, y, side * z)
    };
    for w in ribs.windows(2) {
        let (a, b) = (&w[0], &w[1]);
        for side in [-1., 1.] {
            for (k, c) in paint.into_iter().enumerate() {
                let ring = [
                    line(a, k, side),
                    line(b, k, side),
                    line(b, k + 1, side),
                    line(a, k + 1, side),
                ];
                for half in [[0, 1, 2], [0, 2, 3]] {
                    face(s.m.part(c), &half.map(|i| ring[i]), Vec3::Z * side);
                }
            }
        }
        for (k, c, up) in [(0, paint[0], Vec3::NEG_Y), (3, deck, Vec3::Y)] {
            let ring = [
                line(a, k, -1.),
                line(b, k, -1.),
                line(b, k, 1.),
                line(a, k, 1.),
            ];
            face(s.m.part(c), &ring, up);
        }
        let high = 0.5 * (a[4] + b[4]);
        let wide = 0.5 * (a[1] + b[1]) + 0.5 * (a[2] + b[2]);
        let mid = Vec3::new(0.5 * (a[0] + b[0]), 0.5 * (high - draught), 0.);
        s.m.collide(mid, Vec3::new(b[0] - a[0], high + draught, wide.max(0.4)));
    }
    for (r, out) in [(&ribs[0], Vec3::NEG_X), (&ribs[ribs.len() - 1], Vec3::X)] {
        for (k, c) in paint.into_iter().enumerate() {
            let ring = [
                line(r, k, -1.),
                line(r, k, 1.),
                line(r, k + 1, 1.),
                line(r, k + 1, -1.),
            ];
            face(s.m.part(c), &ring, out);
        }
    }
}

/// The Stars and Stripes on a staff.
fn colours(s: &mut Site, foot: Vec3, high: f32, wide: f32) {
    s.rod(LINEN, foot, foot + Vec3::Y * high, 0.12);
    let tall = 0.55 * wide;
    let lo = foot.y + high - tall - 0.1;
    let n = s.steps(13, 7, 3);
    for i in 0..n {
        let y = lo + tall * i as f32 / n as f32;
        let c = if i % 2 == 0 { STRIPE } else { LINEN };
        s.block(
            c,
            [foot.x - 0.1 - 0.5 * wide, foot.z, wide, 0.05],
            y,
            y + tall / n as f32,
        );
    }
    let blue = [foot.x - 0.1 - 0.2 * wide, foot.z, 0.4 * wide, 0.09];
    s.block(CANTON, blue, lo + 0.46 * tall, lo + tall);
}

/// The Arizona on the harbour's floor, her deck awash, and from 1962 the memorial across her.
pub(super) fn arizona(s: &mut Site) {
    let memorial = s.phase != Some("flag");
    // White quays where the battleships lay, and buoys at the wreck's two ends.
    for x in [-62., 14.] {
        s.with_finish(Finish::Stone, |s| {
            s.block(QUAY, [x, -34., 11.6, 11.6], BED, 3.2);
            s.block(WHITEWASH, [x, -34., 12.2, 12.2], 3.2, 3.9);
        });
    }
    for x in [-117., 78.] {
        s.post(
            WHITEWASH,
            Vec2::new(x, 0.),
            &[(1.2, -1.), (1.2, 0.9), (0.4, 1.4), (0., 1.5)],
            10,
        );
    }
    if memorial {
        hall(s);
        colours(s, Vec3::new(9.4, BED, -3.), 27., 5.6);
    } else {
        // A platform and a flag, from 1950.
        s.block(DECK, [2., 0., 9., 7.], 1.5, 1.9);
        for (x, z) in [(-1.8, -3.), (5.8, -3.), (-1.8, 3.), (5.8, 3.)] {
            s.rod(RUST, Vec3::new(x, -5., z), Vec3::new(x, 1.6, z), 0.18);
        }
        colours(s, Vec3::new(2., 1.8, 0.), 14., 4.6);
    }
}

/// The memorial: a white hall 56 m long over the wreck and not touching it, whose roof sinks in
/// the middle and rises at both ends.
fn hall(s: &mut Site) {
    const HALF: f32 = 28.;
    const FLOOR: f32 = 2.4;
    let wide = |t: f32| 4.1 + 1.5 * t * t;
    let roof = |t: f32| FLOOR + 3.6 + 3. * t * t;
    let foot = |t: f32| FLOOR - 1. - 0.5 * t * t;
    // It runs across the ship, along `z`.
    let n = s.steps(24, 12, 8);
    let at = |i: usize| 2. * i as f32 / n as f32 - 1.;
    for i in 0..n {
        let (a, b) = (at(i), at(i + 1));
        let mid = 0.5 * (a + b);
        let plan = [(-1., a), (-1., b), (1., b), (1., a)]
            .map(|(side, t)| Vec2::new(side * wide(t), HALF * t));
        s.polygon(WHITEWASH, &plan, foot(mid), FLOOR);
        // Open to the sky between the ribs in the middle.
        let open = mid.abs() < 0.42;
        if !open || i % 2 == 0 {
            s.polygon(WHITEWASH, &plan, roof(mid), roof(mid) + 0.45);
        }
        for side in [-1., 1.] {
            let [p, q] = [a, b].map(|t| Vec2::new(side * (wide(t) - 0.2), HALF * t));
            if open {
                s.strip(WHITEWASH, [p, q], [FLOOR, FLOOR + 0.9], 0.4);
                s.strip(WHITEWASH, [p, q], [roof(mid) - 0.7, roof(mid)], 0.4);
                if i % 2 == 0 {
                    let rib = p.lerp(q, 0.5);
                    s.block(WHITEWASH, [rib.x, rib.y, 0.4, 0.8], FLOOR, roof(mid));
                }
            } else {
                s.strip(WHITEWASH, [p, q], [FLOOR, roof(mid)], 0.4);
            }
        }
    }
    // The end toward the landing is the door; the far one is the wall of names.
    let end = roof(1.);
    let z = HALF - 0.2;
    s.block(WHITEWASH, [0., -z, 2. * wide(1.) - 0.4, 0.5], FLOOR, end);
    s.block(
        [198, 196, 190],
        [0., 0.3 - z, 8.4, 0.2],
        FLOOR + 0.4,
        end - 1.2,
    );
    for side in [-1., 1.] {
        s.block(WHITEWASH, [side * 3.7, z, 3.6, 0.5], FLOOR, end);
    }
    s.block(WHITEWASH, [0., z, 3.8, 0.5], FLOOR + 3.4, end);
    // Two long beams on piles either side of the ship, and the landing.
    for side in [-1., 1.] {
        s.block(QUAY, [0., side * 19.5, 12., 2.2], 0.6, FLOOR - 1.);
        for x in [-4.6, 4.6] {
            s.block(QUAY, [x, side * 19.5, 1.3, 1.3], BED, 0.6);
        }
    }
    s.block(QUAY, [0., HALF + 2.2, 4., 4.8], FLOOR - 0.6, FLOOR);
    s.block(QUAY, [-6., HALF + 9., 26., 8.8], 0.9, 1.5);
    s.block(QUAY, [0., HALF + 4.6, 3.6, 1.6], 0.9, FLOOR - 0.5);
    for x in [-17., -6., 5.] {
        s.block(QUAY, [x, HALF + 9., 1.4, 1.4], BED, 0.9);
    }
    for i in 0..s.steps(10, 4, 0) {
        let z = 11. * (spread(i * 7 + 2) * 2. - 1.);
        let p = Vec2::new(2.2 * (spread(i * 13) * 2. - 1.), z);
        s.figure([LINEN, STRIPE, CANTON][i % 3], p, FLOOR, 1.7);
    }
}

/// The Missouri, 270 m long, her bow toward the memorial.
pub(super) fn missouri(s: &mut Site) {
    const RIBS: [Rib; 12] = [
        [-135., 4.5, 1.2, 0.3, 6.6],
        [-126., 9., 7.2, 0.8, 6.5],
        [-108., 13.4, 12.2, 5.6, 6.4],
        [-80., 16.2, 15.8, 13., 6.4],
        [-40., 16.5, 16.5, 15.4, 6.5],
        [10., 16.5, 16.5, 15.4, 6.9],
        [40., 14.8, 14.4, 12.4, 7.4],
        [70., 10.8, 9.4, 6.8, 8.3],
        [95., 7.4, 5., 2.6, 9.4],
        [115., 5., 2.4, 0.9, 10.3],
        [130., 2.4, 0.7, 0.3, 11.1],
        [135.6, 0.4, 0.2, 0.1, 11.4],
    ];
    s.with_finish(Finish::PaintedSteel, |s| {
        hull(s, &RIBS, 8.8, [KEEL, BOOT, HAZE], DECK);
        superstructure(s);
        for (x, y, way) in [(56., 8., 1.), (32., 10.8, 1.), (-62., 6.6, -1.)] {
            turret(s, Vec2::new(x, 0.), y, way);
        }
    });
    colours(s, Vec3::new(-131., 6.6, 0.), 9., 5.);
}

/// The tower, the two funnels, the masts and the ten small turrets.
fn superstructure(s: &mut Site) {
    let v = Vec2::new;
    let house = [
        [-46., -9.],
        [22., -9.],
        [30., -4.],
        [30., 4.],
        [22., 9.],
        [-46., 9.],
    ];
    s.polygon(HAZE, &house.map(Vec2::from), 6.4, 11.4);
    s.block(HAZE, [-8., 0., 62., 12.], 11.4, 14.6);
    let bridge = [
        [2., -5.],
        [18., -5.],
        [22., -2.],
        [22., 2.],
        [18., 5.],
        [2., 5.],
    ];
    s.polygon(HAZE, &bridge.map(Vec2::from), 14.6, 21.);
    s.block(GLASS, [13., 0., 18.4, 9.], 21., 22.2);
    s.block(HAZE, [11.5, 0., 16., 8.], 22.2, 23.);
    s.taper(HAZE, [9., 0., 7., 6.], 23., 34., [4., 4.]);
    s.block(HAZE, [9., 0., 4., 11.], 34., 36.2);
    // Fore and aft funnels, each with a black cap.
    for (x, tall) in [(-6., 28.), (-32., 26.)] {
        s.taper(HAZE, [x, 0., 11., 8.], 14.6, tall, [8.4, 6.]);
        s.block(BOOT, [x, 0., 8.8, 6.4], tall, tall + 1.4);
    }
    s.taper(HAZE, [-20., 0., 6., 6.], 14.6, 24., [3., 3.]);
    s.post(
        HAZE,
        v(-20., 0.),
        &[(1.9, 24.), (1.9, 26.4), (0., 27.4)],
        10,
    );
    s.block(HAZE, [-45., 0., 8., 8.], 11.4, 19.);
    s.post(
        HAZE,
        v(-45., 0.),
        &[(1.9, 19.), (1.9, 21.4), (0., 22.4)],
        10,
    );
    s.beam(HAZE, Vec3::new(8., 36., 0.), Vec3::new(8., 50., 0.), 0.3);
    if !s.near() {
        return;
    }
    s.rod(HAZE, Vec3::new(8., 44., -6.), Vec3::new(8., 44., 6.), 0.14);
    s.beam(
        HAZE,
        Vec3::new(-29., 27., 0.),
        Vec3::new(-29., 43., 0.),
        0.26,
    );
    for side in [-1., 1.] {
        for (i, x) in [-38., -22., -6., 10., 21.].into_iter().enumerate() {
            let z = side * if i % 2 == 0 { 12.2 } else { 11.4 };
            s.block(
                HAZE,
                [x, z, 5., 4.],
                6.4,
                if i % 2 == 0 { 9.8 } else { 12. },
            );
            let y = if i % 2 == 0 { 8.6 } else { 10.8 };
            for k in [-0.7, 0.7] {
                let a = Vec3::new(x + k, y, z + side * 1.8);
                s.rod(HAZE, a, a + Vec3::new(0., 0.5, side * 4.6), 0.12);
            }
        }
    }
    // The gangway to the pier on Ford Island's side.
    s.beam(
        LINEN,
        Vec3::new(-30., 6.6, -16.),
        Vec3::new(-30., 3., -27.),
        0.5,
    );
}

/// A turret of three great guns on its barbette, which point along `way`.
fn turret(s: &mut Site, p: Vec2, y: f32, way: f32) {
    s.post(HAZE, p, &[(5.8, 5.), (5.8, y + 0.4)], s.steps(20, 12, 8));
    let ring = [
        [-7., -5.],
        [-5., -6.4],
        [5., -5.8],
        [7.6, -4.],
        [7.6, 4.],
        [5., 5.8],
        [-5., 6.4],
        [-7., 5.],
    ];
    s.polygon(
        HAZE,
        &ring.map(|[x, z]| p + Vec2::new(way * x, z)),
        y + 0.4,
        y + 3.8,
    );
    for z in [-3., 0., 3.] {
        let a = Vec3::new(p.x + way * 7., y + 2.3, p.y + z);
        let b = a + Vec3::new(way * 16.5, 1.2, 0.);
        s.rod(HAZE, a, a.lerp(b, 0.45), 0.62);
        s.beam(HAZE, a, b, 0.42);
    }
}
