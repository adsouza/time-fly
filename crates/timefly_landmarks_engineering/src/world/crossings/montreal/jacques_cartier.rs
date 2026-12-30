//! The Jacques Cartier Bridge of 1930: a green cantilever over the harbour, a pavilion on Île
//! Sainte-Hélène, and long approaches of deck trusses.
use super::*;

const GREEN: Colour = [88, 128, 112];
/// The deck between its rails.
const WIDE: f32 = 23.1;
/// The four main piers' stations: the anchor arms' feet, and the river piers of the 334 m span.
const MAIN: [f32; 4] = [-886., -759., -427., -299.];
/// The pavilion's middle and its half length.
const PAVILION: [f32; 2] = [-14.5, 43.5];
/// The Seaway's span, raised in 1957 and 1958.
const SEAWAY: [f32; 2] = [679., 755.];
const EAST: f32 = 1561.;

fn line(raised: bool, ends: [f32; 2]) -> Line<17> {
    let [dam, slope, shore] = if raised {
        [41., 39.5, 23.]
    } else {
        [27., 25., 10.]
    };
    Line([
        [-1561., -165., ends[0]],
        [-1517., -145., ends[0] + 1.5],
        [-1301., -96., 34.],
        [-1275., -89., 35.],
        [-958., 60., 45.],
        [-916., 75., 46.5],
        [-479., 123., 52.],
        [-62., 163., 46.5],
        [-24., 163., 45.],
        [12., 161., 45.],
        [43., 156., 44.5],
        [83., 147., 43.5],
        [600., 5., dam],
        [780., -45., slope],
        [1223., -165., shore],
        [1300., -165., shore - if raised { 3. } else { 1. }],
        [EAST, -165., ends[1]],
    ])
}

pub(super) fn build(s: &mut Site, ends: [f32; 2]) {
    let raised = s.phase != Some("low");
    let line = line(raised, ends);
    line.deck(s, GREEN, [WIDE, 1.3], [-1561., 1223.]);
    line.deck(s, CONCRETE, [WIDE, 1.], [1223., EAST]);
    embankment(s, &line);
    cantilever(s, &line);
    pavilion(s, &line);
    // The approaches: deck trusses, pier to pier.
    let west: Vec<f32> = spread_over(-1500., MAIN[0], 11).collect();
    let island: Vec<f32> = spread_over(MAIN[3], PAVILION[0] - PAVILION[1], 5).collect();
    let river: Vec<f32> = spread_over(PAVILION[0] + PAVILION[1], SEAWAY[0], 12).collect();
    let south: Vec<f32> = spread_over(SEAWAY[1], 1223., 9).collect();
    for run in [west, island, river, south] {
        for (i, w) in run.windows(2).enumerate() {
            let low = line.at(w[0]).y.min(line.at(w[1]).y);
            let deep = (low - 6.).clamp(3., 9.);
            line.trusses(s, (GREEN, 0.4), 8., ([w[0], w[1]], 6), |_| [-deep, -1.6]);
            if i > 0 {
                bent(s, &line, w[0], deep);
            }
        }
        for x in [run[0], run[run.len() - 1]] {
            bent(s, &line, x, 9.);
        }
    }
    if raised {
        line.trusses(s, (GREEN, 0.55), 11.9, (SEAWAY, 8), |t| {
            [-1.2, 9. + 6. * (1. - (2. * t - 1.).powi(2))]
        });
    } else {
        line.trusses(s, (GREEN, 0.4), 8., (SEAWAY, 8), |_| [-9., -1.6]);
    }
}

/// Two concrete legs under a crossbeam, `deep` metres of truss above them.
fn bent(s: &mut Site, line: &Line<17>, x: f32, deep: f32) {
    let p = line.at(x);
    let top = p.y - deep - 0.5;
    if top < 3. {
        return;
    }
    for z in SIDES {
        s.taper(CONCRETE, [x, p.z + z * 8., 6.5, 6.], -5., top, [3.6, 3.8]);
    }
    s.block(CONCRETE, [x, p.z, 3.4, 20.], top - 2.6, top);
    s.block(CONCRETE, [x, p.z, 7., 24.], -5., 4.);
}

/// The bank past the last span, which carries the road down to Longueuil.
fn embankment(s: &mut Site, line: &Line<17>) {
    let at = line.stations(s, [1223., EAST]);
    for w in at.windows(2) {
        let [a, b] = [w[0], w[1]].map(|x| line.at(x) - Vec3::Y * 1.);
        s.girder(CONCRETE, WIDE - 1., a, b, [-2., -2.]);
    }
}

fn cantilever(s: &mut Site, line: &Line<17>) {
    // The upper chord peaks over the river piers, and the lower dips to meet them.
    let shape = [
        (MAIN[0], -2., 10.),
        (-822., -5., 21.),
        (MAIN[1], -15., 45.),
        (-690., -6., 23.),
        (-640., -2., 17.),
        (-593., -2., 20.),
        (-546., -2., 17.),
        (-496., -6., 23.),
        (MAIN[2], -15., 45.),
        (-363., -5., 21.),
        (MAIN[3], -2., 10.),
    ];
    for w in shape.windows(2) {
        let [(a, lo, hi), (b, low, high)] = [w[0], w[1]];
        let bays = ((b - a) / 11.).round() as usize;
        line.trusses(s, (GREEN, 0.75), 12.2, ([a, b], bays), |t| {
            // The chords hang like cables toward the peaks.
            let up = if high > hi {
                t * t
            } else {
                1. - (1. - t) * (1. - t)
            };
            [lo + (low - lo) * up, hi + (high - hi) * up]
        });
    }
    for (i, x) in MAIN.into_iter().enumerate() {
        let p = line.at(x);
        let river = i == 1 || i == 2;
        let top = p.y - if river { 15. } else { 3. };
        for z in SIDES {
            let foot = [x, p.z + z * 12.2, 13., 11.];
            s.taper(
                LIMESTONE,
                foot,
                -5.,
                top,
                if river { [7., 7.] } else { [4., 4.5] },
            );
        }
        if river {
            s.block(LIMESTONE, [x, p.z, 9., 25.], -5., 11.);
            for z in SIDES {
                // Each peak's finial.
                let tip = p + Vec3::new(0., 45., z * 12.2);
                s.block(GREEN, [x, tip.z, 3., 3.], tip.y - 4., tip.y + 1.);
                s.taper(
                    GREEN,
                    [x, tip.z, 2.6, 2.6],
                    tip.y + 1.,
                    tip.y + 7.,
                    [0.3, 0.3],
                );
            }
        }
    }
}

/// The pavilion that carries the road over Île Sainte-Hélène: stone halls between four towers.
fn pavilion(s: &mut Site, line: &Line<17>) {
    let [x, half] = PAVILION;
    let p = line.at(x);
    let top = p.y - 1.4;
    s.block(CONCRETE, [x, p.z, 2. * half, 30.], -5., top);
    for i in SIDES {
        for z in SIDES {
            let at = [x + i * (half - 5.), p.z + z * 17., 12., 9.];
            s.block(CONCRETE, at, -5., p.y + 4.);
            s.taper(
                GREEN,
                [at[0], at[1], 12.6, 9.6],
                p.y + 4.,
                p.y + 9.,
                [3., 2.],
            );
        }
    }
    if s.near() {
        for z in SIDES {
            for i in 0..7 {
                let at = x - 27. + 9. * i as f32;
                s.block(DARK, [at, p.z + z * 15., 4., 0.5], 12., top - 7.);
            }
        }
    }
}
