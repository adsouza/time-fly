//! The sheep that graze a solar farm: flocks between the rows of panels, some of them resting in
//! the shade. They keep the grass short, so many farms let a shepherd's in.
use crate::prelude::*;
use crate::solar::{Fields, Stand};
use timefly_core::region::biome::BiomeClass;
use timefly_core::settlement::solar::{Kind, Rows, in_road};
use timefly_texgen::{hash3, unit};

/// A flock's part of a farm is a square of this side (m).
pub const SIDE_M: f64 = 192.0;
/// Sheep graze this share of the country, by squares of [`COUNTRY`] such squares, and there stand
/// on this share of them: a farm's flock goes round it.
const GRAZED: f32 = 0.55;
const COUNTRY: i64 = 24;
const STOCKED: f32 = 0.2;
/// The fewest and the most in a flock, and how far they stray from its middle along the rows and
/// across them (m).
const COUNT: [u32; 2] = [14, 34];
const STRAY_M: f64 = 30.0;
const ACROSS_M: f64 = 11.0;
/// This share of them rests in the shade.
const RESTING: f32 = 0.4;
/// How far apart they stand (m), and how high a sheep is with its wool.
const APART_M: f64 = 1.35;
const TALL_M: f32 = 1.1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Doing {
    Grazing,
    Standing,
    /// Lying down.
    Lying,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sheep {
    /// The rows that it is among.
    pub rows: Rows,
    pub at: DVec2,
    /// Which way its head is (radians about +Y, from +X).
    pub yaw: f32,
    pub doing: Doing,
    pub seed: u32,
    /// The breed of its flock: 0 or 1.
    pub breed: u32,
}

/// Whether grass enough for sheep grows between the panels of `biome`.
pub fn grassy(biome: BiomeClass) -> bool {
    !matches!(
        biome,
        BiomeClass::HotDesert | BiomeClass::ColdDesert | BiomeClass::IceCap
    )
}

/// The flock on the square `[i, j]` of [`SIDE_M`] in the region about `place` (its latitude and
/// longitude), if one is there, with the sun toward `sun`.
pub fn flock(
    fields: &Fields,
    [i, j]: [i64; 2],
    place @ (lat, _): (f64, f64),
    sun: Vec3,
) -> Vec<Sheep> {
    let region = {
        let [a, b] = [place.0, place.1].map(|d| (d * 1e4).round() as i64 as u32);
        hash3(a, b, 0x1a4d)
    };
    let roll = |a: i64, b: i64, salt: u32| hash3(a as u32, b as u32, salt ^ region);
    let country = [i, j].map(|k| k.div_euclid(COUNTRY));
    let seed = roll(i, j, 0x5ee9);
    if fields.is_empty()
        || unit(roll(country[0], country[1], 0x9a55)) > GRAZED
        || unit(seed) > STOCKED
    {
        return Vec::new();
    }
    let draw = |k: u32| f64::from(unit(hash3(seed, k, 0x77)));
    let corner = DVec2::new(i as f64, j as f64) * SIDE_M;
    // Room for all of it on the square.
    let room = SIDE_M - 2. * STRAY_M;
    let middle = corner + STRAY_M + DVec2::new(draw(0), draw(1)) * room;
    let Some(rows) = fields.at(middle).filter(|rows| grazed(*rows)) else {
        return Vec::new();
    };
    let count = COUNT[0] + (draw(2) * f64::from(COUNT[1] - COUNT[0])) as u32;
    // Which way most of them go.
    let ahead = if draw(3) < 0.5 {
        0.
    } else {
        std::f64::consts::PI
    };
    let along = DVec2::from_angle(f64::from(rows.axis_deg).to_radians());
    let mut out: Vec<Sheep> = Vec::new();
    for k in 0..6 * count {
        if out.len() == count as usize {
            break;
        }
        let draw = |salt: u32| draw(16 + 8 * k + salt);
        // Thinner toward the edge.
        let off = DVec2::from_angle(std::f64::consts::TAU * draw(0)) * draw(1);
        let off = along * off.x * STRAY_M + along.perp() * off.y * ACROSS_M;
        let resting = draw(2) < f64::from(RESTING);
        let Some(at) = beside_row((rows, lat, sun), middle + off, resting, draw(3)) else {
            continue;
        };
        let clear = out.iter().all(|s| s.at.distance(at) > APART_M);
        if !clear || fields.at(at) != Some(rows) {
            continue;
        }
        // Along the rows, more or less.
        let turn = ahead + 0.7 * (draw(4) - 0.5) + if draw(5) < 0.2 { 3. } else { 0. };
        let doing = match (resting, draw(6) < 0.6) {
            (true, true) => Doing::Lying,
            (true, false) => Doing::Standing,
            (false, _) if draw(6) < 0.85 => Doing::Grazing,
            _ => Doing::Standing,
        };
        out.push(Sheep {
            rows,
            at,
            yaw: (turn - f64::from(rows.axis_deg).to_radians()) as f32,
            doing,
            seed: hash3(seed, k, 0x5e),
            breed: seed >> 7 & 1,
        });
    }
    out
}

fn grazed(rows: Rows) -> bool {
    matches!(rows.kind, Kind::Fixed | Kind::Tracked)
}

/// The place nearest `p` that is under the high edge of its row (`shade`), or in the gap beyond
/// that edge, `share` of the way over it.
fn beside_row(
    (rows, lat, sun): (Rows, f64, Vec3),
    p: DVec2,
    shade: bool,
    share: f64,
) -> Option<DVec2> {
    let along = DVec2::from_angle(f64::from(rows.axis_deg).to_radians());
    let across = along.perp();
    if in_road(p.dot(along)) {
        return None;
    }
    let stand = Stand::new(rows, p, lat, sun);
    let (half, up) = stand.face();
    let (half, up) = (f64::from(half * stand.lean.cos()), up);
    let high = -f64::from(stand.lean.signum());
    let row = (p.dot(across) / rows.pitch_m()).floor() as i64;
    let middle = rows.middle_m(row);
    let from = if shade {
        // Where a sheep has head room, and is clear of the posts.
        let least = f64::from((TALL_M - up) / stand.lean.abs().tan().max(1e-3)).max(0.35);
        let most = half - 0.1;
        (least < most).then_some(least + (most - least) * share)?
    } else {
        let [near, far] = [half + 0.35, rows.pitch_m() - half - 0.5];
        if near < far {
            near + (far - near) * share
        } else {
            (near + far) / 2.
        }
    };
    Some(along * p.dot(along) + across * (middle + high * from))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solar::Square;
    use timefly_core::region::land_cover::{Cover, Survey};

    const LAT: f64 = 40.0;
    const SUN: Vec3 = Vec3::new(-0.72, 0.42, 0.52);

    fn farm(kind: Kind) -> Survey {
        let code = Cover::Solar as u32 | Rows::at(kind, 25, LAT).code();
        let far = 90_000.0;
        Survey::from_rows(vec![[-far, -far, far, -far], [0., far, code as f32, -2.]])
    }

    fn square([i, j]: [i64; 2]) -> Square {
        Square {
            middle: (DVec2::new(i as f64, j as f64) + 0.5) * SIDE_M,
            side: SIDE_M,
        }
    }

    fn flocks(kind: Kind) -> Vec<([i64; 2], Vec<Sheep>)> {
        let survey = farm(kind);
        let all = (-60..60).flat_map(|i| (-60..60).map(move |j| [i, j]));
        all.map(|id| {
            (
                id,
                flock(&Fields::new(&survey, square(id)), id, (LAT, -110.0), SUN),
            )
        })
        .filter(|(_, sheep)| !sheep.is_empty())
        .collect()
    }

    #[test]
    fn some_squares_of_panels_have_a_flock() {
        for kind in [Kind::Fixed, Kind::Tracked] {
            let all = flocks(kind);
            let share = all.len() as f32 / 14_400.;
            assert!((0.04..0.2).contains(&share), "{kind:?}: {share}");
            for (id, sheep) in &all {
                assert!(sheep.len() >= 8 && sheep.len() < COUNT[1] as usize);
                let square = square(*id);
                for (k, s) in sheep.iter().enumerate() {
                    let off = (s.at - square.middle).abs().max_element();
                    assert!(off <= SIDE_M / 2. + 4., "{s:?}");
                    let others = sheep[..k].iter();
                    assert!(others.clone().all(|o| o.at.distance(s.at) > APART_M));
                }
            }
            let lying = |s: &&Sheep| s.doing == Doing::Lying;
            let count = all.iter().flat_map(|(_, s)| s);
            let (lie, every) = (count.clone().filter(lying).count(), count.count());
            assert!((0.1..0.4).contains(&(lie as f32 / every as f32)));
        }
        assert_eq!(flocks(Kind::Mirrors), []);
        assert_eq!(flocks(Kind::Troughs), []);
    }

    /// None stands where a panel is lower than it is.
    #[test]
    fn they_have_head_room() {
        for lat in [-35.0, 15.0, 30.0, 55.0] {
            for kind in [Kind::Fixed, Kind::Tracked] {
                for axis in [0, 25, 90, 155] {
                    let rows = Rows::at(kind, axis, lat);
                    let stand = Stand::new(rows, DVec2::ZERO, lat, SUN);
                    let (half, up) = stand.face();
                    let across = DVec2::from_angle(f64::from(axis).to_radians()).perp();
                    for k in 0..400 {
                        let p = DVec2::new(0.37 * f64::from(k) - 70., 0.71 * f64::from(k) - 9.);
                        let share = f64::from(k % 10) / 10.;
                        let Some(at) = beside_row((rows, lat, SUN), p, k % 2 == 0, share) else {
                            continue;
                        };
                        assert!(at.distance(p) < 1.5 * rows.pitch_m());
                        let row = (at.dot(across) / rows.pitch_m()).floor() as i64;
                        for row in row - 1..=row + 1 {
                            let z = (at.dot(across) - rows.middle_m(row)) as f32;
                            if z.abs() < half * stand.lean.cos() {
                                let face = up - z * stand.lean.tan();
                                assert!(face > TALL_M - 0.01, "{rows:?} {lat}: {face} at {z}");
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn deserts_have_no_grass_for_them() {
        assert!(!grassy(BiomeClass::HotDesert));
        assert!(grassy(BiomeClass::Steppe));
    }
}
