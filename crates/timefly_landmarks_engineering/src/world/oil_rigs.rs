//! Bespoke iconic historical oil & gas landmarks (`data/landmarks/landmarks.json`, ranks 2076–2085).
//!
//! Uses `timefly_landmarks_kit::oil_rigs` shared primitives for derricks, pumpjacks, jackets,
//! concrete gravity-base shafts, semi-submersible hulls, helipads, cranes, and flares.

use std::f32::consts::TAU;

use super::Site;
use crate::oil_rig_kit as kit;
use crate::parts::{block, lathe, prism, round_colliders, wire};
use crate::prelude::*;
use timefly_landmarks_kit::models::{Lod, Model};

/// Returns `Some(model)` when `id` is one of the 10 bespoke oil & gas landmarks.
pub(super) fn build(s: &mut Site, id: &str) -> bool {
    let lod = s.0.lod;
    let phase = s.0.phase;
    let m = &mut s.0.m;
    match id {
        "drake-well" => drake_well(m, phase, lod),
        "spindletop" => spindletop(m, phase, lod),
        "summerland-oil-field" => summerland(m, phase, lod),
        "bibi-heybat" => bibi_heybat(m, phase, lod),
        "neft-dashlari" => neft_dashlari(m, phase, lod),
        "ship-shoal-32" => ship_shoal_32(m, phase, lod),
        "ekofisk" => ekofisk(m, phase, lod),
        "troll-a" => troll_a(m, lod),
        "hibernia" => hibernia(m, lod),
        "thunder-horse" => thunder_horse(m, lod),
        _ => return false,
    }
    true
}

/// Drake Well (Titusville, PA, 1859): wooden engine house, tapered timber derrick, wooden vat.
fn drake_well(m: &mut Model, phase: Option<&str>, lod: Lod) {
    let h = if phase == Some("original") {
        11.5
    } else {
        14.0
    };
    kit::wooden_derrick(m, Vec2::new(-2.0, 0.0), 0.0, h, true, lod);
    // Wooden crude-oil storage tub / barrel tank.
    lathe(
        m.part(kit::TIMBER_DARK),
        Vec2::new(-9.0, 4.0),
        &[(1.8, 0.0), (1.8, 3.2), (1.4, 3.5)],
        if lod == Lod::Far { 6 } else { 12 },
        0.0,
    );
    if phase == Some("museum") && lod != Lod::Far {
        // Long museum gallery shed representing the Drake Well Museum pavilion.
        block(
            m.part(kit::OFFWHITE),
            Vec3::new(-20.0, 0.0, -14.0),
            Vec3::new(-2.0, 4.5, -6.5),
        );
        block(
            m.part(kit::STEEL_DARK),
            Vec3::new(-20.4, 4.5, -14.4),
            Vec3::new(-1.6, 5.2, -6.1),
        );
    }
    m.collide(Vec3::new(-9.0, 1.7, 4.0), Vec3::new(3.6, 3.5, 3.6));
}

/// Spindletop (Beaumont, TX, 1901): dense hilltop cluster of wooden derricks and boiler sheds.
fn spindletop(m: &mut Model, phase: Option<&str>, lod: Lod) {
    if phase == Some("monument") {
        // Granite obelisk commemorating the Lucas Gusher.
        lathe(
            m.part(kit::CONCRETE),
            Vec2::ZERO,
            &[(4.5, 0.0), (3.8, 2.0), (1.4, 17.5), (0.1, 18.8)],
            4,
            0.0,
        );
        kit::wooden_derrick(m, Vec2::new(14.0, -10.0), 0.0, 19.0, true, lod);
        return;
    }
    let count = if phase == Some("deep-boom") { 16 } else { 12 };
    let ring_r = if phase == Some("deep-boom") {
        26.0
    } else {
        20.0
    };
    kit::wooden_derrick(m, Vec2::ZERO, 0.0, 22.0, true, lod);
    for i in 0..count {
        let a = i as f32 * TAU / count as f32;
        let r = ring_r + ((i % 3) as f32 - 1.0) * 6.5;
        let p = Vec2::new(r * a.cos(), r * a.sin());
        let h = 16.0 + (i % 4) as f32 * 2.2;
        kit::wooden_derrick(m, p, 0.0, h, i % 4 == 0, lod);
    }
    if phase == Some("deep-boom") {
        kit::tank_battery(m, Vec2::new(-38.0, 0.0), 0.0, 3, lod);
    }
}

/// Summerland Oil Field (CA, 1896–1930): timber offshore piers lined with wooden derricks.
fn summerland(m: &mut Model, phase: Option<&str>, lod: Lod) {
    let piers = if phase == Some("early") { 3 } else { 5 };
    let spacing = 22.0;
    let start_z = -0.5 * (piers - 1) as f32 * spacing;
    for i in 0..piers {
        let z = start_z + i as f32 * spacing;
        let len = 85.0 + (i % 2) as f32 * 28.0;
        kit::offshore_pier(m, Vec2::new(0.0, z), 4.8, len, 4, lod);
    }
}

/// Bibi-Heybat (Baku, Azerbaijan, 1871+): dense Caspian derrick forest transitioning to pumpjacks.
fn bibi_heybat(m: &mut Model, phase: Option<&str>, lod: Lod) {
    if phase == Some("pumpjacks") {
        for gx in [-26.0, 0.0, 26.0] {
            for gz in [-18.0, 18.0] {
                kit::pumpjack_base(m, Vec2::new(gx, gz), 0.0, false, lod);
                kit::pumpjack_beam_static(m, Vec2::new(gx, gz), 0.0, 0.2 * (gx + gz).sin(), lod);
            }
        }
        kit::tank_battery(m, Vec2::new(-42.0, 0.0), 0.0, 4, lod);
        kit::land_rig(m, Vec2::new(38.0, 0.0), 0.0, 2, true, lod);
        return;
    }
    let cols = 4;
    let rows = 3;
    for ix in 0..cols {
        for iz in 0..rows {
            let p = Vec2::new(
                (ix as f32 - 1.5) * 19.0 + (iz % 2) as f32 * 4.5,
                (iz as f32 - 1.0) * 18.0,
            );
            kit::wooden_derrick(
                m,
                p,
                0.0,
                18.0 + ((ix + iz) % 3) as f32 * 2.5,
                (ix + iz) % 3 == 0,
                lod,
            );
        }
    }
    kit::tank_battery(m, Vec2::new(-46.0, 0.0), 0.0, 3, lod);
}

/// Neft Dashlari (Oil Rocks, Caspian Sea, 1949+): steel trestle-road city on pilings.
fn neft_dashlari(m: &mut Model, phase: Option<&str>, lod: Lod) {
    let deck_y = 6.5;
    // Main spine trestle running along X, founded to SEA_FOOTING_Y.
    let spine_len = if phase == Some("early") { 110.0 } else { 200.0 };
    trestle_deck(
        m,
        Vec2::new(-spine_len * 0.5, 0.0),
        Vec2::new(spine_len * 0.5, 0.0),
        9.0,
        deck_y,
        lod,
    );
    // Cross branches.
    trestle_deck(
        m,
        Vec2::new(-32.0, -56.0),
        Vec2::new(-32.0, 56.0),
        7.0,
        deck_y,
        lod,
    );
    if phase != Some("early") {
        trestle_deck(
            m,
            Vec2::new(42.0, -68.0),
            Vec2::new(42.0, 68.0),
            7.0,
            deck_y,
            lod,
        );
        // Multi-storey worker housing blocks on central platform.
        block(
            m.part(kit::CONCRETE),
            Vec3::new(-46.0, deck_y - 0.5, -24.0),
            Vec3::new(-18.0, deck_y + 0.5, 24.0),
        );
        for off_z in [-14.0, 10.0] {
            block(
                m.part(kit::OFFWHITE),
                Vec3::new(-42.0, deck_y + 0.5, off_z - 5.5),
                Vec3::new(-22.0, deck_y + 12.5, off_z + 5.5),
            );
            block(
                m.part(kit::DERRICK_RED),
                Vec3::new(-42.4, deck_y + 12.5, off_z - 5.9),
                Vec3::new(-21.6, deck_y + 13.4, off_z + 5.9),
            );
        }
        kit::tank_battery(m, Vec2::new(72.0, 0.0), deck_y + 0.5, 3, lod);
    }
    // Drilling derricks on outlying pads.
    for at in [
        Vec2::new(-32.0, -48.0),
        Vec2::new(-32.0, 48.0),
        Vec2::new(42.0, -58.0),
        Vec2::new(42.0, 58.0),
        Vec2::new(86.0, 0.0),
    ] {
        if phase == Some("early") && at.x > 0.0 {
            continue;
        }
        kit::offshore_jacket(m, at, 1, at.x > 60.0, 7, lod);
    }
}

fn trestle_deck(m: &mut Model, a: Vec2, b: Vec2, width: f32, y: f32, lod: Lod) {
    let dir = (b - a).normalize_or(Vec2::X);
    let side = Vec2::new(-dir.y, dir.x) * (width * 0.5);
    let pts = [a - side, b - side, b + side, a + side];
    prism(m.part(kit::DECK_GREY), &pts, y - 0.8, y + 0.5, true);
    let piles = m.part(kit::JACKET_RUST);
    let len = a.distance(b);
    let step = if lod == Lod::Far { 28.0 } else { 14.0 };
    let mut d = 0.0;
    while d <= len {
        let p = a.lerp(b, d / len);
        for s in [-0.8, 0.8] {
            let c = p + side * s;
            wire(
                piles,
                Vec3::new(c.x, kit::SEA_FOOTING_Y, c.y),
                Vec3::new(c.x, y - 0.6, c.y),
                0.42,
            );
        }
        d += step;
    }
    let mid = a.lerp(b, 0.5);
    let size = if (b.x - a.x).abs() >= (b.y - a.y).abs() {
        Vec3::new(len, 1.4, width)
    } else {
        Vec3::new(width, 1.4, len)
    };
    m.collide(Vec3::new(mid.x, y, mid.y), size);
}

/// Kerr-McGee Ship Shoal 32 (Gulf of Mexico, 1947): small piling platform + moored LST tender barge.
fn ship_shoal_32(m: &mut Model, _phase: Option<&str>, lod: Lod) {
    kit::offshore_jacket(m, Vec2::new(-10.0, 0.0), 1, false, 16, lod);
    // Moored WWII LST drilling tender barge alongside.
    let bx = 26.0;
    block(
        m.part(kit::BARGE_HULL),
        Vec3::new(bx - 16.0, -4.0, -8.5),
        Vec3::new(bx + 16.0, 3.2, 8.5),
    );
    block(
        m.part(kit::OFFWHITE),
        Vec3::new(bx + 4.0, 3.2, -6.5),
        Vec3::new(bx + 14.0, 9.2, 6.5),
    );
    // Catwalk gangway connecting barge to platform.
    block(
        m.part(kit::STEEL_GREY),
        Vec3::new(-1.0, 12.2, -1.6),
        Vec3::new(11.0, 13.4, 1.6),
    );
    m.collide(Vec3::new(bx, 2.0, 0.0), Vec3::new(32.0, 8.0, 17.0));
}

/// Ekofisk Complex (North Sea, 1971+): perforated tank + 1989 barrier wall + linked jackets.
fn ekofisk(m: &mut Model, phase: Option<&str>, lod: Lod) {
    let sides = match lod {
        Lod::Full => 24,
        Lod::Mid => 14,
        Lod::Far => 8,
    };
    if phase == Some("early") {
        kit::offshore_jacket(m, Vec2::new(-22.0, 0.0), 2, false, 11, lod);
        kit::offshore_jacket(m, Vec2::new(26.0, 0.0), 2, true, 12, lod);
        trestle_deck(
            m,
            Vec2::new(-10.0, 0.0),
            Vec2::new(14.0, 0.0),
            4.0,
            18.0,
            lod,
        );
        return;
    }
    // Central Ekofisk concrete storage tank.
    let tank_r = if phase == Some("barrier") { 53.0 } else { 44.0 };
    lathe(
        m.part(kit::CONCRETE),
        Vec2::ZERO,
        &[
            (tank_r, kit::SEA_FOOTING_Y),
            (tank_r, 12.0),
            (tank_r * 0.94, 22.0),
        ],
        sides,
        0.0,
    );
    if phase == Some("barrier") {
        // Raised concrete protective wall added in 1989 against seabed subsidence.
        lathe(
            m.part(kit::CONCRETE_DARK),
            Vec2::ZERO,
            &[(tank_r + 2.5, kit::SEA_FOOTING_Y), (tank_r + 2.5, 25.0)],
            sides,
            0.0,
        );
    }
    kit::topsides_deck(
        m,
        Vec2::ZERO,
        kit::Topsides {
            deck_y: 26.0,
            half_x: 32.0,
            half_z: 26.0,
            derrick_h: 34.0,
            flare: false,
            seed: 21,
        },
        lod,
    );
    // Bridge-linked satellite jacket platforms and flare tripod.
    kit::offshore_jacket(m, Vec2::new(82.0, 0.0), 2, false, 22, lod);
    trestle_deck(
        m,
        Vec2::new(32.0, 0.0),
        Vec2::new(66.0, 0.0),
        4.2,
        24.0,
        lod,
    );
    kit::offshore_jacket(m, Vec2::new(-84.0, 16.0), 2, true, 23, lod);
    trestle_deck(
        m,
        Vec2::new(-32.0, 8.0),
        Vec2::new(-68.0, 14.0),
        4.2,
        24.0,
        lod,
    );
    round_colliders(m, Vec2::ZERO, &[(tank_r, -10.0), (tank_r, 25.0)]);
}

/// Troll A (North Sea, 1995): monumental 4-shaft Condeep concrete GBS.
fn troll_a(m: &mut Model, lod: Lod) {
    let sides = match lod {
        Lod::Full => 20,
        Lod::Mid => 12,
        Lod::Far => 8,
    };
    let deck_y = 38.0;
    lathe(
        m.part(kit::CONCRETE_DARK),
        Vec2::ZERO,
        &[(52.0, kit::SEA_FOOTING_Y), (48.0, -16.0)],
        sides,
        0.0,
    );
    for (sx, sz) in [(-18.0, -14.0), (18.0, -14.0), (18.0, 14.0), (-18.0, 14.0)] {
        let c = Vec2::new(sx, sz);
        let profile = [(11.5, -20.0), (9.0, 0.0), (7.2, deck_y - 3.0)];
        lathe(m.part(kit::CONCRETE), c, &profile, sides, 0.0);
        round_colliders(m, c, &profile);
    }
    kit::topsides_deck(
        m,
        Vec2::ZERO,
        kit::Topsides {
            deck_y,
            half_x: 50.0,
            half_z: 36.0,
            derrick_h: 52.0,
            flare: true,
            seed: 95,
        },
        lod,
    );
}

/// Hibernia (Grand Banks, 1997): distinctive 16-tooth serrated concrete ice-wall GBS.
fn hibernia(m: &mut Model, lod: Lod) {
    let deck_y = 30.0;
    let teeth = 16;
    let mut ring = Vec::with_capacity(teeth * 2);
    for i in 0..(teeth * 2) {
        let a = i as f32 * TAU / (teeth * 2) as f32;
        let r = if i % 2 == 0 { 54.0 } else { 42.0 };
        ring.push(Vec2::new(r * a.cos(), r * a.sin()));
    }
    prism(m.part(kit::CONCRETE), &ring, kit::SEA_FOOTING_Y, 16.0, true);
    let sides = if lod == Lod::Far { 6 } else { 12 };
    for (sx, sz) in [(-16.0, -12.0), (16.0, -12.0), (16.0, 12.0), (-16.0, 12.0)] {
        lathe(
            m.part(kit::CONCRETE_DARK),
            Vec2::new(sx, sz),
            &[(7.5, 14.0), (6.5, deck_y - 3.0)],
            sides,
            0.0,
        );
    }
    kit::topsides_deck(
        m,
        Vec2::ZERO,
        kit::Topsides {
            deck_y,
            half_x: 44.0,
            half_z: 32.0,
            derrick_h: 44.0,
            flare: true,
            seed: 97,
        },
        lod,
    );
    // Second drilling derrick characteristic of Hibernia.
    kit::lattice_derrick(
        m,
        Vec2::new(-4.0, 14.0),
        deck_y + 6.5,
        42.0,
        [4.6, 1.1],
        kit::STEEL_GREY,
        lod,
    );
    round_colliders(m, Vec2::ZERO, &[(48.0, kit::SEA_FOOTING_Y), (48.0, 16.0)]);
}

/// Thunder Horse PDQ (Gulf of Mexico, 2005): world's largest semi-submersible platform.
fn thunder_horse(m: &mut Model, lod: Lod) {
    kit::offshore_floating(m, Vec2::ZERO, 3, true, 2005, lod);
    // Secondary derrick & enlarged topsides block distinguishing the PDQ hull.
    kit::lattice_derrick(
        m,
        Vec2::new(-8.0, 12.0),
        32.0,
        44.0,
        [4.8, 1.2],
        kit::DERRICK_RED,
        lod,
    );
}
