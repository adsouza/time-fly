//! 3D exterior visual gag props for commercial streetfronts (barber poles, region/era pharmacy
//! signs, hanging bracket emblems, and pavement displays).

use std::collections::HashMap;

use bevy_math::{Quat, Vec3};
use timefly_core::settlement::city::shopfronts::{PharmacyEmblem, ShopEra, ShopProp, SignBadge};
use timefly_geom::Builder;

use super::turn;

const IRON: [u8; 3] = [44, 46, 50];
const CHROME: [u8; 3] = [196, 200, 206];
const BRASS: [u8; 3] = [212, 174, 68];
const WHITE: [u8; 3] = [244, 242, 238];
const RED: [u8; 3] = [196, 42, 42];
const BLUE: [u8; 3] = [42, 92, 176];
const GREEN: [u8; 3] = [42, 168, 76];
const YELLOW: [u8; 3] = [232, 198, 56];
const ORANGE: [u8; 3] = [214, 114, 42];
const WOOD: [u8; 3] = [118, 82, 50];
const DARK_WOOD: [u8; 3] = [78, 52, 34];
const BUN: [u8; 3] = [206, 154, 84];
const PATTY: [u8; 3] = [94, 58, 36];
const ICE: [u8; 3] = [184, 222, 238];
const SILVER: [u8; 3] = [172, 178, 184];
const PINK: [u8; 3] = [214, 96, 134];
const PURPLE: [u8; 3] = [132, 72, 158];
const BLACK: [u8; 3] = [24, 24, 28];
const TERRACOTTA: [u8; 3] = [182, 98, 66];
const LINEN: [u8; 3] = [214, 200, 174];
const OCHRE: [u8; 3] = [194, 146, 62];

struct Rig {
    at: Vec3,
    rot: Quat,
}

impl Rig {
    fn pt(&self, x: f32, y: f32, z: f32) -> Vec3 {
        self.at + self.rot * Vec3::new(x, y, z)
    }

    fn box_at(&self, out: &mut HashMap<[u8; 3], Builder>, c: [u8; 3], pos: Vec3, size: Vec3) {
        out.entry(c)
            .or_default()
            .cuboid(self.pt(pos.x, pos.y, pos.z), size, self.rot);
    }

    fn rod(&self, out: &mut HashMap<[u8; 3], Builder>, c: [u8; 3], a: Vec3, b: Vec3, r: f32) {
        out.entry(c)
            .or_default()
            .prism(self.pt(a.x, a.y, a.z), self.pt(b.x, b.y, b.z), r);
    }

    fn bracket(&self, out: &mut HashMap<[u8; 3], Builder>, y: f32, z: f32) {
        self.rod(
            out,
            IRON,
            Vec3::new(0.0, y, z),
            Vec3::new(0.72, y, z),
            0.025,
        );
        self.rod(
            out,
            IRON,
            Vec3::new(0.0, y + 0.22, z),
            Vec3::new(0.42, y, z),
            0.018,
        );
    }
}

/// Builds the exterior 3D bracket sign and pavement props for a shopfront.
#[allow(clippy::too_many_arguments)]
pub(super) fn prop_model(
    out: &mut HashMap<[u8; 3], Builder>,
    at: Vec3,
    facing: f32,
    (width, height): (f32, f32),
    prop: ShopProp,
    era: ShopEra,
    emblem: PharmacyEmblem,
    badge: SignBadge,
    patio: bool,
) {
    let rig = Rig {
        at,
        rot: turn(facing),
    };
    let z_side = (width * 0.5 - 0.26).max(0.8);
    let y_sign = (height - 0.55).max(2.3);
    match prop {
        ShopProp::BarberPole => barber_pole(out, &rig, z_side, badge),
        ShopProp::PharmacySign => pharmacy_sign(out, &rig, y_sign, z_side, emblem),
        ShopProp::NoodleBowl
        | ShopProp::Pretzel
        | ShopProp::CrownedBurger
        | ShopProp::FriesCarton
        | ShopProp::Drumstick
        | ShopProp::FastFoodSign
        | ShopProp::SteamingMug
        | ShopProp::BeerTankard => food_prop(out, &rig, y_sign, width, z_side, prop, patio),
        ShopProp::ProduceCrates
        | ShopProp::ButcherCleaver
        | ShopProp::FishSign
        | ShopProp::BootSign => essentials_prop(out, &rig, y_sign, z_side, prop, era),
        ShopProp::Scissors
        | ShopProp::BikeWheel
        | ShopProp::FlowerRack
        | ShopProp::Spectacles
        | ShopProp::CrossedWrench
        | ShopProp::GiantPencil
        | ShopProp::BankVault
        | ShopProp::SmilingMolar
        | ShopProp::ClinicPulse => {
            services_prop(out, &rig, y_sign, width, z_side, prop, era, badge)
        }
        ShopProp::LaundromatDrums | ShopProp::AwningOnly => {}
        ShopProp::Amphorae
        | ShopProp::PotteryVessels
        | ShopProp::SpiceSacks
        | ShopProp::BoltOfCloth
        | ShopProp::ScrollRack
        | ShopProp::BronzeCauldron
        | ShopProp::ThermopoliumJars => ancient_prop(out, &rig, y_sign, z_side, prop, era),
        ShopProp::HearthLoaves
        | ShopProp::TeaKettle
        | ShopProp::GarmentRack
        | ShopProp::PerfumeBottle => trade_prop(out, &rig, y_sign, z_side, prop, era),
        ShopProp::PizzaSlice
        | ShopProp::SaladBowl
        | ShopProp::KebabSpit
        | ShopProp::TacoSign
        | ShopProp::SushiRoll => restaurant_prop_a(out, &rig, y_sign, z_side, prop),
        ShopProp::CurryPot
        | ShopProp::ChefCloche
        | ShopProp::SandwichSign
        | ShopProp::DimSumBasket => restaurant_prop_b(out, &rig, y_sign, z_side, prop),
        ShopProp::OpenBook => book_prop(out, &rig, y_sign, z_side),
        ShopProp::RockingHorse
        | ShopProp::SpinningTop
        | ShopProp::TinSoldier
        | ShopProp::TeddyBear
        | ShopProp::ToyBlocks => {
            rig.bracket(out, y_sign + 0.36, z_side);
            toy_prop(out, &rig, Vec3::new(0.46, y_sign, z_side), prop);
        }
        _ => era_prop(out, &rig, y_sign, z_side, prop, era),
    }
}

/// An open book over the door, and a stall of secondhand ones under the window.
fn book_prop(out: &mut HashMap<[u8; 3], Builder>, rig: &Rig, y: f32, z: f32) {
    rig.bracket(out, y + 0.32, z);
    let at = |x: f32, up: f32, along: f32| Vec3::new(x, y + up, z + along);
    rig.rod(out, IRON, at(0.44, 0.12, 0.0), at(0.44, 0.32, 0.0), 0.012);
    // The leaves fall away from the spine on either side.
    for side in [-1.0_f32, 1.0] {
        for (k, c) in [(0, RED), (1, WHITE), (2, LINEN), (3, WHITE)] {
            let k = k as f32;
            let (out_m, half) = (0.17 - 0.012 * k, 0.026);
            let mid = at(0.44, -0.06 + 0.045 * k, side * out_m * 0.55);
            let size = Vec3::new(0.4 - 0.02 * k, half, out_m);
            rig.box_at(out, c, mid + Vec3::Y * 0.02 * k, size);
        }
    }
    rig.rod(out, RED, at(0.24, -0.02, 0.0), at(0.64, -0.02, 0.0), 0.03);
    let foot = Vec3::new(0.32, 0.0, -0.55);
    for end in [-0.42, 0.42] {
        let leg = foot + Vec3::new(0.0, 0.3, end);
        rig.box_at(out, DARK_WOOD, leg, Vec3::new(0.28, 0.6, 0.04));
    }
    let tray = foot + Vec3::Y * 0.62;
    rig.box_at(out, DARK_WOOD, tray, Vec3::new(0.34, 0.05, 0.96));
    let spines = [
        RED, LINEN, GREEN, BLUE, DARK_WOOD, OCHRE, PURPLE, TERRACOTTA, WHITE, BLUE, RED, BLACK,
        LINEN, OCHRE,
    ];
    for (k, c) in spines.into_iter().enumerate() {
        let tall = 0.17 + 0.03 * ((k * 5) % 4) as f32;
        let mid = tray + Vec3::new(0.02, 0.025 + tall / 2.0, -0.42 + 0.0645 * k as f32);
        rig.box_at(out, c, mid, Vec3::new(0.2, tall, 0.05));
    }
}

/// A toy hung over the door, its middle at `at`.
fn toy_prop(out: &mut HashMap<[u8; 3], Builder>, rig: &Rig, at: Vec3, prop: ShopProp) {
    let p = |x: f32, y: f32, z: f32| at + Vec3::new(x, y, z);
    let hung = |out: &mut HashMap<[u8; 3], Builder>, top: f32| {
        rig.rod(out, IRON, p(0.0, top, 0.0), p(0.0, 0.36, 0.0), 0.012);
    };
    match prop {
        ShopProp::RockingHorse => {
            hung(out, 0.1);
            rig.rod(out, WHITE, p(-0.17, 0.02, 0.0), p(0.15, 0.02, 0.0), 0.085);
            rig.rod(out, WHITE, p(0.13, 0.04, 0.0), p(0.24, 0.22, 0.0), 0.05);
            rig.rod(out, WHITE, p(0.22, 0.22, 0.0), p(0.35, 0.16, 0.0), 0.042);
            rig.rod(out, DARK_WOOD, p(0.1, 0.13, 0.0), p(0.2, 0.28, 0.0), 0.025);
            rig.rod(
                out,
                DARK_WOOD,
                p(-0.17, 0.05, 0.0),
                p(-0.29, -0.1, 0.0),
                0.022,
            );
            rig.box_at(out, RED, p(-0.02, 0.1, 0.0), Vec3::new(0.14, 0.03, 0.17));
            for side in [-0.07, 0.07] {
                rig.rod(out, WHITE, p(0.12, 0.0, side), p(0.2, -0.24, side), 0.022);
                rig.rod(
                    out,
                    WHITE,
                    p(-0.14, 0.0, side),
                    p(-0.22, -0.24, side),
                    0.022,
                );
                // The rocker, in three straight parts.
                let rail = [[-0.36, -0.19], [-0.16, -0.26], [0.16, -0.26], [0.36, -0.19]];
                for w in rail.windows(2) {
                    let [a, b] = [w[0], w[1]].map(|[x, y]| p(x, y, side));
                    rig.rod(out, RED, a, b, 0.02);
                }
            }
        }
        ShopProp::SpinningTop => {
            hung(out, 0.24);
            let rings = [
                (IRON, -0.3, -0.22, 0.02),
                (RED, -0.22, -0.14, 0.09),
                (YELLOW, -0.14, -0.05, 0.17),
                (BLUE, -0.05, 0.03, 0.22),
                (WHITE, 0.03, 0.08, 0.18),
                (RED, 0.08, 0.12, 0.11),
                (WOOD, 0.12, 0.26, 0.025),
            ];
            for (c, lo, hi, r) in rings {
                rig.rod(out, c, p(0.0, lo, 0.0), p(0.0, hi, 0.0), r);
            }
        }
        ShopProp::TinSoldier => {
            hung(out, 0.3);
            rig.box_at(out, GREEN, p(0.0, -0.32, 0.0), Vec3::new(0.24, 0.03, 0.24));
            for side in [-0.045, 0.045] {
                rig.rod(out, BLUE, p(0.0, -0.3, side), p(0.0, -0.08, side), 0.038);
                rig.rod(
                    out,
                    RED,
                    p(0.0, 0.08, side * 2.2),
                    p(0.02, -0.1, side * 2.4),
                    0.028,
                );
            }
            rig.rod(out, RED, p(0.0, -0.09, 0.0), p(0.0, 0.1, 0.0), 0.075);
            rig.rod(out, WHITE, p(0.0, -0.05, 0.0), p(0.0, -0.025, 0.0), 0.079);
            rig.rod(out, BUN, p(0.0, 0.1, 0.0), p(0.0, 0.19, 0.0), 0.048);
            rig.rod(out, BLACK, p(0.0, 0.17, 0.0), p(0.0, 0.31, 0.0), 0.056);
            rig.rod(out, WOOD, p(0.06, -0.12, 0.11), p(0.03, 0.26, 0.11), 0.014);
        }
        ShopProp::TeddyBear => {
            hung(out, 0.24);
            rig.box_at(out, WOOD, p(0.0, -0.25, 0.0), Vec3::new(0.34, 0.03, 0.34));
            rig.rod(out, BUN, p(0.0, -0.23, 0.0), p(0.0, -0.01, 0.0), 0.12);
            rig.rod(out, BUN, p(0.0, 0.0, 0.0), p(0.0, 0.16, 0.0), 0.1);
            rig.rod(out, LINEN, p(0.08, 0.05, 0.0), p(0.14, 0.045, 0.0), 0.04);
            rig.rod(out, BLACK, p(0.13, 0.055, 0.0), p(0.152, 0.055, 0.0), 0.016);
            rig.rod(out, RED, p(0.0, -0.03, 0.0), p(0.0, 0.01, 0.0), 0.106);
            for side in [-1.0_f32, 1.0] {
                rig.rod(
                    out,
                    BUN,
                    p(-0.02, 0.17, side * 0.075),
                    p(0.02, 0.17, side * 0.075),
                    0.042,
                );
                rig.rod(
                    out,
                    BLACK,
                    p(0.085, 0.1, side * 0.04),
                    p(0.1, 0.1, side * 0.04),
                    0.013,
                );
                rig.rod(
                    out,
                    BUN,
                    p(0.0, -0.06, side * 0.1),
                    p(0.09, -0.14, side * 0.15),
                    0.04,
                );
                rig.rod(
                    out,
                    BUN,
                    p(0.04, -0.19, side * 0.08),
                    p(0.17, -0.2, side * 0.11),
                    0.048,
                );
            }
        }
        _ => {
            hung(out, 0.2);
            let cubes = [
                (RED, WHITE, -0.12, -0.11),
                (BLUE, YELLOW, -0.12, 0.11),
                (YELLOW, RED, 0.09, 0.0),
            ];
            for (c, mark, up, along) in cubes {
                let mid = p(0.0, up, along);
                rig.box_at(out, c, mid, Vec3::splat(0.2));
                // A letter's square on every side that shows.
                rig.box_at(out, mark, mid, Vec3::new(0.208, 0.11, 0.11));
                rig.box_at(out, mark, mid, Vec3::new(0.11, 0.11, 0.208));
            }
            rig.box_at(out, WOOD, p(0.0, -0.24, 0.0), Vec3::new(0.26, 0.03, 0.5));
        }
    }
}

fn barber_pole(out: &mut HashMap<[u8; 3], Builder>, rig: &Rig, z: f32, badge: SignBadge) {
    let x = 0.22;
    rig.rod(
        out,
        CHROME,
        Vec3::new(0.0, 1.45, z),
        Vec3::new(x, 1.45, z),
        0.025,
    );
    rig.rod(
        out,
        CHROME,
        Vec3::new(0.0, 2.25, z),
        Vec3::new(x, 2.25, z),
        0.025,
    );
    rig.rod(
        out,
        CHROME,
        Vec3::new(x, 1.32, z),
        Vec3::new(x, 1.42, z),
        0.085,
    );
    rig.rod(
        out,
        CHROME,
        Vec3::new(x, 2.28, z),
        Vec3::new(x, 2.40, z),
        0.085,
    );
    for i in 0..8 {
        let y0 = 1.42 + i as f32 * 0.1075;
        let c = match i % 3 {
            0 => RED,
            1 => WHITE,
            _ => BLUE,
        };
        rig.rod(
            out,
            c,
            Vec3::new(x, y0, z),
            Vec3::new(x, y0 + 0.1075, z),
            0.072,
        );
    }
    if badge == SignBadge::Fly {
        rig.box_at(out, BLACK, Vec3::new(x + 0.08, 2.46, z), Vec3::splat(0.07));
        rig.box_at(
            out,
            WHITE,
            Vec3::new(x + 0.07, 2.50, z - 0.045),
            Vec3::new(0.02, 0.05, 0.06),
        );
        rig.box_at(
            out,
            WHITE,
            Vec3::new(x + 0.07, 2.50, z + 0.045),
            Vec3::new(0.02, 0.05, 0.06),
        );
    }
}

fn pharmacy_sign(
    out: &mut HashMap<[u8; 3], Builder>,
    rig: &Rig,
    y: f32,
    z: f32,
    emblem: PharmacyEmblem,
) {
    rig.bracket(out, y + 0.25, z);
    match emblem {
        PharmacyEmblem::GreenCross => {
            rig.box_at(
                out,
                GREEN,
                Vec3::new(0.54, y - 0.08, z),
                Vec3::new(0.42, 0.14, 0.06),
            );
            rig.box_at(
                out,
                GREEN,
                Vec3::new(0.54, y - 0.08, z),
                Vec3::new(0.14, 0.42, 0.06),
            );
        }
        PharmacyEmblem::RedApothekeA => {
            rig.rod(
                out,
                RED,
                Vec3::new(0.36, y - 0.30, z),
                Vec3::new(0.54, y + 0.16, z),
                0.045,
            );
            rig.rod(
                out,
                RED,
                Vec3::new(0.72, y - 0.30, z),
                Vec3::new(0.54, y + 0.16, z),
                0.045,
            );
            rig.box_at(
                out,
                RED,
                Vec3::new(0.54, y - 0.12, z),
                Vec3::new(0.26, 0.06, 0.06),
            );
        }
        PharmacyEmblem::RxBadge => {
            rig.box_at(
                out,
                BLUE,
                Vec3::new(0.54, y - 0.08, z),
                Vec3::new(0.40, 0.40, 0.06),
            );
            rig.box_at(
                out,
                WHITE,
                Vec3::new(0.46, y - 0.06, z),
                Vec3::new(0.12, 0.22, 0.08),
            );
            rig.rod(
                out,
                WHITE,
                Vec3::new(0.50, y - 0.04, z),
                Vec3::new(0.66, y - 0.20, z),
                0.025,
            );
        }
        PharmacyEmblem::EastAsiaKanji => {
            rig.box_at(
                out,
                WHITE,
                Vec3::new(0.50, y - 0.26, z),
                Vec3::new(0.28, 0.72, 0.06),
            );
            rig.box_at(
                out,
                RED,
                Vec3::new(0.50, y - 0.26, z),
                Vec3::new(0.18, 0.18, 0.08),
            );
            rig.box_at(
                out,
                GREEN,
                Vec3::new(0.50, y + 0.0, z),
                Vec3::new(0.18, 0.10, 0.08),
            );
        }
        PharmacyEmblem::MortarPestle => {
            rig.rod(
                out,
                BRASS,
                Vec3::new(0.54, y - 0.24, z),
                Vec3::new(0.54, y + 0.02, z),
                0.15,
            );
            rig.rod(
                out,
                BRASS,
                Vec3::new(0.54, y, z),
                Vec3::new(0.68, y + 0.20, z),
                0.04,
            );
        }
    }
}

fn food_prop(
    out: &mut HashMap<[u8; 3], Builder>,
    rig: &Rig,
    y: f32,
    width: f32,
    z: f32,
    prop: ShopProp,
    patio: bool,
) {
    match prop {
        ShopProp::NoodleBowl => {
            rig.bracket(out, y + 0.2, z);
            rig.rod(
                out,
                RED,
                Vec3::new(0.54, y - 0.18, z),
                Vec3::new(0.54, y + 0.02, z),
                0.17,
            );
            rig.rod(
                out,
                WHITE,
                Vec3::new(0.54, y + 0.02, z),
                Vec3::new(0.54, y + 0.26, z),
                0.025,
            );
            rig.rod(
                out,
                WOOD,
                Vec3::new(0.42, y + 0.22, z),
                Vec3::new(0.72, y + 0.28, z),
                0.018,
            );
            // Red lanterns and noren curtain flaps
            for sz in [-width * 0.34, width * 0.34] {
                rig.rod(
                    out,
                    RED,
                    Vec3::new(0.28, 2.02, sz),
                    Vec3::new(0.28, 2.38, sz),
                    0.12,
                );
            }
            for i in 0..3 {
                let nz = -0.32 + i as f32 * 0.32;
                rig.box_at(
                    out,
                    BLUE,
                    Vec3::new(0.22, 1.88, nz),
                    Vec3::new(0.03, 0.42, 0.26),
                );
            }
        }
        ShopProp::Pretzel => {
            rig.bracket(out, y + 0.24, z);
            for dz in [-0.11, 0.11] {
                rig.rod(
                    out,
                    BUN,
                    Vec3::new(0.54 + dz, y - 0.16, z),
                    Vec3::new(0.54 + dz * 1.4, y + 0.08, z),
                    0.055,
                );
            }
            rig.box_at(
                out,
                BUN,
                Vec3::new(0.54, y - 0.02, z),
                Vec3::new(0.32, 0.08, 0.08),
            );
        }
        ShopProp::CrownedBurger => {
            rig.bracket(out, y + 0.24, z);
            rig.rod(
                out,
                BUN,
                Vec3::new(0.54, y - 0.14, z),
                Vec3::new(0.54, y - 0.06, z),
                0.20,
            );
            rig.rod(
                out,
                PATTY,
                Vec3::new(0.54, y - 0.06, z),
                Vec3::new(0.54, y + 0.0, z),
                0.21,
            );
            rig.rod(
                out,
                BUN,
                Vec3::new(0.54, y + 0.0, z),
                Vec3::new(0.54, y + 0.10, z),
                0.20,
            );
            rig.rod(
                out,
                BRASS,
                Vec3::new(0.54, y + 0.10, z),
                Vec3::new(0.54, y + 0.24, z),
                0.13,
            );
        }
        ShopProp::FriesCarton => {
            rig.bracket(out, y + 0.24, z);
            rig.box_at(
                out,
                RED,
                Vec3::new(0.54, y - 0.10, z),
                Vec3::new(0.24, 0.28, 0.12),
            );
            for dx in [-0.08, 0.0, 0.08] {
                rig.box_at(
                    out,
                    YELLOW,
                    Vec3::new(0.54 + dx, y + 0.10, z),
                    Vec3::new(0.05, 0.22, 0.05),
                );
            }
        }
        ShopProp::Drumstick => {
            rig.bracket(out, y + 0.24, z);
            rig.rod(
                out,
                BUN,
                Vec3::new(0.42, y - 0.06, z),
                Vec3::new(0.62, y + 0.06, z),
                0.11,
            );
            rig.rod(
                out,
                WHITE,
                Vec3::new(0.62, y + 0.06, z),
                Vec3::new(0.76, y + 0.14, z),
                0.032,
            );
        }
        ShopProp::FastFoodSign => {
            rig.bracket(out, y + 0.22, z);
            rig.box_at(
                out,
                RED,
                Vec3::new(0.54, y - 0.06, z),
                Vec3::new(0.36, 0.34, 0.08),
            );
            rig.box_at(
                out,
                YELLOW,
                Vec3::new(0.54, y - 0.06, z),
                Vec3::new(0.22, 0.08, 0.10),
            );
        }
        ShopProp::SteamingMug => {
            rig.bracket(out, y + 0.24, z);
            rig.rod(
                out,
                WHITE,
                Vec3::new(0.54, y - 0.16, z),
                Vec3::new(0.54, y + 0.06, z),
                0.11,
            );
            rig.box_at(
                out,
                WHITE,
                Vec3::new(0.68, y - 0.05, z),
                Vec3::new(0.08, 0.14, 0.04),
            );
            if !patio {
                // Pavement chalkboard A-frame & small bistro table
                rig.box_at(
                    out,
                    BLACK,
                    Vec3::new(0.65, 0.45, -z * 0.72),
                    Vec3::new(0.38, 0.72, 0.06),
                );
                rig.rod(
                    out,
                    IRON,
                    Vec3::new(0.95, 0.0, z * 0.55),
                    Vec3::new(0.95, 0.72, z * 0.55),
                    0.03,
                );
                rig.rod(
                    out,
                    WOOD,
                    Vec3::new(0.95, 0.72, z * 0.55),
                    Vec3::new(0.95, 0.76, z * 0.55),
                    0.28,
                );
            }
        }
        ShopProp::BeerTankard => {
            rig.bracket(out, y + 0.24, z);
            rig.rod(
                out,
                YELLOW,
                Vec3::new(0.54, y - 0.18, z),
                Vec3::new(0.54, y + 0.08, z),
                0.12,
            );
            rig.rod(
                out,
                WHITE,
                Vec3::new(0.54, y + 0.08, z),
                Vec3::new(0.54, y + 0.17, z),
                0.135,
            );
            if !patio {
                // Oak barrel outside the doorway
                rig.rod(
                    out,
                    DARK_WOOD,
                    Vec3::new(0.45, 0.0, -z * 0.7),
                    Vec3::new(0.45, 0.85, -z * 0.7),
                    0.26,
                );
            }
        }
        _ => {}
    }
}

fn essentials_prop(
    out: &mut HashMap<[u8; 3], Builder>,
    rig: &Rig,
    y: f32,
    z: f32,
    prop: ShopProp,
    era: ShopEra,
) {
    match prop {
        ShopProp::ProduceCrates if era.is_open() => {
            for (i, fill) in [OCHRE, TERRACOTTA, PATTY].into_iter().enumerate() {
                let dz = -0.95 + i as f32 * 0.46;
                rig.rod(
                    out,
                    LINEN,
                    Vec3::new(0.32, 0.95, dz),
                    Vec3::new(0.32, 1.12, dz),
                    0.16,
                );
                rig.rod(
                    out,
                    fill,
                    Vec3::new(0.32, 1.12, dz),
                    Vec3::new(0.32, 1.20, dz),
                    0.13,
                );
            }
        }
        ShopProp::ProduceCrates => {
            for (i, c) in [ORANGE, GREEN, RED].into_iter().enumerate() {
                let cz = -0.55 + i as f32 * 0.52;
                rig.box_at(
                    out,
                    WOOD,
                    Vec3::new(0.42, 0.22, cz),
                    Vec3::new(0.44, 0.44, 0.44),
                );
                rig.box_at(
                    out,
                    c,
                    Vec3::new(0.44, 0.47, cz),
                    Vec3::new(0.36, 0.10, 0.36),
                );
            }
        }
        ShopProp::ButcherCleaver => {
            rig.bracket(out, y + 0.22, z);
            rig.box_at(
                out,
                SILVER,
                Vec3::new(0.52, y - 0.10, z),
                Vec3::new(0.38, 0.20, 0.04),
            );
            rig.box_at(
                out,
                WOOD,
                Vec3::new(0.76, y - 0.02, z),
                Vec3::new(0.18, 0.06, 0.05),
            );
        }
        ShopProp::FishSign => {
            rig.bracket(out, y + 0.22, z);
            rig.box_at(
                out,
                BLUE,
                Vec3::new(0.52, y - 0.06, z),
                Vec3::new(0.38, 0.18, 0.06),
            );
            rig.box_at(
                out,
                BLUE,
                Vec3::new(0.76, y - 0.06, z),
                Vec3::new(0.12, 0.24, 0.06),
            );
            if era.is_open() {
                // Salted/dried fish wicker basket resting on top of the serving counter
                rig.rod(
                    out,
                    LINEN,
                    Vec3::new(0.32, 0.95, -0.55),
                    Vec3::new(0.32, 1.11, -0.55),
                    0.18,
                );
                rig.box_at(
                    out,
                    SILVER,
                    Vec3::new(0.32, 1.13, -0.55),
                    Vec3::new(0.24, 0.05, 0.12),
                );
            } else {
                // Iced crate on the pavement
                rig.box_at(
                    out,
                    WOOD,
                    Vec3::new(0.42, 0.22, -z * 0.5),
                    Vec3::new(0.44, 0.44, 0.62),
                );
                rig.box_at(
                    out,
                    ICE,
                    Vec3::new(0.42, 0.46, -z * 0.5),
                    Vec3::new(0.38, 0.08, 0.54),
                );
            }
        }
        ShopProp::BootSign => {
            rig.bracket(out, y + 0.22, z);
            rig.box_at(
                out,
                DARK_WOOD,
                Vec3::new(0.48, y - 0.02, z),
                Vec3::new(0.16, 0.30, 0.08),
            );
            rig.box_at(
                out,
                DARK_WOOD,
                Vec3::new(0.60, y - 0.14, z),
                Vec3::new(0.34, 0.12, 0.08),
            );
        }
        _ => {}
    }
}

#[allow(clippy::too_many_arguments)]
fn services_prop(
    out: &mut HashMap<[u8; 3], Builder>,
    rig: &Rig,
    y: f32,
    width: f32,
    z: f32,
    prop: ShopProp,
    era: ShopEra,
    badge: SignBadge,
) {
    match prop {
        ShopProp::Scissors => {
            rig.bracket(out, y + 0.22, z);
            rig.rod(
                out,
                BRASS,
                Vec3::new(0.38, y - 0.22, z),
                Vec3::new(0.72, y + 0.10, z),
                0.026,
            );
            rig.rod(
                out,
                BRASS,
                Vec3::new(0.38, y + 0.10, z),
                Vec3::new(0.72, y - 0.22, z),
                0.026,
            );
        }
        ShopProp::BikeWheel => {
            rig.bracket(out, y + 0.22, z);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::FRAC_PI_4;
                let tip = Vec3::new(0.54 + a.cos() * 0.22, y - 0.08 + a.sin() * 0.22, z);
                rig.rod(out, CHROME, Vec3::new(0.54, y - 0.08, z), tip, 0.012);
                let b = (i + 1) as f32 * std::f32::consts::FRAC_PI_4;
                let next = Vec3::new(0.54 + b.cos() * 0.22, y - 0.08 + b.sin() * 0.22, z);
                rig.rod(out, BLACK, tip, next, 0.022);
            }
            // Sidewalk bike rack
            rig.rod(
                out,
                CHROME,
                Vec3::new(0.72, 0.0, -z * 0.45),
                Vec3::new(0.72, 0.75, -z * 0.45),
                0.025,
            );
            rig.rod(
                out,
                CHROME,
                Vec3::new(0.72, 0.75, -z * 0.45),
                Vec3::new(0.72, 0.75, -z * 0.45 + 0.6),
                0.025,
            );
            rig.rod(
                out,
                CHROME,
                Vec3::new(0.72, 0.0, -z * 0.45 + 0.6),
                Vec3::new(0.72, 0.75, -z * 0.45 + 0.6),
                0.025,
            );
        }
        ShopProp::FlowerRack => {
            for (tier, c) in [RED, YELLOW, PINK, PURPLE].into_iter().enumerate() {
                let cz = -0.75 + tier as f32 * 0.48;
                let ty = 0.25 + (tier % 2) as f32 * 0.22;
                rig.box_at(
                    out,
                    WOOD,
                    Vec3::new(0.45, ty * 0.5, cz),
                    Vec3::new(0.44, ty, 0.42),
                );
                rig.rod(
                    out,
                    GREEN,
                    Vec3::new(0.45, ty, cz),
                    Vec3::new(0.45, ty + 0.22, cz),
                    0.14,
                );
                rig.box_at(
                    out,
                    c,
                    Vec3::new(0.45, ty + 0.26, cz),
                    Vec3::new(0.24, 0.14, 0.24),
                );
            }
        }
        ShopProp::Spectacles => {
            rig.bracket(out, y + 0.22, z);
            for dx in [0.42, 0.68] {
                rig.rod(
                    out,
                    IRON,
                    Vec3::new(dx, y - 0.10, z - 0.02),
                    Vec3::new(dx, y - 0.10, z + 0.02),
                    0.11,
                );
                rig.rod(
                    out,
                    ICE,
                    Vec3::new(dx, y - 0.10, z - 0.03),
                    Vec3::new(dx, y - 0.10, z + 0.03),
                    0.08,
                );
            }
            rig.box_at(
                out,
                IRON,
                Vec3::new(0.55, y - 0.08, z),
                Vec3::new(0.10, 0.04, 0.04),
            );
        }
        ShopProp::CrossedWrench => {
            rig.bracket(out, y + 0.22, z);
            rig.rod(
                out,
                CHROME,
                Vec3::new(0.36, y - 0.22, z),
                Vec3::new(0.72, y + 0.12, z),
                0.035,
            );
            rig.rod(
                out,
                RED,
                Vec3::new(0.36, y + 0.12, z),
                Vec3::new(0.72, y - 0.22, z),
                0.032,
            );
            rig.box_at(
                out,
                IRON,
                Vec3::new(0.72, y - 0.22, z),
                Vec3::new(0.14, 0.08, 0.08),
            );
        }
        ShopProp::GiantPencil => {
            let half = (width * 0.36).min(1.4);
            rig.rod(
                out,
                YELLOW,
                Vec3::new(0.28, y + 0.56, -half),
                Vec3::new(0.28, y + 0.68, half * 0.8),
                0.08,
            );
            rig.rod(
                out,
                PINK,
                Vec3::new(0.28, y + 0.56, -half - 0.16),
                Vec3::new(0.28, y + 0.56, -half),
                0.08,
            );
            rig.rod(
                out,
                BUN,
                Vec3::new(0.28, y + 0.68, half * 0.8),
                Vec3::new(0.28, y + 0.72, half * 0.8 + 0.22),
                0.06,
            );
        }
        ShopProp::BankVault => {
            // Circular vault wheel emblem above entrance
            rig.rod(
                out,
                BRASS,
                Vec3::new(0.16, y + 0.55, 0.0),
                Vec3::new(0.26, y + 0.55, 0.0),
                0.28,
            );
            rig.rod(
                out,
                IRON,
                Vec3::new(0.24, y + 0.55, 0.0),
                Vec3::new(0.30, y + 0.55, 0.0),
                0.18,
            );
            // ATM bezel on the side (modern banks from 1970+ only)
            if era == ShopEra::Modern {
                rig.box_at(
                    out,
                    CHROME,
                    Vec3::new(0.12, 1.35, -z * 0.65),
                    Vec3::new(0.10, 0.80, 0.56),
                );
                rig.box_at(
                    out,
                    BLUE,
                    Vec3::new(0.18, 1.48, -z * 0.65),
                    Vec3::new(0.02, 0.30, 0.38),
                );
            }
        }
        ShopProp::SmilingMolar => {
            rig.bracket(out, y + 0.24, z);
            rig.box_at(
                out,
                WHITE,
                Vec3::new(0.54, y - 0.04, z),
                Vec3::new(0.28, 0.24, 0.14),
            );
            rig.box_at(
                out,
                WHITE,
                Vec3::new(0.47, y - 0.20, z),
                Vec3::new(0.10, 0.16, 0.10),
            );
            rig.box_at(
                out,
                WHITE,
                Vec3::new(0.61, y - 0.20, z),
                Vec3::new(0.10, 0.16, 0.10),
            );
            if badge == SignBadge::GoldCrown {
                rig.rod(
                    out,
                    BRASS,
                    Vec3::new(0.54, y + 0.08, z),
                    Vec3::new(0.54, y + 0.20, z),
                    0.12,
                );
            }
        }
        ShopProp::ClinicPulse => {
            rig.box_at(
                out,
                WHITE,
                Vec3::new(0.22, y + 0.52, 0.0),
                Vec3::new(0.06, 0.30, 0.90),
            );
            rig.box_at(
                out,
                RED,
                Vec3::new(0.26, y + 0.52, 0.0),
                Vec3::new(0.03, 0.08, 0.72),
            );
            rig.box_at(
                out,
                RED,
                Vec3::new(0.26, y + 0.52, 0.0),
                Vec3::new(0.03, 0.22, 0.08),
            );
        }
        _ => {}
    }
}

/// How far (m) along the counter of a shop without glass, from the middle of its front, the emblem
/// of its trade reaches, if that stands there.
pub fn on_counter_m(prop: ShopProp) -> f32 {
    match prop {
        ShopProp::BronzeCauldron
        | ShopProp::FishSign
        | ShopProp::HearthLoaves
        | ShopProp::PotteryVessels
        | ShopProp::ProduceCrates
        | ShopProp::ScrollRack
        | ShopProp::SpiceSacks
        | ShopProp::TeaKettle
        | ShopProp::ThermopoliumJars => 1.2,
        _ => 0.0,
    }
}

fn ancient_prop(
    out: &mut HashMap<[u8; 3], Builder>,
    rig: &Rig,
    y: f32,
    z: f32,
    prop: ShopProp,
    era: ShopEra,
) {
    match prop {
        ShopProp::Amphorae => {
            for dz in [-0.28, 0.24] {
                rig.rod(
                    out,
                    TERRACOTTA,
                    Vec3::new(0.65, 0.0, -z * 0.65 + dz),
                    Vec3::new(0.65, 0.68, -z * 0.65 + dz),
                    0.13,
                );
                rig.rod(
                    out,
                    TERRACOTTA,
                    Vec3::new(0.65, 0.68, -z * 0.65 + dz),
                    Vec3::new(0.65, 0.88, -z * 0.65 + dz),
                    0.055,
                );
            }
            rig.bracket(out, y + 0.22, z);
            rig.rod(
                out,
                TERRACOTTA,
                Vec3::new(0.54, y - 0.22, z),
                Vec3::new(0.54, y + 0.04, z),
                0.10,
            );
            rig.rod(
                out,
                TERRACOTTA,
                Vec3::new(0.54, y + 0.04, z),
                Vec3::new(0.54, y + 0.16, z),
                0.045,
            );
        }
        ShopProp::PotteryVessels => {
            for (i, (r, h)) in [(0.11, 0.24), (0.09, 0.30), (0.12, 0.18)]
                .into_iter()
                .enumerate()
            {
                let dz = -0.95 + i as f32 * 0.42;
                rig.rod(
                    out,
                    TERRACOTTA,
                    Vec3::new(0.32, 0.96, dz),
                    Vec3::new(0.32, 0.96 + h, dz),
                    r,
                );
            }
            rig.bracket(out, y + 0.22, z);
            rig.rod(
                out,
                TERRACOTTA,
                Vec3::new(0.54, y - 0.16, z),
                Vec3::new(0.54, y + 0.08, z),
                0.11,
            );
        }
        ShopProp::SpiceSacks => {
            for (i, spice) in [OCHRE, RED, YELLOW].into_iter().enumerate() {
                let dz = -0.95 + i as f32 * 0.46;
                rig.rod(
                    out,
                    LINEN,
                    Vec3::new(0.34, 0.96, dz),
                    Vec3::new(0.34, 1.24, dz),
                    0.15,
                );
                rig.rod(
                    out,
                    spice,
                    Vec3::new(0.34, 1.24, dz),
                    Vec3::new(0.34, 1.36, dz),
                    0.11,
                );
            }
        }
        ShopProp::BoltOfCloth => {
            let (x_bot, x_top) = if era.is_open() {
                (0.64, 0.53)
            } else {
                (0.36, 0.16)
            };
            for (i, dye) in [BLUE, RED, OCHRE].into_iter().enumerate() {
                let dz = -0.95 + i as f32 * 0.36;
                rig.rod(
                    out,
                    dye,
                    Vec3::new(x_bot, 0.0, dz - 0.2),
                    Vec3::new(x_top, 0.92, dz - 0.2),
                    0.095,
                );
            }
            rig.bracket(out, y + 0.22, z);
            rig.box_at(
                out,
                RED,
                Vec3::new(0.54, y - 0.14, z),
                Vec3::new(0.22, 0.42, 0.05),
            );
        }
        ShopProp::ScrollRack => {
            rig.box_at(
                out,
                DARK_WOOD,
                Vec3::new(0.32, 1.08, -0.55),
                Vec3::new(0.28, 0.24, 0.86),
            );
            for i in 0..4 {
                let dz = -0.84 + i as f32 * 0.20;
                rig.rod(
                    out,
                    LINEN,
                    Vec3::new(0.22, 1.14, dz),
                    Vec3::new(0.48, 1.14, dz),
                    0.045,
                );
            }
            rig.bracket(out, y + 0.22, z);
            rig.rod(
                out,
                LINEN,
                Vec3::new(0.44, y - 0.06, z - 0.18),
                Vec3::new(0.64, y - 0.06, z + 0.18),
                0.06,
            );
        }
        ShopProp::BronzeCauldron => {
            rig.rod(
                out,
                BRASS,
                Vec3::new(0.34, 0.96, -0.55),
                Vec3::new(0.34, 1.24, -0.55),
                0.17,
            );
            rig.bracket(out, y + 0.22, z);
            rig.rod(
                out,
                BRASS,
                Vec3::new(0.54, y - 0.20, z),
                Vec3::new(0.54, y + 0.04, z),
                0.16,
            );
            rig.rod(
                out,
                IRON,
                Vec3::new(0.54, y + 0.04, z),
                Vec3::new(0.54, y + 0.20, z),
                0.025,
            );
        }
        ShopProp::ThermopoliumJars => {
            for (i, fill) in [PATTY, RED, OCHRE].into_iter().enumerate() {
                let dz = -0.95 + i as f32 * 0.50;
                rig.rod(
                    out,
                    TERRACOTTA,
                    Vec3::new(0.32, 0.95, dz),
                    Vec3::new(0.32, 1.03, dz),
                    0.18,
                );
                rig.rod(
                    out,
                    fill,
                    Vec3::new(0.32, 1.01, dz),
                    Vec3::new(0.32, 1.05, dz),
                    0.13,
                );
            }
            rig.bracket(out, y + 0.22, z);
            rig.rod(
                out,
                TERRACOTTA,
                Vec3::new(0.54, y - 0.18, z),
                Vec3::new(0.54, y + 0.06, z),
                0.10,
            );
        }
        _ => {}
    }
}

fn trade_prop(
    out: &mut HashMap<[u8; 3], Builder>,
    rig: &Rig,
    y: f32,
    z: f32,
    prop: ShopProp,
    era: ShopEra,
) {
    match prop {
        ShopProp::HearthLoaves => {
            rig.bracket(out, y + 0.22, z);
            rig.box_at(
                out,
                WOOD,
                Vec3::new(0.54, y - 0.08, z),
                Vec3::new(0.34, 0.05, 0.26),
            );
            rig.rod(
                out,
                BUN,
                Vec3::new(0.54, y - 0.05, z),
                Vec3::new(0.54, y + 0.08, z),
                0.13,
            );
            if era.is_open() {
                rig.box_at(
                    out,
                    WOOD,
                    Vec3::new(0.32, 0.96, -0.52),
                    Vec3::new(0.30, 0.04, 1.15),
                );
                for i in 0..3 {
                    let dz = -0.92 + i as f32 * 0.40;
                    rig.rod(
                        out,
                        BUN,
                        Vec3::new(0.32, 0.98, dz),
                        Vec3::new(0.32, 1.12, dz),
                        0.12,
                    );
                }
            }
        }
        ShopProp::TeaKettle => {
            rig.bracket(out, y + 0.22, z);
            rig.rod(
                out,
                TERRACOTTA,
                Vec3::new(0.54, y - 0.16, z),
                Vec3::new(0.54, y + 0.02, z),
                0.13,
            );
            rig.rod(
                out,
                IRON,
                Vec3::new(0.54, y + 0.02, z),
                Vec3::new(0.54, y + 0.14, z),
                0.04,
            );
            rig.rod(
                out,
                RED,
                Vec3::new(0.28, 2.02, -z * 0.72),
                Vec3::new(0.28, 2.34, -z * 0.72),
                0.11,
            );
            if era.is_open() {
                rig.rod(
                    out,
                    TERRACOTTA,
                    Vec3::new(0.32, 0.95, -0.82),
                    Vec3::new(0.32, 1.18, -0.82),
                    0.12,
                );
                for dz in [-0.46, -0.22] {
                    rig.rod(
                        out,
                        LINEN,
                        Vec3::new(0.32, 0.95, dz),
                        Vec3::new(0.32, 1.05, dz),
                        0.08,
                    );
                }
            }
        }
        ShopProp::GarmentRack => {
            rig.bracket(out, y + 0.22, z);
            rig.rod(
                out,
                BRASS,
                Vec3::new(0.38, y - 0.02, z),
                Vec3::new(0.54, y + 0.12, z),
                0.02,
            );
            rig.rod(
                out,
                BRASS,
                Vec3::new(0.70, y - 0.02, z),
                Vec3::new(0.54, y + 0.12, z),
                0.02,
            );
            rig.box_at(
                out,
                PURPLE,
                Vec3::new(0.54, y - 0.20, z),
                Vec3::new(0.30, 0.34, 0.06),
            );
        }
        ShopProp::PerfumeBottle => {
            rig.bracket(out, y + 0.22, z);
            rig.box_at(
                out,
                PINK,
                Vec3::new(0.54, y - 0.12, z),
                Vec3::new(0.26, 0.24, 0.10),
            );
            rig.rod(
                out,
                BRASS,
                Vec3::new(0.54, y, z),
                Vec3::new(0.54, y + 0.12, z),
                0.065,
            );
        }
        _ => {}
    }
}

fn era_prop(
    out: &mut HashMap<[u8; 3], Builder>,
    rig: &Rig,
    y: f32,
    z: f32,
    prop: ShopProp,
    era: ShopEra,
) {
    match prop {
        ShopProp::HorseshoeAnvil => {
            rig.bracket(out, y + 0.22, z);
            rig.box_at(
                out,
                IRON,
                Vec3::new(0.54, y - 0.08, z),
                Vec3::new(0.38, 0.18, 0.14),
            );
            rig.box_at(
                out,
                IRON,
                Vec3::new(0.54, y - 0.20, z),
                Vec3::new(0.20, 0.12, 0.12),
            );
        }
        ShopProp::Barrels => {
            let (x_pos, r0, r1) = if era.is_open() {
                (0.72, 0.20, 0.18)
            } else {
                (0.42, 0.24, 0.22)
            };
            rig.rod(
                out,
                DARK_WOOD,
                Vec3::new(x_pos, 0.0, -z * 0.65),
                Vec3::new(x_pos, 0.80, -z * 0.65),
                r0,
            );
            rig.rod(
                out,
                WOOD,
                Vec3::new(x_pos, 0.0, -z * 0.65 + 0.52),
                Vec3::new(x_pos, 0.72, -z * 0.65 + 0.52),
                r1,
            );
        }
        ShopProp::DippedCandles => {
            rig.bracket(out, y + 0.22, z);
            for dx in [0.46, 0.54, 0.62] {
                rig.rod(
                    out,
                    WHITE,
                    Vec3::new(dx, y - 0.22, z),
                    Vec3::new(dx, y + 0.06, z),
                    0.032,
                );
                rig.box_at(
                    out,
                    YELLOW,
                    Vec3::new(dx, y + 0.10, z),
                    Vec3::new(0.03, 0.06, 0.03),
                );
            }
        }
        ShopProp::ApothecaryGlobes => {
            rig.rod(
                out,
                RED,
                Vec3::new(0.22, 1.35, -0.55),
                Vec3::new(0.22, 1.65, -0.55),
                0.14,
            );
            rig.rod(
                out,
                BLUE,
                Vec3::new(0.22, 1.35, 0.55),
                Vec3::new(0.22, 1.65, 0.55),
                0.14,
            );
        }
        ShopProp::TopHat => {
            rig.bracket(out, y + 0.24, z);
            rig.rod(
                out,
                BLACK,
                Vec3::new(0.54, y - 0.14, z),
                Vec3::new(0.54, y - 0.08, z),
                0.20,
            );
            rig.rod(
                out,
                BLACK,
                Vec3::new(0.54, y - 0.08, z),
                Vec3::new(0.54, y + 0.18, z),
                0.13,
            );
        }
        ShopProp::PrintingPress => {
            rig.bracket(out, y + 0.22, z);
            rig.box_at(
                out,
                IRON,
                Vec3::new(0.54, y - 0.06, z),
                Vec3::new(0.32, 0.30, 0.10),
            );
            rig.box_at(
                out,
                WHITE,
                Vec3::new(0.54, y - 0.06, z),
                Vec3::new(0.20, 0.18, 0.12),
            );
        }
        ShopProp::TelegraphKey => {
            rig.bracket(out, y + 0.22, z);
            rig.box_at(
                out,
                DARK_WOOD,
                Vec3::new(0.54, y - 0.14, z),
                Vec3::new(0.36, 0.06, 0.14),
            );
            rig.rod(
                out,
                BRASS,
                Vec3::new(0.40, y - 0.08, z),
                Vec3::new(0.68, y + 0.02, z),
                0.03,
            );
            rig.rod(
                out,
                BRASS,
                Vec3::new(0.68, y + 0.02, z),
                Vec3::new(0.68, y + 0.09, z),
                0.06,
            );
        }
        ShopProp::BellowsCamera => {
            rig.bracket(out, y + 0.22, z);
            rig.box_at(
                out,
                DARK_WOOD,
                Vec3::new(0.54, y - 0.06, z),
                Vec3::new(0.32, 0.26, 0.18),
            );
            rig.rod(
                out,
                BRASS,
                Vec3::new(0.70, y - 0.06, z),
                Vec3::new(0.80, y - 0.06, z),
                0.08,
            );
        }
        ShopProp::IceBlock => {
            rig.bracket(out, y + 0.22, z);
            rig.box_at(
                out,
                ICE,
                Vec3::new(0.54, y - 0.06, z),
                Vec3::new(0.30, 0.28, 0.22),
            );
        }
        ShopProp::TypewriterSign => {
            rig.bracket(out, y + 0.22, z);
            rig.box_at(
                out,
                BLACK,
                Vec3::new(0.54, y - 0.08, z),
                Vec3::new(0.34, 0.22, 0.18),
            );
            rig.box_at(
                out,
                WHITE,
                Vec3::new(0.54, y + 0.10, z),
                Vec3::new(0.24, 0.18, 0.04),
            );
        }
        ShopProp::GramophoneHorn => {
            rig.bracket(out, y + 0.22, z);
            rig.box_at(
                out,
                DARK_WOOD,
                Vec3::new(0.46, y - 0.14, z),
                Vec3::new(0.24, 0.14, 0.18),
            );
            rig.rod(
                out,
                BRASS,
                Vec3::new(0.48, y - 0.06, z),
                Vec3::new(0.72, y + 0.16, z),
                0.12,
            );
        }
        ShopProp::RabbitEarsTv => {
            rig.bracket(out, y + 0.24, z);
            rig.box_at(
                out,
                DARK_WOOD,
                Vec3::new(0.54, y - 0.08, z),
                Vec3::new(0.34, 0.26, 0.18),
            );
            rig.box_at(
                out,
                ICE,
                Vec3::new(0.54, y - 0.08, z + 0.09),
                Vec3::new(0.24, 0.18, 0.03),
            );
            rig.rod(
                out,
                CHROME,
                Vec3::new(0.54, y + 0.05, z),
                Vec3::new(0.42, y + 0.28, z),
                0.015,
            );
            rig.rod(
                out,
                CHROME,
                Vec3::new(0.54, y + 0.05, z),
                Vec3::new(0.66, y + 0.28, z),
                0.015,
            );
        }
        ShopProp::VinylDisc => {
            rig.bracket(out, y + 0.24, z);
            rig.rod(
                out,
                BLACK,
                Vec3::new(0.54, y - 0.08, z - 0.03),
                Vec3::new(0.54, y - 0.08, z + 0.03),
                0.26,
            );
            rig.rod(
                out,
                RED,
                Vec3::new(0.54, y - 0.08, z - 0.04),
                Vec3::new(0.54, y - 0.08, z + 0.04),
                0.09,
            );
        }
        ShopProp::FilmStrip => {
            rig.bracket(out, y + 0.22, z);
            rig.box_at(
                out,
                BLACK,
                Vec3::new(0.54, y - 0.08, z),
                Vec3::new(0.42, 0.22, 0.05),
            );
            for dx in [-0.12, 0.0, 0.12] {
                rig.box_at(
                    out,
                    WHITE,
                    Vec3::new(0.54 + dx, y - 0.08, z),
                    Vec3::new(0.08, 0.12, 0.07),
                );
            }
        }
        ShopProp::PaperPlane => {
            rig.bracket(out, y + 0.22, z);
            rig.rod(
                out,
                WHITE,
                Vec3::new(0.36, y - 0.14, z),
                Vec3::new(0.76, y + 0.08, z),
                0.06,
            );
        }
        ShopProp::SodaGlass => {
            rig.bracket(out, y + 0.22, z);
            rig.rod(
                out,
                PINK,
                Vec3::new(0.54, y - 0.18, z),
                Vec3::new(0.54, y + 0.08, z),
                0.09,
            );
            rig.rod(
                out,
                RED,
                Vec3::new(0.54, y + 0.08, z),
                Vec3::new(0.66, y + 0.24, z),
                0.018,
            );
        }
        ShopProp::VhsCassette => {
            rig.bracket(out, y + 0.22, z);
            rig.box_at(
                out,
                BLACK,
                Vec3::new(0.54, y - 0.08, z),
                Vec3::new(0.40, 0.24, 0.08),
            );
            rig.box_at(
                out,
                BLUE,
                Vec3::new(0.54, y - 0.06, z),
                Vec3::new(0.26, 0.10, 0.10),
            );
            // Pavement return drop box
            rig.box_at(
                out,
                BLUE,
                Vec3::new(0.45, 0.56, -z * 0.65),
                Vec3::new(0.42, 1.12, 0.48),
            );
        }
        ShopProp::FloppyDisk => {
            rig.bracket(out, y + 0.22, z);
            rig.box_at(
                out,
                BLUE,
                Vec3::new(0.54, y - 0.08, z),
                Vec3::new(0.30, 0.30, 0.05),
            );
            rig.box_at(
                out,
                CHROME,
                Vec3::new(0.54, y - 0.14, z),
                Vec3::new(0.14, 0.10, 0.07),
            );
        }
        ShopProp::PixelScreen => {
            rig.bracket(out, y + 0.22, z);
            rig.box_at(
                out,
                BLACK,
                Vec3::new(0.54, y - 0.08, z),
                Vec3::new(0.38, 0.26, 0.07),
            );
            rig.box_at(
                out,
                ICE,
                Vec3::new(0.54, y - 0.08, z),
                Vec3::new(0.30, 0.18, 0.09),
            );
        }
        _ => {}
    }
}

fn restaurant_prop_a(
    out: &mut HashMap<[u8; 3], Builder>,
    rig: &Rig,
    y: f32,
    z: f32,
    prop: ShopProp,
) {
    rig.bracket(out, y + 0.24, z);
    match prop {
        ShopProp::PizzaSlice => {
            // Hanging wedge slice: thick crust, tapering cheese body, pepperoni spots.
            rig.box_at(
                out,
                BUN,
                Vec3::new(0.54, y + 0.10, z),
                Vec3::new(0.38, 0.09, 0.09),
            );
            rig.box_at(
                out,
                YELLOW,
                Vec3::new(0.54, y - 0.01, z),
                Vec3::new(0.30, 0.13, 0.07),
            );
            rig.box_at(
                out,
                YELLOW,
                Vec3::new(0.54, y - 0.13, z),
                Vec3::new(0.18, 0.11, 0.07),
            );
            rig.box_at(
                out,
                YELLOW,
                Vec3::new(0.54, y - 0.23, z),
                Vec3::new(0.08, 0.09, 0.06),
            );
            for (dx, dy) in [(-0.08, 0.0), (0.07, -0.02), (0.0, -0.14)] {
                rig.rod(
                    out,
                    RED,
                    Vec3::new(0.54 + dx, y + dy, z - 0.048),
                    Vec3::new(0.54 + dx, y + dy, z + 0.048),
                    0.042,
                );
            }
        }
        ShopProp::SaladBowl => {
            // Ceramic bowl filled with heaped greens and tomato accents.
            rig.rod(
                out,
                WHITE,
                Vec3::new(0.54, y - 0.22, z),
                Vec3::new(0.54, y - 0.06, z),
                0.19,
            );
            rig.rod(
                out,
                GREEN,
                Vec3::new(0.54, y - 0.06, z),
                Vec3::new(0.54, y + 0.08, z),
                0.17,
            );
            rig.rod(
                out,
                [98, 188, 72],
                Vec3::new(0.49, y + 0.04, z),
                Vec3::new(0.49, y + 0.14, z),
                0.09,
            );
            for (dx, dy) in [(0.08, 0.09), (-0.06, 0.12)] {
                rig.box_at(out, RED, Vec3::new(0.54 + dx, y + dy, z), Vec3::splat(0.08));
            }
        }
        ShopProp::KebabSpit => {
            // Vertical rotisserie cone of roasted meat on a chrome spindle.
            rig.rod(
                out,
                CHROME,
                Vec3::new(0.54, y - 0.30, z),
                Vec3::new(0.54, y + 0.22, z),
                0.022,
            );
            for (i, r) in [0.10, 0.13, 0.15, 0.13].into_iter().enumerate() {
                let y0 = y - 0.22 + i as f32 * 0.09;
                let c = if i % 2 == 0 { PATTY } else { BUN };
                rig.rod(
                    out,
                    c,
                    Vec3::new(0.54, y0, z),
                    Vec3::new(0.54, y0 + 0.09, z),
                    r,
                );
            }
            rig.rod(
                out,
                CHROME,
                Vec3::new(0.54, y - 0.25, z),
                Vec3::new(0.54, y - 0.22, z),
                0.16,
            );
        }
        ShopProp::TacoSign => {
            // Golden folded shell with lettuce, salsa, and cheddar stripes.
            rig.box_at(
                out,
                YELLOW,
                Vec3::new(0.54, y - 0.11, z),
                Vec3::new(0.40, 0.18, 0.12),
            );
            rig.box_at(
                out,
                PATTY,
                Vec3::new(0.54, y - 0.02, z),
                Vec3::new(0.36, 0.08, 0.10),
            );
            rig.box_at(
                out,
                GREEN,
                Vec3::new(0.54, y + 0.05, z),
                Vec3::new(0.34, 0.06, 0.11),
            );
            for dx in [-0.09, 0.05] {
                rig.box_at(
                    out,
                    RED,
                    Vec3::new(0.54 + dx, y + 0.09, z),
                    Vec3::new(0.08, 0.06, 0.08),
                );
            }
        }
        ShopProp::SushiRoll => {
            // Dark nori maki ring showing white rice face and salmon center, plus chopsticks.
            rig.rod(
                out,
                BLACK,
                Vec3::new(0.54, y - 0.08, z - 0.08),
                Vec3::new(0.54, y - 0.08, z + 0.08),
                0.19,
            );
            rig.rod(
                out,
                WHITE,
                Vec3::new(0.54, y - 0.08, z - 0.09),
                Vec3::new(0.54, y - 0.08, z + 0.09),
                0.15,
            );
            rig.rod(
                out,
                ORANGE,
                Vec3::new(0.54, y - 0.08, z - 0.10),
                Vec3::new(0.54, y - 0.08, z + 0.10),
                0.075,
            );
            rig.rod(
                out,
                WOOD,
                Vec3::new(0.36, y + 0.16, z),
                Vec3::new(0.76, y + 0.22, z),
                0.016,
            );
        }
        _ => {}
    }
}

fn restaurant_prop_b(
    out: &mut HashMap<[u8; 3], Builder>,
    rig: &Rig,
    y: f32,
    z: f32,
    prop: ShopProp,
) {
    rig.bracket(out, y + 0.24, z);
    match prop {
        ShopProp::CurryPot => {
            // Hanging brass/copper handi vessel with rim and lid finial.
            rig.rod(
                out,
                BRASS,
                Vec3::new(0.54, y - 0.22, z),
                Vec3::new(0.54, y - 0.04, z),
                0.18,
            );
            rig.rod(
                out,
                TERRACOTTA,
                Vec3::new(0.54, y - 0.04, z),
                Vec3::new(0.54, y + 0.04, z),
                0.15,
            );
            rig.rod(
                out,
                BRASS,
                Vec3::new(0.54, y + 0.04, z),
                Vec3::new(0.54, y + 0.10, z),
                0.11,
            );
            rig.rod(
                out,
                BRASS,
                Vec3::new(0.54, y + 0.10, z),
                Vec3::new(0.54, y + 0.18, z),
                0.04,
            );
        }
        ShopProp::ChefCloche => {
            // Polished domed silver serving cloche on a wide platter.
            rig.rod(
                out,
                CHROME,
                Vec3::new(0.54, y - 0.16, z),
                Vec3::new(0.54, y - 0.11, z),
                0.24,
            );
            rig.rod(
                out,
                SILVER,
                Vec3::new(0.54, y - 0.11, z),
                Vec3::new(0.54, y + 0.04, z),
                0.19,
            );
            rig.rod(
                out,
                CHROME,
                Vec3::new(0.54, y + 0.04, z),
                Vec3::new(0.54, y + 0.12, z),
                0.11,
            );
            rig.rod(
                out,
                BRASS,
                Vec3::new(0.54, y + 0.12, z),
                Vec3::new(0.54, y + 0.20, z),
                0.045,
            );
        }
        ShopProp::SandwichSign => {
            // Layered long sub/baguette roll with fillings.
            rig.box_at(
                out,
                BUN,
                Vec3::new(0.54, y - 0.14, z),
                Vec3::new(0.46, 0.09, 0.14),
            );
            rig.box_at(
                out,
                PATTY,
                Vec3::new(0.54, y - 0.07, z),
                Vec3::new(0.42, 0.06, 0.13),
            );
            rig.box_at(
                out,
                YELLOW,
                Vec3::new(0.54, y - 0.02, z),
                Vec3::new(0.40, 0.04, 0.14),
            );
            rig.box_at(
                out,
                GREEN,
                Vec3::new(0.54, y + 0.03, z),
                Vec3::new(0.43, 0.05, 0.15),
            );
            rig.box_at(
                out,
                RED,
                Vec3::new(0.54, y + 0.07, z),
                Vec3::new(0.38, 0.04, 0.13),
            );
            rig.box_at(
                out,
                BUN,
                Vec3::new(0.54, y + 0.13, z),
                Vec3::new(0.46, 0.09, 0.14),
            );
        }
        ShopProp::DimSumBasket => {
            // Two stacked bamboo steamer tiers with dark rim bands.
            for tier in 0..2 {
                let y0 = y - 0.20 + tier as f32 * 0.16;
                rig.rod(
                    out,
                    OCHRE,
                    Vec3::new(0.54, y0, z),
                    Vec3::new(0.54, y0 + 0.13, z),
                    0.18,
                );
                rig.rod(
                    out,
                    DARK_WOOD,
                    Vec3::new(0.54, y0 + 0.13, z),
                    Vec3::new(0.54, y0 + 0.16, z),
                    0.19,
                );
            }
            for dx in [-0.07, 0.07] {
                rig.rod(
                    out,
                    WHITE,
                    Vec3::new(0.54 + dx, y + 0.10, z),
                    Vec3::new(0.54 + dx, y + 0.19, z),
                    0.06,
                );
            }
        }
        _ => {}
    }
}

/// How far (m) a patio's railing stands out from its shop's wall, and where it begins there.
pub(crate) const PATIO_OUT_M: f32 = 1.92;
const PATIO_IN_M: f32 = 0.28;

/// The ends of the patio of a shop `width` m wide, along its wall from the shop's middle.
pub(crate) fn patio_ends(width: f32) -> [f32; 2] {
    let lo = -width * 0.5 + 0.18;
    [lo, (width * 0.5 - 1.26).max(lo + 1.2)]
}

/// Points of the pavement that the patio of the shopfront at `at` takes up, at most half a metre
/// apart and its corners among them.
pub fn patio_spots(at: Vec3, facing: f32, width: f32) -> impl Iterator<Item = Vec3> {
    let along = patio_ends(width);
    let spread = |[from, to]: [f32; 2]| {
        let steps = ((to - from) / 0.5).ceil();
        (0..=steps as u32).map(move |i| from + (to - from) * i as f32 / steps)
    };
    spread([PATIO_IN_M, PATIO_OUT_M])
        .flat_map(move |x| spread(along).map(move |z| at + turn(facing) * Vec3::new(x, 0.0, z)))
}

/// Builds sidewalk patio seating (perimeter railing, corner planters, bistro tables, chairs, and
/// optional parasols) in front of the display window, leaving the doorway on `+z` clear.
pub(super) fn patio_model(
    out: &mut HashMap<[u8; 3], Builder>,
    at: Vec3,
    facing: f32,
    width: f32,
    awning: Option<[u8; 3]>,
    shop_id: u16,
) {
    let rig = Rig {
        at,
        rot: turn(facing),
    };
    let (x_in, x_out) = (PATIO_IN_M, PATIO_OUT_M);
    let [z_lo, z_hi] = patio_ends(width);
    patio_railing(out, &rig, x_in, x_out, z_lo, z_hi);

    let z_mid = (z_lo + z_hi) * 0.5;
    let tables: &[f32] = if z_hi - z_lo >= 2.7 {
        &[z_mid - 0.76, z_mid + 0.76]
    } else {
        &[z_mid]
    };
    let table_top = if shop_id.is_multiple_of(2) {
        WOOD
    } else {
        WHITE
    };
    let has_parasol = shop_id % 3 != 2;
    let canopy = awning.unwrap_or(LINEN);
    for &zt in tables {
        patio_table_set(out, &rig, 1.32, zt, table_top, canopy, has_parasol);
    }
}

fn patio_railing(
    out: &mut HashMap<[u8; 3], Builder>,
    rig: &Rig,
    x_in: f32,
    x_out: f32,
    z_lo: f32,
    z_hi: f32,
) {
    let z_mid = (z_lo + z_hi) * 0.5;
    for ry in [0.36_f32, 0.78_f32] {
        // Front rail parallel to storefront
        rig.rod(
            out,
            IRON,
            Vec3::new(x_out, ry, z_lo),
            Vec3::new(x_out, ry, z_hi),
            0.022,
        );
        // Side return rails
        for rz in [z_lo, z_hi] {
            rig.rod(
                out,
                IRON,
                Vec3::new(x_in, ry, rz),
                Vec3::new(x_out, ry, rz),
                0.022,
            );
        }
    }
    for (px, pz) in [
        (x_in, z_lo),
        (x_out, z_lo),
        (x_out, z_mid),
        (x_out, z_hi),
        (x_in, z_hi),
    ] {
        rig.rod(
            out,
            IRON,
            Vec3::new(px, 0.0, pz),
            Vec3::new(px, 0.80, pz),
            0.028,
        );
    }
    // Corner planter boxes with layered greenery
    for pz in [z_lo + 0.10, z_hi - 0.10] {
        let px = x_out - 0.10;
        rig.box_at(
            out,
            TERRACOTTA,
            Vec3::new(px, 0.20, pz),
            Vec3::new(0.30, 0.40, 0.30),
        );
        rig.rod(
            out,
            [52, 118, 56],
            Vec3::new(px, 0.40, pz),
            Vec3::new(px, 0.62, pz),
            0.16,
        );
        rig.rod(
            out,
            [74, 146, 62],
            Vec3::new(px, 0.58, pz),
            Vec3::new(px, 0.76, pz),
            0.11,
        );
    }
}

fn patio_table_set(
    out: &mut HashMap<[u8; 3], Builder>,
    rig: &Rig,
    x_tab: f32,
    z_tab: f32,
    top_colour: [u8; 3],
    canopy_colour: [u8; 3],
    has_parasol: bool,
) {
    // Table base, pedestal, and round tabletop
    rig.rod(
        out,
        IRON,
        Vec3::new(x_tab, 0.0, z_tab),
        Vec3::new(x_tab, 0.05, z_tab),
        0.19,
    );
    rig.rod(
        out,
        IRON,
        Vec3::new(x_tab, 0.05, z_tab),
        Vec3::new(x_tab, 0.72, z_tab),
        0.032,
    );
    rig.rod(
        out,
        top_colour,
        Vec3::new(x_tab, 0.72, z_tab),
        Vec3::new(x_tab, 0.76, z_tab),
        0.33,
    );
    // Two bistro chairs facing each other across the table
    for dir in [-1.0_f32, 1.0_f32] {
        let zc = z_tab + dir * 0.46;
        rig.box_at(
            out,
            DARK_WOOD,
            Vec3::new(x_tab, 0.44, zc),
            Vec3::new(0.28, 0.04, 0.26),
        );
        for (dx, dz) in [(-0.10, -0.09), (0.10, -0.09), (-0.10, 0.09), (0.10, 0.09)] {
            rig.rod(
                out,
                IRON,
                Vec3::new(x_tab + dx, 0.0, zc + dz),
                Vec3::new(x_tab + dx, 0.44, zc + dz),
                0.015,
            );
        }
        rig.box_at(
            out,
            DARK_WOOD,
            Vec3::new(x_tab, 0.62, z_tab + dir * 0.59),
            Vec3::new(0.28, 0.34, 0.035),
        );
    }
    if has_parasol {
        let xp = 1.35_f32;
        rig.rod(
            out,
            IRON,
            Vec3::new(xp, 0.76, z_tab),
            Vec3::new(xp, 2.18, z_tab),
            0.022,
        );
        rig.rod(
            out,
            canopy_colour,
            Vec3::new(xp, 2.02, z_tab),
            Vec3::new(xp, 2.12, z_tab),
            0.44,
        );
        rig.rod(
            out,
            WHITE,
            Vec3::new(xp, 2.12, z_tab),
            Vec3::new(xp, 2.22, z_tab),
            0.24,
        );
    }
}
