//! Semuc Champey. The water above the limestone bridge belongs to the pools,
//! so the Cahabón and other rivers keep their usual colours.
use super::models::{Lod, Model};
use super::parts::face;
use super::watercourse::{End, Reach};
use crate::geometry::bathers::Fashion;
use crate::prelude::*;
use timefly_landmarks_kit::bathing::{Bath, Water};

// Approximate cross sections along the SW–NE axis. Metres along, left and
// right banks, crest above the seat. Adjacent pools share their curved lip.
const SECTIONS: [[f32; 4]; 8] = [
    [-118., -30., -16., 5.8],
    [-86., -26., -11., 5.3],
    [-52., -21., -3., 4.7],
    [-25., -23., 8., 4.1],
    [12., -22., 22., 3.2],
    [47., -29., 38., 2.1],
    [86., -21., 18., 1.4],
    [120., -17., 6., 0.],
];
const LIMESTONE: [u8; 3] = [212, 188, 128];
const MOSS: [u8; 3] = [82, 109, 57];
const FOAM: [u8; 3] = [218, 241, 221];
// Deep spring water, jade, submerged limestone shelves and the wet margin.
const WATER: [[u8; 3]; 7] = [
    [19, 121, 112],
    [23, 147, 135],
    [38, 168, 150],
    [58, 181, 161],
    [100, 198, 173],
    [147, 206, 166],
    [184, 211, 159],
];

// A hillside feeder and a spill channel on top of the bridge. Neither
// represents the main Cahabón, which passes underneath.
const FEED: Reach = Reach::new(
    End::Forest,
    Some(0),
    &[
        [-127., -25., 2.6, 6.2],
        [-135., -29., 2.1, 6.7],
        [-142., -28., 3.4, 7.2],
        [-148., -23., 5., 7.4],
        [-154., -22., 2., 7.4],
    ],
);
const SPILL: Reach = Reach::new(
    End::Outlet,
    Some(0),
    &[
        [130., -6., 6., 1.1],
        [137., -2., 4.5, 0.73],
        [145., 4., 6., 0.5],
        [153., 5., 9., 0.4],
        [161., 2., 7., 0.35],
        [168., -4., 3., 0.27],
    ],
);

fn point(i: usize, t: f32) -> Vec2 {
    let [x, left, right, _] = SECTIONS[i];
    let a = i as f32 * 2.31;
    let bow = (1. - t * t) * (3.3 * (a + t * 3.).sin() + 1.6 * (a - t * 6.).cos());
    Vec2::new(x + bow, left + (right - left) * (t + 1.) * 0.5)
}

fn surface(i: usize, u: f32, v: f32) -> Vec2 {
    let t = (u + 1.) * 0.5;
    let p = point(i, v).lerp(point(i + 1, v), t);
    let bend = (1. - u * u) * (1.55 * (p.x * 0.17).sin() + 0.65 * (p.x * 0.38 + v).cos());
    Vec2::new(p.x, p.y + bend)
}

fn at(p: Vec2, height: f32) -> Vec3 {
    Vec3::new(p.x, height, p.y)
}

// A ring follows the actual bank at its outer edge. The deeper contours
// shift laterally, exposing longer shallow shelves on alternating banks.
fn pool(m: &mut Model, i: usize, n: usize) {
    let h = SECTIONS[i][3];
    let offset = (i as f32 * 2.6).cos() * 0.34;
    let depths = [1, 0, 2, 1, 0, 2, 1];
    let centre = at(surface(i, 0., offset), h);
    let mut last = vec![centre; n * 4];
    for (band, r) in [0.24, 0.42, 0.57, 0.71, 0.82, 0.90, 0.965, 1.]
        .into_iter()
        .enumerate()
    {
        let edge = band == 7;
        let colour = if edge {
            LIMESTONE
        } else {
            WATER[(band + depths[i]).min(6)]
        };

        let ring: Vec<_> = (0..n * 4)
            .map(|j| {
                let t = 2. * (j % n) as f32 / n as f32 - 1.;
                let (u, v) = match j / n {
                    0 => (t, -1.),
                    1 => (1., t),
                    2 => (-t, 1.),
                    _ => (-1., -t),
                };
                let phase = j as f32 * std::f32::consts::TAU / (4 * n) as f32 + i as f32;
                let s =
                    r + r * (1. - r) * (0.18 * (phase * 3.).sin() + 0.12 * (phase * 5. + r).cos());
                let p = surface(i, u * s, v * s + offset * (1. - s));
                let notch = |reach: &Reach, k| {
                    let mouth = reach.mouth(1, n);
                    k > mouth.start && k < mouth.end
                };
                let open = (i == 0 && j / n == 3 && notch(&FEED, n - j % n))
                    || (i == 6 && j / n == 1 && notch(&SPILL, j % n));
                at(p, if edge && !open { h + 0.12 } else { h })
            })
            .collect();
        for j in 0..ring.len() {
            let k = (j + 1) % ring.len();
            let flowing = edge
                && ((i == 0 && j / n == 3 && FEED.mouth(1, n).contains(&(n - 1 - j % n)))
                    || (i == 6 && j / n == 1 && SPILL.mouth(1, n).contains(&(j % n))));
            let b = m.part(if flowing { WATER[3] } else { colour });
            face(b, &[last[j], ring[j], ring[k]], Vec3::Y);
            if band > 0 {
                face(b, &[last[j], ring[k], last[k]], Vec3::Y);
            }
        }
        if edge && (i == 0 || i == 6) {
            let (reach, section) = if i == 0 { (&FEED, 0) } else { (&SPILL, 7) };
            let open = reach.mouth(1, n);
            let lip: Vec<_> = (open.start..=open.end)
                .map(|j| ring[if i == 0 { 4 * n - j } else { n + j }])
                .collect();
            let [x, left, right, _] = SECTIONS[section];
            reach.connect(
                m,
                &lip,
                [x, left.midpoint(right), (right - left) * 0.25, h],
                &WATER,
                MOSS,
                |p| p.with_y(-0.4),
            );
        }
        last = ring;
    }
}

fn banks(m: &mut Model, i: usize, n: usize) {
    let h = SECTIONS[i][3] + 0.12;
    let next = SECTIONS[i + 1][3];
    for j in 0..n {
        let u = j as f32 * 2. / n as f32 - 1.;
        let v = (j + 1) as f32 * 2. / n as f32 - 1.;
        // Broken ribbons of white water, separated by moss-covered rock.
        let spill = ((u * 11. + i as f32).sin() + 0.5 * (u * 28.).cos()) > 0.1;
        let a = point(i + 1, u);
        let b = point(i + 1, v);
        let base = next + if next > 0. { 0.12 } else { -0.4 };
        let colour = if spill { FOAM } else { MOSS };
        if i != 6 || !SPILL.mouth(1, n).contains(&j) {
            face(
                m.part(colour),
                &[at(a, h), at(b, h), at(b, base), at(a, base)],
                Vec3::X,
            );
        }
        if i == 0 && !FEED.mouth(1, n).contains(&j) {
            let a = point(0, u);
            let b = point(0, v);
            face(
                m.part(MOSS),
                &[at(a, h), at(b, h), at(b, -0.4), at(a, -0.4)],
                Vec3::NEG_X,
            );
        }
        for side in [-1., 1.] {
            let p = surface(i, u, side);
            let q = surface(i, v, side);
            let foot = |p: Vec2| at(p + side * Vec2::Y * (6. + (p.x * 0.19).sin() * 1.4), -0.4);
            let tint = if (p.x * 0.26).sin() > 0.88 {
                LIMESTONE
            } else {
                MOSS
            };
            face(
                m.part(tint),
                &[at(p, h), at(q, h), foot(q), foot(p)],
                Vec3::Y,
            );
        }
    }
    // A strip per few metres follows the variable width at flight height.
    for j in 0..8 {
        let u = (j as f32 + 0.5) / 4. - 1.;
        let l = surface(i, u, -1.);
        let r = surface(i, u, 1.);
        let half = (SECTIONS[i + 1][0] - SECTIONS[i][0]) / 16.;
        m.collide(
            at((l + r) * 0.5, h / 2.),
            Vec3::new(half * 2., h, r.y - l.y),
        );
    }
}

pub fn pools(lod: Lod) -> Model {
    let n = match lod {
        Lod::Full => 20,
        Lod::Mid => 10,
        Lod::Far => 5,
    };
    let mut m = Model::default();
    for i in 0..7 {
        pool(&mut m, i, n);
        banks(&mut m, i, n);
        if lod == Lod::Full {
            bathers(&mut m, i);
        }
    }
    m
}

/// Visitors swim in pool `i` and sit on its banks, since a road came near.
fn bathers(m: &mut Model, i: usize) {
    let bath = Bath {
        water: Water::Swim,
        level: SECTIONS[i][3],
        deep: 1.3,
        since: Fashion::Seventies,
    };
    // Its outline, a little way in from the drawn lip.
    let outline = |inset: f32| -> Vec<Vec2> {
        [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]]
            .into_iter()
            .zip([[1., 0.], [0., 1.], [-1., 0.], [0., -1.]])
            .flat_map(|(from, way)| {
                (0..12).map(move |k| {
                    let t = k as f32 / 6.;
                    let [u, v] = [0, 1].map(|n: usize| inset * (from[n] + t * way[n]));
                    surface(i, u, v)
                })
            })
            .collect()
    };
    bath.mill_in(&mut m.bathers, &outline(0.95), 2.);
    bath.perch(&mut m.bathers, &outline(1.), 0.2, 2);
}

// The flat landmark builder splits vertices at every triangle. Give copies
// of a shared water vertex the same interpolated colour, without tinting
// the limestone, foam, or any other site's material in the shared cache.
pub fn blend_water(parts: &mut [([u8; 3], Mesh)]) {
    blend_bands(parts, &WATER);
}

pub(super) fn blend_bands(parts: &mut [([u8; 3], Mesh)], bands_rgb: &[[u8; 3]]) {
    use bevy_mesh::VertexAttributeValues;
    use std::collections::HashMap;
    let key = |p: &[f32; 3]| p.map(f32::to_bits);
    let mut bands = HashMap::<_, (usize, usize)>::new();
    for (c, m) in parts.iter() {
        let Some(i) = bands_rgb.iter().position(|v| v == c) else {
            continue;
        };
        if let Some(VertexAttributeValues::Float32x3(points)) =
            m.attribute(Mesh::ATTRIBUTE_POSITION)
        {
            for p in points {
                let span = bands.entry(key(p)).or_insert((i, i));
                span.0 = span.0.min(i);
                span.1 = span.1.max(i);
            }
        }
    }
    let linear = |[r, g, b]: [u8; 3]| {
        let c = Color::srgb_u8(r, g, b).to_linear();
        Vec3::new(c.red, c.green, c.blue)
    };
    for (c, m) in parts {
        if !bands_rgb.contains(c) {
            continue;
        }
        let Some(VertexAttributeValues::Float32x3(points)) = m.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            continue;
        };
        let base = linear(*c);
        let colours: Vec<[f32; 4]> = points
            .iter()
            .map(|p| {
                let (a, b) = bands[&key(p)];
                let tint = linear(bands_rgb[a]).lerp(linear(bands_rgb[b]), 0.5);
                (tint / base).extend(1.).to_array()
            })
            .collect();
        m.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn semuc_champey_keeps_seven_descending_turquoise_pools() {
        for lod in [Lod::Full, Lod::Mid, Lod::Far] {
            let m = crate::models::compact(pools(lod)).unwrap();
            let mut colours = m.meshes();
            FEED.assert_connected(&colours, &WATER, SECTIONS[0][3], true);
            SPILL.assert_connected(&colours, &WATER, SECTIONS[6][3], false);
            blend_water(&mut colours);
            for (c, mesh) in &colours {
                assert_eq!(
                    mesh.contains_attribute(Mesh::ATTRIBUTE_COLOR),
                    WATER.contains(c)
                );
            }
            for c in WATER.iter().chain([&LIMESTONE, &FOAM]) {
                assert!(colours.iter().any(|(t, _)| t == c));
            }
            let mut prev = f32::INFINITY;
            for [_, _, _, h] in SECTIONS[..7].iter().copied() {
                assert!(h < prev && h > 1.);
                assert!(m.triangles().any(|t| t.iter().all(|v| v.y == h)));
                prev = h;
            }
            assert!(
                m.triangles()
                    .flatten()
                    .all(|v| v.x.abs() < 184. && v.z.abs() < 56.)
            );
        }
    }

    #[test]
    fn visitors_swim_in_the_pools_and_not_in_the_river() {
        let all = pools(Lod::Full).bathers;
        assert!((12..60).contains(&all.len()), "{} bathers", all.len());
        for one in &all {
            let pool = (0..7).find(|&i| {
                let ring: Vec<Vec2> = (0..80)
                    .map(|j| {
                        let t = 2. * (j % 20) as f32 / 20. - 1.;
                        let [u, v] = [[t, -1.], [1., t], [-t, 1.], [-1., -t]][j / 20];
                        surface(i, u, v)
                    })
                    .collect();
                let ahead = Quat::from_rotation_y(one.yaw) * Vec3::X * 0.5;
                super::super::parts::within(&ring, (one.at + ahead).xz())
            });
            let pool = pool.unwrap_or_else(|| panic!("{one:?} is ashore"));
            assert_eq!(one.at.y, SECTIONS[pool][3], "{one:?}");
        }
        assert!(pools(Lod::Mid).bathers.is_empty());
    }
}
