//! Castelgrande, on the rock that shut the valley to anybody who wanted over the Alps. `+x` is east and
//! `+z` south. The hill comes from the game's ground.
use super::*;

const STONE: Colour = [158, 150, 136];
const PALE: Colour = [186, 178, 160];
const ROCK: Colour = [134, 130, 120];
const ROOF: Colour = [128, 116, 104];

pub(super) fn castle(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let old = phase == "bishop";
    let line = [
        Vec2::new(-46., -24.),
        Vec2::new(-8., -30.),
        Vec2::new(26., -24.),
        Vec2::new(44., -6.),
        Vec2::new(38., 22.),
        Vec2::new(14., 50.),
        Vec2::new(-26., 68.),
        Vec2::new(-62., 70.),
        Vec2::new(-72., 30.),
    ];
    s.polygon([134, 154, 96], &line, 0., LOW);
    s.with_finish(Finish::Stone, |s| {
        for i in 0..line.len() {
            let [a, b] = [line[i], line[(i + 1) % line.len()]];
            s.strip(ROCK, [a, b], [-18., 0.6], 4.);
            if s.near() {
                s.boulder(ROCK, a, -12., 6.);
                s.boulder(ROCK, 0.5 * (a + b), -11., 5.);
            }
        }
        if old {
            ringed(s, STONE, &line, [0., 4.6], 1.6, false);
        } else {
            ringed(s, STONE, &line, [0., 8.], 1.8, true);
        }
        white(s);
        if !old {
            black(s);
            long_walls(s);
        }
        south_wing(s, old);
        if phase == "now" {
            arsenal(s);
        }
    });
    for (i, (x, z)) in [(16., 26.), (-46., 44.), (-52., 14.)]
        .into_iter()
        .enumerate()
    {
        if !old {
            tree(s, Vec2::new(x, z), 8., i);
        }
    }
}

/// A tall slim tower with teeth on top and hardly a window.
fn slim(s: &mut Site, p: Vec2, [l, w, top]: [f32; 3]) {
    s.block(STONE, [p.x, p.y, l, w], (top - 30.).min(0.), top);
    let [x, z] = [0.5 * l - 0.35, 0.5 * w - 0.35];
    let c = [
        Vec2::new(-x, -z),
        Vec2::new(x, -z),
        Vec2::new(x, z),
        Vec2::new(-x, z),
    ];
    for i in 0..4 {
        s.merlons(
            PALE,
            [p + c[i], p + c[(i + 1) % 4]],
            top,
            1.9,
            [1.1, 1.5, 0.7],
        );
    }
    for (k, v) in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y]
        .into_iter()
        .enumerate()
    {
        let far = if v.x == 0. { 0.5 * w } else { 0.5 * l } + 0.03;
        for y in [8., 15., 21.].into_iter().filter(|y| y + 3. < top) {
            s.square_pane(DARK, point(p + v * far, y + k as f32 * 0.7), v, [0.5, 1.5]);
        }
    }
}

fn white(s: &mut Site) {
    slim(s, Vec2::new(4., -15.), [7., 8., 27.]);
    let line = [
        Vec2::new(-6., -24.),
        Vec2::new(20., -22.),
        Vec2::new(20., 0.),
        Vec2::new(-6., -2.),
    ];
    ringed(s, STONE, &line, [0., 7.], 1.3, true);
}

fn black(s: &mut Site) {
    slim(s, Vec2::new(-38., -5.), [10.4, 9.6, 28.]);
    for (a, b) in [
        ((-33., -5.), (-6., -12.)),
        ((-40., 0.), (-68., 32.)),
        ((-36., 0.), (-22., 20.)),
    ] {
        let ends = [Vec2::from(a), Vec2::from(b)];
        s.strip(STONE, ends, [0., 6.4], 1.3);
        s.merlons(STONE, ends, 6.4, 2.3, [1.2, 1.2, 0.6]);
    }
}

/// The dukes of Milan ran the wall on from the castle, down over the hill toward the river.
fn long_walls(s: &mut Site) {
    let steps = [
        ([-72., 30.], [-92., 28.], -6., 3.),
        ([-92., 28.], [-112., 27.], -12., -2.),
        ([-112., 27.], [-132., 26.], -18., -7.),
        ([-132., 26.], [-152., 25.], -24., -12.),
    ];
    for (a, b, lo, top) in steps {
        let [a, b] = [Vec2::from(a), Vec2::from(b)];
        for side in [-1., 1.] {
            let k = Vec2::Y * side * 2.4;
            s.strip(STONE, [a + k, b + k], [lo - 12., top], 1.3);
            s.merlons(STONE, [a + k, b + k], top, 2.3, [1.2, 1.2, 0.6]);
        }
        s.strip(PALE, [a, b], [lo - 12., top - 1.6], 4.2);
    }
    slim(s, Vec2::new(-112., 27.), [7., 8., 6.]);
}

fn south_wing(s: &mut Site, old: bool) {
    let line = [Vec2::new(-46., 12.), Vec2::new(-57., 62.)];
    let mid = 0.5 * (line[0] + line[1]);
    let long = line[0].distance(line[1]);
    s.placed(mid, (line[1] - line[0]).to_angle(), |s| {
        let top = if old { 8. } else { 11. };
        s.range([STONE, ROOF], [0., 0., long, 11.], top, 3.6);
    });
    if !old {
        s.placed(Vec2::new(-22., 63.), -0.2, |s| {
            s.range([STONE, ROOF], [0., 0., 44., 10.], 10., 3.4);
        });
    }
}

/// The federal arsenal, and the lift that comes up through the rock since 1992.
fn arsenal(s: &mut Site) {
    s.placed(Vec2::new(27., 20.), 1.9, |s| {
        s.range([PALE, ROOF], [0., 0., 34., 11.], 9., 3.);
    });
    s.with_finish(Finish::Matte, |s| {
        s.block([170, 168, 162], [28., -8., 6., 6.], 0., 3.6);
        s.block(DARK, [25., -8., 0.3, 3.], LOW, 3.);
    });
}
