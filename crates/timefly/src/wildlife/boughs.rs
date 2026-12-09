//! Leopards resting along a tree's bough, legs and tail hanging. The bough is drawn with the
//! leopard, fixed into a real trunk below its crown, since the trees' own limbs rise into the
//! foliage. A leopard with no such tree near lies on the ground ([`modern::Stance::Lying`]).
use super::*;
use timefly_core::vegetation::{
    kinds::{PlantKind, plant_variant},
    place::Plant,
};

/// The draped leopard's model, after the clawing grizzly.
pub(super) const DRAPED: usize = bears::CLAWING + 1;

/// The lowest and highest a bough may leave its trunk (m above the trunk's foot).
const BOUGH_M: [f32; 2] = [2.6, 4.2];
/// A bough's thickness under the leopard's belly, its top this far below the leopard's origin
/// at the trunk end (m): see `modern::bough`.
const UNDER_BELLY_M: f64 = 0.02;
/// The thickest trunk a bough fits into (m radius): its root reaches only so far in.
const THICKEST_M: f32 = 0.38;

/// A spot and heading for a leopard draped along a bough of a tree in `forest` inside the
/// shrub tile around `centre`: an acacia, broadleaf or vine tree whose trunk is bare from the
/// ground to above the bough's height, the leopard lying out from the trunk with nothing else
/// within reach of its body.
pub(super) fn site(
    view: &PlantView,
    forest: &[Plant],
    centre: DVec2,
    trees: &[(DVec2, f64)],
    seed: u32,
) -> Option<(DVec3, f32)> {
    let half = class_tile_m(SizeClass::Shrub) * 0.5;
    let ground = |p: DVec2| f64::from(drawn_ground_m(&view.grid, &view.settings, p.x, p.y, 0));
    for tree in forest.iter().filter(|t| {
        matches!(
            t.kind,
            PlantKind::Acacia | PlantKind::BroadleafTree | PlantKind::VineTree
        ) && (t.local_m.xz() - centre).abs().max_element() < half - 6.
    }) {
        let Some((radius, bare)) =
            crate::plants::obstacles::trunk_shares(tree.kind, plant_variant(tree.seed))
        else {
            continue;
        };
        let (radius, bare) = (radius * tree.height_m, bare * tree.height_m);
        let height = (bare - 0.6).min(BOUGH_M[1]);
        if height < BOUGH_M[0] || radius > THICKEST_M {
            continue;
        }
        let trunk = tree.local_m.xz();
        for i in 0..6 {
            let angle = f64::from(tree.yaw)
                + f64::from(seed % 7) * 0.9
                + i as f64 * std::f64::consts::TAU / 6.;
            // `out` runs from the trunk along the bough, the way the leopard faces.
            let out = DVec2::from_angle(angle);
            let at = trunk + out * f64::from(modern::BOUGH_TRUNK_M);
            if (at - centre).abs().max_element() > half - 4.
                || near_drawn_water(&view.grid, at.x, at.y)
                || trees.iter().any(|&(c, r)| {
                    c.distance(trunk) > 0.01
                        && [0.0, 1.2]
                            .into_iter()
                            .any(|x| c.distance(at + out * x) < r + 0.9)
                })
            {
                continue;
            }
            let y = ground(trunk) + f64::from(height) + UNDER_BELLY_M;
            if y - ground(at) < f64::from(BOUGH_M[0]) - 0.3 {
                continue;
            }
            let yaw = (-out.y).atan2(out.x) as f32;
            return Some((DVec3::new(at.x, y, at.y), yaw));
        }
    }
    None
}
