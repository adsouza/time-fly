//! Koh Ker, for a few years the Khmer capital: the seven-tiered pyramid of Prasat Prang, and in
//! line with it Prasat Thom on its moated island. `+x` runs along that line, east by north.
use super::*;

const LOW: f32 = 0.66;
/// The middle of the pyramid.
const PRANG: Vec2 = Vec2::new(-105., 0.);
/// The island's middle, and half its size and that of the moat round it.
const ISLAND: Vec2 = Vec2::new(95., 3.);
const DRY: Vec2 = Vec2::new(39., 34.);
const WET: Vec2 = Vec2::new(77., 71.);

pub(super) fn city_temple(s: &mut Site) {
    let look = Look::of(s);
    let ground = if look == Look::New { PATH } else { TURF };
    s.block(ground, [0., 0., 400., 188.], 0., LOW);
    prang(s, look);
    island(s, look);
    red_gate(s, look);
    wall(s, look);
    if look == Look::Lost {
        s.jungle([0., 0., 392., 180.], 210, |p| {
            let q = p - PRANG;
            let away = (p - ISLAND).abs();
            let wet = away.x < WET.x && away.y < WET.y;
            if wet || q.x.abs().max(q.y.abs()) < 34. || p.x > 168. && p.y.abs() < 14. {
                None
            } else {
                Some(LOW)
            }
        });
    } else {
        let n = if look == Look::New { 26 } else { 84 };
        s.jungle([0., 0., 392., 180.], n, |p| {
            let q = p - PRANG;
            let away = (p - ISLAND).abs();
            let wet = away.x < WET.x + 4. && away.y < WET.y + 4.;
            let court = q.x.abs() < 82. && q.y.abs() < 66.;
            (!wet && !court && p.y.abs() > 12.).then_some(LOW)
        });
    }
}

/// Seven tiers, 36 m high, with one stair up the east face and a stone post for Shiva on top.
fn prang(s: &mut Site, look: Look) {
    let new = look == Look::New;
    let [x, z] = PRANG.into();
    let c = if new { SANDSTONE } else { [140, 134, 112] };
    let n = 7;
    let step = 36. / n as f32;
    let half = |i: usize| 31. - 3.75 * i as f32;
    for i in 0..n {
        let y = step * i as f32;
        let w = 2. * half(i);
        s.taper(c, [x, z, w, w], y.max(0.3), y + step, [w - 1.4; 2]);
        s.block(c, [x, z, w + 0.5, w + 0.5], y.max(0.3), y + 0.9);
        s.block(c, [x, z, w - 0.6, w - 0.6], y + step - 0.7, y + step);
    }
    for i in 0..n {
        let foot = if i == 0 { 33.4 } else { half(i - 1) - 0.4 };
        let lo = step * i as f32;
        s.climb(
            c,
            Vec3::new(x + foot, lo.max(LOW), z),
            Vec3::new(x + half(i) - 0.6, lo + step, z),
            5.,
            (lo - 1.).max(0.3),
        );
    }
    let y = 36.;
    if new {
        // The shrine on the summit, over its post of stone.
        for side in [-1., 1.] {
            s.block(c, [x + side * 4., z, 1.4, 9.4], y, y + 5.);
            s.block(c, [x, z + side * 4., 6.6, 1.4], y + 3.6, y + 5.);
        }
        for (i, w) in [9.8, 7.6, 5.4].into_iter().enumerate() {
            let lo = y + 5. + 3. * i as f32;
            s.taper(c, [x, z, w, w], lo, lo + 3., [w - 1.6; 2]);
        }
        s.post(GOLD, PRANG, &[(1.4, y + 14.), (0., y + 15.)], 8);
        s.block(SHADE, [x, z, 2.4, 2.4], y, y + 0.6);
        s.post(SHADE, PRANG, &[(0.6, y + 0.6), (0.6, y + 3.4)], 8);
    } else {
        // A square pit, and lions that hold up what is left of its rim.
        for (a, b, l, w) in [(3.4, 0., 1., 7.8), (-3.4, 0., 1., 7.8), (0., 3.4, 5.8, 1.)] {
            s.block(c, [x + a, z + b, l, w], y, y + 1.1);
        }
        s.block(SHADE, [x, z, 5.8, 5.8], y, y + 0.05);
        // Bushes root in every ledge.
        let many = if look == Look::Lost { 46 } else { 15 };
        for i in 0..s.steps(many, many * 2 / 3, many / 3) {
            let k = i % 6;
            let way = radial(i % 4, 4);
            if i % 4 == 0 && look == Look::Now {
                continue;
            }
            let u = 1.7 * (spread(i * 5 + 2) - 0.5) * half(k + 1);
            let u = if u.abs() < 4. { u + 7. } else { u };
            let p = PRANG + way * (half(k + 1) + 1.6) + way.perp() * u;
            s.tree(p, step * (k + 1) as f32 - 0.2, 2.4 + 3. * spread(i));
        }
    }
    if look == Look::Now {
        // The wooden stairs for visitors, zigzag up the north side.
        for k in 0..6 {
            let sign = if k % 2 == 0 { 1. } else { -1. };
            let y = step * k as f32;
            let at = z - half(k) - 0.7;
            let a = Vec3::new(x - sign * 5., y.max(LOW), at);
            let b = Vec3::new(x + sign * 5., y + step, at);
            s.beam(TIMBER, a, b, 0.35);
            s.beam(TIMBER, a + Vec3::Y * 1.1, b + Vec3::Y * 1.1, 0.07);
            s.block(TIMBER, [b.x, at + 0.8, 1.6, 3.], b.y - 0.2, b.y + 0.05);
        }
    }
}

/// The moat, its two causeways of serpents, and the shrines on the island.
fn island(s: &mut Site, look: Look) {
    let new = look == Look::New;
    let [x, z] = ISLAND.into();
    let c = if new { WATER } else { [96, 122, 82] };
    s.slab_round(
        c,
        [x, z, 2. * WET.x, 2. * WET.y],
        &[[x, z, 2. * DRY.x, 2. * DRY.y]],
        0.3,
        0.72,
    );
    let rim = [x, z, 2. * WET.x + 3., 2. * WET.y + 3.];
    s.room(LATERITE, rim, 1.6, [0.3, 1.3], [[9., 1.]; 4]);
    let bank = if new { PATH } else { TURF };
    s.block(bank, [x, z, 2. * DRY.x, 2. * DRY.y], 0.3, 1.2);
    s.enclosure(LATERITE, [x, z, 66., 55.], 1., [1.2, 4.6], 5.);
    for side in [-1., 1.] {
        let mid = x + side * 0.5 * (DRY.x + WET.x);
        let long = WET.x - DRY.x + 2.;
        s.block(SANDSTONE, [mid, z, long, 8.], 0.4, 1.6);
        for edge in [-1., 1.] {
            let q = z + edge * 3.7;
            s.block(SANDSTONE, [mid, q, long - 5., 0.6], 1.9, 2.5);
            for i in 0..s.steps(9, 5, 2) {
                let u = (long - 7.) * (i as f32 / 8. - 0.5);
                s.block(SANDSTONE, [mid + u, q, 0.6, 0.5], 1.6, 1.9);
            }
            for end in [-1., 1.] {
                let p = Vec2::new(mid + end * (0.5 * long - 2.4), q);
                s.naga(p, Vec2::X * end, 1.6, 3.);
            }
        }
        // The gate in the wall.
        let gate = Vec2::new(x + side * 32.6, z);
        s.prasat(
            LATERITE,
            gate,
            1.2,
            [6.4, 9.],
            false,
            if new { 1. } else { 0.5 },
        );
    }
    // Nine towers in two rows on one terrace, and twelve small ones round them.
    let floor = 2.4;
    s.block(LATERITE, [x - 6., z, 21., 37.], 1.2, floor);
    for i in 0..5 {
        let share = [0.72, 0.9, 1., 0.8, 0.62][i];
        let p = Vec2::new(x - 1., z + 7. * (i as f32 - 2.));
        let high = if i == 2 { 11. } else { 9. };
        s.prasat(
            BRICK,
            p,
            floor,
            [4.4, high],
            false,
            if new { 1. } else { share },
        );
    }
    for i in 0..4 {
        let share = [0.5, 0.85, 0.7, 0.4][i];
        let p = Vec2::new(x - 10., z + 7. * (i as f32 - 1.5));
        s.prasat(
            BRICK,
            p,
            floor,
            [4., 8.],
            false,
            if new { 1. } else { share },
        );
    }
    for i in 0..12 {
        let share = if new { 1. } else { 0.4 + 0.45 * spread(i + 9) };
        let (a, b) = if i < 6 {
            (-22., 8. * (i as f32 - 2.5))
        } else {
            (
                -13. + 9. * ((i - 6) % 3) as f32,
                if i < 9 { -22.4 } else { 22.4 },
            )
        };
        s.prasat(BRICK, Vec2::new(x + a, z + b), 1.2, [3.2, 6.], false, share);
    }
    // Two libraries of brick before the terrace.
    for side in [-1., 1.] {
        let hall = Hall {
            tone: [BRICK, if new { TILE } else { MOSS }],
            high: 3.6,
            rise: 2.8,
            whole: new || side < 0.,
        };
        s.long_hall(&hall, [x + 17., z + side * 12., 8., 5.6], 1.2);
    }
}

/// Prasat Krahom, the red gate: the tallest tower of brick at Koh Ker.
fn red_gate(s: &mut Site, look: Look) {
    let new = look == Look::New;
    let p = Vec2::new(183., 1.);
    s.block(LATERITE, [p.x, p.y, 18., 18.], 0.4, 1.4);
    s.prasat(
        BRICK,
        p,
        1.4,
        [11., 21.],
        false,
        if new { 1. } else { 0.74 },
    );
    if !new {
        s.strewn(
            BRICK,
            [p.x, p.y - 12., 14., 8.],
            LOW,
            s.steps(12, 8, 4),
            1.2,
        );
        // One of the stone lions that stood here.
        s.block(SANDSTONE, [p.x + 11.4, p.y + 4., 1.6, 1.1], LOW, 1.7);
        s.taper(
            SANDSTONE,
            [p.x + 11.4, p.y + 4., 1.2, 0.9],
            1.7,
            3.1,
            [0.8, 0.7],
        );
    }
}

/// The outer wall round both temples, broken through by roots.
fn wall(s: &mut Site, look: Look) {
    let edge = 89.;
    let runs = [
        [-105., -edge, 172., 1.2],
        [-105., edge, 172., 1.2],
        [95., -edge, 176., 1.2],
        [95., edge, 176., 1.2],
        [-191., 47., 1.2, 80.],
        [-191., -47., 1.2, 80.],
        [183., 52., 1.2, 72.],
        [183., -50., 1.2, 76.],
        [-6., 48., 1.2, 78.],
        [-6., -48., 1.2, 78.],
    ];
    for (i, at) in runs.into_iter().enumerate() {
        if look == Look::New {
            s.block(LATERITE, at, 0.3, 3.8);
        } else if i % 3 == 1 {
            s.broken(LATERITE, at, 0.3, 1.9);
        } else {
            s.block(LATERITE, at, 0.3, 3.1);
        }
    }
}
