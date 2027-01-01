//! Dated yards, excavations and piers follow the terrain within each streamed tile.
use crate::prelude::*;
use std::{collections::HashMap, sync::Arc};
use timefly_core::deep_time::YearCe;
use timefly_core::maritime::harbours::{Shore, WaterAt, drawn_water_depth, mapped_shore};
use timefly_core::settlement::Building;
use timefly_core::settlement::architecture::Design;
use timefly_core::settlement::city::survey::SurveyGround;
use timefly_core::settlement::layout::{
    FORM_COURTYARD_HOUSE, FORM_HOUSE, FORM_SHELTER, MATERIAL_BAKED_BRICK,
};
use timefly_core::settlement::sites::drawn_water;
use timefly_core::terrain::swash::{SWASH_MAX_AMPLITUDE_M, swash_crest_m};
use timefly_core::terrain::{blended_surface_m, blended_water, drawn_ground_m};

use crate::quays::{self, DECK_M};
use crate::reach::SHORE_HEIGHT_M;
use crate::reach::SITE_REACH_M;
use crate::survey::{CHUNK_M, Survey, in_canal_city};
use crate::tile_types::{Band, SettlementSource, SettlementTileKey};
use timefly_geom::Builder;

/// A sawtooth hall and stack stand for an industrial-era works. Older uses keep their dated forms.
pub const FACTORY_FROM_CE: YearCe = YearCe(1800.);

/// Mapped land at pier entrances that can be lost to the coarse terrain mesh.
pub const PIER_SHORE: u8 = 18;

// Allow for water.wesl's distance-dependent depth bias in aerial views.
// Surveyed land ends a step below the deck at the last wet triangle.

#[derive(Debug, PartialEq, Eq)]
enum ShoreFace {
    Dry,
    Refine,
    Draw,
}

fn shore_face(
    wet: [bool; 3],
    longest_squared: f64,
    wet_centre: impl FnOnce() -> bool,
) -> ShoreFace {
    if !wet.contains(&true) && !wet_centre() {
        ShoreFace::Dry
    } else if wet.contains(&false) && longest_squared > 5. * 5. {
        // Limit overlap onto dry ground at the join without subdividing
        // the entire surveyed waterfront into five-metre triangles.
        ShoreFace::Refine
    } else {
        ShoreFace::Draw
    }
}

#[derive(Default, Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct FactoryZones {
    pub area: Arc<SurveyGround>,
    boundary: Arc<SurveyGround>,
}

impl FactoryZones {
    /// Drops the parcel-boundary index once building placement has finished.
    pub fn clear_boundary(&mut self) {
        self.boundary = Default::default();
    }

    #[cfg(test)]
    pub(crate) fn insert_boundary_for_test(&mut self, face: [DVec2; 3]) {
        Arc::make_mut(&mut self.boundary).insert(face);
    }

    #[cfg(test)]
    pub(crate) fn boundary_is_empty(&self) -> bool {
        self.boundary.is_empty()
    }

    /// Use a complete city plot. An edge inside the rectangle also detects a courtyard
    /// entirely enclosed by it. Internal triangulation and tile seams are not parcel edges.
    pub fn fit(&self, b: Building, band: Band, urban: bool) -> Option<(Building, Band)> {
        if !self.area.overlaps(&b.footprint) {
            return Some((b, band));
        }
        if !urban
            || matches!(band, Band::CityHouse | Band::Detached)
            || !matches!(b.form, FORM_HOUSE | FORM_COURTYARD_HOUSE | FORM_SHELTER)
            || crate::tile_types::city_landmark(&b)
            || self.boundary.overlaps(&b.footprint)
        {
            return None;
        }
        // The city fabric supplies both individual houses and their block. Seat one
        // production hall on the block and leave its loading yard around it.
        let mut footprint = b.footprint;
        if band == Band::CityBlock {
            footprint.half = [
                (footprint.half[0] * 0.8).min(32.),
                (footprint.half[1] * 0.75).min(18.),
            ];
        }
        let span = 2. * footprint.half[0].min(footprint.half[1]);
        Some((
            Building {
                height_m: (span as f32 * 0.85).clamp(7., 22.),
                material: MATERIAL_BAKED_BRICK,
                form: Design::Factory.form(),
                footprint,
            },
            Band::Any,
        ))
    }
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Surface {
    face: [Vec3; 3],
    // Surveyed banks use the region terrain material.
    colour: Option<[u8; 3]>,
}

impl Surface {
    pub fn draw(&self, origin: DVec2, meshes: &mut HashMap<[u8; 3], Builder>, shore: &mut Builder) {
        let offset = Vec3::new(origin.x as f32, 0., origin.y as f32);
        let mut face = self.face.map(|p| p - offset);
        let normal = (face[1] - face[0]).cross(face[2] - face[0]);
        if self.colour.is_none() && normal.y < 0. {
            face.swap(1, 2);
        }
        let mesh = match self.colour {
            Some(rgb) => meshes.entry(rgb).or_default(),
            None => shore,
        };
        mesh.add(&face, &[[0, 1, 2]]);
    }
}

// Sutherland-Hodgman clipping also bounds the reservation grid of a very large quarry.
fn clip(triangle: [DVec2; 3], lo: DVec2, hi: DVec2) -> Vec<[DVec2; 3]> {
    let mut poly = triangle.to_vec();
    for (axis, edge, sign) in [(0, lo.x, 1.), (0, hi.x, -1.), (1, lo.y, 1.), (1, hi.y, -1.)] {
        let mut next = Vec::new();
        let Some(mut a) = poly.last().copied() else {
            break;
        };
        for b in poly {
            let da = (a[axis] - edge) * sign;
            let db = (b[axis] - edge) * sign;
            if (da >= 0.) != (db >= 0.) {
                next.push(a.lerp(b, da / (da - db)));
            }
            if db >= 0. {
                next.push(b);
            }
            a = b;
        }
        poly = next;
    }
    (2..poly.len())
        .map(|i| [poly[0], poly[i - 1], poly[i]])
        .filter(|[a, b, c]| (*b - *a).perp_dot(*c - *a).abs() > 0.0001)
        .collect()
}

/// Sample the whole perimeter. A long straight quay can cross the shoreline
/// between two mapped vertices that are both farther than the shore search radius.
fn edge_shore(ring: &[DVec2], water: WaterAt) -> Option<Shore> {
    let edges = ring
        .iter()
        .copied()
        .zip(ring.iter().cycle().skip(1).copied());
    let length: f64 = edges.clone().map(|(a, b)| a.distance(b)).sum();
    let step = (length / 128.).max(40.);
    let mut next = 0.;
    for (a, b) in edges {
        let len = a.distance(b);
        while next < len {
            if let Some(s) = mapped_shore(water, a.lerp(b, next / len)) {
                return Some(s);
            }
            next += step;
        }
        next -= len;
    }
    None
}

#[allow(clippy::too_many_arguments)]
pub fn project(
    source: &SettlementSource,
    key: SettlementTileKey,
    survey: &mut Survey,
    form: u8,
    inactive: bool,
    mapped_area: bool,
    group: u64,
    rings: &[Vec<DVec2>],
    flat: &[DVec2],
    triangles: &[[usize; 3]],
) {
    let rect = key.rect();
    let lo = DVec2::from(rect.min_m);
    let hi = lo + rect.size_m;
    let water = |p| drawn_water_depth(&source.grid, p);
    let waterfront = matches!(form, 13..=15);
    let shore = if waterfront {
        edge_shore(&rings[0], &water)
    } else {
        None
    };
    if let Some(s) = shore
        && s.at_m.cmpge(lo).all()
        && s.at_m.cmplt(hi).all()
        && !inactive
        && !survey.ports.iter().any(|(id, _)| *id == group)
    {
        Arc::make_mut(&mut survey.ports).push((group, s));
    }
    // A dock basin is water. The dated hydrology determines where water is actually drawn.
    if form == 14 || (form == 15 && shore.is_none()) {
        return;
    }
    let area = Works {
        source,
        form,
        lo,
        hi,
        pier_shore: form == PIER_SHORE,
        colour: works_colour(form, inactive),
        wall: wall_colour(source, rings[0][0]),
        factory_zone: form == 8
            && mapped_area
            && !inactive
            && source.grid.spec.snapshot.date() >= FACTORY_FROM_CE,
    };
    if area.factory_zone {
        area.bound_factory_zone(survey, rings);
    }
    for t in triangles {
        let tri = t.map(|i| flat[i]);
        area.reserve(survey, tri);
        area.surface(survey, tri);
    }
    if form == 15 || form == PIER_SHORE {
        area.emit_perimeter_skirts(survey, rings);
    }
    if form == 15
        && let Some(deck) =
            quays::landing(&rings[0], |p| drawn_water(&source.grid, p.x, p.y).is_some())
    {
        area.deck(survey, deck);
    }
}

/// Lays the quay under a building outlined by `ring` that stands in the drawn water, with its
/// landing on the shore where one is near.
pub fn project_quay(
    source: &SettlementSource,
    key: SettlementTileKey,
    survey: &mut Survey,
    ring: &[DVec2],
) {
    let quay = quays::apron(ring);
    let rect = key.rect();
    let lo = DVec2::from(rect.min_m);
    let area = Works {
        source,
        form: 15,
        lo,
        hi: lo + rect.size_m,
        pier_shore: false,
        factory_zone: false,
        colour: works_colour(15, false),
        wall: wall_colour(source, ring[0]),
    };
    if let Some(quay) = quay {
        area.deck(survey, quay);
    }
    let wet = |p: DVec2| drawn_water(&source.grid, p.x, p.y).is_some();
    if let Some(deck) = quays::landing(quay.as_ref().map_or(ring, |q| q), wet) {
        area.deck(survey, deck);
    }
}

/// A works area's paint: grey when disused, else by its form.
fn works_colour(form: u8, inactive: bool) -> [u8; 3] {
    match (form, inactive) {
        (_, true) => [137, 130, 116],
        (7, _) => [165, 150, 130],
        // Weathered planks, near the mapped decks' concrete.
        (15, _) => [146, 137, 122],
        _ => [145, 134, 116],
    }
}

/// A works area of `form` being projected into the tile `lo`..`hi`: a pier's shore, a factory
/// zone, or other works ground, painted `colour`.
struct Works<'a> {
    source: &'a SettlementSource,
    form: u8,
    lo: DVec2,
    hi: DVec2,
    pier_shore: bool,
    factory_zone: bool,
    colour: [u8; 3],
    /// The colour of its walls down into the water.
    wall: [u8; 3],
}

/// The pale stone (Istrian) of the walls of a canal city's quays.
pub const QUAY_STONE: [u8; 3] = [148, 140, 126];

/// The colour of a quay's wall at `p`: a canal city's stone, elsewhere wet concrete.
fn wall_colour(source: &SettlementSource, p: DVec2) -> [u8; 3] {
    if in_canal_city(source, p) {
        QUAY_STONE
    } else {
        [92, 88, 82]
    }
}

impl Works<'_> {
    /// Reserves and draws the rectangular deck `corners`.
    fn deck(&self, survey: &mut Survey, corners: [DVec2; 4]) {
        for t in [[0, 1, 2], [0, 2, 3]] {
            let tri = t.map(|i: usize| corners[i]);
            self.reserve(survey, tri);
            self.surface(survey, tri);
        }
        self.emit_perimeter_skirts(survey, &[corners.to_vec()]);
    }

    /// A wharf's height at `p`: over the water at the mapped decks' height, and a metre over
    /// ground that rises above it.
    fn wharf_y(&self, p: DVec2) -> f32 {
        let grid = &self.source.grid;
        let ground = drawn_ground_m(grid, &self.source.settings, p.x, p.y, 0);
        match drawn_water(grid, p.x, p.y) {
            Some(level) => (ground + 1.).max(level + DECK_M),
            None => ground + 1.,
        }
    }

    /// Marks the factory zone's outline (out to the site reach) for the houses fitted beside it.
    fn bound_factory_zone(&self, survey: &mut Survey, rings: &[Vec<DVec2>]) {
        let boundary = Arc::make_mut(&mut survey.factory_zones.boundary);
        for ring in rings {
            for (&a, &b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
                if let Some((a, b)) =
                    crate::roads::clip(a, b, self.lo - SITE_REACH_M, self.hi + SITE_REACH_M)
                {
                    boundary.insert([a, b, b]);
                }
            }
        }
    }

    /// Reserves `tri` (out to the site reach): a pier's shore as deck, a factory zone's ground
    /// for factories, else ground no house stands on; a wharf's also as deck.
    fn reserve(&self, survey: &mut Survey, tri: [DVec2; 3]) {
        for local in clip(tri, self.lo - SITE_REACH_M, self.hi + SITE_REACH_M) {
            if self.pier_shore {
                Arc::make_mut(&mut survey.decks).insert(local);
                continue;
            }
            let ground = if self.factory_zone {
                &mut survey.factory_zones.area
            } else {
                &mut survey.ground
            };
            Arc::make_mut(ground).insert(local);
            if self.form == 15 {
                Arc::make_mut(&mut survey.decks).insert(local);
            }
        }
    }

    /// Draws `tri`'s surface, subdivided to 32 m edges: a shore is subdivided in the same order
    /// on both sides of a tile boundary, keeping nearby faces for road edges and building
    /// corners.
    fn surface(&self, survey: &mut Survey, tri: [DVec2; 3]) {
        let mut faces = if self.pier_shore {
            vec![tri]
        } else {
            clip(tri, self.lo, self.hi)
        };
        while let Some(face) = faces.pop() {
            if self.pier_shore && self.far_from_tile(face) {
                continue;
            }
            let [u, v, w] = longest_edge_first(face);
            if u.distance_squared(v) > 32. * 32. {
                let mid = (u + v) * 0.5;
                faces.extend([[u, mid, w], [mid, v, w]]);
                continue;
            }
            let outcome = if self.pier_shore {
                self.shore_face(survey, face, u.distance_squared(v))
            } else {
                self.ground_face(survey, face);
                ShoreFace::Draw
            };
            if outcome == ShoreFace::Refine {
                let mid = (u + v) * 0.5;
                faces.extend([[u, mid, w], [mid, v, w]]);
            }
        }
    }

    /// Whether `face` lies wholly more than 100 m outside the tile.
    fn far_from_tile(&self, [a, b, c]: [DVec2; 3]) -> bool {
        a.min(b).min(c).cmpgt(self.hi + 100.).any() || a.max(b).max(c).cmplt(self.lo - 100.).any()
    }

    /// The water level at `p` where water washes over it: water can wash over the resting
    /// shoreline, so a pier's shore covers its full reach on surveyed land and a wave cannot
    /// cut it off.
    fn wash_level(&self, p: DVec2) -> Option<f32> {
        let grid = &self.source.grid;
        let water = blended_water(grid, p.x, p.y);
        (water.ribbon_m >= 0.
            && (water.thickness_m > 0.
                || (water.thickness_m > -SWASH_MAX_AMPLITUDE_M
                    && swash_crest_m(grid, p.x, p.y) > 0.)))
            .then_some(water.level_m)
    }

    /// Returns the drawn vertex height for a shore face corner: wet corners sit at the shore
    /// band height, while dry corners conform upward to the terrain so the join never tears.
    fn shore_vertex_y(&self, p: DVec2, shore_height: f32, is_wet: bool) -> f32 {
        if is_wet {
            shore_height
        } else {
            drawn_ground_m(&self.source.grid, &self.source.settings, p.x, p.y, 0).max(shore_height)
        }
    }

    /// Emits a vertical quay-wall bulkhead skirt down into the water along any edge whose
    /// endpoints are both wet, closing the vertical gap beneath the shore slab.
    fn emit_shore_bulkhead(&self, survey: &mut Survey, part: [DVec2; 3], top_y: f32, water_m: f32) {
        if top_y <= water_m - 1.0 {
            return;
        }
        // Only emit bulkhead skirts along shore-boundary triangles that mix wet and dry vertices,
        // leaving all-wet submerged apron triangles purely on the terrain-painted shore mesh.
        if !part.iter().any(|p| self.wash_level(*p).is_none()) {
            return;
        }
        let wall_colour = Some(self.wall);
        for (a, b) in [(part[0], part[1]), (part[1], part[2]), (part[2], part[0])] {
            if self.wash_level(a).is_none() || self.wash_level(b).is_none() {
                continue;
            }
            let mid = (a + b) * 0.5;
            let cell = (mid / CHUNK_M).floor().as_ivec2();
            let a_top = Vec3::new(a.x as f32, top_y, a.y as f32);
            let b_top = Vec3::new(b.x as f32, top_y, b.y as f32);
            // Down into the bed, for whoever swims along it.
            let foot = |p: DVec2| {
                let bed = drawn_ground_m(&self.source.grid, &self.source.settings, p.x, p.y, 0);
                Vec3::new(p.x as f32, (water_m - 1.0).min(bed - 0.5), p.y as f32)
            };
            let (a_bot, b_bot) = (foot(a), foot(b));
            let surfaces = &mut Arc::make_mut(&mut survey.chunks)
                .entry((cell.x, cell.y))
                .or_default()
                .surfaces;
            surfaces.push(Surface {
                face: [a_top, b_top, b_bot],
                colour: wall_colour,
            });
            surfaces.push(Surface {
                face: [a_top, b_bot, a_bot],
                colour: wall_colour,
            });
        }
    }

    /// A pier's shore face: left out where dry, refined at the join, else raised over the
    /// washing water (a wet vertex's level, preferred when the centre is on the dry bank) and
    /// drawn in the tile's chunks.
    fn shore_face(&self, survey: &mut Survey, face: [DVec2; 3], longest: f64) -> ShoreFace {
        let centre = (face[0] + face[1] + face[2]) / 3.;
        let levels = face.map(|p| self.wash_level(p));
        let outcome = shore_face(levels.map(|v| v.is_some()), longest, || {
            self.wash_level(centre).is_some()
        });
        if outcome != ShoreFace::Draw {
            return outcome;
        }
        let Some(water_m) = levels
            .into_iter()
            .flatten()
            .next()
            .or_else(|| self.wash_level(centre))
        else {
            return ShoreFace::Dry;
        };
        let height = water_m + SHORE_HEIGHT_M;
        Arc::make_mut(&mut survey.shore).insert_with(face, height);
        if survey.detail.chunks() {
            for part in clip(face, self.lo, self.hi) {
                let centre = (part[0] + part[1] + part[2]) / 3.;
                let cell = (centre / CHUNK_M).floor().as_ivec2();
                let pts = part.map(|p| {
                    let y = self.shore_vertex_y(p, height, self.wash_level(p).is_some());
                    Vec3::new(p.x as f32, y, p.y as f32)
                });
                Arc::make_mut(&mut survey.chunks)
                    .entry((cell.x, cell.y))
                    .or_default()
                    .surfaces
                    .push(Surface {
                        face: pts,
                        colour: None,
                    });
                self.emit_shore_bulkhead(survey, part, height, water_m);
            }
        }
        ShoreFace::Draw
    }

    /// Emits vertical bulkhead walls along the outer perimeter rings of wharves (`form == 15`)
    /// and wet edges of `PIER_SHORE` polygons so they never appear as floating paper-thin sheets.
    fn emit_perimeter_skirts(&self, survey: &mut Survey, rings: &[Vec<DVec2>]) {
        if !survey.detail.chunks() {
            return;
        }
        let grid = &self.source.grid;
        let wall_colour = Some(self.wall);
        for (r, ring) in rings.iter().enumerate() {
            if ring.len() < 3 {
                continue;
            }
            let edges = ring.iter().zip(ring.iter().cycle().skip(1));
            let positive = edges.clone().map(|(a, b)| a.perp_dot(*b)).sum::<f64>() > 0.;
            for (&ra, &rb) in edges {
                // The walls face out of the deck, and into its holes.
                let (ra, rb) = if positive == (r == 0) {
                    (ra, rb)
                } else {
                    (rb, ra)
                };
                let Some((a, b)) = crate::roads::clip(ra, rb, self.lo, self.hi) else {
                    continue;
                };
                if a.distance_squared(b) < 1e-4 {
                    continue;
                }
                let steps = (a.distance(b) / 32.).ceil().max(1.) as usize;
                for j in 0..steps {
                    let u = a.lerp(b, j as f64 / steps as f64);
                    let v = a.lerp(b, (j + 1) as f64 / steps as f64);
                    let (top_u, top_v, bot_u, bot_v) = if self.form == 15 {
                        let surf_u = blended_surface_m(grid, u.x, u.y);
                        let surf_v = blended_surface_m(grid, v.x, v.y);
                        (self.wharf_y(u), self.wharf_y(v), surf_u - 2.0, surf_v - 2.0)
                    } else {
                        let (Some(wu), Some(wv)) = (self.wash_level(u), self.wash_level(v)) else {
                            continue;
                        };
                        (wu + SHORE_HEIGHT_M, wv + SHORE_HEIGHT_M, wu - 1.0, wv - 1.0)
                    };
                    if top_u <= bot_u && top_v <= bot_v {
                        continue;
                    }
                    let mid = (u + v) * 0.5;
                    let cell = (mid / CHUNK_M).floor().as_ivec2();
                    let u_top = Vec3::new(u.x as f32, top_u, u.y as f32);
                    let v_top = Vec3::new(v.x as f32, top_v, v.y as f32);
                    let u_bot = Vec3::new(u.x as f32, bot_u, u.y as f32);
                    let v_bot = Vec3::new(v.x as f32, bot_v, v.y as f32);
                    let surfaces = &mut Arc::make_mut(&mut survey.chunks)
                        .entry((cell.x, cell.y))
                        .or_default()
                        .surfaces;
                    surfaces.push(Surface {
                        face: [u_top, v_top, v_bot],
                        colour: wall_colour,
                    });
                    surfaces.push(Surface {
                        face: [u_top, v_bot, u_bot],
                        colour: wall_colour,
                    });
                }
            }
        }
    }

    /// A works ground face, on the ground (a wharf's at its deck's height), unless
    /// it lies in water more than half a metre deep (a wharf's never does).
    fn ground_face(&self, survey: &mut Survey, face: [DVec2; 3]) {
        if !survey.detail.chunks() {
            return;
        }
        let grid = &self.source.grid;
        let centre = (face[0] + face[1] + face[2]) / 3.;
        if self.form != 15 && drawn_water_depth(grid, centre).1 > 0.5 {
            return;
        }
        let mut face = face.map(|p| {
            let h = if self.form == 15 {
                self.wharf_y(p)
            } else {
                drawn_ground_m(grid, &self.source.settings, p.x, p.y, 0) + 0.38
            };
            Vec3::new(p.x as f32, h, p.y as f32)
        });
        if self.form == 15 && (face[1] - face[0]).cross(face[2] - face[0]).y < 0. {
            face.swap(1, 2);
        }
        let cell = (centre / CHUNK_M).floor().as_ivec2();
        Arc::make_mut(&mut survey.chunks)
            .entry((cell.x, cell.y))
            .or_default()
            .surfaces
            .push(Surface {
                face,
                colour: Some(self.colour),
            });
    }
}

/// `face`'s corners turned so its longest edge comes first.
fn longest_edge_first([a, b, c]: [DVec2; 3]) -> [DVec2; 3] {
    let (u, v, w) = [(a, b, c), (b, c, a), (c, a, b)]
        .into_iter()
        .max_by(|(a, b, _), (c, d, _)| a.distance_squared(*b).total_cmp(&c.distance_squared(*d)))
        .unwrap();
    [u, v, w]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pier_land_skips_dry_streets_and_refines_only_the_join() {
        assert_eq!(shore_face([false; 3], 400., || false), ShoreFace::Dry);
        assert_eq!(shore_face([false; 3], 400., || true), ShoreFace::Refine);
        assert_eq!(shore_face([true; 3], 400., || true), ShoreFace::Draw);
        let mixed = [true, false, false];
        assert_eq!(shore_face(mixed, 26., || false), ShoreFace::Refine);
        assert_eq!(shore_face(mixed, 25., || false), ShoreFace::Draw);
    }

    #[test]
    fn only_complete_urban_plots_inside_the_parcel_use_the_factory_kit() {
        use timefly_core::settlement::{OrientedRect, layout::MATERIAL_MONUMENT};
        let mut zones = FactoryZones::default();
        let lo = DVec2::splat(-20.);
        let hi = DVec2::splat(20.);
        let ring = [lo, DVec2::new(hi.x, lo.y), hi, DVec2::new(lo.x, hi.y)];
        let area = Arc::make_mut(&mut zones.area);
        area.insert([ring[0], ring[1], ring[2]]);
        area.insert([ring[0], ring[2], ring[3]]);
        for (&a, &b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
            Arc::make_mut(&mut zones.boundary).insert([a, b, b]);
        }
        let plot = |x| Building {
            form: FORM_HOUSE,
            material: MATERIAL_BAKED_BRICK,
            height_m: 5.,
            footprint: OrientedRect {
                centre: [x, 0.],
                half: [7., 4.],
                yaw: 0.2,
            },
        };
        let (factory, band) = zones.fit(plot(0.), Band::CityBlock, true).unwrap();
        assert_eq!(factory.form, Design::Factory.form());
        assert_eq!(factory.footprint.centre, plot(0.).footprint.centre);
        assert!(factory.footprint.half[0] < plot(0.).footprint.half[0]);
        assert_eq!(band, Band::Any);
        assert!(zones.fit(plot(19.), Band::CityBlock, true).is_none());
        assert_eq!(
            zones.fit(plot(40.), Band::CityHouse, true),
            Some((plot(40.), Band::CityHouse))
        );
        assert!(zones.fit(plot(0.), Band::CityHouse, true).is_none());
        assert!(zones.fit(plot(0.), Band::Any, false).is_none());
        assert!(
            zones
                .fit(
                    Building {
                        material: MATERIAL_MONUMENT,
                        ..plot(0.)
                    },
                    Band::Any,
                    true
                )
                .is_none()
        );
        // A hole smaller than the footprint is missed by corner-only tests.
        let a = DVec2::new(1., 1.);
        let b = DVec2::new(1., 2.);
        Arc::make_mut(&mut zones.boundary).insert([a, b, b]);
        assert!(zones.fit(plot(0.), Band::CityBlock, true).is_none());
    }

    #[test]
    fn a_long_quay_finds_the_bank_between_its_mapped_vertices() {
        use timefly_core::maritime::drawn::DrawnWater;
        let ring = [
            DVec2::new(-200., 0.),
            DVec2::new(200., 0.),
            DVec2::new(200., 4.),
            DVec2::new(-200., 4.),
        ];
        let sample = |p: DVec2| {
            if p.x > 0. {
                (DrawnWater::Standing, 3.)
            } else {
                (DrawnWater::Dry, 0.)
            }
        };
        assert!(ring.iter().all(|p| mapped_shore(&sample, *p).is_none()));
        assert!(edge_shore(&ring, &sample).is_some());
    }

    #[test]
    fn adjacent_tiles_share_area_without_double_drawing() {
        let t = [DVec2::new(-2., 0.), DVec2::new(2., 0.), DVec2::new(0., 2.)];
        for left in [-2., 0.] {
            let area: f64 = clip(t, DVec2::new(left, 0.), DVec2::new(left + 2., 2.))
                .iter()
                .map(|[a, b, c]| (*b - *a).perp_dot(*c - *a).abs() * 0.5)
                .sum();
            assert!((area - 2.).abs() < 1e-10);
        }
    }

    #[test]
    fn wharf_emits_vertical_bulkhead_skirts_below_water() {
        use timefly_core::{
            deep_time::YearsBp,
            geo::{geo_to_render, latlon_to_geo},
            region::grid::{Field, RegionGrid, RegionSpec},
            terrain::LodSettings,
        };
        let centre = geo_to_render(latlon_to_geo(0., 0.));
        let field = || {
            let mut f = Field::dry(
                3,
                300.,
                vec![2., -2., -2., 2., -2., -2., 2., -2., -2.],
                vec![[0; 4]; 9],
            );
            for i in [1, 2, 4, 5, 7, 8] {
                f.water_level_m_mut()[i] = 0.;
            }
            f
        };
        let source = SettlementSource::of(
            Arc::new(RegionGrid {
                spec: RegionSpec {
                    inner_res: 3,
                    apron_res: 3,
                    ..RegionSpec::new(centre, YearsBp::of_year(2026), 1)
                },
                inner: field(),
                apron: field(),
                boulders: Vec::new(),
            }),
            LodSettings::region(),
            Default::default(),
            None,
        );
        let key = SettlementTileKey { ix: 0, iz: 0 };
        let mut survey = Survey::default();
        let ring = vec![
            DVec2::new(-40., 10.),
            DVec2::new(60., 10.),
            DVec2::new(60., 20.),
            DVec2::new(-40., 20.),
        ];
        let tris = vec![[0, 1, 2], [0, 2, 3]];
        project(
            &source,
            key,
            &mut survey,
            15,
            false,
            false,
            42,
            std::slice::from_ref(&ring),
            &ring,
            &tris,
        );
        let surfaces: Vec<_> = survey
            .chunks
            .values()
            .flat_map(|c| c.surfaces.iter())
            .collect();
        assert!(!surfaces.is_empty());
        let has_vertical_skirt = surfaces.iter().any(|s| {
            let min_y = s.face.iter().map(|v| v.y).fold(f32::INFINITY, f32::min);
            let max_y = s.face.iter().map(|v| v.y).fold(f32::NEG_INFINITY, f32::max);
            min_y < -1.0 && max_y > 0.5
        });
        assert!(
            has_vertical_skirt,
            "expected wharf form=15 to emit vertical bulkhead skirts extending below water"
        );
    }
}
