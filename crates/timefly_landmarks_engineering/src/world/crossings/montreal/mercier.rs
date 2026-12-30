//! The Honoré-Mercier Bridge at the Lachine Rapids: the bridge of 1934 with its steel arch, its south
//! end raised over the Seaway in 1959, and the second bridge built against it in 1963.
use super::*;

const GREEN: Colour = [104, 126, 116];
const WIDE: f32 = 12.6;
/// The arch's feet, 121.87 m apart. Its place among the spans is an estimate.
const ARCH: [f32; 2] = [-205., -83.];
/// The Seaway's span, between its two piers.
const SEAWAY: [f32; 2] = [320., 415.];

pub(super) fn build(s: &mut Site, ends: [f32; 2]) {
    match s.phase {
        Some("low") => {
            let low = Line([
                [-1240., -92.7, ends[0]],
                [-1150., -96.6, 12.],
                [-700., -116., 16.],
                [-144., -140., 19.],
                [410., -164.2, 14.],
                [497., -169.2, ends[1].max(4.)],
            ]);
            bridge(s, &low, [-1240., 497.], false);
        }
        phase => {
            bridge(s, &upstream(ends), [-1240., 1235.], true);
            if phase != Some("raised") {
                bridge(s, &downstream(ends), [-1181., 1220.], true);
            }
        }
    }
}

/// The bridge of 1934, and the ramp it takes to Kahnawake since 1959.
fn upstream(ends: [f32; 2]) -> Line<11> {
    Line([
        [-1240., -92.7, ends[0]],
        [-1150., -96.6, 12.],
        [-700., -116., 16.],
        [-144., -140., 20.],
        [250., -157., 34.],
        [450., -166., 35.],
        [512., -164.5, 33.5],
        [841., -120.3, 19.],
        [928., -82., 14.],
        [1080., 72.6, 7.],
        [1235., 239.8, ends[1]],
    ])
}

/// The bridge of 1963, a carriageway's width downstream, and its longer ramp.
fn downstream(ends: [f32; 2]) -> Line<13> {
    Line([
        [-1181., -135.8, ends[0]],
        [-1099., -159.5, 12.],
        [-1045., -164.3, 12.5],
        [-700., -160.5, 16.],
        [-144., -154.5, 20.],
        [250., -167., 34.],
        [450., -178., 35.],
        [495., -188., 34.],
        [612., -233.4, 28.],
        [736., -242.7, 22.],
        [831., -200.4, 17.],
        [959., -71.2, 10.],
        [1220., 206., ends[1]],
    ])
}

fn bridge<const N: usize>(s: &mut Site, line: &Line<N>, [from, to]: [f32; 2], seaway: bool) {
    line.deck(s, CONCRETE, [WIDE, 1.], [from, to]);
    let steel = [-560., if seaway { 512. } else { 250. }];
    // Concrete spans on the shores.
    for (a, b) in [(from + 60., steel[0]), (steel[1], to - 60.)] {
        if b - a < 40. {
            continue;
        }
        let n = ((b - a) / 32.).round() as usize + 1;
        for x in spread_over(a, b, n) {
            line.pier(s, CONCRETE, x, [2.4, 10.], 1.);
        }
        for w in line.stations(s, [a, b]).windows(2) {
            let [p, q] = [w[0], w[1]].map(|x| line.at(x) - Vec3::Y);
            s.girder(CONCRETE, 8.4, p, q, [p.y - 1.5, q.y - 1.5]);
        }
    }
    // Deck trusses to the arch and on from it.
    let west: Vec<f32> = spread_over(steel[0], ARCH[0], 6).collect();
    let end = if seaway { SEAWAY[0] } else { steel[1] };
    let east: Vec<f32> = spread_over(ARCH[1], end, 6).collect();
    for run in [&west, &east] {
        for w in run.windows(2) {
            line.trusses(s, (GREEN, 0.36), 4.6, ([w[0], w[1]], 7), |_| [-7.5, -1.2]);
        }
    }
    for x in west.iter().chain(&east).copied() {
        line.pier(s, CONCRETE, x, [4., 11.], 8.);
    }
    arch(s, line);
    if seaway {
        line.trusses(s, (GREEN, 0.5), 6.9, (SEAWAY, 9), |t| {
            [-1.2, 8. + 6. * (1. - (2. * t - 1.).powi(2))]
        });
        line.trusses(s, (GREEN, 0.36), 4.6, ([SEAWAY[1], steel[1]], 9), |_| {
            [-7.5, -1.2]
        });
        for x in [SEAWAY[1], steel[1]] {
            line.pier(s, CONCRETE, x, [4., 11.], 8.);
        }
    }
}

/// The trussed arch: it springs from below the road, and the road hangs from its crown.
fn arch<const N: usize>(s: &mut Site, line: &Line<N>) {
    let foot = |t: f32| 6. - line.at(ARCH[0] + (ARCH[1] - ARCH[0]) * t).y;
    let rise = |t: f32| 1. - (2. * t - 1.).powi(2);
    line.trusses(s, (GREEN, 0.5), 7.1, (ARCH, 12), |t| {
        let low = foot(t) + 27. * rise(t);
        [low, low + 6. - 2. * rise(t)]
    });
    let n = s.steps(12, 12, 6);
    for i in 1..n {
        let t = i as f32 / n as f32;
        let p = line.at(ARCH[0] + (ARCH[1] - ARCH[0]) * t);
        for z in SIDES {
            let side = Vec3::Z * (z * 7.1);
            s.rod(
                GREEN,
                p + side,
                p + side + Vec3::Y * (foot(t) + 27. * rise(t)),
                0.16,
            );
        }
    }
}
