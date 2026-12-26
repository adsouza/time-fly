//! The bridge of Mehmed Pasha Sokolović over the Drina at Višegrad: eleven arches, a gate and a seat
//! in the middle to stop and talk on, and a ramp that turns off at a right angle on the west bank.
//!
//! `+x` runs across the river to the north-west, `+z` looks upstream.
use super::*;

const TUFA: Colour = [208, 196, 164];
const TUFA_WET: Colour = [172, 160, 132];
/// Half its length, half its width, and how high the road is over the anchor's height at the ends
/// and in the middle.
const HALF: f32 = 86.;
const WIDE: f32 = 3.6;
const ENDS: f32 = 13.2;
const CROWN: f32 = 15.4;

fn deck(x: f32) -> f32 {
    ENDS + (CROWN - ENDS) * (1. - (x / HALF).powi(2)).max(0.)
}

pub(super) fn bridge(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    s.with_finish(Finish::Stone, |s| {
        // The middle arches are the widest.
        let share = [
            10.7, 11.6, 12.4, 13.2, 14., 14.8, 14.4, 13.6, 12.6, 11.8, 11.,
        ];
        let pier = (2. * HALF - share.iter().sum::<f32>()) / 11.;
        let mut x = -HALF;
        for (i, wide) in share.into_iter().enumerate() {
            let mid = x + 0.5 * (wide + pier);
            let gone = stage == "war" && (4..7).contains(&i);
            if !gone {
                arch_bay(s, mid, wide, pier);
            }
            x += wide + pier;
            if i < 10 && !(stage == "war" && (4..6).contains(&i)) {
                pillar(s, x);
            }
        }
        if stage != "war" {
            kapija(s, stage == "ottoman");
        }
        ramp(s);
    });
}

fn arch_bay(s: &mut Site, mid: f32, wide: f32, pier: f32) {
    let top = deck(mid);
    s.bay(
        TUFA,
        Vec2::new(mid, 0.),
        -4.,
        [wide, top - 1.7, top],
        [pier, 2. * WIDE],
        false,
    );
    let long = wide + pier + 0.02;
    s.block(
        TUFA_WET,
        [mid, 0., long, 2. * WIDE + 0.5],
        top - 0.5,
        top - 0.2,
    );
    for side in [-1., 1.] {
        s.block(
            TUFA,
            [mid, side * (WIDE + 0.05), long, 0.4],
            top - 0.2,
            top + 0.95,
        );
    }
}

/// A pillar between two arches, pointed against the stream and blunt behind.
fn pillar(s: &mut Site, x: f32) {
    let h = deck(x) - 5.6;
    let edge = [
        Vec2::new(x - 1.9, -WIDE - 1.2),
        Vec2::new(x - 1.9, WIDE + 0.6),
        Vec2::new(x, WIDE + 3.6),
        Vec2::new(x + 1.9, WIDE + 0.6),
        Vec2::new(x + 1.9, -WIDE - 1.2),
        Vec2::new(x, -WIDE - 2.2),
    ];
    s.polygon(TUFA_WET, &edge, -4., 1.6);
    let edge = edge.map(|p| Vec2::new(x + 0.86 * (p.x - x), 0.94 * p.y));
    s.polygon(TUFA, &edge, 1.6, h);
    for (z, r) in [(WIDE, 1.62), (-WIDE, 1.62)] {
        s.post(
            TUFA_WET,
            Vec2::new(x, z),
            &[(r, h - 0.02), (0., h + 2.6)],
            s.steps(8, 6, 4),
        );
    }
}

/// The widening in the middle: a stone seat on one side, a tall slab with an inscription on the other.
fn kapija(s: &mut Site, tower: bool) {
    let x = 5.;
    let y = deck(x);
    for side in [-1., 1.] {
        let z = side * (WIDE + 1.6);
        s.block(TUFA, [x, z, 7.4, 3.4], y - 2., y + 0.1);
        s.taper(
            TUFA_WET,
            [x, z - side * 1.2, 7.4, 1.2],
            y - 5.,
            y - 2.,
            [7.4, 1.2],
        );
        s.block(TUFA, [x, side * (WIDE + 3.1), 7.4, 0.5], y, y + 1.1);
        for u in [-3.5, 3.5] {
            s.block(TUFA, [x + u, z, 0.5, 3.4], y, y + 1.1);
        }
    }
    s.block(TUFA_WET, [x, -WIDE - 2.4, 6.2, 0.9], y, y + 0.55);
    // The slab.
    s.block(PALE_STONE, [x, WIDE + 3., 3.4, 0.8], y, y + 3.4);
    for v in [1.2, 2.2] {
        pane(
            s,
            CREAM,
            Vec3::new(x, y + v, WIDE + 2.6),
            Vec2::NEG_Y,
            [2.2, 0.8],
        );
    }
    if tower {
        // A wooden watch-house stood over the road here, for the guard.
        s.with_finish(Finish::Timber, |s| {
            for (u, z) in [(-3., -3.), (3., -3.), (3., 3.), (-3., 3.)] {
                s.block(BEAM, [x + u, z, 0.4, 0.4], y, y + 3.6);
            }
            s.block(BEAM, [x, 0., 6.8, 6.8], y + 3.4, y + 6.2);
            hip(s, [120, 96, 72], [x, 0., 6.8, 6.8], y + 6.2, 2.);
        });
    }
}

/// The ramp on the west bank, on four small arches.
fn ramp(s: &mut Site) {
    let x = HALF - WIDE + 0.3;
    let long = 42.;
    s.block(TUFA, [x, 0., 2. * WIDE, 2. * WIDE], -4., ENDS);
    let n = 7;
    for i in 0..n {
        let step = long / n as f32;
        let z = WIDE + step * (i as f32 + 0.5);
        let top = ENDS - 1.1 * (i as f32 + 0.5);
        s.placed(Vec2::new(x, z), 0.5 * PI, |s| {
            if i < 4 {
                let crown = top - 1.6 - 0.8 * i as f32;
                s.bay(
                    TUFA,
                    Vec2::ZERO,
                    -4.,
                    [4.2, crown, top],
                    [step - 4.2, 2. * WIDE],
                    false,
                );
            } else {
                s.block(TUFA, [0., 0., step, 2. * WIDE], -4., top);
            }
            for side in [-1., 1.] {
                s.block(
                    TUFA,
                    [0., side * WIDE, step + 0.02, 0.4],
                    top - 0.3,
                    top + 1.2,
                );
            }
        });
    }
}
