//! Chūson-ji's Konjikidō, a room covered inside and out with gold leaf, and the two bigger houses
//! that people built round it to keep the rain off. `+z` is the front, to the east.
use super::*;

const HALF: Vec2 = Vec2::new(30., 30.);
/// The walls of the golden hall, and where its floor is.
const WIDE: f32 = 5.5;
const FLOOR: f32 = LOW + 1.1;

pub(super) fn konjikido(s: &mut Site) {
    let state = s.phase.unwrap_or("now");
    s.block([106, 108, 74], [0., 0., 60., 60.], 0., LOW);
    s.block([176, 166, 144], [0., 20., 5., 20.], 0., LOW + 0.06);
    golden(s);
    match state {
        "gold" => {}
        "cover" => wooden_house(s),
        _ => concrete_house(s),
    }
    s.cedars(HALF - 3., 90, [20., 30.], |p| {
        let house = p.x.abs() < 14.5 && p.y > -14.5 && p.y < 14.5;
        (!house && p.x.abs() > if p.y > 0. { 11. } else { 5. }).then_some(LOW)
    });
}

/// The hall: three bays each way under a wooden roof cut to look like tiles. Its doors are open.
/// Eleven small gold gods stand on each of three altars, over the bodies of the lords who paid.
fn golden(s: &mut Site) {
    let h = 0.5 * WIDE;
    s.block(GRANITE, [0., 0., 8.4, 8.4], 0., LOW + 0.5);
    for i in 0..4 {
        for k in 0..4 {
            let q = [i, k].map(|k| (k as f32 / 3. - 0.5) * (WIDE - 0.3));
            s.block(GILT, [q[0], q[1], 0.3, 0.3], LOW + 0.4, FLOOR + 3.4);
        }
    }
    s.block(GILT, [0., 0., WIDE + 1.6, WIDE + 1.6], FLOOR - 0.2, FLOOR);
    s.block(GILT, [0., -h, WIDE, 0.16], FLOOR, FLOOR + 3.4);
    let bay = WIDE / 3.;
    for v in [-1., 1.] {
        s.block(GILT, [v * h, 0., 0.16, WIDE], FLOOR, FLOOR + 3.4);
        // The doors of the middle bay stand open against the walls beside it.
        s.block(GILT, [v * bay, h, bay, 0.16], FLOOR, FLOOR + 3.4);
        s.block(
            [236, 200, 104],
            [v * bay, h + 0.14, 0.86 * bay, 0.08],
            FLOOR + 0.1,
            FLOOR + 2.5,
        );
    }
    s.block(GILT, [0., h, bay, 0.16], FLOOR + 2.6, FLOOR + 3.4);
    s.block(
        GILT,
        [0., 0., WIDE + 0.5, WIDE + 0.5],
        FLOOR + 3.4,
        FLOOR + 3.7,
    );
    s.block(
        GILT,
        [0., 0., WIDE + 1.3, WIDE + 1.3],
        FLOOR + 3.7,
        FLOOR + 4.,
    );
    s.hosho(
        shingles([122, 100, 76]),
        Vec2::ZERO,
        Vec2::splat(h + 1.9),
        0.,
        [FLOOR + 4., 2.4],
    );
    let jewel = [
        (0.42, FLOOR + 6.1),
        (0.42, FLOOR + 6.4),
        (0.2, FLOOR + 6.5),
        (0.26, FLOOR + 6.7),
        (0., FLOOR + 7.),
    ];
    s.post([122, 100, 76], Vec2::ZERO, &jewel, s.steps(8, 6, 4));
    // The altars: one in the middle, one in each back corner.
    for (x, z) in [(0., -0.5), (-1.75, -1.7), (1.75, -1.7)] {
        s.block([196, 150, 64], [x, z, 1.5, 1.2], FLOOR, FLOOR + 0.7);
        if s.near() {
            s.seated(GILT, Vec2::new(x, z), Vec2::Y, FLOOR + 0.8, 0.8);
            for u in [-0.55, -0.32, 0.32, 0.55] {
                let q = Vec2::new(x + u, z + 0.3 - 0.4 * u.abs());
                s.standing(GILT, q, Vec2::Y, FLOOR + 0.7, 0.62);
            }
        }
    }
    let half = Vec3::new(h, 1.7, h);
    let at = Vec3::new(0., FLOOR + 1.7, 0.);
    s.m.light(at, 5., [at - half, at + half]);
}

/// A roof of thin boards or copper, all of one colour.
fn shingles(roof: Colour) -> Style {
    Style {
        roof,
        trim: roof,
        ..SHRINE
    }
}

/// The house of 1288: bare boards, and one door that is always open.
fn wooden_house(s: &mut Site) {
    let old = [118, 100, 80];
    let (h, tall) = (6.8, FLOOR + 7.4);
    for i in 0..=5 {
        let u = 2. * h * (i as f32 / 5. - 0.5);
        for v in [-h, h] {
            s.block(old, [u, v, 0.5, 0.5], 0., tall);
            s.block(old, [v, u, 0.5, 0.5], 0., tall);
        }
    }
    let boards = [142, 120, 94];
    s.block(boards, [0., -h, 2. * h, 0.24], 0., tall);
    for v in [-1., 1.] {
        s.block(boards, [v * h, 0., 0.24, 2. * h], 0., tall);
        s.block(boards, [v * 4.4, h, 4.8, 0.24], 0., tall);
    }
    s.block(boards, [0., h, 4., 0.24], LOW + 3.6, tall);
    s.block(old, [0., 0., 2. * h + 1.4, 2. * h + 1.4], tall, tall + 0.6);
    s.hosho(
        shingles([104, 90, 74]),
        Vec2::ZERO,
        Vec2::splat(h + 2.4),
        0.,
        [tall + 0.6, 4.6],
    );
    house_light(s, Vec3::new(h, 0.5 * (tall - LOW), h));
}

/// The house of 1965: concrete, with a roof that is trying to look like the others.
fn concrete_house(s: &mut Site) {
    let (l, w, top) = (10., 9.4, FLOOR + 7.8);
    let c = [206, 200, 186];
    s.block(
        GRANITE,
        [0., 0.6, 2. * l + 1.6, 2. * w + 2.8],
        0.,
        LOW + 0.3,
    );
    s.block(c, [0., -w, 2. * l, 0.4], 0., top);
    for v in [-1., 1.] {
        s.block(c, [v * l, 0., 0.4, 2. * w], 0., top);
        s.block(c, [v * (0.5 * l + 1.1), w, l - 2.2, 0.4], 0., top);
        for i in 0..5 {
            let u = 1.6 * w * (i as f32 / 4. - 0.5);
            s.block(WOOD, [v * (l + 0.24), u, 0.2, 0.5], LOW, top);
        }
    }
    s.block(c, [0., w, 4.6, 0.4], LOW + 3.4, top);
    // The way in has a small roof of its own.
    for x in [-2.6, 2.6] {
        s.block(WOOD, [x, w + 3.2, 0.36, 0.36], 0., LOW + 3.4);
    }
    s.block([82, 92, 88], [0., w + 1.9, 7., 3.8], LOW + 3.4, LOW + 3.8);
    s.block(
        [156, 136, 108],
        [0., 0., 2. * l + 0.6, 2. * w + 0.6],
        top,
        top + 0.7,
    );
    s.hosho(
        shingles([82, 92, 88]),
        Vec2::ZERO,
        Vec2::new(l + 2.4, w + 2.4),
        3.,
        [top + 0.7, 4.8],
    );
    s.ridge([82, 92, 88], Vec2::ZERO, 3., top + 5.5, 0.6);
    house_light(s, Vec3::new(l, 0.5 * (top - LOW), w));
}

fn house_light(s: &mut Site, half: Vec3) {
    let at = Vec3::new(0., LOW + half.y, 0.5 * WIDE + 1.6);
    let mid = Vec3::new(0., LOW + half.y, 0.);
    s.m.light(at, 13., [mid - half, mid + half]);
}
