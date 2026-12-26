//! The fort of Galle: its northern front of three bastions, between two seas, with the gate and
//! the clock tower; and the lighthouse on the bastion at its south-eastern point. `+x` runs east.
use super::*;
use std::f32::consts::FRAC_PI_2;

const NORTH: Plan = Plan {
    mid: Vec2::new(3., 2.),
    yaw: 90.,
};
const WALL: Colour = [138, 126, 110];
const COPING: Colour = [164, 152, 134];
const EARTH: f32 = 8.4;
const PARAPET: f32 = 9.8;
/// The ground plan of the ramparts, metres from the road just inside: the Star and Moon bastions
/// with the walls between, and the Sun bastion past the gate.
const STAR_MOON: [[f32; 2]; 13] = [
    [83., 2.],
    [26., -5.],
    [24., 22.],
    [-37., 65.],
    [-75., 13.],
    [-72., -16.],
    [-125., -21.],
    [-126., -12.],
    [-194., 0.],
    [-192., -26.],
    [-184., -58.],
    [-171., -58.],
    [83., -28.],
];
const SUN: [[f32; 2]; 9] = [
    [202., -9.],
    [199., 40.],
    [198., 54.],
    [139., 29.],
    [139., 9.],
    [94., 2.],
    [94., -28.],
    [166., -18.],
    [165., -14.],
];
/// How many of each outline's corners, from the first, face out.
const OUTER: [usize; 2] = [11, 6];

pub(super) fn front(s: &mut Site) {
    let dutch = s.phase == Some("dutch");
    let p = NORTH;
    for (outline, outer) in [(&STAR_MOON[..], OUTER[0]), (&SUN[..], OUTER[1])] {
        let line: Vec<_> = outline.iter().map(|q| p.at(q[0], q[1])).collect();
        s.polygon(WALL, &line, 0., EARTH - 0.3);
        s.polygon(TURF, &line, EARTH - 0.3, EARTH);
        for w in line[..outer].windows(2) {
            s.strip(WALL, [w[0], w[1]], [0., EARTH + 0.4], 1.6);
            embrasures(s, [w[0], w[1]]);
        }
        if s.near() {
            for &q in &line[..outer] {
                s.post(WALL, q, &[(1.6, 0.), (1., PARAPET)], 8);
            }
        }
    }
    let gap = p.span([82.6, 94.4], [-28., 2.]);
    if dutch {
        // One unbroken curtain: the only way in was by the harbour.
        s.block(WALL, gap, 0., EARTH - 0.3);
        s.block(TURF, gap, EARTH - 0.3, EARTH);
        s.block(WALL, p.span([82., 95.], [1.2, 2.8]), 0., PARAPET);
        let ditch = p.span([26., 139.], [6., 18.]);
        s.block(WATER, ditch, 0., 0.7);
    } else {
        gate(s);
        clock(s, p.at(-23., -29.));
    }
    // The stone sentry box at the point of the Moon.
    for (e, n) in [(-37., 63.), (196., 51.), (-191., -3.)] {
        let q = p.at(e, n);
        let line = [
            (1.6, EARTH),
            (1.6, PARAPET + 2.),
            (1.9, PARAPET + 2.),
            (0., PARAPET + 3.4),
        ];
        s.post(COPING, q, &line, s.steps(10, 8, 6));
    }
    if dutch {
        for (e, n) in [
            (-30., 36.),
            (-46., 24.),
            (-14., 22.),
            (160., 22.),
            (182., 26.),
        ] {
            gun(s, p.at(e, n), EARTH);
        }
    }
    // Grass outside, where the ground is kept clear for the guns.
    for i in 0..s.steps(9, 7, 5) {
        let e = 22. * i as f32 - 150.;
        if !(20. ..100.).contains(&e) {
            s.tree(p.at(e, -46. - 6. * spread(i)), 0., 5. + 3. * spread(i));
        }
    }
}

/// A parapet with gaps for guns along the outer edge from `a` to `b`.
fn embrasures(s: &mut Site, [a, b]: [Vec2; 2]) {
    let long = a.distance(b);
    let gap = if s.near() { 6. } else { 14. };
    let n = (long / gap).floor().max(1.) as usize;
    for i in 0..n {
        let [u, v] = [0.1, 0.9].map(|k| (i as f32 + k) / n as f32);
        let ends = [a.lerp(b, u), a.lerp(b, v)];
        s.strip(COPING, ends, [EARTH, PARAPET], 1.5);
    }
}

fn gun(s: &mut Site, p: Vec2, lo: f32) {
    s.block(TIMBER, [p.x, p.y, 1.1, 2.2], lo, lo + 0.7);
    let y = lo + 1.;
    s.beam(
        IRON,
        Vec3::new(p.x, y, p.y + 1.3),
        Vec3::new(p.x, y + 0.2, p.y - 1.8),
        0.22,
    );
}

const IRON: Colour = [58, 60, 62];

/// The gate that the British cut through the wall in 1873.
fn gate(s: &mut Site) {
    let q = NORTH.at(88.5, -13.);
    s.placed(q, FRAC_PI_2, |s| {
        // The passage runs along the model's `z`, so its walls stand across `x`.
        s.gateway(
            WALL,
            Vec2::ZERO,
            [0., EARTH + 1.4],
            [12., 30.],
            &[[-2.7, 3.8, 5.6], [2.7, 3.8, 5.6]],
        );
    });
}

/// Four storeys of brick and stone with a clock on each side and a little dome.
fn clock(s: &mut Site, p: Vec2) {
    let c = COPING;
    let mut y = EARTH - 0.2;
    let foot = y;
    for (i, h) in [5.4, 5., 5., 4.8].into_iter().enumerate() {
        let w = 6.6 - 0.5 * i as f32;
        s.block(c, [p.x, p.y, w, w], y, y + h);
        s.block(WALL, [p.x, p.y, w + 0.7, w + 0.7], y + h - 0.45, y + h);
        for way in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
            let at = point(p + way * 0.5 * w, y + 1.);
            if i == 3 {
                let n = s.steps(16, 10, 8);
                let disc: Vec<_> = (0..n)
                    .map(|k| Vec2::from_angle(TAU * k as f32 / n as f32) * 1.5 + Vec2::Y * 1.4)
                    .collect();
                s.relief(LIME, at, way, &disc, 0.12);
                if s.near() {
                    for (d, long) in [(0.6, 1.2), (2.4, 0.85)] {
                        let tip = Vec2::from_angle(d) * long;
                        let side = tip.perp().normalize() * 0.09;
                        let hand = [-side, side, tip + side, tip - side].map(|q| q + Vec2::Y * 1.4);
                        s.relief(SHADE, at, way, &hand, 0.18);
                    }
                }
            } else {
                let line = arch(1.7, 3., false, s.steps(5, 3, 2));
                s.relief(SHADE, at, way, &line, 0.1);
            }
        }
        y += h;
    }
    let left = foot + 25.3 - y;
    s.cupola(c, p, y, 2.1, 0.7 * left);
    s.post(IRON, p, &[(0.16, y + 0.6 * left), (0.05, y + left)], 5);
}

/// The bastion at the point, seen from the lighthouse's own mark.
const POINT: Plan = Plan {
    mid: Vec2::new(8., 0.),
    yaw: 90.,
};
const DECK: f32 = 6.;

pub(super) fn light(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let p = POINT;
    let line = [
        [24., 26.],
        [42., 24.],
        [47., -14.],
        [-28., -28.],
        [-31., -14.],
        [6., -7.],
        [8., 18.],
    ]
    .map(|q: [f32; 2]| p.at(q[0], q[1]));
    s.polygon(WALL, &line, 0., DECK - 0.3);
    s.polygon(TURF, &line, DECK - 0.3, DECK);
    for w in line[1..5].windows(2) {
        s.strip(COPING, [w[0], w[1]], [0., DECK + 1.1], 1.3);
    }
    if phase == "bastion" {
        for (e, n) in [(34., 14.), (38., -4.), (0., -18.), (-16., -20.)] {
            gun(s, p.at(e, n), DECK);
        }
        let q = p.at(43., -10.);
        let line = [
            (1.5, DECK),
            (1.5, DECK + 3.2),
            (1.8, DECK + 3.2),
            (0., DECK + 4.6),
        ];
        s.post(COPING, q, &line, s.steps(10, 8, 6));
        return;
    }
    if phase == "iron" {
        // The first light, of iron plates, 24.4 m high.
        let q = p.at(28., 2.);
        let top = DECK + 24.4;
        let line = [
            (2.7, DECK - 0.2),
            (2.7, DECK + 1.),
            (2.2, DECK + 1.),
            (1.5, top - 5.),
            (2.3, top - 4.6),
            (2.3, top - 4.2),
        ];
        s.post(LIME, q, &line, s.steps(18, 12, 8));
        lantern(s, q, top - 4.2, 4.2);
        return;
    }
    let q = p.at(18., 5.5);
    let top = DECK + 26.5;
    let n = s.steps(22, 14, 8);
    let line = [
        (3.4, DECK - 0.2),
        (3.4, DECK + 1.6),
        (2.7, DECK + 2.),
        (2.1, top - 6.2),
        (3., top - 5.6),
        (3., top - 5.),
    ];
    s.post(LIME, q, &line, n);
    if s.near() {
        for i in 0..4 {
            let y = DECK + 4.4 + 4. * i as f32;
            let r = 2.7 - 0.6 * (y - DECK) / 20.;
            for way in [Vec2::Y, Vec2::X] {
                let window = [
                    Vec2::new(-0.3, 0.),
                    Vec2::new(0.3, 0.),
                    Vec2::new(0.3, 1.2),
                    Vec2::new(-0.3, 1.2),
                ];
                s.relief(SHADE, point(q + way * (r - 0.06), y), way, &window, 0.1);
            }
        }
    }
    lantern(s, q, top - 5., 5.);
    for (i, (e, n)) in [
        (30., 18.),
        (36., 6.),
        (38., -6.),
        (0., -16.),
        (-14., -19.),
        (12., -14.),
    ]
    .into_iter()
    .enumerate()
    {
        palm(s, p.at(e, n), DECK, 9. + 4. * spread(i));
    }
}

/// The lamp room: a rail, glass and a domed cap, `h` high in all.
fn lantern(s: &mut Site, p: Vec2, lo: f32, h: f32) {
    let n = s.steps(12, 9, 6);
    s.post(GLASS, p, &[(1.3, lo), (1.3, lo + 0.55 * h)], n);
    let cap = [
        (1.6, 0.55),
        (1.5, 0.66),
        (0.7, 0.82),
        (0.12, 0.88),
        (0.05, 1.),
    ];
    s.post(LIME, p, &cap.map(|(r, k)| (r, lo + k * h)), n);
    if s.near() {
        for i in 0..n {
            let [a, b] = [i, i + 1].map(|k| point(p + radial(k, n) * 2.2, lo + 1.));
            s.rod(IRON, a, b, 0.05);
            s.rod(IRON, a, a - Vec3::Y, 0.04);
        }
    }
}

const GLASS: Colour = [150, 178, 184];
