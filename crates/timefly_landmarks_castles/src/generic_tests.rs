use super::*;

fn volume(m: &Model) -> f32 {
    m.triangles().map(|[a, b, c]| a.dot(b.cross(c)) / 6.0).sum()
}

#[test]
fn every_style_masonry_and_lod_builds_closed_geometry_inside_footprint() {
    let size = [54.0_f32, 42.0_f32];
    for style in CastleStyle::ALL {
        for masonry in CastleMasonry::ALL {
            for seed in [0, 7, 0x1234_5678] {
                let p = CastleFort {
                    style,
                    masonry,
                    size_m: size,
                    seed,
                };
                for lod in [Lod::Full, Lod::Mid, Lod::Far] {
                    let m = build(&p, lod);
                    assert!(m.triangles().all(|t| t.iter().all(|v| v.is_finite())));
                    assert!(volume(&m) > 0.0, "{style:?} {masonry:?} {seed} {lod:?}");
                    assert!(!m.colliders.is_empty(), "{style:?} {lod:?}");
                    for v in m.triangles().flatten() {
                        assert!(
                            v.x.abs() <= size[0] * 0.5 + 1.0 && v.z.abs() <= size[1] * 0.5 + 1.0,
                            "{style:?} {masonry:?} {seed} {lod:?}: {v}"
                        );
                        assert!(v.y >= -0.15, "{style:?} {lod:?}: {v}");
                    }
                    if lod == Lod::Far {
                        assert!(
                            m.triangles().count() < 400,
                            "{style:?} far tris={}",
                            m.triangles().count()
                        );
                    }
                }
            }
        }
    }
}
