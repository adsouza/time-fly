//! The great mosque of the Qal'a of the Beni Hammad: a capital of 1007 in the mountains, left to the
//! goats by 1152. The minaret stands in the middle of its north wall, plain on every side but the
//! one that looks into the court.
//!
//! `+x` is east, `+z` south.
use super::*;

const LIMESTONE: Colour = [188, 160, 122];
const OLD: Colour = [170, 144, 110];
const GREEN: Colour = [78, 146, 128];
const FIELD: Colour = [158, 142, 100];
const HALF: Vec2 = Vec2::new(26.6, 30.6);
const TOWER: Vec2 = Vec2::new(0., -29.);
/// Where the court ends and the hall begins.
const HALL: f32 = -3.7;

pub(super) fn mosque(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    let whole = stage == "mosque";
    s.block(
        if whole { FLAGS } else { FIELD },
        [0., 0., 60., 68.],
        0.,
        LOW,
    );
    if whole {
        standing(s);
    } else {
        fallen(s, stage);
    }
    minaret(s, stage);
}

fn standing(s: &mut Site) {
    let door = [2.6, 4.];
    s.room(
        LIMESTONE,
        [0., 0., 53.2, 61.2],
        1.2,
        [0., 7.],
        [door, door, [0.; 2], [0.; 2]],
    );
    s.teeth(LIMESTONE, [0., 0., 53.2, 61.2], 7., 1.6);
    // Thirteen aisles under tiled roofs, and a walk round the court.
    let deep = HALF.y - 1.2 - HALL;
    let mid = HALL + 0.5 * deep;
    for i in 0..13 {
        let x = 3.9 * (i as f32 - 6.);
        s.block(LIMESTONE, [x, mid, 3.88, deep], 6., 7.2);
        s.taper(ROSY, [x, mid, 3.88, deep], 7.2, 8.7, [0.2, deep]);
        if s.near() {
            let wide = if i == 6 { 3.2 } else { 2.9 };
            s.bay(
                LIMESTONE,
                Vec2::new(x, HALL + 0.5),
                0.,
                [wide, 4.8, 6.4],
                [3.9 - wide, 1.],
                false,
            );
        }
    }
    s.block(LIMESTONE, [0., mid + 1., 50., deep - 2.], 0., 6.);
    let long = HALL + HALF.y - 1.2;
    let z = HALL - 0.5 * long;
    for side in [-1., 1.] {
        s.block(ROSY, [side * 23.2, z, 4.4, long], 5.2, 5.8);
        for k in 0..s.steps(7, 7, 3) {
            let q = Vec2::new(side * 21.2, HALL - 2. - 3.7 * k as f32);
            s.post(GYPSUM, q, &[(0.3, 0.), (0.26, 5.2)], s.steps(8, 6, 4));
        }
    }
    s.block(FLAGS, [0., -14., 11.2, 5.4], 0., LOW + 0.2);
}

const ROSY: Colour = [172, 104, 74];

fn fallen(s: &mut Site, stage: &str) {
    let corner = [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]].map(|p| Vec2::from(p) * HALF);
    let h = if stage == "ruin" {
        [1., 4.2]
    } else {
        [0.9, 1.9]
    };
    for i in 0..4 {
        let (a, b) = (corner[i], corner[(i + 1) % 4]);
        for k in 0..5 {
            let at = |k: usize| a.lerp(b, k as f32 / 5.);
            if (i != 0 || k != 2) && spread(i * 7 + k * 3) > 0.2 {
                worn_wall(s, OLD, [at(k), at(k + 1)], 1.3, h, i * 5 + k);
            }
        }
    }
    // The feet of the hall's columns.
    for i in 0..12 {
        for k in 0..7 {
            let seed = i * 7 + k;
            if spread(seed * 5) < if stage == "ruin" { 0.6 } else { 0.25 } {
                continue;
            }
            let p = Vec2::new(3.9 * (i as f32 - 5.5), HALL + 2.6 + 4.2 * k as f32);
            s.block(
                LIMESTONE,
                [p.x, p.y, 1.1, 1.1],
                0.,
                LOW + 0.3 + 0.5 * spread(seed),
            );
        }
    }
    if stage == "ruin" {
        for i in 0..s.steps(22, 12, 5) {
            let p = Vec2::new(46. * (spread(i * 3) - 0.5), 24. * spread(i * 5) - 2.);
            let r = 1. + 1.4 * spread(i * 7);
            s.post(OLD, p, &[(r, 0.4), (0.5 * r, 1.2), (0., 1.5)], 5 + i % 2);
        }
    }
}

fn minaret(s: &mut Site, stage: &str) {
    const WIDE: f32 = 6.5;
    let top = match stage {
        "mosque" => 25.,
        "ruin" => 22.6,
        _ => 24.7,
    };
    let c = if stage == "ruin" { OLD } else { LIMESTONE };
    s.with_finish(Finish::Stone, |s| {
        s.block(c, [TOWER.x, TOWER.y, WIDE, WIDE], 0., 21.);
        if stage == "ruin" {
            s.block(c, [-1.4, TOWER.y - 0.6, 3.7, 5.2], 21., top);
        } else {
            s.block(c, [TOWER.x, TOWER.y, WIDE, WIDE], 21., top);
        }
    });
    if stage == "mosque" {
        s.teeth(c, [TOWER.x, TOWER.y, WIDE, WIDE], top, 1.5);
        s.block(c, [TOWER.x, TOWER.y, 3., 3.], top, top + 3.6);
        s.cupola(c, TOWER, top + 3.6, 1.5, 1.6);
    }
    // The side toward the court: three upright strips, the outer two grooved from top to bottom.
    let z = TOWER.y + 0.5 * WIDE;
    s.panel(NIGHT, Vec2::new(0., z), Vec2::Y, [1.3, 2.7], LOW);
    for x in [-2.1, 2.1] {
        for (lo, h) in [(3.6, 8.2), (12.4, 7.8)] {
            s.panel([126, 104, 78], Vec2::new(x, z), Vec2::Y, [1.05, h], lo);
        }
    }
    for lo in [5., 10., 15.] {
        s.panel([140, 116, 88], Vec2::new(0., z), Vec2::Y, [1.9, 3.8], lo);
        s.panel(
            NIGHT,
            Vec2::new(0., z + 0.06),
            Vec2::Y,
            [0.7, 1.5],
            lo + 0.8,
        );
        if s.near() && stage != "ruin" {
            pane(s, GREEN, Vec3::new(0., lo + 3.9, z), Vec2::Y, [1.9, 0.34]);
        }
    }
    if s.near() {
        for x in [-2.8, -1.3, 1.3, 2.8] {
            pane(s, GREEN, Vec3::new(x, 20.4, z), Vec2::Y, [0.4, 0.4]);
        }
    }
}
