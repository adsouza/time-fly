//! Short lava fountains and lake spatter for the dated vents in the current region.
use super::*;
use bevy::mesh::Indices;

const G: f32 = 9.81;

pub(super) struct Fountain {
    pub(super) spray: Spray,
    pub(super) burst: Burst,
}

pub(super) struct Burst {
    height: f32,
    spread: f32,
    duration: f32,
    count: usize,
    wind: Vec3,
    phase: f32,
}

impl Burst {
    /// Whether these are a lava lake's low splashes rather than a fountain's.
    pub(super) fn splashes(&self) -> bool {
        self.height < 60.
    }
}

impl Fountain {
    pub(super) fn new(
        vent: &ActiveVent,
        vents: &[ActiveVent],
        point: DVec3,
        wind: Vec2,
    ) -> Option<Self> {
        let lake = vent.kind == ActivityKind::LavaLake;
        if !vent.emits_lava() {
            return None;
        }
        // One source when a lake also has a plume, even if the plume budget is full.
        if !lake
            && vents.iter().any(|v| {
                v.kind == ActivityKind::LavaLake
                    && v.id == vent.id
                    && v.x == vent.x
                    && v.z == vent.z
            })
        {
            return None;
        }
        // A lake throws low splashes. Ash-bearing vents eject fewer, more
        // widely scattered fragments than the dense incandescent columns.
        let (height, spread, duration, count) = if lake {
            (18. + 0.38 * vent.radius, 0.55, 3.8, 230)
        } else if vent.ash {
            (125. + 1.8 * vent.radius, 0.48, 5.5, 440)
        } else {
            (165. + 2. * vent.radius, 0.32, 7.5, 880)
        };
        let seed = vent
            .id
            .bytes()
            .fold(0_u32, |n, c| n.wrapping_mul(31).wrapping_add(u32::from(c)));
        let phase = (seed % 1000) as f32 * 0.001;
        let period = duration + 2. * (2. * height / G).sqrt() + 3. + phase * 4.;
        let mut spray = Spray::new(point, if lake { 2500. } else { 5000. }, period);
        // A lake's spatter is part of the lake.
        spray.shows =
            (!lake).then(|| Spottable::new(Find::phenomenon(Phenomenon::LavaFountain), height));
        Some(Self {
            spray,
            burst: Burst {
                height,
                spread,
                duration,
                count,
                phase,
                wind: Vec3::new(wind.x, 0., wind.y),
            },
        })
    }
}

struct Drop {
    point: Vec3,
    velocity: Vec3,
    heat: f32,
    radius: f32,
}

impl Burst {
    // Each fragment keeps the speed of the pressure pulse that launched it.
    // Evaluate its entire trajectory analytically, even across a long frame.
    fn drop_at(&self, i: usize, t: f32) -> Option<Drop> {
        let n = i as f32;
        let launch = self.duration * n / self.count as f32;
        let age = t - launch;
        if age < 0. {
            return None;
        }
        let (s, c) = (n * 2.399963 + self.phase * std::f32::consts::TAU).sin_cos();
        let scatter = (n * 0.7548777 + self.phase).fract();
        let size = (n * 0.5698403).fract();
        let pulse = 0.87 + 0.13 * (launch * 4.6 + self.phase * 9.).sin();
        let pressure = (launch / 0.55).min(1.).min((self.duration - launch) / 1.25);
        let speed = (2. * G * self.height).sqrt() * pulse * pressure;
        let rise = speed * (1. - 0.62 * scatter * scatter);
        let y = age * (rise - 0.5 * G * age);
        if y <= 0. {
            return None;
        }
        let radial = Vec3::new(c, 0., s);
        let drift = radial * (speed * self.spread * scatter.powi(3));
        let scale = (self.height / 240.).sqrt();
        let point = radial * (scale * (2. + 6. * size))
            + drift * age
            + self.wind * (age * age * 0.19)
            + Vec3::Y * y;
        Some(Drop {
            point,
            velocity: drift + self.wind * (age * 0.38) + Vec3::Y * (rise - G * age),
            heat: (1. - age / ((2. * self.height / G).sqrt() * (1.45 + size))).clamp(0., 1.),
            radius: scale * (0.51 + 2.85 * size.powi(3)),
        })
    }

    pub(super) fn mesh(&self, t: f32, camera: Quat, fade: f32) -> Option<Mesh> {
        if t > self.duration + 2. * (2. * self.height / G).sqrt() {
            return None;
        }
        let mut positions = Vec::with_capacity(17 * self.count);
        let mut colors = Vec::with_capacity(17 * self.count);
        let mut indices = Vec::with_capacity(72 * self.count);
        let forward = camera * Vec3::NEG_Z;
        for i in 0..self.count {
            let Some(drop) = self.drop_at(i, t) else {
                continue;
            };
            // Project the motion onto the image plane. Form a hot centre, red
            // shell and translucent fringe, tapering behind the moving clast.
            let along = drop.velocity.reject_from_normalized(forward);
            let up = along.try_normalize().unwrap_or(camera * Vec3::Y);
            let side = up.cross(forward) * drop.radius;
            let head = up * drop.radius;
            let tail = -head - along * (0.09 + 0.14 * drop.heat);
            let heat = drop.heat;
            let core = [
                0.35 + 11. * heat,
                0.012 + 2.5 * heat.powi(3),
                0.12 * heat.powi(5),
                fade,
            ];
            let shell = [0.08 + 2.6 * heat, 0.135 * heat.powi(2), 0.002, fade * 0.74];
            let base = positions.len() as u32;
            positions.push(drop.point.to_array());
            colors.push(core);
            let rim = [
                head,
                (head + side) * 0.71,
                side,
                side * 0.58 + tail * 0.54,
                tail,
                tail * 0.54 - side * 0.58,
                -side,
                (head - side) * 0.71,
            ];
            for (k, delta) in rim.into_iter().enumerate() {
                positions.push((drop.point + delta).to_array());
                colors.push(shell);
                positions.push((drop.point + delta * 2.1).to_array());
                colors.push([shell[0], 0.04, 0., 0.]);
                let a = base + 1 + 2 * k as u32;
                let b = base + 1 + 2 * ((k as u32 + 1) % 8);
                indices.extend([base, a, b, a, a + 1, b, b, a + 1, b + 1]);
            }
        }
        if positions.is_empty() {
            return None;
        }
        let normals = vec![[0., 1., 0.]; positions.len()];
        Some(
            Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::default(),
            )
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
            .with_inserted_indices(Indices::U32(indices)),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::{
        deep_time::YearsBp,
        geo::{geo_to_render, latlon_to_geo},
        region::grid::RegionSpec,
    };

    fn fountains(id: &str, lat: f64, lon: f64, year: i32) -> Vec<Fountain> {
        let spec = RegionSpec::new(
            geo_to_render(latlon_to_geo(lat, lon)),
            YearsBp::of_year(year),
            7,
        );
        let vents = activity(spec);
        drawn(&vents)
            .into_iter()
            .map(|i| &vents[i])
            .filter(|vent| vent.id == id)
            .filter_map(|v| Fountain::new(v, &vents, DVec3::ZERO, Vec2::X))
            .collect()
    }

    #[test]
    fn only_dated_magmatic_vents_emit_once_per_location() {
        let stromboli = |year| fountains("stromboli", 38.789, 15.213, year).len();
        assert_eq!(stromboli(26), 0);
        assert_eq!(stromboli(1026), 1);
        assert_eq!(stromboli(2026), 1);
        let kilauea = |year| fountains("kilauea", 19.408, -155.283, year).len();
        assert_eq!(kilauea(1929), 0);
        assert_eq!(kilauea(1991), 1);
        // Concurrent rift and summit activity. The summit lake shares its plume's vent.
        assert_eq!(kilauea(2013), 2);
        assert_eq!(kilauea(2026), 1);
        assert_eq!(fountains("erebus", -77.53, 167.17, 2026).len(), 1);
        assert!(fountains("erebus", -77.53, 167.17, 1929).is_empty());
        assert!(fountains("ijen", -8.058, 114.242, 2026).is_empty());
        assert!(fountains("aso", 32.884, 131.104, 2026).is_empty());
    }

    #[test]
    fn fragments_arc_cool_and_land_before_the_next_burst() {
        for (id, lat, lon) in [
            ("stromboli", 38.789, 15.213),
            ("yasur", -19.532, 169.447),
            ("nyiragongo", -1.52, 29.25),
        ] {
            let f = fountains(id, lat, lon, 2026).pop().unwrap();
            let b = f.burst;
            let i = b.count / 3;
            let launch = b.duration * i as f32 / b.count as f32;
            assert!(b.drop_at(i, launch - 0.01).is_none());
            let rising = b.drop_at(i, launch + 0.1).unwrap();
            let apex = launch + 0.1 + rising.velocity.y / G;
            let top = b.drop_at(i, apex).unwrap();
            let falling = b.drop_at(i, apex + 0.2).unwrap();
            assert!(rising.velocity.y > 0. && falling.velocity.y < 0.);
            assert!(top.point.y > rising.point.y && top.point.y > falling.point.y);
            assert!(top.point.y <= b.height && falling.heat < rising.heat);
            assert!(falling.velocity.x > rising.velocity.x);
            assert!(b.mesh(f.spray.period_s - 1., Quat::IDENTITY, 1.).is_none());
            assert!((0..b.count).all(|i| b.drop_at(i, f.spray.period_s - 1.).is_none()));
        }
    }

    #[test]
    fn approach_starts_a_cycle_and_leaving_resets_it() {
        let mut f = fountains("stromboli", 38.789, 15.213, 1526).pop().unwrap();
        let period = f.spray.period_s;
        let mut world = World::new();
        let mut meshes = Assets::<Mesh>::default();
        let mut materials = Assets::default();
        let mut step = |fly, dt| {
            f.spray.update(
                fly,
                dt,
                &mut world.commands(),
                &mut meshes,
                &mut materials,
                |t, fade| f.burst.mesh(t, Quat::IDENTITY, fade),
            );
            world.flush();
            let mut draws = world.query::<(Entity, &Mesh3d)>();
            let mut visible = draws.iter(&world);
            let (id, mesh) = visible.next()?;
            assert!(visible.next().is_none());
            let mesh = meshes.get(&mesh.0).unwrap();
            let Some(bevy::mesh::VertexAttributeValues::Float32x4(colors)) =
                mesh.attribute(Mesh::ATTRIBUTE_COLOR)
            else {
                panic!("missing heat")
            };
            assert!(colors.iter().any(|c| c[0] > 1. && c[0] > c[1]));
            Some((id, mesh.count_vertices()))
        };
        let near = Some(DVec3::Y * 250.);
        assert_eq!(step(Some(DVec3::Y * 5100.), 5.), None);
        let first = step(near, 1.).unwrap();
        let peak = step(near, 4.).unwrap();
        assert_eq!(first.0, peak.0);
        assert!(first.1 < peak.1);
        assert_eq!(step(near, period - 6.), None);
        assert!(step(near, 2.).is_some());
        assert_eq!(step(None, 1.), None);
        assert_eq!(step(near, 1.).unwrap().1, first.1);
        assert_eq!(step(Some(DVec3::Z * 5000.), 1.), None);
    }
}
