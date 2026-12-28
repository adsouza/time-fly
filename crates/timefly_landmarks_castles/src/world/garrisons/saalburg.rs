//! The Saalburg, a cohort's fort on the Roman frontier in Germany, and the only one that was built
//! up again. `+x` runs along the front gate's road, a little east of south; `+z` is west.
use super::*;
use timefly_landmarks_kit::world::masonry::arabia::pane;

const TURF: Colour = [112, 126, 72];
const MOSS: Colour = [96, 112, 66];
const ROAD: Colour = [172, 158, 130];
const QUARTZITE: Colour = [150, 140, 122];
const WASH: Colour = [226, 218, 200];
const JOINT: Colour = [150, 62, 48];
const TILES: Colour = [164, 84, 60];
const SLATE: Colour = [98, 100, 108];
const OAK: Colour = [104, 80, 56];

/// Half the fort's size on the survey, its rounded corners, and the ground inside.
const HALF: Vec2 = Vec2::new(111., 74.5);
const ROUND: f32 = 14.;
const FLOOR: f32 = 1.8;
/// The wall's top, where the walk behind it is, and the gates: `[along the side, half width]` on
/// the front, the west, the back and the east.
const TOP: f32 = FLOOR + 4.6;
const WALK: f32 = FLOOR + 3.1;
const GATES: [[f32; 2]; 4] = [[-2.5, 9.5], [38., 7.5], [2., 7.5], [35., 7.5]];

/// What stands: the garrison's fort, what the forest took back, the Kaiser's building site, and
/// the fort today.
#[derive(Clone, Copy, PartialEq)]
enum Now {
    Manned,
    Ruin,
    Works,
    Museum,
}

pub(super) fn fort(s: &mut Site) {
    let now = match s.phase {
        Some("manned") => Now::Manned,
        Some("ruin") => Now::Ruin,
        Some("works") => Now::Works,
        _ => Now::Museum,
    };
    let sides = quarters(HALF, GATES, ROUND, s.steps(8, 5, 3));
    ground(s, &sides, now);
    if now == Now::Ruin {
        ruin(s, &sides);
        return;
    }
    let c = if now == Now::Manned { WASH } else { QUARTZITE };
    for (i, side) in sides.iter().enumerate() {
        // In 1900 the back half still waits for its wall.
        if now == Now::Works && i == 1 {
            swath(
                s,
                c,
                side,
                &[
                    [-1.6, FLOOR],
                    [-1.6, FLOOR + 1.6],
                    [0., FLOOR + 1.6],
                    [0., FLOOR],
                ],
                true,
            );
            continue;
        }
        wall(s, c, side, now);
    }
    for (i, out) in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y]
        .into_iter()
        .enumerate()
    {
        let [along, wide] = GATES[i];
        let p = HALF * out + out.perp().abs() * along;
        let low = now == Now::Works && i == 1;
        fronting(s, p, out, |s| gate(s, c, wide, i == 0, low));
    }
    if now == Now::Works {
        building_site(s);
        return;
    }
    principia(s, now);
    granary(s, now);
    commander(s, now);
    workshop(s, now);
    barracks(s, now);
    if now == Now::Museum {
        // Old trees on the lawn at the back.
        for i in 0..s.steps(16, 16, 8) {
            let p = Vec2::new(
                -92. + 62. * spread(i * 13 + 7),
                104. * (spread(i * 29 + 2) - 0.5),
            );
            if p.y.abs() > 9. {
                s.tree(p, FLOOR - 0.1, 10. + 7. * spread(i * 5));
            }
        }
    }
}

/// The turf inside, its roads, the two ditches, and the ways over them.
fn ground(s: &mut Site, sides: &[Course; 4], now: Now) {
    let ring: Vec<Vec2> = quarters(HALF, [[0., 0.]; 4], ROUND, s.steps(8, 5, 3))
        .iter()
        .flat_map(|side| side[1..side.len() - 1].iter().map(|q| q.0))
        .collect();
    s.polygon(TURF, &ring, 0., FLOOR);
    // Two ditches cut like a V, and the bank that falls away outside.
    let deep = if now == Now::Ruin { 0.9 } else { 0.35 };
    let ditch = [
        [0., FLOOR],
        [1.2, FLOOR],
        [5., deep],
        [8.8, FLOOR],
        [10.4, FLOOR],
        [14.2, deep],
        [18., FLOOR],
        [20.5, FLOOR],
        [30., 0.],
    ];
    for side in sides {
        swath(s, TURF, side, &ditch, false);
    }
    for (i, out) in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y]
        .into_iter()
        .enumerate()
    {
        let [along, wide] = GATES[i];
        let p = HALF * out + out.perp().abs() * along;
        let over = [(p - out.perp() * wide, out), (p + out.perp() * wide, out)];
        let shape = [[-0.5, 0.], [-0.5, FLOOR], [20.5, FLOOR], [30., 0.]];
        swath(s, TURF, &over, &shape, true);
        let road = [(p - out.perp() * 3., out), (p + out.perp() * 3., out)];
        let shape = [
            [-0.5, FLOOR],
            [-0.5, FLOOR + 0.06],
            [20.5, FLOOR + 0.06],
            [29.4, 0.2],
        ];
        if now != Now::Ruin {
            swath(s, ROAD, &road, &shape, false);
        }
    }
    if now == Now::Ruin {
        return;
    }
    let y = [FLOOR - 0.2, FLOOR + 0.06];
    // The road along the front of the headquarters, the one to the front gate, and to the back.
    s.block(ROAD, [36.5 + 14., 0., 6., 148.], y[0], y[1]);
    s.block(ROAD, [82., -2.5, 57., 6.], y[0], y[1]);
    s.block(ROAD, [-66., 2., 90., 5.], y[0], y[1]);
    for z in [-63., 63.] {
        s.block(ROAD, [0., z, 196., 4.], y[0], y[1]);
    }
}

/// The stone wall with a bank of earth behind it, and its teeth.
fn wall(s: &mut Site, c: Colour, side: &Course, now: Now) {
    let stone = [[-1.6, FLOOR], [-1.6, TOP], [0., TOP], [0., FLOOR]];
    s.with_finish(Finish::Stone, |s| swath(s, c, side, &stone, true));
    let bank = [[-8., FLOOR], [-3.6, WALK], [-1.6, WALK], [-1.6, FLOOR]];
    swath(s, TURF, side, &bank, true);
    toothed(s, c, side, [-0.3, TOP], [1.1, 1.1, 0.6]);
    if now == Now::Manned && s.near() {
        // Lines painted over the plaster, to look like great blocks.
        for y in [FLOOR + 1.5, FLOOR + 3., TOP - 0.12] {
            swath(
                s,
                JOINT,
                side,
                &[[0., y + 0.1], [0.03, y + 0.1], [0.03, y]],
                false,
            );
        }
    }
}

/// Two square towers and the way between them, or two under a pillar at the front gate. `+z` is
/// outward and the wall's face is at 0.
fn gate(s: &mut Site, c: Colour, wide: f32, double: bool, low: bool) {
    let deep = 7.;
    let mid = 0.9 - 0.5 * deep;
    let high = if low { FLOOR + 2.2 } else { FLOOR + 8.4 };
    let tower = wide - if double { 4.6 } else { 2.1 };
    s.with_finish(Finish::Stone, |s| {
        for side in [-1., 1.] {
            let x = side * (wide + 0.4 - 0.5 * tower);
            s.block(c, [x, mid, tower, deep], 0., high);
            if low {
                continue;
            }
            s.block(c, [x, mid, tower + 0.4, deep + 0.4], high - 0.5, high - 0.2);
            s.teeth(c, [x, mid, tower, deep], high, 1.9);
            for z in [mid - 0.5 * deep, mid + 0.5 * deep] {
                let out = Vec2::new(0., (z - mid).signum());
                for u in [-0.24, 0.24] {
                    let p = point(Vec2::new(x + u * tower, z), FLOOR + 5.4);
                    pane(&mut s.0, NIGHT, p, out, [0.8, 1.6]);
                }
            }
        }
        if low {
            return;
        }
        let half = wide + 0.4 - tower;
        let bays: &[f32] = if double { &[-1., 1.] } else { &[0.] };
        let span = 2. * half / bays.len() as f32;
        for &k in bays {
            let p = Vec2::new(0.5 * k * span, mid);
            let way = [span - 0.7, FLOOR + 4.1, FLOOR + 5.2];
            s.bay(c, p, FLOOR, way, [0.7, deep - 1.6], false);
        }
        let walk = [0., mid + 0.5 * deep - 1.1, 2. * half, 0.6];
        s.block(c, walk, FLOOR + 5.2, FLOOR + 6.);
        let ends = [Vec2::new(-half, walk[1]), Vec2::new(half, walk[1])];
        if s.near() {
            s.merlons(c, ends, FLOOR + 6., 1.9, [1.1, 0.9, 0.6]);
        }
    });
}

/// A house with plaster walls, a red foot and a roof of tiles: its ridge runs along the longer
/// side.
fn house(s: &mut Site, roof: Colour, at: [f32; 4], eaves: f32, rise: f32) {
    let [x, z, l, w] = at;
    s.with_finish(Finish::Plaster, |s| {
        s.block(WASH, at, FLOOR - 0.2, FLOOR + eaves);
        s.block(JOINT, [x, z, l + 0.08, w + 0.08], FLOOR - 0.2, FLOOR + 0.9);
        s.ridged(WASH, [x, z, l, w], FLOOR + eaves, 0.9 * rise);
    });
    s.with_finish(Finish::RoofTile, |s| {
        tiled(s, roof, at, FLOOR + eaves, rise)
    });
}

/// Two slopes of tiles that stand out past the walls, open under the eaves.
fn tiled(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], y: f32, rise: f32) {
    let along = if l >= w { Vec2::X } else { Vec2::Y };
    let (long, half) = (0.5 * l.max(w) + 0.5, 0.5 * l.min(w));
    let out = (half + 0.7) / half;
    let p = Vec2::new(x, z);
    for side in [-1., 1.] {
        let across = along.perp() * side * half * out;
        let foot = y + rise * (1. - out);
        let ridge = |u: f32| point(p + along * u * long, y + rise);
        let eave = |u: f32| point(p + along * u * long + across, foot);
        let quad = [ridge(-1.), ridge(1.), eave(1.), eave(-1.)];
        let up = point(along.perp() * side, 1.);
        face(s.m.part(c), &quad, up);
        face(s.m.part(c), &quad.map(|q| q - Vec3::Y * 0.22), -up);
        let edge = [
            eave(-1.),
            eave(1.),
            eave(1.) - Vec3::Y * 0.22,
            eave(-1.) - Vec3::Y * 0.22,
        ];
        face(s.m.part(c), &edge, point(across, 0.));
        for u in [-1., 1.] {
            let end = [
                ridge(u),
                eave(u),
                eave(u) - Vec3::Y * 0.22,
                ridge(u) - Vec3::Y * 0.22,
            ];
            face(s.m.part(c), &end, point(along * u, 0.));
        }
    }
    let (l, w) = if l >= w {
        (2. * long, 2. * half)
    } else {
        (2. * half, 2. * long)
    };
    for (t, k) in [(0., 0.76), (0.34, 0.42), (0.67, 0.14)] {
        let size = if l >= w {
            Vec2::new(l, w * k)
        } else {
            Vec2::new(l * k, w)
        };
        s.m.collide(
            point(p, y + rise * (t + 0.167)),
            Vec3::new(size.x, rise / 3., size.y),
        );
    }
}

/// `n` small windows along the wall from `a` to `b` that looks along `out`.
fn lights(s: &mut Site, [a, b]: [Vec2; 2], out: Vec2, n: usize, y: f32, size: [f32; 2]) {
    if !s.near() {
        return;
    }
    for i in 0..n {
        let p = a.lerp(b, (i as f32 + 0.5) / n as f32) + out * 0.03;
        pane(&mut s.0, NIGHT, point(p, FLOOR + y), out, size);
    }
}

/// The headquarters: the hall along the front, a court with a well, and the shrine of the
/// standards at the back.
fn principia(s: &mut Site, now: Now) {
    // The hall where the men met, right across the front.
    house(s, TILES, [39., 1., 12., 42.], 7.4, 4.2);
    lights(
        s,
        [Vec2::new(45., -19.), Vec2::new(45., 21.)],
        Vec2::X,
        10,
        4.9,
        [1.2, 1.7],
    );
    lights(
        s,
        [Vec2::new(33., -19.), Vec2::new(33., 21.)],
        Vec2::NEG_X,
        10,
        5.4,
        [1.2, 1.4],
    );
    pane(
        &mut s.0,
        OAK,
        point(Vec2::new(45.1, 0.), FLOOR),
        Vec2::X,
        [3., 4.],
    );
    // Its porch.
    for z in [-3.2, 3.2] {
        s.roundel(QUARTZITE, [48.2, z], &[(0.4, FLOOR), (0.34, FLOOR + 4.)]);
    }
    s.block(WASH, [47., 0., 4., 7.6], FLOOR + 4., FLOOR + 4.6);
    s.with_finish(Finish::RoofTile, |s| {
        tiled(s, TILES, [47., 0., 4.4, 7.2], FLOOR + 4.6, 1.5)
    });
    // Rooms down both sides, and across the back with the shrine in the middle.
    for z in [-17., 19.] {
        house(s, TILES, [8., z, 49., 6.4], 3.6, 1.8);
    }
    house(s, TILES, [-11., 1., 9., 41.], 4., 2.4);
    house(s, TILES, [-12.5, 1., 13., 9.], 5.6, 2.8);
    // The walk round the court, on oak posts.
    let court = [[3., -13.], [31., -13.], [31., 15.], [3., 15.]].map(Vec2::from);
    for i in 0..4 {
        let (a, b) = (court[i], court[(i + 1) % 4]);
        let inward = -((a + b) * 0.5 - Vec2::new(17., 1.)).normalize();
        let n = s.steps(8, 5, 3);
        for k in 0..n {
            let p = a.lerp(b, k as f32 / n as f32) + inward * 3.;
            s.block(OAK, [p.x, p.y, 0.32, 0.32], FLOOR, FLOOR + 2.7);
        }
        let (u, v) = (a + inward * 3.4, b + inward * 3.4);
        let quad = [
            point(a, FLOOR + 3.7),
            point(b, FLOOR + 3.7),
            point(v, FLOOR + 2.7),
            point(u, FLOOR + 2.7),
        ];
        s.with_finish(Finish::RoofTile, |s| {
            for up in [Vec3::Y, Vec3::NEG_Y] {
                face(s.m.part(TILES), &quad, up);
            }
        });
        let mid = 0.5 * (a + b) + inward * 1.7;
        let size = (b - a).abs() + inward.abs() * 3.4;
        s.m.collide(point(mid, FLOOR + 3.2), Vec3::new(size.x, 0.6, size.y));
    }
    s.block(ROAD, [17., 1., 28., 28.], FLOOR - 0.1, FLOOR + 0.07);
    s.roundel(QUARTZITE, [21., 5.], &[(1.2, FLOOR), (1.2, FLOOR + 0.9)]);
    if now == Now::Manned && s.near() {
        // The standards stand outside the shrine.
        for z in [-1.4, 1., 3.4] {
            let p = Vec2::new(4.6, z);
            s.rod(OAK, point(p, FLOOR), point(p, FLOOR + 3.4), 0.06);
            s.block(JOINT, [p.x, p.y, 0.08, 0.9], FLOOR + 2.3, FLOOR + 3.1);
        }
    }
}

/// The granary: two roofs side by side over walls with buttresses.
fn granary(s: &mut Site, now: Now) {
    let c = if now == Now::Manned { WASH } else { QUARTZITE };
    s.with_finish(Finish::Stone, |s| {
        s.block(c, [81.5, -17.5, 26.5, 22.], FLOOR - 0.2, FLOOR + 4.8);
        if s.near() {
            for i in 0..6 {
                let x = 70.5 + 4.4 * i as f32;
                for z in [-28.9, -6.1] {
                    s.block(c, [x, z, 1., 1.], FLOOR - 0.2, FLOOR + 3.9);
                }
            }
        }
        for z in [-23., -12.] {
            s.ridged(c, [81.5, z, 26.5, 10.4], FLOOR + 4.8, 3.2);
        }
    });
    for z in [-23., -12.] {
        s.with_finish(Finish::RoofTile, |s| {
            tiled(s, SLATE, [81.5, z, 26.5, 10.4], FLOOR + 4.8, 3.6)
        });
        pane(
            &mut s.0,
            OAK,
            point(Vec2::new(68.2, z), FLOOR),
            Vec2::NEG_X,
            [2.2, 3.],
        );
    }
    lights(
        s,
        [Vec2::new(70., -28.5), Vec2::new(94., -28.5)],
        Vec2::NEG_Y,
        5,
        2.6,
        [0.5, 1.],
    );
}

/// The commander's house, round a court of its own.
fn commander(s: &mut Site, now: Now) {
    if now == Now::Museum {
        house(s, TILES, [60., 20.5, 21., 28.], 4.4, 3.6);
        house(s, TILES, [76., 12.6, 14., 12.], 4., 2.6);
        house(s, TILES, [75.5, 29.5, 9., 10.], 3.8, 2.4);
    } else {
        for at in [[66., 9.5, 34., 7.], [66., 31.5, 34., 7.]] {
            house(s, TILES, at, 4., 1.9);
        }
        for at in [[52.5, 20.5, 7., 15.], [79.5, 20.5, 7., 15.]] {
            house(s, TILES, at, 4., 1.9);
        }
    }
    lights(
        s,
        [Vec2::new(50., 35.), Vec2::new(70., 35.)],
        Vec2::Y,
        5,
        2.2,
        [0.9, 1.2],
    );
}

fn workshop(s: &mut Site, now: Now) {
    let high = if now == Now::Museum { 5.4 } else { 4.2 };
    house(s, TILES, [12., -51., 40., 15.], high, 3.8);
    house(s, TILES, [12., -35.5, 40., 14.], high, 3.6);
    lights(
        s,
        [Vec2::new(-7., -28.5), Vec2::new(31., -28.5)],
        Vec2::Y,
        8,
        2.,
        [1., 1.6],
    );
}

/// Long huts of ten rooms, one for eight men, with the centurion's at the end near the wall.
fn barracks(s: &mut Site, now: Now) {
    let mut hut = |x: f32, z: f32, long: f32, turn: f32| {
        s.placed(Vec2::new(x, z), turn, |s| {
            s.with_finish(Finish::Plaster, |s| {
                s.block(WASH, [0., 0.6, long, 7.4], FLOOR - 0.2, FLOOR + 2.7);
                s.ridged(WASH, [0., 0.6, long, 7.4], FLOOR + 2.7, 2.);
            });
            s.with_finish(Finish::RoofTile, |s| {
                tiled(s, SLATE, [0., 0., long, 8.8], FLOOR + 2.7, 2.5)
            });
            let n = s.steps((long / 3.9) as usize, (long / 6.) as usize, 0);
            for i in 0..n {
                let x = long * ((i as f32 + 0.5) / n as f32 - 0.5);
                s.block(OAK, [x, -4.3, 0.24, 0.24], FLOOR, FLOOR + 2.5);
                let p = Vec2::new(x + 1., -3.13);
                pane(&mut s.0, OAK, point(p, FLOOR), Vec2::NEG_Y, [1., 2.]);
            }
        });
    };
    let quarter = 0.5 * PI;
    for x in [78., 90.] {
        hut(x, -47.5, 30., quarter);
    }
    if now != Now::Manned {
        return;
    }
    hut(62., -47.5, 30., quarter);
    for x in [62., 76., 90.] {
        hut(x, 49., 22., quarter);
    }
    for i in 0..6 {
        let x = -96. + 13. * i as f32;
        for z in [-34., 34.] {
            hut(x, z, 48., quarter);
        }
    }
    for z in [36., 50.] {
        hut(12., z, 40., 0.);
    }
}

/// Low green banks where the wall was, and a wood over everything.
fn ruin(s: &mut Site, sides: &[Course; 4]) {
    for side in sides {
        let bank = [
            [-8., FLOOR],
            [-2.6, FLOOR + 1.7],
            [-0.8, FLOOR + 1.6],
            [1., FLOOR],
        ];
        swath(s, MOSS, side, &bank, true);
    }
    for (i, [x, z, l, w]) in [
        [39., 1., 12., 42.],
        [-11., 1., 9., 41.],
        [81.5, -17.5, 26., 22.],
        [66., 20.5, 34., 28.],
        [12., -43., 40., 30.],
    ]
    .into_iter()
    .enumerate()
    {
        for (u, v, l, w) in [
            (0., -0.5 * w, l, 1.4),
            (0., 0.5 * w, l, 1.4),
            (-0.5 * l, 0., 1.4, w),
            (0.5 * l, 0., 1.4, w),
        ] {
            let h = 0.5 + 0.7 * spread(i * 11 + f32::abs(u + v) as usize);
            s.taper(
                MOSS,
                [x + u, z + v, l + 1.4, w + 1.4],
                FLOOR - 0.1,
                FLOOR + h,
                [l, w],
            );
        }
    }
    let n = 150;
    for i in 0..n {
        let u = Vec2::new(spread(i * 13 + 7), spread(i * 31 + 3)) - 0.5;
        let p = u * 2. * Vec2::new(102., 66.);
        if i % 3 != 0 && !s.near() {
            continue;
        }
        s.tree(p, FLOOR - 0.2, 13. + 8. * spread(i * 7 + 1));
    }
}

/// The site in 1900: scaffolds at the headquarters, heaps of stone, and the old walls dug out.
fn building_site(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        for at in [
            [39., 1., 12., 42.],
            [-11., 1., 9., 41.],
            [81.5, -17.5, 26.5, 22.],
            [66., 20.5, 34., 28.],
        ] {
            let high = if at[0] == 39. { 3.4 } else { 0.8 };
            let door = [3., high];
            s.room(
                QUARTZITE,
                at,
                0.9,
                [FLOOR, FLOOR + high],
                [door, door, [0., 0.], [0., 0.]],
            );
        }
    });
    if s.near() {
        for i in 0..11 {
            let z = -22. + 4.6 * i as f32;
            for x in [31.2, 46.8] {
                let p = Vec2::new(x, z);
                s.rod(OAK, point(p, FLOOR), point(p, FLOOR + 6.6), 0.1);
            }
        }
        for x in [31.6, 46.4] {
            for y in [2.2, 4.4] {
                s.block(OAK, [x, 1., 1.3, 46.], FLOOR + y, FLOOR + y + 0.1);
            }
        }
    }
    for (i, [x, z]) in [
        [20., -40.],
        [26., 34.],
        [58., 44.],
        [-34., -20.],
        [-50., 26.],
    ]
    .into_iter()
    .enumerate()
    {
        let r = 3. + 1.6 * spread(i * 5);
        s.roundel(
            QUARTZITE,
            [x, z],
            &[
                (r, FLOOR - 0.1),
                (0.6 * r, FLOOR + 0.4 * r),
                (0., FLOOR + 0.55 * r),
            ],
        );
    }
    house(s, SLATE, [20., 50., 22., 8.], 3., 1.8);
}
