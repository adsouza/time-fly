use std::collections::HashMap;

use super::*;
use crate::cube::face_coords_dir;

/// Cameras (km from the centre along a direction): at the dive (600 km), the planned 400 km
/// dive, the cloud top, mid-flight and far out, over a face's centre, a cube edge and a cube
/// corner (where three faces meet and patches are smallest).
fn cameras() -> Vec<DVec3> {
    let dirs = [
        DVec3::new(0.0, 0.0, 1.0),
        DVec3::new(1.0, 0.13, 1.0).normalize(),
        DVec3::new(1.0, 1.0, 1.0).normalize(),
        DVec3::new(-0.31, 0.62, 0.72).normalize(),
    ];
    let altitudes = [400.0, 600.0, 750.0, 2_000.0, 6_000.0, 25_000.0];
    dirs.iter()
        .flat_map(|d| altitudes.map(|a| *d * (EARTH_RADIUS_KM + a)))
        .collect()
}

fn selected(camera: DVec3, cull: bool) -> Vec<GlobePatch> {
    let mut out = Vec::new();
    select_into(camera, &GlobeLod::standard(), cull, &mut out);
    out
}

#[test]
fn the_face_table_matches_the_cube_maps() {
    let n = 8;
    for face in CubeFace::ALL {
        for (s, t) in [(0, 0), (3, 5), (8, 2), (8, 8)] {
            let sc = 2.0 * f64::from(s) / f64::from(n) - 1.0;
            let tc = 2.0 * f64::from(t) / f64::from(n) - 1.0;
            let want = face_coords_dir(face, sc, tc).0;
            let got = key_dir(lattice_key(face, [s, t], n));
            assert!((got - want).length() < 1e-12, "{face:?} ({s}, {t})");
        }
    }
}

#[test]
fn ranges_leave_the_crack_free_margin() {
    let lod = GlobeLod::standard();
    let need = 2.0 * std::f64::consts::SQRT_2 / f64::from(lod.morph_start);
    assert!(lod.base_range_patches >= need * 1.02);
    for l in 1..lod.levels {
        assert_eq!(lod.patch_side_km(l), 2.0 * lod.patch_side_km(l - 1));
        assert_eq!(lod.quad_m(l), 2.0 * lod.quad_m(l - 1));
    }
    assert_eq!(lod.patch_side_km(lod.root_lod()), 2.0 * EARTH_RADIUS_KM);
}

/// No two points of a patch are further apart than its side bound's diagonal (the bound the
/// ranges rest on), anywhere on a face.
#[test]
fn patches_fit_their_side_bound() {
    let lod = GlobeLod::standard();
    let n = lod.cells_per_face();
    for l in [0, 3, 6, lod.root_lod()] {
        let size = GlobePatch {
            face: CubeFace::PosZ,
            origin: [0, 0],
            lod: l,
        }
        .cells(&lod);
        let bound = lod.patch_side_km(l) * std::f64::consts::SQRT_2;
        let mut widest = 0.0f64;
        for o in [0, n / 2 - size.min(n / 2), n / 2, n - size] {
            for o2 in [0, n / 2, n - size] {
                let pts: Vec<DVec3> = (0..=4)
                    .flat_map(|a| (0..=4).map(move |b| (a, b)))
                    .map(|(a, b)| {
                        let c = [o + size * a / 4, o2.min(n - size) + size * b / 4];
                        key_dir(lattice_key(CubeFace::PosZ, c, n)) * EARTH_RADIUS_KM
                    })
                    .collect();
                for p in &pts {
                    for q in &pts {
                        widest = widest.max(p.distance(*q));
                    }
                }
            }
        }
        assert!(widest <= bound, "LOD {l}: {widest} km > {bound} km");
    }
}

/// The selected patches tile every face exactly (unculled), and neighbours differ by at most
/// one LOD.
#[test]
fn selections_tile_the_faces() {
    let lod = GlobeLod::standard();
    let n = u64::from(lod.cells_per_face());
    for camera in cameras() {
        let patches = selected(camera, false);
        for face in CubeFace::ALL {
            let area: u64 = patches
                .iter()
                .filter(|p| p.face == face)
                .map(|p| u64::from(p.cells(&lod)).pow(2))
                .sum();
            assert_eq!(area, n * n, "{face:?} from {camera:?}");
        }
        // Neighbours along each face, via the lattice keys of edge midpoints.
        let mut lod_at: HashMap<[i32; 3], Vec<u32>> = HashMap::new();
        for p in &patches {
            let size = p.cells(&lod);
            let step = (lod.patch_quads << p.lod) / 2;
            for k in 0..2 {
                let c = [p.origin[0] + k * step + step / 2, p.origin[1]];
                let _ = c;
            }
            // Every boundary corner of the patch at the finest LOD-0 quad spacing of its edges.
            for e in 0..=lod.patch_quads {
                let a = (e << p.lod).min(size);
                for c in [
                    [p.origin[0] + a, p.origin[1]],
                    [p.origin[0] + a, p.origin[1] + size],
                    [p.origin[0], p.origin[1] + a],
                    [p.origin[0] + size, p.origin[1] + a],
                ] {
                    lod_at
                        .entry(lattice_key(p.face, c, lod.cells_per_face()))
                        .or_default()
                        .push(p.lod);
                }
            }
        }
        for (key, lods) in &lod_at {
            let lo = lods.iter().min().unwrap();
            let hi = lods.iter().max().unwrap();
            assert!(
                hi - lo <= 1,
                "LODs {lods:?} meet at {key:?} from {camera:?}"
            );
        }
    }
}

/// The nearest-point angle matches a dense search over the patch and is never above it.
#[test]
fn patch_angles_are_the_nearest_points() {
    let lod = GlobeLod::standard();
    let n = lod.cells_per_face();
    let patches = [
        GlobePatch {
            face: CubeFace::PosZ,
            origin: [n / 4, n / 2],
            lod: 6,
        },
        GlobePatch {
            face: CubeFace::PosX,
            origin: [0, 0],
            lod: 5,
        },
        GlobePatch {
            face: CubeFace::NegY,
            origin: [n - (lod.patch_quads << 4), n / 8],
            lod: 4,
        },
    ];
    for camera in cameras() {
        for p in patches {
            let got = patch_angle_rad(camera, p, &lod);
            let size = p.cells(&lod);
            let dir = camera.normalize();
            let mut best = f64::INFINITY;
            let steps = 64;
            for a in 0..=steps {
                for b in 0..=steps {
                    let c = [
                        p.origin[0] + size * a / steps,
                        p.origin[1] + size * b / steps,
                    ];
                    let d = key_dir(lattice_key(p.face, c, n));
                    best = best.min(d.cross(dir).length().atan2(d.dot(dir)));
                }
            }
            let spacing = lod.patch_side_km(p.lod) / EARTH_RADIUS_KM / f64::from(steps);
            assert!(got <= best + 1e-9, "{p:?}: {got} above the samples' {best}");
            assert!(best - got <= spacing, "{p:?}: {got} far below {best}");
        }
    }
}

/// A stand-in for the shader's height: deterministic in the direction's and the spacing's bits.
fn stub_radius_km(d: Vec3, footprint_m: f32) -> f32 {
    EARTH_RADIUS_KM as f32 + 3.0 + 2.0 * (d.x * 911.0 + d.y * 577.0 - d.z * 313.0).sin()
        - footprint_m * 1e-4
}

fn drawn(patch: &GlobePatch, local: [u32; 2], camera: Vec3) -> (Vec3, LodVertex) {
    let v = lod_vertex(
        patch,
        local,
        camera,
        EARTH_RADIUS_KM as f32,
        &GlobeLod::standard(),
    );
    let p = lod_position(
        &v,
        stub_radius_km(v.own, v.own_footprint_m),
        stub_radius_km(v.target, v.target_footprint_m),
    );
    (p, v)
}

/// The crack-free condition, as drawn: every patch's boundary, walked vertex to vertex at its
/// drawn positions (degenerate steps dropped), is a set of segments each of which the patch
/// across draws too, bit for bit, whatever the LODs, the faces and the morph. Unculled, so every
/// boundary is shared.
#[test]
fn shared_edges_are_drawn_alike() {
    let lod = GlobeLod::standard();
    let q = lod.patch_quads;
    let (mut partial, mut cross_lod) = (0, 0);
    for camera in cameras() {
        let cam = camera.as_vec3();
        let patches = selected(camera, false);
        let mut count: HashMap<[[u32; 3]; 2], usize> = HashMap::new();

        for p in &patches {
            let walk: Vec<[u32; 2]> = (0..q)
                .map(|e| [e, 0])
                .chain((0..q).map(|e| [q, e]))
                .chain((0..q).map(|e| [q - e, q]))
                .chain((0..q).map(|e| [0, q - e]))
                .collect();
            let pts: Vec<Vec3> = walk
                .iter()
                .map(|&l| {
                    let (pos, v) = drawn(p, l, cam);
                    partial += usize::from(v.k > 0.0 && v.k < 1.0 && v.own != v.target);
                    pos
                })
                .collect();
            for i in 0..pts.len() {
                let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
                if a == b {
                    continue;
                }
                let bits = |v: Vec3| v.to_array().map(f32::to_bits);
                let mut seg = [bits(a), bits(b)];
                seg.sort();
                *count.entry(seg).or_default() += 1;
            }
        }
        // Each patch's neighbours by LOD, for the coverage note.
        cross_lod += patches
            .iter()
            .filter(|p| {
                patches
                    .iter()
                    .any(|o| o.lod == p.lod + 1 && o.face == p.face)
            })
            .count();
        // Where four patches meet, the odd vertices beside the corner all collapse onto it and
        // their short steps to the corner (itself not yet fully morphed) coincide: four.
        let lonely: Vec<_> = count.iter().filter(|(_, c)| **c % 2 != 0).collect();
        assert!(
            lonely.is_empty(),
            "{} boundary segments drawn by an odd number of patches from {camera:?}",
            lonely.len()
        );
    }
    assert!(
        partial > 100,
        "too few partly morphed boundary vertices: {partial}"
    );
    assert!(cross_lod > 10, "too few LOD steps: {cross_lod}");
}

/// Fully morphed, a patch's triangles are its parent's: each is degenerate or one of the
/// parent's, facing out, and together they cover the parent's area once. Unmorphed, they face
/// out too.
#[test]
fn a_fully_morphed_patch_is_its_parent() {
    let lod = GlobeLod::standard();
    let q = lod.patch_quads;
    let n = lod.cells_per_face();
    for face in CubeFace::ALL {
        let patch = GlobePatch {
            face,
            origin: [n / 2, n / 4],
            lod: 2,
        };
        let pos = |l: [u32; 2], morphed: bool| {
            let c = if morphed {
                morph_target(&patch, l, &lod).unwrap_or(patch.corner(l))
            } else {
                patch.corner(l)
            };
            key_dir(lattice_key(face, c, n))
        };
        let signed_area = |a: DVec3, b: DVec3, c: DVec3| (b - a).cross(c - a).dot(a) / 2.0;
        let (mut fine, mut morphed) = (0.0, 0.0);
        for j in 0..q {
            for i in 0..q {
                let (a, b, c, d) = ([i, j], [i + 1, j], [i, j + 1], [i + 1, j + 1]);
                for tri in [[a, c, d], [a, d, b]] {
                    let f = signed_area(pos(tri[0], false), pos(tri[1], false), pos(tri[2], false));
                    assert!(f > 0.0, "{face:?}: an unmorphed triangle faces in");
                    fine += f;
                    let m = signed_area(pos(tri[0], true), pos(tri[1], true), pos(tri[2], true));
                    assert!(m >= -1e-18, "{face:?}: a morphed triangle flips");
                    morphed += m;
                }
            }
        }
        // The parent's own triangles, on its own grid.
        let parent = GlobePatch {
            face,
            origin: patch.origin,
            lod: patch.lod + 1,
        };
        let mut coarse = 0.0;
        let pp = |l: [u32; 2]| key_dir(lattice_key(face, parent.corner(l), n));
        for j in 0..q / 2 {
            for i in 0..q / 2 {
                let (a, b, c, d) = ([i, j], [i + 1, j], [i, j + 1], [i + 1, j + 1]);
                for tri in [[a, c, d], [a, d, b]] {
                    coarse += signed_area(pp(tri[0]), pp(tri[1]), pp(tri[2]));
                }
            }
        }
        assert!(
            (morphed - coarse).abs() < 1e-12 * coarse.abs().max(1.0),
            "{face:?}: morphed area {morphed} against the parent's {coarse}"
        );
        assert!(fine > 0.0);
    }
}

#[test]
fn the_horizon_cull_keeps_everything_in_view() {
    let lod = GlobeLod::standard();
    for camera in cameras() {
        let kept = selected(camera, true);
        let all = selected(camera, false);
        let low = camera.length() - EARTH_RADIUS_KM < 3_000.0;
        assert!(
            !low || kept.len() < all.len(),
            "nothing culled from {camera:?}"
        );
        // Every dropped patch is wholly hidden: its nearest point lies past the horizon.
        let r = camera.length();
        for p in all.iter().filter(|p| !kept.contains(p)) {
            let angle = patch_angle_rad(camera, *p, &lod);
            assert!(
                angle > (EARTH_RADIUS_KM / r).acos(),
                "{p:?} from {camera:?}"
            );
        }
    }
}

/// The patches drawn stay within the pool the shell allocates, with a margin.
#[test]
fn patch_counts_stay_small() {
    let mut most = 0;
    for camera in cameras() {
        let ps = selected(camera, true);
        let mut by_lod = [0; 9];
        for p in &ps {
            by_lod[p.lod as usize] += 1;
        }
        println!(
            "{:>6.0} km {:?}: {} {by_lod:?}",
            camera.length() - EARTH_RADIUS_KM,
            camera
                .normalize()
                .to_array()
                .map(|c| (c * 100.0).round() / 100.0),
            ps.len()
        );
        most = most.max(ps.len());
    }
    println!("most patches: {most}");
    // The shell's pool: `MAX_GLOBE_PATCHES` (640).
    assert!(most <= 560, "{most} patches");
}

#[test]
fn quads_scale_with_the_lattice() {
    assert_eq!(quad_scale(Vec3::Z), 1.0);
    let edge = quad_scale(Vec3::new(1.0, 0.0, 1.0).normalize());
    assert!((edge - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-6);
    let corner = quad_scale(Vec3::ONE.normalize());
    assert!((corner - std::f32::consts::SQRT_2 / 3.0).abs() < 1e-6);
    // Against the lattice itself, at a few places on a face.
    let lod = GlobeLod::standard();
    let n = lod.cells_per_face();
    for c in [[n / 2, n / 2], [n / 2, 3], [n - 5, n / 3], [7, 9]] {
        let d = |c: [u32; 2]| key_dir(lattice_key(CubeFace::PosY, c, n));
        let here = d(c);
        let along = d([c[0] + 1, c[1]])
            .distance(here)
            .max(d([c[0], c[1] + 1]).distance(here));
        let centre = d([n / 2 + 1, n / 2]).distance(d([n / 2, n / 2]));
        let want = (along / centre) as f32;
        let got = quad_scale(here.as_vec3());
        assert!((got - want).abs() < 2e-3, "{c:?}: {got} against {want}");
    }
}
