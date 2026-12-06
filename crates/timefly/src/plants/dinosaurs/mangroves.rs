//! Coastal groves selected from the tidal relief even on bare tiles.
use super::*;
use timefly_core::{
    geo::{geo_to_latlon, render_to_geo},
    terrain::{blended_height_m, blended_water},
    vegetation::place::tidal_margin,
};
pub(super) const INDEX: usize = herds::LIONESS + 1;

pub(super) fn model() -> Model {
    let (mut bark, mut shade, mut leaves, mut shoots) = (
        Builder::default(),
        Builder::default(),
        Builder::default(),
        Builder::default(),
    );
    let v = Vec3::new;
    let fork = v(0.18, 2.54, -0.12);
    taper(&mut bark, v(0., 0.7, 0.), fork, 0.245, 0.154);
    for i in 0..11 {
        let d = Quat::from_rotation_y(i as f32 * 2.4) * Vec3::X;
        let root = d * (1.13 + 0.26 * (i % 4) as f32);
        let knee = root * 0.72 + Vec3::Y * (0.56 + 0.16 * (i % 3) as f32);
        taper(
            &mut bark,
            v(0.04, 1.15 + 0.24 * (i % 4) as f32, 0.),
            knee,
            0.119,
            0.071,
        );
        taper(&mut bark, knee, root - Vec3::Y * 0.39, 0.078, 0.037);
        taper(
            &mut bark,
            knee,
            knee * 0.69 + d * 0.23 - Vec3::Y * 1.03,
            0.048,
            0.018,
        );
    }
    for i in 0..7 {
        let d = Quat::from_rotation_y(i as f32 * 2.4) * Vec3::X;
        let end =
            fork + d * (0.51 + 0.51 * (i % 3) as f32) + Vec3::Y * (1.23 + 0.31 * (i % 4) as f32);
        taper(&mut bark, fork - Vec3::Y * 0.31, end, 0.138, 0.043);
        oval(&mut shade, end, v(1.22, 0.68, 1.12));
        oval(&mut leaves, end + Vec3::Y * 0.38, v(1.12, 0.73, 1.06));
        for j in 0..5 {
            let p = end + Quat::from_rotation_y(j as f32 * 1.257) * Vec3::X * 0.87;
            oval(
                &mut shoots,
                p + Vec3::Y * (0.47 + 0.22 * (j % 2) as f32),
                v(0.48, 0.33, 0.45),
            );
        }
    }
    [
        (bark, [93, 75, 58]),
        (shade, [32, 76, 52]),
        (leaves, [46, 104, 58]),
        (shoots, [88, 137, 68]),
    ]
    .into_iter()
    .map(|(b, c)| (painted(b, c), Motion::Still))
    .collect()
}

pub(super) fn sites(h: &herds::Habitat<'_>, seed: u32) -> Vec<(DVec3, f32, f32)> {
    let g = &h.view.grid;
    let c = h.centre;
    let mut out = Vec::new();
    if g.spec.snapshot.0 > 21000. || blended_height_m(g, c.x, c.y).abs() > 3. {
        return out;
    }
    let (lat, _) = geo_to_latlon(render_to_geo(g.spec.frame().local_to_dir(c.x, c.y)));
    if lat.abs() > 30. {
        return out;
    }
    // A narrow inlet, shoal or river mouth has limited open-water exposure.
    // No salinity or sediment map is available, so use shore shape and depth.
    let mut land = 0;
    let mut sea = 0;
    let mut deep = 0;
    for i in 0..12 {
        let p = c + DVec2::from_angle(i as f64 * std::f64::consts::TAU / 12.) * 350.;
        let w = blended_water(g, p.x, p.y);
        if w.level_m.abs() < 0.05 && w.thickness_m > 0. {
            sea += 1;
            if w.thickness_m > 1.5 {
                deep += 1;
            }
        } else if blended_height_m(g, p.x, p.y) > 0. {
            land += 1;
        }
    }
    if sea == 0 || land < 3 || deep >= 4 {
        return out;
    }
    for i in 0..32u32 {
        let id = herds::mix(seed.wrapping_add(i));
        let p =
            c + DVec2::new((id % 1000) as f64 - 500., ((id >> 12) % 1000) as f64 - 500.) * 0.054;
        if !tidal_margin(g, p.x, p.y)
            || (h.cleared)(p.x, p.y)
            || h.trees.iter().any(|(t, r)| t.distance(p) < r + 2.)
        {
            continue;
        }
        let y = drawn_ground_m(g, &h.view.settings, p.x, p.y, 0);
        if !(-0.52..=0.32).contains(&y) {
            continue;
        }
        let at = DVec3::new(p.x, y as f64, p.y);
        if out
            .iter()
            .any(|(t, _, _): &(DVec3, f32, f32)| t.distance_squared(at) < 17.)
        {
            continue;
        }
        out.push((at, (id % 628) as f32 * 0.01, 0.71 + (id % 58) as f32 * 0.01));
        if out.len() == 10 {
            break;
        }
    }
    out
}
