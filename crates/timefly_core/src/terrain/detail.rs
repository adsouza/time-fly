//! Detail relief (M4 design §5.1, plan Task 5). So far only the water margin, which the ecology
//! field's water-fade byte uses (Task 3, ruling R-P2); Task 5 adds the relief itself.

/// How far from drawn water (m) detail relief fades in: the ecology field's water-fade byte is
/// `smoothstep(0, DETAIL_WATER_MARGIN_M, d)` of the distance `d` to the nearest water.
pub const DETAIL_WATER_MARGIN_M: f64 = 600.0;
