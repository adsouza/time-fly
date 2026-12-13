//! Roads stream in after rail reservations. Keep supports in small meshes so
//! only neighbours of a changed road chunk need another clearance check.
use super::{bridge::Structure, urban::Support, *};
use crate::settlement::RoadDecks;
use bevy::camera::primitives::Aabb;

#[derive(Component)]
pub(super) struct Group {
    center: Vec2,
    bounds: Rect,
    supports: Vec<Support>,
    roads: Option<Vec<Entity>>,
}

pub(super) fn group(groups: &mut HashMap<IVec2, Group>, center: DVec2, support: Support) {
    let center = center.as_vec2();
    let span = support.span;
    let a = center + span.a.xz();
    let b = if support.arch {
        center + span.b.xz()
    } else {
        a
    };
    let bounds = Rect::from_corners(a, b).inflate(span.footprint());
    let group = groups
        .entry((a / 400.).floor().as_ivec2())
        .or_insert_with(|| Group {
            center,
            bounds,
            supports: Vec::new(),
            roads: None,
        });
    group.bounds = group.bounds.union(bounds);
    group.supports.push(support);
}

// Separating axes of the road triangle and a vertical box around the
// entire support. Testing just the centre line misses wide and banked roads.
fn intersects([a, b, c]: [Vec3; 3], half: Vec3) -> bool {
    if a.min(b).min(c).cmpgt(half).any() || a.max(b).max(c).cmplt(-half).any() {
        return false;
    }
    let separated = |axis: Vec3| {
        let extent = half.dot(axis.abs());
        let p = Vec3::new(axis.dot(a), axis.dot(b), axis.dot(c));
        p.min_element() > extent || p.max_element() < -extent
    };
    !separated((b - a).cross(c - a))
        && ![b - a, c - b, a - c].into_iter().any(|edge| {
            [Vec3::X, Vec3::Y, Vec3::Z]
                .into_iter()
                .any(|axis| separated(edge.cross(axis)))
        })
}

impl Group {
    fn mesh(&self, roads: &[&RoadDecks]) -> Option<Mesh> {
        let mut mesh = Structure::default();
        for support in &self.supports {
            let span = support.span;
            let clear = |top: Vec3, rise: f32| {
                // Compare in the roads' region frame, with the same vertical
                // reach as the track check, including the space for vehicles.
                let p = self.center + top.xz();
                let y = top.y + curvature_drop_m(top.xz().length() as f64) as f32;
                let [low, high] = urban::clearance_heights(y, rise);
                let center = Vec3::new(p.x, (low + high) * 0.5, p.y);
                let half = Vec3::new(span.footprint(), (high - low) * 0.5, span.footprint());
                !roads.iter().any(|road| {
                    road.faces.iter().any(|face| {
                        let [a, b, c, d] = face.map(|v| v - center);
                        intersects([a, b, c], half) || intersects([a, c, d], half)
                    })
                })
            };
            if clear(span.a, span.rise[0]) {
                mesh.urban_support(support, support.arch && clear(span.b, span.rise[1]));
            }
        }
        mesh.mesh()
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
            remaining = remaining.saturating_sub(group.supports.len());
        } else if !changed {
            continue;
        }
        nearby.clear();
        ids.clear();
        for (id, road) in &roads {
            if !group.bounds.intersect(road.bounds).is_empty() {
                nearby.push(road);
                ids.push(id);
            }
        }
        if group.roads.as_ref() == Some(&ids) {
            continue;
        }
        group.roads.get_or_insert_default().clone_from(&ids);
        let mut child = commands.entity(entity);
        child.remove::<Aabb>();
        if let Some(mesh) = group.mesh(&nearby) {
            child.insert(Mesh3d(meshes.add(mesh)));
        } else {
            child.remove::<Mesh3d>();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(style: urban::Style) -> Group {
        let span = urban::Span {
            a: Vec3::Y * 8.,
            b: Vec3::new(10., 8., 0.),
            side: Vec3::Z,
            style,
            rise: [8.; 2],
            pier: true,
        };
        let mut structure = Structure::default();
        let support = structure.urban_span(span, &urban::Beds::default()).unwrap();
        assert!(structure.mesh().is_some());
        let mut groups = HashMap::new();
        group(&mut groups, DVec2::new(399., -2400.), support);
        groups.into_values().next().unwrap()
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
        let arch = group.mesh(&[]).unwrap();
        let single = group.mesh(&[&road(408., 0.)]).unwrap();
        assert!(single.count_vertices() < arch.count_vertices());
        assert!(group.mesh(&[&road(395., 0.)]).is_none());
    }

    #[test]
    fn road_checks_the_actual_grade_and_full_width() {
        let group = sample(urban::Style::Steel);
        assert!(group.mesh(&[&road(380., 0.)]).is_none());
        assert!(
            group
                .mesh(&[&road(402., 0.), &road(390., 10.), &road(390., -12.)])
                .is_some()
        );
        let mut ramp = road(398., 0.);
        // Only the far side of this banked road is below the railway.
        ramp.faces[0][0].y = 12.;
        ramp.faces[0][1].y = 12.;
        assert!(group.mesh(&[&ramp]).is_some());
        ramp.faces[0][0].y = 6.;
        ramp.faces[0][1].y = 6.;
        assert!(group.mesh(&[&ramp]).is_none());
    }
}
