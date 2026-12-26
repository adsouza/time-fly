//! Prasat Yeai Poeun at Sambor Prei Kuk: the southern temple of Isanapura, with its great tower
//! and its eight-sided ones, inside two walls. `+x` runs east.
use super::*;

/// The great tower lies west of the middle of its court.
const TOWER: Vec2 = Vec2::new(-16., 0.);
const FLOOR: f32 = 0.66;
/// The middle of each eight-sided tower, and how much of it stands today.
const OCTAGONS: [([f32; 2], f32); 5] = [
    ([-52., 46.], 0.86),
    ([-52., -46.], 0.8),
    ([4., 50.], 0.92),
    ([4., -50.], 0.74),
    ([42., -48.], 0.88),
];

pub(super) fn yeai_poeun(s: &mut Site) {
    let look = Look::of(s);
    let new = look == Look::New;
    let ground = if new { PATH } else { TURF };
    s.block(ground, [0., 0., 184., 184.], 0., FLOOR);
    s.block(PATH, [54., 0., 74., 7.], 0.4, 0.8);
    let whole = |share: f32| if new { 1. } else { share };
    // The great tower, longer from east to west, on its brick plinth.
    let [x, z] = TOWER.into();
    for (i, y) in [0.5, 1.3, 2.1].into_iter().enumerate() {
        let out = 6. - 2. * i as f32;
        s.block(BRICK, [x, z, 15. + out, 14. + out], y, y + 0.8);
    }
    s.climb(
        SANDSTONE,
        Vec3::new(x + 15., FLOOR, z),
        Vec3::new(x + 8., 2.9, z),
        3.6,
        0.4,
    );
    s.prasat(BRICK, TOWER, 2.9, [12.4, 24.], false, whole(0.9));
    palaces(s, TOWER, 2.9 + 4.6, [12.4, 4.4], 4);
    // The hall before it: a brick shell round a stone room for the bull.
    let hall = Hall {
        tone: [BRICK, if new { TILE } else { MOSS }],
        high: 9.,
        rise: 5.,
        whole: new,
    };
    if new {
        s.long_hall(&hall, [14., 0., 12., 11.], FLOOR);
    } else {
        s.broken(BRICK, [14., 5., 12., 1.6], FLOOR, 3.2);
        s.broken(BRICK, [14., -5., 12., 1.6], FLOOR, 1.8);
        s.block(SANDSTONE, [14., 0., 4., 4.], FLOOR, 1.5);
        for (a, b) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
            let at = [14. + 1.7 * a, 1.7 * b, 0.5, 0.5];
            s.block(SANDSTONE, at, 1.5, 4.2);
        }
        s.block(SANDSTONE, [14., 0., 4.6, 4.6], 4.2, 4.8);
    }
    for ([x, z], share) in OCTAGONS {
        let p = Vec2::new(x, z);
        s.storey(BRICK, p, [11., 10.4], [0.4, 1.9], true);
        s.prasat(BRICK, p, 1.9, [8., 15.], true, whole(share));
        palaces(s, p, 1.9 + 3., [8., 3.], 8);
    }
    // Smaller square shrines between them.
    for (i, (x, z)) in [(40., 34.), (56., -24.), (-54., 0.), (-26., 60.), (30., 58.)]
        .into_iter()
        .enumerate()
    {
        let share = [0.5, 0.34, 0.62, 0.3, 0.42][i];
        s.prasat(BRICK, Vec2::new(x, z), 0.4, [5.4, 10.], false, whole(share));
    }
    walls(s, look);
    if look == Look::Lost {
        s.jungle([0., 0., 176., 176.], 110, |p| {
            let near = OCTAGONS.iter().any(|(q, _)| p.distance((*q).into()) < 7.);
            (!near && p.distance(TOWER) > 13.).then_some(FLOOR)
        });
        return;
    }
    let n = if new { 14 } else { 44 };
    s.jungle([0., 0., 172., 172.], n, |p| {
        let near = OCTAGONS.iter().any(|(q, _)| p.distance((*q).into()) < 9.);
        let path = p.y.abs() < 8. || p.distance(TOWER) < 18.;
        (!near && !path && p.x.abs().max(p.y.abs()) < 78.).then_some(FLOOR)
    });
    if !new {
        // The pits left by bombs, now shallow and green.
        for (x, z) in [(66., 20.), (-68., -64.), (24., -28.)] {
            let rim = [(6., FLOOR), (4.6, FLOOR + 0.9), (3.2, FLOOR + 0.1)];
            s.post(TURF, Vec2::new(x, z), &rim, s.steps(14, 10, 7));
        }
    }
}

/// The flying palaces: small carved mansions in the brick of each face, borne up by winged beasts.
fn palaces(s: &mut Site, p: Vec2, y: f32, [wide, h]: [f32; 2], sides: usize) {
    if !s.full() {
        return;
    }
    for k in 0..sides {
        let way = radial(k, sides);
        // On a square tower they hang either side of each door.
        let off: &[f32] = if sides == 4 { &[-0.36, 0.36] } else { &[0.] };
        if sides == 8 && k % 2 == 0 {
            continue;
        }
        for &u in off {
            let at = p + way * (0.5 * wide - 0.05) + way.perp() * u * wide;
            let w = 0.1 * wide;
            let house = [
                Vec2::new(-w, 0.),
                Vec2::new(w, 0.),
                Vec2::new(w, 0.34 * h),
                Vec2::new(0.6 * w, 0.4 * h),
                Vec2::new(0.6 * w, 0.52 * h),
                Vec2::new(0., 0.66 * h),
                Vec2::new(-0.6 * w, 0.52 * h),
                Vec2::new(-0.6 * w, 0.4 * h),
                Vec2::new(-w, 0.34 * h),
            ];
            let lo = y - 0.6 * h;
            s.relief(SANDSTONE, point(at, lo), way, &house, 0.22);
            let door = [
                Vec2::new(-0.3 * w, 0.06 * h),
                Vec2::new(0.3 * w, 0.06 * h),
                Vec2::new(0.3 * w, 0.26 * h),
                Vec2::new(-0.3 * w, 0.26 * h),
            ];
            s.relief(SHADE, point(at, lo), way, &door, 0.25);
        }
    }
}

/// The inner wall of brick, with great round pictures on it, and its four gates.
fn walls(s: &mut Site, look: Look) {
    let half = 81.;
    let new = look == Look::New;
    for side in [-1., 1.] {
        for part in [-1., 1.] {
            let mid = part * 0.5 * (half + 6.);
            let long = half - 6.;
            for at in [[side * half, mid, 1.4, long], [mid, side * half, long, 1.4]] {
                if new {
                    s.block(BRICK, at, 0.4, 3.8);
                    s.block(BRICK, [at[0], at[1], at[2] + 0.4, at[3] + 0.4], 3.8, 4.2);
                } else {
                    s.broken(BRICK, at, 0.4, 1.9);
                }
            }
        }
        for at in [[side * half, 0.], [0., side * half]] {
            let share = if new { 1. } else { 0.55 };
            s.prasat(BRICK, at.into(), 0.4, [8.4, 12.], false, share);
        }
    }
    if s.near() {
        // The medallions, on the west wall either side of its gate.
        for i in 0..8 {
            let side = if i % 2 == 0 { -1. } else { 1. };
            let z = side * (12. + 8. * (i / 2) as f32);
            if !new {
                s.block(BRICK, [-half, z, 1.2, 4.4], 0.4, 3.3);
            }
            let round: Vec<_> = (0..12).map(|k| radial(k, 12) * 1.2).collect();
            let at = Vec3::new(-half - 0.72, 2.1, z);
            s.relief(SANDSTONE, at, Vec2::NEG_X, &round, 0.16);
        }
    }
}
