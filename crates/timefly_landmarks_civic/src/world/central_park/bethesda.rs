//! Bethesda Terrace and its fountain, *Angel of the Waters*: the drive and the upper terrace over
//! an arcade, the stairs down to the plaza beside the Lake, and the bronze angel in her basin.
//!
//! It is laid out from the fountain: `+x` down the axis from the Mall to the Lake, `+z` toward
//! Fifth Avenue. The park's hills go right over the stair and the arcade, so the landmark cuts the
//! ground down to the Lake's level and builds the upper terrace itself.
use super::stonework::{Rake, balustrade, flight, pier};
use super::*;

/// New Brunswick sandstone, and its carving in shade.
const SAND: Colour = [176, 154, 108];
const CARVED: Colour = [126, 107, 72];
const STONES: [Colour; 2] = [SAND, CARVED];
const GRANITE: Colour = [170, 166, 156];
const PAVERS: Colour = [150, 82, 66];
const BAND: Colour = [201, 189, 164];
const BRONZE: Colour = [98, 110, 100];
const BASIN: Colour = [152, 142, 120];
const POOL: Colour = [58, 98, 96];
const ROAD: Colour = [104, 102, 100];
const PLASTER: Colour = [146, 122, 86];
const GILT: Colour = [156, 118, 58];

/// Where the fountain stands in the landmark's own frame.
pub(super) const FOUNTAIN: [f32; 2] = [40., -0.5];
/// The plaza and the terrace over it, a hand's breadth over the paths that lead to them.
const PLAZA: f32 = LEVEL + 0.5;
const DECK: f32 = LEVEL + 6.55;
/// The faces of the solid ground at either side of the stair under the drive.
const PASSAGE: [f32; 2] = [-4.6, 5.1];
/// The arcade's front and its two ends.
const FRONT: f32 = -52.5;
const HALL: [f32; 2] = [-11.0, 12.0];
const HALL_BACK: f32 = -67.;
const DRIVE_BACK: f32 = -83.;
const UPPER_BACK: f32 = -109.;
/// How far out the upper level goes, past the edge of the cut.
const WINGS: [f32; 2] = [-28., 28.];
/// The side stairs: each one's two sides, and which way is out.
const SIDES: [([f32; 2], f32); 2] = [([-23.2, -11.9], -1.), ([12.9, 24.2], 1.)];

pub(super) fn terrace(s: &mut Site) {
    about(s, FOUNTAIN, |s| {
        plaza(s);
        s.with_finish(Finish::Stone, |s| {
            upper_level(s);
            for (side, out) in SIDES {
                side_stair(s, side, out);
            }
            rear_stair(s);
        });
        arcade(s);
        balustrades(s);
        landing(s);
        fountain(s);
    });
}

/// Fills `x` and `z` between two levels.
fn fill(s: &mut Site, c: Colour, x: [f32; 2], z: [f32; 2], y: [f32; 2]) {
    let at = [
        0.5 * (x[0] + x[1]),
        0.5 * (z[0] + z[1]),
        x[1] - x[0],
        z[1] - z[0],
    ];
    s.block(c, at, y[0], y[1]);
}

/// Red brick in a herringbone with bands of pale stone, round to the Lake.
fn plaza(s: &mut Site) {
    let n = s.steps(24, 14, 8);
    let mut shape = vec![
        Vec2::new(FRONT, WINGS[0] + 3.),
        Vec2::new(FRONT, WINGS[1] - 3.),
    ];
    shape.extend((0..=n).map(|i| {
        let a = PI * (0.5 - i as f32 / n as f32);
        Vec2::new(24. * a.cos(), 25. * a.sin())
    }));
    s.with_finish(Finish::Brick, |s| s.polygon(PAVERS, &shape, 0., PLAZA));
    if !s.near() {
        return;
    }
    let top = PLAZA + 0.02;
    for radii in [[14.2, 15.6], [18.4, 18.9], [19.9, 20.4]] {
        s.ring(BAND, Vec2::ZERO, radii, PLAZA - 0.1, top);
    }
    let medal = Vec2::new(-39., 0.5);
    for radii in [[2.6, 3.4], [0., 0.7]] {
        s.ring(BAND, medal, radii, PLAZA - 0.1, top);
    }
    for x in [-43.2, -34.6, -32.8, -23.6] {
        for z in [[-23.5, -8.], [9., 24.5]] {
            fill(s, BAND, [x, x + 0.45], z, [PLAZA - 0.1, top]);
        }
    }
}

/// The solid ground that carries the drive and the terrace, with the way under them left open.
fn upper_level(s: &mut Site) {
    let [west, east] = WINGS;
    let [p0, p1] = [PASSAGE[0] - 0.7, PASSAGE[1] + 0.7];
    let [h0, h1] = [HALL[0] - 0.9, HALL[1] + 0.9];
    let slab = [DECK - 0.95, DECK];
    // The paved end of the Mall round the stair, and the lawns beside it.
    for (z, c, top) in [
        ([west, -13.], TURF, DECK - 0.04),
        ([-13., p0], GRANITE, DECK),
        ([p1, 14.], GRANITE, DECK),
        ([14., east], TURF, DECK - 0.04),
    ] {
        let finish = if c == TURF {
            Finish::Matte
        } else {
            Finish::Stone
        };
        s.with_finish(finish, |s| {
            fill(s, c, [UPPER_BACK, DRIVE_BACK], z, [0., top]);
        });
    }
    let road = [DRIVE_BACK, HALL_BACK];
    for z in [[west, p0], [p1, east]] {
        fill(s, SAND, road, z, [0., DECK - 0.1]);
    }
    fill(s, SAND, road, [p0, p1], [slab[0], DECK - 0.1]);
    s.with_finish(Finish::Asphalt, |s| {
        fill(s, ROAD, road, WINGS, [DECK - 0.1, DECK - 0.02]);
    });
    for z in [[west, h0], [h1, east]] {
        fill(s, GRANITE, [HALL_BACK, -60.], z, [0., DECK]);
    }
    fill(s, GRANITE, [HALL_BACK, FRONT], [h0, h1], slab);
    // The hall's ends, and its back on either side of the way through.
    fill(s, SAND, [-60., FRONT], [h0, HALL[0]], [0., slab[0]]);
    fill(s, SAND, [-60., FRONT], [HALL[1], h1], [0., slab[0]]);
    fill(
        s,
        SAND,
        [HALL_BACK, HALL_BACK + 0.8],
        [h0, p0 + 0.7],
        [0., slab[0]],
    );
    fill(
        s,
        SAND,
        [HALL_BACK, HALL_BACK + 0.8],
        [p1 - 0.7, h1],
        [0., slab[0]],
    );
    s.with_finish(Finish::Matte, |s| {
        fill(s, GRANITE, [DRIVE_BACK, HALL_BACK], PASSAGE, [0., PLAZA]);
        fill(
            s,
            GRANITE,
            [HALL_BACK, FRONT + 0.2],
            HALL,
            [0., PLAZA + 0.01],
        );
    });
}

/// A stair from the terrace down to the plaza, in two flights between carved walls.
fn side_stair(s: &mut Site, z: [f32; 2], out: f32) {
    let mid = 0.5 * (PLAZA + DECK) - 0.1;
    let [foot, land, rest, head] = [-43., -50.6, -52.9, -60.];
    flight(s, GRANITE, [[foot, PLAZA], [land, mid]], z, 0.);
    fill(s, GRANITE, [rest, land], z, [0., mid]);
    flight(s, GRANITE, [[rest, mid], [head, DECK]], z, 0.);
    let [inner, outer] = if out < 0. { [z[1], z[0]] } else { [z[0], z[1]] };
    let wall = |at: f32, toward: f32, thick: f32| {
        let far = at + toward * thick;
        [at.min(far), at.max(far)]
    };
    // The wall on the plaza's side goes down with the steps; the outer one stands high at the
    // landing.
    let low = Rake {
        x: [FRONT, foot],
        z: wall(inner, -out, 0.7),
        foot: 0.,
        top: [mid + 1.35, PLAZA + 1.15],
    };
    let high = Rake {
        x: [head, rest - 0.6],
        z: wall(outer, out, 1.),
        foot: 0.,
        top: [DECK + 1.1, DECK + 0.4],
    };
    let down = Rake {
        x: [land + 0.6, foot],
        z: high.z,
        foot: 0.,
        top: [mid + 1.8, PLAZA + 1.15],
    };
    for rake in [&low, &high, &down] {
        rake.draw(s, SAND);
        if s.full() {
            panels(s, rake);
        }
    }
    let at = |x: f32, z: f32, toward: f32, thick: f32| [x, z + 0.5 * toward * thick];
    let tall = mid + 4.4;
    pier(
        s,
        STONES,
        at(0.5 * (land + rest), outer, out, 1.),
        2.6,
        [0., tall],
    );
    pier(
        s,
        STONES,
        at(foot - 0.3, inner, -out, 0.7),
        1.7,
        [0., PLAZA + 1.9],
    );
    pier(
        s,
        STONES,
        at(foot - 0.3, outer, out, 1.),
        1.7,
        [0., PLAZA + 1.9],
    );
    pier(s, STONES, at(head, outer, out, 1.), 1.5, [0., DECK + 1.6]);
}

/// Carved scrollwork along both faces of a stair's side wall.
fn panels(s: &mut Site, rake: &Rake) {
    let long = rake.x[1] - rake.x[0];
    let n = (long / 1.5) as usize;
    let mid = 0.5 * (rake.x[0] + rake.x[1]);
    for (z, out) in [(rake.z[0], -1.), (rake.z[1], 1.)] {
        for u in bays(long - 0.4, n) {
            let share = (u + 0.5 * long) / long;
            let top = rake.top[0] + (rake.top[1] - rake.top[0]) * share;
            let wall = Wall::new([mid + u, z], [0., out], s.lod);
            let panel = Opening::new(0., 1., top - 0.95, top - 0.3, Head::Round);
            wall.pane(s.m.part(CARVED), panel, 0.02);
        }
    }
}

/// The stair from the Mall down under the drive.
fn rear_stair(s: &mut Site) {
    let mid = LEVEL + 3.3;
    let [foot, land, rest, head] = [DRIVE_BACK, -92.6, -95.4, -105.];
    flight(s, GRANITE, [[foot, PLAZA], [land, mid]], PASSAGE, 0.);
    fill(s, GRANITE, [rest, land], PASSAGE, [0., mid]);
    flight(s, GRANITE, [[rest, mid], [head, DECK]], PASSAGE, 0.);
    fill(s, GRANITE, [UPPER_BACK, head], PASSAGE, [0., DECK]);
    for (z, out) in [(PASSAGE[0], 1.), (PASSAGE[1], -1.)] {
        let [a, b] = [z, z - 0.7 * out];
        fill(
            s,
            SAND,
            [head, DRIVE_BACK],
            [a.min(b), a.max(b)],
            [0., DECK],
        );
        if s.full() {
            // Diamond work between the ribs.
            for (i, x) in (0..7).map(|i| (i, DRIVE_BACK - 2. - 2.9 * i as f32)) {
                let lo = PLAZA + 0.8 + 0.42 * (2. + 2.9 * i as f32);
                let wall = Wall::new([x, z], [0., out], s.lod);
                let hi = DECK - 0.6;
                if hi - lo > 0.5 {
                    let panel = Opening::new(0., 2.2, lo, hi, Head::Flat);
                    wall.pane(s.m.part(CARVED), panel, 0.02);
                }
            }
        }
    }
}

/// `n` round arches in a wall across the axis at `x`, `thick` behind its face, that looks toward
/// the Lake (`out` 1) or the Mall (-1).
fn arches(s: &mut Site, x: f32, out: f32, thick: f32, [z0, z1]: [f32; 2], n: usize) {
    let bay = (z1 - z0) / n as f32;
    let wide = (bay - 0.85).min(2.45);
    let top = DECK - 0.95;
    let crown = PLAZA + 3.95;
    let spring = crown - 0.5 * wide;
    let wall = Wall::new([x, 0.5 * (z0 + z1)], [out, 0.], s.lod);
    let back = Wall::new([x - out * thick, 0.5 * (z0 + z1)], [-out, 0.], s.lod);
    for i in 0..n {
        let z = z0 + (i as f32 + 0.5) * bay;
        // The wall's own way along runs against `z` where it looks toward the Lake.
        let u = [-1., 1.]
            .into_iter()
            .map(|way| way * (z - 0.5 * (z0 + z1)))
            .find(|&u| (wall.point(u, 0., 0.).z - z).abs() < 1e-2)
            .unwrap_or_default();
        let hole = Opening::new(u, wide, PLAZA, crown, Head::Round);
        wall.arch(s.m.part(SAND), hole, [bay, top], [-thick, 0.]);
        // The same bay from behind, which the first leaves open.
        back.arch(
            s.m.part(SAND),
            Opening { u: -u, ..hole },
            [bay, top],
            [0., 0.],
        );
        if s.near() {
            let ring = Opening::new(u, wide, spring, crown, Head::Round);
            wall.frame(s.m.part(CARVED), ring, 0.2, 0.06);
        }
        let mid = Vec3::new(x - 0.5 * out * thick, 0.5 * (crown + top), z);
        s.m.collide(mid, Vec3::new(thick, top - crown, bay));
    }
    for i in 0..=n {
        let z = z0 + i as f32 * bay;
        let half = 0.5 * (bay - wide);
        let [a, b] = [(z - half).max(z0), (z + half).min(z1)];
        let deep = [x - out * thick, x];
        let deep = [deep[0].min(deep[1]), deep[0].max(deep[1])];
        fill(s, SAND, deep, [a, b], [0., spring]);
        if s.near() {
            let grown = [deep[0] - 0.1, deep[1] + 0.1];
            fill(s, SAND, grown, [a - 0.1, b + 0.1], [0., PLAZA + 0.55]);
            fill(
                s,
                CARVED,
                grown,
                [a - 0.1, b + 0.1],
                [spring - 0.35, spring],
            );
        }
    }
}

/// One panel of the ceiling: Minton's tiles, in rings about a star.
fn tiles(s: &mut Site, at: [f32; 2], size: [f32; 2], y: f32) {
    const N: usize = 7;
    const BLUE: Colour = [50, 92, 110];
    const CREAM: Colour = [230, 212, 168];
    const RUST: Colour = [168, 82, 48];
    if !s.full() {
        s.block(
            BLUE,
            [at[0], at[1], 0.5 * size[0], 0.5 * size[1]],
            y,
            y + 0.05,
        );
        return;
    }
    for i in 0..N * N {
        let [u, v] = [i % N, i / N].map(|k| k as i32 - 3);
        let c = match (u.abs().max(v.abs()), u.abs() + v.abs()) {
            (3, 6) | (0, _) => RUST,
            (3, n) if n % 2 == 0 => BLUE,
            (_, 2) | (3, _) => CREAM,
            (1, _) => BLUE,
            _ => continue,
        };
        let step = size.map(|m| m / N as f32);
        let mid = Vec3::new(at[0] + step[0] * u as f32, y, at[1] + step[1] * v as f32);
        let [a, b] = step.map(|m| 0.46 * m);
        let quad = [[-a, -b], [a, -b], [a, b], [-a, b]].map(|[p, q]| mid + Vec3::new(p, 0., q));
        face(s.m.part(c), &quad, Vec3::NEG_Y);
    }
}

/// The hall under the terrace, its three rows of arches and its ceiling.
fn arcade(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        fill(s, GRANITE, [HALL_BACK, FRONT], HALL, [0., PLAZA]);
        fill(s, GRANITE, [DRIVE_BACK, HALL_BACK], PASSAGE, [0., PLAZA]);
    });
    if s.near() {
        // Its floor has bands of red and buff.
        for z in [-9., -5., 6., 10.] {
            fill(
                s,
                PAVERS,
                [HALL_BACK + 1., FRONT - 1.4],
                [z - 0.4, z + 0.4],
                [0., PLAZA + 0.02],
            );
        }
        fill(
            s,
            BAND,
            [DRIVE_BACK, FRONT - 1.4],
            [-0.2, 0.7],
            [0., PLAZA + 0.02],
        );
    }
    s.with_finish(Finish::Stone, |s| {
        arches(s, FRONT, 1., 1.1, HALL, 7);
        arches(s, HALL_BACK + 0.8, 1., 0.8, PASSAGE, 3);
        arches(s, DRIVE_BACK, -1., 0.9, PASSAGE, 3);
        // The frieze over the arches, and the terrace's cornice.
        let front = [FRONT - 0.2, FRONT];
        let across = [HALL[0] - 0.9, HALL[1] + 0.9];
        fill(
            s,
            SAND,
            [front[0], front[1] + 0.12],
            across,
            [DECK - 0.8, DECK - 0.5],
        );
        fill(
            s,
            SAND,
            [front[0], front[1] + 0.35],
            across,
            [DECK - 0.32, DECK + 0.05],
        );
    });
    let lid = DECK - 0.95;
    let [x0, x1] = [HALL_BACK + 0.8, FRONT - 1.1];
    let tiled = matches!(s.phase, Some("new" | "tiled"));
    if s.near() {
        let [w, d] = [(x1 - x0) / 7., (HALL[1] - HALL[0]) / 7.];
        for i in 0..7 {
            for k in 0..7 {
                let at = [x0 + (i as f32 + 0.5) * w, HALL[0] + (k as f32 + 0.5) * d];
                let c = if !tiled {
                    PLASTER
                } else if (i + k) % 2 == 0 {
                    [176, 98, 58]
                } else {
                    [204, 170, 112]
                };
                s.block(c, [at[0], at[1], w - 0.3, d - 0.3], lid - 0.05, lid + 0.02);
                if tiled {
                    tiles(s, at, [w - 0.3, d - 0.3], lid - 0.06);
                }
            }
        }
        for i in 0..=7 {
            let [x, z] = [x0 + i as f32 * w, HALL[0] + i as f32 * d];
            fill(
                s,
                GILT,
                [x - 0.12, x + 0.12],
                HALL,
                [lid - 0.22, lid + 0.02],
            );
            fill(
                s,
                GILT,
                [x0, x1],
                [z - 0.12, z + 0.12],
                [lid - 0.22, lid + 0.02],
            );
        }
        // Blind arches down the two ends.
        for (z, out) in [(HALL[0], 1.), (HALL[1], -1.)] {
            let wall = Wall::new([0.5 * (x0 + x1), z], [0., out], s.lod);
            for u in bays(x1 - x0, 4) {
                let niche = Opening::new(u, 2., PLAZA + 0.6, PLAZA + 3.6, Head::Round);
                wall.pane(s.m.part(CARVED), niche, 0.03);
            }
        }
    }
    let warm = Vec3::new(1., 0.72, 0.42) * 0.35;
    for z in [-5., 6.] {
        let room = [
            Vec3::new(DRIVE_BACK, PLAZA, HALL[0]),
            Vec3::new(FRONT, lid, HALL[1]),
        ];
        s.m.light_in(warm, Vec3::new(-60., lid - 0.6, z), 11., room);
    }
}

fn balustrades(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        let [h0, h1] = [HALL[0] - 0.5, HALL[1] + 0.5];
        let front = FRONT - 0.15;
        balustrade(s, STONES, [[front, h0], [front, h1]], DECK);
        let bay = (HALL[1] - HALL[0]) / 7.;
        for (z, wide) in [
            (h0, 1.3),
            (HALL[0] + 2. * bay, 0.8),
            (HALL[0] + 5. * bay, 0.8),
            (h1, 1.3),
        ] {
            pier(s, STONES, [front + 0.1, z], wide, [0., DECK + 1.5]);
        }
        // From the front back to the head of each stair, beside its upper flight.
        for (side, z) in [h0 - 0.05, h1 + 0.05].into_iter().enumerate() {
            balustrade(s, STONES, [[-59.8, z], [front, z]], DECK);
            urn(s, [front + 0.1, [h0, h1][side]], DECK + 1.9);
        }
        // Screens on both sides of the drive, and round the stair from the Mall.
        let [west, east] = [WINGS[0] + 0.5, WINGS[1] - 0.5];
        let [p0, p1] = [PASSAGE[0] - 0.35, PASSAGE[1] + 0.35];
        for x in [HALL_BACK, DRIVE_BACK] {
            for z in [[west, -13.], [p0, p1], [14., east]] {
                balustrade(s, STONES, [[x, z[0]], [x, z[1]]], DECK);
                for z in z {
                    pier(s, STONES, [x, z], 0.9, [DECK - 0.3, DECK + 1.6]);
                }
            }
        }
        for z in [p0, p1] {
            balustrade(s, STONES, [[-105., z], [DRIVE_BACK, z]], DECK);
            pier(s, STONES, [-105., z], 1.1, [DECK - 0.3, DECK + 1.6]);
        }
        // Low walls that end the lower terrace on either side of the way to the fountain.
        for (a, b) in [(-12.5, -24.), (13.5, 25.)] {
            balustrade(s, STONES, [[-25., a], [-25., b]], PLAZA);
            for x in [-25., -21.6] {
                pier(s, STONES, [x, a], 1.5, [PLAZA, PLAZA + 1.55]);
            }
            pier(s, STONES, [-25., b], 1.3, [PLAZA, PLAZA + 1.4]);
        }
    });
}

fn urn(s: &mut Site, at: [f32; 2], y: f32) {
    let bowl = [
        (0.28, y),
        (0.18, y + 0.35),
        (0.55, y + 0.7),
        (0.78, y + 0.95),
        (0.7, y + 1.02),
    ];
    s.roundel(CARVED, at, &bowl);
    s.roundel(
        [92, 118, 62],
        at,
        &[(0.68, y + 1.), (0.4, y + 1.35), (0., y + 1.5)],
    );
}

/// The granite kerb at the water, and the two tall staffs with their banners.
fn landing(s: &mut Site) {
    let n = s.steps(20, 10, 6);
    let at = |i: usize| {
        let a = PI * (i as f32 / n as f32 - 0.5) * 0.74;
        Vec2::new(23.6 * a.cos(), 24.6 * a.sin())
    };
    for i in 0..n {
        s.strip(GRANITE, [at(i), at(i + 1)], [0., PLAZA + 0.12], 0.7);
    }
    for z in [-19.5, 20.] {
        let foot = Vec3::new(9., PLAZA, z);
        s.block(SAND, [foot.x, z, 1.5, 1.5], PLAZA, PLAZA + 1.1);
        s.beam(BRONZE, foot, foot + 12.5 * Vec3::Y, 0.11);
        s.roundel(
            GILT,
            [foot.x, z],
            &[
                (0.22, foot.y + 12.4),
                (0.3, foot.y + 12.7),
                (0., foot.y + 13.2),
            ],
        );
        if s.phase != Some("dry") {
            // Red and white at first, and the park's green since its restoration.
            let cloth = match s.phase {
                Some("new") => [158, 52, 44],
                _ => [74, 150, 66],
            };
            s.block(BRONZE, [foot.x, z, 0.09, 1.5], foot.y + 11.3, foot.y + 11.4);
            s.m.flags.push(
                timefly_landmarks_kit::flags::Flag::new(
                    Vec3::new(foot.x, foot.y + 11.3, z - 0.65),
                    1.3,
                    3.7,
                    0.0,
                    timefly_landmarks_kit::flags::Pattern::Solid(cloth),
                )
                .with_shape(timefly_landmarks_kit::flags::Shape::Hanging)
                .with_way(Vec2::Y),
            );
        }
    }
}

/// The basin, the two bowls and the angel over her four cherubs.
fn fountain(s: &mut Site) {
    let wet = s.phase != Some("dry");
    s.with_finish(Finish::Stone, |s| {
        s.ring(BASIN, Vec2::ZERO, [13., 14.2], 0., PLAZA + 0.7);
        s.ring(BASIN, Vec2::ZERO, [12.85, 14.35], PLAZA + 0.55, PLAZA + 0.7);
        s.turn(
            BASIN,
            [0.; 2],
            &[(3.3, PLAZA), (3.3, PLAZA + 0.75), (2.1, PLAZA + 0.8)],
        );
        s.turn(
            BASIN,
            [0.; 2],
            &[(2., PLAZA + 0.8), (1.75, PLAZA + 1.5), (0., PLAZA + 1.5)],
        );
    });
    if wet {
        s.with_finish(Finish::Pond, |s| {
            s.ring(POOL, Vec2::ZERO, [3.2, 13.05], PLAZA, PLAZA + 0.45);
        });
    } else {
        s.ring(
            [138, 124, 98],
            Vec2::ZERO,
            [3.2, 13.05],
            PLAZA,
            PLAZA + 0.06,
        );
    }
    let y = |m: f32| PLAZA + m;
    // Up through both bowls in one turned shape.
    let stem = [
        (0.95, y(1.5)),
        (0.8, y(1.9)),
        (1.3, y(2.15)),
        (2.35, y(2.42)),
        (2.45, y(2.62)),
        (2.2, y(2.62)),
        (0.95, y(2.5)),
        (0.95, y(2.85)),
        (0.5, y(3.)),
        (0.42, y(4.3)),
        (0.62, y(4.9)),
        (1.3, y(5.25)),
        (1.38, y(5.45)),
        (1.2, y(5.45)),
        (0.55, y(5.35)),
        (0.5, y(5.75)),
        (0.42, y(6.2)),
        (0., y(6.25)),
    ];
    s.turn(BRONZE, [0.; 2], &stem);
    if s.near() {
        for i in 0..4 {
            let at = 0.72 * Vec2::from_angle(PI / 4. + i as f32 * PI / 2.);
            s.figure(BRONZE, at, y(2.85), 1.35);
        }
        for i in 0..8 {
            let at = 1.35 * radial(i, 8);
            s.beam(BASIN, point(at, y(1.5)), point(at, y(2.2)), 0.12);
        }
    }
    angel(s, y(6.2));
    if wet && s.near() {
        s.with_finish(Finish::Falls, |s| {
            let n = s.steps(30, 14, 0);
            for (r, top, foot) in [(1.4, 5.42, 2.62), (2.47, 2.6, 0.45)] {
                for i in 0..n {
                    let way = radial(i, n);
                    let [a, b] = [point(r * way, y(top)), point((r + 0.16) * way, y(foot))];
                    s.rod([214, 226, 228], a, b, 0.035);
                }
            }
        });
    }
}

/// Emma Stebbins's angel, stepping down onto the rock and looking to the terrace: she blesses the
/// water with one hand and holds a lily in the other.
fn angel(s: &mut Site, foot: f32) {
    s.figure(BRONZE, Vec2::ZERO, foot, 2.42);
    let arm = foot + 1.78;
    s.rod(
        BRONZE,
        Vec3::new(-0.1, arm, 0.25),
        Vec3::new(-0.75, arm - 0.25, 0.5),
        0.07,
    );
    s.rod(
        BRONZE,
        Vec3::new(-0.1, arm, -0.25),
        Vec3::new(-0.4, arm - 0.45, -0.42),
        0.07,
    );
    // Raised wings, half spread.
    let wing = [
        Vec2::new(0.06, 1.95),
        Vec2::new(0.55, 2.35),
        Vec2::new(1.2, 2.5),
        Vec2::new(1.5, 2.3),
        Vec2::new(1.25, 1.75),
        Vec2::new(0.8, 1.2),
        Vec2::new(0.3, 0.95),
        Vec2::new(0.06, 1.2),
    ];
    for side in [-1., 1.] {
        let back = Vec2::new(1., 0.35 * side).normalize();
        let shape: Vec<Vec2> = wing.iter().map(|p| Vec2::new(p.x * side, p.y)).collect();
        // `relief` measures along the way square to `back`.
        let flip = if back.perp().y * side * shape[2].x < 0. {
            -1.
        } else {
            1.
        };
        let mut shape: Vec<Vec2> = shape.iter().map(|p| Vec2::new(flip * p.x, p.y)).collect();
        if (shape[1] - shape[0]).perp_dot(shape[2] - shape[1]) < 0. {
            shape.reverse();
        }
        s.relief(BRONZE, Vec3::new(0.16, foot, 0.), back, &shape, 0.09);
    }
}
