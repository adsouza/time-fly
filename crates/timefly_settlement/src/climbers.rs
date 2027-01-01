//! The roses and bougainvillea up the walls of houses
//! ([`timefly_core::vegetation::flowers::on_walls`] says where and when they were grown).
//!
//! One stands toward the end of a wall, clear of the door in its middle, on the ground at its
//! foot. They go up last ([`grow`]), where no shop, trough or bin is. Each is street detail
//! ([`Piece::Climber`]), so it draws near the camera alone.

use std::collections::HashMap;

use bevy_math::{DVec2, Quat, Vec3};
use timefly_core::geo::{geo_to_latlon, render_to_geo};
use timefly_core::settlement::city::survey::SurveyGround;
use timefly_core::settlement::layout::OrientedRect;
use timefly_core::vegetation::flowers::{Climber, on_walls};
use timefly_geom::Builder;

use crate::street_detail::Piece;
use crate::street_detail::shop_props::PATIO_OUT_M;
use crate::street_kit::{Ground, turn, v3, yaw};
use crate::street_signs::dice;
use crate::street_signs::walls::{Outline, Wall};
use crate::survey::Survey;
use crate::tile_types::{BUILDING_EMBED_M, PlacedBuilding, SettlementSource};
use crate::troughs;

/// The greatest height (m) of a house with one: three floors and a roof.
const HOUSE_M: f32 = 13.0;
/// The narrowest wall (m) with room for one beside the door.
const WALL_M: f64 = 3.6;
/// How far (m) one reaches out from the wall.
const DEPTH_M: f64 = 0.5;
/// The free space (m) its foot keeps from the wall, as [`open_spot`] counts a touch as in the way.
const GAP_M: f64 = 0.12;
/// How far (m) the ground may rise or fall along its foot.
const LEVEL_M: f32 = 0.5;

const SALT_HAS: u64 = 0xF10_0001;
const SALT_WALL: u64 = 0xF10_0002;
const SALT_LOOK: u64 = 0xF10_0003;

const BARK: [u8; 3] = [94, 74, 56];
const LEAVES: [[u8; 3]; 2] = [[52, 92, 38], [78, 118, 50]];
/// The flowers, a light and a deep shade of each: roses in red, pink and cream; bougainvillea in
/// magenta, purple and (rarely) orange.
const ROSES: [[[u8; 3]; 2]; 3] = [
    [[196, 28, 48], [142, 14, 34]],
    [[238, 146, 168], [214, 98, 130]],
    [[246, 234, 204], [232, 208, 160]],
];
const BRACTS: [[[u8; 3]; 2]; 3] = [
    [[222, 40, 136], [178, 20, 104]],
    [[168, 60, 170], [128, 36, 134]],
    [[236, 126, 62], [208, 92, 48]],
];

/// A climber on a wall: its foot at the wall's at `at`, facing out from it (`facing`, yaw).
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WallClimber {
    pub at: Vec3,
    pub facing: f32,
    pub width: f32,
    pub height: f32,
    pub kind: Climber,
    pub seed: u32,
}

/// `dice` in 0..1.
fn unit_dice(p: DVec2, salt: u64) -> f64 {
    (dice(p, salt) >> 11) as f64 / (1u64 << 53) as f64
}

fn flat(p: Vec3) -> DVec2 {
    DVec2::new(f64::from(p.x), f64::from(p.z))
}

/// Grows the climbers of a tile's houses.
pub(crate) fn grow(
    survey: &mut Survey,
    buildings: &[PlacedBuilding],
    source: &SettlementSource,
    ground: &impl Ground,
    open: &impl Fn(&Survey, &OrientedRect, f32) -> bool,
) {
    let mut found = Vec::new();
    {
        let taken = taken(survey);
        let mut see = |outline: Outline| {
            found.extend(on_house(&outline, survey, source, ground, &taken, open));
        };
        for solid in survey.chunks.values().flat_map(|c| &c.buildings) {
            if let Some((ring, base_y, height)) = solid.streetfront_outline() {
                see(Outline {
                    ring,
                    base_y,
                    height,
                });
            }
        }
        for b in buildings.iter().filter(|b| troughs::hosts(b)) {
            see(Outline {
                ring: &b.building.footprint.corners().map(DVec2::from),
                base_y: b.ground_m + BUILDING_EMBED_M,
                height: b.building.height_m,
            });
        }
    }
    for climber in found {
        survey.lay_street_piece(Piece::Climber(climber));
    }
}

/// The ground under what stands by the walls already.
fn taken(survey: &Survey) -> SurveyGround {
    let mut ground = SurveyGround::default();
    for piece in survey.chunks.values().flat_map(|c| &c.street) {
        // Out from the wall, along it, and which way out is (yaw of the local +x).
        let (at, out, half, facing) = match piece {
            Piece::Shopfront {
                at,
                facing,
                width,
                patio,
                ..
            } => {
                let out = if *patio { f64::from(PATIO_OUT_M) } else { 1.0 };
                (*at, out, f64::from(*width) * 0.5 + 0.2, *facing)
            }
            Piece::Canopy(c) => (c.at, 2.0, f64::from(c.half_m()), c.facing),
            Piece::Trough { at, yaw, size, .. } => {
                let quarter = std::f32::consts::FRAC_PI_2;
                (*at, 0.5, f64::from(size.length) * 0.5, yaw - quarter)
            }
            Piece::StreetBin(bin) => (bin.at, 0.6, 0.6, 0.0),
            Piece::Dumpster(d) => (d.at, 1.4, 1.4, 0.0),
            Piece::LinkKiosk(kiosk) => (kiosk.at, 0.8, 0.8, 0.0),
            _ => continue,
        };
        let rect = OrientedRect {
            centre: flat(at).into(),
            half: [out, half],
            yaw: f64::from(facing),
        };
        let [a, b, c, d] = rect.corners().map(DVec2::from);
        ground.insert([a, b, c]);
        ground.insert([a, c, d]);
    }
    ground
}

/// The climber of the house `outline`, if it has one and there is room for it.
fn on_house(
    outline: &Outline,
    survey: &Survey,
    source: &SettlementSource,
    ground: &impl Ground,
    taken: &SurveyGround,
    open: &impl Fn(&Survey, &OrientedRect, f32) -> bool,
) -> Option<WallClimber> {
    if outline.height > HOUSE_M || outline.ring.is_empty() {
        return None;
    }
    let middle = outline.ring.iter().sum::<DVec2>() / outline.ring.len() as f64;
    let basis = source.grid.spec.frame().basis();
    let (lat, lon) = geo_to_latlon(render_to_geo(basis.local_to_dir(middle.x, middle.y)));
    let kind = on_walls(
        source.grid.spec.snapshot,
        lat,
        lon,
        f64::from(outline.base_y),
        unit_dice(middle, SALT_HAS),
    )?;
    let walls: Vec<Wall> = outline
        .walls()
        .filter(|w| w.a.distance(w.b) >= WALL_M)
        .collect();
    let first = dice(middle, SALT_WALL) as usize;
    (0..2 * walls.len()).find_map(|k| {
        let k = k.wrapping_add(first);
        let wall = &walls[k / 2 % walls.len()];
        let (foot, rect) = place(wall, k % 2 == 0);
        let along = (wall.b - wall.a).normalize() * rect.half[1];
        let ends = [-1.0, 1.0].map(|s| ground.ground(foot + along * s));
        let clear = (ends[0] - ends[1]).abs() <= LEVEL_M
            && !taken.overlaps(&rect)
            && open(survey, &rect, 2.0);
        clear.then(|| {
            let look = dice(foot, SALT_LOOK) as u32;
            let share = 0.45 + 0.3 * (look % 100) as f32 / 100.0;
            WallClimber {
                at: v3(foot, ends[0].min(ends[1])),
                facing: yaw(wall.out),
                width: 2.0 * rect.half[1] as f32,
                height: (outline.height * share).clamp(1.9, 4.8),
                kind,
                seed: look,
            }
        })
    })
}

/// Where a climber goes on `wall`, toward its `a` end or the other: its foot, and the ground it
/// takes (its local +x out from the wall).
fn place(wall: &Wall, by_a: bool) -> (DVec2, OrientedRect) {
    let long = wall.a.distance(wall.b);
    let width = (0.38 * long).clamp(1.3, 3.2);
    let along = (wall.b - wall.a) / long;
    let from_end = 0.15 + width / 2.0;
    let foot = if by_a {
        wall.a + along * from_end
    } else {
        wall.b - along * from_end
    };
    let rect = OrientedRect {
        centre: (foot + wall.out * (GAP_M + DEPTH_M / 2.0)).into(),
        half: [DEPTH_M / 2.0, width / 2.0],
        yaw: f64::from(yaw(wall.out)),
    };
    (foot, rect)
}

/// The squares of a climber's body, up and along the wall.
const BODY: [usize; 2] = [11, 7];

/// A climber: its stems, the leafy body they carry up the wall, and the loose leaves and the
/// flowers over it.
pub(crate) fn climber_model(out: &mut HashMap<[u8; 3], Builder>, c: &WallClimber, o: Vec3) {
    let turned = turn(c.facing);
    let at = c.at - o;
    let mut state = u64::from(c.seed) | 1;
    let mut roll = move || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (state >> 40) as f32 / (1u64 << 24) as f32
    };
    // Out from the wall, up it, and along it.
    let place = |x: f32, y: f32, z: f32| at + turned * Vec3::new(x, y, z);
    // How far the fan reaches to either side at `t` of its height: from a foot, it spreads, and
    // rounds off at the top.
    let reach =
        |t: f32| c.width * 0.5 * (0.16 + 1.5 * t).min(1.0) * (1.0 - 1.1 * (t - 0.6).max(0.0));
    let bark = out.entry(BARK).or_default();
    for k in 0..4 {
        let side = (k as f32 - 1.5) / 1.5;
        let points = [0.0, 0.2, 0.45].map(|t| {
            let z = side * reach(t) * if t == 0.0 { 0.3 } else { 0.7 };
            place(0.08, t * c.height - 0.05, z)
        });
        for pair in points.windows(2) {
            bark.prism(pair[0], pair[1], 0.022);
        }
    }
    let (petals, leaves, flowers) = match c.kind {
        Climber::Rose => (ROSES, 60, 80),
        Climber::Bougainvillea => (BRACTS, 40, 130),
    };
    // The third of the colours is the rarest.
    let shades = petals[[0, 0, 0, 1, 1, 1, 0, 2][(c.seed >> 9) as usize % 8]];
    body(out, c, shades, &mut roll, &|t, side, x| {
        place(x, t * c.height, side * reach(t))
    });
    // Somewhere on the plant, standing out from its body.
    let spot = |roll: &mut dyn FnMut() -> f32, rim: f32| {
        let t = 0.16 + 0.88 * roll().powf(0.7);
        let side = (2.0 * roll() - 1.0) * rim;
        let p = place(
            swell(t, side) + 0.03,
            t * c.height,
            side * reach(t.min(1.0)),
        );
        let lean = Vec3::new(1.0, 0.9 * roll() - 0.15, 1.4 * (roll() - 0.5));
        (p, turned * lean.normalize())
    };
    for k in 0..leaves {
        let (p, n) = spot(&mut roll, 1.12);
        let size = 0.05 + 0.03 * roll();
        let spin = roll() * std::f32::consts::TAU;
        let green = out.entry(LEAVES[k % 2]).or_default();
        leaf(green, (p, n), [size, 1.7 * size], spin);
    }
    for k in 0..flowers {
        let (p, n) = spot(&mut roll, 1.05);
        let spin = roll() * std::f32::consts::TAU;
        let shade = out.entry(shades[usize::from(k % 3 == 0)]).or_default();
        match c.kind {
            Climber::Rose => bloom(shade, (p, n), 0.065 + 0.03 * roll(), spin),
            Climber::Bougainvillea => leaf(shade, (p, n), [0.06, 0.09], spin),
        }
    }
}

/// How far (m) a climber's body stands out from the wall at `t` of its height and `side` (-1 to
/// 1) of its reach: a rounded hedge.
fn swell(t: f32, side: f32) -> f32 {
    let up = (1.0 - (2.0 * t - 1.1).powi(2)).max(0.0);
    let along = (1.0 - side * side).max(0.0);
    0.05 + 0.27 * (up * along).sqrt()
}

/// The leafy body: a rumpled sheet over the wall with a ragged edge, in patches of leaf and, on a
/// bougainvillea, of its `shades`. `place` puts a spot of it (its height and side, as in
/// [`swell`], and how far out it stands, m) on the wall.
fn body(
    out: &mut HashMap<[u8; 3], Builder>,
    c: &WallClimber,
    shades: [[u8; 3]; 2],
    roll: &mut impl FnMut() -> f32,
    place: &dyn Fn(f32, f32, f32) -> Vec3,
) {
    let [rows, columns] = BODY;
    let mut points = Vec::new();
    for i in 0..=rows {
        for j in 0..=columns {
            let edge = i == 0 || i == rows || j == 0 || j == columns;
            let shake = [roll(), roll(), roll()].map(|r| r - 0.5);
            let t = 0.14 + 0.86 * (i as f32 + 0.9 * shake[0]) / rows as f32;
            let side = 2.0 * (j as f32 + 0.9 * shake[1]) / columns as f32 - 1.0;
            let x = if edge {
                0.02
            } else {
                swell(t, side) * (1.0 + 0.7 * shake[2])
            };
            points.push(place(t.clamp(0.08, 1.02), side, x));
        }
    }
    for i in 0..rows {
        for j in 0..columns {
            let r = roll();
            let colour = match c.kind {
                Climber::Bougainvillea if r < 0.62 => shades[usize::from(r < 0.25)],
                _ => LEAVES[usize::from(roll() < 0.4)],
            };
            let [a, b] = [i, i + 1].map(|i| i * (columns + 1) + j);
            let corners = [points[a], points[a + 1], points[b + 1], points[b]];
            // Anticlockwise as seen from in front of the wall.
            let faces = [[0, 2, 1], [0, 3, 2]];
            out.entry(colour).or_default().add(&corners, &faces);
        }
    }
}

/// Two directions across `n`, turned about it by `spin`.
fn across(n: Vec3, spin: f32) -> [Vec3; 2] {
    let side = Quat::from_axis_angle(n, spin) * n.any_orthonormal_vector();
    [side, n.cross(side)]
}

/// A pointed leaf (or bract) at `p` that faces `n`. The wall is behind it, so it has no
/// other side.
fn leaf(b: &mut Builder, (p, n): (Vec3, Vec3), [half, long]: [f32; 2], spin: f32) {
    let [u, v] = across(n, spin);
    let points = [p - v * long, p + u * half, p + v * long, p - u * half];
    b.add(&points, &[[0, 1, 2], [0, 2, 3]]);
}

/// A rose `r` across its half at `p`, facing `n`: a low five-sided dome.
fn bloom(b: &mut Builder, (p, n): (Vec3, Vec3), r: f32, spin: f32) {
    let [u, v] = across(n, spin);
    let mut points = vec![p + n * (0.7 * r)];
    points.extend((0..5).map(|k| {
        let (sin, cos) = (k as f32 * std::f32::consts::TAU / 5.0).sin_cos();
        p + (u * cos + v * sin) * r
    }));
    let faces: Vec<[usize; 3]> = (0..5).map(|k| [0, 1 + k, 1 + (k + 1) % 5]).collect();
    b.add(&points, &faces);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn climber(kind: Climber, seed: u32) -> WallClimber {
        WallClimber {
            at: Vec3::new(3.0, 10.0, -5.0),
            facing: 0.8,
            width: 2.4,
            height: 3.6,
            kind,
            seed,
        }
    }

    #[test]
    fn a_climber_keeps_to_its_wall() {
        for (kind, colours) in [
            (Climber::Rose, ROSES.as_flattened()),
            (Climber::Bougainvillea, BRACTS.as_flattened()),
        ] {
            for seed in [1, 77_777, 0xF00D_0000] {
                let c = climber(kind, seed);
                let mut out = HashMap::new();
                climber_model(&mut out, &c, Vec3::ZERO);
                assert!(out.keys().any(|k| colours.contains(k)), "{kind:?}");
                let mut faces = 0;
                for builder in out.values() {
                    faces += builder.faces().count();
                    for p in builder.faces().flatten() {
                        let p = turn(c.facing).inverse() * (p - c.at);
                        assert!((-0.2..0.65).contains(&p.x), "{kind:?}: {p}");
                        assert!((-0.2..c.height + 0.3).contains(&p.y), "{kind:?}: {p}");
                        assert!(p.z.abs() < c.width * 0.5 + 0.25, "{kind:?}: {p}");
                    }
                }
                // The body faces out from the wall.
                let out_of_wall = turn(c.facing) * Vec3::X;
                let body = LEAVES.iter().filter_map(|l| out.get(l));
                let turned_out = body
                    .flat_map(|b| b.faces())
                    .map(|[a, b, c]| (b - a).cross(c - a).dot(out_of_wall))
                    .partition::<Vec<_>, _>(|d| *d > 0.0);
                assert!(turned_out.0.len() > 8 * turned_out.1.len(), "{kind:?}");
                assert!((400..900).contains(&faces), "{kind:?}: {faces}");
            }
        }
    }

    #[test]
    fn it_stands_by_the_end_of_the_wall_and_outside_it() {
        let wall = Wall {
            a: DVec2::new(0.0, 0.0),
            b: DVec2::new(8.0, 0.0),
            out: DVec2::new(0.0, -1.0),
            base_y: 0.0,
            height: 6.0,
        };
        for by_a in [true, false] {
            let (foot, rect) = place(&wall, by_a);
            assert!((foot.x < 3.2) == by_a && (foot.x > 4.8) != by_a);
            for p in rect.corners().map(DVec2::from) {
                assert!(p.y < -0.1 && p.y > -0.7 && (0.1..7.9).contains(&p.x), "{p}");
            }
        }
    }
}
