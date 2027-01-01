//! How people of a place and a year lived indoors: which tradition a home follows, and the
//! colours and stuffs that one home of it is made of, drawn from the tradition's own ranges by
//! the home's seed.

use timefly_core::culture::hominins::{self, Hominin};
use timefly_core::deep_time::YearCe;
use timefly_core::geo::latlon_to_geo;
use timefly_core::region::biome::BiomeClass;
use timefly_core::settlement::world_parts::WorldPart;
use timefly_wording::newspapers::press;
use timefly_wording::street_signs::{StreetVoice, spoken};

use crate::facade::{pcg, unit};
use crate::patch::{Surface, Tint, mix, shade, tint};
use crate::tilework::{Tiling, parlour, tiling};

/// A way of furnishing a home.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Tradition {
    /// Foragers' tents.
    Camp,
    /// Mud brick by the great rivers, from the first farmers to late antiquity.
    MudBrick,
    /// Greek and Roman houses.
    Classical,
    /// Divans, carpets and brass: the lands of Islam, and the Ottoman house.
    Medina,
    /// A hall round its hearth.
    OldEurope,
    /// A log house round its great stove.
    Izba,
    EarlyModern,
    Victorian,
    /// Between the wars and after them.
    MidCentury,
    Contemporary,
    China,
    /// Mats, sliding screens and low tables: Japan and Korea.
    Japan,
    SouthAsia,
    /// Southeast Asia's houses of bamboo and boards.
    Stilts,
    Africa,
    /// Adobe, cane and thatch from Mexico to the Andes and the Amazon.
    Adobe,
    /// Bark houses, earth lodges, tipis and plank houses.
    Woodland,
    Yurt,
    Pacific,
    Arctic,
}

/// Where and when a home is, and what it is drawn as.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Place<'a> {
    /// Its kit family's id in `data/culture/kits.json`.
    pub kit: &'a str,
    /// Its form's name in [`timefly_settlement::meshes::MESHES`].
    pub form: &'a str,
    pub part: WorldPart,
    /// Where it stands (degrees north and east).
    pub lat_lon: [f64; 2],
    pub year: YearCe,
    /// How warm those who live off the land there must keep.
    pub warmth: Warmth,
    /// What burns under its chimney, if it has one.
    pub flue: Option<Flue>,
}

/// What a home of today has under its chimney.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Flue {
    /// An open fireplace.
    Hearth,
    /// A wood stove, as in the Nordic lands and within the polar circles.
    Stove,
}

/// How warm the people of a place must keep, by the coldest of its year.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Warmth {
    /// Tundra, taiga, ice and high mountains.
    Bitter,
    /// Cold grassland and desert, and the woods of the north.
    Cold,
    #[default]
    Mild,
    /// Rainforest, savanna and hot desert.
    Hot,
}

impl Warmth {
    pub const ALL: [Warmth; 4] = [Warmth::Bitter, Warmth::Cold, Warmth::Mild, Warmth::Hot];

    /// That of a place in `biome`, so many degrees north and `height_m` over the sea. The biomes
    /// don't tell hot grassland from cold, which its place does.
    pub fn of(biome: Option<BiomeClass>, north_deg: f64, height_m: f32) -> Self {
        use BiomeClass as B;
        // A kilometre up is as much colder as seven degrees of latitude.
        let far = north_deg.abs() + f64::from(height_m.max(0.0)) * 7e-3;
        match biome {
            Some(B::Tundra | B::IceCap | B::Alpine | B::Boreal) => Warmth::Bitter,
            Some(B::ColdDesert) => Warmth::Cold,
            Some(B::HotDesert | B::TropicalRainforest) => Warmth::Hot,
            Some(B::Steppe) if far >= 38.0 => Warmth::Cold,
            Some(B::TemperateBroadleaf) if far >= 50.0 => Warmth::Cold,
            Some(B::MonsoonSavanna | B::Steppe | B::TemperateBroadleaf) if far < 25.0 => {
                Warmth::Hot
            }
            _ => Warmth::Mild,
        }
    }
}

use Tradition as T;

/// How a home of the industrial age is furnished, where towns were built alike all over.
fn by_year(part: WorldPart, YearCe(year): YearCe) -> Tradition {
    use WorldPart as P;
    let own_until = |own: Tradition, until: f64| (year < until).then_some(own);
    let own = match part {
        P::China => own_until(T::China, 1949.0),
        P::JapanKorea => own_until(T::Japan, 1950.0),
        P::MiddleEast | P::Steppe => own_until(T::Medina, 1950.0),
        P::NorthIndia | P::Bengal | P::SouthIndia | P::Himalaya => own_until(T::SouthAsia, 1950.0),
        P::SoutheastAsia | P::IslandSoutheastAsia => own_until(T::Stilts, 1920.0),
        P::WestAfrica | P::SouthernAfrica => own_until(T::Africa, 1920.0),
        _ => None,
    };
    own.unwrap_or(match year {
        y if y < 1500.0 => T::OldEurope,
        y if y < 1820.0 => T::EarlyModern,
        y if y < 1915.0 => T::Victorian,
        y if y < 1960.0 => T::MidCentury,
        _ => T::Contemporary,
    })
}

/// The tradition of a kit of the Americas, Africa or the Pacific.
fn far_kit(kit: &str) -> Option<Tradition> {
    Some(match kit {
        "african-round-house" | "african-homestead" | "ethiopian-highland" | "african-forest" => {
            T::Africa
        }
        kit if kit.starts_with("malagasy") => T::Africa,
        "american-adobe-stone"
        | "chibchan"
        | "pueblo"
        | "tropical-lowlands"
        | "lowland-longhouse"
        | "mapuche-ruka" => T::Adobe,
        "north-american" | "eastern-woodlands" | "plains" | "northwest-plank" => T::Woodland,
        "pacific-islands" | "pacific-villages" => T::Pacific,
        _ => return None,
    })
}

const FIXED_KITS: &[(&str, Tradition)] = &[
    ("camps", T::Camp),
    ("northern-arctic", T::Arctic),
    ("indus", T::MudBrick),
    ("russian-izba", T::Izba),
    ("east-slavic-khata", T::Izba),
    ("chinese-earth-timber", T::China),
    ("japanese-timber", T::Japan),
    ("south-asian-brick", T::SouthAsia),
    ("south-asian-brick-wet", T::SouthAsia),
    ("south-asian-village", T::SouthAsia),
    ("asian-stilts", T::Stilts),
    ("southeast-asian-ground", T::Stilts),
    ("southeast-asian-town", T::Stilts),
    ("southeast-asian-town-ground", T::Stilts),
];

fn fixed_kit(kit: &str) -> Option<Tradition> {
    FIXED_KITS.iter().find(|&&(k, _)| k == kit).map(|&(_, t)| t)
}

/// The tradition the home at `place` follows.
pub fn tradition(place: &Place) -> Tradition {
    let (part, year) = (place.part, place.year);
    let round = matches!(place.form, "round_house" | "yurt" | "hide_tent");
    match place.kit {
        "steppe-yurt" if round => T::Yurt,
        "steppe-yurt" => T::Medina,
        "near-east-mud-brick" | "egyptian-mud-brick" if year < YearCe(640.0) => T::MudBrick,
        "near-east-mud-brick" | "egyptian-mud-brick" => T::Medina,
        "mediterranean-stone" if year < YearCe(600.0) => T::Classical,
        "mediterranean-stone" if part == WorldPart::MiddleEast => T::Medina,
        "ottoman-timber" if year < YearCe(1930.0) => T::Medina,
        "european-timber" if part == WorldPart::EasternEurope && year > YearCe(900.0) => T::Izba,
        kit => fixed_kit(kit)
            .or_else(|| far_kit(kit))
            .unwrap_or_else(|| by_year(part, year)),
    }
}

/// Whether the tradition keeps a room for each use.
pub fn modern(t: Tradition) -> bool {
    matches!(
        t,
        T::EarlyModern | T::Victorian | T::MidCentury | T::Contemporary
    )
}

/// What a home is made of and coloured with.
#[derive(Clone, Debug, PartialEq)]
pub struct Style {
    pub tradition: Tradition,
    pub part: WorldPart,
    /// In degrees.
    pub lat_lon: [f64; 2],
    pub year: YearCe,
    pub hominin: Hominin,
    pub warmth: Warmth,
    pub flue: Option<Flue>,
    /// Walls, and their lower part where that is panelled or painted apart.
    pub wall: (Surface, Tint),
    pub dado: Option<(Surface, Tint)>,
    pub floor: (Surface, Tint),
    pub ceiling: (Surface, Tint),
    /// The colour of the ceiling's beams, where they show.
    pub beams: Option<Tint>,
    /// Door and window frames, and skirting boards.
    pub trim: Tint,
    pub wood: Tint,
    pub cloth: [Tint; 3],
    pub metal: Tint,
    pub pot: Tint,
    /// Whether the lamps are electric.
    pub electric: bool,
    /// What is tiled, is tiled with this.
    pub tiling: Tiling,
    /// Who prints the newspapers people have there, if they have any yet.
    pub press: Option<StreetVoice>,
    /// Whose books they read ([`timefly_wording::books`]), if anyone writes there.
    pub shelf: Option<StreetVoice>,
}

/// A stream of choices from a seed.
#[derive(Clone, Debug)]
pub struct Dice(u32);

impl Dice {
    pub fn new(seed: u32) -> Self {
        Self(seed)
    }

    /// The next number in [0, 1).
    pub fn roll(&mut self) -> f32 {
        self.0 = pcg(self.0.wrapping_add(0x9e37_79b9));
        unit(self.0)
    }

    pub fn between(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.roll()
    }

    pub fn chance(&mut self, p: f32) -> bool {
        self.roll() < p
    }

    pub fn pick<T: Copy>(&mut self, of: &[T]) -> T {
        of[(self.roll() * of.len() as f32) as usize % of.len()]
    }
}

/// The ranges a tradition's homes are drawn from.
struct Range {
    walls: &'static [(Surface, u32)],
    floors: &'static [(Surface, u32)],
    ceilings: &'static [(Surface, u32)],
    beams: Option<u32>,
    trims: &'static [u32],
    /// The two ends of its woods' colours.
    wood: [u32; 2],
    cloths: &'static [u32],
    metal: u32,
    pots: &'static [u32],
    /// How often the lower walls are panelled, and in what.
    dado: Option<(f32, Surface, u32)>,
}

const DARK_WOOD: [u32; 2] = [0x3e2a1c, 0x6b4a2f];
const PALE_WOOD: [u32; 2] = [0x8a6a45, 0xb99569];
const EARTHY: &[u32] = &[0x8c4a34, 0xb98a56, 0x5b4636, 0xd8c7a5, 0x74664d, 0x9d6b3d];
const DYED: &[u32] = &[
    0x9e2b25, 0x1f3f6b, 0xc98b2c, 0x2f5d46, 0xe3d3ad, 0x6b2d4a, 0x3b6f7d,
];

use Surface as S;

fn range(t: Tradition) -> Range {
    let thatch: &[(Surface, u32)] = &[(S::Matting, 0x9a7c4c), (S::Matting, 0x7d6540)];
    let mud: &[(Surface, u32)] = &[
        (S::Plaster, 0xb08d65),
        (S::Plaster, 0xc6a77e),
        (S::Plaster, 0x9c7750),
    ];
    let plain = Range {
        walls: mud,
        floors: &[(S::Earth, 0x8d6f4e), (S::Earth, 0x9f8462)],
        ceilings: &[(S::Matting, 0x9d8357), (S::Boards, 0x7a5c3d)],
        beams: Some(0x5d4329),
        trims: &[0x5d4329, 0x6e5236],
        wood: DARK_WOOD,
        cloths: EARTHY,
        metal: 0x8a6a3a,
        pots: &[0xa65f3c, 0xb87a50, 0x7a4630],
        dado: None,
    };
    match t {
        T::Camp => Range {
            walls: &[(S::Plain, 0xb08a5e), (S::Plain, 0x96714a)],
            ceilings: &[(S::Plain, 0xa9835a)],
            floors: &[(S::Earth, 0x7d6549), (S::Matting, 0x86734a)],
            beams: None,
            ..plain
        },
        T::MudBrick => Range {
            walls: &[
                (S::Plaster, 0xc9ad84),
                (S::Plaster, 0xe2d6bd),
                (S::Plaster, 0xb18f66),
            ],
            dado: Some((0.35, S::Plaster, 0x8d3d2a)),
            ..plain
        },
        T::Classical => Range {
            walls: &[
                (S::Plaster, 0xe6dcc4),
                (S::Plaster, 0x9c3426),
                (S::Plaster, 0xd0a043),
                (S::Plaster, 0xc9bda2),
            ],
            floors: &[
                (S::Tiles, 0xb9a88c),
                (S::Tiles, 0xa9694a),
                (S::Earth, 0xa48c6c),
            ],
            ceilings: &[(S::Boards, 0x7d5b3a)],
            dado: Some((0.6, S::Plaster, 0x3a2f2a)),
            cloths: &[0x8e2a3b, 0xe8dfc8, 0x2d4c66, 0xc79a3a, 0x5d6b3a],
            metal: 0x9a7436,
            ..plain
        },
        T::Medina => Range {
            walls: &[
                (S::Plaster, 0xeee6d4),
                (S::Plaster, 0xd9c7a4),
                (S::Plaster, 0xbcd0cf),
                (S::Plaster, 0xe7d3c0),
            ],
            floors: &[
                (S::Tiles, 0xb7704c),
                (S::Tiles, 0xd9cfbb),
                (S::Boards, 0x8b6843),
            ],
            ceilings: &[(S::Boards, 0x7b5636), (S::Boards, 0x5e7f73)],
            dado: Some((0.5, S::Tiles, 0x2f6f86)),
            cloths: DYED,
            metal: 0xb98d3e,
            ..plain
        },
        T::OldEurope => Range {
            walls: &[
                (S::Plaster, 0xcdbb98),
                (S::Boards, 0x7f6345),
                (S::Plaster, 0xa98c66),
                (S::Plaster, 0xe0d5bd),
            ],
            floors: &[
                (S::Earth, 0x745c42),
                (S::Matting, 0x8c7a4e),
                (S::Earth, 0x86694a),
            ],
            ceilings: &[(S::Matting, 0x7d6743), (S::Boards, 0x66492e)],
            metal: 0x3a3836,
            ..plain
        },
        T::Izba => Range {
            walls: &[
                (S::Boards, 0xa57d50),
                (S::Boards, 0x8d683f),
                (S::Plaster, 0xe9e4d6),
            ],
            floors: &[(S::Boards, 0x9b784f), (S::Boards, 0x84633e)],
            ceilings: &[(S::Boards, 0xa07a4e)],
            wood: PALE_WOOD,
            cloths: &[0xb3261e, 0xefe9da, 0x274a78, 0xd9a441, 0x3e6b45],
            ..plain
        },
        T::EarlyModern => Range {
            walls: &[
                (S::Plaster, 0xe9e0cb),
                (S::Plaster, 0x8fa08e),
                (S::Plaster, 0xc8b48a),
                (S::Plaster, 0x8696a0),
                (S::Stripes, 0xc9b98f),
            ],
            floors: &[
                (S::Boards, 0x8d6c47),
                (S::Boards, 0x6d4f33),
                (S::Tiles, 0xa95f3f),
            ],
            ceilings: &[(S::Plaster, 0xece4d2)],
            trims: &[0xe5dcc6, 0x5a4029, 0x6f7f76],
            dado: Some((0.55, S::Boards, 0x6b4b2f)),
            cloths: &[0x7c2f2a, 0x2f4a3c, 0x31486a, 0xc7a35a, 0xddd0b1],
            metal: 0xb08b45,
            pots: &[0xe8e6df, 0x9a5a3a, 0xc6d0d8],
            ..plain
        },
        T::Victorian => Range {
            walls: &[
                (S::Flowers, 0x7d8f6a),
                (S::Flowers, 0x9b4d46),
                (S::Stripes, 0x5d7a86),
                (S::Stripes, 0xb99a5d),
                (S::Flowers, 0xc7b48e),
                (S::Flowers, 0x4f6a5b),
            ],
            floors: &[(S::Boards, 0x6f4e31), (S::Boards, 0x573a24)],
            ceilings: &[(S::Plaster, 0xefe8d9)],
            beams: None,
            trims: &[0x4a2f1d, 0xe9dfca, 0x5b3b25],
            dado: Some((0.5, S::Boards, 0x59391f)),
            cloths: &[0x7a1f2b, 0x1f4a3a, 0x3b2f5b, 0xa8742c, 0x5c3a2a],
            metal: 0xb48a3c,
            pots: &[0xe6e2d8, 0x3a5b8c, 0x7e4a35],
            wood: [0x3a2114, 0x62391f],
        },
        T::MidCentury => Range {
            walls: &[
                (S::Flowers, 0xd6c49c),
                (S::Plaster, 0xe6d9b8),
                (S::Plaster, 0xa9bca6),
                (S::Stripes, 0xcdb6a0),
                (S::Plaster, 0xc9d3d3),
            ],
            floors: &[
                (S::Boards, 0x8a6440),
                (S::Tiles, 0xa9a08c),
                (S::Boards, 0x70502f),
            ],
            ceilings: &[(S::Plaster, 0xf0ebdf)],
            beams: None,
            trims: &[0xefe7d5, 0x6b4427, 0xd9d2bf],
            dado: None,
            cloths: &[0x7f3b2f, 0x4c6a4b, 0x8a6a3a, 0x3f5f7a, 0xc2a57a],
            metal: 0x9a9a98,
            pots: &[0xe9e6da, 0x6f8f86, 0xb5653a],
            wood: [0x5a371f, 0x8a5c35],
        },
        T::Contemporary => Range {
            walls: &[
                (S::Plaster, 0xf3f0ea),
                (S::Plaster, 0xdfe3e2),
                (S::Plaster, 0xe9dcc5),
                (S::Plaster, 0xbccad0),
                (S::Plaster, 0xd3d8c4),
                (S::Plaster, 0xe5cfc4),
            ],
            floors: &[
                (S::Boards, 0xb48d61),
                (S::Boards, 0x8c6845),
                (S::Tiles, 0xd3cec4),
                (S::Cloth, 0xb9ae9c),
                (S::Boards, 0xcbb18b),
            ],
            ceilings: &[(S::Plaster, 0xf7f5f0)],
            beams: None,
            trims: &[0xf6f4ee, 0xe3ddd0],
            dado: None,
            cloths: &[
                0x3f6f8c, 0xc9562f, 0x6d7f5a, 0xd9b54a, 0x7a7d84, 0x9a4a5c, 0xe4ddcf, 0x2f4858,
            ],
            metal: 0xb9bcc0,
            pots: &[0xf0efe9, 0x4f7f86, 0xc4693d, 0x2f3338],
            wood: [0x9a7448, 0xd2b184],
        },
        T::China => Range {
            walls: &[
                (S::Plaster, 0xe8e0cf),
                (S::Plaster, 0xd3c4a4),
                (S::Boards, 0x6d4327),
            ],
            floors: &[
                (S::Tiles, 0x7f8080),
                (S::Earth, 0x8f7a5d),
                (S::Tiles, 0x91826d),
            ],
            ceilings: &[(S::Boards, 0x5f3d25)],
            beams: Some(0x4d2b1b),
            trims: &[0x6b2b1f, 0x4a2c1c],
            wood: [0x3b1f14, 0x6a3822],
            cloths: &[0xa3231c, 0x1f4f6b, 0xc7982f, 0x2f6450, 0xe4d6b4],
            pots: &[0xdfe6ea, 0x3f6496, 0x5b7a68, 0x7a4a30],
            ..plain
        },
        T::Japan => Range {
            walls: &[
                (S::Plaster, 0xd9cba8),
                (S::Plaster, 0xe9e3d3),
                (S::Plaster, 0xa79a72),
            ],
            floors: &[
                (S::Matting, 0xc2b77c),
                (S::Matting, 0xb0a766),
                (S::Boards, 0x6d4d31),
            ],
            ceilings: &[(S::Boards, 0x9a7a52), (S::Boards, 0x6b4a2e)],
            trims: &[0x3c2a1d, 0x5a4029],
            wood: [0x3d291b, 0x7d5836],
            cloths: &[0x27406b, 0x7f2a2f, 0xe6dfcd, 0x56683f, 0x8a6f9a],
            pots: &[0xdcdfe0, 0x4a4238, 0x6b7f73],
            metal: 0x2f2d2b,
            ..plain
        },
        T::SouthAsia => Range {
            walls: &[
                (S::Plaster, 0xeae2cf),
                (S::Plaster, 0xa9cdc9),
                (S::Plaster, 0xd99a83),
                (S::Plaster, 0xc3a072),
                (S::Plaster, 0xe6cf8c),
            ],
            floors: &[
                (S::Earth, 0x9a7f5c),
                (S::Tiles, 0xa5563c),
                (S::Tiles, 0xb9b5aa),
            ],
            cloths: &[0xc2263b, 0xe08a1e, 0x1f6b74, 0x7a2a6b, 0xe9d9ae, 0x2f7a43],
            metal: 0xbd8f3c,
            ..plain
        },
        T::Stilts => Range {
            walls: &[
                (S::Matting, 0xb8985e),
                (S::Boards, 0x8f6a42),
                (S::Matting, 0xa08350),
            ],
            floors: &[(S::Boards, 0x9d7a4d), (S::Boards, 0x7e5c39)],
            ceilings: thatch,
            wood: PALE_WOOD,
            cloths: DYED,
            ..plain
        },
        T::Africa => Range {
            walls: &[
                (S::Plaster, 0xa8754c),
                (S::Plaster, 0xc29a6d),
                (S::Plaster, 0x8c5a3a),
                (S::Plaster, 0xddc9a4),
            ],
            floors: &[(S::Earth, 0x8a5d3f), (S::Earth, 0x7a5a40)],
            ceilings: thatch,
            dado: Some((0.4, S::Plaster, 0x5a2f22)),
            cloths: &[0xc9571f, 0x1f3f6b, 0xe0b23c, 0x7d2418, 0x2f5d3a, 0xe8dcc0],
            ..plain
        },
        T::Adobe => Range {
            walls: &[
                (S::Plaster, 0xc49a6c),
                (S::Plaster, 0xe4d6bb),
                (S::Matting, 0xa98a55),
                (S::Plaster, 0xa9714b),
            ],
            floors: &[(S::Earth, 0x92714f), (S::Earth, 0xa88a66)],
            ceilings: thatch,
            cloths: &[0xb12f22, 0xd8902a, 0x2a6a6b, 0x4f2f63, 0xe7d9b6],
            pots: &[0xb0603a, 0x3f2a20, 0xc98a55],
            ..plain
        },
        T::Woodland => Range {
            walls: &[
                (S::Boards, 0x8a6a48),
                (S::Matting, 0x8f7447),
                (S::Boards, 0x73563a),
            ],
            floors: &[(S::Earth, 0x6f5840), (S::Matting, 0x84704a)],
            ceilings: &[(S::Boards, 0x6e5338), (S::Matting, 0x7a6440)],
            ..plain
        },
        T::Yurt => Range {
            walls: &[(S::Cloth, 0xe0d6c0), (S::Cloth, 0xcfc0a0)],
            ceilings: &[(S::Cloth, 0xe6dcc6)],
            floors: &[
                (S::Carpet, 0xa8443a),
                (S::Carpet, 0x8f6a3c),
                (S::Carpet, 0x41617a),
            ],
            wood: [0xa3471f, 0xc4702c],
            cloths: DYED,
            ..plain
        },
        T::Pacific => Range {
            walls: &[(S::Matting, 0xb59a62), (S::Boards, 0x92704a)],
            floors: &[(S::Matting, 0xc3ae78), (S::Matting, 0xad9860)],
            ceilings: thatch,
            wood: PALE_WOOD,
            cloths: &[0xe7dcc0, 0x7a4326, 0x2f2723, 0xb8863c],
            ..plain
        },
        T::Arctic => Range {
            walls: &[(S::Earth, 0x75624c), (S::Boards, 0x8a7456)],
            floors: &[(S::Boards, 0x8c7a60), (S::Earth, 0x6d5d4b)],
            ceilings: &[(S::Earth, 0x6a5843), (S::Boards, 0x857050)],
            cloths: &[0xd9d0bf, 0x7d6a55, 0xa89478, 0x4f4336],
            ..plain
        },
    }
}

/// When a tradition's homes in `part` of the world had electric light.
fn electric(t: Tradition, part: WorldPart, YearCe(year): YearCe) -> bool {
    use WorldPart as P;
    let from = match (t, part) {
        (T::Camp | T::Classical | T::MudBrick, _) => f64::INFINITY,
        (T::MidCentury | T::Contemporary, _) => 1920.0,
        (_, P::NorthernEurope | P::NorthAmerica | P::Australia | P::JapanKorea) => 1925.0,
        (_, P::EasternEurope | P::Mediterranean) => 1940.0,
        _ => 1970.0,
    };
    year >= from
}

/// The style of the home at `place` that `seed` picks.
pub fn style(place: &Place, seed: u32) -> Style {
    let t = tradition(place);
    let r = range(t);
    let mut dice = Dice::new(seed ^ 0x7f4a_7c15);
    let varied = |dice: &mut Dice, hex: u32| {
        // No two homes mix quite the same paint.
        let c = shade(tint(hex), dice.between(0.88, 1.08));
        [0, 1, 2].map(|k: usize| c[k] * dice.between(0.95, 1.05))
    };
    let from = |dice: &mut Dice, of: &[(Surface, u32)]| {
        let (surface, hex) = dice.pick(of);
        (surface, varied(dice, hex))
    };
    let wall = from(&mut dice, r.walls);
    let floor = from(&mut dice, r.floors);
    let ceiling = from(&mut dice, r.ceilings);
    let wood = mix(tint(r.wood[0]), tint(r.wood[1]), dice.roll());
    let first = (dice.roll() * r.cloths.len() as f32) as usize;
    let cloth = [0, 1, 2].map(|k| {
        let hex = r.cloths[(first + k * 2 + usize::from(k > 1)) % r.cloths.len()];
        varied(&mut dice, hex)
    });
    let papered = matches!(wall.0, S::Boards | S::Matting);
    let dado = r
        .dado
        .filter(|d| dice.chance(d.0) && !papered)
        .map(|d| (d.1, varied(&mut dice, d.2)));
    let trim = tint(dice.pick(r.trims));
    let pot = tint(dice.pick(r.pots));
    let tiling = tiling(place.lat_lon, place.part, place.year, &mut dice);
    // Where they are made, tiles go round the parlour too.
    let tiled = match t {
        T::Medina => dado.is_some(),
        T::EarlyModern | T::Victorian => dado.is_some() && dice.chance(0.6),
        _ => false,
    };
    let painted = tiled.then(|| parlour(place.lat_lon, place.part, place.year, &mut dice));
    let at = latlon_to_geo(place.lat_lon[0], place.lat_lon[1]);
    let dado = painted.flatten().map(|s| (s, [0.96; 3])).or(dado);
    let age = place.year.age();
    let hominin = hominins::pick_at(place.lat_lon[0], place.lat_lon[1], age, seed)
        .unwrap_or(Hominin::Sapiens);
    Style {
        tradition: t,
        part: place.part,
        lat_lon: place.lat_lon,
        warmth: place.warmth,
        flue: place.flue,
        year: place.year,
        hominin,
        wall,
        dado,
        floor,
        ceiling,
        beams: r.beams.map(tint),
        trim,
        wood,
        cloth,
        metal: tint(r.metal),
        pot,
        electric: electric(t, place.part, place.year),
        tiling,
        press: press(at, place.year),
        shelf: spoken(at, place.year),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(kit: &str, form: &str, part: WorldPart, date: f64) -> Tradition {
        tradition(&Place {
            kit,
            form,
            part,
            lat_lon: [0.0; 2],
            year: YearCe(date),
            warmth: Warmth::Mild,
            flue: None,
        })
    }

    #[test]
    fn grassland_is_as_warm_as_its_place() {
        use BiomeClass as B;
        let steppe = |north, height| Warmth::of(Some(B::Steppe), north, height);
        assert_eq!(steppe(12.0, 300.0), Warmth::Hot, "the Sahel");
        assert_eq!(steppe(-20.0, 1500.0), Warmth::Mild, "a high plain");
        assert_eq!(steppe(49.0, 150.0), Warmth::Cold, "Ukraine");
        assert_eq!(steppe(-49.0, 150.0), Warmth::Cold, "Patagonia");
        // Below the sea is no warmer, and what isn't known is mild.
        assert_eq!(steppe(38.0, -400.0), Warmth::Cold);
        assert_eq!(Warmth::of(None, 70.0, 0.0), Warmth::Mild);
        for (biome, warmth) in [
            (B::Tundra, Warmth::Bitter),
            (B::ColdDesert, Warmth::Cold),
            (B::Mediterranean, Warmth::Mild),
            (B::TropicalRainforest, Warmth::Hot),
        ] {
            assert_eq!(Warmth::of(Some(biome), 30.0, 0.0), warmth, "{biome:?}");
        }
    }

    #[test]
    fn homes_follow_their_place_and_year() {
        use WorldPart as P;
        assert_eq!(at("camps", "hide_tent", P::FirstPeople, -20_000.0), T::Camp);
        assert_eq!(
            at(
                "near-east-mud-brick",
                "courtyard_house",
                P::MiddleEast,
                -2000.0
            ),
            T::MudBrick
        );
        assert_eq!(
            at("near-east-mud-brick", "house", P::MiddleEast, 1526.0),
            T::Medina
        );
        assert_eq!(
            at("mediterranean-stone", "house", P::Mediterranean, 117.0),
            T::Classical
        );
        assert_eq!(
            at("georgian-brick", "TerraceHouse", P::NorthernEurope, 1776.0),
            T::EarlyModern
        );
        assert_eq!(
            at("georgian-brick", "TerraceHouse", P::NorthernEurope, 1857.0),
            T::Victorian
        );
        assert_eq!(
            at("georgian-brick", "Brownstone", P::NorthAmerica, 1929.0),
            T::MidCentury
        );
        assert_eq!(
            at("metro", "house", P::NorthAmerica, 2026.0),
            T::Contemporary
        );
        assert_eq!(at("modern", "house", P::MiddleEast, 1929.0), T::Medina);
        assert_eq!(at("steppe-yurt", "yurt", P::Steppe, 1250.0), T::Yurt);
        assert_eq!(at("steppe-yurt", "house", P::Steppe, 1250.0), T::Medina);
        assert_eq!(
            at("northern-arctic", "house", P::FirstPeople, 1200.0),
            T::Arctic
        );
        assert_eq!(at("indus", "house", P::NorthIndia, -2000.0), T::MudBrick);
        assert_eq!(
            at("mediterranean-stone", "house", P::MiddleEast, 1000.0),
            T::Medina
        );
        assert_eq!(
            at("mediterranean-stone", "house", P::Mediterranean, 1000.0),
            T::OldEurope
        );
        assert_eq!(
            at("ottoman-timber", "house", P::MiddleEast, 1800.0),
            T::Medina
        );
        assert_eq!(
            at("ottoman-timber", "house", P::MiddleEast, 1950.0),
            T::MidCentury
        );
        assert_eq!(
            at("russian-izba", "house", P::EasternEurope, 1600.0),
            T::Izba
        );
        assert_eq!(
            at("european-timber", "house", P::EasternEurope, 1200.0),
            T::Izba
        );
        assert_eq!(
            at("european-timber", "house", P::EasternEurope, 800.0),
            T::OldEurope
        );
        assert_eq!(
            at("european-timber", "house", P::NorthernEurope, 1200.0),
            T::OldEurope
        );
        assert_eq!(
            at("chinese-earth-timber", "house", P::China, 1600.0),
            T::China
        );
        assert_eq!(
            at("south-asian-brick", "house", P::NorthIndia, 1600.0),
            T::SouthAsia
        );
        assert_eq!(
            at("asian-stilts", "house", P::SoutheastAsia, 1600.0),
            T::Stilts
        );
        assert_eq!(
            at("japanese-timber", "Minka", P::JapanKorea, 1776.0),
            T::Japan
        );
    }

    #[test]
    fn homes_of_one_tradition_differ_in_colour() {
        let place = Place {
            kit: "metro",
            form: "house",
            part: WorldPart::NorthAmerica,
            lat_lon: [48.0, 2.0],
            year: YearCe(2026.0),
            warmth: Warmth::Mild,
            flue: None,
        };
        let walls: std::collections::BTreeSet<String> = (0..50)
            .map(|seed| format!("{:?}", style(&place, seed).wall))
            .collect();
        assert!(walls.len() > 45, "{}", walls.len());
        assert_eq!(style(&place, 7), style(&place, 7));
    }
}
