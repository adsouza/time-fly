//! Shared interior data types and mesh/flame helpers used across `build`, `flames`, `furnish`,
//! `people`, `shop`, and `stock` so those modules stay free of mutual import cycles.

use std::f32::consts::TAU;

use bevy_asset::RenderAssetUsages;
use bevy_math::{Vec2, Vec3};
use bevy_mesh::{Indices, Mesh, PrimitiveTopology};

use crate::patch::{Lamp, Lit, Patch, Solid, Stand, Surface, Tint, mix, steady, turned};

/// The colour of a fire's light whose red is 1.
pub(crate) const FLAME: Tint = [1.0, 0.45, 0.13];

/// The colour gradient along a flame tongue from base to tip.
const FLAME_GRADIENT: [Tint; 3] = [[3.2, 1.9, 0.55], [2.6, 1.0, 0.16], [1.5, 0.22, 0.03]];

/// The waves in which a tongue leaps up: how long (s) each takes, and how far it goes.
pub(crate) const LEAPS: [[f32; 2]; 3] = [[0.61, 0.16], [0.23, 0.1], [1.7, 0.08]];

/// Where in their turn the waves of the `k`th tongue's flicker are at first.
pub(crate) fn phase(k: usize) -> f32 {
    0.37 * k as f32
}

/// How many times its own size the `k`th tongue of the flames is `t` seconds in, about its foot.
pub fn flicker(k: usize, t: f32) -> Vec3 {
    let wave = |every: f32| (TAU * (t / every + phase(k))).sin();
    let up = 1.0
        + LEAPS
            .map(|[every, far]| far * wave(every))
            .iter()
            .sum::<f32>();
    let wide = 1.0 - 0.3 * (up - 1.0) + 0.05 * wave(0.41);
    Vec3::new(wide, up, wide)
}

/// How much of its middle tongue's leap a fire's light follows, outdoors and in.
pub(crate) const FOLLOWS: f32 = 0.5;

/// A tongue of flame over the logs.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Flame {
    pub foot: Vec3,
    /// Half its breadth and its height (m).
    pub size: Vec2,
    /// Which of `flames::tongues` it is, less a multiple of how many those are; no two of a fire's
    /// flicker alike.
    pub kind: usize,
}

/// A tongue of flame, so broad and so high, its tip leaning so much of its height to a side.
pub(crate) fn tongue([wide, high]: [f32; 2], lean: Vec2) -> Mesh {
    let profile = [
        [0.5 * wide, 0.0],
        [0.95 * wide, 0.14 * high],
        [wide, 0.28 * high],
        [0.76 * wide, 0.48 * high],
        [0.42 * wide, 0.68 * high],
        [0.16 * wide, 0.86 * high],
        [0.0, high],
    ];
    let mut patches: Vec<Patch> = Vec::new();
    turned(
        Surface::Plain,
        [1.0; 3],
        Vec3::ZERO,
        &profile,
        8,
        &mut patches,
    );
    let up = |p: Vec3| (p.y / high).clamp(0.0, 1.0);
    let colour = |p: Vec3| {
        let between = |k: usize, t: f32| mix(FLAME_GRADIENT[k], FLAME_GRADIENT[k + 1], t);
        if up(p) < 0.5 {
            between(0, 2.0 * up(p))
        } else {
            between(1, 2.0 * up(p) - 1.0)
        }
    };
    for patch in &mut patches {
        patch.at = patch.at.map(|p| {
            // First one way and then the other.
            let off = lean * high * (up(p) * up(p) - 0.25 * (TAU * up(p)).sin());
            p + Vec3::new(off.x, 0.0, off.y)
        });
    }
    mesh(patches.iter().map(|p| (p, p.at.map(|v| steady(colour(v))))))
}

/// The colour attribute's and the surfaces' patches as a mesh.
pub(crate) fn mesh<'a>(patches: impl Iterator<Item = (&'a Patch, [Lit; 4])>) -> Mesh {
    let (mut at, mut normal, mut uv, mut colour) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut indices: Vec<u32> = Vec::new();
    for (p, c) in patches {
        let base = at.len() as u32;
        at.extend(p.at.map(|v| v.to_array()));
        normal.extend(p.normal.map(|v| v.to_array()));
        uv.extend(p.uv.map(|v| v.to_array()));
        colour.extend(c);
        for [a, b, c] in [[0, 1, 2], [0, 2, 3]] {
            let [x, y, z] = [a, b, c].map(|k: usize| p.at[k]);
            if (y - x).cross(z - x).length_squared() > 1e-12 {
                indices.extend([a, b, c].map(|k| base + k as u32));
            }
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normal)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colour)
    .with_inserted_indices(Indices::U32(indices))
}

/// Something a home can hold.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Piece {
    // Fires and lights.
    Hearth,
    Brazier,
    Fireplace,
    IronStove,
    /// A steel stove with a glass door, as the Nordic lands heat their living rooms.
    WoodStove,
    GreatStove,
    ClayOven,
    Range,
    LampStand,
    FloorLamp,
    Pendant,
    Lantern,
    Fan,
    // To sleep on.
    Furs,
    SleepingBench,
    MatBed,
    Charpoy,
    Couch,
    BoxBed,
    PlainBed,
    FourPoster,
    BrassBed,
    ModernBed,
    Kang,
    Hammock,
    Cradle,
    // To sit on and at.
    Stools,
    Bench,
    Divan,
    Cushions,
    Settle,
    Armchair,
    Sofa,
    LowTable,
    TrayTable,
    RoundTable,
    Trestle,
    Dining,
    SquareTable,
    Desk,
    // To keep things in.
    Chest,
    Chests,
    Dresser,
    Wardrobe,
    Bookcase,
    Tansu,
    Jars,
    BigJar,
    Baskets,
    Sacks,
    Barrel,
    ShelfOfPots,
    KitchenUnits,
    Fridge,
    // Work, music and the wide world.
    Loom,
    Quern,
    Mortar,
    Spears,
    Drum,
    Piano,
    LongClock,
    Radio,
    Television,
    Plant,
    Screen,
    // Flat on the floor, or on a wall.
    Rug,
    Mats,
    Picture,
    Scroll,
    Hanging,
    Icons,
    LookingGlass,
    // To wash.
    WashStand,
    Basin,
    Toilet,
    SquatToilet,
    Latrine,
    Bathtub,
    SoakingTub,
    Shower,
    BucketAndTap,
    TowelRack,
    TowelRing,
}

/// Where a piece goes in a room.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Spot {
    /// With its back to a wall.
    Wall,
    /// In the open floor.
    Middle,
    /// Flat on the floor, with other things on it.
    Floor,
    /// Hung on a wall at this height (cm) over the floor, if nothing tall stands there.
    Hung(u16),
    /// Under the ceiling, over the middle.
    Ceiling,
}

impl Piece {
    pub fn spot(self) -> Spot {
        use Piece::*;
        match self {
            Hearth | Brazier | Cushions | LowTable | TrayTable | RoundTable | Trestle | Dining
            | SquareTable | Hammock => Spot::Middle,
            Rug | Mats => Spot::Floor,
            Picture => Spot::Hung(135),
            Scroll => Spot::Hung(90),
            Hanging => Spot::Hung(150),
            Icons => Spot::Hung(165),
            LookingGlass => Spot::Hung(125),
            TowelRack => Spot::Hung(70),
            TowelRing => Spot::Hung(95),
            Pendant | Lantern | Fan => Spot::Ceiling,
            _ => Spot::Wall,
        }
    }
}

/// A looking glass: a flat rectangle that shows what stands before it.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Glass {
    pub middle: Vec3,
    /// The way it faces, across the floor.
    pub front: Vec2,
    pub size: Vec2,
}

/// Somewhere at a piece of furniture for someone to be, in the piece's axes.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Perch {
    /// The floor under their hips; in a bed the top of the sheet at its head.
    pub at: Vec3,
    /// The way they face across the floor; in a bed the way to its foot.
    pub front: Vec2,
    pub to: To,
}

/// What a [`Perch`] is for, with heights over the floor and how far ahead things are (m).
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum To {
    /// A seat this high, with nothing before it.
    Sit(f32),
    Table {
        seat: f32,
        table: Table,
    },
    Desk {
        seat: f32,
        table: Table,
        /// How far ahead the keys of its computer are, if it has one.
        keys: Option<f32>,
    },
    Piano {
        seat: f32,
        keys: Vec2,
    },
    /// On the floor or a cushion this high, with their legs crossed.
    Ground {
        seat: f32,
        table: Option<Table>,
    },
    /// Likewise, before a fire this far ahead and this high.
    Fire(Vec2),
    /// On their feet before a pot, whose rim is there from between their feet.
    Stove(Vec3),
    /// Lying, under a cover of this colour that is this high over the sheet, for so long as it is.
    Bed {
        long: f32,
        cover: f32,
        colour: Tint,
    },
    /// On their feet at a counter: behind it for whoever serves there, else before it or before
    /// shelves.
    Counter {
        table: Table,
        behind: bool,
    },
    /// In a big chair that leans back (radians), their feet on its rest, for something done to
    /// their head.
    Chair {
        seat: f32,
        back: f32,
    },
    /// On their feet by someone in such a chair, whose head is there from between their feet.
    Tend(Vec3),
    /// On their feet before an anvil or a block, the middle of whose top is there.
    Strike {
        at: Vec3,
        anvil: bool,
    },
    /// Seated at a potter's wheel, the foot of the pot on it there.
    Wheel {
        seat: f32,
        at: Vec3,
    },
}

impl To {
    pub(crate) fn stands(self) -> bool {
        matches!(
            self,
            To::Stove(_) | To::Counter { .. } | To::Tend(_) | To::Strike { .. }
        )
    }
}

/// A table's top, and how far ahead its edge is.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Table {
    pub top: f32,
    pub edge: f32,
}

/// A looking glass in its room.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Mirror {
    pub glass: Glass,
    pub room: usize,
}

/// A home's furniture, in the building's axes.
#[derive(Clone, Debug, Default)]
pub struct Furniture {
    /// Each piece's room, itself, and its patches.
    pub pieces: Vec<(usize, Piece, Vec<Patch>)>,
    pub solids: Vec<Solid>,
    pub flames: Vec<Flame>,
    /// Each lamp with its room.
    pub lamps: Vec<(usize, Lamp)>,
    pub mirrors: Vec<Mirror>,
    /// Where each bathtub, toilet, towel rack, television and chimney's fire stands, and its room.
    pub fittings: Vec<(usize, Piece, Stand)>,
    /// Where people can be at each piece, which is that many in [`Furniture::pieces`].
    pub(crate) perches: Vec<(usize, Stand, Perch)>,
}

/// What a shop sells, as far as its room goes.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Trade {
    Baker,
    Butcher,
    Fishmonger,
    Grocer,
    Cafe,
    /// A soda fountain or an ice cream parlour.
    Fountain,
    Tavern,
    Noodles,
    Pizza,
    Grill,
    Curry,
    Sushi,
    /// A restaurant with cloths on its tables.
    Dining,
    Burgers,
    Sandwiches,
    Bookshop,
    Toyshop,
    Cobbler,
    Draper,
    Hatter,
    /// Clothes ready to wear.
    Boutique,
    Chemist,
    Perfumer,
    Optician,
    Ironmonger,
    Stationer,
    Florist,
    /// Wireless sets, televisions, computers and telephones.
    Electronics,
    Photographer,
    Music,
    Videos,
    Telegraph,
    Travel,
    Cycles,
    Bank,
    Barber,
    /// A doctor or a dentist.
    Surgery,
    Laundry,
    Smith,
    /// Casks, carts and carpentry.
    Cooper,
    Chandler,
    Printer,
    Potter,
    Coppersmith,
    /// Letters written for those who can't, and scrolls.
    Scribe,
    Spicer,
    /// Hot food from jars sunk in the counter.
    Cookshop,
}
