//! Dizengoff Square, the round heart of Tel Aviv's White City. `+x` runs north and `+z` east. The
//! houses round it follow the outlines on the map.
use super::*;

const WHITE: Colour = [238, 234, 224];
const CREAM: Colour = [226, 216, 194];
const SHADOW: Colour = [92, 100, 106];
const PAVING: Colour = [202, 194, 180];
const LAWN: Colour = [112, 150, 78];
/// The houses whose curved fronts look onto the square: outline and storeys.
const HOUSES: [(&[(f32, f32)], usize); 7] = [
    (
        &[
            (-9., -49.),
            (8., -47.),
            (17., -66.),
            (3., -68.),
            (-17., -67.),
            (-23., -59.),
            (-27., -58.),
            (-33., -64.),
            (-44., -58.),
            (-50., -53.),
            (-34., -38.),
            (-20., -47.),
        ],
        4,
    ),
    (
        &[
            (-44., -28.),
            (-52., -35.),
            (-57., -28.),
            (-63., -30.),
            (-65., -20.),
            (-65., -8.),
            (-63., 1.),
            (-53., -2.),
            (-51., -15.),
        ],
        4,
    ),
    (
        &[
            (-47., 23.),
            (-66., 25.),
            (-65., 42.),
            (-55., 56.),
            (-48., 63.),
            (-40., 67.),
            (-32., 68.),
            (-24., 68.),
            (-20., 49.),
            (-33., 41.),
            (-40., 33.),
        ],
        5,
    ),
    (
        &[
            (28., 42.),
            (15., 48.),
            (0., 52.),
            (-4., 66.),
            (7., 66.),
            (27., 68.),
            (39., 48.),
        ],
        5,
    ),
    (
        &[
            (43., 29.),
            (44., 31.),
            (61., 38.),
            (66., 25.),
            (57., 22.),
            (62., 9.),
            (66., 0.),
            (51., 1.),
            (48., 15.),
        ],
        4,
    ),
    (
        &[
            (56., -52.),
            (40., -60.),
            (27., -42.),
            (38., -33.),
            (45., -21.),
            (66., -24.),
            (66., -36.),
            (64., -45.),
            (50., -36.),
            (46., -41.),
        ],
        4,
    ),
    (&[(65., -54.), (66., -67.), (47., -67.), (42., -64.)], 3),
];

pub(super) fn square(s: &mut Site) {
    s.block(PAVING, [0., 0., 134., 138.], 0., 0.6);
    for (i, (line, floors)) in HOUSES.into_iter().enumerate() {
        let line: Vec<_> = line.iter().copied().map(Vec2::from).collect();
        house(s, &line, floors, if i % 3 == 1 { CREAM } else { WHITE });
    }
    match s.phase {
        Some("garden") => garden(s),
        Some("deck") => deck(s),
        _ => {
            lawns(s, 0.6);
            fountain(s, 0.6, 9.);
            for i in 0..10 {
                let p = Vec2::from_angle(TAU * (i as f32 + 0.3) / 10.) * 23.;
                s.tree(p, 0.6, 5.4);
            }
        }
    }
}

/// White storeys with long shadowed balconies between their rounded parapets.
fn house(s: &mut Site, line: &[Vec2], floors: usize, c: Colour) {
    let mid = line.iter().sum::<Vec2>() / line.len() as f32;
    // Drawn in toward the middle by about a metre.
    let far = line.iter().map(|p| p.distance(mid)).fold(0., f32::max);
    let within: Vec<_> = line
        .iter()
        .map(|p| mid + (*p - mid) * (1. - 1.2 / far))
        .collect();
    let step = 3.4;
    let top = 0.6 + step * floors as f32;
    if !s.near() {
        s.polygon(c, line, 0.6, top + 0.9);
        s.block(c, [mid.x, mid.y, 4., 4.], top + 0.9, top + 3.);
        return;
    }
    s.polygon(SHADOW, &within, 0.6, top);
    for i in 0..floors {
        let y = 0.6 + step * i as f32;
        prism(s.m.part(c), line, y + 2.75, y + step + 0.95, true);
        prism_colliders(&mut s.m, line, y + 2.75, y + step + 0.95);
        if s.full() {
            // Doors, piers and window frames break up the shadow.
            for (k, &a) in within.iter().enumerate() {
                let b = within[(k + 1) % within.len()];
                let n = ((b - a).length() / 4.) as usize;
                for j in 0..n {
                    let p = a.lerp(b, (j as f32 + 0.5) / n as f32);
                    s.block(c, [p.x, p.y, 0.9, 0.9], y, y + 2.75);
                }
            }
        }
    }
    s.block(c, [mid.x, mid.y, 4., 4.], top, top + 3.);
}

fn disc(s: &mut Site, c: Colour, r: f32, lo: f32, hi: f32) {
    s.turn(c, [0., 0.], &[(r, lo), (r, hi)]);
}

/// Four quarters of grass inside the ring, parted by paths.
fn lawns(s: &mut Site, lo: f32) {
    disc(s, PAVING, 30., lo - 0.05, lo + 0.12);
    let n = s.steps(12, 7, 4);
    for k in 0..6 {
        let from = TAU * (k as f32 + 0.08) / 6.;
        let turn = TAU * 0.84 / 6.;
        let at = |r: f32, i: usize| Vec2::from_angle(from + turn * i as f32 / n as f32) * r;
        let line: Vec<_> = (0..=n)
            .map(|i| at(27.5, i))
            .chain((0..=n).rev().map(|i| at(17., i)))
            .collect();
        s.polygon(LAWN, &line, lo + 0.1, lo + 0.3);
    }
}

/// The first square: a garden with a round pool.
fn garden(s: &mut Site) {
    lawns(s, 0.6);
    s.ring(WHITE, Vec2::ZERO, [7., 7.6], 0.7, 1.3);
    disc(s, WATER, 7.1, 0.7, 1.05);
    s.roundel(
        WHITE,
        [0., 0.],
        &[(1.4, 0.8), (0.4, 1.4), (0.3, 2.2), (1.7, 2.7), (1.6, 2.9)],
    );
    for i in 0..12 {
        let p = Vec2::from_angle(TAU * (i as f32 + 0.5) / 12.) * 22.;
        s.tree(p, 0.7, 4.2);
        let q = Vec2::from_angle(TAU * i as f32 / 12.) * 13.6;
        s.block(TIMBER, [q.x, q.y, 1.3, 1.3], 0.7, 1.15);
    }
}

/// From 1978 people crossed on a plaza raised on columns, the traffic running under it.
fn deck(s: &mut Site) {
    let (lo, hi) = (5.1, 5.8);
    disc(s, [186, 180, 168], 29., lo, hi);
    for i in 0..16 {
        let p = radial(i, 16) * 21.;
        s.block(WHITE, [p.x, p.y, 1., 1.], 0.6, lo);
    }
    s.ring(WHITE, Vec2::ZERO, [28.6, 29.1], hi, hi + 1.);
    // Four long ramps come down to the streets.
    for k in 0..4 {
        s.placed(Vec2::ZERO, 0.5 * PI * k as f32 + 0.25 * PI, |s| {
            let n = s.steps(12, 6, 3);
            for i in 0..n {
                let t = (i as f32 + 0.5) / n as f32;
                let x = 28. + 20. * t;
                let y = hi - (hi - 0.7) * t;
                s.block(PAVING, [x, 0., 20. / n as f32, 5.], (y - 0.8).max(0.6), y);
            }
        });
    }
    for i in 0..10 {
        let p = Vec2::from_angle(TAU * (i as f32 + 0.5) / 10.) * 22.;
        s.block(CREAM, [p.x, p.y, 2.6, 2.6], hi, hi + 0.8);
        s.tree(p, hi + 0.7, 3.4);
    }
    fountain(s, hi, 7.5);
}

/// Yaacov Agam's Fire and Water: rings of painted fins that turned, one over another, in a pool.
fn fountain(s: &mut Site, lo: f32, r: f32) {
    s.ring(WHITE, Vec2::ZERO, [r - 0.6, r], lo, lo + 0.75);
    disc(s, WATER, r - 0.5, lo, lo + 0.45);
    let tones: [Colour; 6] = [
        [204, 58, 52],
        [232, 146, 48],
        [240, 210, 74],
        [74, 154, 92],
        [58, 110, 178],
        [120, 78, 150],
    ];
    s.with_finish(Finish::Matte, |s| {
        for (k, (out, h)) in [(5.2, 1.), (4.1, 1.), (3., 1.), (1.9, 1.1)]
            .into_iter()
            .enumerate()
        {
            let y = lo + 0.6 + 1.05 * k as f32;
            s.ring(METAL, Vec2::ZERO, [out - 0.9, out], y, y + 0.12);
            let n = s.steps(48, 24, 12);
            for i in 0..n {
                let way = radial(i, n);
                let (a, b) = (way * out, radial(i, n) * (out + 0.25));
                let c = tones[(i * 6 / n + k) % 6];
                segment(&mut s.m, c, a, b, y, y + h, 0.16);
            }
        }
        s.roundel(
            METAL,
            [0., 0.],
            &[
                (0.9, lo + 0.4),
                (0.7, lo + 4.8),
                (0.3, lo + 5.4),
                (0., lo + 5.6),
            ],
        );
    });
}
