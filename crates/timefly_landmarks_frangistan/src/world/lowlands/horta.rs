//! Victor Horta's own house and, beside it, the room where he drew: two narrow fronts in one row, with
//! iron that grows out of the stone like stalks. `+z` is the street.
use super::*;

const STONE: Colour = [226, 214, 188];
const BLUE: Colour = [158, 162, 164];
const IRON: Colour = [120, 92, 66];
const GLASS: Colour = [86, 100, 108];
const ZINC: Colour = [146, 152, 156];
/// Where the street front stands, and where the house ends and the studio starts.
const FRONT: f32 = 9.4;
const SPLIT: f32 = 0.7;
const ENDS: [f32; 2] = [-6.1, 6.1];

pub(super) fn house(s: &mut Site) {
    s.block(BLUE, [0., 0., 12.2, 21.6], 0., 0.62);
    let home = [0.5 * (ENDS[0] + SPLIT), SPLIT - ENDS[0]];
    let studio = [0.5 * (SPLIT + ENDS[1]), ENDS[1] - SPLIT];
    s.with_finish(Finish::Stone, |s| {
        s.block(STONE, [home[0], 1.2, home[1] - 0.1, 16.4], 0., 15.6);
        s.block(STONE, [studio[0], 1.7, studio[1] - 0.1, 15.4], 0., 13.6);
        s.block(BLUE, [0., FRONT + 0.05, 12.2, 0.5], 0., 2.2);
    });
    // Brick walls behind, where only the garden sees them.
    s.with_finish(Finish::Brick, |s| {
        s.block(BRICK, [home[0], -8., home[1] - 0.6, 3.], 0., 11.);
        s.block(BRICK, [studio[0], -7.6, studio[1] - 0.6, 3.6], 0., 7.6);
    });
    roofs(s, home, studio);
    home_front(s, home);
    studio_front(s, studio);
    for (x, w, ys) in [
        (home[0], home[1], [1.4, 5., 8.4]),
        (studio[0], studio[1], [1.4, 4.2, 4.2]),
    ] {
        for y in ys {
            let z = if x < 0. { -9.5 } else { -9.4 };
            s.light(
                GLASS,
                Vec3::new(x, y, z),
                Vec2::NEG_Y,
                [0.6 * w, 2.2],
                false,
            );
        }
    }
}

/// Slopes to the street and back, and the long bent skylight over the stairs.
fn roofs(s: &mut Site, home: [f32; 2], studio: [f32; 2]) {
    s.taper(
        ZINC,
        [home[0], 1.2, home[1] - 0.1, 16.8],
        15.6,
        18.,
        [home[1] - 0.1, 8.],
    );
    s.taper(
        ZINC,
        [studio[0], 1.7, studio[1] - 0.1, 15.8],
        13.6,
        15.2,
        [studio[1] - 0.1, 9.],
    );
    s.block([196, 214, 214], [home[0], 1., 2.8, 5.4], 17.8, 18.6);
    s.taper(
        [196, 214, 214],
        [home[0], 1., 2.8, 5.4],
        18.6,
        19.8,
        [0.4, 5.],
    );
    s.block([196, 214, 214], [studio[0], -1., 3.2, 6.], 15., 15.9);
    for i in 0..if s.near() { 5 } else { 0 } {
        let z = -1.4 + 1.2 * i as f32;
        s.beam(
            IRON,
            Vec3::new(home[0] - 1.4, 18.6, z),
            Vec3::new(home[0], 19.86, z),
            0.05,
        );
        s.beam(
            IRON,
            Vec3::new(home[0] + 1.4, 18.6, z),
            Vec3::new(home[0], 19.86, z),
            0.05,
        );
    }
    for x in [ENDS[0] + 0.6, SPLIT] {
        s.block(BRICK_DARK, [x, -3., 0.9, 1.6], 15., 20.6);
    }
}

/// The curve of an iron stalk from `a` out and up to `b`.
fn stalk(s: &mut Site, a: Vec3, b: Vec3, bow: Vec3, r: f32) {
    let n = s.steps(6, 3, 1);
    let at = |i: usize| {
        let t = i as f32 / n as f32;
        a.lerp(b, t) + bow * (PI * t).sin()
    };
    for i in 0..n {
        s.rod(IRON, at(i), at(i + 1), r);
    }
}

/// A balcony of curled iron `wide` across, on two stone arms.
fn balcony(s: &mut Site, x: f32, y: f32, wide: f32, deep: f32) {
    let z = FRONT + 0.2;
    s.block(STONE, [x, z + 0.5 * deep, wide, deep], y - 0.28, y);
    for side in [-1., 1.] {
        let u = x + side * 0.4 * wide;
        stalk(
            s,
            Vec3::new(u, y - 1.5, z),
            Vec3::new(u, y - 0.3, z + 0.9 * deep),
            Vec3::new(0., -0.2, 0.2),
            0.09,
        );
        s.block(STONE, [u, z + 0.2 * deep, 0.3, 0.5 * deep], y - 1., y - 0.2);
    }
    let rail = y + 0.95;
    let front = z + deep - 0.08;
    s.beam(
        IRON,
        Vec3::new(x - 0.5 * wide, rail, front),
        Vec3::new(x + 0.5 * wide, rail, front),
        0.05,
    );
    for side in [-1., 1.] {
        let u = x + side * 0.5 * wide;
        s.beam(IRON, Vec3::new(u, rail, z), Vec3::new(u, rail, front), 0.05);
    }
    let n = s.steps(9, 6, 3);
    for i in 0..=n {
        let u = x + wide * (i as f32 / n as f32 - 0.5);
        let bend = Vec3::new(if i % 2 == 0 { 0.16 } else { -0.16 }, 0., 0.14);
        stalk(
            s,
            Vec3::new(u, y, front),
            Vec3::new(u, rail, front),
            bend,
            0.035,
        );
    }
}

fn home_front(s: &mut Site, [x, w]: [f32; 2]) {
    let z = FRONT + 0.02;
    s.light(
        OAK,
        Vec3::new(x + 0.3 * w, 0.4, z + 0.3),
        Vec2::Y,
        [1.3, 3.],
        true,
    );
    for u in [-0.28, 0.] {
        s.light(
            GLASS,
            Vec3::new(x + u * w, 0.8, z + 0.3),
            Vec2::Y,
            [1.3, 1.3],
            false,
        );
    }
    // The first floor's wide window behind its balcony, and one that bows out over it.
    for k in [-1., 0., 1.] {
        s.light(
            GLASS,
            Vec3::new(x + k * 1.75, 4., z),
            Vec2::Y,
            [1.5, 3.2],
            false,
        );
        s.light(
            GLASS,
            Vec3::new(x + k * 1.5, 12.2, z),
            Vec2::Y,
            [1.1, 2.3],
            false,
        );
    }
    balcony(s, x, 3.7, 5.6, 1.1);
    s.block(STONE, [x, z + 0.5, 4.2, 1.], 7.6, 11.4);
    for k in [-1., 0., 1.] {
        s.light(
            GLASS,
            Vec3::new(x + k * 1.3, 8.2, z + 1.),
            Vec2::Y,
            [1.1, 2.8],
            false,
        );
    }
    s.block(STONE, [x, z + 0.55, 4.6, 1.3], 11.3, 11.6);
    balcony(s, x, 11.7, 4.4, 1.1);
    s.block(STONE, [x, z + 0.3, w, 0.8], 15.1, 15.8);
    if s.near() {
        for k in 0..7 {
            s.block(
                IRON,
                [x + (w - 0.8) * (k as f32 / 6. - 0.5), z + 0.4, 0.16, 0.7],
                14.5,
                15.1,
            );
        }
        for side in [-1., 1.] {
            let u = x + side * 2.;
            stalk(
                s,
                Vec3::new(u, 4., z + 0.2),
                Vec3::new(u, 7.6, z + 0.8),
                Vec3::new(side * 0.3, 0., 0.3),
                0.07,
            );
        }
    }
}

/// The studio's front is nearly all window at the top, for the light.
fn studio_front(s: &mut Site, [x, w]: [f32; 2]) {
    let z = FRONT + 0.02;
    s.light(
        OAK,
        Vec3::new(x - 0.26 * w, 0.4, z + 0.3),
        Vec2::Y,
        [1.2, 2.7],
        false,
    );
    s.light(
        GLASS,
        Vec3::new(x + 0.2 * w, 0.9, z + 0.3),
        Vec2::Y,
        [2.2, 1.9],
        false,
    );
    for k in [-1., 1.] {
        s.light(
            GLASS,
            Vec3::new(x + k * 1.2, 4.2, z),
            Vec2::Y,
            [1.8, 2.7],
            false,
        );
    }
    s.light(GLASS, Vec3::new(x, 8.2, z), Vec2::Y, [4.4, 4.2], false);
    for i in 0..s.steps(5, 5, 0) {
        let u = x + 0.95 * (i as f32 - 2.);
        s.beam(
            IRON,
            Vec3::new(u, 8.2, z + 0.15),
            Vec3::new(u, 12.4, z + 0.15),
            0.06,
        );
    }
    s.beam(
        IRON,
        Vec3::new(x - 2.2, 11., z + 0.16),
        Vec3::new(x + 2.2, 11., z + 0.16),
        0.07,
    );
    balcony(s, x, 7.9, 4.6, 0.8);
    s.block(STONE, [x, z + 0.25, w, 0.7], 13.1, 13.8);
}
