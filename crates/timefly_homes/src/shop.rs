//! A shop's room, as it is seen through its window: laid out for its trade and stocked for its
//! year, in one of a few arrangements. Its axes are the shopfront's as the street sees them: x
//! along the front to the right, y up from the pavement, and z out to the street, 0 at the glass,
//! so the room is behind z = 0.

use bevy_math::{Vec2, Vec3};
use bevy_mesh::Mesh;
use timefly_core::deep_time::YearCe;
use timefly_core::settlement::city::shopfronts::ShopProp;
use timefly_core::settlement::world_parts::WorldPart;

use crate::build::{Hour, mesh};
use crate::crafts;
use crate::facade::{Rect, pcg};
use crate::flames::Flame;
use crate::furnish::Furniture;
use crate::goods::{self, Cooking, Ware};
use crate::jokes::{Joke, Spot};
use crate::layout::Role;
use crate::light::{self, light};
use crate::pastimes;
use crate::patch::{Lit, Patch, Solid, Stand, Surface as S, Tint, mix, shade, tint};
use crate::people::{Person, Shape, staff};
use crate::plan::{Gap, Home, Opening, Room, Run};
use crate::rooms::ShopFinish;
use crate::services;
use crate::stock::{Maker, Model};
use crate::style::{Dice, Place, Style, Warmth, style};

/// The first year with shops to look into through glass; those without any are
/// [`crate::market`]'s.
pub const SHOPS_FROM: YearCe = YearCe(1700.0);
/// Shops sell what they did in the markets till this year, and their tills came after it.
const NEW_GOODS_FROM: YearCe = YearCe(1840.0);
/// The window's foot and head over the pavement (m), as `modern_shopfront_model` draws it.
pub const WINDOW_Y: [f32; 2] = [0.67, 2.29];
/// Where the middle of the window is from the middle of the bay, and how much narrower it is.
const WINDOW_X: f32 = 0.45;
const BESIDE_WINDOW_M: f32 = 1.48;
/// The least width of a window (m).
const LEAST_WINDOW_M: f32 = 0.8;

pub(crate) const FLOOR_Y: f32 = 0.12;
const CEILING_Y: f32 = 2.95;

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

/// What hangs or stands before the shops of each trade.
const SIGNS: &[(ShopProp, Trade)] = {
    use ShopProp as P;
    &[
        (P::Pretzel, Trade::Baker),
        (P::HearthLoaves, Trade::Baker),
        (P::ButcherCleaver, Trade::Butcher),
        (P::FishSign, Trade::Fishmonger),
        (P::ProduceCrates, Trade::Grocer),
        (P::SpiceSacks, Trade::Spicer),
        (P::IceBlock, Trade::Grocer),
        (P::SteamingMug, Trade::Cafe),
        (P::TeaKettle, Trade::Cafe),
        (P::SodaGlass, Trade::Fountain),
        (P::BeerTankard, Trade::Tavern),
        (P::Barrels, Trade::Cooper),
        (P::Amphorae, Trade::Tavern),
        (P::NoodleBowl, Trade::Noodles),
        (P::DimSumBasket, Trade::Noodles),
        (P::PizzaSlice, Trade::Pizza),
        (P::KebabSpit, Trade::Grill),
        (P::TacoSign, Trade::Grill),
        (P::CurryPot, Trade::Curry),
        (P::SushiRoll, Trade::Sushi),
        (P::ChefCloche, Trade::Dining),
        (P::CrownedBurger, Trade::Burgers),
        (P::FriesCarton, Trade::Burgers),
        (P::Drumstick, Trade::Burgers),
        (P::FastFoodSign, Trade::Burgers),
        (P::SandwichSign, Trade::Sandwiches),
        (P::SaladBowl, Trade::Sandwiches),
        (P::OpenBook, Trade::Bookshop),
        (P::RockingHorse, Trade::Toyshop),
        (P::SpinningTop, Trade::Toyshop),
        (P::TinSoldier, Trade::Toyshop),
        (P::TeddyBear, Trade::Toyshop),
        (P::ToyBlocks, Trade::Toyshop),
        (P::BootSign, Trade::Cobbler),
        (P::Scissors, Trade::Draper),
        (P::BoltOfCloth, Trade::Draper),
        (P::TopHat, Trade::Hatter),
        (P::GarmentRack, Trade::Boutique),
        (P::PharmacySign, Trade::Chemist),
        (P::ApothecaryGlobes, Trade::Chemist),
        (P::PerfumeBottle, Trade::Perfumer),
        (P::Spectacles, Trade::Optician),
        (P::CrossedWrench, Trade::Ironmonger),
        (P::GiantPencil, Trade::Stationer),
        (P::TypewriterSign, Trade::Stationer),
        (P::FlowerRack, Trade::Florist),
        (P::PixelScreen, Trade::Electronics),
        (P::RabbitEarsTv, Trade::Electronics),
        (P::FloppyDisk, Trade::Electronics),
        (P::BellowsCamera, Trade::Photographer),
        (P::FilmStrip, Trade::Photographer),
        (P::VinylDisc, Trade::Music),
        (P::GramophoneHorn, Trade::Music),
        (P::VhsCassette, Trade::Videos),
        (P::TelegraphKey, Trade::Telegraph),
        (P::PaperPlane, Trade::Travel),
        (P::BikeWheel, Trade::Cycles),
        (P::BankVault, Trade::Bank),
        (P::BarberPole, Trade::Barber),
        (P::SmilingMolar, Trade::Surgery),
        (P::ClinicPulse, Trade::Surgery),
        (P::LaundromatDrums, Trade::Laundry),
        (P::HorseshoeAnvil, Trade::Smith),
        (P::DippedCandles, Trade::Chandler),
        (P::PrintingPress, Trade::Printer),
        (P::PotteryVessels, Trade::Potter),
        (P::BronzeCauldron, Trade::Coppersmith),
        (P::ScrollRack, Trade::Scribe),
        (P::ThermopoliumJars, Trade::Cookshop),
    ]
};

impl Trade {
    pub const ALL: [Trade; 47] = [
        Trade::Baker,
        Trade::Butcher,
        Trade::Fishmonger,
        Trade::Grocer,
        Trade::Cafe,
        Trade::Fountain,
        Trade::Tavern,
        Trade::Noodles,
        Trade::Pizza,
        Trade::Grill,
        Trade::Curry,
        Trade::Sushi,
        Trade::Dining,
        Trade::Burgers,
        Trade::Sandwiches,
        Trade::Bookshop,
        Trade::Toyshop,
        Trade::Cobbler,
        Trade::Draper,
        Trade::Hatter,
        Trade::Boutique,
        Trade::Chemist,
        Trade::Perfumer,
        Trade::Optician,
        Trade::Ironmonger,
        Trade::Stationer,
        Trade::Florist,
        Trade::Electronics,
        Trade::Photographer,
        Trade::Music,
        Trade::Videos,
        Trade::Telegraph,
        Trade::Travel,
        Trade::Cycles,
        Trade::Bank,
        Trade::Barber,
        Trade::Surgery,
        Trade::Laundry,
        Trade::Smith,
        Trade::Cooper,
        Trade::Chandler,
        Trade::Printer,
        Trade::Potter,
        Trade::Coppersmith,
        Trade::Scribe,
        Trade::Spicer,
        Trade::Cookshop,
    ];

    /// The trade of the shop that has `prop` outside, if there are rooms for it.
    pub fn of(prop: ShopProp) -> Option<Self> {
        let known = SIGNS.iter().find(|(sign, _)| *sign == prop);
        known.map(|(_, trade)| *trade)
    }

    /// What it cooks on at the back, if guests eat there.
    fn cooking(self) -> Option<Cooking> {
        Some(match self {
            Trade::Noodles => Cooking::Steam,
            Trade::Pizza => Cooking::Oven,
            Trade::Grill => Cooking::Spit,
            Trade::Curry | Trade::Dining | Trade::Cookshop => Cooking::Pots,
            Trade::Sushi => Cooking::Raw,
            Trade::Burgers => Cooking::Griddle,
            _ => return None,
        })
    }

    /// Whether its walls and floor are made to be washed down.
    fn washed(self) -> bool {
        matches!(
            self,
            Trade::Baker
                | Trade::Butcher
                | Trade::Fishmonger
                | Trade::Fountain
                | Trade::Burgers
                | Trade::Sandwiches
                | Trade::Pizza
                | Trade::Surgery
                | Trade::Laundry
                | Trade::Barber
        )
    }

    /// Whether people come to it for something done, not for goods.
    fn serves(self, year: YearCe) -> bool {
        match self {
            Trade::Photographer => year < YearCe(1935.0),
            Trade::Bank
            | Trade::Barber
            | Trade::Surgery
            | Trade::Laundry
            | Trade::Telegraph
            | Trade::Cycles
            | Trade::Travel => true,
            _ => false,
        }
    }

    /// Whether its goods are kept behind a counter and shown on the floor.
    fn shows(self) -> bool {
        use Trade as T;
        matches!(
            self,
            T::Cobbler
                | T::Draper
                | T::Hatter
                | T::Boutique
                | T::Chemist
                | T::Perfumer
                | T::Optician
                | T::Ironmonger
                | T::Stationer
                | T::Florist
                | T::Electronics
                | T::Photographer
                | T::Music
                | T::Smith
                | T::Cooper
                | T::Chandler
                | T::Printer
                | T::Potter
                | T::Coppersmith
                | T::Scribe
                | T::Spicer
        )
    }

    /// The goods for its shelves, its counter and its window in `year`.
    fn wares(self, year: YearCe) -> [&'static [Ware]; 3] {
        if year < NEW_GOODS_FROM {
            self.old_wares()
        } else {
            self.new_wares()
        }
    }

    /// As [`Self::wares`] before there were tins and packets.
    pub(crate) fn old_wares(self) -> [&'static [Ware]; 3] {
        use Ware::*;
        match self {
            Trade::Baker | Trade::Pizza => [&[Loaves], &[Loaves], &[Loaves]],
            Trade::Butcher | Trade::Grill => [&[Pots, Heaps], &[Meat], &[Meat]],
            Trade::Fishmonger => [&[Pots, Heaps], &[Fish], &[Fish]],
            Trade::Grocer => [&[Pots, Heaps, Cheeses], &[Heaps, Fruit], &[Fruit, Heaps]],
            Trade::Spicer | Trade::Chemist => [&[Pots, Heaps, Jars], &[Heaps], &[Heaps, Pots]],
            Trade::Perfumer => [&[Scents, Pots], &[Scents], &[Scents]],
            Trade::Cafe | Trade::Fountain => [&[Cups, Pots, Kettles], &[Cups], &[Cups]],
            Trade::Draper | Trade::Boutique | Trade::Laundry => [&[Bolts], &[Bolts], &[Bolts]],
            Trade::Cobbler => [&[Shoes], &[Shoes], &[Shoes]],
            Trade::Ironmonger | Trade::Smith | Trade::Cycles => {
                [&[Tools, Tools, Kettles], &[Tools], &[Tools]]
            }
            Trade::Cooper => [&[Tools, Bowls], &[Tools], &[Bowls]],
            Trade::Stationer | Trade::Scribe | Trade::Telegraph | Trade::Travel => {
                [&[Scrolls], &[Scrolls], &[Scrolls]]
            }
            Trade::Bookshop | Trade::Printer => [&[Books], &[Piles], &[Piles]],
            Trade::Bank => [&[Scrolls, Books], &[], &[Kettles]],
            Trade::Barber | Trade::Surgery => [&[Pots, Bowls], &[Scents], &[Scents]],
            Trade::Hatter | Trade::Optician | Trade::Florist | Trade::Toyshop => self.new_wares(),
            Trade::Chandler | Trade::Potter | Trade::Coppersmith => self.crafted(),
            _ => [&[Pots], &[Pots], &[Pots]],
        }
    }

    fn new_wares(self) -> [&'static [Ware]; 3] {
        use Ware::*;
        match self {
            Trade::Baker => [&[Loaves, Loaves, Packets], &[Cakes], &[Loaves, Cakes]],
            Trade::Butcher => [&[Tins, Jars], &[Meat], &[Meat]],
            Trade::Fishmonger => [&[Tins, Jars], &[Fish], &[Fish]],
            Trade::Grocer => [
                &[Tins, Jars, Packets, Bottles, Packets],
                &[Cheeses],
                &[Fruit],
            ],
            Trade::Cafe | Trade::Fountain => [&[Cups, Jars, Bottles], &[Cakes], &[Cakes]],
            Trade::Sandwiches => [&[Packets, Bottles, Jars], &[Loaves], &[Loaves]],
            Trade::Tavern => [&[Bottles], &[], &[Bottles]],
            Trade::Bookshop => [&[Books], &[], &[Piles]],
            Trade::Toyshop => [&[Toys], &[Toys], &[Toys]],
            Trade::Cobbler => [&[Shoes], &[], &[Shoes]],
            Trade::Draper => [&[Bolts], &[], &[Bolts]],
            Trade::Hatter => [&[Hats], &[Hats], &[Hats]],
            Trade::Boutique => [&[Hats, Shoes], &[Glasses], &[Shoes]],
            Trade::Chemist => [&[Jars, Bottles, Packets], &[Scents], &[Bottles, Scents]],
            Trade::Perfumer => [&[Scents], &[Scents], &[Scents]],
            Trade::Optician => [&[Glasses], &[Glasses], &[Glasses]],
            Trade::Ironmonger => [&[Tools, Tins, Tools], &[Tools], &[Tools]],
            Trade::Stationer => [&[Packets, Books, Jars], &[Packets], &[Piles]],
            Trade::Florist => [&[Jars, Bowls], &[], &[Flowers]],
            Trade::Electronics => [&[Screens], &[Cameras], &[Screens]],
            Trade::Photographer => [&[Cameras, Packets], &[Cameras], &[Cameras]],
            Trade::Music => [&[Records], &[Records], &[Records]],
            Trade::Videos => [&[Tapes], &[Packets], &[Records]],
            Trade::Travel => [&[Books, Packets], &[], &[Piles]],
            _ => self.crafted(),
        }
    }

    /// What the workshops sell that make their own goods, in any year.
    fn crafted(self) -> [&'static [Ware]; 3] {
        use Ware::*;
        match self {
            Trade::Smith | Trade::Cooper => [&[Tools], &[Tools], &[Tools]],
            Trade::Chandler => [&[Candles], &[Candles], &[Candles]],
            Trade::Printer => [&[Books, Piles], &[], &[Piles]],
            Trade::Potter => [&[Pots], &[Pots], &[Pots]],
            Trade::Coppersmith => [&[Kettles], &[Kettles], &[Kettles]],
            Trade::Scribe => [&[Scrolls, Books], &[], &[Scrolls]],
            Trade::Spicer => [&[Jars, Heaps], &[Heaps], &[Heaps]],
            _ => [&[Bowls, Bottles, Jars], &[], &[Bowls]],
        }
    }
}

/// A shop whose room is to be made.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Shop {
    pub trade: Trade,
    /// The width of its front (m).
    pub width: f32,
    pub part: WorldPart,
    /// Where it stands (degrees north and east).
    pub lat_lon: [f64; 2],
    pub year: YearCe,
    pub seed: u32,
    /// What it keeps because of its name.
    pub joke: Option<Joke>,
}

/// A shop's room, made.
#[derive(Clone, Debug)]
pub struct ShopRoom {
    /// All that is in it, a mesh to a surface, lit. The second set of coordinates holds the
    /// window's middle and half its width at every corner, for the shader that looks through it.
    pub meshes: Vec<(S, Mesh)>,
    /// Those who are in it.
    pub people: Vec<(Person, Shape)>,
    /// How far (m) its back wall is behind the glass.
    pub deep: f32,
}

/// The window of a front `width` wide: its middle along the front and half its width.
pub fn window(width: f32) -> [f32; 2] {
    [
        WINDOW_X,
        (width - BESIDE_WINDOW_M).max(LEAST_WINDOW_M) / 2.0,
    ]
}

/// The room while it is being filled.
pub(crate) struct Filled<'a> {
    pub(crate) style: &'a Style,
    pub(crate) dice: Dice,
    pub(crate) size: Vec2,
    pub(crate) out: Furniture,
    pub(crate) things: Vec<Patch>,
}

impl Filled<'_> {
    /// Makes a thing and stands it at `at`, its front towards `front`.
    pub(crate) fn put(&mut self, at: [f32; 3], front: Vec2, make: impl FnOnce(&mut Maker)) {
        let seed = (self.dice.roll() * 1e9) as u32;
        let mut m = Maker {
            style: self.style,
            dice: Dice::new(seed),
            out: Model::default(),
        };
        make(&mut m);
        self.set(at, front, m.out);
    }

    /// Stands `model` at `at`, its front towards `front`.
    pub(crate) fn set(&mut self, at: [f32; 3], front: Vec2, model: Model) {
        let stand = Stand {
            at: at.into(),
            front,
        };
        self.out
            .solids
            .extend(model.solids.iter().map(|[lo, hi]| Solid {
                centre: stand.place((*lo + *hi) / 2.0),
                half: (*hi - *lo) / 2.0,
                along: stand.right(),
            }));
        let lamp = model.lamp.map(|l| {
            let at = stand.place(l.at);
            (0, crate::patch::Lamp { at, ..l })
        });
        self.out.lamps.extend(lamp);
        let own = self.things.len();
        let perches = model.perches.iter().map(|p| (own, stand, *p));
        self.out.perches.extend(perches);
        let flames: Vec<Patch> = model.flames.iter().flat_map(Flame::still).collect();
        self.things
            .extend(model.patches.iter().chain(&flames).map(|p| Patch {
                at: p.at.map(|v| stand.place(v)),
                normal: p.normal.map(|v| stand.turn(v)),
                ..*p
            }));
    }

    /// Stands a thing facing the street, `back` metres in front of the back wall.
    pub(crate) fn stand(&mut self, x: f32, back: f32, make: impl FnOnce(&mut Maker)) {
        self.put([x, FLOOR_Y, back - self.size.y], Vec2::Y, make);
    }

    /// Hangs a thing on the back wall.
    fn hang(&mut self, x: f32, make: impl FnOnce(&mut Maker)) {
        self.put([x, FLOOR_Y, 0.0 - self.size.y], Vec2::Y, make);
    }
}

fn walls(size: Vec2, window: [f32; 2]) -> Vec<Run> {
    let (w, d) = (size.x / 2.0, size.y);
    let corners = [
        Vec2::new(-w, -d),
        Vec2::new(w, -d),
        Vec2::new(w, 0.0),
        Vec2::new(-w, 0.0),
    ];
    (0..4)
        .map(|k| Run {
            a: corners[k],
            b: corners[(k + 1) % 4],
            thick: 0.1,
            side: None,
            // The front wall runs from right to left.
            openings: if k == 2 {
                let from = w - window[0] - window[1];
                let rect = Rect::new([from, WINDOW_Y[0]], [from + 2.0 * window[1], WINDOW_Y[1]]);
                let gap = Gap::Window { open: false };
                vec![Opening { rect, gap }]
            } else {
                Vec::new()
            },
        })
        .collect()
}

/// The tiles a shop's floor was laid with in `year`.
fn tiled_floor(year: YearCe, dice: &mut Dice) -> (S, Tint) {
    let white = tint(0xf2efe6);
    let greys = [0xb9b4a8, 0x8f8a80, 0xc7c0b0, 0x9aa09f];
    match dice.roll() {
        t if t < 0.4 => (S::Checks, white),
        t if t < 0.6 && (YearCe(1900.0)..YearCe(1960.0)).contains(&year) => (S::Hexagons, white),
        t if t < 0.7 && year >= YearCe(1925.0) => (S::Terrazzo, white),
        _ => (S::Tiles, tint(dice.pick(&greys))),
    }
}

/// What the room of `shop` is painted, tiled and floored with.
fn finish(shop: &Shop, style: &Style, dice: &mut Dice) -> ShopFinish {
    let year = shop.year;
    let pale = |dice: &mut Dice| {
        let hues = [0xeceee9, 0xe9e2cf, 0xcfe0dc, 0xe6d3c0, 0xd5dfe8];
        tint(dice.pick(&hues))
    };
    let washed = shop.trade.washed() && year >= YearCe(1870.0);
    let paint = pale(dice);
    let bold = tint(dice.pick(&[0x7c2f28, 0x2f5b52, 0x31485f, 0xb8893c, 0x59452f]));
    let boards = matches!(shop.trade, Trade::Tavern | Trade::Dining | Trade::Bookshop);
    let floor = if boards {
        (S::Boards, shade(style.wood, 0.9))
    } else if washed || year >= YearCe(1955.0) {
        tiled_floor(shop.year, dice)
    } else {
        (S::Boards, tint(0x9a7750))
    };
    let (wall, dado) = if washed {
        let tiles = if dice.chance(0.45) {
            style.tiling.wall
        } else if year >= YearCe(1904.0) {
            (S::Metro, pale(dice))
        } else {
            (S::Tiles, pale(dice))
        };
        let above = mix(paint, bold, dice.between(0.0, 0.45));
        ((S::Plaster, above), Some((tiles, 1.6)))
    } else if shop.trade == Trade::Tavern || year < YearCe(1950.0) {
        let panels = shade(style.wood, 0.85);
        let above = mix(paint, bold, dice.between(0.15, 0.7));
        ((S::Plaster, above), Some(((S::Boards, panels), 1.05)))
    } else {
        (
            (S::Plaster, mix(paint, bold, dice.between(0.15, 0.85))),
            None,
        )
    };
    ShopFinish {
        wall,
        dado,
        skirting: shade(bold, 0.8),
        floor,
        ceiling: (S::Plaster, tint(0xe9e6dd)),
    }
}

/// Goods to the ceiling behind a counter, with more of them in the window.
fn counter_shop(shop: &Shop, room: &mut Filled) {
    let (w, year) = (room.size.x, shop.year);
    let [shelf, inside, front] = shop.trade.wares(shop.year);
    let middle = 0.25;
    let long = (w - 1.5).max(1.6);
    match shop.trade {
        Trade::Butcher => {
            room.hang(middle, |m| goods::meat_rail(m, long));
        }
        _ => room.stand(middle, 0.0, |m| goods::shelves(m, w - 0.7, 2.25, shelf)),
    }
    room.stand(middle, 1.25, |m| {
        goods::counter(m, long, inside.first().copied());
    });
    room.stand(middle - long * 0.32, 1.25, goods::till);
    if shop.trade != Trade::Baker || year < YearCe(1950.0) {
        room.stand(middle + long * 0.3, 1.25, goods::scales);
    }
    let [at, half] = window(shop.width);
    let shown = 2.0 * half - 0.2;
    let near = room.size.y - 0.6;
    match shop.trade {
        Trade::Butcher | Trade::Fishmonger => {
            let ware = front[0];
            room.stand(at, near - 0.2, |m| goods::slab(m, shown, ware));
            if shop.trade == Trade::Butcher {
                // With room for the butcher between it and the counter.
                room.stand(w / 2.0 - 0.65, 2.2, crafts::chopping_block);
            }
        }
        Trade::Grocer => room.stand(at, near - 0.85, |m| goods::greens(m, shown)),
        _ => {
            let ware = room.dice.pick(front);
            room.stand(at, near, |m| goods::display(m, shown, ware));
        }
    }
    if year >= YearCe(1962.0) && matches!(shop.trade, Trade::Grocer | Trade::Sandwiches) {
        let side = w / 2.0 - 0.02;
        let z = 1.9 - room.size.y;
        room.put([side, FLOOR_Y, z], Vec2::NEG_X, goods::cooler);
    }
    if shop.trade == Trade::Sandwiches {
        room.hang(middle, |m| goods::menu(m, long * 0.8));
    }
}

/// Shelves to the ceiling on three walls, and what stands on the floor between them.
fn browsed(shop: &Shop, room: &mut Filled) {
    let (w, d, year) = (room.size.x, room.size.y, shop.year);
    let [shelf, inside, front] = shop.trade.wares(shop.year);
    let books = shop.trade == Trade::Bookshop;
    let high = if books { 2.5 } else { 2.15 };
    room.stand(0.0, 0.0, |m| goods::shelves(m, w - 0.1, high, shelf));
    // The door is on the left, so the shelves there stop short of it.
    for (side, short) in [(-1.0_f32, 1.5), (1.0, 0.75)] {
        let long = d - 0.35 - short;
        let at = [side * (w / 2.0 - 0.01), FLOOR_Y, -short - long / 2.0];
        let front = Vec2::new(-side, 0.0);
        room.put(at, front, |m| {
            goods::shelves(m, long, 2.1, shelf);
            goods::before_goods(m, long, 0.3);
        });
    }
    let [at, half] = window(shop.width);
    let shown = 2.0 * half - 0.2;
    room.stand(at, d - 0.6, |m| goods::display(m, shown, front[0]));
    let till = -w / 2.0 + 1.05;
    room.stand(till, 0.95, |m| {
        goods::counter(m, 1.1, inside.first().copied())
    });
    room.stand(till, 0.95, goods::till);
    let free = w / 2.0 - 0.4 - (till + 0.6);
    let middle = till + 0.6 + free / 2.0;
    if books {
        if year < YearCe(1960.0) {
            room.stand(middle, 0.0, pastimes::ladder);
        }
        room.stand(middle, 1.45, |m| {
            pastimes::book_table(m, (free - 0.5).clamp(0.8, 2.2))
        });
        return;
    }
    if free > 1.9 && year >= YearCe(1840.0) {
        let table = (free - 1.0).min(1.5);
        room.stand(middle + free / 2.0 - table / 2.0 - 0.1, 1.2, |m| {
            pastimes::train_table(m, table);
        });
        room.stand(till + 1.0, 2.0, pastimes::rocking_horse);
    } else {
        room.stand(middle, 1.6, pastimes::rocking_horse);
    }
    if year >= YearCe(1903.0) && room.dice.chance(0.6) {
        room.stand(middle, 0.45, pastimes::great_bear);
    } else {
        room.stand(middle, 0.4, pastimes::dolls_house);
    }
    room.hang(0.0, |m| pastimes::kites(m, w * 0.5));
}

/// Shelves behind a counter, with what the trade is known by between them and the window.
fn stocked(shop: &Shop, room: &mut Filled) {
    let (w, d, year) = (room.size.x, room.size.y, shop.year);
    let [shelf, inside, front] = shop.trade.wares(shop.year);
    let middle = 0.2;
    let long = (w - 1.7).max(1.5);
    room.stand(middle, 0.0, |m| goods::shelves(m, w - 0.6, 2.3, shelf));
    room.stand(middle, 1.2, |m| {
        goods::counter(m, long, inside.first().copied())
    });
    room.stand(middle - long * 0.34, 1.2, goods::till);
    let aside = middle + long * 0.26;
    match shop.trade {
        Trade::Chemist if year < YearCe(1960.0) => room.stand(aside, 1.2, services::carboys),
        Trade::Stationer if (YearCe(1890.0)..YearCe(1990.0)).contains(&year) => {
            room.stand(aside, 1.2, services::typewriter);
        }
        _ => {}
    }
    let [at, half] = window(shop.width);
    let shown = 2.0 * half - 0.2;
    if shop.trade == Trade::Florist {
        room.stand(at, d - 1.45, |m| goods::stand_of(m, shown, front[0]));
        return;
    }
    let ware = room.dice.pick(front);
    if shop.trade == Trade::Electronics && services::PEAR_YEARS.contains(&year) {
        room.stand(at, d - 0.6, |m| {
            goods::display_beside(m, shown, ware, services::PEAR_M);
            services::pear_computer(m, goods::DISPLAY_M);
        });
    } else {
        room.stand(at, d - 0.6, |m| goods::display(m, shown, ware));
    }
    let side = w / 2.0 - 0.02;
    match shop.trade {
        Trade::Draper | Trade::Hatter | Trade::Boutique => {
            room.stand(w / 2.0 - 0.5, 2.15, services::figure);
            room.stand(w / 2.0 - 1.15, 2.05, services::figure);
            if shop.trade == Trade::Boutique {
                room.put([side, FLOOR_Y, -1.75], Vec2::NEG_X, |m| {
                    services::rail(m, 1.6)
                });
                room.put([-side, FLOOR_Y, -2.2], Vec2::X, |m| {
                    services::rail(m, 1.4);
                    goods::before_goods(m, 1.4, 0.5);
                });
            }
        }
        Trade::Perfumer => {
            room.put([side, FLOOR_Y, -d * 0.5], Vec2::NEG_X, |m| {
                services::vanity(m, 1.4)
            });
        }
        Trade::Optician | Trade::Cobbler => {
            room.put([side, FLOOR_Y, -d * 0.45], Vec2::NEG_X, |m| {
                services::waiting(m, 1.4)
            });
        }
        // With room for the smith between it and the counter.
        Trade::Smith => room.stand(w / 2.0 - 0.75, 2.75_f32.min(d - 1.0), crafts::anvil),
        Trade::Printer => room.stand(w / 2.0 - 0.7, 1.95, crafts::press),
        Trade::Chandler => {
            room.stand(w / 2.0 - 0.9, 2.05, |m| crafts::dipping_frame(m, 1.4));
        }
        Trade::Cooper => room.stand(w / 2.0 - 1.0, 2.0, |m| crafts::cooperage(m, 1.6)),
        Trade::Music if year < YearCe(1945.0) => {
            room.stand(w / 2.0 - 0.55, 1.95, services::gramophone);
            room.stand(w / 2.0 - 1.35, 1.95, services::gramophone);
        }
        Trade::Music => {
            let bin = (w * 0.5).min(2.4);
            room.stand(w / 2.0 - bin / 2.0 - 0.15, 1.95, |m| {
                services::record_bin(m, bin)
            });
        }
        _ => {}
    }
}

/// Places people come to for something done, not for goods.
fn served(shop: &Shop, room: &mut Filled) {
    let (w, d, year) = (room.size.x, room.size.y, shop.year);
    let long = (w - 0.6).max(1.5);
    let (right, side) = (w / 2.0 - 0.5, w / 2.0 - 0.02);
    match shop.trade {
        Trade::Bank => {
            room.hang(w * 0.16, services::vault);
            room.stand(0.0, 2.0, |m| services::tellers(m, long));
        }
        Trade::Barber => {
            room.stand(0.0, 0.0, |m| services::barber(m, long));
            room.put([side, FLOOR_Y, -1.5], Vec2::NEG_X, |m| {
                services::waiting(m, 1.5)
            });
        }
        Trade::Surgery => {
            room.stand(-w * 0.2, 0.0, |m| {
                goods::shelves(m, w * 0.45, 1.9, &[Ware::Jars, Ware::Bottles])
            });
            room.stand(w * 0.12, 1.3, services::surgery_chair);
            room.put([side, FLOOR_Y, -1.35], Vec2::NEG_X, |m| {
                services::waiting(m, 1.4)
            });
        }
        Trade::Laundry => {
            room.stand(0.0, 0.0, |m| services::washers(m, long));
            room.put([side, FLOOR_Y, -1.9], Vec2::NEG_X, |m| {
                services::waiting(m, 1.9)
            });
            room.stand(0.0, 2.0, |m| m.table((w * 0.45).min(2.4), 0.7, 0.85, 0.0));
        }
        Trade::Telegraph => {
            room.stand(0.0, 0.0, |m| services::pigeonholes(m, long));
            room.stand(0.0, 1.35, |m| goods::counter(m, long, None));
            room.stand(-long * 0.2, 1.35, services::telegraph);
            room.stand(long * 0.22, 1.35, services::telegraph);
        }
        Trade::Cycles => {
            room.stand(-w * 0.22, 0.0, |m| {
                goods::shelves(m, w * 0.42, 2.0, &[Ware::Tools, Ware::Tins])
            });
            // One hangs on the wall.
            room.put([w * 0.24, 1.37, -d], Vec2::Y, |m| {
                services::bicycle(m, 0.27)
            });
            room.stand(w * 0.24, 0.35, |m| services::bicycle(m, 0.27));
            let n = ((w - 0.3) / 1.75).floor().max(1.0) as i32;
            for (row, k) in (0..2).flat_map(|r| (0..n).map(move |k| (r, k))) {
                let x = (k as f32 - (n - 1) as f32 / 2.0) * 1.75;
                room.stand(x, d - 1.0 - 0.75 * row as f32, |m| {
                    services::bicycle(m, 0.25)
                });
            }
        }
        Trade::Travel => {
            room.stand(0.0, 0.0, |m| {
                goods::shelves(m, long, 1.0, &[Ware::Books, Ware::Packets])
            });
            for k in 0..((long / 0.95) as i32) {
                let x = (k as f32 + 0.5) * 0.95 - long / 2.0;
                room.put([x, 1.75, -d], Vec2::Y, goods::picture);
            }
            let n = (w / 2.0).floor().max(1.0) as i32;
            for k in 0..n {
                let x = (k as f32 - (n - 1) as f32 / 2.0) * 2.0;
                room.stand(x, 1.6, services::desk);
            }
            room.put([0.1, 2.05, 0.35 - d * 0.35], Vec2::Y, services::airliner);
        }
        _ => {
            // The photographer's studio, till people took their own pictures.
            room.stand(w * 0.1, 0.0, services::studio);
            room.stand(-w / 2.0 + 0.95, 1.2, |m| {
                goods::counter(m, 1.2, Some(Ware::Cameras))
            });
            let [at, half] = window(shop.width);
            room.stand(at, d - 0.6, |m| {
                goods::display(m, 2.0 * half - 0.2, Ware::Cameras)
            });
        }
    }
    if matches!(shop.trade, Trade::Bank | Trade::Telegraph) && year < YearCe(1990.0) {
        room.put([side, 1.95, -1.4], Vec2::NEG_X, goods::picture);
        room.stand(right, d - 1.0, |m| services::waiting(m, 0.6));
    }
}

/// Rows of shelves that people serve themselves from, with the till by the door.
fn aisles(shop: &Shop, room: &mut Filled) {
    let (w, d) = (room.size.x, room.size.y);
    let [at, _] = window(shop.width);
    let tapes = shop.trade == Trade::Videos;
    let shelf: &[Ware] = if tapes {
        &[Ware::Tapes]
    } else {
        &[Ware::Bottles, Ware::Packets, Ware::Tins]
    };
    room.stand(0.0, 0.0, |m| {
        goods::shelves(m, w - 0.3, 2.0, shelf);
        goods::before_goods(m, w - 0.3, 0.3);
    });
    let rows = ((w - 2.0) / 1.55).floor().max(1.0) as i32;
    for k in 0..rows {
        let x = at + (k as f32 - (rows - 1) as f32 / 2.0) * 1.55;
        room.stand(x, 1.2, |m| goods::gondola(m, d - 2.4));
        for side in [-1.0_f32, 1.0] {
            let at = [x + side * 0.4, FLOOR_Y, 1.2 + (d - 2.4) / 2.0 - d];
            room.put(at, Vec2::new(side, 0.0), |m| {
                goods::before_goods(m, d - 2.4, 0.0)
            });
        }
    }
    let side = w / 2.0 - 0.02;
    if tapes {
        room.put([side, 1.95, -d * 0.45], Vec2::NEG_X, goods::picture);
    } else {
        room.put([side, FLOOR_Y, -d * 0.45], Vec2::NEG_X, goods::cooler);
    }
    let x = -w / 2.0 + 0.75;
    room.stand(x, d - 2.3, |m| goods::counter(m, 0.9, None));
    room.stand(x, d - 2.3, goods::till);
}

/// Tables before a bar or a cooking counter.
fn tables(shop: &Shop, room: &mut Filled) {
    let (w, d, year) = (room.size.x, room.size.y, shop.year);
    let long = (w - 1.0).max(2.0);
    let [shelf, inside, _] = shop.trade.wares(shop.year);
    match shop.trade.cooking() {
        Some(how) => {
            room.stand(0.1, 0.0, |m| goods::kitchen(m, how, long));
            room.stand(0.1, 1.35, |m| goods::counter(m, long, None));
            if how != Cooking::Oven {
                room.hang(0.1, |m| goods::menu(m, long * 0.85));
            }
        }
        None if shop.trade == Trade::Tavern => {
            if year < YearCe(1930.0) && room.dice.chance(0.6) {
                room.stand(0.1, 0.0, |m| goods::casks(m, long));
            } else {
                room.stand(0.1, 0.0, |m| goods::back_bar(m, long));
            }
            room.stand(0.1, 1.35, |m| goods::counter(m, long, None));
            room.stand(0.1 + long * 0.2, 1.35, goods::taps);
        }
        None => {
            room.stand(0.1, 0.0, |m| goods::shelves(m, long, 1.75, shelf));
            room.stand(0.1, 1.35, |m| {
                goods::counter(m, long, inside.first().copied())
            });
            room.stand(0.1 + long * 0.22, 1.35, goods::urn);
            room.stand(0.1 - long * 0.05, 1.35, |m| goods::cakes(m, 0.9));
            room.hang(0.1, |m| goods::menu(m, long * 0.6));
        }
    }
    room.stand(0.1 - long * 0.36, 1.35, goods::till);
    let booths = year >= YearCe(1950.0)
        && matches!(shop.trade, Trade::Burgers | Trade::Fountain | Trade::Pizza);
    let stools = booths
        || year >= YearCe(1920.0)
            && matches!(shop.trade, Trade::Sushi | Trade::Cafe | Trade::Tavern);
    if stools {
        room.stand(0.1, 2.35, |m| goods::stools(m, long - 0.4));
    }
    let boards = shop.trade == Trade::Tavern && year < YearCe(1960.0);
    let (step, half) = if boards || booths {
        (1.95, 0.95)
    } else {
        (1.35, 0.5)
    };
    let n = ((w - 1.2) / step).floor().max(1.0) as i32;
    for k in 0..n {
        // The door is on the left.
        let x = w / 2.0 - half - 0.1 - k as f32 * step;
        let z = d - 1.05;
        if booths {
            room.stand(x, z, goods::booth);
        } else if boards {
            room.stand(x, z, |m| goods::board(m, 1.6));
        } else {
            let turn = room.dice.between(-0.5, 0.5);
            let at = [x, FLOOR_Y, z - d];
            room.put(at, Vec2::from_angle(1.57 + turn), goods::table_for_two);
        }
    }
}

/// Makes the room of `shop` at `hour`.
pub fn shop_room(shop: &Shop, hour: Hour) -> ShopRoom {
    let shell = fitted_out(shop);
    let (home, furniture) = (&shell.home, &shell.furniture);
    ShopRoom {
        people: staffed(home, furniture, (shop.trade, &shell.style), hour),
        deep: shell.deep,
        meshes: shell.meshes(hour),
    }
}

/// A shop's room with all that is in it but people.
pub(crate) struct Fitted {
    home: Home,
    style: Style,
    furniture: Furniture,
    things: Vec<Patch>,
    /// Where the window's middle is, and half its width.
    glass: [f32; 2],
    pub deep: f32,
}

impl Fitted {
    pub fn meshes(self, hour: Hour) -> Vec<(S, Mesh)> {
        meshes(&self.home, &self.furniture, self.things, hour, self.glass)
    }
}

pub(crate) fn fitted_out(shop: &Shop) -> Fitted {
    let place = Place {
        kit: "",
        form: "",
        part: shop.part,
        lat_lon: shop.lat_lon,
        year: shop.year,
        warmth: Warmth::Mild,
        flue: None,
    };
    let style = style(&place, shop.seed);
    let mut dice = Dice::new(pcg(shop.seed ^ 0x5f0b_11d3));
    let aisled = shop.trade == Trade::Videos
        || shop.trade == Trade::Grocer
            && shop.year >= YearCe(1950.0)
            && shop.joke != Some(Joke::Cat)
            && dice.chance(0.6);
    let seated = !matches!(
        shop.trade,
        Trade::Baker
            | Trade::Butcher
            | Trade::Fishmonger
            | Trade::Grocer
            | Trade::Sandwiches
            | Trade::Bookshop
            | Trade::Toyshop
    ) && !shop.trade.shows()
        && !shop.trade.serves(shop.year);
    let browsing = matches!(shop.trade, Trade::Bookshop | Trade::Toyshop);
    let deep = if aisled {
        5.6
    } else if browsing {
        4.4
    } else if seated {
        4.9
    } else {
        3.9
    };
    let size = Vec2::new(shop.width - 0.2, deep);
    let glass = window(shop.width);
    let home = Home {
        rooms: vec![Room {
            role: Role::One,
            storey: 0,
            y: [FLOOR_Y, CEILING_Y],
            roof: Vec::new(),
            walls: walls(size, glass),
        }],
        stairs: Vec::new(),
        ways: Vec::new(),
        seed: shop.seed,
        flat: true,
    };
    let mut patches = Vec::new();
    crate::rooms::shop(
        &home.rooms[0],
        finish(shop, &style, &mut dice),
        &mut patches,
    );
    let mut room = Filled {
        style: &style,
        dice,
        size,
        out: Furniture::default(),
        things: patches,
    };
    if aisled {
        aisles(shop, &mut room);
    } else if browsing {
        browsed(shop, &mut room);
    } else if shop.trade.serves(shop.year) {
        served(shop, &mut room);
    } else if shop.trade.shows() {
        stocked(shop, &mut room);
    } else if seated {
        tables(shop, &mut room);
    } else {
        counter_shop(shop, &mut room);
    }
    let tubes = shop.year >= YearCe(1955.0)
        && !matches!(shop.trade, Trade::Tavern | Trade::Dining | Trade::Bookshop);
    let lamps = (size.x / 2.2).round().max(1.0) as i32;
    for (k, row) in (0..lamps).flat_map(|k| [(k, 0.35), (k, 0.72)]) {
        let x = (k as f32 - (lamps - 1) as f32 / 2.0) * size.x / lamps as f32;
        let at = [x, CEILING_Y, -deep * row];
        room.put(at, Vec2::Y, |m| goods::shop_lamp(m, tubes));
    }
    room.put(
        [-size.x / 2.0 + 0.01, 2.25, -deep * 0.5],
        Vec2::X,
        goods::clock,
    );
    if let Some(joke) = shop.joke {
        let x = size.x * 0.12;
        let at = match joke.spot() {
            Spot::Counter => [x, FLOOR_Y, 1.25 - deep],
            Spot::Floor if joke == Joke::Train => [-size.x * 0.22, FLOOR_Y, -2.0],
            Spot::Floor => [x, FLOOR_Y, -1.75],
            Spot::Ceiling => [glass[0], CEILING_Y - 0.62, -deep * 0.6],
            Spot::Wall => [size.x * 0.2, 2.25, -deep],
        };
        room.put(at, Vec2::Y, |m| joke.make(m));
    }
    if seated {
        for (side, z) in [(-1.0_f32, 0.78), (1.0, 0.3), (1.0, 0.62)] {
            let at = [side * (size.x / 2.0 - 0.01), 1.95, -deep * z];
            room.put(at, Vec2::new(-side, 0.0), goods::picture);
        }
    }
    let (furniture, things) = (room.out, room.things);
    Fitted {
        home,
        style,
        furniture,
        things,
        glass,
        deep,
    }
}

/// Those who are in the shop that is `home` and has `furniture`, in its light.
pub(crate) fn staffed(
    home: &Home,
    furniture: &Furniture,
    (trade, style): (Trade, &Style),
    hour: Hour,
) -> Vec<(Person, Shape)> {
    let room = &home.rooms[0];
    let mut people = staff(room, furniture, trade, style, (hour.night, home.seed));
    for (one, _) in &mut people {
        let chest = one.at * (one.hips + one.head.neck * 0.8);
        let light = light::round(home, furniture, (0, chest), hour.night);
        one.light = light.map(|c| c * hour.gain);
    }
    people
}

/// Whether the face of `p` can be seen through the window: whether any of the window is before
/// it. What is seen of the room is seen along a line through the glass, so all else, such as the
/// backs of jars, is never drawn.
fn faces(p: &Patch, [at, half]: [f32; 2]) -> bool {
    let [a, b, c, d] = p.at;
    let across = (c - a).cross(d - b);
    let out = across * across.dot(p.normal.iter().sum()).signum();
    let mid = (a + b + c + d) / 4.0;
    // A curved face's corners do not lie on one plane.
    let slack = 1e-3 * out.length();
    [at - half, at + half].iter().any(|x| {
        let seen = |y: &f32| out.dot(Vec3::new(*x, *y, 0.0) - mid) > -slack;
        WINDOW_Y.iter().any(seen)
    })
}

/// The patches as lit meshes, one to a surface.
fn meshes(
    home: &Home,
    furniture: &Furniture,
    things: Vec<Patch>,
    hour: Hour,
    window: [f32; 2],
) -> Vec<(S, Mesh)> {
    let things = things.into_iter().filter(|p| faces(p, window));
    let patches: Vec<(usize, Patch)> = things.map(|p| (0, p)).collect();
    let lit: Vec<[Lit; 4]> = light(home, furniture, &patches, hour.night, hour.gain);
    let own = |s: S| {
        let all = patches.iter().zip(&lit);
        let own = all.filter(move |((_, p), _)| p.surface == s);
        let made = mesh(own.map(|((_, p), c)| (p, *c)));
        let through = vec![window; made.count_vertices()];
        (
            s,
            made.with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, through),
        )
    };
    let surfaces = S::of(patches.iter().map(|p| &p.1));
    surfaces.into_iter().map(own).collect()
}

#[cfg(test)]
#[path = "shop_tests.rs"]
mod tests;
