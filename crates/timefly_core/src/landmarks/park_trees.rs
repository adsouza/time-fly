//! Parks whose trees are placed one by one rather than scattered: where each stands, in the
//! park's model space. They come from `tools/bakers/bake_park_trees.py`.

use super::table::{self, Entry};
use super::{park_ground, park_mall, vista_rock};
use bevy_math::{Rot2, Vec2};
use serde::Deserialize;
use std::sync::LazyLock;

/// The scene group of the landmarks that stand in Central Park, each on ground of its own.
pub const CENTRAL_PARK_SIGHTS: &str = "central-park-sights";

/// A park with a table of its trees.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TreeMap {
    CentralPark,
    ElRetiro,
    HydePark,
    LumphiniPark,
    PalaceLagoon,
    PattersonPark,
}

impl TreeMap {
    fn table(self) -> &'static [u8] {
        match self {
            Self::CentralPark => {
                crate::packed::packed_bytes!("landmarks/central_park_trees.bin")
            }
            Self::ElRetiro => include_bytes!("../../../../data/landmarks/el_retiro_trees.bin"),
            Self::HydePark => include_bytes!("../../../../data/landmarks/hyde_park_trees.bin"),
            Self::LumphiniPark => {
                include_bytes!("../../../../data/landmarks/lumphini_park_trees.bin")
            }
            Self::PalaceLagoon => {
                include_bytes!("../../../../data/landmarks/sanfrancisco_palace_lagoon_trees.bin")
            }
            Self::PattersonPark => {
                include_bytes!("../../../../data/landmarks/patterson_park_boat_lake_trees.bin")
            }
        }
    }

    /// Where its trees stand (`[x, z]`, m), in random order: every n-th is a fair sample.
    pub fn trees(self) -> impl Iterator<Item = [f32; 2]> {
        let spots = self.table().as_chunks().0.iter().map(|&[a, b, c, d]| {
            // Half-metres.
            [i16::from_le_bytes([a, b]), i16::from_le_bytes([c, d])].map(|v| f32::from(v) / 2.0)
        });
        let bare = |at| {
            vista_rock::bare(at)
                || park_ground::ROCKS.at(at)
                || SIGHTS.iter().any(|sight| sight.clears(at.into()))
        };
        let central = self == Self::CentralPark;
        let elms = central.then(park_mall::elms).into_iter().flatten();
        spots.filter(move |&at| !central || !bare(at)).chain(elms)
    }

    /// How broad the crown of the tree at `at` is next to those of the park's others.
    pub fn crown(self, at: [f32; 2]) -> f32 {
        if self == Self::CentralPark && park_mall::is_elm(at) {
            park_mall::CROWN
        } else {
            1.0
        }
    }

    /// How far (m) the hills lift the ground at `at` over the level park.
    pub fn hill_m(self, at: [f32; 2]) -> f32 {
        match self {
            Self::CentralPark => park_ground::hill_m(at),
            _ => 0.0,
        }
    }

    /// How far (m) a landmark's own rock stands over that ground at `at`.
    pub fn lift_m(self, at: [f32; 2]) -> f32 {
        match self {
            Self::CentralPark => vista_rock::lift_m(at),
            _ => 0.0,
        }
    }
}

/// The ground a sight of Central Park keeps clear of trees, in the park's model space.
struct Sight {
    centre: Vec2,
    /// From the park's axes to its own.
    turn: Rot2,
    half: Vec2,
    /// Clear circles (`along, across, radius`) in place of the rectangle.
    spots: Vec<[f32; 3]>,
}

static SIGHTS: LazyLock<Vec<Sight>> = LazyLock::new(|| {
    let entries = &table::shipped().entries;
    let Some(park) = entries.iter().find(|e| e.id == park_ground::PARK) else {
        return Vec::new();
    };
    // Metres to a degree of latitude, as the table of the trees was laid out.
    const DEGREE_M: [f64; 2] = [111_195.0, 111_320.0];
    // Seneca Village went before the first tree was planted.
    let stands = |e: &&Entry| e.stages.last().is_some_and(|s| s.state.has_footprint());
    let sights = entries.iter().filter(|e| e.group == CENTRAL_PARK_SIGHTS);
    let sights = sights.filter(stands);
    sights
        .map(|e| {
            let [north, east] = [
                (e.anchor[0] - park.anchor[0]) * DEGREE_M[0],
                (e.anchor[1] - park.anchor[1]) * DEGREE_M[1] * park.anchor[0].to_radians().cos(),
            ];
            let yaw = park.yaw_deg.to_radians() as f32;
            let [length, width] = e.footprint.cleared();
            let spots = e.footprint.spots_m.iter().flatten();
            Sight {
                centre: Rot2::radians(-yaw) * Vec2::new(north as f32, east as f32),
                turn: Rot2::radians(yaw - e.yaw_deg.to_radians() as f32),
                half: 0.5 * Vec2::new(length as f32, width as f32),
                spots: spots.map(|spot| spot.map(|m| m as f32)).collect(),
            }
        })
        .collect()
});

impl Sight {
    fn clears(&self, at: Vec2) -> bool {
        let p = self.turn * (at - self.centre);
        if self.spots.is_empty() {
            return p.abs().cmple(self.half).all();
        }
        let near = |&[x, z, r]: &[f32; 3]| p.distance_squared(Vec2::new(x, z)) < r * r;
        self.spots.iter().any(near)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::landmarks::params::Params;
    use crate::landmarks::params::modern::Outline;
    use crate::landmarks::table::shipped;

    fn within(ring: &[[f32; 2]], [x, z]: [f32; 2]) -> bool {
        (0..ring.len()).fold(false, |inside, i| {
            let ([ax, az], [bx, bz]) = (ring[i], ring[(i + 1) % ring.len()]);
            let crosses = (az > z) != (bz > z) && x < ax + (bx - ax) * (z - az) / (bz - az);
            inside != crosses
        })
    }

    #[test]
    fn trees_stand_in_their_park_and_off_its_waters_and_meadows() {
        for (id, map, count) in [
            // Its sights keep some hundreds off.
            ("central-park", TreeMap::CentralPark, 17_000..17_974),
            ("el-retiro", TreeMap::ElRetiro, 600..601),
            ("hyde-park", TreeMap::HydePark, 2_600..2601),
            ("lumphini-park", TreeMap::LumphiniPark, 3_600..3601),
            ("patterson-park-boat-lake", TreeMap::PattersonPark, 200..201),
            ("sanfrancisco-palace-lagoon", TreeMap::PalaceLagoon, 79..80),
        ] {
            let trees: Vec<[f32; 2]> = map.trees().collect();
            assert!(count.contains(&trees.len()), "{id}: {}", trees.len());
            let entry = shipped().entries.iter().find(|e| e.id == id);
            // A water that is gone today has trees where it was.
            let today = entry.unwrap().stages.last().unwrap().params.clone();
            let Params::Park(today) = today else {
                panic!("{id} is a park");
            };
            for stage in &entry.unwrap().stages {
                let Params::Park(park) = &stage.params else {
                    panic!("{id} is a park");
                };
                assert_eq!(park.trees, Some(map));
                let gone = |o: &&Outline| today.water_outlines.iter().all(|now| now.name != o.name);
                let shores = park.water_outlines.iter().filter(|o| !gone(o));
                let shores: Vec<_> = shores.chain(&park.lawn_outlines).collect();
                for &t in &trees {
                    assert!(t[0].abs() < park.half_m[0] && t[1].abs() < park.half_m[1]);
                    for o in &shores {
                        let dry = o.islands.iter().any(|island| within(island, t));
                        assert!(
                            dry || !within(&o.ring, t),
                            "{t:?} is in {id}'s {:?}",
                            o.name
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn the_islands_are_wooded() {
        for (id, map, least) in [
            ("lumphini-park", TreeMap::LumphiniPark, 60),
            ("patterson-park-boat-lake", TreeMap::PattersonPark, 3),
            ("sanfrancisco-palace-lagoon", TreeMap::PalaceLagoon, 5),
        ] {
            let entry = shipped().entries.iter().find(|e| e.id == id);
            let Params::Park(park) = &entry.unwrap().stages[0].params else {
                panic!("{id} is a park");
            };
            let mut islands = park.water_outlines.iter().flat_map(|o| &o.islands);
            let island = islands.next().unwrap();
            let on_it = map.trees().filter(|&t| within(island, t)).count();
            assert!(on_it > least, "{on_it} on {id}'s");
        }
    }

    #[test]
    fn the_reservoir_has_trees_all_round_it() {
        let middle = [450.0f32, -20.0];
        let mut round = [0; 8];
        for [x, z] in TreeMap::CentralPark.trees() {
            let (x, z) = (x - middle[0], z - middle[1]);
            if x.hypot(z) < 600.0 {
                let turn = z.atan2(x) / std::f32::consts::TAU + 0.5;
                round[(turn * 8.0) as usize % 8] += 1;
            }
        }
        assert!(round.iter().all(|&n| n > 20), "{round:?}");
    }
}
