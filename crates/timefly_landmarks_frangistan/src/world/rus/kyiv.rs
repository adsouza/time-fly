//! Saint Sophia of Kyiv: thirteen domes for one and twelve, first of lead over walls of pink brick, later
//! white with green and gold pears, and a sky-blue bell tower. `+x` is where the five apses look.
use super::*;

const PINK: Colour = [206, 158, 136];
const PLINTH: Colour = [224, 206, 180];
const GREEN: Colour = [78, 128, 104];
const TURQUOISE: Colour = [96, 158, 164];

pub(super) fn sophia(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    s.block(
        if phase == "ruin" { GRASS } else { FLAGS },
        [14., 10., 112., 96.],
        0.,
        0.62,
    );
    if phase == "mended" {
        baroque(s, false);
    } else if phase == "now" {
        baroque(s, true);
        s.placed(Vec2::new(52., 45.), 0., bells);
        for (i, p) in [
            (34., -26.),
            (52., -20.),
            (26., 46.),
            (-32., -30.),
            (-34., 32.),
        ]
        .iter()
        .enumerate()
        {
            tree(s, Vec2::from(*p), 9., i);
        }
    } else {
        old(s, phase == "ruin");
    }
}

/// Where the twelve small domes stand round the big one: `(x, z, floor)`.
const ROUND: [(f32, f32, f32); 12] = [
    (6.6, -5.6, 1.),
    (6.6, 5.6, 1.),
    (-6.6, -5.6, 1.),
    (-6.6, 5.6, 1.),
    (6.6, -12., 0.),
    (6.6, 12., 0.),
    (0., -12., 0.),
    (0., 12., 0.),
    (-6.6, -12., 0.),
    (-6.6, 12., 0.),
    (-13., -5.6, 0.),
    (-13., 5.6, 0.),
];

fn old(s: &mut Site, ruin: bool) {
    let two = [PINK, if ruin { [120, 122, 112] } else { LEAD }];
    let mid = Vec2::new(-2., 3.);
    if ruin {
        // Nobody has mended the west side for a very long time.
        s.broken(PINK, [mid.x - 19., mid.y, 6., 46.], 0., 7.);
        s.strewn(PINK, [mid.x - 21., mid.y, 14., 44.], 0.6, 40, 1.2);
        for i in 0..8 {
            let p = mid + Vec2::new(-20. + (i % 3) as f32, -20. + 5.6 * i as f32);
            s.boulder([104, 132, 78], p, 0.4, 1.6);
        }
    } else {
        s.block(PINK, [mid.x - 2., mid.y, 38., 52.], 0., 6.2);
        s.block(LEAD, [mid.x - 2., mid.y, 38.4, 52.4], 6.1, 6.5);
        for v in [Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
            let (half, long) = if v.x != 0. { (19., 52.) } else { (26., 38.) };
            let c = mid + Vec2::new(-2., 0.) + half * v;
            for t in bays(long, 8) {
                s.light(PLINTH, point(c + t * v.perp(), LOW), v, [3.9, 4.8], false);
                s.light(
                    DARK,
                    point(c + t * v.perp() + 0.05 * v, LOW),
                    v,
                    [3.2, 4.4],
                    false,
                );
            }
        }
    }
    s.block(PINK, [mid.x, mid.y, 31., 38.], 0., 12.4);
    s.block(two[1], [mid.x, mid.y, 31.4, 38.4], 12.3, 12.8);
    for v in [Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
        let (half, long) = if v.x != 0. { (15.5, 38.) } else { (19., 31.) };
        let c = mid + half * v;
        for t in bays(long, 7) {
            s.light(DARK, point(c + t * v.perp(), 7.6), v, [1.8, 3.6], false);
            if s.near() {
                // Thin red lines of brick, with pale lines between them.
                let p = c + (t + 2.6) * v.perp() + 0.1 * v;
                s.block(PLINTH, [p.x, p.y, 0.7, 0.7], 0., 12.3);
            }
        }
    }
    let e = mid.x + 15.;
    let z = mid.y;
    apses(
        s,
        two,
        e,
        &[
            (z - 13., 2.8, 11.),
            (z - 6.8, 2.8, 12.),
            (z, 4.2, 14.4),
            (z + 6.8, 2.8, 12.),
            (z + 13., 2.8, 11.),
        ],
    );
    s.block(PINK, [mid.x, mid.y, 21., 9.6], 12.4, 17.4);
    s.block(PINK, [mid.x, mid.y, 9.6, 25.], 12.4, 17.4);
    for v in SIDES {
        let half = if v.x != 0. { 10.5 } else { 12.5 };
        let side = 4.8 * v.perp();
        scallops(
            s,
            two,
            [mid + half * v - side, mid + half * v + side],
            v,
            17.4,
            1,
            half,
        );
    }
    s.block(PINK, [mid.x, mid.y, 9.6, 9.6], 17.3, 21.6);
    drum(s, two, mid, 4.1, [21.5, 27.4], Cap::Lid);
    for (i, (x, z, up)) in ROUND.into_iter().enumerate() {
        if ruin && i > 7 {
            // These have fallen in.
            s.post(PINK, mid + Vec2::new(x, z), &[(2., 12.3), (2., 13.6)], 10);
            continue;
        }
        let lo = 12.6 + 3.2 * up;
        drum(s, two, mid + Vec2::new(x, z), 2., [lo, lo + 4.6], Cap::Lid);
    }
    for z in [-20., 20.] {
        if ruin {
            break;
        }
        // Round towers with the prince's stairs in them.
        let p = mid + Vec2::new(-17., z);
        s.post(PINK, p, &[(3.6, 0.), (3.6, 17.), (0., 17.)], 14);
        s.dome_on(LEAD, p.into(), 16.9, 3.7, 3.);
    }
}

/// A pear-shaped dome with a small one on its top, as Ukraine's churches have.
fn pear(s: &mut Site, [wall, roof, top]: [Colour; 3], p: Vec2, r: f32, [lo, eaves]: [f32; 2]) {
    s.post(
        wall,
        p,
        &[
            (r, lo),
            (r, eaves),
            (1.14 * r, eaves + 0.1),
            (1.14 * r, eaves + 0.5),
            (0., eaves + 0.5),
        ],
        12,
    );
    if s.near() {
        for i in 0..8 {
            let v = Vec2::from_angle(std::f32::consts::FRAC_PI_4 * (i as f32 + 0.5));
            let high = 0.6 * (eaves - lo);
            s.light(
                DARK,
                point(p + 0.98 * r * v, eaves - 0.4 - high),
                v,
                [0.36 * r, high],
                false,
            );
        }
    }
    let y = eaves + 0.4;
    let line = [
        (1.12, 0.),
        (1.22, 0.45),
        (1.02, 0.95),
        (0.5, 1.4),
        (0.34, 1.7),
        (0.34, 2.3),
    ];
    s.post(roof, p, &line.map(|(a, b)| (a * r, y + b * r)), 12);
    s.onion(top, p, y + 2.25 * r, [0.4 * r, 0.9 * r], 0.42);
    cross(s, p, y + 3.05 * r, 0.8 + 0.4 * r);
}

fn baroque(s: &mut Site, full: bool) {
    let mid = Vec2::new(-4., 3.);
    s.block(WHITE, [mid.x - 1., mid.y, 40., 54.], 0., 12.6);
    s.taper(
        GREEN,
        [mid.x - 1., mid.y, 41.4, 55.4],
        12.5,
        15.,
        [32., 40.],
    );
    for v in [Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
        let (half, long) = if v.x != 0. { (20., 54.) } else { (27., 40.) };
        let c = mid + Vec2::new(-1., 0.) + half * v;
        strips(
            s,
            WHITE,
            [c - 0.5 * long * v.perp(), c + 0.5 * long * v.perp()],
            v,
            [0., 12.4],
            8,
        );
        for t in bays(long, 8) {
            s.light(PANE, point(c + t * v.perp(), 2.2), v, [1.6, 3.4], false);
        }
        // Curly gables over the doors.
        let line: Vec<_> = [
            (-4.6, 0.),
            (4.6, 0.),
            (4., 1.6),
            (2.6, 2.4),
            (2.2, 4.2),
            (0., 5.4),
            (-2.2, 4.2),
            (-2.6, 2.4),
            (-4., 1.6),
        ]
        .map(Vec2::from)
        .to_vec();
        s.crest(WHITE, point(c, 12.4), v, &line, 0.8);
    }
    let e = mid.x + 19.;
    let z = mid.y;
    let two = [WHITE, GREEN];
    apses(
        s,
        two,
        e,
        &[
            (z - 21., 2.4, 10.),
            (z - 13., 2.8, 12.),
            (z - 6.8, 2.8, 12.6),
            (z, 4.2, 15.),
            (z + 6.8, 2.8, 12.6),
            (z + 13., 2.8, 12.),
            (z + 21., 2.4, 10.),
        ],
    );
    s.block(WHITE, [mid.x, mid.y, 26., 30.], 12.4, 17.6);
    s.taper(GREEN, [mid.x, mid.y, 27., 31.], 17.5, 19., [18., 20.]);
    let tones = [WHITE, GREEN, GOLD];
    s.block(WHITE, [mid.x, mid.y, 9.6, 9.6], 17.4, 21.4);
    pear(s, [WHITE, GOLD, GOLD], mid, 4., [21.3, 28.]);
    for (x, z, up) in ROUND {
        let lo = 15.6 + 1.8 * up;
        pear(s, tones, mid + Vec2::new(x, z), 1.7, [lo, lo + 5.2]);
    }
    for (x, z) in [
        (-17., -22.),
        (-17., 22.),
        (4., -23.),
        (4., 23.),
        (-6., -23.),
        (-6., 23.),
    ] {
        if !full {
            break;
        }
        let p = mid + Vec2::new(x, z);
        s.block(WHITE, [p.x, p.y, 6.4, 6.4], 12.4, 16.);
        pear(s, tones, p, 2.4, [15.9, 20.6]);
    }
}

/// Four floors of sky blue with white plaster on every bit of it. 76 m.
fn bells(s: &mut Site) {
    let mut lo = 0.;
    for (i, (half, high)) in [(9.4, 16.), (7.8, 15.), (6.6, 14.), (5.6, 13.)]
        .into_iter()
        .enumerate()
    {
        let hi = lo + high;
        s.block(TURQUOISE, [0., 0., 2. * half, 2. * half], lo, hi);
        s.block(
            WHITE,
            [0., 0., 2. * half + 1.6, 2. * half + 1.6],
            hi - 0.9,
            hi,
        );
        for v in SIDES {
            let c = half * v;
            for t in [-0.94, -0.62, 0.62, 0.94] {
                s.post(
                    WHITE,
                    c + t * half * v.perp(),
                    &[(0.5, lo), (0.5, hi - 0.8)],
                    6,
                );
            }
            let wide = 0.62 * half;
            let y = if i == 0 { LOW } else { lo + 1.4 };
            s.light(WHITE, point(c, y), v, [wide + 1.2, 0.66 * high], false);
            s.light(DARK, point(c + 0.06 * v, y), v, [wide, 0.6 * high], false);
            if s.near() {
                // Plaster leaves and faces.
                for k in 0..6 {
                    let p = c + (k as f32 - 2.5) * 0.3 * half * v.perp();
                    let y = hi - 3. + 0.5 * (k % 2) as f32;
                    s.square_pane(WHITE, point(p + 0.05 * v, y), v, [0.8, 1.1]);
                }
            }
        }
        lo = hi;
    }
    let p = Vec2::ZERO;
    s.post(WHITE, p, &[(4.6, lo - 0.1), (4.4, lo + 2.4)], 12);
    let y = lo + 2.3;
    s.post(
        GOLD,
        p,
        &[
            (4.8, y),
            (5.3, y + 1.8),
            (4.4, y + 4.2),
            (1.9, y + 6.4),
            (1.3, y + 7.6),
            (1.3, y + 10.),
        ],
        12,
    );
    s.onion(GOLD, p, y + 9.9, [1.5, 3.2], 0.42);
    cross(s, p, y + 12.8, 2.6);
}
