//! Which side of a town's wall a point stands on, for the city footprints that fill a traced
//! wall (`settlement::city::walls`) and the ground a wall keeps open outside it
//! ([`crate::works::Works::on_open_ground`]).

use bevy_math::DVec2;

/// Rays a point casts to find whether a traced wall encloses it, and the share of them that
/// must meet the wall: a gap where a stretch fell, or a river or shore the wall left open,
/// lets a few through.
pub const ENCLOSE_RAYS: usize = 24;
pub const ENCLOSE_SHARE: f64 = 0.625;

/// A straight run of a town's wall and the point its wall encloses, in one local frame (m).
#[derive(Clone, Copy, Debug)]
pub struct WallLine {
    pub ends: [DVec2; 2],
    pub inside: DVec2,
}

impl WallLine {
    /// The distance (m) from `p` to the run.
    fn distance(&self, p: DVec2) -> f64 {
        let [a, b] = self.ends;
        let run = b - a;
        let along = (p - a).dot(run) / run.length_squared().max(1e-9);
        p.distance(a + run * along.clamp(0.0, 1.0))
    }

    /// Whether `p` lies across the run's line from the point its wall encloses.
    fn faces(&self, p: DVec2) -> bool {
        let [a, b] = self.ends;
        let side = |q: DVec2| (b - a).perp_dot(q - a);
        side(p) * side(self.inside) < 0.0
    }

    /// Whether the ray from `p` along the unit `dir` meets the run within `reach` metres.
    fn meets(&self, p: DVec2, dir: DVec2, reach: f64) -> bool {
        let [a, b] = self.ends;
        let run = b - a;
        let across = dir.perp_dot(run);
        if across.abs() < 1e-9 {
            return false;
        }
        let along = (a - p).perp_dot(run) / across;
        let at = (a - p).perp_dot(dir) / across;
        (0.0..=reach).contains(&along) && (0.0..=1.0).contains(&at)
    }
}

/// The directions a point casts its [`ENCLOSE_RAYS`] rays in.
pub fn enclosing_rays() -> impl Iterator<Item = DVec2> {
    (0..ENCLOSE_RAYS)
        .map(|r| DVec2::from_angle(std::f64::consts::TAU * r as f64 / ENCLOSE_RAYS as f64))
}

/// Whether `p` stands outside the town walls `lines`: it faces the nearest run from without,
/// and fewer than [`ENCLOSE_SHARE`] of its rays meet a wall, or the water (`shore`, from a
/// point in a direction) a walled shore stops at, within `reach_m`. Either alone misjudges some
/// ground: the first a wall that bends in towards its town, the second the end of a wall by an
/// open shore.
pub fn outside(
    lines: &[WallLine],
    p: DVec2,
    reach_m: f64,
    shore: impl Fn(DVec2, DVec2) -> bool,
) -> bool {
    let nearest = lines
        .iter()
        .min_by(|a, b| a.distance(p).total_cmp(&b.distance(p)));
    if !nearest.is_some_and(|l| l.faces(p)) {
        return false;
    }
    let met = enclosing_rays()
        .filter(|&dir| lines.iter().any(|l| l.meets(p, dir, reach_m)) || shore(p, dir))
        .count();
    (met as f64) < ENCLOSE_RAYS as f64 * ENCLOSE_SHARE
}
