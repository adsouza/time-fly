//! The region fly's cruise speed: a multiple of its height above the drawn surface, so the
//! ground streams by at a readable rate at any height.

/// Speed per metre of height above ground, per second *(call)*: at the 8 km start the camera
/// crosses the 300 km inner field in about 40 s; at the clearance it skims at 120 m/s.
pub const SPEED_PER_M_AGL: f32 = 0.8;
/// The slowest cruise (m/s), near the ground.
pub const MIN_SPEED_MPS: f32 = 2.0;
/// The fastest cruise (m/s), high up.
pub const MAX_SPEED_MPS: f32 = 10_000.0;

/// The 1x speed (m/s) at `agl_m` above the drawn surface; the input scales it.
pub fn fly_speed(agl_m: f32) -> f32 {
    (agl_m * SPEED_PER_M_AGL).clamp(MIN_SPEED_MPS, MAX_SPEED_MPS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_speed_follows_the_height_between_its_bounds() {
        assert_eq!(fly_speed(0.0), MIN_SPEED_MPS);
        assert_eq!(fly_speed(150.0), 120.0);
        assert_eq!(fly_speed(1.0e9), MAX_SPEED_MPS);
    }
}
