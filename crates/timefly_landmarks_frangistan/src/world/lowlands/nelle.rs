//! The Van Nelle factory: tobacco at the high end, coffee in the middle, tea at the low one, all behind
//! glass, with glass bridges that carried the packets across the road to the boats. The goods came in at
//! the top and went down a floor at each step. `+x` runs from tobacco to tea; `+z` is the road.
use super::*;

const WHITE: Colour = [226, 226, 220];
const GLASS: Colour = [112, 142, 158];
const BAR: Colour = [178, 184, 186];
const FLOOR: f32 = 3.5;
/// Each block's middle, half length and floors.
const BLOCKS: [(f32, f32, usize); 3] = [(-38., 43., 8), (43., 38., 6), (114., 33., 4)];

pub(super) fn factory(s: &mut Site) {
    s.block(FLAGS, [32., 24., 236., 22.], 0., LOW);
    for (x, half, floors) in BLOCKS {
        bay(s, [x, 0., 2. * half, 19.], floors);
    }
    // The stairs and lifts stand in front in towers of their own.
    for (x, floors) in [(-80., 8), (1., 8), (81., 6)] {
        bay(s, [x, 12., 8., 7.], floors);
        s.block(
            WHITE,
            [x, 12., 8.4, 7.4],
            floors as f32 * FLOOR,
            floors as f32 * FLOOR + 2.4,
        );
    }
    tea_room(s);
    // The stores over the road, and the bridges down to them.
    s.with_finish(Finish::Matte, |s| {
        s.block(WHITE, [42., 49., 54., 24.], 0., 8.);
    });
    s.lights(
        GLASS,
        Vec3::new(42., 4.2, 37.),
        Vec2::NEG_Y,
        [8., 6.],
        [5., 2.4],
    );
    for (x, a, b) in [
        (-18., 24., 9.4),
        (22., 19., 9.4),
        (40., 16., 9.4),
        (60., 13., 9.4),
    ] {
        bridge(s, x, a, b);
    }
    office(s);
    boiler_house(s);
}

/// White floors with nothing but glass between them.
fn bay(s: &mut Site, [x, z, l, w]: [f32; 4], floors: usize) {
    let top = floors as f32 * FLOOR;
    s.with_finish(Finish::Glass, |s| s.block(GLASS, [x, z, l, w], 0.6, top));
    s.with_finish(Finish::Matte, |s| {
        for k in 0..=floors {
            let y = k as f32 * FLOOR;
            let lo = if k == 0 { 0. } else { y - 0.5 };
            s.block(WHITE, [x, z, l + 0.5, w + 0.5], lo, y + 0.7);
        }
    });
    if !s.near() {
        return;
    }
    let n = (l / if s.full() { 2.6 } else { 5.2 }) as usize;
    for i in 1..n {
        let u = x + l * (i as f32 / n as f32 - 0.5);
        for side in [-1., 1.] {
            s.block(
                BAR,
                [u, z + side * (0.5 * w + 0.12), 0.14, 0.2],
                0.7,
                top - 0.5,
            );
        }
    }
}

/// The round glass room on the roof, for looking at the harbour with a cup of tea.
fn tea_room(s: &mut Site) {
    let p = Vec2::new(-64., 0.);
    let y = 8. * FLOOR + 0.7;
    let n = s.steps(20, 12, 8);
    s.with_finish(Finish::Glass, |s| {
        s.post(GLASS, p, &[(5.4, y), (5.4, y + 3.2)], n)
    });
    s.post(WHITE, p, &[(5.7, y + 3.2), (5.7, y + 3.7)], n);
    if s.near() {
        for i in 0..n {
            let v = p + radial(i, n) * 5.45;
            s.block(BAR, [v.x, v.y, 0.16, 0.16], y, y + 3.2);
        }
    }
    for (i, _) in "VAN NELLE".chars().enumerate() {
        let x = -40. + 4.2 * i as f32;
        if i != 3 {
            s.block(BAR, [x, 9.2, 0.3, 0.3], y, y + 1.2);
        }
    }
}

/// A bridge of glass that slopes down over the road.
fn bridge(s: &mut Site, x: f32, high: f32, low: f32) {
    let a = Vec3::new(x, high, 9.6);
    let b = Vec3::new(x, low, 37.4);
    for (c, up, r) in [(WHITE, -1.2, 0.35), (WHITE, 1.3, 0.3)] {
        for side in [-1., 1.] {
            let off = Vec3::new(side * 1.1, up, 0.);
            s.beam(c, a + off, b + off, r);
        }
    }
    s.with_finish(Finish::Glass, |s| {
        let part = s.m.part(GLASS);
        for side in [-1., 1.] {
            let wall = [
                a + Vec3::new(side * 1.2, -1.2, 0.),
                b + Vec3::new(side * 1.2, -1.2, 0.),
                b + Vec3::new(side * 1.2, 1.3, 0.),
                a + Vec3::new(side * 1.2, 1.3, 0.),
            ];
            face(part, &wall, Vec3::X * side);
            face(part, &wall, Vec3::X * -side);
        }
        for y in [-1.2, 1.3] {
            let lid = [
                a + Vec3::new(-1.2, y, 0.),
                a + Vec3::new(1.2, y, 0.),
                b + Vec3::new(1.2, y, 0.),
                b + Vec3::new(-1.2, y, 0.),
            ];
            face(part, &lid, Vec3::Y);
            face(part, &lid, Vec3::NEG_Y);
        }
    });
}

/// The offices bend with the drive, so that nobody could come in unseen.
fn office(s: &mut Site) {
    let line: Vec<Vec2> = (0..=6)
        .map(|i| {
            let a = 0.9 * i as f32 / 6.;
            Vec2::new(-92. - 48. * a.sin(), -34. + 74. * (1. - a.cos()))
        })
        .collect();
    for pair in line.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let mid = 0.5 * (a + b);
        s.placed(mid, facing((b - a).perp()), |s| {
            bay(s, [0., 0., (b - a).length() + 0.8, 11.], 3);
        });
    }
}

fn boiler_house(s: &mut Site) {
    s.block(WHITE, [-18., 50., 30., 24.], 0., 12.);
    s.lights(
        GLASS,
        Vec3::new(-18., 2., 38.),
        Vec2::NEG_Y,
        [5., 3.4],
        [2.6, 8.],
    );
    s.post(
        WHITE,
        Vec2::new(-26., 54.),
        &[(2., 12.), (1.6, 46.)],
        s.steps(14, 10, 6),
    );
}
