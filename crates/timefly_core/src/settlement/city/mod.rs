//! City fabric: the footprints of recorded cities through time and the districts drawn on them
//! ([`footprint`], [`fabric`]), their walls ([`walls`]), modern skylines ([`skyline`],
//! [`perimeter`]), GHSL outlines ([`ghsl`]), bicycle racks ([`bike_racks`]), corner
//! bins ([`street_bins`]), mailboxes ([`mailboxes`]), fire hydrants ([`hydrants`]), LinkNYC kiosks ([`link_kiosks`]), playgrounds
//! ([`playgrounds`], [`mapped_playgrounds`]) with New York's climb-on animals
//! ([`play_statues`]) and sprinklers ([`spray_showers`]), mapped car parks, pitches and
//! cemeteries ([`mapped_grounds`]), mapped tennis, basketball and handball courts ([`courts`]), the
//! uses of surveyed buildings in cemeteries and parks ([`building_uses`]), golf courses
//! ([`golf`]), the trees along streets ([`street_trees`]), the pigeons and crows on the telephone
//! wires ([`wire_birds`]), the squirrels in the trees ([`squirrels`]), the dumpsters with raccoons
//! in them ([`dumpsters`]), surveyed ground ([`survey`]) and the Harappan city plan ([`harappan`]).
//!
//! The rest of `settlement` (sites, villages, kits, farms) reaches the city only through the
//! names re-exported here (review 3 F8); the architecture check refuses a path into a city
//! module from outside it. The city reads the settlement's site model freely.

pub mod alexandria;
pub mod badgir;
pub mod bike_racks;
pub mod books;
pub mod building_uses;
pub mod cairo;
pub mod civic;
pub mod courts;
pub mod cycle_colours;
pub mod damascus;
pub mod dated_bridges;
pub mod dumpsters;
pub mod fabric;
pub mod footprint;
pub mod ghsl;
pub mod golf;
pub mod harappan;
pub mod hydrants;
pub mod level_courts;
pub mod link_kiosks;
pub mod mailboxes;
pub mod mapped_grounds;
pub mod mapped_playgrounds;
pub mod newspapers;
pub mod paving;
pub mod perimeter;
pub mod play_statues;
pub mod playgrounds;
pub mod replanned;
pub mod shop_streets;
pub mod shopfronts;
pub mod skyline;
pub mod slab_flats;
pub mod spray_showers;
pub mod squirrels;
pub mod stone_streets;
pub mod street_bins;
pub mod street_detail;
pub mod street_rows;
pub mod street_signs;
pub mod street_trees;
pub mod survey;
pub mod venice;
pub mod walls;
pub mod water_tower;
pub mod wire_birds;
pub mod worship;

use crate::region::frame::FrameBasis;
use crate::region::grid::RegionGrid;
use crate::spatial::TileRect;
use crate::{deep_time::YearsBp, geo::RenderDir};

use super::layout::Layout;
use super::{Site, SiteInputs, SiteOrigin, Tier};

pub use badgir::{BADGIRS_FROM_CE, rooftop_chance as badgir_chance};
pub use building_uses::BuildingUse;
pub use civic::Ground as CivicGround;
pub use fabric::District as FabricDistrict;
pub use fabric::{
    BlockSurvey, DISTRICT_CELLS, Grain, STATIONS_FROM_CE, SiteBazaar, StreetBlock, Surface, grain,
    on_ground, site_bazaars, site_grain, temples_held,
};
pub(in crate::settlement) use fabric::{has_historic_quarter_at, layout_with_brownstones};
pub(in crate::settlement) use footprint::cell_centre;
pub use footprint::{CELL_M, CITY_CLEARANCE_M, density_per_ha, lay, lay_sliced};
pub use ghsl::{ModernCity, prepare_epoch};
pub use playgrounds::Playground;
pub use shopfronts::{
    SHOPS, ShopEntry, ShopRegions, SignLanguage, active_in_region as shop_runs_in, nearest_city_km,
    shop_name,
};
pub use skyline::District as SkylineDistrict;
pub use skyline::{clearing, green_code, green_ground, street_code};
pub use squirrels::Squirrel;
pub use survey::{SurveyGround, frame_covers, in_building_window};
pub(in crate::settlement) use walls::{has_traced_wall_at, standalone_traced_wall_holds};
pub use water_tower::{WATER_TOWERS_FROM_CE, municipal_region as water_tower_region};
pub use wire_birds::WireBird;
pub use worship::{Faith, WORSHIP_FROM_CE, design_for as worship_design, faith_at, temple_design};

/// Whether a city draws its own ground at `dir` at `age`: a chosen skyline, or a recorded city's
/// footprint with [`CITY_CLEARANCE_M`] round it.
pub fn claims(grid: &RegionGrid, dir: RenderDir, age: YearsBp) -> bool {
    skyline::claims(dir, age)
        || footprint::covers(&footprint::region_footprints(grid), dir, CITY_CLEARANCE_M)
}

/// Whether `dir` lies inside a recorded city's modern outline ([`footprint::encloses`]).
pub fn encloses(grid: &RegionGrid, dir: RenderDir) -> bool {
    footprint::encloses(grid, &footprint::region_footprints(grid), dir)
}

/// The city sites in `tile`: the districts of chosen skylines, then of recorded cities' fabric.
pub fn sites_in(inputs: &SiteInputs, basis: &FrameBasis, tile: TileRect) -> Vec<Site> {
    let mut sites = skyline::sites_in(inputs.kits, basis, tile, inputs.age());
    sites.extend(fabric::sites_in(inputs, basis, tile));
    sites
}

/// The layout of a city's site: a skyline or fabric district, or a chosen Harappan city of
/// [`harappan::CITY_MIN_BUILDINGS`] or more (never a camp). `None` for every other site.
pub fn layout(site: &Site) -> Option<Layout> {
    match site.origin {
        SiteOrigin::Skyline(d) => Some(skyline::layout(d, site.centre)),
        SiteOrigin::Fabric(d) => Some(fabric::layout(d, site)),
        _ if site.tier != Tier::Camp
            && site.city
            && site.buildings >= harappan::CITY_MIN_BUILDINGS =>
        {
            Some(harappan::city(site, site.buildings as usize))
        }
        _ => None,
    }
}
