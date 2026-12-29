//! The ground settlements take in a region (D7's reservation): every building's footprint and
//! every path, in region-local metres, for plant placement to skip and the shell to draw; each
//! town's or city's built-up ground, which field boulders keep off; and every site's clearing,
//! which trees keep off. The region's built works ([`crate::works::Works`]: airport strips and
//! landmarks) ride along, so every reader of the reservation keeps off them too (landmark plan
//! D3).

use crate::cell_map::CellMap;

use super::layout::{Building, Layout, OrientedRect};
use super::outline::Outline;
use super::params::{
    CLEARING_MARGIN_M, CROWN_CLEARANCE_M, RESERVE_MARGIN_M, TOWN_PARCEL_MARGIN_M, URBAN_MARGIN_M,
};
use super::{Site, Tier};
use crate::lookup::examined;
use crate::region::frame::{FrameBasis, RegionFrame};

/// A town's or a city's built-up ground in its own frame: the bounds of its buildings'
/// corners, widened by [`URBAN_MARGIN_M`]; `None` for smaller sites or an empty layout.
fn urban_bounds(site: &Site, layout: &Layout) -> Option<OrientedRect> {
    if site.tier < Tier::MarketTown && !site.city {
        return None;
    }
    built_bounds(layout, URBAN_MARGIN_M)
}

/// Whether a city district `site` is laid as homesteads, not streets of blocks: it paves no
/// streets and clears its ground as a village does ([`super::maya::lays_no_streets`]).
fn homesteads(site: &Site) -> bool {
    matches!(site.origin, super::SiteOrigin::Fabric(d) if d.homesteads)
}

/// The bounds of a layout's buildings' corners in its own frame, widened by `margin` (m);
/// `None` for an empty layout.
fn built_bounds(layout: &Layout, margin: f64) -> Option<OrientedRect> {
    let mut corners = layout.buildings.iter().flat_map(|b| b.footprint.corners());
    let first = corners.next()?;
    let (lo, hi) = corners.fold((first, first), |(lo, hi), p| {
        (
            [lo[0].min(p[0]), lo[1].min(p[1])],
            [hi[0].max(p[0]), hi[1].max(p[1])],
        )
    });
    Some(OrientedRect {
        centre: [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0],
        half: [
            (hi[0] - lo[0]) / 2.0 + margin,
            (hi[1] - lo[1]) / 2.0 + margin,
        ],
        yaw: 0.0,
    })
}

/// The spatial hash's bucket side (m).
const BUCKET_M: f64 = 64.0;

/// A path segment, region-local, with its half-width.
#[derive(Copy, Clone, Debug, PartialEq)]
struct Segment {
    a: [f64; 2],
    b: [f64; 2],
    half_m: f64,
}

/// Settlements in a region: footprints and paths, region-local, bucketed.
#[derive(Clone, Debug, Default)]
pub struct SettlementField {
    surveys: Vec<std::sync::Arc<super::city::SurveyGround>>,
    surveyed_land: crate::region::land_cover::Survey,
    farms: Vec<super::FieldPatch>,
    farm_buckets: CellMap<(i64, i64), Vec<usize>>,
    buildings: Vec<Building>,
    segments: Vec<Segment>,
    /// Bucket → indices: buildings as `2k`, segments as `2k + 1`.
    buckets: CellMap<(i64, i64), Vec<u32>>,
    /// Each town's and city's built-up ground: its buildings' bounds in its own frame, widened
    /// by [`URBAN_MARGIN_M`].
    urban: Vec<OrientedRect>,
    /// Every site's clearing: its buildings' bounds in its own frame, widened by
    /// [`CLEARING_MARGIN_M`], and the buckets each covers.
    clearings: Vec<OrientedRect>,
    /// Each clearing's outline round its houses, where it has one (a village's, a town's): the
    /// clearing is the outline then ([`super::outline`]).
    outlines: Vec<Option<Outline>>,
    /// How many of [`Self::clearings`], from the first, the terrain paint clears too: a
    /// skyline district's clearing keeps trees off but is paved instead ([`Self::paved`]).
    painted: Vec<bool>,
    clearing_buckets: CellMap<(i64, i64), Vec<u32>>,
    /// The region's built works, reserved like footprints.
    works: Option<std::sync::Arc<crate::works::Works>>,
    /// Each city district's square and its streets' code ([`super::city::Surface::code`]),
    /// which the terrain paint lays under its houses.
    paved: Vec<(OrientedRect, u32)>,
    /// Each ringed temple city's rings ([`super::city::fabric::rings`]): a square centred on its great
    /// temple, turned to the city's axes, out over its districts, where the terrain paint lays
    /// its roofscape in the rings' streets and blocks.
    rings: Vec<OrientedRect>,
    /// Each bazaar street of a city whose temples open onto them
    /// ([`super::temple_town::BAZAAR_STREETS`]): a rect from its gateway to its end, turned along
    /// it, out over its colonnades and the ground the houses leave beside them
    /// ([`bazaar_rect`]), where the terrain paint lays the street and its colonnades' roofs.
    bazaars: Vec<OrientedRect>,
    /// Each garden suburb district's square ([`super::city::Surface::Garden`]), where a few yard
    /// and street trees grow among the houses ([`Self::garden`]), and each mapped cemetery's
    /// ground, which keeps more of its land's trees ([`Self::planting`]); how each is planted,
    /// and the buckets each covers.
    gardens: Vec<OrientedRect>,
    garden_plantings: Vec<Planting>,
    garden_buckets: CellMap<(i64, i64), Vec<u32>>,
    /// The windmills and turbines, each a middle and the radius (m) that trees keep off, by the
    /// squares of [`GARDEN_BUCKET_M`] that they reach.
    windy: CellMap<(i64, i64), Vec<Round>>,
}

/// How a town's ground is planted among its buildings, where it keeps more of its land's trees
/// than the roofscape leaves (the shares are the plants' rules: `vegetation::place`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Planting {
    /// A garden suburb's yards and streets: a few trees on each block.
    Yards,
    /// A mapped cemetery (Green-Wood's renders, 2026-12-18: a wooded cemetery drawn as open
    /// lawn): most of a wood's trees, its lawns and headstone rows between.
    Cemetery,
}

/// The garden suburbs' bucket side (m): districts are 500 m or more across.
const GARDEN_BUCKET_M: f64 = 512.0;
/// A middle (region-local) and a radius (m).
pub type Round = ([f64; 2], f64);

/// How far (m) from a house's walls a garden suburb's yard tree stands, so its crown keeps off
/// the roof.
pub const YARD_TREE_CLEAR_M: f64 = 8.5;

/// A site's tangent frame carried onto a region's: its points and its buildings' footprints,
/// turned by the site's own east as the region's frame sees it.
#[derive(Copy, Clone)]
pub struct SiteCarry {
    local: FrameBasis,
    /// The turn (radians) a footprint's yaw takes.
    pub turn: f64,
}

impl SiteCarry {
    /// `site`'s carry into the region whose frame is `basis`; `None` where its centre or its
    /// east has no place in the region.
    pub fn new(basis: &FrameBasis, site: &Site) -> Option<SiteCarry> {
        let local = RegionFrame {
            center: site.centre,
        }
        .basis();
        let to_region = |p: [f64; 2]| basis.dir_to_local(local.local_to_dir(p[0], p[1]));
        let (c, e) = (to_region([0.0, 0.0])?, to_region([10.0, 0.0])?);
        Some(SiteCarry {
            local,
            turn: -(e.1 - c.1).atan2(e.0 - c.0),
        })
    }

    /// The site's point `p` in the region's frame.
    pub fn point(&self, basis: &FrameBasis, p: [f64; 2]) -> Option<(f64, f64)> {
        basis.dir_to_local(self.local.local_to_dir(p[0], p[1]))
    }

    /// Store a surveyed street fit back in the site's layout so water checks, plant
    /// clearings and the rendered building all use the same position and axes.
    pub fn local_footprint(&self, basis: &FrameBasis, rect: &OrientedRect) -> Option<OrientedRect> {
        let (x, z) = self
            .local
            .dir_to_local(basis.local_to_dir(rect.centre[0], rect.centre[1]))?;
        Some(OrientedRect {
            centre: [x, z],
            yaw: rect.yaw - self.turn,
            ..*rect
        })
    }

    /// The site's building `b` in the region's frame ([`SettlementField::buildings`]'s).
    pub fn building(&self, basis: &FrameBasis, b: &Building) -> Option<Building> {
        let centre = self.point(basis, b.footprint.centre)?;
        Some(Building {
            footprint: OrientedRect {
                centre: [centre.0, centre.1],
                yaw: b.footprint.yaw + self.turn,
                ..b.footprint
            },
            ..*b
        })
    }
}

impl SettlementField {
    /// Add documented footprints that reach the vegetation tile.
    pub fn with_surveys(mut self, surveys: Vec<std::sync::Arc<super::city::SurveyGround>>) -> Self {
        self.surveys = surveys;
        self
    }

    /// With region-local playgrounds that belong to no site (the mapped ones,
    /// [`super::city::mapped_playgrounds`]): their parks painted and their play areas kept clear of
    /// trees, as a site's are.
    pub fn with_playgrounds<'a>(
        mut self,
        playgrounds: impl IntoIterator<Item = &'a super::city::Playground>,
    ) -> Self {
        for p in playgrounds {
            self.paved.push((p.park, p.code()));
            self.add_clearing(p.pad(), false, None);
        }
        self
    }

    /// With region-local grounds that belong to no site (the mapped car parks, pitches and
    /// schoolyards, [`super::city::mapped_grounds`]): painted over the land round them and kept
    /// clear of trees, as a civic lot's are.
    pub fn with_grounds<'a>(
        mut self,
        grounds: impl IntoIterator<Item = &'a super::city::CivicGround>,
    ) -> Self {
        for g in grounds {
            self.paved.push((g.rect, g.code()));
            // A cemetery keeps its trees (Green-Wood is wooded): its headstones are painted, and
            // the town's thinning leaves it more than a suburb's yards.
            if g.surface == super::city::Surface::Graves {
                self.add_planted(g.rect, Planting::Cemetery);
            } else {
                self.add_clearing(g.rect, false, None);
            }
        }
        self
    }

    /// With what the wind turns: each middle (region-local) and the radius (m) round it that is
    /// kept clear of trees, whatever else grows there.
    pub fn with_windy(mut self, rounds: impl IntoIterator<Item = Round>) -> Self {
        let cell = |m: f64| (m / GARDEN_BUCKET_M).floor() as i64;
        for (at @ [x, z], radius) in rounds {
            for j in cell(z - radius)..=cell(z + radius) {
                for i in cell(x - radius)..=cell(x + radius) {
                    self.windy.entry((i, j)).or_default().push((at, radius));
                }
            }
        }
        self
    }

    /// Whether region-local `(x, z)` is where trees would take the wind from a mill or a turbine.
    fn windy(&self, x: f64, z: f64) -> bool {
        let cell = |m: f64| (m / GARDEN_BUCKET_M).floor() as i64;
        let near = self.windy.get(&(cell(x), cell(z))).into_iter().flatten();
        examined("windy", near).any(|([a, b], radius)| (x - a).hypot(z - b) < *radius)
    }

    pub fn with_land_cover(mut self, survey: &crate::region::land_cover::Survey) -> Self {
        self.surveyed_land = survey.clone();
        self
    }

    /// Surveyed open land supersedes speculative clearings, houses and farm patches.
    /// Mapped structures, roads and curated works keep their physical reservations.
    fn surveyed_open(&self, x: f64, z: f64) -> bool {
        self.surveyed_land
            .at(x, z)
            .is_some_and(|c| c != crate::region::land_cover::Cover::Urban)
    }

    /// The field of `sites` and their layouts in the region whose frame is `basis`: each site's
    /// tangent-frame layout carried onto the region's frame through its direction.
    pub fn new(basis: &FrameBasis, sites: &[(Site, Layout)]) -> SettlementField {
        let mut f = SettlementField::default();
        for (site, layout) in sites {
            if let Some(carry) = SiteCarry::new(basis, site) {
                f.add_site(basis, &carry, site, layout);
            }
        }
        f
    }

    /// Adds one site's layout, carried onto the region's frame by `carry`.
    fn add_site(&mut self, basis: &FrameBasis, carry: &SiteCarry, site: &Site, layout: &Layout) {
        if let super::SiteOrigin::Fabric(d) = site.origin
            && !homesteads(site)
        {
            self.add_district(basis, carry, site, d);
        }
        if let Some(bounds) = urban_bounds(site, layout)
            && let Some(centre) = carry.point(basis, bounds.centre)
        {
            self.urban.push(OrientedRect {
                centre: [centre.0, centre.1],
                yaw: carry.turn,
                ..bounds
            });
        }
        self.add_site_clearing(basis, carry, site, layout);
        self.add_site_grounds(basis, carry, layout);
        self.add_farms(basis, carry, layout);
        for b in &layout.buildings {
            if let Some(b) = carry.building(basis, b) {
                self.add_building(b);
            }
        }
        // Its driveways and patios: no plant on the concrete, a yard tree beside a house least
        // of all.
        for pad in &layout.hard_standing {
            let r = pad.rect;
            let (s, c) = r.yaw.sin_cos();
            let along = [r.half[1] * s, r.half[1] * c];
            let ends = [
                [r.centre[0] - along[0], r.centre[1] - along[1]],
                [r.centre[0] + along[0], r.centre[1] + along[1]],
            ];
            if let [Some(a), Some(b)] = ends.map(|q| carry.point(basis, q)) {
                self.add_segment(Segment {
                    a: [a.0, a.1],
                    b: [b.0, b.1],
                    half_m: r.half[0],
                });
            }
        }
        for p in &layout.paths {
            let pts: Vec<[f64; 2]> = p
                .points
                .iter()
                .filter_map(|&q| carry.point(basis, q).map(|(x, z)| [x, z]))
                .collect();
            for w in pts.windows(2) {
                self.add_segment(Segment {
                    a: w[0],
                    b: w[1],
                    half_m: p.width_m / 2.0,
                });
            }
        }
    }

    /// Clears one site's ground of green (a village's round its houses, a skyline district's to
    /// its edges, paved), carried onto the region's frame by `carry`.
    fn add_site_clearing(
        &mut self,
        basis: &FrameBasis,
        carry: &SiteCarry,
        site: &Site,
        layout: &Layout,
    ) {
        // A city's districts clear no green round their houses: the roofscape and its
        // streets run on under them ([`super::city::fabric`]). A skyline district clears its
        // own ground out to its edges, turned with its grid.
        let bounds = match site.origin {
            // A homestead city's district clears its ground as a village does.
            super::SiteOrigin::Fabric(_) if homesteads(site) => {
                built_bounds(layout, CLEARING_MARGIN_M)
            }
            super::SiteOrigin::Fabric(_) => None,
            super::SiteOrigin::Skyline(d) => super::city::clearing(d, site.centre),
            _ => built_bounds(layout, CLEARING_MARGIN_M),
        };
        if let Some(bounds) = bounds
            && let Some(centre) = carry.point(basis, bounds.centre)
        {
            let rect = OrientedRect {
                centre: [centre.0, centre.1],
                yaw: bounds.yaw + carry.turn,
                ..bounds
            };
            // A skyline district's ground is paved street and roof to its edges, not a
            // village's grass: the paint lays its streets near the camera and the land
            // use's roofscape beyond, where its towers are too small to see (Manhattan's
            // drew as an olive slab, renders 2026-12-10).
            let skyline = matches!(site.origin, super::SiteOrigin::Skyline(_));
            if skyline {
                self.paved.push((rect, super::city::street_code()));
            }
            // Its green streets and squares, over its asphalt.
            if let super::SiteOrigin::Skyline(d) = site.origin {
                for g in super::city::green_ground(d, site.centre) {
                    if let Some(centre) = carry.point(basis, g.centre) {
                        let rect = OrientedRect {
                            centre: [centre.0, centre.1],
                            yaw: g.yaw + carry.turn,
                            ..g
                        };
                        self.paved.push((rect, super::city::green_code()));
                    }
                }
            }
            // A village's or town's clearing follows its houses (a skyline district's is its
            // grid's square).
            let outline = if skyline {
                None
            } else {
                let houses: Vec<Building> = layout
                    .buildings
                    .iter()
                    .filter_map(|b| carry.building(basis, b))
                    .collect();
                Outline::around(rect.centre, &houses, CLEARING_MARGIN_M)
            };
            self.add_clearing(rect, !skyline, outline);
        }
    }

    /// Paints one site's playgrounds and civic grounds over its district, kept clear of trees.
    fn add_site_grounds(&mut self, basis: &FrameBasis, carry: &SiteCarry, layout: &Layout) {
        // Its playgrounds' parks: the lawn and the play area painted over the district,
        // trees kept off the play area ([`super::city::playgrounds`]).
        for p in &layout.playgrounds {
            if let Some(at) = carry.point(basis, p.park.centre) {
                let p = p.moved([at.0, at.1], carry.turn);
                self.paved.push((p.park, p.code()));
                self.add_clearing(p.pad(), false, None);
            }
        }
        // Its civic lots' car parks, forecourts and fields ([`super::city::civic`]): painted
        // over the district, kept clear of trees.
        for g in &layout.grounds {
            if let Some(at) = carry.point(basis, g.rect.centre) {
                let g = g.moved([at.0, at.1], carry.turn);
                self.paved.push((g.rect, g.code()));
                self.add_clearing(g.rect, false, None);
            }
        }
    }

    /// A city district's paved square, its temple's rings and its bazaars.
    pub(super) fn add_district(
        &mut self,
        basis: &FrameBasis,
        carry: &SiteCarry,
        site: &Site,
        d: super::city::FabricDistrict,
    ) {
        let Some(centre) = carry.point(basis, [0.0, 0.0]) else {
            return;
        };
        let half = d.side_m() / 2.0;
        let main_m = super::city::grain(site.style).main_m;
        let code = super::city::Surface::code(d.main, d.lanes, main_m);
        let yaw = f64::from(d.turn) + carry.turn;
        let n = super::city::DISTRICT_CELLS as usize;
        let full_mask = (1u32 << (n * n)) - 1;
        if d.mask & full_mask == full_mask {
            let square = OrientedRect {
                centre: [centre.0, centre.1],
                half: [half, half],
                yaw,
            };
            self.paved.push((square, code));
            if d.lanes == super::city::Surface::Garden {
                self.add_planted(square, Planting::Yards);
            }
        } else {
            let cell = f64::from(d.cell_m);
            let (sin_t, cos_t) = f64::from(d.turn).sin_cos();
            let mut emit = |i0: usize, i1: usize, j0: usize, j1: usize| {
                let tu = -half + (i0 + i1) as f64 * 0.5 * cell;
                let tv = -half + (j0 + j1) as f64 * 0.5 * cell;
                let Some(at) =
                    carry.point(basis, [tu * cos_t + tv * sin_t, -tu * sin_t + tv * cos_t])
                else {
                    return;
                };
                let rect = OrientedRect {
                    centre: [at.0, at.1],
                    half: [(i1 - i0) as f64 * 0.5 * cell, (j1 - j0) as f64 * 0.5 * cell],
                    yaw,
                };
                self.paved.push((rect, code));
                if d.lanes == super::city::Surface::Garden {
                    self.add_planted(rect, Planting::Yards);
                }
            };
            let mut active: Vec<(usize, usize, usize)> = Vec::new();
            for j in 0..n {
                let mut runs = Vec::new();
                let mut i = 0;
                while i < n {
                    if !d.built(i as i64, j as i64) {
                        i += 1;
                        continue;
                    }
                    let i0 = i;
                    while i < n && d.built(i as i64, j as i64) {
                        i += 1;
                    }
                    runs.push((i0, i));
                }
                let mut next = Vec::new();
                for (i0, i1, j0) in active {
                    if runs.contains(&(i0, i1)) {
                        next.push((i0, i1, j0));
                    } else {
                        emit(i0, i1, j0, j);
                    }
                }
                for (i0, i1) in runs {
                    if !next.iter().any(|&(a, b, _)| a == i0 && b == i1) {
                        next.push((i0, i1, j));
                    }
                }
                active = next;
            }
            for (i0, i1, j0) in active {
                emit(i0, i1, j0, n);
            }
        }
        if let Some(t) = d.temple {
            let [tu, tv] = t.map(f64::from);
            let (s, c) = f64::from(d.turn).sin_cos();
            if let Some(at) = carry.point(basis, [tu * c + tv * s, -tu * s + tv * c]) {
                self.add_ring(OrientedRect {
                    centre: [at.0, at.1],
                    half: [tu.abs().max(tv.abs()) + half; 2],
                    yaw: f64::from(d.turn) + carry.turn,
                });
            }
        }
        if d.bazaars != 0 {
            for b in super::city::site_bazaars(d, site) {
                let r = bazaar_rect(&b);
                if let Some(at) = carry.point(basis, r.centre) {
                    add_ring(
                        &mut self.bazaars,
                        OrientedRect {
                            centre: [at.0, at.1],
                            yaw: r.yaw + carry.turn,
                            ..r
                        },
                    );
                }
            }
        }
    }

    /// The site's farms' fields, bucketed for [`SettlementField::cultivated`].
    fn add_farms(&mut self, basis: &FrameBasis, carry: &SiteCarry, layout: &Layout) {
        for p in &layout.fields {
            if p.lane_m == 0. {
                continue;
            }
            let Some((x, z)) = carry.point(basis, p.area.centre) else {
                continue;
            };
            let r = p.area.half[0].hypot(p.area.half[1]);
            let (i0, j0) = bucket(x - r, z - r);
            let (i1, j1) = bucket(x + r, z + r);
            for j in j0..=j1 {
                for i in i0..=i1 {
                    self.farm_buckets
                        .entry((i, j))
                        .or_default()
                        .push(self.farms.len());
                }
            }
            self.farms.push(super::FieldPatch {
                area: OrientedRect {
                    centre: [x, z],
                    yaw: p.area.yaw + carry.turn,
                    ..p.area
                },
                ..*p
            });
        }
    }

    /// The same field with the region's built works reserved too (landmark plan D3).
    pub fn with_works(mut self, works: std::sync::Arc<crate::works::Works>) -> SettlementField {
        self.works = (!works.is_empty()).then_some(works);
        self
    }

    /// Each city district's square (region-local) and its streets' code (module docs).
    pub fn paved(&self) -> &[(OrientedRect, u32)] {
        &self.paved
    }

    /// Each ringed temple city's rings (region-local): a square on its temple, out over all its
    /// districts this field holds.
    pub fn rings(&self) -> &[OrientedRect] {
        &self.rings
    }

    /// Each bazaar street's rect (region-local, [`bazaar_rect`]), once however many districts
    /// it crosses.
    pub fn bazaars(&self) -> &[OrientedRect] {
        &self.bazaars
    }

    /// Adds a ringed city's square, or widens the one already on its temple (each district
    /// brings its own reach).
    pub fn add_ring(&mut self, ring: OrientedRect) {
        add_ring(&mut self.rings, ring);
    }

    /// The region's built works this field reserves, if any.
    pub fn works(&self) -> Option<&crate::works::Works> {
        self.works.as_deref()
    }

    pub fn farms(&self) -> &[super::FieldPatch] {
        &self.farms
    }

    pub fn cultivated(&self, x: f64, z: f64) -> bool {
        if self.surveyed_land.at(x, z).is_some() {
            return false;
        }
        let ids = self.farm_buckets.get(&bucket(x, z)).into_iter().flatten();
        examined("cultivated", ids).any(|&i| self.farms[i].area.contains(x, z, 0.))
    }

    fn cover(&mut self, lo: [f64; 2], hi: [f64; 2], id: u32) {
        let (i0, j0) = bucket(lo[0], lo[1]);
        let (i1, j1) = bucket(hi[0], hi[1]);
        for j in j0..=j1 {
            for i in i0..=i1 {
                self.buckets.entry((i, j)).or_default().push(id);
            }
        }
    }

    /// Plants `r` as `planting` says ([`Self::planting`]).
    fn add_planted(&mut self, r: OrientedRect, planting: Planting) {
        let reach = r.half[0].hypot(r.half[1]);
        let [x, z] = r.centre;
        let id = self.gardens.len() as u32;
        self.gardens.push(r);
        self.garden_plantings.push(planting);
        let cell = |m: f64| (m / GARDEN_BUCKET_M).floor() as i64;
        for j in cell(z - reach)..=cell(z + reach) {
            for i in cell(x - reach)..=cell(x + reach) {
                self.garden_buckets.entry((i, j)).or_default().push(id);
            }
        }
    }

    /// Whether region-local `(x, z)` lies in a garden suburb district: lawns, driveways and a
    /// few yard trees among detached houses, not the roofscape's bare roofs.
    pub fn garden(&self, x: f64, z: f64) -> bool {
        self.planted(x, z).any(|p| p == Planting::Yards)
    }

    /// How region-local `(x, z)` is planted among the town's buildings, where it keeps more of
    /// its land's trees than the roofscape leaves: a garden suburb's yards, a cemetery; the
    /// more wooded where they meet.
    pub fn planting(&self, x: f64, z: f64) -> Option<Planting> {
        self.planted(x, z).max()
    }

    fn planted(&self, x: f64, z: f64) -> impl Iterator<Item = Planting> + '_ {
        let key = (
            (x / GARDEN_BUCKET_M).floor() as i64,
            (z / GARDEN_BUCKET_M).floor() as i64,
        );
        let ids = self.garden_buckets.get(&key).into_iter().flatten();
        examined("planted", ids)
            .filter(move |&&k| self.gardens[k as usize].contains(x, z, 0.0))
            .map(|&k| self.garden_plantings[k as usize])
    }

    /// Whether region-local `(x, z)` lies within `margin_m` (at most [`YARD_TREE_CLEAR_M`]) of a
    /// building's walls.
    pub fn near_building(&self, x: f64, z: f64, margin_m: f64) -> bool {
        let ids = self.buckets.get(&bucket(x, z)).into_iter().flatten();
        examined("near_building", ids).any(|&id| {
            id % 2 == 0
                && self.buildings[(id / 2) as usize]
                    .footprint
                    .contains(x, z, margin_m)
        })
    }

    fn add_building(&mut self, b: Building) {
        let r = b.footprint.half[0].hypot(b.footprint.half[1])
            + RESERVE_MARGIN_M.max(YARD_TREE_CLEAR_M);
        let [x, z] = b.footprint.centre;
        let id = 2 * self.buildings.len() as u32;
        self.buildings.push(b);
        self.cover([x - r, z - r], [x + r, z + r], id);
    }

    fn add_clearing(&mut self, r: OrientedRect, painted: bool, outline: Option<Outline>) {
        // Its buckets reach as far as a tree's crown clearance beyond it (its outline shares
        // its centre, and may reach a little past its corners), and a painted outline's as far
        // as the far side of a parcel it grazes ([`Self::grazes_parcel`]).
        let grazes = match outline {
            Some(_) if painted => {
                TOWN_PARCEL_MARGIN_M + f64::from(crate::landuse::parcels::MAX_PARCEL_DIAGONAL_M)
            }
            _ => 0.0,
        };
        let reach = r.half[0]
            .hypot(r.half[1])
            .max(outline.map_or(0.0, |o| o.reach_m()))
            + CROWN_CLEARANCE_M.max(grazes);
        let [x, z] = r.centre;
        let id = self.clearings.len() as u32;
        self.clearings.push(r);
        self.outlines.push(outline);
        self.painted.push(painted);
        let (i0, j0) = bucket(x - reach, z - reach);
        let (i1, j1) = bucket(x + reach, z + reach);
        for j in j0..=j1 {
            for i in i0..=i1 {
                self.clearing_buckets.entry((i, j)).or_default().push(id);
            }
        }
    }

    fn add_segment(&mut self, s: Segment) {
        let r = s.half_m + RESERVE_MARGIN_M;
        let lo = [s.a[0].min(s.b[0]) - r, s.a[1].min(s.b[1]) - r];
        let hi = [s.a[0].max(s.b[0]) + r, s.a[1].max(s.b[1]) + r];
        let id = 2 * self.segments.len() as u32 + 1;
        self.segments.push(s);
        self.cover(lo, hi, id);
    }

    /// Whether region-local `(x, z)` lies in a footprint or on a path, or within
    /// [`RESERVE_MARGIN_M`] of one.
    pub fn reserved(&self, x: f64, z: f64) -> bool {
        if self.surveys.iter().any(|s| s.near(x, z, RESERVE_MARGIN_M)) {
            return true;
        }
        if self.works.as_ref().is_some_and(|w| w.reserved(x, z)) {
            return true;
        }
        if self.surveyed_open(x, z) {
            return false;
        }
        let ids = self.buckets.get(&bucket(x, z)).into_iter().flatten();
        examined("reserved", ids).any(|&id| {
            let k = (id / 2) as usize;
            if id % 2 == 0 {
                self.buildings[k].footprint.contains(x, z, RESERVE_MARGIN_M)
            } else {
                let s = &self.segments[k];
                segment_distance(s.a, s.b, [x, z]) <= s.half_m + RESERVE_MARGIN_M
            }
        })
    }

    /// Whether region-local `(x, z)` lies on a town's or a city's built-up ground.
    pub fn urban(&self, x: f64, z: f64) -> bool {
        self.surveyed_land.at(x, z).map_or_else(
            || examined("urban", &self.urban).any(|r| r.contains(x, z, 0.0)),
            |c| c == crate::region::land_cover::Cover::Urban,
        )
    }

    /// Whether region-local `(x, z)` lies in a site's clearing: within [`CLEARING_MARGIN_M`] of
    /// its buildings (their outline, [`super::outline`]), where trees were felled for timber, fuel and fields.
    pub fn cleared(&self, x: f64, z: f64) -> bool {
        if self.surveys.iter().any(|s| s.near(x, z, 0.0)) {
            return true;
        }
        if self.works.as_ref().is_some_and(|w| w.reserved(x, z)) {
            return true;
        }
        if self.surveyed_open(x, z) {
            return false;
        }
        examined("cleared", self.clearings_at(x, z))
            .any(|&k| self.in_clearing(k as usize, x, z, 0.0))
    }

    /// Whether a tree standing at region-local `(x, z)` would reach a site's houses: within
    /// [`CROWN_CLEARANCE_M`] of its clearing, or in a landmark's precinct of open ground (trees
    /// keep off this; shrubs only off the footprints; a wild precinct keeps its trees).
    pub fn in_crown_reach(&self, x: f64, z: f64) -> bool {
        if self.surveys.iter().any(|s| s.near(x, z, CROWN_CLEARANCE_M)) || self.windy(x, z) {
            return true;
        }
        if self
            .works
            .as_ref()
            .is_some_and(|w| w.within(x, z, CROWN_CLEARANCE_M) || w.in_open_precinct(x, z))
        {
            return true;
        }
        if self.surveyed_open(x, z) {
            return false;
        }
        examined("in_crown_reach", self.clearings_at(x, z))
            .any(|&k| self.in_clearing(k as usize, x, z, CROWN_CLEARANCE_M))
    }

    /// Whether the field parcel under region-local `(x, z)` comes within
    /// [`TOWN_PARCEL_MARGIN_M`] of a painted village's or town's outline: the paint grazes it
    /// (a wild parcel turns to pasture, `terrain.wesl`'s `parcel_meets_town`), so no tree or
    /// shrub stands on it.
    pub fn grazes_parcel(&self, x: f64, z: f64) -> bool {
        let mut towns = examined("grazes_parcel", self.clearings_at(x, z))
            .filter_map(|&k| self.outlines[k as usize].filter(|_| self.painted[k as usize]))
            .peekable();
        if towns.peek().is_none() {
            return false;
        }
        let (centre, axis, half) = crate::landuse::parcels::footprint([x as f32, z as f32]);
        towns.any(|o| {
            o.meets_rect(
                centre.to_array(),
                axis.to_array(),
                half.to_array(),
                TOWN_PARCEL_MARGIN_M,
            )
        })
    }

    /// The clearings filed under the square region-local `(x, z)` lies in.
    fn clearings_at(&self, x: f64, z: f64) -> impl Iterator<Item = &u32> {
        self.clearing_buckets
            .get(&bucket(x, z))
            .into_iter()
            .flatten()
    }

    /// Whether `(x, z)` lies within `margin` of clearing `k`: its outline where it has one,
    /// else its rect.
    fn in_clearing(&self, k: usize, x: f64, z: f64, margin: f64) -> bool {
        match &self.outlines[k] {
            Some(o) => o.contains(x, z, margin),
            None => self.clearings[k].contains(x, z, margin),
        }
    }

    /// The buildings whose centres lie within `r` (m) of region-local `(x, z)`.
    pub fn buildings_near(&self, x: f64, z: f64, r: f64) -> impl Iterator<Item = &Building> + '_ {
        let (i0, j0) = bucket(x - r, z - r);
        let (i1, j1) = bucket(x + r, z + r);
        let mut ids: Vec<u32> = (j0..=j1)
            .flat_map(|j| (i0..=i1).map(move |i| (i, j)))
            .filter_map(|key| self.buckets.get(&key))
            .flatten()
            .copied()
            .filter(|id| id % 2 == 0)
            .collect();
        ids.sort_unstable();
        ids.dedup();
        ids.into_iter()
            .map(|id| &self.buildings[(id / 2) as usize])
            .filter(move |b| (b.footprint.centre[0] - x).hypot(b.footprint.centre[1] - z) <= r)
    }

    /// Every building, region-local.
    pub fn buildings(&self) -> &[Building] {
        &self.buildings
    }

    /// Every site's clearing, region-local ([`SettlementField::cleared`]'s rects): the ground the
    /// terrain paints without fields or forest.
    pub fn clearings(&self) -> &[OrientedRect] {
        &self.clearings
    }

    /// The clearings the terrain paint clears of fields, canopy and roofscape: all but the
    /// skyline districts', which it paves ([`Self::paved`]).
    pub fn painted_clearings(&self) -> impl Iterator<Item = &OrientedRect> {
        self.painted_land().map(|(r, _)| r)
    }

    /// [`Self::painted_clearings`] with each one's outline round its houses, where it has one.
    pub fn painted_land(&self) -> impl Iterator<Item = (&OrientedRect, Option<&Outline>)> {
        self.clearings
            .iter()
            .zip(&self.outlines)
            .zip(&self.painted)
            .filter(|(_, p)| **p)
            .map(|((r, o), _)| (r, o.as_ref()))
    }
}

/// The spatial hash's bucket holding region-local `(x, z)`.
pub(crate) fn bucket(x: f64, z: f64) -> (i64, i64) {
    ((x / BUCKET_M).floor() as i64, (z / BUCKET_M).floor() as i64)
}

/// The distance from `p` to the segment `ab`.
pub(crate) fn segment_distance(a: [f64; 2], b: [f64; 2], p: [f64; 2]) -> f64 {
    let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
    let len2 = dx * dx + dz * dz;
    let t = if len2 > 0.0 {
        (((p[0] - a[0]) * dx + (p[1] - a[1]) * dz) / len2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (p[0] - a[0] - t * dx).hypot(p[1] - a[1] - t * dz)
}

/// Adds `ring` to `rings`, or widens the one already centred within a metre of it (a ringed
/// city's districts each reach their own part of it).
pub fn add_ring(rings: &mut Vec<OrientedRect>, ring: OrientedRect) {
    match rings
        .iter_mut()
        .find(|r| (r.centre[0] - ring.centre[0]).hypot(r.centre[1] - ring.centre[1]) < 1.0)
    {
        Some(r) => r.half = [r.half[0].max(ring.half[0]), r.half[1].max(ring.half[1])],
        None => rings.push(ring),
    }
}

/// A bazaar street's rect in its site's frame: from the gateway to the street's end, its x
/// axis along the street, its half width out over the street, its colonnades and the clear
/// ground beside them, so the paint finds the street's open width as
/// `2 (half z − colonnade depth − clear)` and the gateway at `x = −half x`.
pub fn bazaar_rect(b: &super::city::SiteBazaar) -> OrientedRect {
    use super::temple_town::{BAZAAR_CLEAR_M, COLONNADE_M};
    OrientedRect {
        centre: b.at(b.length_m / 2.0, 0.0),
        half: [
            b.length_m / 2.0,
            b.width_m / 2.0 + COLONNADE_M[1] + BAZAAR_CLEAR_M,
        ],
        yaw: (-b.way[1]).atan2(b.way[0]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settlement::layout::{FORM_HOUSE, MATERIAL_REED};

    /// A layout's bounds are its houses' box and the margin round it, wherever it stands.
    #[test]
    fn trees_keep_off_a_mills_wind() {
        let field = SettlementField::default().with_windy([([500., -20.], 90.)]);
        for [x, z] in [[500., -20.], [580., -20.], [500., 60.], [530., -90.]] {
            assert!(field.in_crown_reach(x, z), "{x} {z}");
            assert!(!field.reserved(x, z) && !field.cleared(x, z), "{x} {z}");
        }
        assert!(!field.in_crown_reach(600., -20.) && !field.in_crown_reach(500., 75.));
    }

    #[test]
    fn a_layouts_bounds_hold_its_houses_and_the_margin() {
        let house = |centre: [f64; 2]| Building {
            footprint: OrientedRect {
                centre,
                half: [5.0, 3.0],
                yaw: 0.0,
            },
            height_m: 4.0,
            form: FORM_HOUSE,
            material: MATERIAL_REED,
        };
        let layout = Layout {
            buildings: vec![
                house([100.0, 40.0]),
                house([20.0, -30.0]),
                house([60.0, 90.0]),
            ],
            ..Layout::default()
        };
        let b = built_bounds(&layout, 7.0).unwrap();
        assert_eq!((b.centre, b.half, b.yaw), ([60.0, 30.0], [52.0, 70.0], 0.0));
        assert!(built_bounds(&Layout::default(), 7.0).is_none());
    }
}
