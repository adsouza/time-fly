//! Dated OHM polygons inside the flight region. The bake triangulates polygon interiors,
//! including holes. The CPU and terrain shader walk the same spatial tree and use the same
//! priority at overlaps. No hit leaves the underlying land-use sample intact.
use super::solar_rows::Rows;
use bevy_math::{DVec2, Vec2, vec2};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Cover {
    Forest = 1,
    Crops,
    Open,
    Managed,
    Urban,
    /// A solar farm, with its [`Rows`].
    Solar,
}

impl Cover {
    pub const ALL: [Self; 6] = [
        Self::Forest,
        Self::Crops,
        Self::Open,
        Self::Managed,
        Self::Urban,
        Self::Solar,
    ];

    /// Cropland, pasture, built-up and clearing, in terrain texture channel order.
    pub fn shares(self) -> [f32; 4] {
        match self {
            Self::Forest => [0., 0., 0., 0.],
            Self::Crops => [1., 0., 0., 1.],
            Self::Open => [0., 1., 0., 1.],
            Self::Managed => [0., 0.65, 0., 0.65],
            Self::Urban => [0., 0., 1., 1.],
            Self::Solar => [0., 0., 0., 1.],
        }
    }
}

/// Painting and physical planting share one field's identity, axis and crop state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CropField {
    pub rank: u32,
    pub axis_deg: u8,
    pub tint: u8,
}

impl CropField {
    fn decode(code: u32, rank: u32) -> Option<Self> {
        let axis = ((code >> 3) & 255).checked_sub(1)?;
        (code & 7 == Cover::Crops as u32).then_some(Self {
            rank,
            axis_deg: axis as u8,
            tint: (code >> 11) as u8,
        })
    }

    /// The shader paints tilled soil below 0.25, green plants below 0.66 and ripe crops above.
    pub fn planted(self) -> bool {
        f32::from(self.tint) / 255. >= 0.25
    }
    pub fn ripe(self) -> bool {
        f32::from(self.tint) / 255. >= 0.66
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Survey(Arc<Vec<[f32; 4]>>);

impl Survey {
    pub fn rows(&self) -> &[[f32; 4]] {
        &self.0
    }

    pub fn from_rows(rows: Vec<[f32; 4]>) -> Self {
        Self(Arc::new(rows))
    }
    /// Validate the flat bounding-box tree before CPU or shader traversal.
    /// Every record occupies two rows. A box skips to the end of its subtree.
    pub(crate) fn decode(rows: Vec<[f32; 4]>) -> Result<Self, &'static str> {
        let (pairs, tail) = rows.as_chunks::<2>();
        if !tail.is_empty() {
            return Err("unpaired survey row");
        }
        let mut ends = Vec::new();
        for (i, pair) in pairs.iter().enumerate() {
            let start = i * 2;
            while ends.last() == Some(&start) {
                ends.pop();
            }
            if !pair.iter().flatten().all(|v| v.is_finite()) {
                return Err("non-finite survey row");
            }
            let [_, _, code, skip] = pair[1];
            if code == 0. {
                let limit = ends.last().copied().unwrap_or(rows.len());
                if skip < 2.
                    || skip.fract() != 0.
                    || !(skip as usize).is_multiple_of(2)
                    || skip as usize > limit - start
                {
                    return Err("survey box escape distance");
                }
                ends.push(start + skip as usize);
            }
        }
        Ok(Self::from_rows(rows))
    }

    /// Same two-row boxes, triangle edges and source ranks as the terrain fragment shader.
    fn sample(&self, x: f64, z: f64) -> (u32, u32) {
        let p = vec2(x as f32, z as f32);
        let mut i = 0;
        let mut rank = f32::INFINITY;
        let mut kind = 0;
        while i < self.0.len() {
            let [ax, ay, bx, by] = self.0[i];
            let [cx, cy, code, k] = self.0[i + 1];
            if code == 0. {
                if p.x < ax || p.y < ay || p.x > bx || p.y > by {
                    i += k as usize;
                    continue;
                }
            } else if k < rank {
                let [a, b, c] = [vec2(ax, ay), vec2(bx, by), vec2(cx, cy)];
                let edge = |a: Vec2, b: Vec2| (b - a).perp_dot(p - a);
                let (u, v, w) = (edge(a, b), edge(b, c), edge(c, a));
                if u.min(v).min(w) >= 0. || u.max(v).max(w) <= 0. {
                    kind = code as u32;
                    rank = k;
                }
            }
            i += 2;
        }
        (kind, rank as u32)
    }

    pub fn crop_field_at(&self, x: f64, z: f64) -> Option<CropField> {
        let (code, rank) = self.sample(x, z);
        CropField::decode(code, rank)
    }

    /// A planted run may reach a boundary from either tip or either side.
    pub fn fits_crop_row(&self, field: CropField, centre: DVec2, half: DVec2, side: DVec2) -> bool {
        [-half, DVec2::ZERO, half].into_iter().all(|end| {
            [-side, DVec2::ZERO, side].into_iter().all(|flank| {
                let p = centre + end + flank;
                self.crop_field_at(p.x, p.y) == Some(field)
            })
        })
    }

    /// Candidate surveyed parcels intersecting a close-detail plant tile. Their actual
    /// triangle membership is checked at the crown and ends of each row before planting.
    pub fn crop_fields(&self, min: Vec2, max: Vec2) -> Vec<CropField> {
        let overlaps =
            |l: f32, b: f32, r: f32, t: f32| l <= max.x && b <= max.y && r >= min.x && t >= min.y;
        let mut fields = Vec::new();
        let mut i = 0;
        while i < self.0.len() {
            let [ax, az, bx, bz] = self.0[i];
            let [cx, cz, code, rank] = self.0[i + 1];
            if code == 0. {
                if !overlaps(ax, az, bx, bz) {
                    i += rank as usize;
                    continue;
                }
            } else if let Some(field) = CropField::decode(code as u32, rank as u32)
                && overlaps(
                    ax.min(bx).min(cx),
                    az.min(bz).min(cz),
                    ax.max(bx).max(cx),
                    az.max(bz).max(cz),
                )
                && !fields.contains(&field)
            {
                fields.push(field);
            }
            i += 2;
        }
        fields
    }

    /// The triangles of solar farms that come into the box from `min` to `max`, each with its
    /// rows and its rank: a lower one lies over a higher.
    pub fn solar_fields(&self, min: Vec2, max: Vec2) -> Vec<([Vec2; 3], Rows, f32)> {
        let mut out = Vec::new();
        let mut i = 0;
        while i < self.0.len() {
            let [ax, az, bx, bz] = self.0[i];
            let [cx, cz, code, rank] = self.0[i + 1];
            let corners = [vec2(ax, az), vec2(bx, bz), vec2(cx, cz)];
            let (lo, hi) = if code == 0. {
                (corners[0], corners[1])
            } else {
                let [a, b, c] = corners;
                (a.min(b).min(c), a.max(b).max(c))
            };
            if lo.cmpgt(max).any() || hi.cmplt(min).any() {
                i += if code == 0. { rank as usize } else { 2 };
                continue;
            }
            if code as u32 & 7 == Cover::Solar as u32
                && let Some(rows) = Rows::of_code(code as u32)
            {
                out.push((corners, rows, rank));
            }
            i += 2;
        }
        out
    }

    pub fn at(&self, x: f64, z: f64) -> Option<Cover> {
        let kind = self.sample(x, z).0 & 7;
        match kind {
            1 => Some(Cover::Forest),
            2 => Some(Cover::Crops),
            3 => Some(Cover::Open),
            4 => Some(Cover::Managed),
            5 => Some(Cover::Urban),
            6 => Some(Cover::Solar),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_axes_and_extents_follow_each_mapped_crop_field() {
        // One 8 x 8 m field adjoining unsurveyed ground, rows at 35 degrees.
        let code = (2u32 | (36 << 3) | (202 << 11)) as f32;
        let survey = Survey::from_rows(vec![
            [0., 0., 8., 0.],
            [8., 8., code, 3.],
            [0., 0., 8., 8.],
            [0., 8., code, 3.],
        ]);
        let fields = survey.crop_fields(Vec2::splat(-4.), Vec2::splat(12.));
        assert_eq!(fields.len(), 1);
        let field = fields[0];
        assert_eq!(field.axis_deg, 35);
        assert!(field.planted() && field.ripe());
        assert!(!CropField { tint: 20, ..field }.planted());
        let axis = DVec2::from_angle(f64::from(field.axis_deg).to_radians());
        let fits = |p| survey.fits_crop_row(field, p, axis * 1.6, axis.perp() * 0.4);
        assert!(fits(DVec2::splat(4.)));
        assert!(!fits(DVec2::new(1.4, 4.)));
        assert!(!fits(DVec2::new(4., 7.)));
        assert!(
            survey
                .crop_fields(Vec2::splat(9.), Vec2::splat(10.))
                .is_empty()
        );
    }

    /// Forest leaves the land use alone; every other cover clears the ground and paints its own
    /// channel, managed land only partly as pasture.
    #[test]
    fn each_cover_paints_its_own_channel() {
        let shares = Cover::ALL.map(Cover::shares);
        assert_eq!(shares[0], [0.; 4]);
        for (i, cover) in Cover::ALL.iter().enumerate().skip(1) {
            let [crops, pasture, built, clearing] = shares[i];
            assert!(clearing > 0., "{cover:?}");
            let bare = if *cover == Cover::Solar { 1. } else { 0. };
            assert_eq!(crops + pasture + built + bare, clearing, "{cover:?}");
        }
        assert_eq!(Cover::Managed.shares()[1], 0.65);
        assert_eq!(Cover::Urban.shares()[2], 1.);
    }
}
