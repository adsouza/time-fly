//! Grizzlies and sun bears reared up against a tree, clawing at its bark, as a sun bear does after
//! bees' nests and grubs. One with no tree near enough
//! rears on its own and sniffs the air ([`modern::Stance::Rearing`]). Polar bears, out on the
//! ice and snow with no trees, lie down.
use super::*;
use modern::Animal;
use timefly_core::vegetation::{
    kinds::{PlantKind, plant_variant},
    place::Plant,
};

/// The clawing grizzly's model, after the camels.
pub const CLAWING: usize = desert::BASE + 2;
/// The clawing sun bear's.
pub const SUN_CLAWING: usize = CLAWING + 1;

/// The clawing model for `s`, if it is a bear.
pub fn clawing_model(s: Animal) -> Option<usize> {
    match s {
        Animal::Grizzly => Some(CLAWING),
        Animal::SunBear => Some(SUN_CLAWING),
        _ => None,
    }
}

/// The trunk height a bear's paws need clear of branches (m).
const CLEAR_TRUNK_M: f32 = 2.4;

/// A spot (on the drawn ground) and heading for bear `s` reared up against a tree in
/// `forest` inside the shrub tile around `centre`, its paws on the bark: a broadleaf, conifer
/// or eucalyptus trunk clear of branches to above the bear's reach, on level ground off
/// water and fields, and away from other trunks.
pub fn site(
    s: Animal,
    view: &Land<'_>,
    forest: &[Plant],
    centre: DVec2,
    trees: &[(DVec2, f64)],
    cleared: impl Fn(f64, f64) -> bool,
) -> Option<(DVec3, f32)> {
    let reach = f64::from(modern::claw_reach(s));
    let half = class_tile_m(SizeClass::Shrub) * 0.5;
    let ground = |p: DVec2| f64::from(drawn_ground_m(view.grid, view.settings, p.x, p.y, 0));
    for tree in forest.iter().filter(|t| {
        matches!(
            t.kind,
            PlantKind::BroadleafTree
                | PlantKind::ConiferTree
                | PlantKind::Eucalyptus
                | PlantKind::VineTree
        ) && (t.local_m.xz() - centre).abs().max_element() < half - 10.
    }) {
        let Some((radius, clear)) =
            timefly_core::vegetation::kinds::trunk_shares(tree.kind, plant_variant(tree.seed))
        else {
            continue;
        };
        if clear * tree.height_m < CLEAR_TRUNK_M {
            continue;
        }
        // The bark at paw height, a little in from the flared base.
        let radius = f64::from(radius * tree.height_m) * 0.85;
        let trunk = tree.local_m.xz();
        let base = ground(trunk);
        for i in 0..8 {
            let angle = f64::from(tree.yaw) + i as f64 * std::f64::consts::FRAC_PI_4;
            // `toward` points from the bear to the trunk, the way it faces.
            let toward = DVec2::from_angle(angle);
            let at = trunk - toward * (reach + radius);
            let h = ground(at);
            if (h - base).abs() > 0.25
                || cleared(at.x, at.y)
                || near_drawn_water(view.grid, at.x, at.y)
                || [-0.5, 0.0, 0.5]
                    .into_iter()
                    .any(|z| (ground(at - toward * 0.6 + toward.perp() * z) - h).abs() > 0.12)
                || trees
                    .iter()
                    .any(|&(c, r)| c.distance(trunk) > 0.01 && c.distance(at) < r + 1.2)
            {
                continue;
            }
            let yaw = (-toward.y).atan2(toward.x) as f32;
            return Some((DVec3::new(at.x, h, at.y), yaw));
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

    /// A broadleaf whose trunk is bare to above a bear's reach.
    fn climbable(x: f64, z: f64) -> Plant {
        (0..256)
            .map(|seed| tree(PlantKind::BroadleafTree, x, z, 18., seed))
            .find(|t| {
                timefly_core::vegetation::kinds::trunk_shares(t.kind, plant_variant(t.seed))
                    .is_some_and(|(_, clear)| clear * t.height_m >= CLEAR_TRUNK_M)
            })
            .expect("a broadleaf with a bare trunk")
    }

    /// A grizzly rears against a bare trunk on open ground, facing it; it finds no spot where
    /// the ground is cleared, by a shrub, by a tree outside the tile, or where another trunk
    /// stands at its back.
    #[test]
    fn a_grizzly_rears_against_a_bare_trunk_on_clear_ground() {
        let bank = dry();
        let land = bank.land();
        let open = |_: f64, _: f64| false;
        let oak = climbable(3., 4.);
        let trunk = oak.local_m.xz();
        let (at, yaw) = site(Animal::Grizzly, &land, &[oak], DVec2::ZERO, &[], open).unwrap();
        let toward = trunk - at.xz();
        assert!(toward.length() > f64::from(modern::claw_reach(Animal::Grizzly)));
        let facing = Quat::from_rotation_y(yaw) * Vec3::X;
        let toward = toward.normalize();
        assert!((f64::from(facing.x) - toward.x).abs() < 1e-4);
        assert!((f64::from(facing.z) - toward.y).abs() < 1e-4);
        assert_eq!(
            site(Animal::Grizzly, &land, &[oak], DVec2::ZERO, &[], |_, _| {
                true
            }),
            None
        );
        let shrub = Plant {
            kind: PlantKind::Shrub,
            ..oak
        };
        assert_eq!(
            site(Animal::Grizzly, &land, &[shrub], DVec2::ZERO, &[], open),
            None
        );
        let far = climbable(5_000., 4.);
        assert_eq!(
            site(Animal::Grizzly, &land, &[far], DVec2::ZERO, &[], open),
            None
        );
        // Trunks all round where the bear would stand.
        let ring: Vec<(DVec2, f64)> = (0..8)
            .map(|i| (trunk + DVec2::from_angle(f64::from(i) * 0.785) * 1.5, 0.5))
            .collect();
        assert_eq!(
            site(Animal::Grizzly, &land, &[oak], DVec2::ZERO, &ring, open),
            None
        );
    }

    /// A clawing bear faces +X with its paws `claw_reach` ahead: the heading the site gives
    /// turns +X onto the way to the trunk.
    #[test]
    fn a_clawing_bear_faces_its_tree() {
        for angle in [0., 0.7, 2.4, -1.9] {
            let toward = DVec2::from_angle(angle);
            let yaw = (-toward.y).atan2(toward.x) as f32;
            let facing = Quat::from_rotation_y(yaw) * Vec3::X;
            assert!((facing.x as f64 - toward.x).abs() < 1e-5, "{angle}");
            assert!((facing.z as f64 - toward.y).abs() < 1e-5, "{angle}");
        }
        let reach = modern::claw_reach(Animal::Grizzly);
        assert!((0.6..1.0).contains(&reach), "reach {reach}");
        assert_eq!(clawing_model(Animal::Polar), None);
    }
}
