//! Ishibutai, the stone stage: a grave of thirty big stones that has lost its hill, so that you
//! can see how such graves were made, and go in. `+z` is the way in, from the south-west.
use super::*;

/// The platform round the stones, half its side and its top. The room's floor is the old ground.
const SIDE: f32 = 25.;
const TOP: f32 = LOW + 2.4;
const FLOOR: f32 = LOW + 0.1;
/// The room: half as wide, half as long, and its ceiling. The way in is `WAY` wide each side.
const ROOM: Vec2 = Vec2::new(1.75, 3.85);
const CEILING: f32 = FLOOR + 4.8;
const WAY: f32 = 1.2;
const STONE: Colour = [162, 156, 142];
const PALE_STONE: Colour = [182, 174, 158];
const TURF: Colour = [122, 136, 78];

pub(super) fn ishibutai(s: &mut Site) {
    let state = s.phase.unwrap_or("now");
    s.block(TURF, [0., 0., 86., 86.], 0., LOW);
    stones(s, state == "hill");
    if state == "bare" {
        // Fields come right up to the stones, on what is left of the platform.
        for (x, l) in [(-9.4, 14.), (9.4, 14.)] {
            let at = [x, 2., l, 27.];
            s.taper([134, 126, 80], at, 0., TOP - 0.7, [l - 3.4, 22.]);
        }
        s.taper([134, 126, 80], [0., -9., 8., 9.], 0., TOP - 0.7, [6., 6.4]);
        for i in 0..s.steps(40, 24, 10) {
            let p = 2. * 36. * (Vec2::new(spread(i * 5 + 1), spread(i * 11 + 4)) - 0.5);
            if p.abs().max_element() > 19. {
                s.boulder(STONE, p, LOW, 0.4 + 0.5 * spread(i * 3));
            }
        }
        return;
    }
    platform(s);
    moat(s);
    if state == "hill" {
        hill(s);
        return;
    }
    // The path for people who come to look, and cherry trees.
    for i in 0..18 {
        let way = radial(i, 18);
        let p = way / way.abs().max_element() * 40.;
        if p.y < 34. {
            let r = 2.2 + 0.8 * spread(i * 3);
            s.post(TRUNK, p, &[(0.24, 0.), (0.18, LOW + 2.6)], 6);
            let crown = [
                (0.8 * r, LOW + 1.9),
                (r, LOW + 3.),
                (0.6 * r, LOW + 4.4),
                (0., LOW + 4.9),
            ];
            s.post([216, 178, 176], p, &crown, s.steps(9, 7, 5));
        }
    }
    s.block([190, 180, 156], [0., 36., 78., 3.], 0., LOW + 0.1);
}

/// Earth faced with stones the size of loaves, with a cut through it to the door.
fn platform(s: &mut Site) {
    let cut = ROOM.x + 0.9;
    let ends = [[-SIDE, -cut], [cut, SIDE]];
    for [a, b] in ends {
        let at = [0.5 * (a + b), 0., b - a, 2. * SIDE];
        s.block(TURF, at, 0., TOP);
    }
    let back = ROOM.y + 1.2;
    s.block(
        TURF,
        [0., -0.5 * (SIDE + back), 2. * cut, SIDE - back],
        0.,
        TOP,
    );
    // The stones on its slope.
    let r = SIDE + 0.7;
    let n = s.steps(26, 16, 8);
    s.with_finish(Finish::Stone, |s| {
        for (turn, open) in [
            (0., false),
            (0.5 * PI, false),
            (PI, false),
            (-0.5 * PI, true),
        ] {
            s.placed(Vec2::ZERO, turn, |s| {
                for i in 0..n {
                    let u = 2. * r * ((i as f32 + 0.5) / n as f32 - 0.5);
                    let w = 2. * r / n as f32;
                    // `placed` by a quarter turn back brings `+x` round to `-z`.
                    let gap = open && false;
                    if gap || (turn == 0.5 * PI && u.abs() < cut + 0.5 * w) {
                        continue;
                    }
                    let lift = 0.12 * spread(i * 7 + (turn.abs() * 3.) as usize);
                    let at = [r, u, 1.8, w * 1.02];
                    s.taper(PALE_STONE, at, 0., TOP - 0.1 + lift, [0.5, w * 1.02]);
                }
            });
        }
    });
}

/// The dry moat, and the bank outside it.
fn moat(s: &mut Site) {
    let (a, b) = (SIDE + 1.6, SIDE + 10.);
    for (turn, open) in [
        (0., false),
        (0.5 * PI, true),
        (PI, false),
        (-0.5 * PI, false),
    ] {
        s.placed(Vec2::ZERO, turn, |s| {
            let mid = 0.5 * (a + b);
            s.block([150, 142, 112], [mid, 0., b - a, 2. * a], 0., LOW + 0.05);
            let bank = [b + 1.8, 0., 3.6, 2. * b + 7.2];
            if open {
                for v in [-1., 1.] {
                    let l = b + 1.;
                    let at = [bank[0], v * (3. + 0.5 * l), 3.6, l];
                    s.taper(TURF, at, 0., LOW + 1.4, [1.2, l]);
                }
            } else {
                s.taper(TURF, bank, 0., LOW + 1.4, [1.2, bank[3]]);
            }
        });
    }
}

/// The hill that was here: square, in two steps, with stones all over it.
fn hill(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        for (w, lo, hi) in [(46., TOP, TOP + 4.6), (30., TOP + 4.6, TOP + 8.8)] {
            // Two halves and a back leave the way in open.
            for v in [-1., 1.] {
                let l = 0.5 * w - WAY;
                let at = [v * (WAY + 0.5 * l), 0., l, w];
                s.taper(PALE_STONE, at, lo, hi, [l - 1.6, w - 5.]);
            }
        }
    });
    let at = [0., -2., 2. * WAY + 5., 38.];
    s.taper(TURF, at, CEILING + 2.6, TOP + 8.9, [2. * WAY + 5., 22.]);
}

/// The room and the way in. Thirty stones; the two on top weigh as much as a dozen elephants.
fn stones(s: &mut Site, buried: bool) {
    s.block([172, 160, 132], [0., 11., 4., 32.], 0., FLOOR);
    let mut seed = 1;
    let mut lay = |s: &mut Site, at: [f32; 3], half: [f32; 3]| {
        seed += 1;
        let c = if seed % 3 == 0 { PALE_STONE } else { STONE };
        s.megalith(c, at.into(), half.into(), seed);
    };
    for v in [-1., 1.] {
        // Three rows of stones in each side wall, each leaning in a little further.
        for (row, lean) in [(0, 1.02), (1, 0.98), (2, 0.86)] {
            let n = [3, 2, 3][row];
            for i in 0..n {
                let l = ROOM.y / n as f32;
                let z = 2. * ROOM.y * ((i as f32 + 0.5) / n as f32 - 0.5);
                let y = FLOOR + 0.8 + 1.6 * row as f32;
                let deep = 1. + 0.3 * spread(i * 3 + row);
                lay(s, [v * (ROOM.x * lean + deep), y, z], [deep, 0.9, l + 0.12]);
            }
        }
        // The way in, lower, without a roof any more.
        for i in 0..6 {
            let z = ROOM.y + 1.1 + 1.9 * i as f32;
            let tall = 1.25 + 0.2 * spread(i * 5 + 2);
            lay(
                s,
                [v * (WAY + 0.75), FLOOR + tall - 0.2, z],
                [0.75, tall, 1.02],
            );
        }
        // The stones over the door's two sides.
        lay(
            s,
            [v * (WAY + 1.1), FLOOR + 3.9, ROOM.y + 0.9],
            [1.1, 1.3, 0.9],
        );
    }
    lay(s, [0., FLOOR + 1.3, -ROOM.y - 0.9], [2.3, 1.5, 0.95]);
    lay(s, [0., FLOOR + 3.7, -ROOM.y - 0.8], [2.2, 1.2, 0.95]);
    // The ceiling: the south stone, 77 tons, and the north one, 60.
    lay(s, [0., CEILING + 1.35, 2.3], [2.9, 1.45, 2.6]);
    lay(s, [0., CEILING + 1.2, -2.7], [2.7, 1.3, 2.4]);
    if buried {
        // Earth behind the stones, up to the hill's foot.
        for v in [-1., 1.] {
            s.block(TURF, [v * 5.4, 4., 3.2, 24.], 0., TOP);
        }
    }
    let half = Vec3::new(ROOM.x, 2.4, ROOM.y);
    let at = Vec3::new(0., FLOOR + 2.4, 0.);
    s.m.light(at, 6., [at - half, at + half]);
}
