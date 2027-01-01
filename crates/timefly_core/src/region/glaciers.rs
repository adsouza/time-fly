//! Where glaciers lie: every glacier and ice cap on Earth but the two ice sheets, from
//! `data/terrain/glaciers.bin` (`tools/bakers/bake_glaciers.py`: the Randolph Glacier Inventory
//! 7.0's outlines about the year 2000, on 15″ cells).
//!
//! ICE-6G gives the ice sheets on one-degree cells, and the climatic snowline whitens whatever
//! stands high enough; neither knows that a tongue of the Aletsch reaches 2,000 m below the snow.
//! The map holds each cell's distance from a glacier's edge and its height over the median of the
//! ice round it. Cutting the distance elsewhere than at 0 grows or shrinks every glacier, and
//! [`ice`] cuts it by year ([`EDGE_SHIFT_M`]), farther out on the low tongues, which answer a
//! change of climate most. Above about the median height last winters' snow outlasts the summer;
//! below it the ice is bare.
//!
//! The generator writes bare ice into a texel's deposit byte ([`GlacierIce::surface`], the code
//! the volcanoes' dated ice caps have), which keeps plants, farms and houses off it and has the
//! terrain paint it, and the snow over the rest into the ice byte ([`GlacierIce::ice_byte`]). In
//! the ice ages the map only adds to the ice sheets: glaciers swell as the sea falls.

use std::sync::OnceLock;

use super::tiled::TiledMap;
use super::volcano::{Deposit, VolcanicSurface};
use crate::deep_time::{YearCe, YearsBp};
use crate::ease::smoothstep;

/// The file's magic: "Time Fly ice", version 1.
const MAGIC: &[u8; 4] = b"TFI1";
/// The map's layers (the bake's order).
const EDGE: usize = 0;
const HEIGHT: usize = 1;
/// How far (m) from an edge the map measures, and its steps (the bake's `EDGE_M`,
/// `EDGE_STEP_M`, `HEIGHT_STEP_M` and the level of the median height).
const EDGE_M: f64 = 480.0;
const EDGE_STEP_M: f64 = 80.0;
const HEIGHT_STEP_M: f64 = 60.0;
const MEDIAN_LEVEL: f64 = 5.0;
/// The Quaternary's start: before it no glacier is drawn from today's map.
pub const GLACIER_MAX_AGE_Y: f64 = 2_580_000.0;
/// The end of the last ice age: [`EDGE_SHIFT_M`] holds from here on, and the sea's fall before.
const HOLOCENE_Y: f64 = 11_700.0;
/// The sea's fall (m) at which the glaciers of an ice age stand at the map's reach.
const FULL_GLACIAL_FALL_M: f64 = 120.0;
/// How far below the median height (m) a tongue answers the climate twice as much as the ice at
/// the median.
const LOW_TONGUE_M: f64 = 200.0;
/// Half the width (m) of the band in which the edge, and the old snow's lower limit, fade.
const EDGE_RAMP_M: f64 = 150.0;
const SNOW_RAMP_M: f64 = 75.0;
/// How far the old snow's limit climbs (m) for each metre the edge draws back.
const SNOW_PER_EDGE: f64 = 0.8;

/// How far out (m) the glaciers' edges stood from those of the year 2000, by calendar year, in
/// the northern and the southern hemisphere.
///
/// The last two centuries are set by the Alps, the best surveyed: with these shifts the map's
/// Alpine ice covers 4,474 km² in 1850, 2,909 km² in the 1970s (Zemp et al. 2007) and 1,806 km²
/// in 2015 (Paul et al. 2020, doi:10.5194/essd-12-1805-2020) against 2,272 km² in 2000. Before
/// them: the Little Ice Age's long stand from 1600 to 1860 with its start about 1300, glaciers
/// about as small as in 2000 in the 8th to 13th centuries and for much of the first millennium
/// (Solomina et al. 2016), the advances from 4.4 to 2.1 thousand years ago, and glaciers smaller
/// than today's in the north of the early and middle Holocene, but larger in New Zealand and the
/// tropical Andes (Solomina et al. 2015). The sizes before 1850 are judgements.
const EDGE_SHIFT_M: [(YearCe, f64, f64); 18] = [
    (YearCe(-9_700.0), -60.0, 200.0),
    (YearCe(-8_000.0), -120.0, 150.0),
    (YearCe(-5_000.0), -150.0, 100.0),
    (YearCe(-3_000.0), -80.0, 80.0),
    (YearCe(-1_000.0), 60.0, 80.0),
    (YearCe(-200.0), 30.0, 50.0),
    (YearCe(100.0), 0.0, 30.0),
    (YearCe(600.0), 50.0, 50.0),
    (YearCe(900.0), 0.0, 30.0),
    (YearCe(1_200.0), 10.0, 40.0),
    (YearCe(1_400.0), 110.0, 110.0),
    (YearCe(1_600.0), 170.0, 170.0),
    (YearCe(1_860.0), 170.0, 170.0),
    (YearCe(1_900.0), 130.0, 130.0),
    (YearCe(1_930.0), 95.0, 95.0),
    (YearCe(1_975.0), 50.0, 50.0),
    (YearCe(2_000.0), 0.0, 0.0),
    (YearCe(2_015.0), -40.0, -40.0),
];

/// The ice byte of bare glacier ice: over every limit past which plants, houses and boulders
/// stay away, and under the cover at which `terrain.wesl` starts to paint snow.
pub const BARE_ICE: u8 = 80;
/// The deposit byte holds the share of a texel under ice in this many steps, from all of it down.
const SHARE_STEPS: f64 = 4.0;

fn bytes() -> &'static [u8] {
    crate::packed::packed_bytes!("terrain/glaciers.bin")
}

fn map() -> &'static TiledMap {
    static MAP: OnceLock<TiledMap> = OnceLock::new();
    MAP.get_or_init(|| TiledMap::read("glacier", bytes(), MAGIC, 8, 2))
}

/// The glacier ice at a point.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct GlacierIce {
    /// The share of the ground under ice (0 to 1): a half at a glacier's edge.
    pub share: f64,
    /// The share of that ice under snow that outlasts the summer.
    pub snow: f64,
}

impl GlacierIce {
    /// The deposit byte of the ground here: nothing off the ice.
    pub fn surface(self) -> VolcanicSurface {
        let missing = ((1.0 - self.share) * SHARE_STEPS).round() as u8;
        if missing >= SHARE_STEPS as u8 {
            return VolcanicSurface::default();
        }
        VolcanicSurface(Deposit::Ice as u8 | missing << 3 | u8::from(missing <= 2) << 5)
    }

    /// This ice where an ice sheet covers `sheet` of the land: as white as the sheet over it.
    pub fn under_sheet(self, sheet: f64) -> Self {
        Self {
            snow: self.snow.max(smoothstep(0.5, 1.0, sheet)),
            ..self
        }
    }

    /// The ice byte here, where the ground's own is `other`: bare ice stays [`BARE_ICE`] however
    /// white the climate paints the land, and old snow is as white as any.
    pub fn ice_byte(self, other: u8) -> u8 {
        if self.share < 0.5 {
            return other;
        }
        let bare = f64::from(BARE_ICE);
        (bare + (255.0 - bare) * self.snow).round() as u8
    }
}

/// How far out the edges stood (m) at `age`, and the sea `sea_m` over today's.
fn edge_shift_m(age: YearsBp, lat: f64, sea_m: f64) -> f64 {
    if age.0 > HOLOCENE_Y {
        return EDGE_M * (-sea_m / FULL_GLACIAL_FALL_M).clamp(0.0, 1.0);
    }
    let side = |&(_, north, south): &(YearCe, f64, f64)| if lat < 0.0 { south } else { north };
    let year = age.date();
    let after = EDGE_SHIFT_M.partition_point(|row| row.0 <= year);
    let Some(next) = EDGE_SHIFT_M.get(after) else {
        return side(&EDGE_SHIFT_M[after - 1]);
    };
    let Some(last) = after.checked_sub(1).map(|i| &EDGE_SHIFT_M[i]) else {
        return side(next);
    };
    let t = (year.0 - last.0.0) / (next.0.0 - last.0.0);
    side(last) + (side(next) - side(last)) * t
}

/// Today's signed distance (m) from a glacier's edge, positive on the ice, and the height (m)
/// over the median of the ice round it; `None` farther than the map's reach from any.
fn mapped(lat: f64, lon: f64) -> Option<(f64, f64)> {
    let m = map();
    let (mut distance, mut height, mut near) = (0.0, 0.0, 0.0);
    for (i, j, w) in m.round(lat, lon) {
        let level = m.byte(EDGE, i, j);
        if level == 0 {
            distance -= w * EDGE_M;
            continue;
        }
        distance += w * (f64::from(level - 1) * EDGE_STEP_M - EDGE_M);
        height += w * (f64::from(m.byte(HEIGHT, i, j)) - MEDIAN_LEVEL) * HEIGHT_STEP_M;
        near += w;
    }
    (near > 0.0).then(|| (distance, height / near))
}

/// The land and waters of Greenland, whose ice sheet the map leaves out: its outline (latitude and
/// longitude, degrees) down the middle of Nares Strait and Baffin Bay, and clear of Iceland.
const GREENLAND: [[f64; 2]; 16] = [
    [84.0, -58.0],
    [82.2, -61.5],
    [81.2, -64.5],
    [80.5, -67.5],
    [79.5, -72.0],
    [78.5, -74.5],
    [77.5, -75.5],
    [76.0, -73.0],
    [74.0, -66.0],
    [70.0, -59.0],
    [60.0, -56.0],
    [58.0, -45.0],
    [60.0, -38.0],
    [66.0, -32.0],
    [70.0, -18.0],
    [84.0, -8.0],
];
/// The ages (years) between which ICE-6G's ice takes over from the map: its last ice sheet
/// outside Greenland and Antarctica, on Baffin Island, was gone by about the first.
const SHEETS_GONE_Y: [f64; 2] = [3_000.0, 6_000.0];

/// How much of ICE-6G's ice stands at a present-day latitude and longitude (degrees) at `age`.
/// Its one-degree cells blur the ice of Alaska's and the Arctic's mountains over the valleys
/// between; once only such ice is left there, the map draws it alone.
pub fn ice_sheet_share(age: YearsBp, lat: f64, lon: f64) -> f64 {
    let [gone, whole] = SHEETS_GONE_Y;
    if age.0 >= whole || lat < -60.0 || in_greenland(lat, lon) {
        return 1.0;
    }
    smoothstep(gone, whole, age.0)
}

fn in_greenland(lat: f64, lon: f64) -> bool {
    let n = GREENLAND.len();
    (0..n)
        .filter(|&i| {
            let ([ay, ax], [by, bx]) = (GREENLAND[i], GREENLAND[(i + 1) % n]);
            (ay > lat) != (by > lat) && lon < ax + (lat - ay) * (bx - ax) / (by - ay)
        })
        .count()
        % 2
        == 1
}

/// The glacier ice at a present-day latitude and longitude (degrees) at `age`, with the sea
/// `sea_m` over today's.
pub fn ice(age: YearsBp, lat: f64, lon: f64, sea_m: f64) -> GlacierIce {
    if age.0 > GLACIER_MAX_AGE_Y {
        return GlacierIce::default();
    }
    let Some((distance, height)) = mapped(lat, lon) else {
        return GlacierIce::default();
    };
    let shift = edge_shift_m(age, lat, sea_m);
    let low = (-height / LOW_TONGUE_M).clamp(0.0, 1.0);
    let edge = distance + shift * (1.0 + low);
    let over = height + shift * SNOW_PER_EDGE;
    GlacierIce {
        share: smoothstep(-EDGE_RAMP_M, EDGE_RAMP_M, edge),
        snow: smoothstep(-SNOW_RAMP_M, SNOW_RAMP_M, over),
    }
}

#[cfg(test)]
mod tests;
