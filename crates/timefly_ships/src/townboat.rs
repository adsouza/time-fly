//! The small boats of canal towns ([`super::craft`]): Bruges's open tour boats, the boats with a
//! black awning of the towns south of the Yangtze, the sampans of Damnoen Saduak's market, and the
//! long varnished launches that are the buses of Tigre's delta.

use crate::prelude::*;
use timefly_core::maritime::Hull;
use timefly_geom::{oval, taper};

use super::company::Berth;
use super::craft::{Craft, FLOOR_M, Lines, RowerAt, Yard};
use super::crew::Dress;
use super::pose::KitHeights;
use timefly_core::deep_time::CalendarYear;
use timefly_people::figure::Clothes;
use timefly_people::{Folk, Hat, Headgear, Skins};

/// The kinds of boat here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Tour,
    Awning,
    Sampan,
    Launch,
}

impl Kind {
    pub fn is_motor(self) -> bool {
        matches!(self, Kind::Tour | Kind::Launch)
    }
}

/// The kind of `type_id`; `None` for a type that isn't here.
pub fn kind(type_id: &str) -> Option<Kind> {
    Some(match type_id {
        "bruges-tour-boat" => Kind::Tour,
        "black-awning-boat" => Kind::Awning,
        "market-sampan" => Kind::Sampan,
        "delta-launch" => Kind::Launch,
        _ => return None,
    })
}

const GREEN: [u8; 3] = [28, 62, 50];
const CREAM: [u8; 3] = [226, 220, 202];
const TEAK: [u8; 3] = [134, 86, 48];
const VARNISH: [u8; 3] = [124, 70, 34];
const DARK_WOOD: [u8; 3] = [66, 48, 36];
const BLEACHED: [u8; 3] = [146, 122, 94];
const PITCH: [u8; 3] = [34, 32, 31];
const BAMBOO: [u8; 3] = [176, 146, 88];
const STRAW: [u8; 3] = [214, 186, 120];
const INDIGO: [u8; 3] = [44, 62, 104];
const STEEL: [u8; 3] = [170, 174, 178];
const GLASS: [u8; 3] = [42, 54, 60];
const DARK: [u8; 3] = [26, 26, 28];

/// The boat of `type_id` with this hull; `None` for another type.
pub fn craft(type_id: &str, hull: &Hull) -> Option<Craft> {
    let base = Lines {
        half_length_m: hull.length_m as f32 / 2.0,
        half_beam_m: hull.beam_m as f32 / 2.0,
        draft_m: hull.draft_m as f32,
        side_m: 0.4,
        rise_m: [0.1, 0.2],
        rise_power: 2.4,
        rocker_m: [hull.draft_m as f32 * 0.8; 2],
        fullness: 3.0,
        floor: 0.7,
        lopsided_m: 0.0,
        square: [0.0; 2],
    };
    Some(match kind(type_id)? {
        Kind::Tour => tour(base),
        Kind::Awning => awning(base),
        Kind::Sampan => sampan(base),
        Kind::Launch => launch(base),
    })
}

/// Rows of benches across an open well, a wheel and a motor's casing astern.
fn tour(base: Lines) -> Craft {
    let l = Lines {
        side_m: 0.62,
        rise_m: [0.04, 0.22],
        fullness: 4.4,
        square: [0.78, 0.0],
        ..base
    };
    let mut yard = Yard::default();
    l.skin(yard.gloss.of(GREEN));
    l.band(yard.gloss.of(CREAM), [0.78, 0.92], 0.012);
    l.well(yard.matte.of(BLEACHED), -0.96, 0.74);
    l.deck(yard.gloss.of(TEAK), 0.74, 1.0, 0.04);
    l.rail(yard.gloss.of(TEAK), -1.0, 0.98, 0.09, 0.05);
    let bench = |yard: &mut Yard, u: f32| {
        let half = l.half_m(u) - 0.1;
        let at = Vec3::new(l.x(u), FLOOR_M, 0.0);
        let wood = yard.gloss.of(TEAK);
        let mut plank = |up: f32, back: f32, high: f32, deep: f32| {
            wood.cuboid(
                at + Vec3::new(-back, up, 0.0),
                Vec3::new(deep, high, 2.0 * half),
                Quat::IDENTITY,
            );
        };
        plank(0.42, 0.0, 0.04, 0.36);
        plank(0.66, 0.2, 0.09, 0.03);
        plank(0.8, 0.22, 0.09, 0.03);
        plank(0.2, 0.0, 0.4, 0.05);
        let abreast = (2.0 * half / 0.56) as usize;
        yard.company.berths.extend((0..abreast).map(|n| Berth {
            at: at + Vec3::new(0.0, 0.44, (n as f32 - (abreast as f32 - 1.0) / 2.0) * 0.56),
            yaw: 0.0,
            drop_m: 0.09 - 0.44,
        }));
    };
    for k in 0..8 {
        bench(&mut yard, -0.58 + 0.16 * k as f32);
    }
    yard.company.share = 0.45;
    // The motor's casing, and the wheel beside it.
    yard.gloss.of(CREAM).cuboid(
        Vec3::new(l.x(-0.86), FLOOR_M + 0.3, 0.2),
        Vec3::new(0.7, 0.6, 0.8),
        Quat::IDENTITY,
    );
    let post = Vec3::new(l.x(-0.72), FLOOR_M, -0.45);
    yard.gloss.of(TEAK).cuboid(
        post + Vec3::Y * 0.45,
        Vec3::new(0.22, 0.9, 0.42),
        Quat::IDENTITY,
    );
    let hub = post + Vec3::new(-0.16, 0.86, 0.0);
    taper(yard.metal.of(STEEL), hub, hub - Vec3::X * 0.03, 0.17, 0.17);
    // A short flagstaff at the stern.
    let staff = Vec3::new(l.x(-0.99), l.sheer_m(-1.0), 0.0);
    yard.metal
        .of(STEEL)
        .prism(staff, staff + Vec3::new(-0.12, 0.75, 0.0), 0.014);
    let heights = KitHeights {
        deck_m: l.side_m,
        top_m: l.side_m + 0.75,
        top_x_m: l.x(-0.99),
    };
    yard.launch(&l, [70, 40, 34], heights, Vec::new())
}

/// A vault of matting from side to side between stations `ends`, `high` over the sheer: its outside
/// in `cloth` with a pale hem at both ends, its inside in `lining`.
pub(super) fn vault(
    yard: &mut Yard,
    l: &Lines,
    ends: [f32; 2],
    high: f32,
    [cloth, hem, lining]: [[u8; 3]; 3],
) {
    let hoop = |x: f32, t: f32, grow: f32| {
        let turn = std::f32::consts::PI * t;
        let half = l.half_m(x / l.half_length_m) + 0.02 + grow;
        let foot = l.sheer_m(x / l.half_length_m) - 0.03;
        Vec3::new(
            x,
            foot + (high + grow) * turn.sin().powf(0.75),
            -half * turn.cos(),
        )
    };
    let [from, to] = ends.map(|u| l.x(u));
    let rim = 0.12;
    for (a, b, colour, grow) in [
        (from, from + rim, hem, 0.012),
        (from + rim, to - rim, cloth, 0.0),
        (to - rim, to, hem, 0.012),
    ] {
        yard.matte
            .of(colour)
            .sheet(14, 4, |s, t| hoop(a + (b - a) * s, t, grow));
        yard.matte
            .of(lining)
            .sheet(14, 4, |s, t| hoop(b + (a - b) * s, t, -0.015));
    }
}

/// Where someone stands to row at the stern of a small boat, with the crutch `stand_m` high.
fn stern_rower(yard: &mut Yard, l: &Lines, [feet, crutch]: [f32; 2], stand_m: f32) -> RowerAt {
    let side = -1.0;
    let foot = l.at(crutch, side, 1.0, 0.04);
    let top = Vec3::new(foot.x, l.side_m + stand_m, foot.z);
    taper(yard.matte.of(BLEACHED), foot, top, 0.035, 0.03);
    RowerAt {
        feet: Vec3::new(l.x(feet), l.sheer_m(feet) - 0.02, 0.0),
        crutch: top,
        side,
    }
}

/// A low boat of dark planks under black mats, rowed from the stern.
fn awning(base: Lines) -> Craft {
    let l = Lines {
        side_m: 0.42,
        rise_m: [0.26, 0.3],
        fullness: 3.6,
        square: [0.42, 0.36],
        ..base
    };
    let mut yard = Yard::default();
    l.skin(yard.matte.of(DARK_WOOD));
    l.band(yard.matte.of(PITCH), [0.52, 0.6], 0.01);
    l.well(yard.matte.of(BLEACHED), -0.5, 0.62);
    l.deck(yard.matte.of(BLEACHED), 0.62, 1.0, 0.0);
    l.deck(yard.matte.of(BLEACHED), -1.0, -0.5, 0.0);
    l.rail(yard.matte.of(DARK_WOOD), -1.0, 1.0, 0.07, 0.04);
    vault(
        &mut yard,
        &l,
        [-0.44, 0.46],
        1.18,
        [PITCH, BAMBOO, [96, 78, 54]],
    );
    // A bench along each side under it, and a low table.
    for side in [-1.0, 1.0] {
        yard.matte.of(BLEACHED).cuboid(
            Vec3::new(0.0, FLOOR_M + 0.36, side * (l.half_beam_m - 0.26)),
            Vec3::new(0.8 * l.half_length_m, 0.05, 0.3),
            Quat::IDENTITY,
        );
    }
    yard.matte.of(DARK_WOOD).cuboid(
        Vec3::new(0.1, FLOOR_M + 0.42, 0.0),
        Vec3::new(1.2, 0.05, 0.34),
        Quat::IDENTITY,
    );
    let rower = stern_rower(&mut yard, &l, [-0.74, -0.58], 0.62);
    let dress = Dress {
        clothes: Clothes {
            belt: [40, 44, 58],
            ..Clothes::new(INDIGO, [40, 44, 58], [30, 27, 26])
        },
        worn: Headgear::new(Hat::Cone, STRAW),
        folk: Folk {
            skin: Skins::of([0, 40]),
            ..Folk::everyone(CalendarYear(1991))
        },
    };
    let heights = KitHeights {
        deck_m: l.side_m,
        top_m: rower.feet.y + 1.9,
        top_x_m: rower.feet.x,
    };
    let crew = rower.limbs(&dress, BLEACHED).into();
    yard.launch(&l, PITCH, heights, crew)
}

/// A slim open boat full of fruit and vegetables, rowed standing at the stern.
fn sampan(base: Lines) -> Craft {
    let l = Lines {
        side_m: 0.3,
        rise_m: [0.24, 0.3],
        fullness: 2.3,
        square: [0.2, 0.12],
        ..base
    };
    let mut yard = Yard::default();
    l.skin(yard.matte.of(TEAK));
    l.well(yard.matte.of(BLEACHED), -0.52, 0.72);
    l.deck(yard.matte.of(BLEACHED), 0.72, 1.0, 0.0);
    l.deck(yard.matte.of(BLEACHED), -1.0, -0.52, 0.0);
    l.rail(yard.matte.of(DARK_WOOD), -1.0, 1.0, 0.05, 0.025);
    // Shallow baskets, each heaped with one thing.
    let heaps: [[u8; 3]; 6] = [
        [232, 178, 40],
        [96, 142, 48],
        [206, 58, 44],
        [226, 118, 34],
        [150, 178, 72],
        [122, 44, 82],
    ];
    for (k, colour) in heaps.into_iter().enumerate() {
        let u = -0.36 + 0.19 * k as f32;
        let r = (l.half_m(u) - 0.09).min(0.36);
        let at = Vec3::new(l.x(u), FLOOR_M, 0.0);
        taper(yard.matte.of(BAMBOO), at, at + Vec3::Y * 0.17, 0.8 * r, r);
        oval(
            yard.matte.of(colour),
            at + Vec3::Y * 0.17,
            Vec3::new(0.86 * r, 0.13, 0.86 * r),
        );
    }
    let rower = stern_rower(&mut yard, &l, [-0.72, -0.5], 0.78);
    let dress = Dress {
        clothes: Clothes {
            belt: [150, 44, 48],
            sleeves: 0.6,
            ..Clothes::new([36, 60, 112], [38, 40, 48], [122, 84, 52])
        },
        worn: Headgear::new(Hat::Cone, STRAW),
        folk: Folk {
            skin: Skins::of([15, 60]),
            ..Folk::everyone(CalendarYear::PRESENT).women(0.8)
        },
    };
    let heights = KitHeights {
        deck_m: l.side_m,
        top_m: rower.feet.y + 1.9,
        top_x_m: rower.feet.x,
    };
    let crew = rower.limbs(&dress, BLEACHED).into();
    yard.launch(&l, DARK_WOOD, heights, crew)
}

/// A long varnished launch: one low saloon with a row of windows under a cambered roof.
fn launch(base: Lines) -> Craft {
    let l = Lines {
        side_m: 0.72,
        rise_m: [0.06, 0.42],
        fullness: 4.2,
        square: [0.66, 0.0],
        ..base
    };
    let mut yard = Yard::default();
    l.skin(yard.gloss.of(VARNISH));
    l.band(yard.gloss.of(CREAM), [0.3, 0.42], 0.012);
    l.deck(yard.gloss.of(TEAK), -1.0, 1.0, 0.04);
    l.rail(yard.gloss.of(DARK), -1.0, 1.0, 0.07, 0.05);
    let (from, to) = (l.x(-0.84), l.x(0.5));
    let half = l.half_beam_m - 0.34;
    let (foot, eaves) = (l.side_m, l.side_m + 1.32);
    let middle = (from + to) / 2.0;
    yard.gloss.of(VARNISH).cuboid(
        Vec3::new(middle, (foot + eaves) / 2.0, 0.0),
        Vec3::new(to - from, eaves - foot, 2.0 * half),
        Quat::IDENTITY,
    );
    let panes = 11;
    let pane = (to - from) / panes as f32;
    for side in [-1.0, 1.0] {
        for k in 0..panes {
            let at = Vec3::new(from + (k as f32 + 0.5) * pane, foot + 0.86, side * half);
            let size = Vec3::new(pane - 0.13, 0.58, 0.04);
            yard.gloss.of(GLASS).cuboid(at, size, Quat::IDENTITY);
        }
    }
    // The windscreen, in two panes.
    for side in [-0.5, 0.5] {
        yard.gloss.of(GLASS).cuboid(
            Vec3::new(to, foot + 0.86, side * half),
            Vec3::new(0.04, 0.58, 0.84 * half),
            Quat::IDENTITY,
        );
    }
    let (a, b) = (from - 0.5, to + 0.35);
    let out = half + 0.12;
    let camber = |side: f32| eaves + 0.2 * (1.0 - side * side);
    let roof = yard.gloss.of(CREAM);
    roof.sheet(8, 1, |s, t| {
        let side = 2.0 * t - 1.0;
        Vec3::new(a + (b - a) * s, camber(side) + 0.05, side * out)
    });
    roof.sheet(8, 1, |s, t| {
        let side = 1.0 - 2.0 * t;
        Vec3::new(a + (b - a) * s, camber(side), side * out)
    });
    for x in [a, b] {
        roof.cuboid(
            Vec3::new(x, eaves + 0.08, 0.0),
            Vec3::new(0.05, 0.16, 2.0 * out - 0.1),
            Quat::IDENTITY,
        );
    }
    // A rack of baggage on it, and the rail that holds it.
    let deck = eaves + 0.25;
    for (k, colour) in [TEAK, INDIGO, STRAW, [120, 124, 120]]
        .into_iter()
        .enumerate()
    {
        yard.matte.of(colour).cuboid(
            Vec3::new(middle - 2.0 + 0.95 * k as f32, deck + 0.16, 0.1),
            Vec3::new(0.72, 0.34, 0.95),
            Quat::from_rotation_y(0.1 * k as f32),
        );
    }
    let rails = yard.metal.of(STEEL);
    for side in [-1.0, 1.0] {
        let z = side * 0.78 * out;
        let y = deck + 0.3;
        rails.prism(
            Vec3::new(middle - 2.8, y, z),
            Vec3::new(middle + 1.8, y, z),
            0.018,
        );
        for k in 0..5 {
            let x = middle - 2.8 + 1.15 * k as f32;
            rails.prism(Vec3::new(x, deck - 0.12, z), Vec3::new(x, y, z), 0.016);
        }
    }
    let heights = KitHeights {
        deck_m: eaves,
        top_m: deck + 0.34,
        top_x_m: middle,
    };
    yard.launch(&l, [120, 42, 34], heights, Vec::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Someone standing at the stern is clear of the awning over the middle.
    #[test]
    fn the_rower_stands_clear_of_the_awning() {
        let hull = Hull {
            length_m: 7.2,
            beam_m: 1.7,
            draft_m: 0.25,
        };
        let craft = craft("black-awning-boat", &hull).expect("a boat");
        let feet = craft.heights.top_x_m;
        assert!(feet < -0.44 * 3.6 - 0.6, "{feet}");
    }
}
