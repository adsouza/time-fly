//! My Son: the towers of the Cham kings in a ring of hills. The model holds the middle groups, B, C
//! and D, west of the stream, and group A east of it. `+x` runs east by south.
use super::*;

const LOW: f32 = 0.66;
/// The tower A1, the finest of them all, and the wall round it.
const A1: Vec2 = Vec2::new(53., -36.);

#[derive(Clone, Copy, PartialEq)]
enum State {
    New,
    Lost,
    /// Mended in the 1930s.
    Mended,
    /// After the bombs of 1969.
    Bombed,
    Now,
}

pub(super) fn valley(s: &mut Site) {
    let state = match s.phase.unwrap_or("now") {
        "new" => State::New,
        "lost" => State::Lost,
        "mended" => State::Mended,
        "bombed" => State::Bombed,
        _ => State::Now,
    };
    let c = if state == State::New { PATH } else { TURF };
    s.block(c, [0., 0., 200., 120.], 0., LOW);
    stream(s);
    group_a(s, state);
    west(s, state);
    let many = match state {
        State::New => 24,
        State::Lost => 150,
        _ => 60,
    };
    s.jungle([0., 0., 192., 112.], many, |p| {
        let a = (p - A1).abs();
        let west = (p - Vec2::new(-56., 24.)).abs();
        let clear = if state == State::Lost { 0. } else { 5. };
        let wet = (p.x - bed(p.y)).abs() < 5.;
        let built = a.max_element() < 17. + clear || west.x < 34. + clear && west.y < 34.;
        (!wet && !built).then_some(LOW)
    });
}

/// Where the stream crosses each line across the valley.
fn bed(z: f32) -> f32 {
    2. + 7. * (0.055 * z).sin()
}

fn stream(s: &mut Site) {
    let n = s.steps(16, 10, 6);
    for i in 0..n {
        let z = |k: usize| 120. * (k as f32 / n as f32 - 0.5);
        let [a, b] = [i, i + 1].map(z);
        let line = |z: f32, d: f32| Vec2::new(bed(z) + d, z);
        for (c, d, y) in [(EARTH, 4.4, 0.7), (WATER, 3., 0.76)] {
            s.polygon(
                c,
                &[line(a, -d), line(a, d), line(b, d), line(b, -d)],
                0.3,
                y,
            );
        }
    }
}

/// A Cham tower: tall, plain below, with pilasters up its walls, a porch toward `way` and three
/// storeys that repeat it.
fn kalan(s: &mut Site, c: Colour, p: Vec2, lo: f32, [wide, high]: [f32; 2], share: f32) {
    s.block(
        SANDSTONE,
        [p.x, p.y, wide + 2., wide + 2.],
        lo - 0.3,
        lo + 1.,
    );
    s.prasat(c, p, lo + 1., [wide, high - 1.], false, share);
    let body = (0.42 * (high - 1.)).min(share * (high - 1.));
    if s.near() {
        for k in 0..4 {
            let way = radial(k, 4);
            for i in 0..4 {
                let u = [-0.44, -0.3, 0.3, 0.44][i] * wide;
                let p = p + way * 0.52 * wide + way.perp() * u;
                let size = way.abs() * 0.05 * wide + way.perp().abs() * 0.08 * wide;
                s.block(
                    c,
                    [p.x, p.y, size.x, size.y],
                    lo + 1.,
                    lo + 1. + 0.94 * body,
                );
            }
        }
    }
    // The porch, with a pointed gable.
    let porch = Vec2::new(p.x + 0.68 * wide, p.y);
    let h = (0.62 * body).max(1.);
    let deep = 0.3 * wide;
    for side in [-1., 1.] {
        let at = [porch.x, porch.y + side * 0.17 * wide, deep, 0.1 * wide];
        s.block(c, at, lo + 0.6, lo + 1. + h);
    }
    if share > 0.5 {
        let at = [porch.x, porch.y, deep, 0.46 * wide];
        s.gabled(c, at, [lo + 1. + h, lo + 1. + 1.5 * h]);
    }
}

/// A1 and the six small temples that stood round it in their own walled court.
fn group_a(s: &mut Site, state: State) {
    let court = [A1.x + 2., A1.y, 36., 34.];
    let (tower, small) = match state {
        State::New | State::Mended => (1., 0.7),
        State::Lost => (0.94, 0.5),
        State::Bombed => (0.14, 0.2),
        State::Now => (0.24, 0.3),
    };
    let small = if state == State::New { 1. } else { small };
    if state == State::New {
        s.enclosure(BRICK, court, 0.9, [0.4, 3.], 4.);
    } else {
        for side in [-1., 1.] {
            let [x, z, l, w] = court;
            s.broken(BRICK, [x, z + side * 0.5 * w, l, 0.9], 0.4, 1.3);
        }
    }
    let p = A1;
    s.block(BRICK, [p.x, p.y, 15., 14.], 0.4, 1.4);
    kalan(s, BRICK, p, 1.4, [10.4, 22.6], tower);
    if tower > 0.5 {
        // A1 opens both ways, west as well as east.
        let at = [p.x - 7., p.y, 3.4, 4.6];
        s.block(BRICK, at, 0.8, 2.);
        s.block(SHADE, [p.x - 6., p.y, 1., 2.], 2., 6.);
        s.gabled(BRICK, at, [6., 8.4]);
        for side in [-1., 1.] {
            s.block(BRICK, [at[0], at[1] + side * 1.8, 3.4, 0.8], 2., 6.);
        }
    } else {
        s.strewn(BRICK, [p.x, p.y, 25., 23.], LOW, s.steps(60, 30, 14), 1.7);
        s.strewn(SANDSTONE, [p.x, p.y, 27., 26.], LOW, s.steps(14, 8, 4), 1.1);
    }
    for i in 0..6 {
        let (a, b) = [
            (-9., 11.),
            (-13., 0.),
            (-9., -11.),
            (1., -13.),
            (11., -10.),
            (11., 11.),
        ][i];
        let q = p + Vec2::new(a, b);
        kalan(
            s,
            BRICK,
            q,
            0.4,
            [3.6, 7.5],
            small * (0.8 + 0.2 * spread(i)),
        );
    }
    if state == State::Bombed {
        for (x, z, r) in [
            (82., -10., 7.),
            (30., -14., 6.),
            (76., 28., 8.),
            (-20., -34., 7.),
        ] {
            crater(s, Vec2::new(x, z), r);
        }
    }
    if state == State::Now {
        // Stones set out in rows on the grass.
        for i in 0..s.steps(12, 8, 4) {
            let at = [36. + 3. * i as f32, -4., 1.6, 0.8];
            s.block(SANDSTONE, at, LOW, 1.4);
        }
        for (x, z, r) in [(82., 6., 6.), (-20., -34., 6.)] {
            let rim = [(r, LOW), (0.8 * r, 1.3), (0.55 * r, 0.75)];
            s.post(TURF, Vec2::new(x, z), &rim, s.steps(14, 10, 7));
        }
    }
}

/// A raw pit with a rim of thrown earth.
fn crater(s: &mut Site, p: Vec2, r: f32) {
    let rim = [(r, LOW), (0.78 * r, 1.7), (0.5 * r, 0.8)];
    s.post(EARTH, p, &rim, s.steps(14, 10, 7));
    s.post(
        WATER,
        p,
        &[(0.46 * r, 0.7), (0.46 * r, 0.9)],
        s.steps(12, 9, 6),
    );
}

/// The long hall with a roof like an upturned boat, where the god's treasures were kept.
fn boat_roof(s: &mut Site, at: [f32; 4], lo: f32, h: f32, whole: bool) {
    let [x, z, l, w] = at;
    s.block(SANDSTONE, [x, z, l + 1.4, w + 1.4], lo - 0.3, lo + 0.6);
    s.block(BRICK, at, lo, lo + 0.5 * h);
    s.block(
        BRICK,
        [x, z, l + 0.8, w + 0.8],
        lo + 0.46 * h,
        lo + 0.54 * h,
    );
    s.block(BRICK, [x, z, 0.8 * l, 0.7 * w], lo + 0.5 * h, lo + 0.66 * h);
    if s.near() {
        for side in [-1., 1.] {
            for i in 0..5 {
                let u = l * (i as f32 / 4. - 0.5) * 0.92;
                let q = z + side * 0.5 * w;
                s.block(BRICK, [x + u, q, 0.5, 0.4], lo + 0.5, lo + 0.46 * h);
            }
            let q = z + side * 0.5 * w;
            s.block(SHADE, [x, q, 1.6, 0.12], lo + 0.16 * h, lo + 0.36 * h);
        }
    }
    let (n, m) = (s.steps(10, 6, 3), s.steps(6, 4, 2));
    if !whole {
        return;
    }
    let (a, b) = (0.5 * l + 0.3, 0.42 * w);
    s.shell(BRICK, n, m, |u, v| {
        let t = 2. * u - 1.;
        let (sin, cos) = (PI * v).sin_cos();
        // The ridge dips in the middle and lifts at the ends.
        let rise = h * (0.27 + 0.07 * t * t);
        let y = lo + 0.66 * h + rise * sin.max(0.);
        Vec3::new(x + a * t * (0.86 + 0.14 * sin.max(0.)), y, z + b * cos)
    });
    for side in [-1., 1.] {
        // Its two ends, closed.
        let k = m.max(4);
        let outline: Vec<_> = (0..=k)
            .map(|i| {
                let (sin, cos) = (PI * i as f32 / k as f32).sin_cos();
                Vec2::new(b * cos, 0.3 * h * sin.max(0.))
            })
            .collect();
        let at = Vec3::new(x + side * 0.4 * l, lo + 0.66 * h, z);
        s.relief(BRICK, at, Vec2::X * side, &outline, 0.05 * l);
    }
}

/// Groups B and C side by side, and before each the long hall of group D.
fn west(s: &mut Site, state: State) {
    let new = state == State::New;
    let hurt = matches!(state, State::Bombed | State::Now);
    let c = if new { [182, 104, 72] } else { BRICK };
    s.block(PATH, [-56., 26., 56., 58.], 0.4, 0.7);
    // The great tower B1. Its brick is gone, and only the stone foot remains.
    let b1 = Vec2::new(-68., 40.);
    if new {
        kalan(s, c, b1, 0.8, [11., 19.], 1.);
    } else {
        for (i, k) in [13., 11.6, 10.4].into_iter().enumerate() {
            let y = 0.4 + 0.7 * i as f32;
            s.block(SANDSTONE, [b1.x, b1.y, k, k], y, y + 0.7);
        }
        s.post(
            SANDSTONE,
            b1,
            &[(1.4, 2.5), (1.4, 3.), (0.5, 3.), (0.5, 4.)],
            10,
        );
    }
    let left = |whole: f32, struck: f32| match state {
        State::New => 1.,
        State::Lost | State::Mended => whole,
        _ => struck,
    };
    // C1 has a boat's roof though it is a temple; B5 beside B1 is the finest storehouse.
    boat_roof(s, [-67.5, 13., 8.6, 6.4], 0.8, 9.4, true);
    boat_roof(s, [-57., 51., 8., 5.], 0.8, 9.6, true);
    kalan(
        s,
        c,
        Vec2::new(-78., 49.),
        0.6,
        [5.6, 10.5],
        left(0.92, 0.9),
    );
    kalan(s, c, Vec2::new(-78., 31.5), 0.6, [4.4, 8.], left(0.6, 0.5));
    kalan(s, c, Vec2::new(-57., 29.), 0.6, [4.6, 8.], left(0.8, 0.6));
    kalan(s, c, Vec2::new(-77., 5.), 0.6, [4.6, 8.4], left(0.8, 0.7));
    kalan(s, c, Vec2::new(-58., 4.), 0.6, [4.2, 7.6], left(0.7, 0.62));
    kalan(s, c, Vec2::new(-52., 40.), 0.6, [4.8, 8.6], left(0.6, 0.4));
    kalan(s, c, Vec2::new(-52., 13.), 0.6, [4.8, 9.], left(0.86, 0.8));
    for (z, l, w) in [(38.5, 15., 7.6), (13., 11., 6.)] {
        // The halls where people gathered before going in, made into sheds for statues since.
        let hall = Hall {
            tone: [c, TILE],
            high: 4.2,
            rise: 3.,
            whole: !matches!(state, State::Lost),
        };
        s.long_hall(&hall, [-35.5, z, l, w], LOW);
    }
    if new {
        s.enclosure(c, [-65., 40., 36., 31.], 0.9, [0.4, 2.8], 3.6);
        s.enclosure(c, [-65., 9., 36., 27.], 0.9, [0.4, 2.8], 3.6);
    } else {
        for (z, k) in [(24.4, 1.5), (55.5, 1.2), (-4.5, 1.3)] {
            s.broken(BRICK, [-66., z, 34., 0.9], 0.4, k);
        }
        s.strewn(SANDSTONE, [-40., 26., 18., 8.], LOW, s.steps(12, 8, 4), 0.9);
    }
    if hurt {
        crater_green(s, Vec2::new(-30., -12.));
    }
}

/// A bomb's pit, long since grown over.
fn crater_green(s: &mut Site, p: Vec2) {
    let rim = [(6., LOW), (4.8, 1.4), (3.2, 0.8)];
    s.post(TURF, p, &rim, s.steps(14, 10, 7));
}
