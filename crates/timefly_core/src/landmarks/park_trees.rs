//! Parks whose trees are placed one by one rather than scattered: where each stands, in the
//! park's model space. They come from `tools/bakers/bake_park_trees.py`.

use super::{park_ground, vista_rock};
use serde::Deserialize;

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
        let bare = |at| vista_rock::bare(at) || park_ground::ROCKS.at(at);
        spots.filter(move |&at| self != Self::CentralPark || !bare(at))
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
            ("central-park", TreeMap::CentralPark, 17_973),
            ("el-retiro", TreeMap::ElRetiro, 600),
            ("hyde-park", TreeMap::HydePark, 2_600),
            ("lumphini-park", TreeMap::LumphiniPark, 3_600),
            ("patterson-park-boat-lake", TreeMap::PattersonPark, 200),
            ("sanfrancisco-palace-lagoon", TreeMap::PalaceLagoon, 79),
        ] {
            let trees: Vec<[f32; 2]> = map.trees().collect();
            assert_eq!(trees.len(), count, "{id}");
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
