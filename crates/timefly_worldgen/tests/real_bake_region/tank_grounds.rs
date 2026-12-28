//! The tanks' circuits on the ground that regions draw: dry, and no steeper than a tank drives.

use bevy_math::DVec2;
use timefly_core::deep_time::YearsBp;
use timefly_core::terrain::drawn::drawn_wet;
use timefly_core::terrain::{LodSettings, drawn_ground_m};
use timefly_core::transport::tanks::drives;

use super::lighthouse_shores::Drawn;

/// The steepest a circuit climbs or leans (rise over run). A tank climbs three times that, but a
/// column would crawl up it.
const STEEP: f64 = 0.2;

/// Checks the circuit of the ground `id` near `centre` in `year`, and prints how steep it is.
pub fn check(id: &str, centre: [f64; 2], year: i32, draw: impl Fn([f64; 2], YearsBp) -> Drawn) {
    let drawn = draw(centre, YearsBp::of_year(year));
    let drive = drives(&drawn.grid.spec)
        .into_iter()
        .find(|d| d.ground == id)
        .unwrap_or_else(|| panic!("no tanks at {id} in {year}"));
    let settings = LodSettings::region();
    let ground = |p: DVec2| f64::from(drawn_ground_m(&drawn.grid, &settings, p.x, p.y, 0));
    let lap_s = drive.course.length_m() / drive.column.speed_ms;
    let steps = (drive.course.length_m() / 3.0) as usize;
    let (mut steepest, mut low, mut high) = (0.0f64, f64::MAX, f64::MIN);
    for i in 0..steps {
        let pose = drive.pose(lap_s * i as f64 / steps as f64, 0, ground);
        assert!(
            !drawn_wet(&drawn.grid, pose.at.x, pose.at.z),
            "{id}'s circuit is under water at {}",
            pose.at
        );
        let up = pose.turn * bevy_math::DVec3::Y;
        steepest = steepest.max(up.x.hypot(up.z) / up.y);
        low = low.min(pose.at.y);
        high = high.max(pose.at.y);
    }
    println!("{id}: {low:.0} to {high:.0} m, no steeper than {steepest:.2}");
    assert!(steepest < STEEP, "{id} is as steep as {steepest:.2}");
}
