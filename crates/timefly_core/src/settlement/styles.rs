//! Which layout [`Style`] a culture builds in (the styles the owner approved on 2026-12-03).
//!
//! Each civilization in the shipped chronology that the archaeology ties to a style names it
//! here; the rest, and places no civilization covers, keep [`Style::Grid`]. Camps take their
//! own shapes whatever the culture. The references:
//!
//! - **Packed:** Jericho's and Tell Qaramel's clustered houses; Çatalhöyük's houses entered from
//!   the roof, wall to wall (Hodder 2006); the Kura–Araxes villages of clustered houses; the
//!   Minoan towns' agglutinated blocks (Gournia); the Ancestral Puebloan room blocks.
//! - **Longhouses:** the Linear Pottery houses, 20–40 m long and parallel (Bickle & Whittle
//!   2013); Bell Beaker, Hallstatt and La Tène farmsteads; Frankish and Viking halls; the
//!   Haida and Makah plank houses in rows along the beach.
//! - **Ring:** Trypillia's concentric rings round an empty centre (Müller et al. 2016); the
//!   Central Cattle Pattern of Bantu, Schroda and Toutswe homesteads (Huffman 2001); Valdivia,
//!   Saladoid and Marajoara villages round a plaza; Yangshao's Banpo and Jiangzhai round a
//!   central open space; Poverty Point's concentric ridges; Yayoi's ditched ring villages.

use super::Style;
use crate::culture::{Chronology, Regions, culture_at};
use crate::deep_time::YearsBp;
use crate::geo::{GeoDir, geo_to_latlon, latlon_to_geo};
use std::cell::RefCell;
use std::collections::HashMap;

/// The cultures with a style other than [`Style::Grid`], by their chronology names.
pub const CULTURE_STYLES: &[(&str, Style)] = &[
    ("Jericho", Style::Packed),
    ("Tell Qaramel", Style::Packed),
    ("Göbekli Tepe", Style::Packed),
    ("Çatalhöyük", Style::Packed),
    ("Kura–Araxes", Style::Packed),
    ("Minoans", Style::Packed),
    ("Ancestral Puebloans", Style::Packed),
    ("Linear Pottery", Style::Longhouses),
    ("Bell Beaker", Style::Longhouses),
    ("Celts (Hallstatt)", Style::Longhouses),
    ("La Tène", Style::Longhouses),
    ("Franks", Style::Longhouses),
    ("Carolingians", Style::Longhouses),
    ("Vikings", Style::Longhouses),
    ("Haida", Style::Longhouses),
    ("Makah", Style::Longhouses),
    ("Cucuteni–Trypillia", Style::Ring),
    ("Bantu farmers", Style::Ring),
    ("Schroda", Style::Ring),
    ("Toutswe", Style::Ring),
    ("Valdivia", Style::Ring),
    ("Saladoid", Style::Ring),
    ("Marajoara", Style::Ring),
    ("Yangshao", Style::Ring),
    ("Poverty Point", Style::Ring),
    ("Yayoi", Style::Ring),
];

/// The style of the culture named `name` ([`Style::Grid`] for one not listed).
pub fn style_for_culture(name: &str) -> Style {
    CULTURE_STYLES
        .iter()
        .find(|(n, _)| *n == name)
        .map_or(Style::Grid, |&(_, s)| s)
}

/// The cells (degrees of latitude and longitude) the style is read at: a site takes its cell
/// centre's style, so every region agrees and the lookup is made once a cell and age.
pub const STYLE_CELL_DEG: f64 = 0.25;

/// The style at `geo` and `age`: that of the culture of the smallest region with a covering
/// span ([`culture_at`] in the shipped chronology) at the centre of `geo`'s
/// [`STYLE_CELL_DEG`] cell, else [`Style::Grid`].
pub fn style_at(geo: GeoDir, age: YearsBp) -> Style {
    thread_local! {
        static CACHE: RefCell<HashMap<(i32, i32, u64), Style>> = RefCell::new(HashMap::new());
    }
    let (lat, lon) = geo_to_latlon(geo);
    let cell = (
        (lat / STYLE_CELL_DEG).floor() as i32,
        (lon / STYLE_CELL_DEG).floor() as i32,
    );
    let key = (cell.0, cell.1, age.0.to_bits());
    if let Some(s) = CACHE.with(|c| c.borrow().get(&key).copied()) {
        return s;
    }
    let centre = latlon_to_geo(
        (f64::from(cell.0) + 0.5) * STYLE_CELL_DEG,
        (f64::from(cell.1) + 0.5) * STYLE_CELL_DEG,
    );
    let chron = Chronology::shipped();
    let style = culture_at(chron, Regions::shipped(), centre, age)
        .first()
        .map_or(Style::Grid, |a| {
            style_for_culture(&chron.get(a.civilization).name)
        });
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() >= 4096 {
            c.clear();
        }
        c.insert(key, style);
    });
    style
}
