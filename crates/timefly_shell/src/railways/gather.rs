//! The first stage of a rebuild: reading what the tracks round the fly are built from. A dense
//! city holds tens of thousands of edges within the building range, 15 to 30 ms of reading, so a
//! rebuild reads them a few milliseconds a frame, on native builds too.
use std::time::Duration;

use bevy::platform::time::Instant;
use timefly_core::deep_time::CalendarYear;
use timefly_core::landmarks;
use timefly_core::transport::elevated::decks::Decks;
use timefly_railways::Cell;

use super::*;
use crate::work::FrameWindow;

/// How long a frame reads for. Laying the tracks afterwards takes 4 to 6 ms a frame.
pub(super) const GATHER_BUDGET: Duration = Duration::from_millis(3);

/// How many edges are read between looks at the clock: about 0.3 ms.
const EDGES_PER_STEP: usize = 256;

/// A rebuild under way.
pub(super) enum Rebuild {
    Gathering(Gathering),
    Laying(Build),
}

/// The tracks read so far round a spot, cell by cell.
pub(super) struct Gathering {
    build: Build,
    /// The cells left to read, the next one last.
    cells: Vec<Cell>,
    /// How far into the next cell's rail edges the reading is; `None` before its dated lines
    /// and streetcars.
    edge: Option<usize>,
    /// Whether every tile had settled at the start: only then does the clearance hold them all.
    pub(super) complete: bool,
}

/// The cells whose tracks a rebuild round `eye` reads: as far as any settlement tile reaches, at
/// every stop. A tile keeps the houses it was placed with, so a line it wasn't told of would run
/// through them.
pub(super) fn cells_round(grid: &RegionGrid, eye: DVec2) -> Vec<Cell> {
    let (lat, lon) = geo_to_latlon(render_to_geo(grid.spec.frame().local_to_dir(eye.x, eye.y)));
    nearby(lat, lon, BUILDING_RADIUS)
}

/// The landmark bridge at `site`, with the height its tracks run at.
fn crossing(scene: &TerrainScene, site: landmarks::Placed) -> RailCrossing {
    use crate::landmarks::{Seat, arches, bridges, seat};
    use timefly_core::landmarks::params::Params;
    let (base_m, approach_end_m) = seat(&scene.grid, &scene.settings, &site);
    let on_bridge = Seat {
        approach_end_m,
        ground: None,
    };
    let road = match &site.stage.params {
        Params::ArchBridge(a) => arches::rail_profile(a, &on_bridge).map(|f| Box::new(f) as _),
        Params::SuspensionBridge(b) => {
            bridges::rail_profile(b, &on_bridge).map(|f| Box::new(f) as _)
        }
        _ => None,
    };
    RailCrossing {
        site,
        base_m: base_m as f32,
        road,
    }
}

impl Gathering {
    /// Starts with what is few: the landmark bridges that carry tracks, the airfield strips to
    /// keep clear of, and the cable lines.
    pub(super) fn new(
        scene: &TerrainScene,
        eye: DVec2,
        mut cells: Vec<Cell>,
        complete: bool,
        decks: Option<&Decks>,
    ) -> Self {
        let spec = &scene.grid.spec;
        let crossings = landmarks::for_region_in(landmarks::table::shipped(), spec)
            .into_iter()
            .filter(|p| {
                carries_tracks(p) && p.centre.distance(eye) < RADIUS + p.half.length() + REBUILD_M
            })
            .map(|site| crossing(scene, site))
            .collect();
        let mut build = Build {
            crossings,
            ..default()
        };
        build.clearance.airfields = timefly_core::aviation::strips(spec)
            .into_iter()
            .filter(|r| r.distance(eye) < BUILDING_RADIUS + 500.)
            .collect();
        if let Some(decks) = decks {
            elevated::collect(&mut build, &spec.frame().basis(), eye, decks, &config());
        }
        cable::collect(
            &mut build,
            &scene.grid,
            &scene.settings,
            eye,
            spec.snapshot.year(),
            BUILDING_RADIUS,
        );
        cells.reverse();
        Self {
            build,
            cells,
            edge: None,
            complete,
        }
    }

    /// Reads on until `spent` says the frame has had enough; whether every cell is read.
    pub(super) fn advance<'a>(
        &mut self,
        grid: &RegionGrid,
        eye: DVec2,
        trams: &mut streetcars::Cache,
        tile: impl Fn(usize) -> Option<&'a RawTile>,
        mut spent: impl FnMut() -> bool,
    ) -> bool {
        let year = grid.spec.snapshot.year();
        let cfg = config();
        while let Some(&cell) = self.cells.last() {
            let from = match self.edge {
                Some(from) => from,
                None => {
                    self.read_streets(grid, eye, year, cell, trams, &cfg);
                    0
                }
            };
            let (data, classes) = tile(cell.tile).map_or((&[][..], &[][..]), |t| {
                let (start, end) = (t.offset(cell.slot), t.offset(cell.slot + 1));
                let classes = t.1.get(start / 12..end / 12).unwrap_or_default();
                (&t.0[HEADER + start..HEADER + end], classes)
            });
            let edges = data.len() / 12;
            let from = from.min(edges);
            let to = (from + EDGES_PER_STEP).min(edges);
            self.build.collect::<false>(
                grid,
                eye,
                year,
                cell,
                &data[12 * from..12 * to],
                classes.get(from..).unwrap_or_default(),
                &cfg,
            );
            if to < edges {
                self.edge = Some(to);
            } else {
                self.edge = None;
                self.cells.pop();
            }
            if spent() {
                break;
            }
        }
        self.cells.is_empty()
    }

    /// Reads `cell`'s dated lines over landmark bridges and its streetcars.
    fn read_streets(
        &mut self,
        grid: &RegionGrid,
        eye: DVec2,
        year: CalendarYear,
        cell: Cell,
        trams: &mut streetcars::Cache,
        cfg: &BuildConfig,
    ) {
        historical::collect(&mut self.build, grid, eye, year, cell, cfg);
        if year >= timefly_core::transport::FIRST_STREETCARS
            && let Some((data, classes)) = trams.get(&cell)
        {
            self.build
                .collect::<true>(grid, eye, year, cell, data, classes, cfg);
        }
    }

    /// The build to lay, and the clearance of its tracks.
    pub(super) fn finish(mut self) -> (Build, RailClearance) {
        let clearance = std::mem::take(&mut self.build.clearance);
        (self.build, clearance)
    }
}

/// The frame's share of reading, from now.
pub(super) fn frame_window() -> FrameWindow {
    FrameWindow::new(Instant::now(), GATHER_BUDGET)
}
