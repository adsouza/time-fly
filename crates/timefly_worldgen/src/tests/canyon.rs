//! The canyon test that refines a burnt course with the generator's river builder, and the
//! river tile margin (moved from core's `hydrology::pass`).

use timefly_core::cube::CubeFace;
use timefly_core::deep_time::YearsBp;
use timefly_core::geo::RenderDir;
use timefly_core::hydrology::EraHydrology;
use timefly_core::hydrology::params::RIVER_MIN_DISCHARGE_M3S;
use timefly_core::hydrology::{CubeLattice, Down, HydroPrep, RiverGraph, RiverNode};
use timefly_core::region::frame::{EARTH_RADIUS_M, RegionFrame};
use timefly_core::testkit::{
    CANYON_COLS, CANYON_LATTICE, CANYON_ROW, CanyonPlateau, shipped_table,
};

const PRESENT: YearsBp = YearsBp(0.0);

fn down_node(rivers: &RiverGraph, n: &RiverNode) -> u32 {
    match n.down {
        Down::River(t) => rivers.nodes()[t as usize].node,
        Down::Ocean(j) | Down::Lake(_, j) | Down::Ice(j) | Down::Sink(j) => j,
    }
}

/// Whether the river follows `nodes` to the sea.
fn follows(h: &EraHydrology, nodes: &[u32]) -> Result<(), String> {
    for w in nodes.windows(2) {
        if h.is_ocean(w[0]) {
            return Ok(());
        }
        let k = h
            .rivers
            .index_of(w[0])
            .ok_or(format!("{} carries no river", w[0]))?;
        let n = h.rivers.nodes()[k as usize];
        match n.down {
            Down::Ocean(_) if h.is_ocean(w[1]) => {}
            _ if down_node(&h.rivers, &n) == w[1] => {}
            _ => return Err(format!("{n:?} does not drain to {}", w[1])),
        }
    }
    Err("the course never reaches the sea".into())
}

#[test]
fn a_burnt_course_is_refined_in_its_own_canyon() {
    use crate::generate::rivers::RiverBuilder;
    use timefly_core::region::REGION_SIZE_M;
    let canyon = CanyonPlateau::new();
    let table = shipped_table();
    let mut prep = HydroPrep::with_tables(CANYON_LATTICE, PRESENT, &[], &[])
        .with_today_rivers(vec![canyon.course()]);
    while !prep.step(&canyon, &canyon, &table, u32::MAX) {}
    let h = prep.finish();
    let l = CANYON_LATTICE;
    let (c0, c1) = CANYON_COLS;
    let course: Vec<u32> = (c0..=c1)
        .map(|c| l.node(CubeFace::PosX, c, CANYON_ROW))
        .collect();
    // The lattice's nodes stand on the plateau, 15 km off the canyon.
    let mid = course[course.len() / 2];
    assert!((canyon.km_to_course(l.dir(mid).0) - 15.0).abs() < 1.0);
    assert!(
        canyon.elevation(l.dir(mid).0) > canyon.elevation(l.dir(course[0]).0) + 800.0,
        "{} {} {}",
        canyon.elevation(l.dir(mid).0),
        canyon.elevation(l.dir(course[0]).0),
        canyon.len_km
    );
    let to_sea: Vec<u32> = (c0..=c1 + 1)
        .map(|c| l.node(CubeFace::PosX, c, CANYON_ROW))
        .collect();
    follows(&h, &to_sea).unwrap();
    // The region at the course's middle.
    let floor = |d: RenderDir| canyon.elevation(d.0);
    let key = |d: RenderDir| (d.0 * EARTH_RADIUS_M, 11);
    let mut b = RiverBuilder::new(
        &h,
        &RegionFrame { center: l.dir(mid) },
        REGION_SIZE_M / 2.0,
        timefly_core::hydrology::params::SUBPOINT_M,
        RIVER_MIN_DISCHARGE_M3S as f32,
    );
    while !b.step(&floor, &key, 997) {}
    let rivers = b.finish();
    let on_course = |river: u32| {
        let n = &h.rivers.nodes()[river as usize];
        let inner = &course[4..course.len() - 4];
        inner.contains(&n.node) && inner.contains(&down_node(&h.rivers, n))
    };
    let mut checked = 0;
    let (mut worst_km, mut worst_cut) = (0.0f64, 0.0f64);
    for sp in rivers.subpoints().iter().filter(|sp| on_course(sp.river)) {
        worst_km = worst_km.max(canyon.km_to_course(sp.dir));
        worst_cut = worst_cut.max(canyon.elevation(sp.dir) - f64::from(sp.level_m));
        checked += 1;
    }
    assert!(checked > 100, "{checked} sub-points on the course");
    assert!(
        worst_km <= 1.0,
        "the river leaves its canyon by {worst_km:.1} km"
    );
    assert!(
        worst_cut < 50.0,
        "the river runs {worst_cut:.0} m below the ground"
    );
}

#[test]
fn the_river_tile_margin_covers_the_fine_floor_window_and_the_corridor() {
    // The margin: at least the fine floor's window plus two lattice steps and the corridor,
    // and the widest river's speed baseline either side (`rivers`, Speed: ±10 km).
    let m = crate::generate::river_tile_margin_m(&CubeLattice { n: 900 });
    let spacing = CubeLattice { n: 900 }.mean_spacing_m();
    let outside_window = m - timefly_core::hydrology::params::FINE_FLOOR_WINDOW_M;
    assert!(
        outside_window > 2.4 * spacing && outside_window < 130_000.0,
        "{m}"
    );
}
