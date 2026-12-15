//! Desert encounters use the terrain's planet-space sand pattern. Bare dunes
//! have no shrub candidates, so both animals sample the ground directly.
use super::*;
use crate::terrain::material::{DUNE_SLOPE, SAND_SEA_SCALE_M};
use std::sync::{Arc, Weak};
use timefly_core::worldgen::generate::RegionGrid;
use timefly_core::{
    geo::{geo_to_latlon, render_to_geo},
    region::{frame::EARTH_RADIUS_M, noise::gradient_noise3},
    terrain::blended_height_m,
    vegetation::place::desert_floor,
};

pub(super) const BASE: usize = mangroves::INDEX + 1;
use timefly_core::fauna::{Camel, camel_range};

fn sand(g: &RegionGrid, p: DVec2) -> bool {
    let (x, z) = (p.x, p.y);
    if !desert_floor(g, x, z) {
        return false;
    }
    // Mirror desert_at in terrain.wesl, accepting the sandy half of the transition.
    let world = g.spec.frame().local_to_dir(x, z).0.as_vec3() * EARTH_RADIUS_M as f32;
    let noise = |scale: f32, seed| {
        let q = world / scale;
        let c = q.floor();
        gradient_noise3(c.as_ivec3().to_array(), (q - c).to_array(), seed)
    };
    if noise(SAND_SEA_SCALE_M, 213) + 0.5 * noise(SAND_SEA_SCALE_M / 3., 225) < 0.14 {
        return false;
    }
    let dx = blended_height_m(g, x + 1., z) - blended_height_m(g, x - 1., z);
    let dz = blended_height_m(g, x, z + 1.) - blended_height_m(g, x, z - 1.);
    dx.hypot(dz) < DUNE_SLOPE[0] + DUNE_SLOPE[1]
}

pub(super) fn caravan(h: &herds::Habitat<'_>, seed: u32) -> Vec<(usize, DVec3, f32, f32)> {
    let id = herds::mix(seed);
    if !id.is_multiple_of(13) {
        return Vec::new();
    }
    let g = &h.view.grid;
    let c = h.centre;
    let (lat, lon) = geo_to_latlon(render_to_geo(g.spec.frame().local_to_dir(c.x, c.y)));
    let Some(kind) = camel_range(g.spec.snapshot, lat, lon) else {
        return Vec::new();
    };
    caravan_at(h, c, id, kind)
}

/// A caravan of `kind` camels strung out across the dunes at `c`, rolled by `id`: none when
/// `c` is not on sand.
pub(super) fn caravan_at(
    h: &herds::Habitat<'_>,
    c: DVec2,
    id: u32,
    kind: Camel,
) -> Vec<(usize, DVec3, f32, f32)> {
    let mut out = Vec::new();
    let g = &h.view.grid;
    if !sand(g, c) {
        return out;
    }
    let ground = |p: DVec2| drawn_ground_m(g, &h.view.settings, p.x, p.y, 0) as f64;
    let yaw = (id % 628) as f32 * 0.01;
    let dir = (Quat::from_rotation_y(yaw) * Vec3::X).as_dvec3().xz();
    let count = 2 + (id >> 12) % 4;
    for i in 0..count {
        let roll = herds::mix(id.wrapping_add(i));
        let p = c
            + dir * ((f64::from(i) - f64::from(count - 1) * 0.5) * 5.8)
            + dir.perp() * ((roll % 600) as f64 * 0.01 - 3.);
        if !sand(g, p)
            || (h.cleared)(p.x, p.y)
            || near_drawn_water(g, p.x, p.y)
            || h.trees.iter().any(|(t, r)| p.distance(*t) < 3. + r)
        {
            continue;
        }
        let y = ground(p);
        let heading = yaw + ((roll >> 10) % 81) as f32 * 0.01 - 0.4;
        let axis = (Quat::from_rotation_y(heading) * Vec3::X).as_dvec3().xz();
        if ![-0.91, 0.91].into_iter().all(|a| {
            [-0.34, 0.34]
                .into_iter()
                .all(|b| (ground(p + axis * a + axis.perp() * b) - y).abs() < 0.085)
        }) {
            continue;
        }
        let size = if i == 1 && count >= 4 {
            0.62
        } else {
            0.88 + (roll % 20) as f32 * 0.01
        };
        out.push((BASE + kind as usize, DVec3::new(p.x, y, p.y), heading, size));
    }
    out
}

pub(super) fn camel(two: bool) -> Model {
    // The bactrian's winter coat is long and shaggy, the dromedary's short.
    let skin = if two {
        coat::Skin::Shag
    } else {
        coat::Skin::Fur
    };
    skinned(camel_bare(two), skin)
}
fn camel_bare(two: bool) -> Model {
    let (mut coat, mut dark, mut face, mut features, mut jaw) = (
        Builder::default(),
        Builder::default(),
        Builder::default(),
        Builder::default(),
        Builder::default(),
    );
    let v = Vec3::new;
    let colour = if two { [161, 104, 56] } else { [203, 153, 91] };
    oval(&mut coat, v(0., 1.43, 0.), v(1.08, 0.493, 0.452));
    for x in if two {
        &[-0.46, 0.36][..]
    } else {
        &[-0.12][..]
    } {
        let r = if two { 0.398 } else { 0.59 };
        oval(&mut coat, v(*x, 1.76, 0.), v(r, 0.478, 0.37));
        oval(
            &mut coat,
            v(*x - 0.06, 2.035, 0.),
            v(r * 0.61, 0.303, 0.262),
        );
    }
    cenozoic::curve(
        &mut coat,
        &[
            v(0.65, 1.55, 0.),
            v(1.072, 1.36, 0.),
            v(1.367, 1.535, 0.),
            v(1.48, 2.117, 0.),
            v(1.63, 2.32, 0.),
        ],
        0.32,
        0.164,
    );
    // The tail and its tuft, swishing at the flies.
    let mut tail = Builder::default();
    let root = v(-0.91, 1.63, 0.);
    cenozoic::curve(
        &mut tail,
        &[root, v(-1.18, 1.29, 0.), v(-1.21, 0.75, 0.)],
        0.052,
        0.029,
    );
    oval(&mut tail, v(-1.21, 0.7, 0.), v(0.064, 0.142, 0.067));
    let pivot = v(1.63, 2.32, 0.);
    oval(&mut face, v(1.739, 2.371, 0.), v(0.284, 0.214, 0.197));
    oval(&mut face, v(1.984, 2.325, 0.), v(0.228, 0.121, 0.156));
    oval(&mut jaw, v(1.958, 2.21, 0.), v(0.217, 0.078, 0.141));
    for d in [-1., 1.] {
        let p = |x, y, z: f32| v(x, y, z * d);
        for side in [-1., 1.] {
            let hip = p(0.74 * side, 1.44, 0.251);
            let knee = p(0.832 * side, 0.696, 0.321);
            let foot = p(0.808 * side + 0.061, 0.078, 0.329);
            oval(&mut coat, hip, v(0.26, 0.397, 0.19));
            taper(&mut coat, hip, knee, 0.178, 0.081);
            oval(&mut coat, knee, v(0.101, 0.125, 0.093));
            taper(&mut coat, knee, foot, 0.073, 0.055);
            for z in [-0.048, 0.048] {
                oval(&mut dark, foot + v(0.055, 0., z), v(0.155, 0.081, 0.059));
            }
        }
        oval(&mut features, p(1.82, 2.434, 0.176), Vec3::splat(0.042));
        oval(
            &mut features,
            p(2.132, 2.345, 0.113),
            v(0.041, 0.021, 0.017),
        );
        taper(
            &mut face,
            p(1.6, 2.456, 0.125),
            p(1.525, 2.658, 0.198),
            0.074,
            0.022,
        );
    }
    let look = Motion::Head(pivot, Style::Grazer);
    vec![
        (painted(coat, colour), Motion::Breathe),
        (painted(dark, [90, 57, 33]), Motion::Still),
        (painted(face, colour), look),
        (painted(features, [44, 31, 25]), look),
        (painted(jaw, colour), Motion::Chew(v(1.77, 2.22, 0.))),
        (painted(tail, [90, 57, 33]), Motion::Swish(root, false)),
    ]
}

const TAIL: Vec3 = Vec3::new(-0.058, 0.029, 0.);
fn scorpion() -> [Painted; 2] {
    let (mut shell, mut tail) = (Builder::default(), Builder::default());
    let v = Vec3::new;
    for i in 0..6 {
        oval(
            &mut shell,
            v(0.039 - i as f32 * 0.018, 0.027, 0.),
            v(0.018, 0.016, 0.034 - i as f32 * 0.002),
        );
    }
    for d in [-1., 1.] {
        let p = |x, y, z: f32| v(x, y, z * d);
        for i in 0..4 {
            let x = 0.025 - i as f32 * 0.021;
            let knee = p(x * 1.37, 0.042, 0.053);
            taper(&mut shell, p(x, 0.024, 0.02), knee, 0.006, 0.0045);
            taper(&mut shell, knee, p(x * 1.95, 0., 0.081), 0.0045, 0.002);
        }
        let claw = p(0.089, 0.036, 0.058);
        cenozoic::curve(
            &mut shell,
            &[p(0.031, 0.028, 0.021), p(0.05, 0.023, 0.061), claw],
            0.009,
            0.007,
        );
        oval(&mut shell, claw, v(0.024, 0.014, 0.017));
        for s in [-1., 1.] {
            taper(
                &mut shell,
                p(0.098, 0.036, 0.058 + s * 0.011),
                p(0.135, 0.04, 0.04 + s * 0.006),
                0.009,
                0.001,
            );
        }
    }
    let path = [
        TAIL,
        v(-0.087, 0.034, 0.),
        v(-0.114, 0.055, 0.),
        v(-0.12, 0.089, 0.),
        v(-0.101, 0.116, 0.),
        v(-0.073, 0.121, 0.),
        v(-0.052, 0.107, 0.),
    ];
    for pair in path.windows(2) {
        taper(&mut tail, pair[0], pair[1], 0.009, 0.012);
        oval(&mut tail, pair[1], Vec3::splat(0.012));
    }
    taper(&mut tail, path[6], v(-0.04, 0.084, 0.), 0.008, 0.0008);
    [painted(shell, [98, 56, 29]), painted(tail, [68, 37, 21])]
}

/// Open dune sand away from water, where a scorpion can be.
pub(super) fn dunes(g: &RegionGrid, p: DVec2) -> bool {
    sand(g, p) && !near_drawn_water(g, p.x, p.y)
}

/// A scorpion at `p` turned `yaw`, tilted onto the sand: its ground point, rotation and phase.
/// `None` where the sand slopes too much for it to sit flat.
pub(super) fn scorpion_pose(v: &PlantView, p: DVec2, yaw: f32) -> Option<(DVec3, Quat, f32)> {
    let ground = |p: DVec2| drawn_ground_m(&v.grid, &v.settings, p.x, p.y, 0);
    let dx = DVec2::X * 0.1;
    let dz = DVec2::Y * 0.1;
    let up = Vec3::new(
        ground(p - dx) - ground(p + dx),
        0.2,
        ground(p - dz) - ground(p + dz),
    )
    .normalize();
    (up.y >= 0.98).then(|| {
        (
            DVec3::new(p.x, ground(p) as f64, p.y),
            Quat::from_rotation_arc(Vec3::Y, up) * Quat::from_rotation_y(yaw),
            yaw,
        )
    })
}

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
            ..default()
        });
        for slot in 0..SLOTS {
            commands.spawn((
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
        }
    }
}

#[derive(Default)]
struct Patch {
    grid: Weak<RegionGrid>,
    cell: IVec2,
    spots: Vec<(DVec3, Quat, f32)>,
}
impl Patch {
    fn refresh(&mut self, v: &PlantView, settlements: Option<&crate::settlement::SettlementTiles>) {
        let cell = (v.camera_local_m.xz() / 9.).floor().as_ivec2();
        if cell == self.cell && std::ptr::eq(self.grid.as_ptr(), Arc::as_ptr(&v.grid)) {
            return;
        }
        self.cell = cell;
        self.grid = Arc::downgrade(&v.grid);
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
                // Leave the spot empty while its settlements are not placed.
                match settlements.map(|t| t.field_for(rect, &v.grid)) {
                    Some(None) => continue,
                    Some(Some(Some(f))) if f.cleared(p.x, p.y) => continue,
                    _ => {}
                }
                if let Some(pose) = scorpion_pose(v, p, (seed % 628) as f32 * 0.01) {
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
            scorpion_pose(v, at.xz(), yaw)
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
        deep_time::YearsBp,
        fauna::Camel,
        geo::{geo_to_render, latlon_to_geo},
        region::biome::BiomeClass,
    };
    #[test]
    fn camel_ranges_and_desert_meshes() {
        assert_eq!(camel_range(YearsBp(0.), 24., 14.), Some(Camel::Dromedary));
        assert_eq!(camel_range(YearsBp(0.), 43., 101.), Some(Camel::Bactrian));
        assert_eq!(camel_range(YearsBp(0.), -25., 135.), Some(Camel::Dromedary));
        assert_eq!(camel_range(YearsBp(200.), -25., 135.), None);
        assert_eq!(camel_range(YearsBp(0.), 33., -114.), None);
        assert_eq!(camel_range(YearsBp(21000.), 23., 14.), None);
        for two in [false, true] {
            let model = camel(two);
            assert!(model.iter().any(|(_, m)| matches!(m, Motion::Head(..))));
            for (p, _) in model {
                assert!(p.0.count_vertices() > 0);
            }
        }
        for p in scorpion() {
            assert!(p.0.count_vertices() > 0);
        }
    }
    #[test]
    fn desert_encounters_require_dune_sand() {
        let mut v = drinking::tests::bank(120., 0., false);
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
            view: &v,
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
