//! What people wear indoors, by how the room is furnished and when, and whom they are picked from.

use timefly_core::deep_time::YearCe;
use timefly_core::settlement::world_parts::WorldPart;
use timefly_geom::people::figure::Clothes;
use timefly_geom::people::{Build, Folk, Hat, Headgear, Logo, Look, Rgb};

use crate::style::{Dice, Style, Tradition};

/// What someone has on.
#[derive(Clone, Copy, Debug)]
pub(super) struct Dress {
    pub clothes: Clothes,
    /// What falls from their waist over their legs, if they wear a skirt, a gown or a robe.
    pub skirt: Option<Rgb>,
    /// What is tied on before them at their work.
    pub apron: Option<Rgb>,
    pub worn: Headgear,
}

/// The lightest and darkest skin of those who live in `part`, on [`Folk`]'s scale.
fn skin(part: WorldPart, year: YearCe) -> [f32; 2] {
    use WorldPart as P;
    // Towns with people from all over.
    let mixed = year >= YearCe(1950.0);
    match part {
        P::WestAfrica => [0.65, 1.0],
        P::SouthernAfrica => [0.6, 1.0],
        P::MiddleEast => [0.15, 0.6],
        P::Steppe => [0.05, 0.4],
        P::NorthIndia => [0.3, 0.75],
        P::Bengal => [0.4, 0.85],
        P::SouthIndia => [0.5, 0.95],
        P::Himalaya => [0.15, 0.55],
        P::China => [0.0, 0.4],
        P::JapanKorea => [0.0, 0.35],
        P::SoutheastAsia => [0.15, 0.6],
        P::IslandSoutheastAsia => [0.2, 0.65],
        P::NorthernEurope | P::Australia if mixed => [0.0, 1.0],
        P::NorthernEurope | P::EasternEurope => [0.0, 0.3],
        P::Mediterranean => [0.05, 0.5],
        P::Inuit => [0.15, 0.45],
        P::NorthAmerica | P::Brazil | P::Caribbean => [0.0, 1.0],
        P::NorthAmericaFirst | P::MesoamericaFirst | P::AndesFirst | P::LowlandsFirst => {
            [0.25, 0.6]
        }
        P::CentralAmerica | P::Andes => [0.1, 0.7],
        P::Plains => [0.0, 0.55],
        P::Australia => [0.0, 0.4],
        P::Pacific => [0.4, 0.8],
        P::FirstPeople => [0.45, 1.0],
        P::Ice | P::Beasts => [0.0, 1.0],
    }
}

/// Whom the people of a home of `style` are picked from.
pub(super) fn folk(style: &Style) -> Folk {
    let YearCe(year) = style.year;
    Folk {
        skin: skin(style.part, style.year),
        ..Folk::everyone(year as i32)
    }
}

const DARK: Rgb = [40, 34, 32];
const LEATHER: Rgb = [88, 60, 40];
const LINEN: Rgb = [226, 216, 194];

/// The colours of shirts and frocks from about 1920 on.
const BRIGHT: &[Rgb] = &[
    [196, 62, 54],
    [58, 104, 168],
    [236, 196, 74],
    [86, 146, 98],
    [232, 228, 218],
    [126, 86, 148],
    [226, 130, 70],
    [70, 158, 164],
    [214, 120, 150],
];
/// And of trousers.
const TROUSERS: &[Rgb] = &[[58, 80, 122], [78, 74, 70], [150, 130, 98], [44, 50, 66]];
/// Cloth dyed with plants, and undyed wool.
const PLAIN: &[Rgb] = &[
    [156, 74, 54],
    [92, 108, 74],
    [74, 92, 122],
    [186, 156, 104],
    [128, 96, 72],
    [206, 194, 166],
];
/// Silk and cotton in the dyers' best.
const RICH: &[Rgb] = &[
    [174, 48, 44],
    [44, 78, 128],
    [208, 150, 52],
    [54, 112, 88],
    [118, 58, 104],
    [230, 220, 198],
];
const HIDE: &[Rgb] = &[[150, 108, 68], [176, 136, 92], [122, 84, 54]];

/// The cut of a land's clothes: the colours of what covers the chest and the legs, how much of an
/// arm and a leg they cover, and whether they are one gown from the shoulders down.
struct Cut {
    tops: &'static [Rgb],
    legs: &'static [Rgb],
    cover: [f32; 2],
    gown: bool,
    /// What a man may have on his head indoors.
    hat: Option<(Hat, Rgb)>,
    /// Bare feet, or the colour of their shoes.
    shoes: Option<Rgb>,
}

fn cut(tradition: Tradition) -> Cut {
    use Tradition as T;
    let of = |tops, legs, cover, gown| Cut {
        tops,
        legs,
        cover,
        gown,
        hat: None,
        shoes: None,
    };
    let shod = |cut| Cut {
        shoes: Some(LEATHER),
        ..cut
    };
    match tradition {
        T::Camp | T::Woodland => of(HIDE, HIDE, [0.35, 0.85], false),
        T::MudBrick => of(&[LINEN, [206, 184, 142]], &[LINEN], [0.2, 0.5], true),
        T::Classical => of(
            &[LINEN, [236, 230, 216], [186, 86, 62], [198, 164, 92]],
            &[LINEN],
            [0.3, 0.5],
            true,
        ),
        T::Medina => Cut {
            hat: Some((Hat::Turban, [232, 226, 210])),
            ..of(RICH, &[LINEN], [0.92, 1.0], true)
        },
        T::OldEurope | T::Izba => shod(of(PLAIN, PLAIN, [0.85, 1.0], false)),
        T::EarlyModern | T::Victorian => shod(of(
            &[
                LINEN,
                [104, 72, 60],
                [70, 84, 104],
                [120, 48, 50],
                [84, 96, 72],
            ],
            &[[74, 66, 60], [96, 84, 66], [56, 60, 72]],
            [0.9, 1.0],
            false,
        )),
        T::MidCentury | T::Contemporary => of(BRIGHT, TROUSERS, [0.42, 1.0], false),
        T::China => Cut {
            hat: Some((Hat::Skullcap, DARK)),
            ..of(RICH, RICH, [0.92, 1.0], true)
        },
        T::Japan => of(RICH, RICH, [0.7, 1.0], true),
        T::SouthAsia => Cut {
            hat: Some((Hat::Turban, [206, 92, 52])),
            ..of(RICH, &[LINEN, [214, 178, 120]], [0.5, 1.0], true)
        },
        T::Stilts => of(PLAIN, RICH, [0.3, 0.8], false),
        T::Africa => of(RICH, RICH, [0.3, 0.75], true),
        T::Adobe => of(
            &[LINEN, [186, 74, 52]],
            &[LINEN, [150, 96, 60]],
            [0.4, 0.7],
            false,
        ),
        T::Yurt => shod(of(RICH, PLAIN, [0.95, 1.0], true)),
        T::Pacific => of(
            &[[176, 128, 82], LINEN],
            &[[178, 140, 92]],
            [0.1, 0.5],
            false,
        ),
        T::Arctic => of(&[[214, 200, 176], [150, 118, 86]], HIDE, [1.0, 1.0], false),
    }
}

/// The logos on the shirts of a year (Tony, 2026-12-29: Tijara Tides' in 1974 and 1991, Time Fly's
/// in the present, and Megawatt Mogul's as well).
fn logos(year: YearCe) -> &'static [Logo] {
    match year {
        y if y >= YearCe(2005.0) => &[Logo::TimeFly, Logo::MegawattMogul],
        y if y >= YearCe(1965.0) => &[Logo::TijaraTides, Logo::MegawattMogul],
        _ => &[],
    }
}

/// What the person of `look` has on in a home of `style`.
pub(super) fn dress(look: &Look, style: &Style, dice: &mut Dice) -> Dress {
    let YearCe(year) = style.year;
    let cut = cut(style.tradition);
    let (top, legs) = (dice.pick(cut.tops), dice.pick(cut.legs));
    let modern = matches!(
        style.tradition,
        Tradition::MidCentury | Tradition::Contemporary
    );
    let shoes = match cut.shoes {
        Some(shoes) => shoes,
        // Socks, or bare feet.
        None if modern => dice.pick(&[[236, 234, 228], [60, 62, 70], look.skin()]),
        None => look.skin(),
    };
    let [sleeves, covered] = cut.cover;
    let long_sleeved = modern && dice.chance(0.45);
    let mut clothes = Clothes {
        sleeves: if long_sleeved { 0.9 } else { sleeves },
        legs: covered,
        stripes: (modern && dice.chance(0.2)).then_some([238, 234, 226]),
        logo: (modern && dice.chance(0.4))
            .then(|| logos(style.year))
            .filter(|logos| !logos.is_empty())
            .map(|logos| dice.pick(logos)),
        ..Clothes::new(top, legs, shoes)
    };
    let woman = look.build == Build::Woman;
    // Trousers came to women with the 1960s, but for those of the lands where all wore them.
    let skirted = woman
        && if modern {
            year < 1965.0 || dice.chance(0.15)
        } else {
            cut.cover[0] < 0.99
        };
    let skirt = if cut.gown {
        Some(top)
    } else {
        skirted.then_some(legs)
    };
    if skirt.is_some() && !cut.gown && modern {
        // A frock is of one cloth.
        clothes.trousers = top;
        clothes.legs = 0.3;
    }
    let man = look.build == Build::Man;
    let worn = match cut.hat {
        Some((hat, colour)) if man && dice.chance(0.45) => Headgear::new(hat, colour),
        _ => Headgear::BARE,
    };
    Dress {
        clothes,
        skirt: skirt.map(|c| if modern && !cut.gown { top } else { c }),
        apron: None,
        worn,
    }
}

/// The shoes of those who are out, or at their work: nobody has only socks on there.
pub(super) fn shod(dress: &mut Dress, style: &Style, dice: &mut Dice) {
    if matches!(
        style.tradition,
        Tradition::MidCentury | Tradition::Contemporary
    ) {
        dress.clothes.shoes = dice.pick(&[DARK, LEATHER, [232, 230, 224], [58, 62, 74]]);
    }
}
