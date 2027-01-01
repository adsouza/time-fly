//! What double-enders come in to ([`super::landing`]): a slip between racks of piles, with a hinged
//! bridge to the shore hung from a frame over it, and at older dates a ferry house behind.

use std::f32::consts::PI;

use crate::prelude::*;
use bevy_math::DVec2;
use timefly_core::flight::obstacles::Obstacle;
use timefly_core::geo::GeoDir;
use timefly_core::maritime::ferries::{House, HouseLook, Landing, Slip, aligned};
use timefly_geom::{Builder, taper};

use super::craft::Finish;
use super::landing::{Axes, Parts, built};

const PILE: [u8; 3] = [82, 68, 56];
const TIMBER: [u8; 3] = [108, 90, 72];
const PLANK: [u8; 3] = [146, 130, 108];
const IRON: [u8; 3] = [70, 74, 76];
const DARK: [u8; 3] = [34, 32, 30];
const CREAM: [u8; 3] = [214, 202, 172];
const TRIM: [u8; 3] = [116, 58, 44];
const SHINGLE: [u8; 3] = [98, 92, 86];
const COPPER: [u8; 3] = [112, 150, 132];
const GLASS: [u8; 3] = [48, 58, 64];

/// A bridge's end at a boat over the water, and the least its shore end and a house's floor are (m).
const BOAT_END_M: f32 = 1.9;
const FLOOR_M: f32 = 2.3;
/// The racks' top over the water and the piles' foot under it (m).
const RACK_M: [f32; 2] = [3.3, -7.0];

/// How high (m) over the water the floor behind the slips of `landing` is; `None` where it is off
/// the plane of `local`.
pub fn floor_m(
    landing: &Landing,
    local: &impl Fn(GeoDir) -> Option<DVec2>,
    ground: impl Fn(DVec2) -> f32,
) -> Option<f32> {
    let mut highest = FLOOR_M;
    for berth in &landing.berths {
        if let Some(slip) = berth.slip {
            let (bow, heading) = aligned(local, berth.bow, berth.heading_deg)?;
            highest = highest.max(ground(bow + heading * slip.bridge_m) + 0.15);
        }
    }
    Some(highest)
}

fn beam(b: &mut Builder, centre: Vec3, size: Vec3) {
    b.cuboid(centre, size, Quat::IDENTITY);
}

/// One slip: `axes` has its middle at the bow of a boat in it and runs out over the water.
pub fn slip(
    parts: &mut Parts,
    obstacles: &mut Vec<Obstacle>,
    axes: &Axes,
    slip: &Slip,
    floor_m: f32,
) {
    racks(parts, obstacles, axes, slip);
    bridge(parts, obstacles, axes, slip, floor_m);
}

fn racks(parts: &mut Parts, obstacles: &mut Vec<Obstacle>, axes: &Axes, slip: &Slip) {
    const PILE_R_M: f32 = 0.2;
    let [top, foot] = RACK_M;
    let (mut posts, mut boards) = (Builder::default(), Builder::default());
    for rack in slip.racks() {
        let rack = rack.map(|p| p.as_vec2());
        let side = rack[0].y.signum();
        // The piles stand behind the boards that a boat rubs along.
        let behind = Vec3::Z * side * (PILE_R_M + 0.16);
        let up = |p: Vec2, y: f32| Vec3::new(p.x, y, p.y);
        for w in rack.windows(2) {
            let n = (w[0].distance(w[1]) / 1.5).round().max(1.0) as usize;
            for k in 0..=n {
                let p = w[0].lerp(w[1], k as f32 / n as f32);
                let high = top + 0.35 * ((k * 7 % 5) as f32 / 4.0);
                posts.prism(up(p, foot) + behind, up(p, high) + behind, PILE_R_M);
            }
            for y in [0.5, 1.1, 1.7, 2.3, 2.9] {
                let (a, z) = (up(w[0], y), up(w[1], y));
                let turn = Quat::from_rotation_y(-(z.z - a.z).atan2(z.x - a.x));
                let size = Vec3::new(a.distance(z), 0.42, 0.12);
                boards.cuboid((a + z) / 2.0 + Vec3::Z * side * 0.08, size, turn);
            }
            let middle = (w[0] + w[1]) / 2.0 + Vec2::Y * side * 0.3;
            let half = Vec3::new(w[0].distance(w[1]) / 2.0, top / 2.0 + 0.2, 0.3);
            obstacles.push(axes.solid(Vec3::new(middle.x, top / 2.0, middle.y), half));
        }
        // A cluster of piles bound together at its end.
        let end = up(rack[2], 0.0) + Vec3::new(0.7, 0.0, side * 0.55);
        for k in 0..7 {
            let a = PI / 3.0 * k as f32;
            let r = if k == 6 { 0.0 } else { 0.42 };
            let at = end + Vec3::new(r * a.cos(), 0.0, r * a.sin());
            posts.prism(at.with_y(foot), at.with_y(top + 1.4), PILE_R_M);
        }
        let band = end + Vec3::Y * (top + 0.7);
        taper(&mut boards, band, band + Vec3::Y * 0.2, 0.68, 0.68);
        obstacles.push(Obstacle::Capsule {
            base_m: axes.out(end).as_dvec3(),
            height_m: top + 1.4,
            radius_m: 0.7,
        });
    }
    parts.place(axes, Finish::Matte, PILE, &posts);
    parts.place(axes, Finish::Matte, TIMBER, &boards);
}

/// The bridge, and the frame that lifts its end to the boat's deck.
fn bridge(
    parts: &mut Parts,
    obstacles: &mut Vec<Obstacle>,
    axes: &Axes,
    slip: &Slip,
    floor_m: f32,
) {
    let (long, wide) = (slip.bridge_m as f32, slip.clear_m as f32 * 0.7);
    let at = |s: f32, z: f32, y: f32| {
        Vec3::new(
            -0.4 - s * (long - 0.4),
            BOAT_END_M + (floor_m - BOAT_END_M) * s + y,
            z,
        )
    };
    let floor = built(|b| {
        for (y, flip) in [(0.0, -1.0), (-0.35, 1.0)] {
            b.sheet(1, 1, |s, t| at(s, flip * (t - 0.5) * wide, y));
        }
    });
    parts.place(axes, Finish::Matte, PLANK, &floor);
    let sides = built(|b| {
        for side in [-0.5, 0.5] {
            let z = side * wide;
            b.prism(at(0.0, z, -0.15), at(1.0, z, -0.15), 0.24);
            b.prism(at(0.0, z, 1.1), at(1.0, z, 1.1), 0.06);
            let n = (long / 2.5).ceil() as usize;
            for k in 0..=n {
                let s = k as f32 / n as f32;
                b.prism(at(s, z, 0.0), at(s, z, 1.1), 0.05);
            }
        }
    });
    parts.place(axes, Finish::Matte, TIMBER, &sides);
    let (x, high) = (-1.8, 8.2);
    let post_z = wide / 2.0 + 0.55;
    let frame = built(|b| {
        for side in [-1.0, 1.0] {
            let foot = Vec3::new(x, RACK_M[1], side * post_z);
            b.prism(foot, foot.with_y(high), 0.22);
            let back = Vec3::new(x - 3.0, BOAT_END_M, side * post_z);
            b.prism(back, foot.with_y(high - 1.0), 0.14);
            b.prism(
                foot.with_y(high - 1.6),
                Vec3::new(x, high, side * (post_z - 1.6)),
                0.12,
            );
        }
        beam(
            b,
            Vec3::new(x, high, 0.0),
            Vec3::new(0.5, 0.55, 2.0 * post_z + 1.0),
        );
    });
    parts.place(axes, Finish::Matte, TIMBER, &frame);
    let chains = built(|b| {
        for side in [-1.0, 1.0] {
            let z = side * (wide / 2.0 - 0.2);
            b.prism(Vec3::new(x, high, z), at(0.03, z, 0.0), 0.05);
            // The weight that balances the bridge.
            beam(
                b,
                Vec3::new(x - 0.7, high - 2.6, z),
                Vec3::new(0.6, 1.1, 0.6),
            );
            b.prism(
                Vec3::new(x - 0.7, high - 2.6, z),
                Vec3::new(x, high, z),
                0.04,
            );
        }
    });
    parts.place(axes, Finish::Metal, IRON, &chains);
    obstacles.push(axes.solid(
        Vec3::new(-long / 2.0, floor_m / 2.0, 0.0),
        Vec3::new(long / 2.0, floor_m / 2.0 + 0.3, wide / 2.0),
    ));
    obstacles.push(axes.solid(Vec3::new(x, high, 0.0), Vec3::new(0.3, 0.35, post_z + 0.5)));
    for side in [-1.0, 1.0] {
        obstacles.push(Obstacle::Capsule {
            base_m: axes.out(Vec3::new(x, 0.0, side * post_z)).as_dvec3(),
            height_m: high,
            radius_m: 0.3,
        });
    }
}

/// How a house of each look is built.
struct Build {
    walls: [u8; 3],
    trim: [u8; 3],
    roof: [u8; 3],
    /// Its eaves over the floor, its ridge over the eaves (m).
    eaves_m: f32,
    ridge_m: f32,
    /// Half a gateway's width and how high its arch springs (m).
    gate_m: [f32; 2],
}

fn build(look: HouseLook) -> Build {
    match look {
        HouseLook::Shed => Build {
            walls: TIMBER,
            trim: TIMBER,
            roof: SHINGLE,
            eaves_m: 3.6,
            ridge_m: 2.0,
            gate_m: [2.0, 2.6],
        },
        HouseLook::Timber => Build {
            walls: CREAM,
            trim: TRIM,
            roof: SHINGLE,
            eaves_m: 5.6,
            ridge_m: 2.6,
            gate_m: [2.8, 2.6],
        },
        HouseLook::Terminal => Build {
            walls: CREAM,
            trim: COPPER,
            roof: COPPER,
            eaves_m: 9.4,
            ridge_m: 2.2,
            gate_m: [4.2, 3.4],
        },
    }
}

/// The ferry house: `axes` has its middle at the house's and faces the water; `doors` are how far to
/// the side of it the slips are.
pub fn house(
    parts: &mut Parts,
    obstacles: &mut Vec<Obstacle>,
    axes: &Axes,
    house: &House,
    floor_m: f32,
    doors: &[f32],
) {
    let Build {
        walls,
        trim,
        roof,
        eaves_m,
        ridge_m,
        gate_m,
    } = build(house.look);
    let paint = if walls == CREAM {
        Finish::Cream
    } else {
        Finish::Matte
    };
    let half = Vec2::new(house.size_m[1] as f32, house.size_m[0] as f32) / 2.0;
    let eaves = floor_m + eaves_m;
    let ridge = eaves + ridge_m;
    let foot = -4.0;
    if house.look == HouseLook::Shed {
        let posts = built(|b| {
            for x in [-1.0, 0.0, 1.0] {
                for z in [-1.0, 1.0] {
                    let at = Vec3::new(x * (half.x - 0.3), foot, z * (half.y - 0.3));
                    b.prism(at, at.with_y(eaves), 0.16);
                }
            }
        });
        parts.place(axes, Finish::Matte, TIMBER, &posts);
    } else {
        let block = built(|b| {
            beam(
                b,
                Vec3::Y * (foot + eaves) / 2.0,
                Vec3::new(2.0 * half.x, eaves - foot, 2.0 * half.y),
            );
        });
        parts.place(axes, paint, walls, &block);
        fronts(parts, axes, half, [floor_m, eaves], doors, gate_m, trim);
    }
    // Its ridge runs along the shore; the ends are gables.
    let over = 0.7;
    let slopes = built(|b| {
        for side in [-1.0f32, 1.0] {
            let long = half.y + over;
            b.sheet(1, 1, |s, t| {
                let x = side * (half.x + over) * s;
                let z = side * long * (1.0 - 2.0 * t);
                Vec3::new(x, ridge + 0.1 - (ridge_m + 0.25) * s, z)
            });
            // Its underside.
            b.sheet(1, 1, |s, t| {
                let x = side * (half.x + over) * s;
                let z = side * long * (2.0 * t - 1.0);
                Vec3::new(x, ridge - 0.1 - (ridge_m + 0.25) * s, z)
            });
        }
    });
    parts.place(axes, Finish::Matte, roof, &slopes);
    let gables = built(|b| {
        for side in [-1.0f32, 1.0] {
            b.sheet(2, 1, |s, t| {
                let x = side * half.x * (1.0 - 2.0 * t);
                let top = eaves + ridge_m * (1.0 - x.abs() / half.x);
                Vec3::new(x, top + (eaves - top) * s, side * half.y)
            });
        }
    });
    parts.place(axes, paint, walls, &gables);
    if house.look != HouseLook::Shed {
        // A little tower with the bell that rang the boats off, its roof a pyramid.
        let (wide, high) = if house.look == HouseLook::Timber {
            (1.9, 3.0)
        } else {
            (3.4, 5.0)
        };
        let tower = built(|b| {
            beam(
                b,
                Vec3::Y * (ridge + high / 2.0 - 0.8),
                Vec3::new(wide, high, wide),
            );
        });
        parts.place(axes, paint, walls, &tower);
        let openings = built(|b| {
            let at = Vec3::Y * (ridge + high - 1.7);
            beam(b, at, Vec3::new(wide + 0.06, high * 0.36, wide * 0.5));
            beam(b, at, Vec3::new(wide * 0.5, high * 0.36, wide + 0.06));
        });
        parts.place(axes, Finish::Matte, DARK, &openings);
        let cap = ridge + high - 0.8;
        let spire = built(|b| {
            beam(b, Vec3::Y * cap, Vec3::new(wide + 0.5, 0.2, wide + 0.5));
            taper(
                b,
                Vec3::Y * cap,
                Vec3::Y * (cap + wide * 0.9),
                wide * 0.72,
                0.05,
            );
        });
        parts.place(axes, Finish::Matte, trim, &spire);
        let top = cap + wide * 0.9;
        obstacles.push(axes.solid(
            Vec3::Y * (ridge + top) / 2.0,
            Vec3::new(wide / 2.0, (top - ridge) / 2.0, wide / 2.0),
        ));
    }
    let base = if house.look == HouseLook::Shed {
        eaves
    } else {
        0.0
    };
    obstacles.push(axes.solid(
        Vec3::Y * (base + ridge) / 2.0,
        Vec3::new(half.x + 0.3, (ridge - base) / 2.0, half.y + 0.3),
    ));
}

/// The gateways to the slips, windows between them, and the bands along the walls.
fn fronts(
    parts: &mut Parts,
    axes: &Axes,
    half: Vec2,
    [floor, eaves]: [f32; 2],
    doors: &[f32],
    [gate, springs]: [f32; 2],
    trim: [u8; 3],
) {
    const ARCH: usize = 14;
    let edge = |t: f32| {
        // Up one side, over the arch and down the other.
        let a = PI * t;
        Vec2::new(-gate * a.cos(), springs + gate * 0.75 * a.sin())
    };
    let (mut dark, mut frames, mut panes) =
        (Builder::default(), Builder::default(), Builder::default());
    for front in [-1.0f32, 1.0] {
        let x = front * (half.x + 0.05);
        for door in doors {
            let up = |p: Vec2| Vec3::new(x, floor + p.y, door + p.x * front);
            dark.sheet(ARCH, 1, |s, t| {
                let p = edge(1.0 - t);
                up(Vec2::new(p.x, p.y * (1.0 - s)))
            });
            let proud = Vec3::X * front * 0.06;
            for k in 0..ARCH {
                let (a, z) = (
                    edge(k as f32 / ARCH as f32),
                    edge((k + 1) as f32 / ARCH as f32),
                );
                frames.prism(up(a) + proud, up(z) + proud, 0.17);
            }
            for side in [-gate, gate] {
                let jamb = up(Vec2::new(side, 0.0)) + proud;
                frames.prism(jamb, jamb + Vec3::Y * springs, 0.17);
            }
        }
        // Windows wherever there is no gate.
        let n = (half.y * 2.0 / 2.6).floor().max(1.0) as usize;
        for k in 0..n {
            let z = (k as f32 + 0.5) / n as f32 * 2.0 * half.y - half.y;
            let gated = doors.iter().any(|d| (z - d).abs() < gate + 0.9);
            let rows: &[f32] = if eaves - floor > 8.0 {
                &[0.3, 0.84]
            } else {
                &[0.45]
            };
            for share in rows {
                let y = floor + (eaves - floor) * share;
                if gated && *share < 0.8 {
                    continue;
                }
                beam(&mut panes, Vec3::new(x, y, z), Vec3::new(0.08, 1.5, 1.2));
            }
        }
        for y in [eaves - 0.25, floor + (eaves - floor) * 0.72] {
            let size = Vec3::new(0.16, 0.3, 2.0 * half.y + 0.1);
            beam(&mut frames, Vec3::new(x, y, 0.0), size);
        }
        for z in [-half.y, half.y] {
            let size = Vec3::new(0.3, eaves - floor + 0.4, 0.4);
            beam(&mut frames, Vec3::new(x, (floor + eaves) / 2.0, z), size);
        }
    }
    parts.place(axes, Finish::Matte, DARK, &dark);
    parts.place(axes, Finish::Matte, trim, &frames);
    parts.place(axes, Finish::Gloss, GLASS, &panes);
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::geo::GeoDir;

    fn build_house(look: HouseLook, size_m: [f64; 2]) -> (Parts, Vec<Obstacle>) {
        let mut parts = Parts::default();
        let mut obstacles = Vec::new();
        let axes = Axes {
            at: Vec2::ZERO,
            ahead: Vec2::X,
        };
        let spec = House {
            at: GeoDir(bevy_math::DVec3::X),
            heading_deg: 0.0,
            size_m,
            look,
        };
        house(&mut parts, &mut obstacles, &axes, &spec, 2.5, &[-4.0, 4.0]);
        (parts, obstacles)
    }

    fn glass_vertices(parts: &Parts) -> usize {
        parts
            .meshes()
            .into_iter()
            .filter(|(f, _)| *f == Finish::Gloss)
            .map(|(_, m)| m.count_vertices())
            .sum()
    }

    #[test]
    fn house_and_fronts_build_shed_timber_and_terminal() {
        let (shed_parts, shed_obs) = build_house(HouseLook::Shed, [14.0, 8.0]);
        assert_eq!(shed_obs.len(), 1);
        assert_eq!(glass_vertices(&shed_parts), 0);

        let (timber_parts, timber_obs) = build_house(HouseLook::Timber, [22.0, 12.0]);
        assert_eq!(timber_obs.len(), 2);
        let timber_glass = glass_vertices(&timber_parts);
        assert!(timber_glass > 0);

        let (term_parts, term_obs) = build_house(HouseLook::Terminal, [36.0, 16.0]);
        assert_eq!(term_obs.len(), 2);
        let term_glass = glass_vertices(&term_parts);
        assert!(term_glass > timber_glass, "{term_glass} <= {timber_glass}");
    }
}
