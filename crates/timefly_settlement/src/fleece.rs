//! A sheep's fleece: a picture of curls laid over it, and close by some shells round it that show
//! only the curls' tops, each higher than the last, so that its outline is woolly too.
//!
//! One picture serves the skin as well: its first texels are white, and what isn't wool lies on
//! them. Its alpha is how high the curls stand; a shell multiplies that by its vertices' own alpha,
//! so that [`CUTOFF`] leaves the curls that reach it. Bevy's prepass looks at the picture's alpha
//! alone: the vertices' is never under 1, so that it never keeps more than is drawn.
use crate::prelude::*;
use bevy_mesh::{Mesh, VertexAttributeValues};
use timefly_geom::{Builder, loft, painted_mesh};
use timefly_texgen::{colour_mip, hash3, linear_mip, periodic_noise, ramp, unit, worley};

/// Where the alpha test cuts.
pub const CUTOFF: f32 = 0.5;
/// How high the wool stands over the fleece (m), and in how many shells.
pub const WOOL_M: f32 = 0.04;
const SHELLS: usize = 6;
/// The picture's side on the fleece (m), and its curls along that.
const PICTURE_M: f32 = 0.42;
const CURLS: u32 = 7;
/// The picture's alpha at the top of the tallest curl.
const HIGHEST: f32 = 0.6;
/// This much of the picture's corner is white.
const WHITE: f32 = 0.02;

/// The picture's colour (linear, a share of the fleece's) and the wool's height at `(u, v)`.
pub fn wool_texel(u: f32, v: f32) -> ([f32; 3], f32) {
    if u.max(v) < WHITE {
        return ([1.; 3], 1.);
    }
    // Bent, so that no curl is quite round.
    let bend = |seed| 0.05 * (periodic_noise(u, v, 12, 12, seed) - 0.5);
    let (u, v) = (u + bend(71), v + bend(72));
    let dome = |c: timefly_texgen::Cells| {
        (1. - (c.f1 / 0.72).powi(2)).max(0.) * (0.45 + 0.55 * ramp(0., 0.45, c.f2 - c.f1))
    };
    let curl = worley(u, v, CURLS, 73);
    let small = dome(worley(u, v, 3 * CURLS, 74));
    let fibre = periodic_noise(u, v, 96, 96, 75);
    let tall = 0.8 + 0.2 * unit(curl.id);
    let height = tall * (0.56 * dome(curl).powf(0.7) + 0.3 * small + 0.2 * fibre);
    // Shaded, and a little yellower, down between the curls.
    let light = 0.52 + 0.62 * height.powf(0.8);
    let deep = 1. - height;
    let shade = [
        light,
        light * (1. - 0.05 * deep),
        light * (1. - 0.16 * deep),
    ];
    (shade.map(|c| c.min(1.)), HIGHEST * height.clamp(0.03, 1.))
}

/// The picture's next mip: its colours' means, as [`colour_mip`]'s, and its heights'.
pub fn wool_mip(level: &[[u8; 4]], side: usize) -> Vec<[u8; 4]> {
    let heights = linear_mip(level, side).into_iter().map(|t| t[3]);
    let colours = colour_mip(level, side).into_iter();
    colours
        .zip(heights)
        .map(|([r, g, b, _], h)| [r, g, b, h])
        .collect()
}

/// A lumpy body through `sections`, as [`loft`]'s.
pub fn lumpy(b: &mut Builder, sections: &[[f32; 4]]) {
    const LUMP_M: f32 = 0.13;
    const HIGH_M: f32 = 0.028;
    let mut smooth = Builder::default();
    loft(&mut smooth, sections, 0.06, 20);
    let mid = sections[sections.len() / 2][1];
    let ends = [sections[0][0], sections[sections.len() - 1][0]];
    let inner = |p: Vec3| Vec3::new(p.x.clamp(ends[0] + 0.15, ends[1] - 0.15), mid, 0.);
    b.append_with(&smooth, |p| {
        let out = (p - inner(p)).normalize_or(Vec3::Y);
        p + out * HIGH_M * lumps(p / LUMP_M)
    });
}

/// Smooth bumps, -1 to 1, about one to each unit of `p`.
fn lumps(p: Vec3) -> f32 {
    let base = p.floor();
    let t = (p - base).map(|t| t * t * (3. - 2. * t));
    let at = |x: f32, y: f32, z: f32| {
        let c = (base + Vec3::new(x, y, z)).as_ivec3();
        unit(hash3(c.x as u32, c.y as u32, c.z as u32)) * 2. - 1.
    };
    let along = |y, z| at(0., y, z).lerp(at(1., y, z), t.x);
    let across = |z| along(0., z).lerp(along(1., z), t.y);
    across(0.).lerp(across(1.), t.z)
}

/// A fleece's or a skin's corners, three to a triangle: where, which way, and of what colour.
struct Corners(Vec<[f32; 3]>, Vec<[f32; 3]>, Vec<[f32; 4]>);

impl Corners {
    fn of(mesh: &Mesh) -> Corners {
        let floats = |of| mesh.attribute(of).and_then(|v| v.as_float3());
        let Some(VertexAttributeValues::Float32x4(colours)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!("an animal is painted by its corners");
        };
        Corners(
            floats(Mesh::ATTRIBUTE_POSITION).unwrap().to_vec(),
            floats(Mesh::ATTRIBUTE_NORMAL).unwrap().to_vec(),
            colours.clone(),
        )
    }

    /// Where each lies on the picture: every triangle flat on it, from the side that it faces.
    fn laid(&self) -> Vec<[f32; 2]> {
        let faces = self.0.as_chunks::<3>().0.iter();
        faces
            .flat_map(|t| {
                let [a, b, c] = t.map(Vec3::from);
                let n = (b - a).cross(c - a).abs();
                [a, b, c].map(|p| {
                    let on = if n.x >= n.y && n.x >= n.z {
                        p.zy()
                    } else if n.y >= n.z {
                        p.xz()
                    } else {
                        p.xy()
                    };
                    (on / PICTURE_M).to_array()
                })
            })
            .collect()
    }
}

/// `skin` laid on the picture's white, and `fleece` on its curls, in one draw.
pub fn woolly(skin: Mesh, fleece: Mesh) -> Mesh {
    let count = skin.count_vertices();
    let mut out = skin.with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[WHITE / 2.; 2]; count]);
    let Corners(p, n, mut colours) = Corners::of(&fleece);
    let uv = Corners::of(&fleece).laid();
    // Whole down to its deepest curl.
    colours.iter_mut().for_each(|c| c[3] = 100. * CUTOFF);
    let fleece = painted_mesh(p, n, colours).with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    out.merge(&fleece).expect("both have the same attributes");
    out
}

/// The shells round `fleece`.
pub fn shells(fleece: &Mesh) -> Mesh {
    let corners = Corners::of(fleece);
    let laid = corners.laid();
    let Corners(p, n, colours) = &corners;
    let mut all = Corners(Vec::new(), Vec::new(), Vec::new());
    for k in 1..=SHELLS {
        let up = k as f32 / SHELLS as f32;
        let least = HIGHEST * (0.2 + 0.62 * up);
        let moved = p.iter().zip(n);
        all.0
            .extend(moved.map(|(p, n)| (Vec3::from(*p) + WOOL_M * up * Vec3::from(*n)).to_array()));
        all.1.extend(n);
        let light = 0.82 + 0.24 * up;
        all.2.extend(colours.iter().map(|[r, g, b, _]| {
            let [r, g, b] = [r, g, b].map(|c| (c * light).min(1.));
            [r, g, b, CUTOFF / least]
        }));
    }
    let uv = laid.repeat(SHELLS);
    painted_mesh(all.0, all.1, all.2).with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_geom::shaded_mesh;

    fn fleece() -> Mesh {
        let mut b = Builder::default();
        lumpy(
            &mut b,
            &[
                [-0.5, 0.6, 0.12, 0.1],
                [0., 0.6, 0.3, 0.28],
                [0.5, 0.6, 0.12, 0.1],
            ],
        );
        shaded_mesh(&[(b, [226, 219, 199])])
    }

    #[test]
    fn the_wool_is_curled_and_the_skin_plain() {
        assert_eq!(wool_texel(WHITE / 2., WHITE / 2.), ([1.; 3], 1.));
        let all = |f: &dyn Fn([f32; 3], f32) -> f32| {
            let steps = (0..10_000).map(|i| [i % 100, i / 100].map(|k| (k as f32 + 0.5) / 100.));
            steps
                .map(|[u, v]| wool_texel(u, v))
                .map(|(c, h)| f(c, h))
                .collect::<Vec<_>>()
        };
        let heights = all(&|_, h| h / HIGHEST);
        let over = |least: f32| heights.iter().filter(|h| **h > least).count();
        // Each shell shows less of it than the last, and the last some.
        assert!(over(0.3) > 5_000 && over(0.3) < 9_500, "{}", over(0.3));
        assert!(over(0.6) < over(0.3) && over(0.6) > 1_000, "{}", over(0.6));
        assert!(over(0.82) > 100 && over(0.82) < 3_000, "{}", over(0.82));
        let light = all(&|c, _| c[1]);
        let mean = light.iter().sum::<f32>() / light.len() as f32;
        assert!((0.55..0.95).contains(&mean), "{mean}");
    }

    #[test]
    fn the_shells_stand_out_from_the_fleece() {
        let fleece = fleece();
        let shells = Corners::of(&shells(&fleece));
        let Corners(p, way, _) = Corners::of(&fleece);
        assert_eq!(shells.0.len(), SHELLS * p.len());
        let last = &shells.0[(SHELLS - 1) * p.len()..];
        for ((a, n), b) in p.iter().zip(&way).zip(last) {
            // The ends come to a point, whose triangles have no side.
            if Vec3::from(*n) == Vec3::ZERO {
                continue;
            }
            let out = Vec3::from(*a).distance(Vec3::from(*b));
            assert!((out - WOOL_M).abs() < 1e-4, "{out}");
        }
        // The skin is whole, and so is the fleece under the shells.
        let skin = woolly(fleece.clone(), fleece);
        let least = 0.03 * HIGHEST;
        assert!(
            Corners::of(&skin)
                .2
                .iter()
                .all(|c| c[3] >= 1. && c[3].max(50.) * least >= CUTOFF)
        );
    }
}
