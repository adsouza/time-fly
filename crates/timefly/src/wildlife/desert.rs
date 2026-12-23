//! The desert's scorpions: their patch around the camera and their draw. The camels and the
//! sand rules are in [`timefly_wildlife::desert`].
use super::*;
use std::sync::{Arc, Weak};
use timefly_core::region::grid::RegionGrid;
pub(crate) use timefly_wildlife::desert::*;

/// How near the camera a marked scorpion is put on the sand (m); it draws within 8 m.
const MARKED_SCORPION_REACH_M: f64 = 12.0;

/// The scorpion slots: one per patch cell, and one for a marked scorpion ([`super::sightings`]).
const SLOTS: usize = 10;

#[derive(Component)]
struct Segment(usize, bool);
pub(super) fn install(app: &mut App) {
    app.add_systems(Startup, setup).add_systems(
        PostUpdate,
        draw.after(RenderOriginSystems)
            .before(TransformSystems::Propagate),
    );
}
fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (i, Painted(mesh, color, _)) in scorpion().into_iter().enumerate() {
        let body = crate::scene::obstacles::mobile::animal_body(&mesh);
        let m = meshes.add(mesh);
        let paint = materials.add(StandardMaterial {
            base_color: color,
            emissive: crate::scene::shade_floor_emissive(color),
            alpha_mode: crate::scene::FADES,
            ..default()
        });
        for slot in 0..SLOTS {
            let mut part = commands.spawn((
                Segment(slot, i == 1),
                body.clone(),
                Mesh3d(m.clone()),
                MeshMaterial3d(paint.clone()),
                Visibility::Hidden,
                bevy::light::NotShadowCaster,
                RenderLayers::layer(TERRAIN_LAYER),
                VisibilityRange {
                    start_margin: 0.0..0.0,
                    end_margin: 5.5..8.,
                    use_aabb: false,
                },
            ));
            // The first part stands for the whole in the tally.
            if i == 0 {
                part.insert(Spottable::new(Find::scorpion(), 0.12));
            }
        }
    }
}

#[derive(Default)]
struct Patch {
    grid: Weak<RegionGrid>,
    cell: IVec2,
    /// Whether the settlements round every spot were placed when it was gathered.
    settled: bool,
    spots: Vec<(DVec3, Quat, f32)>,
}
impl Patch {
    fn refresh(&mut self, v: &PlantView, settlements: Option<&crate::settlement::SettlementTiles>) {
        let cell = (v.camera_local_m.xz() / 9.).floor().as_ivec2();
        if self.settled
            && cell == self.cell
            && std::ptr::eq(self.grid.as_ptr(), Arc::as_ptr(&v.grid))
        {
            return;
        }
        self.cell = cell;
        self.grid = Arc::downgrade(&v.grid);
        self.settled = true;
        self.spots.clear();
        for j in -1..=1 {
            for i in -1..=1 {
                let c = cell + IVec2::new(i, j);
                let seed = herds::mix(
                    0x13c75a19
                        ^ (c.x as u32).wrapping_mul(0x9e3779b9)
                        ^ (c.y as u32).wrapping_mul(0x85ebca6b),
                );
                let p = c.as_dvec2() * 9.
                    + DVec2::new((seed % 700) as f64, ((seed >> 12) % 700) as f64) * 0.01
                    + DVec2::ONE;
                if !dunes(&v.grid, p) {
                    continue;
                }
                let rect = timefly_core::vegetation::lattice::TileRect {
                    min_m: [p.x - 0.2, p.y - 0.2],
                    size_m: 0.4,
                };
                // Leave the spot empty while its settlements are not placed, and look again.
                match settlements.map(|t| t.field_for(rect, &v.grid)) {
                    Some(None) => {
                        self.settled = false;
                        continue;
                    }
                    Some(Some(Some(f))) if f.cleared(p.x, p.y) => continue,
                    _ => {}
                }
                if let Some(pose) = scorpion_pose(&land(v), p, (seed % 628) as f32 * 0.01) {
                    self.spots.push(pose);
                }
            }
        }
    }
}
fn draw(
    view: Option<Res<PlantView>>,
    origin: Res<RenderOrigin>,
    time: Res<Time>,
    settlements: Option<Res<crate::settlement::SettlementTiles>>,
    sightings: Option<Res<super::sightings::Sightings>>,
    mut patch: Local<Patch>,
    mut parts: Query<(&Segment, &mut Transform, &mut Visibility, &mut super::Body)>,
) {
    let active = view.filter(|v| v.grid.spec.snapshot.is_recent());
    if let Some(v) = &active {
        patch.refresh(v, settlements.as_deref());
    }
    // A marked scorpion takes the slot after the patch's own.
    let marked = active
        .as_ref()
        .zip(sightings.as_deref())
        .and_then(|(v, s)| {
            let (at, yaw) = s.scorpion_near(v.camera_local_m, MARKED_SCORPION_REACH_M)?;
            scorpion_pose(&land(v), at.xz(), yaw)
        });
    for (segment, mut t, mut visible, mut body) in &mut parts {
        let spot = match segment.0.cmp(&patch.spots.len()) {
            std::cmp::Ordering::Less => patch.spots.get(segment.0).copied(),
            std::cmp::Ordering::Equal => marked,
            std::cmp::Ordering::Greater => None,
        };
        let Some((v, (at, rotation, phase))) = active.as_ref().zip(spot) else {
            visible.set_if_neq(Visibility::Hidden);
            continue;
        };
        body.assign(at);
        let mut pose = Transform::from_translation(origin.to_render(at)).with_rotation(rotation);
        if segment.1 {
            let near = ((3.0 - v.camera_local_m.distance(at)) / 2.).clamp(0., 1.) as f32;
            let turn = Quat::from_rotation_z(
                -0.68 * near + 0.07 * (time.elapsed_secs() * 2. + phase).sin(),
            );
            pose.translation += rotation * (TAIL - turn * TAIL);
            pose.rotation *= turn;
        }
        t.set_if_neq(pose);
        visible.set_if_neq(Visibility::Inherited);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::{
        geo::{geo_to_render, latlon_to_geo},
        region::biome::BiomeClass,
    };
    #[test]
    fn desert_encounters_require_dune_sand() {
        let mut v = crate::wildlife::bank(120., 0., false);
        let g = Arc::get_mut(&mut v.grid).unwrap();
        g.spec.center = geo_to_render(latlon_to_geo(24., 15.));
        for f in [&mut g.inner, &mut g.apron] {
            f.water_level_m_mut().fill(56.);
            for s in f.surface_mut() {
                s[0] = BiomeClass::HotDesert as u8;
            }
        }
        let points = (-90..90).map(|i| DVec2::new(i as f64 * 1000., 0.));
        let c = points.clone().find(|&p| sand(g, p)).expect("sand sea");
        let rock = points.clone().find(|&p| !sand(g, p)).expect("rocky desert");
        v.camera_local_m = DVec3::new(c.x, 121., c.y);
        let h = herds::Habitat {
            view: &land(&v),
            centre: c,
            forest: &[],
            trees: &[],
            cleared: &|_, _| false,
        };
        let herd = caravan(&h, 0);
        assert_eq!(herd.len(), 2);
        assert!(herd.iter().all(|m| m.0 == BASE));
        assert!(caravan(&herds::Habitat { centre: rock, ..h }, 0).is_empty());
        let mut patch = Patch::default();
        patch.refresh(&v, None);
        assert!(!patch.spots.is_empty());
        drop(patch);
        let g = Arc::get_mut(&mut v.grid).unwrap();
        for f in [&mut g.inner, &mut g.apron] {
            for s in f.surface_mut() {
                s[0] = BiomeClass::TemperateBroadleaf as u8;
            }
        }
        assert!(!sand(g, c));
    }
}
