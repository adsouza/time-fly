//! Schematic Ancestral Pueblo great houses and Poverty Point's earthworks.
//! The dimensions and archaeological stages are described in the landmark catalog.
use std::f32::consts::PI;

use bevy::prelude::*;
use serde_json::{Map, Value};

use super::models::{Lod, Model, text};
use super::parts::{block, face, lathe, slab};

const SANDSTONE: [u8; 3] = [173, 138, 99];
const EARTH: [u8; 3] = [129, 127, 76];

fn masonry(m: &mut Model, lo: Vec3, hi: Vec3) {
    block(m.part(SANDSTONE), lo, hi);
    m.collide((lo + hi) / 2.0, hi - lo);
}

fn room(m: &mut Model, x: f32, z: f32, width: f32, height: f32, ruined: bool) {
    let lo = Vec3::new(x, -0.5, z);
    let hi = Vec3::new(x + width, height, z + width);
    if ruined {
        // Exposed room cells with a common back and side wall.
        masonry(m, lo, Vec3::new(hi.x, height, z + 0.5));
        masonry(m, lo, Vec3::new(x + 0.5, height, hi.z));
    } else {
        masonry(m, lo, hi);
    }
}

fn kiva(m: &mut Model, x: f32, z: f32, radius: f32, ruined: bool) {
    let centre = Vec2::new(x, z);
    let height = if ruined { 0.8 } else { 1.3 };
    // A roof with a central entrance when occupied, a masonry rim in the exposed plaza.
    let inner = if ruined { radius - 0.55 } else { 0.65 };
    let profile = [
        (radius, -0.4),
        (radius, height),
        (inner, height),
        (inner, -0.4),
    ];
    lathe(m.part(SANDSTONE), centre, &profile, 18, 0.0);
}

/// The arc of Chaco's great house faces a straight southern wing. Cliff Palace sits in a
/// sandstone alcove with kivas along its apron and taller rooms against its back wall.
pub(super) fn pueblo(params: &Map<String, Value>, _lod: Lod) -> Option<Model> {
    let ruined = params.get("ruined")?.as_bool()?;
    let mut m = Model::default();
    match text(params, "site")? {
        "pueblo-bonito" => {
            let early = params
                .get("early")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            for column in -10_i32..=10 {
                if early && column.abs() > 5 {
                    continue;
                }
                let x = column as f32 * 6.0;
                let back = 32.0 * (1.0 - (column as f32 / 10.0).powi(2)).sqrt();
                for row in 0..if early { 2 } else { 4 } {
                    let height = if ruined {
                        3.0 - 0.4 * row as f32
                    } else {
                        3.0 * (4 - row) as f32
                    };
                    room(&mut m, x, back - row as f32 * 6.0, 6.0, height, ruined);
                }
                if !early {
                    room(&mut m, x, -34.0, 6.0, 2.8, ruined);
                }
            }
            if !early {
                // Join both ends of the arc to the southern wing and divide the plaza.
                for x in [-60.0, 60.0] {
                    for z in [-28.0, -22.0] {
                        room(&mut m, x, z, 6.0, 2.8, ruined);
                    }
                }
                masonry(
                    &mut m,
                    Vec3::new(-0.6, -0.5, -28.0),
                    Vec3::new(0.6, 1.5, 14.0),
                );
            }
            for x in [-29.0, 15.0] {
                kiva(&mut m, x, -11.0, 7.0, ruined);
            }
        }
        "cliff-palace" => {
            // Each convex slice gives the recess a back, sloping ceiling and projecting lip.
            for i in -4_i32..=4 {
                let x = i as f32 * 10.0;
                let lip = -10.0 + 0.35 * (i * i) as f32;
                slab(
                    m.part([153, 108, 76]),
                    x - 5.0,
                    x + 5.0,
                    &[
                        Vec2::new(14.0, -0.8),
                        Vec2::new(21.0, -0.8),
                        Vec2::new(21.0, 25.0),
                        Vec2::new(14.0, 19.0),
                    ],
                );
                slab(
                    m.part([169, 125, 86]),
                    x - 5.0,
                    x + 5.0,
                    &[
                        Vec2::new(14.0, 19.0),
                        Vec2::new(21.0, 25.0),
                        Vec2::new(lip, 25.0),
                        Vec2::new(lip, 22.0),
                    ],
                );
                for row in 0..2 {
                    let height = 3.0 * (2 + ((i + 4) % 3) - row) as f32;
                    room(
                        &mut m,
                        x - 3.0,
                        6.0 - 6.0 * row as f32,
                        6.0,
                        if ruined { height * 0.65 } else { height },
                        ruined,
                    );
                }
                if i % 2 == 0 {
                    kiva(&mut m, x, -9.0, 3.6, ruined);
                }
            }
        }
        _ => return None,
    }
    Some(m)
}

/// Six ridges open toward Bayou Maçon, with radial passages and Mound A to their west.
pub(super) fn poverty_point(params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let mound = params.get("mound_a")?.as_bool()?;
    let mut m = Model::default();
    let segments = if lod == Lod::Far { 3 } else { 9 };
    for ring in 0..6 {
        let radius = 246.0 + ring as f32 * 62.0;
        for sector in 0..6 {
            let start = sector as f32 * PI / 6.0 + 0.013;
            let end = (sector + 1) as f32 * PI / 6.0 - 0.013;
            let point = |i: usize, offset: f32, y| {
                let a = start + (end - start) * i as f32 / segments as f32;
                Vec3::new(
                    (radius + offset) * a.cos(),
                    y,
                    247.0 - (radius + offset) * 0.86 * a.sin(),
                )
            };
            // Short collision boxes follow the crest and leave the radial passages open.
            for i in 0..segments {
                let start = point(i, 0.0, 0.5);
                let end = point(i + 1, 0.0, 0.5);
                let size = (end - start).abs() + Vec3::new(4.0, 2.0, 4.0);
                m.collide((start + end) / 2.0, size);
                for (a, ya, b, yb) in [
                    (-13.0, -0.5, -3.0, 1.7),
                    (-3.0, 1.7, 3.0, 1.7),
                    (3.0, 1.7, 13.0, -0.5),
                ] {
                    face(
                        m.part(EARTH),
                        &[
                            point(i, a, ya),
                            point(i + 1, a, ya),
                            point(i + 1, b, yb),
                            point(i, b, yb),
                        ],
                        Vec3::Y,
                    );
                }
            }
        }
    }
    if mound {
        let centre = Vec2::new(0.0, -355.0);
        lathe(
            m.part(EARTH),
            centre,
            &[(100.0, -0.5), (59.0, 14.0), (32.0, 22.0)],
            24,
            0.0,
        );
        m.collide(Vec3::new(0.0, 10.0, -355.0), Vec3::new(70.0, 20.0, 70.0));
    }
    Some(m)
}
