//! Top-level settlement layout dispatcher, delegating to city, frontier, homestead, temple-town,
//! or the generic [`super::layout::base_layout`].

use super::model::Layout;
use super::{Site, Style, Tier};

/// The layout of `site` (module docs).
pub fn layout(site: &Site) -> Layout {
    if let Some(layout) = super::city::layout(site) {
        return layout;
    }
    if site.style == Style::Frontier {
        return super::frontier_town::layout(site);
    }
    if site.style == Style::Homesteads {
        return super::africa::homesteads(site);
    }
    if site.style == Style::TempleTown && site.tier >= Tier::MarketTown {
        return super::temple_town::layout(site);
    }
    super::layout::base_layout(site)
}
