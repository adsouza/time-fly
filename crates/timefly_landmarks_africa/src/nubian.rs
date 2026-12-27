//! Steep sandstone funerary pyramids with offering chapels on their east faces.
//! The northern cemetery's mapped bases are distributed with the ODbL assets.
use super::models::{Lod, Model, jitter};
use super::parts::{battered, solid};
use crate::prelude::*;
use serde::Deserialize;
use timefly_core::landmarks::params::sites::NubianCemetery;

/// Local north, east, base width, surviving height fraction, and the bearing
/// of the near-north base edge. Schematic southern and western rows omit the bearing.
#[derive(Deserialize)]
struct Tomb(f32, f32, f32, f32, #[serde(default)] f32);
const SANDSTONE: [u8; 3] = [174, 115, 69];

pub fn cemetery(st: &NubianCemetery, lod: Lod) -> Option<Model> {
    let phase = st.phase.as_str();
    let group = st.cemetery.as_str();
    let tombs: Vec<Tomb> = match group {
        "north" => serde_json::from_str(include_str!(
            "../../timefly/assets/landmarks/meroe-north.json"
        ))
        .ok()?,
        "south" | "west" => st
            .tombs_m
            .as_ref()?
            .iter()
            .map(|&[a, b, c, d]| Tomb(a, b, c, d, 0.0))
            .collect(),
        _ => return None,
    };
    let mut m = Model::default();
    for (index, Tomb(x, z, side, ruin, yaw)) in tombs.into_iter().enumerate() {
        if phase == "early" && index >= 7 {
            continue;
        }
        let share = match phase {
            "early" | "built" => 1.,
            "weathered" => ruin.max(if group == "north" && index == 0 {
                0.9
            } else {
                0.12
            }),
            "damaged" => ruin,
            "restored" if group == "north" && (0.44..0.69).contains(&ruin) => 0.97,
            "restored" => ruin,
            _ => return None,
        };
        let centre = Vec2::new(x, z);
        let mut tomb = Model::default();
        let height = side * 1.1;
        // A lost crown lowers the top but leaves the original inclination intact.
        let courses = if lod == Lod::Full {
            (height * share / 1.1).ceil() as usize
        } else {
            1
        };
        for course in 0..courses {
            let a = share * course as f32 / courses as f32;
            let b = share * (course + 1) as f32 / courses as f32;
            let width = |f: f32| Vec2::splat(side * (1. - 0.96 * f));
            let colour = jitter(
                SANDSTONE,
                index as u32 + course as u32,
                if lod == Lod::Full { 7 } else { 3 },
            );
            battered(
                &mut tomb,
                colour,
                centre,
                (height * a, width(a)),
                (height * b, width(b)),
            );
        }
        let chapel = Vec3::new(side * 0.40, (side * 0.24).min(3.4), side * 0.34);
        let east = z + (side + chapel.z) * 0.5;
        solid(
            &mut tomb,
            [196, 149, 96],
            Vec3::new(x, chapel.y / 2., east),
            chapel,
        );
        if lod != Lod::Far {
            for sign in [-1., 1.] {
                let c = Vec2::new(x + sign * chapel.x * 0.36, east + chapel.z * 0.52);
                let size = Vec2::new(chapel.x * 0.38, chapel.z * 0.3);
                battered(
                    &mut tomb,
                    [192, 136, 81],
                    c,
                    (0., size),
                    (chapel.y * 1.45, size * 0.82),
                );
            }
        }
        if yaw == 0. {
            m.extend(tomb);
        } else {
            m.extend_turned(tomb, centre, yaw.to_radians());
        }
    }
    Some(m)
}
