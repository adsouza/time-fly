//! Decide the frame from the finished placements, before applying any visibility,
//! cache or scheduling changes. No task, pool, material or clock is mutated here.
use super::*;
use std::collections::HashSet;

pub(super) struct PlantPlan {
    pub visibility: Vec<(TileKey, bool)>,
    pub caps: [ClassCap; 4],
    pub refresh: Vec<(TileKey, f32)>,
    pub evict: Vec<TileKey>,
    pub placements: Placements,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct ClassCap {
    pub distance: f32,
    pub drawn: usize,
    pub warn_at: Option<f32>,
}

/// The cap-plus-first nearest instance sets the exclusion distance. Apply symmetric
/// 2 m hysteresis on both grow and shrink during steady flight (shrinking immediately
/// when transitioning from uncapped to capped, or when newly shown tiles arrive for
/// the class so parallel tile streaming never leaves more than `limit` instances drawn).
fn class_cap(
    d: &mut [f32],
    limit: usize,
    current: f32,
    warned: bool,
    newly_shown: bool,
) -> ClassCap {
    let desired = if d.len() > limit {
        *d.select_nth_unstable_by(limit, f32::total_cmp).1
    } else {
        NO_CAP_M
    };
    let distance = if current.is_nan()
        || (current == NO_CAP_M && desired < NO_CAP_M)
        || (newly_shown && desired < current)
        || (desired - current).abs() > 2.0
    {
        desired
    } else {
        current
    };
    ClassCap {
        distance,
        drawn: d.iter().filter(|&&x| x < distance).count(),
        warn_at: (desired < NO_CAP_M && !warned).then_some(desired),
    }
}

fn nearest(key: TileKey, camera: DVec2) -> f32 {
    let r = key.rect();
    let min = DVec2::from(r.min_m);
    camera
        .clamp(min, min + DVec2::splat(r.size_m))
        .distance(camera) as f32
}

impl PlantTiles {
    pub(super) fn plan(
        &mut self,
        settings: &PlantSettings,
        camera: DVec3,
        lod_scale: f32,
        needed: &[NeededTile],
        needed_per_class: &[usize; 4],
    ) -> PlantPlan {
        let mut visibility = Vec::new();
        for v in &mut self.plan_scratch.distances {
            v.clear();
        }
        for v in &mut self.plan_scratch.by_class {
            v.clear();
        }
        let mut newly_shown = [false; 4];
        let cam_xz = camera.xz();
        for tile in self.tiles.values() {
            let c = tile.key.class as usize;
            self.plan_scratch.by_class[c].push(tile.key);
            let show = tile.last_needed == self.frame;
            if show != tile.shown {
                visibility.push((tile.key, show));
                if show {
                    newly_shown[c] = true;
                }
            }
            if !show {
                continue;
            }
            let near = nearest(tile.key, cam_xz);
            let end = class_end_m(settings.tier, tile.key.class);
            for &(reach, at, _) in tile.reach.iter().take_while(|r| r.0 > near) {
                let limit = reach.min(end);
                let d2 = at.distance_squared(cam_xz);
                if d2 < f64::from(limit) * f64::from(limit) {
                    self.plan_scratch.distances[c].push(d2.sqrt() as f32);
                }
            }
        }
        let caps = std::array::from_fn(|c| {
            class_cap(
                &mut self.plan_scratch.distances[c],
                settings.caps[c],
                self.cap_m[c],
                self.cap_warned[c],
                newly_shown[c],
            )
        });
        let refresh = self.refresh_plan(camera, lod_scale, &caps);
        let mut evict = Vec::new();
        for (c, keys) in self.plan_scratch.by_class.iter_mut().enumerate() {
            let keep = CACHE_FACTOR * needed_per_class[c];
            if keys.len() > keep {
                keys.sort_by(|a, b| {
                    let (ta, tb) = (&self.tiles[a], &self.tiles[b]);
                    ta.last_needed
                        .cmp(&tb.last_needed)
                        .then(tb.distance_m.total_cmp(&ta.distance_m))
                });
                evict.extend_from_slice(&keys[..keys.len() - keep]);
            }
        }
        let placements = placements(
            needed,
            &caps.map(|cap| cap.distance),
            self.rail_clearance.is_some(),
            |key| self.tiles.contains_key(key),
            &self.placing,
            &evict,
        );
        PlantPlan {
            visibility,
            caps,
            refresh,
            evict,
            placements,
        }
    }

    /// Forced updates always run first. Then spend the remaining work on
    /// tiles whose camera moved farthest since the previous refresh.
    fn refresh_plan(
        &self,
        camera: DVec3,
        lod_scale: f32,
        caps: &[ClassCap; 4],
    ) -> Vec<(TileKey, f32)> {
        let mut due: Vec<_> = self
            .tiles
            .values()
            .filter(|t| t.last_needed == self.frame)
            .filter_map(|t| {
                let moved = t.refreshed_at.distance(camera);
                let cap = caps[t.key.class as usize].distance;
                let forced = moved > REFRESH_DEADLINE_M
                    || (cap - t.refreshed_cap_m).abs() > CAP_REFRESH_M
                    || t.refreshed_lod_scale != lod_scale;
                (forced || moved > REFRESH_M).then_some((t, moved, forced))
            })
            .collect();
        due.sort_by(|a, b| b.2.cmp(&a.2).then(b.1.total_cmp(&a.1)));
        let mut work = 0;
        let mut refresh = Vec::new();
        for (tile, _, forced) in due {
            if !forced && work >= REFRESH_WORK {
                break;
            }
            let near = nearest(tile.key, camera.xz());
            for pool in &tile.pools {
                work += pool.reach.partition_point(|&r| r + SET_SLACK_M > near);
            }
            refresh.push((tile.key, near));
        }
        refresh
    }
}

pub(super) struct Placements {
    pub cancel: Vec<TileKey>,
    candidates: Vec<TileKey>,
    covered: bool,
    active: usize,
}

/// Keep even the tiles waiting for railway or settlement data in the coverage
/// check. They cannot start yet, and the region cannot be declared settled.
fn placements<P>(
    needed: &[NeededTile],
    caps: &[f32; 4],
    rails_ready: bool,
    placed: impl Fn(&TileKey) -> bool,
    placing: &HashMap<TileKey, P>,
    evict: &[TileKey],
) -> Placements {
    let mut wanted = HashSet::with_capacity(needed.len());
    let mut covered = true;
    let mut candidates = Vec::new();
    for tile in needed.iter().filter(|t| within_cap(t, caps)) {
        let key = tile.key;
        wanted.insert(key);
        if placed(&key) {
            continue;
        }
        covered = false;
        if plant_candidate(key.class, placing.contains_key(&key), rails_ready) {
            candidates.push(key);
        }
    }
    let cancel: Vec<_> = placing
        .keys()
        .filter(|k| !wanted.contains(k))
        .copied()
        .collect();
    Placements {
        active: placing.len() - cancel.len(),
        cancel,
        candidates,
        covered: covered && !evict.iter().any(|key| wanted.contains(key)),
    }
}

impl Placements {
    /// The shell only needs to query the pool entities once placement is complete.
    pub(super) fn settled(&self, pools_settled: impl FnOnce() -> bool) -> bool {
        self.covered && self.active == 0 && pools_settled()
    }

    /// Pull one reservation at a time. The next budget sample must include
    /// the lookup and all work done to start previous placers this frame.
    pub(super) fn starts<R>(
        &self,
        reserve: impl Fn(TileKey) -> Option<R>,
        spent: impl Fn() -> bool,
    ) -> impl Iterator<Item = (TileKey, R)> {
        self.candidates
            .iter()
            .copied()
            .filter_map(move |key| Some((key, reserve(key)?)))
            .take(MAX_TILES_IN_FLIGHT.saturating_sub(self.active))
            .enumerate()
            .take_while(move |(n, _)| plant_admission(self.active + n, spent()))
            .map(|(_, start)| start)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree(ix: i64) -> TileKey {
        TileKey {
            class: SizeClass::Tree,
            ix,
            iz: 0,
        }
    }

    fn need(ix: i64) -> NeededTile {
        NeededTile {
            key: tree(ix),
            near_m: ix as f64,
            distance_m: ix as f64,
            priority_m: ix as f64,
        }
    }

    #[test]
    fn streaming_plant_plan_cancels_outside_cap_and_reserves_in_order() {
        let needed = [need(0), need(1), need(2), need(3), need(4), need(5)];
        let placing = HashMap::from([(tree(1), ()), (tree(5), ())]);
        let plan = placements(&needed, &[5.; 4], true, |k| *k == tree(0), &placing, &[]);
        assert_eq!(plan.cancel, [tree(5)]);
        assert_eq!(plan.candidates, [tree(2), tree(3), tree(4)]);
        assert!(!plan.covered);
        let starts = plan.starts(|k| (k != tree(2)).then_some(k.ix), || false);
        assert_eq!(starts.collect::<Vec<_>>(), [(tree(3), 3), (tree(4), 4)]);
        assert_eq!(plan.starts(Some, || true).count(), 0);
        let empty = HashMap::<TileKey, ()>::new();
        let stalled = placements(&needed, &[5.; 4], false, |_| false, &empty, &[]);
        assert!(stalled.candidates.is_empty() && !stalled.covered);
        let first = placements(&needed, &[5.; 4], true, |_| false, &empty, &[]);
        assert_eq!(
            first.starts(Some, || true).collect::<Vec<_>>(),
            [(tree(0), tree(0))]
        );
        let complete = placements(&needed, &[5.; 4], true, |k| k.ix < 5, &empty, &[]);
        assert!(complete.settled(|| true) && complete.candidates.is_empty());
        assert!(!complete.settled(|| false));
        let evicted = placements(&needed, &[5.; 4], true, |_| true, &empty, &[tree(1)]);
        assert!(!evicted.settled(|| panic!("pool checks should wait for placement")));
    }

    #[test]
    fn streaming_plant_plan_uses_new_visibility_for_caps_refresh_and_eviction() {
        let mut tiles = PlantTiles {
            frame: 2,
            ..Default::default()
        };
        for ix in 0..3 {
            let key = tree(ix);
            tiles.tiles.insert(
                key,
                PlacedTile {
                    key,
                    entity: Entity::PLACEHOLDER,
                    plants: Arc::from([]),
                    streets: Default::default(),
                    pools: vec![],
                    reach: vec![(100., DVec2::X, 1), (100., DVec2::X * 4., 2)],
                    y_bounds: [0.0, 0.0],
                    refreshed_at: DVec3::ZERO,
                    refreshed_cap_m: NO_CAP_M,
                    refreshed_lod_scale: 1.,
                    last_needed: if ix == 0 { 2 } else { 1 },
                    shown: ix == 1,
                    distance_m: ix as f64,
                    priority_m: 0.,
                    order: 0,
                },
            );
        }
        let settings = PlantSettings {
            caps: [1; 4],
            ..Default::default()
        };
        let mut counts = [0; 4];
        counts[SizeClass::Tree as usize] = 1;
        let plan = tiles.plan(&settings, DVec3::ZERO, 1., &[need(0)], &counts);
        assert!(plan.visibility.contains(&(tree(0), true)));
        assert!(plan.visibility.contains(&(tree(1), false)));
        assert_eq!(plan.evict, [tree(2)]);
        assert_eq!(plan.refresh, [(tree(0), 0.)]);
        let cap = plan.caps[SizeClass::Tree as usize];
        assert_eq!((cap.distance, cap.drawn, cap.warn_at), (4., 1, Some(4.)));
        assert_eq!(
            class_cap(&mut [1., 6.], 1, cap.distance, true, false).distance,
            4.
        );
        assert_eq!(
            class_cap(&mut [1., 7.], 1, cap.distance, true, false).distance,
            7.
        );
        // Symmetric 2 m shrink hysteresis during steady flight, but immediate shrink
        // when transitioning from NO_CAP_M or when newly shown tiles arrive.
        assert_eq!(class_cap(&mut [1., 2.5], 1, 4., true, false).distance, 4.);
        assert_eq!(class_cap(&mut [1., 2.5], 1, 4., true, true).distance, 2.5);
        assert_eq!(class_cap(&mut [1., 1.5], 1, 4., true, false).distance, 1.5);
        assert_eq!(
            class_cap(&mut [1., 50.], 1, NO_CAP_M, false, false).distance,
            50.
        );
        assert!(!tiles.tiles[&tree(0)].shown);
    }
}
