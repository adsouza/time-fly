//! The Arsenal of Venice: the water gate with its lions, the rope walk, and the sheds where the
//! galleys were built.
use super::*;
use timefly_landmarks_kit::world::anatolia::arch;
use timefly_landmarks_kit::world::masonry::arabia::pane;

const WALLS: Colour = [174, 106, 80];
const ISTRIAN: Colour = [228, 220, 202];
const MARBLE: Colour = [238, 234, 224];
const PANTILES: Colour = [186, 104, 70];
const OAK: Colour = [128, 94, 62];
const PITCH: Colour = [70, 52, 40];
const HEMP: Colour = [204, 178, 124];
const SHIRT: Colour = [206, 196, 172];
const GILT: Colour = [214, 172, 72];

/// The floors over the level pads.
const FLOOR: f32 = 0.6;
/// The quays over the water, at the gate.
const QUAY: f32 = 1.4;
const BED: f32 = -4.;

/// A wall with a gable, seen from `+z` with the middle of its foot at the origin: half as wide as
/// `[half, eaves, ridge]` says, with a round arch `[wide, crown]` through it.
fn front(s: &mut Site, c: Colour, [half, eaves, ridge]: [f32; 3], hole: Option<[f32; 2]>, t: f32) {
    let v = Vec2::new;
    let mut line = vec![
        v(-half, 0.),
        v(-half, eaves),
        v(0., ridge),
        v(half, eaves),
        v(half, 0.),
    ];
    let mut solid = |x: f32, wide: f32, [lo, hi]: [f32; 2]| {
        let mid = Vec3::new(x, 0.5 * (lo + hi), 0.);
        s.m.collide(mid, Vec3::new(wide, hi - lo, t));
    };
    let above = if let Some([wide, crown]) = hole {
        let pier = half - 0.5 * wide;
        for side in [-1., 1.] {
            solid(side * (half - 0.5 * pier), pier, [0., eaves]);
        }
        solid(0., wide, [crown.min(eaves), eaves.max(crown)]);
        crown.max(eaves)
    } else {
        solid(0., 2. * half, [0., eaves]);
        eaves
    };
    for i in 0..3 {
        let [lo, hi] = [i, i + 1].map(|k| above + (ridge - above) * k as f32 / 3.);
        let wide = 2. * half * (ridge - 0.5 * (lo + hi)) / (ridge - eaves);
        solid(0., wide, [lo, hi]);
    }
    if let Some([wide, crown]) = hole {
        line.extend(arch(wide, crown, false, s.steps(8, 5, 3)));
    }
    s.with_finish(Finish::Brick, |s| {
        s.pierced(c, Vec3::ZERO, Vec2::X, &line, t);
    });
}

/// The rope walk: a nave between two rows of pillars, 317 m long along `x`, so that a ship's
/// cable could be laid in one piece.
pub(super) fn rope_walk(s: &mut Site) {
    const LONG: f32 = 316.;
    const HALF: f32 = 10.2;
    const NAVE: f32 = 4.7;
    let phase = s.phase.unwrap_or("great");
    let old = phase == "old";
    // Aisle walls, where the aisles' roofs meet the nave, the nave's eaves and its ridge.
    let [low, lean, eaves, ridge] = if old {
        [4.6, 6.4, 7.2, 9.9]
    } else {
        [8.2, 10., 12.1, 15.]
    };
    // Where the pillars end and the wall over them begins.
    let head = if old { lean - 1.1 } else { FLOOR + 6.6 };
    s.block(ISTRIAN, [0., 0., LONG + 1.2, 2. * HALF + 1.4], 0., FLOOR);
    s.with_finish(Finish::Stone, |s| {
        for side in [-1., 1.] {
            let z = side * (HALF - 0.4);
            brickwork(s, WALLS, [0., z, LONG, 0.8], FLOOR, low);
            s.block(ISTRIAN, [0., z, LONG + 0.2, 1.1], low - 0.35, low);
            // The nave's wall over the pillars.
            brickwork(s, WALLS, [0., side * NAVE, LONG, 0.6], head, eaves);
        }
        for side in [-1., 1.] {
            let at = Vec2::new(side * (0.5 * LONG - 0.4), 0.);
            fronting(s, at, Vec2::X * side, |s| {
                front(s, WALLS, [NAVE + 0.3, eaves, ridge], Some([3.8, 5.2]), 0.8);
                for k in [-1., 1.] {
                    let [near, far] = [k * NAVE, k * HALF];
                    let end = [(near, 0.), (near, lean - 0.2), (far, low), (far, 0.)];
                    s.pierced(WALLS, Vec3::ZERO, Vec2::X, &end.map(Vec2::from), 0.8);
                    let mid = Vec3::new(0.5 * (near + far), 0.5 * low, 0.);
                    s.m.collide(mid, Vec3::new(HALF - NAVE, low, 0.8));
                }
                let round = arch(1.5, 1.5, false, s.steps(8, 5, 3));
                s.relief(
                    NIGHT,
                    Vec3::new(0., eaves - 1.9, 0.4),
                    Vec2::Y,
                    &round,
                    0.06,
                );
            });
        }
    });
    aisle_roofs(s, 0.5 * LONG + 0.4, [NAVE + 0.3, HALF + 0.6], [lean, low]);
    s.with_finish(Finish::RoofTile, |s| {
        tiled(
            s,
            PANTILES,
            [0., 0., LONG, 2. * NAVE + 0.6],
            eaves,
            ridge - eaves,
        );
    });
    let n = 42;
    let pitch = LONG / n as f32;
    let along = |i: usize| (i as f32 + 0.5) * pitch - 0.5 * LONG;
    if s.near() {
        for i in 0..n {
            for side in [-1., 1.] {
                let out = Vec2::Y * side;
                let wall = Vec2::new(along(i), side * HALF);
                let light = [1.5, if old { 1.6 } else { 2.6 }];
                pane(
                    &mut s.0,
                    NIGHT,
                    point(wall, low - light[1] - 0.9),
                    out,
                    light,
                );
                let high = Vec2::new(along(i), side * (NAVE + 0.3));
                if !old {
                    pane(&mut s.0, NIGHT, point(high, lean + 0.6), out, [1.4, 1.]);
                }
            }
        }
    }
    let sides = s.steps(10, 6, 4);
    for i in 0..n - 1 {
        let x = along(i) + 0.5 * pitch;
        for side in [-1., 1.] {
            let p = Vec2::new(x, side * NAVE);
            if old {
                s.block(OAK, [p.x, p.y, 0.45, 0.45], FLOOR, head);
            } else {
                let shaft = [(0.52, FLOOR), (0.46, head - 0.6)];
                s.post(WALLS, p, &shaft, sides);
                s.block(ISTRIAN, [p.x, p.y, 1.3, 1.3], head - 0.6, head);
            }
        }
    }
    if phase == "show" {
        show(s, LONG);
    } else {
        ropes(s, LONG);
    }
}

/// The lean-to roofs over the two aisles, from the nave's wall down past the outer walls.
fn aisle_roofs(s: &mut Site, half: f32, [near, far]: [f32; 2], [top, foot]: [f32; 2]) {
    s.with_finish(Finish::RoofTile, |s| {
        for side in [-1., 1.] {
            let ridge = |x: f32| Vec3::new(x, top, side * near);
            let eave = |x: f32| Vec3::new(x, foot, side * far);
            let up = Vec3::new(0., 1., 0.3 * side);
            let quad = [ridge(-half), ridge(half), eave(half), eave(-half)];
            face(s.m.part(PANTILES), &quad, up);
            face(s.m.part(PANTILES), &quad.map(|p| p - Vec3::Y * 0.25), -up);
            let lip = |x: f32| eave(x) - Vec3::Y * 0.25;
            let edge = [eave(-half), eave(half), lip(half), lip(-half)];
            face(s.m.part(PANTILES), &edge, Vec3::Z * side);
            for k in 0..3 {
                let t = (k as f32 + 0.5) / 3.;
                let mid = ridge(0.).lerp(eave(0.), t);
                let size = Vec3::new(2. * half, (top - foot) / 3. + 0.2, (far - near) / 3.);
                s.m.collide(mid, size);
            }
        }
    });
}

/// Yarn on its posts the whole length of the nave, coils of cable, and the men who lay it.
fn ropes(s: &mut Site, long: f32) {
    if !s.near() {
        return;
    }
    let end = 0.5 * long - 14.;
    for z in [-2.6, 2.6] {
        for i in 0..s.steps(24, 12, 0) {
            let x = 2. * end * (i as f32 / (s.steps(24, 12, 1) - 1) as f32 - 0.5);
            s.block(OAK, [x, z, 0.16, 0.16], FLOOR, FLOOR + 1.1);
            s.block(OAK, [x, z, 0.14, 1.5], FLOOR + 1.1, FLOOR + 1.22);
        }
        for k in [-0.5, 0., 0.5] {
            let a = Vec3::new(-end, FLOOR + 1.28, z + k);
            s.rod(HEMP, a, Vec3::new(end, FLOOR + 1.28, z + k), 0.05);
        }
        // The wheel that twists the strands.
        for side in [-1., 1.] {
            let hub = Vec3::new(side * (end + 1.), FLOOR + 1.3, z);
            s.block(OAK, [hub.x, z, 0.5, 1.9], FLOOR, FLOOR + 0.3);
            for j in 0..8 {
                let [a, b] = [j, j + 1].map(|j| {
                    let p = 1.05 * radial(j, 8);
                    hub + Vec3::new(0., p.x, p.y)
                });
                s.rod(OAK, a, b, 0.07);
                s.rod(OAK, hub, a, 0.04);
            }
        }
    }
    for i in 0..s.steps(22, 10, 0) {
        let x = (i as f32 + 0.5) * 13.7 - 0.5 * long;
        let z = 7.4 * if i % 3 == 0 { -1. } else { 1. };
        if x > 0.5 * long - 3. {
            break;
        }
        let r = 0.9 + 0.35 * spread(i * 7 + 3);
        s.roundel(
            HEMP,
            [x, z],
            &[
                (r, FLOOR),
                (r, FLOOR + 0.8),
                (0.4 * r, FLOOR + 0.8),
                (0.4 * r, FLOOR + 0.3),
            ],
        );
    }
    for i in 0..s.steps(14, 0, 0) {
        let x = (spread(i * 11 + 5) - 0.5) * 2. * end;
        let z = [-1.4, 1.4][i % 2];
        s.figure([SHIRT, PITCH][i % 3 / 2], Vec2::new(x, z), FLOOR, 1.7);
    }
}

/// White partitions with something modern in each room.
fn show(s: &mut Site, long: f32) {
    if !s.near() {
        return;
    }
    const PAINTS: [Colour; 4] = [
        [214, 62, 54],
        [44, 108, 178],
        [238, 190, 48],
        [60, 150, 104],
    ];
    let rooms = 12;
    for i in 0..rooms {
        let x = ((i as f32 + 0.5) / rooms as f32 - 0.5) * long;
        let side = [-1., 1.][i % 2];
        s.block(WHITE, [x - 11., side * 6.4, 0.3, 5.4], FLOOR, FLOOR + 3.6);
        s.block(WHITE, [x, -side * 9., 9., 0.3], FLOOR, FLOOR + 3.);
        let c = PAINTS[i % 4];
        let p = Vec2::new(x, side * 6.8);
        match i % 3 {
            0 => {
                let ball = [(0.3, 0.6), (1.1, 1.1), (1.5, 2.1), (1.1, 3.1), (0., 3.6)];
                s.roundel(c, p.into(), &ball);
            }
            1 => s.placed(p, 0.5, |s| {
                s.block(c, [0., 0., 1.8, 1.8], FLOOR, FLOOR + 1.8);
                s.block(
                    PAINTS[(i + 1) % 4],
                    [0.2, 0.1, 1., 1.],
                    FLOOR + 1.8,
                    FLOOR + 2.8,
                );
            }),
            _ => {
                s.taper(c, [p.x, p.y, 2.6, 2.6], FLOOR, FLOOR + 3.4, [0.1, 0.1]);
            }
        }
        s.figure(
            [DARK, SHIRT][i % 2],
            Vec2::new(x + 3., side * 5.4),
            FLOOR,
            1.7,
        );
    }
}

/// The New Arsenal's sheds: seventeen gables in a row along `x`, open at `+z` toward the dock.
pub(super) fn sheds(s: &mut Site) {
    const N: usize = 17;
    const PITCH_M: f32 = 21.1;
    const DEEP: f32 = 41.;
    let long = N as f32 * PITCH_M;
    let busy = s.phase == Some("galleys");
    s.block(ISTRIAN, [0., 0., long + 1.6, DEEP + 1.6], 0., FLOOR);
    let half = 0.5 * PITCH_M;
    let [eaves, ridge] = [8.6, 14.2];
    for i in 0..N {
        let x = (i as f32 + 0.5) * PITCH_M - 0.5 * long;
        s.with_finish(Finish::Stone, |s| {
            for (side, hole) in [(1., Some([16.4, 11.])), (-1., None)] {
                let at = Vec2::new(x, side * (0.5 * DEEP - 0.6));
                fronting(s, at, Vec2::Y * side, |s| {
                    front(s, WALLS, [half, eaves, ridge], hole, 1.2);
                    if s.near() && hole.is_some() {
                        s.block(ISTRIAN, [0., 0.65, 0.9, 0.3], 10.9, 12.1);
                    }
                });
            }
        });
        let roof = [x, 0., PITCH_M, DEEP - 0.6];
        s.with_finish(Finish::RoofTile, |s| {
            tiled(s, PANTILES, roof, eaves + 0.35, ridge - eaves);
        });
    }
    // Pillars between the bays, and the arcade wall that they carry.
    for i in 0..=N {
        let x = (i as f32 * PITCH_M - 0.5 * long).clamp(-0.5 * long + 0.5, 0.5 * long - 0.5);
        s.with_finish(Finish::Stone, |s| {
            let inner = DEEP - 2.4;
            if i == 0 || i == N {
                brickwork(s, WALLS, [x, 0., 1., inner], FLOOR, eaves);
                return;
            }
            brickwork(s, WALLS, [x, 0., 1., inner], 6.4, eaves + 0.3);
            for k in 0..s.steps(4, 4, 2) {
                let z = inner * ((k as f32 + 0.5) / s.steps(4, 4, 2) as f32 - 0.5);
                brickwork(s, WALLS, [x, z, 1.3, 1.5], FLOOR, 6.4);
            }
        });
    }
    if !busy {
        return;
    }
    for i in 0..N {
        // Two in five stand empty: their galleys are at sea.
        let kind = [2, 0, 3, 1, 3][i % 5];
        let x = (i as f32 + 0.5) * PITCH_M - 0.5 * long;
        if kind < 3 {
            s.placed(Vec2::new(x - 3.4, -0.5), 0., |s| galley(s, kind));
            s.placed(Vec2::new(x + 4., -0.5), 0., |s| galley(s, (kind + 1) % 3));
        } else {
            s.block(OAK, [x, 0., 5., 30.], FLOOR, FLOOR + 0.3);
        }
        for k in 0..s.steps(3, 0, 0) {
            let z = (spread(i * 5 + k) - 0.5) * 32.;
            let p = Vec2::new(x + [0.2, 8.4, -8.][k], z);
            s.figure([SHIRT, HEMP, PITCH][(i + k) % 3], p, FLOOR, 1.7);
        }
    }
}

/// A light galley on its slip, 37 m long with its bow at `+z`: the ribs alone (0), planked (1), or
/// pitched and ready for the water (2).
fn galley(s: &mut Site, kind: usize) {
    const HALF: f32 = 18.5;
    let beam = |u: f32| 2.5 * (1. - u.abs().powf(2.6)).max(0.004).sqrt();
    let rail = |u: f32| FLOOR + 2.7 + 1.1 * u.abs().powi(3) + if u < 0. { 0.8 * u * u } else { 0. };
    let keel = |u: f32| FLOOR + 0.6 + 1.6 * u.abs().powi(5);
    // Points of one rib: the rail, the bilge, and the keel.
    let rib = |u: f32, side: f32| {
        let z = HALF * u;
        let b = beam(u);
        [
            Vec3::new(side * b, rail(u), z),
            Vec3::new(side * 0.8 * b, keel(u) + 0.5, z),
            Vec3::new(0., keel(u), z),
        ]
    };
    for i in 0..s.steps(9, 5, 2) {
        let z = 30. * ((i as f32 + 0.5) / s.steps(9, 5, 2) as f32 - 0.5);
        s.block(OAK, [0., z, 3.4, 0.5], FLOOR, FLOOR + 0.6);
    }
    let n = s.steps(18, 10, 5);
    let at = |i: usize| 2. * i as f32 / n as f32 - 1.;
    if kind == 0 && s.near() {
        for i in 1..n {
            for side in [-1., 1.] {
                let [a, b, c] = rib(at(i), side);
                s.rod(OAK, a, b, 0.11);
                s.rod(OAK, b, c, 0.11);
            }
        }
        for i in 0..n {
            s.rod(OAK, rib(at(i), 1.)[2], rib(at(i + 1), 1.)[2], 0.16);
        }
    } else {
        let c = if kind == 2 { PITCH } else { OAK };
        for i in 0..n {
            let (u, v) = (at(i), at(i + 1));
            for side in [-1., 1.] {
                let (a, b) = (rib(u, side), rib(v, side));
                face(
                    s.m.part(c),
                    &[a[0], b[0], b[1], a[1]],
                    Vec3::new(side, -0.1, 0.),
                );
                face(
                    s.m.part(c),
                    &[a[1], b[1], b[2], a[2]],
                    Vec3::new(side, -1., 0.),
                );
            }
            let drop = Vec3::Y * 0.5;
            let deck = [rib(u, -1.)[0], rib(u, 1.)[0], rib(v, 1.)[0], rib(v, -1.)[0]];
            face(s.m.part(HEMP), &deck.map(|p| p - drop), Vec3::Y);
            if kind == 2 && s.full() {
                for side in [-1., 1.] {
                    s.rod(GILT, rib(u, side)[0], rib(v, side)[0], 0.07);
                }
            }
        }
    }
    s.m.collide(Vec3::new(0., FLOOR + 1.6, 0.), Vec3::new(4.4, 2.2, 30.));
    for side in [-1., 1.] {
        s.m.collide(
            Vec3::new(0., FLOOR + 2.4, 16.6 * side),
            Vec3::new(2., 2.4, 3.4),
        );
    }
}

/// The water gate: two towers either side of the canal, which runs in along `+x`, and the land
/// gate in the wall on the `-z` side.
pub(super) fn gate(s: &mut Site) {
    let phase = s.phase.unwrap_or("lions");
    let late = phase == "lions";
    let magna = phase != "walls";
    let high = if late { 21. } else { 14. };
    s.with_finish(Finish::Stone, |s| {
        for side in [-1., 1.] {
            tower(s, Vec2::new(5., side * 10.9), high, late && side < 0.);
            let [from, to] = if side < 0. { [22.4, 34.] } else { [13.6, 34.] };
            curtain(s, side * from, side * to);
        }
    });
    if magna {
        fronting(s, Vec2::new(4.6, -18.1), Vec2::NEG_X, porta_magna);
        bridge(s);
    } else {
        s.with_finish(Finish::Stone, |s| curtain(s, -13.6, -22.6));
    }
    if late {
        lions(s);
    }
}

/// A square brick tower with a string course and teeth.
fn tower(s: &mut Site, p: Vec2, high: f32, clock: bool) {
    let wide = 6.;
    s.block(ISTRIAN, [p.x, p.y, wide + 0.5, wide + 0.5], BED, QUAY + 0.9);
    brickwork(s, WALLS, [p.x, p.y, wide, wide], QUAY + 0.9, high);
    s.block(
        ISTRIAN,
        [p.x, p.y, wide + 0.5, wide + 0.5],
        high - 0.5,
        high,
    );
    s.block(
        ISTRIAN,
        [p.x, p.y, wide + 0.3, wide + 0.3],
        0.55 * high,
        0.55 * high + 0.3,
    );
    s.teeth(WALLS, [p.x, p.y, wide, wide], high, 1.5);
    for out in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
        for y in [0.36, 0.72] {
            let at = point(p + out * 0.5 * wide, y * high);
            pane(&mut s.0, NIGHT, at, out, [0.9, 1.7]);
        }
    }
    if clock {
        let at = Vec3::new(p.x - 0.5 * wide, 0.62 * high, p.y);
        let face_of = |r: f32| -> Vec<Vec2> { (0..12).map(|i| r * radial(i, 12)).collect() };
        s.relief(ISTRIAN, at, Vec2::NEG_X, &face_of(1.2), 0.14);
        s.relief(GLASS, at, Vec2::NEG_X, &face_of(0.95), 0.2);
        let way = Vec3::new(-0.24, 0., 0.);
        s.rod(GILT, at + way, at + way + Vec3::new(0., 0.7, 0.2), 0.05);
        s.rod(GILT, at + way, at + way + Vec3::new(0., 0.1, -0.5), 0.05);
    }
}

/// The Arsenal's wall with its teeth, along `z`.
fn curtain(s: &mut Site, from: f32, to: f32) {
    let top = 9.4;
    let mid = 0.5 * (from + to);
    brickwork(s, WALLS, [5., mid, 1.1, (to - from).abs()], BED, top);
    s.block(
        ISTRIAN,
        [5., mid, 1.4, (to - from).abs()],
        top - 0.4,
        top - 0.1,
    );
    s.merlons(
        WALLS,
        [Vec2::new(4.7, from), Vec2::new(4.7, to)],
        top,
        2.1,
        [1.2, 1.3, 0.45],
    );
}

/// The land gate of about 1460: a triumphal arch with paired columns, the winged lion of Saint
/// Mark over it, and a statue on the gable. It looks along `+z`.
fn porta_magna(s: &mut Site) {
    let y = |h: f32| QUAY + h;
    s.with_finish(Finish::Stone, |s| {
        s.block(ISTRIAN, [0., 0., 9., 2.4], BED, y(0.3));
        for side in [-1., 1.] {
            brickwork(s, WALLS, [side * 3.9, -0.3, 1.8, 1.2], y(0.3), y(9.6));
            for x in [2.35, 3.45] {
                let p = Vec2::new(side * x, 0.75);
                s.block(MARBLE, [p.x, p.y, 0.95, 0.95], y(0.3), y(1.3));
                s.post(
                    MARBLE,
                    p,
                    &[(0.34, y(1.3)), (0.29, y(5.7))],
                    s.steps(12, 8, 5),
                );
                s.taper(MARBLE, [p.x, p.y, 0.6, 0.6], y(5.7), y(6.3), [0.95, 0.95]);
            }
        }
        let c = Vec2::new(0., -0.3);
        s.bay(ISTRIAN, c, y(0.3), [3.2, y(5.4), y(6.3)], [2.8, 1.2], false);
        s.block(MARBLE, [0., 0.1, 8.9, 2.4], y(6.3), y(7.2));
        s.block(ISTRIAN, [0., 0.1, 9.4, 2.7], y(7.2), y(7.5));
        s.block(ISTRIAN, [0., -0.2, 6.2, 1.4], y(7.5), y(11.));
        s.block(MARBLE, [0., -0.1, 6.7, 1.8], y(11.), y(11.4));
        s.taper(MARBLE, [0., -0.1, 6.7, 1.8], y(11.4), y(13.), [0.1, 1.8]);
        s.figure(MARBLE, Vec2::new(0., -0.1), y(12.9), 2.1);
    });
    let k = 1.25;
    let shape = |line: &[(f32, f32)]| -> Vec<Vec2> {
        line.iter()
            .map(|&(x, y)| k * Vec2::new(x - 1.6, y))
            .collect()
    };
    let at = Vec3::new(0., y(7.75), 0.5);
    // The lion walks to the left with one paw on the book.
    let lion = shape(&[
        (0.2, 0.),
        (0.45, 0.),
        (0.6, 0.6),
        (0.95, 0.75),
        (1., 0.),
        (1.3, 0.),
        (1.35, 0.75),
        (2.1, 0.8),
        (2.2, 0.),
        (2.55, 0.),
        (2.5, 0.6),
        (2.9, 0.),
        (3.15, 0.),
        (2.85, 0.9),
        (2.7, 1.35),
        (1.2, 1.4),
        (0.95, 2.),
        (0.5, 2.15),
        (0.1, 1.85),
        (0.05, 1.4),
        (0.4, 1.1),
    ]);
    let wing = shape(&[
        (1.1, 1.2),
        (1.6, 1.15),
        (2.9, 2.2),
        (2.3, 2.15),
        (1.7, 2.35),
        (1.2, 1.9),
    ]);
    if s.near() {
        s.relief(MARBLE, at, Vec2::Y, &lion, 0.22);
        s.relief(GILT, at, Vec2::Y, &wing, 0.32);
        let book = shape(&[(-0.15, 0.), (0.3, 0.), (0.3, 0.75), (-0.15, 0.75)]);
        s.relief(MARBLE, at, Vec2::Y, &book, 0.3);
    }
}

/// The wooden bridge over the canal before the towers.
fn bridge(s: &mut Site) {
    const X: f32 = -5.;
    let deck = |t: f32| QUAY + 0.2 + 2.7 * (1. - t * t);
    let n = s.steps(14, 8, 6);
    let at = |i: usize| 2. * i as f32 / n as f32 - 1.;
    for i in 0..n {
        let (a, b) = (at(i), at(i + 1));
        let y = deck(0.5 * (a + b));
        s.block(OAK, [X, 5.05 * (a + b), 3.4, 10.1 * (b - a)], y - 0.45, y);
        for side in [-1.6, 1.6] {
            let rail = |t: f32| Vec3::new(X + side, deck(t) + 1.1, 10.1 * t);
            s.rod(PITCH, rail(a), rail(b), 0.07);
            if s.near() {
                s.rod(PITCH, rail(a), rail(a) - Vec3::Y * 1.2, 0.06);
            }
        }
    }
    for side in [-1., 1.] {
        s.block(ISTRIAN, [X, side * 11.1, 4.4, 2.], BED, QUAY + 0.25);
    }
}

/// The terrace before the land gate, with statues on its piers, and the lions brought from Greece
/// in 1687.
fn lions(s: &mut Site) {
    let (back, front) = (3.6, -3.4);
    let mid = -18.1;
    let half = 5.2;
    s.block(ISTRIAN, [0.1, mid, 7., 2. * half], BED, QUAY + 0.35);
    for z in [mid - half + 0.4, mid + half - 0.4] {
        for x in [back - 1.2, 0.2, front + 0.4] {
            s.block(ISTRIAN, [x, z, 0.8, 0.8], QUAY, QUAY + 1.9);
            s.figure(MARBLE, Vec2::new(x, z), QUAY + 1.9, 1.9);
        }
        for side in [-1., 1.] {
            let x = 0.2 + side * 1.5;
            for y in [0.7, 1.05, 1.4] {
                let rail = |k: f32| Vec3::new(x + k, QUAY + y, z);
                s.rod(PITCH, rail(-1.1), rail(1.1), 0.05);
            }
        }
    }
    for side in [-1., 1.] {
        let z = mid + side * 1.6;
        s.block(ISTRIAN, [front + 0.4, z, 0.7, 0.7], QUAY, QUAY + 1.9);
        s.figure(MARBLE, Vec2::new(front + 0.4, z), QUAY + 1.9, 1.9);
    }
    sitting(s, Vec2::new(0.4, mid - half - 2.), 3.1);
    lying(s, Vec2::new(-0.2, mid + half + 1.7), 1.5);
    lying(s, Vec2::new(-0.2, mid - half - 4.6), 1.);
}

/// The lion from Piraeus, which sits up `h` tall and looks along `-x`.
fn sitting(s: &mut Site, p: Vec2, h: f32) {
    let lo = QUAY + 1.3;
    s.block(ISTRIAN, [p.x, p.y, 2.6, 1.7], BED, lo);
    let v = |x: f32, y: f32| Vec3::new(p.x + x * h, lo + y * h, p.y);
    s.loft(MARBLE, v(0.16, 0.), v(-0.1, 0.72), Vec2::new(0.36, 0.3) * h);
    s.roundel(
        MARBLE,
        [p.x + 0.2 * h, p.y],
        &[
            (0.22 * h, lo),
            (0.24 * h, lo + 0.18 * h),
            (0.1 * h, lo + 0.42 * h),
        ],
    );
    for z in [-0.1, 0.1] {
        s.block(
            MARBLE,
            [p.x - 0.18 * h, p.y + z * h, 0.1 * h, 0.09 * h],
            lo,
            lo + 0.5 * h,
        );
    }
    let head = [
        (0.13, 0.62),
        (0.19, 0.74),
        (0.18, 0.88),
        (0.09, 0.99),
        (0., 1.),
    ];
    let head = head.map(|(r, y)| (r * h, lo + y * h));
    s.roundel(MARBLE, [p.x - 0.12 * h, p.y], &head);
    s.block(
        MARBLE,
        [p.x - 0.32 * h, p.y, 0.12 * h, 0.14 * h],
        lo + 0.7 * h,
        lo + 0.83 * h,
    );
}

/// A lion lying down, `h` tall at the head, that looks along `-x`.
fn lying(s: &mut Site, p: Vec2, h: f32) {
    let lo = QUAY + 1.;
    s.block(ISTRIAN, [p.x, p.y, 2.2 * h, 1.1 * h], BED, lo);
    s.taper(
        MARBLE,
        [p.x + 0.2 * h, p.y, 1.5 * h, 0.6 * h],
        lo,
        lo + 0.6 * h,
        [1.2 * h, 0.3 * h],
    );
    for z in [-0.22, 0.22] {
        s.block(
            MARBLE,
            [p.x - 0.7 * h, p.y + z * h, 0.6 * h, 0.16 * h],
            lo,
            lo + 0.18 * h,
        );
    }
    let head = [(0.2, 0.4), (0.28, 0.62), (0.24, 0.86), (0., 1.)];
    let head = head.map(|(r, y)| (r * h, lo + y * h));
    s.roundel(MARBLE, [p.x - 0.5 * h, p.y], &head);
}
