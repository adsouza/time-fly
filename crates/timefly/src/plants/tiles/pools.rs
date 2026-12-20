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
    pub(super) fn install(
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
        self.tiles.insert(
            key,
            PlacedTile {
                key,
                plants: plants.into(),
                entity,
                pools,
                reach,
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
        let (reach, instances): (Vec<f32>, Vec<ScatterInstance>) = drawn.into_iter().unzip();
        let bevy_range = range.visibility_range();
        let material = TypeId::of::<M>();
        let mut placed = PlacedPool::new(
            key,
            material,
            instances.into(),
            reach,
            [bevy_range.start_margin.start, bevy_range.end_margin.end],
        );
        placed.refresh(site.camera, site.cap_m, site.near_m);
        let set = ScatterSet {
            kind: pool_scatter_kind(&key),
            instances: placed.set.clone(),
        };
        let at = ScatterAnchor {
            local_m: site.anchor,
        };
        placed.entity = match self.free.get_mut(&(key, material)).and_then(Vec::pop) {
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
                        .with_sparse_updates(),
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

    /// Shows the tiles needed this frame and hides the rest (cached, or no longer needed).
    pub(super) fn show_needed(&mut self, commands: &mut Commands) {
        for t in self.tiles.values_mut() {
            let show = t.last_needed == self.frame;
            if show != t.shown {
                t.shown = show;
                self.dirty = true;
                commands.entity(t.entity).insert(if show {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                });
            }
        }
    }

    /// Distance thinning and the cap (ruling R9-1). Each shown tile's pools hold the prefix of
    /// their instances that can show from the tile's nearest point ([`PlacedPool::wanted`]).
    /// Each class's drawn instances (fade above 0 at their distance from `camera`, within the
    /// class's end) are counted; where they outnumber the cap, the cap distance is the
    /// cap-plus-first nearest one's, so no more than the cap are nearer, and the class's
    /// materials fade instances out inside it. The materials' value shrinks at once and grows
    /// only by more than 2 m, so a moving camera rarely rewrites them.
    pub(super) fn thin_and_cap(
        &mut self,
        commands: &mut Commands,
        assets: &PlantAssets,
        settings: &PlantSettings,
        (materials, scatter_materials): (&mut Assets<PlantMaterial>, &mut Assets<ScatterMaterial>),
        camera3: DVec3,
        lod_scale: f32,
    ) {
        let camera = DVec2::new(camera3.x, camera3.z);
        let mut distances: [Vec<f32>; 4] = Default::default();
        for t in self.tiles.values_mut().filter(|t| t.shown) {
            let c = t.key.class as usize;
            let r = t.key.rect();
            let nearest = DVec2::new(
                camera.x.clamp(r.min_m[0], r.min_m[0] + r.size_m),
                camera.y.clamp(r.min_m[1], r.min_m[1] + r.size_m),
            );
            let near = nearest.distance(camera) as f32;
            let end = class_end_m(settings.tier, t.key.class);
            for &(reach, at, _) in t.reach.iter().take_while(|r| r.0 > near) {
                let d = at.distance(camera) as f32;
                if d < reach.min(end) {
                    distances[c].push(d);
                }
            }
        }
        for class in STREAMED_CLASSES {
            let c = class as usize;
            let cap = settings.caps[c];
            let d = &mut distances[c];
            let desired = if d.len() > cap {
                *d.select_nth_unstable_by(cap, f32::total_cmp).1
            } else {
                NO_CAP_M
            };
            let current = self.cap_m[c];
            let next = if current.is_nan() || desired < current || desired > current + 2.0 {
                desired
            } else {
                current
            };
            if next.to_bits() != current.to_bits() {
                self.cap_m[c] = next;
                if class == SizeClass::Boulder {
                    if let Some(mut m) = scatter_materials.get_mut(&assets.boulder_material) {
                        m.extension.look.field.y = next;
                    }
                } else {
                    for surface in [PlantSurface::Solid, PlantSurface::Foliage] {
                        if let Some(mut m) = materials.get_mut(assets.material(class, surface)) {
                            m.extension.look.thin.z = next;
                        }
                    }
                }
            }
            if desired < NO_CAP_M && !self.cap_warned[c] {
                self.cap_warned[c] = true;
                self.cap_warnings += 1;
                warn!(
                    ?class,
                    cap,
                    from_m = format!("{desired:.0}"),
                    "plant cap reached; the farthest instances fade out"
                );
            }
            self.drawn[c] = d.iter().filter(|&&x| x < self.cap_m[c]).count();
        }
        // The sets, under the cap now in the materials: refreshed where the cap distance has
        // changed or the camera has moved past the deadline since the tile's last refresh, then
        // the farthest moved past [`REFRESH_M`] while the frame's work lasts.
        let mut due: Vec<(TileKey, f64, bool)> = self
            .tiles
            .values()
            .filter(|t| t.shown)
            .filter_map(|t| {
                let moved = t.refreshed_at.distance(camera3);
                let cap = self.cap_m[t.key.class as usize];
                let forced = moved > REFRESH_DEADLINE_M
                    || (cap - t.refreshed_cap_m).abs() > CAP_REFRESH_M
                    || t.refreshed_lod_scale != lod_scale;
                (forced || moved > REFRESH_M).then_some((t.key, moved, forced))
            })
            .collect();
        due.sort_by(|a, b| b.2.cmp(&a.2).then(b.1.total_cmp(&a.1)));
        let mut work = 0usize;
        for (key, _, forced) in due {
            if !forced && work >= REFRESH_WORK {
                break;
            }
            let Some(t) = self.tiles.get_mut(&key) else {
                continue;
            };
            let cap = self.cap_m[t.key.class as usize];
            let r = t.key.rect();
            let anchor = DVec3::new(r.min_m[0], 0.0, r.min_m[1]);
            let nearest = DVec2::new(
                camera.x.clamp(r.min_m[0], r.min_m[0] + r.size_m),
                camera.y.clamp(r.min_m[1], r.min_m[1] + r.size_m),
            );
            let near = nearest.distance(camera) as f32;
            let at = (camera3 - anchor).as_vec3();
            for pool in &mut t.pools {
                if t.refreshed_lod_scale != lod_scale {
                    let bevy_range =
                        plant_range_scaled(settings.tier, t.key.class, pool.key.lod, lod_scale)
                            .visibility_range();
                    pool.lod_m = [bevy_range.start_margin.start, bevy_range.end_margin.end];
                }
                work += pool.reach.partition_point(|&r| r + SET_SLACK_M > near);
                if pool.refresh(at, cap, near) {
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

    /// Keeps each class's placed tiles within [`CACHE_FACTOR`] × its needed set: the tiles least
    /// recently needed go first (the farthest of them first), their pools to the free list.
    pub(super) fn evict(&mut self, commands: &mut Commands, needed_per_class: &[usize; 4]) {
        let mut by_class: [Vec<TileKey>; 4] = Default::default();
        for t in self.tiles.values() {
            by_class[t.key.class as usize].push(t.key);
        }
        for (c, keys) in by_class.iter_mut().enumerate() {
            let keep = CACHE_FACTOR * needed_per_class[c];
            if keys.len() <= keep {
                continue;
            }
            keys.sort_by(|a, b| {
                let (ta, tb) = (&self.tiles[a], &self.tiles[b]);
                ta.last_needed
                    .cmp(&tb.last_needed)
                    .then(tb.distance_m.total_cmp(&ta.distance_m))
            });
            let excess = keys.len() - keep;
            for k in keys.iter().take(excess) {
                let Some(t) = self.tiles.remove(k) else {
                    continue;
                };
                let root = self.free_root(commands);
                for pool in t.pools {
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
}
