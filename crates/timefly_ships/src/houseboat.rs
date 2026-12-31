//! The kettuvallams of Kerala's backwaters ([`super::craft`]): long hulls of planks sewn with coir
//! and blackened with oil, under roofs of bamboo mats. The older carried rice, pushed along with
//! poles; today's have bedrooms and a motor.

use crate::prelude::*;
use timefly_core::maritime::Hull;
use timefly_geom::oval;

use super::craft::{Craft, FLOOR_M, Limb, Lines, PolerAt, Yard};
use super::crew::Dress;
use super::pose::KitHeights;
use super::townboat::vault;
use timefly_core::deep_time::CalendarYear;
use timefly_people::figure::Clothes;
use timefly_people::{Folk, Hat, Headgear, Skins};

/// The kinds of boat here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    RiceBarge,
    Houseboat,
}

/// The kind of `type_id`; `None` for a type that isn't here.
pub fn kind(type_id: &str) -> Option<Kind> {
    Some(match type_id {
        "rice-barge" => Kind::RiceBarge,
        "kettuvallam" => Kind::Houseboat,
        _ => return None,
    })
}

const OILED: [u8; 3] = [40, 32, 28];
const COIR: [u8; 3] = [146, 112, 70];
const THATCH: [u8; 3] = [186, 150, 92];
const PALE_THATCH: [u8; 3] = [214, 184, 124];
const SHADE: [u8; 3] = [98, 74, 46];
const PLANK: [u8; 3] = [132, 96, 62];
const SACK: [u8; 3] = [186, 164, 122];
const CURTAIN: [u8; 3] = [222, 212, 190];
const DARK: [u8; 3] = [34, 30, 28];

/// The boat of `type_id` with this hull; `None` for another type.
pub fn craft(type_id: &str, hull: &Hull) -> Option<Craft> {
    let kind = kind(type_id)?;
    let l = Lines {
        half_length_m: hull.length_m as f32 / 2.0,
        half_beam_m: hull.beam_m as f32 / 2.0,
        draft_m: hull.draft_m as f32,
        side_m: 0.7,
        rise_m: [0.9, 1.35],
        rise_power: 4.0,
        rocker_m: [hull.draft_m as f32 * 1.3, hull.draft_m as f32 * 1.6],
        fullness: 3.4,
        floor: 0.68,
        lopsided_m: 0.0,
        square: [0.0; 2],
    };
    let mut yard = Yard::default();
    l.skin(yard.gloss.of(OILED));
    // The seams of its planks, sewn with coir.
    for up in [0.45, 0.66, 0.86] {
        l.band(yard.matte.of(COIR), [up, up + 0.018], 0.008);
    }
    l.rail(yard.gloss.of(PLANK), -1.0, 1.0, 0.09, 0.06);
    Some(match kind {
        Kind::RiceBarge => rice_barge(yard, l),
        Kind::Houseboat => houseboat(yard, l),
    })
}

fn boatman() -> Dress {
    Dress {
        clothes: Clothes {
            belt: CURTAIN,
            sleeves: 0.35,
            legs: 0.6,
            ..Clothes::new([168, 118, 88], CURTAIN, [96, 66, 44])
        },
        worn: Headgear::new(Hat::Turban, [196, 62, 48]),
        folk: Folk {
            skin: Skins::of([45, 95]),
            ..Folk::everyone(CalendarYear::PRESENT).women(0.1)
        },
    }
}

/// An open hold of sacks and paddy, a hood of mats over its after end, and someone with a pole at
/// each end.
fn rice_barge(mut yard: Yard, l: Lines) -> Craft {
    l.well(yard.matte.of(PLANK), -0.7, 0.7);
    l.deck(yard.matte.of(PLANK), 0.7, 1.0, 0.0);
    l.deck(yard.matte.of(PLANK), -1.0, -0.7, 0.0);
    vault(
        &mut yard,
        &l,
        [-0.64, 0.02],
        1.5,
        [THATCH, PALE_THATCH, SHADE],
    );
    let hold = l.half_m(0.35) - 0.3;
    oval(
        yard.matte.of([206, 170, 84]),
        Vec3::new(l.x(0.42), FLOOR_M + 0.2, 0.0),
        Vec3::new(0.17 * l.half_length_m, 0.62, hold),
    );
    for k in 0..8 {
        let (row, side) = (k / 2, if k % 2 == 0 { -1.0 } else { 1.0 });
        oval(
            yard.matte.of(SACK),
            Vec3::new(
                l.x(0.1 + 0.045 * row as f32),
                FLOOR_M + 0.25 + 0.12 * (row % 2) as f32,
                side * 0.5 * hold,
            ),
            Vec3::new(0.27, 0.26, 0.5 * hold),
        );
    }
    let at = |u: f32, side: f32| PolerAt {
        feet: Vec3::new(l.x(u), l.sheer_m(u) - 0.02, side * 0.55 * l.half_m(u)),
        side,
    };
    let crew: Vec<Limb> = [at(-0.8, -1.0), at(0.78, 1.0)]
        .iter()
        .flat_map(|p| p.limbs(&boatman(), PALE_THATCH))
        .collect();
    let heights = KitHeights {
        deck_m: l.side_m + 1.5,
        top_m: l.sheer_m(0.78) + 1.85,
        top_x_m: l.x(0.78),
    };
    yard.launch(&l, OILED, heights, crew)
}

/// Bedrooms under one long vault of thatch, a lower one over the galley, and an open sitting deck
/// ahead with cane chairs.
fn houseboat(mut yard: Yard, l: Lines) -> Craft {
    l.deck(yard.gloss.of(PLANK), -1.0, 1.0, 0.0);
    const HOUSE: [f32; 2] = [-0.52, 0.3];
    const HIGH_M: f32 = 2.75;
    let mats = [THATCH, PALE_THATCH, SHADE];
    vault(&mut yard, &l, HOUSE, HIGH_M, mats);
    vault(&mut yard, &l, [-0.78, -0.5], 2.1, mats);
    vault(&mut yard, &l, [0.28, 0.66], 2.45, mats);
    // The walls that close the rooms off fore and aft.
    for u in [HOUSE[0] + 0.02, HOUSE[1] - 0.02] {
        yard.matte.of(PALE_THATCH).cuboid(
            Vec3::new(l.x(u), l.side_m + 1.05, 0.0),
            Vec3::new(0.06, 2.1, 1.7 * l.half_m(u)),
            Quat::IDENTITY,
        );
        yard.gloss.of(DARK).cuboid(
            Vec3::new(l.x(u), l.side_m + 0.95, 0.0),
            Vec3::new(0.08, 1.8, 0.8),
            Quat::IDENTITY,
        );
    }
    // Windows with eyebrows of thatch, cream curtains half drawn.
    let rooms = 6;
    for k in 0..rooms {
        let u = HOUSE[0] + (HOUSE[1] - HOUSE[0]) * (k as f32 + 0.5) / rooms as f32;
        for side in [-1.0f32, 1.0] {
            let at = Vec3::new(l.x(u), l.sheer_m(u) + 1.02, side * (l.half_m(u) - 0.02));
            let mut pane = |colour: [u8; 3], from: Vec3, size: Vec3, tilt: f32| {
                yard.matte.of(colour).cuboid(
                    at + from * Vec3::new(1.0, 1.0, side),
                    size,
                    Quat::from_rotation_x(side * tilt),
                );
            };
            pane(DARK, Vec3::ZERO, Vec3::new(1.05, 0.95, 0.12), 0.16);
            pane(
                CURTAIN,
                Vec3::new(-0.3, 0.0, 0.02),
                Vec3::new(0.34, 0.9, 0.12),
                0.16,
            );
            pane(
                PALE_THATCH,
                Vec3::new(0.0, 0.6, 0.02),
                Vec3::new(1.4, 0.06, 0.32),
                0.6,
            );
        }
    }
    let front = l.side_m;
    for (x, z) in [(0.4, -0.7), (0.4, 0.7), (0.52, -0.6), (0.52, 0.6)] {
        let at = Vec3::new(l.x(x), front, z);
        let cane = yard.matte.of(COIR);
        cane.cuboid(
            at + Vec3::Y * 0.24,
            Vec3::new(0.6, 0.46, 0.6),
            Quat::IDENTITY,
        );
        cane.cuboid(
            at + Vec3::new(-0.3, 0.6, 0.0),
            Vec3::new(0.08, 0.6, 0.6),
            Quat::IDENTITY,
        );
    }
    yard.gloss.of(PLANK).cuboid(
        Vec3::new(l.x(0.46), front + 0.3, 0.0),
        Vec3::new(0.9, 0.5, 0.5),
        Quat::IDENTITY,
    );
    // The wheel, up in the bows.
    let post = Vec3::new(l.x(0.7), l.sheer_m(0.7), 0.0);
    yard.gloss
        .of(PLANK)
        .prism(post, post + Vec3::Y * 0.95, 0.05);
    yard.gloss.of(DARK).cuboid(
        post + Vec3::new(-0.05, 0.95, 0.0),
        Vec3::new(0.05, 0.6, 0.6),
        Quat::from_rotation_x(std::f32::consts::FRAC_PI_4),
    );
    let heights = KitHeights {
        deck_m: l.side_m + 2.1,
        top_m: l.side_m + HIGH_M,
        top_x_m: l.x(-0.1),
    };
    yard.launch(&l, OILED, heights, Vec::new())
}
