//! What a shrub tile's survey places: the decide step of [`super::populate`]. The system
//! gathers the tile's plants, trunks, settlement field, marked sighting, colony spot, haulout and penned
//! animals into a
//! [`Survey`]; [`decide`] works out every animal and prop from them alone; the system then
//! spawns the [`Placement`]s.

use super::{
    animal_scale, bamboo, bears, boughs, cenozoic, clearance, desert, drinking, encounter, fauna,
    feeding_site, herds, horses, modern, near_drawn_water, on_foot, sightings::Sighting,
};
use bevy_math::{DVec3, Quat, Vec3, Vec3Swizzles};
use timefly_core::fauna::Creature;
use timefly_core::fauna::paddocks::Penned;
use timefly_core::settlement::SettlementField;
use timefly_core::terrain::drawn_ground_m;
use timefly_core::vegetation::place::Plant;

/// Everything [`decide`] reads about one shrub tile.
pub struct Survey<'a> {
    /// The tile's centre, its trunks, the forest over it and its cleared ground.
    pub habitat: herds::Habitat<'a>,
    /// Half the tile's side (m): every placement stays inside.
    pub half: f64,
    /// The tile's own seed, for the encounters that are not anchored at a plant.
    pub seed: u32,
    /// The tile's shrubs and ground cover.
    pub plants: &'a [Plant],
    /// The settlement field over the tile, if any (Cenozoic stops).
    pub field: Option<&'a SettlementField>,
    /// The rare animal marked from the air in this tile, if any.
    pub marked: Option<Sighting>,
    /// The penguin colony spot in this tile, if any.
    pub colony: Option<DVec3>,
    /// The leaders of the walrus haulout's groups in this tile, if any.
    pub haulout: Vec<DVec3>,
    /// The animals of a paddock's herd in this tile, if any.
    pub penned: Vec<Penned>,
    /// Whether the stop runs the shore and island survey.
    pub survey_shores: bool,
}

/// One thing the survey places.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Placement {
    /// A whole model: its index, ground position, heading, scale and seed.
    Whole {
        kind: usize,
        at: DVec3,
        yaw: f32,
        scale: f32,
        seed: u32,
    },
    /// A drinking animal: it leans down its bank by `lean` and dips its head by `angle`.
    Dipped {
        kind: usize,
        at: DVec3,
        yaw: f32,
        seed: u32,
        lean: f32,
        angle: f32,
    },
}

/// Collects placements for one tile.
struct Plan<'s, 'a> {
    s: &'s Survey<'a>,
    out: Vec<Placement>,
}

impl Plan<'_, '_> {
    fn whole(&mut self, kind: usize, at: DVec3, yaw: f32, scale: f32, seed: u32) {
        self.out.push(Placement::Whole {
            kind,
            at,
            yaw,
            scale,
            seed,
        });
    }

    /// The animal's herd or family members round it.
    fn companions(&mut self, kind: usize, at: DVec3, yaw: f32, seed: u32) {
        for (model, pos, heading, size, id) in self.s.habitat.members(kind, at, yaw, seed) {
            self.whole(model, pos, heading, size, id);
        }
    }

    /// A bamboo grove round `at`; whether any clump stood.
    fn grove(&mut self, at: DVec3, yaw: f32, seed: u32) -> bool {
        let clumps = self.s.habitat.bamboo(at, yaw, seed);
        for &(pos, angle, size) in &clumps {
            self.whole(bamboo::GROVE, pos, angle, size, seed);
        }
        !clumps.is_empty()
    }

    fn cleared(&self, x: f64, z: f64) -> bool {
        self.s.field.is_some_and(|f| f.cleared(x, z))
    }
}

/// Every animal and prop the survey places in the tile, in spawn order.
pub fn decide(s: &Survey) -> Vec<Placement> {
    let mut plan = Plan { s, out: Vec::new() };
    survey(&mut plan);
    plan.out
}

fn survey(plan: &mut Plan) {
    let s = plan.s;
    let h = &s.habitat;
    let view = h.view;
    let (centre, half) = (h.centre, s.half);
    let age = view.grid.spec.snapshot;
    // A paddock's herd has its ground to itself, though the settlement clears it.
    if !s.penned.is_empty() {
        for p in &s.penned {
            let kind = super::model_index(Creature::Fossil(p.animal));
            plan.whole(kind, p.at, p.yaw, animal_scale(kind), p.seed);
        }
        return;
    }
    if (s.marked.is_some() || s.survey_shores) && shores(plan) {
        return;
    }
    let mut candidates: Vec<_> = s
        .plants
        .iter()
        .filter(|p| timefly_core::fauna::anchors_encounter(age, p.height_m))
        .collect();
    candidates.sort_unstable_by_key(|p| p.seed.wrapping_mul(2654435761));
    let Some(first) = candidates
        .iter()
        .find(|p| p.height_m <= 2.2)
        .or_else(|| candidates.first())
        .copied()
        .or_else(|| {
            timefly_core::fauna::anchors_on_trees(age)
                .then(|| {
                    h.forest
                        .iter()
                        .find(|p| (p.local_m.xz() - centre).abs().max_element() < half)
                })
                .flatten()
        })
    else {
        return;
    };
    let (kind, bamboo) = encounter(view, first);
    if bamboo {
        plan.grove(first.local_m, first.yaw, first.seed);
    }
    let Some(kind) = kind else {
        return;
    };
    // Herds that roam wider than a tile stand only where they are marked.
    let roams_wide = horses::is_horse(kind) || super::roam::home_m(kind).is_some();
    if roams_wide || kind >= modern::BASE && posed(plan, kind, first) {
        return;
    }
    let scale = animal_scale(kind);
    let Some((p, at, yaw)) = feeding_site(view, s.field, centre, half, kind, candidates, h.trees)
    else {
        return;
    };
    if kind == modern::BASE + modern::Animal::Panda as usize && !plan.grove(at, yaw, p.seed) {
        return;
    }
    plan.companions(kind, at, yaw, p.seed);
    let mut herd = vec![(at, scale)];
    if timefly_core::fauna::is_cenozoic(age)
        && kind < modern::BASE
        && cenozoic::ALL[kind - cenozoic::BASE].family()
    {
        family(plan, kind, at, yaw, &mut herd);
    }
    for (at, scale) in herd {
        plan.whole(kind, at, yaw, scale, p.seed);
    }
}

/// The shore and island survey, and the marked rare animal: whether it filled the tile.
fn shores(plan: &mut Plan) -> bool {
    let s = plan.s;
    let h = &s.habitat;
    let (centre, half, seed) = (h.centre, s.half, s.seed);
    // A penguin colony's tile always has its groups.
    if let Some(spot) = s.colony
        && !plan.cleared(spot.x, spot.z)
    {
        let kind = modern::BASE + modern::Animal::Penguin as usize;
        let top = modern::shore_top_m(modern::Animal::Penguin);
        for (i, &(dx, dz)) in super::colonies::GROUPS.iter().enumerate() {
            let at = if i == 0 {
                Some(spot)
            } else {
                let (x, z) = (spot.x + dx, spot.z + dz);
                timefly_core::fauna::colonies::colony_ground(
                    h.view.grid,
                    h.view.settings,
                    x,
                    z,
                    top,
                )
                .map(|g| DVec3::new(x, f64::from(g), z))
            };
            let Some(at) = at.filter(|p| (p.xz() - centre).abs().max_element() < half) else {
                continue;
            };
            let id = seed.wrapping_add(i as u32 * 7919);
            let yaw = (id % 628) as f32 * 0.01;
            plan.whole(kind, at, yaw, 1., id);
            plan.companions(kind, at, yaw, id);
        }
        return true;
    }
    if hauled_out(plan) {
        return true;
    }
    // A rare animal marked from the air is always waiting at its spot.
    if let Some(m) = s.marked {
        use timefly_core::fauna::sightings::Sight;
        match m.sight {
            Sight::Land(creature) => {
                let kind = super::model_index(creature);
                if creature == Creature::Living(modern::Animal::Panda) {
                    plan.grove(m.at, m.yaw, seed);
                }
                plan.whole(kind, m.at, m.yaw, animal_scale(kind), seed);
                plan.companions(kind, m.at, m.yaw, seed);
            }
            Sight::Shore(animal) => {
                let kind = modern::BASE + animal as usize;
                plan.whole(kind, m.at, m.yaw, 1., seed);
                plan.companions(kind, m.at, m.yaw, seed);
            }
            Sight::Caravan(camel) => {
                let id = herds::mix(seed);
                for (model, at, yaw, size) in desert::caravan_at(h, m.at.xz(), id, camel) {
                    plan.whole(model, at, yaw, size, seed.wrapping_add(yaw.to_bits()));
                }
            }
            Sight::Scorpion => {}
        }
        return true;
    }
    if h.view.grid.spec.snapshot.is_recent() {
        for (model, at, yaw, size) in desert::caravan(h, seed) {
            plan.whole(model, at, yaw, size, seed.wrapping_add(yaw.to_bits()));
        }
    }
    if let Some((animal, at, yaw)) = fauna::special(h, seed) {
        plan.whole(modern::BASE + animal as usize, at, yaw, 1., seed);
        return true;
    }
    if let Some((kind, at, yaw)) = modern::shore(h.view, centre, seed)
        && !plan.cleared(at.x, at.z)
    {
        plan.whole(kind, at, yaw, 1., seed);
        plan.companions(kind, at, yaw, seed);
        return true;
    }
    false
}

/// A walrus haulout's groups in the tile, each clear of the others: whether there were any.
fn hauled_out(plan: &mut Plan) -> bool {
    let s = plan.s;
    let kind = modern::BASE + modern::Animal::Walrus as usize;
    let leaders: Vec<DVec3> = (s.haulout.iter().copied())
        .filter(|p| !plan.cleared(p.x, p.z))
        .collect();
    let mut stood: Vec<_> = leaders.iter().map(|p| p.xz()).collect();
    for (i, &at) in leaders.iter().enumerate() {
        let id = herds::mix(s.seed.wrapping_add(i as u32 * 7919));
        let yaw = (id % 628) as f32 * 0.01;
        plan.whole(kind, at, yaw, 1., id);
        for (model, pos, heading, size, id) in (s.habitat).members_among(kind, at, yaw, id, &stood)
        {
            stood.push(pos.xz());
            plan.whole(model, pos, heading, size, id);
        }
    }
    !leaders.is_empty()
}

/// A living animal in a pose of its own: drinking, draped on a bough, clawing a trunk or
/// browsing a crown. Whether the tile is done (a giraffe with no crown to browse places
/// nothing rather than graze ground cover).
fn posed(plan: &mut Plan, kind: usize, first: &Plant) -> bool {
    use modern::Animal::{Elephant, Giraffe, Leopard, Moose, Zebra};
    let s = plan.s;
    let h = &s.habitat;
    let (view, centre) = (h.view, h.centre);
    let cleared = |x, z| s.field.is_some_and(|f| f.cleared(x, z));
    let animal = modern::ALL[kind - modern::BASE];
    if matches!(animal, Elephant | Zebra)
        && first.seed & 256 == 0
        && let Some(site) = drinking::find(view, animal, centre, h.trees, cleared)
    {
        plan.out.push(Placement::Dipped {
            kind: site.model,
            at: site.at,
            yaw: site.yaw,
            seed: first.seed,
            lean: site.lean,
            angle: site.angle,
        });
        plan.companions(kind, site.at, site.yaw, first.seed);
        return true;
    }
    if animal == Leopard
        && let Some((at, yaw)) = boughs::site(view, h.forest, centre, h.trees, first.seed)
    {
        plan.whole(boughs::DRAPED, at, yaw, 1., first.seed);
        return true;
    }
    // Most bears are up and about, also where there is a trunk to claw.
    if let Some(model) = bears::clawing_model(animal)
        && on_foot::up(kind, first.seed) == kind
        && let Some((at, yaw)) = bears::site(animal, view, h.forest, centre, h.trees, cleared)
    {
        plan.whole(model, at, yaw, 1., first.seed);
        return true;
    }
    if matches!(animal, Giraffe | Moose) {
        if let Some((at, yaw)) = modern::browse(animal, view, h.forest, centre, h.trees, cleared) {
            plan.whole(kind, at, yaw, 1., first.seed);
            plan.companions(kind, at, yaw, first.seed);
            return true;
        }
        // Moose also browse shrubs. Never aim a giraffe at ground cover.
        return animal == Giraffe;
    }
    false
}

/// A Cenozoic family's young beside the adult at `at`, where the ground is level and clear.
fn family(plan: &Plan, kind: usize, at: DVec3, yaw: f32, herd: &mut Vec<(DVec3, f32)>) {
    let s = plan.s;
    let h = &s.habitat;
    let view = h.view;
    let rot = Quat::from_rotation_y(yaw);
    let axis = (rot * Vec3::X).as_dvec3().xz();
    let ground = |x: f64, z: f64| f64::from(drawn_ground_m(view.grid, view.settings, x, z, 0));
    for (z, size) in [(4., 0.58), (-5., 0.91)] {
        let mut pos = at + (rot * Vec3::new(-1.4, 0., z)).as_dvec3();
        pos.y = ground(pos.x, pos.z);
        if (pos.xz() - h.centre).abs().max_element() > s.half - 9.
            || clearance(pos.xz(), axis, kind, h.trees) < 1.6
            || near_drawn_water(view.grid, pos.x, pos.z)
            || plan.cleared(pos.x, pos.z)
        {
            continue;
        }
        if [-1.4, 1.2].into_iter().all(|x| {
            [-0.85, 0.85].into_iter().all(|w| {
                let v = pos + (rot * Vec3::new(x, 0., w) * size).as_dvec3();
                (ground(v.x, v.z) - pos.y).abs() < 0.1 * f64::from(size)
            })
        }) {
            herd.push((pos, size));
        }
    }
}

/// The tile seed of the encounters not anchored at a plant.
pub fn tile_seed(ix: i64, iz: i64) -> u32 {
    (ix as u32).wrapping_mul(0x9e3779b9) ^ (iz as u32).wrapping_mul(0x85ebca6b)
}

#[cfg(test)]
#[path = "survey_tests.rs"]
mod tests;
