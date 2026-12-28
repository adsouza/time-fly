//! Tile pool installation, reuse, visibility and eviction.

use super::*;

impl PlantTiles {
    /// Despawns every tile and pool and cancels every placement.
    pub(super) fn clear(&mut self, commands: &mut Commands) {
        for t in self.tiles.drain().map(|(_, t)| t) {
            commands.entity(t.entity).despawn();
        }
        if let Some(root) = self.free_root.take() {
            commands.entity(root).despawn();
        }
        self.free.clear();
        self.placing.clear();
        self.stepped_ms.clear();
        if let Some(times) = &mut self.tile_ms {
            *times = Default::default();
        }
        self.geysers = Default::default();
        self.grid = None;
        self.placed_count = 0;
        self.cap_warned = [false; 4];
        self.cap_m = [f32::NAN; 4];
        self.drawn = [0; 4];
        self.last_camera = None;
        self.velocity = DVec2::ZERO;
        self.dirty = true;
        self.settled = false;
    }

    /// The camera's smoothed horizontal velocity (m/s), as the placement lead reads it.
    pub fn velocity(&self) -> DVec2 {
        self.velocity
    }

    /// Follows the camera to `camera` after `dt_s` seconds: its horizontal velocity, smoothed
    /// over [`VELOCITY_SMOOTHING_S`], from rest again after a jump ([`JUMP_M`]).
    pub(super) fn track_camera(&mut self, camera: DVec3, dt_s: f64) {
        if let Some(last) = self.last_camera
            && dt_s > 0.0
        {
            let moved = DVec2::new(camera.x - last.x, camera.z - last.z);
            if moved.length() > JUMP_M || !moved.is_finite() {
                self.velocity = DVec2::ZERO;
            } else {
                let k = 1.0 - (-dt_s / VELOCITY_SMOOTHING_S).exp();
                self.velocity += (moved / dt_s - self.velocity) * k;
            }
        }
        self.last_camera = Some(camera);
    }

    /// The hidden entity free pools wait under.
    fn free_root(&mut self, commands: &mut Commands) -> Entity {
        *self.free_root.get_or_insert_with(|| {
            commands
                .spawn((
                    Name::new("Free plant pools"),
                    Transform::IDENTITY,
                    Visibility::Hidden,
                ))
                .id()
        })
    }

    /// A placed tile's entity and pools: one per (kind, LOD, material) its plants need.
    #[expect(
        clippy::too_many_arguments,
        reason = "tile placement context and LOD scale"
    )]
    pub(in crate::plants) fn install(
        &mut self,
        commands: &mut Commands,
        assets: &PlantAssets,
        settings: &PlantSettings,
        key: TileKey,
        mut plants: Vec<Plant>,
        camera: DVec3,
        lod_scale: f32,
    ) {
        // Filter before building either draw pools or the collision source.
        // A task can finish during a move into a still-loading rail tile.
        if key.class != SizeClass::Boulder {
            let Some(field) = &self.rail_clearance else {
                return;
            };
            plants.retain(|p| field.allows(p.local_m, p.height_m));
        }
        if !self.geysers.is_empty() {
            plants.retain_mut(|p| self.geysers.fit_plant(p));
        }
        let rect = key.rect();
        let key_class = key.class;
        let anchor = DVec3::new(rect.min_m[0], 0.0, rect.min_m[1]);
        let start = thin_start_m(settings.tier, key.class);
        let cap_m = match self.cap_m[key.class as usize] {
            c if c.is_nan() => NO_CAP_M,
            c => c,
        };
        let near_m = {
            let nearest = DVec2::new(
                camera.x.clamp(rect.min_m[0], rect.min_m[0] + rect.size_m),
                camera.z.clamp(rect.min_m[1], rect.min_m[1] + rect.size_m),
            );
            nearest.distance(DVec2::new(camera.x, camera.z)) as f32
        };
        let entity = commands
            .spawn((
                Name::new("Plant tile"),
                Transform::IDENTITY,
                Visibility::Hidden,
            ))
            .id();
        // Every plant's reach, farthest first: thinning drops them from the end.
        let reach_of = |p: &Plant| plant_reach_m(key.class, p, start);
        let mut reach: Vec<(f32, DVec2, u32)> = plants
            .iter()
            .map(|p| {
                let at = DVec2::new(p.local_m.x, p.local_m.z);
                (reach_of(p), at, p.seed)
            })
            .collect();
        reach.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.2.cmp(&b.2)));
        let mut by_kind: BTreeMap<u8, Vec<&Plant>> = BTreeMap::new();
        for p in &plants {
            by_kind.entry(p.kind as u8).or_default().push(p);
        }
        let mut pools = Vec::new();
        for (kind, group) in &by_kind {
            let kind = PlantKind::ALL[usize::from(*kind)];
            let mut drawn: Vec<(f32, ScatterInstance)> = group
                .iter()
                .map(|p| {
                    let i = ScatterInstance {
                        translation: (p.local_m - anchor).as_vec3(),
                        scale: p.height_m,
                        yaw: p.yaw,
                        tag: plant_tag(p.biome, p.era, p.seed),
                    };
                    (reach_of(p), i)
                })
                .collect();
            drawn.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.tag.cmp(&b.1.tag)));
            let site = PoolSite {
                tile: entity,
                anchor,
                camera: (camera - anchor).as_vec3(),
                cap_m,
                near_m,
                sudden: SUDDEN_LODS,
            };
            if kind == PlantKind::Boulder {
                for lod in [PlantLod::Full, PlantLod::Low] {
                    let key = PoolKey {
                        kind,
                        lod,
                        surface: PlantSurface::Solid,
                    };
                    let range = plant_range_scaled(settings.tier, key_class, lod, lod_scale);
                    let meshes = assets.boulder_meshes(lod).to_vec();
                    let material = assets.boulder_material.clone();
                    pools.push(self.spawn_or_reuse_pool(
                        commands,
                        &site,
                        key,
                        drawn.clone(),
                        range,
                        move || ScatterPool::new(meshes, material, range),
                    ));
                }
                continue;
            }
            for &lod in plant_lods(kind) {
                for surface in [PlantSurface::Solid, PlantSurface::Foliage] {
                    let pool_key = PoolKey { kind, lod, surface };
                    let Some(v) = assets.meshes.get(&pool_key) else {
                        continue;
                    };
                    let shown: Vec<(f32, ScatterInstance)> = drawn
                        .iter()
                        .filter(|(_, i)| v.present[i.shape(PLANT_VARIANTS)])
                        .copied()
                        .collect();
                    if shown.is_empty() {
                        continue;
                    }
                    let range = plant_range_scaled(settings.tier, key_class, lod, lod_scale);
                    if settings.crowds {
                        let pool =
                            PlacedPool::placed::<PlantMaterial>(&site, pool_key, shown, range);
                        pools.push(pool);
                        continue;
                    }
                    let meshes = v.handles.clone();
                    let material = assets.material(key_class, surface).clone();
                    pools.push(self.spawn_or_reuse_pool(
                        commands,
                        &site,
                        pool_key,
                        shown,
                        range,
                        move || ScatterPool::new(meshes, material, range),
                    ));
                }
            }
        }
        let order = self.placed_count;
        self.placed_count += 1;
        let y_bounds = super::plant_y_bounds(&plants);
        self.tiles.insert(
            key,
            PlacedTile {
                key,
                plants: plants.into(),
                streets: Default::default(),
                entity,
                pools,
                reach,
                y_bounds,
                refreshed_at: camera,
                refreshed_cap_m: cap_m,
                refreshed_lod_scale: lod_scale,
                last_needed: self.frame,
                shown: false,
                distance_m: f64::MAX,
                priority_m: f64::MAX,
                order,
            },
        );
        self.dirty = true;
    }

    /// One pool of a placed tile (the plants' and the boulders' alike): its instances `drawn`
    /// (reach and instance, in thinning order) and the dithered `range` of its LOD, its set
    /// refreshed for `site`'s camera, drawn by an evicted pool of the same key and material
    /// type from the free list, or else by a new one from `new_pool` (grown
    /// [`PLANT_POOL_CHUNK`] slots at a time, sparse updates), under the tile at its anchor.
    fn spawn_or_reuse_pool<M: Material>(
        &mut self,
        commands: &mut Commands,
        site: &PoolSite,
        key: PoolKey,
        drawn: Vec<(f32, ScatterInstance)>,
        range: ScatterRange,
        new_pool: impl FnOnce() -> ScatterPool<M>,
    ) -> PlacedPool {
        let mut placed = PlacedPool::placed::<M>(site, key, drawn, range);
        let set = ScatterSet {
            kind: pool_scatter_kind(&key),
            instances: placed.set.clone(),
        };
        let at = ScatterAnchor {
            local_m: site.anchor,
        };
        placed.entity = match self
            .free
            .get_mut(&(key, placed.material))
            .and_then(Vec::pop)
        {
            Some(e) => {
                commands.entity(e).insert((set, at, ChildOf(site.tile)));
                e
            }
            None => commands
                .spawn((
                    Name::new(if key.kind == PlantKind::Boulder {
                        "Boulder pool"
                    } else {
                        "Plant pool"
                    }),
                    set,
                    at,
                    new_pool()
                        .with_chunk(PLANT_POOL_CHUNK)
                        .with_sparse_updates()
                        .with_ranges(!site.sudden),
                    PlantPoolLod {
                        class: key.kind.class(),
                        lod: key.lod,
                        max_end_m: None,
                    },
                    ChildOf(site.tile),
                ))
                .id(),
        };
        placed
    }

    /// Apply visibility and cap decisions before refreshing any pool sets.
    #[expect(
        clippy::too_many_arguments,
        reason = "display plan and its Bevy resources"
    )]
    pub(super) fn apply_display(
        &mut self,
        plan: &plan::PlantPlan,
        commands: &mut Commands,
        assets: &PlantAssets,
        settings: &PlantSettings,
        (materials, scatter_materials): (&mut Assets<PlantMaterial>, &mut Assets<ScatterMaterial>),
        camera3: DVec3,
        lod_scale: f32,
    ) {
        for &(key, show) in &plan.visibility {
            let t = self.tiles.get_mut(&key).expect("planned from placed tiles");
            t.shown = show;
            self.dirty = true;
            commands.entity(t.entity).insert(if show {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        }
        for class in STREAMED_CLASSES {
            let c = class as usize;
            let current = self.cap_m[c];
            let next = plan.caps[c].distance;
            if next.to_bits() != current.to_bits() {
                self.cap_m[c] = next;
                if class == SizeClass::Boulder {
                    if let Some(mut m) = scatter_materials.get_mut(&assets.boulder_material) {
                        m.extension.look.field.y = next;
                    }
                } else {
                    for surface in [PlantSurface::Solid, PlantSurface::Foliage] {
                        for material in assets.materials_of(class, surface) {
                            if let Some(mut m) = materials.get_mut(material) {
                                m.extension.look.thin.z = next;
                            }
                        }
                    }
                }
            }
            if let Some(desired) = plan.caps[c].warn_at {
                let cap = settings.caps[c];
                self.cap_warned[c] = true;
                self.cap_warnings += 1;
                warn!(
                    ?class,
                    cap,
                    from_m = format!("{desired:.0}"),
                    "plant cap reached; the farthest instances fade out"
                );
            }
            self.drawn[c] = plan.caps[c].drawn;
        }
        for &(key, near) in &plan.refresh {
            let t = self.tiles.get_mut(&key).expect("planned from placed tiles");
            let cap = self.cap_m[t.key.class as usize];
            let r = t.key.rect();
            let anchor = DVec3::new(r.min_m[0], 0.0, r.min_m[1]);
            let at = (camera3 - anchor).as_vec3();
            for pool in &mut t.pools {
                if t.refreshed_lod_scale != lod_scale {
                    let range =
                        plant_range_scaled(settings.tier, t.key.class, pool.key.lod, lod_scale);
                    pool.lod_m = lod_bounds_m(range, SUDDEN_LODS);
                    pool.fade_m = fade_bands_m(range);
                }
                if pool.refresh(at, cap, near) && !pool.crowd() {
                    commands.entity(pool.entity).insert(ScatterSet {
                        kind: pool_scatter_kind(&pool.key),
                        instances: pool.set.clone(),
                    });
                }
            }
            t.refreshed_at = camera3;
            t.refreshed_cap_m = cap;
            t.refreshed_lod_scale = lod_scale;
        }
    }

    /// Return the evicted tiles' pools to the free list.
    pub(in crate::plants) fn evict(&mut self, commands: &mut Commands, keys: &[TileKey]) {
        for k in keys {
            let t = self.tiles.remove(k).expect("planned from placed tiles");
            let root = self.free_root(commands);
            for pool in t.pools.into_iter().filter(|p| !p.crowd()) {
                commands.entity(pool.entity).insert(ChildOf(root));
                self.free
                    .entry((pool.key, pool.material))
                    .or_default()
                    .push(pool.entity);
            }
            commands.entity(t.entity).despawn();
            self.dirty = true;
        }
    }
}
