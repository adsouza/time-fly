//! Shared geographic ring/box primitives, territory IDs, and date helpers for `culture`.

use serde::Deserialize;

use crate::deep_time::YearCe;

/// A polygon ring of `(lon, lat)` pairs scaled by `1e7`.
pub type Ring = Vec<[i32; 2]>;

#[derive(Clone, Copy, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Area {
    Taiwan,
    Offshore,
    HongKong,
    Macao,
    AksaiChin,
    Shaksgam,
    Siachen,
    Ladakh,
    JammuKashmir,
    Azad,
    Gilgit,
    Tibet,
    Sevastopol,
    Crimea,
    Donbas,
    Ukraine,
    Golan,
    Separation,
    NorthernCyprus,
    CyprusBuffer,
    Abkhazia,
    SouthOssetia,
    SaharaWest,
    SaharaEast,
    Estonia,
    Latvia,
    Lithuania,
    TimorLeste,
    Korea,
    Ryukyu,
    Amami,
    Hawaii,
    Araucania,
    Hokkaido,
    Kurils,
    SouthSakhalin,
    Sapmi,
    Makah,
    HaidaGwaii,
    Nunaat,
    Nunavut,
    Nunavik,
    Inuvialuit,
    Nunatsiavut,
    Northland,
    Waikato,
    Aotearoa,
    Rekohu,
    KwaZuluNatal,
    WesternCape,
    EasternCape,
    Gauteng,
    Lesotho,
    Eswatini,
    SouthAfrica,
    Zimbabwe,
    Botswana,
    Mozambique,
    Malawi,
    Zambia,
    Namibia,
    Asante,
    Kinshasa,
    Kampala,
    Mombasa,
}

pub(super) const DAKHLA: [f64; 4] = [-16.1, 23.55, -15.75, 23.95];

pub(super) fn in_box([w, s, e, n]: [f64; 4], lon: f64, lat: f64) -> bool {
    w <= lon && lon <= e && s <= lat && lat <= n
}

pub(super) const fn date(year: u16, month: usize, day: u16) -> YearCe {
    YearCe::from_ymd(year, month, day)
}

pub(super) const fn bce(n: i32) -> f64 {
    (1 - n) as f64
}

pub(super) const fn rect(w: f64, s: f64, e: f64, n: f64) -> [[f64; 2]; 4] {
    [[w, s], [e, s], [e, n], [w, n]]
}

/// The Iranian plateau.
pub(super) const IRAN: &[[f64; 2]] = &[
    [44.0, 39.5],
    [48.0, 38.5],
    [54.0, 37.5],
    [61.0, 36.8],
    [61.5, 31.0],
    [61.8, 25.2],
    [57.0, 25.6],
    [54.0, 26.6],
    [50.5, 29.5],
    [48.6, 30.2],
    [47.5, 31.5],
    [45.5, 33.9],
    [44.5, 35.5],
    [44.0, 37.5],
];

pub fn cell(lon: f64, lat: f64) -> (u16, u16) {
    let x = ((lon + 180.).rem_euclid(360.) / 10.).floor() as u16;
    let y = ((lat + 90.) / 10.).floor().clamp(0., 17.) as u16;
    (x, y)
}

pub(super) fn outline<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Ring, D::Error> {
    let points = Vec::<[f64; 2]>::deserialize(d)?;
    Ok(points
        .into_iter()
        .map(|p| p.map(|v| (v * 1e7).round() as i32))
        .collect())
}

pub(super) fn within(rings: &[Ring], lon: f64, lat: f64) -> bool {
    let (x, y) = (lon * 1e7, lat * 1e7);
    let mut inside = false;
    for ring in rings {
        let Some(last) = ring.last() else { continue };
        let [mut u, mut v] = last.map(f64::from);
        for [a, b] in ring.iter().map(|p| p.map(f64::from)) {
            let side = (x - u) * (b - v) - (y - v) * (a - u);
            if side.abs() < 1e-5 && x >= a.min(u) && x <= a.max(u) && y >= b.min(v) && y <= b.max(v)
            {
                return true;
            }
            if (v > y) != (b > y) && x < u + (a - u) * (y - v) / (b - v) {
                inside = !inside;
            }
            (u, v) = (a, b);
        }
    }
    inside
}

pub(super) fn inside(outline: &[[f64; 2]], lon: f64, lat: f64) -> bool {
    let mut inside = false;
    let mut j = outline.len() - 1;
    for (i, &[x, y]) in outline.iter().enumerate() {
        let [u, v] = outline[j];
        if (y > lat) != (v > lat) && lon < x + (u - x) * (lat - y) / (v - y) {
            inside = !inside;
        }
        j = i;
    }
    inside
}
