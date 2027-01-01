//! Awnings over the doors of tall buildings, just over the heads of the people in the street
//! (Tony, 2026-12-27): canvas ones on brass posts that reach across the pavement, or flat
//! marquees of metal and glass hung from the wall.

use std::collections::HashMap;

use bevy_math::{DVec2, Quat, Vec3};
use timefly_core::deep_time::YearCe;
use timefly_core::geo::GeoDir;
use timefly_geom::Builder;
use timefly_wording::street_signs::has_canvas_canopies;

use super::dice;
use super::walls::{Outline, Wall};
use crate::street_detail::Piece;
use crate::street_kit::{Ground, turn, yaw};

/// The least height (m) of a building with one: some seven floors.
const TALL_M: f32 = 22.0;
/// The first year with them: steel frames and lifts made buildings tall enough.
pub const CANOPIES_FROM_CE: YearCe = YearCe(1890.0);
/// The narrowest wall (m) with a door under one.
const WALL_M: f64 = 7.0;
/// The least room (m) between the wall and the carriageway, and how much of it stays free.
const PAVEMENT_M: f64 = 1.9;
const KERB_CLEAR_M: f64 = 0.7;

const SALT: u64 = 0x0CA0_0001;

const CANVAS: [[u8; 3]; 5] = [
    [28, 74, 54],
    [112, 28, 38],
    [28, 44, 86],
    [40, 40, 44],
    [146, 58, 34],
];
const TRIM: [u8; 3] = [236, 232, 222];
const BRASS: [u8; 3] = [196, 162, 76];
const METAL: [u8; 3] = [52, 54, 58];
const LIT: [u8; 3] = [250, 238, 204];
const DOOR: [u8; 3] = [70, 86, 92];
const FRAME: [u8; 3] = [44, 46, 50];

/// What an awning is made of.
#[derive(Copy, Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Make {
    /// Canvas over a frame, in one of [`CANVAS`]'s colours.
    Canvas(u8),
    /// A flat roof of metal with lights along its edge.
    Marquee,
}

impl Make {
    pub fn all() -> impl Iterator<Item = Self> {
        (0..CANVAS.len() as u8)
            .map(Self::Canvas)
            .chain([Self::Marquee])
    }
}

/// An awning over the door at `at`, on the wall that faces `facing` (yaw).
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Canopy {
    pub at: Vec3,
    pub facing: f32,
    pub width: f32,
    pub depth: f32,
    pub make: Make,
}

impl Canopy {
    /// How far (m) on either side of its middle a wall is taken up by it and its door.
    pub fn half_m(&self) -> f32 {
        self.width * 0.5 + 0.2
    }
}

/// The awning of the building `outline`, if it is tall and has a wall on a street: `pavement`
/// gives the room (m) in front of a wall.
pub fn over_door(
    outline: &Outline,
    ground: &impl Ground,
    pavement: &dyn Fn(&Wall) -> Option<f64>,
    geo: &dyn Fn(DVec2) -> GeoDir,
    year: YearCe,
) -> Option<Canopy> {
    if outline.height < TALL_M || year < CANOPIES_FROM_CE {
        return None;
    }
    let len = |w: &Wall| w.a.distance(w.b);
    let (wall, room) = outline
        .walls()
        .filter(|w| len(w) >= WALL_M)
        .filter_map(|w| pavement(&w).map(|room| (w, room)))
        .filter(|&(_, room)| room >= PAVEMENT_M)
        .max_by(|a, b| len(&a.0).total_cmp(&len(&b.0)))?;
    let middle = (wall.a + wall.b) * 0.5;
    let pick = dice(middle, SALT);
    let canvas = if has_canvas_canopies(geo(middle), year) {
        6
    } else {
        2
    };
    let free = room - KERB_CLEAR_M;
    let make = if pick % 10 < canvas {
        Make::Canvas((pick >> 8) as u8 % CANVAS.len() as u8)
    } else {
        Make::Marquee
    };
    let (width, depth) = match make {
        Make::Canvas(_) => (2.5, free.min(5.0)),
        Make::Marquee => ((len(&wall) * 0.3).clamp(3.6, 7.0), free.min(2.6)),
    };
    let y = wall.base_y.max(ground.ground(middle + wall.out * 0.2));
    Some(Canopy {
        at: Vec3::new(middle.x as f32, y, middle.y as f32),
        facing: yaw(wall.out),
        width: width as f32,
        depth: depth as f32,
        make,
    })
}

/// Takes the shopfronts out of `pieces` that stand where a door under one of `canopies` is.
pub fn clear_doors(pieces: &mut Vec<Piece>, canopies: &[Canopy]) {
    if canopies.is_empty() {
        return;
    }
    let across = |c: &Canopy, at: Vec3, facing: f32, half: f32| {
        let d = turn(c.facing).inverse() * (at - c.at);
        (facing - c.facing).cos() > 0.95 && d.x.abs() < 1.0 && d.z.abs() < half + c.half_m()
    };
    // Few buildings are tall, but a tile has thousands of shops: file the doors by 64 m squares.
    let square = |p: Vec3, dx: i32, dz: i32| {
        (
            (p.x / 64.0).floor() as i32 + dx,
            (p.z / 64.0).floor() as i32 + dz,
        )
    };
    let mut near: timefly_core::cell_map::CellMap<(i32, i32), Vec<&Canopy>> = Default::default();
    for c in canopies {
        for (dx, dz) in (-1..=1).flat_map(|x| (-1..=1).map(move |z| (x, z))) {
            near.entry(square(c.at, dx, dz)).or_default().push(c);
        }
    }
    pieces.retain(|piece| {
        let Piece::Shopfront {
            at, facing, width, ..
        } = piece
        else {
            return true;
        };
        let doors = near.get(&square(*at, 0, 0));
        !doors.is_some_and(|d| d.iter().any(|c| across(c, *at, *facing, width * 0.5)))
    });
}

/// An awning, what holds it up, and the door under it.
pub(crate) fn canopy_model(out: &mut HashMap<[u8; 3], Builder>, c: &Canopy, o: Vec3) {
    let rot = turn(c.facing);
    let at = c.at - o;
    let mut part = |colour: [u8; 3], middle: [f32; 3], size: [f32; 3], turned: Quat| {
        let b = out.entry(colour).or_default();
        b.cuboid(at + rot * Vec3::from(middle), size.into(), rot * turned);
    };
    let flat = Quat::IDENTITY;
    // A double door of glass in a dark frame, a little out of the wall.
    let door = (c.width - 0.5).min(3.2);
    part(FRAME, [0.05, 1.34, 0.0], [0.12, 2.68, door + 0.24], flat);
    for side in [-1.0, 1.0] {
        let leaf = door * 0.5 - 0.06;
        part(
            DOOR,
            [0.11, 1.26, side * door * 0.25],
            [0.06, 2.4, leaf],
            flat,
        );
        part(BRASS, [0.16, 1.1, side * 0.14], [0.05, 0.5, 0.05], flat);
    }
    match c.make {
        Make::Canvas(colour) => {
            let canvas = CANVAS[usize::from(colour) % CANVAS.len()];
            let (half, depth, eaves) = (c.width * 0.5, c.depth, 2.65);
            // A ridge down the middle, a slope to either side and a hanging edge.
            let ridge = 0.62_f32;
            let slope = ridge.atan2(half);
            let run = ridge.hypot(half) + 0.04;
            for side in [-1.0, 1.0] {
                let tilt = Quat::from_rotation_x(slope * side);
                let middle = [depth * 0.5, eaves + ridge * 0.5, side * half * 0.5];
                part(canvas, middle, [depth, 0.05, run], tilt);
                let hem = [depth * 0.5, eaves - 0.13, side * half];
                part(canvas, hem, [depth, 0.3, 0.05], flat);
                let line = [depth * 0.5, eaves - 0.26, side * half];
                part(TRIM, line, [depth, 0.05, 0.06], flat);
                let post = [depth - 0.12, eaves * 0.5 - 0.1, side * (half - 0.08)];
                part(BRASS, post, [0.07, eaves + 0.1, 0.07], flat);
            }
            part(
                canvas,
                [depth, eaves - 0.13, 0.0],
                [0.05, 0.3, c.width],
                flat,
            );
            part(
                TRIM,
                [depth, eaves - 0.26, 0.0],
                [0.06, 0.05, c.width],
                flat,
            );
            // The gable over the kerb, seen from both sides.
            let gable = [[eaves, -half], [eaves, half], [eaves + ridge, 0.0]]
                .map(|[y, z]| at + rot * Vec3::new(depth, y, z));
            out.entry(canvas)
                .or_default()
                .add(&gable, &[[0, 1, 2], [0, 2, 1]]);
        }
        Make::Marquee => {
            let (depth, up) = (c.depth, 3.35);
            part(METAL, [depth * 0.5, up, 0.0], [depth, 0.24, c.width], flat);
            // Lights round the edge and in the ceiling.
            part(
                LIT,
                [depth + 0.01, up, 0.0],
                [0.04, 0.09, c.width - 0.2],
                flat,
            );
            let ceiling = [depth * 0.5, up - 0.125, 0.0];
            part(LIT, ceiling, [depth * 0.6, 0.02, c.width * 0.8], flat);
            for side in [-1.0, 1.0] {
                let z = side * c.width * 0.38;
                let rod = 1.1_f32.atan2(depth * 0.8);
                let long = 1.1_f32.hypot(depth * 0.8);
                let tilt = Quat::from_rotation_z(-rod);
                part(METAL, [depth * 0.4, up + 0.62, z], [long, 0.04, 0.04], tilt);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::geo::latlon_to_geo;
    use timefly_core::settlement::city::sign_language::SignLanguage;
    use timefly_wording::shopfronts::{PharmacyEmblem, ShopEra};

    struct Flat;
    impl Ground for Flat {
        fn ground(&self, _: DVec2) -> f32 {
            0.0
        }
    }

    const RING: [[f64; 2]; 4] = [[0.0, 0.0], [30.0, 0.0], [30.0, 12.0], [0.0, 12.0]];

    fn canopy(height: f32, year: f64, room: f64) -> Option<Canopy> {
        let ring = RING.map(DVec2::from);
        let outline = Outline {
            ring: &ring,
            base_y: 0.0,
            height,
        };
        // Streets along the long side to the south and the short one to the east.
        let pavement = |w: &Wall| (w.out.y > 0.9 || w.out.x > 0.9).then_some(room);
        let geo = |_| latlon_to_geo(40.75, -73.98);
        over_door(&outline, &Flat, &pavement, &geo, YearCe(year))
    }

    #[test]
    fn tall_buildings_have_one_over_the_middle_of_their_longest_street_wall() {
        let c = canopy(40.0, 2026.0, 4.0).expect("an awning");
        assert_eq!(c.at, Vec3::new(15.0, 0.0, 12.0));
        assert!((turn(c.facing) * Vec3::X).z > 0.99);
        assert!(f64::from(c.depth) < 4.0 && c.depth > 1.0);
        assert!(canopy(12.0, 2026.0, 4.0).is_none(), "a low house");
        assert!(canopy(40.0, 1857.0, 4.0).is_none(), "too early");
        assert!(canopy(40.0, 2026.0, 1.0).is_none(), "no pavement");
    }

    #[test]
    fn an_awning_hangs_over_heads_and_stays_over_the_pavement() {
        for make in [Make::Canvas(1), Make::Marquee] {
            let c = Canopy {
                at: Vec3::ZERO,
                facing: 0.0,
                width: 4.0,
                depth: 3.0,
                make,
            };
            let mut out = HashMap::new();
            canopy_model(&mut out, &c, Vec3::ZERO);
            let points: Vec<Vec3> = out.values().flat_map(|b| b.positions().to_vec()).collect();
            assert!(
                points
                    .iter()
                    .all(|p| p.x < 3.2 && p.y < 5.0 && p.z.abs() < 2.2)
            );
            // Past the door, only the posts at the sides come lower than a tall person.
            let low = points.iter().filter(|p| p.x > 0.3 && p.y < 2.3);
            assert!(low.clone().all(|p| p.z.abs() > 1.7), "{make:?}");
            assert_eq!(low.count() > 0, make != Make::Marquee);
        }
    }

    #[test]
    fn a_door_takes_the_place_of_the_shop_there_alone() {
        let c = canopy(40.0, 2026.0, 4.0).expect("an awning");
        let shop = |x: f32, z: f32, facing: f32| Piece::Shopfront {
            at: Vec3::new(x, 0.0, z),
            facing,
            width: 5.0,
            height: 3.4,
            shop_id: 0,
            lang: Some(SignLanguage::English),
            era: ShopEra::Modern,
            emblem: PharmacyEmblem::GreenCross,
            wire_to: None,
            patio: false,
        };
        let mut pieces = vec![
            shop(15.0, 12.0, c.facing),
            shop(2.0, 12.0, c.facing),
            shop(15.0, 30.0, c.facing + std::f32::consts::PI),
        ];
        let kept = pieces[1..].to_vec();
        clear_doors(&mut pieces, &[c]);
        assert_eq!(pieces, kept);
    }
}
