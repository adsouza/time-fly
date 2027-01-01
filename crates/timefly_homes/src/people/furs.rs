//! What those who live by hunting and gathering wear: hides and furs, as many as their climate
//! asks for, and sewn to fit only since there have been needles.
//!
//! The oldest needles with eyes are about 40,000 years old, from Denisova Cave in the Altai, and
//! reached the Caucasus and East Asia in the next few thousand years and Europe by 26,000; awls
//! that could join hides more loosely are known in Europe from 45,000 years ago. Before, furs
//! were draped and tied (Gilligan et al. 2024, "Paleolithic eyed needles and the evolution of
//! dress", Science Advances 10, eadp2887).

use timefly_core::culture::hominins::Hominin;
use timefly_core::deep_time::YearCe;
use timefly_people::figure::{Clothes, FUR};
use timefly_people::{Build, Hat, Headgear, Look, Rgb, Surface};

use super::dress::Dress;
use crate::style::{Dice, Style, Tradition, Warmth};

/// From when on coats, hoods and boots are sewn.
const SEWN_FROM: YearCe = YearCe(-43_000.0);

/// Tanned hides, some smoked or worn dark and some rubbed with red ochre.
const HIDE: &[Rgb] = &[
    [150, 108, 68],
    [176, 136, 92],
    [122, 84, 54],
    [206, 178, 136],
    [142, 86, 62],
    [98, 76, 58],
];
/// Reindeer, bear, wolf and fox.
const PELT: &[Rgb] = &[[112, 86, 62], [84, 62, 46], [142, 132, 120], [150, 96, 56]];
/// The long fur of a ruff: wolf, fox and hare.
const RUFF: &[Rgb] = &[[196, 184, 166], [160, 148, 134], [226, 218, 204]];
/// The skins of seals and caribou, as they are sewn in the Arctic.
const PARKA: &[Rgb] = &[[214, 200, 176], [150, 118, 86], [178, 152, 118]];
const SOLES: Rgb = [92, 66, 44];

/// Until when those of the forests and the ice are dressed in hides: by then most bought cloth.
pub(super) const CLOTH_FROM: YearCe = YearCe(1900.0);

/// Whether those of a home of `style` wear hides and furs.
pub(super) fn worn_in(style: &Style) -> bool {
    use Tradition as T;
    matches!(style.tradition, T::Camp | T::Woodland | T::Arctic) && style.year < CLOTH_FROM
}

pub(super) fn sewn(style: &Style) -> bool {
    style.year >= SEWN_FROM && matches!(style.hominin, Hominin::Sapiens | Hominin::Denisovan)
}

/// What the person of `look` has on under a roof.
pub(super) fn dress(look: &Look, style: &Style, dice: &mut Dice) -> Dress {
    let (hide, legs) = (dice.pick(HIDE), dice.pick(HIDE));
    let mending = dice.pick(HIDE);
    let woman = look.build == Build::Woman;
    let base = Clothes {
        legs: 0.85,
        ..Clothes::new(hide, legs, look.skin())
    };
    let bare = |clothes| Dress {
        clothes,
        skirt: None,
        apron: None,
        worn: Headgear::BARE,
        mending,
    };
    match (style.warmth, sewn(style)) {
        // A coat with its fur turned in, trousers and high boots.
        (Warmth::Bitter, true) => {
            let arctic = style.tradition == Tradition::Arctic;
            bare(Clothes {
                shirt: dice.pick(if arctic { PARKA } else { HIDE }),
                shoes: SOLES,
                sleeves: 0.93,
                legs: 1.0,
                fur: Some(dice.pick(RUFF)),
                boots: 0.36,
                bulk: 0.013,
                ..base
            })
        }
        (Warmth::Cold, true) => bare(Clothes {
            shoes: SOLES,
            sleeves: 0.93,
            legs: 1.0,
            fur: dice.chance(0.5).then(|| dice.pick(RUFF)),
            boots: 0.2,
            bulk: 0.005,
            ..base
        }),
        // Pelts over the shoulders, and hides wound round the arms, the legs and the feet.
        (Warmth::Bitter, false) => bare(Clothes {
            shirt: dice.pick(PELT),
            top: FUR,
            shoes: SOLES,
            sleeves: 0.8,
            legs: 1.0,
            mantle: Some(dice.pick(PELT)),
            boots: 0.3,
            bulk: 0.012,
            ..base
        }),
        (Warmth::Cold, false) => bare(Clothes {
            shoes: SOLES,
            sleeves: 0.45,
            legs: 0.92,
            mantle: Some(dice.pick(PELT)),
            boots: 0.14,
            bulk: 0.004,
            ..base
        }),
        (Warmth::Mild, false)
            if matches!(style.hominin, Hominin::Erectus | Hominin::Floresiensis) =>
        {
            let covered = woman || look.build == Build::Child;
            let (top, shirt) = if covered {
                (Surface::Weave, hide)
            } else {
                (Surface::Skin, look.skin())
            };
            bare(Clothes {
                shirt,
                top,
                shoes: look.skin(),
                sleeves: 0.0,
                legs: 0.42,
                ..base
            })
        }
        (Warmth::Mild, sewn) => {
            let shod = sewn && dice.chance(0.6);
            let clothes = Clothes {
                shoes: if shod { SOLES } else { look.skin() },
                sleeves: if sewn { 0.35 } else { 0.0 },
                legs: if sewn { 0.85 } else { 0.5 },
                ..base
            };
            Dress {
                skirt: woman.then_some(legs),
                ..bare(clothes)
            }
        }
        // A hide round the hips, and for women one round the chest.
        (Warmth::Hot, _) => {
            let covered = woman || look.build == Build::Child || dice.chance(0.15);
            let (top, shirt) = if covered {
                (Surface::Weave, hide)
            } else {
                (Surface::Skin, look.skin())
            };
            bare(Clothes {
                shirt,
                top,
                sleeves: 0.0,
                legs: if woman { 0.42 } else { 0.32 },
                ..base
            })
        }
    }
}

/// What they put on their heads to go out.
pub(super) fn wrap_up(dress: &mut Dress, style: &Style, dice: &mut Dice) {
    let clothes = &dress.clothes;
    dress.worn = match (style.warmth, sewn(style)) {
        (Warmth::Bitter, true) => {
            let ruff = clothes.fur.unwrap_or(RUFF[0]);
            Headgear::new(Hat::Parka, clothes.shirt).banded(ruff)
        }
        (Warmth::Cold, true) if clothes.fur.is_some() && dice.chance(0.5) => {
            let ruff = clothes.fur.unwrap_or(RUFF[0]);
            Headgear::new(Hat::Parka, clothes.shirt).banded(ruff)
        }
        (Warmth::Bitter, false) => Headgear::new(Hat::Pelt, dice.pick(PELT)),
        (Warmth::Cold, _) if dice.chance(0.6) => Headgear::new(Hat::Pelt, dice.pick(PELT)),
        _ => Headgear::BARE,
    };
}
