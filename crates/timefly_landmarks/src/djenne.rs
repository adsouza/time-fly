//! The prayer hall of the Great Mosque of Djenné as it was built in 1907: a block of sun-dried
//! brick and mud plaster, its roof of palm wood carried by ninety piers. They are what is left of
//! nine walls running north and south, each pierced by pointed arches, so that the hall is ten
//! narrow aisles lit by small windows at their ends and vents in the roof. The floor is sand.
//!
//! In the mosque's frame: `+x` east, to the three towers and the prayer niches in them; the court
//! lies west and the town's way in is from the north, `-z`.

use crate::prelude::*;

use super::carved::{Arches, Cutting};
use super::castles::{round, taper};
use super::interiors::deco_box;
use super::models::{Lod, Model};
use super::ornament::{Faces, Panel, lining};

const OUTSIDE: [u8; 3] = [177, 126, 86];
const PLASTER: [u8; 3] = [204, 160, 118];
const SHADE: [u8; 3] = [182, 136, 98];
const CEILING: [u8; 3] = [150, 110, 80];
const SAND: [u8; 3] = [218, 192, 146];
const PALM: [u8; 3] = [92, 68, 48];
const PAINT: [u8; 3] = [236, 222, 190];
const WOOD: [u8; 3] = [110, 74, 48];
const DAYLIGHT: [u8; 3] = [250, 240, 206];

/// The hall's block and its inside, `x` and `z`; the platform's top, its floor, ceiling and roof.
const BLOCK: [Vec2; 2] = [Vec2::new(-5.0, -27.5), Vec2::new(25.0, 27.5)];
const HALL: [Vec2; 2] = [Vec2::new(-3.4, -25.2), Vec2::new(22.4, 25.2)];
const FLOOR_M: f32 = 2.62;
const CEILING_M: f32 = 10.4;
const ROOF_M: f32 = 12.6;
/// The nine walls and how thick they are, the piers left of each and how long those are.
const WALLS: usize = 9;
const WALL_M: f32 = 1.05;
const PIERS: usize = 10;
const PIER_M: f32 = 1.75;
/// Where the arches spring.
const SPRING_M: f32 = 5.8;
const ARCHES: Arches = Arches {
    wall: PLASTER,
    under: SHADE,
    point: 0.8,
    segs: 6,
};
/// The bays (from the north) with doors to the court, and the aisle (from the west) with the
/// town's door; half their width and their height.
const COURT_DOORS: [usize; 3] = [2, 5, 8];
const TOWN_DOOR: usize = 4;
const DOOR_M: [f32; 2] = [0.75, 3.2];

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// Aisle `i` from the west: the span between its walls.
fn aisle(i: usize) -> [f32; 2] {
    let wide = (HALL[1].x - HALL[0].x - WALLS as f32 * WALL_M) / (WALLS + 1) as f32;
    let from = HALL[0].x + (wide + WALL_M) * i as f32;
    [from, from + wide]
}

/// Arch `k` from the north: the span between its piers.
fn bay(k: usize) -> [f32; 2] {
    let wide = (HALL[1].y - HALL[0].y - PIERS as f32 * PIER_M) / (PIERS + 1) as f32;
    let from = HALL[0].y + (wide + PIER_M) * k as f32;
    [from, from + wide]
}

fn mid([a, b]: [f32; 2]) -> f32 {
    0.5 * (a + b)
}

/// The niches toward Mecca, one in each tower.
const NICHES: [f32; 3] = [-19.6, 0.0, 19.6];

fn rooms() -> Vec<[Vec3; 2]> {
    let [half, tall] = DOOR_M;
    let mut out = Vec::new();
    for i in 0..=WALLS {
        let [a, b] = aisle(i);
        out.push([v(a, FLOOR_M, HALL[0].y), v(b, CEILING_M, HALL[1].y)]);
        // A window at each end, but over the town's door.
        let x = mid([a, b]);
        for (lo, hi) in [
            (BLOCK[0].y - 1.0, HALL[0].y + 0.1),
            (HALL[1].y - 0.1, BLOCK[1].y + 1.0),
        ] {
            let y = if i == TOWN_DOOR && lo < 0.0 { 7.4 } else { 5.0 };
            out.push([v(x - 0.3, y, lo), v(x + 0.3, y + 1.1, hi)]);
        }
    }
    for k in 0..=PIERS {
        let [a, b] = bay(k);
        let crown = ARCHES.crown([a, b, SPRING_M]);
        out.push([v(HALL[0].x, FLOOR_M, a), v(HALL[1].x, crown, b)]);
    }
    let x = mid(aisle(TOWN_DOOR));
    let north = BLOCK[0].y - 1.0;
    out.push([
        v(x - half, FLOOR_M, north),
        v(x + half, FLOOR_M + tall, HALL[0].y + 0.1),
    ]);
    for k in COURT_DOORS {
        let z = mid(bay(k));
        let west = BLOCK[0].x - 1.0;
        out.push([
            v(west, FLOOR_M, z - half),
            v(HALL[0].x + 0.1, FLOOR_M + tall, z + half),
        ]);
    }
    for z in NICHES {
        out.push([
            v(HALL[1].x - 0.1, FLOOR_M, z - 0.8),
            v(HALL[1].x + 1.2, 6.2, z + 0.8),
        ]);
    }
    out
}

/// The hall, near enough to enter: it stands on the platform, before the towers.
pub(super) fn prayer_hall(lod: Lod) -> Model {
    let mut m = Model::default();
    Cutting {
        lo: v(BLOCK[0].x, 2.6, BLOCK[0].y),
        hi: v(BLOCK[1].x, ROOF_M, BLOCK[1].y),
        rooms: &rooms(),
        courses: &[],
        skin: Some(OUTSIDE),
    }
    .carve(&mut m, &|_, out| match out.y {
        y if y > 0.5 => SAND,
        y if y < -0.5 => CEILING,
        _ if out.x.abs() > 0.5 => PLASTER,
        _ => SHADE,
    });
    for i in 0..WALLS {
        let across = [aisle(i)[1], aisle(i + 1)[0]];
        for k in 0..=PIERS {
            let [a, b] = bay(k);
            ARCHES.fill(&mut m, false, [a, b, SPRING_M], across);
        }
    }
    m.collide(
        v(10.0, 2.6 - 0.4, 0.0),
        v(BLOCK[1].x - BLOCK[0].x, 0.84, BLOCK[1].y - BLOCK[0].y),
    );
    buttresses(&mut m, lod);
    niches(&mut m);
    if lod == Lod::Full {
        palm_ceiling(&mut m);
        mats(&mut m);
    }
    doors_and_lamps(&mut m);
    m
}

/// Mud buttresses up the hall's sides, each ending in a cone over the roof.
fn buttresses(m: &mut Model, lod: Lod) {
    let n = if lod == Lod::Full { 8 } else { 6 };
    let mut put = |at: Vec2| {
        taper(
            m,
            OUTSIDE,
            at,
            2.6,
            ROOF_M + 0.8,
            Vec2::splat(1.1),
            Vec2::splat(0.8),
        );
        round(
            m,
            OUTSIDE,
            at,
            &[(0.42, ROOF_M + 0.8), (0.12, ROOF_M + 2.2)],
            n,
        );
    };
    for i in (0..WALLS).step_by(2) {
        let x = mid([aisle(i)[1], aisle(i + 1)[0]]);
        put(Vec2::new(x, BLOCK[0].y));
        put(Vec2::new(x, BLOCK[1].y));
    }
    for k in (0..PIERS).step_by(2) {
        put(Vec2::new(BLOCK[0].x, mid([bay(k)[1], bay(k + 1)[0]])));
    }
}

/// The painted arch round each prayer niche.
fn niches(m: &mut Model) {
    let arch = Arches {
        wall: PLASTER,
        under: SHADE,
        point: 0.8,
        segs: 8,
    };
    for z in NICHES {
        let spring = 6.2 - (arch.crown([-0.8, 0.8, 0.0]));
        let deep = [HALL[1].x, HALL[1].x + 1.2];
        arch.fill(m, false, [z - 0.8, z + 0.8, spring], deep);
        let panel = Panel::wall(v(HALL[1].x, 0.0, z), Vec3::NEG_X);
        for s in [-1.0, 1.0] {
            let (a, b) = (0.82 * s, 1.0 * s);
            let (lo, hi) = (f32::min(a, b), f32::max(a, b));
            panel.fill(m, PAINT, 0.02, Vec2::new(lo, FLOOR_M), Vec2::new(hi, 6.4));
        }
        panel.fill(m, PAINT, 0.02, Vec2::new(-1.0, 6.25), Vec2::new(1.0, 6.45));
        for k in -2..=2 {
            panel.star(
                m,
                PAINT,
                0.02,
                Vec2::new(0.4 * k as f32, 7.0),
                [0.1, 0.18],
                4,
            );
        }
    }
}

/// Palm trunks across each aisle under the ceiling, and the vents in the roof, daylight in them.
fn palm_ceiling(m: &mut Model) {
    let beams = 34;
    for i in 0..=WALLS {
        let [a, b] = aisle(i);
        for k in 0..beams {
            let z = HALL[0].y + (HALL[1].y - HALL[0].y) * (k as f32 + 0.5) / beams as f32;
            let lo = v(a, CEILING_M - 0.2, z - 0.09);
            deco_box(m, PALM, lo, v(b, CEILING_M + 0.02, z + 0.09));
        }
        for k in (i % 2..PIERS).step_by(2) {
            let at = v(
                mid([a, b]),
                CEILING_M - 0.02,
                mid([bay(k)[1], bay(k + 1)[0]]),
            );
            let panel = Panel::ceiling(at, Vec3::X);
            let disc: Vec<Vec3> = (0..10)
                .map(|t| panel.point(Vec2::from_angle(t as f32 * 0.628) * 0.22))
                .collect();
            super::parts::face(m.glass_part(DAYLIGHT), &disc, Vec3::NEG_Y);
        }
    }
}

/// Rows of woven mats on the sand.
fn mats(m: &mut Model) {
    let weave = [[176, 72, 52], [206, 170, 98], [92, 118, 92], [150, 104, 72]];
    for i in 0..=WALLS {
        let [a, b] = aisle(i);
        for k in 0..=PIERS {
            let [z0, z1] = bay(k);
            let at = |u: f32, w: f32| {
                v(
                    a + 0.2 + (b - a - 0.4) * w,
                    FLOOR_M + 0.03,
                    z0 + (z1 - z0) * u,
                )
            };
            let base = weave[(3 * i + k) % 4];
            lining(m, [6, 1], &at, Faces::Toward(v(a, 9.0, z0)), &|u, _, _| {
                if u % 2 == 0 {
                    base
                } else {
                    weave[(3 * i + k + 1) % 4]
                }
            });
        }
    }
}

fn doors_and_lamps(m: &mut Model) {
    let [half, tall] = DOOR_M;
    let head = FLOOR_M + tall;
    let x = mid(aisle(TOWN_DOOR));
    m.hang_doors(
        WOOD,
        true,
        &[[x - half, x + half, head]],
        [-26.4, 1.0],
        FLOOR_M,
    );
    let court = COURT_DOORS.map(|k| {
        let z = mid(bay(k));
        [z - half, z + half, head]
    });
    m.hang_doors(WOOD, false, &court, [-4.3, 1.0], FLOOR_M);
    for door in [m.doors[0], m.doors[2]] {
        m.light_doorway(&door);
    }
    let room = [
        v(HALL[0].x - 0.1, 2.0, HALL[0].y - 0.1),
        v(HALL[1].x + 1.3, CEILING_M + 0.1, HALL[1].y + 0.1),
    ];
    for i in [1, 4, 8] {
        for k in [1, 5, 9] {
            m.light(v(mid(aisle(i)), 6.8, mid(bay(k))), 7.5, room);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interiors::probe::{blocked, hits};

    #[test]
    fn ninety_piers_stand_between_the_aisles() {
        let m = prayer_hall(Lod::Full);
        let mut piers = 0;
        for i in 0..WALLS {
            let x = mid([aisle(i)[1], aisle(i + 1)[0]]);
            let mut within = true;
            for k in 0..=1000 {
                let z = HALL[0].y + 0.2 + (HALL[1].y - HALL[0].y - 0.4) * k as f32 / 1000.0;
                let mud = hits(&m.colliders, v(x, 4.0, z), 0.05);
                piers += usize::from(mud && !within);
                within = mud;
            }
        }
        assert_eq!(piers, WALLS * PIERS);
    }

    #[test]
    fn the_fly_crosses_the_hall_along_and_athwart_its_aisles() {
        let m = prayer_hall(Lod::Full);
        let x = mid(aisle(TOWN_DOOR));
        assert_eq!(blocked(&m, v(x, 4.0, -32.0), v(x, 4.0, 24.0)), None);
        let z = mid(bay(5));
        assert_eq!(blocked(&m, v(-9.0, 4.0, z), v(23.0, 4.0, z)), None);
        assert!(blocked(&m, v(-9.0, 4.0, 3.2), v(0.0, 4.0, 3.2)).is_some());
        assert!(hits(&m.colliders, v(x, 11.0, 0.0), 0.1), "the roof");
    }
}
