//! Surveyed ground for landmark mounds. The fine triangles fix the flight floor on turf.
use bevy_math::{Vec2, Vec3};
use serde::Deserialize;
use std::sync::LazyLock;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Grid {
    pub origin_m: [f32; 2],
    pub step_m: f32,
    pub cols: usize,
    pub rows: usize,
    /// Row by row along `z`, in decimetres above the site datum.
    pub heights_dm: Vec<i32>,
}

impl Grid {
    pub fn at(&self, i: usize, j: usize) -> f32 {
        self.heights_dm[j * self.cols + i] as f32 / 10.0
    }

    pub fn point(&self, i: usize, j: usize) -> Vec3 {
        Vec3::new(
            self.origin_m[0] + i as f32 * self.step_m,
            self.at(i, j),
            self.origin_m[1] + j as f32 * self.step_m,
        )
    }
}

pub static SILBURY: LazyLock<Grid> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../data/landmarks/sites/silbury-dtm.json"
    ))
    .expect("Silbury's surveyed ground")
});
/// Linear interpolation over the two triangles used by the full-detail mound renderer for `site`.
pub fn surface_for(site: &str, x: f32, z: f32) -> Option<f32> {
    match site {
        "silbury" => SILBURY.surface(x, z),
        _ => None,
    }
}

/// Linear interpolation over the two triangles used by the full-detail Silbury mound renderer.
pub fn surface(x: f32, z: f32) -> Option<f32> {
    surface_for("silbury", x, z)
}

impl Grid {
    pub fn surface(&self, x: f32, z: f32) -> Option<f32> {
        let g = self;

        let col = (x - g.origin_m[0]) / g.step_m;
        let row = (z - g.origin_m[1]) / g.step_m;
        if !(0.0..(g.cols - 1) as f32).contains(&col) || !(0.0..(g.rows - 1) as f32).contains(&row)
        {
            return None;
        }
        let (i, j) = (col as usize, row as usize);
        let (u, v) = (col.fract(), row.fract());
        let (a, b, c, d) = (
            g.at(i, j),
            g.at(i + 1, j),
            g.at(i, j + 1),
            g.at(i + 1, j + 1),
        );
        let h = if u >= v {
            (1. - u) * a + (u - v) * b + v * d
        } else {
            (1. - v) * a + (v - u) * c + u * d
        };
        (h > 0.).then_some(h)
    }
}

/// Fine relief in the exposed cut and on the hillside behind the two running tunnels.
pub struct PortalGround {
    pub grid: Grid,
    pub centre: Vec2,
    pub direction: Vec2,
}

impl PortalGround {
    pub fn local(&self, across: f32, along: f32) -> Vec2 {
        self.centre + self.direction * along + self.direction.perp() * across
    }

    /// Leave the front of the concrete galleries and their open track beds clear.
    pub fn open_cut(&self, across: f32, along: f32) -> bool {
        across.abs() < 16. && along < 12.
    }

    pub fn rise(&self, point: Vec2) -> Option<f32> {
        let d = point - self.centre;
        let (across, along) = (d.dot(self.direction.perp()), d.dot(self.direction));
        if self.open_cut(across, along) {
            return None;
        }
        self.grid.surface(across, along)
    }
}
pub fn portal(site: &str) -> Option<&'static PortalGround> {
    static UK: LazyLock<PortalGround> = LazyLock::new(|| PortalGround {
        grid: serde_json::from_str(include_str!(
            "../../../../data/landmarks/sites/folkestone-portal-ground.json"
        ))
        .expect("Castle Hill survey"),
        centre: Vec2::new(1872.5, -337.5),
        direction: Vec2::new(0.986, -0.164).normalize(),
    });
    static FR: LazyLock<PortalGround> = LazyLock::new(|| PortalGround {
        grid: serde_json::from_str(include_str!(
            "../../../../data/landmarks/sites/coquelles-portal-ground.json"
        ))
        .expect("Beussingue survey"),
        centre: Vec2::new(-1372., 134.25),
        direction: Vec2::new(-0.865, -0.501).normalize(),
    });
    match site {
        "folkestone" => Some(&UK),
        "coquelles" => Some(&FR),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surface_for_dispatches_by_site_name() {
        assert_eq!(surface_for("silbury", 0.0, 0.0), surface(0.0, 0.0));
        assert!(surface_for("other-mound", 0.0, 0.0).is_none());
    }
}
