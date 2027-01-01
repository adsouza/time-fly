//! What stands in each room: the pieces a tradition puts in a room of its kind, set along the
//! walls, about the middle and under the ceiling, clear of doorways, stairs and open windows,
//! until the room is as full as such rooms were.

use bevy_math::{Vec2, Vec3};
use timefly_core::culture::hominins::Hominin;
use timefly_core::deep_time::YearCe;
use timefly_core::settlement::world_parts::WorldPart;

mod viewing;

use crate::facade::pcg;
use crate::layout::Role;
pub use crate::parts::{Furniture, Mirror};
use crate::parts::{Glass, Piece, Spot};
use crate::patch::{Lamp, Patch, Solid, Stand};
use crate::plan::{Gap, Home, Room, Stair};
use crate::stock::{Model, Plumbing, make, plumbing};
use crate::style::{Dice, Flue, Style, Tradition as T};

/// A rectangle on the floor turned any way.
#[derive(Copy, Clone, Debug)]
struct Spread {
    mid: Vec2,
    half: Vec2,
    /// Its own x axis.
    along: Vec2,
    /// The heights (m) over the floor it is taken from and to.
    y: [f32; 2],
}

impl Spread {
    fn corners(&self) -> [Vec2; 4] {
        let (a, b) = (self.along * self.half.x, self.along.perp() * self.half.y);
        [
            self.mid - a - b,
            self.mid + a - b,
            self.mid + a + b,
            self.mid - a + b,
        ]
    }

    fn meets(&self, other: &Spread) -> bool {
        if self.y[0] >= other.y[1] || other.y[0] >= self.y[1] {
            return false;
        }
        let (p, q) = (self.corners(), other.corners());
        let axes = [
            self.along,
            self.along.perp(),
            other.along,
            other.along.perp(),
        ];
        axes.into_iter().all(|axis| {
            let span = |c: &[Vec2; 4]| {
                let d = c.map(|v| v.dot(axis));
                (
                    d.into_iter().fold(f32::INFINITY, f32::min),
                    d.into_iter().fold(f32::NEG_INFINITY, f32::max),
                )
            };
            let ((a, b), (c, d)) = (span(&p), span(&q));
            a < d - 1e-3 && c < b - 1e-3
        })
    }
}

/// How likely each piece is, in the order a room is filled.
type Wants = Vec<(Piece, f32)>;

use Piece::*;
use Role as R;

/// What a room is used for: the only room there is, for everything.
#[derive(Copy, Clone)]
struct Uses {
    role: Role,
    one: bool,
    living: bool,
    kitchen: bool,
    bed: bool,
    store: bool,
}

impl Uses {
    fn of(role: Role) -> Self {
        let one = role == R::One;
        Self {
            role,
            one,
            living: one || role == R::Living,
            kitchen: one || role == R::Kitchen,
            bed: one || role == R::Bed,
            store: role == R::Store,
        }
    }
}

/// What people had in a room before chimneys, and in the lands of the divan and the great stove.
fn ancient(style: &Style, uses: Uses, add: &mut impl FnMut(bool, &[(Piece, f32)])) {
    let Uses {
        one,
        living,
        kitchen,
        bed,
        role,
        ..
    } = uses;
    match style.tradition {
        T::Camp => {
            if style.hominin == Hominin::Sapiens {
                add(
                    true,
                    &[
                        (Hearth, 1.0),
                        (Furs, 1.0),
                        (Furs, 0.8),
                        (Spears, 0.6),
                        (Baskets, 0.6),
                        (Sacks, 0.4),
                    ],
                );
            } else {
                add(
                    true,
                    &[(Hearth, 1.0), (Furs, 1.0), (Furs, 0.8), (Spears, 0.6)],
                );
            }
        }
        T::MudBrick => {
            add(
                living,
                &[
                    (LowTable, 0.7),
                    (Mats, 0.8),
                    (Bench, 0.6),
                    (LampStand, 0.8),
                    (Loom, 0.45),
                    (Hanging, 0.3),
                ],
            );
            add(
                kitchen,
                &[(ClayOven, 1.0), (Quern, 0.9), (Jars, 0.9), (BigJar, 0.6)],
            );
            add(
                bed,
                &[
                    (PlainBed, 0.8),
                    (Chest, 0.7),
                    (Mats, 0.4),
                    (LampStand, 0.4),
                    (Jars, 0.4),
                    (Stools, 0.3),
                ],
            );
        }
        T::Classical => {
            add(
                living,
                &[
                    (Couch, 1.0),
                    (Couch, 0.7),
                    (Brazier, 0.7),
                    (LampStand, 0.9),
                    (Loom, 0.4),
                    (Rug, 0.3),
                ],
            );
            add(
                kitchen,
                &[
                    (ClayOven, 1.0),
                    (Trestle, 0.4),
                    (Jars, 1.0),
                    (ShelfOfPots, 0.7),
                    (Quern, 0.6),
                ],
            );
            add(
                bed,
                &[(Couch, 0.9), (Chest, 0.9), (Stools, 0.5), (LampStand, 0.6)],
            );
        }
        T::Medina => {
            add(
                living,
                &[
                    (Divan, 1.0),
                    (Rug, 1.0),
                    (TrayTable, 1.0),
                    (Divan, 0.8),
                    (Lantern, 0.9),
                    (Chest, 0.4),
                    (Hanging, 0.2),
                ],
            );
            add(
                kitchen,
                &[
                    (ClayOven, 1.0),
                    (Jars, 0.9),
                    (ShelfOfPots, 0.7),
                    (BigJar, 0.6),
                    (Mortar, 0.6),
                ],
            );
            add(
                bed,
                &[
                    (MatBed, 1.0),
                    (Chest, 0.9),
                    (Rug, 0.7),
                    (Cushions, 0.4),
                    (Lantern, 0.6),
                ],
            );
        }
        T::OldEurope => {
            add(
                living,
                &[
                    (Hearth, 0.9),
                    (Trestle, if one { 0.4 } else { 0.9 }),
                    (Bench, 0.7),
                    (Chest, 0.6),
                    (Loom, 0.5),
                    (Hanging, 0.6),
                ],
            );
            add(
                kitchen,
                &[
                    (ShelfOfPots, 0.6),
                    (Barrel, 0.8),
                    (Quern, 0.5),
                    (Baskets, 0.5),
                ],
            );
            add(
                bed,
                &[
                    (BoxBed, 0.7),
                    (Furs, 0.6),
                    (Chest, 0.8),
                    (Cradle, 0.3),
                    (Stools, 0.5),
                ],
            );
        }
        T::Izba => {
            add(
                living || kitchen,
                &[
                    (GreatStove, 1.0),
                    (Trestle, 0.9),
                    (Bench, 1.0),
                    (Icons, 0.9),
                    (ShelfOfPots, 0.7),
                    (Cradle, 0.4),
                    (Loom, 0.3),
                ],
            );
            add(
                role == R::Bed,
                &[(PlainBed, 1.0), (Chest, 1.0), (Icons, 0.6), (Rug, 0.4)],
            );
        }
        _ => {}
    }
}

/// What people of the West had in a room since they have had chimneys.
fn western(style: &Style, uses: Uses, add: &mut impl FnMut(bool, &[(Piece, f32)])) {
    let Uses {
        living,
        kitchen,
        bed,
        role,
        ..
    } = uses;
    match style.tradition {
        T::EarlyModern => {
            add(
                living,
                &[
                    (Fireplace, 1.0),
                    (Trestle, 0.6),
                    (Settle, 0.8),
                    (LongClock, 0.5),
                    (Dresser, 0.5),
                    (LookingGlass, 0.5),
                    (Picture, 0.7),
                    (Chest, 0.5),
                    (Rug, 0.3),
                ],
            );
            add(
                kitchen,
                &[
                    (Fireplace, 0.9),
                    (Dresser, 0.9),
                    (Trestle, 0.7),
                    (Barrel, 0.6),
                    (Hanging, 0.7),
                    (Stools, 0.6),
                ],
            );
            add(
                bed,
                &[
                    (FourPoster, 0.9),
                    (PlainBed, 0.4),
                    (Chest, 0.8),
                    (WashStand, 0.6),
                    (Stools, 0.4),
                    (LookingGlass, 0.3),
                ],
            );
        }
        T::Victorian => {
            add(
                living,
                &[
                    (Fireplace, 1.0),
                    (Rug, 0.95),
                    (Sofa, 0.8),
                    (Armchair, 0.9),
                    (RoundTable, 0.7),
                    (Piano, 0.45),
                    (LookingGlass, 0.7),
                    (Picture, 0.9),
                    (Picture, 0.6),
                    (LongClock, 0.4),
                    (Plant, 0.6),
                    (Bookcase, 0.4),
                    (Lantern, 0.8),
                ],
            );
            add(
                kitchen,
                &[
                    (Range, 1.0),
                    (Dresser, 1.0),
                    (Trestle, 0.8),
                    (ShelfOfPots, 0.5),
                    (Barrel, 0.3),
                    (Lantern, 0.7),
                ],
            );
            add(
                bed,
                &[
                    (BrassBed, 1.0),
                    (Wardrobe, 0.9),
                    (WashStand, 1.0),
                    (LookingGlass, 0.5),
                    (Rug, 0.6),
                    (Chest, 0.4),
                    (Picture, 0.5),
                ],
            );
        }
        T::MidCentury => {
            // Few had a set by 1950, and hardly anyone outside North America and Britain.
            let set = match style.part {
                _ if style.year < YearCe(1948.0) => 0.0,
                WorldPart::NorthAmerica => 0.35,
                WorldPart::NorthernEurope => 0.12,
                _ => 0.0,
            };
            add(living, &[(Television, set)]);
            add(
                living,
                &[
                    (Rug, 0.9),
                    (Sofa, 0.9),
                    (Fireplace, if style.flue.is_some() { 1.0 } else { 0.55 }),
                    (Armchair, 0.9),
                    (Radio, 0.85),
                    (FloorLamp, 0.8),
                    (Picture, 0.8),
                    (Piano, 0.2),
                    (Bookcase, 0.5),
                    (Pendant, 0.7),
                    (LookingGlass, 0.3),
                    (Plant, 0.3),
                ],
            );
            add(
                kitchen,
                &[
                    (KitchenUnits, 0.9),
                    (IronStove, 0.8),
                    (Dining, 0.8),
                    (Fridge, 0.35),
                    (Dresser, 0.4),
                    (Pendant, 1.0),
                ],
            );
            add(
                bed,
                &[
                    (BrassBed, 0.6),
                    (PlainBed, 0.6),
                    (Wardrobe, 0.9),
                    (Rug, 0.6),
                    (LookingGlass, 0.5),
                    (Chest, 0.4),
                    (Picture, 0.4),
                    (Pendant, 0.9),
                ],
            );
        }
        T::Contemporary => contemporary(style, role, add),
        _ => {}
    }
}

/// What people of the East had in a room.
fn eastern(style: &Style, uses: Uses, add: &mut impl FnMut(bool, &[(Piece, f32)])) {
    let Uses {
        living,
        kitchen,
        bed,
        ..
    } = uses;
    match style.tradition {
        T::China => {
            let chairs = style.year >= YearCe(900.0);
            add(
                living,
                &[
                    (if chairs { SquareTable } else { LowTable }, 1.0),
                    (Scroll, 0.9),
                    (Screen, 0.6),
                    (Tansu, 0.6),
                    (Jars, 0.6),
                    (Lantern, 0.9),
                    (if chairs { Settle } else { Mats }, 0.7),
                ],
            );
            add(
                kitchen,
                &[
                    (ClayOven, 1.0),
                    (BigJar, 0.9),
                    (ShelfOfPots, 0.7),
                    (Baskets, 0.6),
                ],
            );
            add(
                bed,
                &[
                    (if chairs { FourPoster } else { Kang }, 0.7),
                    (Kang, 0.5),
                    (Chest, 0.8),
                    (Screen, 0.3),
                    (Lantern, 0.5),
                ],
            );
        }
        T::Japan => {
            add(
                living,
                &[
                    (LowTable, 1.0),
                    (Scroll, 0.9),
                    (Screen, 0.6),
                    (Tansu, 0.7),
                    (Lantern, 0.8),
                    (Jars, 0.3),
                ],
            );
            add(
                kitchen,
                &[
                    (ClayOven, 0.9),
                    (Hearth, 0.4),
                    (ShelfOfPots, 0.7),
                    (Barrel, 0.6),
                    (BigJar, 0.6),
                ],
            );
            add(
                bed,
                &[
                    (MatBed, 1.0),
                    (MatBed, 0.6),
                    (Tansu, 0.9),
                    (Screen, 0.4),
                    (Lantern, 0.6),
                ],
            );
        }
        T::SouthAsia => {
            add(
                living,
                &[
                    (Charpoy, 0.8),
                    (Rug, 0.6),
                    (Cushions, 0.5),
                    (Chest, 0.8),
                    (Icons, 0.6),
                    (Picture, 0.3),
                    (Stools, 0.5),
                ],
            );
            add(
                kitchen,
                &[
                    (ClayOven, 1.0),
                    (Jars, 0.9),
                    (ShelfOfPots, 0.8),
                    (BigJar, 0.5),
                    (Quern, 0.6),
                ],
            );
            add(
                bed,
                &[(Charpoy, 1.0), (Charpoy, 0.5), (Chest, 0.9), (Mats, 0.4)],
            );
        }
        T::Stilts => {
            add(
                living,
                &[
                    (Mats, 1.0),
                    (LowTable, 0.7),
                    (Cushions, 0.5),
                    (Chest, 0.6),
                    (Drum, 0.4),
                    (Jars, 0.6),
                    (Loom, 0.3),
                ],
            );
            add(
                kitchen,
                &[
                    (Hearth, 0.9),
                    (Jars, 0.8),
                    (Mortar, 0.8),
                    (Baskets, 0.8),
                    (Hanging, 0.6),
                ],
            );
            add(
                bed,
                &[
                    (MatBed, 1.0),
                    (MatBed, 0.6),
                    (Chest, 0.7),
                    (Hammock, 0.3),
                    (Baskets, 0.6),
                    (Mats, 0.4),
                    (Hanging, 0.4),
                ],
            );
        }
        _ => {}
    }
}

/// What people of Africa, the Americas, the steppe and the islands had in a room.
fn southern(style: &Style, uses: Uses, add: &mut impl FnMut(bool, &[(Piece, f32)])) {
    let Uses {
        one,
        living,
        kitchen,
        bed,
        store,
        ..
    } = uses;
    match style.tradition {
        T::Africa => {
            add(
                living,
                &[
                    (Hearth, if one { 0.8 } else { 0.3 }),
                    (Stools, 0.9),
                    (Mats, 0.8),
                    (Drum, 0.4),
                    (BigJar, 0.5),
                ],
            );
            add(
                kitchen,
                &[(Mortar, 0.9), (Jars, 0.9), (Baskets, 0.8), (Hanging, 0.5)],
            );
            add(
                bed,
                &[
                    (SleepingBench, 0.7),
                    (MatBed, 0.5),
                    (Chest, 0.4),
                    (Baskets, 0.6),
                    (Hanging, 0.4),
                    (Mats, 0.4),
                ],
            );
        }
        T::Adobe => {
            add(
                living,
                &[
                    (Hearth, if one { 0.8 } else { 0.4 }),
                    (Mats, 0.9),
                    (Stools, 0.6),
                    (Loom, 0.4),
                ],
            );
            add(
                kitchen,
                &[
                    (Quern, 1.0),
                    (Jars, 0.9),
                    (Baskets, 0.8),
                    (Hanging, 0.8),
                    (BigJar, 0.4),
                ],
            );
            add(
                bed,
                &[
                    (MatBed, 0.7),
                    (Hammock, 0.4),
                    (SleepingBench, 0.4),
                    (Baskets, 0.5),
                    (Mats, 0.5),
                    (Hanging, 0.4),
                    (Jars, 0.4),
                ],
            );
        }
        T::Woodland => add(
            !store,
            &[
                (Hearth, 1.0),
                (SleepingBench, 1.0),
                (SleepingBench, 0.8),
                (Furs, 0.6),
                (Baskets, 0.9),
                (Hanging, 0.9),
                (Jars, 0.6),
                (Mortar, 0.5),
                (Mats, 0.5),
            ],
        ),
        T::Yurt => add(
            !store,
            &[
                (Hearth, 1.0),
                (Chests, 1.0),
                (PlainBed, 0.9),
                (PlainBed, 0.7),
                (LowTable, 0.4),
                (Sacks, 0.4),
                (Icons, 0.3),
            ],
        ),
        T::Pacific => add(
            !store,
            &[
                (Mats, 1.0),
                (Mats, 0.8),
                (LowTable, 0.2),
                (Baskets, 0.9),
                (MatBed, 0.7),
                (Drum, 0.6),
                (Hanging, 0.6),
                (Stools, 0.3),
            ],
        ),
        T::Arctic => add(
            !store,
            &[
                (SleepingBench, 1.0),
                (LampStand, 0.9),
                (Furs, 0.7),
                (Spears, 0.8),
                (Baskets, 0.5),
                (Hanging, 0.6),
                (Hearth, 0.3),
            ],
        ),
        _ => {}
    }
}

/// What people of the style's tradition keep in a room for `role`.
fn wants(style: &Style, role: Role) -> Wants {
    if role == R::Bath {
        return Vec::new();
    }
    let uses = Uses::of(role);
    let mut w: Wants = Vec::new();
    let mut add = |when: bool, pieces: &[(Piece, f32)]| {
        if when {
            w.extend_from_slice(pieces);
        }
    };
    match style.tradition {
        T::Camp | T::MudBrick | T::Classical | T::Medina | T::OldEurope | T::Izba => {
            ancient(style, uses, &mut add)
        }
        T::EarlyModern | T::Victorian | T::MidCentury | T::Contemporary => {
            western(style, uses, &mut add)
        }
        T::China | T::Japan | T::SouthAsia | T::Stilts => eastern(style, uses, &mut add),
        T::Africa | T::Adobe | T::Woodland | T::Yurt | T::Pacific | T::Arctic => {
            southern(style, uses, &mut add)
        }
    }
    let old = !matches!(style.tradition, T::Contemporary);
    add(
        uses.store && old,
        &[
            (Sacks, 0.8),
            (Barrel, 0.6),
            (BigJar, 0.7),
            (Baskets, 0.9),
            (Jars, 0.6),
            (Chest, 0.5),
            (Hanging, 0.4),
        ],
    );
    add(
        role == R::Study && old,
        &[
            (Desk, 1.0),
            (Bookcase, 0.9),
            (Bookcase, 0.6),
            (Rug, 0.6),
            (Armchair, 0.5),
            (Picture, 0.5),
            (Lantern, 0.6),
        ],
    );
    add(
        role == R::Hall && old,
        &[
            (LongClock, 0.3),
            (Chest, 0.4),
            (LookingGlass, 0.4),
            (Picture, 0.6),
        ],
    );
    if style.electric && old && style.tradition != T::MidCentury {
        // An old way of living with a bulb, a set and a refrigerator in it.
        w.push((Pendant, 1.0));
        if uses.living {
            w.push((
                Television,
                if style.year >= YearCe(1970.0) {
                    0.6
                } else {
                    0.0
                },
            ));
        }
        if uses.kitchen {
            w.push((
                Fridge,
                if style.year >= YearCe(1985.0) {
                    0.4
                } else {
                    0.0
                },
            ));
        }
    }
    w
}

/// Homes since 1960: much alike all over, but for how people sit and sleep.
fn contemporary(style: &Style, role: Role, add: &mut impl FnMut(bool, &[(Piece, f32)])) {
    use WorldPart as P;
    let one = role == R::One;
    let (floor, hot) = match style.part {
        P::MiddleEast | P::Steppe => (Some((Divan, TrayTable)), true),
        P::JapanKorea => (Some((Cushions, LowTable)), false),
        P::NorthIndia
        | P::Bengal
        | P::SouthIndia
        | P::SoutheastAsia
        | P::IslandSoutheastAsia
        | P::WestAfrica
        | P::Caribbean
        | P::Brazil => (None, true),
        _ => (None, false),
    };
    let lamp = if hot { Fan } else { Pendant };
    add(one || role == R::Living, &[(Rug, 0.75), (lamp, 1.0)]);
    let fire = match style.flue {
        Some(Flue::Stove) => Some(WoodStove),
        Some(Flue::Hearth) => Some(Fireplace),
        None => None,
    };
    if let Some(fire) = fire {
        add(one || role == R::Living, &[(fire, 1.0)]);
    }
    match floor {
        Some((seat, table)) => add(one || role == R::Living, &[(seat, 0.75), (table, 0.8)]),
        None => add(role == R::Living, &[(LowTable, 0.35)]),
    }
    add(
        one || role == R::Living,
        &[
            (Sofa, 0.95),
            (Television, 0.95),
            (Armchair, 0.6),
            (Bookcase, 0.65),
            (Plant, 0.6),
            (FloorLamp, 0.5),
            (Picture, 0.8),
            (Picture, 0.5),
        ],
    );
    add(
        one || role == R::Kitchen,
        &[
            (KitchenUnits, 1.0),
            (Fridge, 0.95),
            (Dining, 0.85),
            (lamp, 1.0),
            (Plant, 0.2),
        ],
    );
    let mats = style.part == P::JapanKorea && style.year < YearCe(2000.0);
    add(
        one || role == R::Bed,
        &[
            (if mats { MatBed } else { ModernBed }, 1.0),
            (Wardrobe, 0.85),
            (Desk, 0.4),
            (LookingGlass, 0.4),
            (Rug, 0.4),
            (Picture, 0.5),
            (lamp, 0.9),
            (Plant, 0.3),
        ],
    );
    add(
        role == R::Study,
        &[
            (Desk, 1.0),
            (Bookcase, 1.0),
            (Bookcase, 0.5),
            (Armchair, 0.4),
            (Picture, 0.5),
            (lamp, 1.0),
            (Plant, 0.4),
        ],
    );
    add(
        role == R::Hall,
        &[
            (Picture, 0.7),
            (LookingGlass, 0.4),
            (Plant, 0.5),
            (Bookcase, 0.3),
            (lamp, 1.0),
        ],
    );
    add(
        role == R::Store,
        &[(Wardrobe, 0.7), (Bookcase, 0.5), (Sacks, 0.2), (lamp, 0.7)],
    );
}

/// What a washroom has.
fn fittings(style: &Style, seed: u32) -> Wants {
    let japan = style.part == WorldPart::JapanKorea;
    let mut dice = Dice::new(seed ^ 0x3b9a_ca07);
    let tub = match style.part {
        WorldPart::NorthernEurope | WorldPart::NorthAmerica | WorldPart::Australia => true,
        _ => dice.chance(0.5),
    };
    let wash = match (japan, tub) {
        (true, _) => SoakingTub,
        (_, true) => Bathtub,
        _ => Shower,
    };
    let light = (if style.electric { Pendant } else { Lantern }, 0.8);
    match plumbing(style, seed) {
        Plumbing::Seat => vec![
            (wash, 1.0),
            (Basin, 1.0),
            (Toilet, 1.0),
            (TowelRack, 1.0),
            (TowelRing, 0.6),
            (light.0, 1.0),
            (Plant, 0.2),
        ],
        Plumbing::Squat => vec![
            (SquatToilet, 1.0),
            (
                Basin,
                if style.year >= YearCe(1920.0) {
                    1.0
                } else {
                    0.4
                },
            ),
            (if japan { SoakingTub } else { BucketAndTap }, 1.0),
            (
                TowelRack,
                if style.year >= YearCe(1950.0) {
                    0.9
                } else {
                    0.0
                },
            ),
            light,
        ],
        Plumbing::Latrine => vec![
            (Latrine, 1.0),
            (
                if japan && style.year > YearCe(1600.0) {
                    SoakingTub
                } else {
                    BigJar
                },
                0.9,
            ),
            (Jars, 0.5),
            light,
        ],
        Plumbing::None => vec![(WashStand, 0.7), (Sacks, 0.6), (Baskets, 0.6)],
    }
}

/// The room's floor being filled.
struct Filling<'a> {
    room: &'a Room,
    index: usize,
    taken: Vec<Spread>,
    dice: Dice,
    out: &'a mut Furniture,
}

/// How far (m) into a room a doorway or an open window is kept clear.
const CLEAR_M: f32 = 0.95;

impl Filling<'_> {
    fn new<'a>(
        room: &'a Room,
        index: usize,
        stairs: &[Stair],
        seed: u32,
        out: &'a mut Furniture,
    ) -> Filling<'a> {
        let floor = room.y[0];
        let mut taken = Vec::new();
        for run in &room.walls {
            for o in &run.openings {
                let y = match o.gap {
                    Gap::Window { open } => {
                        // A shut one may have the top of a dresser or a tap before its foot.
                        let slack = if open { 0.05 } else { -0.35 };
                        [o.rect.lo.y - floor - slack, o.rect.hi.y - floor]
                    }
                    _ => [0.0, o.rect.hi.y - floor],
                };
                let deep = if o.gap.open() {
                    CLEAR_M
                } else if matches!(o.gap, Gap::Door { .. }) {
                    0.8
                } else {
                    0.25
                };
                let at = run.a + run.dir() * o.rect.mid().x + run.inward() * deep / 2.0;
                taken.push(Spread {
                    mid: at,
                    half: Vec2::new(o.rect.size().x / 2.0 + 0.04, deep / 2.0),
                    along: run.dir(),
                    y,
                });
            }
        }
        for s in stairs
            .iter()
            .filter(|s| s.storey == room.storey || s.storey + 1 == room.storey)
        {
            // With a step's room at its foot and at its head.
            let r = s.rect.grown(0.08);
            let ends = s.up.abs() * 0.7;
            taken.push(Spread {
                mid: r.mid(),
                half: r.size() / 2.0 + ends,
                along: Vec2::X,
                y: [0.0, 9.0],
            });
        }
        Filling {
            room,
            index,
            taken,
            dice: Dice::new(seed),
            out,
        }
    }

    /// The height free over the floor at all of `spread`.
    fn headroom(&self, spread: &Spread) -> f32 {
        let over = spread.corners().map(|c| self.room.over(c));
        over.into_iter().fold(f32::INFINITY, f32::min) - self.room.y[0]
    }

    /// Whether all of `spread` is within the walls.
    fn inside(&self, spread: &Spread) -> bool {
        spread.corners().into_iter().all(|c| {
            let mut walls = self.room.walls.iter();
            walls.all(|w| (c - w.a).dot(w.inward()) > -0.004)
        })
    }

    fn fits(&self, spread: &Spread) -> bool {
        self.inside(spread)
            && self.headroom(spread) > spread.y[1]
            && !self.taken.iter().any(|t| t.meets(spread))
    }

    /// One of `piece`, of a size and look of its own.
    fn made(&mut self, piece: Piece, style: &Style) -> Model {
        make(piece, style, pcg((self.dice.roll() * 1e6) as u32))
    }

    /// Puts `piece` where it fits, if anywhere.
    fn put(&mut self, piece: Piece, style: &Style) -> bool {
        let model = self.made(piece, style);
        if model.patches.is_empty() {
            return false;
        }
        let [lo, hi] = model.bounds();
        let stand = match piece.spot() {
            Spot::Wall => self.by_wall(&model, 0.0, 0.32),
            Spot::Hung(cm) => self.by_wall(&model, f32::from(cm) / 100.0, 0.0),
            Spot::Middle => self.amid([lo, hi]),
            Spot::Floor => self.underfoot([lo, hi]),
            Spot::Ceiling => self.overhead(piece, [lo, hi]),
        };
        let Some(stand) = stand else {
            return false;
        };
        self.settle(piece, &model, stand);
        true
    }

    /// Against a wall, `up` from the floor, with `front` metres free before it.
    fn by_wall(&mut self, model: &Model, up: f32, front: f32) -> Option<Stand> {
        const TRIES: usize = 9;
        let [lo, hi] = model.bounds();
        let half = lo.x.abs().max(hi.x);
        let deep = hi.z.max(0.01);
        let walls = self.room.walls.len();
        let (first, shift) = (self.dice.roll(), self.dice.roll());
        for k in 0..walls * TRIES {
            let run = &self.room.walls[(k + (first * walls as f32) as usize) % walls];
            let slack = run.length() - 2.0 * half - 0.04;
            if slack < 0.0 {
                continue;
            }
            // Corners first, for what stands on the floor; the middle of a wall for the rest.
            let t = match k / walls {
                0 if up == 0.0 => shift.round(),
                1 if up == 0.0 => 1.0 - shift.round(),
                n => (shift + n as f32 * 0.381).fract(),
            };
            let at = run.a + run.dir() * (half + 0.02 + slack * t) + run.inward() * 0.01;
            let stand = Stand {
                at: Vec3::new(at.x, self.room.y[0] + up, at.y),
                front: run.inward(),
            };
            let spread = |deep: f32, y: [f32; 2]| Spread {
                mid: at + run.inward() * deep / 2.0,
                half: Vec2::new(half, deep / 2.0),
                along: run.dir(),
                y,
            };
            let body = spread(deep, [up + lo.y.max(0.0), up + hi.y]);
            let before = spread(deep + front, [0.02, 0.5]);
            let roomy = front == 0.0 || (self.inside(&before) && !self.blocked(&before));
            let part = |[a, b]: &[Vec3; 2]| Spread {
                mid: at
                    + run.dir() * (stand.right().dot(run.dir()) * (a.x + b.x) / 2.0)
                    + run.inward() * (a.z + b.z) / 2.0,
                half: Vec2::new(b.x - a.x, b.z - a.z) / 2.0,
                along: run.dir(),
                y: [up + a.y, up + b.y],
            };
            let fits = if model.parts.is_empty() {
                self.fits(&body)
            } else {
                self.inside(&body) && model.parts.iter().all(|p| self.fits(&part(p)))
            };
            if fits && roomy {
                self.taken.push(body);
                return Some(stand);
            }
        }
        None
    }

    /// Whether a piece of furniture stands on `spread`.
    fn blocked(&self, spread: &Spread) -> bool {
        let first = self.first_piece();
        self.taken[first..].iter().any(|t| t.meets(spread))
    }

    fn first_piece(&self) -> usize {
        self.taken.len() - self.placed()
    }

    fn placed(&self) -> usize {
        let here = |p: &&(usize, Piece, Vec<Patch>)| {
            p.0 == self.index && !matches!(p.1.spot(), Spot::Floor | Spot::Ceiling)
        };
        self.out.pieces.iter().filter(here).count()
    }

    fn amid(&mut self, [lo, hi]: [Vec3; 2]) -> Option<Stand> {
        let bounds = self.room.bounds();
        let half = Vec2::new(lo.x.abs().max(hi.x), lo.z.abs().max(hi.z));
        for k in 0..14 {
            let stray = if k == 0 { 0.0 } else { 0.06 * k as f32 };
            let way = Vec2::new(self.dice.roll() - 0.5, self.dice.roll() - 0.5) * stray;
            let mid = bounds.mid() + way * bounds.size();
            let long = bounds.size().x >= bounds.size().y;
            let turn = (half.x >= half.y) != long;
            let front = if turn != (k % 4 == 3) {
                Vec2::X
            } else {
                Vec2::Y
            };
            let stand = Stand {
                at: Vec3::new(mid.x, self.room.y[0], mid.y),
                front,
            };
            // Room to pass all round.
            let spread = Spread {
                mid,
                half: half + 0.12,
                along: stand.right(),
                y: [0.0, hi.y],
            };
            if self.fits(&spread) {
                self.taken.push(spread);
                return Some(stand);
            }
        }
        None
    }

    fn underfoot(&mut self, [lo, hi]: [Vec3; 2]) -> Option<Stand> {
        let bounds = self.room.bounds();
        let half = Vec2::new(hi.x - lo.x, hi.z - lo.z) / 2.0;
        let front = if (half.x >= half.y) == (bounds.size().x >= bounds.size().y) {
            Vec2::Y
        } else {
            Vec2::X
        };
        let at = |up: f32| Stand {
            at: Vec3::new(bounds.mid().x, self.room.y[0] + up, bounds.mid().y),
            front,
        };
        let spread = Spread {
            mid: bounds.mid(),
            half,
            along: at(0.0).right(),
            y: [0.0, 0.01],
        };
        let stairs = self.taken.iter().any(|t| t.y[1] > 8.0 && t.meets(&spread));
        (self.inside(&spread) && !stairs).then(|| at(0.004))
    }

    fn overhead(&mut self, piece: Piece, [lo, _]: [Vec3; 2]) -> Option<Stand> {
        // One lamp to a ceiling.
        let hung =
            |p: &&(usize, Piece, Vec<Patch>)| p.0 == self.index && p.1.spot() == Spot::Ceiling;
        if self.out.pieces.iter().any(|p| hung(&p)) {
            return None;
        }
        let mid = self.room.bounds().mid();
        let over = self.room.over(mid);
        // High enough to fly beneath.
        let room = over + lo.y - self.room.y[0];
        let blocked = self.taken.iter().any(|t| {
            t.y[1] > 8.0
                && t.meets(&Spread {
                    mid,
                    half: Vec2::splat(0.3),
                    along: Vec2::X,
                    y: [0.0, 9.0],
                })
        });
        (room > if piece == Fan { 1.8 } else { 1.35 } && !blocked).then_some(Stand {
            at: Vec3::new(mid.x, over, mid.y),
            front: Vec2::Y,
        })
    }

    fn settle(&mut self, piece: Piece, model: &Model, stand: Stand) {
        let patches = model.patches.iter().map(|p| Patch {
            at: p.at.map(|v| stand.place(v)),
            normal: p.normal.map(|v| stand.turn(v)),
            ..*p
        });
        self.out.pieces.push((self.index, piece, patches.collect()));
        let flames = model.flames.iter().map(|f| f.placed(&stand));
        self.out.flames.extend(flames);
        let perches = model
            .perches
            .iter()
            .map(|p| (self.out.pieces.len() - 1, stand, *p));
        self.out.perches.extend(perches.collect::<Vec<_>>());
        if matches!(
            piece,
            Bathtub | Toilet | TowelRack | Television | Fireplace | GreatStove | WoodStove
        ) {
            self.out.fittings.push((self.index, piece, stand));
        }
        self.out
            .solids
            .extend(model.solids.iter().map(|[lo, hi]| Solid {
                centre: stand.place((*lo + *hi) / 2.0),
                half: (*hi - *lo) / 2.0,
                along: stand.right(),
            }));
        self.out.lamps.extend(model.lamp.map(|l| {
            let lamp = Lamp {
                at: stand.place(l.at),
                ..l
            };
            (self.index, lamp)
        }));
        self.out.mirrors.extend(model.glass.map(|g| Mirror {
            glass: Glass {
                middle: stand.place(g.middle),
                front: stand.front,
                size: g.size,
            },
            room: self.index,
        }));
    }
}

/// The share of a room's floor its furniture covers at most.
const FULL: f32 = 0.42;
/// The share under which it looks bare.
const BARE: f32 = 0.2;
/// So does one with fewer pieces than this.
const FEW: usize = 4;
/// The floor from which a room holds several of a thing.
const HALL_M2: f32 = 36.0;

fn floor_m2(room: &Room) -> f32 {
    let c = room.outline();
    (0..c.len())
        .map(|k| c[k].perp_dot(c[(k + 1) % c.len()]))
        .sum::<f32>()
        .abs()
        / 2.0
}

/// The pieces a room gets from its list, and those it gets besides if it is still bare.
fn choose(
    list: Vec<(Piece, f32)>,
    dice: &mut Dice,
    role: Role,
    area: f32,
) -> (Vec<Piece>, Vec<Piece>) {
    let (mut chosen, mut spare) = (Vec::new(), Vec::new());
    for (piece, chance) in list {
        if dice.chance(chance) {
            chosen.push(piece);
        } else if chance > 0.0 && role != Role::Bath {
            spare.push(piece);
        }
    }
    // Nobody's bedroom goes without a bed, which comes first.
    if role == Role::Bed && !chosen.iter().any(|p| to_sleep_on(*p)) {
        let bed = spare.iter().position(|p| to_sleep_on(*p));
        chosen.insert(0, bed.map_or(MatBed, |k| spare.remove(k)));
    }
    // A hall takes more of the same.
    if area > HALL_M2 {
        let all = chosen.iter().chain(&spare).copied();
        let more: Vec<Piece> = all.filter(|p| comes_in_numbers(*p)).collect();
        spare.extend([&more[..], &more[..]].concat());
    }
    (chosen, spare)
}

/// Furnishes the home in its `style`.
pub fn furnish(home: &Home, style: &Style) -> Furniture {
    let mut out = Furniture::default();
    for (n, room) in home.rooms.iter().enumerate() {
        let seed = pcg(home.seed ^ (n as u32 + 1).wrapping_mul(0x9e37_79b1));
        let bath = room.role == Role::Bath;
        let list = if bath {
            fittings(style, home.seed)
        } else {
            wants(style, room.role)
        };
        let area = floor_m2(room);
        let mut fill = Filling::new(room, n, &home.stairs, seed, &mut out);
        let beds = room.role == Role::Bed;
        let (mut chosen, mut spare) = choose(list, &mut fill.dice, room.role, area);
        let floor = |s: &Spread| 4.0 * s.half.x * s.half.y;
        let mut placed = fill.place_television(style, &mut chosen, &mut spare);
        let mut covered: f32 = fill.taken.iter().rev().take(placed).map(floor).sum();
        let first = chosen.len();
        // A room still bare gets some of the spare ones too.
        for (k, piece) in chosen.into_iter().chain(spare).enumerate() {
            let enough = k >= first && placed >= FEW && covered > BARE * area;
            if enough || (!bath && standing(piece) && covered > FULL * area) {
                continue;
            }
            let before = fill.taken.len();
            // Fittings are tried in more places, and sizes.
            let tries = match piece {
                Bathtub => 12,
                KitchenUnits => 9,
                _ if bath || beds && to_sleep_on(piece) => 5,
                _ => 1,
            };
            let done = (0..tries).any(|_| fill.put(piece, style));
            // A tub that has no wall long enough gives way to a shower, and that to a tap.
            if !done && bath && matches!(piece, Bathtub | SoakingTub) {
                let less: &[Piece] = if style.year >= YearCe(1918.0) {
                    &[Shower, BucketAndTap]
                } else {
                    &[BigJar]
                };
                less.iter().any(|p| fill.put(*p, style));
            }
            // A bedroom too small for its bed gets a narrow one.
            if !done && beds && k == 0 {
                [PlainBed, MatBed].iter().any(|p| fill.put(*p, style));
            }
            placed += usize::from(done);
            covered += fill.taken[before..]
                .iter()
                .filter(|_| standing(piece))
                .map(floor)
                .sum::<f32>();
        }
    }
    out
}

/// What a large room has more than one of.
fn comes_in_numbers(piece: Piece) -> bool {
    matches!(
        piece,
        Divan
            | Rug
            | TrayTable
            | Cushions
            | Chest
            | Bench
            | Sofa
            | Armchair
            | Bookcase
            | Lantern
            | Pendant
            | Picture
            | Hanging
            | Plant
            | Jars
            | ShelfOfPots
    )
}

pub(crate) fn to_sleep_on(piece: Piece) -> bool {
    matches!(
        piece,
        Furs | SleepingBench
            | MatBed
            | BoxBed
            | FourPoster
            | PlainBed
            | BrassBed
            | ModernBed
            | Kang
            | Charpoy
            | Hammock
            | Couch
    )
}

fn standing(piece: Piece) -> bool {
    matches!(piece.spot(), Spot::Wall | Spot::Middle)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::{Place, Warmth, style};

    #[test]
    fn archaic_camps_omit_baskets_and_sacks() {
        let camp = |lat, lon, year| {
            style(
                &Place {
                    kit: "camps",
                    form: "hide_tent",
                    part: WorldPart::FirstPeople,
                    lat_lon: [lat, lon],
                    year: YearCe(year),
                    warmth: Warmth::Cold,
                    flue: None,
                },
                0,
            )
        };
        let list_for = |st: &Style| {
            let mut out = Vec::new();
            let uses = Uses {
                one: true,
                role: Role::Living,
                living: true,
                kitchen: true,
                bed: true,
                store: false,
            };
            ancient(st, uses, &mut |_, pieces| {
                out.extend(pieces.iter().map(|(p, _)| *p));
            });
            out
        };
        let neanderthal = camp(48.8, 2.3, -98_000.0);
        assert_eq!(neanderthal.hominin, Hominin::Neanderthal);
        let items = list_for(&neanderthal);
        assert!(items.contains(&Hearth) && items.contains(&Furs) && items.contains(&Spears));
        assert!(!items.contains(&Baskets) && !items.contains(&Sacks));

        let sapiens = camp(48.8, 2.3, -19_000.0);
        assert_eq!(sapiens.hominin, Hominin::Sapiens);
        let s_items = list_for(&sapiens);
        assert!(s_items.contains(&Baskets) && s_items.contains(&Sacks));
    }
}
