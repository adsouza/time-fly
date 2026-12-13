//! Short, staggered eruption cycles for flybys. One translucent mesh per nearby
//! spring, with the water's flight evaluated directly from time since launch.
use super::*;
use crate::fly_camera::flight_surface_m;
use bevy::math::DVec2;
use bevy::mesh::Indices;
use timefly_core::region::geyser::{Apron, Basin, Site, sites};
use timefly_core::vegetation::{kinds::PlantKind, place::Plant};
use timefly_core::{
    geo::{geo_to_render, latlon_to_geo},
    region::grid::RegionSpec,
};

struct Field {
    basin: Basin,
    centre: DVec2,
    east: DVec2,
    vents: Vec<(DVec2, &'static Apron)>,
}

impl Field {
    fn offset(&self, d: DVec2) -> Vec2 {
        Vec2::new(d.dot(self.east) as f32, d.dot(self.east.perp()) as f32)
    }

    fn allows(&self, point: DVec2, height: f32, kind: &mut PlantKind) -> bool {
        let offset = self.offset(point - self.centre);
        let cell = (offset / 10.).round().as_ivec2() + IVec2::splat(128);
        if cell.min_element() < 0 || cell.max_element() >= 256 {
            return true;
        }
        let index = (cell.y * 256 + cell.x) as usize;
        let cover = (self.basin.cover()[index / 4] >> (2 * (index % 4))) & 3;
        if matches!(self.basin, Basin::Upper | Basin::Norris) && *kind == PlantKind::BroadleafTree {
            *kind = PlantKind::ConiferTree;
        }
        let limit = match (cover, self.basin) {
            // Low scrub lines the hot terrace. Taller forest starts farther back.
            (2, Basin::Whakarewarewa) if offset.length_squared() < 95. * 95. => 5.,
            (2, Basin::Velikan) => 3., // dense valley scrub
            (2, Basin::Haukadalur) => 6.,
            (2, _) => f32::INFINITY,
            (1, Basin::Tatio) => 0.4,
            (1, _) => 1.2,
            _ => return false,
        };
        height <= limit
            && self.vents.iter().all(|(centre, apron)| {
                let mut d = self.offset(point - centre);
                d.x -= apron.shear * d.y;
                // Keep crowns clear of the irregular sinter edge too.
                (d / (apron.axes * 1.14 + Vec2::splat(height * 0.25))).length_squared() > 1.
            })
    }
}

/// Shared by the near plants, distant crowns and terrain material.
#[derive(Default)]
pub(crate) struct GeyserClearings(Vec<Field>);

impl GeyserClearings {
    pub(crate) fn new(spec: RegionSpec) -> Self {
        let mut fields = Vec::<Field>::new();
        let frame = spec.frame();
        let local = |lat, lon| {
            frame
                .dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))
                .map(|(x, z)| DVec2::new(x, z))
        };
        for (site, x, z) in sites(spec) {
            let basin = site.apron.basin;
            if !fields.iter().any(|f| f.basin == basin) {
                let [lat, lon] = basin.centre();
                let Some(centre) = local(lat, lon) else {
                    continue;
                };
                let Some(north) = local(lat + 0.001, lon) else {
                    continue;
                };
                fields.push(Field {
                    basin,
                    centre,
                    east: (north - centre).normalize().perp(),
                    vents: Vec::new(),
                });
            }
            fields
                .iter_mut()
                .find(|f| f.basin == basin)
                .unwrap()
                .vents
                .push((DVec2::new(x, z), &site.apron));
        }
        Self(fields)
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(crate) fn fit_plant(&self, plant: &mut Plant) -> bool {
        self.0
            .iter()
            .all(|f| f.allows(plant.local_m.xz(), plant.height_m, &mut plant.kind))
    }

    #[cfg(test)]
    fn allows(&self, point: DVec3, height: f32) -> bool {
        let mut kind = PlantKind::BroadleafTree;
        self.0
            .iter()
            .all(|f| f.allows(point.xz(), height, &mut kind))
    }

    // Layout read by geothermal_ground in terrain.wesl. Each cover row holds
    // 32 cells in four exactly representable 16-bit words.
    pub(crate) fn append(&self, rows: &mut Vec<[f32; 4]>) -> f32 {
        if self.is_empty() {
            return 0.;
        }
        let start = rows.len();
        rows.push([self.0.len() as f32, 0., 0., 0.]);
        for field in &self.0 {
            let data = rows.len() + 4 + 2 * field.vents.len();
            let c = field.centre.as_vec2();
            let east = field.east.as_vec2();
            rows.push([c.x, c.y, data as f32, field.vents.len() as f32]);
            rows.push([east.x, east.y, 0., 0.]);
            let (soil, meadow) = match field.basin {
                Basin::Upper => ([0.53, 0.46, 0.37, 0.], [0.29, 0.26, 0.11, 0.]),
                Basin::Norris => ([0.42, 0.35, 0.29, 0.], [0.19, 0.19, 0.08, 0.]),
                Basin::Haukadalur => ([0.25, 0.19, 0.15, 0.], [0.19, 0.235, 0.07, 0.]),
                Basin::Whakarewarewa => ([0.52, 0.51, 0.48, 0.], [0.095, 0.17, 0.052, 0.]),
                Basin::Tatio => ([0.44, 0.265, 0.145, 0.], [0.27, 0.22, 0.08, 0.]),
                Basin::Velikan => ([0.24, 0.16, 0.105, 0.], [0.125, 0.22, 0.047, 0.]),
            };
            rows.extend([soil, meadow]);
            for (centre, a) in &field.vents {
                let p = centre.as_vec2();
                rows.push([p.x, p.y, a.axes.x, a.axes.y]);
                rows.push([a.shear, a.pool_m, 0., 0.]);
            }
            for chunk in field.basin.cover().chunks_exact(8) {
                rows.push(std::array::from_fn(|i| {
                    f32::from(u16::from_le_bytes([chunk[2 * i], chunk[2 * i + 1]]))
                }));
            }
        }
        start as f32
    }
}

pub(super) struct Geyser {
    site: &'static Site,
    point: DVec3,
    wind: Vec3,
    elapsed_s: f32,
    drawing: Option<(Entity, Handle<Mesh>)>,
}

pub(super) fn in_region(scene: &TerrainScene, wind: Vec2) -> Vec<Geyser> {
    sites(scene.grid.spec)
        .map(|(site, x, z)| Geyser {
            site,
            point: DVec3::new(x, flight_surface_m(&scene.grid, &scene.settings, x, z), z),
            wind: Vec3::new(wind.x, 0., wind.y),
            elapsed_s: 0.,
            drawing: None,
        })
        .collect()
}

fn strength(distance_m: f64) -> f32 {
    ((2000. - distance_m) / 500.).clamp(0., 1.) as f32
}

impl Geyser {
    pub(super) fn remove(&mut self, commands: &mut Commands) {
        if let Some((entity, _)) = self.drawing.take() {
            commands.entity(entity).despawn();
        }
        self.elapsed_s = 0.;
    }

    pub(super) fn update(
        &mut self,
        fly: Option<DVec3>,
        camera: Quat,
        dt: f32,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
    ) {
        let offset = fly.map(|p| p - self.point);
        let fade = offset.map_or(0., |d| strength(d.length()));
        let Some(offset) = offset.filter(|_| fade > 0.) else {
            self.remove(commands);
            return;
        };
        self.elapsed_s = (self.elapsed_s + dt) % self.site.period_s;
        let anchor = ScatterAnchor {
            local_m: self.point - DVec3::Y * curvature_drop_m(offset.xz().length()),
        };
        let mesh = fountain(
            self.site,
            self.elapsed_s - self.site.delay_s,
            self.wind,
            camera,
            fade,
        );
        if let Some((entity, handle)) = &self.drawing {
            commands.entity(*entity).insert(anchor);
            if let Some(mut current) = meshes.get_mut(handle) {
                *current = mesh;
            }
        } else {
            let handle = meshes.add(mesh);
            let entity = commands
                .spawn((
                    Mesh3d(handle.clone()),
                    MeshMaterial3d(materials.add(StandardMaterial {
                        unlit: true,
                        alpha_mode: AlphaMode::Blend,
                        cull_mode: None,
                        ..default()
                    })),
                    NotShadowCaster,
                    RenderLayers::layer(TERRAIN_LAYER),
                    anchor,
                ))
                .id();
            self.drawing = Some((entity, handle));
        }
    }
}

const GRAVITY: f32 = 9.81;
const BURST_S: f32 = 6.;
const DROPS: usize = 600;

// The first surge builds pressure, then the jet pulses and finally drains.
// Each parcel keeps its launch velocity even after the vent shuts off.
fn drop_at(i: usize, t: f32, site: &Site, wind: Vec3) -> Option<(Vec3, f32)> {
    let n = i as f32;
    let launch = BURST_S * n / DROPS as f32;
    let age = t - launch;
    if age < 0. {
        return None;
    }
    let pressure = (launch / 0.65).min(1.).min((BURST_S - launch) / 1.2);
    let spread = (n * 0.618034).fract().powi(2);
    let speed = (2. * GRAVITY * site.height_m).sqrt()
        * pressure
        * (0.95 + 0.05 * (launch * 8.).sin())
        * (1. - 0.42 * spread);
    let y = age * (speed - 0.5 * GRAVITY * age);
    if y < 0. {
        return None;
    }
    let (s, c) = (n * 2.17).sin_cos();
    let scale = (site.height_m / 22.).sqrt().min(1.);
    let radial = Vec3::new(c, 0., s) * (0.25 + age * (0.55 + 3.8 * spread)) * scale;
    let point = radial
        + Vec3::Y * y
        + Vec3::Z * (site.south_slope * speed * age)
        + wind * (0.24 * age * age);
    Some((point, speed - GRAVITY * age))
}

fn fountain(site: &Site, t: f32, wind: Vec3, camera: Quat, fade: f32) -> Mesh {
    // The fly can be directly above the vent with the chase eye well behind it.
    // Face the view so neither mist nor falling water turns edge-on in a flyover.
    let right = camera * Vec3::X;
    let up = camera * Vec3::Y;
    let last_landing = BURST_S + 2. * (2. * site.height_m / GRAVITY).sqrt();
    let drops = if (0.0..last_landing).contains(&t) {
        DROPS
    } else {
        0
    };
    let fans = 12 + drops + drops.div_ceil(7);
    let mut positions = Vec::with_capacity(9 * fans);
    let mut colors = Vec::with_capacity(9 * fans);
    let mut indices = Vec::with_capacity(24 * fans);
    // Soft-edged fans, stretched along the moving water and round at the apex.
    let rim =
        std::array::from_fn::<_, 8, _>(|k| (k as f32 * std::f32::consts::FRAC_PI_4).sin_cos());
    let mut puff = |point: Vec3, u: Vec3, v: Vec3, [r, g, b, a]: [f32; 4]| {
        let base = positions.len() as u32;
        positions.push(point.to_array());
        colors.push([r, g, b, a * fade]);
        for (k, (s, c)) in rim.into_iter().enumerate() {
            let k = k as u32;
            positions.push((point + u * c + v * s).to_array());
            colors.push([r, g, b, 0.]);
            indices.extend([base, base + 1 + k, base + 1 + (k + 1) % 8]);
        }
    };
    // El Tatio's short fountains need finer spray so the mist does not hide the pool.
    let scale = (site.height_m / 22.).clamp(0.14, 1.);
    // A low wisp marks the spring between eruptions.
    for i in 0..12 {
        let age = (t + i as f32 * 0.25).rem_euclid(3.);
        let point = (wind * (age * age) + Vec3::Y * (0.5 + 1.9 * age)) * scale.sqrt();
        puff(
            point,
            right * (1. + age) * scale.sqrt(),
            up * (1.5 + age) * scale.sqrt(),
            [0.95, 0.98, 1., 0.18 * (1. - age / 3.)],
        );
    }
    for i in 0..drops {
        let Some((point, vy)) = drop_at(i, t, site, wind) else {
            continue;
        };
        let width = if i % 3 == 0 {
            0.11
        } else if vy > 0. {
            0.85
        } else {
            0.32
        };
        let width = width * scale;
        let length = width + up.y * vy.abs() * 0.05 * scale.sqrt();
        let color = if vy > 0. && i % 2 == 0 {
            [0.32, 0.78, 0.96, 0.92]
        } else {
            [0.9, 0.98, 1., 0.88]
        };
        puff(point, right * width, up * length, color);
        if i % 7 == 0 {
            let radius = 1.6 * scale + 0.09 * point.y;
            puff(
                point + wind * 1.3 * scale,
                right * radius,
                up * radius,
                [0.92, 0.98, 1., 0.27],
            );
        }
    }
    let normals = vec![[0., 1., 0.]; positions.len()];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices))
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::{deep_time::YearsBp, region::geyser::SITES};

    #[test]
    fn only_local_and_dated_springs_draw() {
        let region = |lat, lon, year| {
            RegionSpec::new(
                geo_to_render(latlon_to_geo(lat, lon)),
                YearsBp::of_year(year),
                7,
            )
        };
        let basin = region(44.46, -110.83, 1929);
        let clearing = GeyserClearings::new(basin);
        let (_, x, z) = sites(basin).next().unwrap();
        assert!(!clearing.allows(DVec3::new(x, 2300., z), 12.));
        assert!(clearing.allows(DVec3::new(x + 2500., 2300., z), 12.));
        assert!(GeyserClearings::new(region(44.46, -110.83, 1526)).is_empty());
        let springs: Vec<_> = sites(basin).collect();
        assert_eq!(springs.len(), 4);
        assert_eq!(
            springs
                .iter()
                .filter(|(_, x, z)| x.hypot(*z) < 1000.)
                .count(),
            3
        );
        assert_eq!(sites(region(44.46, -110.83, 1526)).count(), 0);
        assert_eq!(sites(region(64.31, -20.3, 1929)).count(), 1);
        assert_eq!(sites(region(64.31, -20.3, 2026)).count(), 2);
        assert_eq!(sites(region(-38.16, 176.25, 2026)).count(), 1);
        assert_eq!(sites(region(-22.33, -68.01, 2026)).count(), 3);
        assert_eq!(sites(region(54.44, 160.14, 2026)).count(), 1);
        assert_eq!(sites(region(0., 0., 2026)).count(), 0);
    }

    #[test]
    fn every_vent_is_open_and_its_survey_is_shared_with_the_shader() {
        for site in SITES {
            let spec = RegionSpec::new(
                geo_to_render(latlon_to_geo(site.lat, site.lon)),
                YearsBp::of_year(2026),
                7,
            );
            let clearings = GeyserClearings::new(spec);
            assert!(!clearings.allows(DVec3::ZERO, 0.1));
            assert!(!clearings.allows(DVec3::X * 6., 18.));
            let mut rows = vec![[0.; 4]];
            assert_eq!(clearings.append(&mut rows), 1.);
            assert_eq!(rows[1][0] as usize, clearings.0.len());
            let mut h = 2;
            for field in &clearings.0 {
                let data = rows[h][2] as usize;
                assert_eq!(data, h + 4 + 2 * field.vents.len());
                for i in [0, 127, 8191, 16385, 32768, 65535] {
                    let word = rows[data + i / 32][i / 8 % 4] as u16;
                    let class = ((word >> (2 * (i % 8))) & 3) as u8;
                    assert_eq!(class, (field.basin.cover()[i / 4] >> (2 * (i % 4))) & 3);
                }
                h = data + 2048;
            }
            assert_eq!(rows.len(), h);
        }
    }

    #[test]
    fn treeline_follows_the_basin_instead_of_eruption_height() {
        let survey = |site: &Site| {
            GeyserClearings::new(RegionSpec::new(
                geo_to_render(latlon_to_geo(site.lat, site.lon)),
                YearsBp::of_year(2026),
                7,
            ))
        };
        // Conifers west of Steamboat, open ground to the north.
        let norris = survey(&SITES[3]);
        let mut kind = PlantKind::BroadleafTree;
        assert!(
            norris
                .0
                .iter()
                .all(|f| f.allows(-DVec2::X * 100., 14., &mut kind))
        );
        assert_eq!(kind, PlantKind::ConiferTree);
        assert!(!norris.allows(-DVec3::Z * 100., 14.));
        let pohutu = survey(&SITES[6]);
        assert!(!pohutu.allows(-DVec3::X * 60., 18.));
        assert!(pohutu.allows(-DVec3::X * 60., 2.));
        for i in [4, 5, 7, 8, 9, 10] {
            let field = survey(&SITES[i]);
            for x in -10..=10 {
                for z in -10..=10 {
                    assert!(!field.allows(DVec3::new(50. * x as f64, 0., 50. * z as f64), 15.));
                }
            }
        }
    }

    #[test]
    fn water_rises_drifts_and_lands_before_the_next_burst() {
        for site in SITES {
            let at = |i, t| drop_at(i, t, site, Vec3::X);
            let apex_s = (2. * site.height_m / GRAVITY).sqrt();
            let (rising, up) = at(80, 0.8 + apex_s * 0.5).unwrap();
            let later = 0.8 + apex_s * 1.2;
            let (falling, down) = at(80, later).unwrap();
            assert!(up > 0. && down < 0.);
            assert!(rising.y > 0. && falling.y > 0.);
            let (still, _) = drop_at(80, later, site, Vec3::ZERO).unwrap();
            assert!(falling.x > still.x);
            assert!((0..DROPS).all(|i| at(i, site.period_s - site.delay_s - 1.).is_none()));
            let peak = (0..DROPS)
                .filter_map(|i| at(i, 1. + apex_s))
                .map(|(p, _)| p.y)
                .fold(0., f32::max);
            assert!(
                (0.8 * site.height_m..=site.height_m).contains(&peak),
                "{peak}"
            );
        }
    }

    #[test]
    fn proximity_controls_one_repeating_mesh_and_resets_on_departure() {
        let mut world = World::new();
        let mut meshes = Assets::<Mesh>::default();
        let mut materials = Assets::default();
        let mut geyser = Geyser {
            site: &SITES[0],
            point: DVec3::ZERO,
            wind: Vec3::X,
            elapsed_s: 0.,
            drawing: None,
        };
        let mut step = |fly, dt| {
            geyser.update(
                fly,
                Quat::IDENTITY,
                dt,
                &mut world.commands(),
                &mut meshes,
                &mut materials,
            );
            world.flush();
            let mut draws = world.query::<(Entity, &Mesh3d)>();
            let mut visible = draws.iter(&world);
            let (id, mesh) = visible.next()?;
            assert!(visible.next().is_none());
            Some((id, meshes.get(&mesh.0).unwrap().count_vertices()))
        };
        let near = Some(DVec3::Z * 100.);
        assert_eq!(step(Some(DVec3::Y * 2100.), 4.), None);
        let quiet = step(near, 0.).unwrap();
        let erupting = step(near, 4.).unwrap();
        assert_eq!(quiet.0, erupting.0);
        assert!(erupting.1 > quiet.1);
        assert_eq!(step(near, 8.), Some(quiet));
        assert_eq!(step(near, 8.), Some(erupting));
        assert_eq!(step(Some(DVec3::X * 2000.), 1.), None);
        assert_eq!(step(near, 0.).unwrap().1, quiet.1);
        assert_eq!(step(None, 0.), None);
    }
}
