//! The ships of war: a battleship, a light cruiser and a landing ship.

use std::f32::consts::PI;

use crate::prelude::*;
use timefly_core::landmarks::wrecks::State;
use timefly_geom::taper;

use super::hulk::{Hulk, Lines, Stuff, about, chance, quad};
use super::steel::{Gap, bollards, coaming, davits, in_gap, painted, rudder, set, winch, wreckage};

/// Walls of `high` metres on the `outline` (x, z), and a roof over them if `roofed`.
fn walled(h: &mut Hulk, stuff: Stuff, foot: Vec3, outline: &[[f32; 2]], high: f32, roofed: bool) {
    let at = |k: usize, y: f32| {
        let [x, z] = outline[k % outline.len()];
        foot + Vec3::new(x, y, z)
    };
    h.solid(stuff, |b| {
        for k in 0..outline.len() {
            let p = [at(k, 0.0), at(k + 1, 0.0), at(k + 1, high), at(k, high)];
            quad(b, p, false);
        }
        if roofed {
            for k in 1..outline.len() - 1 {
                b.add(&[at(0, high), at(k, high), at(k + 1, high)], &[[0, 1, 2]]);
            }
        }
    });
}

/// A gun's barrel, `long` metres from the breech at `at`, and its dark bore.
fn barrel(h: &mut Hulk, at: Vec3, way: Vec3, long: f32, thick: f32) {
    let way = way.normalize();
    let p = |t: f32| at + way * long * t;
    h.solid(Stuff::Rust, |b| {
        taper(b, p(0.0), p(0.35), thick, 0.8 * thick);
        taper(b, p(0.35), p(1.0), 0.72 * thick, 0.5 * thick);
    });
    h.slight(Stuff::Dark, |b| {
        super::hulk::disc(b, p(1.003), way, 0.3 * thick);
    });
}

/// Dark openings `half` metres wide and high to either side of their middles, in both sides of the
/// hull at the height `y`.
fn openings(h: &mut Hulk, lines: &Lines, y: f32, at_x: &[f32], half: Vec2) {
    for &x in at_x {
        for z in [-1.0, 1.0] {
            let u = lines.u(x);
            let (p, q) = (lines.side(u, y), lines.side(u + 0.01, y));
            let along = Vec3::new(q.x - p.x, 0.0, z * (q.y - p.y)).normalize();
            let out = along.cross(Vec3::Y) * z;
            let at = Vec3::new(p.x, y, z * p.y) + out * 0.08;
            let (a, up) = (along * half.x, Vec3::Y * half.y);
            h.slight(Stuff::Dark, |b| {
                let p = [at - a - up, at + a - up, at + a + up, at - a + up];
                quad(b, p, z < 0.0);
            });
        }
    }
}

/// The battleship of 1915, sunk at her berth: her fore part blown open where the magazine went up,
/// and all that stood over her decks cut away the year after.
pub fn arizona(_: State) -> Hulk {
    let lines = Lines {
        length: 185.3,
        beam: 29.7,
        depth: 14.0,
        full: [2.4, 3.2],
        sheer: [1.2, 0.0],
        rake: [1.0, 5.0],
        counter: 0.45,
        bilge: 0.34,
    };
    // The deck is one lower aft of the mainmast.
    let (step, lower) = (-20.0, 2.6);
    let torn = |u: f32| 6.4 + 2.4 * chance((u * 46.0) as usize + 11);
    let blown = |u: f32| (0.46..0.8).contains(&u);
    let mut h = Hulk::default();
    h.hull(&lines, 2.3, painted(7.4, Stuff::Rust), |u, y, _| {
        let cut = lines.length / 2.0 * u < step && y > lines.depth - lower;
        cut || u >= 0.8 || (blown(u) && y > torn(u))
    });
    let hatches: [Gap; 6] = [
        [-26.5, 0.0, 1.6, 1.6],
        [-61.0, 3.0, 1.3, 1.1],
        [-61.0, -3.0, 1.3, 1.1],
        [-73.0, 0.0, 1.5, 1.3],
        [24.0, 6.0, 1.3, 1.1],
        [-14.0, -7.0, 1.3, 1.1],
    ];
    let uptake: Gap = [9.0, 0.0, 3.4, 2.5];
    h.deck(&lines, 0.1, Stuff::Planks, 2.4, |x, z| {
        x < step || x > 42.0 || in_gap(&hatches, x, z) || in_gap(&[uptake], x, z)
    });
    h.deck(&lines, lower, Stuff::Planks, 2.4, |x, z| {
        x > step || in_gap(&hatches, x, z)
    });
    h.deck(&lines, 5.4, Stuff::Rust, 3.4, |x, z| {
        in_gap(&[uptake], x, z) || !(-82.0..42.0).contains(&x)
    });
    for hatch in hatches {
        let down = if hatch[0] < step { lower } else { 0.1 };
        coaming(&mut h, &lines, down, hatch, 0);
    }
    for x in [42.0, step] {
        h.bulkhead(&lines, x, 0.1, Stuff::Rust);
    }
    // The bulge that was to keep torpedoes off her, its hatches open.
    let bulge = Lines {
        length: 128.0,
        beam: 32.6,
        depth: 8.6,
        full: [6.0, 6.0],
        sheer: [0.0, 0.0],
        rake: [0.0, 0.0],
        counter: 0.0,
        bilge: 0.34,
    };
    h.hull(&bulge, 2.8, |_| Stuff::Rust, |u, _, _| u > 0.66);
    h.deck(&bulge, 0.0, Stuff::Rust, 1.5, |x, z| {
        z.abs() < lines.side(lines.u(x), 8.6).y - 0.8
            || x > 42.0
            || (x + 90.0).rem_euclid(9.0) < 1.5
    });
    // The guns of the second battery stood behind these.
    let casemates: Vec<f32> = (0..7).map(|k| 33.0 - 8.4 * k as f32).collect();
    openings(&mut h, &lines, 12.6, &casemates, Vec2::new(1.3, 0.75));
    h.ports(&lines, 9.8, [-78.0, 40.0], 3.3);

    // The bow, wrenched down and over, and the sides beside the magazines thrown out flat.
    let mut bow = Hulk::default();
    bow.hull(&lines, 2.0, painted(7.4, Stuff::Rust), |u, y, _| {
        u < 0.79 + 0.03 * (1.3 * y).sin()
    });
    bow.deck(&lines, 0.1, Stuff::Planks, 2.0, |x, _| x < 77.0);
    winch(&mut bow, Vec3::new(81.0, 15.0, 0.0));
    let bent = Quat::from_euler(EulerRot::YXZ, 0.05, 0.12, -0.05);
    let hinge = Vec3::new(74.0, 6.0, 0.0);
    h.add(&bow, |p| {
        hinge + bent * (p - hinge) - Vec3::new(0.4, 1.0, 0.0)
    });
    for k in 0..11 {
        let x = 43.0 + 2.9 * k as f32;
        for z in [-1.0, 1.0] {
            let s = 40 * k + usize::from(z > 0.0);
            let lean = z * (1.05 + about(s, 0.3));
            let long = 4.6 + 2.2 * chance(s + 1);
            let side = lines.side(lines.u(x), 7.0).y;
            let turn = Quat::from_rotation_x(lean) * Quat::from_rotation_y(about(s + 2, 0.16));
            let at = Vec3::new(x, 7.2, z * side) + turn * Vec3::Y * long / 2.0;
            h.block(Stuff::Rust, at, Vec3::new(2.8, long, 0.14), turn);
        }
    }
    wreckage(
        &mut h,
        Vec3::new(58.0, 7.0, 0.0),
        Vec2::new(14.0, 8.5),
        64,
        2_300,
    );
    h.ribs(&lines, [44.0, 72.0], (2.4, 0.2), Stuff::Rust, |x, z| {
        6.6 + 3.0 * chance((x * 2.0 + 90.0 + z) as usize)
    });

    // The first turret went down with the deck under it, its guns still in place.
    let turret = [
        [5.6, -3.0],
        [5.6, 3.0],
        [2.0, 5.1],
        [-6.2, 4.7],
        [-7.4, 0.0],
        [-6.2, -4.7],
        [2.0, -5.1],
    ];
    let foot = Vec3::new(55.0, 9.0, 0.0);
    walled(&mut h, Stuff::Plate, foot, &turret, 3.2, true);
    let round = |x: f32, from: f32, to: f32| [Vec3::new(x, from, 0.0), Vec3::new(x, to, 0.0)];
    for z in [-1.9, 0.0, 1.9] {
        let breech = foot + Vec3::new(4.8, 1.6, z);
        barrel(&mut h, breech, Vec3::new(1.0, 0.03, 0.0), 13.4, 0.72);
    }
    // The second lost its guns and its roof, the after two everything but their rings of armour.
    for (x, from, to, radius) in [
        (55.0, 5.0, 9.0, 4.7),
        (40.0, 8.0, 13.8, 4.8),
        (-36.0, 7.0, 15.8, 4.7),
        (-52.0, 7.0, 12.8, 4.7),
    ] {
        let [a, b] = round(x, from, to);
        h.tube(Stuff::Plate, a, b, Vec2::splat(radius));
        h.tube(Stuff::Rust, a, b, Vec2::splat(radius - 0.35));
    }
    let foot = Vec3::new(40.0, 13.8, 0.0);
    walled(&mut h, Stuff::Plate, foot, &turret, 1.5, false);

    // What the cutters left amidships: the foot of the funnel, of the masts and of the galley's walls.
    let deck = lines.depth - 0.1;
    let [a, b] = round(9.0, deck - 6.0, deck + 1.5);
    h.tube(Stuff::Rust, a, b, Vec2::new(3.3, 2.4));
    for (k, [x0, x1, half]) in [[-3.0, 4.0, 5.6], [14.0, 21.0, 6.4], [23.0, 30.0, 4.6]]
        .into_iter()
        .enumerate()
    {
        let outline = [[x0, -half], [x1, -half], [x1, half], [x0, half]];
        let foot = Vec3::Y * deck;
        let high = 0.5 + 0.3 * k as f32;
        walled(&mut h, Stuff::Rust, foot, &outline, high, false);
        let across = [
            [x0 + 2.8, -half],
            [x0 + 2.9, -half],
            [x0 + 2.9, half],
            [x0 + 2.8, half],
        ];
        walled(&mut h, Stuff::Rust, foot, &across, 0.7 * high, true);
    }
    for (x, legs, high) in [(29.0, -5.5, 1.2), (-13.0, 5.0, 1.8)] {
        let post = Vec3::new(x, deck, 0.0);
        h.drum(Stuff::Rust, post, post + Vec3::Y * high, 0.62);
        for z in [-4.2, 4.2] {
            let leg = post + Vec3::new(legs, 0.0, z);
            let lean = Vec3::new(-0.12 * legs, high, -0.12 * z);
            h.spar(Stuff::Rust, leg, leg + lean, 0.42);
        }
    }
    // The ring of the after catapult, capstans and bollards.
    let aft = lines.depth - lower;
    for (x, radius) in [(-80.0, 1.7), (-67.0, 0.6)] {
        let [a, b] = round(x, aft, aft + 0.8);
        h.drum(Stuff::Rust, a, b, radius);
    }
    for x in [-70.0, -44.0, -28.0] {
        for z in [-1.0, 1.0] {
            let half = lines.half_deck(x) - 1.6;
            bollards(&mut h, Vec3::new(x, aft, z * half));
        }
    }
    h
}

/// A 15 cm gun on its pedestal behind its shield, its barrel toward `yaw` from the bow.
fn shielded_gun(h: &mut Hulk, foot: Vec3, yaw: f32) {
    let turn = Quat::from_rotation_y(yaw);
    let mut gun = Hulk::default();
    gun.drum(Stuff::Rust, Vec3::ZERO, Vec3::Y * 1.2, 0.62);
    gun.block(
        Stuff::Rust,
        Vec3::new(-0.3, 1.5, 0.0),
        Vec3::new(2.2, 0.6, 0.7),
        Quat::IDENTITY,
    );
    let breech = Vec3::new(-0.8, 1.6, 0.0);
    barrel(&mut gun, breech, Vec3::new(1.0, 0.05, 0.0), 6.7, 0.2);
    let plate = |centre: Vec3, size: Vec3| (centre, size);
    for (centre, size) in [
        plate(Vec3::new(1.3, 1.6, 0.0), Vec3::new(0.08, 2.2, 2.6)),
        plate(Vec3::new(0.2, 1.6, -1.3), Vec3::new(2.2, 2.2, 0.08)),
        plate(Vec3::new(0.2, 1.6, 1.3), Vec3::new(2.2, 2.2, 0.08)),
        plate(Vec3::new(0.2, 2.7, 0.0), Vec3::new(2.3, 0.08, 2.6)),
    ] {
        gun.block(Stuff::Plate, centre, size, Quat::IDENTITY);
    }
    set(h, &gun, foot, turn);
}

/// The Karlsruhe's guns and gear before her funnels.
fn karlsruhe_foredeck(fore: &mut Hulk, lines: &Lines, deck: f32, whole: bool) {
    // Her first two guns stood side by side; four more amidships, two over each other aft.
    for z in [-2.3, 2.3] {
        shielded_gun(fore, Vec3::new(47.0, lines.depth, z), 0.0);
    }
    for z in [-1.0, 1.0] {
        shielded_gun(fore, Vec3::new(15.0, deck, 5.0 * z), -0.25 * z);
        if whole {
            shielded_gun(fore, Vec3::new(-22.0, deck, 5.0 * z), PI + 0.3 * z);
        }
    }
    // The capstans, and the chain down into the hawse pipes.
    for z in [-1.5, 1.5] {
        let at = Vec3::new(58.0, lines.top(lines.u(58.0)), z);
        fore.drum(Stuff::Rust, at, at + Vec3::Y * 1.1, 0.55);
        let pipe = at + Vec3::new(8.0, 0.2, 0.0);
        fore.spar(Stuff::Crust, at + Vec3::Y * 0.3, pipe, 0.12);
        bollards(fore, at + Vec3::new(-3.0, 0.0, 1.2 * z));
    }
    davits(fore, Vec3::new(-6.0, deck, -6.2), 2, 9.0, -1.0);
}

/// What stands on the Karlsruhe's stern and hangs under it.
fn karlsruhe_stern(stern: &mut Hulk, deck: f32) {
    shielded_gun(stern, Vec3::new(-59.0, deck, 0.0), PI);
    stern.house(
        Stuff::Rust,
        Vec3::new(-55.0, deck, -2.6),
        Vec3::new(-47.5, deck + 2.4, 2.6),
        true,
    );
    let capstan = Vec3::new(-66.0, deck, 0.0);
    stern.drum(Stuff::Rust, capstan, capstan + Vec3::Y, 0.5);
    for z in [-2.0, 2.0] {
        bollards(stern, Vec3::new(-68.0, deck, z));
        // The shafts in their brackets. The screws were sold.
        stern.spar(
            Stuff::Rust,
            Vec3::new(-46.0, 2.2, 0.9 * z),
            Vec3::new(-66.0, 1.9, 1.1 * z),
            0.22,
        );
        for lean in [-0.7, 0.7] {
            let bracket = Vec3::new(-64.5, 1.9, 1.1 * z);
            stern.spar(
                Stuff::Rust,
                bracket,
                bracket + Vec3::new(0.3, 2.2, lean),
                0.14,
            );
        }
    }
}

/// The Karlsruhe's bridge, funnels and masts, which stood until she was opened.
fn karlsruhe_upper_works(fore: &mut Hulk, lines: &Lines, deck: f32) {
    fore.house(
        Stuff::Plate,
        Vec3::new(24.0, lines.depth, -3.4),
        Vec3::new(34.0, lines.depth + 2.5, 3.4),
        true,
    );
    fore.house(
        Stuff::Plate,
        Vec3::new(29.0, lines.depth + 2.5, -5.4),
        Vec3::new(34.0, lines.depth + 4.8, 5.4),
        true,
    );
    shielded_gun(fore, Vec3::new(-50.0, deck + 2.4, 0.0), PI);
    for (k, x) in [12.0, -2.0, -16.0].into_iter().enumerate() {
        let foot = Vec3::new(x, deck, 0.0);
        fore.house(
            Stuff::Plate,
            foot + Vec3::new(-4.0, 0.0, -2.6),
            foot + Vec3::new(4.0, 2.2, 2.6),
            true,
        );
        let high = 9.5 - k as f32;
        let top = foot + Vec3::new(-0.6, high, 0.0);
        fore.tube(Stuff::Rust, foot + Vec3::Y * 2.0, top, Vec2::new(1.9, 1.5));
    }
    // The masts were cut down while she lay in the way of the boats.
    for (x, high) in [(27.0, 9.0), (-31.0, 7.0)] {
        let foot = Vec3::new(x, deck, 0.0);
        fore.spar(
            Stuff::Rust,
            foot,
            foot + Vec3::new(-0.4, high + 2.0, 0.0),
            0.3,
        );
    }
    rudder(fore, 70.0, 4.2, 2.4);
    fore.bulwark_rail(lines, Stuff::Rust, [24.0, 70.0]);
}

/// The light cruiser of 1916, scuttled with her fleet: on her starboard side, whole at first, then
/// opened for the metal in her engine room and left to fall apart.
pub fn karlsruhe(state: State) -> Hulk {
    let lines = Lines {
        length: 151.4,
        beam: 14.2,
        depth: 10.4,
        full: [2.2, 2.8],
        sheer: [1.4, 0.0],
        rake: [2.0, 4.0],
        counter: 0.45,
        bilge: 0.46,
    };
    let whole = state == State::Whole;
    // The deck is one lower behind the bridge.
    let (step, lower) = (22.0, 2.3);
    let deck = lines.depth - lower;
    let split = |y: f32| -0.6 + 0.02 * (1.9 * y).sin();
    let salvaged = |u: f32| !whole && (-0.56..-0.14).contains(&u);
    let skin = |u: f32, y: f32, z: f32| {
        let cut = lines.length / 2.0 * u < step && y > deck;
        let k = ((u + 1.0) * 41.0) as usize * 31 + (y * 0.9) as usize + usize::from(z > 0.0) * 7;
        let holed = !whole
            && if u > 0.72 {
                chance(k) < 0.72
            } else if salvaged(u) {
                z < 0.0 || y > 5.0
            } else {
                z < 0.0 && chance(k) < 0.1
            };
        cut || holed
    };
    let decks = |h: &mut Hulk, keep: &dyn Fn(f32) -> bool| {
        h.deck(&lines, 0.1, Stuff::Planks, 1.8, |x, _| {
            x < step || !keep(x) || (!whole && x > 40.0)
        });
        let gaps: [Gap; 3] = [
            [4.0, 0.0, 2.6, 1.8],
            [-14.0, 0.0, 2.4, 1.8],
            [-36.0, 0.0, 2.0, 1.4],
        ];
        h.deck(&lines, lower, Stuff::Planks, 1.8, |x, z| {
            x > step || !keep(x) || in_gap(&gaps, x, z) || salvaged(lines.u(x))
        });
        h.deck(&lines, 5.0, Stuff::Rust, 2.6, |x, _| {
            !keep(x) || x.abs() > 62.0 || salvaged(lines.u(x))
        });
    };
    let mut fore = Hulk::default();
    let all = |_: f32| true;
    if whole {
        fore.hull(&lines, 1.8, painted(5.2, Stuff::Plate), skin);
        decks(&mut fore, &all);
    } else {
        fore.hull(&lines, 1.8, painted(5.2, Stuff::Rust), |u, y, z| {
            u < split(y) || skin(u, y, z)
        });
        decks(&mut fore, &|x| x > -45.0);
        fore.ribs(&lines, [50.0, 73.0], (1.6, 0.16), Stuff::Rust, |_, _| 12.0);
        fore.ribs(&lines, [-43.0, -12.0], (2.2, 0.18), Stuff::Rust, |x, z| {
            if z > 0.0 {
                8.0
            } else {
                2.0 + 3.0 * chance((x * 2.0 + 99.0) as usize)
            }
        });
    }
    for x in [48.0, step, 8.0, -9.0] {
        fore.bulkhead(&lines, x, if x > step { 0.2 } else { lower }, Stuff::Rust);
    }
    fore.ports(&lines, 7.0, [-8.0, 46.0], 2.4);
    fore.ports(&lines, 9.4, [24.0, 46.0], 2.4);
    karlsruhe_foredeck(&mut fore, &lines, deck, whole);

    let mut aft = Hulk::default();
    if !whole {
        aft.hull(&lines, 1.8, painted(5.2, Stuff::Rust), |u, y, z| {
            u > split(y) - 0.01 || skin(u, y, z)
        });
        decks(&mut aft, &|x| x < -47.0);
    }
    let stern = if whole { &mut fore } else { &mut aft };
    karlsruhe_stern(stern, deck);

    // The upper works: they stand while she is whole and lie on the bed beside her later.
    let tower = |h: &mut Hulk| {
        h.drum(Stuff::Plate, Vec3::ZERO, Vec3::Y * 3.0, 1.7);
        h.drum(Stuff::Plate, Vec3::Y * 3.0, Vec3::Y * 3.3, 1.9);
    };
    let mut conning = Hulk::default();
    tower(&mut conning);
    let mut h = Hulk::default();
    let over = Quat::from_rotation_x(1.4);
    let lay = |p: Vec3| over * p + Vec3::new(0.0, 6.2, -4.6);
    if whole {
        set(
            &mut fore,
            &conning,
            Vec3::new(37.0, lines.depth, 0.0),
            Quat::IDENTITY,
        );
        karlsruhe_upper_works(&mut fore, &lines, deck);
        h.add(&fore, lay);
        return h;
    }
    h.add(&fore, lay);
    let turned = Quat::from_rotation_y(0.12) * Quat::from_rotation_x(1.62);
    let from = Vec3::new(-48.0, 0.0, 0.0);
    h.add(&aft, |p| turned * (p - from) + Vec3::new(-50.5, 6.6, -3.6));
    // On the bed under the overhang of her decks (they look to +z).
    let flat = |yaw: f32| Quat::from_rotation_y(yaw) * Quat::from_rotation_z(-1.5);
    set(&mut h, &conning, Vec3::new(35.0, 1.6, 9.0), flat(0.5));
    let mut planking = Hulk::default();
    planking.block(
        Stuff::Planks,
        Vec3::ZERO,
        Vec3::new(9.0, 0.14, 4.6),
        Quat::IDENTITY,
    );
    let sheet = Quat::from_euler(EulerRot::YXZ, 0.3, 0.35, 0.04);
    set(&mut h, &planking, Vec3::new(45.0, 1.1, 8.6), sheet);
    for (from, to) in [
        (Vec3::new(38.0, 0.5, 6.0), Vec3::new(50.0, 0.7, 19.0)),
        (Vec3::new(-24.0, 0.5, 7.0), Vec3::new(-8.0, 0.6, 18.0)),
    ] {
        h.spar(Stuff::Rust, from, to, 0.3);
    }
    let binnacle = Vec3::new(40.5, 0.4, 11.5);
    h.drum(Stuff::Bronze, binnacle, binnacle + Vec3::Y * 1.1, 0.28);
    // The funnels, crushed flat.
    for (x, yaw) in [(12.0, 0.3), (-1.0, -0.4)] {
        let way = Quat::from_rotation_y(yaw) * Vec3::Z * 3.6;
        let at = Vec3::new(x, 0.7, 9.5);
        h.tube(Stuff::Rust, at - way, at + way, Vec2::new(2.2, 0.7));
    }
    let mut fallen = Hulk::default();
    shielded_gun(&mut fallen, Vec3::ZERO, 0.0);
    set(
        &mut h,
        &fallen,
        Vec3::new(-55.0, 1.6, 8.0),
        Quat::from_euler(EulerRot::YXZ, 2.6, 1.5, 0.2),
    );
    // The boilers and the turbines' rings in the hole the salvors blew.
    for k in 0..4 {
        let at = Vec3::new(-14.0 - 5.6 * k as f32, 2.4, about(k + 30, 1.4));
        let way = Quat::from_rotation_y(about(k + 40, 0.5)) * Vec3::Z * 1.9;
        h.drum(Stuff::Rust, at - way, at + way, 1.5);
        h.drum(
            Stuff::Rust,
            at - 0.9 * way + Vec3::new(1.2, 1.9, 0.0),
            at + 0.9 * way + Vec3::new(1.2, 1.9, 0.0),
            0.5,
        );
    }
    for k in 0..5 {
        let at = Vec3::new(-39.0 + 1.6 * k as f32, 1.0, 2.0 + about(k + 50, 2.0));
        let lean = Vec3::new(1.0, 0.5 + about(k + 60, 0.5), about(k + 70, 0.6)).normalize();
        h.tube(Stuff::Bronze, at, at + lean * 0.3, Vec2::splat(1.2));
    }
    wreckage(
        &mut h,
        Vec3::new(-27.0, 0.2, 2.0),
        Vec2::new(16.0, 9.0),
        60,
        3_100,
    );
    wreckage(
        &mut h,
        Vec3::new(20.0, 0.2, 10.0),
        Vec2::new(28.0, 5.0),
        34,
        3_900,
    );
    // The rudder has dropped from its post.
    h.block(
        Stuff::Boot,
        Vec3::new(-73.0, 0.5, 5.0),
        Vec3::new(2.4, 0.3, 4.2),
        Quat::from_rotation_y(0.5),
    );
    h
}

/// A girder of four chords with its braces, `wide` metres across at its foot.
fn lattice(h: &mut Hulk, a: Vec3, b: Vec3, wide: f32, bays: usize) {
    let along = (b - a).normalize();
    let side = along.cross(Vec3::Y).normalize();
    let up = side.cross(along);
    let corner = |k: usize, c: usize| {
        let t = k as f32 / bays as f32;
        let half = 0.5 * wide * (1.0 - 0.6 * t);
        let [s, u] = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]][c % 4];
        a.lerp(b, t) + (side * s + up * u) * half
    };
    for k in 0..bays {
        for c in 0..4 {
            h.spar(Stuff::Rust, corner(k, c), corner(k + 1, c), 0.11);
            h.spar(Stuff::Rust, corner(k, c), corner(k + 1, c + 1), 0.06);
        }
    }
}

/// A pair of three-inch guns on one mounting, looking `yaw` from the bow.
fn twin_mount(h: &mut Hulk, foot: Vec3, yaw: f32) {
    let turn = Quat::from_rotation_y(yaw);
    h.drum(Stuff::Rust, foot, foot + Vec3::Y * 0.8, 1.3);
    let body = foot + Vec3::Y * 1.4;
    h.block(Stuff::Rust, body, Vec3::new(1.8, 1.2, 1.9), turn);
    for z in [-0.42, 0.42] {
        let at = body + turn * Vec3::new(0.5, 0.2, z);
        barrel(h, at, turn * Vec3::new(1.0, 0.35, 0.0), 3.9, 0.15);
    }
}

/// The dock landing ship of 1956, sunk for divers: a bridge forward, two cranes, and a dock for
/// landing craft open to the sea astern.
pub fn spiegel_grove(_: State) -> Hulk {
    let lines = Lines {
        length: 166.0,
        beam: 25.6,
        depth: 12.4,
        full: [2.5, 20.0],
        sheer: [2.8, 0.0],
        rake: [7.0, 0.0],
        counter: 0.3,
        bilge: 0.38,
    };
    let mut h = Hulk::default();
    let (stern, front) = (-78.6, 8.0);
    let (floor, wall) = (3.8, 7.3);
    // Holes were cut in her sides for the divers, and to let the sea in.
    let doors = [-60.0, -38.0, -16.0, 14.0, 34.0, 52.0];
    h.hull(&lines, 2.2, painted(5.6, Stuff::Plate), |u, y, _| {
        let x = lines.length / 2.0 * u;
        let door = doors.iter().any(|d| (x - d).abs() < 1.2) && (7.0..9.2).contains(&y);
        x < stern || door
    });
    let hatches: [Gap; 3] = [
        [54.0, 0.0, 2.2, 1.8],
        [48.6, -5.0, 1.2, 1.0],
        [48.6, 5.0, 1.2, 1.0],
    ];
    h.deck(&lines, 0.1, Stuff::Rust, 2.3, |x, z| {
        x < stern || (x < front && z.abs() < wall) || in_gap(&hatches, x, z)
    });
    coaming(&mut h, &lines, 0.1, hatches[0], 0);
    for down in [3.2, 6.2] {
        h.deck(&lines, down, Stuff::Rust, 3.4, |x, z| {
            x < stern || (x < front && z.abs() < wall + 1.7) || x > 66.0 || in_gap(&hatches, x, z)
        });
    }
    // The dock: its floor and its two walls.
    let long = front - stern;
    h.block(
        Stuff::Rust,
        Vec3::new(stern + long / 2.0, floor - 0.15, 0.0),
        Vec3::new(long, 0.3, 2.0 * wall),
        Quat::IDENTITY,
    );
    for z in [-wall, wall] {
        h.solid(Stuff::Plate, |b| {
            b.sheet(4, 40, |t, up| {
                let y = floor + (lines.depth - 0.1 - floor) * up;
                Vec3::new(stern + long * t, y, z)
            });
        });
        for k in 0..17 {
            let foot = Vec3::new(stern + 2.5 + 5.0 * k as f32, floor, 0.98 * z);
            h.spar(Stuff::Rust, foot, foot + Vec3::Y * 8.0, 0.16);
        }
        // The ends of the wing walls, either side of the gate.
        let end = lines.side(lines.u(stern), 10.0).y;
        let middle = Vec3::new(stern, 0.5 * (floor + lines.depth), 0.5 * (z.abs() + end));
        h.block(
            Stuff::Plate,
            middle * Vec3::new(1.0, 1.0, z.signum()),
            Vec3::new(0.2, lines.depth - floor, end - wall),
            Quat::IDENTITY,
        );
    }
    h.bulkhead(&lines, stern, lines.depth - floor, Stuff::Plate);
    for x in [front, 30.0, 46.0, 62.0] {
        h.bulkhead(&lines, x, 0.2, Stuff::Rust);
    }
    // The gate lies open, down to the sand.
    let fallen = Quat::from_rotation_z(0.28);
    h.block(
        Stuff::Plate,
        Vec3::new(stern - 5.0, floor - 1.7, 0.0),
        Vec3::new(10.0, 0.6, 2.0 * wall - 0.4),
        fallen,
    );
    // What is left of the platform for helicopters over the dock.
    let y = lines.depth + 1.6;
    h.block(
        Stuff::Plate,
        Vec3::new(-33.0, y, 0.0),
        Vec3::new(9.0, 0.25, 21.0),
        Quat::IDENTITY,
    );
    for x in [-37.0, -33.0, -29.0] {
        h.block(
            Stuff::Rust,
            Vec3::new(x, y - 0.5, 0.0),
            Vec3::new(0.3, 0.8, 21.0),
            Quat::IDENTITY,
        );
        for z in [-9.6, 9.6] {
            let foot = Vec3::new(x, lines.depth - 0.1, z);
            h.spar(Stuff::Rust, foot, Vec3::new(x, y, z), 0.18);
        }
    }

    // The bridge, deck over deck.
    let deck = lines.depth - 0.1;
    for ([x0, x1, half], [from, to]) in [
        ([10.0, 46.0, 10.4], [0.0, 2.9]),
        ([14.0, 42.0, 8.6], [2.9, 5.6]),
        ([25.0, 40.0, 7.4], [5.6, 8.2]),
        ([31.0, 38.6, 4.6], [8.2, 10.6]),
        ([10.6, 14.6, 3.4], [2.9, 8.0]),
    ] {
        h.house(
            Stuff::White,
            Vec3::new(x0, deck + from, -half),
            Vec3::new(x1, deck + to, half),
            true,
        );
    }
    let rail = |y: f32, [x0, x1]: [f32; 2], half: f32| {
        [
            [x0, -half],
            [x1, -half],
            [x1, half],
            [x0, half],
            [x0, -half],
        ]
        .map(|[x, z]| Vec3::new(x, y, z))
    };
    h.rail(Stuff::Rust, &rail(deck + 2.9, [10.2, 45.8], 10.2));
    h.rail(Stuff::Rust, &rail(deck + 5.6, [14.2, 41.8], 8.4));
    // Her two stacks stand apart: the forward one to starboard, the after one to port.
    for (x, y, z, high) in [(20.0, 5.6, 4.6, 4.8), (-12.0, 0.0, -9.9, 7.4)] {
        let foot = Vec3::new(x, deck + y, z);
        let top = foot + Vec3::new(-0.6, high, 0.0);
        h.tube(Stuff::Plate, foot, top, Vec2::new(2.6, 1.7));
    }
    // The stump of the mast.
    for [x, z] in [[27.0, 0.0], [24.6, -1.6], [24.6, 1.6]] {
        let foot = Vec3::new(x, deck + 5.6, z);
        h.spar(
            Stuff::Rust,
            foot,
            Vec3::new(26.0, deck + 11.4, 0.3 * z),
            0.2,
        );
    }
    for (x, y, z, yaw) in [
        (43.6, 2.9, 8.2, -0.5),
        (43.6, 2.9, -8.2, 0.5),
        (39.2, 5.6, -7.6, 0.8),
        (55.0, 1.1, 0.0, 0.1),
        (-50.0, 0.0, 10.0, -1.7),
        (-50.0, 0.0, -10.0, 1.7),
    ] {
        twin_mount(
            &mut h,
            Vec3::new(x + 4.0 * f32::from(z == 0.0), deck + y, z),
            yaw,
        );
    }
    // The cranes for her boats, one to a side, their booms over the dock.
    for z in [-1.0, 1.0] {
        let foot = Vec3::new(-1.0, deck, 10.0 * z);
        h.drum(Stuff::Rust, foot, foot + Vec3::Y * 3.2, 1.6);
        let cab = foot + Vec3::Y * 3.2;
        h.house(
            Stuff::White,
            cab + Vec3::new(-1.8, 0.0, -1.7),
            cab + Vec3::new(2.4, 2.6, 1.7),
            true,
        );
        let heel = cab + Vec3::new(-1.6, 0.8, 0.0);
        let head = Vec3::new(-24.0, deck + 9.0, 6.0 * z);
        lattice(&mut h, heel, head, 1.7, 11);
        let post = cab + Vec3::Y * 2.6;
        let top = post + Vec3::new(0.6, 3.6, 0.0);
        h.spar(Stuff::Rust, post + Vec3::Z * 1.2, top, 0.18);
        h.spar(Stuff::Rust, post - Vec3::Z * 1.2, top, 0.18);
        h.spar(Stuff::Rust, top, head, 0.05);
    }
    // The foredeck: two capstans and reels, bollards along the sides.
    for z in [-2.4, 2.4] {
        let at = Vec3::new(65.0, lines.top(lines.u(65.0)) - 0.1, z);
        h.drum(Stuff::Rust, at, at + Vec3::Y * 1.3, 0.85);
        h.drum(Stuff::Rust, at + Vec3::Y * 1.3, at + Vec3::Y * 1.6, 1.05);
    }
    winch(&mut h, Vec3::new(49.0, deck + 0.5, 0.0));
    for x in [-70.0, -55.0, -20.0, 50.0, 58.0] {
        for z in [-1.0, 1.0] {
            let half = lines.half_deck(x) - 1.0;
            let y = lines.top(lines.u(x)) - 0.1;
            bollards(&mut h, Vec3::new(x, y, z * half));
        }
    }
    h.bulwark_rail(&lines, Stuff::Rust, [-76.0, 78.0]);
    // Her anchors were laid out before her to hold her there.
    for z in [-1.0, 1.0] {
        let hawse = Vec3::new(75.0, 12.4, 2.6 * z);
        let ring = Vec3::new(99.0, 0.6, 9.0 * z);
        let links = 26;
        let at = |k: usize| {
            let t = k as f32 / links as f32;
            // It hangs steep from the bow and then lies along the sand.
            let y = 0.62 + (hawse.y - 0.62) * (1.0 - 1.9 * t).max(0.0).powf(1.6);
            hawse.lerp(ring, t).with_y(y)
        };
        for k in 0..links {
            h.spar(Stuff::Crust, at(k), at(k + 1), 0.11);
        }
        h.anchor(Stuff::Crust, ring, Vec3::new(1.0, -0.06, 0.2 * z), 3.8);
    }
    for z in [-4.6, 4.6] {
        h.spar(
            Stuff::Rust,
            Vec3::new(-52.0, 2.6, 0.9 * z),
            Vec3::new(-68.0, 2.4, z),
            0.35,
        );
        h.screw(Stuff::Bronze, Vec3::new(-69.0, 2.4, z), 2.0, 4);
        h.block(
            Stuff::Boot,
            Vec3::new(-73.0, 2.4, z),
            Vec3::new(2.6, 3.6, 0.4),
            Quat::IDENTITY,
        );
    }
    h
}
