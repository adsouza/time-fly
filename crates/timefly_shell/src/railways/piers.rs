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

    fn sample(style: urban::Style) -> Group {
        let span = urban::Span {
            a: Vec3::Y * 8.,
            b: Vec3::new(10., 8., 0.),
            side: Vec3::Z,
            style,
            rise: [8.; 2],
            pier: true,
            rails: [true; 2],
            bent: None,
        };
        let mut structure = Structure::default();
        let support = structure.urban_span(span, &urban::Beds::default()).unwrap();
        assert!(structure.mesh().is_some());
        let mut groups = HashMap::new();
        group(&mut groups, DVec2::new(399., -2400.), support);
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

    #[test]
    fn elevated_columns_stand_in_their_own_street_only() {
        let group = sample(urban::Style::Elevated);
        // A road's first two corners run along it: `road` runs across the line, this along it.
        let along = |y: f32| {
            RoadDecks::new(vec![[
                Vec3::new(390., y, -2405.),
                Vec3::new(420., y, -2405.),
                Vec3::new(420., y, -2395.),
                Vec3::new(390., y, -2395.),
            ]])
            .unwrap()
        };
        let mesh = |road: &RoadDecks| group.inner.mesh(&[road.faces.as_slice()]);
        assert!(mesh(&along(0.3)).is_some());
        assert!(mesh(&along(4.)).is_none(), "a road above the street");
        assert!(mesh(&road(390., 0.3)).is_none(), "a street that crosses");
    }

    #[test]
    fn a_columns_footing_is_never_cut_by_the_streets_edge() {
        let group = sample(urban::Style::Elevated);
        // The column's track passes (399, -2400) over ground at 0, its street running along x.
        let footing = |z: [f32; 2], y: f32| {
            let street = RoadDecks::new(vec![[
                Vec3::new(390., y, z[0]),
                Vec3::new(420., y, z[0]),
                Vec3::new(420., y, z[1]),
                Vec3::new(390., y, z[1]),
            ]])
            .unwrap();
            let mesh = group.inner.mesh(&[street.faces.as_slice()]).unwrap();
            let points = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
            // The footing is the only part that goes down to half a metre under the ground.
            let base = points.as_float3().unwrap();
            let across = |p: &&[f32; 3]| (p[1] + 0.5).abs() < 0.01;
            let (lo, hi) = base
                .iter()
                .filter(across)
                .fold((f32::MAX, f32::MIN), |(lo, hi), p| {
                    (lo.min(p[2]), hi.max(p[2]))
                });
            assert!((hi - lo - 1.2).abs() < 0.01);
            let top = |y: f32| {
                let corner = |p: &&[f32; 3]| {
                    (p[1] - y).abs() < 0.01
                        && ((p[2] - lo).abs() < 0.01 || (p[2] - hi).abs() < 0.01)
                };
                base.iter().filter(corner).count() >= 4
            };
            (lo - 2400., hi - 2400., top(y + 0.1), top(0.1))
        };
        for y in [0.23, 0.68] {
            let (lo, hi, on, _) = footing([-2405., -2395.], y);
            assert!(
                on && (lo + hi + 4800.).abs() < 0.01,
                "in the middle of the street"
            );
            let (_, hi, on, _) = footing([-2405., -2399.8], y);
            assert!(on && hi <= -2399.8, "drawn into the street: {hi}");
            let (lo, _, _, off) = footing([-2405., -2400.2], y);
            assert!(off && lo >= -2400.2, "pushed out of the street: {lo}");
            let (lo, hi, _, off) = footing([-2410., -2402.], y);
            assert!(off && (lo + hi + 4800.).abs() < 0.01, "beside the street");
        }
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
