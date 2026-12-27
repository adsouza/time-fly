//! Short, staggered eruption cycles for flybys. One translucent mesh per nearby
//! spring, with the water's flight evaluated directly from time since launch.
use super::*;
use crate::fly_camera::flight_surface_m;
use bevy::mesh::Indices;
use timefly_core::region::geyser::{Site, sites};

pub(super) struct Geyser {
    site: &'static Site,
    pub(super) spray: Spray,
    wind: Vec3,
    /// The spring's bubbling between eruptions (a sound loop).
    pub(super) pool: Entity,
}

pub(super) fn in_region(scene: &TerrainScene, wind: Vec2, commands: &mut Commands) -> Vec<Geyser> {
    sites(scene.grid.spec)
        .map(|(site, x, z)| {
            let point = DVec3::new(x, flight_surface_m(&scene.grid, &scene.settings, x, z), z);
            Geyser {
                site,
                spray: Spray::new(point, 2000., site.period_s),
                wind: Vec3::new(wind.x, 0., wind.y),
                pool: commands
                    .spawn(crate::audio::SoundLoop {
                        voice: crate::audio::Voice::of(crate::audio::Cue::HotSpring).at(-4.),
                        at_m: point,
                    })
                    .id(),
            }
        })
        .collect()
}

/// A geyser's eruption as heard: taller ones deeper and louder.
fn eruption_voice(height_m: f32) -> crate::audio::Voice {
    let rate = (25. / height_m.max(2.)).sqrt().clamp(0.75, 1.4);
    let level = (6. * (height_m / 40.).log2()).clamp(-10., 3.);
    crate::audio::Voice::pitched(crate::audio::Cue::GeyserErupt, rate).at(level)
}

impl Geyser {
    pub(super) fn update(
        &mut self,
        fly: Option<DVec3>,
        camera: Quat,
        dt: f32,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
    ) {
        let before = self.spray.elapsed_s;
        self.spray
            .update(fly, dt, commands, meshes, materials, |t, fade| {
                Some(fountain(
                    self.site,
                    t - self.site.delay_s,
                    self.wind,
                    camera,
                    fade,
                ))
            });
        if let Some((entity, _)) = self.spray.drawing {
            let burst_s = self.spray.elapsed_s - self.site.delay_s;
            // Between eruptions only a wisp marks the spring.
            if (0.5..BURST_S).contains(&burst_s) {
                let geyser = Find::phenomenon(Phenomenon::Geyser);
                let spottable = Spottable::new(geyser, self.site.height_m);
                commands.entity(entity).insert(spottable);
            } else {
                commands.entity(entity).remove::<Spottable>();
            }
        }
        if self.spray.passed(before, self.site.delay_s) {
            crate::audio::play_at(
                commands,
                crate::audio::SoundAt {
                    voice: eruption_voice(self.site.height_m),
                    at_m: self.spray.point,
                },
            );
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
    use crate::scene::GeyserClearings;
    use timefly_core::geo::{geo_to_render, latlon_to_geo};
    use timefly_core::region::grid::RegionSpec;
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
            spray: Spray::new(DVec3::ZERO, 2000., SITES[0].period_s),
            wind: Vec3::X,
            pool: Entity::PLACEHOLDER,
        };
        world.init_resource::<Messages<crate::audio::SoundAt>>();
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
        // Each eruption the fly is near for is heard once as it starts.
        let heard = world.resource::<Messages<crate::audio::SoundAt>>().len();
        assert!((1..=2).contains(&heard), "{heard}");
    }
}
