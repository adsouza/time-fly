//! A walk above the swamp at Loh Buaya.
use super::*;

/// The walk's line above the swamp at Loh Buaya, from the jetty to the hall and round again.
const RING: [[f32; 2]; 24] = [
    [-147., 14.],
    [-139.8, 4.],
    [-91.1, -38.1],
    [-86.4, -47.2],
    [-80.8, -61.1],
    [-74., -65.2],
    [-62.7, -68.2],
    [-53., -66.7],
    [-45.6, -61.7],
    [-37.9, -43.4],
    [-24.6, -2.1],
    [-42.5, -3.6],
    [-47.5, -0.8],
    [-59.3, 24.],
    [-70.4, 38.2],
    [-77.5, 50.8],
    [-87.4, 58.3],
    [-96.1, 65.4],
    [-111.3, 60.6],
    [-120., 54.6],
    [-129.5, 44.1],
    [-138.3, 33.8],
    [-144.6, 16.3],
    [-147., 14.],
];
const ON: [[f32; 2]; 6] = [
    [-24.6, -2.1],
    [-12.2, -1.1],
    [5.9, 2.4],
    [17.7, 8.4],
    [22.6, 14.5],
    [82., 20.],
];

pub(super) fn walk(s: &mut Site) {
    let half = Vec2::new(152., 74.);
    let grass: Colour = [140, 130, 78];
    s.block(grass, [0., 0., 2. * half.x, 2. * half.y], 0., LOW);
    let mud: Colour = [112, 100, 76];
    for i in 0..12 {
        let p = Vec2::new(
            -86. + 70. * (spread(i * 7) - 0.5),
            70. * (spread(i * 5 + 3) - 0.5),
        );
        let r = 8. + 8. * spread(i * 3);
        let ring: Vec<_> = (0..12)
            .map(|k| p + radial(k, 12) * r * (0.8 + 0.2 * spread(k + i)))
            .collect();
        let c = if i % 4 == 3 { WATER } else { mud };
        s.polygon(c, &ring, 0.3, 0.7 + 0.008 * i as f32);
    }
    for path in [&RING[..], &ON[..]] {
        for w in path.windows(2) {
            planks(s, w[0].into(), w[1].into());
        }
    }
    // The hall with its round-ended roof, and the rangers' lodge.
    hall(s, Vec2::new(96., 18.), 0.1, [21., 19.], 9.);
    hall(s, Vec2::new(134., 30.), -0.55, [19., 18.], 7.4);
    // Lontar palms stand about in dry grass.
    for i in 0..s.steps(46, 30, 14) {
        let p = Vec2::new(
            294. * (spread(i * 13 + 4) - 0.5),
            136. * (spread(i * 29 + 7) - 0.5),
        );
        let near = |path: &[[f32; 2]]| {
            path.windows(2).any(|w| {
                let (a, b) = (Vec2::from(w[0]), Vec2::from(w[1]));
                let t = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0., 1.);
                p.distance(a.lerp(b, t)) < 5.
            })
        };
        if near(&RING) || near(&ON) || p.x > 72. && p.y > -4. {
            continue;
        }
        let h = if i == 1 { 15. } else { 7. + 7. * spread(i * 3) };
        lontar(s, p, h);
    }
}

/// A stretch of deck two metres up, on posts, with a rail at each side.
fn planks(s: &mut Site, a: Vec2, b: Vec2) {
    let (wide, y) = (3., 2.7);
    let along = b - a;
    s.placed(0.5 * (a + b), along.to_angle(), |s| {
        let l = along.length() + 1.;
        s.block(TIMBER, [0., 0., l, wide], y - 0.3, y);
        if !s.near() {
            return;
        }
        let n = (l / 5.).ceil() as usize;
        for side in [-1., 1.] {
            let z = side * (0.5 * wide - 0.1);
            for i in 0..=n {
                let x = l * (i as f32 / n as f32 - 0.5) * 0.98;
                s.block(TIMBER, [x, z, 0.18, 0.18], 0.4, y + 1.1);
            }
            for y in [y + 0.6, y + 1.05] {
                s.beam(
                    TIMBER,
                    Vec3::new(-0.5 * l, y, z),
                    Vec3::new(0.5 * l, y, z),
                    0.05,
                );
            }
        }
    });
}

fn hall(s: &mut Site, at: Vec2, yaw: f32, [l, w]: [f32; 2], high: f32) {
    let thatch: Colour = [128, 112, 90];
    s.placed(at, yaw, |s| {
        s.block(TIMBER, [0., 0., l, w], 2.2, 2.7);
        for i in 0..5 {
            for side in [-1., 1.] {
                let x = 0.46 * l * (i as f32 / 2. - 1.);
                s.block(TIMBER, [x, side * 0.46 * w, 0.35, 0.35], 0.4, 5.6);
            }
        }
        s.block([206, 196, 170], [0., -0.12 * w, 0.8 * l, 0.6 * w], 2.6, 5.6);
        s.block(DARK, [0., 0.185 * w, 3., 0.12], 2.7, 5.);
        s.block(thatch, [0., 0., l + 2., w + 2.], 5.4, 5.7);
        s.taper(
            thatch,
            [0., 0., l + 2., w + 2.],
            5.7,
            high,
            [0.6 * l, 0.3 * w],
        );
        s.taper(
            thatch,
            [0., 0., 0.6 * l, 0.3 * w],
            high,
            high + 1.6,
            [0.5 * l, 0.2],
        );
    });
}

/// A palm with a ball of stiff fans.
fn lontar(s: &mut Site, p: Vec2, h: f32) {
    let n = s.steps(7, 5, 4);
    s.post([104, 94, 82], p, &[(0.3, 0.4), (0.2, h - 1.6)], n);
    let r = 1.7;
    let y = LOW + h - r - LOW;
    let ball = [
        (0.3 * r, y - 0.8 * r),
        (r, y - 0.2 * r),
        (0.8 * r, y + 0.5 * r),
        (0., y + r),
    ];
    s.post([92, 112, 62], p, &ball, n);
}
