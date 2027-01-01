//! A tile's ordinary and profiled roads, collected across dated frames before drawing.
//! A grade travels along shared map vertices, never across intersecting lines.
use super::openings::Carriageway;
use super::*;
use crate::{street_detail, street_signs};
use timefly_core::cell_map::{CellMap, CellSet};
use timefly_core::deep_time::{CalendarYear, YearCe};
use timefly_core::settlement::architecture::{Design, brownstone_share, rowhouse_at};
use timefly_core::settlement::city::street_detail::Style;
use timefly_core::transport::bikes::Over;
use timefly_core::{region::grid::RegionGrid, terrain::LodSettings};
mod approaches;
pub mod cycleways;
mod gaps;
mod mouths;
mod rides;
use bevy_math::I64Vec2;
pub(crate) use rides::along_painted;
use std::collections::VecDeque;

pub const GRADE: f64 = 0.08;
pub const PATH_GRADE: f64 = 0.18;
// Even the largest possible MR2 lift (255 fifths of a metre) runs out
// inside the halo. Neighbours solve the same heights at a tile boundary.
const HALO: f64 = 51. / GRADE + 2.;
/// How steeply (rise over run) the steps of a stepped footway climb to its bridges: treads of
/// 30 cm and risers of 13, as Venice's.
const STEPPED_GRADE: f64 = 0.45;
pub const ROAD_LIFT: f64 = 6.4;
const PATH_LIFT: f64 = 3.2;
/// A stepped footbridge's lift (m) over a street of Venice: a boat's height over the water.
const STEPPED_LIFT: f64 = 2.0;
/// How high (m) Venice's quays stand over its water.
const STEPPED_QUAY_M: f32 = 1.25;
const ROAD_RISE: f32 = 0.23;
const PATH_ROAD_RISE: f32 = 0.19;

/// How far a bridge is lifted over the ground or the water at `p` for its surface to be `y` high.
pub fn lift_to(source: &SettlementSource, p: DVec2, y: f64) -> f64 {
    let ground = drawn_ground_m(&source.grid, &source.settings, p.x, p.y, 0);
    let under = ground.max(blended_surface_m(&source.grid, p.x, p.y));
    y - f64::from(under + ROAD_RISE)
}

#[derive(Clone, Default)]
pub struct Network {
    nodes: CellMap<I64Vec2, Node>,
    queue: VecDeque<I64Vec2>,
    checked_gaps: bool,
    edges: Vec<Edge>,
    profiles: Vec<freeway::Segment>,
    landings: Vec<approaches::Landing>,
    /// The present-day streets meeting at each node, which cut back each other's kerbs and
    /// carry the mapped street furniture ([`crate::street_detail`]).
    streets: CellMap<I64Vec2, Vec<StreetEnd>>,
    /// The same streets by where their carriageways lie.
    mouths: mouths::Mouths,
    furnished: bool,
    /// The mapped street detail of the tile's street pack frames.
    detail: StreetDetail,
}

/// The mapped street detail a tile reads with its present-day streets
/// ([`timefly_core::settlement::city::street_detail`]): its ways' tagged sides, its furniture in
/// the region's frame, and how often each street style turns up in it.
#[derive(Clone, Default)]
struct StreetDetail {
    sides: CellMap<u64, timefly_core::settlement::city::street_detail::Sides>,
    furniture: Vec<timefly_core::settlement::city::street_detail::Placed>,
    styles: HashMap<timefly_core::settlement::city::street_detail::Style, usize>,
}

/// A present-day street at a node: its far end, its half width, and whether its traffic
/// reaches the node.
#[derive(Clone, Copy)]
struct StreetEnd {
    other: DVec2,
    half: f64,
    inbound: bool,
}

#[derive(Clone, Default)]
struct Node {
    lift: f64,
    /// Whether an escalator starts or ends here ([`Network::meet_escalators`]).
    grounded: bool,
    has_level_edge: bool,
    has_road_edge: bool,
    /// Whether a way that isn't stepped ([`Edge::stepped`]) meets here.
    has_smooth_edge: bool,
    neighbours: Vec<(DVec2, f64)>,
}

impl Node {
    fn all_path_edges(&self) -> bool {
        !self.has_road_edge && !self.neighbours.is_empty()
    }

    /// The grade of the ramps up to the bridges here.
    fn grade(&self) -> f64 {
        match (self.all_path_edges(), self.has_smooth_edge) {
            (false, _) => GRADE,
            (true, true) => PATH_GRADE,
            (true, false) => STEPPED_GRADE,
        }
    }
}

/// What one of today's ways has besides its carriageway.
#[derive(Clone, Copy)]
pub enum Detail {
    /// A street's kerbs, its one-way direction and its place's style ([`crate::street_detail`]).
    Street(street_detail::Kerbs, Option<bool>, Style),
    /// A cycleway apart from the streets.
    Cycleway(cycleways::Cycleway),
    /// A separately mapped paved footway that may be a sidewalk alongside a street.
    Footway(Style),
}

#[derive(Clone)]
struct Edge {
    a: DVec2,
    b: DVec2,
    width: f64,
    colour: [u8; 3],
    crossing: u8,
    path: bool,
    /// A footway of low stepped bridges ([`super::STEPPED_PATH`]): houses stand against them.
    stepped: bool,
    clearance: Clearance,
    /// A present-day street's kerbs (none on a path, bridge, tunnel or earlier road).
    kerbs: Option<street_detail::Kerbs>,
    one_way: Option<bool>,
    cycleway: Option<cycleways::Cycleway>,
    footway: bool,
    style: Style,
}

fn node(p: DVec2) -> I64Vec2 {
    (p * 1000.).round().as_i64vec2()
}

impl Network {
    pub fn seed(&mut self, p: DVec2, lift: f64) {
        if lift <= 0. {
            return;
        }
        let key = node(p);
        let n = self.nodes.entry(key).or_default();
        if lift > n.lift && !n.grounded {
            n.lift = lift;
            self.queue.push_back(key);
        }
    }

    /// Brings the footpaths by the ends of the region's escalators, which stand on the ground,
    /// down to it.
    fn meet_escalators(&mut self, source: &SettlementSource) {
        if source.escalators.is_empty() {
            return;
        }
        for (k, n) in &mut self.nodes {
            let at = k.as_dvec2() / 1000.;
            if n.all_path_edges() && super::escalators::landing(at, &source.escalators) {
                n.grounded = true;
                n.lift = 0.;
            }
        }
    }

    fn connect(&mut self, a: DVec2, b: DVec2, lifts: [f64; 2]) {
        let length = a.distance(b);
        for (p, q, h) in [(a, b, lifts[0]), (b, a, lifts[1])] {
            self.nodes
                .entry(node(p))
                .or_default()
                .neighbours
                .push((q, length));
            self.seed(p, h);
        }
    }

    pub fn profile(&mut self, segment: freeway::Segment) {
        for end in [segment.start, segment.end] {
            let n = self.nodes.entry(node(end)).or_default();
            n.has_road_edge = true;
            n.has_smooth_edge = true;
        }
        self.connect(segment.start, segment.end, segment.lifts);
        self.seed(segment.start, segment.clearance.at(0.));
        self.seed(segment.end, segment.clearance.at(1.));
        self.profiles.push(segment);
    }

    pub fn add(
        &mut self,
        [a, b]: [DVec2; 2],
        road: &Road,
        colour: [u8; 3],
        [lo, hi]: [DVec2; 2],
        clearance: Clearance,
        detail: Option<Detail>,
    ) {
        if clip(a, b, lo - HALO, hi + HALO).is_none() {
            return;
        }
        if road.crossing == 0 {
            for end in [a, b] {
                self.nodes.entry(node(end)).or_default().has_level_edge = true;
            }
        }
        if road.path == 0 {
            for end in [a, b] {
                self.nodes.entry(node(end)).or_default().has_road_edge = true;
            }
        }
        if road.path != super::STEPPED_PATH {
            for end in [a, b] {
                self.nodes.entry(node(end)).or_default().has_smooth_edge = true;
            }
        }
        if road.crossing != 3 {
            let lift = match (road.crossing, road.path) {
                (1, 0) => ROAD_LIFT,
                (1, super::STEPPED_PATH) => STEPPED_LIFT,
                (1, _) => PATH_LIFT,
                _ => 0.,
            };
            self.connect(
                a,
                b,
                [lift.max(clearance.at(0.)), lift.max(clearance.at(1.))],
            );
        }
        let (kerbs, one_way, cycleway, footway, style) = match detail {
            Some(Detail::Street(kerbs, one_way, style)) => {
                (Some(kerbs), one_way, None, false, style)
            }
            Some(Detail::Cycleway(way)) => (None, None, Some(way), false, way.style),
            Some(Detail::Footway(style)) => (None, None, None, true, style),
            None => (None, None, None, false, Style::default()),
        };
        if kerbs.is_some() {
            let half = road.width * 0.5;
            for (p, q, start) in [(a, b, true), (b, a, false)] {
                // One-way along the way (`Some(true)`): its traffic reaches its end, not its start.
                let inbound = one_way.is_none_or(|forward| forward != start);
                self.streets.entry(node(p)).or_default().push(StreetEnd {
                    other: q,
                    half,
                    inbound,
                });
            }
        }
        self.edges.push(Edge {
            a,
            b,
            width: road.width,
            colour,
            crossing: road.crossing,
            path: road.path != 0,
            stepped: road.path == super::STEPPED_PATH,
            clearance,
            kerbs,
            one_way,
            cycleway,
            footway,
            style,
        });
    }

    /// Takes in a street pack frame's detail ([`timefly_core::settlement::city::street_detail`]).
    pub fn add_street_detail(
        &mut self,
        basis: &timefly_core::region::frame::FrameBasis,
        frame: &timefly_core::settlement::city::street_detail::FrameDetail,
    ) {
        let detail = &mut self.detail;
        detail.sides.extend(frame.sides.iter().copied());
        for f in &frame.furniture {
            *detail.styles.entry(f.style).or_default() += 1;
            detail
                .furniture
                .extend(timefly_core::settlement::city::street_detail::place(
                    f, basis,
                ));
        }
    }

    /// The tagged sides of the street pack row `id` (untagged: the default).
    pub fn street_sides(&self, id: u64) -> timefly_core::settlement::city::street_detail::Sides {
        timefly_core::settlement::city::street_detail::way_of_row(id)
            .and_then(|way| self.detail.sides.get(&way).copied())
            .unwrap_or_default()
    }

    /// The tile's street style: its furniture's most common one (a region lies in one country
    /// but at a border).
    pub fn street_style(&self) -> timefly_core::settlement::city::street_detail::Style {
        self.detail
            .styles
            .iter()
            .max_by_key(|&(style, n)| (n, style.0))
            .map_or_else(Default::default, |(&style, _)| style)
    }

    /// The street arms at `p`, but for the one running to `except`.
    fn arms(&self, p: DVec2, except: Option<DVec2>) -> Vec<street_detail::Arm> {
        self.streets.get(&node(p)).map_or(Vec::new(), |ends| {
            ends.iter()
                .filter(|e| except.is_none_or(|x| node(x) != node(e.other)))
                .filter_map(|e| {
                    Some(street_detail::Arm {
                        dir: (e.other - p).try_normalize()?,
                        half: e.half,
                        inbound: e.inbound,
                    })
                })
                .collect()
        })
    }

    /// Files the kerbed streets on the ground by where they lie, for [`mouths::Mouths::kept`].
    fn file_mouths(&mut self) {
        let is_raised = |p: DVec2| self.nodes.get(&node(p)).is_some_and(|n| n.lift > 0.3);
        for e in &self.edges {
            if e.kerbs.is_some() && e.crossing == 0 && !is_raised(e.a) && !is_raised(e.b) {
                self.mouths.add(e.a, e.b, e.width * 0.5);
            }
        }
    }

    fn furnish_streets(
        &self,
        lo: DVec2,
        hi: DVec2,
        present: bool,
        survey: &Survey,
    ) -> Vec<street_detail::Street> {
        let near = |p: DVec2| {
            p.x >= lo.x - 60. && p.y >= lo.y - 60. && p.x < hi.x + 60. && p.y < hi.y + 60.
        };
        let is_raised = |p: DVec2| self.nodes.get(&node(p)).is_some_and(|n| n.lift > 0.3);
        self.edges
            .iter()
            .filter(|e| {
                e.kerbs.is_some() && (near(e.a) || near(e.b)) && !is_raised(e.a) && !is_raised(e.b)
            })
            .map(|e| {
                let mut kerbs = e.kerbs.unwrap();
                if !present && let Some(axis) = (e.b - e.a).try_normalize() {
                    let mid = (e.a + e.b) * 0.5;
                    let right = axis.perp();
                    for (m, out) in kerbs.sidewalk_m.iter_mut().zip([-right, right]) {
                        if survey.streets.divided(mid, axis, e.width * 0.5, out) {
                            *m = 0.;
                        }
                    }
                }
                street_detail::Street {
                    a: e.a,
                    b: e.b,
                    half: e.width * 0.5,
                    kerbs,
                    one_way: e.one_way.is_some(),
                }
            })
            .collect()
    }

    fn furnish_junctions(&self, lo: DVec2, hi: DVec2) -> Vec<street_detail::Junction> {
        let near = |p: DVec2| {
            p.x >= lo.x - 60. && p.y >= lo.y - 60. && p.x < hi.x + 60. && p.y < hi.y + 60.
        };
        let is_raised = |p: DVec2| self.nodes.get(&node(p)).is_some_and(|n| n.lift > 0.3);
        self.streets
            .keys()
            .map(|k| k.as_dvec2() / 1000.)
            .filter(|&p| near(p) && !is_raised(p))
            .map(|at| street_detail::Junction {
                at,
                arms: self.arms(at, None),
            })
            .collect()
    }

    fn furnish_street_style(
        &self,
        source: &SettlementSource,
        mid: DVec2,
        present: bool,
    ) -> timefly_core::settlement::city::street_detail::Style {
        let basis = source.grid.spec.frame().basis();
        let city = timefly_core::settlement::city::footprint::covering(
            &source.city_footprints,
            basis.local_to_dir(mid.x, mid.y),
            0.,
        );
        let base_style = self.street_style();
        match (present, city) {
            (true, Some(c)) if self.detail.styles.is_empty() => c.street_style,
            (true, Some(c)) => base_style.with_lanes_of(c.street_style),
            (false, Some(c)) => c.street_style,
            (_, None) => base_style,
        }
    }

    /// The sides of an older stop's city streets that are drawn without kerbs, for its street
    /// trees.
    fn old_tree_rows(
        &self,
        source: &SettlementSource,
        key: SettlementTileKey,
    ) -> Vec<crate::street_trees::Row> {
        use timefly_core::settlement::city::{footprint, street_trees};
        /// The narrowest street (m) with trees: a lane has no room beside its carts.
        const LEAST_M: f64 = 5.0;
        let snapshot = source.grid.spec.snapshot;
        if snapshot.year() == CalendarYear::PRESENT || !street_trees::any_in(snapshot.date()) {
            return Vec::new();
        }
        let rect = key.rect();
        let basis = source.grid.spec.frame().basis();
        let in_city =
            |p: DVec2| footprint::built_over(&source.city_footprints, basis.local_to_dir(p.x, p.y));
        let level = |p: DVec2| self.nodes.get(&node(p)).is_none_or(|n| n.lift <= 0.3);
        let streets = self.edges.iter().filter(|e| {
            let middle = (e.a + e.b) * 0.5;
            !e.path
                && e.kerbs.is_none()
                && e.crossing == 0
                && e.width >= LEAST_M
                && rect.contains(middle.x, middle.y)
                && level(e.a)
                && level(e.b)
                && in_city(middle)
        });
        crate::street_trees::rows_of_roads(streets.map(|e| (e.a, e.b, e.width * 0.5)))
    }

    /// Lays the tile's street furniture on its streets and junctions: the mapped furniture at
    /// the Present stop, an older stop's era signals ([`era_signals`]) before it.
    fn furnish(&self, source: &SettlementSource, key: SettlementTileKey, survey: &mut Survey) {
        use timefly_core::settlement::city::street_detail as detail;
        let rect = key.rect();
        let lo = DVec2::from(rect.min_m);
        let hi = lo + rect.size_m;
        let inside = |p: DVec2| p.x >= lo.x && p.y >= lo.y && p.x < hi.x && p.y < hi.y;
        let snapshot = source.grid.spec.snapshot;
        let present = snapshot.year() == CalendarYear::PRESENT;
        let year = snapshot.date();
        // The mapped furniture is the Present's alone: an older stop reads no street pack.
        let mapped: Vec<_> = if present {
            self.detail
                .furniture
                .iter()
                .filter(|f| inside(DVec2::from(f.at)))
                .copied()
                .collect()
        } else {
            Vec::new()
        };
        if !present && !detail::sidewalks_in(year) {
            return;
        }
        let streets = self.furnish_streets(lo, hi, present, survey);
        if streets.is_empty() {
            return;
        }
        survey.tree_rows = crate::street_trees::rows_of_streets(&streets);
        let junctions = self.furnish_junctions(lo, hi);
        survey.crossings =
            street_signs::corners::of_network(&streets, &junctions, &inside, key.checker());
        let furniture = if present {
            mapped
        } else {
            era_signals(source, year, &streets, &junctions, inside)
        };
        let markings = |style| {
            if present {
                Some(detail::Markings::Lines)
            } else {
                detail::crossing_markings(year, style)
            }
        };
        let mut pieces = Vec::new();
        let crossings = if !furniture.is_empty() {
            street_detail::furnish(
                &mut pieces,
                &SourceGround(source),
                &furniture,
                (&streets, &junctions),
                &markings,
            );
            street_detail::collect_crossings(&furniture, &streets, &junctions, &markings)
        } else {
            Vec::new()
        };
        let style = self.furnish_street_style(source, (lo + hi) * 0.5, present);
        street_detail::furnish_generic(
            &mut pieces,
            &SourceGround(source),
            (&streets, &junctions),
            &crossings,
            street_detail::GenericSpec { year, style },
            &inside,
        );
        for piece in pieces {
            survey.lay_street_piece(piece);
        }
    }

    pub fn pending(&self) -> bool {
        !self.landings.is_empty()
            || !self.edges.is_empty()
            || !self.profiles.is_empty()
            || !self.queue.is_empty()
    }

    /// Keeps dead-end, multi-segment, T-shaped, or looped waterfront `crossing == 1` pier
    /// networks at quay height instead of lifting them to overpass height, and drops detached
    /// all-wet pier fragments that have no dry-land or surveyed-shore connection.
    fn suppress_dead_end_piers(&mut self, source: &SettlementSource, survey: &Survey) {
        let is_waterfront = |p: DVec2| {
            timefly_core::settlement::sites::drawn_water(&source.grid, p.x, p.y).is_some()
                || survey.shore.near(p.x, p.y, 2.0)
        };
        let mut adj: CellMap<I64Vec2, Vec<usize>> = CellMap::default();
        let mut dry_linked: CellSet<I64Vec2> = CellSet::default();
        for (idx, e) in self.edges.iter().enumerate() {
            let ka = node(e.a);
            let kb = node(e.b);
            if e.crossing == 1 {
                adj.entry(ka).or_default().push(idx);
                adj.entry(kb).or_default().push(idx);
            } else if e.crossing == 0 {
                if !is_waterfront(e.b) {
                    dry_linked.insert(ka);
                }
                if !is_waterfront(e.a) {
                    dry_linked.insert(kb);
                }
            }
        }
        let mut visited_edges = vec![false; self.edges.len()];
        let mut real_bridges = CellSet::default();
        let mut pier_nodes = CellSet::default();
        let mut drop_edges = CellSet::default();
        for start in 0..self.edges.len() {
            if self.edges[start].crossing != 1 || visited_edges[start] {
                continue;
            }
            let mut stack = vec![start];
            visited_edges[start] = true;
            let mut comp_edges = Vec::new();
            let mut comp_nodes = CellMap::<I64Vec2, DVec2>::default();
            let mut all_path = true;
            while let Some(ei) = stack.pop() {
                let e = &self.edges[ei];
                comp_edges.push(ei);
                if !e.path {
                    all_path = false;
                }
                for p in [e.a, e.b] {
                    let k = node(p);
                    comp_nodes.entry(k).or_insert(p);
                    if let Some(next_list) = adj.get(&k) {
                        for &ni in next_list {
                            if !visited_edges[ni] {
                                visited_edges[ni] = true;
                                stack.push(ni);
                            }
                        }
                    }
                }
            }
            let dry_anchors = comp_nodes
                .iter()
                .filter(|(k, p)| !is_waterfront(**p) || dry_linked.contains(*k))
                .count();
            let on_shore = comp_nodes
                .values()
                .any(|p| survey.shore.near(p.x, p.y, 2.0));
            let has_dead_waterfront_leaf = comp_nodes.iter().any(|(k, p)| {
                self.nodes
                    .get(k)
                    .is_some_and(|n| n.neighbours.len() <= 1 && is_waterfront(*p))
            });
            let all_wet = comp_nodes.values().all(|p| is_waterfront(*p));
            if all_path && all_wet && dry_anchors == 0 && !on_shore {
                drop_edges.extend(comp_edges);
                pier_nodes.extend(comp_nodes.into_keys());
            } else if all_path && (dry_anchors < 2 || has_dead_waterfront_leaf) {
                pier_nodes.extend(comp_nodes.into_keys());
            } else {
                real_bridges.extend(comp_nodes.into_keys());
            }
        }
        if !drop_edges.is_empty() {
            let mut idx = 0usize;
            self.edges.retain(|_| {
                let keep = !drop_edges.contains(&idx);
                idx += 1;
                keep
            });
        }
        for k in pier_nodes.difference(&real_bridges) {
            if let Some(n) = self.nodes.get_mut(k) {
                n.lift = 0.0;
            }
        }
    }

    /// Notes the streets that carts or cars drive, if there were any here then: each in the tile that holds
    /// its middle.
    fn note_ways(&self, source: &SettlementSource, key: SettlementTileKey, survey: &mut Survey) {
        if !survey.detail.street() || self.edges.is_empty() || !super::ways::driven_in(source, key)
        {
            return;
        }
        let rect = key.rect();
        let streets = self.edges.iter().filter(|e| {
            let middle = (e.a + e.b) * 0.5;
            !e.path && e.crossing != 3 && rect.contains(middle.x, middle.y)
        });
        let ways = streets.filter_map(|e| super::ways::way([e.a, e.b], e.width * 0.5, e.one_way));
        Arc::make_mut(&mut survey.ways).extend(ways);
    }

    // Keep both the graph walk and tessellation incremental on the browser.
    pub fn step(&mut self, source: &SettlementSource, key: SettlementTileKey, survey: &mut Survey) {
        if !self.checked_gaps {
            self.checked_gaps = true;
            self.meet_escalators(source);
            self.suppress_dead_end_piers(source, survey);
            if !self.queue.is_empty() {
                self.close_gaps(source, survey);
            }
            self.note_ways(source, key, survey);
        }
        for _ in 0..256 {
            let Some(p) = self.queue.pop_front() else {
                break;
            };
            let (lift, has_level, degree, all_path, grade) = {
                let n = &self.nodes[&p];
                (
                    n.lift,
                    n.has_level_edge,
                    n.neighbours.len(),
                    n.all_path_edges(),
                    n.grade(),
                )
            };
            // Stop ramp propagation where a ramp meets a level cross-path:
            // footpaths stop at any lift so a single park footbridge never lifts
            // an intersecting jogging track or 60+ m of flat paths.
            if lift <= 0.0 || (degree >= 3 && has_level && (lift <= 1.2 || all_path)) {
                continue;
            }
            for i in 0..degree {
                let (q, length) = self.nodes[&p].neighbours[i];
                self.seed(q, lift - grade * length);
            }
        }
        if !self.queue.is_empty() {
            return;
        }
        self.draw_landings(source, key, survey);
        if !self.furnished {
            self.furnished = true;
            if survey.detail.street() {
                survey.highway_spots = street_signs::highways::spots(&self.profiles, &|p| {
                    key.rect().contains(p.x, p.y)
                });
            }
            if survey.detail.street() && !self.streets.is_empty() {
                self.file_mouths();
                self.furnish(source, key, survey);
            }
            if survey.detail.street() {
                survey.tree_rows.extend(self.old_tree_rows(source, key));
            }
        }
        for _ in 0..128 {
            if let Some(profile) = self.profiles.pop() {
                let heights = [profile.start, profile.end].map(|p| self.nodes[&node(p)].lift);
                profile.draw(source, key, survey, heights);
                continue;
            }
            let Some(edge) = self.edges.pop() else { break };
            let ends = edge
                .kerbs
                .map(|_| [(edge.a, edge.b), (edge.b, edge.a)].map(|(p, q)| self.arms(p, Some(q))));
            edge.draw(source, key, survey, (&self.nodes, &self.mouths), ends);
        }
        if self.edges.is_empty() && self.profiles.is_empty() {
            *self = Self::default();
        }
    }
}

/// An older stop's traffic signals ([`timefly_core::settlement::city::street_detail`]): at each
/// junction of the tile (`inside`) where at least three kerbed street ends meet that are as wide
/// as the year's signalled streets ([`signal_width_m`]: two main avenues crossing, or one
/// meeting another), in a city, in its country's style of the time.
///
/// [`signal_width_m`]: timefly_core::settlement::city::street_detail::signal_width_m
fn era_signals(
    source: &SettlementSource,
    year: YearCe,
    streets: &[street_detail::Street],
    junctions: &[street_detail::Junction],
    inside: impl Fn(DVec2) -> bool,
) -> Vec<timefly_core::settlement::city::street_detail::Placed> {
    use timefly_core::settlement::city::street_detail::{Kind, Placed, signal_width_m};
    let Some(wide_m) = signal_width_m(year) else {
        return Vec::new();
    };
    let basis = source.grid.spec.frame().basis();
    junctions
        .iter()
        .filter(|j| j.arms.len() >= 3 && inside(j.at))
        .filter(|j| {
            streets
                .iter()
                .filter(|s| s.half * 2.0 >= wide_m - 0.01)
                .filter(|s| s.a.distance(j.at) < 0.5 || s.b.distance(j.at) < 0.5)
                .count()
                >= 3
        })
        .filter_map(|j| {
            let city = timefly_core::settlement::city::footprint::covering(
                &source.city_footprints,
                basis.local_to_dir(j.at.x, j.at.y),
                0.,
            )?;
            Some(Placed {
                at: j.at.into(),
                kind: Kind::Signal {
                    facing: None,
                    pedestrian: false,
                },
                style: city.street_style,
            })
        })
        .collect()
}

impl Edge {
    fn draw(
        &self,
        source: &SettlementSource,
        key: SettlementTileKey,
        survey: &mut Survey,
        (nodes, mouths): (&CellMap<I64Vec2, Node>, &mouths::Mouths),
        ends: Option<[Vec<street_detail::Arm>; 2]>,
    ) {
        let rect = key.rect();
        let lo = DVec2::from(rect.min_m);
        let hi = lo + rect.size_m;
        let length = self.a.distance(self.b);
        if self.crossing == 1
            && self.width <= 3.
            && length <= 45.
            && deck_walk(source, self.a, self.b)
        {
            return;
        }
        let [start, end] = [self.a, self.b].map(|p| nodes.get(&node(p)));
        let cycleway = self
            .cycleway
            .map(|way| (way, way.look(&survey.streets, self.a, self.b)));
        let (width, colour) = cycleway.map_or((self.width, self.colour), |(_, look)| {
            (look.width, look.colour)
        });
        let mut drawn = Drawn {
            edge: self,
            colour,
            source,
            axis: (self.b - self.a).normalize(),
            length,
            lifts: [start, end].map(|n| n.map_or(0., |n| n.lift)),
            half: width * 0.5,
            normals: [DVec2::ZERO; 2],
            in_valley: false,
            near_shore: false,
        };
        drawn.reserve_levels(survey, lo, hi);
        drawn.note_surface(survey, [lo, hi], [start, end]);
        if !survey.detail.chunks() {
            return;
        }
        let Some((a, b)) = clip(self.a, self.b, lo, hi) else {
            return;
        };
        let centre = (a + b) * 0.5;
        let shore = &survey.shore;
        drawn.near_shore = !shore.is_empty()
            && shore.near(centre.x, centre.y, a.distance(b) * 0.5 + drawn.half + 5.);
        let raised = drawn.raised(a, b);
        drawn.normals = if raised {
            [
                drawn.normal(self.a, start, 1.),
                drawn.normal(self.b, end, -1.),
            ]
        } else {
            [drawn.axis.perp(); 2]
        };
        // A long chord through a switchback disappears inside the hill.
        // Refine only ground strips in the terraced valleys. Leave the road
        // graph, bridge grades, and mapped reservations alone.
        drawn.in_valley = !raised
            && self.crossing == 0
            && source
                .terrace_slopes
                .iter()
                .any(|&(c, r)| centre.distance_squared(c) <= (r + a.distance(b) * 0.5).powi(2));
        let spacing = drawn.spacing(raised);
        let steps = (a.distance(b) / spacing).ceil().max(1.) as usize;
        for j in 0..steps {
            let u = a.lerp(b, j as f64 / steps as f64);
            let v = a.lerp(b, (j + 1) as f64 / steps as f64);
            drawn.step(survey, u, v);
        }
        if survey.detail.street()
            && let (Some(kerbs), Some(ends), false, 0) = (self.kerbs, ends, raised, self.crossing)
        {
            let mut kerbs = kerbs;
            // An older stop's streets, and many of today's, have no tags to say which side is a
            // divided street's middle (Bangkok 1991 renders, 2026-12-23: pale strips down
            // Sukhumvit Road; Beijing at the Present, 2026-12-28).
            let right = drawn.axis.perp();
            for (k, out) in [-right, right].into_iter().enumerate() {
                if kerbs.guessed[k]
                    && kerbs.sidewalk_m[k] > 0.
                    && survey.streets.divided(centre, drawn.axis, drawn.half, out)
                {
                    kerbs.sidewalk_m[k] = 0.;
                }
            }
            drawn.kerbs(survey, (a, b), &kerbs, ends, mouths);
        }
        if survey.detail.street()
            && let Some((way, look)) = cycleway
        {
            if !raised && self.crossing == 0 {
                drawn.cycleway(survey, (a, b), &way, &look);
            } else if self.crossing != 3 {
                drawn.ride_path(survey, (drawn.along(a), drawn.along(b)), &look, Over::Deck);
            }
        }
        if survey.detail.street() && self.footway && !raised && self.crossing == 0 {
            drawn.walk_footway(survey, (a, b));
        }
    }
}

/// An edge being drawn: its paint, its direction and length, the lifts of the nodes at its ends, its
/// half width, the normals its sections turn between, and whether it runs through a terraced
/// valley or near the shore.
struct Drawn<'a> {
    edge: &'a Edge,
    colour: [u8; 3],
    source: &'a SettlementSource,
    axis: DVec2,
    length: f64,
    lifts: [f64; 2],
    half: f64,
    normals: [DVec2; 2],
    in_valley: bool,
    near_shore: bool,
}

impl Drawn<'_> {
    /// Distance along the edge from its start.
    fn along(&self, p: DVec2) -> f64 {
        (p - self.edge.a).dot(self.axis)
    }

    /// Lays the kerbs of the clipped stretch `a`–`b` of a present-day street: cut back at
    /// junctions (`ends`: the other streets at its start and end), open where another street's
    /// carriageway runs (`mouths`), mitred at plain bends.
    fn kerbs(
        &self,
        survey: &mut Survey,
        (a, b): (DVec2, DVec2),
        kerbs: &street_detail::Kerbs,
        ends: [Vec<street_detail::Arm>; 2],
        mouths: &mouths::Mouths,
    ) {
        let arm = |dir: DVec2| street_detail::Arm {
            dir,
            half: self.half,
            inbound: true,
        };
        let trim = |k: usize, dir: DVec2| {
            if ends[k].len() >= 2 {
                street_detail::trim_m(&arm(dir), &ends[k])
            } else {
                0.
            }
        };
        let (from, to) = (trim(0, self.axis), self.length - trim(1, -self.axis));
        let bend = |k: usize| {
            (ends[k].len() == 1).then(|| {
                let end = if k == 0 { self.edge.a } else { self.edge.b };
                end + ends[k][0].dir
            })
        };
        let normals = [
            street_detail::mitre(self.axis, self.edge.a, bend(0), true),
            street_detail::mitre(self.axis, self.edge.b, bend(1), false),
        ];
        let span = (self.along(a), self.along(b));
        self.lane_crossings(survey, span, kerbs, &ends, (from, to));
        let (ta, tb) = (span.0.max(from), span.1.min(to));
        if tb - ta < 0.5 {
            return;
        }
        self.ride_street(survey, (ta, tb), kerbs);
        let at = |t: f64| self.edge.a + self.axis * t;
        let normal = |t: f64| normals[0].lerp(normals[1], t / self.length);
        let mut pieces = Vec::new();
        let mut walks = Vec::new();
        let ground = StreetGround::new(self, &survey.shore);
        let bends = [0, 1].map(|k| ends[k].len() == 1);
        for (k, sign) in [(0, -1.), (1, 1.)] {
            let side = kerbs.side(k);
            if !side.any() {
                continue;
            }
            let reach = [self.half, self.half + side.width_m()].map(|m| m * sign);
            for (from, to) in mouths.kept([self.edge.a, self.edge.b], bends, reach, (ta, tb)) {
                self.walk_street(&mut walks, (from, to), &normals, (k, sign), &side);
                // Strips of at most 8 m, so the kerbs follow the ground.
                let steps = ((to - from) / 8.).ceil().max(1.) as usize;
                for j in 0..steps {
                    let t0 = from + (to - from) * j as f64 / steps as f64;
                    let t1 = from + (to - from) * (j + 1) as f64 / steps as f64;
                    street_detail::lay_strip(
                        &mut pieces,
                        &ground,
                        (at(t0), at(t1)),
                        [normal(t0), normal(t1)],
                        self.half,
                        &side,
                        (t0, t1),
                    );
                }
            }
        }
        if !walks.is_empty() {
            Arc::make_mut(&mut survey.sidewalks).extend(walks);
        }
        for piece in pieces {
            survey.lay_street_piece(piece);
        }
    }

    /// Carries the cycle lanes over the junctions at the street's `ends` in their crossing colour,
    /// past each side street, as far as `kept`, where the kerbs start and end. The street on the
    /// junction's far side paints the other half. `span` is the stretch being drawn.
    fn lane_crossings(
        &self,
        survey: &mut Survey,
        span: (f64, f64),
        kerbs: &street_detail::Kerbs,
        ends: &[Vec<street_detail::Arm>; 2],
        kept: (f64, f64),
    ) {
        use timefly_core::settlement::city::street_detail::{CYCLE_LANE_M, CYCLE_TRACK_M, Cycle};
        let Some(colour) = kerbs.crossing else {
            return;
        };
        let right = self.axis.perp();
        let junctions = [
            (&ends[0], -self.axis, (0., kept.0)),
            (&ends[1], self.axis, (kept.1, self.length)),
        ];
        let mut pieces = Vec::new();
        let ground = StreetGround::new(self, &survey.shore);
        for (arms, onward, (from, to)) in junctions {
            let (from, to) = (from.max(span.0), to.min(span.1));
            if to - from < 0.1 || !arms.iter().any(|arm| arm.dir.dot(onward) > 0.9) {
                continue;
            }
            for (k, sign) in [(0, -1.), (1, 1.)] {
                let (near, far) = match kerbs.cycle[k] {
                    Cycle::Lane => (self.half - CYCLE_LANE_M, self.half),
                    Cycle::Track => (self.half, self.half + CYCLE_TRACK_M),
                    _ => continue,
                };
                if arms.iter().any(|arm| arm.dir.dot(right * sign) > 0.4) {
                    let at = |t: f64, off: f64| self.edge.a + self.axis * t + right * (off * sign);
                    let band = [at(from, near), at(to, near), at(to, far), at(from, far)];
                    pieces.push(street_detail::paint_at(
                        &ground,
                        band,
                        colour,
                        street_detail::PAINT_RISE,
                    ));
                }
            }
        }
        for piece in pieces {
            survey.lay_street_piece(piece);
        }
    }

    /// The road's lift (m) over the ground at `p`: none in a tunnel; on a bridge, straight
    /// between its ends' lifts; else ramping down from each end's lift at [`GRADE`]; never
    /// under the clearance it must keep.
    fn rise(&self, p: DVec2) -> f64 {
        if self.edge.crossing == 3 {
            return 0.;
        }
        // Clamped: an end point measured a hair past its end (rounding) would ramp a level way
        // up by that hair, and any rise draws the strip as a deck with parapets.
        let t = self.along(p).clamp(0., self.length);
        let [a, b] = self.lifts;
        let grade = if self.edge.stepped {
            STEPPED_GRADE
        } else if self.edge.path {
            PATH_GRADE
        } else {
            GRADE
        };
        let base = if self.edge.crossing == 1 {
            a + (b - a) * (t / self.length)
        } else {
            (a - grade * t).max(b - grade * (self.length - t)).max(0.)
        };
        base.max(self.edge.clearance.at(t / self.length))
    }

    /// Whether the road is raised anywhere between `a` and `b`.
    fn raised(&self, a: DVec2, b: DVec2) -> bool {
        !self.edge.clearance.is_empty() || self.rise(a).max(self.rise(b)) > 0.
    }

    /// The section normal at end `p` (node `n`), mitred with the other edge of a node that
    /// joins two.
    fn normal(&self, p: DVec2, n: Option<&Node>, sign: f64) -> DVec2 {
        let other = n.filter(|n| n.neighbours.len() == 2).and_then(|n| {
            n.neighbours.iter().find_map(|&(q, _)| {
                let d = ((p - q) * sign).try_normalize()?;
                (d.dot(self.axis) > -0.99999).then_some(d)
            })
        });
        freeway::join(self.axis, other, 0)
    }

    /// The strips' length: short in a terraced valley and on steps, then near the shore, then raised.
    fn spacing(&self, raised: bool) -> f64 {
        if self.in_valley || (raised && self.edge.stepped) {
            1.5
        } else if self.near_shore {
            5.
        } else if raised {
            10.
        } else {
            6.
        }
    }

    /// Keeps the placement reservations unchanged (including OHM priority): the separate column
    /// index distinguishes an approach from a ground street even when both reserve the same
    /// land. Includes tile neighbours.
    fn reserve_levels(&self, survey: &mut Survey, lo: DVec2, hi: DVec2) {
        let half = self.half;
        let Some((a, b)) = clip(self.edge.a, self.edge.b, lo - half - 2., hi + half + 2.) else {
            return;
        };
        let side = self.axis.perp() * half;
        let steps = if self.raised(a, b) {
            (a.distance(b) / 12.).ceil().max(1.) as usize
        } else {
            1
        };
        for j in 0..steps {
            let u = a.lerp(b, j as f64 / steps as f64);
            let v = a.lerp(b, (j + 1) as f64 / steps as f64);
            let lift = self.rise((u + v) * 0.5) as f32;
            let tri1 = [u + side, v - side, u - side];
            let tri2 = [u + side, v + side, v - side];
            let levels = Arc::make_mut(&mut survey.freeway_levels);
            levels.insert_with(tri1, -lift);
            levels.insert_with(tri2, -lift);
            if lift > 0.3 && !self.edge.stepped {
                let viaducts = Arc::make_mut(&mut survey.viaduct_levels);
                viaducts.insert_with(tri1, lift);
                viaducts.insert_with(tri2, lift);
            }
        }
    }

    /// Notes the road's surface for the walls of raised roads to keep off: not a path's, whose
    /// sidewalk along a bridge would open the bridge's own wall.
    fn note_surface(&self, survey: &mut Survey, tile: [DVec2; 2], nodes: [Option<&Node>; 2]) {
        let edge = self.edge;
        if edge.path || edge.crossing == 3 {
            return;
        }
        let normals = if self.raised(edge.a, edge.b) {
            [
                self.normal(edge.a, nodes[0], 1.),
                self.normal(edge.b, nodes[1], -1.),
            ]
        } else {
            [self.axis.perp(); 2]
        };
        let side = |p| normals[0].lerp(normals[1], self.along(p) / self.length) * self.half;
        // A bridge's row doesn't say which way its traffic runs.
        Carriageway::note(
            survey,
            [edge.a, edge.b],
            tile,
            side,
            |p| self.rise(p),
            false,
        );
    }

    fn ground(&self, p: DVec2) -> f32 {
        drawn_ground_m(&self.source.grid, &self.source.settings, p.x, p.y, 0)
    }

    fn surface(&self, p: DVec2) -> f32 {
        blended_surface_m(&self.source.grid, p.x, p.y)
    }

    /// The road's two edge points across `p`, on the ground, the bank, the water surface in a
    /// tunnel's cut, or lifted toward the grade.
    fn section(
        &self,
        shore: &timefly_core::settlement::city::survey::SurveyGround<f32>,
        pier_decks: &timefly_core::settlement::city::survey::SurveyGround<f32>,
        p: DVec2,
    ) -> [Vec3; 2] {
        let delta = self.normals[0].lerp(self.normals[1], self.along(p) / self.length) * self.half;
        [p + delta, p - delta]
            .map(|q| Vec3::new(q.x as f32, self.top(shore, pier_decks, p, q), q.y as f32))
    }

    /// The road's surface height at `q`, across the centreline point `p` (see [`Self::section`]).
    fn top(
        &self,
        shore: &timefly_core::settlement::city::survey::SurveyGround<f32>,
        pier_decks: &timefly_core::settlement::city::survey::SurveyGround<f32>,
        p: DVec2,
        q: DVec2,
    ) -> f32 {
        let mut y = self.top_over(shore, p, q, self.ground_under(q));
        if !self.edge.path
            && let Some(deck_top) = pier_decks.height_near(q.x, q.y, 0.5)
        {
            y = y.max(deck_top + 0.12);
        }
        y
    }

    /// [`Self::top`] over the ground `h` under `q` ([`Self::ground_under`]).
    fn top_over(
        &self,
        shore: &timefly_core::settlement::city::survey::SurveyGround<f32>,
        p: DVec2,
        q: DVec2,
        h: f32,
    ) -> f32 {
        let lift = self.rise(p) as f32;
        // On from the bridge's mapped end over the rest of the canal.
        let h = self.quay_level(p).map_or(h, |quay| h.max(quay));
        let bank = if self.near_shore {
            shore.height_near(q.x, q.y, 5.).unwrap_or(h)
        } else {
            h
        };
        let y = if self.edge.crossing == 3 {
            h.max(self.surface(q)).max(bank)
        } else if lift > 0. {
            let grade = self.springing(p);
            h.max(bank).lerp(grade, lift.min(1.)) + lift
        } else {
            h.max(bank)
        };
        y + if self.edge.path && lift <= 0. {
            PATH_ROAD_RISE
        } else {
            ROAD_RISE
        }
    }

    /// The height a raised way is lifted from at `p`: the ground or the water there; for a
    /// stepped bridge and its steps the quays' height, the highest near `p`, so that it doesn't dip
    /// to the canal or its banks between them.
    fn springing(&self, p: DVec2) -> f32 {
        if !self.edge.stepped {
            return self.ground(p).max(self.surface(p));
        }
        self.quay_level(p).unwrap_or_else(|| {
            let along = self.stepped_samples(p).map(|q| self.ground(q));
            along.into_iter().fold(f32::MIN, f32::max)
        })
    }

    /// The places along a stepped way about `p` that its height goes by.
    fn stepped_samples(&self, p: DVec2) -> [DVec2; 5] {
        [-8., -4., 0., 4., 8.].map(|m| p + self.axis * m)
    }

    /// The height of the quays about `p` on a stepped way over or beside a canal's water.
    fn quay_level(&self, p: DVec2) -> Option<f32> {
        if !self.edge.stepped {
            return None;
        }
        let samples = self.stepped_samples(p);
        // Against the exact ground: the drawn one is a little off it on a bank.
        let water = samples.map(|q| {
            let surface = self.surface(q);
            (surface > blended_height_m(&self.source.grid, q.x, q.y)).then_some(surface)
        });
        water.iter().flatten().next()?;
        let levels = samples.into_iter().zip(water).map(|(q, water)| {
            water.map_or_else(|| self.ground(q), |surface| surface + STEPPED_QUAY_M)
        });
        Some(levels.fold(f32::MIN, f32::max))
    }

    /// Whether a stepped way at `p` is within a few steps of a canal's quay.
    fn by_a_quay(&self, p: DVec2) -> bool {
        self.edge.stepped
            && self
                .stepped_samples(p)
                .iter()
                .any(|q| self.surface(*q) <= blended_height_m(&self.source.grid, q.x, q.y))
    }

    /// The ground at `q`, raised over coarser terrain LODs (which can span dips or crests from
    /// aerial distance) without lifting the road by more than 45 cm.
    fn ground_under(&self, q: DVec2) -> f32 {
        let h = self.ground(q);
        let coarse = |lod| drawn_ground_m(&self.source.grid, &self.source.settings, q.x, q.y, lod);
        clamp_coarse_clearance(h, coarse(4), coarse(5))
    }

    /// Whether `p` stands on a landmark that draws its own bridges and stairs.
    fn on_building(&self, p: DVec2) -> bool {
        self.source.works.landmarks().any(|l| {
            // The ways on a roof end at its edge, and its bridges run on beside it.
            l.contains(p, 0.)
                && !super::is_bridge_landmark(l)
                && l.entry.id != timefly_core::landmarks::roof_park::PARK
        })
    }

    /// Whether the strip `u`–`v` is left out: a ground road under a raised surface away from
    /// the shore, a ground footpath across a raised pier deck, a raised road along a landmark's
    /// deck, a bridge on a building landmark with the path that climbs to it, or any street in a
    /// mine's yard.
    fn skipped(
        &self,
        shore: &timefly_core::settlement::city::survey::SurveyGround<f32>,
        pier_decks: &timefly_core::settlement::city::survey::SurveyGround<f32>,
        [u, v]: [DVec2; 2],
    ) -> bool {
        let mid = (u + v) * 0.5;
        let lift = self.rise(mid);
        let on_building_landmark = match self.edge.crossing {
            1 => self.on_building(mid),
            // The climb to such a bridge goes with it, or it ends in the air.
            0 => {
                self.edge.path && self.raised(u, v) && self.on_building(mid) && {
                    let [a, b] = self.lifts;
                    self.on_building(if a > b { self.edge.a } else { self.edge.b })
                }
            }
            _ => false,
        };
        let path_on_pier =
            self.edge.path && self.edge.crossing == 0 && pier_decks.near(mid.x, mid.y, 0.);
        path_on_pier
            || (self.edge.crossing == 0
                && lift < 0.1
                && self.surface(mid) - blended_height_m(&self.source.grid, mid.x, mid.y) > 1.
                && !shore.near(mid.x, mid.y, 0.)
                && !self.by_a_quay(mid))
            || (lift > 0. && landmark_span(self.source, mid, self.axis))
            || on_building_landmark
            || self.source.works.over_halls(mid)
    }

    /// Draws the strip `u`–`v` into its chunk: a raised span (with a column where it crosses
    /// the region grid's 32 m lines more than 3 m up) or a ground strip.
    fn step(&self, survey: &mut Survey, u: DVec2, v: DVec2) {
        let mid = (u + v) * 0.5;
        if self.skipped(&survey.shore, &survey.pier_decks, [u, v]) {
            return;
        }
        let [a0, a1] = self.section(&survey.shore, &survey.pier_decks, u);
        let [b0, b1] = self.section(&survey.shore, &survey.pier_decks, v);
        let corners = [a0, b0, b1, a1];
        let cell = (mid / CHUNK_M).floor().as_ivec2();
        let max_rise = self.rise(u).max(self.rise(v));
        let raised = max_rise > 0.;
        let column = if raised && !self.edge.path {
            self.column(u, v, [a0, a1, b0, b1])
        } else {
            None
        };
        let chunk = Arc::make_mut(&mut survey.chunks)
            .entry((cell.x, cell.y))
            .or_default();
        if raised {
            let parapets = !self.edge.path && max_rise >= 1.5;
            chunk.freeways.push(
                freeway::Span::ordinary(corners, self.colour, column)
                    .with_lifts([u, v].map(|p| self.rise(p)))
                    .with_parapets(parapets),
            );
        } else {
            chunk.roads.push(Strip {
                corners,
                colour: self.colour,
            });
        }
    }

    /// A column under the raised strip `u`–`v`, anchored to the region grid (not the first
    /// point of each streamed row), where it crosses a 32 m line more than 3 m up. Short rows
    /// can carry columns too.
    fn column(&self, u: DVec2, v: DVec2, [a0, a1, b0, b1]: [Vec3; 4]) -> Option<freeway::Column> {
        let k = usize::from(self.axis.y.abs() > self.axis.x.abs());
        let t = (16. - u[k].min(v[k])).rem_euclid(32.) / (v[k] - u[k]).abs();
        if t >= 1. {
            return None;
        }
        let t = if u[k] < v[k] { t } else { 1. - t };
        let p = u.lerp(v, t);
        let top = (a0 + a1).lerp(b0 + b1, t as f32) * 0.5;
        (self.rise(p) > 3.).then(|| freeway::Column {
            top,
            floor: self.ground(p),
            lift: self.rise(p) as f32,
        })
    }
}

fn clamp_coarse_clearance(h: f32, coarse4: f32, coarse5: f32) -> f32 {
    h.max(coarse4).max(coarse5).min(h + 0.45)
}

/// The top of a street laid on the drawn ground at `p`, where no bank or ramp lifts it.
pub fn paved_m(grid: &RegionGrid, settings: &LodSettings, p: DVec2) -> f32 {
    let ground = |lod| drawn_ground_m(grid, settings, p.x, p.y, lod);
    clamp_coarse_clearance(ground(0), ground(4), ground(5)) + ROAD_RISE
}

/// The drawn ground of a source, for the street pieces.
pub(crate) struct SourceGround<'a>(pub(crate) &'a SettlementSource);

/// A drawn street's ground for its kerbs: the terrain beside it, and its carriageway at the
/// height the road strip is drawn at (on a bank by the shore, in a valley, on a ramp).
/// Neighbouring strips share their ends' points, so the last few samples are kept.
struct StreetGround<'a> {
    drawn: &'a Drawn<'a>,
    shore: &'a timefly_core::settlement::city::survey::SurveyGround<f32>,
    /// The latest samples: each point with its carriageway top and ground, oldest overwritten.
    recent: std::cell::RefCell<Recent>,
}

/// [`StreetGround`]'s kept samples (point, carriageway top, ground) and the next slot to fill.
type Recent = ([(DVec2, f32, f32); STREET_GROUND_KEPT], usize);

/// How many samples [`StreetGround`] keeps: a strip end's points on both sides.
const STREET_GROUND_KEPT: usize = 8;

impl<'a> StreetGround<'a> {
    fn new(
        drawn: &'a Drawn<'a>,
        shore: &'a timefly_core::settlement::city::survey::SurveyGround<f32>,
    ) -> Self {
        Self {
            drawn,
            shore,
            recent: std::cell::RefCell::new(([(DVec2::NAN, 0., 0.); STREET_GROUND_KEPT], 0)),
        }
    }
}

impl street_detail::Ground for StreetGround<'_> {
    fn ground(&self, p: DVec2) -> f32 {
        self.road_and_ground(p).1
    }

    fn road(&self, p: DVec2) -> f32 {
        self.road_and_ground(p).0
    }

    fn road_and_ground(&self, p: DVec2) -> (f32, f32) {
        let mut recent = self.recent.borrow_mut();
        if let Some(&(_, road, ground)) = recent.0.iter().find(|r| r.0 == p) {
            return (road, ground);
        }
        let d = self.drawn;
        let along = d.along(p).clamp(0., d.length);
        let ground = d.ground(p);
        let under = d.ground_under(p);
        let road = d.top_over(self.shore, d.edge.a + d.axis * along, p, under);
        let slot = recent.1;
        recent.0[slot] = (p, road, ground);
        recent.1 = (slot + 1) % STREET_GROUND_KEPT;
        (road, ground)
    }

    fn canal_within(&self, p: DVec2, reach_m: f64) -> bool {
        self.drawn.source.canal_within(p, reach_m)
    }

    fn escalator_at(&self, p: DVec2) -> bool {
        self.drawn.source.escalator_at(p)
    }
}

/// Runs the tile's sidewalks on to the houses' walls in the neighbourhoods of rowhouses whose
/// front steps stand on them ([`street_detail::sidewalks_to_walls`]): Baltimore's, with their
/// marble steps. For once the tile's streets are drawn and its mapped buildings are in.
pub fn sidewalks_to_walls(source: &SettlementSource, survey: &mut Survey) {
    if !survey.detail.street() {
        return;
    }
    let spec = &source.grid.spec;
    let basis = spec.frame().basis();
    let steps_on_walk = |(x, z): (i32, i32)| {
        let mid = (DVec2::new(f64::from(x), f64::from(z)) + 0.5) * crate::survey_types::CHUNK_M;
        let (lat, lon) = geo_to_latlon(render_to_geo(basis.local_to_dir(mid.x, mid.y)));
        rowhouse_at(lat, lon) == Design::MarbleRowhouse
            && brownstone_share(lat, lon, spec.snapshot.date()) > 0.
    };
    if !survey.chunks.keys().any(|&cell| steps_on_walk(cell)) {
        return;
    }
    for (&cell, chunk) in Arc::make_mut(&mut survey.chunks) {
        if steps_on_walk(cell) {
            street_detail::sidewalks_to_walls(
                &mut chunk.street,
                &SourceGround(source),
                &survey.blocks,
                &survey.streets,
            );
        }
    }
}

impl street_detail::Ground for SourceGround<'_> {
    fn ground(&self, p: DVec2) -> f32 {
        drawn_ground_m(&self.0.grid, &self.0.settings, p.x, p.y, 0)
    }

    fn road(&self, p: DVec2) -> f32 {
        paved_m(&self.0.grid, &self.0.settings, p)
    }

    fn canal_within(&self, p: DVec2, reach_m: f64) -> bool {
        self.0.canal_within(p, reach_m)
    }

    fn escalator_at(&self, p: DVec2) -> bool {
        self.0.escalator_at(p)
    }
}

#[test]
fn valley_trails_follow_the_slopes_without_subdividing_distant_roads() {
    use crate::test_support::flat_source_at;
    let source = flat_source_at(-13.75035, -74.13197, 4000.);
    let strips = |ix| {
        let key = SettlementTileKey { ix, iz: 0 };
        let a = DVec2::from(key.rect().min_m) + DVec2::splat(10.);
        let edge = Edge {
            a,
            b: a + DVec2::X * 60.,
            width: 1.5,
            colour: [159, 134, 104],
            crossing: 0,
            path: true,
            stepped: false,
            clearance: Clearance::default(),
            kerbs: None,
            one_way: None,
            cycleway: None,
            footway: false,
            style: Style::default(),
        };
        let mut survey = Survey::default();
        let network = (&CellMap::default(), &mouths::Mouths::default());
        edge.draw(&source, key, &mut survey, network, None);
        survey.chunks.values().map(|c| c.roads.len()).sum::<usize>()
    };
    assert_eq!(strips(0), 40);
    assert_eq!(strips(2), 10);
}

/// A level street or path with no lift lies on the ground along its whole length: rounding at
/// its far end must not raise its last strip into a deck with parapets (the paired low walls at
/// path and street ends, Governors Island bug shot, 2026-12-18).
#[test]
fn level_ways_end_on_the_ground_not_on_a_deck() {
    use crate::test_support::flat_source_at;
    let source = flat_source_at(40.68614, -74.02338, 4000.);
    let key = SettlementTileKey { ix: 0, iz: 0 };
    let start = DVec2::from(key.rect().min_m) + DVec2::splat(10.);
    let mut decks = 0;
    let mut strips = 0;
    for i in 0..48 {
        let angle = f64::from(i) * 0.131;
        let length = 3.7 + f64::from(i) * 4.913;
        for path in [true, false] {
            let edge = Edge {
                a: start,
                b: start + DVec2::from_angle(angle) * length,
                width: if path { 1.6 } else { 6. },
                colour: [159, 134, 104],
                crossing: 0,
                path,
                stepped: false,
                clearance: Clearance::default(),
                kerbs: None,
                one_way: None,
                cycleway: None,
                footway: false,
                style: Style::default(),
            };
            let mut survey = Survey::default();
            let network = (&CellMap::default(), &mouths::Mouths::default());
            edge.draw(&source, key, &mut survey, network, None);
            for chunk in survey.chunks.values() {
                decks += chunk.freeways.len();
                strips += chunk.roads.len();
            }
        }
    }
    assert!(strips > 0);
    assert_eq!(decks, 0, "level ways drawn as raised decks");
}

/// A signalled crossroads of two tagged streets: sidewalks along both, none inside the junction
/// (cut back to the kerb across), four signal poles at its corners, a plain crossing on each
/// approach but the one with a mapped zebra; a sheltered bus stop on the north kerb.
#[test]
fn a_signalled_crossroads_gets_its_kerbs_and_furniture() {
    use crate::test_support::flat_source_at;
    use timefly_core::settlement::city::street_detail::{Kind, Markings, Placed, Sides, Style};
    let source = flat_source_at(40.75, -73.99, 10.);
    let key = SettlementTileKey { ix: 0, iz: 0 };
    let o = DVec2::from(key.rect().min_m) + DVec2::splat(500.);
    let both = Sides(1 | 1 << 2);
    let mut network = Network::default();
    network.detail.sides.extend([(1, both), (2, both)]);
    let placed = |dx: f64, dz: f64, kind| Placed {
        at: (o + DVec2::new(dx, dz)).to_array(),
        kind,
        style: Style(0),
    };
    let furniture = vec![
        placed(
            0.5,
            0.,
            Kind::Signal {
                facing: None,
                pedestrian: false,
            },
        ),
        placed(
            -15.,
            0.,
            Kind::Crossing {
                markings: Markings::Zebra,
                signals: false,
            },
        ),
        placed(
            20.,
            -7.,
            Kind::BusStop {
                shelter: true,
                bench: true,
            },
        ),
    ];
    network.detail.furniture = furniture;
    let basis = source.grid.spec.frame().basis();
    let point = |dx: f64, dz: f64| {
        let p = o + DVec2::new(dx, dz);
        let (lat, lon) = timefly_core::geo::geo_to_latlon(timefly_core::geo::render_to_geo(
            basis.local_to_dir(p.x, p.y),
        ));
        format!("[{},{}]", (lon * 1e7).round(), (lat * 1e7).round())
    };
    let row = |id: u64, width: f64, a: (f64, f64), m: (f64, f64), b: (f64, f64)| {
        format!(
            r#"{{"id":{id},"start":2026,"end":2027,"width":{width},"surface":1,"crossing":0,"conjectural":0,"path":0,"points":[{},{},{}]}}"#,
            point(a.0, a.1),
            point(m.0, m.1),
            point(b.0, b.1)
        )
    };
    let rows = [
        row(12, 8., (-120., 0.), (0., 0.), (120., 0.)),
        row(22, 6., (0., -120.), (0., 0.), (0., 120.)),
    ];
    let mut survey = Survey::default();
    for r in &rows {
        let road: Road = serde_json::from_str(r).unwrap();
        road.project(&source, key, &mut survey, &mut network, false, None);
    }
    while network.pending() {
        network.step(&source, key, &mut survey);
    }
    let pieces: Vec<_> = survey
        .chunks
        .values()
        .flat_map(|c| c.street.iter())
        .collect();
    let local = |v: Vec3| DVec2::new(f64::from(v.x), f64::from(v.z)) - o;
    let slabs: Vec<_> = pieces
        .iter()
        .filter_map(|p| match p {
            street_detail::Piece::Slab { edge, outer, .. } => {
                Some([edge[0], edge[1], outer[0], outer[1]].map(local))
            }
            _ => None,
        })
        .collect();
    assert!(slabs.len() >= 8, "{}", slabs.len());
    for corners in &slabs {
        // Every slab corner lies outside the carriageways' crossing box (4 m by 3 m halves).
        for c in corners {
            assert!(c.x.abs() >= 2.99 || c.y.abs() >= 3.99, "{c}");
        }
    }
    let poles = pieces
        .iter()
        .filter(|p| matches!(p, street_detail::Piece::Signal { .. }))
        .count();
    assert_eq!(poles, 4);
    let stops: Vec<_> = pieces
        .iter()
        .filter_map(|p| match p {
            street_detail::Piece::BusStop { at, shelter, .. } => Some((local(*at), *shelter)),
            _ => None,
        })
        .collect();
    assert_eq!(stops.len(), 1);
    assert!(
        stops[0].1 && stops[0].0.y < -4.5 && stops[0].0.y > -7.5,
        "{:?}",
        stops[0]
    );
    // The zebra's bars (6 across an 8 m street) plus plain lines on the three other approaches.
    let paint = pieces
        .iter()
        .filter(|p| matches!(p, street_detail::Piece::Paint { .. }))
        .count();
    assert_eq!(paint, 6 + 3 * 2, "{paint}");
    assert!(
        survey.sidewalks.len() >= 8,
        "expected sidewalks on all kerbed stretches, got {}",
        survey.sidewalks.len()
    );
    for w in survey.sidewalks.iter() {
        assert!(w.ends[0].distance(w.ends[1]) >= 0.5);
        assert!(w.out.length() > 0.99);
    }
}

#[test]
fn kerbed_streets_emit_no_sidewalks_before_1920() {
    use crate::test_support::flat_source_in;
    use timefly_core::settlement::city::street_detail::Sides;
    let source = flat_source_in(40.75, -73.99, 10., CalendarYear(1900));
    let key = SettlementTileKey { ix: 0, iz: 0 };
    let o = DVec2::from(key.rect().min_m) + DVec2::splat(500.);
    let both = Sides(1 | 1 << 2);
    let mut network = Network::default();
    network.detail.sides.insert(1, both);
    let basis = source.grid.spec.frame().basis();
    let point = |dx: f64, dz: f64| {
        let p = o + DVec2::new(dx, dz);
        let (lat, lon) = timefly_core::geo::geo_to_latlon(timefly_core::geo::render_to_geo(
            basis.local_to_dir(p.x, p.y),
        ));
        format!("[{},{}]", (lon * 1e7).round(), (lat * 1e7).round())
    };
    let r = format!(
        r#"{{"id":12,"start":1900,"end":2027,"width":8.0,"surface":1,"crossing":0,"conjectural":0,"path":0,"points":[{},{}]}}"#,
        point(-60., 0.),
        point(60., 0.)
    );
    let mut survey = Survey::default();
    let road: Road = serde_json::from_str(&r).unwrap();
    road.project(&source, key, &mut survey, &mut network, false, None);
    while network.pending() {
        network.step(&source, key, &mut survey);
    }
    assert!(survey.sidewalks.is_empty());
}

#[test]
fn unmapped_present_street_receives_generic_street_details() {
    use crate::test_support::flat_source_at;
    use timefly_core::settlement::city::street_detail::Sides;
    let source = flat_source_at(40.75, -73.99, 10.);
    let key = SettlementTileKey { ix: 0, iz: 0 };
    let o = DVec2::from(key.rect().min_m) + DVec2::splat(500.);
    let both = Sides(1 | 1 << 2);
    let mut network = Network::default();
    network.detail.sides.insert(1, both);
    let basis = source.grid.spec.frame().basis();
    let point = |dx: f64, dz: f64| {
        let p = o + DVec2::new(dx, dz);
        let (lat, lon) = timefly_core::geo::geo_to_latlon(timefly_core::geo::render_to_geo(
            basis.local_to_dir(p.x, p.y),
        ));
        format!("[{},{}]", (lon * 1e7).round(), (lat * 1e7).round())
    };
    let row = format!(
        r#"{{"id":12,"start":2026,"end":2027,"width":6.0,"surface":1,"crossing":0,"conjectural":0,"path":0,"points":[{},{}]}}"#,
        point(-90., 0.),
        point(90., 0.)
    );
    let mut survey = Survey::default();
    let road: Road = serde_json::from_str(&row).unwrap();
    road.project(&source, key, &mut survey, &mut network, false, None);
    while network.pending() {
        network.step(&source, key, &mut survey);
    }
    let pieces: Vec<_> = survey
        .chunks
        .values()
        .flat_map(|c| c.street.iter())
        .collect();
    assert!(
        pieces
            .iter()
            .any(|p| matches!(p, street_detail::Piece::StreetLamp { .. }))
    );
    assert!(
        pieces
            .iter()
            .any(|p| matches!(p, street_detail::Piece::SewerLid { .. }))
    );
    assert!(
        pieces
            .iter()
            .any(|p| matches!(p, street_detail::Piece::UtilityPole { .. }))
    );
    assert!(
        pieces
            .iter()
            .any(|p| matches!(p, street_detail::Piece::Wire { .. }))
    );
}

#[test]
fn coarse_road_clearance_stays_bounded_above_ground() {
    assert_eq!(clamp_coarse_clearance(10.0, 9.5, 9.8), 10.0);
    assert!((clamp_coarse_clearance(10.0, 10.25, 9.9) - 10.25).abs() < 1e-6);
    assert!((clamp_coarse_clearance(10.0, 10.2, 12.0) - 10.45).abs() < 1e-6);
}

#[test]
fn dead_end_waterfront_pier_and_low_ramp_stay_level() {
    use crate::test_support::flat_source_at;
    let source = flat_source_at(0., 0., 10.);
    let key = SettlementTileKey { ix: 0, iz: 0 };
    let mut survey = Survey::default();
    let pier_tip = DVec2::new(40.0, 0.0);
    let quay = DVec2::new(0.0, 0.0);
    let mut network = Network::default();
    // Mark shore at the pier tip so it counts as waterfront.
    Arc::make_mut(&mut survey.shore).insert_with(
        [
            DVec2::new(35.0, -5.0),
            DVec2::new(45.0, -5.0),
            DVec2::new(40.0, 5.0),
        ],
        0.5,
    );
    let stub = Road {
        crossing: 1,
        path: 1,
        width: 4.0,
        ..serde_json::from_str::<Road>("[1,1900,2027,4,1,1,0,0,[[0,0],[40000,0]]]").unwrap()
    };
    let rect = key.rect();
    let bounds = [
        DVec2::from(rect.min_m),
        DVec2::from(rect.min_m) + rect.size_m,
    ];
    network.add(
        [quay, pier_tip],
        &stub,
        [120, 120, 120],
        bounds,
        Clearance::default(),
        None,
    );
    while network.pending() {
        network.step(&source, key, &mut survey);
    }
    assert_eq!(network.nodes.len(), 0); // drained cleanly
    assert!(survey.chunks.values().all(|c| c.freeways.is_empty()));
    // Verify low ramp stops at a level T-junction (degree 3 with level edge).
    let mut net = Network::default();
    let level_road: Road =
        serde_json::from_str("[2,1900,2027,4,1,0,0,0,[[0,0],[10000,0]]]").unwrap();
    net.add(
        [DVec2::new(0.0, 0.0), DVec2::new(30.0, 0.0)],
        &level_road,
        [100, 100, 100],
        bounds,
        Clearance::default(),
        None,
    );
    net.add(
        [DVec2::new(0.0, 0.0), DVec2::new(-30.0, 0.0)],
        &level_road,
        [100, 100, 100],
        bounds,
        Clearance::default(),
        None,
    );
    net.add(
        [DVec2::new(0.0, 0.0), DVec2::new(0.0, 30.0)],
        &level_road,
        [100, 100, 100],
        bounds,
        Clearance::default(),
        None,
    );
    net.seed(DVec2::new(0.0, 0.0), 1.0);
    net.step(&source, key, &mut survey);
    // Low ramp stopped at the level T-junction so the branch at (30, 0) stays on the ground.
    let at_end = survey
        .chunks
        .values()
        .flat_map(|c| {
            c.roads
                .iter()
                .map(|r| r.corners)
                .chain(c.freeways.iter().map(|s| s.corners))
        })
        .flatten()
        .filter(|p| (p.x - 30.0).abs() < 0.5)
        .collect::<Vec<_>>();
    assert!(!at_end.is_empty());
    assert!(at_end.iter().all(|p| (p.y - 10.23).abs() < 0.05));
}

#[test]
fn source_ground_road_matches_drawn_clearance_and_rise() {
    use crate::test_support::flat_source_at;
    use street_detail::Ground;
    let source = flat_source_at(0., 0., 10.);
    let p = DVec2::new(12.0, -7.0);
    let h = drawn_ground_m(&source.grid, &source.settings, p.x, p.y, 0);
    let c4 = drawn_ground_m(&source.grid, &source.settings, p.x, p.y, 4);
    let c5 = drawn_ground_m(&source.grid, &source.settings, p.x, p.y, 5);
    let expected = clamp_coarse_clearance(h, c4, c5) + ROAD_RISE;
    assert!((SourceGround(&source).road(p) - expected).abs() < 1e-6);
}

#[test]
fn footpath_bridge_emits_no_columns_and_stops_at_level_cross_paths() {
    use crate::test_support::flat_source_at;
    let source = flat_source_at(0., 0., 10.);
    let key = SettlementTileKey { ix: 0, iz: 0 };
    let rect = key.rect();
    let bounds = [
        DVec2::from(rect.min_m),
        DVec2::from(rect.min_m) + rect.size_m,
    ];
    let mut survey = Survey::default();
    let mut net = Network::default();
    let bridge: Road = serde_json::from_str("[1,1900,2027,2,1,1,0,0,[[0,0],[20000,0]]]").unwrap();
    let path: Road = serde_json::from_str("[2,1900,2027,2,1,0,0,0,[[0,0],[20000,0]]]").unwrap();
    let bridge = Road {
        crossing: 1,
        path: 1,
        width: 2.0,
        ..bridge
    };
    let path = Road {
        crossing: 0,
        path: 1,
        width: 2.0,
        ..path
    };
    net.add(
        [DVec2::new(0.0, 0.0), DVec2::new(20.0, 0.0)],
        &bridge,
        [144, 142, 136],
        bounds,
        Clearance::default(),
        None,
    );
    net.add(
        [DVec2::new(20.0, 0.0), DVec2::new(50.0, 0.0)],
        &path,
        [144, 142, 136],
        bounds,
        Clearance::default(),
        None,
    );
    net.add(
        [DVec2::new(20.0, 0.0), DVec2::new(20.0, 30.0)],
        &path,
        [144, 142, 136],
        bounds,
        Clearance::default(),
        None,
    );
    while net.pending() {
        net.step(&source, key, &mut survey);
    }
    assert!(
        survey
            .chunks
            .values()
            .flat_map(|c| c.freeways.iter())
            .all(|s| s.column.is_none()),
        "footpath bridge must not emit highway columns"
    );
    let far_end: Vec<_> = survey
        .chunks
        .values()
        .flat_map(|c| {
            c.roads
                .iter()
                .map(|r| r.corners)
                .chain(c.freeways.iter().map(|s| s.corners))
        })
        .flatten()
        .filter(|p| (p.x - 50.0).abs() < 0.5)
        .collect();
    assert!(!far_end.is_empty());
    assert!(
        far_end
            .iter()
            .all(|p| (p.y - (10.0 + PATH_ROAD_RISE)).abs() < 0.05),
        "level cross-path beyond junction stayed ground-level: {far_end:?}"
    );
}

#[test]
fn detached_all_wet_pier_fragment_is_dropped_and_multi_segment_pier_stays_flat() {
    use crate::test_support::flat_source_at;
    let source = flat_source_at(0., 0., -2.);
    let key = SettlementTileKey { ix: 0, iz: 0 };
    let rect = key.rect();
    let bounds = [
        DVec2::from(rect.min_m),
        DVec2::from(rect.min_m) + rect.size_m,
    ];
    let mut survey = Survey::default();
    let mut net = Network::default();
    let pier_edge: Road =
        serde_json::from_str("[1,1900,2027,2,1,1,0,0,[[0,0],[20000,0]]]").unwrap();
    let pier_edge = Road {
        crossing: 1,
        path: 1,
        width: 3.0,
        ..pier_edge
    };
    // Detached T-shaped pier out in water with no shore/dry-land anchor.
    net.add(
        [DVec2::new(0.0, 0.0), DVec2::new(20.0, 0.0)],
        &pier_edge,
        [144, 142, 136],
        bounds,
        Clearance::default(),
        None,
    );
    net.add(
        [DVec2::new(20.0, 0.0), DVec2::new(20.0, 15.0)],
        &pier_edge,
        [144, 142, 136],
        bounds,
        Clearance::default(),
        None,
    );
    net.add(
        [DVec2::new(20.0, 0.0), DVec2::new(20.0, -15.0)],
        &pier_edge,
        [144, 142, 136],
        bounds,
        Clearance::default(),
        None,
    );
    while net.pending() {
        net.step(&source, key, &mut survey);
    }
    assert!(
        survey
            .chunks
            .values()
            .all(|c| c.freeways.is_empty() && c.roads.is_empty()),
        "detached all-wet pier fragment should be dropped"
    );

    // Same T-shaped pier with surveyed shore stays at quay height (no raised overpass deck).
    let mut net2 = Network::default();
    let mut survey2 = Survey::default();
    Arc::make_mut(&mut survey2.shore).insert_with(
        [
            DVec2::new(-5.0, -20.0),
            DVec2::new(30.0, -20.0),
            DVec2::new(15.0, 25.0),
        ],
        0.8,
    );
    for seg in [
        [DVec2::new(0.0, 0.0), DVec2::new(20.0, 0.0)],
        [DVec2::new(20.0, 0.0), DVec2::new(20.0, 15.0)],
        [DVec2::new(20.0, 0.0), DVec2::new(20.0, -15.0)],
    ] {
        net2.add(
            seg,
            &pier_edge,
            [144, 142, 136],
            bounds,
            Clearance::default(),
            None,
        );
    }
    while net2.pending() {
        net2.step(&source, key, &mut survey2);
    }
    assert!(
        survey2.chunks.values().all(|c| c.freeways.is_empty()),
        "multi-segment T-shaped waterfront pier must stay at quay height, not lifted as a bridge"
    );
}

/// The mapped path up to City Hall's ramp, which the model draws, stood in the square as a brick
/// ramp to nowhere (render, 2026-12-31). A path on the flat there is still laid.
#[test]
fn no_path_climbs_to_a_landmarks_own_bridge() {
    let source = crate::test_support::flat_source_at(43.652459, -79.383772, 90.);
    let square = (source.works.landmarks())
        .find(|p| p.entry.id == "toronto-nathan-phillips-square")
        .unwrap();
    let way: Road = serde_json::from_str("[1,1900,2027,2,1,0,0,0,[[0,0],[20000,0]]]").unwrap();
    let way = Road { path: 1, ..way };
    let drawn = |points: [DVec2; 3]| {
        let mut net = Network::default();
        let rim = DVec2::splat(200.);
        for (k, ends) in points.windows(2).enumerate() {
            let crossing = k as u8;
            net.add(
                [ends[0], ends[1]],
                &Road {
                    crossing,
                    ..way.clone()
                },
                [144, 142, 136],
                [square.centre - rim, square.centre + rim],
                Clearance::default(),
                None,
            );
        }
        let mut survey = Survey::default();
        let key = SettlementTileKey::containing(points[1]);
        while net.pending() {
            net.step(&source, key, &mut survey);
        }
        let chunks = || survey.chunks.values();
        (
            chunks().map(|c| c.roads.len()).sum::<usize>(),
            chunks().map(|c| c.freeways.len()).sum::<usize>(),
        )
    };
    let inside = [-60., -10., 20.].map(|x| square.point(x, 0.));
    let (flat, raised) = drawn(inside);
    assert!(flat > 0 && raised == 0, "{flat} {raised}");
    let outside = [-60., -10., 20.].map(|x| square.point(x, 120.));
    assert!(drawn(outside).1 > 0);
}

/// A footbridge that ends at an escalator's foot comes down to it: Hong Kong's walkways hung
/// 3 m over the escalators between them (render, 2026-12-27).
#[test]
fn a_footbridge_comes_down_to_an_escalator() {
    let mut source = crate::test_support::flat_source_at(0., 0., 10.);
    let key = SettlementTileKey { ix: 0, iz: 0 };
    let lo = DVec2::from(key.rect().min_m);
    let bridge: Road = serde_json::from_str("[1,1900,2027,2,1,1,0,0,[[0,0],[20000,0]]]").unwrap();
    let bridge = Road { path: 1, ..bridge };
    let heights = |source: &SettlementSource| {
        let mut survey = Survey::default();
        let mut net = Network::default();
        let [a, b, c] = [10., 40., 70.].map(|x| DVec2::new(x, 20.));
        for ends in [[a, b], [b, c]] {
            let bounds = [lo, lo + key.rect().size_m];
            net.add(
                ends,
                &bridge,
                [144, 142, 136],
                bounds,
                Clearance::default(),
                None,
            );
        }
        while net.pending() {
            net.step(source, key, &mut survey);
        }
        [a, b, c].map(|p| {
            let slabs = survey.chunks.values().flat_map(|k| {
                let roads = k.roads.iter().map(|r| r.corners);
                roads.chain(k.freeways.iter().map(|s| s.corners))
            });
            let near = slabs
                .flatten()
                .filter(|q| (f64::from(q.x) - p.x).abs() < 0.5);
            near.map(|q| q.y - 10.).fold(f32::MIN, f32::max)
        })
    };
    assert!(heights(&source).iter().all(|&h| f64::from(h) > PATH_LIFT));
    // An escalator climbs away to the south from the first bridge's end.
    source.escalators = [timefly_core::transport::aerial::Footprint {
        centre: DVec2::new(10., 36.),
        axis: DVec2::X,
        half: DVec2::new(0.8, 14.),
    }]
    .into();
    let [foot, middle, end] = heights(&source);
    assert!(foot < 0.5, "{foot}");
    assert!([middle, end].iter().all(|&h| f64::from(h) > PATH_LIFT));
}
