//! The staircase of locks at Fonserannes, where the Canal du Midi comes down to Béziers: eight pools
//! shaped like eggs and nine gates, each with water falling through it. `+x` is downhill.
use super::*;

const OAK: Colour = [96, 70, 48];
const TURF: Colour = [112, 134, 78];

const STONE: Colour = [198, 186, 160];
const PAVING: Colour = [182, 170, 144];
const TIMBER: Colour = [70, 92, 78];
const WHITE: Colour = [232, 230, 222];
const FOAM: Colour = [222, 234, 236];
const CANAL: Colour = [94, 122, 100];
const POOLS: usize = 8;
/// From gate to gate, and where the first one stands.
const STEP: f32 = 35.;
const FIRST: f32 = -140.;
/// The water over the first gate, and how much lower it stands after each.
const HIGH: f32 = 20.;
const DROP: f32 = 15. / 9.;
/// Half the width of a gate and of a pool's middle, and how far out the quays go.
const NARROW: f32 = 3.;
const BROAD: f32 = 5.6;
const QUAY: f32 = 9.5;
const FOOT: f32 = 17.5;
/// Where the water at both ends stops.
const END: f32 = 152.;

/// The ground as the region draws it here, over the model's zero.
fn lie(x: f32) -> f32 {
    10.6 - 0.0435 * x
}

/// The level of the water: 0 is the canal above the locks, 9 the canal below them.
fn level(k: usize) -> f32 {
    HIGH - DROP * k as f32
}

pub(super) fn flight(s: &mut Site) {
    reach(s, [-END, FIRST], 0, |_| NARROW + 1.4);
    for k in 0..POOLS {
        let x0 = FIRST + STEP * k as f32;
        reach(s, [x0, x0 + STEP], k + 1, move |x| {
            let t = ((x - x0) / STEP).clamp(0., 1.);
            NARROW + (BROAD - NARROW) * (PI * t).sin().max(0.).powf(0.6)
        });
    }
    reach(s, [FIRST + STEP * POOLS as f32, END], POOLS + 1, |_| {
        NARROW + 1.4
    });
    for k in 0..=POOLS {
        gate(s, FIRST + STEP * k as f32, k);
    }
    for (x, side) in [(-END - 0.4, 0), (END + 0.4, POOLS + 1)] {
        s.block(
            STONE,
            [x, 0., 0.8, 2. * QUAY],
            lie(x) - 3.,
            level(side) + 0.8,
        );
    }
    keeper(s);
    if s.phase == Some("barges") {
        barge(s, 2, false);
        barge(s, 5, false);
    } else {
        barge(s, 1, true);
        barge(s, 6, true);
    }
    for i in 0..s.steps(15, 15, 8) {
        let x = -136. + 272. * i as f32 / (s.steps(15, 15, 8) - 1) as f32;
        let p = Vec2::new(x, -14.);
        let lo = lie(x) + 0.4;
        let tall = 13. + (i * 5 % 4) as f32;
        s.post(
            [62, 88, 58],
            p,
            &[
                (0.4, lo - 1.),
                (1.3, lo + 2.),
                (1.1, lo + 0.6 * tall),
                (0., lo + tall),
            ],
            s.steps(8, 6, 4),
        );
    }
}

/// Water at level `k` between two quays, whose inner edge stands `wide` from the middle.
fn reach(s: &mut Site, [x0, x1]: [f32; 2], k: usize, wide: impl Fn(f32) -> f32) {
    let y = level(k);
    let n = if x1 - x0 > 20. { s.steps(14, 10, 6) } else { 2 };
    let at = |i: usize| x0 + (x1 - x0) * i as f32 / n as f32;
    for i in 0..n {
        let (a, b) = (at(i), at(i + 1));
        let mid = 0.5 * (a + b);
        let half = wide(mid);
        let bed = lie(mid) - 3.;
        s.block(
            CANAL,
            [mid, 0., b - a, wide(a).max(wide(b)) * 2. + 0.4],
            y - 0.6,
            y,
        );
        for side in [-1., 1.] {
            let line = [
                Vec2::new(a, side * wide(a)),
                Vec2::new(b, side * wide(b)),
                Vec2::new(b, side * QUAY),
                Vec2::new(a, side * QUAY),
            ];
            prism(s.m.part(PAVING), &line, bed, y + 0.8, true);
            let deep = QUAY - half;
            s.m.collide(
                Vec3::new(mid, 0.5 * (bed + y + 0.8), side * (half + 0.5 * deep)),
                Vec3::new(b - a, y + 0.8 - bed, deep),
            );
            if s.near() {
                // The stones along the edge.
                let rim = [
                    line[0],
                    line[1],
                    line[1] + Vec2::Y * side * 0.7,
                    line[0] + Vec2::Y * side * 0.7,
                ];
                prism(s.m.part(STONE), &rim, y - 0.5, y + 0.92, true);
            }
        }
    }
    // Grass from the quay down to the field.
    for side in [-1., 1.] {
        let foot = |x: f32| Vec3::new(x, lie(x) - 0.3, side * FOOT);
        let head = |x: f32| Vec3::new(x, y + 0.7, side * QUAY);
        let bank = [head(x0), head(x1), foot(x1), foot(x0)];
        face(s.m.part(TURF), &bank, Vec3::Y);
        for x in [x0, x1] {
            let low = Vec3::new(x, lie(x) - 3., side * QUAY);
            let out = if x == x0 { Vec3::NEG_X } else { Vec3::X };
            face(s.m.part(TURF), &[head(x), foot(x), low], out);
        }
        let mid = 0.5 * (x0 + x1);
        let rise = y + 0.7 - lie(mid);
        for t in [0.2, 0.5, 0.8] {
            let high = rise * (1. - t);
            if high > 0.4 {
                let z = side * (QUAY + (FOOT - QUAY) * t);
                s.m.collide(
                    Vec3::new(mid, lie(mid) + 0.5 * high, z),
                    Vec3::new(x1 - x0, high, (FOOT - QUAY) / 3.),
                );
            }
        }
    }
}

/// Two leaves that meet in a point against the water above them, with white beams, a bridge of planks and
/// jets through the sluices.
fn gate(s: &mut Site, x: f32, k: usize) {
    let (up, down) = (level(k), level(k + 1));
    for side in [-1., 1.] {
        s.block(
            STONE,
            [x, side * (NARROW + 1.6), 5., 3.6],
            lie(x) - 3.,
            up + 0.95,
        );
        let (hinge, tip) = (
            Vec2::new(x + 0.9, side * (NARROW - 0.1)),
            Vec2::new(x - 0.6, 0.),
        );
        let way = tip - hinge;
        s.placed(0.5 * (hinge + tip), way.to_angle(), |s| {
            s.block(TIMBER, [0., 0., way.length(), 0.34], down - 0.8, up + 0.55);
            if s.near() {
                for y in [down + 0.3, 0.5 * (up + down), up + 0.3] {
                    s.block(WHITE, [0., 0., way.length(), 0.46], y, y + 0.16);
                }
            }
        });
        s.beam(
            WHITE,
            point(tip, up + 0.8),
            point(hinge - way * 0.7, up + 1.5),
            0.16,
        );
        if s.near() {
            s.beam(
                DARK,
                Vec3::new(x + 0.4, up + 0.9, side * 1.4),
                Vec3::new(x + 0.4, up + 2., side * 1.4),
                0.07,
            );
        }
    }
    s.block(OAK, [x + 1.4, 0., 0.7, 2. * NARROW], up + 0.7, up + 0.82);
    s.with_finish(Finish::Falls, |s| {
        for z in [-1.5, 1.5] {
            let part = s.m.part(FOAM);
            let top = up - 0.35;
            let row = |t: f32| Vec3::new(x + 0.3 + 1.9 * t, top + (down - top) * t * t, z);
            for i in 0..4 {
                let (a, b) = (row(i as f32 / 4.), row((i + 1) as f32 / 4.));
                let w = Vec3::Z * 0.75;
                face(part, &[a - w, a + w, b + w, b - w], Vec3::X + Vec3::Y);
            }
        }
        s.post(
            FOAM,
            Vec2::new(x + 2.6, 0.),
            &[(2., down - 0.1), (1.6, down + 0.08)],
            8,
        );
    });
}

/// The keeper's house beside the fourth pool.
fn keeper(s: &mut Site) {
    let x = -22.;
    let lo = lie(x) - 0.5;
    let walls = Walls {
        wall: [230, 214, 182],
        trim: STONE,
        roof: [184, 112, 82],
        pane: [96, 128, 136],
    };
    let house = Range {
        walls,
        plan: [x, 23.5, 13., 8.],
        foot: lo,
        eaves: lo + 6.6,
        ridge: lo + 9.,
        top: Top::Gable,
        rows: &[[1.3, 2.1], [4.2, 1.4]],
        wide: 1.1,
        bay: 3.2,
        arched: false,
        dormers: false,
        chimneys: 2,
    };
    house.build(s);
}

/// A long boat in the middle of pool `k`: a barge of oak with a load of casks, or a white one with people's
/// chairs on deck.
fn barge(s: &mut Site, k: usize, new: bool) {
    let x = FIRST + STEP * (k as f32 + 0.5);
    let y = level(k + 1);
    let hull = if new { [52, 82, 120] } else { [112, 78, 52] };
    let line = |half: f32| {
        [(-10., 0.6), (-8.6, 1.), (8., 1.), (10.6, 0.1)].map(|(u, w)| Vec2::new(x + u, w * half))
    };
    let mut outline: Vec<Vec2> = line(2.).to_vec();
    outline.extend(line(-2.).into_iter().rev());
    s.polygon(hull, &outline, y - 0.4, y + 1.1);
    if new {
        s.block(WHITE, [x - 1., 0., 13., 3.], y + 1.1, y + 2.5);
        s.block([96, 122, 134], [x - 1., 0., 12., 3.06], y + 1.6, y + 2.2);
        s.block([206, 84, 60], [x + 7.4, 0., 0.7, 0.7], y + 1.1, y + 1.8);
    } else {
        for i in 0..s.steps(12, 8, 4) {
            let p = Vec2::new(
                x - 5.4 + 1.7 * (i / 2) as f32,
                if i % 2 == 0 { -0.8 } else { 0.8 },
            );
            s.post(
                [158, 118, 78],
                p,
                &[(0.5, y + 1.), (0.66, y + 1.6), (0.5, y + 2.2)],
                8,
            );
        }
        s.beam(
            OAK,
            Vec3::new(x + 4., y + 1., 0.),
            Vec3::new(x + 4., y + 7., 0.),
            0.1,
        );
    }
}
