//! Those whom the boats of the boating places and the ferries carry, on their seats
//! ([`super::craft::Craft`]): each boat has others aboard, on some of its seats.

use std::collections::HashMap;

use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::prelude::*;
use timefly_core::deep_time::CalendarYear;
use timefly_core::geo::render_to_geo;
use timefly_core::settlement::skins::peoples_at;
use timefly_geom::people::{Figure, Folk, Head, Skins, roll};
use timefly_settlement::sitters::{carried, casual};

use super::{ShipAssets, Ships};
use crate::people::{daylit, spawn_person};

/// How far off (m) they are drawn.
pub(super) const COMPANY_RANGE_M: f32 = 220.0;
/// How many people a seat is filled from.
const FOLK: u64 = 24;
/// How many a boat carries at most.
const MOST: usize = 10;

/// Somewhere to sit aboard.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Berth {
    /// The top of the seat.
    pub at: Vec3,
    /// The way they face, turned from ahead about the vertical (radians).
    pub yaw: f32,
    /// How far (m) over the seat their ankles are.
    pub drop_m: f32,
}

/// Who may sit where.
#[derive(Clone, Debug, Default)]
pub struct Company {
    pub berths: Vec<Berth>,
    /// How likely each seat is to be taken.
    pub share: f32,
}

impl Company {
    /// About a third of the seats of a line's boat.
    pub fn on_benches(berths: Vec<Berth>) -> Self {
        Company { berths, share: 0.3 }
    }

    /// The seats taken on the boat of this `seed`, and by which of those who may be aboard.
    pub fn aboard(&self, seed: u64) -> Vec<(usize, u64)> {
        let mut seats: Vec<(f32, usize)> = (0..self.berths.len())
            .map(|n| (roll(seed, 0xc0 + n as u64), n))
            .filter(|(taken, _)| *taken < self.share)
            .collect();
        seats.sort_by(|a, b| a.0.total_cmp(&b.0));
        seats.truncate(MOST);
        // Whoever is by whom, no two next to each other are alike.
        let first = (roll(seed, 0xbf) * FOLK as f32) as u64;
        (0..)
            .zip(seats)
            .map(|(k, (_, n))| (n, (first + 5 * k) % FOLK))
            .collect()
    }

    /// The `who`th of those of these `skins` who may be aboard in a `year`, on seat `n`, about its
    /// top and facing ahead.
    pub fn figure(&self, n: usize, who: u64, (year, skin): (CalendarYear, Skins)) -> Figure {
        let sits = (self.berths[n].drop_m, f32::INFINITY);
        let folk = Folk {
            skin,
            ..Folk::everyone(year.get())
        };
        carried(sits, folk, 0xb0a7_0000 + who, |look, seed| {
            casual(look, year.into(), seed)
        })
    }
}

/// A seat aboard a boat of this vessel that `who` has taken: they are modelled once it is there
/// ([`draw_company`]).
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct Taken {
    pub vessel: usize,
    pub berth: usize,
    pub who: u64,
}

/// A seat whose taker is there.
#[derive(Component)]
pub(super) struct Seated;

type New = (
    Entity,
    &'static Taken,
    &'static VisibilityRange,
    &'static RenderLayers,
);

/// Those modelled so far, by how far their ankles are under the seat (mm), who and when.
type Shapes = HashMap<(i32, u64, (CalendarYear, Skins)), (Handle<Mesh>, Head)>;

/// Draws those who have come aboard since, each like all who look the same in the same boats.
pub(super) fn draw_company(
    mut commands: Commands,
    new: Query<New, Without<Seated>>,
    assets: Option<Res<ShipAssets>>,
    ships: Res<Ships>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut shapes: Local<Shapes>,
) {
    let (Some(assets), Some(grid)) = (assets, ships.grid()) else {
        return;
    };
    if new.is_empty() {
        return;
    }
    let spec = &grid.spec;
    let skins = Skins(peoples_at(render_to_geo(spec.center), spec.snapshot));
    let when = (spec.snapshot.year(), skins);
    for (entity, taken, range, layers) in &new {
        let Some(company) = assets.company(taken.vessel) else {
            continue;
        };
        let drop_mm = (company.berths[taken.berth].drop_m * 1000.0).round() as i32;
        let key = (drop_mm, taken.who, when);
        let (mesh, head) = shapes.entry(key).or_insert_with(|| {
            let Figure { body, head } = company.figure(taken.berth, taken.who, when);
            (meshes.add(body), head)
        });
        commands.entity(entity).try_insert(Seated);
        let shared = (range.clone(), layers.clone());
        spawn_person(
            &mut commands,
            entity,
            (mesh.clone(), *head),
            daylit(),
            shared,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ships::craft::craft;
    use timefly_core::maritime::shipped_table;

    fn corners(mesh: &Mesh) -> Vec<Vec3> {
        let at = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
        at.as_float3()
            .unwrap()
            .iter()
            .map(|p| Vec3::from(*p))
            .collect()
    }

    fn boats() -> Vec<(String, f32, Company)> {
        let types = shipped_table().types.iter();
        let made = types.filter_map(|t| {
            let company = craft(&t.id, &t.hull)?.company;
            Some((t.id.clone(), t.hull.beam_m as f32, company))
        });
        made.filter(|b| !b.2.berths.is_empty()).collect()
    }

    #[test]
    fn boats_with_seats_carry_people_and_not_all_the_same() {
        let boats = boats();
        assert!(boats.len() >= 6, "{}", boats.len());
        for (id, _, company) in boats {
            let loads: Vec<_> = (0..60).map(|seed| company.aboard(seed)).collect();
            let some = loads.iter().filter(|l| !l.is_empty()).count();
            assert!(some > 15, "{id}: {some}");
            for load in &loads {
                assert!(load.len() <= MOST);
                for (k, a) in load.iter().enumerate() {
                    for b in &load[..k] {
                        assert!(a.0 != b.0 && a.1 != b.1, "{id}");
                        let [a, b] = [a.0, b.0].map(|n| company.berths[n].at);
                        assert!(a.distance(b) > 0.35, "{id}");
                    }
                }
            }
            assert!(loads.windows(2).any(|w| w[0] != w[1]), "{id}");
        }
    }

    /// Everyone sits within the boat, their feet over its floor.
    #[test]
    fn passengers_are_inside_their_boat() {
        // How far those reach who sit so high over their feet: many benches are alike.
        let mut reach: HashMap<(i32, u64), [Vec3; 2]> = HashMap::default();
        for (id, beam, company) in boats() {
            for (n, berth) in company.berths.iter().enumerate() {
                let who = n as u64 % 5;
                let key = ((berth.drop_m * 1000.0).round() as i32, who);
                let [low, high] = *reach.entry(key).or_insert_with(|| {
                    let at = corners(
                        &company
                            .figure(n, who, (CalendarYear(1900), Skins::EVERYONE))
                            .body,
                    );
                    let first = [at[0]; 2];
                    at.iter().fold(first, |[a, b], p| [a.min(*p), b.max(*p)])
                });
                let turn = Quat::from_rotation_y(berth.yaw);
                for p in [low, high, Vec3::new(low.x, low.y, high.z)] {
                    let p = berth.at + turn * p;
                    // But for an elbow over the side.
                    assert!(p.z.abs() < beam / 2.0 + 0.1, "{id}: {p}");
                    assert!(p.y > 0.05, "{id}: {p}");
                }
            }
        }
    }
}
