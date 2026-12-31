//! Xochimilco's flat boats ([`super::craft`]), pushed along with a pole: the trajinera, a long table
//! with chairs under a painted roof, and the growers' plain canoe.

use crate::prelude::*;
use timefly_core::maritime::Hull;
use timefly_geom::{oval, taper};

use super::company::Berth;
use super::craft::{Craft, FLOOR_M, Lines, PolerAt, Yard};
use super::crew::Dress;
use super::pose::KitHeights;
use timefly_core::deep_time::CalendarYear;
use timefly_people::figure::Clothes;
use timefly_people::{Folk, Hat, Headgear, Skins};

/// The kinds of boat here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Trajinera,
    Canoe,
}

/// The kind of `type_id`; `None` for a type that isn't here.
pub fn kind(type_id: &str) -> Option<Kind> {
    Some(match type_id {
        "trajinera" => Kind::Trajinera,
        "chinampa-canoe" => Kind::Canoe,
        _ => return None,
    })
}

const BLUE: [u8; 3] = [30, 96, 176];
const YELLOW: [u8; 3] = [246, 196, 38];
const RED: [u8; 3] = [208, 40, 44];
const PINK: [u8; 3] = [232, 64, 142];
const LEAF: [u8; 3] = [46, 142, 74];
const WHITE: [u8; 3] = [240, 238, 230];
const WOOD: [u8; 3] = [150, 112, 72];
const WET_WOOD: [u8; 3] = [88, 70, 52];
const STRAW: [u8; 3] = [222, 200, 146];

/// The boat of `type_id` with this hull; `None` for another type.
pub fn craft(type_id: &str, hull: &Hull) -> Option<Craft> {
    let punt = Lines {
        half_length_m: hull.length_m as f32 / 2.0,
        half_beam_m: hull.beam_m as f32 / 2.0,
        draft_m: hull.draft_m as f32,
        side_m: 0.36,
        rise_m: [0.1, 0.16],
        rise_power: 3.0,
        rocker_m: [hull.draft_m as f32 * 0.9; 2],
        fullness: 6.0,
        floor: 0.88,
        lopsided_m: 0.0,
        square: [0.82, 0.74],
    };
    Some(match kind(type_id)? {
        Kind::Trajinera => trajinera(punt),
        Kind::Canoe => canoe(punt),
    })
}

fn dress() -> Dress {
    Dress {
        clothes: Clothes {
            belt: RED,
            sleeves: 0.5,
            ..Clothes::new(WHITE, [58, 62, 78], [30, 27, 26])
        },
        worn: Headgear::new(Hat::Wide(13), STRAW).banded([60, 44, 34]),
        folk: Folk {
            skin: Skins::of([20, 70]),
            ..Folk::everyone(CalendarYear::PRESENT).women(0.3)
        },
    }
}

/// Where the roof begins and ends, as stations, and how high its eaves are (m).
const ROOF: [f32; 2] = [-0.6, 0.72];
const EAVES_M: f32 = 2.05;

fn trajinera(l: Lines) -> Craft {
    let mut yard = Yard::default();
    l.skin(yard.gloss.of(BLUE));
    l.band(yard.gloss.of(YELLOW), [0.66, 0.8], 0.01);
    l.band(yard.gloss.of(RED), [0.86, 1.0], 0.012);
    l.well(yard.matte.of(WOOD), -0.64, 0.8);
    l.deck(yard.matte.of(WOOD), 0.8, 1.0, 0.0);
    l.deck(yard.matte.of(WOOD), -1.0, -0.64, 0.0);
    l.rail(yard.gloss.of(YELLOW), -1.0, 1.0, 0.07, 0.04);
    canopy(&mut yard, &l);
    arch(&mut yard, &l);
    furnish(&mut yard, &l);
    let feet = Vec3::new(l.x(-0.8), l.sheer_m(-0.8) - 0.02, -0.45 * l.half_beam_m);
    let heights = KitHeights {
        deck_m: EAVES_M,
        top_m: EAVES_M + ARCH_M,
        top_x_m: l.x(ROOF[1]),
    };
    let crew = PolerAt { feet, side: -1.0 }.limbs(&dress(), WOOD).into();
    yard.launch(&l, WET_WOOD, heights, crew)
}

/// The roof on its posts: striped above, white below, with a scalloped edge.
fn canopy(yard: &mut Yard, l: &Lines) {
    let half = l.half_beam_m - 0.06;
    let [from, to] = ROOF.map(|u| l.x(u));
    let camber = |side: f32| EAVES_M + 0.22 * (1.0 - side * side);
    let stripes = [RED, YELLOW, LEAF, YELLOW, PINK, YELLOW, BLUE, YELLOW, RED];
    let step = (to - from) / stripes.len() as f32;
    for (k, colour) in stripes.into_iter().enumerate() {
        let x = from + k as f32 * step;
        yard.matte.of(colour).sheet(6, 1, |s, t| {
            let side = 2.0 * t - 1.0;
            Vec3::new(x + step * s, camber(side) + 0.04, side * half)
        });
    }
    yard.matte.of(WHITE).sheet(6, 1, |s, t| {
        let side = 1.0 - 2.0 * t;
        Vec3::new(from + (to - from) * s, camber(side), side * half)
    });
    let posts = 5;
    for k in 0..posts {
        let x = from + 0.08 + (to - from - 0.16) * k as f32 / (posts - 1) as f32;
        for side in [-1.0, 1.0] {
            let foot = l.at(x / l.half_length_m, side, 1.0, 0.05);
            yard.gloss.of(YELLOW).prism(
                foot,
                Vec3::new(x, EAVES_M + 0.02, side * (half - 0.05)),
                0.035,
            );
        }
    }
    let scallops = 18;
    let wide = (to - from) / scallops as f32;
    for k in 0..scallops {
        let colour = [RED, YELLOW, PINK, LEAF][k % 4];
        for side in [-1.0, 1.0] {
            yard.matte.of(colour).cuboid(
                Vec3::new(from + (k as f32 + 0.5) * wide, EAVES_M - 0.05, side * half),
                Vec3::new(wide - 0.03, 0.2, 0.03),
                Quat::IDENTITY,
            );
        }
    }
}

/// How high (m) the arch at the front stands over the eaves.
const ARCH_M: f32 = 1.0;

/// The painted arch over the front of the roof, in rings of colour with flowers round it, and the
/// board that bears the boat's name.
fn arch(yard: &mut Yard, l: &Lines) {
    let x = l.x(ROOF[1]) + 0.05;
    let half = l.half_beam_m - 0.02;
    let rim = |t: f32, share: f32| {
        let turn = std::f32::consts::PI * t;
        Vec3::new(
            0.0,
            EAVES_M - 0.12 + (ARCH_M + 0.12) * share * turn.sin(),
            -half * share * turn.cos(),
        )
    };
    let rings = [
        (1.0, RED),
        (0.84, YELLOW),
        (0.66, BLUE),
        (0.48, PINK),
        (0.3, YELLOW),
    ];
    for (k, (share, colour)) in rings.into_iter().enumerate() {
        let inner = rings.get(k + 1).map_or(0.0, |r| r.0);
        for face in [1.0f32, -1.0] {
            yard.gloss.of(colour).sheet(16, 1, |s, t| {
                let t = if face > 0.0 { t } else { 1.0 - t };
                let p = rim(t, share + (inner - share) * s);
                Vec3::new(x + face * 0.025, p.y, p.z)
            });
        }
    }
    for k in 0..13 {
        let colour = [PINK, WHITE, LEAF, YELLOW][k % 4];
        let p = rim((k as f32 + 0.5) / 13.0, 0.95);
        let at = Vec3::new(x, p.y, p.z);
        let deep = Vec3::X * 0.07;
        taper(yard.matte.of(colour), at - deep, at + deep, 0.09, 0.05);
    }
    yard.gloss.of(WHITE).cuboid(
        Vec3::new(x + 0.035, EAVES_M + 0.02, 0.0),
        Vec3::new(0.03, 0.24, 1.5 * half),
        Quat::IDENTITY,
    );
    // Its letters, too small to read.
    for k in 0..6 {
        yard.gloss.of(RED).cuboid(
            Vec3::new(x + 0.052, EAVES_M + 0.02, (0.2 * k as f32 - 0.5) * half),
            Vec3::new(0.01, 0.13, 0.12 * half),
            Quat::IDENTITY,
        );
    }
}

/// The long table and the chairs down both sides of it.
fn furnish(yard: &mut Yard, l: &Lines) {
    let (from, to) = (l.x(-0.52), l.x(0.62));
    let middle = (from + to) / 2.0;
    yard.gloss.of(LEAF).cuboid(
        Vec3::new(middle, FLOOR_M + 0.7, 0.0),
        Vec3::new(to - from, 0.05, 0.62),
        Quat::IDENTITY,
    );
    for x in [from + 0.3, middle, to - 0.3] {
        yard.gloss.of(LEAF).cuboid(
            Vec3::new(x, FLOOR_M + 0.35, 0.0),
            Vec3::new(0.07, 0.7, 0.5),
            Quat::IDENTITY,
        );
    }
    yard.company.share = 0.5;
    let chairs = 9;
    for k in 0..chairs {
        let x = from + (k as f32 + 0.5) * (to - from) / chairs as f32;
        for side in [-1.0f32, 1.0] {
            let at = Vec3::new(x, FLOOR_M, side * 0.62);
            yard.company.berths.push(Berth {
                at: at + Vec3::Y * 0.43,
                // At the table.
                yaw: side * std::f32::consts::FRAC_PI_2,
                drop_m: 0.09 - 0.43,
            });
            let chair = yard.gloss.of([YELLOW, RED, BLUE][k % 3]);
            chair.cuboid(
                at + Vec3::Y * 0.22,
                Vec3::new(0.36, 0.42, 0.34),
                Quat::IDENTITY,
            );
            chair.cuboid(
                at + Vec3::new(0.0, 0.64, side * 0.17),
                Vec3::new(0.36, 0.5, 0.04),
                Quat::IDENTITY,
            );
        }
    }
}

/// A plain canoe with a load of flowers and greens for the market.
fn canoe(punt: Lines) -> Craft {
    let l = Lines {
        side_m: 0.28,
        fullness: 3.2,
        square: [0.5, 0.42],
        ..punt
    };
    let mut yard = Yard::default();
    l.skin(yard.matte.of(WET_WOOD));
    l.well(yard.matte.of(WOOD), -0.55, 0.78);
    l.deck(yard.matte.of(WOOD), 0.78, 1.0, 0.0);
    l.deck(yard.matte.of(WOOD), -1.0, -0.55, 0.0);
    l.rail(yard.matte.of(WET_WOOD), -1.0, 1.0, 0.05, 0.025);
    for k in 0..6 {
        let u = -0.4 + 0.2 * k as f32;
        let r = l.half_m(u) - 0.08;
        let at = Vec3::new(l.x(u), FLOOR_M + 0.14, 0.0);
        oval(yard.matte.of(LEAF), at, Vec3::new(0.42, 0.2, r));
        for side in [-0.5, 0.5] {
            oval(
                yard.matte.of([PINK, YELLOW, WHITE, RED][k % 4]),
                at + Vec3::new(0.04, 0.12, side * r),
                Vec3::new(0.3, 0.13, 0.45 * r),
            );
        }
    }
    let feet = Vec3::new(l.x(-0.74), l.sheer_m(-0.74) - 0.02, 0.0);
    let heights = KitHeights {
        deck_m: l.side_m,
        top_m: feet.y + 1.9,
        top_x_m: feet.x,
    };
    let crew = PolerAt { feet, side: -1.0 }.limbs(&dress(), WOOD).into();
    yard.launch(&l, WET_WOOD, heights, crew)
}
