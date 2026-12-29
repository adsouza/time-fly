//! Leopards resting along a tree's bough, legs and tail hanging. The bough is drawn with the
//! leopard, fixed into a real trunk below its crown, since the trees' own limbs rise into the
//! foliage. A leopard with no such tree near lies on the ground ([`modern::Stance::Lying`]).
use super::*;
use timefly_core::vegetation::{
    kinds::{PlantKind, plant_variant},
    place::Plant,
};

/// The draped leopard's model, after the clawing grizzly.
pub const DRAPED: usize = bears::SUN_CLAWING + 1;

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
pub fn site(
    view: &Land<'_>,
    forest: &[Plant],
    centre: DVec2,
    trees: &[(DVec2, f64)],
    seed: u32,
) -> Option<(DVec3, f32)> {
    let half = class_tile_m(SizeClass::Shrub) * 0.5;
    let ground = |p: DVec2| f64::from(drawn_ground_m(view.grid, view.settings, p.x, p.y, 0));
    for tree in forest.iter().filter(|t| {
        matches!(
            t.kind,
            PlantKind::Acacia | PlantKind::BroadleafTree | PlantKind::VineTree
        ) && (t.local_m.xz() - centre).abs().max_element() < half - 6.
    }) {
        let Some((radius, bare)) =
            timefly_core::vegetation::kinds::trunk_shares(tree.kind, plant_variant(tree.seed))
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
                || near_drawn_water(view.grid, at.x, at.y)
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Level dry ground, its water drawn well down.
    fn dry() -> crate::test_support::Bank {
        let mut v = crate::test_support::bank(120., 0., false);
        let g = std::sync::Arc::get_mut(&mut v.grid).unwrap();
        for f in [&mut g.inner, &mut g.apron] {
            f.water_level_m_mut().fill(56.);
        }
        v
    }

    fn tree(kind: PlantKind, x: f64, z: f64, height_m: f32, seed: u32) -> Plant {
        Plant {
            kind,
            local_m: DVec3::new(x, 120., z),
            height_m,
            yaw: 0.3,
            seed,
            biome: timefly_core::region::biome::BiomeClass::MonsoonSavanna,
            era: timefly_core::region::biome::VegetationEra::Modern,
        }
    }

    /// An acacia whose trunk is bare and slim enough for a bough.
    fn boughed(x: f64, z: f64) -> Plant {
        (0..256)
            .flat_map(|seed| [8., 10., 12., 14.].map(|h| tree(PlantKind::Acacia, x, z, h, seed)))
            .find(|t| {
                timefly_core::vegetation::kinds::trunk_shares(t.kind, plant_variant(t.seed))
                    .is_some_and(|(r, bare)| {
                        (bare * t.height_m - 0.6).min(BOUGH_M[1]) >= BOUGH_M[0]
                            && r * t.height_m <= THICKEST_M
                    })
            })
            .expect("an acacia with a bare, slim trunk")
    }

    /// A leopard lies out along a bough from a bare acacia trunk, above the ground and facing
    /// away from it; it finds none on a shrub, on a tree outside the tile, or where other
    /// trunks crowd the trunk.
    #[test]
    fn a_leopard_lies_out_along_a_bough_of_a_bare_trunk() {
        let bank = dry();
        let land = bank.land();
        let acacia = boughed(3., 4.);
        let trunk = acacia.local_m.xz();
        let (at, yaw) = site(&land, &[acacia], DVec2::ZERO, &[], 3).unwrap();
        let out = (at.xz() - trunk).normalize();
        let facing = Quat::from_rotation_y(yaw) * Vec3::X;
        assert!((f64::from(facing.x) - out.x).abs() < 1e-4);
        assert!((f64::from(facing.z) - out.y).abs() < 1e-4);
        assert!(at.y - 120. >= f64::from(BOUGH_M[0]));
        let shrub = Plant {
            kind: PlantKind::Shrub,
            ..acacia
        };
        assert_eq!(site(&land, &[shrub], DVec2::ZERO, &[], 3), None);
        assert_eq!(
            site(&land, &[boughed(5_000., 4.)], DVec2::ZERO, &[], 3),
            None
        );
        let ring: Vec<(DVec2, f64)> = (0..12)
            .map(|i| (trunk + DVec2::from_angle(f64::from(i) * 0.524) * 1.6, 0.6))
            .collect();
        assert_eq!(site(&land, &[acacia], DVec2::ZERO, &ring, 3), None);
    }
}
