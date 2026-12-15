//! The drawn-ground tests whose regions take their ecology bytes from the real ecology pass
//! (moved from core's `terrain::drawn_ground`).

use timefly_core::deep_time::YearsBp;
use timefly_core::geo::{geo_to_render, latlon_to_geo};
use timefly_core::region::grid::{Field, RegionGrid, RegionSpec};
use timefly_core::region::{APRON_SIZE_M, REGION_SIZE_M};
use timefly_core::terrain::drawn_ground::{detail_ecology, vertex_ground_m};
use timefly_core::terrain::{LodSettings, blended_height_m};

fn local(settings: &LodSettings, cell: [u32; 2]) -> (f64, f64) {
    let root = -settings.extent_m() / 2.0;
    let q = settings.finest_quad_m();
    (root + f64::from(cell[0]) * q, root + f64::from(cell[1]) * q)
}

/// A region at the ecology field's real spacing (293 m inner texels) around water, its
/// ecology from the real post-pass and every texel's roughness then set to full: `lake`
/// slopes east at 1% with standing water west of x = 50 m; otherwise flat ground with a
/// 60 m river whose centreline runs at x = 117 m, between texel centres (a sub-texel river:
/// no texel centre lies in its water), its valley's river texels perched 1 m.
fn water_grid(lake: bool) -> RegionGrid {
    use crate::generate::ecology::ecology_pass;
    use timefly_core::region::grid::ECOLOGY_ROUGHNESS;
    use timefly_core::region::grid::encode_river;
    let res = 161u32;
    let spacing = REGION_SIZE_M / 1024.0;
    let size = spacing * f64::from(res - 1);
    let x_of = |c: u32| -size / 2.0 + f64::from(c) * spacing;
    let n = (res * res) as usize;
    let elevation = (0..n)
        .map(|k| {
            if lake {
                100.0 + 0.01 * x_of(k as u32 % res) as f32
            } else {
                100.0
            }
        })
        .collect();
    let mut inner = Field::dry(res, size, elevation, vec![[6, 0, 0, 0]; n]);
    for k in 0..n {
        let x = x_of(k as u32 % res);
        if lake {
            if x < 50.0 {
                inner.water_level_m_mut()[k] = 100.5;
            }
        } else {
            let (centre, hw) = (117.0, 30.0);
            let offset = x - centre;
            if offset.abs() <= 1.5 * spacing {
                inner.river_mut()[k] =
                    encode_river((hw - offset.abs()) as f32, 0.5, 0.0, offset as f32);
                inner.water_level_m_mut()[k] = inner.elevation_m()[k] + 1.0;
            }
        }
    }
    ecology_pass(&mut inner);
    for e in inner.ecology_mut().iter_mut() {
        e[ECOLOGY_ROUGHNESS] = 255;
    }
    // A fine enough apron that the blend toward it starts 13 km out.
    let apron_res = 961u32;
    let apron = Field::dry(
        apron_res,
        APRON_SIZE_M,
        vec![100.0; (apron_res * apron_res) as usize],
        vec![[6, 0, 0, 0]; (apron_res * apron_res) as usize],
    );
    RegionGrid {
        spec: RegionSpec {
            inner_res: res,
            apron_res,
            ..RegionSpec::new(geo_to_render(latlon_to_geo(61.3, 28.3)), YearsBp(0.0), 1)
        },
        inner,
        apron,
        boulders: Vec::new(),
    }
}

/// Where the drawn water ends along `z` between `x0` and `x1` (bisection on `wet`).
fn waterline(x0: f64, x1: f64, wet: impl Fn(f64) -> bool) -> f64 {
    let (mut a, mut b) = (x0, x1);
    assert_ne!(wet(a), wet(b), "no waterline between {a} and {b}");
    for _ in 0..60 {
        let m = 0.5 * (a + b);
        if wet(m) == wet(a) { a = m } else { b = m }
    }
    0.5 * (a + b)
}

/// The relief at the corners of the LOD 0 quad holding `(x, z)`: the drawn corners less the
/// bilinear heights there.
fn corner_relief(g: &RegionGrid, s: &LodSettings, x: f64, z: f64) -> f32 {
    let q = s.finest_quad_m();
    let root = -s.extent_m() / 2.0;
    let (i, j) = (
        ((x - root) / q).floor() as u32,
        ((z - root) / q).floor() as u32,
    );
    [(0, 0), (1, 0), (0, 1), (1, 1)]
        .iter()
        .map(|&(di, dj)| {
            let cell = [i + di, j + dj];
            let (cx, cz) = local(s, cell);
            (vertex_ground_m(g, s, cell, 0) - blended_height_m(g, cx, cz)).abs()
        })
        .fold(0.0, f32::max)
}

/// Ruling R5-2: no relief at a lake's drawn shoreline, though the bilinear water-fade byte
/// there is above zero (so the fade alone would bump the shore); the relief is back at
/// full strength a couple of texels inland.
#[test]
fn no_relief_at_a_drawn_shoreline() {
    let s = LodSettings::region();
    let g = water_grid(true);
    let spacing = REGION_SIZE_M / 1024.0;
    let (mut fade_seen, mut inland) = (0.0f32, 0.0f32);
    for k in 0..80 {
        let z = -2_000.0 + 51.7 * f64::from(k);
        let x = waterline(-spacing, spacing, |x| {
            timefly_core::terrain::blended_water(&g, x, z).thickness_m > 0.0
        });
        assert!((x - 50.0).abs() < 30.0, "the shore at {x}");
        fade_seen = fade_seen.max(detail_ecology(&g, x, z)[1]);
        let r = corner_relief(&g, &s, x, z);
        assert_eq!(r, 0.0, "relief {r} m at the shoreline ({x}, {z})");
        inland = inland.max(corner_relief(&g, &s, x + 3.0 * spacing, z));
    }
    assert!(
        fade_seen > 0.02,
        "the fade byte is already zero at the shore ({fade_seen})"
    );
    assert!(inland > 0.2, "no relief inland either ({inland} m)");
}

/// Ruling R5-2: no relief at either bank of a river narrower than a texel, nor in its water,
/// though its texels' water-fade bytes are above zero.
#[test]
fn no_relief_in_or_at_a_sub_texel_river() {
    let s = LodSettings::region();
    let g = water_grid(false);
    let spacing = REGION_SIZE_M / 1024.0;
    let drawn = |x: f64, z: f64| timefly_core::terrain::drawn::drawn_wet(&g, x, z);
    let (mut fade_seen, mut inland) = (0.0f32, 0.0f32);
    for k in 0..80 {
        let z = -2_000.0 + 51.7 * f64::from(k);
        assert!(drawn(117.0, z) && !drawn(0.0, z) && !drawn(250.0, z));
        let west = waterline(0.0, 117.0, |x| drawn(x, z));
        let east = waterline(117.0, 250.0, |x| drawn(x, z));
        assert!((east - west - 60.0).abs() < 5.0, "banks {west}..{east}");
        for x in [west, 117.0, east] {
            fade_seen = fade_seen.max(detail_ecology(&g, x, z)[1]);
            let r = corner_relief(&g, &s, x, z);
            assert_eq!(r, 0.0, "relief {r} m at ({x}, {z})");
        }
        inland = inland.max(corner_relief(&g, &s, 117.0 + 4.0 * spacing, z));
    }
    assert!(
        fade_seen > 0.02,
        "the fade byte is already zero at the river ({fade_seen})"
    );
    assert!(inland > 0.2, "no relief inland either ({inland} m)");
}
