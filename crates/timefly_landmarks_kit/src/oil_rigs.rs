//! Shared procedural builders for onshore and offshore oil & gas rigs.
//!
//! Pure geometry with no ECS dependencies. Reused by both generic rigs
//! (`timefly_landmarks::oil_rigs`) and bespoke iconic oil landmarks
//! (`timefly_landmarks_engineering::world::oil_rigs`).

use std::f32::consts::TAU;

use crate::RIVER_FOOTING_M;
use crate::models::{Finish, Lod, Model};
use crate::parts::{block, lathe, prism, round_colliders, unit, wire};
use crate::prelude::*;

pub type Colour = [u8; 3];

pub const TIMBER: Colour = [118, 86, 56];
pub const TIMBER_DARK: Colour = [76, 54, 36];
pub const STEEL_GREY: Colour = [112, 118, 126];
pub const STEEL_DARK: Colour = [58, 62, 68];
pub const JACKET_RUST: Colour = [96, 78, 68];
pub const CONCRETE: Colour = [152, 150, 144];
pub const CONCRETE_DARK: Colour = [108, 108, 104];
pub const OFFWHITE: Colour = [214, 212, 204];
pub const DECK_GREY: Colour = [82, 86, 92];
pub const DERRICK_RED: Colour = [174, 52, 42];
pub const SAFETY_YELLOW: Colour = [214, 172, 48];
pub const QUARTERS_BLUE: Colour = [56, 94, 134];
pub const HELIPAD_GREEN: Colour = [64, 104, 72];
pub const TANK_TAN: Colour = [176, 168, 148];
pub const TANK_GREY: Colour = [164, 168, 172];
pub const GRAVEL: Colour = [132, 126, 114];
pub const FLARE_ORANGE: Colour = [255, 138, 36];
pub const FLARE_CORE: Colour = [255, 224, 112];
pub const BARGE_HULL: Colour = [72, 76, 84];

/// Pivot height (m above pad base) of the standard pumpjack walking beam.
pub const PUMPJACK_PIVOT_Y: f32 = 4.2;

/// Ground clearance depth (m below sea level) so underwater nymph dives never see severed legs.
pub const SEA_FOOTING_Y: f32 = -RIVER_FOOTING_M;

fn corner_xz(cx: f32, cz: f32, half: f32) -> [Vec2; 4] {
    [
        Vec2::new(cx - half, cz - half),
        Vec2::new(cx + half, cz - half),
        Vec2::new(cx + half, cz + half),
        Vec2::new(cx - half, cz + half),
    ]
}

/// A four-legged tapered lattice tower (wooden derrick, steel drilling mast, or flare tower).
/// `halves` is `[base_half, top_half]` (m).
pub fn lattice_derrick(
    m: &mut Model,
    at: Vec2,
    base_y: f32,
    height_m: f32,
    halves: [f32; 2],
    colour: Colour,
    lod: Lod,
) {
    let [base_half, top_half] = halves;
    let bays: usize = match lod {
        Lod::Full => (height_m / 4.2).round().clamp(3.0, 9.0) as usize,
        Lod::Mid => (height_m / 8.0).round().clamp(2.0, 5.0) as usize,
        Lod::Far => 1,
    };
    let bar_r = match lod {
        Lod::Full => (base_half * 0.048).clamp(0.11, 0.28),
        Lod::Mid => (base_half * 0.085).clamp(0.18, 0.42),
        Lod::Far => (base_half * 0.20).clamp(0.32, 0.72),
    };
    let ring = |t: f32| {
        let half = base_half + (top_half - base_half) * t;
        let y = base_y + height_m * t;
        corner_xz(at.x, at.y, half).map(|p| Vec3::new(p.x, y, p.y))
    };
    if lod == Lod::Far {
        let b = m.part(colour);
        let lo = ring(0.0);
        let hi = ring(1.0);
        for i in 0..4 {
            wire(b, lo[i], hi[i], bar_r);
            wire(b, hi[i], hi[(i + 1) % 4], bar_r * 0.8);
        }
        block(
            b,
            Vec3::new(at.x - top_half, base_y + height_m - 0.8, at.y - top_half),
            Vec3::new(at.x + top_half, base_y + height_m + 0.8, at.y + top_half),
        );
        let mid_half = 0.5 * (base_half + top_half);
        m.collide(
            Vec3::new(at.x, base_y + height_m * 0.5, at.y),
            Vec3::new(mid_half * 2.0, height_m, mid_half * 2.0),
        );
        return;
    }
    let b = m.part(colour);
    for bay in 0..bays {
        let lo = ring(bay as f32 / bays as f32);
        let hi = ring((bay + 1) as f32 / bays as f32);
        for i in 0..4 {
            let j = (i + 1) % 4;
            wire(b, lo[i], hi[i], bar_r);
            wire(b, hi[i], hi[j], bar_r * 0.68);
            if lod == Lod::Full {
                wire(b, lo[i], hi[j], bar_r * 0.50);
                wire(b, lo[j], hi[i], bar_r * 0.50);
            } else {
                wire(b, lo[i], hi[j], bar_r * 0.56);
            }
        }
    }
    // Crown block cap.
    block(
        b,
        Vec3::new(
            at.x - top_half * 1.15,
            base_y + height_m,
            at.y - top_half * 1.15,
        ),
        Vec3::new(
            at.x + top_half * 1.15,
            base_y + height_m + 1.2,
            at.y + top_half * 1.15,
        ),
    );
    let mid_half = 0.5 * (base_half + top_half);
    m.collide(
        Vec3::new(at.x, base_y + height_m * 0.5, at.y),
        Vec3::new(mid_half * 2.0, height_m, mid_half * 2.0),
    );
}

/// An historic wooden cable-tool derrick with optional engine house and beltway.
pub fn wooden_derrick(
    m: &mut Model,
    at: Vec2,
    base_y: f32,
    height_m: f32,
    with_engine_house: bool,
    lod: Lod,
) {
    let base_half = (height_m * 0.145).clamp(2.2, 4.4);
    let top_half = (base_half * 0.24).max(0.55);
    // Timber floor deck (clears GROUND_TOP_M on padded onshore sites).
    let deck_top = base_y + 0.62;
    block(
        m.part(TIMBER_DARK),
        Vec3::new(at.x - base_half - 0.8, base_y - 0.5, at.y - base_half - 0.8),
        Vec3::new(at.x + base_half + 0.8, deck_top, at.y + base_half + 0.8),
    );
    lattice_derrick(
        m,
        at,
        deck_top,
        height_m,
        [base_half, top_half],
        TIMBER,
        lod,
    );
    if with_engine_house && lod != Lod::Far {
        let hx0 = at.x + base_half + 0.5;
        let hx1 = hx0 + 5.8;
        let hz = base_half * 0.9;
        let shed = m.part(TIMBER_DARK);
        block(
            shed,
            Vec3::new(hx0, base_y - 0.2, at.y - hz),
            Vec3::new(hx1, base_y + 3.2, at.y + hz),
        );
        let roof = m.part(STEEL_DARK);
        block(
            roof,
            Vec3::new(hx0 - 0.25, base_y + 3.2, at.y - hz - 0.25),
            Vec3::new(hx1 + 0.25, base_y + 3.65, at.y + hz + 0.25),
        );
        // Steam exhaust stack.
        lathe(
            m.part(STEEL_DARK),
            Vec2::new(hx1 - 1.1, at.y + hz - 0.9),
            &[(0.22, base_y + 3.6), (0.18, base_y + 7.2)],
            6,
            0.0,
        );
        m.collide(
            Vec3::new(0.5 * (hx0 + hx1), base_y + 1.7, at.y),
            Vec3::new(hx1 - hx0, 3.6, hz * 2.0),
        );
    }
}

/// Static base of a nodding pumpjack (gravel pad, Samson post, gearbox, wellhead, optional tanks).
pub fn pumpjack_base(m: &mut Model, at: Vec2, base_y: f32, with_tanks: bool, lod: Lod) {
    // Gravel pad (clears GROUND_TOP_M on padded onshore sites).
    let pad_x = if with_tanks { 9.5 } else { 6.2 };
    let pad_top = base_y + 0.60;
    block(
        m.part(GRAVEL),
        Vec3::new(at.x - pad_x, base_y - 0.4, at.y - 5.2),
        Vec3::new(at.x + pad_x, pad_top, at.y + 5.2),
    );
    // Concrete plinth under frame.
    block(
        m.part(CONCRETE),
        Vec3::new(at.x - 4.0, pad_top, at.y - 1.2),
        Vec3::new(at.x + 3.4, pad_top + 0.5, at.y + 1.2),
    );
    // Samson post A-frame rising to pivot at (at.x, base_y + PUMPJACK_PIVOT_Y, at.y).
    let steel = m.part(STEEL_DARK);
    let top_l = Vec3::new(at.x, base_y + PUMPJACK_PIVOT_Y, at.y - 0.45);
    let top_r = Vec3::new(at.x, base_y + PUMPJACK_PIVOT_Y, at.y + 0.45);
    for (fx, fz, top) in [
        (-1.1, -0.9, top_l),
        (1.1, -0.9, top_l),
        (-1.1, 0.9, top_r),
        (1.1, 0.9, top_r),
    ] {
        wire(
            steel,
            Vec3::new(at.x + fx, base_y + 0.65, at.y + fz),
            top,
            0.14,
        );
    }
    wire(steel, top_l, top_r, 0.16);
    // Gearbox + counterweight crank drum.
    block(
        m.part(SAFETY_YELLOW),
        Vec3::new(at.x - 3.3, base_y + 0.65, at.y - 0.85),
        Vec3::new(at.x - 1.7, base_y + 2.35, at.y + 0.85),
    );
    if lod != Lod::Far {
        let drum = m.part(STEEL_GREY);
        block(
            drum,
            Vec3::new(at.x - 2.9, base_y + 1.1, at.y - 1.2),
            Vec3::new(at.x - 2.1, base_y + 2.2, at.y - 0.85),
        );
        block(
            drum,
            Vec3::new(at.x - 2.9, base_y + 1.1, at.y + 0.85),
            Vec3::new(at.x - 2.1, base_y + 2.2, at.y + 1.2),
        );
    }
    // Wellhead Christmas tree at front.
    lathe(
        m.part(DERRICK_RED),
        Vec2::new(at.x + 3.0, at.y),
        &[(0.24, base_y + 0.65), (0.20, base_y + 2.0)],
        6,
        0.0,
    );
    if with_tanks {
        tank_battery(m, at + Vec2::new(-7.0, 0.0), base_y + 0.60, 2, lod);
    }
    m.collide(
        Vec3::new(at.x, base_y + 2.4, at.y),
        Vec3::new(7.5, 4.8, 2.8),
    );
}

/// Animated walking beam and curved horsehead pivoted around local origin `(0, 0, 0)`.
/// The shell translates it to `(0, PUMPJACK_PIVOT_Y, 0)` and pitches it around `Z`.
pub fn pumpjack_beam(lod: Lod) -> Model {
    let mut m = Model::default();
    let beam = m.part(STEEL_GREY);
    // Main walking beam.
    block(
        beam,
        Vec3::new(-3.2, -0.26, -0.24),
        Vec3::new(3.0, 0.28, 0.24),
    );
    // Horsehead arc at +x end.
    let head = m.part(SAFETY_YELLOW);
    block(
        head,
        Vec3::new(2.7, -1.15, -0.30),
        Vec3::new(3.55, 0.85, 0.30),
    );
    if lod != Lod::Far {
        block(
            head,
            Vec3::new(3.25, -1.45, -0.26),
            Vec3::new(3.65, 0.45, 0.26),
        );
        let rod = m.part(STEEL_DARK);
        wire(
            rod,
            Vec3::new(-2.7, -0.26, -0.45),
            Vec3::new(-2.7, -2.4, -0.45),
            0.06,
        );
        wire(
            rod,
            Vec3::new(-2.7, -0.26, 0.45),
            Vec3::new(-2.7, -2.4, 0.45),
            0.06,
        );
    }
    m
}

/// Appends a static pumpjack beam pitched by `pitch_rad` (used for `Lod::Far` and batched tiles).
pub fn pumpjack_beam_static(m: &mut Model, at: Vec2, base_y: f32, pitch_rad: f32, lod: Lod) {
    let (sin, cos) = pitch_rad.sin_cos();
    let pivot = Vec3::new(at.x, base_y + PUMPJACK_PIVOT_Y, at.y);
    m.extend_tipped(pumpjack_beam(lod), |p| {
        Vec3::new(
            pivot.x + p.x * cos - p.y * sin,
            pivot.y + p.x * sin + p.y * cos,
            pivot.z + p.z,
        )
    });
}

/// Cylindrical steel crude-oil storage tanks lined up along Z.
pub fn tank_battery(m: &mut Model, at: Vec2, base_y: f32, count: usize, lod: Lod) {
    let sides = match lod {
        Lod::Full => 14,
        Lod::Mid => 8,
        Lod::Far => 6,
    };
    let r = 2.0;
    let h = 5.4;
    let spacing = 4.6;
    let start_z = -0.5 * (count.saturating_sub(1) as f32) * spacing;
    for i in 0..count {
        let c = Vec2::new(at.x, at.y + start_z + i as f32 * spacing);
        let profile = [(r, base_y), (r, base_y + h), (r * 0.2, base_y + h + 0.5)];
        let colour = if i % 2 == 0 { TANK_TAN } else { TANK_GREY };
        lathe(m.part(colour), c, &profile, sides, 0.0);
        round_colliders(m, c, &[(r, base_y), (r, base_y + h)]);
    }
}

/// An emissive gas flare cone at `tip` tilted along `dir`.
pub fn flare_flame(m: &mut Model, tip: Vec3, scale: f32, lod: Lod) {
    let prev = m.set_finish(Finish::Flare);
    let h = 3.2 * scale;
    let r = 0.85 * scale;
    let sides = if lod == Lod::Far { 5 } else { 8 };
    lathe(
        m.part(FLARE_ORANGE),
        tip.xz(),
        &[(r * 0.35, tip.y), (r, tip.y + h * 0.32), (0.08, tip.y + h)],
        sides,
        0.0,
    );
    if lod != Lod::Far {
        lathe(
            m.part(FLARE_CORE),
            tip.xz(),
            &[
                (r * 0.2, tip.y + 0.1),
                (r * 0.45, tip.y + h * 0.28),
                (0.04, tip.y + h * 0.7),
            ],
            6,
            0.0,
        );
    }
    m.set_finish(prev);
}

/// A modern steel land drilling rig with substructure, mud tanks, pipe rack, and optional flare.
pub fn land_rig(m: &mut Model, at: Vec2, base_y: f32, size: u8, flare: bool, lod: Lod) {
    let mast_h = match size {
        1 => 26.0,
        2 => 34.0,
        _ => 42.0,
    };
    block(
        m.part(GRAVEL),
        Vec3::new(at.x - 18.0, base_y - 0.5, at.y - 13.0),
        Vec3::new(at.x + 18.0, base_y + 0.60, at.y + 13.0),
    );
    // Steel substructure deck.
    block(
        m.part(STEEL_DARK),
        Vec3::new(at.x - 5.2, base_y + 0.2, at.y - 4.4),
        Vec3::new(at.x + 5.2, base_y + 4.0, at.y + 4.4),
    );
    let mast_colour = if size >= 3 { DERRICK_RED } else { STEEL_GREY };
    lattice_derrick(m, at, base_y + 4.0, mast_h, [3.6, 1.0], mast_colour, lod);
    // Generator & mud tank skids.
    block(
        m.part(QUARTERS_BLUE),
        Vec3::new(at.x - 14.5, base_y + 0.2, at.y - 3.6),
        Vec3::new(at.x - 6.8, base_y + 3.4, at.y + 3.6),
    );
    block(
        m.part(SAFETY_YELLOW),
        Vec3::new(at.x + 7.2, base_y + 0.2, at.y - 7.5),
        Vec3::new(at.x + 15.0, base_y + 2.8, at.y - 2.0),
    );
    if flare {
        let base = Vec3::new(at.x - 14.5, base_y + 0.2, at.y + 8.5);
        let tip = Vec3::new(at.x - 14.5, base_y + 12.0, at.y + 8.5);
        wire(m.part(STEEL_DARK), base, tip, 0.24);
        flare_flame(m, tip, 0.9, lod);
    }
    m.collide(
        Vec3::new(at.x - 10.5, base_y + 1.8, at.y),
        Vec3::new(8.0, 3.6, 7.5),
    );
}

/// An octagonal green helipad cantilevered from a deck corner, with a painted yellow H ring.
pub fn helipad(m: &mut Model, centre: Vec3, radius_m: f32, lod: Lod) {
    let deck_h = 0.7;
    let pts: Vec<Vec2> = (0..8)
        .map(|i| {
            let a = (i as f32 + 0.5) * TAU / 8.0;
            Vec2::new(centre.x + radius_m * a.cos(), centre.z + radius_m * a.sin())
        })
        .collect();
    prism(
        m.part(HELIPAD_GREEN),
        &pts,
        centre.y - deck_h,
        centre.y,
        true,
    );
    if lod != Lod::Far {
        let yellow = m.part(SAFETY_YELLOW);
        let ring_r = radius_m * 0.72;
        for i in 0..8 {
            let a0 = i as f32 * TAU / 8.0;
            let a1 = (i + 1) as f32 * TAU / 8.0;
            wire(
                yellow,
                Vec3::new(
                    centre.x + ring_r * a0.cos(),
                    centre.y + 0.08,
                    centre.z + ring_r * a0.sin(),
                ),
                Vec3::new(
                    centre.x + ring_r * a1.cos(),
                    centre.y + 0.08,
                    centre.z + ring_r * a1.sin(),
                ),
                0.24,
            );
        }
        // Letter H.
        let s = radius_m * 0.32;
        block(
            yellow,
            Vec3::new(centre.x - s, centre.y + 0.03, centre.z - s),
            Vec3::new(centre.x - s * 0.55, centre.y + 0.14, centre.z + s),
        );
        block(
            yellow,
            Vec3::new(centre.x + s * 0.55, centre.y + 0.03, centre.z - s),
            Vec3::new(centre.x + s, centre.y + 0.14, centre.z + s),
        );
        block(
            yellow,
            Vec3::new(centre.x - s * 0.6, centre.y + 0.03, centre.z - s * 0.18),
            Vec3::new(centre.x + s * 0.6, centre.y + 0.14, centre.z + s * 0.18),
        );
    }
}

/// An angled offshore lattice flare boom extending outboard from `root` to `tip`.
pub fn flare_boom(m: &mut Model, root: Vec3, tip: Vec3, scale: f32, lod: Lod) {
    let steel = m.part(STEEL_GREY);
    if lod == Lod::Far {
        wire(steel, root, tip, 0.45 * scale);
    } else {
        let dir = (tip - root).normalize();
        let side = dir.cross(Vec3::Y).normalize_or(Vec3::Z) * (1.1 * scale);
        wire(steel, root + side, tip, 0.22 * scale);
        wire(steel, root - side, tip, 0.22 * scale);
        wire(steel, root + Vec3::Y * (1.8 * scale), tip, 0.22 * scale);
        let segs = if lod == Lod::Full { 6 } else { 3 };
        for i in 1..segs {
            let t = i as f32 / segs as f32;
            let p = root.lerp(tip, t);
            let s = side * (1.0 - t * 0.7);
            wire(steel, p + s, p - s, 0.12 * scale);
            wire(
                steel,
                p + s,
                p + Vec3::Y * (1.8 * scale * (1.0 - t * 0.7)),
                0.12 * scale,
            );
            wire(
                steel,
                p - s,
                p + Vec3::Y * (1.8 * scale * (1.0 - t * 0.7)),
                0.12 * scale,
            );
        }
    }
    flare_flame(m, tip, scale, lod);
}

/// An offshore pedestal lattice crane mounted at `base`.
pub fn deck_crane(m: &mut Model, base: Vec3, boom_dir: Vec2, length_m: f32, lod: Lod) {
    let top = base + Vec3::Y * 4.5;
    lathe(
        m.part(SAFETY_YELLOW),
        base.xz(),
        &[(1.1, base.y), (0.9, top.y)],
        8,
        0.0,
    );
    block(
        m.part(SAFETY_YELLOW),
        top + Vec3::new(-1.4, 0.0, -1.2),
        top + Vec3::new(1.4, 2.4, 1.2),
    );
    let d = boom_dir.normalize_or(Vec2::X);
    let tip = top + Vec3::new(d.x * length_m, length_m * 0.62, d.y * length_m);
    wire(
        m.part(SAFETY_YELLOW),
        top + Vec3::Y * 1.4,
        tip,
        if lod == Lod::Far { 0.42 } else { 0.26 },
    );
}

/// Dimensions and options for an offshore platform's topsides deck.
#[derive(Clone, Copy, Debug)]
pub struct Topsides {
    pub deck_y: f32,
    pub half_x: f32,
    pub half_z: f32,
    pub derrick_h: f32,
    pub flare: bool,
    pub seed: u32,
}

/// Common multi-tier topsides deck (cellar + main deck, quarters block, helipad, crane, derrick, flare).
pub fn topsides_deck(m: &mut Model, at: Vec2, spec: Topsides, lod: Lod) {
    let Topsides {
        deck_y,
        half_x,
        half_z,
        derrick_h,
        flare,
        seed,
    } = spec;
    // Cellar deck & main deck.
    block(
        m.part(STEEL_DARK),
        Vec3::new(at.x - half_x * 0.92, deck_y - 3.2, at.y - half_z * 0.92),
        Vec3::new(at.x + half_x * 0.92, deck_y, at.y + half_z * 0.92),
    );
    block(
        m.part(DECK_GREY),
        Vec3::new(at.x - half_x, deck_y, at.y - half_z),
        Vec3::new(at.x + half_x, deck_y + 1.4, at.y + half_z),
    );
    // Process modules.
    let mod_h = 5.2 + (unit(seed, 1) * 2.5);
    block(
        m.part(STEEL_GREY),
        Vec3::new(at.x - half_x * 0.15, deck_y + 1.4, at.y - half_z * 0.72),
        Vec3::new(
            at.x + half_x * 0.68,
            deck_y + 1.4 + mod_h,
            at.y + half_z * 0.58,
        ),
    );
    // Living quarters module at -x end.
    let q_top = deck_y + 1.4 + (7.5 + 3.0 * unit(seed, 2)).min(half_z * 0.72);
    block(
        m.part(OFFWHITE),
        Vec3::new(at.x - half_x * 0.88, deck_y + 1.4, at.y - half_z * 0.76),
        Vec3::new(at.x - half_x * 0.30, q_top, at.y + half_z * 0.76),
    );
    if lod != Lod::Far {
        block(
            m.part(QUARTERS_BLUE),
            Vec3::new(at.x - half_x * 0.89, q_top - 1.6, at.y - half_z * 0.77),
            Vec3::new(at.x - half_x * 0.29, q_top - 0.6, at.y + half_z * 0.77),
        );
    }
    // Drilling derrick.
    let derrick_colour = if seed.is_multiple_of(3) {
        STEEL_GREY
    } else {
        DERRICK_RED
    };
    lattice_derrick(
        m,
        at + Vec2::new(half_x * 0.28, 0.0),
        deck_y + 1.4 + mod_h,
        derrick_h,
        [(half_z * 0.22).clamp(3.0, 5.2), 1.1],
        derrick_colour,
        lod,
    );
    // Cantilevered helipad.
    let heli_r = (half_z * 0.36).clamp(6.0, 10.5);
    helipad(
        m,
        Vec3::new(
            at.x - half_x - heli_r * 0.52,
            deck_y + 5.2,
            at.y - half_z * 0.35,
        ),
        heli_r,
        lod,
    );
    // Pedestal crane.
    deck_crane(
        m,
        Vec3::new(at.x + half_x * 0.70, deck_y + 1.4, at.y + half_z * 0.72),
        Vec2::new(0.6, 0.8),
        (half_x * 0.95).clamp(14.0, 28.0),
        lod,
    );
    if flare {
        let root = Vec3::new(at.x + half_x * 0.82, deck_y + 1.6, at.y - half_z * 0.75);
        let tip = root + Vec3::new(half_x * 1.15, 22.0, -half_z * 0.65);
        flare_boom(m, root, tip, (half_x / 20.0).clamp(0.8, 1.5), lod);
    }
    m.collide(
        Vec3::new(at.x, deck_y + 4.5, at.y),
        Vec3::new(half_x * 2.0, 11.0, half_z * 2.0),
    );
}

/// An offshore steel jacket / jack-up platform grounded down to `SEA_FOOTING_Y` (-60 m).
pub fn offshore_jacket(m: &mut Model, at: Vec2, size: u8, flare: bool, seed: u32, lod: Lod) {
    let (half_x, half_z, deck_y, derrick_h, leg_r) = match size {
        1 => (10.0, 9.0, 13.5, 16.0, 0.75),
        2 => (18.0, 14.0, 17.5, 26.0, 1.05),
        _ => (27.0, 20.0, 22.0, 36.0, 1.35),
    };
    let foot_spread = 1.28;
    let lo_pts = corner_xz(at.x, at.y, half_x * foot_spread);
    let hi_pts = [
        Vec2::new(at.x - half_x * 0.86, at.y - half_z * 0.86),
        Vec2::new(at.x + half_x * 0.86, at.y - half_z * 0.86),
        Vec2::new(at.x + half_x * 0.86, at.y + half_z * 0.86),
        Vec2::new(at.x - half_x * 0.86, at.y + half_z * 0.86),
    ];
    let jacket = m.part(JACKET_RUST);
    let bays: usize = match lod {
        Lod::Full => 5,
        Lod::Mid => 3,
        Lod::Far => 1,
    };
    for i in 0..4 {
        let a = Vec3::new(lo_pts[i].x, SEA_FOOTING_Y, lo_pts[i].y);
        let b = Vec3::new(hi_pts[i].x, deck_y - 3.0, hi_pts[i].y);
        wire(jacket, a, b, leg_r);
    }
    if lod != Lod::Far {
        for bay in 0..bays {
            let t0 = bay as f32 / bays as f32;
            let t1 = (bay + 1) as f32 / bays as f32;
            let ring = |t: f32| {
                let y = SEA_FOOTING_Y + (deck_y - 3.0 - SEA_FOOTING_Y) * t;
                [0, 1, 2, 3].map(|i| {
                    Vec3::new(
                        lo_pts[i].x + (hi_pts[i].x - lo_pts[i].x) * t,
                        y,
                        lo_pts[i].y + (hi_pts[i].y - lo_pts[i].y) * t,
                    )
                })
            };
            let lo = ring(t0);
            let hi = ring(t1);
            for i in 0..4 {
                let j = (i + 1) % 4;
                wire(jacket, hi[i], hi[j], leg_r * 0.45);
                wire(jacket, lo[i], hi[j], leg_r * 0.36);
            }
        }
    }
    topsides_deck(
        m,
        at,
        Topsides {
            deck_y,
            half_x,
            half_z,
            derrick_h,
            flare,
            seed,
        },
        lod,
    );
}

/// A massive concrete gravity-base structure (GBS) with submerged caisson and tall shafts.
pub fn offshore_gbs(m: &mut Model, at: Vec2, size: u8, flare: bool, seed: u32, lod: Lod) {
    let (half_x, half_z, deck_y, shaft_r, shafts) = match size {
        1 => (24.0, 18.0, 24.0, 5.2, 1),
        2 => (32.0, 24.0, 28.0, 5.8, 3),
        _ => (40.0, 29.0, 32.0, 6.8, 4),
    };
    let sides = match lod {
        Lod::Full => 16,
        Lod::Mid => 10,
        Lod::Far => 6,
    };
    // Submerged concrete storage caisson base.
    lathe(
        m.part(CONCRETE_DARK),
        at,
        &[(half_x * 0.92, SEA_FOOTING_Y), (half_x * 0.85, -18.0)],
        sides,
        0.0,
    );
    let offsets: Vec<Vec2> = match shafts {
        1 => vec![Vec2::ZERO],
        3 => vec![
            Vec2::new(-10.0, -8.0),
            Vec2::new(10.0, -8.0),
            Vec2::new(0.0, 10.0),
        ],
        _ => vec![
            Vec2::new(-13.0, -10.0),
            Vec2::new(13.0, -10.0),
            Vec2::new(13.0, 10.0),
            Vec2::new(-13.0, 10.0),
        ],
    };
    for off in offsets {
        let c = at + off;
        let profile = [
            (shaft_r * 1.25, -20.0),
            (shaft_r, 0.0),
            (shaft_r * 0.78, deck_y - 2.8),
        ];
        lathe(m.part(CONCRETE), c, &profile, sides, 0.0);
        round_colliders(m, c, &profile);
    }
    topsides_deck(
        m,
        at,
        Topsides {
            deck_y,
            half_x,
            half_z,
            derrick_h: 40.0,
            flare,
            seed,
        },
        lod,
    );
}

/// A deepwater semi-submersible platform with twin submerged pontoons and heavy stability columns.
pub fn offshore_floating(m: &mut Model, at: Vec2, size: u8, flare: bool, seed: u32, lod: Lod) {
    let (half_x, half_z, deck_y, col_r) = match size {
        1 => (26.0, 22.0, 18.0, 4.2),
        2 => (34.0, 28.0, 22.0, 5.2),
        _ => (44.0, 36.0, 26.0, 6.2),
    };
    // Twin submerged pontoons.
    let pontoon = m.part(DERRICK_RED);
    for side_z in [-half_z * 0.72, half_z * 0.72] {
        block(
            pontoon,
            Vec3::new(at.x - half_x * 1.08, -19.0, at.y + side_z - 5.2),
            Vec3::new(at.x + half_x * 1.08, -11.0, at.y + side_z + 5.2),
        );
    }
    // Mooring cables down to SEA_FOOTING_Y so underwater dives never show a floating stump.
    let sides = match lod {
        Lod::Full => 12,
        Lod::Mid => 8,
        Lod::Far => 6,
    };
    for (sx, sz) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let c = Vec2::new(at.x + sx * half_x * 0.72, at.y + sz * half_z * 0.72);
        let profile = [(col_r, -11.5), (col_r * 0.94, deck_y - 2.6)];
        lathe(m.part(STEEL_GREY), c, &profile, sides, 0.0);
        round_colliders(m, c, &profile);
        let cable_out = c + Vec2::new(sx * 16.0, sz * 16.0);
        wire(
            m.part(STEEL_DARK),
            Vec3::new(c.x, -19.0, c.y),
            Vec3::new(cable_out.x, SEA_FOOTING_Y, cable_out.y),
            0.35,
        );
    }
    topsides_deck(
        m,
        at,
        Topsides {
            deck_y,
            half_x,
            half_z,
            derrick_h: 42.0,
            flare,
            seed,
        },
        lod,
    );
}

/// A historic timber offshore pier lined with wooden derricks extending to `SEA_FOOTING_Y`.
pub fn offshore_pier(m: &mut Model, at: Vec2, deck_y: f32, length_m: f32, rigs: usize, lod: Lod) {
    let half_l = length_m * 0.5;
    let half_w = 5.5;
    block(
        m.part(TIMBER_DARK),
        Vec3::new(at.x - half_l, deck_y - 0.6, at.y - half_w),
        Vec3::new(at.x + half_l, deck_y + 0.4, at.y + half_w),
    );
    let piles = m.part(TIMBER_DARK);
    let step = (length_m / 6.0).max(9.0);
    let mut x = -half_l + 2.0;
    while x <= half_l - 1.5 {
        for z in [-half_w + 1.0, half_w - 1.0] {
            wire(
                piles,
                Vec3::new(at.x + x, SEA_FOOTING_Y, at.y + z),
                Vec3::new(at.x + x, deck_y - 0.4, at.y + z),
                0.38,
            );
        }
        x += step;
    }
    let count = rigs.max(1);
    for i in 0..count {
        let rx = if count == 1 {
            0.0
        } else {
            -half_l + 10.0 + (length_m - 20.0) * (i as f32 / (count - 1) as f32)
        };
        wooden_derrick(m, at + Vec2::new(rx, 0.0), deck_y + 0.4, 17.5, false, lod);
    }
    m.collide(
        Vec3::new(at.x, deck_y, at.y),
        Vec3::new(length_m, 1.4, half_w * 2.0),
    );
}
