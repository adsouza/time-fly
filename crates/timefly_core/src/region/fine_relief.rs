//! Fine relief boxes: canyons the one-arcminute terrain smooths away, put back from a finer
//! survey (owner, 2026-12-11: "Can we fix the sides of the Grand Canyon so they are properly
//! steep?").
//!
//! - **Why.** A region's ground in today's eras is ETOPO 2022 at 60″ (about 1.85 km), each node
//!   the mean of the four cells round it, read bilinearly onto a lattice about 463 m apart. A
//!   canyon a few kilometres across loses most of its depth to that: against Copernicus GLO-30
//!   the Colorado at Phantom Ranch drew 330 m over its bed (about 1,050 m against 736 m), the
//!   rims about 200 m under theirs, and no wall was steeper than 14° where a twentieth of the
//!   canyon stands steeper than 30°. Colca, Yarlung Tsangpo, Copper Canyon and the rest lose
//!   as much (survey of 14 canyons, 2026-12-11).
//! - **The data** (`data/terrain/fine_relief.bin`, baked by `packaging/bake_fine_relief.py`):
//!   per box, GLO-30's mean over 6″ cells less the coarse ground at the same points (ETOPO
//!   node means, bilinear: what the tiles hold), in whole metres. Layout in the bake script's
//!   docs. Fourteen canyons (2026-12-11): the Grand Canyon's box takes the survey whole, over
//!   a plateau smooth all round it; the others keep it only in a corridor round the canyon's
//!   floor, fading out over 5–10 km, since a whole box read as a rectangle of sharp ground in
//!   country that is rugged all round (Colca, the Yarlung Tsangpo).
//! - **The rule.** [`FineRelief::residual_m`] is the box's residual read bilinearly, times a
//!   weight rising from 0 on the box's edge to 1 at its `feather_m` inside it, so the ground
//!   meets the coarse terrain without a step. The region generator adds it where the inner
//!   field's lattice is read, in eras drawn from today's terrain ([`FINE_RELIEF_MAX_YEARS`]):
//!   the drawn heights, the fine ground the water is fitted to and the floor the rivers settle
//!   on all see the canyon. The ridged-steps bake adds it to the 60″ ground too, so the course
//!   floors that seat the pass's rivers lie on the canyon's bed.

use crate::geo::{RenderDir, geo_to_latlon, geo_to_render, latlon_to_geo, render_to_geo};
use bevy_math::DVec3;
use std::sync::LazyLock;

/// Boxes are drawn in regions this young (years before present): the ICE-6G eras, whose ground
/// is today's terrain moved by the ice and the sea, as the surveyed hills are
/// ([`crate::landmarks::hills::HILLS_MAX_YEARS`]). Older eras draw the PaleoDEMs.
pub const FINE_RELIEF_MAX_YEARS: f64 = 26_000.0;

const MAGIC: &[u8; 8] = b"TFRELIEF";
const M_PER_DEG: f64 = 111_195.0;

/// One box: residuals on a lattice of whole arc-seconds, rows from the south.
#[derive(Clone, Debug, PartialEq)]
pub struct ReliefBox {
    pub id: String,
    /// The first sample (degrees).
    pub south: f64,
    pub west: f64,
    /// Between samples (degrees).
    pub step: f64,
    pub rows: usize,
    pub cols: usize,
    /// The band (m) inside the edge over which the relief fades in.
    pub feather_m: f64,
    /// `rows × cols` residuals (m), row-major from the south-west.
    pub resid: Vec<i16>,
    /// The box's centre and the cosine of the angle from it to its farthest corner: a cheap
    /// test on a direction before it is turned into degrees.
    centre: DVec3,
    reach_cos: f64,
}

impl ReliefBox {
    pub fn north(&self) -> f64 {
        self.south + self.step * (self.rows - 1) as f64
    }

    pub fn east(&self) -> f64 {
        self.west + self.step * (self.cols - 1) as f64
    }

    /// Whether a point lies in the box.
    pub fn holds(&self, lat: f64, lon: f64) -> bool {
        (self.south..=self.north()).contains(&lat) && (self.west..=self.east()).contains(&lon)
    }

    fn at(&self, i: usize, j: usize) -> f64 {
        f64::from(self.resid[i * self.cols + j])
    }

    /// The weighted residual (m) at a point the box holds.
    fn residual_m(&self, lat: f64, lon: f64) -> f64 {
        let u = ((lat - self.south) / self.step).clamp(0.0, (self.rows - 1) as f64);
        let v = ((lon - self.west) / self.step).clamp(0.0, (self.cols - 1) as f64);
        let (i, j) = (
            (u as usize).min(self.rows - 2),
            (v as usize).min(self.cols - 2),
        );
        let (fu, fv) = (u - i as f64, v - j as f64);
        let a = self.at(i, j) * (1.0 - fv) + self.at(i, j + 1) * fv;
        let b = self.at(i + 1, j) * (1.0 - fv) + self.at(i + 1, j + 1) * fv;
        let r = a * (1.0 - fu) + b * fu;
        let east_m = M_PER_DEG * lat.to_radians().cos();
        let edge_m = ((lat - self.south) * M_PER_DEG)
            .min((self.north() - lat) * M_PER_DEG)
            .min((lon - self.west) * east_m)
            .min((self.east() - lon) * east_m);
        r * smoothstep(0.0, self.feather_m, edge_m)
    }
}

fn smoothstep(e0: f64, e1: f64, x: f64) -> f64 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The decoded boxes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FineRelief {
    pub boxes: Vec<ReliefBox>,
}

/// Why the file was refused.
#[derive(Debug, PartialEq)]
pub struct ReliefError(pub String);

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], ReliefError> {
        let end = self.at.checked_add(n).filter(|&e| e <= self.bytes.len());
        let end = end.ok_or_else(|| ReliefError("the file ends early".into()))?;
        let out = &self.bytes[self.at..end];
        self.at = end;
        Ok(out)
    }
    fn u8(&mut self) -> Result<u8, ReliefError> {
        Ok(self.take(1)?[0])
    }
    fn u16(&mut self) -> Result<u16, ReliefError> {
        Ok(u16::from_le_bytes(
            self.take(2)?.try_into().expect("2 bytes"),
        ))
    }
    fn u32(&mut self) -> Result<u32, ReliefError> {
        Ok(u32::from_le_bytes(
            self.take(4)?.try_into().expect("4 bytes"),
        ))
    }
    fn i32(&mut self) -> Result<i32, ReliefError> {
        Ok(i32::from_le_bytes(
            self.take(4)?.try_into().expect("4 bytes"),
        ))
    }
    fn f32(&mut self) -> Result<f32, ReliefError> {
        Ok(f32::from_le_bytes(
            self.take(4)?.try_into().expect("4 bytes"),
        ))
    }
}

impl FineRelief {
    pub fn parse(bytes: &[u8]) -> Result<FineRelief, ReliefError> {
        use std::io::Read;
        let mut r = Reader { bytes, at: 0 };
        if r.take(8)? != MAGIC {
            return Err(ReliefError("not a fine relief file (bad magic)".into()));
        }
        let version = r.u32()?;
        if version != 1 {
            return Err(ReliefError(format!("unknown version {version}")));
        }
        let count = r.u32()?;
        let mut boxes = Vec::new();
        for _ in 0..count {
            let n = r.u8()? as usize;
            let id = String::from_utf8(r.take(n)?.to_vec())
                .map_err(|_| ReliefError("an id is not UTF-8".into()))?;
            let bad = |what: &str| ReliefError(format!("box {id}: {what}"));
            let (south_as, west_as) = (r.i32()?, r.i32()?);
            let (step_as, rows, cols) = (r.u16()?, r.u16()? as usize, r.u16()? as usize);
            let feather_m = f64::from(r.f32()?);
            let len = r.u32()? as usize;
            let frame = r.take(len)?;
            if step_as == 0 || rows < 2 || cols < 2 || feather_m.is_nan() || feather_m < 0.0 {
                return Err(bad("bad lattice"));
            }
            let mut raw = Vec::new();
            ruzstd::decoding::StreamingDecoder::new(frame)
                .map_err(|e| bad(&format!("zstd: {e}")))?
                .read_to_end(&mut raw)
                .map_err(|e| bad(&format!("zstd: {e}")))?;
            if raw.len() != rows * cols * 2 {
                return Err(bad("the samples don't fill the lattice"));
            }
            let resid = raw
                .as_chunks::<2>()
                .0
                .iter()
                .map(|&c| i16::from_le_bytes(c))
                .collect();
            let as_deg = |x: f64| x / 3600.0;
            let mut b = ReliefBox {
                id: id.clone(),
                south: as_deg(f64::from(south_as)),
                west: as_deg(f64::from(west_as)),
                step: as_deg(f64::from(step_as)),
                rows,
                cols,
                feather_m,
                resid,
                centre: DVec3::ZERO,
                reach_cos: 1.0,
            };
            if !(-90.0..=90.0).contains(&b.south)
                || !(-90.0..=90.0).contains(&b.north())
                || !(-180.0..=180.0).contains(&b.west)
                || !(-180.0..=180.0).contains(&b.east())
            {
                return Err(bad("off the globe"));
            }
            let dir = |lat: f64, lon: f64| geo_to_render(latlon_to_geo(lat, lon)).0;
            b.centre = dir(0.5 * (b.south + b.north()), 0.5 * (b.west + b.east()));
            b.reach_cos = [
                (b.south, b.west),
                (b.south, b.east()),
                (b.north(), b.west),
                (b.north(), b.east()),
            ]
            .into_iter()
            .map(|(lat, lon)| b.centre.dot(dir(lat, lon)))
            .fold(1.0, f64::min)
                - 1e-9;
            boxes.push(b);
        }
        if r.at != bytes.len() {
            return Err(ReliefError("bytes after the last box".into()));
        }
        Ok(FineRelief { boxes })
    }

    /// The relief (m) to add to the coarse ground at a point: the first box holding it, else 0.
    pub fn residual_m(&self, lat: f64, lon: f64) -> f64 {
        self.boxes
            .iter()
            .find(|b| b.holds(lat, lon))
            .map_or(0.0, |b| b.residual_m(lat, lon))
    }

    /// [`residual_m`](Self::residual_m) at a present-day direction.
    pub fn residual_at(&self, dir: RenderDir) -> f64 {
        let d = dir.0;
        if !self.boxes.iter().any(|b| b.centre.dot(d) >= b.reach_cos) {
            return 0.0;
        }
        let (lat, lon) = geo_to_latlon(render_to_geo(RenderDir(d.normalize())));
        self.residual_m(lat, lon)
    }
}

fn bytes() -> &'static [u8] {
    crate::packed::packed_bytes!("terrain/fine_relief.bin")
}

/// The shipped boxes, decoded on first use.
pub fn shipped() -> &'static FineRelief {
    static SHIPPED: LazyLock<FineRelief> =
        LazyLock::new(|| FineRelief::parse(bytes()).expect("the shipped fine relief decodes"));
    &SHIPPED
}

#[cfg(test)]
#[path = "fine_relief_tests.rs"]
mod tests;
