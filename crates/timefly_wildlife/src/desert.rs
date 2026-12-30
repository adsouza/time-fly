//! Desert encounters use the terrain's planet-space sand pattern. Bare dunes
//! have no shrub candidates, so both animals sample the ground directly.
use super::*;
use timefly_core::region::grid::RegionGrid;
use timefly_core::vegetation::place::{DUNE_SLOPE, SAND_SEA_SCALE_M};
use timefly_core::{
    geo::{geo_to_latlon, render_to_geo},
    region::{frame::EARTH_RADIUS_M, noise::gradient_noise3},
    terrain::blended_height_m,
    vegetation::place::desert_floor,
};

pub const BASE: usize = herds::LIONESS + 1;
use timefly_core::fauna::{Camel, camel_range};

/// Whether `kind` is a camel's model.
pub fn is_camel(kind: usize) -> bool {
    kind == BASE + Camel::Dromedary as usize || kind == BASE + Camel::Bactrian as usize
}

/// A camel's tail, nose and half-width (m), and how uneven the ground may be under it.
pub const CAMEL: (f32, f32, f32, f64) = (-1.24, 2.22, 0.5, 0.085);
/// Where its neck leaves its chest and its head its neck. It turns both to look, and pumps the neck
/// as it walks, the head held level.
pub const NECK: roam::Neck = roam::Neck {
    root: Vec3::new(0.82, 1.45, 0.),
    poll: Vec3::new(1.63, 2.32, 0.),
    down: [0.5, -0.5],
};

/// The sand seas' mask, as `desert_at` in `terrain.wesl` weighs it: the seeds of its two noises,
/// the second one's share, and the values the sand comes in between.
const SAND_SEA_SEEDS: [u32; 2] = [213, 225];
const SAND_SEA_DETAIL: f32 = 0.5;
const SAND_SEA_EDGE: [f32; 2] = [0.10, 0.18];

pub fn sand(g: &RegionGrid, p: DVec2) -> bool {
    let (x, z) = (p.x, p.y);
    if !desert_floor(g, x, z) {
        return false;
    }
    // Mirror desert_at in terrain.wesl, accepting the sandy half of the transition.
    let world = g.spec.frame().local_to_dir(x, z).0.as_vec3() * EARTH_RADIUS_M as f32;
    let noise = |scale: f32, seed| {
        let q = world / scale;
        let c = q.floor();
        gradient_noise3(c.as_ivec3().to_array(), (q - c).to_array(), seed)
    };
    let mask = noise(SAND_SEA_SCALE_M, SAND_SEA_SEEDS[0])
        + SAND_SEA_DETAIL * noise(SAND_SEA_SCALE_M / 3., SAND_SEA_SEEDS[1]);
    if mask < (SAND_SEA_EDGE[0] + SAND_SEA_EDGE[1]) * 0.5 {
        return false;
    }
    let dx = blended_height_m(g, x + 1., z) - blended_height_m(g, x - 1., z);
    let dz = blended_height_m(g, x, z + 1.) - blended_height_m(g, x, z - 1.);
    dx.hypot(dz) < DUNE_SLOPE[0] + DUNE_SLOPE[1]
}

/// Whether the tile of `seed` about `c` may have a [`caravan`].
pub fn may_have_caravan(g: &RegionGrid, c: DVec2, seed: u32) -> bool {
    herds::mix(seed).is_multiple_of(13) && g.spec.snapshot.is_recent() && sand(g, c)
}

pub fn caravan(h: &herds::Habitat<'_>, seed: u32) -> Vec<(usize, DVec3, f32, f32)> {
    let id = herds::mix(seed);
    if !id.is_multiple_of(13) {
        return Vec::new();
    }
    let g = &h.view.grid;
    let c = h.centre;
    let (lat, lon) = geo_to_latlon(render_to_geo(g.spec.frame().local_to_dir(c.x, c.y)));
    let Some(kind) = camel_range(g.spec.snapshot, lat, lon) else {
        return Vec::new();
    };
    caravan_at(h, c, id, kind)
}

/// A caravan of `kind` camels strung out across the dunes at `c`, rolled by `id`: none when
/// `c` is not on sand.
pub fn caravan_at(
    h: &herds::Habitat<'_>,
    c: DVec2,
    id: u32,
    kind: Camel,
) -> Vec<(usize, DVec3, f32, f32)> {
    let mut out = Vec::new();
    let g = &h.view.grid;
    if !sand(g, c) {
        return out;
    }
    let ground = |p: DVec2| drawn_ground_m(g, h.view.settings, p.x, p.y, 0) as f64;
    let yaw = (id % 628) as f32 * 0.01;
    let dir = (Quat::from_rotation_y(yaw) * Vec3::X).as_dvec3().xz();
    let count = 2 + (id >> 12) % 4;
    for i in 0..count {
        let roll = herds::mix(id.wrapping_add(i));
        let p = c
            + dir * ((f64::from(i) - f64::from(count - 1) * 0.5) * 5.8)
            + dir.perp() * ((roll % 600) as f64 * 0.01 - 3.);
        if !sand(g, p)
            || (h.cleared)(p.x, p.y)
            || near_drawn_water(g, p.x, p.y)
            || h.trees.iter().any(|(t, r)| p.distance(*t) < 3. + r)
        {
            continue;
        }
        let y = ground(p);
        let heading = yaw + ((roll >> 10) % 81) as f32 * 0.01 - 0.4;
        let axis = (Quat::from_rotation_y(heading) * Vec3::X).as_dvec3().xz();
        if ![-0.91, 0.91].into_iter().all(|a| {
            [-0.34, 0.34]
                .into_iter()
                .all(|b| (ground(p + axis * a + axis.perp() * b) - y).abs() < 0.085)
        }) {
            continue;
        }
        let size = if i == 1 && count >= 4 {
            0.62
        } else {
            0.88 + (roll % 20) as f32 * 0.01
        };
        out.push((BASE + kind as usize, DVec3::new(p.x, y, p.y), heading, size));
    }
    out
}

pub fn camel(two: bool) -> Model {
    // The bactrian's winter coat is long and shaggy, the dromedary's short.
    let skin = if two {
        coat::Skin::Shag
    } else {
        coat::Skin::Fur
    };
    skinned(camel_bare(two), skin)
}
fn camel_bare(two: bool) -> Model {
    let (mut coat, mut neck, mut face, mut features, mut jaw) = (
        Builder::default(),
        Builder::default(),
        Builder::default(),
        Builder::default(),
        Builder::default(),
    );
    let v = Vec3::new;
    let colour = if two { [161, 104, 56] } else { [203, 153, 91] };
    oval(&mut coat, v(0., 1.43, 0.), v(1.08, 0.493, 0.452));
    for x in if two {
        &[-0.46, 0.36][..]
    } else {
        &[-0.12][..]
    } {
        let r = if two { 0.398 } else { 0.59 };
        oval(&mut coat, v(*x, 1.76, 0.), v(r, 0.478, 0.37));
        oval(
            &mut coat,
            v(*x - 0.06, 2.035, 0.),
            v(r * 0.61, 0.303, 0.262),
        );
    }
    // The chest and the rump that the legs hang from.
    oval(&mut coat, v(0.6, 1.43, 0.), v(0.62, 0.42, 0.365));
    oval(&mut coat, v(-0.68, 1.47, 0.), v(0.42, 0.4, 0.365));
    // Down from the chest and up again to the head.
    let throat = [
        (v(0.74, 1.46, 0.), 0.31),
        (v(0.88, 1.42, 0.), 0.335),
        (v(1.08, 1.41, 0.), 0.3),
        (v(1.28, 1.46, 0.), 0.245),
        (v(1.41, 1.65, 0.), 0.215),
        (v(1.48, 1.89, 0.), 0.19),
        (v(1.55, 2.13, 0.), 0.172),
        (v(1.66, 2.33, 0.), 0.16),
    ];
    tube(&mut neck, &throat, 0.92);
    // The tail and its tuft, swishing at the flies.
    let mut tail = Builder::default();
    let root = v(-0.91, 1.63, 0.);
    cenozoic::curve(
        &mut tail,
        &[root, v(-1.18, 1.29, 0.), v(-1.21, 0.75, 0.)],
        0.052,
        0.029,
    );
    oval(&mut tail, v(-1.21, 0.7, 0.), v(0.064, 0.142, 0.067));
    oval(&mut face, v(1.739, 2.371, 0.), v(0.284, 0.214, 0.197));
    oval(&mut face, v(1.984, 2.325, 0.), v(0.228, 0.121, 0.156));
    oval(&mut jaw, v(1.958, 2.21, 0.), v(0.217, 0.078, 0.141));
    for d in [-1., 1.] {
        let p = |x, y, z: f32| v(x, y, z * d);
        oval(&mut features, p(1.82, 2.434, 0.176), Vec3::splat(0.042));
        oval(
            &mut features,
            p(2.132, 2.345, 0.113),
            v(0.041, 0.021, 0.017),
        );
        taper(
            &mut face,
            p(1.6, 2.456, 0.125),
            p(1.525, 2.658, 0.198),
            0.074,
            0.022,
        );
    }
    let look = Motion::Head(NECK.root, Style::Grazer);
    let mut model = vec![
        (painted(coat, colour), Motion::Heave(1.5)),
        (painted(neck, colour), Motion::Neck),
        (painted(face, colour), look),
        (painted(features, [44, 31, 25]), look),
        (painted(jaw, colour), Motion::Chew(v(1.77, 2.22, 0.))),
        (painted(tail, [90, 57, 33]), Motion::Swish(root, false)),
    ];
    let stand = legs::Stand {
        make: legs::Make::Cushions,
        shoulder: [0.7, 1.44],
        hip: [-0.76, 1.46],
        wide: 0.24,
        astride: 0.24,
        thick: 0.08,
    };
    for leg in legs::four(&stand) {
        leg.feathered(&mut model, colour, colour, [90, 57, 33]);
    }
    model
}

pub const TAIL: Vec3 = Vec3::new(-0.058, 0.029, 0.);
pub fn scorpion() -> [Painted; 2] {
    let (mut shell, mut tail) = (Builder::default(), Builder::default());
    let v = Vec3::new;
    for i in 0..6 {
        oval(
            &mut shell,
            v(0.039 - i as f32 * 0.018, 0.027, 0.),
            v(0.018, 0.016, 0.034 - i as f32 * 0.002),
        );
    }
    for d in [-1., 1.] {
        let p = |x, y, z: f32| v(x, y, z * d);
        for i in 0..4 {
            let x = 0.025 - i as f32 * 0.021;
            let knee = p(x * 1.37, 0.042, 0.053);
            taper(&mut shell, p(x, 0.024, 0.02), knee, 0.006, 0.0045);
            taper(&mut shell, knee, p(x * 1.95, 0., 0.081), 0.0045, 0.002);
        }
        let claw = p(0.089, 0.036, 0.058);
        cenozoic::curve(
            &mut shell,
            &[p(0.031, 0.028, 0.021), p(0.05, 0.023, 0.061), claw],
            0.009,
            0.007,
        );
        oval(&mut shell, claw, v(0.024, 0.014, 0.017));
        for s in [-1., 1.] {
            taper(
                &mut shell,
                p(0.098, 0.036, 0.058 + s * 0.011),
                p(0.135, 0.04, 0.04 + s * 0.006),
                0.009,
                0.001,
            );
        }
    }
    let path = [
        TAIL,
        v(-0.087, 0.034, 0.),
        v(-0.114, 0.055, 0.),
        v(-0.12, 0.089, 0.),
        v(-0.101, 0.116, 0.),
        v(-0.073, 0.121, 0.),
        v(-0.052, 0.107, 0.),
    ];
    for pair in path.windows(2) {
        taper(&mut tail, pair[0], pair[1], 0.009, 0.012);
        oval(&mut tail, pair[1], Vec3::splat(0.012));
    }
    taper(&mut tail, path[6], v(-0.04, 0.084, 0.), 0.008, 0.0008);
    [painted(shell, [98, 56, 29]), painted(tail, [68, 37, 21])]
}

/// Open dune sand away from water, where a scorpion can be.
pub fn dunes(g: &RegionGrid, p: DVec2) -> bool {
    sand(g, p) && !near_drawn_water(g, p.x, p.y)
}

/// A scorpion at `p` turned `yaw`, tilted onto the sand: its ground point, rotation and phase.
/// `None` where the sand slopes too much for it to sit flat.
pub fn scorpion_pose(v: &Land<'_>, p: DVec2, yaw: f32) -> Option<(DVec3, Quat, f32)> {
    let ground = |p: DVec2| drawn_ground_m(v.grid, v.settings, p.x, p.y, 0);
    let dx = DVec2::X * 0.1;
    let dz = DVec2::Y * 0.1;
    let up = Vec3::new(
        ground(p - dx) - ground(p + dx),
        0.2,
        ground(p - dz) - ground(p + dz),
    )
    .normalize();
    (up.y >= 0.98).then(|| {
        (
            DVec3::new(p.x, ground(p) as f64, p.y),
            Quat::from_rotation_arc(Vec3::Y, up) * Quat::from_rotation_y(yaw),
            yaw,
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::{deep_time::YearsBp, fauna::Camel};

    /// Camels and scorpions keep to the sand the shader draws.
    #[test]
    fn the_shader_lays_the_same_sand_seas() {
        let src = include_str!("../../timefly/assets/shaders/terrain.wesl");
        let [first, second] = SAND_SEA_SEEDS;
        let [from, full] = SAND_SEA_EDGE;
        for line in [
            format!("const SAND_SEA_DETAIL: f32 = {SAND_SEA_DETAIL:?};"),
            format!("const SAND_SEA_EDGE: vec2<f32> = vec2<f32>({from:.2}, {full:.2});"),
            format!(
                "p, vec4<f32>(look.patterns.x, look.patterns.x / 3.0, 1.0, 1.0), vec4<u32>({first}u, {second}u, 0u, 0u),"
            ),
            "vec4<f32>(1.0, SAND_SEA_DETAIL, 0.0, 0.0),".to_owned(),
            "let mask = seas.x + seas.y;".to_owned(),
        ] {
            assert!(src.contains(&line), "terrain.wesl lacks `{line}`");
        }
    }

    #[test]
    fn camel_ranges_and_desert_meshes() {
        assert_eq!(camel_range(YearsBp(0.), 24., 14.), Some(Camel::Dromedary));
        assert_eq!(camel_range(YearsBp(0.), 43., 101.), Some(Camel::Bactrian));
        assert_eq!(camel_range(YearsBp(0.), -25., 135.), Some(Camel::Dromedary));
        assert_eq!(camel_range(YearsBp(200.), -25., 135.), None);
        assert_eq!(camel_range(YearsBp(0.), 33., -114.), None);
        assert_eq!(camel_range(YearsBp(21000.), 23., 14.), None);
        for two in [false, true] {
            let model = camel(two);
            assert!(model.iter().any(|(_, m)| matches!(m, Motion::Head(..))));
            for (p, _) in model {
                assert!(p.0.count_vertices() > 0);
            }
        }
        for p in scorpion() {
            assert!(p.0.count_vertices() > 0);
        }
    }
}
