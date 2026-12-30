//! What stands in the White Tower's halls, and the lamps that light them.
use super::*;
use crate::world::knights::{self, Colours};
use crate::world::limbs::Stand;

const IRON: Colour = [64, 66, 70];
const STEEL: Colour = [148, 152, 156];
const CLOTH: Colour = [150, 40, 44];
const BLUE: Colour = [44, 62, 120];
const GOLD: Colour = [204, 160, 70];
const EMBER: Colour = [232, 120, 40];

pub(super) fn draw(s: &mut Site) {
    flight(s);
    let hearth = s.phase.is_none();
    match s.phase {
        None => kings_hall(s),
        Some("tudor") => store(s),
        _ => line_of_kings(s),
    }
    lamps(s, hearth);
}

/// The stair through the opening in the boards, and the rail round it.
fn flight(s: &mut Site) {
    let [x0, x1, z0, z1] = WELL;
    let wide = [x1 - 1.4, x1];
    let n = 16;
    let run = z1 + 0.8 - z0;
    for k in 0..n {
        let t = |k: usize| k as f32 / n as f32;
        let z = z1 + 0.8 - run * t(k + 1);
        let y = ENTRY + (UPPER - ENTRY) * t(k + 1);
        let (lo, hi) = (
            v3(wide[0], y - 0.3, z),
            v3(wide[1], y, z + run / n as f32 + 0.08),
        );
        solid_box(&mut s.m, OAK, lo, hi);
    }
    let up = |p: Vec3| p + Vec3::Y;
    let foot = v3(wide[0], ENTRY, z1 + 0.8);
    s.rod(OAK, up(foot), up(v3(wide[0], UPPER, z0)), 0.06);
    // Round the opening, but for the head of the stair.
    let ring = [
        v3(wide[0], UPPER, z0),
        v3(x0, UPPER, z0),
        v3(x0, UPPER, z1),
        v3(x1, UPPER, z1),
    ];
    for w in ring.windows(2) {
        let n = (w[0].distance(w[1]) / 1.4).ceil() as usize;
        for k in 0..=n {
            let p = w[0].lerp(w[1], k as f32 / n as f32);
            s.rod(OAK, p, up(p), 0.05);
        }
        for h in [0.55, 1.] {
            let lift = Vec3::Y * h;
            s.rod(OAK, w[0] + lift, w[1] + lift, 0.05);
        }
    }
}

/// A table on trestles, its long side along `z`, with a bench on each side.
fn table(s: &mut Site, at: Vec3, long: f32) {
    let half = v3(0.55, 0., long / 2.);
    let m = &mut s.m;
    solid_box(
        m,
        BEAMS,
        at - half + Vec3::Y * 0.78,
        at + half + Vec3::Y * 0.88,
    );
    for z in [-0.38, 0.38] {
        let c = at + Vec3::Z * z * long;
        deco_box(m, OAK, c - v3(0.4, 0., 0.06), c + v3(0.4, 0.78, 0.06));
    }
    for x in [-1., 1.] {
        let c = at + Vec3::X * x;
        let half = v3(0.17, 0., long / 2.);
        solid_box(m, OAK, c - half + Vec3::Y * 0.42, c + half + Vec3::Y * 0.5);
        for z in [-0.42, 0.42] {
            let c = c + Vec3::Z * z * long;
            deco_box(m, OAK, c - v3(0.14, 0., 0.05), c + v3(0.14, 0.42, 0.05));
        }
    }
    for k in 0..(long / 1.3) as usize {
        let z = at.z - long / 2. + 0.7 + 1.3 * k as f32;
        let x = at.x + if k % 2 == 0 { -0.28 } else { 0.28 };
        s.roundel(GOLD, [x, z], &[(0.05, at.y + 0.88), (0.09, at.y + 1.06)]);
    }
}

/// A chest with iron bands.
fn chest(s: &mut Site, at: Vec3) {
    let half = v3(0.35, 0., 0.65);
    solid_box(&mut s.m, OAK, at - half, at + half + Vec3::Y * 0.62);
    for z in [-0.45, 0., 0.45] {
        let c = at + Vec3::Z * z;
        deco_box(
            &mut s.m,
            IRON,
            c - v3(0.37, 0., 0.04),
            c + v3(0.37, 0.64, 0.04),
        );
    }
}

/// A barrel with iron hoops.
fn barrel(s: &mut Site, at: Vec3) {
    let y = |h: f32| at.y + h;
    let c = [at.x, at.z];
    let staves = [(0.3, y(0.)), (0.38, y(0.3)), (0.38, y(0.7)), (0.3, y(1.))];
    s.turn(BEAMS, c, &staves);
    for h in [0.24, 0.72] {
        s.roundel(IRON, c, &[(0.385, y(h)), (0.385, y(h + 0.06))]);
    }
}

/// A long banner on a wall, in two colours.
fn banner(s: &mut Site, wall: Wall, y: f32, [a, b]: [Colour; 2]) {
    let part = s.m.part(a);
    let edge = [[-0.6, 0.], [0.6, 0.], [0.6, -2.6], [0., -3.2], [-0.6, -2.6]];
    let out = point(wall.out, 0.);
    face(part, &edge.map(|[u, h]| wall.point(u, y + h, 0.1)), out);
    let mark = [[0., -0.7], [0.32, -1.25], [0., -1.8], [-0.32, -1.25]];
    face(
        s.m.part(b),
        &mark.map(|[u, h]| wall.point(u, y + h, 0.13)),
        out,
    );
    s.rod(
        OAK,
        wall.point(-0.75, y, 0.1),
        wall.point(0.75, y, 0.1),
        0.05,
    );
}

/// The spine's western face at `z`, and the outer wall's between two windows.
fn on_spine(s: &Site, z: f32) -> Wall {
    Wall::new([WEST[1], z], [-1., 0.], s.lod)
}

fn on_west(s: &Site, z: f32) -> Wall {
    Wall::new([WEST[0], z], [1., 0.], s.lod)
}

/// The king's hall upstairs with his chair on a step, his chamber, and stores by the door.
fn kings_hall(s: &mut Site) {
    for (k, z) in [-3.6, -2.4, -1.2].into_iter().enumerate() {
        barrel(s, v3(0.6, ENTRY, z));
        if k < 2 {
            barrel(s, v3(-0.4, ENTRY, z));
        }
    }
    table(s, v3(-7.4, ENTRY, 4.), 5.);
    for z in [0., 3., 6.] {
        chest(s, v3(EAST[1] - 0.6, ENTRY, z));
    }
    table(s, v3(8., ENTRY, 7.), 4.);
    // Upstairs.
    let x = -4.3;
    let y = UPPER;
    mass(s, BOARDS, [x - 3., x + 3.], [WEST_Z[0], -2.], [y, y + 0.35]);
    let seat = v3(x, y + 0.35, -4.);
    let m = &mut s.m;
    solid_box(m, OAK, seat - v3(0.5, 0., 0.4), seat + v3(0.5, 0.55, 0.4));
    solid_box(
        m,
        OAK,
        seat + v3(-0.5, 0.55, -0.45),
        seat + v3(0.5, 2.3, -0.3),
    );
    for side in [-0.5, 0.42] {
        solid_box(
            m,
            OAK,
            seat + v3(side, 0.55, -0.4),
            seat + v3(side + 0.08, 0.95, 0.4),
        );
    }
    deco_box(
        m,
        CLOTH,
        seat + v3(-0.4, 0.55, -0.3),
        seat + v3(0.4, 0.66, 0.36),
    );
    s.roundel(GOLD, [x, -4.38], &[(0.18, y + 2.65), (0., y + 3.)]);
    let north = Wall::new([x, WEST_Z[0]], [0., 1.], s.lod);
    banner(s, north, y + 6.8, [CLOTH, GOLD]);
    table(s, v3(-7.6, y, 8.), 9.);
    for (k, z) in [0., 5.86, 11.74, 17.6].into_iter().enumerate() {
        let c = if k % 2 == 0 {
            [CLOTH, GOLD]
        } else {
            [BLUE, GOLD]
        };
        banner(s, on_west(s, z), y + 5.6, c);
    }
    for z in [-1.6, 8., 16.] {
        banner(s, on_spine(s, z), y + 8., [CLOTH, GOLD]);
    }
    bed(s, v3(5.4, y, -2.6));
    fireplace(s, v3(EAST[1], y, 11.4));
    chest(s, v3(4.6, y, 9.));
}

/// A bed with posts and hangings.
fn bed(s: &mut Site, at: Vec3) {
    const SHEET: Colour = [222, 214, 196];
    let m = &mut s.m;
    let half = v3(1., 0., 1.15);
    solid_box(m, OAK, at - half, at + half + Vec3::Y * 0.4);
    let (lo, hi) = (
        at - half * 0.94 + Vec3::Y * 0.4,
        at + half * 0.94 + Vec3::Y * 0.65,
    );
    deco_box(m, CLOTH, lo, hi);
    let pillow = at + v3(-0.7, 0.65, 0.);
    deco_box(
        m,
        SHEET,
        pillow - v3(0.2, 0., 0.7),
        pillow + v3(0.2, 0.16, 0.7),
    );
    for x in [-1., 1.] {
        for z in [-1.15, 1.15] {
            let foot = at + v3(x, 0., z);
            s.rod(OAK, foot, foot + Vec3::Y * 2.4, 0.06);
        }
    }
    let m = &mut s.m;
    solid_box(
        m,
        BLUE,
        at - half * 1.06 + Vec3::Y * 2.4,
        at + half * 1.06 + Vec3::Y * 2.65,
    );
    deco_box(
        m,
        BLUE,
        at + v3(-1.02, 0.4, -1.15),
        at + v3(-0.96, 2.4, 1.15),
    );
}

/// A hearth in the eastern wall, lit.
fn fireplace(s: &mut Site, at: Vec3) {
    let wall = Wall::new([at.x, at.z], [-1., 0.], s.lod);
    let mouth = Opening::new(0., 1.8, at.y, at.y + 2., Head::Round);
    wall.pane(s.m.part(VOID), mouth, 0.04);
    wall.frame(s.m.part(RAG), mouth, 0.35, 0.3);
    for (k, u) in [-0.4, 0., 0.4].into_iter().enumerate() {
        let (a, b) = (
            wall.point(u - 0.35, at.y + 0.12, 0.3),
            wall.point(u + 0.3, at.y + 0.2, 0.3),
        );
        s.rod(OAK, a, b, 0.08);
        let tall = [0.7, 1., 0.6][k];
        let foot = |du: f32| wall.point(u + du, at.y + 0.15, 0.22);
        let flame = [
            foot(-0.2),
            foot(0.2),
            wall.point(u, at.y + 0.15 + tall, 0.22),
        ];
        face(s.m.part(EMBER), &flame, Vec3::NEG_X);
    }
}

/// Pikes that lean in a rack along the spine, from `z[0]` to `z[1]`.
fn pikes(s: &mut Site, y: f32, z: [f32; 2]) {
    let x = WEST[1];
    let n = s.steps(14, 6, 0);
    for k in 0..n {
        let at = z[0] + (z[1] - z[0]) * (k as f32 + 0.5) / n as f32;
        let (foot, head) = (v3(x - 0.9, y, at), v3(x - 0.15, y + 4.6, at));
        s.rod(BEAMS, foot, head, 0.03);
        s.rod(STEEL, head, head + v3(0.03, 0.35, 0.), 0.025);
    }
    let bar = |h: f32, d: f32| v3(x - d, y + h, 0.);
    for (h, d) in [(1.2, 0.78), (3., 0.48)] {
        s.rod(
            OAK,
            bar(h, d) + Vec3::Z * z[0],
            bar(h, d) + Vec3::Z * z[1],
            0.06,
        );
    }
}

/// A gun on a two-wheeled carriage, which points along `-z`.
fn gun(s: &mut Site, at: Vec3) {
    const BRONZE: Colour = [122, 98, 58];
    let (tail, mouth) = (at + v3(0., 0.85, 1.1), at + v3(0., 1., -1.5));
    s.rod(BRONZE, tail, tail.lerp(mouth, 0.5), 0.2);
    s.rod(BRONZE, tail.lerp(mouth, 0.45), mouth, 0.14);
    s.rod(BRONZE, mouth, mouth + v3(0., 0., 0.14), 0.18);
    s.beam(OAK, at + v3(0., 0.62, -0.5), at + v3(0., 0.16, 2.), 0.16);
    let n = s.steps(14, 8, 0);
    for x in [-0.55, 0.55] {
        let c = at + v3(x, 0.62, -0.1);
        let rim = |k: usize| {
            let r = radial(k, n) * 0.6;
            c + v3(0., r.y, r.x)
        };
        for k in 0..n {
            wire(s.m.part(OAK), rim(k), rim(k + 1), 0.05);
            if k % 2 == 0 {
                wire(s.m.part(OAK), c, rim(k), 0.03);
            }
        }
    }
    s.m.collide(at + Vec3::Y * 0.65, v3(1.3, 1.3, 2.8));
}

const HERALDRY: [Colours; 4] = [
    Colours {
        cloth: CLOTH,
        second: GOLD,
        plume: [226, 220, 206],
    },
    Colours {
        cloth: BLUE,
        second: [226, 220, 206],
        plume: CLOTH,
    },
    Colours {
        cloth: [54, 96, 66],
        second: [226, 220, 206],
        plume: GOLD,
    },
    Colours {
        cloth: [92, 58, 112],
        second: GOLD,
        plume: BLUE,
    },
];

/// Henry VIII's store: powder and guns below, harness, bows and pikes above.
fn store(s: &mut Site) {
    for k in 0..12 {
        let at = v3(
            -8.9 + 0.9 * (k % 3) as f32,
            ENTRY,
            3.4 + 0.9 * (k / 3) as f32,
        );
        barrel(s, at);
    }
    for k in 0..6 {
        let at = v3(
            -8.45 + 0.9 * (k % 2) as f32,
            ENTRY + 1.,
            3.8 + 0.9 * (k / 2) as f32,
        );
        barrel(s, at);
    }
    for x in [-7.4, -3.6] {
        gun(s, v3(x, ENTRY, -1.6));
    }
    pikes(s, ENTRY, [15.2, 18.6]);
    for z in [-3., 0., 7., 10.] {
        chest(s, v3(EAST[1] - 0.6, ENTRY, z));
    }
    gun(s, v3(7., ENTRY, 9.));
    harness(s, 4);
    pikes(s, UPPER, [-4.4, 0.8]);
    pikes(s, UPPER, [14.4, 18.4]);
    for (k, arms) in HERALDRY.into_iter().take(3).enumerate() {
        chest(s, v3(4.6, UPPER, 7. + 2. * k as f32));
        knights::on_foot(
            s,
            Stand::new(v3(11.6, UPPER, -3. + 5.9 * k as f32 + 2.9), PI, 1.),
            arms,
        );
    }
}

/// Suits of plate down the western side of the upper hall, `n` of them.
fn harness(s: &mut Site, n: usize) {
    for k in 0..n {
        let z = 5.86 * k as f32;
        let at = v3(-8.6, UPPER, z);
        s.block(OAK, [at.x, at.z, 1.1, 1.1], UPPER, UPPER + 0.3);
        let c = HERALDRY[k % HERALDRY.len()];
        knights::on_foot(s, Stand::new(at + Vec3::Y * 0.3, 0., 1.), c);
    }
}

/// The kings of England on wooden horses, and their arms on the walls.
fn line_of_kings(s: &mut Site) {
    for (k, z) in [-2.2, 2.2, 6.6, 11., 15.4].into_iter().enumerate() {
        let c = HERALDRY[k % HERALDRY.len()];
        s.block(BOARDS, [-7.6, z, 3.2, 1.5], ENTRY, ENTRY + 0.25);
        let at = v3(-7.6, ENTRY + 0.25, z);
        knights::mounted(s, Stand::new(at, 0., 1.), c, k % 2 == 1);
    }
    for (k, z) in [-1.4, 16.6].into_iter().enumerate() {
        let wall = on_spine(s, z);
        knights::trophy(s, wall, 0., ENTRY + 3., HERALDRY[k]);
    }
    for (k, z) in [-3., 0., 7.].into_iter().enumerate() {
        s.block(BOARDS, [EAST[1] - 0.9, z, 1.1, 1.1], ENTRY, ENTRY + 0.25);
        let at = v3(EAST[1] - 0.9, ENTRY + 0.25, z);
        knights::on_foot(s, Stand::new(at, PI, 1.), HERALDRY[k]);
    }
    gun(s, v3(5.4, ENTRY, 10.));
    harness(s, 3);
    for (k, z) in [-1.8, 9.5, 16.].into_iter().enumerate() {
        let wall = on_spine(s, z);
        knights::trophy(s, wall, 0., UPPER + 4., HERALDRY[k]);
    }
    let north = Wall::new([-4.7, WEST_Z[0]], [0., 1.], s.lod);
    knights::trophy(s, north, 0., UPPER + 4., HERALDRY[3]);
    gun(s, v3(8.3, UPPER, 6.));
    for z in [-3., 11.] {
        chest(s, v3(EAST[1] - 0.6, UPPER, z));
    }
}

/// Daylight and candles in every room.
fn lamps(s: &mut Site, hearth: bool) {
    let warm = Vec3::new(1., 0.84, 0.62);
    let day = Vec3::new(1., 0.96, 0.88);
    let g = 0.1;
    let deep = RECESS + g;
    let room = |x: [f32; 2], y: [f32; 2], z: [f32; 2]| [v3(x[0], y[0], z[0]), v3(x[1], y[1], z[1])];
    let spine = (EAST[0] - WEST[1]) / 2.;
    let (low, high) = ([ENTRY - g, BOARDED + 0.4], [UPPER - 0.6, CEILING + 0.6]);
    let west = |y| {
        room(
            [WEST[0] - deep, WEST[1] + spine],
            y,
            [WEST_Z[0] - deep, WEST_Z[1] + deep],
        )
    };
    let east = |y| {
        room(
            [EAST[0] - spine, EAST[1] + deep],
            y,
            [EAST_Z[0] - deep, EAST_Z[1] + 1.05],
        )
    };
    for z in [0., 9., 18.] {
        s.m.light_in(day * 0.75, v3(-5., ENTRY + 4.4, z), 8., west(low));
        s.m.light_in(day * 0.8, v3(-4.6, UPPER + 7., z), 11., west(high));
    }
    for z in [0., 9.] {
        s.m.light_in(warm * 0.75, v3(8.3, ENTRY + 4.2, z), 7.5, east(low));
        s.m.light_in(day * 0.75, v3(8.3, UPPER + 7., z), 10., east(high));
    }
    if hearth {
        let glow = Vec3::new(1., 0.5, 0.2);
        s.m.light_in(glow, v3(EAST[1] - 1.2, UPPER + 0.8, 11.4), 3., east(high));
    }
    let [ax, az] = APSE;
    let crypt = room([EAST[0] - spine, X[1] - 0.5], low, [az - 2.2, az + 2.2]);
    s.m.light_in(warm * 0.8, v3(9., ENTRY + 2.6, az), 6., crypt);
    let nave = room(
        [EAST[0] - spine, ax + 4.5],
        [UPPER - g, chapel::TOP + g],
        [CHAPEL_Z[0] - 1.05, CHAPEL_Z[1] + g],
    );
    for x in [6.6, 12.4] {
        s.m.light_in(day * 0.7, v3(x, UPPER + 6., az), 8., nave);
    }
    s.m.light_in(warm * 0.8, v3(ax + 0.2, UPPER + 4.4, az), 5., nave);
    // Down the doorway, so that its sides are not black.
    let way = room(
        [DOORWAY[0] - g, DOORWAY[1] + g],
        low,
        [WEST_Z[1] + deep, Z[1]],
    );
    let at = v3((DOORWAY[0] + DOORWAY[1]) / 2., ENTRY + 2.6, Z[1] - 1.6);
    s.m.light_in(day * 0.7, at, 5., way);
}
