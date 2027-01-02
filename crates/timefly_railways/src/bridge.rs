//! Procedural through trusses. Heights follow the water actually drawn in the
//! region. A shore approach can cross several short source edges.
use super::prelude::*;
use super::*;
use std::collections::VecDeque;
use timefly_core::terrain::blended_water;

const CLEARANCE: f32 = 8.;
const APPROACH: f32 = 160.;
const PANEL: f64 = 10.;
/// A pier goes down this far (m) from its track: to the bed of any river it stands in.
const PIER_M: f32 = 75.;
type Key = (i32, i32);
const SEAM_TOL_M: f64 = 2.;
fn bin(p: DVec2) -> Key {
    (
        (p.x / SEAM_TOL_M).floor() as i32,
        (p.y / SEAM_TOL_M).floor() as i32,
    )
}
pub(super) fn key(p: DVec2) -> Key {
    ((p.x * 100.).round() as i32, (p.y * 100.).round() as i32)
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Level {
    pub(super) water: f32,
    pub(super) distance: f32,
}
impl Level {
    fn advance(self, d: f32) -> Self {
        Self {
            distance: self.distance + d,
            ..self
        }
    }
    fn height(self, clearance: f32) -> f32 {
        self.water + (clearance - self.distance * (CLEARANCE / APPROACH)).max(0.)
    }
}

pub struct Profile {
    pub survey: Option<urban::Survey>,
    pub(super) class: u8,
    pub a: DVec2,
    pub b: DVec2,
    pub(super) samples: Vec<Option<Level>>,
    pub(super) ground: Vec<f32>,
    pub(super) grade: Vec<f32>,
    pub(super) step: f32,
    pub(super) connected_wet_end: bool,
    /// Whether it runs down to a tunnel's mouth, or on inside.
    pub(super) sunk: mouths::Sunk,
    /// For each panel of a sunk edge, whether another sunk track runs close by on its left and
    /// on its right, so that no wall stands between them.
    pub(super) open: Vec<[bool; 2]>,
}
impl Profile {
    /// Dry, level ground from `a` to `b`, in one panel.
    #[cfg(test)]
    pub(super) fn flat(a: DVec2, b: DVec2) -> Self {
        Self {
            survey: None,
            class: 0,
            a,
            b,
            samples: vec![None; 2],
            ground: vec![0.; 2],
            grade: vec![0.; 2],
            step: a.distance(b) as f32,
            connected_wet_end: false,
            sunk: mouths::Sunk::No,
            open: Vec::new(),
        }
    }

    pub fn sample(
        grid: &RegionGrid,
        center: DVec2,
        a: DVec2,
        b: DVec2,
        survey: Option<urban::Survey>,
    ) -> Self {
        let n = (a.distance(b) / PANEL).ceil().max(1.) as usize;
        let mut ground = Vec::with_capacity(n + 1);
        let samples = (0..=n)
            .map(|i| {
                let p = center + a.lerp(b, i as f64 / n as f64);
                let w = blended_water(grid, p.x, p.y);
                ground.push(timefly_core::terrain::blended_height_m(grid, p.x, p.y));
                // Ignore razor-thin standing-water shore edges (< 1.0 m deep) so coastal
                // tracks grazing a coarse shore texel do not spawn an 8 m through-truss
                // slicing at-grade across parallel shoreline highways.
                let standing =
                    f64::from(w.ribbon_m) >= timefly_core::hydrology::params::RIBBON_NONE_M;
                let min_depth = if standing { 1.0 } else { 0.0 };
                (w.ribbon_m >= 0. && w.thickness_m > min_depth).then_some(Level {
                    water: w.level_m,
                    distance: 0.,
                })
            })
            .collect();
        Self {
            survey,
            class: 0,
            a,
            b,
            samples,
            ground,
            grade: vec![0.; n + 1],
            step: (a.distance(b) / n as f64) as f32,
            connected_wet_end: false,
            sunk: mouths::Sunk::No,
            open: Vec::new(),
        }
    }
    pub fn panels(&self) -> usize {
        self.samples.len() - 1
    }
    // Dry edges keep the track renderer's distance-dependent tessellation.
    pub fn render_panels(&self) -> usize {
        if self.survey.is_some_and(|s| s.style != urban::Style::Ground)
            || self.samples.iter().any(Option::is_some)
            || self.grade.iter().any(|g| *g != 0.)
        {
            self.panels()
        } else {
            1
        }
    }
    pub fn deck(&self, s: f64, shore_height_m: f32) -> Option<f32> {
        let u = (s / self.step as f64).clamp(0., self.panels() as f64);
        let i = (u as usize).min(self.panels() - 1);
        let f = (u - i as f64) as f32;
        // A mapped waterfront street may be wet on the coarse water grid.
        // Stay at the quay height used by settlement roads, with a short ramp.
        let clearance = if self.class & streetcars::NETWORK != 0 {
            shore_height_m
        } else {
            CLEARANCE
        };
        match (self.samples[i], self.samples[i + 1]) {
            (Some(a), Some(b)) => {
                Some(a.height(clearance) + (b.height(clearance) - a.height(clearance)) * f)
            }
            (Some(a), None) => Some(a.advance(f * self.step).height(clearance)),
            (None, Some(b)) => Some(b.advance((1. - f) * self.step).height(clearance)),
            _ => None,
        }
    }
    pub fn wet(&self, i: usize) -> bool {
        self.samples[i].is_some_and(|l| l.distance == 0.)
    }
}

// Two linear sweeps along each edge, then propagate across shared endpoints.
// Stop after the approach length so a crossing cannot lift an entire valley.
fn improve(dst: &mut Option<Level>, src: Level) -> bool {
    if src.distance <= APPROACH && dst.is_none_or(|old| src.distance < old.distance) {
        *dst = Some(src);
        true
    } else {
        false
    }
}
fn clear_wet_prefix(samples: &mut [Option<Level>], reverse: bool) -> bool {
    let mut cleared = false;
    let mut visit = |s: &mut Option<Level>| {
        if s.is_some() {
            *s = None;
            cleared = true;
            true
        } else {
            false
        }
    };
    if reverse {
        for s in samples.iter_mut().rev() {
            if !visit(s) {
                break;
            }
        }
    } else {
        for s in samples.iter_mut() {
            if !visit(s) {
                break;
            }
        }
    }
    cleared
}

fn prune_dead_end_wet_stubs(
    edges: &mut [Profile],
    neighbors: impl Fn(DVec2, bool, usize) -> Vec<(usize, usize)>,
) -> Vec<bool> {
    // Iteratively prune dead-end wet non-tram rail bridge stubs (e.g. disused piers or spurs)
    // whose loose wet end lies strictly inside the draw RADIUS.
    let mut pruned = vec![false; edges.len()];
    loop {
        let mut changed = false;
        for i in 0..edges.len() {
            if pruned[i] || edges[i].class & streetcars::NETWORK != 0 {
                continue;
            }
            let n = edges[i].panels();
            let (a, b) = (edges[i].a, edges[i].b);
            let linked = |p| neighbors(p, false, i).into_iter().any(|(j, _)| !pruned[j]);
            let mut cleared = false;
            if !linked(a) && a.length() < RADIUS - 50. && edges[i].wet(0) {
                cleared |= clear_wet_prefix(&mut edges[i].samples, false);
            }
            if !linked(b) && b.length() < RADIUS - 50. && edges[i].wet(n) {
                cleared |= clear_wet_prefix(&mut edges[i].samples, true);
            }
            if cleared {
                changed = true;
                pruned[i] |= edges[i].samples.iter().all(Option::is_none);
            }
        }
        if !changed {
            break;
        }
    }
    pruned
}

/// Prunes connected components of wet non-tram rail profiles that form cycles out over water
/// (such as parallel pier tracks joined by crossovers) without crossing to a second shore.
fn prune_dead_end_wet_cycles(
    edges: &mut [Profile],
    neighbors: impl Fn(DVec2, bool, usize) -> Vec<(usize, usize)>,
    pruned: &mut [bool],
) {
    let mut seen = vec![false; edges.len()];
    for start in 0..edges.len() {
        if !is_wet_non_tram(&edges[start], pruned[start]) || seen[start] {
            continue;
        }
        let component = wet_component(edges, &neighbors, pruned, &mut seen, start);
        if component_is_one_shore_pier(edges, &neighbors, pruned, &component) {
            for &i in &component {
                edges[i].samples.fill(None);
                pruned[i] = true;
            }
        }
    }
}

fn is_wet_non_tram(edge: &Profile, is_pruned: bool) -> bool {
    !is_pruned && edge.class & streetcars::NETWORK == 0 && edge.samples.iter().any(Option::is_some)
}

fn wet_component(
    edges: &[Profile],
    neighbors: impl Fn(DVec2, bool, usize) -> Vec<(usize, usize)>,
    pruned: &[bool],
    seen: &mut [bool],
    start: usize,
) -> Vec<usize> {
    let mut queue = VecDeque::from([start]);
    let mut component = Vec::new();
    seen[start] = true;
    while let Some(i) = queue.pop_front() {
        component.push(i);
        let n = edges[i].panels();
        for (end_p, wet_end) in [(edges[i].a, edges[i].wet(0)), (edges[i].b, edges[i].wet(n))] {
            if !wet_end {
                continue;
            }
            for (j, j_idx) in neighbors(end_p, false, i) {
                if is_wet_non_tram(&edges[j], pruned[j]) && !seen[j] && edges[j].wet(j_idx) {
                    seen[j] = true;
                    queue.push_back(j);
                }
            }
        }
    }
    component
}

fn component_is_one_shore_pier(
    edges: &[Profile],
    neighbors: impl Fn(DVec2, bool, usize) -> Vec<(usize, usize)>,
    pruned: &[bool],
    component: &[usize],
) -> bool {
    let mut wet_pts = Vec::new();
    let mut dry_pts = Vec::new();
    for &i in component {
        let e = &edges[i];
        let n = e.panels();
        if e.a.length() >= RADIUS - 50. || e.b.length() >= RADIUS - 50. {
            return false;
        }
        for k in 0..=n {
            let p = e.a.lerp(e.b, k as f64 / n as f64);
            if e.wet(k) {
                wet_pts.push(p);
                if k > 0 && !e.wet(k - 1) || k < n && !e.wet(k + 1) {
                    dry_pts.push(p);
                }
            }
        }
        for (end_p, k) in [(e.a, 0), (e.b, n)] {
            if !e.wet(k) {
                continue;
            }
            let has_wet_nbr = neighbors(end_p, false, i)
                .into_iter()
                .any(|(j, jk)| !pruned[j] && edges[j].wet(jk));
            let has_dry_nbr = neighbors(end_p, false, i)
                .into_iter()
                .any(|(j, jk)| !edges[j].wet(jk));
            if !has_wet_nbr && has_dry_nbr {
                dry_pts.push(end_p);
            }
        }
    }
    if wet_pts.iter().any(|p| p.length() >= RADIUS - 50.) {
        return false;
    }
    if dry_pts.is_empty() {
        return true;
    }
    let dry_centroid = dry_pts.iter().copied().sum::<DVec2>() / dry_pts.len() as f64;
    let max_dry_span = dry_pts
        .iter()
        .enumerate()
        .flat_map(|(i, a)| dry_pts[i + 1..].iter().map(move |b| a.distance(*b)))
        .fold(0.0_f64, f64::max);
    let max_wet_dist = wet_pts
        .iter()
        .map(|p| p.distance(dry_centroid))
        .fold(0.0_f64, f64::max);
    max_wet_dist > 30.0 && max_wet_dist > max_dry_span * 1.25
}

/// Drops tiny isolated orphan yard segments strictly inside the draw radius (e.g. disconnected
/// single-edge railyard scraps whose turnouts were dropped by small-scale extraction).
pub(super) fn prune_orphan_yard_edges(edges: &mut Vec<Profile>) {
    if edges.is_empty() {
        return;
    }
    let mut ends: HashMap<Key, Vec<(usize, DVec2)>> = HashMap::new();
    for (i, e) in edges.iter().enumerate() {
        ends.entry(bin(e.a)).or_default().push((i, e.a));
        ends.entry(bin(e.b)).or_default().push((i, e.b));
    }
    let tol2 = SEAM_TOL_M * SEAM_TOL_M;
    let mut seen = vec![false; edges.len()];
    let mut drop = vec![false; edges.len()];
    for start in 0..edges.len() {
        if seen[start] {
            continue;
        }
        let mut queue = VecDeque::from([start]);
        let mut comp = Vec::new();
        seen[start] = true;
        while let Some(i) = queue.pop_front() {
            comp.push(i);
            for p in [edges[i].a, edges[i].b] {
                let (bx, by) = bin(p);
                for dx in -1..=1 {
                    for dy in -1..=1 {
                        let Some(list) = ends.get(&(bx + dx, by + dy)) else {
                            continue;
                        };
                        for &(j, q) in list {
                            if !seen[j] && p.distance_squared(q) <= tol2 {
                                seen[j] = true;
                                queue.push_back(j);
                            }
                        }
                    }
                }
            }
        }
        if is_orphan_yard_component(edges, &comp) {
            for i in comp {
                drop[i] = true;
            }
        }
    }
    let mut k = 0;
    edges.retain(|_| {
        let keep = !drop[k];
        k += 1;
        keep
    });
}

fn is_orphan_yard_component(edges: &[Profile], comp: &[usize]) -> bool {
    if comp.len() > 2 {
        return false;
    }
    let mut total_m = 0.0;
    for &i in comp {
        let e = &edges[i];
        if e.class != 0
            || e.survey.is_some()
            || e.sunk != mouths::Sunk::No
            || e.a.length() >= RADIUS - 50.
            || e.b.length() >= RADIUS - 50.
        {
            return false;
        }
        total_m += e.a.distance(e.b);
    }
    total_m < 300.0
}

/// Connects wet bridge profiles across seams and prunes dead-end wet spurs/piers.
/// Returns a mask of edges that were wholly wet before pruning and cleared (so their submerged
/// ballast strips are not drawn on the bed).
pub(super) fn connect(edges: &mut [Profile]) -> Vec<bool> {
    let was_all_wet: Vec<bool> = edges
        .iter()
        .map(|e| e.class & streetcars::NETWORK == 0 && e.samples.iter().all(Option::is_some))
        .collect();
    if !edges.iter().any(|e| e.samples.iter().any(Option::is_some)) {
        return vec![false; edges.len()];
    }
    type EndEntry = (usize, usize, DVec2);
    let mut ends: HashMap<(Key, bool), Vec<EndEntry>> = HashMap::new();
    for (i, e) in edges.iter().enumerate() {
        let tram = e.class & streetcars::NETWORK != 0;
        ends.entry((bin(e.a), tram)).or_default().push((i, 0, e.a));
        ends.entry((bin(e.b), tram))
            .or_default()
            .push((i, e.panels(), e.b));
    }
    let tol2 = SEAM_TOL_M * SEAM_TOL_M;
    let neighbors = |p: DVec2, tram: bool, self_idx: usize| -> Vec<(usize, usize)> {
        let (bx, by) = bin(p);
        (-1..=1)
            .flat_map(|dx| (-1..=1).map(move |dy| (bx + dx, by + dy)))
            .filter_map(|k| ends.get(&(k, tram)))
            .flatten()
            .filter(|&&(other, _, q)| other != self_idx && p.distance_squared(q) <= tol2)
            .map(|&(other, j, _)| (other, j))
            .collect()
    };
    let mut pruned = prune_dead_end_wet_stubs(edges, neighbors);
    prune_dead_end_wet_cycles(edges, neighbors, &mut pruned);
    let mut queue: VecDeque<usize> = edges
        .iter()
        .enumerate()
        .filter(|(_, e)| e.samples.iter().any(Option::is_some))
        .map(|(i, _)| i)
        .collect();
    while let Some(i) = queue.pop_front() {
        let e = &mut edges[i];
        let n = e.panels();
        let tram = e.class & streetcars::NETWORK != 0;
        for j in 0..n {
            if let Some(l) = e.samples[j] {
                improve(&mut e.samples[j + 1], l.advance(e.step));
            }
        }
        for j in (1..=n).rev() {
            if let Some(l) = e.samples[j] {
                improve(&mut e.samples[j - 1], l.advance(e.step));
            }
        }
        for (p, l) in [(e.a, e.samples[0]), (e.b, e.samples[n])] {
            let Some(level) = l else { continue };
            for (other, j) in neighbors(p, tram, i) {
                if !pruned[other] && improve(&mut edges[other].samples[j], level) {
                    queue.push_back(other);
                }
            }
        }
    }
    for i in 0..edges.len() {
        let tram = edges[i].class & streetcars::NETWORK != 0;
        let n = edges[i].panels();
        edges[i].connected_wet_end = edges[i].wet(n)
            && neighbors(edges[i].b, tram, i)
                .into_iter()
                .any(|(j, jj)| !pruned[j] && edges[j].wet(jj));
    }
    pruned
        .into_iter()
        .zip(was_all_wet)
        .map(|(p, w)| p && w)
        .collect()
}

#[derive(Default)]
pub struct Structure {
    positions: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

const STEEL: [f32; 3] = [0.32, 0.073, 0.037];
const GIRDER: [f32; 3] = [0.115, 0.042, 0.027];
const STONE: [f32; 3] = [0.35, 0.32, 0.27];
const SLAB: [f32; 3] = [0.19, 0.17, 0.15];

#[derive(Clone, Copy)]
pub(super) struct RailSection {
    pub left: Vec3,
    pub right: Vec3,
    pub steel: f32,
}

impl RailSection {
    pub fn contact(self) -> Vec3 {
        (self.left + self.right) * 0.5 + Vec3::Y * self.steel
    }

    fn rail(self, sign: f32) -> (Vec3, Vec3, Vec3) {
        // The metal stripe in the ballast texture spans 43..=49 on its
        // 127-step half-width scale. Follow it even as the strip widens.
        let side = (self.right - self.left) * 0.5;
        let head = self.contact() + side * (sign * 46. / 127.);
        (head - Vec3::Y * self.steel, head, side * (3. / 127.))
    }
}

impl Structure {
    pub(super) fn railheads(&mut self, a: RailSection, b: RailSection) {
        if a.steel == 0. && b.steel == 0. {
            return;
        }
        for rail in [-1., 1.] {
            let (p, u, half_a) = a.rail(rail);
            let (q, v, half_b) = b.rail(rail);
            self.face(
                [u - half_a, u + half_a, v + half_b, v - half_b],
                [0.44, 0.42, 0.38],
            );
            for sign in [-1., 1.] {
                let left = half_a * sign;
                let right = half_b * sign;
                self.face(
                    [p + left, q + right, v + right, u + left],
                    [0.16, 0.14, 0.13],
                );
            }
        }
    }

    pub(super) fn face(&mut self, v: [Vec3; 4], color: [f32; 3]) {
        let normal = (v[1] - v[0]).cross(v[2] - v[0]).normalize_or_zero();
        let shade = 0.64 + 0.32 * normal.y + 0.15 * normal.x;
        let base = self.positions.len() as u32;
        self.positions.extend(v.map(|p| p.to_array()));
        self.colors
            .extend([(Vec3::from_array(color) * shade).extend(1.).to_array(); 4]);
        self.indices
            .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    // Rectangular beams, with fixed face shading like the unlit track.
    pub(super) fn beam(
        &mut self,
        a: Vec3,
        b: Vec3,
        across: Vec3,
        width: f32,
        depth: f32,
        color: [f32; 3],
    ) {
        let Some(axis) = (b - a).try_normalize() else {
            return;
        };
        let up = axis.cross(across).normalize_or_zero();
        let side = up.cross(axis) * width * 0.5;
        let dy = up * depth * 0.5;
        let corners = |p| [p - side - dy, p + side - dy, p + side + dy, p - side + dy];
        let x = corners(a);
        let y = corners(b);
        for i in 0..4 {
            let j = (i + 1) % 4;
            self.face([x[i], x[j], y[j], y[i]], color);
        }
        self.face([x[3], x[2], x[1], x[0]], color);
        self.face(y, color);
    }

    pub fn span(&mut self, a: Vec3, b: Vec3, side: Vec3, wet: bool, pier: bool, end: bool) {
        let y = Vec3::Y;
        let len = a.xz().distance(b.xz());
        if len < 0.01 {
            return;
        }
        let dir = (b - a).normalize();
        self.beam(
            a - dir * 0.08 - y * 0.44,
            b + dir * 0.08 - y * 0.44,
            side,
            6.4,
            0.8,
            SLAB,
        );
        for sign in [-1., 1.] {
            let offset = side * (2.82 * sign);
            let (p, q) = (a + offset, b + offset);
            self.beam(p - y * 0.62, q - y * 0.62, side, 0.42, 1.64, GIRDER);
            if wet {
                let top = y * 6.;
                self.beam(p + top, q + top, side, 0.39, 0.48, STEEL);
                self.beam(p, p + top, side, 0.32, 0.34, STEEL);
                let mid = (p + q) * 0.5 + top;
                self.beam(p, mid, side, 0.24, 0.27, STEEL);
                self.beam(mid, q, side, 0.24, 0.27, STEEL);
                if end {
                    self.beam(q, q + top, side, 0.32, 0.34, STEEL);
                }
            } else {
                self.beam(p + y, q + y, side, 0.15, 0.15, GIRDER);
                self.beam(p, p + y, side, 0.14, 0.14, GIRDER);
            }
        }
        if wet {
            self.beam(
                a - side * 2.85 + y * 6.,
                a + side * 2.85 + y * 6.,
                dir,
                0.35,
                0.35,
                STEEL,
            );
        }
        let mut support = |p: Vec3| {
            self.beam(p - y * PIER_M, p - y * 1.45, side, 4.6, 2.15, STONE);
            self.beam(p - y * 1.9, p - y * 0.81, side, 6.5, 2.8, STONE);
        };
        if pier {
            support(a);
        }
        if end {
            support(b);
        }
    }
    pub fn mesh(self) -> Option<Mesh> {
        if self.positions.is_empty() {
            return None;
        }
        Some(
            Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::RENDER_WORLD,
            )
            .with_inserted_attribute(
                Mesh::ATTRIBUTE_NORMAL,
                vec![[0., 1., 0.]; self.positions.len()],
            )
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
            .with_inserted_indices(Indices::U32(self.indices)),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn steel_crosses_pavement_without_lifting_the_sleepers() {
        let at = |distance: f64, ground: f32| {
            let bed = Vec3::new(
                distance as f32,
                ground + (BALLAST_LIFT + distance * DISTANCE_LIFT) as f32,
                0.,
            );
            RailSection {
                left: bed - Vec3::Z * 2.,
                right: bed + Vec3::Z * 2.,
                steel: railhead_rise(distance),
            }
        };
        let a = at(0., 0.);
        let b = at(25., 1.);
        let mut mesh = Structure::default();
        mesh.railheads(a, b);
        assert_eq!(mesh.positions.len(), 24);
        // Both running surfaces follow the grade above the road (23 cm)
        // and lane paint (another 5.5 cm), with the wheels on top.
        for rail in mesh.positions.as_chunks::<12>().0 {
            for vertex in &rail[..4] {
                let ground = vertex[0] / 25.;
                assert!(vertex[1] > ground + 0.23 + 0.055);
                assert!((vertex[1] - ground - a.contact().y).abs() < 1e-5);
                assert!((0.66..0.79).contains(&vertex[2].abs()));
            }
            assert!(rail[4][1] < 0.23);
        }
        assert!(mesh.positions[0][2] < 0. && mesh.positions[12][2] > 0.);
        let mut far = Structure::default();
        far.railheads(at(500., 0.), at(520., 0.));
        assert!(far.mesh().is_none());
    }

    #[test]
    fn approaches_cross_reversed_edges_and_stop_on_land() {
        let edge = |x: f64, y: f64| Profile {
            survey: None,
            class: 0,
            a: DVec2::new(x, 0.),
            b: DVec2::new(y, 0.),
            samples: vec![None; 11],
            ground: vec![0.; 11],
            grade: vec![0.; 11],
            step: 10.,
            connected_wet_end: false,
            sunk: mouths::Sunk::No,
            open: Vec::new(),
        };
        let mut edges = [
            edge(0., 100.),
            edge(200., 100.),
            edge(200., 300.),
            edge(0., -100.),
        ];
        assert_eq!(edges[0].render_panels(), 1);
        edges[0].samples[9] = Some(Level {
            water: 20.,
            distance: 0.,
        });
        connect(&mut edges);
        assert_eq!(edges[0].render_panels(), 10);
        assert_eq!(edges[0].deck(90., 2.0), Some(28.));
        assert_eq!(edges[0].deck(100., 2.0), edges[1].deck(100., 2.0));
        assert_eq!(edges[1].deck(0., 2.0), edges[2].deck(0., 2.0));
        assert_eq!(edges[2].deck(50., 2.0), Some(20.));
        assert_eq!(edges[2].deck(80., 2.0), None);
        assert!(!edges[1].wet(0));
        let mut tram = edge(100., 200.);
        tram.class = streetcars::NETWORK | 6;
        let mut crossing = [edge(0., 100.), tram];
        crossing[0].samples[10] = edges[0].samples[9];
        connect(&mut crossing);
        assert_eq!(crossing[1].deck(0., 2.0), None);
        crossing[1].samples[0] = edges[0].samples[9];
        connect(&mut crossing);
        assert_eq!(crossing[1].deck(0., 2.0), Some(22.));
        assert_eq!(crossing[1].deck(40., 2.0), Some(20.));
    }
    #[test]
    fn chicago_freight_crossing_keeps_the_deck_but_neither_steel_post() {
        // Metres east and south of 41.79429, -87.73827. Each pair has one
        // post within 0.6 m of the freight centre line. Check the actual mesh.
        let mut beds = urban::Beds::default();
        beds.add(Vec3::new(16.58, 0., -572.65), Vec3::new(38.97, 0., 463.68));
        for (a, b) in [
            (Vec3::new(29.43, 8., 87.29), Vec3::new(25.70, 8., 95.63)),
            (Vec3::new(29.02, 8., 102.30), Vec3::new(32.33, 8., 93.40)),
        ] {
            let draw = |beds: &urban::Beds| {
                let mut mesh = Structure::default();
                if let Some(support) = mesh.urban_span(
                    urban::Span {
                        a,
                        b,
                        side: (b - a).cross(Vec3::Y).normalize(),
                        style: urban::Style::Steel,
                        rise: [8.; 2],
                        pier: true,
                        rails: [true; 2],
                        bent: None,
                    },
                    beds,
                ) {
                    mesh.urban_support(&support, support.arch, &support.span.stands(|_| true));
                }
                mesh.positions
            };
            let clear = draw(&beds);
            assert!(!clear.is_empty());
            assert!(clear.iter().all(|p| p[1] > 6.));
            let mut upper_only = urban::Beds::default();
            upper_only.add(a, b);
            assert!(draw(&upper_only).iter().any(|p| p[1] < 0.));
        }
    }

    #[test]
    fn urban_supports_are_finite_and_leave_open_spans() {
        use urban::Style::*;
        for style in [Steel, Brick, Concrete, Earth, Monorail, Suspended] {
            let mut mesh = Structure::default();
            if let Some(support) = mesh.urban_span(
                urban::Span {
                    a: Vec3::Y * 8.,
                    b: Vec3::new(10., 8., 0.),
                    side: Vec3::Z,
                    style,
                    rise: [8., 8.],
                    pier: true,
                    rails: [true; 2],
                    bent: None,
                },
                &urban::Beds::default(),
            ) {
                mesh.urban_support(&support, support.arch, &support.span.stands(|_| true));
            }
            assert!(
                mesh.positions
                    .iter()
                    .all(|p| Vec3::from_array(*p).is_finite())
            );
            assert!(mesh.positions.iter().any(|p| p[1] < 0.));
            assert!(
                mesh.indices
                    .iter()
                    .all(|i| (*i as usize) < mesh.positions.len())
            );
            if style != Earth {
                // A pedestrian can see through the middle of the span.
                let (triangles, remainder) = mesh.indices.as_chunks::<3>();
                assert!(remainder.is_empty());
                for tri in triangles {
                    let points = tri.map(|i| mesh.positions[i as usize]);
                    if style == Suspended {
                        assert!(
                            points.iter().all(|p| p[1] >= 8.)
                                || points.iter().all(|p| p[2] < -1.8)
                                || points.iter().all(|p| p[2] > 1.8)
                        );
                    }
                    assert!(
                        points.iter().all(|p| p[1] > 3.)
                            || points.iter().all(|p| p[0] < 4.)
                            || points.iter().all(|p| p[0] > 6.)
                    );
                }
            }
        }
    }

    #[test]
    fn bridge_has_clear_track_and_submerged_footings() {
        let mut mesh = Structure::default();
        mesh.span(
            Vec3::Y * 8.,
            Vec3::new(10., 8., 0.),
            Vec3::Z,
            true,
            true,
            true,
        );
        assert!(
            mesh.positions
                .iter()
                .all(|p| Vec3::from_array(*p).is_finite())
        );
        assert!(mesh.positions.iter().any(|p| p[1] < 0.));
        assert!(mesh.positions.iter().any(|p| p[1] > 13.));
        assert!(
            mesh.positions
                .iter()
                .all(|p| p[2].abs() > 2. || p[1] < 8. || p[1] > 13.)
        );
        assert!(
            mesh.indices
                .iter()
                .all(|i| (*i as usize) < mesh.positions.len())
        );
    }

    #[test]
    fn grazing_shallow_shore_water_does_not_trigger_through_truss() {
        use timefly_core::{
            deep_time::YearsBp,
            geo::{geo_to_render, latlon_to_geo},
            region::grid::{Field, RegionGrid, RegionSpec},
        };
        let make_grid = |depth: f32| {
            let mut field = Field::dry(3, 1_000., vec![-depth; 9], vec![[0; 4]; 9]);
            field.water_level_m_mut().fill(0.);
            RegionGrid {
                spec: RegionSpec {
                    inner_res: 3,
                    apron_res: 3,
                    ..RegionSpec::new(
                        geo_to_render(latlon_to_geo(0., 0.)),
                        YearsBp::of_year(2026),
                        1,
                    )
                },
                inner: field.clone(),
                apron: field,
                boulders: Vec::new(),
            }
        };
        let shallow = Profile::sample(
            &make_grid(0.5),
            DVec2::ZERO,
            DVec2::new(-20., 0.),
            DVec2::new(20., 0.),
            None,
        );
        assert!(
            shallow.samples.iter().all(Option::is_none),
            "shallow < 1.0 m shore edge should not spawn a bridge truss"
        );
        let deep = Profile::sample(
            &make_grid(2.0),
            DVec2::ZERO,
            DVec2::new(-20., 0.),
            DVec2::new(20., 0.),
            None,
        );
        assert!(
            deep.samples.iter().all(Option::is_some),
            "deep > 1.0 m standing water must still spawn a bridge"
        );
    }

    #[test]
    fn seam_join_bridges_quantized_endpoints_and_prunes_dead_end_wet_stubs() {
        let wet = Some(Level {
            water: 10.,
            distance: 0.,
        });
        let edge = |ax: f64, ay: f64, bx: f64, by: f64, samples: Vec<Option<Level>>| Profile {
            survey: None,
            class: 0,
            a: DVec2::new(ax, ay),
            b: DVec2::new(bx, by),
            ground: vec![0.; samples.len()],
            grade: vec![0.; samples.len()],
            step: 10.,
            connected_wet_end: false,
            sunk: mouths::Sunk::No,
            open: Vec::new(),
            samples,
        };
        // Two spans across a 0.1° cell seam separated by 1.2 m connect without terminal end posts.
        let mut seam = [
            edge(0., 0., 100., 0., vec![wet; 11]),
            edge(101.2, 0., 200., 0., vec![wet; 11]),
        ];
        // Extend outer ends beyond RADIUS so they are not pruned as dead-end stubs.
        seam[0].a = DVec2::new(-RADIUS, 0.);
        seam[1].b = DVec2::new(RADIUS, 0.);
        connect(&mut seam);
        assert!(seam[0].connected_wet_end);
        assert!(seam[0].samples.iter().all(Option::is_some));
        assert!(seam[1].samples.iter().all(Option::is_some));

        // Multi-segment dead-end wet stub inside RADIUS is pruned back to dry land.
        let mut dry_to_wet = vec![None; 11];
        for s in &mut dry_to_wet[5..] {
            *s = wet;
        }
        let mut stub = [
            edge(-100., 0., 0., 0., vec![None; 11]),
            edge(0., 0., 100., 0., dry_to_wet),
            edge(100., 0., 200., 0., vec![wet; 11]),
        ];
        connect(&mut stub);
        assert!(stub[2].samples.iter().all(Option::is_none));
        assert!(stub[1].samples.iter().all(Option::is_none));

        // A river span clipped by RADIUS is kept.
        let mut clipped = edge(-100., 0., RADIUS - 10., 0., vec![wet; 11]);
        clipped.samples[0] = None;
        let anchor = edge(-200., 0., -100., 0., vec![None; 11]);
        let mut pair = [anchor, clipped];
        connect(&mut pair);
        assert!(pair[1].samples[10].is_some());
    }

    #[test]
    fn wet_pier_cycles_are_pruned_while_two_shore_crossings_stay() {
        let wet = Some(Level {
            water: 0.,
            distance: 0.,
        });
        let edge = |ax: f64, ay: f64, bx: f64, by: f64, samples: Vec<Option<Level>>| Profile {
            survey: None,
            class: 0,
            a: DVec2::new(ax, ay),
            b: DVec2::new(bx, by),
            ground: vec![0.; samples.len()],
            grade: vec![0.; samples.len()],
            step: 10.,
            connected_wet_end: false,
            sunk: mouths::Sunk::No,
            open: Vec::new(),
            samples,
        };
        // A Locust Point-style rail pier: two parallel wet tracks joined by a crossover out
        // in the harbor, attached only to one dry shore fork.
        let mut pier = [
            edge(-100., 0., 0., 0., vec![None; 11]),
            edge(0., 0., 200., 0., vec![wet; 21]),
            edge(0., 10., 200., 10., vec![wet; 21]),
            edge(200., 0., 200., 10., vec![wet; 2]),
            edge(0., 0., 0., 10., vec![None; 2]),
        ];
        let drop = connect(&mut pier);
        assert_eq!(drop, [false, true, true, true, false]);
        assert!(
            pier[1..=3]
                .iter()
                .all(|e| e.samples.iter().all(Option::is_none))
        );

        // A double-track bridge crossing between two distinct shores is kept.
        let mut crossing = [
            edge(-100., 0., 0., 0., vec![None; 11]),
            edge(-100., 10., 0., 10., vec![None; 11]),
            edge(0., 0., 150., 0., vec![wet; 16]),
            edge(0., 10., 150., 10., vec![wet; 16]),
            edge(150., 0., 250., 0., vec![None; 11]),
            edge(150., 10., 250., 10., vec![None; 11]),
        ];
        let drop = connect(&mut crossing);
        assert!(drop.iter().all(|&d| !d));
        assert!(crossing[2].samples.iter().all(Option::is_some));
        assert!(crossing[3].samples.iter().all(Option::is_some));
    }

    #[test]
    fn orphan_yard_edges_are_dropped_while_connected_and_clipped_edges_stay() {
        let mut edges = vec![
            Profile::flat(DVec2::new(0., 0.), DVec2::new(200., 0.)),
            Profile::flat(DVec2::new(500., 0.), DVec2::new(700., 0.)),
            Profile::flat(DVec2::new(700., 0.), DVec2::new(900., 0.)),
            Profile::flat(DVec2::new(900., 0.), DVec2::new(1100., 0.)),
            Profile::flat(DVec2::new(0., 500.), DVec2::new(RADIUS - 10., 500.)),
        ];
        prune_orphan_yard_edges(&mut edges);
        assert_eq!(edges.len(), 4);
        assert_eq!(edges[0].a, DVec2::new(500., 0.));
        assert_eq!(edges[3].b, DVec2::new(RADIUS - 10., 500.));
    }
}
