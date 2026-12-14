use super::*;
use crate::cube::texel_center_dir;
use crate::geo::EARTH_RADIUS_KM;
use crate::geodynamics::FootprintEntry;

/// Footprints of an `n`-per-face cube from a rule giving each cell centre's
/// `(plate, younger, older)` entries.
fn footprints(n: u32, cell: impl Fn(DVec3) -> Vec<(u32, f64, f64)>) -> PlateFootprints {
    let mut offsets = vec![0];
    let mut entries = Vec::new();
    for face in CubeFace::ALL {
        for row in 0..n {
            for col in 0..n {
                let mut here = cell(texel_center_dir(face, col, row, n).0);
                here.sort_by(|a, b| (a.0, a.1).partial_cmp(&(b.0, b.1)).unwrap());
                for (i, y, o) in here {
                    entries.push(FootprintEntry {
                        plate_index: PlateIndex(i),
                        younger_myr: y,
                        older_myr: o,
                    });
                }
                offsets.push(entries.len() as u32);
            }
        }
    }
    PlateFootprints {
        cube_size: n,
        offsets,
        entries,
    }
}

/// Three plates: a polar cap (0), a band (1) overlapping it and expiring at 100 Ma, the rest (2);
/// plus a small island (3) that exists only from 50 to 60 Ma.
fn three_plates(n: u32) -> PlateFootprints {
    footprints(n, |d| {
        let mut out = Vec::new();
        if d.y > 0.5 {
            out.push((0, 0.0, 540.0));
        }
        if d.y > 0.3 && d.y < 0.7 {
            out.push((1, 0.0, 100.0));
        }
        if d.y <= 0.3 {
            out.push((2, 0.0, 540.0));
        }
        if d.x > 0.95 && d.y.abs() < 0.2 {
            out.push((3, 50.0, 60.0));
        }
        out
    })
}

/// Pseudo-random unit directions.
fn dirs(count: usize) -> Vec<DVec3> {
    let mut state = 0x2545_f491_4f6c_dd1du64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
    };
    (0..count)
        .filter_map(|_| {
            let v = DVec3::new(next(), next(), next());
            (v.length() > 0.1 && v.length() < 1.0).then(|| v.normalize())
        })
        .collect()
}

#[test]
fn the_f32_cell_rule_matches_the_cube_tie_rule() {
    let n = 128;
    let mut same = 0;
    let all = dirs(20_000);
    let total = all.len();
    for d in all {
        let a = footprint_cell(d.as_vec3(), n);
        let b = footprint_cell_f64(d, n);
        if a == b {
            same += 1;
        } else {
            // Only on a cell boundary, within f32 rounding.
            let (face, col, row) = cell_location(b, n);
            let (_, sc, tc) = crate::cube::face_coords(RenderDir(d));
            let edge = |c: f64, i: u32| {
                let x = (c + 1.0) / 2.0 * f64::from(n);
                (x - f64::from(i)).abs().min((x - f64::from(i + 1)).abs())
            };
            assert!(
                edge(sc, col).min(edge(tc, row)) < 1e-4,
                "{d:?}: {face:?} {col} {row}"
            );
        }
    }
    assert!(same * 1000 > total * 999, "{same} of {total}");
}

#[test]
fn neighbourhoods_hold_the_eight_cells_around() {
    let n = 16;
    // Inside a face: the 3 x 3 block.
    let nb = neighbourhood(CubeFace::PosZ, 5, 7, n);
    assert_eq!(nb.len(), 9);
    for (c, r) in [
        (4, 6),
        (5, 6),
        (6, 6),
        (4, 7),
        (6, 7),
        (4, 8),
        (5, 8),
        (6, 8),
    ] {
        assert!(nb.contains(&cell_index(CubeFace::PosZ, c, r, n)));
    }
    // A cube corner: three faces meet, so a cell has seven neighbours.
    let corner = neighbourhood(CubeFace::PosZ, 0, 0, n);
    assert_eq!(corner[0], cell_index(CubeFace::PosZ, 0, 0, n));
    assert!(corner.len() >= 7);
    // Neighbourhood is symmetric.
    for face in CubeFace::ALL {
        for (col, row) in [(0, 0), (0, 9), (15, 3), (7, 15), (15, 15)] {
            let cell = cell_index(face, col, row, n);
            for nb in neighbourhood(face, col, row, n) {
                let (f, c, r) = cell_location(nb, n);
                assert!(
                    neighbourhood(f, c, r, n).contains(&cell),
                    "{face:?} {col} {row} -> {f:?} {c} {r}"
                );
            }
        }
    }
}

/// A real table entry is `PlateFootprints::contains` word for word; a skirt lies only beside a
/// cell the plate owns.
#[test]
fn table_entries_follow_the_footprints() {
    let n = 32;
    let fp = three_plates(n);
    let lists = footprint_lists(&fp);
    let table = FootprintTable::build(&fp, &lists);
    let mut skirts = 0;
    for d in dirs(20_000) {
        let p = d.as_vec3();
        let cell = footprint_cell(p, n);
        if cell != footprint_cell_f64(d, n) {
            continue;
        }
        for plate in 0..4 {
            let entry = table.entry(plate, p);
            for age in [0.0, 55.0, 99.0, 100.0, 300.0] {
                let real = entry.filter(|&(w, _)| w & FOOTPRINT_SKIRT == 0);
                let drawn = real.is_some_and(|(_, l)| lists.lists[l as usize].accepts(age));
                assert_eq!(
                    drawn,
                    fp.contains(PlateIndex(plate), RenderDir(d), age),
                    "plate {plate} at {d:?}, {age} Ma"
                );
            }
            if let Some((w, list)) = entry
                && w & FOOTPRINT_SKIRT != 0
            {
                skirts += 1;
                assert_eq!(lists.lists[list as usize].plate, PlateIndex(plate));
                let (face, col, row) = cell_location(cell, n);
                let beside = neighbourhood(face, col, row, n)
                    .into_iter()
                    .skip(1)
                    .any(|nb| {
                        lists.cells[nb]
                            .iter()
                            .any(|&(q, l)| q == plate && l == list)
                    });
                assert!(beside, "skirt of {plate} at {d:?}");
            }
        }
    }
    assert!(skirts > 100, "{skirts}");
    // The table's own layout.
    assert_eq!(table.cube_size(), n);
    let count = 6 * (n * n) as usize;
    assert_eq!(table.words[1] as usize, 2 + count);
    assert_eq!(table.words[1 + count] as usize, table.words.len());
}

/// A skirt reaches only [`skirt_flare_rad`] past its plate's own cells, and takes the list of
/// the own cell it reaches from: on a coarse cube (cells of about 11 degrees, reach 1 degree)
/// most of a skirt cell is out of reach.
#[test]
fn skirts_reach_one_flare_past_their_plate() {
    assert_eq!(skirt_flare_rad(128), std::f32::consts::FRAC_PI_2 / 128.0);
    assert_eq!(skirt_flare_rad(8), SKIRT_FLARE_MAX_RAD);
    let n = 8;
    let fp = three_plates(n);
    let lists = footprint_lists(&fp);
    let table = FootprintTable::build(&fp, &lists);
    let flare = skirt_flare_rad(n);
    let (mut reached, mut beyond) = (0, 0);
    for d in dirs(40_000) {
        let p = d.as_vec3();
        for plate in 0..4 {
            let Some((w, _)) = table.entry(plate, p) else {
                continue;
            };
            if w & FOOTPRINT_SKIRT == 0 {
                continue;
            }
            match table.skirt_source(plate, p) {
                Some((w, list)) => {
                    reached += 1;
                    assert_eq!(w, plate);
                    assert_eq!(lists.lists[list as usize].plate, PlateIndex(plate));
                    // The own cell it reaches from lies within the mitred reach.
                    let own = skirt_probes(p, flare)
                        .into_iter()
                        .any(|q| table.entry(plate, q) == Some((w, list)));
                    assert!(own, "plate {plate} at {p:?}");
                }
                None => {
                    beyond += 1;
                    // Nothing of the plate's own lies within the reach along the axes.
                    let (t1, t2) = tangent_frame(p);
                    for t in [t1, -t1, t2, -t2] {
                        for k in 1..=8 {
                            let q = (p + t * flare * k as f32 / 8.0).normalize();
                            let owned = table
                                .entry(plate, q)
                                .is_some_and(|(w, _)| w & FOOTPRINT_SKIRT == 0);
                            assert!(!owned, "plate {plate} at {p:?} reaches {q:?}");
                        }
                    }
                }
            }
        }
    }
    assert!(reached > 50, "{reached}");
    assert!(beyond > 4 * reached, "reached {reached}, beyond {beyond}");
}

#[test]
fn seams_lie_where_owners_change() {
    let n = 32;
    let fp = three_plates(n);
    let lists = footprint_lists(&fp);
    let seams = seam_weights(&fp, &lists);
    let at = |d: DVec3| seams[footprint_cell_f64(d.normalize(), n)];
    // Deep inside the cap and the southern plate.
    assert_eq!(at(DVec3::Y), 0.0);
    assert_eq!(at(DVec3::NEG_Y), 0.0);
    // Where the band overlaps the cap.
    assert_eq!(at(DVec3::new(0.0, 0.6, 0.8)), 1.0);
    // The island's cells and their neighbours.
    assert_eq!(at(DVec3::new(1.0, 0.0, 0.0)), 1.0);
}

/// A patch is kept exactly when the grown cells at the age reach into it, and every direction a
/// plate draws (or skirts) at the age lies in one of its selected patches.
#[test]
fn coverage_keeps_the_patches_a_plate_draws_in() {
    let n = 32;
    let fp = three_plates(n);
    let lod = GlobeLod::standard();
    let per_cell = lod.cells_per_face() / n;
    let lists = footprint_lists(&fp);
    let coverage = PlateCoverage::new(&fp, &lists);
    for age_myr in [0.0, 55.0, 300.0] {
        let age = coverage.at_age(&lists.lists, age_myr);
        assert_eq!(age.has_plate(1), age_myr <= 100.0);
        assert_eq!(age.has_plate(3), age_myr == 55.0);
        // Against a brute-force scan of the patch's footprint cells.
        let grown = |plate: u32, cell: usize| {
            let (face, col, row) = cell_location(cell, n);
            neighbourhood(face, col, row, n).into_iter().any(|nb| {
                let s = fp.offsets[nb] as usize;
                let e = fp.offsets[nb + 1] as usize;
                fp.entries[s..e].iter().any(|x| {
                    x.plate_index.0 == plate
                        && interval_accepts(x.younger_myr, x.older_myr, age_myr)
                })
            })
        };
        for face in CubeFace::ALL {
            for l in [0, 1, 2, 4, lod.root_lod()] {
                let size = GlobePatch {
                    face,
                    origin: [0, 0],
                    lod: l,
                }
                .cells(&lod);
                // Patches are aligned to their size.
                let step = size * if size < per_cell { 37 } else { 3 };
                let mut s = 0;
                while s + size <= lod.cells_per_face() {
                    let mut t = 0;
                    while t + size <= lod.cells_per_face() {
                        let patch = GlobePatch {
                            face,
                            origin: [s, t],
                            lod: l,
                        };
                        let (c0, r0) = (s / per_cell, t / per_cell);
                        let span = (size / per_cell).max(1);
                        for plate in 0..4 {
                            let want = (0..span).any(|a| {
                                (0..span).any(|b| grown(plate, cell_index(face, c0 + a, r0 + b, n)))
                            });
                            assert_eq!(
                                coverage.covers(&age, plate, &patch, &lod),
                                want,
                                "{patch:?} plate {plate} at {age_myr} Ma"
                            );
                        }
                        t += step;
                    }
                    s += step;
                }
            }
        }
        // Selections reach everything drawn.
        let table = FootprintTable::build(&fp, &lists);
        let order: Vec<PlateIndex> = (0..4).map(PlateIndex).collect();
        let current = vec![Some(Quat::IDENTITY); 4];
        for camera in [
            DVec3::new(0.3, 0.9, 0.2).normalize() * (EARTH_RADIUS_KM + 600.0),
            DVec3::X * (EARTH_RADIUS_KM + 2_000.0),
        ] {
            let mut out = Vec::new();
            select_plate_patches(
                camera,
                &PlatesAt {
                    order: &order,
                    current: &current,
                    age: &age,
                },
                &coverage,
                &lod,
                false,
                &mut out,
            );
            for d in dirs(4_000) {
                let p = d.as_vec3();
                for plate in 0..4 {
                    let Some((_, list)) = table.entry(plate, p) else {
                        continue;
                    };
                    if !lists.lists[list as usize].accepts(age_myr) {
                        continue;
                    }
                    let inside = out.iter().any(|pp| {
                        pp.plate.0 == plate
                            && super::super::lod::patch_angle_rad(d * 2.0, pp.patch, &lod) == 0.0
                    });
                    assert!(inside, "plate {plate} at {d:?}, {age_myr} Ma: no patch");
                }
            }
        }
    }
}

/// Rotating a plate moves its patches with it: its selection is the one for the camera in its
/// own frame.
#[test]
fn plates_select_in_their_own_frame() {
    let n = 32;
    let fp = three_plates(n);
    let lod = GlobeLod::standard();
    let lists = footprint_lists(&fp);
    let coverage = PlateCoverage::new(&fp, &lists);
    let age = coverage.at_age(&lists.lists, 0.0);
    let q = Quat::from_rotation_z(0.7) * Quat::from_rotation_x(-0.4);
    let camera = DVec3::new(0.2, 0.8, 0.4).normalize() * (EARTH_RADIUS_KM + 600.0);
    let mut rotated = Vec::new();
    select_plate_patches(
        camera,
        &PlatesAt {
            order: &[PlateIndex(0)],
            current: &[Some(q)],
            age: &age,
        },
        &coverage,
        &lod,
        true,
        &mut rotated,
    );
    let mut fixed = Vec::new();
    select_plate_patches(
        plate_camera_km(camera, q),
        &PlatesAt {
            order: &[PlateIndex(0)],
            current: &[Some(Quat::IDENTITY)],
            age: &age,
        },
        &coverage,
        &lod,
        true,
        &mut fixed,
    );
    assert_eq!(rotated, fixed);
    assert!(!rotated.is_empty());
    // A plate without a current rotation draws nothing.
    let mut none = Vec::new();
    select_plate_patches(
        camera,
        &PlatesAt {
            order: &[PlateIndex(0)],
            current: &[None],
            age: &age,
        },
        &coverage,
        &lod,
        true,
        &mut none,
    );
    assert!(none.is_empty());
}

/// Patch counts on the shipped plates, all plates at their own rotations (identity at 0 Ma).
/// Needs the baked `plates.tfplates` and `rotations.tfrot` in `TIMEFLY_PLATES_DIR`.
#[test]
#[ignore = "needs baked plates; set TIMEFLY_PLATES_DIR"]
fn patch_counts_on_the_real_plates() {
    let dir = std::path::PathBuf::from(std::env::var("TIMEFLY_PLATES_DIR").unwrap());
    let fp = crate::formats::read_tfplates(&std::fs::read(dir.join("plates.tfplates")).unwrap())
        .unwrap();
    let rot =
        crate::formats::read_tfrot(&std::fs::read(dir.join("rotations.tfrot")).unwrap()).unwrap();
    let lists = footprint_lists(&fp);
    let table = FootprintTable::build(&fp, &lists);
    println!(
        "plates {}, lists {}, table words {} ({} KB)",
        rot.plate_ids.len(),
        lists.lists.len(),
        table.words.len(),
        table.words.len() * 4 / 1024
    );
    let lod = GlobeLod::standard();
    let order: Vec<PlateIndex> = (0..rot.plate_ids.len() as u32).map(PlateIndex).collect();
    let started = std::time::Instant::now();
    let coverage = PlateCoverage::new(&fp, &lists);
    println!(
        "coverage built in {:.1} ms",
        started.elapsed().as_secs_f64() * 1e3
    );
    let started = std::time::Instant::now();
    let era = EraIndex::new(&fp, &lists);
    println!(
        "era index built in {:.1} ms",
        started.elapsed().as_secs_f64() * 1e3
    );
    for age_myr in [0.0, 20.0, 66.0, 150.0, 300.0, 500.0] {
        let started = std::time::Instant::now();
        let age = coverage.at_age(&lists.lists, age_myr);
        let built = started.elapsed();
        let age_f = age_myr;
        let current: Vec<Option<Quat>> = order
            .iter()
            .map(|&p| rot.rotation_at(p, age_f).map(Quat::normalize))
            .collect();
        let started = std::time::Instant::now();
        let candidates = era.candidates(&age, &current);
        let placed = started.elapsed();
        let cells = 6 * (ERA_CUBE * ERA_CUBE) as usize;
        let most = (0..cells)
            .map(|c| candidates.words[2 + c] - candidates.words[1 + c])
            .max()
            .unwrap_or(0);
        println!(
            "{age_f:>5} Ma: era candidates in {:.2} ms, {} words, mean {:.2}, most {most} per cell",
            placed.as_secs_f64() * 1e3,
            candidates.words.len(),
            (candidates.words.len() - 2 - cells) as f64 / cells as f64
        );
        for (alt, d) in [
            (400.0, DVec3::new(0.3, 0.7, 0.6)),
            (600.0, DVec3::new(0.3, 0.7, 0.6)),
            (600.0, DVec3::new(1.0, 1.0, 1.0)),
            (2_000.0, DVec3::new(-0.5, 0.1, 0.8)),
            (6_000.0, DVec3::Z),
            (25_000.0, DVec3::Z),
        ] {
            let camera = d.normalize() * (EARTH_RADIUS_KM + alt);
            let mut out = Vec::new();
            let t = std::time::Instant::now();
            select_plate_patches(
                camera,
                &PlatesAt {
                    order: &order,
                    current: &current,
                    age: &age,
                },
                &coverage,
                &lod,
                true,
                &mut out,
            );
            let plates: HashSet<u32> = out.iter().map(|p| p.plate.0).collect();
            println!(
                "{age_f:>5} Ma {alt:>6} km: {} patches from {} plates ({:.1} ms; age {:.3} ms)",
                out.len(),
                plates.len(),
                t.elapsed().as_secs_f64() * 1e3,
                built.as_secs_f64() * 1e3
            );
        }
    }
}

/// Every plate whose own cell, valid at the age, holds an era direction is among the era
/// candidates there, whatever the plates' rotations; and the candidates stay few.
#[test]
fn era_candidates_hold_every_plate_covering_a_direction() {
    for n in [8, 32] {
        let fp = three_plates(n);
        let lists = footprint_lists(&fp);
        let table = FootprintTable::build(&fp, &lists);
        let coverage = PlateCoverage::new(&fp, &lists);
        let index = EraIndex::new(&fp, &lists);
        let rotations = [
            Some(Quat::from_rotation_z(0.4)),
            Some(Quat::from_rotation_x(-0.7) * Quat::from_rotation_y(0.2)),
            Some(Quat::IDENTITY),
            Some(Quat::from_axis_angle(
                Vec3::new(1.0, 1.0, 0.0).normalize(),
                2.0,
            )),
        ];
        for age_myr in [0.0, 55.0, 300.0] {
            let age = coverage.at_age(&lists.lists, age_myr);
            let candidates = index.candidates(&age, &rotations);
            assert_eq!(candidates.words[0], ERA_CUBE);
            let mut most = 0;
            for d in dirs(30_000) {
                let d = d.as_vec3();
                let at = candidates.plates_at(d);
                most = most.max(at.len());
                for (plate, q) in rotations.iter().enumerate() {
                    let local = (q.unwrap().conjugate() * d).normalize();
                    let covers = table.entry(plate as u32, local).is_some_and(|(w, l)| {
                        w & FOOTPRINT_SKIRT == 0 && lists.lists[l as usize].accepts(age_myr)
                    });
                    if covers {
                        assert!(
                            at.contains(&(plate as u32)),
                            "n {n}, {age_myr} Ma, plate {plate} at {d:?}"
                        );
                    }
                }
            }
            assert!(most <= 4, "{most}");
        }
        // A plate without a rotation is nowhere.
        let age = coverage.at_age(&lists.lists, 0.0);
        let none = index.candidates(&age, &[None, None, None, None]);
        assert_eq!(none, EraCandidates::empty());
    }
}
