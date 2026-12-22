//! Milecastle 39 in the Castle Nick gap. The exterior follows the mapped curtain.
//! The occupied buildings and the traces inside the consolidated ruin are reconstructions.
use super::models::{Lod, Model};
use super::parts::{face, slab};
use crate::prelude::*;
use timefly_core::landmarks::lines::CASTLE_NICK;
use timefly_core::landmarks::params::phases::{Milecastle, RomanMilecastle};

const STONE: [[u8; 3]; 6] = [
    [105, 102, 88],
    [126, 123, 104],
    [146, 143, 122],
    [117, 116, 103],
    [154, 146, 124],
    [132, 128, 111],
];
const CORE: [u8; 3] = [94, 91, 77];

/// Lay a run along a surveyed edge. Using staggered courses also breaks the
/// skyline of exposed footings. Collision follows short lengths of its rubble core.
fn run(m: &mut Model, ends: [Vec2; 2], width: f32, height: f32, seed: usize, lod: Lod) {
    let [a, b] = ends;
    // Low archaeological courses project above the embedded seat of the model.
    let height = if height < 1.0 {
        height + super::EMBED_M as f32
    } else {
        height
    };
    let length = a.distance(b);
    let dir = (b - a) / length;
    let turn = Quat::from_rotation_y(-dir.y.atan2(dir.x));
    let at = |x: f32, y: f32| {
        let p = a + dir * x;
        Vec3::new(p.x, y, p.y)
    };
    let n = length.ceil() as usize;
    for i in 0..n {
        let h = height * (0.93 + 0.07 * (seed as f32 + i as f32 * 0.46).sin());
        let step = length / n as f32;
        let mid = at((i as f32 + 0.5) * step, h / 2.);
        m.part(CORE)
            .cuboid(mid, Vec3::new(step + 0.01, h, width - 0.10), turn);
        m.collide(
            mid,
            Vec3::new(
                dir.x.abs() * step + dir.y.abs() * width,
                h,
                dir.y.abs() * step + dir.x.abs() * width,
            ),
        );
    }
    let depth = match lod {
        Lod::Full => 0.31,
        Lod::Mid => 0.53,
        Lod::Far => height,
    };
    let rows = (height / depth).ceil() as usize;
    for row in 0..rows {
        let h = height / rows as f32;
        let mut x = 0.;
        let mut col = 0;
        while x < length - 0.04 {
            let mix = seed * 43 + col * 13 + row * 29 + col * row * 7;
            let span = match lod {
                Lod::Full => 0.48 + (mix % 11) as f32 * 0.042,
                Lod::Mid => 1.36,
                Lod::Far => 3.7,
            };
            let span = (if col == 0 && row % 2 == 1 {
                span * 0.5
            } else {
                span
            })
            .min(length - x);
            let visible_height = if row + 1 == rows {
                h * (0.80 + (mix % 6) as f32 * 0.047)
            } else {
                h
            };
            // The facing stones bond into the core. Only the two exposed faces
            // and the cap of the last course are visible; the beds stay inside.
            let outward = turn * Vec3::Z;
            let half_width = (width + (mix % 3) as f32 * 0.015) * 0.5;
            let low = row as f32 * h + 0.006;
            let high = row as f32 * h + visible_height - 0.006;
            let left = x + 0.006;
            let right = x + span - 0.006;
            let stone = m.part(STONE[mix % STONE.len()]);
            for sign in [-1., 1.] {
                let offset = outward * sign * half_width;
                face(
                    stone,
                    &[
                        at(left, low) + offset,
                        at(right, low) + offset,
                        at(right, high) + offset,
                        at(left, high) + offset,
                    ],
                    outward * sign,
                );
            }
            if row + 1 == rows {
                let across = (width / 0.53).ceil() as usize;
                let step = width / across as f32;
                for k in 0..across {
                    let lo = outward * (-half_width + k as f32 * step + 0.006);
                    let hi = lo + outward * (step - 0.012);
                    let tilt = ((mix + k * 5) % 7) as f32 * 0.008;
                    face(
                        m.part(STONE[(mix + k * 5) % STONE.len()]),
                        &[
                            at(left, high) + lo,
                            at(right, high + tilt) + lo,
                            at(right, high + 0.012) + hi,
                            at(left, high + tilt) + hi,
                        ],
                        Vec3::Y,
                    );
                }
            }
            col += 1;
            x += span;
        }
    }
}

fn roof(m: &mut Model, centre: Vec2, length: f32, width: f32, eaves: f32, angle: f32) {
    let mut gable = Model::default();
    let half = width / 2.;
    slab(
        gable.part([93, 83, 72]),
        centre.x - length / 2.,
        centre.x + length / 2.,
        &[
            Vec2::new(centre.y - half, eaves),
            Vec2::new(centre.y + half, eaves),
            Vec2::new(centre.y, eaves + width * 0.34),
        ],
    );
    for i in 0..6 {
        let offset = (i as f32 + 0.5) / 3. - 1.;
        let h = width * 0.34 * (1. - offset.abs());
        gable.collide(
            Vec3::new(centre.x, eaves + h / 2., centre.y + half * offset),
            Vec3::new(length, h, width / 6.),
        );
    }
    m.extend_turned(gable, centre, angle);
}

pub(super) fn build(st: &RomanMilecastle, lod: Lod) -> Option<Model> {
    let phase = st.phase;
    let p: Vec<_> = CASTLE_NICK
        .outline
        .iter()
        .copied()
        .map(Vec2::from_array)
        .collect();
    let mut m = Model::default();
    let occupied = phase < Milecastle::Abandoned;
    let modern = phase >= Milecastle::Excavated;
    let north = p[8];
    let east = (p[7] - p[9]).normalize();
    let south = Vec2::new(-east.y, east.x);
    let south_gate = p[2];
    let height = if occupied {
        4.4
    } else if phase < Milecastle::Ruined {
        2.75
    } else {
        1.30
    };
    for i in 0..p.len() {
        let j = (i + 1) % p.len();
        let mut a = p[i];
        let mut b = p[j];
        if i == 8 || i == 2 {
            a += (b - a).normalize() * 1.65;
        }
        if j == 8 || j == 2 {
            b -= (b - a).normalize() * 1.65;
        }
        // OSM records two short runs in the south doorway itself.
        if (b - a).dot(p[j] - p[i]) <= 0. {
            continue;
        }
        let wall_h = if !occupied && (i == 7 || i == 8) {
            height * 1.27
        } else {
            height
        };
        run(
            &mut m,
            [a, b],
            if i == 7 || i == 8 { 2.4 } else { 1.65 },
            wall_h,
            i,
            lod,
        );
    }
    // Gate jambs and the occupied northern gatehouse. The opening remains
    // physically passable below its arched stone head.
    let angle = east.y.atan2(east.x);
    for (gate, deep) in [(north, 2.9), (south_gate, 1.65)] {
        for sign in [-1., 1.] {
            let c = gate + east * 2.06 * sign;
            run(
                &mut m,
                [c - south * deep / 2., c + south * deep / 2.],
                0.81,
                height,
                17,
                lod,
            );
        }
    }
    if phase >= Milecastle::LateRoman {
        // The north gate was narrowed during the later occupation (HER N6561).
        run(
            &mut m,
            [
                north + east * 1.95 - south * 0.85,
                north + east * 1.95 + south * 0.85,
            ],
            1.95,
            height,
            55,
            lod,
        );
    }
    if occupied {
        let mut house = Model::default();
        let rotation = Quat::IDENTITY;
        for i in 0..12 {
            let x = (i as f32 + 0.5) / 12. * 4.4 - 2.2;
            let sill = 2.35 + (1. - (x / 2.2).powi(2)).max(0.).sqrt() * 1.20;
            let h = 5.95 - sill;
            let c = Vec3::new(north.x + x, sill + h / 2., north.y);
            let size = Vec3::new(4.4 / 12. + 0.005, h, 3.25);
            house.part(STONE[(i / 2) % 6]).cuboid(c, size, rotation);
            house.collide(c, size);
        }
        m.extend_turned(house, north, angle);
        roof(&mut m, north, 5.7, 4.25, 5.9, angle);
    }
    // Early barracks along the side walls gave way to smaller late Roman
    // buildings. Low partitions reappear in the excavated, consolidated site.
    let floor = |x: f32, z: f32| north + east * x + south * z;
    let huts: &[(f32, f32, f32, f32)] = if phase < Milecastle::LateRoman {
        &[(-5.4, 11., 3.8, 12.), (5.5, 10.7, 3.6, 10.6)]
    } else {
        &[
            (-5.5, 6.1, 3.7, 6.5),
            (-4.9, 13.9, 4.1, 6.4),
            (5.3, 9.5, 4.1, 7.3),
        ]
    };
    for (k, &(x, z, w, l)) in huts.iter().enumerate() {
        let h = if occupied {
            2.65
        } else if phase < Milecastle::Ruined {
            1.35
        } else if modern {
            0.54
        } else {
            0.34
        };
        let section = |a, b, c, d| [floor(a, b), floor(c, d)];
        let (a, b, c, d) = (x - w / 2., z - l / 2., x + w / 2., z + l / 2.);
        for ends in [
            section(a, b, c, b),
            section(c, b, c, d),
            section(c, d, a, d),
            section(a, d, a, z + 0.7),
            section(a, z - 0.7, a, b),
        ] {
            run(&mut m, ends, 0.54, h, 35 + k, lod);
        }
        if occupied {
            roof(
                &mut m,
                floor(x, z),
                l + 0.6,
                w + 0.45,
                h,
                angle + std::f32::consts::FRAC_PI_2,
            );
        } else if modern {
            let arc = [
                floor(a, z - 1.15),
                floor(a - 0.6, z - 0.86),
                floor(a - 1.05, z - 0.3),
            ];
            for v in arc.windows(2) {
                run(&mut m, [v[0], v[1]], 0.45, 0.45, 48 + k, lod);
            }
        }
    }
    m.batch_flat_parts();
    Some(m)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn castle_nick_preserves_the_surveyed_north_gateway_through_time() {
        let gate = Vec2::from_array(CASTLE_NICK.outline[8]);
        for (phase, roofed) in [
            ("garrisoned", true),
            ("late-roman", true),
            ("abandoned", false),
            ("ruined", false),
            ("excavated", false),
        ] {
            let p = serde_json::json!({"phase":phase});
            let m = build(&serde_json::from_value(p).unwrap(), Lod::Full).unwrap();
            let hits = |y| {
                m.colliders.iter().any(|c| {
                    ((Vec3::new(gate.x, y, gate.y) - c.centre).abs() - c.half).max_element() <= 0.
                })
            };
            assert!(!hits(1.3), "blocked passage when {phase}");
            assert_eq!(hits(5.4), roofed, "gatehouse when {phase}");
        }
    }
}
