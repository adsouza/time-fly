//! Semuc Champey. The water above the limestone bridge belongs to the pools,
//! so the Cahabón and other rivers keep their usual colours.
use super::models::{Lod, Model};
use super::parts::face;
use bevy::prelude::*;

// Approximate cross sections along the SW–NE axis. Metres along, left and
// right banks, crest above the seat. Adjacent pools share their curved lip.
const SECTIONS: [[f32; 4]; 8] = [
    [-118., -30., -16., 10.8],
    [-86., -26., -11., 9.9],
    [-52., -21., -3., 8.6],
    [-25., -23., 8., 7.9],
    [12., -22., 22., 6.3],
    [47., -29., 38., 4.5],
    [86., -21., 18., 3.6],
    [120., -17., 6., 0.],
];
const LIMESTONE: [u8; 3] = [212, 188, 128];
const MOSS: [u8; 3] = [125, 141, 69];
const FOAM: [u8; 3] = [218, 241, 221];
// Deep spring water, jade, submerged limestone shelves and the wet margin.
const WATER: [[u8; 3]; 7] = [
    [14, 99, 96],
    [16, 131, 121],
    [29, 158, 142],
    [58, 181, 161],
    [100, 198, 173],
    [147, 206, 166],
    [184, 211, 159],
];

fn point(i: usize, t: f32) -> Vec2 {
    let [x, left, right, _] = SECTIONS[i];
    let a = i as f32 * 2.31;
    let bow = (1. - t * t) * (3.3 * (a + t * 3.).sin() + 1.6 * (a - t * 6.).cos());
    Vec2::new(x + bow, left + (right - left) * (t + 1.) * 0.5)
}

fn surface(i: usize, u: f32, v: f32) -> Vec2 {
    let t = (u + 1.) * 0.5;
    let p = point(i, v).lerp(point(i + 1, v), t);
    let bend = (1. - u * u) * (1.55 * (p.x * 0.36).sin() + 1.2 * (p.x * 0.71 + v).cos());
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
        let b = m.part(colour);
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
                    r + r * (1. - r) * (0.33 * (phase * 3.).sin() + 0.24 * (phase * 5. + r).cos());
                let p = surface(i, u * s, v * s + offset * (1. - s));
                at(p, if edge { h + 0.12 } else { h })
            })
            .collect();
        for j in 0..ring.len() {
            let k = (j + 1) % ring.len();
            face(b, &[last[j], ring[j], ring[k]], Vec3::Y);
            if band > 0 {
                face(b, &[last[j], ring[k], last[k]], Vec3::Y);
            }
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
        face(
            m.part(colour),
            &[at(a, h), at(b, h), at(b, base), at(a, base)],
            Vec3::X,
        );
        if i == 0 {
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
            let foot = |p: Vec2| at(p + side * Vec2::Y * (7. + (p.x * 0.7).sin() * 2.), -0.4);
            let tint = if (p.x * 0.74).sin() > 0.6 {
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

pub(super) fn pools(lod: Lod) -> Model {
    let n = match lod {
        Lod::Full => 20,
        Lod::Mid => 10,
        Lod::Far => 5,
    };
    let mut m = Model::default();
    for i in 0..7 {
        pool(&mut m, i, n);
        banks(&mut m, i, n);
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn semuc_champey_keeps_seven_descending_turquoise_pools() {
        for lod in [Lod::Full, Lod::Mid, Lod::Far] {
            let m = super::super::models::build("semuc_champey", &Default::default(), lod).unwrap();
            let colours = m.meshes();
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
                    .all(|v| v.x.abs() < 135. && v.z.abs() < 56.)
            );
        }
    }
}
