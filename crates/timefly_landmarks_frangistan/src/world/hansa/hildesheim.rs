//! St Michael's at Hildesheim, which Bishop Bernward planned himself about the year 1010: two of
//! everything, a transept, a square tower and a pair of round stair towers at each end of a nave whose
//! length is three squares. Bombs burnt it in March 1945, but its painted ceiling had been taken down.
//! `+x` is the east.
use super::*;

const WASH: Colour = [226, 216, 194];
const RED: Colour = [184, 110, 84];
/// The nave's half length and half width, the aisles' and the height of its walls.
const HALF: f32 = 13.7;
const NAVE: f32 = 4.9;
const SIDE: f32 = 12.6;
const WALL: f32 = 16.7;
const ARM: f32 = 20.;
const CROSS: f32 = 11.4;

pub(super) fn church(s: &mut Site) {
    let ruin = s.phase == Some("ruined");
    s.with_finish(Finish::Stone, |s| {
        nave(s, ruin);
        for side in [-1., 1.] {
            transept(s, side, ruin);
        }
        east(s, ruin);
        west(s, ruin);
    });
    if ruin {
        rubble(s);
    } else if s.phase == Some("now") {
        for (i, x) in [-8., 8.].into_iter().enumerate() {
            tree(s, Vec2::new(x, 19.), 10. + i as f32, i);
        }
    }
}

fn nave(s: &mut Site, ruin: bool) {
    if s.near() {
        s.block(FLAGS, [0., 0., 2. * HALF, 2. * SIDE], 0., LOW);
        for side in [-1., 1.] {
            arcade(s, side, ruin);
            let h = if ruin { 5.4 } else { 7. };
            s.block(WASH, [0., side * (SIDE - 0.7), 2. * HALF, 1.4], 0., h);
        }
        if !ruin {
            s.block(OAK, [0., 0., 2. * HALF, 2. * NAVE + 1.2], WALL, WALL + 0.4);
            ceiling(s);
        }
    } else if ruin {
        for side in [-1., 1.] {
            s.block(WASH, [0., side * (NAVE + 0.4), 2. * HALF, 0.9], 0., 12.);
            s.block(WASH, [0., side * (SIDE - 0.7), 2. * HALF, 1.4], 0., 5.4);
        }
    } else {
        s.block(WASH, [0., 0., 2. * HALF, 2. * SIDE], 0., 7.);
        s.block(WASH, [0., 0., 2. * HALF, 2. * NAVE + 1.7], 7., WALL + 0.4);
    }
    if ruin {
        return;
    }
    s.ridged(
        TILES,
        [0., 0., 2. * HALF + 1., 2. * NAVE + 2.8],
        WALL + 0.4,
        5.4,
    );
    for side in [-1., 1.] {
        let out = Vec2::new(0., side);
        for i in 0..s.steps(5, 4, 2) {
            let n = s.steps(5, 4, 2) as f32;
            let t = i as f32 / n;
            let far = SIDE + 0.4 - (SIDE - NAVE - 0.8) * t;
            let w = far - NAVE - 0.8;
            s.block(
                TILES,
                [0., side * (NAVE + 0.8 + 0.5 * w), 2. * HALF, w],
                7. + 3.6 * t,
                7. + 3.6 * (t + 1. / n),
            );
        }
        for x in bays(2. * HALF, 9) {
            let at = Vec3::new(x, 12.6, side * (NAVE + 0.85));
            s.light(PANE, at, out, [1., 2.4], false);
        }
        for x in bays(2. * HALF, 5) {
            // The south aisle has the wide windows of a later age.
            let pointed = side > 0. && s.phase == Some("now");
            let size = if pointed { [3., 4.6] } else { [1., 2.] };
            let y = if pointed { 1.7 } else { 4. };
            s.light(PANE, Vec3::new(x, y, side * SIDE), out, size, pointed);
        }
    }
}

/// Pillar, column, column, pillar: Bernward's own beat, three times over.
fn arcade(s: &mut Site, side: f32, ruin: bool) {
    let n = 9;
    let bay = 2. * HALF / n as f32;
    let z = side * (NAVE + 0.4);
    for (i, x) in bays(2. * HALF, n).enumerate() {
        let top = if ruin {
            [12., 9., 14.6, 13., 7.6, 10., 14., 11., 15.][(i + usize::from(side > 0.) * 4) % 9]
        } else {
            WALL
        };
        s.bay(
            WASH,
            Vec2::new(x, z),
            3.8,
            [bay - 0.6, 5.6, top],
            [0.6, 0.9],
            false,
        );
        let p = Vec2::new(x + 0.5 * bay, z);
        if i % 3 == 2 {
            s.block(WASH, [p.x, p.y, 1.2, 1.1], 0., 3.8);
        } else {
            s.post(
                RED,
                p,
                &[(0.55, LOW), (0.42, LOW + 0.5), (0.36, 3.)],
                s.steps(12, 8, 5),
            );
            s.block([224, 204, 170], [p.x, p.y, 1.1, 1.], 3., 3.8);
        }
        if s.full() && !ruin {
            // Red and white stones in the arches.
            for k in 0..7 {
                let v = Vec2::from_angle(PI * (k as f32 + 0.5) / 7.);
                let c = if k % 2 == 0 { RED } else { PLASTER };
                let r = 0.5 * (bay - 0.6) + 0.22;
                let at = Vec3::new(x + v.x * r, 4.4 + v.y * (r - 0.3), z - side * 0.47);
                s.medal(c, at, Vec2::new(0., -side), 0.24);
            }
        }
    }
}

/// The ceiling of about 1230: the family tree of Jesse on thirteen hundred boards of oak. Eight pictures
/// in a row, Adam and Eve first, with a border of prophets and rivers.
fn ceiling(s: &mut Site) {
    let y = WALL - 0.04;
    let slab = |s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], drop: f32| {
        let y = y - drop;
        let [a, b] = [Vec3::new(0.5 * l, 0., 0.), Vec3::new(0., 0., 0.5 * w)];
        let m = Vec3::new(x, y, z);
        face(
            s.m.part(c),
            &[m - a - b, m + a - b, m + a + b, m - a + b],
            Vec3::NEG_Y,
        );
    };
    const BLUE: Colour = [66, 96, 140];
    const RUST: Colour = [168, 74, 56];
    const GREEN: Colour = [92, 128, 92];
    const SKIN: Colour = [224, 186, 150];
    slab(s, RUST, [0., 0., 2. * HALF, 2. * NAVE], 0.);
    slab(s, BLUE, [0., 0., 2. * HALF - 0.6, 2. * NAVE - 0.7], 0.02);
    for (i, x) in bays(2. * HALF - 0.8, 8).enumerate() {
        slab(s, GOLD, [x, 0., 3., 3.9], 0.04);
        slab(s, [GREEN, BLUE][i % 2], [x, 0., 2.7, 3.6], 0.06);
        if !s.full() {
            continue;
        }
        if i == 0 {
            // The first two people, and the apple tree between them.
            slab(s, GREEN, [x, 0., 2.4, 1.2], 0.08);
            for z in [-1.1, 1.1] {
                slab(s, SKIN, [x, z, 1.9, 0.5], 0.1);
            }
        } else {
            let robe = [RUST, [222, 206, 170], GOLD][i % 3];
            slab(s, robe, [x - 0.2, 0., 1.7, 1.5], 0.08);
            slab(s, SKIN, [x + 0.95, 0., 0.5, 0.5], 0.1);
            slab(s, GOLD, [x + 1.24, 0., 0.16, 0.7], 0.1);
        }
        for z in [-3.2, 3.2] {
            for u in [-0.85, 0.85] {
                slab(s, [222, 206, 170], [x + u, z, 1.4, 1.7], 0.05);
                slab(s, [RUST, GREEN][i % 2], [x + u - 0.1, z, 0.8, 0.9], 0.07);
                slab(s, SKIN, [x + u + 0.4, z, 0.3, 0.34], 0.08);
            }
        }
    }
}

fn transept(s: &mut Site, side: f32, ruin: bool) {
    let x = side * (HALF + 0.5 * CROSS);
    let wall = if ruin { 14. } else { WALL };
    for z in [-1., 1.] {
        let w = ARM - NAVE;
        s.block(WASH, [x, z * (NAVE + 0.5 * w), CROSS, w], 0., wall);
        let p = Vec2::new(x, z * (ARM + 1.2));
        stair_tower(s, p, ruin);
        let out = Vec2::new(0., z);
        for u in [-3.6, 3.6] {
            for y in [3., 11.4] {
                let at = Vec3::new(x + u, y, z * ARM);
                s.light(PANE, at, out, [1., 2.4], false);
            }
        }
        for u in [9.4, 15.6] {
            for end in [-1., 1.] {
                let at = Vec3::new(x + end * 0.5 * CROSS, 11.4, z * u);
                s.light(PANE, at, Vec2::new(end, 0.), [1., 2.4], false);
            }
        }
    }
    let top = if ruin { 17. } else { 24.4 };
    s.block(
        WASH,
        [x, 0., CROSS, 2. * NAVE + 1.4],
        if s.near() { 9.6 } else { 0. },
        top,
    );
    if s.near() {
        for z in [-1., 1.] {
            s.block(WASH, [x, z * (NAVE + 0.3), CROSS, 0.9], 0., 9.6);
        }
        s.block(FLAGS, [x, 0., CROSS, 2. * NAVE], 0., LOW);
    }
    if ruin {
        return;
    }
    s.placed(Vec2::new(x, 0.), 0.5 * PI, |s| {
        s.ridged(TILES, [0., 0., 2. * ARM + 0.8, CROSS + 1.2], WALL, 5.8);
    });
    s.louvres(Vec2::new(x, 0.), 5.72, [4., 1., 20.6, 2.2], false);
    let w = CROSS + 0.4;
    s.taper(TILES, [x, 0., w, w], 24.4, 27.4, [6.6, 6.6]);
    s.block(WASH, [x, 0., 6., 6.], 27., 29.6);
    s.taper(TILES, [x, 0., 6.8, 6.8], 29.6, 34., [0.1, 0.1]);
    cross(s, Vec2::new(x, 0.), 34., 1.6);
}

/// Eight sides below and round above.
fn stair_tower(s: &mut Site, p: Vec2, ruin: bool) {
    let top = if ruin { 12.6 } else { 21.6 };
    s.post(WASH, p, &[(2.9, 0.), (2.9, 8.6)], 8);
    s.post(WASH, p, &[(2.5, 8.6), (2.5, top)], s.steps(14, 10, 6));
    if ruin {
        return;
    }
    s.post(RED, p, &[(2.75, 8.4), (2.75, 8.9)], 8);
    s.steep(TILES, p, [3., top, 27.6], s.steps(14, 10, 6));
    for i in 0..s.steps(8, 4, 0) {
        let v = radial(i, 8);
        s.light(DARK, point(p + v * 2.46, 18.4), v, [0.6, 1.8], false);
    }
}

/// Three round apses in the east.
fn east(s: &mut Site, ruin: bool) {
    let x = HALF + CROSS;
    let tops = if ruin { [7., 4.6] } else { [12., 8.] };
    for (z, r, top) in [
        (0., 4.6, tops[0]),
        (-10.4, 3., tops[1]),
        (10.4, 3., tops[1]),
    ] {
        let p = Vec2::new(x, z);
        s.post(WASH, p, &[(r, 0.), (r, top)], s.steps(20, 12, 8));
        if !ruin {
            s.post(
                TILES,
                p,
                &[(r + 0.5, top), (0., top + 0.8 * r)],
                s.steps(20, 12, 8),
            );
        }
        for a in [-0.8_f32, 0., 0.8] {
            let v = Vec2::from_angle(a);
            s.light(
                PANE,
                point(p + v * r, 0.42 * top),
                v,
                [0.9, 0.3 * top],
                false,
            );
        }
    }
}

/// The western choir stands high over the crypt where Bernward lies.
fn west(s: &mut Site, ruin: bool) {
    let x = -(HALF + CROSS);
    let top = if ruin { 9. } else { WALL };
    s.block(WASH, [x - 5., 0., 10., 2. * NAVE + 1.4], 0., top);
    let p = Vec2::new(x - 10., 0.);
    s.post(
        WASH,
        p,
        &[(NAVE + 0.7, 0.), (NAVE + 0.7, top)],
        s.steps(20, 12, 8),
    );
    // The passage round the crypt, low and half under the ground.
    s.block(WASH, [x - 4.6, 0., 9.2, 19.], 0., 3.6);
    s.post(WASH, p, &[(9.5, 0.), (9.5, 3.6)], s.steps(20, 12, 8));
    s.post(TILES, p, &[(9.8, 3.6), (5.4, 5.6)], s.steps(20, 12, 8));
    s.block(TILES, [x - 4.6, 0., 9.4, 18.], 3.6, 4.4);
    if !ruin {
        s.ridged(TILES, [x - 5., 0., 10.4, 2. * NAVE + 2.8], WALL, 5.4);
        s.post(
            TILES,
            p,
            &[(NAVE + 1.4, WALL), (0., WALL + 5.4)],
            s.steps(20, 12, 8),
        );
    }
    for a in [-0.8_f32, 0., 0.8] {
        let v = -Vec2::from_angle(a);
        let at = point(p + v * (NAVE + 0.7), 7.6);
        s.light(PANE, at, v, [1.1, if ruin { 1.2 } else { 4.4 }], false);
    }
    for z in [-1., 1.] {
        s.light(
            PANE,
            Vec3::new(x - 5., 8., z * (NAVE + 0.7)),
            Vec2::new(0., z),
            [1.2, if ruin { 0.8 } else { 4. }],
            false,
        );
    }
}

/// Blackened floor inside walls 1.2 m thick, which end in broken teeth.
fn hollow(s: &mut Site, [x, z, l, w]: [f32; 4], top: f32) {
    const SOOT: Colour = [74, 66, 60];
    s.block(SOOT, [x, z, l - 2.4, w - 2.4], top - 0.4, top + 0.06);
    if !s.near() {
        return;
    }
    for (i, u) in bays(l, 5).enumerate() {
        for (j, side) in [-1., 1.].into_iter().enumerate() {
            let h = [0.8, 2.2, 0.5, 1.6, 2.8][(i + 2 * j) % 5];
            let at = [x + u, z + side * 0.5 * (w - 1.2), l / 5., 1.2];
            s.block(WASH, at, top - 0.2, top + h);
        }
    }
}

/// Fallen stone, and beams burnt black.
fn rubble(s: &mut Site) {
    // The burnt-out inside of each roofless part, seen from above.
    for side in [-1., 1.] {
        let x = side * (HALF + 0.5 * CROSS);
        hollow(s, [x, 0., CROSS, 2. * NAVE + 1.4], 17.);
        for z in [-1., 1.] {
            let w = ARM - NAVE;
            hollow(s, [x, z * (NAVE + 0.5 * w), CROSS, w], 14.);
        }
    }
    hollow(s, [-(HALF + CROSS + 7.), 0., 14., 2. * NAVE + 1.4], 9.);
    for i in 0..s.steps(26, 16, 8) {
        let t = (i * 37 % 100) as f32 / 100.;
        let u = (i * 61 % 100) as f32 / 100.;
        let at = Vec2::new(60. * t - 30., 24. * u - 12.);
        let r = 1. + 1.4 * ((i * 17 % 10) as f32 / 10.);
        s.post(
            [WASH, RED][i % 3 / 2],
            at,
            &[(r, 0.), (0.7 * r, 0.8 + 0.5 * r), (0., 1. + 0.8 * r)],
            5,
        );
        if i % 3 == 0 {
            let v = Vec2::from_angle(6. * t) * 3.4;
            s.beam(DARK, point(at - v, 0.6), point(at + v, 2.6), 0.16);
        }
    }
}
