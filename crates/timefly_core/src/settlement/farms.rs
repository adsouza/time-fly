//! Cluster cultivation on the accessible side of a farming settlement. Work in
//! site metres, after water fitting, so the lane starts at a surviving house.
use super::{architecture::Design, layout::*, *};
use crate::{
    deep_time::PRESENT_YEAR_CE,
    spatial::blended_byte,
    terrain::{blended_height_m, blended_surface_m},
};

pub const YARD_M: f64 = 34.;

pub fn fit_farm(inputs: &SiteInputs, site: &Site, layout: &mut Layout) {
    let candidates = std::mem::take(&mut layout.fields);
    if !site.farming || site.city || site.tier == Tier::Camp || candidates.is_empty() {
        return;
    }
    let year = PRESENT_YEAR_CE as f64 - inputs.age().0;
    // The modern architecture rule applies only to towns. Nearby villages
    // share that regional transition to mechanised farming.
    let modern = year >= 1900.
        && (site.style == Style::Modern
            || style_at(
                crate::geo::render_to_geo(site.centre),
                inputs.age(),
                Tier::Town,
            ) == Style::Modern);
    let (length, width, strip, lane) = match site.style {
        _ if modern => (380., 270., 135., 5.),
        Style::Medieval => (310., 195., 13., 3.),
        Style::Wards | Style::Tell | Style::Packed => (175., 160., 20., 2.),
        Style::Ring | Style::Spheres | Style::Terraces => (90., 76., 19., 1.4),
        Style::Castrum | Style::Hippodamian | Style::Colonial => (240., 200., 50., 3.5),
        _ if year < -1000. => (120., 96., 24., 1.5),
        _ => (200., 160., 40., 2.5),
    };
    let grid = inputs.grid;
    let basis = grid.spec.frame().basis();
    let Some(carry) = SiteCarry::new(&basis, site) else {
        return;
    };
    let scale = if site.tier == Tier::Hamlet { 0.7 } else { 1. };
    let length = length * (0.85 + 0.3 * sites::seed_unit_at(site.seed, 71, 0));
    let width = width * (0.85 + 0.3 * sites::seed_unit_at(site.seed, 71, 1));
    let (length, width) = (length * scale, width * scale);
    // Rank the dry sectors left by WaterFit. Start at the outermost wall on
    // that side, keeping the yard, then the fields, beyond the village bounds.
    let Some((x, z)) = carry.point(&basis, [0.; 2]) else {
        return;
    };
    let village_height = blended_height_m(grid, x, z);
    let mut best = None;
    let mut tried = [false; 4];
    'sector: for patch in candidates {
        let [x, z] = patch.area.centre;
        let side = if x.abs() > z.abs() {
            if x > 0. { 0 } else { 2 }
        } else if z > 0. {
            1
        } else {
            3
        };
        if tried[side] {
            continue;
        }
        tried[side] = true;
        let yaw = -(side as f64) * std::f64::consts::FRAC_PI_2;
        let (s, c) = yaw.sin_cos();
        let along = |[x, z]: [f64; 2]| x * c - z * s;
        let Some(edge) = layout
            .buildings
            .iter()
            .flat_map(|b| b.footprint.corners())
            .max_by(|a, b| along(*a).total_cmp(&along(*b)))
        else {
            continue;
        };
        let at = |u: f64, v: f64| [edge[0] + c * u + s * v, edge[1] - s * u + c * v];
        let mut heights = [f32::MAX, f32::MIN];

        let mut water = false;
        for u in [0., 15., YARD_M, YARD_M + length * 0.5, YARD_M + length] {
            for v in [-1., 0., 1.] {
                let Some((x, z)) =
                    carry.point(&basis, at(u, v * if u < YARD_M { 22. } else { width / 2. }))
                else {
                    continue 'sector;
                };
                let h = blended_height_m(grid, x, z);
                if h < 1.5
                    || blended_surface_m(grid, x, z) > h + 0.05
                    || blended_byte(grid, x, z, |f, i| f.surface()[i][2]) > 0.1
                {
                    continue 'sector;
                }
                heights = [heights[0].min(h), heights[1].max(h)];
                if u > YARD_M && v != 0. {
                    let (x, z) = (x + s * v * 90., z + c * v * 90.);
                    let level = blended_surface_m(grid, x, z);
                    water |= level > 0.01 && level > blended_height_m(grid, x, z) + 0.05;
                }
            }
        }
        let relief = heights[1] - heights[0];
        if relief > length as f32 * 0.10 {
            continue;
        }
        // Check the full route at the same spacing as the village paths.
        let steps = ((YARD_M + length) / PATH_PROBE_M).ceil() as usize;
        for k in 1..steps {
            let Some((x, z)) =
                carry.point(&basis, at((YARD_M + length) * k as f64 / steps as f64, 0.))
            else {
                continue 'sector;
            };
            if blended_surface_m(grid, x, z) > blended_height_m(grid, x, z) + 0.05 {
                continue 'sector;
            }
        }
        let alignment = site.setting.axis_yaw.map_or(0., |a| (a - yaw).cos().abs());
        // Prefer the low, level valley floor. On flat plains use a seeded
        // tie-break so every village does not grow eastwards.
        let rise = ((heights[0] + heights[1]) * 0.5 - village_height).clamp(-10., 10.);
        let tie = sites::seed_unit_at(site.seed, 72, side as u64) as f32;
        let score = relief + 0.3 * rise + tie - if water { 6. } else { 0. } - alignment as f32 * 2.;
        if best.is_none_or(|(old, _, _)| score < old) {
            best = Some((score, edge, yaw));
        }
    }
    let Some((_, edge, yaw)) = best else { return };
    let (s, c) = yaw.sin_cos();
    let at = |u: f64, v: f64| [edge[0] + c * u + s * v, edge[1] - s * u + c * v];
    let mut buildings = Vec::with_capacity(3);
    let mut add = |design: Design, u, v, half, height_m| {
        buildings.push(Building {
            footprint: OrientedRect {
                centre: at(u, v),
                half,
                yaw,
            },
            height_m,
            form: design.form(),
            material: MATERIAL_REED,
        })
    };
    if modern
        || matches!(
            site.style,
            Style::Medieval | Style::Colonial | Style::Longhouses
        )
    {
        add(Design::Barn, 12., -10., [8., 5.], 8.);
    } else {
        add(Design::Granary, 12., -9., [3., 3.], 4.5);
    }
    if modern {
        add(Design::Silo, 23., -10., [2.5; 2], 15.);
    } else if !matches!(site.style, Style::Ring | Style::Spheres | Style::Terraces) {
        add(Design::Hayrick, 23., -9., [2.5; 2], 4.);
    }
    if (inputs.landuse)(crate::geo::render_to_geo(site.centre))
        .pasture
        .unwrap_or_default()
        > 0.02
    {
        add(Design::Stockyard, 14., 12., [9., 7.], 1.6);
    }
    for b in &buildings {
        for p in b
            .footprint
            .corners()
            .into_iter()
            .chain([b.footprint.centre])
        {
            let Some((x, z)) = carry.point(&basis, p) else {
                return;
            };
            if blended_surface_m(grid, x, z) > blended_height_m(grid, x, z) + 0.05 {
                return;
            }
        }
    }
    layout.buildings.extend(buildings);
    layout.paths.push(Path {
        points: vec![edge, at(YARD_M + length, 0.)],
        width_m: lane,
    });
    layout.fields.push(FieldPatch {
        area: OrientedRect {
            centre: at(YARD_M + length / 2., 0.),
            half: [length / 2., width / 2.],
            yaw,
        },
        lane_m: lane,
        strip_m: strip,
    });
}
