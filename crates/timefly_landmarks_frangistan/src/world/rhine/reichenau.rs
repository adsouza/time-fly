//! St George's at Oberzell on the island of Reichenau: a small plain church of 896 whose nave still has
//! the wall paintings of the tenth century, eight miracles each as wide as a room, between bands of
//! meander. The fly can go in at the west end and look. `+x` is the altar.
use super::*;
use crate::interiors as kit;

const WASH: Colour = [232, 222, 200];
const TIMBER: Colour = [134, 100, 70];
const FLOOR: f32 = kit::FLOOR_Y;
/// The nave's half width and that of the aisles, its west end, the arch to the crossing, and the
/// heights of the arcade, the aisles' walls, the painted band and the ceiling.
const NAVE: f32 = 4.6;
const SIDE: f32 = 9.;
const WEST: f32 = -22.;
const EAST: f32 = 4.;
const ARCADE: f32 = 4.6;
const AISLE: f32 = 5.4;
const TOP: f32 = 12.4;
const DOOR: [f32; 2] = [-1.1, 1.1];

pub(super) fn church(s: &mut Site) {
    nave(s);
    choir(s);
    front(s);
    if s.phase != Some("abbot") {
        // The churchyard's wall.
        for side in [-1., 1.] {
            s.block(WASH, [-4., side * 17., 64., 0.5], 0., 1.5);
        }
    }
}

fn nave(s: &mut Site) {
    let mid = 0.5 * (WEST + EAST);
    let long = EAST - WEST;
    if s.near() {
        s.block(FLAGS, [mid, 0., long, 2. * SIDE], 0., FLOOR);
        for side in [-1., 1.] {
            arcade(s, side);
            s.block(WASH, [mid, side * (SIDE - 0.4), long, 0.8], 0., AISLE);
        }
        s.block(TIMBER, [mid, 0., long, 2. * NAVE + 1.2], TOP, TOP + 0.4);
        beams(s);
        for side in [-1., 1.] {
            paintings(s, side);
        }
        kit::wall(
            &mut s.m,
            WASH,
            false,
            [-SIDE, SIDE],
            [WEST - 0.8, WEST],
            [0., AISLE],
            &[[DOOR[0], DOOR[1], FLOOR + 3.]],
        );
        s.block(
            WASH,
            [WEST - 0.4, 0., 0.8, 2. * NAVE + 1.2],
            AISLE,
            TOP + 0.4,
        );
        s.m.hang_doors(
            OAK,
            false,
            &[[DOOR[0], DOOR[1], FLOOR + 3.]],
            [WEST - 0.4, 1.],
            FLOOR,
        );
        s.m.light(
            Vec3::new(mid, 8., 0.),
            15.,
            [
                Vec3::new(WEST, FLOOR, -SIDE + 0.8),
                Vec3::new(EAST, TOP, SIDE - 0.8),
            ],
        );
    } else {
        s.block(WASH, [mid - 0.4, 0., long + 0.8, 2. * SIDE], 0., AISLE);
        s.block(
            WASH,
            [mid - 0.4, 0., long + 0.8, 2. * NAVE + 1.2],
            AISLE,
            TOP + 0.4,
        );
    }
    s.ridged(
        TILES,
        [mid - 0.2, 0., long + 1.6, 2. * NAVE + 2.2],
        TOP + 0.4,
        4.6,
    );
    for side in [-1., 1.] {
        // The aisles' roofs lean on the nave, solid down to the ceiling over them.
        let n = s.steps(4, 3, 2);
        for i in 0..n {
            let t = i as f32 / n as f32;
            let far = SIDE + 0.4 - (SIDE - NAVE) * t;
            let z = side * 0.5 * (far + NAVE + 0.5);
            let w = far - NAVE - 0.5;
            s.block(
                TILES,
                [mid - 0.4, z, long + 1.2, w],
                AISLE + 2.8 * t,
                AISLE + 2.8 * (t + 1. / n as f32),
            );
        }
        for i in 0..5 {
            let x = WEST + 3. + 5. * i as f32;
            let out = Vec2::new(0., side);
            s.light(
                PANE,
                Vec3::new(x, 10., side * (NAVE + 0.6)),
                out,
                [1., 1.8],
                false,
            );
            s.light(PANE, Vec3::new(x, 2.6, side * SIDE), out, [0.9, 1.7], false);
        }
    }
}

/// Round arches on low columns with plain, painted blocks for capitals.
fn arcade(s: &mut Site, side: f32) {
    let n = 6;
    let bay = (EAST - WEST) / n as f32;
    for i in 0..n {
        let x = WEST + bay * (i as f32 + 0.5);
        s.bay(
            WASH,
            Vec2::new(x, side * (NAVE + 0.3)),
            0.,
            [bay - 0.9, ARCADE, TOP],
            [0.9, 0.6],
            false,
        );
        if i > 0 {
            let p = Vec2::new(WEST + bay * i as f32, side * (NAVE + 0.3));
            s.post(
                [198, 170, 134],
                p,
                &[(0.56, FLOOR), (0.44, FLOOR + 0.5), (0.4, 2.7), (0.62, 3.3)],
                s.steps(12, 8, 6),
            );
        }
    }
}

fn beams(s: &mut Site) {
    for i in 0..s.steps(9, 6, 0) {
        let x = WEST + 1.6 + (EAST - WEST - 3.) * i as f32 / (s.steps(9, 6, 1) - 1) as f32;
        s.block([112, 80, 56], [x, 0., 0.3, 2. * NAVE], TOP - 0.24, TOP);
    }
}

const RED_EARTH: Colour = [164, 82, 60];
const OCHRE: Colour = [206, 162, 92];
const BLUE: Colour = [112, 142, 160];
const GREEN: Colour = [126, 148, 108];
const SKIN: Colour = [222, 184, 146];
const LINEN: Colour = [228, 216, 190];

/// Four miracles on each wall, between a meander over them and one under them.
fn paintings(s: &mut Site, side: f32) {
    if !s.full() {
        s.patch(
            OCHRE,
            Vec3::new(0.5 * (WEST + EAST), 0., side * (NAVE - 0.02)),
            Vec2::new(0., -side),
            [-12., 12.],
            [5.2, 9.2],
        );
        return;
    }
    let out = Vec2::new(0., -side);
    let wall = |x: f32| Vec3::new(x, 0., side * (NAVE - 0.02));
    for i in 0..4 {
        let x = WEST + 3.6 + 6.3 * i as f32;
        let c = [BLUE, GREEN, OCHRE, BLUE][(i + usize::from(side > 0.)) % 4];
        // A picture: a frame, sky, middle ground and earth, as the painters laid them.
        s.patch(RED_EARTH, wall(x), out, [-3., 3.], [5.3, 8.9]);
        let at = wall(x) + point(out * 0.02, 0.);
        s.patch(c, at, out, [-2.8, 2.8], [7.4, 8.7]);
        s.patch(tone(c, 34), at, out, [-2.8, 2.8], [6.2, 7.4]);
        s.patch([158, 128, 86], at, out, [-2.8, 2.8], [5.5, 6.2]);
        house_or_boat(
            s,
            at + point(out * 0.02, 0.),
            out,
            i + if side > 0. { 4 } else { 0 },
        );
        crowd(s, at + point(out * 0.04, 0.), out, i);
    }
    for (lo, step) in [(4.86, 0.42), (9., 0.42)] {
        let at = wall(0.5 * (WEST + EAST));
        s.patch(LINEN, at, out, [-12.8, 12.8], [lo, lo + 0.42]);
        for k in 0..60 {
            let u = -12.7 + step * k as f32;
            let c = if k % 2 == 0 { RED_EARTH } else { BLUE };
            let up = if k % 2 == 0 { 0.06 } else { 0.18 };
            s.patch(
                c,
                at + point(out * 0.02, 0.),
                out,
                [u, u + 0.28],
                [lo + up, lo + up + 0.18],
            );
        }
    }
    // Apostles stand between the windows.
    for i in 0..6 {
        let at = wall(WEST + 0.9 + 4.9 * i as f32) + point(out * 0.02, 0.);
        figure(s, at, out, [0., 9.7], 1.9, [LINEN, OCHRE, GREEN][i % 3]);
    }
}

fn house_or_boat(s: &mut Site, at: Vec3, out: Vec2, i: usize) {
    match i {
        // The storm on the lake.
        1 | 6 => {
            s.patch(OCHRE, at, out, [-2.2, 1.8], [6.1, 6.6]);
            s.patch(OCHRE, at, out, [-2.5, -2.1], [6.3, 7.]);
            s.patch(LINEN, at, out, [-0.6, 1.2], [6.9, 8.4]);
        }
        // A town with towers and roofs.
        _ => {
            s.patch(LINEN, at, out, [1.1, 2.6], [6.2, 7.8]);
            s.patch(RED_EARTH, at, out, [1., 2.7], [7.8, 8.1]);
            s.patch(LINEN, at, out, [1.6, 2.1], [8.1, 8.5]);
            s.patch(RED_EARTH, at, out, [1.6, 2.1], [6.2, 7.]);
        }
    }
}

/// Christ in red, larger than the rest and first from the left, his hand held out, and those he meets.
fn crowd(s: &mut Site, at: Vec3, out: Vec2, i: usize) {
    figure(s, at, out, [-1.2, 5.7], 2.4, [142, 60, 64]);
    s.patch([142, 60, 64], at, out, [-1.1, -0.2], [7.1, 7.3]);
    for k in 0..3 {
        let c = [LINEN, OCHRE, GREEN, BLUE][(k + i) % 4];
        figure(
            s,
            at,
            out,
            [-2.5 + 0.42 * k as f32, 5.7],
            1.9 + 0.1 * k as f32,
            c,
        );
    }
    for k in 0..2 {
        let c = [GREEN, LINEN, RED_EARTH, OCHRE][(k + i) % 4];
        figure(s, at, out, [0.2 + 0.6 * k as f32, 5.7], 1.7, c);
    }
}

/// A painted person: a robe, a head and the ring of gold round it.
fn figure(s: &mut Site, at: Vec3, out: Vec2, [u, y]: [f32; 2], h: f32, robe: Colour) {
    s.patch(
        robe,
        at,
        out,
        [u - 0.13 * h, u + 0.13 * h],
        [y, y + 0.5 * h],
    );
    let next = at + point(out * 0.01, 0.);
    s.patch(
        robe,
        next,
        out,
        [u - 0.1 * h, u + 0.1 * h],
        [y + 0.5 * h, y + 0.82 * h],
    );
    let head = next + point(out.perp() * u, y + 0.9 * h);
    s.medal(GOLD, head, out, 0.12 * h);
    s.medal(SKIN, head + point(out * 0.02, 0.), out, 0.075 * h);
}

/// The square tower over the crossing, and the altar's end, whose floor is raised over a crypt.
fn choir(s: &mut Site) {
    let x = EAST + 5.;
    s.block(WASH, [x, 0., 10., 2. * SIDE - 2.], 0., 9.);
    s.ridged(TILES, [x + 0.3, 0., 9.8, 2. * SIDE - 1.4], 9., 4.);
    s.block(WASH, [x, 0., 9.4, 9.8], 0., 19.4);
    s.louvres(Vec2::new(x, 0.), 4.9, [2., 1., 15.6, 2.4], false);
    s.taper(TILES, [x, 0., 10.2, 10.6], 19.4, 25., [0.2, 0.2]);
    cross(s, Vec2::new(x, 0.), 25., 1.4);
    s.block(WASH, [x + 9., 0., 9., 8.4], 0., 10.);
    s.ridged(TILES, [x + 9., 0., 9.6, 9.2], 10., 4.4);
    s.light(
        PANE,
        Vec3::new(x + 13.5, 3.4, 0.),
        Vec2::X,
        [1.5, 4.2],
        true,
    );
    if s.near() {
        // What one sees through the arch from the nave: steps, the altar, a painted wall.
        s.patch(
            [214, 190, 148],
            Vec3::new(EAST - 0.05, 0., 0.),
            Vec2::NEG_X,
            [-NAVE, NAVE],
            [FLOOR, TOP],
        );
        s.light(
            DARK,
            Vec3::new(EAST - 0.08, FLOOR, 0.),
            Vec2::NEG_X,
            [5.4, 9.],
            false,
        );
        s.stairs([EAST - 1.6, 0., 2.6, 5.4], FLOOR, FLOOR + 1.);
        s.block(LINEN, [EAST - 0.6, 0., 0.9, 2.], FLOOR + 1., FLOOR + 2.);
        cross(s, Vec2::new(EAST - 0.5, 0.), FLOOR + 2.1, 1.1);
    }
}

/// The round west end, low before the nave, with the porch of about 1010 and its painted chapel over it.
fn front(s: &mut Site) {
    let x = WEST - 0.8;
    s.block(WASH, [x - 3.4, 4.6, 6.8, 5.6], 0., 6.6);
    s.block(WASH, [x - 3.4, -4.6, 6.8, 5.6], 0., 6.6);
    s.block(FLAGS, [x - 3.6, 0., 7.6, 4.], 0., FLOOR);
    s.block(WASH, [x - 3.4, 0., 6.8, 3.8], 4.4, 6.6);
    s.ridged(TILES, [x - 3.6, 0., 7.6, 15.6], 6.6, 3.6);
    for z in [-4.6, 4.6] {
        s.light(
            PANE,
            Vec3::new(x - 6.8, 3., z),
            Vec2::NEG_X,
            [0.9, 1.7],
            false,
        );
    }
    for z in [-1.2, 0., 1.2] {
        s.light(
            PANE,
            Vec3::new(x - 6.8, 4.9, z),
            Vec2::NEG_X,
            [0.6, 1.1],
            false,
        );
    }
}
