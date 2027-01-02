//! Shared landmark model types, primitive builders, and world-site helpers.
//!
//! Pure: no ECS. Consumed by `timefly_landmarks` and the ten world-site crates
//! (`timefly_landmarks_{frangistan,west_asia,africa,south_asia,east_asia,southeast_asia,americas,art,engineering,civic}`).

pub mod aircraft;
pub mod beckon;
pub mod carved;
pub mod castles;
pub mod crag;
pub mod difference_engine;
pub mod doors;
pub mod flags;
pub mod fountains;
pub mod interiors;
pub mod mine;
pub mod models;
pub mod moving;
pub mod oil_rigs;
pub mod ornament;
pub mod paintings;
pub mod parts;
pub mod power;
pub mod presidents;
pub mod stadium;
pub mod stained;
pub mod surveyed_parts;
pub mod tanks;
#[cfg(feature = "test-support")]
#[path = "test_json_tests.rs"]
pub mod test_json;
#[cfg(feature = "test-support")]
#[path = "test_models_tests.rs"]
pub mod test_models;
pub mod whirl_meshes;
pub mod whirls;
pub mod world;

/// `params` as its variant `$v`, for tests: panics, naming the model, where it is another.
#[macro_export]
macro_rules! typed {
    ($params:expr, $v:ident) => {
        match &$params {
            timefly_core::landmarks::params::Params::$v(p) => p,
            other => panic!("expected {}, got {}", stringify!($v), other.model()),
        }
    };
}

pub use timefly_core::deep_time::CalendarYear;
pub use timefly_geom as geometry;
pub use timefly_geom::sculpt;
pub use timefly_people::bathing;

use bevy_math::DVec3;

/// How far (m) under the water's level what stands in a river or a strait is founded: past the
/// deepest bed the nymph can swim to, so that nothing ends in open water over it.
pub const RIVER_FOOTING_M: f32 = 60.0;

/// How far (m) a landmark on a pad is sunk below the lowest drawn ground under its footprint so
/// no corner floats.
pub const EMBED_M: f64 = 0.3;

/// The Bevy names the generators use, as `bevy::prelude` gave them in the shell.
pub mod prelude {
    pub use bevy_color::prelude::*;
    pub use bevy_math::prelude::*;
    pub use bevy_mesh::Mesh;
}

/// Where a mine's tunnel comes out of the hill: the ground is left out within `half_width_m` of
/// the line between `ends`, up to `height_m` over it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mouth {
    /// Its floor at the mouth, and where the hill has closed over it (m).
    pub ends: [DVec3; 2],
    pub half_width_m: f32,
    pub height_m: f32,
}

/// What the shell tells a landmark's model of the drawn ground it stands on, beside the
/// stage's own params: for a landmark on fixed ground, the street ends and, where the stage
/// gives a `ground_step_m`, the ground over its whole footprint. Empty on a pad.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Seat {
    /// The drawn ground's height above the base at the footprint's two ends (m, `seat`).
    pub approach_end_m: Option<[f32; 2]>,
    /// The drawn ground over the footprint.
    pub ground: Option<GroundGrid>,
}

/// The drawn ground over a fixed landmark's footprint, as heights above its base (less
/// `EMBED_M`) on a lattice from the footprint's `(-x, -z)` corner (`origin_m`, model space),
/// row by row along `z`. A field of monuments (Bagan's temples) seats each on its own ground.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroundGrid {
    pub origin_m: [f32; 2],
    pub step_m: f32,
    pub cols: usize,
    pub rows: usize,
    pub heights_m: Vec<f32>,
}

impl GroundGrid {
    /// The drawn ground (m over the base) at `(x, z)`, bilinear, clamped to the grid.
    pub fn at(&self, x: f32, z: f32) -> f32 {
        if self.cols < 2 || self.rows < 2 || self.heights_m.len() < self.cols * self.rows {
            return 0.0;
        }
        let fx = ((x - self.origin_m[0]) / self.step_m).clamp(0.0, (self.cols - 1) as f32 - 1e-4);
        let fz = ((z - self.origin_m[1]) / self.step_m).clamp(0.0, (self.rows - 1) as f32 - 1e-4);
        let (i, j) = (fx as usize, fz as usize);
        let (u, v) = (fx - i as f32, fz - j as f32);
        let h = |a: usize, b: usize| self.heights_m[(j + b) * self.cols + i + a];
        (h(0, 0) * (1.0 - u) + h(1, 0) * u) * (1.0 - v) + (h(0, 1) * (1.0 - u) + h(1, 1) * u) * v
    }
}
