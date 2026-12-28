//! ECS component wrapper and refresh system around [`timefly_railways::piers::Group`].
use bevy::camera::primitives::Aabb;
use bevy::prelude::*;
use timefly_railways::piers::Group as Inner;

use crate::scene::RoadDecks;

#[derive(Component)]
pub(super) struct Group {
    inner: Inner,
    roads: Option<Vec<Entity>>,
}

impl Group {
    pub(super) fn new(inner: Inner) -> Self {
        Self { inner, roads: None }
    }
}

pub(super) fn refresh(
    mut commands: Commands,
    mut groups: Query<(Entity, &mut Group)>,
    roads: Query<(Entity, &RoadDecks)>,
    added: Query<(), Added<RoadDecks>>,
    mut removed: RemovedComponents<RoadDecks>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let changed = !removed.is_empty() || !added.is_empty();
    removed.clear();
    let mut nearby = Vec::new();
    let mut ids = Vec::new();
    // As with the deck, spread a large city's first build over frames.
    // Already visible supports must respond to a new crossing immediately.
    let mut remaining = 1024_usize;
    for (entity, mut group) in &mut groups {
        if group.roads.is_none() {
            if remaining == 0 {
                continue;
            }
            remaining = remaining.saturating_sub(group.inner.supports_len());
        } else if !changed {
            continue;
        }
        nearby.clear();
        ids.clear();
        for (id, road) in &roads {
            if !group.inner.bounds.intersect(road.bounds).is_empty() {
                nearby.push(road.faces.as_slice());
                ids.push(id);
            }
        }
        if group.roads.as_ref() == Some(&ids) {
            continue;
        }
        group.roads.get_or_insert_default().clone_from(&ids);
        let mut child = commands.entity(entity);
        child.remove::<Aabb>();
        if let Some(mesh) = group.inner.mesh(&nearby) {
            child.insert(Mesh3d(meshes.add(mesh)));
        } else {
            child.remove::<Mesh3d>();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::math::DVec2;
    use std::collections::HashMap;
    use timefly_railways::{bridge::Structure, piers::group, urban};

    /// Where the span starts in the region.
    const AT: DVec2 = DVec2::new(399., -2400.);

    fn span(style: urban::Style) -> urban::Span {
        urban::Span {
            a: Vec3::Y * 8.,
            b: Vec3::new(10., 8., 0.),
            side: Vec3::Z,
            style,
            rise: [8.; 2],
            pier: true,
            rails: [true; 2],
            bent: None,
        }
    }

    fn sample(style: urban::Style) -> Group {
        let span = span(style);
        let mut structure = Structure::default();
        let support = structure.urban_span(span, &urban::Beds::default()).unwrap();
        assert!(structure.mesh().is_some());
        let mut groups = HashMap::new();
        group(&mut groups, AT, support);
        Group::new(groups.into_values().next().unwrap())
    }

    fn road(edge: f32, y: f32) -> RoadDecks {
        RoadDecks::new(vec![[
            Vec3::new(edge, y, -2410.),
            Vec3::new(edge, y, -2390.),
            Vec3::new(edge + 20., y, -2390.),
            Vec3::new(edge + 20., y, -2410.),
        ]])
        .unwrap()
    }

    #[test]
    fn late_road_across_chunk_boundary_clears_the_outer_post_and_unloads() {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .add_systems(PostUpdate, refresh);
        let pier = app.world_mut().spawn(sample(urban::Style::Steel)).id();
        app.update();
        let first = app.world().get::<Mesh3d>(pier).unwrap().0.id();
        app.world_mut().spawn(road(500., 0.));
        app.update();
        assert_eq!(app.world().get::<Mesh3d>(pier).unwrap().0.id(), first);
        let crossing = app.world_mut().spawn(road(400., 0.)).id();
        app.update();
        assert!(app.world().get::<Mesh3d>(pier).is_none());
        app.world_mut().despawn(crossing);
        app.update();
        assert!(app.world().get::<Mesh3d>(pier).is_some());
    }

    #[test]
    fn deferred_groups_check_roads_already_in_view() {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .add_systems(PostUpdate, refresh);
        app.world_mut().spawn(road(400., 0.));
        for _ in 0..1025 {
            app.world_mut().spawn(sample(urban::Style::Steel));
        }
        let mut groups = app.world_mut().query::<(&Group, Option<&Mesh3d>)>();
        app.update();
        assert_eq!(
            groups
                .iter(app.world())
                .filter(|(g, _)| g.roads.is_none())
                .count(),
            1
        );
        app.update();
        assert!(
            groups
                .iter(app.world())
                .all(|(g, mesh)| g.roads.is_some() && mesh.is_none())
        );
    }

    #[test]
    fn brick_arch_keeps_only_the_clear_end() {
        let group = sample(urban::Style::Brick);
        let arch = group.inner.mesh(&[]).unwrap();
        let single = group
            .inner
            .mesh(&[road(408., 0.).faces.as_slice()])
            .unwrap();
        assert!(single.count_vertices() < arch.count_vertices());
        assert!(
            group
                .inner
                .mesh(&[road(395., 0.).faces.as_slice()])
                .is_none()
        );
    }

    /// The street that an elevated railway at (399, -2400) runs along, from `z[0]` to `z[1]`. A
    /// road's first two corners run along it.
    fn street(z: [f32; 2], y: f32) -> RoadDecks {
        RoadDecks::new(vec![[
            Vec3::new(390., y, z[0]),
            Vec3::new(420., y, z[0]),
            Vec3::new(420., y, z[1]),
            Vec3::new(390., y, z[1]),
        ]])
        .unwrap()
    }

    /// Where what stands in the ground lies across the line.
    fn feet(group: &Group, road: &RoadDecks) -> Vec<f32> {
        let mesh = group.inner.mesh(&[road.faces.as_slice()]);
        let mesh = mesh.expect("columns");
        let points = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
        let points = points.as_float3().unwrap().iter();
        let deep = points.filter(|p| p[1] < -0.1);
        deep.map(|p| p[2] - 2400.).collect()
    }

    /// A deck's bent, or an early line's column, that keeps off some ground.
    fn stood(bent: Option<[f32; 2]>, keep_off: Vec<[DVec2; 3]>) -> Group {
        let style = match bent {
            Some(_) => urban::Style::Steel,
            None => urban::Style::Elevated,
        };
        let span = urban::Span {
            bent,
            ..span(style)
        };
        let support = urban::Support {
            span,
            arch: false,
            keep_off,
        };
        let mut groups = HashMap::new();
        group(&mut groups, AT, support);
        Group::new(groups.into_values().next().unwrap())
    }

    /// Tony, 2026-12-28: "We should make sure the elevated train pillars never block the streets
    /// below."
    #[test]
    fn elevated_columns_never_stand_in_a_street() {
        let deck = stood(Some([-2., 6.]), Vec::new());
        let mut crossing = road(390., 0.3);
        for corner in &mut crossing.faces[0] {
            corner.z = -2400. + (corner.z + 2400.) * 5.;
        }
        for (group, sides) in [(&deck, 2), (&stood(None, Vec::new()), 1)] {
            let mesh = |road: &RoadDecks| group.inner.mesh(&[road.faces.as_slice()]);
            assert!(mesh(&crossing).is_none(), "a street that crosses");
            for z in [[-2405., -2395.], [-2408., -2399.], [-2400.1, -2391.]] {
                let feet = feet(group, &street(z, 0.3));
                assert!(feet.iter().all(|&f| f < z[0] || f > z[1]), "{z:?} {feet:?}");
                let beside = [
                    feet.iter().any(|&f| f < z[0]),
                    feet.iter().any(|&f| f > z[1]),
                ];
                assert!(beside.into_iter().filter(|b| *b).count() >= sides, "{z:?}");
            }
        }
        // A single track's deck may lean on one column, by the only kerb near.
        let single = stood(Some([0.; 2]), Vec::new());
        let side = feet(&single, &street([-2405., -2370.], 0.3));
        assert!(!side.is_empty() && side.iter().all(|&f| f < -2405.));
        // A plaza too wide to reach over.
        let plaza = street([-2440., -2360.], 0.3);
        assert!(deck.inner.mesh(&[plaza.faces.as_slice()]).is_none());
    }

    #[test]
    fn columns_beside_a_street_keep_off_its_stairs() {
        let road = street([-2405., -2397.], 0.3);
        let stair = [DVec2::new(399., -2395.5), DVec2::X, DVec2::new(3., 1.4)];
        let by_stair = |f: &f32| (-2396.9..-2394.1).contains(f);
        assert!(feet(&stood(None, Vec::new()), &road).iter().any(by_stair));
        assert!(!feet(&stood(None, vec![stair]), &road).iter().any(by_stair));
    }

    #[test]
    fn road_checks_the_actual_grade_and_full_width() {
        let group = sample(urban::Style::Steel);
        assert!(
            group
                .inner
                .mesh(&[road(380., 0.).faces.as_slice()])
                .is_none()
        );
        assert!(
            group
                .inner
                .mesh(&[
                    road(402., 0.).faces.as_slice(),
                    road(390., 10.).faces.as_slice(),
                    road(390., -12.).faces.as_slice(),
                ])
                .is_some()
        );
        let mut ramp = road(398., 0.);
        // Only the far side of this banked road is below the railway.
        ramp.faces[0][0].y = 12.;
        ramp.faces[0][1].y = 12.;
        assert!(group.inner.mesh(&[ramp.faces.as_slice()]).is_some());
        ramp.faces[0][0].y = 6.;
        ramp.faces[0][1].y = 6.;
        assert!(group.inner.mesh(&[ramp.faces.as_slice()]).is_none());
    }
}
