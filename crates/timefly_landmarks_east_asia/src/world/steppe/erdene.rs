//! Erdene Zuu: a square of white stupas on the ground where the palace of Karakorum was. `+x` is
//! about north and `+z` about east, which is where its first temples look.
use super::karakorum::{palace, ruins};
use super::*;

const HALF: Vec2 = Vec2::new(230., 252.);
/// The wall: its middle, its length along each axis, and how high it is.
const MID: Vec2 = Vec2::new(2., -6.5);
const WALL: Vec2 = Vec2::new(420., 473.);
const HIGH: f32 = 3.;
/// The gates, near the middle of each side.
const GATES: [(Vec2, f32); 4] = [
    (Vec2::new(-208., -12.), 0.5 * PI),
    (Vec2::new(212., -33.), -0.5 * PI),
    (Vec2::new(30., 230.), 0.),
    (Vec2::new(-24., -243.), PI),
];
const ZUU: [f32; 3] = [-130., -107., -82.];

pub(super) fn zuu(s: &mut Site) {
    let state = s.phase.unwrap_or("now");
    s.block(STEPPE, [0., 0., 2. * HALF.x, 2. * HALF.y], 0., LOW);
    if matches!(state, "palace" | "ruins") {
        let whole = state == "palace";
        earth_wall(s, whole);
        s.placed(MID, 0.5 * PI, if whole { palace } else { ruins });
        if whole {
            court(s);
        }
        return;
    }
    three_temples(s);
    if state == "first" {
        earth_wall(s, false);
        tents(s, 60, |p| p.distance(Vec2::new(-106., -120.)) > 66.);
        return;
    }
    hundred_stupas(s);
    for x in [-111., -93.] {
        s.block([164, 104, 78], [x, -45., 7.4, 7.4], 0., LOW + 4.6);
        s.swept_roof(
            TEMPLE.tile,
            Vec2::new(x, -45.),
            Vec2::splat(4.8),
            1.,
            [LOW + 4.6, 2.4],
        );
    }
    if state != "walled" {
        golden_stupa(s, Vec2::new(-4., -104.));
        lavrin(s, Vec2::new(93., -107.));
        tibetan_house(s, [29., -119., 6., 6.], 4.4);
    }
    paths(s);
    match state {
        "walled" => town(s, 26, 60),
        "crowded" => town(s, 56, 36),
        _ => {
            // The floor of the great assembly hall, and two houses of the museum.
            s.block(DUST, [-60., -46., 26., 26.], 0., LOW + 0.5);
            for i in 0..36 {
                let p = Vec2::new(-71. + 4.4 * (i % 6) as f32, -57. + 4.4 * (i / 6) as f32);
                s.block(GREY, [p.x, p.y, 0.9, 0.9], LOW, LOW + 0.8);
            }
            for [x, z, l, w] in [[-190., -49., 20., 20.], [86., 29., 9., 9.]] {
                s.block(LIME, [x, z, l, w], 0., LOW + 3.4);
                s.taper(
                    TEMPLE.tile,
                    [x, z, l + 1., w + 1.],
                    LOW + 3.4,
                    LOW + 5.6,
                    [0.3, 0.3],
                );
            }
        }
    }
}

/// The four corners of the wall, in order.
fn corners() -> [Vec2; 4] {
    [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)].map(|(a, b)| MID + 0.5 * WALL * Vec2::new(a, b))
}

/// The palace's own wall of rammed earth, `whole` or worn down.
fn earth_wall(s: &mut Site, whole: bool) {
    let earth = [170, 148, 112];
    for i in 0..4 {
        let (a, b) = (corners()[i], corners()[(i + 1) % 4]);
        let n = 24;
        for k in 0..n {
            let [p, q] = [k, k + 1].map(|k| a.lerp(b, k as f32 / n as f32));
            let gate = whole && k == n / 2;
            let h = if whole {
                3.6
            } else {
                0.9 + 0.9 * spread(i * 31 + k)
            };
            if !gate {
                s.walling(earth, [p, q], if whole { 2.4 } else { 3.4 }, [0., LOW + h]);
            }
        }
    }
}

/// Long storehouses beside the khan's hall, and tents.
fn court(s: &mut Site) {
    for side in [-1., 1.] {
        for x in [-60., 0., 60.] {
            s.placed(MID + Vec2::new(x, side * 90.), 0., |s| {
                s.block(TEMPLE.wall, [0., 0., 44., 12.], 0., LOW + 5.);
                s.swept_roof(
                    TEMPLE.tile,
                    Vec2::ZERO,
                    Vec2::new(24., 8.),
                    17.,
                    [LOW + 5., 4.],
                );
            });
        }
    }
    tents(s, 90, |p| {
        let q = (p - MID).abs();
        q.x > 60. && !(q.x < 96. && q.y < 112.)
    });
}

/// Felt tents in loose rows inside the wall, where `keep` lets them stand.
fn tents(s: &mut Site, n: usize, keep: impl Fn(Vec2) -> bool) {
    for i in 0..n {
        let u = Vec2::new(spread(i * 13 + 7), spread(i * 31 + 3)) - 0.5;
        let p = MID + (WALL - 40.) * u;
        if keep(p) {
            s.ger(p, 2.7 + 0.5 * spread(i * 3));
        }
    }
}

/// A two-storey temple in the Chinese way, facing `+z`.
fn temple(s: &mut Site, p: Vec2, [l, w]: [f32; 2]) {
    s.block(GREY, [p.x, p.y, l + 3., w + 3.], 0., LOW + 1.);
    let foot = Vec3::new(p.x, LOW, p.y + 0.5 * w + 4.);
    s.climb(GREY, foot, foot + Vec3::new(0., 1., -2.6), 4., 0.);
    let lo = LOW + 1.;
    s.hall(TEMPLE, [p.x, p.y, l - 3., w - 3.4], lo, 5, [4., 3.2]);
    let up = lo + 6.4;
    s.block(TEMPLE.wall, [p.x, p.y, 0.5 * l, 0.4 * w], up, up + 3.2);
    let half = Vec2::new(0.25 * l + 1.9, 0.2 * w + 1.9);
    s.swept_roof(TEMPLE.tile, p, half, 0.2 * l, [up + 3.2, 2.8]);
    s.ridge(GOLD, p, 0.2 * l, up + 6., 0.6);
}

/// The three of 1586, for the Buddha as a child, a man and to come, in a yard of their own.
fn three_temples(s: &mut Site) {
    for (i, x) in ZUU.into_iter().enumerate() {
        let size = if i == 1 { [18., 15.] } else { [17., 14.] };
        temple(s, Vec2::new(x, -148.), size);
    }
    let brick = [150, 132, 112];
    let (x0, x1, z0, z1) = (-146., -66., -164., -122.);
    for (a, b) in [
        ((x0, z1), (x0, z0)),
        ((x0, z0), (x1, z0)),
        ((x1, z0), (x1, z1)),
        ((x1, z1), (-100., z1)),
        ((-112., z1), (x0, z1)),
    ] {
        s.walling(brick, [a.into(), b.into()], 0.7, [0., LOW + 2.2]);
        s.walling(
            TEMPLE.tile,
            [a.into(), b.into()],
            1.2,
            [LOW + 2.2, LOW + 2.6],
        );
    }
    for x in [-138., -74.] {
        s.hall(TEMPLE, [x, -112., 10., 6.], LOW + 0.3, 3, [3., 2.2]);
    }
}

/// A stupa on a square foot `r` wide: steps, a round body, a gilt spire.
fn stupa(s: &mut Site, p: Vec2, r: f32, lo: f32) {
    let n = s.steps(12, 8, 5);
    s.block(LIME, [p.x, p.y, r, r], 0., lo + 0.42 * r);
    s.block(
        LIME,
        [p.x, p.y, 1.12 * r, 1.12 * r],
        lo + 0.42 * r,
        lo + 0.5 * r,
    );
    if s.near() {
        s.block(
            LIME,
            [p.x, p.y, 0.84 * r, 0.84 * r],
            lo + 0.5 * r,
            lo + 0.6 * r,
        );
    }
    let y = lo + 0.56 * r;
    let body = [
        (0.28 * r, y),
        (0.36 * r, y + 0.34 * r),
        (0.26 * r, y + 0.52 * r),
        (0.1 * r, y + 0.56 * r),
    ];
    s.post(LIME, p, &body, n);
    let spire = [
        (0.11 * r, y + 0.54 * r),
        (0.04 * r, y + 1.05 * r),
        (0., y + 1.2 * r),
    ];
    s.post(GOLD, p, &spire, s.steps(8, 6, 4));
}

/// The wall of 1734 to 1806, with a stupa every twenty steps.
fn hundred_stupas(s: &mut Site) {
    for i in 0..4 {
        let (a, b) = (corners()[i], corners()[(i + 1) % 4]);
        let n = if i % 2 == 0 { 22 } else { 24 };
        let at = |k: usize| a.lerp(b, k as f32 / n as f32);
        let gate = GATES
            .iter()
            .map(|g| g.0)
            .min_by(|p, q| near_line(*p, a, b).total_cmp(&near_line(*q, a, b)))
            .unwrap_or(a);
        let way = (b - a).normalize();
        for (from, to) in [(a, gate - way * 5.), (gate + way * 5., b)] {
            s.walling(LIME, [from, to], 1.4, [0., LOW + HIGH]);
            s.walling(
                [176, 112, 82],
                [from, to],
                1.8,
                [LOW + HIGH, LOW + HIGH + 0.4],
            );
        }
        for k in 0..n {
            let p = at(k);
            if p.distance(gate) > 9. {
                stupa(s, p, 5., LOW + 0.8);
            }
        }
    }
    for (p, turn) in GATES {
        s.placed(p, turn, gate_house);
    }
}

fn near_line(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    (p - a).perp_dot((b - a).normalize()).abs()
}

fn gate_house(s: &mut Site) {
    for side in [-1., 1.] {
        s.block(LIME, [side * 3.9, 0., 4., 8.], 0., LOW + 5.);
    }
    s.block(LIME, [0., 0., 11.8, 8.], LOW + 3.8, LOW + 5.);
    s.block(TEMPLE.post, [0., 0., 9.6, 5.8], LOW + 5., LOW + 7.6);
    s.swept_roof(
        TEMPLE.tile,
        Vec2::ZERO,
        Vec2::new(7.2, 5.2),
        3.4,
        [LOW + 7.6, 3.],
    );
    s.ridge(GOLD, Vec2::ZERO, 3.4, LOW + 10.6, 0.5);
}

fn golden_stupa(s: &mut Site, p: Vec2) {
    s.block(GREY, [p.x, p.y, 17., 17.], 0., LOW + 0.9);
    stupa(s, p, 7.6, LOW + 0.9);
    for k in 0..8 {
        let way = [
            (-1., -1.),
            (0., -1.),
            (1., -1.),
            (1., 0.),
            (1., 1.),
            (0., 1.),
            (-1., 1.),
            (-1., 0.),
        ];
        stupa(s, p + Vec2::from(way[k]) * 7., 1.8, LOW + 0.9);
    }
}

/// White walls that lean in, with a dark red band at the top.
fn tibetan_house(s: &mut Site, [x, z, l, w]: [f32; 4], h: f32) {
    let y = LOW + h;
    s.taper(LIME, [x, z, l, w], 0., y - 0.9, [l - 0.8, w - 0.8]);
    s.block([124, 52, 42], [x, z, l - 0.5, w - 0.5], y - 0.9, y);
    s.block(LIME, [x, z, l - 0.1, w - 0.1], y, y + 0.2);
    if s.near() {
        let n = (l / 3.) as usize;
        for i in 0..n {
            let u = x + l * ((i as f32 + 0.5) / n as f32 - 0.5) * 0.9;
            for v in [-1., 1.] {
                let at = [u, z + v * (0.5 * w - 0.08), 0.9, 0.3];
                s.block([60, 46, 42], at, LOW + 0.4 * h, LOW + 0.7 * h);
            }
        }
    }
}

/// Lavrin Süm, the temple that the monks use today.
fn lavrin(s: &mut Site, p: Vec2) {
    tibetan_house(s, [p.x, p.y, 28., 13.], 6.4);
    tibetan_house(s, [p.x, p.y - 1., 13., 8.], 9.8);
    s.block(
        [124, 52, 42],
        [p.x, p.y + 7.4, 8., 3.],
        LOW + 3.6,
        LOW + 4.4,
    );
    for x in [-3.4, 3.4] {
        s.block([150, 62, 48], [p.x + x, p.y + 8.4, 0.5, 0.5], 0., LOW + 3.7);
    }
    for x in [-13., -6., 6., 13.] {
        let jar = [(0.4, LOW + 6.5), (0.5, LOW + 7.3), (0., LOW + 8.6)];
        s.post(GOLD, p + Vec2::new(x, 5.4), &jar, s.steps(8, 6, 4));
    }
    let (a, b) = (p - 21.5, p + 21.5);
    let ring = [a, Vec2::new(b.x, a.y), b, Vec2::new(a.x, b.y)];
    for i in 0..4 {
        s.walling(TIMBER, [ring[i], ring[(i + 1) % 4]], 0.15, [0., LOW + 1.2]);
    }
}

/// Swept ways from gate to gate.
fn paths(s: &mut Site) {
    for [x, z, l, w] in [
        [2., -22., 412., 5.],
        [-2., -6., 5., 462.],
        [-106., -72., 5., 96.],
    ] {
        s.block(DUST, [x, z, l, w], 0., LOW + 0.1);
    }
}

/// `temples` small temples in rows, and the monks' tents between them.
fn town(s: &mut Site, temples: usize, gers: usize) {
    let taken = |p: Vec2| {
        let zuu = (p - Vec2::new(-106., -138.)).abs();
        let lavrin = (p - Vec2::new(93., -107.)).abs();
        let gold = (p - Vec2::new(8., -108.)).abs();
        let small = (p - Vec2::new(-102., -45.)).abs();
        zuu.x < 54. && zuu.y < 46.
            || lavrin.max_element() < 34.
            || gold.x < 38. && gold.y < 24.
            || small.x < 26. && small.y < 14.
            || (p.y + 22.).abs() < 10.
            || (p.x + 2.).abs() < 10.
    };
    let (rows, cols) = (11, 10);
    let mut built = Vec::new();
    for i in 0..rows * cols {
        // Every place in turn, but not in order, so a small town has gaps all over.
        let k = i * 37 % (rows * cols);
        let p = Vec2::new(
            -180. + 40. * (k % cols) as f32,
            -214. + 40. * (k / cols) as f32,
        );
        if built.len() < temples && !taken(p) && p.y < 214. {
            let l = 9. + 6. * spread(k * 3);
            if k % 4 == 1 {
                tibetan_house(s, [p.x, p.y, l, 8.], 5.);
            } else {
                s.hall(TEMPLE, [p.x, p.y, l, 6.6], LOW, 3, [3.2, 2.6]);
            }
            built.push(p);
        }
    }
    tents(s, gers, |p| {
        !taken(p) && built.iter().all(|q| p.distance(*q) > 16.)
    });
}
