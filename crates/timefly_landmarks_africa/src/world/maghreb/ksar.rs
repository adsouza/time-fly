//! Aït Benhaddou, a village of red earth on the caravan road from the Sahara to Marrakesh. The rich
//! families' kasbahs have four towers each, and on top of the hill are the walls of the old granary.
//!
//! `+z` looks over the river to the south-south-east.
use super::*;

const RED: Colour = [182, 126, 88];
const REDDER: Colour = [166, 108, 74];
const PALE_RED: Colour = [198, 148, 108];
const SCREE: Colour = [170, 128, 94];
const CRAG: Colour = [142, 104, 78];
const HALF: Vec2 = Vec2::new(98., 88.);
const PEAK: Vec2 = Vec2::new(-38., -27.);

/// The hill's height at `p`.
fn hill(p: Vec2) -> f32 {
    let d = p - PEAK;
    let r = Vec2::new(
        if d.x > 0. { 86. } else { 58. },
        if d.y > 0. { 74. } else { 59. },
    );
    let t = 1. - (d / r).length();
    let rough = 1. + 0.09 * (p.x * 0.17 + 1.).sin() * (p.y * 0.21).cos();
    (54. * t.max(0.).powf(1.25) * rough).min(51.)
}

/// The big houses: where they stand, how far they are turned, and how wide and high they are.
const KASBAHS: [[f32; 5]; 8] = [
    [38., 50., 0.05, 13., 9.],
    [60., 44., -0.2, 12., 10.],
    [16., 47., 0.1, 11., 8.5],
    [76., 26., -0.5, 11., 9.],
    [44., 28., 0., 12., 9.5],
    [20., 28., 0.15, 11., 8.],
    [-6., 40., 0.2, 10., 8.],
    [64., 10., -0.4, 10., 8.5],
];

pub(super) fn village(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    hillside(s, [SCREE, CRAG], HALF, 7., &hill);
    s.block(SCREE, [24., 40., 146., 90.], 0., LOW);
    granary(s, stage);
    if stage == "granary" {
        return;
    }
    let worn = stage == "worn";
    for (i, [x, z, turn, wide, high]) in KASBAHS.into_iter().enumerate() {
        kasbah(s, Vec2::new(x, z), turn, [wide, high], worn && i % 3 != 0);
    }
    let mut seed = 0;
    for row in 0..6 {
        for k in 0..14 {
            seed += 1;
            let p = Vec2::new(
                -26. + 8.6 * k as f32 + 3. * spread(seed * 3),
                60. - 10.4 * row as f32 + 3. * spread(seed * 5),
            );
            let near = KASBAHS
                .iter()
                .any(|b| p.distance(Vec2::new(b[0], b[1])) < 0.5 * b[3] + 5.);
            if near || hill(p) > 24. || p.x > 88. || spread(seed * 11) < 0.1 {
                continue;
            }
            home(s, p, seed, worn);
        }
    }
    wall(s, worn);
    if stage == "now" {
        // Palms and the bags of sand that make the ford.
        for i in 0..s.steps(9, 6, 4) {
            palm(
                s,
                Vec2::new(-52. + 8. * i as f32, 74. + 6. * spread(i * 3)),
                LOW,
                6. + 3. * spread(i),
            );
        }
    }
}

fn home(s: &mut Site, p: Vec2, seed: usize, worn: bool) {
    let foot = hill(p);
    let c = [RED, REDDER, PALE_RED][seed % 3];
    let size = Vec2::new(7. + 2. * spread(seed), 6.6 + 2. * spread(seed * 2));
    let share = if worn && spread(seed * 17) < 0.5 {
        0.45
    } else {
        1.
    };
    let top = foot + (4. + 3.4 * spread(seed * 7)) * share;
    s.placed(p, 0.16 * (spread(seed * 13) - 0.5), |s| {
        s.taper(
            c,
            [0., 0., size.x, size.y],
            0.,
            top,
            [0.95 * size.x, 0.95 * size.y],
        );
        if !s.near() || share < 1. {
            return;
        }
        let at = [0., 0., 0.94 * size.x, 0.94 * size.y];
        s.room(c, at, 0.35, [top, top + 0.7], [[0.; 2]; 4]);
        let front = 0.5 * size.y;
        s.panel(
            TIMBER,
            Vec2::new(0.8, front),
            Vec2::Y,
            [1.1, 2.],
            foot + 0.1,
        );
        for x in [-1.8, 2.4] {
            pane(
                s,
                NIGHT,
                Vec3::new(x, top - 1.7, front - 0.08),
                Vec2::Y,
                [0.5, 0.7],
            );
        }
    });
}

/// A family's castle: a square house with a tower at each corner, plain below and all patterns above.
fn kasbah(s: &mut Site, p: Vec2, turn: f32, [wide, high]: [f32; 2], broken: bool) {
    let foot = hill(p);
    s.placed(p, turn, |s| {
        let half = 0.5 * wide;
        let top = foot + if broken { 0.6 } else { 1. } * high;
        s.taper(
            RED,
            [0., 0., wide, wide],
            0.,
            top,
            [0.96 * wide, 0.96 * wide],
        );
        for (i, way) in [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]]
            .into_iter()
            .enumerate()
        {
            let q = Vec2::from(way) * (half - 0.7);
            let share = if broken {
                0.5 + 0.5 * spread(i * 5)
            } else {
                1.
            };
            tower(s, q, foot, 1.42 * high * share, broken);
        }
        if s.near() && !broken {
            s.teeth(RED, [0., 0., 0.95 * wide, 0.95 * wide], top, 1.5);
            for out in WAYS {
                let q = out * (0.485 * wide);
                sebka(s, PALE_RED, point(q, top - 2.4), out, [0.5 * wide, 1.8], 5);
                pane(s, NIGHT, point(q, foot + 0.42 * high), out, [0.6, 0.9]);
            }
        }
        s.panel(TIMBER, Vec2::new(0., half), Vec2::Y, [1.6, 2.6], foot + 0.1);
    });
}

fn tower(s: &mut Site, q: Vec2, foot: f32, h: f32, broken: bool) {
    let top = foot + h;
    s.taper(RED, [q.x, q.y, 3.6, 3.6], 0., top, [2.7, 2.7]);
    if !s.near() || broken {
        return;
    }
    // Slots and chevrons near the top, and a horn at each corner.
    for out in WAYS {
        let at = point(q + out * 1.42, top - 2.9);
        for x in [-0.7, 0., 0.7] {
            pane(s, REDDER, at + point(out.perp() * x, 0.), out, [0.34, 1.9]);
        }
        let horn = q + (out + out.perp()) * 1.1;
        s.taper(RED, [horn.x, horn.y, 0.7, 0.7], top, top + 1.1, [0.2, 0.2]);
    }
}

/// The fort and storehouse at the top: a wall round the summit and one broken tower.
fn granary(s: &mut Site, stage: &str) {
    let whole = stage == "granary" || stage == "ksar";
    let n = 11;
    for i in 0..n {
        let at = |i: usize| PEAK + radial(i, n) * Vec2::new(22., 17.);
        let (a, b) = (at(i), at(i + 1));
        let lo = hill(a).min(hill(b));
        if whole {
            rampart(s, REDDER, [a, b], [0., lo + 4.4], 1.4, 0.7);
        } else if i % 3 != 0 {
            worn_wall(s, REDDER, [a, b], 1.5, [lo + 0.6, lo + 2.8], i);
        }
    }
    let y = hill(PEAK) - 0.4;
    let h = if whole { 7.6 } else { 5.6 };
    s.taper(RED, [PEAK.x, PEAK.y, 11., 8.6], y - 4., y + h, [10.2, 7.9]);
    if whole {
        s.teeth(RED, [PEAK.x, PEAK.y, 10.2, 7.9], y + h, 1.4);
    }
    s.panel(NIGHT, PEAK + Vec2::Y * 4.3, Vec2::Y, [1.3, 2.4], y + 0.3);
}

/// The village wall by the river, with a gate and two corner towers.
fn wall(s: &mut Site, worn: bool) {
    let line = [
        [-30., 50.],
        [-8., 66.],
        [30., 70.],
        [70., 64.],
        [90., 44.],
        [90., 14.],
    ]
    .map(Vec2::from);
    for (i, w) in line.windows(2).enumerate() {
        if worn {
            worn_wall(s, RED, [w[0], w[1]], 1., [1., 3.4], i + 40);
        } else {
            rampart(s, RED, [w[0], w[1]], [0., 4.2], 1., 0.);
        }
    }
    for p in [line[1], line[3], line[4]] {
        let h = if worn { 4.4 } else { 7.6 };
        s.taper(REDDER, [p.x, p.y, 4.6, 4.6], 0., h, [3.6, 3.6]);
    }
    s.block(RED, [18., 69.4, 6., 2.6], 0., 5.6);
    s.panel(NIGHT, Vec2::new(18., 70.7), Vec2::Y, [2.4, 3.6], LOW);
}
