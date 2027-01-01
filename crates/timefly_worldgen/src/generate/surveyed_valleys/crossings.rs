//! Bridge relief in the same coordinate system as the span. The local DEM restores
//! the valley and displaced shore at region resolution. Inside a cell, analytic
//! records carry the bed, water and landings through to both terrain consumers.
use super::*;
use timefly_core::landmarks::{self, Placed};
use timefly_core::region::grid::{Field, decode_river, encode_river};
use timefly_core::region::ground_feature::GroundShape;
use timefly_core::terrain::CROSSING_REACH_TEXELS;

mod originals;

const TARN_LEVEL_M: f32 = 341.;

// How fast (m per m) a river falls past its bridge (`Site::river`), over the least slope whose
// water runs.
const RIVER_GRADE: f32 = 2e-5;

const RECORD: usize = 24 + 2 + 81 * 81 * 2;

fn data() -> &'static [u8] {
    timefly_core::packed::bytes("landmarks/sites/bridge-valleys.bin")
}

fn survey(name: &str, centre: [f64; 2]) -> Option<Survey> {
    let row = data()
        .as_chunks::<RECORD>()
        .0
        .iter()
        .find(|r| r[..24].split(|&v| v == 0).next() == Some(name.as_bytes()))?;
    Some(Survey {
        centre,
        step_m: u16::from_le_bytes([row[24], row[25]]).into(),
        samples: &row[26..],
        reservoir: None,
    })
}

pub(super) fn grade(grid: &mut RegionGrid) {
    if grid.inner.spacing_m() > timefly_core::works::MAX_GRADED_STEP_M {
        return;
    }
    for p in landmarks::sites_in(landmarks::table::shipped(), &grid.spec, landmarks::stage_at) {
        // A lost span leaves the river in place between reconstructions.
        // Never restore a model, street, or reservation for a missing bridge.
        if !p.stage.state.has_footprint()
            && !matches!(
                p.entry.id.as_str(),
                "crossing-avignon" | "crossing-kintai" | "crossing-old-london"
            )
        {
            continue;
        }
        let Some(base) = p.entry.ground.height_m else {
            continue;
        };
        let crossing = p.entry.id.strip_prefix("crossing-");
        if crossing.is_none() && !originals::fitted(&p) {
            continue;
        }
        let name = crossing.unwrap_or(&p.entry.id);
        // Keep Venice's island mask and London's dated city surface. A modern
        // DSM there would restore roofs and embankments from the wrong century.
        if !matches!(name, "rialto" | "old-london")
            && let Some(map) = survey(name, p.entry.anchor)
        {
            let level = if name == "millau-viaduct" {
                f64::from(TARN_LEVEL_M)
            } else {
                base
            };
            surround(&mut grid.inner, &p, &map, level);
        }
        if name == "ponte-vecchio" {
            // The narrow Arno is carved after the ecology pass. Its coarse
            // cells still carry dry-ground relief, adding up to 0.8 m over
            // the level stone quays. Fade it at the two abutments as for
            // surveyed water cells, without touching the river heights.
            for x in [-50., 50.] {
                let q = p.point(x, 0.);
                if q.abs().max_element() <= grid.inner.size_m * 0.5 {
                    for i in timefly_core::terrain::taps(&grid.inner, q.x, q.y).0 {
                        grid.inner.ecology_mut()[i][ECOLOGY_WATER_FADE] = 0;
                    }
                }
            }
        }
        if name == "rome-ponte-santangelo" {
            lead_river_to(&mut grid.inner, p.centre);
        }
        let own = timefly_core::terrain::blended_water(grid, p.centre.x, p.centre.y);
        let first = grid.inner.ground_features_mut().len();
        let mut site = Site {
            p: &p,
            base,
            records: grid.inner.ground_features_mut(),
            cuts: vec![],
        };
        if crossing.is_some() {
            site.fit(name);
        } else {
            site.original(name);
        }
        // The shore blends can otherwise leave a sill across a channel.
        site.records.append(&mut site.cuts);
        // On a river of the region's own at the same level, the site's water runs with it: level
        // water is drawn as a lake's.
        if (f64::from(own.level_m) - base).abs() < 1. {
            let flow = DVec2::new(own.flow[0].into(), -f64::from(own.flow[1]));
            for record in &mut grid.inner.ground_features_mut()[first..] {
                if let GroundShape::GorgeWater(reach) = &mut record.shape
                    && reach.grade == 0.
                {
                    let along = DVec2::from_angle(reach.yaw_rad.into()).dot(flow) as f32;
                    reach.grade = if along == 0. {
                        0.
                    } else {
                        -RIVER_GRADE.copysign(along)
                    };
                }
            }
        }
    }
}

/// How far (m) from a bridge [`lead_river_to`] moves the river.
const LED_M: f64 = 600.;

/// Moves the drawn river's centreline onto `q`, a point on its true course. Texels 300 m apart
/// round off a town's tight bends, and the drawn river can pass beside its bridge. Shifts the
/// distances to the centreline that the river's texels hold, less with their distance from `q`.
/// Leaves the river alone where any of the four texels round `q` is none of its own.
fn lead_river_to(f: &mut Field, q: DVec2) {
    let (round, u, v) = timefly_core::terrain::taps(f, q.x, q.y);
    if q.abs().max_element() > f.size_m * 0.5 || !round.iter().all(|&i| f.is_river(i)) {
        return;
    }
    let n = f.res() as usize;
    let near = |f: &Field, i: usize| {
        let (x, z) = f.local_of((i / n) as u32, (i % n) as u32);
        (1. - DVec2::new(x, z).distance(q) / LED_M).max(0.) as f32
    };
    let offset = |f: &Field, i: usize| decode_river(f.river()[i])[3];
    let put = |f: &mut Field, i: usize, to: f32| {
        let [ribbon, east, north, from] = decode_river(f.river()[i]);
        f.redraw_river(
            i,
            encode_river(ribbon + from.abs() - to.abs(), east, north, to),
        );
    };
    let weights = [(1. - u) * (1. - v), u * (1. - v), (1. - u) * v, u * v];
    let (mut past, mut share) = (0., 0.);
    for (i, w) in round.into_iter().zip(weights) {
        past += w * offset(f, i);
        share += w * near(f, i);
    }

    let across = (LED_M / f.spacing_m()) as usize + 2;
    let span = |at: usize| at.saturating_sub(across)..(at + 1 + across).min(n - 1);
    let cells: Vec<[usize; 4]> = span(round[0] / n)
        .flat_map(|r| span(round[0] % n).map(move |c| r * n + c))
        .map(|i| [i, i + 1, i + n, i + n + 1])
        .collect();
    // How much wider than one river's a cell's distances spread, where they change side: over
    // 1, `blended_water` reads two rivers in it and draws none between them.
    let reach = CROSSING_REACH_TEXELS * f.spacing_m() as f32;
    let spread = |f: &Field, cell: &[usize; 4]| {
        let lo = cell.iter().map(|&i| offset(f, i)).fold(f32::MAX, f32::min);
        let hi = cell.iter().map(|&i| offset(f, i)).fold(f32::MIN, f32::max);
        let one = cell.iter().all(|&i| f.is_river(i)) && lo < 0. && hi > 0.;
        if one { (hi - lo) / reach } else { 0. }
    };
    let whole: Vec<_> = cells.iter().filter(|cell| spread(f, cell) <= 1.).collect();
    let mut texels: Vec<usize> = cells.iter().flatten().copied().collect();
    texels.sort_unstable();
    texels.dedup();
    for i in texels {
        if f.is_river(i) {
            put(f, i, offset(f, i) - past * near(f, i) / share);
        }
    }
    // Draw in the distances of a cell that the shift has spread too far. The river's line in it
    // depends on their ratios alone. Its neighbours share texels with it, so go over them again.
    for _ in 0..4 {
        for cell in &whole {
            let spread = spread(f, cell);
            if spread > 1. {
                for &i in *cell {
                    put(f, i, offset(f, i) * 0.98 / spread);
                }
            }
        }
    }
}

fn surround(f: &mut Field, p: &Placed, map: &Survey, base: f64) {
    let half = map.half_m();
    let extent = half * 2f64.sqrt();
    let step = f.spacing_m();
    let idx = |x: f64| {
        ((x + f.size_m / 2.) / step)
            .round()
            .clamp(0., f64::from(f.res() - 1)) as u32
    };
    let cols = idx(p.centre.x - extent)..=idx(p.centre.x + extent);
    let rows = idx(p.centre.y - extent)..=idx(p.centre.y + extent);
    for row in rows {
        for col in cols.clone() {
            let (x, z) = f.local_of(row, col);
            let delta = DVec2::new(x, z) - p.centre;
            let along = delta.dot(p.axis);
            let across = delta.dot(p.axis.perp());
            let edge = half - along.abs().max(across.abs());
            if edge <= 0. {
                continue;
            }
            let i = (row * f.res() + col) as usize;
            let (mut h, wet) = map.sample(along, across);
            // At sea level a bridge's shadow or the deck itself interrupts
            // the mapped water. Treat only zero-height cells beside water as sea.
            let sea = base == 0. && h < 0.5 && wet > 0.;
            // At Victoria Falls adjacent samples can be the upper pool
            // and the bottom of the canyon. Never interpolate the high pool
            // across the canyon walls. The narrow river is drawn below.
            let lower_zambezi =
                p.entry.id == "crossing-victoria-falls" && along.hypot(across) < 650.;
            let water = (wet >= 0.5 || sea) && !lower_zambezi;
            if water && (h - base).abs() < 4. {
                h = base;
            }
            let (bed, level) = valley_water(h, if water { 1. } else { 0. }, None);
            let t = (edge / (half * 0.4)).min(1.);
            let weight = (t * t * (3. - 2. * t)) as f32;
            let old = f.elevation_m()[i];
            let old_water = f.water_level_m()[i];
            let height = old + (bed as f32 - old) * weight;
            f.elevation_m_mut()[i] = height;
            // Move the wet mask with the valley. Blending an old river's absolute
            // level through a lowered bank would flood the whole shoulder.
            if weight >= 0.5 {
                f.river_mut()[i] = RIVER_NONE;
                f.water_level_m_mut()[i] = height + (level - bed) as f32;
                if water
                    || (along.abs() < p.half.x + step * 2. && across.abs() < p.half.y + step * 2.)
                {
                    f.ecology_mut()[i][ECOLOGY_WATER_FADE] = 0;
                }
            } else {
                f.water_level_m_mut()[i] = old_water + (height - old);
            }
        }
    }
}

struct Site<'a> {
    p: &'a Placed,
    base: f64,
    records: &'a mut Vec<GroundFeature>,
    cuts: Vec<GroundFeature>,
}

impl Site<'_> {
    fn point(&self, [x, z]: [f64; 2]) -> [f32; 2] {
        self.p.point(x, z).as_vec2().to_array()
    }

    // Local x and z intervals, elevation relative to the water, and blend distance.
    fn bank(&mut self, [a, b]: [f64; 2], [c, d]: [f64; 2], h: f64, fade: f32) {
        self.records.push(GroundFeature {
            centre: self.point([(a + b) * 0.5, (c + d) * 0.5]),
            half_span_m: ((b - a) * 0.5) as f32,
            elevation_m: (self.base + h) as f32,
            shape: GroundShape::Bank {
                yaw_rad: self.p.axis.to_angle() as f32,
                shoulder_m: fade,
                half_width_m: ((d - c) * 0.5) as f32,
            },
        });
    }

    fn water(&mut self, a: [f64; 2], b: [f64; 2], width: f32) {
        self.records.push(GroundFeature::gorge_water(
            self.point(a),
            self.point(b),
            [self.base as f32; 2],
            width,
        ));
    }

    // Link the local bed to the river bends on either side. Keep the full
    // channel beneath the bridge even where a survey classified its deck as land.
    fn course(&mut self, line: &[[f64; 2]], half: f32) {
        self.bed(line, half, (half * 0.20).clamp(3., 21.));
    }

    fn bed(&mut self, line: &[[f64; 2]], half: f32, shoulder_m: f32) {
        self.bed_at(line, half, shoulder_m, self.base as f32);
    }

    fn bed_at(&mut self, line: &[[f64; 2]], half: f32, shoulder_m: f32, level: f32) {
        for pair in line.windows(2) {
            self.reach([pair[0], pair[1]], half, shoulder_m, [level; 2]);
        }
    }

    fn reach(&mut self, [a, b]: [[f64; 2]; 2], half: f32, shoulder_m: f32, level: [f32; 2]) {
        let (a, b) = (self.point(a), self.point(b));
        let d = bevy_math::Vec2::from(b) - bevy_math::Vec2::from(a);
        let centre = (bevy_math::Vec2::from(a) + bevy_math::Vec2::from(b)) * 0.5;
        self.cuts.push(GroundFeature {
            centre: centre.to_array(),
            half_span_m: d.length() * 0.5,
            elevation_m: level[0].min(level[1]) - 2.,
            shape: GroundShape::Bed {
                yaw_rad: d.to_angle(),
                half_width_m: half,
                shoulder_m,
            },
        });
        self.records
            .push(GroundFeature::gorge_water(a, b, level, half + 18.));
    }

    // A reach of the region's own river, down the line from its first point, each stretch with
    // its half width. It falls just enough to flow: level water is drawn as a lake's.
    fn river(&mut self, line: &[([f64; 2], f32)], end: [f64; 2]) {
        let mut level = self.base as f32;
        for (i, &(a, half)) in line.iter().enumerate() {
            let b = line.get(i + 1).map_or(end, |next| next.0);
            let length = (b[0] - a[0]).hypot(b[1] - a[1]) as f32;
            let below = level - length * RIVER_GRADE;
            self.reach([a, b], half, (half * 0.20).clamp(3., 21.), [level, below]);
            level = below;
        }
    }

    // The thalweg is a flat strip below the datum. The banks rise smoothly
    // to the landing height over 'slope' metres on either side.
    fn channel(&mut self, [left, right]: [f64; 2], [bed, slope]: [f64; 2], run: f64, height: f64) {
        let mid = (left + right) / 2.;
        let x = bed / 2.;
        let z = run / 2.;
        self.bank(
            [left - 4., right + 4.],
            [-z, z],
            height,
            (height * 1.4 + 20.) as f32,
        );
        self.bank([mid - x, mid + x], [-z - 2., z + 2.], -2., slope as f32);
        self.water([mid, -z], [mid, z], ((right - left) * 0.5 + 12.) as f32);
    }

    fn fit(&mut self, name: &str) {
        let _ = self.fit_part_1(name) || self.fit_part_2(name) || self.fit_part_3(name);
    }

    fn fit_part_1(&mut self, name: &str) -> bool {
        match name {
            "stari-most" => {
                self.course(
                    &[
                        [-90., -260.],
                        [-34., -120.],
                        [0., -32.],
                        [0., 44.],
                        [73., 310.],
                    ],
                    13.,
                );
                self.channel([-74., 74.], [26., 9.], 64., 15.9);
            }
            "golden" => {
                self.bank([-66., 66.], [-30., 32.], 0., 50.);
                // Both ends turn back onto the ridge. Support the trails
                // beyond the lip without lifting the hollow under the hands.
                self.bank([-81., 81.], [18., 69.], 17.9, 26.);
            }
            "kintai" => {
                self.course(
                    &[
                        [-270., -690.],
                        [0., -180.],
                        [0., 180.],
                        [180., 530.],
                        [570., 820.],
                    ],
                    78.,
                );
                if self.p.stage.state.has_footprint() {
                    self.channel([-99., 99.], [158., 15.], 195., 4.9);
                }
            }
            "landwasser" => {
                self.bed(
                    &[
                        [210., -228.],
                        [112., -120.],
                        [57., -61.],
                        [7., -27.],
                        [0., 47.],
                        [-65., 220.],
                    ],
                    6.,
                    32.,
                );
                self.channel([-69., 69.], [19., 51.], 92., 64.9);
                self.bank([78., 116.], [-25., 186.], 83., 15.);
            }
            "dom-luis" => {
                self.course(
                    &[
                        [35., -1050.],
                        [0., -260.],
                        [0., 170.],
                        [-45., 500.],
                        [-120., 940.],
                    ],
                    79.,
                );
                self.channel([-199., 199.], [149., 12.], 220., 10.4);
                for side in [-1., 1.] {
                    let x = side * 200.;
                    self.bank([x - 6., x + 6.], [-40., 40.], 59.9, 97.);
                }
            }
            "khaju" => {
                self.course(&[[-24., -491.], [0., -180.], [0., 180.], [25., 501.]], 51.);
                self.channel([-72., 72.], [120., 8.], 350., 4.7);
            }
            "puente-nuevo" => {
                self.bed(
                    &[[-55., -170.], [0., -53.], [0., 46.], [47., 157.]],
                    4.,
                    23.,
                );
                self.channel([-40., 40.], [11., 26.], 90., 97.9);
            }
            "chengyang" => {
                self.course(&[[-73., -240.], [0., -50.], [0., 40.], [59., 220.]], 16.);
                self.channel([-34., 34.], [43., 10.], 86., 5.9);
            }
            "victoria-falls" => {
                self.bed(
                    &[
                        [-38., -470.],
                        [-122., -306.],
                        [-113., -213.],
                        [-15., -85.],
                        [0., 85.],
                        [-64., 234.],
                        [-200., 434.],
                    ],
                    25.,
                    45.,
                );
                self.channel([-110., 110.], [55., 69.], 145., 127.9);
                self.water([0., -335.], [0., 335.], 280.);
            }
            "gateshead" => {
                self.course(
                    &[
                        [10., -730.],
                        [0., -112.],
                        [0., 115.],
                        [-52., 440.],
                        [-146., 740.],
                    ],
                    47.,
                );
                self.channel([-68., 68.], [105., 10.], 190., 4.9);
            }
            "jk" => {
                self.course(&[[0., -481.], [0., 488.]], 468.);
                self.channel([-620., 620.], [1050., 60.], 410., 6.);
            }
            // A transporter bridge lands its moving cabin, not the overhead girder.
            "vizcaya" => {
                self.course(&[[-62., -460.], [0., -93.], [0., 143.], [29., 450.]], 64.);
                self.channel([-143., 143.], [135., 11.], 164., 1.9);
            }
            _ => return false,
        }
        true
    }

    fn fit_part_2(&mut self, name: &str) -> bool {
        match name {
            "octavio-frias" => {
                self.course(&[[0., -940.], [0., 940.]], 47.);
                self.channel([-381., 381.], [97., 22.], 548., 9.);
                for s in [-1., 1.] {
                    let x = s * 373.;
                    // The two roads swap sides as they cross at the pylon.
                    for deck in [-1., 1.] {
                        let z = 115. + 122. * s * deck;
                        self.bank([x - 6., x + 6.], [z - 15., z + 15.], 21.9 + 6. * deck, 119.);
                    }
                }
            }
            "rialto" => {
                // Venetian stone quays stand ~1.5 m above the lagoon. Pinch the Grand Canal
                // to ~29 m through the Rialto narrows so the 48 m bridge lands directly on
                // the quays. The rest of it is dug along its own course
                // (`timefly_core::landmarks::canals::dug`).
                self.bank([-44., 44.], [-28., 28.], 1.5, 12.);
                self.bed(
                    &[[-10., -40.], [-3.6, -11.3], [0., 0.], [-4., 45.]],
                    13.,
                    3.5,
                );
            }
            "charles" => {
                self.course(
                    &[
                        [100., -770.],
                        [42., -283.],
                        [35., 150.],
                        [15., 450.],
                        [-40., 830.],
                    ],
                    120.,
                );
                self.channel([-259., 259.], [351., 72.], 202., 13.9);
            }
            "qeswachaka" => {
                self.bed(&[[-30., -130.], [0., -40.], [0., 27.], [34., 145.]], 4., 7.);
                self.channel([-17., 17.], [10., 9.], 49., 16.9);
                self.bank([-26., -14.], [0., 51.], 16.9, 13.);
                self.bank([14., 26.], [-51., 0.], 16.9, 13.);
                // The gorge cuts deeper than the dry water offset beneath
                // the plateau. Use the river level on both low ledges.
                self.water([0., -51.], [0., 51.], 29.);
            }
            "akashi" => {
                self.bank([-1910., 1910.], [-48., 48.], -5., 70.);
                self.water([-1950., 0.], [1950., 0.], 110.);
                self.bank([-2330., -1960.], [-32., 32.], 4., 55.);
                self.bank([1960., 2850.], [-34., 34.], 7., 80.);
                self.bank([-2420., -2360.], [-30., 30.], 66.9, 132.);
                self.bank([2890., 2960.], [-35., 35.], 49.9, 170.);
            }
            "bixby" => {
                self.bed(&[[23., -300.], [0., -45.], [0., 270.]], 4., 66.);
                self.channel([-116., 116.], [11., 100.], 141., 80.9);
            }
            "chain" => {
                self.course(&[[-32., -770.], [0., -282.], [0., 300.], [45., 740.]], 147.);
                self.channel([-191., 191.], [303., 33.], 227., 11.9);
            }
            "henderson" => {
                self.bank([-155., 155.], [-35., 35.], 35.9, 100.);
                self.bank([-19., 19.], [-46., 46.], 0., 115.);
            }
            "sheikh-zayed" => {
                self.course(
                    &[
                        [0., -393.],
                        [-39., -144.],
                        [-42., 90.],
                        [92., 450.],
                        [255., 715.],
                    ],
                    98.,
                );
                // Blend down to the low island over the approach run. The
                // shorter transverse shoulder leaves a step on both roads.
                for x in [-421., 421.] {
                    self.bank([x - 13., x + 13.], [-21., 21.], 22.9, 212.);
                }
                self.channel([-430., 430.], [379., 184.], 168., 22.9);
            }
            "oresund" => {
                // The Peberholm and Lernacken rail approaches enter the cut
                // below the motorway. Keep the surface between those levels.
                self.course(
                    &[
                        [-3450., -298.],
                        [-2000., -100.],
                        [0., 0.],
                        [2100., -97.],
                        [4180., -385.],
                    ],
                    65.,
                );
                self.water([-3550., -310.], [0., 0.], 370.);
                self.water([0., 0.], [4300., -403.], 421.);
                self.bank([-3940., -3520.], [-389., -282.], 3., 95.);
                self.bank([4250., 4750.], [-535., -347.], 4., 120.);
                // Spread the descent to each island over the road approach.
                self.bank([-3570., -3540.], [-334., -285.], 12.9, 115.);
                self.bank([4270., 4300.], [-437., -380.], 12.9, 115.);
            }
            "howrah" => {
                self.course(&[[34., -970.], [0., -140.], [0., 155.], [-70., 960.]], 213.);
                self.channel([-355., 355.], [441., 107.], 210., 11.9);
            }
            "erasmus" => {
                self.course(&[[-80., -630.], [0., -200.], [0., 190.], [88., 612.]], 213.);
                self.channel([-410., 410.], [511., 65.], 236., 5.);
            }
            _ => return false,
        }
        true
    }

    fn fit_part_3(&mut self, name: &str) -> bool {
        match name {
            "nongriat" => {
                self.course(&[[-23., -68.], [0., -22.], [0., 22.], [18., 70.]], 3.);
                self.channel([-14., 14.], [8., 7.], 35., 4.9);
            }
            "dragon" => {
                self.course(
                    &[[-42., -970.], [0., -250.], [0., 170.], [46., 1000.]],
                    234.,
                );
                // The displaced edge of the Hàn crosses the west approach
                // again, about 50 metres past the end of the deck.
                self.bank([-350., -333.], [-23., 23.], 10.9, 123.);
                self.channel([-338., 338.], [499., 75.], 284., 10.9);
            }
            "clifton" => {
                self.bed(
                    &[
                        [161., -711.],
                        [46., -326.],
                        [0., 0.],
                        [-91., 386.],
                        [-179., 707.],
                    ],
                    31.,
                    63.,
                );
                self.channel([-219., 219.], [65., 102.], 166., 76.9);
            }
            "huajiang" => {
                self.bed(
                    &[
                        [-410., -1200.],
                        [-117., -310.],
                        [0., 0.],
                        [194., 490.],
                        [221., 1210.],
                    ],
                    41.,
                    355.,
                );
                self.channel([-1470., 1470.], [99., 850.], 280., 604.);
                // The high plateau's coarse water sample stands above the
                // road cut. Carry the canyon datum through the eastern cut.
                self.water([1470., 0.], [1680., 0.], 72.);
                for s in [-1., 1.] {
                    let x = s * 1460.;
                    self.bank([x - 19., x + 19.], [-38., 38.], 624.9, 198.);
                }
            }
            "sea-cliff" => {
                self.bank([-305., 312.], [-146., -100.], 105., 72.);
                self.bank([-220., 220.], [-31., 243.], -4., 57.);
                self.water([-236., 83.], [236., 83.], 164.);
                self.bank([-306., -218.], [-49., 21.], 29., 48.);
                self.bank([218., 298.], [-55., 19.], 33., 46.);
            }
            "maputo" => {
                self.course(
                    &[[-60., -600.], [0., -140.], [0., 140.], [-115., 791.]],
                    354.,
                );
                self.bank([-1640., -1530.], [-35., 65.], 5., 55.);
                self.channel([-1540., 1350.], [773., 163.], 270., 5.);
                self.bank([954., 1387.], [-520., 32.], 22., 145.);
                self.bank([1380., 1490.], [-510., -404.], 38., 150.);
            }
            "old-london" if !self.p.stage.state.has_footprint() => {
                // The dated city already supplies the tidal Thames after
                // removal. Mark its channel without moving either bank.
                self.water([0., -218.], [0., 222.], 95.);
            }
            "old-london" => {
                self.course(&[[0., -218.], [0., 222.]], 95.);
                self.channel([-145., 145.], [213., 32.], 250., 8.9);
            }
            "avignon" => {
                // Both channels of the Rhône and the intervening island. The
                // broken tip at x=287 belongs in the eastern channel.
                // Follow the two distinct bends in the site's water mask
                // past the local banks, where the coarse field loses them.
                self.course(
                    &[
                        [-530., -1520.],
                        [-160., -1040.],
                        [-130., -600.],
                        [-264., -137.],
                        [-264., 159.],
                        [-320., 480.],
                        [-200., 920.],
                        [180., 1590.],
                    ],
                    112.,
                );
                self.course(
                    &[
                        [850., -1570.],
                        [920., -960.],
                        [780., -720.],
                        [270., -137.],
                        [270., 159.],
                        [330., 600.],
                        [660., 1200.],
                        [660., 1600.],
                    ],
                    112.,
                );
                if self.p.stage.state.has_footprint() {
                    for x in [-264., 270.] {
                        self.channel([x - 181., x + 181.], [251., 53.], 194., 13.9);
                    }
                    // Carry the approach off the abrupt edge of the channel
                    // fit. The western abutment is gone in the remnant stage.
                    if self.p.stage.params.phase() != Some("remnant") {
                        self.bank([-505., -445.], [-12., 12.], 13.9, 100.);
                    }
                    self.bank([445., 505.], [-12., 12.], 13.9, 100.);
                }
                self.bank([-92., 93.], [-128., 128.], 5., 48.);
            }
            _ => return false,
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::{
        deep_time::YearsBp,
        landmarks,
        region::grid::RegionSpec,
        terrain::{blended_height_m, drawn::drawn_wet},
    };

    fn region(anchor: [f64; 2], year: i32) -> RegionGrid {
        // Put the site between, not on, samples of the coarse grid.
        let [lat, lon] = anchor;
        let field = || Field::dry(65, 18750., vec![89.; 65 * 65], vec![[0; 4]; 65 * 65]);
        RegionGrid {
            spec: RegionSpec::new(
                geo_to_render(latlon_to_geo(lat + 0.0011, lon - 0.0013)),
                YearsBp::of_year(year),
                7,
            ),
            inner: field(),
            apron: field(),
            boulders: vec![],
        }
    }

    #[test]
    fn all_crossings_have_a_clear_bay_and_dry_landings() {
        // Deck limits in bridge coordinates, landing heights above the datum.
        // At Vizcaya passengers board the gondola at the foot of each tower.
        let cases = [
            ("stari-most", 23., 16.),
            ("golden", 58., 18.),
            ("kintai", 95., 5.),
            ("landwasser", 62.48, 65.),
            ("dom-luis", 197., 60.),
            ("khaju", 69., 4.8),
            ("puente-nuevo", 33., 98.),
            ("chengyang", 32., 6.),
            ("victoria-falls", 99., 128.),
            ("gateshead", 63., 5.),
            ("jk", 600., 6.),
            ("vizcaya", 80., 2.),
            ("octavio-frias", 370., 16.),
            ("rialto", 24., 1.5),
            ("charles", 256., 14.),
            ("qeswachaka", 14., 17.),
            ("akashi", 2380., 67.),
            ("bixby", 109., 81.),
            ("chain", 187.5, 12.),
            ("henderson", 137., 36.),
            ("sheikh-zayed", 421., 23.),
            ("oresund", 3540., 13.),
            ("howrah", 352., 12.),
            ("erasmus", 401., 5.),
            ("nongriat", 11., 5.),
            ("dragon", 333., 11.),
            ("clifton", 206., 77.),
            ("huajiang", 1445., 625.),
            ("sea-cliff", 224., 29.),
            ("maputo", 1536., 5.),
            ("old-london", 140., 9.),
            ("avignon", 451., 14.),
        ];
        assert_eq!(data().len(), (cases.len() + 2) * RECORD);
        for name in ["millau-viaduct", "pont-du-gard"] {
            assert!(survey(name, [0.; 2]).is_some());
        }
        for (name, x, h) in cases {
            assert!(survey(name, [0.; 2]).is_some());
            let id = format!("crossing-{name}");
            let table = landmarks::table::shipped();
            let entry = table.entries.iter().find(|e| e.id == id).unwrap();
            let year = if name == "old-london" { 1600 } else { 2026 };
            let mut grid = region(entry.anchor, year);
            let p = landmarks::for_region_in(table, &grid.spec)
                .into_iter()
                .find(|p| p.entry.id == id)
                .unwrap();
            let base = entry.ground.height_m.unwrap();
            grade(&mut grid);
            let wet = |x, z| {
                let v = p.point(x, z);
                drawn_wet(&grid, v.x, v.y)
            };
            let y = |x, z| {
                let v = p.point(x, z);
                f64::from(blended_height_m(&grid, v.x, v.y)) - base
            };
            match name {
                "golden" | "henderson" => assert!(!wet(0., 0.) && y(0., 0.) < h - 10., "{name}"),
                "avignon" => assert!(wet(287., 0.) && wet(348., 0.) && !wet(0., 0.)),
                "sea-cliff" => assert!(wet(0., 0.) && y(0., -115.) > 70.),
                _ => assert!(
                    wet(0., 0.),
                    "missing channel at {name}, height {}",
                    y(0., 0.)
                ),
            }
            if matches!(name, "gateshead" | "dom-luis" | "bixby") {
                for z in -140..=140 {
                    let x = if name == "bixby" && z < -45 {
                        (-45 - z) as f64 * 23. / 255.
                    } else {
                        0.
                    };
                    assert!(wet(x, z as f64), "{name} channel blocked at {z}");
                }
            }
            let check = |x, z, h: f64| {
                assert!(
                    !wet(x, z) && (y(x, z) - h).abs() < 0.45,
                    "{name} at {x},{z} expected {h}, got {}",
                    y(x, z)
                )
            };
            match name {
                "golden" => {
                    for sign in [-1., 1.] {
                        check(sign * x, 19.9, h);
                        check(sign * 76., 64., h);
                    }
                }
                "victoria-falls" => {
                    for sign in [-1., 1.] {
                        check(sign * x, 0., h);
                        assert!(!wet(sign * 160., -205.));
                    }
                    assert!(wet(-113., -213.) && wet(-64., 234.));
                }
                "landwasser" => {
                    assert!(y(81., 78.) > h + 10., "missing rock above the tunnel");
                    for sign in [-1., 1.] {
                        check(sign * x, 10.9, h)
                    }
                }
                "octavio-frias" => {
                    for sign in [-1., 1.] {
                        check(sign * x, 115. - 122. * sign, h);
                        check(sign * x, 115. + 122. * sign, 28.);
                    }
                }
                "rialto" => {
                    check(-x, 0., h);
                    check(x, 0., h);
                    for (x, z) in [(-10., -40.), (-4., 45.)] {
                        assert!(wet(x, z), "dry canal at {x},{z}");
                    }
                }
                "akashi" => {
                    check(-x, 0., h);
                    check(2900., 0., 50.);
                }
                "qeswachaka" => {
                    for sign in [-1., 1.] {
                        check(sign * x, 0., h);
                        check(sign * 23., -sign * 47., h);
                    }
                }
                "sheikh-zayed" => {
                    for sign in [-1., 1.] {
                        check(sign * x, 0., h);
                        assert!(y(sign * 490., 12.) > 16.);
                    }
                }
                "oresund" => {
                    check(-x, -313., h);
                    check(4270., -401., h);
                }
                "dragon" => {
                    check(-x, 0., h);
                    check(x, 0., h);
                    assert!(!wet(-382., 0.) && y(-382., 0.) > 6.);
                }
                "huajiang" => {
                    check(-x, 0., h);
                    check(x, 0., h);
                    assert!(!wet(1585., 0.));
                }
                "sea-cliff" => {
                    check(-x, 0., h);
                    check(x, 0., 33.);
                }
                "maputo" => {
                    check(-x, 6., h);
                    check(1426., -425., 38.);
                }
                _ => {
                    for sign in [-1., 1.] {
                        check(sign * x, 0., h)
                    }
                }
            }
        }
    }

    #[test]
    fn a_crossing_does_not_regrade_the_region_before_construction() {
        let mut grid = region([36.3714889, -121.9020964], 1800);
        grade(&mut grid);
        assert!(grid.ground_features().is_empty());
        assert!(grid.inner.elevation_m().iter().all(|h| *h == 89.));
    }

    fn graded_site(id: &str, year: i32) -> (RegionGrid, Placed) {
        let table = landmarks::table::shipped();
        let e = table.entries.iter().find(|e| e.id == id).unwrap();
        let mut grid = region(e.anchor, year);
        let datum = e.ground.height_m.unwrap() as f32;
        grid.inner.water_level_m_mut().fill(datum);
        grid.apron.water_level_m_mut().fill(datum);
        let site = landmarks::sites_in(table, &grid.spec, landmarks::stage_at)
            .into_iter()
            .find(|p| p.entry.id == id)
            .unwrap();
        grade(&mut grid);
        (grid, site)
    }

    #[test]
    fn losing_a_span_leaves_the_river_but_no_bridge() {
        for (id, year, x) in [
            ("crossing-avignon", 1226, -264.),
            ("crossing-kintai", 1950, 0.),
            ("crossing-old-london", 1832, 7.),
        ] {
            let (grid, site) = graded_site(id, year);
            assert!(
                !landmarks::for_region(&grid.spec)
                    .iter()
                    .any(|p| p.entry.id == id)
            );
            let q = site.point(x, 0.);
            if id == "crossing-old-london" {
                assert!(
                    GroundFeature::gorge_water_at(grid.ground_features(), q.x as f32, q.y as f32)
                        .is_some()
                );
                assert_eq!(blended_height_m(&grid, q.x, q.y), 89.);
            } else {
                assert!(drawn_wet(&grid, q.x, q.y), "{id} in {year}");
            }
            if id == "crossing-avignon" {
                for (x, z, wet) in [
                    (270., 0., true),
                    (0., 0., false),
                    (-200., 920., true),
                    (780., -720., true),
                ] {
                    let v = site.point(x, z);
                    assert_eq!(drawn_wet(&grid, v.x, v.y), wet, "Rhône at {x}, {z}");
                }
            }
        }
    }

    #[test]
    fn streets_reach_the_banks_beyond_the_end_of_the_span() {
        for (id, year, ends, len) in [
            ("crossing-stari-most", 1566, &[-23., 23.][..], 48),
            ("crossing-avignon", 1250, &[-451., 451.][..], 48),
            ("ponte-vecchio", 1345, &[50.5][..], 147),
        ] {
            let (mut grid, p) = graded_site(id, year);
            timefly_core::works::grade(&mut grid, &timefly_core::terrain::drawn::field_wet);
            for &x in ends {
                let h = |d: f64| {
                    let q = p.point(x + d * f64::signum(x), 0.);
                    assert!(!drawn_wet(&grid, q.x, q.y));
                    blended_height_m(&grid, q.x, q.y)
                };
                for i in 1..=len {
                    assert!(
                        (h(f64::from(i)) - h(f64::from(i - 1))).abs() < 0.2,
                        "{id} at {x}, {i}"
                    );
                }
            }
        }
    }

    #[test]
    fn tarn_waterline_follows_the_valley_survey_under_millau() {
        let (grid, p) = graded_site("millau-viaduct", 2004);
        for (x, z) in [(-780., -480.), (-570., 0.), (-555., 95.), (-480., 420.)] {
            for offset in [-20., 0., 20.] {
                let q = p.point(x + offset, z);
                let w = timefly_core::terrain::blended_water(&grid, q.x, q.y);
                assert!((340.0..=342.0).contains(&w.level_m) && w.thickness_m > 1.9);
            }
        }
    }

    #[test]
    fn gardon_terraces_support_the_outer_aqueduct_piers() {
        for year in [50, 1500, 1747] {
            let (mut grid, p) = graded_site("pont-du-gard", year);
            timefly_core::works::grade(&mut grid, &timefly_core::terrain::drawn::field_wet);
            let arch = p.point(-16., 0.);
            assert!(drawn_wet(&grid, arch.x, arch.y));
            let height = |x, z| {
                let q = p.point(x, z);
                f64::from(blended_height_m(&grid, q.x, q.y)) - p.entry.ground.height_m.unwrap()
            };
            for x in [-138., -130.16, -122.32, 128.56, 136.4] {
                let y = height(x, 0.);
                assert!((41.37..42.).contains(&y), "{year} at {x} got {y}");
            }
            assert!(height(-97., 0.) >= 21.87);
            assert!((height(-101., -5.9) - 21.85).abs() < 0.3);
            if year == 1747 {
                for d in 0..=50 {
                    let t = f64::from(d);
                    for x in [-101. - t * 0.18, 67. + t * 0.18] {
                        assert!((height(x, -5.9 - t) - 21.85).abs() < 0.3);
                    }
                }
            }
        }
    }

    #[test]
    fn causeway_landings_follow_the_road_of_the_period() {
        for (year, ends) in [
            (1879, [[-946., -5., 3.], [959., 0., 3.5]]),
            (2014, [[-959., -11., 2.5], [959., 0., 4.]]),
        ] {
            let (grid, p) = graded_site("mont-saint-michel-causeway", year);
            for [x, z, h] in ends {
                let q = p.point(x, z);
                let y = f64::from(blended_height_m(&grid, q.x, q.y));
                assert!(!drawn_wet(&grid, q.x, q.y));
                assert!((y - h).abs() < 0.2, "{year} at {x} expected {h}, got {y}");
            }
        }
    }

    #[test]
    fn timber_and_stone_decks_meet_their_own_quays() {
        for (year, deck) in [(996, 7.8), (1345, 8.2), (1565, 8.2)] {
            let (grid, p) = graded_site("ponte-vecchio", year);
            for x in [-50.5, 50.5] {
                let q = p.point(x, 0.);
                let h = blended_height_m(&grid, q.x, q.y) - p.entry.ground.height_m.unwrap() as f32;
                assert!((h - deck).abs() < 0.2, "{year} at {x} got {h}");
            }
        }
    }

    #[test]
    fn congress_avenue_continues_onto_the_bank_beyond_the_deck() {
        let (mut grid, p) = graded_site("austin-ann-w-richards-congress-avenue-bridge", 1910);
        // Recreate the offset high water behind the model's north end.
        for field in [&mut grid.inner, &mut grid.apron] {
            field.elevation_m_mut().fill(150.);
            field.water_level_m_mut().fill(152.);
        }
        for z in [-8., 0., 8.] {
            let mut last = 145.;
            for x in (145..=240).step_by(5) {
                let q = p.point(f64::from(x), z);
                let h = blended_height_m(&grid, q.x, q.y);
                assert!(!drawn_wet(&grid, q.x, q.y), "{x} {z}");
                assert!((h - last).abs() < 0.5, "{x} {z} at {h}");
                last = h;
            }
            assert!(last > 149.);
        }
    }

    #[test]
    fn original_bridges_have_dry_landings_and_open_channels() {
        // Exercise the production placement and feature path on a displaced
        // coarse grid, including neighbours that share the same river.
        let cases = [
            ("golden-gate-bridge", -1356., 1356., 47., 53., 0.),
            ("forth-bridge", -1250., 1250., 51., 51., 0.),
            ("millau-viaduct", -1230., 1230., 227.8, 302.1, -570.),
            (
                "newyorkcity-george-washington-bridge",
                -725.,
                1050.,
                67.,
                40.,
                0.,
            ),
            (
                "newyorkcity-verrazzanonarrows-bridge",
                -1615.,
                1615.,
                32.,
                19.,
                0.,
            ),
            (
                "sanfrancisco-san-franciscooakland-bay-bridge",
                -1925.,
                1550.,
                26.,
                63.,
                -775.,
            ),
            ("london-millennium-bridge", -162.5, 162.5, 9.8, 12., 0.),
            (
                "philadelphia-frankford-avenue-bridge",
                -23.5,
                23.5,
                7.,
                7.,
                0.,
            ),
            (
                "vancouver-capilano-suspension-bridge",
                -68.5,
                68.5,
                76.,
                76.,
                0.,
            ),
            ("ponte-vecchio", -50.5, 50.5, 8.2, 8.2, 0.),
            ("paris-pont-alexandre-iii", -80., 80., 10., 10., 0.),
            ("paris-pont-diena", -77.5, 77.5, 9., 9., 0.),
            ("paris-pont-de-bir-hakeim", -118.5, 118.5, 9., 9., -59.),
            ("paris-pont-des-arts", -77.5, 77.5, 9.6, 9.6, 0.),
            ("paris-pont-neuf", -119., 119., 10., 10., 57.),
            ("amsterdam-magere-brug", -40., 40., 4., 4., 0.),
            ("amsterdam-torensluis", -20.5, 20.5, 4., 4., 0.),
            ("copenhagen-circle-bridge", -20.5, 20.5, 3., 3., 0.),
            ("singapore-anderson-bridge", -35., 35., 5., 5., 0.),
            ("singapore-esplanade-bridge", -142., 142., 11., 11., 0.),
            ("singapore-helix-bridge", -140., 140., 7., 7., 0.),
            ("rome-ponte-santangelo", -67.5, 67.5, 10., 10., 0.),
            ("detroit-ambassador-bridge", -1040., 1040., 9., 9., 0.),
            (
                "austin-ann-w-richards-congress-avenue-bridge",
                -145.,
                145.,
                15.,
                15.,
                0.,
            ),
        ];
        let table = landmarks::table::shipped();
        for (id, a, b, l, r, channel) in cases {
            let e = table.entries.iter().find(|e| e.id == id).unwrap();
            let mut grid = region(e.anchor, 2026);
            // A low bridge landing cuts into the coarse field. Use the
            // crossing waterline for the test sea, not a dry tile's sentinel
            // 64 m below the arbitrary 89 m test plateau.
            let datum = e.ground.height_m.unwrap() as f32;
            grid.inner.water_level_m_mut().fill(datum);
            grid.apron.water_level_m_mut().fill(datum);
            if id == "ponte-vecchio" {
                for cell in grid.inner.ecology_mut() {
                    cell[ECOLOGY_WATER_FADE] = 255;
                }
            }
            let p = landmarks::for_region_in(table, &grid.spec)
                .into_iter()
                .find(|p| p.entry.id == id)
                .unwrap();
            grade(&mut grid);
            let wet = |x| {
                let q = p.point(x, 0.);
                drawn_wet(&grid, q.x, q.y)
            };
            for (x, h) in [(a, l), (b, r)] {
                let q = p.point(x, 0.);
                let y = f64::from(blended_height_m(&grid, q.x, q.y)) - e.ground.height_m.unwrap();
                assert!(
                    !wet(x) && (y - h).abs() < 0.35,
                    "{id} at {x} expected {h}, got {y}"
                );
            }
            // Open sea and estuary spans retain the region's water mask.
            if !matches!(
                id,
                "golden-gate-bridge"
                    | "ponte-vecchio"
                    | "forth-bridge"
                    | "newyorkcity-george-washington-bridge"
                    | "newyorkcity-verrazzanonarrows-bridge"
                    | "sanfrancisco-san-franciscooakland-bay-bridge"
                    | "london-millennium-bridge"
            ) {
                assert!(wet(channel), "{id} channel");
            }
            match id {
                "amsterdam-magere-brug" | "amsterdam-torensluis" => {
                    for z in [-60., 60.] {
                        for x in [a - 15., b + 15.] {
                            let q = p.point(x, z);
                            assert!((blended_height_m(&grid, q.x, q.y) - datum - 3.9).abs() < 0.1);
                        }
                        let q = p.point(0., z);
                        assert!(drawn_wet(&grid, q.x, q.y));
                    }
                }
                "sanfrancisco-san-franciscooakland-bay-bridge" => {
                    let q = p.point(1653., -3.);
                    let ground = blended_height_m(&grid, q.x, q.y);
                    assert!((ground + 6.4 - 63.).abs() < 0.3);
                }
                "millau-viaduct" => {
                    for x in (1080..1230).step_by(3) {
                        let x = f64::from(x);
                        let z = (1230. * 1230. - x * x) / 40000.;
                        let q = p.point(x, z);
                        let y = f64::from(blended_height_m(&grid, q.x, q.y));
                        assert!(y < 615. + 0.03025 * x, "plateau crosses Millau at {x}");
                    }
                }
                "ponte-vecchio" => {
                    for x in [-50., 50.] {
                        let q = p.point(x, 0.);
                        for i in timefly_core::terrain::taps(&grid.inner, q.x, q.y).0 {
                            assert_eq!(grid.inner.ecology()[i][ECOLOGY_WATER_FADE], 0);
                        }
                    }
                    assert_eq!(grid.inner.ecology()[0][ECOLOGY_WATER_FADE], 255);
                }
                "paris-pont-neuf" => assert!(wet(-83.) && !wet(-27.)),
                "copenhagen-circle-bridge" => {
                    for x in [-65., 65.] {
                        let q = p.point(x, 120.);
                        assert!((blended_height_m(&grid, q.x, q.y) - 2.9).abs() < 0.2);
                    }
                    let q = p.point(0., 120.);
                    assert!(drawn_wet(&grid, q.x, q.y));
                }
                "paris-pont-de-bir-hakeim" => assert!(wet(59.) && !wet(0.)),
                _ => {}
            }
        }
    }

    /// The Tiber stood still, drawn as a lake, under the bridge at the Castel Sant'Angelo, 15 m
    /// below the river on either side. Now it is at the river's own level and runs downstream.
    #[test]
    fn the_tiber_runs_under_the_ponte_santangelo_at_the_rivers_level() {
        let (grid, p) = graded_site("rome-ponte-santangelo", 1776);
        let mut last = f32::INFINITY;
        for (x, z) in [
            (88., 164.),
            (37., 71.),
            (0., 0.),
            (-24., -38.),
            (-54., -64.),
        ] {
            let q = p.point(x, z);
            let w = timefly_core::terrain::blended_water(&grid, q.x, q.y);
            assert!(w.thickness_m > 1.5 && w.flow != [0., 0.], "{x}, {z}: {w:?}");
            // The region's Tiber stands at 20.75 to 20.8 m here at every stop.
            assert!((w.level_m - 20.78).abs() < 0.05, "{x}, {z}: {w:?}");
            assert!(w.level_m < last, "{x}, {z}: {w:?}");
            last = w.level_m;
        }
    }

    /// The Seine stood still, drawn teal like a pond, under its bridges in 1900. The water under a
    /// bridge runs with the region's river, whichever way that goes.
    #[test]
    fn the_seine_runs_under_its_bridges() {
        let table = landmarks::table::shipped();
        for id in [
            "paris-pont-alexandre-iii",
            "paris-pont-diena",
            "paris-pont-de-bir-hakeim",
            "paris-pont-des-arts",
            "paris-pont-neuf",
        ] {
            let e = table.entries.iter().find(|e| e.id == id).unwrap();
            // The region's Seine stands at 29.9 to 30.5 m here at every stop.
            let level = e.ground.height_m.unwrap();
            assert!((29.8..30.6).contains(&level), "{id}: {level}");
            for downstream in [-1., 1.] {
                let mut grid = region(e.anchor, 2026);
                let sites = landmarks::sites_in(table, &grid.spec, landmarks::stage_at);
                let p = sites.iter().find(|p| p.entry.id == id).unwrap();
                let run = (p.point(0., downstream) - p.point(0., 0.)) * 0.8;
                let f = &mut grid.inner;
                f.water_level_m_mut().fill(level as f32);
                f.river_mut()
                    .fill(encode_river(55., run.x as f32, -run.y as f32, 0.));
                grade(&mut grid);
                // Off the middle, where Bir-Hakeim and the Pont Neuf stand on an island.
                let q = p.point(57., 0.);
                let w = timefly_core::terrain::blended_water(&grid, q.x, q.y);
                let along = DVec2::new(w.flow[0].into(), -f64::from(w.flow[1])).dot(run);
                assert!(w.thickness_m > 1.5 && along > 0., "{id}: {w:?}, {run}");
            }
        }
    }

    /// A river drawn beside its bridge moves under it, and keeps its width and its one channel.
    #[test]
    fn a_river_beside_its_bridge_is_led_under_it() {
        let mut grid = region([41.9, 12.47], 1776);
        // A river flowing south, its centreline 90 m west of the bridge at the region's centre.
        let f = &mut grid.inner;
        *f = Field::dry(65, 18750., vec![19.; 65 * 65], vec![[0; 4]; 65 * 65]);
        f.water_level_m_mut().fill(20.);
        for i in 0..65 * 65 {
            let offset = (f.local_of(i as u32 / 65, i as u32 % 65).0 + 90.) as f32;
            f.river_mut()[i] = encode_river(18. - offset.abs(), 0., -0.5, offset);
        }
        lead_river_to(&mut grid.inner, DVec2::ZERO);
        let at = |x, z| timefly_core::terrain::blended_water(&grid, x, z);
        assert!((at(0., 0.).ribbon_m - 18.).abs() < 1.);
        assert!(at(-90., 0.).ribbon_m < 0.);
        assert!((at(-90., 1500.).ribbon_m - 18.).abs() < 1.);
        for z in (-1500..=1500).step_by(50) {
            let wet = |x: &i32| at(f64::from(*x), z.into()).ribbon_m > 0.;
            let width = (-400..=400).step_by(2).filter(wet).count() * 2;
            assert!((30..=48).contains(&width), "{width} m wide at {z}");
        }
    }

    /// Led under its bridge at a sharp bend, the river lost a texel's length just below it: the
    /// four texels there stood too far to either side of it to be one river's.
    #[test]
    fn a_river_led_round_a_bend_stays_whole() {
        let mut most_past = 0_f32;
        for phase in 0..64 {
            let mut grid = region([41.9, 12.47], 1776);
            let f = &mut grid.inner;
            *f = Field::dry(65, 18750., vec![19.; 65 * 65], vec![[0; 4]; 65 * 65]);
            f.water_level_m_mut().fill(20.);
            // Down from the north-east, round a right angle at `bend`, and off to the south-east.
            let bend = DVec2::new(f64::from(phase % 8), f64::from(phase / 8)) * 36.6 - 146.5;
            for i in 0..65 * 65 {
                let (x, z) = f.local_of(i as u32 / 65, i as u32 % 65);
                let d = DVec2::new(x, z) - bend;
                let (across, along) = ((d.x + d.y) * 0.5_f64.sqrt(), (d.x - d.y) * 0.5_f64.sqrt());
                let offset = across.min(along).max(-d.length()) as f32;
                f.river_mut()[i] = encode_river(18. - offset.abs(), 0., -0.5, offset);
            }
            // Its bridge stands 90 m outside the bend's upper arm.
            let q = bend + DVec2::new(140., -260.);
            lead_river_to(&mut grid.inner, q);
            let f = &grid.inner;
            for r in 26..38 {
                for i in r * 65 + 26..r * 65 + 38 {
                    let o = [i, i + 1, i + 65, i + 66].map(|i| decode_river(f.river()[i])[3]);
                    let lo = o.into_iter().fold(f32::MAX, f32::min);
                    let hi = o.into_iter().fold(f32::MIN, f32::max);
                    if lo < 0. && hi > 0. {
                        most_past = most_past.max((hi - lo) / f.spacing_m() as f32);
                    }
                }
            }
            let ribbon = timefly_core::terrain::blended_water(&grid, q.x, q.y).ribbon_m;
            assert!(ribbon > 8., "{phase}: {ribbon}");
        }
        assert!(most_past <= CROSSING_REACH_TEXELS, "{most_past} texels");
    }

    #[test]
    fn rialto_keeps_narrow_channel_and_low_quays_in_early_stages() {
        for year in [1181, 1526, 2026] {
            let (grid, p) = graded_site("crossing-rialto", year);
            let wet = |x, z| {
                let v = p.point(x, z);
                drawn_wet(&grid, v.x, v.y)
            };
            let y = |x, z| {
                let v = p.point(x, z);
                f64::from(blended_height_m(&grid, v.x, v.y)) - p.entry.ground.height_m.unwrap()
            };
            assert!(wet(0., 0.), "dry channel in {year}");
            for x in [-24., 24.] {
                assert!(
                    !wet(x, 0.) && (y(x, 0.) - 1.5).abs() < 0.35,
                    "rialto {year} at {x}: wet={}, y={}",
                    wet(x, 0.),
                    y(x, 0.)
                );
            }
        }
    }
}
