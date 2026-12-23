//! Terrain paint from the dated OHM cap triangles and skyline footprints used by the meshes.
//! A 12 m survey cell holds sixteen 3 m roof samples. Only occupied 192 m pages are uploaded.
use timefly_core::cell_map::{CellMap, CellSet};

use crate::prelude::*;
use timefly_core::region::land_cover::Cover;
use timefly_core::settlement::city::survey::MAPPED_CELL_M;

const PAGE: i32 = 16;
const SAMPLES: i32 = 4;
const MAPPED: u32 = 1 << 28;
// Measured skyline pieces share an entity pool. Keep their projected roofs at all distances
// so exhausting that pool never replaces them with invented houses or empty ground.
const POOLED: u32 = 1 << 29;
/// A mapped cell whose ground is paved between its houses: roofs cover at least
/// [`PAVED_ROOF_SHARE`] of the square [`PAVED_REACH`] cells round it each way (a 60 m square).
/// Round a lone building in a park or a garden the land's own ground runs up to its walls: its
/// 12 m cells stood on a dark pad wider than the house (Governors Island bug shot, 2026-12-18).
const PAVED: u32 = 1 << 30;
const PAVED_REACH: i32 = 2;
const PAVED_ROOF_SHARE: f64 = 0.3;
pub type PageKey = (i32, i32);
pub type Page = [u32; (PAGE * PAGE) as usize];

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct RoofPages {
    #[serde(with = "packed_pages")]
    pub pages: CellMap<PageKey, Box<Page>>,
    // Only a directory flag per 192 m page. Streets need no roof samples
    // and must not claim a roof cell or evict crops from open countryside.
    streets: CellSet<PageKey>,
}

/// [`RoofPages::pages`] as a list: serde has no arrays as long as a [`Page`].
mod packed_pages {
    use super::{CellMap, Page, PageKey};
    use serde::{Deserialize, Deserializer, Serializer, de::Error};

    pub fn serialize<S: Serializer>(
        pages: &CellMap<PageKey, Box<Page>>,
        s: S,
    ) -> Result<S::Ok, S::Error> {
        s.collect_seq(pages.iter().map(|(key, page)| (key, page.as_slice())))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        d: D,
    ) -> Result<CellMap<PageKey, Box<Page>>, D::Error> {
        Vec::<(PageKey, Vec<u32>)>::deserialize(d)?
            .into_iter()
            .map(|(key, page)| {
                let page = page
                    .into_boxed_slice()
                    .try_into()
                    .map_err(|_| D::Error::custom("a roof page's length"))?;
                Ok((key, page))
            })
            .collect()
    }
}

impl RoofPages {
    fn cell(&mut self, x: i32, z: i32) -> &mut u32 {
        let page = self
            .pages
            .entry((x.div_euclid(PAGE), z.div_euclid(PAGE)))
            .or_insert_with(|| Box::new([0; (PAGE * PAGE) as usize]));
        &mut page[(z.rem_euclid(PAGE) * PAGE + x.rem_euclid(PAGE)) as usize]
    }

    pub fn is_empty(&self) -> bool {
        self.pages.is_empty() && self.streets.is_empty()
    }

    /// The pages' bounds (region-local x, z; m), and how far they reach: a street's a page more.
    pub fn area(&self) -> Rect {
        let side = PAGE as f32 * MAPPED_CELL_M as f32;
        let pages = self.pages.keys().chain(&self.streets);
        pages.fold(Rect::EMPTY, |r, &(x, z)| {
            let at = Vec2::new(x as f32, z as f32) * side;
            r.union(Rect::from_corners(at - side, at + 2.0 * side))
        })
    }

    pub fn mark_streets(&mut self, streets: &crate::frontages::StreetFrontages) {
        self.streets.extend(streets.occupied_cells().map(|p| {
            let page = (p / (PAGE as f64 * MAPPED_CELL_M)).floor().as_ivec2();
            (page.x, page.y)
        }));
    }

    pub fn excludes_generated_fields(&self, p: DVec2, cover: Option<Cover>) -> bool {
        if cover.is_some() {
            return false;
        }
        let cell = (p / MAPPED_CELL_M).floor().as_ivec2();
        let page = (cell.x.div_euclid(PAGE), cell.y.div_euclid(PAGE));
        self.pages.get(&page).is_some_and(|p| {
            p[(cell.y.rem_euclid(PAGE) * PAGE + cell.x.rem_euclid(PAGE)) as usize] & MAPPED != 0
        })
    }

    pub fn cover(&mut self, x: i32, z: i32) {
        *self.cell(x, z) |= MAPPED;
    }

    /// Marks a cell as mapped and [`PAVED`], however few roofs stand round it.
    pub fn pave(&mut self, x: i32, z: i32) {
        *self.cell(x, z) |= MAPPED | PAVED;
    }

    /// Marks the mapped cells set close among other roofs as [`PAVED`], once every roof is in.
    pub fn mark_paved(&mut self) {
        let n = PAGE + 2 * PAVED_REACH;
        let side = 2 * PAVED_REACH + 1;
        let least = (PAVED_ROOF_SHARE * f64::from(side * side * SAMPLES * SAMPLES)).ceil() as u32;
        let keys: Vec<PageKey> = self.pages.keys().copied().collect();
        let mut counts = vec![0_u32; (n * n) as usize];
        for (px, pz) in keys {
            // Each cell's roof samples over the page and a border from its neighbours.
            counts.fill(0);
            for dz in -1..=1 {
                for dx in -1..=1 {
                    let Some(page) = self.pages.get(&(px + dx, pz + dz)) else {
                        continue;
                    };
                    for (i, &w) in (0..).zip(page.iter()) {
                        let x = i % PAGE + dx * PAGE + PAVED_REACH;
                        let z = i / PAGE + dz * PAGE + PAVED_REACH;
                        if (0..n).contains(&x) && (0..n).contains(&z) {
                            counts[(z * n + x) as usize] = (w & 0xffff).count_ones();
                        }
                    }
                }
            }
            let page = self.pages.get_mut(&(px, pz)).expect("listed page");
            for (i, w) in (0..).zip(page.iter_mut()) {
                if *w & MAPPED == 0 {
                    continue;
                }
                let (x, z) = (i % PAGE, i / PAGE);
                let roofs: u32 = (z..z + side)
                    .flat_map(|r| (x..x + side).map(move |c| (r * n + c) as usize))
                    .map(|j| counts[j])
                    .sum();
                if roofs >= least {
                    *w |= PAVED;
                }
            }
        }
    }

    /// Rasterize sample centres between the two crossings of each horizontal scanline. Caps
    /// already exclude all interior rings. OR joins wings and the independent building parts.
    pub fn triangle(&mut self, cap: [DVec2; 3], rgb: [u8; 3], pooled: bool) {
        let [r, g, b] = rgb.map(|v| u32::from(v >> 4));
        let colour = (((r << 8) | (g << 4) | b) << 16) | if pooled { POOLED } else { 0 };
        let [a, b, c] = cap.map(|p| p * (f64::from(SAMPLES) / MAPPED_CELL_M));
        let first = |v: f64| (v - 0.5).ceil() as i32;
        for z in first(a.y.min(b.y).min(c.y))..first(a.y.max(b.y).max(c.y)) {
            let y = f64::from(z) + 0.5;
            let mut left = f64::INFINITY;
            let mut right = f64::NEG_INFINITY;
            for (p, q) in [(a, b), (b, c), (c, a)] {
                if (p.y > y) != (q.y > y) {
                    let x = p.x + (q.x - p.x) * (y - p.y) / (q.y - p.y);
                    left = left.min(x);
                    right = right.max(x);
                }
            }
            let mut x = first(left);
            let end = first(right);
            while x < end {
                let cx = x.div_euclid(SAMPLES);
                let next = end.min((cx + 1) * SAMPLES);
                let bits = ((1u32 << (next - x)) - 1)
                    << (z.rem_euclid(SAMPLES) * SAMPLES + x.rem_euclid(SAMPLES));
                let cell = self.cell(cx, z.div_euclid(SAMPLES));
                *cell = merge(*cell, MAPPED | colour | bits);
                x = next;
            }
        }
    }
}

fn merge(a: u32, b: u32) -> u32 {
    // Where overlapping roofs at a pixel share a colour slot, use a stable representative.
    ((a | b) & (MAPPED | POOLED | PAVED | 0xffff)) | ((a & 0x0fff0000).max(b & 0x0fff0000))
}

/// Absolute page directory and packed sample masks after the immutable terrain features. The
/// final row gives the header index; a zero trailer on the ordinary feature buffer disables it.
pub fn append_atlas(rows: &mut Vec<[f32; 4]>, tiles: &[&RoofPages]) {
    let keys = tiles
        .iter()
        .flat_map(|tile| tile.pages.keys().chain(&tile.streets).copied());
    let Some(((min_x, min_z), (max_x, max_z))) = keys.map(|k| (k, k)).reduce(|(lo, hi), (a, b)| {
        (
            (lo.0.min(a.0), lo.1.min(a.1)),
            (hi.0.max(b.0), hi.1.max(b.1)),
        )
    }) else {
        return;
    };
    let width = (max_x - min_x + 1) as usize;
    let height = (max_z - min_z + 1) as usize;
    let header = rows.len();
    rows.push([min_x as f32, min_z as f32, width as f32, height as f32]);
    rows.resize(rows.len() + (width * height).div_ceil(4), [0.; 4]);
    for tile in tiles {
        let mut pages: Vec<_> = tile.pages.iter().collect();
        pages.sort_unstable_by_key(|(k, _)| *k);
        for (&(x, z), page) in pages {
            let i = (z - min_z) as usize * width + (x - min_x) as usize;
            let first = rows[header + 1 + i / 4][i % 4] as usize;
            let (words, _) = page.as_chunks::<4>();
            if first == 0 {
                rows[header + 1 + i / 4][i % 4] = rows.len() as f32;
                rows.extend(words.iter().map(|word| word.map(f32::from_bits)));
            } else {
                for (row, word) in rows[first..].iter_mut().zip(words) {
                    for (out, bits) in row.iter_mut().zip(word) {
                        *out = f32::from_bits(merge(out.to_bits(), *bits));
                    }
                }
            }
        }
    }
    // Flag streets after merging all roof pages. Negative directory entries
    // store -(start + 1), so -1 represents streets with no measured roofs.
    for &(x, z) in tiles.iter().flat_map(|tile| &tile.streets) {
        let i = (z - min_z) as usize * width + (x - min_x) as usize;
        let entry = &mut rows[header + 1 + i / 4][i % 4];
        if *entry >= 0. {
            *entry = -1. - *entry;
        }
    }
    let mut trailer = rows[header - 1];
    trailer[0] = header as f32;
    rows.push(trailer);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::survey::{CHUNK_M, MESH_RANGE_M};

    fn word(rows: &[[f32; 4]], x: i32, z: i32) -> u32 {
        let header = rows.last().unwrap()[0] as usize;
        if header == 0 {
            return 0;
        }
        let [px, pz, w, h] = rows[header].map(|f| f as i32);
        let i = x.div_euclid(PAGE) - px;
        let j = z.div_euclid(PAGE) - pz;
        if !(0..w).contains(&i) || !(0..h).contains(&j) {
            return 0;
        }
        let i = (j * w + i) as usize;
        let entry = rows[header + 1 + i / 4][i % 4];
        let page = if entry < 0. { -1. - entry } else { entry } as usize;
        if page == 0 {
            return 0;
        }
        let i = (z.rem_euclid(PAGE) * PAGE + x.rem_euclid(PAGE)) as usize;
        rows[page + i / 4][i % 4].to_bits()
    }

    fn rectangle(page: &mut RoofPages, x: f64, z: f64, width: f64, depth: f64) {
        let a = DVec2::new(x, z);
        let b = a + DVec2::new(width, 0.);
        let c = a + DVec2::new(width, depth);
        let d = a + DVec2::new(0., depth);
        for t in [[a, b, c], [d, c, a]] {
            page.triangle(t, [176, 80, 32], true);
        }
    }

    #[test]
    fn street_pages_preserve_neighbouring_roofs_and_open_land() {
        let mut streets = crate::frontages::StreetFrontages::default();
        streets.insert(1, DVec2::new(-80., 10.), DVec2::new(20., 10.), 3.);
        let mut roads = RoofPages::default();
        roads.mark_streets(&streets);
        assert!(!roads.is_empty());
        assert!(roads.pages.is_empty());
        assert!(!roads.excludes_generated_fields(DVec2::new(-10., 10.), None));
        let mut roofs = RoofPages::default();
        roofs.cover(0, 0);
        let mut rows = vec![[0.; 4]];
        append_atlas(&mut rows, &[&roads, &roofs, &roads]);
        assert_eq!(rows[1], [-1., 0., 2., 1.]);
        assert_eq!(rows[2][0], -1.);
        assert!(rows[2][1] < -1.);
        assert_eq!(word(&rows, -1, 0), 0);
        assert_eq!(word(&rows, 0, 0), MAPPED);
    }

    #[test]
    fn courtyard_and_cross_tile_roofs_keep_their_surveyed_shapes() {
        let mut west = RoofPages::default();
        let mut east = RoofPages::default();
        // An L extending across both zero axes, with an empty courtyard inside the survey.
        rectangle(&mut west, -12., -12., 6., 24.);
        rectangle(&mut east, -6., 6., 18., 6.);
        west.cover(0, -1);
        // A separate occupied page leaves an empty directory slot in between.
        west.cover(40, 0);
        let mut rows = vec![[0., 7., 0., 0.]];
        append_atlas(&mut rows, &[&east, &west]);
        assert_eq!(rows.last().unwrap()[1], 7.); // basin header survives streaming
        assert_eq!(word(&rows, -1, -1) & 0xffff, 0x3333);
        assert_eq!(word(&rows, -1, 0) & 0xffff, 0xff33);
        assert_eq!(word(&rows, 0, 0) & 0xffff, 0xff00);
        assert_eq!(word(&rows, 0, -1), MAPPED);
        assert_eq!(word(&rows, 0, 0) >> 16, (MAPPED | POOLED) >> 16 | 0xb52);
        assert_eq!(word(&rows, 19, 0), 0);
        assert_eq!(word(&rows, -50, 4), 0);
    }

    /// A lone house in a park keeps the land's ground round it; a block of close-set houses is
    /// paved between them, its courtyard too, out to the next page.
    #[test]
    fn only_close_set_houses_stand_on_paved_ground() {
        let mut roofs = RoofPages::default();
        // A lone 17 m house, its cells covered round it.
        rectangle(&mut roofs, -300., -300., 17., 17.);
        for x in -26..=-24 {
            for z in -26..=-24 {
                roofs.cover(x, z);
            }
        }
        // Another, in Venice, on the paving that runs from wall to wall there.
        rectangle(&mut roofs, -300., 300., 17., 17.);
        roofs.pave(-25, 25);
        // Terraces 9 m deep, 3 m apart, across a page edge (x = 192 m), round a courtyard.
        for row in 0..6 {
            rectangle(&mut roofs, 150., f64::from(row) * 12., 84., 9.);
        }
        for x in 12..19 {
            for z in 0..6 {
                roofs.cover(x, z);
            }
        }
        roofs.mark_paved();
        let word = |x: i32, z: i32| {
            roofs
                .pages
                .get(&(x.div_euclid(PAGE), z.div_euclid(PAGE)))
                .map_or(0, |p| {
                    p[(z.rem_euclid(PAGE) * PAGE + x.rem_euclid(PAGE)) as usize]
                })
        };
        let paved = |x: i32, z: i32| word(x, z) & PAVED != 0;
        assert!((-26..=-24).all(|x| (-26..=-24).all(|z| !paved(x, z))));
        assert!(paved(-25, 25), "Venice's paving");
        assert!(paved(14, 2) && paved(16, 3), "the terraces' block");
        assert_eq!(word(0, 0) & PAVED, 0, "no mapped cell, no flag");
        let shader = include_str!("../../timefly/assets/shaders/terrain.wesl");
        assert!(shader.contains(&format!("const MAPPED_PAVED: u32 = {PAVED:#x}u;")));
    }

    #[test]
    fn dated_building_blocks_replace_only_inferred_farmland() {
        let mut roofs = RoofPages::default();
        roofs.cover(-1, 0);
        let courtyard = DVec2::new(-7., 2.);
        assert!(roofs.excludes_generated_fields(courtyard, None));
        assert!(!roofs.excludes_generated_fields(courtyard, Some(Cover::Crops)));
        assert!(!roofs.excludes_generated_fields(courtyard, Some(Cover::Open)));
        assert!(!roofs.excludes_generated_fields(DVec2::new(1., 2.), None));
    }

    #[test]
    fn off_world_and_empty_surveys_leave_the_ordinary_paint_untouched() {
        let mut rows = vec![[1.; 4], [0.; 4]];
        append_atlas(&mut rows, &[&RoofPages::default()]);
        assert_eq!(rows.len(), 2);
        assert_eq!(word(&rows, 0, 0), 0);
        let shader = include_str!("../../timefly/assets/shaders/terrain.wesl");
        for (name, value) in [("SURVEY_MESH_M", MESH_RANGE_M), ("SURVEY_CHUNK_M", CHUNK_M)] {
            assert!(shader.contains(&format!("const {name}: f32 = {value:.1};")));
        }
        assert_eq!(MAPPED_CELL_M, 12.);
    }
}
