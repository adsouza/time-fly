//! The iron and steel ships: steamers of 1867 to 1941, a ferry and a coaster.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::prelude::*;
use timefly_core::landmarks::wrecks::State;

use super::hulk::{Hulk, Lines, Stuff, about, chance, mound};
use super::stow::{Stow, tries};

/// The usual painting: red under the waterline, `above` over it.
pub(super) fn painted(waterline: f32, above: Stuff) -> impl Fn(f32) -> Stuff {
    move |y| if y < waterline { Stuff::Boot } else { above }
}

/// A hatch or a hole: the middle and half sizes along `x` and `z`.
pub(super) type Gap = [f32; 4];

pub(super) fn in_gap(gaps: &[Gap], x: f32, z: f32) -> bool {
    gaps.iter()
        .any(|[cx, cz, hx, hz]| (x - cx).abs() < *hx && (z - cz).abs() < *hz)
}

/// The raised edge round a hatch, and some of its beams still across it.
pub(super) fn coaming(h: &mut Hulk, lines: &Lines, down: f32, [x, z, hx, hz]: Gap, beams: usize) {
    let y = lines.top(lines.u(x)) - down;
    let at = |dx: f32, dz: f32| Vec3::new(x + dx, y + 0.45, z + dz);
    for (centre, size) in [
        (at(-hx, 0.0), Vec3::new(0.12, 0.9, 2.0 * hz)),
        (at(hx, 0.0), Vec3::new(0.12, 0.9, 2.0 * hz)),
        (at(0.0, -hz), Vec3::new(2.0 * hx, 0.9, 0.12)),
        (at(0.0, hz), Vec3::new(2.0 * hx, 0.9, 0.12)),
    ] {
        h.block(Stuff::Rust, centre, size, Quat::IDENTITY);
    }
    for k in 0..beams {
        let along = (k as f32 + 0.5) / beams as f32 * 2.0 - 1.0;
        h.block(
            Stuff::Rust,
            at(along * hx, 0.0) + Vec3::Y * 0.2,
            Vec3::new(0.18, 0.35, 2.0 * hz),
            Quat::IDENTITY,
        );
    }
}

/// A steam winch on the deck.
pub(super) fn winch(h: &mut Hulk, at: Vec3) {
    h.block(
        Stuff::Rust,
        at + Vec3::Y * 0.35,
        Vec3::new(1.5, 0.5, 1.9),
        Quat::IDENTITY,
    );
    let axle = |z: f32| at + Vec3::new(0.0, 0.85, z);
    h.drum(Stuff::Rust, axle(-0.8), axle(0.8), 0.42);
    for z in [-1.35, 1.35] {
        h.drum(Stuff::Rust, axle(z - 0.22), axle(z + 0.22), 0.3);
    }
}

/// A pair of bollards.
pub(super) fn bollards(h: &mut Hulk, at: Vec3) {
    for x in [-0.45, 0.45] {
        let foot = at + Vec3::X * x;
        h.drum(Stuff::Rust, foot, foot + Vec3::Y * 0.75, 0.2);
    }
}

/// A mast with its derricks swung out as `swing` says (x, z of each boom's far end).
pub(super) fn derricks(h: &mut Hulk, foot: Vec3, high: f32, swing: &[[f32; 2]]) {
    let head = foot + Vec3::Y * high;
    h.spar(Stuff::Rust, foot, head, 0.34);
    h.block(
        Stuff::Rust,
        foot.lerp(head, 0.7),
        Vec3::new(0.5, 0.25, 3.6),
        Quat::IDENTITY,
    );
    for [x, z] in swing {
        let heel = foot + Vec3::new(0.6 * x.signum(), 1.6, 0.6 * z.signum());
        let far = foot + Vec3::new(*x, 0.35 * high, *z);
        h.spar(Stuff::Rust, heel, far, 0.17);
        h.spar(Stuff::Rust, far, foot.lerp(head, 0.72), 0.03);
    }
}

/// Ladders of davits along a boat deck, `count` boats' worth from `from` forward, on one side.
pub(super) fn davits(h: &mut Hulk, from: Vec3, count: usize, every: f32, side: f32) {
    for k in 0..count {
        for end in [0.0, 0.62 * every] {
            let foot = from + Vec3::X * (every * k as f32 + end);
            let mut last = foot;
            for j in 1..=5 {
                let turn = FRAC_PI_2 * j as f32 / 5.0;
                let next =
                    foot + Vec3::new(0.0, 1.4 + 1.5 * turn.sin(), side * 1.7 * (1.0 - turn.cos()));
                h.spar(Stuff::Rust, last, next, 0.09);
                last = next;
            }
        }
    }
}

/// A rudder and its post at the stern, `aft` of the middle.
pub(super) fn rudder(h: &mut Hulk, aft: f32, high: f32, long: f32) {
    let at = Vec3::new(-aft - 0.45 * long, 0.55 * high, 0.0);
    h.block(Stuff::Boot, at, Vec3::new(long, high, 0.35), Quat::IDENTITY);
    h.spar(
        Stuff::Rust,
        Vec3::new(-aft, 0.0, 0.0),
        Vec3::new(-aft, 1.35 * high, 0.0),
        0.22,
    );
}

/// An army lorry of the 1940s, or a trailer's lorry of the 1970s, at `at` with its nose along `+x`.
pub(super) fn lorry(long: f32, modern: bool) -> Hulk {
    let mut h = Hulk::default();
    let wide = if modern { 2.4 } else { 2.1 };
    let wheel = if modern { 0.5 } else { 0.42 };
    let floor = 2.1 * wheel;
    h.block(
        Stuff::Rust,
        Vec3::Y * floor,
        Vec3::new(long, 0.22, 0.9),
        Quat::IDENTITY,
    );
    let cab = if modern { 1.9 } else { 1.4 };
    let nose = if modern { 0.0 } else { 1.1 };
    let front = long / 2.0;
    let lo = Vec3::new(front - nose - cab, floor, -wide / 2.0);
    let hi = Vec3::new(
        front - nose,
        floor + if modern { 1.9 } else { 1.45 },
        wide / 2.0,
    );
    h.house(Stuff::Lorry, lo, hi, true);
    if nose > 0.0 {
        let at = Vec3::new(front - nose / 2.0, floor + 0.35, 0.0);
        h.block(Stuff::Lorry, at, Vec3::new(nose, 0.7, 0.95), Quat::IDENTITY);
        for z in [-0.8, 0.8] {
            let guard = Vec3::new(front - 0.55, floor + 0.12, z);
            h.block(
                Stuff::Lorry,
                guard,
                Vec3::new(1.1, 0.08, 0.42),
                Quat::IDENTITY,
            );
        }
    }
    let bed = long - nose - cab - 0.2;
    let at = Vec3::new(-front + bed / 2.0, floor + 0.2, 0.0);
    h.block(Stuff::Rust, at, Vec3::new(bed, 0.12, wide), Quat::IDENTITY);
    let sides = if modern { 1.9 } else { 0.55 };
    for z in [-wide / 2.0, wide / 2.0] {
        let at = at + Vec3::new(0.0, sides / 2.0, z);
        // A trailer's canvas is gone: its hoops stand.
        if modern {
            for k in 0..=5 {
                let x = Vec3::X * bed * (k as f32 / 5.0 - 0.5);
                let foot = Vec3::new(at.x, floor + 0.2, z) + x;
                h.spar(Stuff::Rust, foot, foot + Vec3::Y * sides, 0.05);
                if z > 0.0 {
                    let top = foot + Vec3::Y * sides;
                    h.spar(Stuff::Rust, top, top - Vec3::Z * wide, 0.05);
                }
            }
        } else {
            h.block(
                Stuff::Lorry,
                at,
                Vec3::new(bed, sides, 0.06),
                Quat::IDENTITY,
            );
        }
    }
    let axles: &[f32] = if modern {
        &[0.36, -0.24, -0.36]
    } else {
        &[0.36, -0.28]
    };
    for x in axles {
        for z in [-1.0, 1.0] {
            let hub = Vec3::new(x * long, wheel, z * (wide / 2.0 - 0.16));
            let half = Vec3::Z * 0.14;
            h.drum(Stuff::Rubber, hub - half, hub + half, wheel);
        }
    }
    h
}

/// A soldier's motorcycle, standing along `+x`.
fn motorcycle() -> Hulk {
    let mut h = Hulk::default();
    for x in [-0.68, 0.68] {
        let hub = Vec3::new(x, 0.33, 0.0);
        h.drum(
            Stuff::Rubber,
            hub - Vec3::Z * 0.045,
            hub + Vec3::Z * 0.045,
            0.33,
        );
    }
    let p = |x: f32, y: f32| Vec3::new(x, y, 0.0);
    for (a, b, r) in [
        (p(0.68, 0.33), p(0.46, 0.95), 0.035),
        (p(0.46, 0.8), p(-0.25, 0.62), 0.09),
        (p(-0.25, 0.62), p(-0.68, 0.33), 0.03),
        (p(0.42, 0.75), p(0.12, 0.28), 0.035),
        (p(-0.05, 0.72), p(-0.45, 0.72), 0.07),
    ] {
        h.spar(Stuff::Rust, a, b, r);
    }
    h.block(
        Stuff::Rust,
        p(0.05, 0.36),
        Vec3::new(0.34, 0.34, 0.22),
        Quat::IDENTITY,
    );
    h.spar(
        Stuff::Rust,
        Vec3::new(0.42, 0.98, -0.34),
        Vec3::new(0.42, 0.98, 0.34),
        0.02,
    );
    h
}

/// The boiler, cab and wheels of a Stanier 8F, on its wheels along `+x`.
fn locomotive() -> Hulk {
    let mut h = Hulk::default();
    let y = 2.35;
    h.drum(
        Stuff::Rust,
        Vec3::new(-2.6, y, 0.0),
        Vec3::new(3.4, y, 0.0),
        0.85,
    );
    h.drum(
        Stuff::Rust,
        Vec3::new(3.4, y, 0.0),
        Vec3::new(5.0, y, 0.0),
        0.95,
    );
    h.drum(
        Stuff::Rust,
        Vec3::new(4.2, y + 0.9, 0.0),
        Vec3::new(4.2, y + 1.4, 0.0),
        0.3,
    );
    h.drum(
        Stuff::Rust,
        Vec3::new(0.8, y + 0.7, 0.0),
        Vec3::new(0.8, y + 1.15, 0.0),
        0.34,
    );
    h.block(
        Stuff::Rust,
        Vec3::new(-3.2, y - 0.2, 0.0),
        Vec3::new(2.2, 2.0, 1.6),
        Quat::IDENTITY,
    );
    h.house(
        Stuff::Rust,
        Vec3::new(-5.4, 1.4, -1.3),
        Vec3::new(-4.0, 3.7, 1.3),
        true,
    );
    h.block(
        Stuff::Rust,
        Vec3::new(-0.2, 1.25, 0.0),
        Vec3::new(10.4, 0.35, 1.1),
        Quat::IDENTITY,
    );
    for z in [-0.75, 0.75] {
        for k in 0..4 {
            let hub = Vec3::new(1.9 - 1.75 * k as f32, 0.72, z);
            h.drum(
                Stuff::Rust,
                hub - Vec3::Z * 0.07,
                hub + Vec3::Z * 0.07,
                0.72,
            );
        }
        let hub = Vec3::new(3.9, 0.5, z);
        h.drum(Stuff::Rust, hub - Vec3::Z * 0.07, hub + Vec3::Z * 0.07, 0.5);
        let cylinder = Vec3::new(3.6, 1.05, 1.45 * z);
        h.drum(
            Stuff::Rust,
            cylinder - Vec3::X * 0.5,
            cylinder + Vec3::X * 0.5,
            0.35,
        );
    }
    h
}

/// Puts `thing` down at `at`, turned as `turn` says.
pub(super) fn set(h: &mut Hulk, thing: &Hulk, at: Vec3, turn: Quat) {
    h.add(thing, |p| at + turn * p);
}

/// Beams, plates and pipes thrown over the bed (y = `floor`) within `room` of `at`.
pub fn wreckage(h: &mut Hulk, at: Vec3, room: Vec2, count: usize, seed: usize) {
    for k in 0..count {
        let s = seed + 13 * k;
        let foot = at + Vec3::new(about(s, room.x), 0.0, about(s + 1, room.y));
        let turn = Quat::from_euler(
            EulerRot::YXZ,
            PI * chance(s + 2),
            about(s + 3, 0.35),
            about(s + 4, 0.35),
        );
        match k % 3 {
            0 => {
                let long = turn * Vec3::X * (1.5 + 3.0 * chance(s + 5));
                h.spar(Stuff::Rust, foot - long, foot + long + Vec3::Y * 0.3, 0.1);
            }
            1 => h.block(
                Stuff::Rust,
                foot + Vec3::Y * 0.2,
                Vec3::new(1.2 + 2.4 * chance(s + 5), 0.05, 1.0 + 1.4 * chance(s + 6)),
                turn,
            ),
            _ => h.block(
                Stuff::Plate,
                foot + Vec3::Y * 0.25,
                Vec3::new(0.8 + chance(s + 5), 0.5, 0.6),
                turn,
            ),
        }
    }
}

/// The Royal Mail steamer of 1865: an iron hull with a clipper's bow, broken in two over her
/// boilers.
pub fn rhone(_: State) -> Hulk {
    let lines = Lines {
        length: 94.5,
        beam: 12.2,
        depth: 7.6,
        full: [2.6, 3.0],
        sheer: [1.6, 1.0],
        rake: [5.0, 3.5],
        counter: 0.55,
        bilge: 0.6,
    };
    let mut fore = Hulk::default();
    let break_at = 0.06;
    let ragged = |u: f32, y: f32| break_at + 0.05 * (1.7 * y).sin() + 0.03 * (4.1 * y).cos() < u;
    let holed = |u: f32, y: f32| {
        // The wooden decks and much of the topsides went long ago.
        let k = ((u + 1.0) * 23.0) as usize * 31 + (y * 0.8) as usize;
        chance(k + 5) < 0.16 && y > 2.0
    };
    fore.hull(
        &lines,
        1.5,
        |_| Stuff::Rust,
        |u, y, _| !ragged(u, y) || (holed(u, y) && u < 0.8),
    );
    fore.ribs(&lines, [6.0, 40.0], (1.5, 0.14), Stuff::Rust, |_, _| 9.0);
    fore.ports(&lines, 5.6, [10.0, 38.0], 3.4);
    // The deck beams without their planks, and the foremast fallen across them.
    for k in 0..14 {
        let x = 8.0 + 2.5 * k as f32;
        let (y, z) = (lines.top(lines.u(x)) - 0.4, lines.half_deck(x) - 0.2);
        fore.spar(Stuff::Rust, Vec3::new(x, y, -z), Vec3::new(x, y, z), 0.11);
    }
    fore.spar(
        Stuff::Rust,
        Vec3::new(22.0, 1.0, 0.0),
        Vec3::new(20.0, 23.0, 1.0),
        0.38,
    );
    fore.block(
        Stuff::Rust,
        Vec3::new(20.6, 16.0, 0.8),
        Vec3::new(1.6, 0.2, 1.9),
        Quat::IDENTITY,
    );
    fore.spar(
        Stuff::Rust,
        Vec3::new(45.0, 8.6, 0.0),
        Vec3::new(57.0, 11.6, 0.0),
        0.3,
    );
    fore.anchor(
        Stuff::Crust,
        Vec3::new(41.0, 6.8, 2.2),
        Vec3::new(-0.2, -1.0, 0.25),
        3.2,
    );
    winch(&mut fore, Vec3::new(37.0, 8.1, 0.0));

    let mut aft = Hulk::default();
    aft.hull(
        &lines,
        1.5,
        |_| Stuff::Rust,
        |u, y, z| {
            let split = -0.42 + 0.05 * (1.3 * y).sin();
            u > split || (z < 0.0 && y > 3.2 && u > -0.8) || (holed(u, y) && u > -0.85)
        },
    );
    aft.ribs(&lines, [-44.0, -20.0], (1.5, 0.14), Stuff::Rust, |_, z| {
        if z < 0.0 { 3.2 } else { 7.2 }
    });
    // The shaft runs through to the bronze screw, one blade of which stands clear.
    aft.spar(
        Stuff::Rust,
        Vec3::new(-41.5, 1.6, 0.0),
        Vec3::new(-12.0, 1.6, 0.0),
        0.24,
    );
    aft.screw(Stuff::Bronze, Vec3::new(-42.4, 1.7, 0.0), 2.3, 3);
    rudder(&mut aft, 43.6, 4.4, 1.5);

    let mut h = Hulk::default();
    let over = Quat::from_rotation_x(1.42);
    h.add(&fore, |p| over * (p - Vec3::Y * 3.8) + Vec3::Y * 5.2);
    let aft_lay = Quat::from_rotation_y(0.32) * Quat::from_rotation_x(-0.5);
    h.add(&aft, |p| aft_lay * p + Vec3::new(-2.0, 1.4, 5.0));
    // Between them: the boilers, the condenser and the engine, and the ribs of the middle.
    for (k, [x, z]) in [[-3.0, -3.0], [-7.0, 3.4]].into_iter().enumerate() {
        let way = Quat::from_rotation_y(0.4 + k as f32) * Vec3::Z * 2.4;
        let at = Vec3::new(x, 1.7, z);
        h.drum(Stuff::Rust, at - way, at + way, 1.8);
    }
    h.block(
        Stuff::Rust,
        Vec3::new(-13.0, 1.5, -2.0),
        Vec3::new(4.0, 3.2, 2.6),
        Quat::from_rotation_y(0.5),
    );
    h.ribs(&lines, [-18.0, 4.0], (2.2, 0.15), Stuff::Rust, |x, z| {
        1.2 + 2.0 * chance((x * 3.0 + 99.0 + z) as usize)
    });
    wreckage(
        &mut h,
        Vec3::new(-6.0, 0.1, 0.0),
        Vec2::new(22.0, 12.0),
        46,
        400,
    );
    h
}

/// The coastal passenger steamer of 1903, whole on her side.
pub fn yongala(_: State) -> Hulk {
    let lines = Lines {
        length: 109.0,
        beam: 13.8,
        depth: 9.3,
        full: [3.4, 3.6],
        sheer: [2.4, 1.4],
        rake: [1.2, 5.0],
        counter: 0.5,
        bilge: 0.5,
    };
    let mut h = Hulk::default();
    h.hull(&lines, 1.7, painted(4.6, Stuff::Rust), |_, _, _| false);
    let holds: [Gap; 4] = [
        [36.0, 0.0, 3.6, 2.5],
        [24.0, 0.0, 3.6, 2.5],
        [-26.0, 0.0, 3.4, 2.4],
        [-37.0, 0.0, 3.0, 2.2],
    ];
    h.deck(&lines, 0.3, Stuff::Rust, 2.0, |x, z| in_gap(&holds, x, z));
    h.deck(&lines, 3.0, Stuff::Rust, 3.0, |x, z| {
        in_gap(&holds, x, z) || x.abs() > 44.0
    });
    for hatch in holds {
        coaming(&mut h, &lines, 0.3, hatch, 2);
    }
    for x in [43.0, 30.0, 17.0, -20.0, -31.5] {
        h.bulkhead(&lines, x, 0.4, Stuff::Rust);
    }
    h.ports(&lines, 7.6, [-44.0, 44.0], 2.6);
    h.ports(&lines, 5.6, [-30.0, 38.0], 3.1);
    // The long deckhouse: its lower walls stand, the light upper works are down to their frames.
    let deck = lines.depth - 0.3;
    h.house(
        Stuff::White,
        Vec3::new(-19.0, deck, -4.4),
        Vec3::new(15.0, deck + 2.3, 4.4),
        true,
    );
    h.house(
        Stuff::White,
        Vec3::new(5.0, deck + 2.3, -3.6),
        Vec3::new(14.0, deck + 4.5, 3.6),
        false,
    );
    for k in 0..15 {
        for z in [-6.3, 6.3] {
            let foot = Vec3::new(-19.0 + 2.4 * k as f32, deck, z);
            h.spar(Stuff::Rust, foot, foot + Vec3::Y * 2.3, 0.06);
            let top = foot + Vec3::Y * 2.3;
            h.spar(Stuff::Rust, top, Vec3::new(top.x, top.y, 0.7 * z), 0.06);
        }
    }
    davits(&mut h, Vec3::new(-15.0, deck + 2.3, -4.6), 3, 8.4, -1.0);
    davits(&mut h, Vec3::new(-15.0, deck + 2.3, 4.6), 3, 8.4, 1.0);
    h.tube(
        Stuff::Rust,
        Vec3::new(-3.0, deck + 2.0, 0.0),
        Vec3::new(-3.6, deck + 6.5, 0.0),
        Vec2::new(1.5, 1.2),
    );
    derricks(
        &mut h,
        Vec3::new(30.0, deck, 0.0),
        17.0,
        &[[8.0, 2.0], [-7.0, -2.6]],
    );
    derricks(&mut h, Vec3::new(-31.5, deck, 0.0), 15.0, &[[-7.0, 2.2]]);
    for x in [28.0, 32.4, -29.4, -33.6] {
        winch(&mut h, Vec3::new(x, deck, 1.6));
    }
    h.house(
        Stuff::Rust,
        Vec3::new(-51.0, deck + 1.0, -3.0),
        Vec3::new(-44.0, deck + 3.0, 3.0),
        true,
    );
    h.bulwark_rail(&lines, Stuff::Rust, [-50.0, 48.0]);
    h.anchor(
        Stuff::Crust,
        Vec3::new(47.5, 9.6, 2.6),
        Vec3::new(-0.15, -1.0, 0.1),
        2.8,
    );
    h.screw(Stuff::Bronze, Vec3::new(-49.6, 2.4, 0.0), 2.4, 4);
    rudder(&mut h, 51.0, 5.4, 1.9);
    h
}

/// The Canadian Pacific liner of 1906.
pub fn empress(_: State) -> Hulk {
    let lines = Lines {
        length: 172.0,
        beam: 20.0,
        depth: 14.0,
        full: [3.2, 3.6],
        sheer: [2.8, 1.6],
        rake: [1.5, 7.0],
        counter: 0.5,
        bilge: 0.42,
    };
    let mut h = Hulk::default();
    // The collier's bow cut her between the funnels, on the side she lies on. A hole was blown in
    // her port side to reach the mail and silver in 1914.
    h.hull(&lines, 2.2, painted(6.5, Stuff::Rust), |u, y, z| {
        let struck = z > 0.0 && (u - 0.06).abs() < 0.025 + 0.002 * y && y > 2.0;
        let blown = z < 0.0 && (u - 0.2).abs() < 0.028 && (y - 9.0).abs() < 2.4;
        struck || blown
    });
    let holds: [Gap; 5] = [
        [66.0, 0.0, 3.4, 2.8],
        [54.0, 0.0, 4.0, 3.2],
        [-48.0, 0.0, 4.0, 3.2],
        [-60.0, 0.0, 3.6, 3.0],
        [0.0, 0.0, 5.0, 3.0],
    ];
    h.deck(&lines, 0.3, Stuff::Planks, 2.6, |x, z| in_gap(&holds, x, z));
    h.deck(&lines, 3.2, Stuff::Rust, 3.6, |x, z| {
        in_gap(&holds, x, z) || x.abs() > 72.0
    });
    h.deck(&lines, 6.4, Stuff::Rust, 4.0, |x, z| {
        in_gap(&holds, x, z) || x.abs() > 66.0
    });
    for hatch in holds.iter().take(4) {
        coaming(&mut h, &lines, 0.3, *hatch, 3);
    }
    for x in [72.0, 60.0, 46.0, 24.0, -16.0, -42.0, -54.0, -68.0] {
        h.bulkhead(&lines, x, 0.4, Stuff::Rust);
    }
    for (y, ends) in [(12.4, 72.0), (10.0, 68.0), (7.8, 60.0)] {
        h.ports(&lines, y, [-ends, ends], 2.9);
    }
    // Two promenade decks, falling in.
    let deck = lines.depth - 0.3;
    h.house(
        Stuff::White,
        Vec3::new(-40.0, deck, -7.2),
        Vec3::new(42.0, deck + 2.6, 7.2),
        true,
    );
    h.house(
        Stuff::White,
        Vec3::new(-34.0, deck + 2.6, -6.0),
        Vec3::new(38.0, deck + 5.0, 6.0),
        false,
    );
    for k in 0..30 {
        for z in [-9.4, 9.4] {
            let foot = Vec3::new(-40.0 + 2.8 * k as f32, deck, z);
            if chance(k + 300) < 0.85 {
                h.spar(Stuff::Rust, foot, foot + Vec3::Y * 5.0, 0.08);
            }
            let top = foot + Vec3::Y * 2.6;
            h.spar(Stuff::Rust, top, Vec3::new(top.x, top.y, 0.76 * z), 0.08);
        }
    }
    davits(&mut h, Vec3::new(-32.0, deck + 5.0, -8.0), 8, 8.4, -1.0);
    // Her funnels have fallen and rotted: their stumps are left.
    for x in [18.0, -12.0] {
        let foot = Vec3::new(x, deck + 2.6, 0.0);
        h.tube(
            Stuff::Rust,
            foot,
            foot + Vec3::new(-0.5, 4.2, 0.0),
            Vec2::new(2.6, 1.9),
        );
    }
    derricks(
        &mut h,
        Vec3::new(60.0, deck, 0.0),
        24.0,
        &[[9.0, 3.0], [-9.0, 3.0]],
    );
    derricks(
        &mut h,
        Vec3::new(-54.0, deck, 0.0),
        21.0,
        &[[9.0, 3.0], [-9.0, -3.0]],
    );
    for x in [57.6, 62.4, -51.6, -56.4] {
        winch(&mut h, Vec3::new(x, deck, 2.4));
    }
    h.house(
        Stuff::White,
        Vec3::new(-76.0, deck + 1.0, -4.0),
        Vec3::new(-66.0, deck + 3.4, 4.0),
        true,
    );
    h.bulwark_rail(&lines, Stuff::Rust, [-80.0, 78.0]);
    for z in [-3.4, 3.4] {
        h.anchor(
            Stuff::Crust,
            Vec3::new(76.0, 12.0, z),
            Vec3::new(-0.1, -1.0, 0.0),
            3.6,
        );
    }
    // Twin screws of bronze, on their shafts.
    for z in [-3.2, 3.2] {
        h.spar(
            Stuff::Rust,
            Vec3::new(-62.0, 3.6, 0.7 * z),
            Vec3::new(-75.5, 3.4, z),
            0.4,
        );
        h.screw(Stuff::Bronze, Vec3::new(-76.4, 3.4, z), 2.8, 4);
    }
    rudder(&mut h, 80.0, 8.0, 2.8);
    h
}

/// The armed freighter of 1940, bombed at anchor: her holds full of lorries, her stern broken off
/// where the ammunition went up, a locomotive on the bed to either side.
pub fn thistlegorm(_: State) -> Hulk {
    let lines = Lines {
        length: 126.5,
        beam: 17.7,
        depth: 9.6,
        full: [4.2, 4.2],
        sheer: [2.6, 1.6],
        rake: [2.4, 4.0],
        counter: 0.5,
        bilge: 0.38,
    };
    let deck = lines.depth - 0.3;
    let holds: [Gap; 5] = [
        [42.0, 0.0, 6.4, 3.4],
        [23.0, 0.0, 6.4, 3.4],
        [6.0, 0.0, 2.6, 2.6],
        [-24.0, 0.0, 7.0, 3.4],
        [-41.0, 0.0, 5.0, 3.2],
    ];
    let mut fore = Hulk::default();
    let torn = |y: f32, z: f32| -0.13 + 0.035 * (1.3 * y + z).sin() + 0.02 * (3.7 * y).cos();
    fore.hull(&lines, 1.7, painted(5.0, Stuff::Rust), |u, y, z| {
        u < torn(y, z) - if y < 1.5 { 0.12 } else { 0.0 }
    });
    fore.deck(&lines, 0.3, Stuff::Rust, 2.0, |x, z| {
        in_gap(&holds, x, z) || x < -7.0 + 1.5 * z.sin()
    });
    fore.deck(&lines, 4.2, Stuff::Rust, 2.4, |x, z| {
        in_gap(&holds, x, z) || x < -4.0 || x > 56.0
    });
    for hatch in &holds[..2] {
        coaming(&mut fore, &lines, 0.3, *hatch, 2);
    }
    for x in [51.0, 32.5, 13.5, -3.0] {
        fore.bulkhead(&lines, x, 0.4, Stuff::Rust);
    }
    // Hold 1 and 2: lorries in two rows on the upper deck, motorcycles on some of their beds.
    let (truck, cycle) = (lorry(5.6, false), motorcycle());
    let between = lines.depth - 4.2;
    for (k, x) in [47.0, 40.4, 29.0, 22.6, 16.4].into_iter().enumerate() {
        for z in [-5.0, 5.0] {
            let yaw = if k % 2 == 0 { 0.0 } else { PI } + about(k * 7 + 3, 0.12);
            let at = Vec3::new(x, between, z);
            let turn = Quat::from_rotation_y(yaw);
            set(&mut fore, &truck, at, turn);
            for (j, side) in [-0.6, 0.0, 0.6].into_iter().enumerate() {
                if chance(k * 5 + j) < 0.75 {
                    let on = at + turn * Vec3::new(-1.0, 1.2, side);
                    set(&mut fore, &cycle, on, turn * Quat::from_rotation_x(0.12));
                }
            }
        }
        set(
            &mut fore,
            &truck,
            Vec3::new(x, 0.4, about(k + 60, 2.0)),
            Quat::from_rotation_y(about(k + 70, 0.3)),
        );
    }
    // The bridge: what the salvors and the bomb left of it.
    fore.house(
        Stuff::White,
        Vec3::new(-1.0, deck, -6.4),
        Vec3::new(11.0, deck + 2.6, 6.4),
        true,
    );
    fore.house(
        Stuff::White,
        Vec3::new(4.0, deck + 2.6, -5.0),
        Vec3::new(10.5, deck + 5.2, 5.0),
        false,
    );
    derricks(
        &mut fore,
        Vec3::new(32.5, deck, 0.0),
        6.0,
        &[[8.5, 2.6], [-8.5, -2.6]],
    );
    for x in [30.0, 35.0, 49.6] {
        winch(&mut fore, Vec3::new(x, deck, 2.2));
    }
    // A coal tender and a water carrier stood beside the hatches.
    for (x, z) in [(42.0, 6.2), (24.0, -6.2)] {
        fore.drum(
            Stuff::Rust,
            Vec3::new(x - 3.4, deck + 1.9, z),
            Vec3::new(x + 3.4, deck + 1.9, z),
            1.0,
        );
        fore.block(
            Stuff::Rust,
            Vec3::new(x, deck + 0.7, z),
            Vec3::new(7.4, 0.4, 2.2),
            Quat::IDENTITY,
        );
    }
    // Paravanes, and the windlass with its cable.
    winch(&mut fore, Vec3::new(55.0, deck + 1.4, 0.0));
    bollards(&mut fore, Vec3::new(52.0, deck + 1.0, 4.4));
    bollards(&mut fore, Vec3::new(52.0, deck + 1.0, -4.4));
    fore.bulwark_rail(&lines, Stuff::Rust, [-4.0, 58.0]);
    fore.anchor(
        Stuff::Crust,
        Vec3::new(56.5, 9.4, 3.4),
        Vec3::new(-0.1, -1.0, 0.1),
        2.8,
    );
    for k in 0..24 {
        let at = |k: usize| {
            let t = k as f32;
            Vec3::new(
                57.0 + 0.9 * t,
                (9.6 - 0.9 * t).max(0.12),
                -3.2 - 0.02 * t * t,
            )
        };
        fore.spar(Stuff::Crust, at(k), at(k + 1), 0.09);
    }

    let mut aft = Hulk::default();
    aft.hull(&lines, 1.7, painted(5.0, Stuff::Rust), |u, y, z| {
        u > -0.6 + 0.04 * (1.7 * y + 2.0 * z).sin()
    });
    aft.deck(&lines, 0.3, Stuff::Rust, 2.0, |x, _| x > -40.0);
    aft.house(
        Stuff::White,
        Vec3::new(-56.0, deck + 1.0, -4.4),
        Vec3::new(-46.0, deck + 3.4, 4.4),
        true,
    );
    // The 4.7 inch gun and the machine gun over the stern.
    for (x, y, long, thick) in [
        (-53.0, deck + 4.4, 5.0, 0.16),
        (-48.5, deck + 4.2, 2.0, 0.05),
    ] {
        let at = Vec3::new(x, y, 0.0);
        aft.drum(Stuff::Rust, at - Vec3::Y, at, 0.8 * thick * 6.0);
        aft.block(
            Stuff::Rust,
            at + Vec3::Y * 0.3,
            Vec3::new(1.6, 0.6, 0.9),
            Quat::IDENTITY,
        );
        aft.spar(
            Stuff::Rust,
            at + Vec3::Y * 0.4,
            at + Vec3::new(-long, 0.5, 0.0),
            thick,
        );
    }
    aft.bulwark_rail(&lines, Stuff::Rust, [-60.0, -44.0]);
    aft.screw(Stuff::Bronze, Vec3::new(-57.4, 2.5, 0.0), 2.6, 4);
    rudder(&mut aft, 59.2, 5.6, 2.0);

    let mut h = Hulk::default();
    h.add(&fore, |p| p);
    // The stern lies over to port.
    let over = Quat::from_rotation_y(-0.10) * Quat::from_rotation_x(-0.8);
    h.add(&aft, |p| over * p + Vec3::new(1.0, 4.0, 7.0));
    // Shells, plates and carriers between them.
    wreckage(
        &mut h,
        Vec3::new(-24.0, 0.2, 1.0),
        Vec2::new(15.0, 13.0),
        70,
        900,
    );
    for k in 0..46 {
        let at = Vec3::new(-24.0 + about(k + 950, 12.0), 0.2, about(k + 1000, 8.0));
        let way =
            Quat::from_rotation_y(PI * chance(k + 1050)) * Vec3::X * (0.35 + 0.4 * chance(k + 7));
        h.spar(
            Stuff::Bronze,
            at - way,
            at + way,
            0.09 + 0.05 * chance(k + 8),
        );
    }
    // Two Bren carriers on their backs.
    for (x, z, yaw) in [(-19.0, -4.0, 0.7), (-29.0, 5.0, 2.1)] {
        let turn = Quat::from_rotation_y(yaw);
        let at = Vec3::new(x, 0.6, z);
        h.block(Stuff::Lorry, at, Vec3::new(3.6, 0.8, 1.1), turn);
        for side in [-0.8, 0.8] {
            let track = at + turn * Vec3::new(0.0, 0.25, side);
            h.block(Stuff::Rust, track, Vec3::new(3.7, 0.75, 0.3), turn);
        }
    }
    let engine = locomotive();
    let upside = |yaw: f32| Quat::from_rotation_y(yaw) * Quat::from_rotation_x(2.7);
    set(&mut h, &engine, Vec3::new(-22.0, 3.1, -42.0), upside(0.5));
    set(
        &mut h,
        &engine,
        Vec3::new(-12.0, 0.0, 48.0),
        Quat::from_rotation_y(-0.3) * Quat::from_rotation_x(0.12),
    );
    h
}

/// The American liner of 1931, a trooper in 1942, on her side down a slope.
pub fn coolidge(_: State) -> Hulk {
    let lines = Lines {
        length: 199.0,
        beam: 24.7,
        depth: 16.0,
        full: [3.6, 3.8],
        sheer: [2.6, 1.2],
        rake: [3.5, 7.0],
        counter: 0.5,
        bilge: 0.36,
    };
    let mut h = Hulk::default();
    // The mines opened her bottom by the engines and further aft.
    h.hull(&lines, 2.5, painted(7.6, Stuff::Plate), |u, y, z| {
        let mined = |at: f32, wide: f32| (u - at).abs() < wide && y < 3.0 && z < 0.0;
        mined(-0.1, 0.035) || mined(0.24, 0.025)
    });
    let holds: [Gap; 5] = [
        [78.0, 0.0, 4.4, 3.8],
        [62.0, 0.0, 5.4, 4.2],
        [-60.0, 0.0, 5.0, 4.0],
        [-74.0, 0.0, 4.4, 3.6],
        [-10.0, 0.0, 7.0, 4.0],
    ];
    h.deck(&lines, 0.3, Stuff::Planks, 3.0, |x, z| in_gap(&holds, x, z));
    h.deck(&lines, 3.6, Stuff::Rust, 4.0, |x, z| {
        in_gap(&holds, x, z) || x.abs() > 86.0
    });
    h.deck(&lines, 7.2, Stuff::Rust, 4.4, |x, z| {
        in_gap(&holds, x, z) || x.abs() > 80.0
    });
    for hatch in holds.iter().take(4) {
        coaming(&mut h, &lines, 0.3, *hatch, 3);
    }
    for x in [88.0, 70.5, 52.0, 26.0, -26.0, -52.0, -67.0, -82.0] {
        h.bulkhead(&lines, x, 0.4, Stuff::Rust);
    }
    for (y, ends) in [(14.2, 84.0), (11.6, 80.0), (9.2, 70.0)] {
        h.ports(&lines, y, [-ends, ends], 3.0);
    }
    let deck = lines.depth - 0.3;
    h.house(
        Stuff::White,
        Vec3::new(-46.0, deck, -9.0),
        Vec3::new(50.0, deck + 2.8, 9.0),
        true,
    );
    h.house(
        Stuff::White,
        Vec3::new(-42.0, deck + 2.8, -8.0),
        Vec3::new(48.0, deck + 5.6, 8.0),
        true,
    );
    h.house(
        Stuff::White,
        Vec3::new(36.0, deck + 5.6, -8.6),
        Vec3::new(46.0, deck + 8.4, 8.6),
        true,
    );
    for k in 0..34 {
        for z in [-11.8, 11.8] {
            let foot = Vec3::new(-46.0 + 2.9 * k as f32, deck, z);
            h.spar(Stuff::Rust, foot, foot + Vec3::Y * 5.6, 0.09);
            for up in [2.8, 5.6] {
                let top = foot + Vec3::Y * up;
                h.spar(Stuff::Rust, top, Vec3::new(top.x, top.y, 0.7 * z), 0.09);
            }
        }
    }
    davits(&mut h, Vec3::new(-38.0, deck + 5.6, 9.8), 7, 9.6, 1.0);
    // Two great funnels, one torn open.
    for x in [16.0, -16.0] {
        let foot = Vec3::new(x, deck + 5.0, 0.0);
        h.tube(
            Stuff::Rust,
            foot,
            foot + Vec3::new(-1.0, 11.0, 0.0),
            Vec2::new(4.2, 3.0),
        );
    }
    derricks(
        &mut h,
        Vec3::new(70.5, deck, 0.0),
        24.0,
        &[[10.0, 4.0], [-10.0, 4.0], [10.0, -4.0]],
    );
    derricks(
        &mut h,
        Vec3::new(-67.0, deck, 0.0),
        22.0,
        &[[10.0, 4.0], [-10.0, -4.0]],
    );
    for x in [67.6, 73.6, -64.4, -70.0] {
        winch(&mut h, Vec3::new(x, deck, 3.0));
        winch(&mut h, Vec3::new(x, deck, -3.0));
    }
    // The three inch gun at the bow.
    let gun = Vec3::new(91.0, deck + 2.4, 0.0);
    h.drum(Stuff::Rust, gun, gun + Vec3::Y * 1.2, 0.9);
    h.block(
        Stuff::Rust,
        gun + Vec3::Y * 1.6,
        Vec3::new(1.8, 0.8, 0.9),
        Quat::IDENTITY,
    );
    h.spar(
        Stuff::Rust,
        gun + Vec3::Y * 1.7,
        gun + Vec3::new(4.2, 2.1, 0.0),
        0.13,
    );
    h.bulwark_rail(&lines, Stuff::Rust, [-94.0, 92.0]);
    h.anchor(
        Stuff::Crust,
        Vec3::new(89.0, 14.0, 4.6),
        Vec3::new(-0.1, -1.0, 0.1),
        3.8,
    );
    // The army's jeeps, lorries and guns, tipped down through the holds.
    // She lies on her port side, so they are heaped toward -z.
    let truck = lorry(5.8, false);
    let mut stow = Stow::default();
    for (k, hold) in holds.iter().take(3).enumerate() {
        for j in 0..5 {
            let spots = tries(40 * k + 7 * j).map(|s| {
                let at = Vec3::new(hold[0] + about(s, 6.0), 7.2 + about(s + 1, 3.2), -8.0);
                let turn = Quat::from_euler(
                    EulerRot::YXZ,
                    6.0 * chance(s + 3),
                    about(s + 4, 1.4),
                    about(s + 5, 0.6),
                );
                (at, turn)
            });
            if let Some((at, turn)) = stow.find(&h, truck.span(), (Vec3::Z, 9.0), spots) {
                set(&mut h, &truck, at, turn);
            }
        }
    }
    for z in [-4.0, 4.0] {
        h.spar(
            Stuff::Rust,
            Vec3::new(-74.0, 4.0, 0.7 * z),
            Vec3::new(-88.0, 3.8, z),
            0.5,
        );
        h.screw(Stuff::Bronze, Vec3::new(-89.0, 3.8, z), 3.0, 4);
    }
    rudder(&mut h, 93.0, 9.0, 3.2);
    h
}

/// The Swedish ferry of 1979, with her lorries.
pub fn zenobia(_: State) -> Hulk {
    let lines = Lines {
        length: 172.0,
        beam: 23.0,
        depth: 15.6,
        full: [3.0, 6.5],
        sheer: [1.4, 0.0],
        rake: [6.0, 2.0],
        counter: 0.42,
        bilge: 0.36,
    };
    let mut h = Hulk::default();
    h.hull(
        &lines,
        2.3,
        |y| if y < 6.0 { Stuff::Boot } else { Stuff::White },
        |u, y, z| {
            // The loading door in her side, and the stern's two.
            z > 0.0 && (u - 0.3).abs() < 0.03 && (y - 9.0).abs() < 2.0
        },
    );
    let wells: [Gap; 2] = [[-30.0, 5.0, 7.0, 2.4], [18.0, -5.0, 6.0, 2.2]];
    h.deck(&lines, 0.3, Stuff::Rust, 3.0, |x, z| in_gap(&wells, x, z));
    h.deck(&lines, 7.0, Stuff::Rust, 3.6, |x, z| {
        in_gap(&wells, x, z) || x > 66.0
    });
    for x in [66.0, 40.0] {
        h.bulkhead(&lines, x, 7.2, Stuff::Rust);
    }
    let deck = lines.depth - 0.3;
    // The passengers' block at the bow end, three decks high, the bridge on top.
    h.house(
        Stuff::White,
        Vec3::new(26.0, deck, -10.6),
        Vec3::new(62.0, deck + 2.8, 10.6),
        true,
    );
    h.house(
        Stuff::White,
        Vec3::new(28.0, deck + 2.8, -10.2),
        Vec3::new(60.0, deck + 5.6, 10.2),
        true,
    );
    h.house(
        Stuff::White,
        Vec3::new(44.0, deck + 5.6, -10.8),
        Vec3::new(57.0, deck + 8.6, 10.8),
        true,
    );
    h.rail(
        Stuff::White,
        &[28.0, 32.0, 36.0, 40.0, 44.0].map(|x| Vec3::new(x, deck + 5.6, 9.9)),
    );
    h.spar(
        Stuff::White,
        Vec3::new(50.0, deck + 8.6, 0.0),
        Vec3::new(49.0, deck + 16.0, 0.0),
        0.3,
    );
    h.spar(
        Stuff::White,
        Vec3::new(49.4, deck + 13.0, -3.0),
        Vec3::new(49.4, deck + 13.0, 3.0),
        0.14,
    );
    // Her funnels stand far aft, one to a side.
    for z in [-9.0, 9.0] {
        let lo = Vec3::new(-52.0, deck, z - 1.6);
        h.house(
            Stuff::White,
            lo,
            Vec3::new(-44.0, deck + 4.0, z + 1.6),
            false,
        );
        h.tube(
            Stuff::White,
            Vec3::new(-48.0, deck + 4.0, z),
            Vec3::new(-49.0, deck + 9.0, z),
            Vec2::new(2.4, 1.3),
        );
    }
    // The lifeboats under their davits on the side that looks up.
    for k in 0..2 {
        let x = 31.0 + 9.0 * k as f32;
        davits(&mut h, Vec3::new(x, deck + 2.8, 10.6), 1, 8.0, 1.0);
        let boat = Lines {
            length: 7.6,
            beam: 2.6,
            depth: 1.2,
            full: [2.4, 2.4],
            sheer: [0.4, 0.4],
            rake: [0.3, 0.3],
            counter: 0.0,
            bilge: 0.7,
        };
        let mut b = Hulk::default();
        b.hull(&boat, 0.7, |_| Stuff::White, |_, _, _| false);
        set(
            &mut h,
            &b,
            Vec3::new(x + 2.6, deck + 3.6, 12.4),
            Quat::from_rotation_x(0.2),
        );
    }
    // The stern's ramps, folded up.
    for z in [-5.2, 5.2] {
        let at = Vec3::new(-85.5, deck - 2.0, z);
        h.block(
            Stuff::White,
            at,
            Vec3::new(0.5, 9.0, 7.6),
            Quat::from_rotation_z(0.06),
        );
        for k in 0..5 {
            let rib = at + Vec3::new(-0.4, 2.0 * k as f32 - 4.0, 0.0);
            h.block(
                Stuff::Rust,
                rib,
                Vec3::new(0.35, 0.25, 7.6),
                Quat::from_rotation_z(0.06),
            );
        }
    }
    h.bulwark_rail(&lines, Stuff::White, [-80.0, 24.0]);
    for z in [-4.6, 4.6] {
        h.spar(
            Stuff::Rust,
            Vec3::new(-62.0, 3.6, 0.8 * z),
            Vec3::new(-74.0, 3.0, z),
            0.4,
        );
        h.screw(Stuff::Bronze, Vec3::new(-75.0, 3.0, z), 2.5, 4);
        let at = Vec3::new(-79.0, 3.4, z);
        h.block(Stuff::Boot, at, Vec3::new(2.4, 5.0, 0.4), Quat::IDENTITY);
    }
    // Some lorries hang by their chains from the deck; most have fallen out beside it (the deck
    // looks to port here, so down is -z).
    let truck = lorry(10.5, true);
    for k in 0..5 {
        let at = Vec3::new(
            14.0 - 13.0 * k as f32,
            deck + 0.1,
            4.4 - 6.0 * chance(k + 20),
        );
        set(
            &mut h,
            &truck,
            at,
            Quat::from_rotation_y(PI * (k % 2) as f32),
        );
    }
    let mut stow = Stow::default();
    for k in 0..15 {
        let spots = tries(60 + 9 * k).map(|s| {
            // Wheels up, down or sideways.
            let turn = Quat::from_rotation_x(FRAC_PI_2)
                * Quat::from_rotation_y(6.2 * chance(s + 2))
                * Quat::from_rotation_x(
                    FRAC_PI_2 * (4.0 * chance(s + 3)).floor() + about(s + 4, 0.2),
                );
            let lowest = truck
                .points()
                .map(|p| (turn * p).z)
                .fold(f32::INFINITY, f32::min);
            let at = Vec3::new(
                20.0 - 6.4 * k as f32 + about(s + 5, 3.0),
                deck + 5.0 + 9.0 * chance(s),
                -0.5 * lines.beam + 0.6 - lowest,
            );
            (at, turn)
        });
        if let Some((at, turn)) = stow.find(&h, truck.span(), (Vec3::Z, 2.5), spots) {
            set(&mut h, &truck, at, turn);
        }
    }
    h
}

/// The coaster of 1964 that a king had sunk for divers, on her side over two heads of coral.
pub fn cedar_pride(_: State) -> Hulk {
    let lines = Lines {
        length: 74.4,
        beam: 10.4,
        depth: 6.6,
        full: [3.4, 3.8],
        sheer: [2.6, 1.6],
        rake: [3.4, 3.6],
        counter: 0.5,
        bilge: 0.4,
    };
    let mut h = Hulk::default();
    h.hull(&lines, 1.4, painted(3.4, Stuff::Plate), |_, _, _| false);
    let holds: [Gap; 2] = [[15.0, 0.0, 8.0, 3.0], [-6.0, 0.0, 8.0, 3.0]];
    h.deck(&lines, 0.2, Stuff::Rust, 1.6, |x, z| in_gap(&holds, x, z));
    for hatch in holds {
        coaming(&mut h, &lines, 0.2, hatch, 2);
    }
    for x in [27.0, 4.5, -15.5] {
        h.bulkhead(&lines, x, 0.3, Stuff::Rust);
    }
    h.ports(&lines, 5.2, [-32.0, -17.0], 2.2);
    let deck = lines.depth - 0.2;
    // The masts stand between the holds, the forward one with a crow's nest.
    derricks(
        &mut h,
        Vec3::new(26.0, deck, 0.0),
        13.0,
        &[[-9.0, 1.4], [-9.0, -1.4]],
    );
    h.drum(
        Stuff::White,
        Vec3::new(26.0, deck + 9.2, 0.0),
        Vec3::new(26.0, deck + 10.3, 0.0),
        0.75,
    );
    derricks(
        &mut h,
        Vec3::new(4.5, deck, 0.0),
        11.0,
        &[[9.0, 1.4], [-9.0, 1.4], [-9.0, -1.4]],
    );
    for x in [24.0, 6.6, 2.4] {
        winch(&mut h, Vec3::new(x, deck, 0.0));
    }
    // The house and bridge aft, burnt out.
    h.house(
        Stuff::White,
        Vec3::new(-33.0, deck + 0.4, -4.2),
        Vec3::new(-16.5, deck + 2.8, 4.2),
        true,
    );
    h.house(
        Stuff::White,
        Vec3::new(-28.0, deck + 2.8, -3.8),
        Vec3::new(-17.5, deck + 5.2, 3.8),
        true,
    );
    h.house(
        Stuff::White,
        Vec3::new(-23.5, deck + 5.2, -4.6),
        Vec3::new(-18.0, deck + 7.6, 4.6),
        true,
    );
    h.tube(
        Stuff::Plate,
        Vec3::new(-26.5, deck + 5.0, 0.0),
        Vec3::new(-27.3, deck + 9.4, 0.0),
        Vec2::new(1.5, 1.0),
    );
    davits(&mut h, Vec3::new(-31.5, deck + 2.8, 4.0), 1, 7.0, 1.0);
    h.bulwark_rail(&lines, Stuff::Plate, [-34.0, 34.0]);
    h.anchor(
        Stuff::Crust,
        Vec3::new(31.0, 6.6, 2.2),
        Vec3::new(-0.1, -1.0, 0.1),
        2.0,
    );
    bollards(&mut h, Vec3::new(30.0, deck + 1.0, 1.6));
    bollards(&mut h, Vec3::new(30.0, deck + 1.0, -1.6));
    h.screw(Stuff::Bronze, Vec3::new(-33.4, 1.7, 0.0), 1.6, 4);
    rudder(&mut h, 34.6, 3.6, 1.4);
    // Two heads of coral hold her off the sand, and there is room to swim under her between them.
    let mut laid = Hulk::default();
    let over = Quat::from_rotation_x(-1.53);
    laid.add(&h, |p| {
        over * p + Vec3::new(0.0, 0.5 * lines.beam + 1.7, 3.3)
    });
    for (k, [x, z, long]) in [[19.0, 0.3, 15.0], [-17.0, -0.4, 17.0]]
        .into_iter()
        .enumerate()
    {
        mound(
            &mut laid,
            Stuff::Stone,
            Vec3::new(x, 0.0, z),
            [long, 11.0, 2.9],
            50 + k,
        );
    }
    laid
}
