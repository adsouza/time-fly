//! Present-day motorway and trunk profiles. The bake solves relative heights
//! on connected ways. Clip only afterwards so streaming can't reset a grade.
use super::openings::{Carriageway, Opening, standing};
use super::*;
use timefly_core::flight::obstacles::{Obstacle, SlabBottom};
use timefly_core::settlement::OrientedRect;
use timefly_core::transport::trucks;

const MOTORWAY: u8 = 8;
const RAMP: u8 = 16;
const TWO_WAY: u8 = 32;

#[derive(Clone)]
pub struct Profile {
    flags: u8,
    // Fifths of a metre above the local surface, one per original vertex.
    heights: [u8; 32],
    cuts: [i8; 2],
}

pub fn read_profiles(mut bytes: &[u8], roads: &mut [Road]) -> std::io::Result<()> {
    let bad = std::io::ErrorKind::InvalidData;
    while !bytes.is_empty() {
        let [index, flags, rest @ ..] = bytes else {
            return Err(bad.into());
        };
        let road = roads.get_mut(usize::from(index & 127)).ok_or(bad)?;
        if *flags >= 128 || road.freeway.is_some() || road.path != 0 || road.crossing > 1 {
            return Err(bad.into());
        }
        bytes = rest;
        let cuts = if flags & 64 != 0 {
            let [a, b, tail @ ..] = bytes else {
                return Err(bad.into());
            };
            bytes = tail;
            [*a as i8, *b as i8]
        } else {
            [0; 2]
        };
        let mut heights = [0; 32];
        if index & 128 != 0 {
            let (values, tail) = bytes.split_at_checked(road.points.len()).ok_or(bad)?;
            heights[..values.len()].copy_from_slice(values);
            bytes = tail;
        }
        if heights[..road.points.len()]
            .iter()
            .any(|h| *h < (flags & 7) * 32)
        {
            return Err(bad.into());
        }
        road.freeway = Some(Box::new(Profile {
            flags: *flags,
            cuts,
            heights,
        }));
    }
    Ok(())
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Span {
    pub corners: [Vec3; 4],
    pub(crate) lanes: u8,
    pub(crate) colour: [u8; 3],
    pub(crate) two_way: bool,
    pub(crate) station: f32,
    pub(crate) length: f32,
    pub(crate) deck: bool,
    pub(crate) parapets: bool,
    /// Where its parapets and edge lines are left out: on another road's surface.
    pub(crate) openings: Vec<Opening>,
    /// The lifts over the ground at its start and end.
    pub(crate) lifts: [f32; 2],
    pub(crate) column: Option<Column>,
}

// The shaft extends to the bed, but the level used to reject columns
// crossing a lower road is measured above the surface (including water).
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Column {
    pub top: Vec3,
    pub floor: f32,
    pub lift: f32,
}

// Intersect the two offset edges at a bend. Limit the mitre at hairpins.
pub fn join(axis: DVec2, neighbour: Option<DVec2>, cut: i8) -> DVec2 {
    let Some(other) = neighbour else {
        return axis.perp() + axis * (f64::from(cut) / 64.);
    };
    let dot = axis.dot(other);
    if dot < -0.5 {
        axis.perp()
    } else {
        (axis + other).perp() / (1. + dot)
    }
}

impl Profile {
    fn lanes(&self) -> u8 {
        match (
            self.flags & RAMP != 0,
            self.flags & MOTORWAY != 0,
            self.flags & TWO_WAY != 0,
        ) {
            (true, _, false) => 1,
            (false, true, true) => 4,
            (false, true, false) => 3,
            _ => 2,
        }
    }

    fn half_width(&self) -> f64 {
        match self.lanes() {
            1 => 3.,
            2 => 4.25,
            3 => 6.,
            _ => 7.75,
        }
    }

    fn reserve(&self, survey: &mut Survey, a: DVec2, b: DVec2, normal: DVec2, lifts: [f64; 2]) {
        let width = self.half_width();
        // Keep manufactured lots and access lanes out of the spaces between
        // ramps. This extra buffer must never suppress a surveyed building.
        let margin = if self.flags & RAMP != 0 {
            34.
        } else if self.flags & MOTORWAY != 0 {
            15.
        } else {
            3.
        };
        let strip = |w| {
            let s = normal * w;
            [[a + s, b - s, a - s], [a + s, b + s, b - s]]
        };
        let exclusion = Arc::make_mut(&mut survey.generated_only);
        for tri in strip(width + margin) {
            exclusion.insert(tri);
        }
        if lifts[0].max(lifts[1]) == 0. {
            for tri in strip(width) {
                Arc::make_mut(&mut survey.ground).insert(tri);
            }
        }
    }

    fn levels(
        &self,
        survey: &mut Survey,
        a: DVec2,
        b: DVec2,
        normal: DVec2,
        rise: impl Fn(DVec2) -> f64,
    ) {
        let side = normal * self.half_width();
        let steps = (a.distance(b) / 12.).ceil().max(1.) as usize;
        for i in 0..steps {
            let u = a.lerp(b, i as f64 / steps as f64);
            let v = a.lerp(b, (i + 1) as f64 / steps as f64);
            let lift = rise((u + v) * 0.5) as f32;
            let tri1 = [u + side, v - side, u - side];
            let tri2 = [u + side, v + side, v - side];
            let levels = Arc::make_mut(&mut survey.freeway_levels);
            levels.insert_with(tri1, -lift);
            levels.insert_with(tri2, -lift);
            if lift > 0.3 {
                let viaducts = Arc::make_mut(&mut survey.viaduct_levels);
                viaducts.insert_with(tri1, lift);
                viaducts.insert_with(tri2, lift);
            }
        }
    }

    pub fn project(
        &self,
        source: &SettlementSource,
        key: SettlementTileKey,
        survey: &mut Survey,
        network: &mut Network,
        road: &Road,
        local: impl Fn([i32; 2]) -> Option<DVec2>,
    ) {
        let rect = key.rect();
        let lo = DVec2::from(rect.min_m);
        let hi = lo + rect.size_m;
        let mut points: Vec<_> = road.points.iter().copied().map(local).collect();
        let mut heights = self.heights;
        if self.flags & MOTORWAY != 0 {
            for site in source.works.landmarks().filter(|p| {
                matches!(
                    p.entry.id.as_str(),
                    "crossing-akashi" | "crossing-oresund" | "crossing-sheikh-zayed"
                )
            }) {
                for (p, h) in points.iter_mut().zip(&mut heights) {
                    if let Some(p) = p {
                        let d = *p - site.centre;
                        let (x, z) = (d.dot(site.axis), d.dot(site.axis.perp()));
                        if let Some((lateral, lift)) =
                            motorway_end(&site.entry.id, x, z, f64::from(*h) * 0.2)
                        {
                            *p = site.point(x, lateral);
                            *h = (lift * 5.).round() as u8;
                        }
                    }
                }
            }
        }
        let direction = |i: usize| (*points.get(i + 1)?.as_ref()? - points[i]?).try_normalize();
        let mut station = 0.;
        for (i, pair) in points.array_windows::<2>().enumerate() {
            let ([Some(start), Some(end)], Some(axis)) = (*pair, direction(i)) else {
                continue;
            };
            let length = start.distance(end);
            let base = station;
            station += length;
            let Some((a, b)) = clip(start, end, lo - SITE_REACH_M, hi + SITE_REACH_M) else {
                continue;
            };
            let [h0, h1] = [heights[i], heights[i + 1]].map(|h| f64::from(h) * 0.2);
            let along = |p: DVec2| (p - start).dot(axis);
            let rise = |p| h0 + (h1 - h0) * (along(p) / length);
            self.reserve(survey, a, b, axis.perp(), [rise(a), rise(b)]);
            // Trunk streets can still supply a frontage. Freeways and their
            // slip roads never supply one, including at ground level.
            if self.flags & (MOTORWAY | RAMP) == 0 && h0.max(h1) == 0. {
                Arc::make_mut(&mut survey.streets).insert(road.id, a, b, self.half_width());
            }
            network.profile(Segment {
                clearance: Clearance::road([road.points[i], road.points[i + 1]], length),
                start,
                end,
                fitted: heights[i..=i + 1] != self.heights[i..=i + 1],
                lifts: [h0, h1],
                base,
                normal_a: join(axis, i.checked_sub(1).and_then(direction), self.cuts[0]),
                normal_b: join(axis, direction(i + 1), self.cuts[1]),
                trucks: self.flags & (MOTORWAY | RAMP) != 0 && !trucks::banned(road.id),
                profile: self.clone(),
            });
        }
    }
}

// The surveyed motorway already has ramps. At these three landings the
// modelled terrain includes the same embankment. Fit shared vertices in
// the model frame before computing joins, reservations and grade seeds.
fn motorway_end(id: &str, x: f64, z: f64, lift: f64) -> Option<(f64, f64)> {
    match id {
        "crossing-oresund"
            if (3700. ..4600.).contains(&x) && (z + 0.000022 * x * x).abs() < 40. =>
        {
            Some((z, 0.))
        }
        "crossing-sheikh-zayed" if x.abs() < 540. && z.abs() < 25. => {
            let run = (x.abs() - 450.).max(0.);
            let lane = z.signum() * 12.;
            Some((
                lane + (z - lane) * (run / 85.).min(1.),
                lift.min(grades::GRADE * run),
            ))
        }
        "crossing-akashi" => {
            // The simplified Awaji ramp curves away from the straight deck
            // 200 m early. Bring both carriageways across together and ease
            // back to the mapped alignment on land.
            let run = -2380. - x;
            let centre = 82. + 0.55 * run;
            if !(-160. ..280.).contains(&run) || (z - centre).abs() > 32. {
                return None;
            }
            let t = (run / 280.).clamp(0., 1.);
            Some((z - centre * (1. - t * t * (3. - 2. * t)), 0.))
        }
        _ => None,
    }
}

// Keep the baked profile as a lower bound. Connected ordinary bridges can
// raise a junction after this segment's frame has already been read.
#[derive(Clone)]
pub struct Segment {
    pub start: DVec2,
    pub end: DVec2,
    pub lifts: [f64; 2],
    fitted: bool,
    pub clearance: Clearance,
    base: f64,
    normal_a: DVec2,
    normal_b: DVec2,
    /// Whether trucks may drive here ([`trucks`]).
    trucks: bool,
    profile: Profile,
}

fn is_shallow_coastal(
    shore: &timefly_core::settlement::city::survey::SurveyGround<f32>,
    p: DVec2,
    lift: f32,
    water_depth: f32,
) -> bool {
    lift < 0.1 && water_depth > -0.3 && water_depth <= 1.5 && !shore.near(p.x, p.y, 0.)
}

fn crossing_contains(id: &str, x: f64) -> bool {
    match id {
        "crossing-akashi" => (-2379. ..2899.).contains(&x),
        "crossing-oresund" => (-3539. ..4269.).contains(&x),
        "crossing-sheikh-zayed" => x.abs() < 420.,
        _ => true,
    }
}

fn covered_by_landmark(
    source: &SettlementSource,
    fitted: bool,
    u: DVec2,
    v: DVec2,
    axis: DVec2,
    mid_rise: f64,
) -> bool {
    let mid = (u + v) * 0.5;
    if fitted {
        // Retain the panel straddling the abutment. The model ends
        // inside its clearance box and midpoint clipping leaves a gap.
        source.works.landmarks().any(|p| {
            follows_deck(p, mid, axis)
                && crossing_contains(&p.entry.id, (u - p.centre).dot(p.axis))
                && crossing_contains(&p.entry.id, (v - p.centre).dot(p.axis))
        })
    } else {
        mid_rise > 0. && landmark_span(source, mid, axis)
    }
}

impl Segment {
    pub fn lanes(&self) -> u8 {
        self.profile.lanes()
    }

    pub fn is_ramp(&self) -> bool {
        self.profile.flags & RAMP != 0
    }

    pub fn two_way(&self) -> bool {
        self.profile.flags & TWO_WAY != 0
    }

    pub fn draw(
        self,
        source: &SettlementSource,
        key: SettlementTileKey,
        survey: &mut Survey,
        solved: [f64; 2],
    ) {
        let Self {
            start,
            end,
            lifts: [h0, h1],
            fitted,
            clearance,
            base,
            normal_a,
            normal_b,
            trucks,
            profile,
        } = self;
        let rect = key.rect();
        let lo = DVec2::from(rect.min_m);
        let hi = lo + rect.size_m;
        let length = start.distance(end);
        let axis = (end - start) / length;
        let along = |p: DVec2| (p - start).dot(axis).clamp(0., length);
        let rise = |p| {
            let t = along(p);
            (h0 + (h1 - h0) * t / length)
                .max(solved[0] - grades::GRADE * t)
                .max(solved[1] - grades::GRADE * (length - t))
                .max(clearance.at(t / length))
        };
        let margin = profile.half_width() + 2.;
        if let Some((a, b)) = clip(start, end, lo - margin, hi + margin) {
            profile.levels(survey, a, b, axis.perp(), rise);
        }
        let side = |p| normal_a.lerp(normal_b, along(p) / length) * profile.half_width();
        let one_way = profile.flags & TWO_WAY == 0;
        Carriageway::note(survey, [start, end], [lo, hi], side, rise, one_way);
        if !survey.detail.chunks() {
            return;
        }
        let Some((a, b)) = clip(start, end, lo, hi) else {
            return;
        };
        let ground = |p: DVec2| drawn_ground_m(&source.grid, &source.settings, p.x, p.y, 0);
        // Bias coplanar ramps slightly below mainlines to stop z-fighting, while preserving exact
        // vertical joins where a ramp meets a solved bridge abutment.
        let ramp_bias = if profile.flags & RAMP != 0 && solved[0] <= 0.01 && solved[1] <= 0.01 {
            -0.04
        } else {
            0.0
        };
        let section = |p: DVec2| {
            let side = side(p);
            let lift = rise(p) as f32;
            let centre_h = ground(p);
            let water_level = blended_surface_m(&source.grid, p.x, p.y);
            let water_depth = water_level - blended_height_m(&source.grid, p.x, p.y);
            let shallow_wet = is_shallow_coastal(&survey.shore, p, lift, water_depth);
            let grade = centre_h.max(water_level);
            [p + side, p - side].map(|v| {
                // Smooth side-to-centre ground sampling along steep bluffs when elevated.
                let raw_h = ground(v);
                let h = if lift > 0. {
                    raw_h.clamp(centre_h - 1.5, centre_h + 1.5)
                } else {
                    raw_h
                };
                let shore = survey.shore.height_near(v.x, v.y, 5.).unwrap_or(h);
                let mut y = h.max(shore).lerp(grade, lift.clamp(0., 1.)) + lift + 0.23 + ramp_bias;
                if shallow_wet {
                    y = y.max(water_level + 0.55);
                }
                Vec3::new(v.x as f32, y, v.y as f32)
            })
        };
        let steps = (a.distance(b) / 14.).ceil().max(1.) as usize;
        let mut lanes = Lanes::new(&profile, trucks);
        for j in 0..steps {
            let u = a.lerp(b, j as f64 / steps as f64);
            let v = a.lerp(b, (j + 1) as f64 / steps as f64);
            let mid = (u + v) * 0.5;
            let mid_rise = rise(mid);
            if covered_by_landmark(source, fitted, u, v, axis, mid_rise) {
                lanes.add([u, v], [[0.; 2]; 2], true);
                continue;
            }
            let water_depth = blended_surface_m(&source.grid, mid.x, mid.y)
                - blended_height_m(&source.grid, mid.x, mid.y);
            if mid_rise < 0.1 && water_depth > 1.5 && !survey.shore.near(mid.x, mid.y, 0.) {
                continue;
            }
            let shallow_wet = is_shallow_coastal(&survey.shore, mid, mid_rise as f32, water_depth);
            let [a0, a1] = section(u);
            let [b0, b1] = section(v);
            lanes.add([u, v], [[a0.y, a1.y], [b0.y, b1.y]], false);
            let at = base + along(u);
            let len = u.distance(v);
            let next = (16. - at).rem_euclid(32.);
            let column = if next < len && rise(u + axis * next) > 3. {
                let p = u + axis * next;
                let top = (a0 + a1).lerp(b0 + b1, (next / len) as f32) * 0.5;
                Some(Column {
                    top,
                    floor: ground(p),
                    lift: rise(p) as f32,
                })
            } else {
                None
            };
            let cell = (mid / CHUNK_M).floor().as_ivec2();
            Arc::make_mut(&mut survey.chunks)
                .entry((cell.x, cell.y))
                .or_default()
                .freeways
                .push(Span {
                    corners: [a0, b0, b1, a1],
                    lanes: profile.lanes(),
                    colour: crate::roads::FREEWAY,
                    two_way: profile.flags & TWO_WAY != 0,
                    station: at as f32,
                    length: len as f32,
                    deck: rise(u).max(rise(v)) > 0.01 || shallow_wet,
                    parapets: true,
                    openings: Vec::new(),
                    lifts: [rise(u) as f32, rise(v) as f32],
                    column,
                });
        }
        Arc::make_mut(&mut survey.highways).append(&mut lanes.finish());
    }
}

/// Gathers the panels of a segment that trucks can drive along ([`Survey::highways`]).
struct Lanes {
    drivable: bool,
    now: trucks::Stretch,
    done: Vec<trucks::Stretch>,
}

impl Lanes {
    fn new(profile: &Profile, drivable: bool) -> Self {
        Self {
            drivable,
            now: trucks::Stretch {
                points: Vec::new(),
                half_m: profile.half_width() as f32,
                lanes: profile.lanes(),
                two_way: profile.flags & TWO_WAY != 0,
                ramp: profile.flags & RAMP != 0,
                deck: false,
            },
            done: Vec::new(),
        }
    }

    /// Adds the panel from `ends[0]` to `ends[1]`, with the heights of its right and left edges
    /// there. A landmark carries a `deck` one itself.
    fn add(&mut self, ends: [DVec2; 2], heights: [[f32; 2]; 2], deck: bool) {
        if !self.drivable {
            return;
        }
        let point = |k: usize| {
            let ([x, z], [right, left]) = (ends[k].as_vec2().to_array(), heights[k]);
            [x, z, right, left]
        };
        let start = point(0);
        let goes_on =
            self.now.deck == deck && self.now.points.last().is_some_and(|p| p[..2] == start[..2]);
        if !goes_on {
            self.cut();
            self.now.deck = deck;
            self.now.points.push(start);
        }
        self.now.points.push(point(1));
    }

    fn cut(&mut self) {
        let points = std::mem::take(&mut self.now.points);
        if !points.is_empty() {
            self.done.push(trucks::Stretch {
                points,
                ..self.now.clone()
            });
        }
    }

    fn finish(mut self) -> Vec<trucks::Stretch> {
        self.cut();
        self.done
    }
}

// All road frames and mapped footprints must have arrived before testing columns.
pub fn check_columns(survey: &mut Survey) {
    let levels = std::mem::take(&mut survey.freeway_levels);
    if levels.is_empty() {
        return;
    }
    for chunk in Arc::make_mut(&mut survey.chunks).values_mut() {
        for span in &mut chunk.freeways {
            if let Some(Column { top, lift, .. }) = span.column {
                let x = f64::from(top.x);
                let z = f64::from(top.z);
                if levels
                    .height_near(x, z, 2.5)
                    .is_some_and(|neg| -neg + 1.8 < lift)
                    || survey.blocks.overlaps(&OrientedRect {
                        centre: [x, z],
                        half: [1.6; 2],
                        yaw: 0.,
                    })
                {
                    span.column = None;
                }
            }
        }
    }
}

impl Span {
    pub fn ordinary(corners: [Vec3; 4], colour: [u8; 3], column: Option<Column>) -> Self {
        Self {
            corners,
            colour,
            column,
            lanes: 0,
            two_way: false,
            station: 0.,
            length: 0.,
            deck: true,
            parapets: true,
            openings: Vec::new(),
            lifts: [0.; 2],
        }
    }

    pub fn with_lifts(mut self, lifts: [f64; 2]) -> Self {
        self.lifts = lifts.map(|h| h as f32);
        self
    }

    pub fn with_parapets(mut self, parapets: bool) -> Self {
        self.parapets = parapets;
        self
    }

    /// The road surface it draws.
    pub fn carriageway(&self) -> Carriageway {
        Carriageway {
            corners: self.corners.map(|p| p.as_dvec3().xz()),
            lifts: self.lifts,
            one_way: self.lanes > 0 && !self.two_way,
        }
    }

    // One set of vertices for the mesh, the fly and the chase camera.
    // Keep the triangle split even on twisted sections at a bend.
    fn slab(
        mesh: &mut Builder,
        obstacles: &mut Vec<Obstacle>,
        top: [Vec3; 4],
        depth_m: f32,
        offset: Vec3,
    ) {
        let bottom = top.map(|p| p - Vec3::Y * depth_m);
        mesh.add(
            &[bottom[3], bottom[2], bottom[1], bottom[0]],
            &[[0, 1, 3], [1, 2, 3]],
        );
        for (a, b) in [(0, 1), (2, 3), (1, 2), (3, 0)] {
            mesh.add(
                &[top[a], bottom[a], bottom[b], top[b]],
                &[[0, 1, 2], [0, 2, 3]],
            );
        }
        for indices in [[0, 1, 2], [0, 2, 3]] {
            let mut tri = indices.map(|i| top[i] + offset);
            let area = (tri[1] - tri[0]).cross(tri[2] - tri[0]).y;
            if area.abs() < 1e-6 {
                continue;
            }
            if area < 0. {
                tri.swap(1, 2);
            }
            obstacles.push(Obstacle::Slab {
                top: tri,
                bottom: SlabBottom::Depth(depth_m),
            });
        }
    }

    pub fn draw(
        &self,
        origin: DVec2,
        meshes: &mut HashMap<[u8; 3], Builder>,
        concrete: &mut Builder,
        obstacles: &mut Vec<Obstacle>,
    ) -> Option<columns::Support> {
        let mut support = None;
        let offset = Vec3::new(origin.x as f32, 0., origin.y as f32);
        let p = self.corners.map(|p| p - offset);
        let quad = |b: &mut Builder, p: [Vec3; 4]| b.add(&p, &[[0, 1, 2], [0, 2, 3]]);
        quad(meshes.entry(self.colour).or_default(), p);
        let ribbon = |left: f32, right: f32| {
            [
                p[0].lerp(p[3], left),
                p[1].lerp(p[2], left),
                p[1].lerp(p[2], right),
                p[0].lerp(p[3], right),
            ]
        };
        let width = p[0].distance(p[3]).max(1.);
        if self.deck {
            let depth = if self.lanes == 0 {
                if width <= 2.5 {
                    0.22
                } else {
                    (width * 0.14).clamp(0.4, 1.)
                }
            } else {
                1.
            };
            Self::slab(concrete, obstacles, p, depth, offset);
            if self.parapets {
                let w = (0.31 / width).min(0.10);
                for (side, [a, b, c, d]) in [(0, ribbon(0., w)), (1, ribbon(1. - w, 1.))] {
                    for [u, v] in standing(&self.openings, side) {
                        let cap = [a.lerp(b, u), a.lerp(b, v), d.lerp(c, v), d.lerp(c, u)]
                            .map(|v| v + Vec3::Y * 0.91);
                        quad(concrete, cap);
                        Self::slab(concrete, obstacles, cap, 0.91, offset);
                    }
                }
            }
            if let Some(Column { top, floor, .. }) = self.column {
                let axis = (p[0] - p[3]).normalize_or(Vec3::X);
                support = Some(columns::Support::new(
                    top,
                    floor,
                    width,
                    depth,
                    (-axis.z).atan2(axis.x),
                ));
            }
        }
        if self.lanes == 0 {
            return support;
        }
        let paint = meshes.entry([224, 220, 202]).or_default();
        let mut stripe = |at: f32, radius: f32, start: f32, end: f32| {
            let [a, b, c, d] = ribbon(at - radius / width, at + radius / width);
            let u = start / self.length;
            let v = end / self.length;
            quad(
                paint,
                [a.lerp(b, u), a.lerp(b, v), d.lerp(c, v), d.lerp(c, u)]
                    .map(|p| p + Vec3::Y * 0.055),
            );
        };
        for (side, edge) in [(0, 0.58 / width), (1, 1. - 0.58 / width)] {
            for [u, v] in standing(&self.openings, side) {
                stripe(edge, 0.105, u * self.length, v * self.length);
            }
        }
        for lane in 1..self.lanes {
            let at = f32::from(lane) / f32::from(self.lanes);
            if self.two_way && lane * 2 == self.lanes {
                stripe(at, 0.18, 0., self.length);
                continue;
            }
            let mut d = -self.station.rem_euclid(10.);
            while d < self.length {
                if d + 3.5 > 0. {
                    stripe(at, 0.105, d.max(0.), (d + 3.5).min(self.length));
                }
                d += 10.;
            }
        }
        support
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(flags: u8) -> Profile {
        Profile {
            flags,
            cuts: [0; 2],
            heights: [0; 32],
        }
    }

    #[test]
    fn fitted_carriageways_reach_their_own_banks_at_grade() {
        for sign in [-1., 1.] {
            assert_eq!(
                motorway_end("crossing-sheikh-zayed", sign * 445., sign * 18., 6.4),
                Some((sign * 12., 0.))
            );
            assert_eq!(
                motorway_end("crossing-sheikh-zayed", sign * 600., sign * 18., 6.4),
                None
            );
        }
        assert_eq!(
            motorway_end("crossing-oresund", 4293., -410., 20.4),
            Some((-410., 0.))
        );
        assert_eq!(motorway_end("crossing-oresund", 4293., -350., 20.4), None);
        assert_eq!(
            motorway_end("crossing-akashi", -2380., 89., 6.4),
            Some((7., 0.))
        );
        assert_eq!(motorway_end("crossing-akashi", -2380., -89., 6.4), None);
    }

    #[test]
    fn sparse_profile_keeps_coordinates_and_checks_both_variable_fields() {
        let mut data = b"MR2\x06\x00".to_vec();
        data.extend([128, 64 | MOTORWAY | 2, 255, 7, 64, 65]);
        data.push(1);
        data.extend(42_u64.to_le_bytes());
        data.extend(12_f64.to_le_bytes());
        data.extend([1, 1, 0, 0, 2]);
        data.extend([1, 2, 0, 0, 0, 0, 0, 0, 3, 4, 0, 0, 0, 0, 0, 0]);
        let rows = decode(&data).unwrap();
        let f = rows[0].freeway.as_ref().unwrap();
        assert_eq!(rows[0].points, [[1, 3], [3, 7]]);
        assert_eq!(f.cuts, [-1, 7]);
        assert_eq!(f.heights[..2], [64, 65]);
        for end in 0..data.len() {
            assert!(decode(&data[..end]).is_err());
        }
        for (i, v) in [(5, 129), (6, 128), (9, 31), (3, 3), (3, 5)] {
            let mut bad = data.clone();
            bad[i] = v;
            assert!(decode(&bad).is_err());
        }
    }

    #[test]
    fn split_bends_meet_and_slip_roads_protect_generated_lots_only() {
        let a = DVec2::X;
        let b = DVec2::new(0.6, 0.8);
        let normal = join(a, Some(b), 0);
        assert!(normal.distance(join(a, None, -32)) < 1e-8);
        assert!(normal.distance(join(b, None, 32)) < 1e-8);
        let ramp = profile(MOTORWAY | RAMP);
        let trunk = profile(0);
        let freeway = profile(MOTORWAY);
        assert_eq!([ramp.lanes(), trunk.lanes(), freeway.lanes()], [1, 2, 3]);
        assert!(
            ramp.half_width() < trunk.half_width() && trunk.half_width() < freeway.half_width()
        );
        let mut survey = Survey::default();
        ramp.reserve(&mut survey, DVec2::ZERO, 100. * a, DVec2::Y, [0.; 2]);
        assert!(survey.ground.near(25., 1., 0.1));
        assert!(!survey.ground.near(25., 18., 0.1));
        assert!(survey.generated_only.near(25., 18., 0.1));
        assert!(!survey.generated_only.near(25., 55., 0.1));
    }

    #[test]
    fn rail_clearance_reaches_both_renderers_and_leaves_historical_roads_alone() {
        use crate::test_support::flat_source_at;
        use timefly_core::deep_time::YearsBp;
        // The long, raised segment northwest of Grandview Cut crosses both
        // tracks about three quarters of the way along its length.
        for (year, profiled) in [(2026, false), (2026, true), (1900, false)] {
            let mut source = flat_source_at(49.267, -123.079, 30.);
            Arc::make_mut(&mut source.grid).spec.snapshot = YearsBp::of_year(year);
            let key = SettlementTileKey { ix: 0, iz: 0 };
            let mut road: Road = serde_json::from_str(
                "[4742009302,1900,2027,9,1,1,0,0,
                  [[-1230774361,492660333],[-1230774575,492654137]]]",
            )
            .unwrap();
            if profiled {
                let mut deck = profile(MOTORWAY | 1);
                deck.heights[..2].fill(32);
                road.freeway = Some(Box::new(deck));
            }
            let mut network = Network::default();
            let mut survey = Survey::default();
            road.project(&source, key, &mut survey, &mut network, false, None);
            while network.pending() {
                network.step(&source, key, &mut survey);
            }
            let high = survey
                .chunks
                .values()
                .flat_map(|chunk| &chunk.freeways)
                .flat_map(|span| span.corners)
                .map(|p| p.y)
                .reduce(f32::max)
                .unwrap();
            if year == 2026 {
                assert!(high > 44., "deck at {high}");
            } else {
                assert!((high - 36.63).abs() < 0.02);
            }
        }
    }

    #[test]
    fn a_profiled_ramp_meets_an_ordinary_bridge_in_either_frame_order() {
        use crate::test_support::flat_source_at;
        // On the Chongqing ramp the baked MR2 grade ends at zero,
        // on the first vertex of an ordinary bridge in a separate frame.
        let source = flat_source_at(0., 0., 30.);
        let key = SettlementTileKey { ix: 0, iz: 0 };
        let mut ramp: Road = serde_json::from_str(
            "[2354683462,1900,2027,6,1,0,0,0,[[1000,-1000],[8000,-1000],[10000,-1000]]]",
        )
        .unwrap();
        let mut ramp_profile = profile(RAMP);
        ramp_profile.heights[..3].copy_from_slice(&[32, 6, 0]);
        ramp.freeway = Some(Box::new(ramp_profile));
        let bridge: Road =
            serde_json::from_str("[2354683562,1900,2027,6,1,1,0,0,[[10000,-1000],[20000,-1000]]]")
                .unwrap();
        for rows in [[&ramp, &bridge], [&bridge, &ramp]] {
            let mut network = Network::default();
            let mut survey = Survey::default();
            for road in rows {
                road.project(&source, key, &mut survey, &mut network, false, None);
            }
            while network.pending() {
                network.step(&source, key, &mut survey);
            }
            let spans: Vec<_> = survey.chunks.values().flat_map(|c| &c.freeways).collect();
            let ramp_tip = spans
                .iter()
                .filter(|s| s.lanes == 1)
                .max_by(|a, b| a.corners[1].x.total_cmp(&b.corners[1].x))
                .unwrap();
            let bridge_start = spans
                .iter()
                .filter(|s| s.lanes == 0)
                .min_by(|a, b| a.corners[0].x.total_cmp(&b.corners[0].x))
                .unwrap();
            assert!((ramp_tip.corners[1].y - 36.63).abs() < 0.01);
            assert!(ramp_tip.corners[1].distance(bridge_start.corners[0]) < 0.01);
        }
    }

    #[test]
    fn elevated_columns_avoid_lower_decks_and_ground_streets() {
        let mut survey = Survey::default();
        let span = profile(MOTORWAY | 2);
        span.levels(&mut survey, DVec2::ZERO, DVec2::X * 100., DVec2::Y, |_| {
            12.8
        });
        for (x, lift) in [(20., 0.), (40., 6.4)] {
            span.levels(
                &mut survey,
                DVec2::new(x, -10.),
                DVec2::new(x, 10.),
                DVec2::X,
                |_| lift,
            );
        }
        survey.reserve_building(
            [
                DVec2::new(75., -5.),
                DVec2::new(85., -5.),
                DVec2::new(80., 5.),
            ],
            true,
        );
        let chunk = Arc::make_mut(&mut survey.chunks).entry((0, 0)).or_default();
        for x in [20., 40., 60., 80.] {
            let point = Vec3::new(x, 13.03, 0.);
            chunk.freeways.push(Span {
                openings: Vec::new(),
                lifts: [12.8; 2],
                corners: [
                    point + Vec3::Z * 6.,
                    point + Vec3::Z * 6. + Vec3::X * 12.,
                    point - Vec3::Z * 6. + Vec3::X * 12.,
                    point - Vec3::Z * 6.,
                ],
                station: 0.,
                length: 12.,
                lanes: 3,
                colour: [70, 74, 78],
                two_way: false,
                deck: true,
                parapets: true,
                column: Some(Column {
                    top: point,
                    floor: 0.,
                    lift: 12.8,
                }),
            });
        }
        check_columns(&mut survey);
        let spans = &survey.chunks[&(0, 0)].freeways;
        assert!(spans[0].column.is_none() && spans[1].column.is_none());
        assert!(spans[2].column.is_some());
        assert!(spans[3].column.is_none());
        assert!(survey.freeway_levels.is_empty());
        let mut colours = HashMap::new();
        let mut concrete = Builder::default();
        spans[2].draw(DVec2::ZERO, &mut colours, &mut concrete, &mut Vec::new());
        assert!(!concrete.is_empty());
        assert_eq!(colours.len(), 2);
        assert!(colours.values().all(|builder| !builder.is_empty()));
    }

    #[test]
    fn ordinary_span_without_parapets_omits_jersey_barriers() {
        let corners = [
            Vec3::new(0.0, 3.0, -2.0),
            Vec3::new(10.0, 3.0, -2.0),
            Vec3::new(10.0, 3.0, 2.0),
            Vec3::new(0.0, 3.0, 2.0),
        ];
        let mut meshes_a = HashMap::new();
        let mut concrete_with = Builder::default();
        let mut obs_with = Vec::new();
        Span::ordinary(corners, [90, 90, 90], None).draw(
            DVec2::ZERO,
            &mut meshes_a,
            &mut concrete_with,
            &mut obs_with,
        );
        let mut meshes_b = HashMap::new();
        let mut concrete_without = Builder::default();
        let mut obs_without = Vec::new();
        Span::ordinary(corners, [90, 90, 90], None)
            .with_parapets(false)
            .draw(
                DVec2::ZERO,
                &mut meshes_b,
                &mut concrete_without,
                &mut obs_without,
            );
        assert!(!concrete_without.is_empty());
        assert!(concrete_with.positions().len() > concrete_without.positions().len());
        assert!(obs_with.len() > obs_without.len());
    }

    #[test]
    fn narrow_footpath_deck_uses_thin_slab_depth() {
        let corners = [
            Vec3::new(0.0, 3.0, -0.8),
            Vec3::new(10.0, 3.0, -0.8),
            Vec3::new(10.0, 3.0, 0.8),
            Vec3::new(0.0, 3.0, 0.8),
        ];
        let mut meshes = HashMap::new();
        let mut concrete = Builder::default();
        Span::ordinary(corners, [144, 142, 136], None).draw(
            DVec2::ZERO,
            &mut meshes,
            &mut concrete,
            &mut Vec::new(),
        );
        let min_y = concrete
            .positions()
            .iter()
            .map(|p| p[1])
            .fold(f32::INFINITY, f32::min);
        assert!(((3.0 - 0.22) - min_y).abs() < 1e-4, "min_y={min_y}");
    }

    #[test]
    fn shallow_coastal_freeway_stays_dry_above_water() {
        let source = crate::test_support::flat_source_at(0., 0., -0.5);
        let key = SettlementTileKey { ix: 0, iz: 0 };
        let mut survey = Survey::default();
        let profile = Profile {
            flags: TWO_WAY | 4,
            cuts: [0; 2],
            heights: [0; 32],
        };
        let seg = Segment {
            start: DVec2::new(0.0, 0.0),
            end: DVec2::new(40.0, 0.0),
            lifts: [0.0, 0.0],
            clearance: Clearance::default(),
            normal_a: DVec2::new(0.0, 1.0),
            normal_b: DVec2::new(0.0, 1.0),
            trucks: true,
            profile,
            base: 0.0,
            fitted: false,
        };
        seg.clone().draw(&source, key, &mut survey, [0.0, 0.0]);
        let truckless = Segment {
            trucks: false,
            ..seg
        };
        let mut without = Survey::default();
        truckless.draw(&source, key, &mut without, [0.0, 0.0]);
        assert!(without.highways.is_empty());
        let [lane] = &survey.highways[..] else {
            panic!("one stretch for trucks: {:?}", survey.highways);
        };
        assert_eq!(lane.points.len(), 4);
        assert!(lane.two_way && !lane.ramp && !lane.deck);
        assert!(lane.points.iter().all(|p| p[2] >= 0.5 && p[3] >= 0.5));
        let spans: Vec<_> = survey
            .chunks
            .values()
            .flat_map(|c| c.freeways.iter())
            .collect();
        assert!(
            !spans.is_empty(),
            "shallow coastal freeway should not be notched"
        );
        for span in spans {
            assert!(
                span.deck,
                "shallow coastal freeway should render as a solid deck"
            );
            assert!(
                span.corners.iter().all(|c| c.y >= 0.5),
                "freeway corners must sit dry above sea level: {:?}",
                span.corners
            );
        }
    }

    #[test]
    fn crossing_contains_and_covered_by_landmark_match_bridge_bounds() {
        use crate::test_support::flat_source_at;

        assert!(crossing_contains("crossing-akashi", 0.));
        assert!(!crossing_contains("crossing-akashi", -2380.));
        assert!(!crossing_contains("crossing-akashi", 2900.));
        assert!(crossing_contains("crossing-oresund", 0.));
        assert!(!crossing_contains("crossing-oresund", -3540.));
        assert!(!crossing_contains("crossing-oresund", 4270.));
        assert!(crossing_contains("crossing-sheikh-zayed", 419.));
        assert!(!crossing_contains("crossing-sheikh-zayed", 420.));
        assert!(crossing_contains("crossing-other", 10_000.));

        let source = flat_source_at(0., 0., 30.);
        assert!(!covered_by_landmark(
            &source,
            true,
            DVec2::ZERO,
            DVec2::X * 10.,
            DVec2::X,
            0.
        ));
        assert!(!covered_by_landmark(
            &source,
            false,
            DVec2::ZERO,
            DVec2::X * 10.,
            DVec2::X,
            5.
        ));
        assert!(!covered_by_landmark(
            &source,
            false,
            DVec2::ZERO,
            DVec2::X * 10.,
            DVec2::X,
            0.
        ));
    }
}
