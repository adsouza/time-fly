//! The two Champlain Bridges, of 1962 and 2019, and the ice barrier beside them.
use super::*;
use crate::CHAMPLAIN_DECK;

const GREY: Colour = [118, 128, 124];
const WHITE_STEEL: Colour = [214, 216, 212];
/// How far (m) the footprint's middle stands from the survey's.
const HALF: f32 = 1815.;

/// The trains' line down the middle of the bridge of 2019, with the heights of its deck.
fn line(ends: [f32; 2]) -> Line<14> {
    let mut at = [[0.; 3]; 14];
    at[0] = [-HALF, 0., ends[0]];
    at[1] = [-1775., -9., ends[0] + 1.];
    at[2..13].copy_from_slice(&CHAMPLAIN_DECK);
    at[13] = [HALF, 10., ends[1]];
    Line(at)
}

pub(super) fn champlain(s: &mut Site, ends: [f32; 2]) {
    if s.phase == Some("first") {
        first(s, ends);
    } else {
        second(s, ends);
    }
}

/// The tower stands 170 m over the water, 240 m from the pier beyond the Seaway.
fn second(s: &mut Site, ends: [f32; 2]) {
    const TOWER: f32 = 594.;
    const BACK: f32 = TOWER - 124.;
    const MAIN: f32 = TOWER + 240.;
    let line = line(ends);
    for (z, w, c) in [(-22., 17., CONCRETE), (0., 11., PALE), (22., 20., CONCRETE)] {
        let part = Line(line.0.map(|[x, mid, y]| [x, mid + z, y]));
        part.deck(s, c, [w, 1.], [-HALF, HALF]);
        // Each deck's own box girder, white and narrower than its slab.
        let from = part.0[2][0];
        let to = part.0[12][0];
        for pair in part.stations(s, [from, to]).windows(2) {
            let [a, b] = [pair[0], pair[1]].map(|x| part.at(x) - Vec3::Y);
            s.girder(WHITE_STEEL, w * 0.45, a, b, [a.y - 2.6, b.y - 2.6]);
        }
    }
    // The fence between the roads and the trains, and the rails.
    let west = spread_over(line.0[2][0], BACK, 26);
    let east = spread_over(MAIN + 109., line.0[12][0], 8);
    for x in west.chain([MAIN]).chain(east) {
        w_pier(s, &line, x);
    }
    let p = line.at(TOWER);
    for z in SIDES {
        // Two slim legs in the gaps between the decks, joined below the roads.
        let foot = Vec3::new(TOWER, s.foot(-5.), p.z + z * 6.);
        let knee = Vec3::new(TOWER, p.y - 6., p.z + z * 8.5);
        let waist = Vec3::new(TOWER, p.y + 48., p.z + z * 9.5);
        let tip = Vec3::new(TOWER, 168., p.z + z * 8.);
        s.loft(PALE, foot, knee, Vec2::new(10., 9.));
        s.loft(PALE, knee, waist, Vec2::new(7., 3.4));
        s.loft(PALE, waist, tip, Vec2::new(5., 3.2));
        let n = s.steps(15, 15, 5);
        for i in 1..=n {
            let t = i as f32 / n as f32;
            let at = Vec3::new(TOWER, 90. + 72. * t, p.z + z * 8.6);
            for reach in [-118., 226.] {
                let end = line.at(TOWER + reach * t);
                s.rod(WHITE, at, end + Vec3::Z * (z * 8.4), 0.22);
            }
        }
    }
    s.block(PALE, [TOWER, p.z, 8., 66.], p.y - 9.5, p.y - 4.);
    s.block(PALE, [TOWER, p.z, 6., 19.], p.y + 30., p.y + 35.);
    s.block(CONCRETE, [TOWER, p.z, 24., 40.], -5., 4.);
}

/// A pier of 2019: a stem, and two arms that spread under the outer decks.
fn w_pier(s: &mut Site, line: &Line<14>, x: f32) {
    let p = line.at(x);
    let top = p.y - 3.8;
    if top < 4. {
        s.block(CONCRETE, [x, p.z, 4., 58.], -5., top.max(1.));
        return;
    }
    let knee = (top * 0.45).max(3.);
    s.block(CONCRETE, [x, p.z, 9., 24.], -5., 2.5);
    s.block(PALE, [x, p.z, 4.6, 15.], -5., knee);
    for z in SIDES {
        s.loft(
            PALE,
            Vec3::new(x, knee - 1.5, p.z + z * 5.),
            Vec3::new(x, top - 1.6, p.z + z * 25.),
            Vec2::new(3.6, 5.),
        );
    }
    s.block(WHITE_STEEL, [x, p.z, 3.4, 62.], top - 2.2, top);
}

/// The bridge of 1962 stood just upstream: concrete spans, and a steel cantilever over the Seaway.
fn first(s: &mut Site, ends: [f32; 2]) {
    let mut line = line(ends);
    for p in &mut line.0 {
        p[1] += 62.;
    }
    // The new roads' land ends lie where the old road's did.
    line.0[0][1] = 45.;
    line.0[13][1] = 65.;
    line.deck(s, CONCRETE, [23.3, 0.8], [-HALF, HALF]);
    let steel = [335., 413., 491., 959., 1037., 1115.];
    let west: Vec<f32> = spread_over(-1761., steel[0], s.steps(40, 40, 40)).collect();
    let east: Vec<f32> = spread_over(steel[5], 1634., 11).collect();
    for run in [&west, &east] {
        for w in run.windows(2) {
            // Seven prestressed beams to a span, drawn as three.
            for z in [-9., 0., 9.] {
                let [a, b] = [w[0], w[1]].map(|x| line.at(x) + Vec3::new(0., -0.8, z));
                s.girder(CONCRETE, 2.4, a, b, [a.y - 3., b.y - 3.]);
            }
        }
    }
    for x in west.iter().chain(&east).copied() {
        let p = line.at(x);
        let top = p.y - 3.8;
        if top < 2.5 {
            continue;
        }
        s.block(CONCRETE, [x, p.z, 3.2, 8.], -5., top - 1.);
        s.taper(
            CONCRETE,
            [x, p.z, 3.2, 8.],
            (top - 3.5).max(0.5),
            top,
            [3.2, 21.],
        );
    }
    for w in [[335., 413.], [413., 491.], [959., 1037.], [1037., 1115.]] {
        line.trusses(s, (GREY, 0.4), 8., (w, 8), |_| [-9.5, -1.2]);
    }
    // The cantilever: 117.5, 215.5 and 117.5 m, its roadway between the trusses.
    let shape = [
        (491., -1.5, 9.),
        (608.5, -8., 27.),
        (716., -1.5, 11.),
        (823.5, -8., 27.),
        (941., -1.5, 9.),
    ];
    for w in shape.windows(2) {
        let [(a, lo, hi), (b, low, high)] = [w[0], w[1]];
        line.trusses(s, (GREY, 0.55), 12.2, ([a, b], 10), |t| {
            let up = if high > hi {
                t * t
            } else {
                1. - (1. - t) * (1. - t)
            };
            [lo + (low - lo) * up, hi + (high - hi) * up]
        });
    }
    line.trusses(s, (GREY, 0.4), 12.2, ([941., 959.], 2), |_| [-1.5, 9.]);
    for (x, below) in [
        (413., 10.),
        (491., 10.),
        (608.5, 8.5),
        (823.5, 8.5),
        (950., 10.),
        (1037., 10.),
    ] {
        line.pier(s, CONCRETE, x, [4.5, 27.], below);
    }
}

/// The ice barrier of 1965: seventy-two piers that hold the river's ice off the Expo's islands, and
/// the road along them.
pub(super) fn ice_barrier(s: &mut Site, ends: [f32; 2]) {
    const REACH: f32 = 1050.;
    let line = Line([
        [-REACH, 0., ends[0].max(1.5)],
        // Banks carry the path down at either end.
        [-950., 0., 10.5],
        [950., 0., 10.5],
        [REACH, 0., ends[1].max(1.5)],
    ]);
    line.deck(s, CONCRETE, [8.5, 1.4], [-REACH, REACH]);
    for (i, x) in spread_over(-1035., 1035., 72).enumerate() {
        let [l, w] = if i % 18 == 9 { [5., 19.5] } else { [3.7, 16.] };
        let under = line.at(x).y - 1.4;
        s.block(CONCRETE, [x, 2., l, w], -5., under.min(8.));
        if under > 8. {
            s.block(CONCRETE, [x, 0., l, 8.5], 7.5, under);
        }
    }
    if s.near() {
        // The beams that stop the ice lie in slots between the piers.
        for x in spread_over(-1020., 1020., 71) {
            s.block(METAL, [x, 7., 25., 1.4], 1., 2.6);
        }
    }
}
