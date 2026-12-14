//! Grizzlies reared up against a tree, clawing at its bark. A grizzly with no tree near enough
//! rears on its own and sniffs the air ([`modern::Stance::Rearing`]). Polar bears, out on the
//! ice and snow with no trees, lie down.
use super::*;
use modern::Animal;
use timefly_core::vegetation::{
    kinds::{PlantKind, plant_variant},
    place::Plant,
};

/// The clawing grizzly's model, after the camels.
pub(super) const CLAWING: usize = desert::BASE + 2;

/// The clawing model for `s`, if it is a bear.
pub(super) fn clawing_model(s: Animal) -> Option<usize> {
    match s {
        Animal::Grizzly => Some(CLAWING),
        _ => None,
    }
}

/// Plays the bark scratching under each stroke of a clawing bear's paws.
pub(super) fn scratch(
    time: Res<Time>,
    paws: Query<&Pose>,
    mut sounds: MessageWriter<crate::audio::SoundAt>,
) {
    let clock = time.elapsed_secs();
    let before = clock - time.delta_secs();
    for pose in &paws {
        if let Motion::Claw(_, offset) = pose.motion
            && modern::rake_began(before, clock, pose.phase, offset)
        {
            sounds.write(crate::audio::SoundAt {
                voice: crate::audio::Voice::of(crate::audio::Cue::BarkScratch),
                at_m: pose.at,
            });
        }
    }
}

/// The trunk height a bear's paws need clear of branches (m).
const CLEAR_TRUNK_M: f32 = 2.4;

/// A spot (on the drawn ground) and heading for bear `s` reared up against a tree in
/// `forest` inside the shrub tile around `centre`, its paws on the bark: a broadleaf, conifer
/// or eucalyptus trunk clear of branches to above the bear's reach, on level ground off
/// water and fields, and away from other trunks.
pub(super) fn site(
    s: Animal,
    view: &PlantView,
    forest: &[Plant],
    centre: DVec2,
    trees: &[(DVec2, f64)],
    cleared: impl Fn(f64, f64) -> bool,
) -> Option<(DVec3, f32)> {
    let reach = f64::from(modern::claw_reach(s));
    let half = class_tile_m(SizeClass::Shrub) * 0.5;
    let ground = |p: DVec2| f64::from(drawn_ground_m(&view.grid, &view.settings, p.x, p.y, 0));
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
            crate::plants::obstacles::trunk_shares(tree.kind, plant_variant(tree.seed))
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
                || near_drawn_water(&view.grid, at.x, at.y)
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
