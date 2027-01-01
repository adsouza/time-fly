//! The bishop's yard of Euphrasius in Poreč: a round-ended basilica of 553 with gold in its gable, a square
//! court of columns, an eight-sided baptistery and a much later bell tower, all in one row. `+x` is east.
use super::*;

const BRICK: Colour = [186, 146, 112];
const WALL: Colour = [214, 200, 170];
const MOSAIC: Colour = [214, 176, 84];
const PINK: Colour = [204, 124, 92];

pub(super) fn basilica(s: &mut Site) {
    let now = s.phase.unwrap_or("now") == "now";
    s.block(GRASS, [2., 0., 98., 58.], 0., 0.62);
    s.block(FLAGS, [-14., 0., 21., 21.], LOW - 0.1, LOW + 0.02);
    nave(s);
    atrium(s);
    baptistery(s);
    if now {
        tower(s);
        palace(s, true);
    } else {
        palace(s, false);
    }
    let trees = if now { 7 } else { 4 };
    for i in 0..trees {
        let p = [
            (-38., 18.),
            (-26., 21.),
            (20., 20.),
            (34., 22.),
            (42., -14.),
            (-41., -20.),
            (8., 21.),
        ][i];
        s.cypress(Vec2::from(p), 0., 7. + (i % 3) as f32);
    }
}

fn nave(s: &mut Site) {
    let (x, l) = (14.5, 33.);
    s.with_finish(Finish::Stone, |s| {
        s.block(WALL, [x, 0., l, 19.], 0., 6.6);
        s.block(WALL, [x, 0., l, 8.6], 6.5, 12.4);
        // Six sides outside, round within.
        s.post(WALL, Vec2::new(31., 0.), &[(4.4, 0.), (4.4, 9.4)], 12);
        for side in [-1., 1.] {
            s.post(WALL, Vec2::new(31., side * 7.), &[(2., 0.), (2., 5.)], 12);
        }
    });
    s.ridged(TILES, [x, 0., l + 1., 9.8], 12.4, 2.6);
    s.steep(TILES, Vec2::new(31., 0.), [4.9, 9.3, 11.6], 12);
    for side in [-1., 1.] {
        s.steep(TILES, Vec2::new(31., side * 7.), [2.4, 4.9, 6.2], 12);
        let part = s.m.part(TILES);
        let [a, b] = [x - 0.5 * l - 0.4, x + 0.5 * l + 0.4];
        let quad = [
            Vec3::new(a, 6.4, side * 10.),
            Vec3::new(b, 6.4, side * 10.),
            Vec3::new(b, 9., side * 4.2),
            Vec3::new(a, 9., side * 4.2),
        ];
        face(part, &quad, Vec3::new(0., 1., 0.3 * side));
        let v = Vec2::new(0., side);
        for u in bays(l - 2., 10) {
            s.light(
                PANE,
                Vec3::new(x + u, 9.6, side * 4.33),
                v,
                [1.3, 2.2],
                false,
            );
        }
        for u in bays(l - 2., 6) {
            s.light(
                PANE,
                Vec3::new(x + u, 3., side * 9.53),
                v,
                [1.1, 2.2],
                false,
            );
        }
    }
    for v in arc([-0.95, 0.95], 3) {
        s.light(
            PANE,
            point(Vec2::new(31., 0.) + v * 4.3, 4.4),
            v,
            [1.2, 3.],
            false,
        );
    }
    // The gable over the court has pictures in gold, between three tall windows.
    let front = x - 0.5 * l - 0.06;
    let part = s.m.part(WALL);
    for (e, out) in [(front + 0.06, Vec3::NEG_X), (x + 0.5 * l - 0.06, Vec3::X)] {
        let tri = [
            Vec3::new(e, 12.3, -4.3),
            Vec3::new(e, 12.3, 4.3),
            Vec3::new(e, 14.8, 0.),
        ];
        face(part, &tri, out);
    }
    s.square_pane(MOSAIC, Vec3::new(front, 7.6, 0.), Vec2::NEG_X, [7.6, 4.6]);
    for z in [-2.4, 0., 2.4] {
        s.light(
            PANE,
            Vec3::new(front - 0.06, 8., z),
            Vec2::NEG_X,
            [1.1, 3.4],
            false,
        );
        let p = Vec2::new(front - 0.1, z + 1.2);
        if s.near() && z < 2. {
            s.square_pane([236, 232, 222], point(p, 8.2), Vec2::NEG_X, [0.5, 2.]);
        }
    }
    for z in [-6.8, 0., 6.8] {
        s.light(
            OAK,
            Vec3::new(front, LOW, z),
            Vec2::NEG_X,
            [1.8, 3.2],
            false,
        );
    }
}

/// A walk with a lean-to roof on all four sides of the court, on columns of grey marble.
fn atrium(s: &mut Site) {
    let mid = Vec2::new(-14., 0.);
    let (half, walk) = (10.4, 3.6);
    for (i, v) in SIDES.into_iter().enumerate() {
        let turn = v.y.atan2(v.x);
        s.placed(mid, turn, |s| {
            let inner = half - walk;
            for u in bays(2. * inner, 3) {
                s.placed(Vec2::new(inner, u), 0.5 * std::f32::consts::PI, |s| {
                    let wide = 2. * inner / 3.;
                    s.bay(
                        BRICK,
                        Vec2::ZERO,
                        LOW + 2.6,
                        [wide - 0.6, LOW + 4.4, LOW + 4.8],
                        [0.6, 0.5],
                        false,
                    );
                });
            }
            for k in 0..3 {
                let u = -inner + 2. * inner * k as f32 / 3.;
                let p = Vec2::new(inner, u);
                s.post(
                    PALE,
                    p,
                    &[(0.24, LOW), (0.2, LOW + 2.2), (0.42, LOW + 2.65)],
                    8,
                );
            }
            let part = s.m.part(TILES);
            let quad = [
                Vec3::new(inner - 0.4, 5.2, -inner + 0.4),
                Vec3::new(inner - 0.4, 5.2, inner - 0.4),
                Vec3::new(half + 0.2, 6.6, half + 0.2),
                Vec3::new(half + 0.2, 6.6, -half - 0.2),
            ];
            face(part, &quad, Vec3::new(-0.3, 1., 0.));
            // A back wall, except where the church and the baptistery stand.
            if i % 2 == 1 {
                s.block(WALL, [half, 0., 0.6, 2. * half], 0., 6.5);
            }
        });
    }
}

fn baptistery(s: &mut Site) {
    let p = Vec2::new(-30.4, 0.);
    s.with_finish(Finish::Stone, |s| {
        s.post(WALL, p, &[(5.9, 0.), (5.9, 8.6)], 8);
    });
    s.post(TILES, p, &[(6.5, 8.5), (0.1, 11.8)], 8);
    for i in 0..8 {
        let v = Vec2::from_angle(std::f32::consts::FRAC_PI_4 * (i as f32 + 0.5));
        s.light(PANE, point(p + v * 5.5, 5.4), v, [1.2, 2.2], false);
    }
}

/// The bell tower of 1522, behind the baptistery.
fn tower(s: &mut Site) {
    let p = Vec2::new(-40., 0.);
    s.with_finish(Finish::Stone, |s| {
        s.block(WALL, [p.x, p.y, 6.8, 6.8], 0., 26.);
    });
    s.block(PALE, [p.x, p.y, 7.4, 7.4], 19., 19.5);
    s.louvres(p, 3.45, [2., 1.5, 20.4, 4.4], false);
    s.block(PALE, [p.x, p.y, 7.6, 7.6], 25.8, 26.4);
    s.taper(TILES, [p.x, p.y, 7.2, 7.2], 26.4, 34., [0.1, 0.1]);
    cross(s, p, 33.8, 1.2);
    for y in [6., 12.] {
        s.light(
            DARK,
            Vec3::new(p.x - 3.45, y, 0.),
            Vec2::NEG_X,
            [0.6, 1.6],
            false,
        );
    }
}

/// The bishop's house on the north side: a hall with three round ends, and pink plaster later.
fn palace(s: &mut Site, now: bool) {
    let c = if now { PINK } else { WALL };
    s.block(c, [-20., -20.4, 24., 11.], 0., 8.6);
    s.ridged(TILES, [-20., -20.4, 25., 12.], 8.6, 2.8);
    for u in bays(22., 7) {
        for y in [2., 5.6] {
            let at = Vec3::new(-20. + u, y, -14.87);
            s.light(PANE, at, Vec2::Y, [1.2, 1.9], false);
            s.light(PANE, at - 11.07 * Vec3::Z, Vec2::NEG_Y, [1.2, 1.9], false);
        }
    }
    for x in [-28., -20., -12.] {
        let r = if x == -20. { 3. } else { 2. };
        let p = Vec2::new(x, -25.8);
        s.post(c, p, &[(r, 0.), (r, 6.4)], 12);
        s.steep(TILES, p, [r + 0.4, 6.3, 7.8], 12);
    }
}
