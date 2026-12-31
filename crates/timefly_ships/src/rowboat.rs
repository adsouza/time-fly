//! The rowing boats of park lakes, each with someone sculling it ([`super::craft`]): varnished skiffs
//! until about 1950, then broad boats of metal or plastic in the lake's own colours.

use crate::prelude::*;
use timefly_core::maritime::Hull;
use timefly_geom::{Builder, taper};

use super::below::painted;
use super::company::{Berth, Company};
use super::craft::{Craft, FLOOR_M, Finish, Layers, Lines, Sculler, linear};
use super::crew::Dress;
use super::pose::KitHeights;
use timefly_core::deep_time::CalendarYear;
use timefly_people::figure::Clothes;
use timefly_people::{Folk, Hat, Headgear, Logo, Skins};

/// How a type of rowing boat looks.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    hull: [u8; 3],
    inside: [u8; 3],
    gunwale: [u8; 3],
    thwarts: [u8; 3],
    /// Whether its planks overlap (clinker), and it is narrow and sharp.
    planked: bool,
    dress: Dress,
}

const VARNISH: [u8; 3] = [134, 84, 44];
const SEAM: [u8; 3] = [92, 54, 28];
const OAK: [u8; 3] = [168, 122, 72];
const SPRUCE: [u8; 3] = [196, 160, 108];
const IRON: [u8; 3] = [120, 122, 124];
const WHITE: [u8; 3] = [228, 228, 222];
const STRAW: [u8; 3] = [222, 196, 132];
const NAVY: [u8; 3] = [36, 46, 78];
const DENIM: [u8; 3] = [62, 82, 112];

/// The look of `type_id`; `None` for a type that isn't a rowing boat.
pub fn look(type_id: &str) -> Option<Look> {
    let today = |shirt, skin| Dress {
        clothes: Clothes {
            belt: [52, 40, 32],
            sleeves: 0.35,
            logo: Some(Logo::TimeFly),
            ..Clothes::new(shirt, DENIM, [226, 226, 224])
        },
        worn: Headgear::BARE,
        folk: Folk {
            skin: Skins::of(skin),
            ..Folk::everyone(CalendarYear::PRESENT)
        },
    };
    Some(match type_id {
        "pleasure-skiff" => Look {
            hull: VARNISH,
            inside: OAK,
            gunwale: SEAM,
            thwarts: OAK,
            planked: true,
            dress: Dress {
                clothes: Clothes {
                    belt: [52, 44, 40],
                    sleeves: 0.55,
                    ..Clothes::new(WHITE, [92, 88, 82], [30, 27, 26])
                },
                worn: Headgear::new(Hat::Boater, STRAW).banded(NAVY),
                folk: Folk {
                    skin: Skins::of([0, 24]),
                    ..Folk::everyone(CalendarYear(1900))
                },
            },
        },
        "central-park-rowing-boat" => Look {
            hull: [176, 182, 184],
            inside: [150, 156, 158],
            gunwale: [46, 96, 66],
            thwarts: [190, 194, 194],
            planked: false,
            dress: today([186, 62, 52], [0, 100]),
        },
        "retiro-rowing-boat" => Look {
            hull: [36, 92, 158],
            inside: WHITE,
            gunwale: WHITE,
            thwarts: [206, 208, 206],
            planked: false,
            dress: today([226, 214, 178], [0, 70]),
        },
        "serpentine-rowing-boat" => Look {
            hull: [38, 92, 66],
            inside: [206, 204, 192],
            gunwale: WHITE,
            thwarts: OAK,
            planked: false,
            dress: today([84, 124, 160], [0, 100]),
        },
        "takachiho-rowing-boat" => Look {
            hull: [132, 184, 204],
            inside: WHITE,
            gunwale: [44, 98, 140],
            thwarts: [206, 208, 206],
            planked: false,
            dress: today([214, 150, 60], [0, 80]),
        },
        _ => return None,
    })
}

/// The open well's ends, as stations.
const WELL: [f32; 2] = [-0.97, 0.78];
/// The thwarts, as stations: the rower's amidships, the stern's for company, and the bow's.
const THWARTS: [f32; 3] = [-0.68, 0.06, 0.52];
/// How high (m) a thwart is over the waterline.
const THWART_M: f32 = 0.33;
/// How far (m) astern of the rower's hips the oars turn, and how high over the gunwale.
const PINS_ASTERN_M: f32 = 0.3;
const PIN_M: f32 = 0.08;

fn lines(look: &Look, hull: &Hull) -> Lines {
    Lines {
        half_length_m: hull.length_m as f32 / 2.0,
        half_beam_m: hull.beam_m as f32 / 2.0,
        draft_m: hull.draft_m as f32,
        side_m: 0.38,
        rise_m: if look.planked {
            [0.1, 0.24]
        } else {
            [0.03, 0.14]
        },
        rise_power: 2.2,
        rocker_m: [0.12, 0.14],
        fullness: if look.planked { 2.2 } else { 2.9 },
        floor: 0.68,
        lopsided_m: 0.0,
        square: [if look.planked { 0.5 } else { 0.72 }, 0.0],
    }
}

/// The rowing boat of `type_id` with this hull; `None` for another type.
pub fn craft(type_id: &str, hull: &Hull) -> Option<Craft> {
    let look = look(type_id)?;
    let l = lines(&look, hull);
    let (mut gloss, mut matte, mut metal) =
        (Layers::default(), Layers::default(), Layers::default());
    l.skin(gloss.of(look.hull));
    if look.planked {
        for up in [0.42, 0.62, 0.8] {
            l.band(gloss.of(SEAM), [up, up + 0.035], 0.006);
        }
    }
    l.well(matte.of(look.inside), WELL[0], WELL[1]);
    l.deck(gloss.of(look.gunwale), WELL[1], 1.0, 0.02);
    l.rail(gloss.of(look.gunwale), -1.0, 0.98, 0.05, 0.025);
    // Along the top of the transom.
    let quarter = l.at(-1.0, 1.0, 1.0, 0.0);
    gloss.of(look.gunwale).cuboid(
        Vec3::new(quarter.x + 0.03, quarter.y + 0.01, 0.0),
        Vec3::new(0.06, 0.04, 2.0 * quarter.z),
        Quat::IDENTITY,
    );
    for u in THWARTS {
        let up = (THWART_M - l.bottom_m(u)) / (l.sheer_m(u) - l.bottom_m(u));
        let half = l.at(u, 1.0, up, 0.03).z;
        matte.of(look.thwarts).cuboid(
            Vec3::new(l.x(u), THWART_M - 0.015, 0.0),
            Vec3::new(0.26, 0.03, 2.0 * half),
            Quat::IDENTITY,
        );
    }
    let hips = Vec3::new(l.x(THWARTS[1]), THWART_M + 0.09, 0.0);
    let pins_at = (hips.x - PINS_ASTERN_M) / l.half_length_m;
    let gunwale = l.at(pins_at, 1.0, 1.0, 0.02);
    let pin = gunwale + Vec3::Y * PIN_M;
    for side in [-1.0, 1.0] {
        let aboard = |p: Vec3| p * Vec3::new(1.0, 1.0, side);
        taper(
            metal.of(IRON),
            aboard(gunwale - Vec3::Y * 0.03),
            aboard(pin),
            0.016,
            0.024,
        );
    }
    let sculler = Sculler {
        hips,
        pin,
        floor_m: FLOOR_M,
    };
    let mut below = Builder::default();
    l.skin(&mut below);
    let body = [
        (Finish::Gloss, gloss.mesh()),
        (Finish::Matte, matte.mesh()),
        (Finish::Metal, metal.mesh()),
    ];
    Some(Craft {
        body: body
            .into_iter()
            .filter_map(|(f, m)| Some((f, m?)))
            .collect(),
        below: painted(&below, |_| linear(look.hull)),
        heights: KitHeights {
            deck_m: l.side_m,
            top_m: hips.y + 0.9,
            top_x_m: hips.x,
        },
        crew: sculler.limbs(&look.dress, if look.planked { SPRUCE } else { OAK }),
        // Company in the stern, facing the rower.
        company: Company {
            berths: vec![Berth {
                at: Vec3::new(l.x(THWARTS[0]) + 0.02, THWART_M, 0.0),
                yaw: 0.0,
                drop_m: FLOOR_M + 0.09 - THWART_M,
            }],
            share: 0.6,
        },
        exhaust: Vec::new(),
        wheels: None,
    })
}
