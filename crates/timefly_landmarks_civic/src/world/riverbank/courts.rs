//! The south end's ball field and its courts for tennis, basketball and handball, over the plant's
//! great arches.
use super::*;
use timefly_landmarks_kit::stadium::BallField;

const CLAY_RED: Colour = [176, 84, 70];
const GREEN: Colour = [98, 142, 118];
const BLUE: Colour = [76, 112, 158];
const TEAL: Colour = [104, 160, 144];
const TURF: Colour = [84, 128, 72];
const FENCE: Colour = [62, 96, 78];
const NET: Colour = [52, 56, 58];
const HOOP: Colour = [222, 108, 48];
const Y: f32 = COURTS_M + 0.1;

pub(super) fn draw(s: &mut Site) {
    ball_field(s);
    tennis(s);
    for z in [40., 56.] {
        basketball(s, [-232., z], [27., 15.], BLUE);
    }
    half_court(s, [-294., -65.]);
    half_court(s, [-294., -31.]);
    handball(s);
    // The lavatories, and the steps down to the rest of the park.
    s.with_finish(Finish::Brick, |s| {
        s.block(
            [158, 92, 70],
            [-252., 40., 7., 8.],
            COURTS_M,
            COURTS_M + 2.8,
        );
    });
    s.block(MINT, [-252., 40., 8.2, 9.2], COURTS_M + 2.8, COURTS_M + 3.3);
    steps(s);
}

fn steps(s: &mut Site) {
    let [z0, z1] = plant::STEPS_Z;
    let n = s.steps(11, 11, 4);
    let rise = (COURTS_M - LAWN_M) / n as f32;
    for i in 0..n {
        let run = 5.5 * (n - i) as f32 / n as f32;
        let at = [-208. + 0.5 * run, 0.5 * (z0 + z1), run, z1 - z0];
        let y = LAWN_M + rise * i as f32;
        s.block(CONCRETE, at, y, y + rise);
    }
}

/// The softball field, its fence, and the tall nets that keep the balls out of the river.
fn ball_field(s: &mut Site) {
    let [x0, x1, z0, z1] = [-283., -211., -98., -16.];
    mat(s, TURF, [x0, x1, z0, z1], Y);
    let field = BallField {
        plate: Vec2::new(-274., -25.),
        out: Vec2::new(1., -1.).normalize(),
        scale: 0.667,
        foul_m: 58.,
    };
    let lod = s.lod;
    field.draw(&mut s.m, [Y + 0.06, 0.06], lod);
    let ring = [[x0, z0], [x1, z0], [x1, z1], [x0, z1]].map(Vec2::from);
    for k in 0..4 {
        fence(
            s,
            [ring[k], ring[(k + 1) % 4]],
            if k == 0 { 9. } else { 3.6 },
        );
    }
    // The backstop round the plate.
    let behind = [[x0, -34.], [x0, z1], [-265., z1]].map(Vec2::from);
    for w in behind.windows(2) {
        fence(s, [w[0], w[1]], 7.);
    }
    for at in [[-212., -52.3], [-283.4, -67.], [-212.1, -29.]] {
        track::mast(s, at, COURTS_M, 39.4);
    }
}

/// A chain-link fence: posts and rails that the fly can see through.
fn fence(s: &mut Site, [a, b]: [Vec2; 2], high: f32) {
    let long = a.distance(b);
    let n = (long / 6.).round() as usize / s.steps(1, 2, 6);
    for i in 0..=n.max(1) {
        let p = a.lerp(b, i as f32 / n.max(1) as f32);
        s.rod(FENCE, point(p, Y), point(p, Y + high), 0.06);
    }
    let rails = s.steps(4, 2, 1);
    for k in 1..=rails {
        let y = Y + high * k as f32 / rails as f32;
        s.rod(FENCE, point(a, y), point(b, y), 0.035);
    }
}

fn tennis(s: &mut Site) {
    mat(s, CLAY_RED, [-283., -212., -12., 19.], Y);
    for [x, z] in [[-264., -4.], [-229., -4.], [-264., 11.5], [-229., 11.5]] {
        let [l, w] = [23.8, 11.];
        let y = Y + 0.05;
        mat(
            s,
            GREEN,
            [x - 0.5 * l, x + 0.5 * l, z - 0.5 * w, z + 0.5 * w],
            y,
        );
        if s.near() {
            let p = |u: f32, v: f32| [x + u, z + v];
            let marks = [
                [p(-11.9, -5.5), p(11.9, -5.5)],
                [p(-11.9, 5.5), p(11.9, 5.5)],
                [p(-11.9, -4.1), p(11.9, -4.1)],
                [p(-11.9, 4.1), p(11.9, 4.1)],
                [p(-11.9, -5.5), p(-11.9, 5.5)],
                [p(11.9, -5.5), p(11.9, 5.5)],
                [p(-6.4, -4.1), p(-6.4, 4.1)],
                [p(6.4, -4.1), p(6.4, 4.1)],
                [p(-6.4, 0.), p(6.4, 0.)],
            ];
            for mark in marks {
                line(s, CHALK, mark, 0.1, y + 0.03);
            }
        }
        for v in [-6.4, 6.4] {
            let foot = Vec3::new(x, Y, z + v);
            s.rod(NET, foot, foot + 1.1 * Vec3::Y, 0.06);
        }
        s.block(NET, [x, z, 0.06, 12.8], Y + 0.1, Y + 0.95);
    }
    let ring = [[-283., -12.], [-212., -12.], [-212., 19.], [-283., 19.]].map(Vec2::from);
    for k in 0..4 {
        fence(s, [ring[k], ring[(k + 1) % 4]], 3.);
    }
    fence(s, [Vec2::new(-246.5, -12.), Vec2::new(-246.5, 19.)], 3.);
}

fn basketball(s: &mut Site, [x, z]: [f32; 2], [l, w]: [f32; 2], c: Colour) {
    let y = Y;
    let edge = [x - 0.5 * l - 1.5, x + 0.5 * l + 1.5];
    mat(s, CLAY_RED, [edge[0], edge[1], z - 8., z + 8.], y);
    mat(
        s,
        c,
        [x - 0.5 * l, x + 0.5 * l, z - 0.5 * w, z + 0.5 * w],
        y + 0.05,
    );
    if s.near() {
        line(
            s,
            CHALK,
            [[x, z - 0.5 * w], [x, z + 0.5 * w]],
            0.1,
            y + 0.08,
        );
        ring(s, [x, z], 1.8, [0., TAU], y + 0.08);
        for side in [-1., 1.] {
            let end = x + side * 0.5 * l;
            let way = if side > 0. { PI } else { 0. };
            ring(
                s,
                [end - side * 1.6, z],
                6.75,
                [way - 1.4, way + 1.4],
                y + 0.08,
            );
            mat(
                s,
                [204, 116, 84],
                [
                    end.min(end - side * 5.8),
                    end.max(end - side * 5.8),
                    z - 2.4,
                    z + 2.4,
                ],
                y + 0.07,
            );
        }
    }
    for side in [-1., 1.] {
        hoop(s, [x + side * 0.5 * l, z], [-side, 0.]);
    }
}

fn half_court(s: &mut Site, [x, z]: [f32; 2]) {
    mat(s, TEAL, [x - 7., x + 7., z - 12.5, z + 12.5], Y + 0.02);
    for side in [-1., 1.] {
        if s.near() {
            let way = -side * 0.5 * PI;
            ring(
                s,
                [x, z + side * 11.],
                6.2,
                [way - 1.3, way + 1.3],
                Y + 0.06,
            );
        }
        hoop(s, [x, z + side * 12.5], [0., -side]);
    }
}

/// A chalk arc of radius `r`.
fn ring(s: &mut Site, at: [f32; 2], r: f32, [from, to]: [f32; 2], y: f32) {
    let n = s.steps(16, 8, 4);
    let p = |k: usize| {
        let a = from + (to - from) * k as f32 / n as f32;
        (Vec2::from(at) + r * Vec2::from_angle(a)).into()
    };
    for k in 0..n {
        line(s, CHALK, [p(k), p(k + 1)], 0.1, y);
    }
}

/// A backboard on its post at `at`, over the court on the side of `way`.
fn hoop(s: &mut Site, at: [f32; 2], way: [f32; 2]) {
    let [at, way] = [Vec2::from(at), Vec2::from(way)];
    let board = at + 1.1 * way;
    s.rod(NET, point(at, Y), point(at, Y + 3.4), 0.09);
    s.rod(NET, point(at, Y + 3.4), point(board, Y + 3.4), 0.07);
    let side = way.perp() * 0.9;
    s.strip(
        CHALK,
        [board - side, board + side],
        [Y + 2.9, Y + 3.95],
        0.06,
    );
    if s.full() {
        let rim = board + 0.4 * way;
        for k in 0..6 {
            let [a, b] = [k, k + 1].map(|k| point(rim + 0.23 * radial(k, 6), Y + 3.05));
            s.rod(HOOP, a, b, 0.02);
        }
    }
}

/// Four walls to play handball and paddleball against.
fn handball(s: &mut Site) {
    mat(s, GREEN, [-304., -290., -8., 49.], Y + 0.02);
    for k in 0..2 {
        let z = 6. + 28. * k as f32;
        s.block(CONCRETE, [-297., z, 12.4, 0.4], COURTS_M, COURTS_M + 4.9);
        if s.near() {
            for side in [-1., 1.] {
                for x in [-303.1, -297., -290.9] {
                    line(
                        s,
                        CHALK,
                        [[x, z + side * 0.3], [x, z + side * 10.6]],
                        0.08,
                        Y + 0.05,
                    );
                }
                let far = z + side * 10.6;
                line(s, CHALK, [[-303.1, far], [-290.9, far]], 0.08, Y + 0.05);
            }
        }
    }
}
