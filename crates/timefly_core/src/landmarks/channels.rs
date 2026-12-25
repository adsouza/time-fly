//! The canals the nymph can dive into (nymph mode, plan step 4): Amsterdam's, Venice's and
//! Suzhou's. The terrain only paints their water on flat ground ([`super::canals::water_marks`]),
//! far finer than its texels, so under the water their channels are shaped here from the same
//! courses: how far a place is inside the water ([`Channels::inside_m`]), its bed, walls of the
//! city's own make, and the things lost in it over the years ([`finds`]).
//!
//! The dated finds are `data/landmarks/canal_finds.json`.

use std::collections::HashMap;
use std::sync::OnceLock;

use bevy_math::{DVec2, IVec2};
use serde::Deserialize;

use crate::deep_time::CalendarYear;
use crate::landmarks::canals::{Piece, State};
use crate::landmarks::pools::Pool;

/// What a city's canal walls are built of.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Wall {
    /// Amsterdam's: dark brick on piles.
    Brick,
    /// Venice's: courses of brick over a foot of white Istrian stone.
    Istrian,
    /// Suzhou's: long grey blocks of granite.
    Granite,
}

/// A thing on the bottom of a canal.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum Thing {
    Amphora,
    Bicycle,
    Bottle,
    Bowl,
    /// A few bricks and tiles.
    Bricks,
    /// The carved head of a column.
    Capital,
    Jar,
    Plank,
    Slab,
    Trolley,
    Tyre,
    /// A ship's anchor with a wooden stock.
    Anchor,
    /// A striped traffic cone.
    Cone,
    /// A burglar's: a small safe, its door forced.
    Safe,
}

impl Thing {
    pub const ALL: [Thing; 14] = [
        Thing::Amphora,
        Thing::Bicycle,
        Thing::Bottle,
        Thing::Bowl,
        Thing::Bricks,
        Thing::Capital,
        Thing::Jar,
        Thing::Plank,
        Thing::Slab,
        Thing::Trolley,
        Thing::Tyre,
        Thing::Anchor,
        Thing::Cone,
        Thing::Safe,
    ];

    /// How far (m) it reaches from its middle, lying down.
    pub fn reach_m(self) -> f64 {
        match self {
            Thing::Bicycle | Thing::Plank => 0.95,
            Thing::Trolley | Thing::Anchor => 0.75,
            Thing::Slab | Thing::Safe => 0.65,
            Thing::Amphora | Thing::Tyre | Thing::Capital => 0.4,
            Thing::Cone => 0.5,
            _ => 0.25,
        }
    }
}

/// A kind of thing, when it lies there and how thickly.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Find {
    pub thing: Thing,
    #[serde(with = "crate::deep_time::chronology_year")]
    pub from: CalendarYear,
    #[serde(default, deserialize_with = "until")]
    pub until: Option<CalendarYear>,
    pub per_100_m2: f64,
    pub source: String,
}

fn until<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<CalendarYear>, D::Error> {
    let year = Option::<i32>::deserialize(d)?;
    year.map(|y| {
        CalendarYear::from_chronology(y)
            .ok_or_else(|| serde::de::Error::custom("there is no year 0"))
    })
    .transpose()
}

/// A city whose canals can be dived into.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct City {
    /// What its reaches' ids start with.
    pub reaches: String,
    pub wall: Wall,
    pub finds: Vec<Find>,
}

#[derive(Deserialize)]
struct Table {
    cities: Vec<City>,
}

/// The cities whose canals can be dived into.
pub fn cities() -> &'static [City] {
    static CITIES: OnceLock<Vec<City>> = OnceLock::new();
    CITIES.get_or_init(|| {
        let json = include_str!("../../../../data/landmarks/canal_finds.json");
        let table: Table = serde_json::from_str(json).expect("the shipped canal finds");
        table.cities
    })
}

fn city_of(reach: &str) -> Option<usize> {
    cities().iter().position(|c| reach.starts_with(&c.reaches))
}

/// A straight stretch of a channel.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Stretch {
    a: DVec2,
    b: DVec2,
    half: [f64; 2],
    depth_m: f64,
    piece: u32,
    city: u32,
}

impl Stretch {
    /// How far (m) `p` is inside it, negative outside.
    fn inside_m(&self, p: DVec2) -> f64 {
        let along = self.b - self.a;
        let t = ((p - self.a).dot(along) / along.length_squared().max(1e-9)).clamp(0.0, 1.0);
        let half = self.half[0] + (self.half[1] - self.half[0]) * t;
        half - p.distance(self.a + along * t)
    }
}

/// The side (m) of the squares the stretches are filed under.
const CELL_M: f64 = 64.0;
/// How far (m) outside the water a place still knows how far it is.
pub const REACH_M: f64 = 8.0;
/// The bed rises to the foot of a wall over this far (m), by this much (m): the silt lies there.
const SILT_OUT_M: f64 = 1.6;
const SILT_UP_M: f64 = 0.45;

/// A place in a channel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    /// How far (m) inside the water it is; negative on the quay.
    pub inside_m: f64,
    /// How deep (m) the water is there.
    pub depth_m: f64,
    of: Of,
}

/// What a [`Place`] is in, by its index in the region's [`Channels`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Of {
    /// A canal's reach, and its city in the table.
    Reach { piece: u32, city: u32 },
    /// A park's pool.
    Pool(u32),
}

impl Place {
    /// The city whose canal it is in; `None` in a park's pool, whose shore has no wall.
    pub fn city(&self) -> Option<&'static City> {
        match self.of {
            Of::Reach { city, .. } => Some(&cities()[city as usize]),
            Of::Pool(_) => None,
        }
    }
}

/// A region's canals that can be dived into, and its parks' [`pools`](super::pools), as they stand
/// at its year.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Channels {
    pools: Vec<Pool>,
    stretches: Vec<Stretch>,
    cells: HashMap<IVec2, Vec<u32>>,
    reaches: Vec<String>,
}

impl Channels {
    /// The channels among a region's canal `pieces` ([`super::canals::for_region`]): the painted
    /// ones holding water in the cities with a table of finds.
    pub fn new(pieces: &[Piece]) -> Channels {
        let mut out = Channels::default();
        for piece in pieces {
            let Some(city) = city_of(&piece.reach)
                .filter(|_| piece.look.painted && piece.look.state == State::Water)
            else {
                continue;
            };
            let id = out.reaches.len() as u32;
            out.reaches.push(piece.reach.clone());
            for (i, w) in piece.points.windows(2).enumerate() {
                out.file(Stretch {
                    a: w[0],
                    b: w[1],
                    half: piece.segment_half_widths(i),
                    depth_m: piece.look.depth_m,
                    piece: id,
                    city: city as u32,
                });
            }
        }
        out
    }

    /// With a region's `pools`.
    pub fn with_pools(self, pools: Vec<Pool>) -> Channels {
        Channels { pools, ..self }
    }

    fn file(&mut self, stretch: Stretch) {
        let index = self.stretches.len() as u32;
        let grow = DVec2::splat(stretch.half[0].max(stretch.half[1]) + REACH_M);
        let cell = |p: DVec2| (p / CELL_M).floor().as_ivec2();
        let lo = cell(stretch.a.min(stretch.b) - grow);
        let hi = cell(stretch.a.max(stretch.b) + grow);
        for x in lo.x..=hi.x {
            for y in lo.y..=hi.y {
                self.cells.entry(IVec2::new(x, y)).or_default().push(index);
            }
        }
        self.stretches.push(stretch);
    }

    pub fn is_empty(&self) -> bool {
        self.stretches.is_empty() && self.pools.is_empty()
    }

    /// The id of the reach `place` is in; `None` in a pool.
    pub fn reach(&self, place: &Place) -> Option<&str> {
        match place.of {
            Of::Reach { piece, .. } => Some(&self.reaches[piece as usize]),
            Of::Pool(_) => None,
        }
    }

    /// The pool that holds `p`.
    pub fn pool(&self, p: DVec2) -> Option<&Pool> {
        let holds = |pool: &&Pool| pool.inside_m(p, 0.0).is_some_and(|m| m > 0.0);
        self.pools.iter().find(holds)
    }

    /// The channel at `p`, the one `p` is deepest inside where several meet; `None` farther than
    /// [`REACH_M`] from every one.
    pub fn at(&self, p: DVec2) -> Option<Place> {
        let pools = self.pools.iter().enumerate();
        let pool = pools.filter_map(|(k, pool)| {
            let inside_m = pool.inside_m(p, REACH_M)?;
            Some(Place {
                inside_m,
                depth_m: pool.depth_at(inside_m),
                of: Of::Pool(k as u32),
            })
        });
        let deepest = |a: &Place, b: &Place| a.inside_m.total_cmp(&b.inside_m);
        pool.chain(self.canal_at(p)).max_by(deepest)
    }

    fn canal_at(&self, p: DVec2) -> Option<Place> {
        let near = self.cells.get(&(p / CELL_M).floor().as_ivec2())?;
        let mut best: Option<Place> = None;
        let mut depth_m = 0.0f64;
        for stretch in near.iter().map(|&i| &self.stretches[i as usize]) {
            let inside_m = stretch.inside_m(p);
            if inside_m < -REACH_M {
                continue;
            }
            if inside_m > 0.0 {
                depth_m = depth_m.max(stretch.depth_m);
            }
            if best.is_none_or(|b| inside_m > b.inside_m) {
                best = Some(Place {
                    inside_m,
                    depth_m: stretch.depth_m,
                    of: Of::Reach {
                        piece: stretch.piece,
                        city: stretch.city,
                    },
                });
            }
        }
        let mut place = best?;
        place.depth_m = place.depth_m.max(depth_m) - silt_m(place.inside_m);
        Some(place)
    }

    /// How deep (m) the water is at `p`; `None` out of the channels.
    pub fn depth_m(&self, p: DVec2) -> Option<f64> {
        self.at(p).filter(|c| c.inside_m > 0.0).map(|c| c.depth_m)
    }
}

/// How much (m) the silt has raised the bed `inside_m` from the wall.
fn silt_m(inside_m: f64) -> f64 {
    let t = (1.0 - inside_m / SILT_OUT_M).clamp(0.0, 1.0);
    SILT_UP_M * t * t
}

/// A thing where it lies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lost {
    pub thing: Thing,
    pub at: DVec2,
    /// Which way it lies (radians) and how it has tipped (−1 to 1).
    pub turn: f32,
    pub tip: f32,
    /// A number in 0..1 for its colour.
    pub shade: f32,
}

/// The side (m) of the squares the finds are dealt out by.
pub const FINDS_TILE_M: f64 = 10.0;

/// A small deterministic generator (splitmix64).
struct Dice(u64);

impl Dice {
    fn roll(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// What lies on the bottom in the tile `tile` ([`FINDS_TILE_M`]) of `channels` in `year`: the same
/// every time it is looked at, and only things of their time.
pub fn finds(channels: &Channels, tile: IVec2, year: CalendarYear) -> Vec<Lost> {
    let corner = tile.as_dvec2() * FINDS_TILE_M;
    let Some(city) = channels
        .at(corner + FINDS_TILE_M / 2.0)
        .and_then(|place| place.city())
    else {
        return Vec::new();
    };
    let mut lost: Vec<Lost> = Vec::new();
    for find in &city.finds {
        // Its own dice, so that a thing keeps its place when others come and go with the years.
        let mut dice =
            Dice((tile.x as u32 as u64) << 32 ^ (tile.y as u32 as u64) ^ (find.thing as u64) << 58);
        dice.roll();
        let mean = find.per_100_m2 * FINDS_TILE_M * FINDS_TILE_M / 100.0;
        let count = (mean + dice.roll()).floor() as u32;
        for _ in 0..count {
            let [x, y, turn, tip, shade] = [(); 5].map(|()| dice.roll());
            let at = corner + DVec2::new(x, y) * FINDS_TILE_M;
            let stands = find.from <= year && find.until.is_none_or(|until| year <= until);
            let reach = find.thing.reach_m();
            let room = channels
                .at(at)
                .is_some_and(|place| place.inside_m > reach + 0.1);
            let clear = lost
                .iter()
                .all(|l| l.at.distance(at) > reach + l.thing.reach_m());
            if stands && room && clear {
                lost.push(Lost {
                    thing: find.thing,
                    at,
                    turn: (turn * std::f64::consts::TAU) as f32,
                    tip: (2.0 * tip - 1.0) as f32,
                    shade: shade as f32,
                });
            }
        }
    }
    lost
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::landmarks::canals::{Look, table};

    fn piece(reach: &str, width_m: f64, points: &[[f64; 2]]) -> Piece {
        Piece {
            reach: reach.to_string(),
            look: Look {
                state: State::Water,
                width_m,
                depth_m: 2.5,
                level_m: None,
                embanked: false,
                painted: true,
                fields_m: 0.0,
                caption: String::new(),
            },
            points: points.iter().map(|p| DVec2::from_array(*p)).collect(),
            half_widths: Vec::new(),
        }
    }

    fn crossing() -> Channels {
        Channels::new(&[
            piece("amsterdam-a", 20.0, &[[-300.0, 0.0], [300.0, 0.0]]),
            piece("amsterdam-b", 10.0, &[[0.0, -300.0], [0.0, 300.0]]),
        ])
    }

    #[test]
    fn a_channel_is_as_wide_as_its_canal_and_opens_into_the_next() {
        let c = crossing();
        assert!(c.depth_m(DVec2::new(100.0, 9.5)).is_some());
        assert_eq!(c.depth_m(DVec2::new(100.0, 10.5)), None);
        // Through the junction, out of the first and into the second.
        for z in 0..40 {
            assert!(c.depth_m(DVec2::new(0.0, f64::from(z))).is_some(), "{z}");
        }
        assert_eq!(
            c.reach(&c.at(DVec2::new(0.0, 60.0)).unwrap()),
            Some("amsterdam-b")
        );
        // Just outside, the quay is known; far off, nothing is.
        assert!(c.at(DVec2::new(100.0, 12.0)).unwrap().inside_m < 0.0);
        assert_eq!(c.at(DVec2::new(100.0, 60.0)), None);
    }

    #[test]
    fn the_bed_is_deep_but_for_the_silt_along_the_walls() {
        let c = crossing();
        assert_eq!(c.depth_m(DVec2::new(100.0, 0.0)), Some(2.5));
        let foot = c.depth_m(DVec2::new(100.0, 9.9)).unwrap();
        assert!((1.9..2.4).contains(&foot), "{foot}");
    }

    #[test]
    fn only_the_three_cities_painted_canals_with_water_are_channels() {
        let line = [[0.0, 0.0], [100.0, 0.0]];
        assert!(Channels::new(&[piece("cairo-khalig", 10.0, &line)]).is_empty());
        let mut dry = piece("suzhou-x", 10.0, &line);
        dry.look.state = State::Dry;
        assert!(Channels::new(&[dry]).is_empty());
        // Every city's prefix finds painted reaches in the shipped table, deep enough to dive in.
        for city in cities() {
            let mut reaches = table()
                .reaches()
                .filter(|r| r.painted && r.id.starts_with(&city.reaches))
                .peekable();
            assert!(reaches.peek().is_some(), "{}", city.reaches);
            assert!(
                reaches.all(|r| r.depth_m >= crate::flight::dive::ROOMY_DEPTH_M),
                "{}",
                city.reaches
            );
        }
    }

    #[test]
    fn what_is_lost_is_of_its_time_and_stays_where_it_fell() {
        let c = crossing();
        let year = |y| CalendarYear::from_chronology(y).unwrap();
        let all = |y| -> Vec<Lost> {
            (-30..30)
                .flat_map(|x| finds(&c, IVec2::new(x, -1), year(y)))
                .collect()
        };
        let has = |lost: &[Lost], thing| lost.iter().any(|l| l.thing == thing);
        let (old, new) = (all(1700), all(2020));
        assert!(has(&old, Thing::Jar) && !has(&old, Thing::Bicycle));
        assert!(has(&new, Thing::Bicycle) && !has(&new, Thing::Jar));
        assert_eq!(all(2020), new);
        for l in &new {
            assert!(c.at(l.at).unwrap().inside_m > l.thing.reach_m(), "{l:?}");
        }
        // Something in sight wherever the nymph looks, but not a scrapyard.
        let per_100_m2 = new.len() as f64 / 60.0;
        assert!((2.0..8.0).contains(&per_100_m2), "{per_100_m2}");
        // A bottle that lay there in 1700 lies there still, unless a newer thing took its place.
        let bottles = |lost: &[Lost]| -> Vec<DVec2> {
            let bottles = lost.iter().filter(|l| l.thing == Thing::Bottle);
            bottles.map(|l| l.at).collect()
        };
        let (then, now) = (bottles(&old), bottles(&new));
        let kept = then.iter().filter(|at| now.contains(at)).count();
        assert!(kept * 10 >= then.len() * 7, "{kept} of {}", then.len());
    }

    #[test]
    fn every_find_has_a_source_and_a_time() {
        for city in cities() {
            for find in &city.finds {
                assert!(find.source.len() > 20, "{:?}", find.thing);
                assert!(find.until.is_none_or(|until| find.from < until));
                assert!((0.0..2.5).contains(&find.per_100_m2));
            }
        }
    }
}
