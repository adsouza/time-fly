//! Mud. There's a great deal of it and somebody needs every bit.
use super::*;

const MUD: Colour = [152, 138, 116];
const WET: Colour = [132, 142, 138];

/// How much of a gully there is at `p`, in mud that's drying: nothing up to one.
fn gully(p: Vec2) -> f32 {
    let a = (p.y + 16. * (0.028 * p.x).sin()).abs();
    let b = (p.y - 58. - 0.5 * p.x + 9. * (0.05 * p.x).sin()).abs();
    let c = (p.y + 66. + 0.4 * p.x + 7. * (0.06 * p.x).cos()).abs();
    [a, b, c]
        .into_iter()
        .map(|d| ease(7., 1., d))
        .fold(0., f32::max)
}

fn mud(p: Vec2) -> Colour {
    let k = (0.4 * p.x + 2. * (0.12 * p.y).sin()).sin();
    let shine = 0.5 * (0.06 * p.x + 0.05 * p.y).sin() + 0.2;
    mix(tone(MUD, (4. * k) as i32), WET, gully(p).max(0.8 * shine))
}

/// A very small bird. If you see one with a spoon on its face, write it down.
fn peep(s: &mut Site, p: Vec2, i: usize, lo: f32) {
    let c = [[168, 142, 112], FEATHER, [142, 126, 108], [186, 112, 82]][i % 4];
    s.placed(p, TAU * odd(i + 1301), |s| {
        s.taper(c, [0., 0., 0.42, 0.22], lo + 0.16, lo + 0.44, [0.28, 0.12]);
        if s.full() {
            s.block(SOOT, [0.3, 0., 0.24, 0.05], lo + 0.3, lo + 0.36);
        }
    });
}

/// Tiaozini, on the Yellow Sea: a service station, for birds. The mud's at `+x`.
pub(super) fn tiaozini(s: &mut Site) {
    let phase = s.phase.unwrap_or("roost");
    let half = [230., 170.];
    let roost = phase == "roost";
    let isle = |p: Vec2| {
        [
            (-104., -40., 26., 15.),
            (-142., 16., 22., 24.),
            (-94., 48., 20., 26.),
            (-160., -52., 14., 10.),
        ]
        .into_iter()
        .map(|(x, z, l, w)| {
            ((p - Vec2::new(x, z)) / Vec2::new(l, w)).length()
                + 0.12 * (0.2 * p.x + 0.3 * p.y).sin()
        })
        .fold(f32::MAX, f32::min)
    };
    let high = |p: Vec2| {
        let flat = 0.5 + 0.12 * (0.05 * p.x).sin() - 0.4 * gully(p);
        if !roost {
            return flat;
        }
        let wall = 4.2 * ease(9., 3.5, p.x.abs());
        let dyke = 2. * ease(6., 3., (p.x + 62.).abs());
        let in_pond = 0.1 + 0.9 * ease(1.06, 0.9, isle(p));
        if p.x > 0. {
            flat.max(wall)
        } else if p.x > -62. {
            wall.max(dyke)
        } else {
            dyke.max(in_pond)
        }
    };
    ground(s, half, [128, 94], high, |p, y, _| {
        if !roost || p.x > 9. {
            return mud(p);
        }
        if p.x > -9. {
            return if p.x.abs() < 2.6 {
                [172, 168, 160]
            } else {
                [156, 160, 142]
            };
        }
        if y < 0.3 {
            [104, 132, 132]
        } else if (p.x + 62.).abs() < 6. {
            [146, 152, 98]
        } else if p.x > -62. {
            [122, 138, 92]
        } else {
            mix(MUD, [146, 148, 98], 0.5 + 0.5 * (0.2 * p.x).sin())
        }
    });
    let hi = |p: Vec2| high(p) + LOW;
    // The tide's coming in, so they've all got to stand somewhere.
    for i in 0..s.steps(900, 460, 0) {
        let p = Vec2::new(-190. + 370. * odd(i + 1), -128. + 256. * odd(i + 1001));
        if (p / Vec2::from(half)).length() > 0.76 || p.x.abs() < 10. {
            continue;
        }
        let here = if roost && p.x < 0. {
            isle(p) < 0.92
        } else {
            gully(p) < 0.3 && (i % 3 == 0 || !roost)
        };
        if here {
            peep(s, p, i, hi(p));
        }
    }
    for i in 0..s.steps(300, 160, 0) {
        // On their island, all pointing the same way, like people at a bus stop.
        let (c, l) = [
            (Vec2::new(-104., -40.), Vec2::new(22., 12.)),
            (Vec2::new(-142., 16.), Vec2::new(18., 20.)),
        ][i % 2];
        let p = c + Vec2::from_angle(TAU * odd(i + 71)) * l * odd(i + 471).sqrt();
        if roost {
            peep(s, p, i, hi(p));
        }
    }
    for i in 0..26 {
        let p = Vec2::new(24. + 90. * odd(i + 61), -70. + 140. * odd(i + 161));
        bird(s, FEATHER, p, TAU * odd(i + 261), hi(p) - 0.1, 0.6);
    }
    for i in 0..s.steps(90, 50, 50) {
        // A flock, turning over all at once. Nobody's in charge.
        let a = TAU * odd(i + 91);
        let r = 26. * odd(i + 191).sqrt();
        let at = Vec3::new(
            60. + 1.6 * r * a.cos(),
            26. + 0.5 * r * a.sin(),
            -30. + 0.7 * r * (a + 1.).sin(),
        );
        glider(s, [196, 186, 170], at, 0.6, 0.9);
    }
    if roost {
        for i in 0..6 {
            let p = Vec2::new(-68. - 3. * odd(i), -74. + 9. * i as f32);
            let coat = [156, 122, 88];
            beast(
                s,
                Beast {
                    coat,
                    size: [1.9, 1.2, 0.5],
                    horns: 0.8,
                },
                p,
                0.6 * odd(i),
                hi(p),
            );
        }
        // A hut to look out of. It's for people. The birds have been very patient about it.
        let y = 4.2 + LOW;
        s.block([172, 142, 106], [-4., 26., 4.4, 13.], y - 2., y + 2.8);
        s.ridged([112, 92, 74], [-4., 26., 5.6, 14.4], y + 2.8, 1.4);
        for i in 0..5 {
            let at = Vec3::new(-6.2, y + 1.3, 21. + 2.5 * i as f32);
            pane(s, SOOT, at, Vec2::NEG_X, [1.8, 0.5]);
        }
        folk(s, &[(1., -8.), (0.6, -10.), (1.2, 8.), (0.4, 38.)], y);
        for z in [-52., 76.] {
            s.block([206, 208, 210], [3., z, 0.24, 0.24], y - 0.6, y + 6.);
            s.block(SOOT, [2.6, z, 0.9, 0.4], y + 5.8, y + 6.3);
        }
    } else {
        // And a few milu, who've got the wrong feet for a deer, and the right ones for this.
        for i in 0..5 {
            let p = Vec2::new(-50. - 6. * i as f32, 20. + 9. * odd(i));
            let coat = [156, 122, 88];
            beast(
                s,
                Beast {
                    coat,
                    size: [1.9, 1.2, 0.5],
                    horns: 0.8,
                },
                p,
                TAU * odd(i + 8),
                hi(p),
            );
        }
    }
}

/// Somebody on a mud sled: one knee on, one foot behind, and it goes.
fn sled(s: &mut Site, p: Vec2, turn: f32, lo: f32, c: Colour) {
    s.placed(p, turn, |s| {
        s.block([186, 156, 112], [0., 0., 2.2, 0.44], lo, lo + 0.08);
        s.rod(
            [186, 156, 112],
            Vec3::new(1.1, lo + 0.04, 0.),
            Vec3::new(1.6, lo + 0.4, 0.),
            0.1,
        );
        if !s.near() {
            return;
        }
        s.post(
            [206, 172, 92],
            Vec2::new(0.6, 0.),
            &[(0.3, lo + 0.06), (0.34, lo + 0.5)],
            7,
        );
        s.taper(c, [-0.2, 0., 0.7, 0.4], lo + 0.3, lo + 0.86, [0.5, 0.3]);
        s.block([226, 186, 152], [0.2, 0., 0.22, 0.22], lo + 0.8, lo + 1.04);
        s.post(
            [236, 226, 196],
            Vec2::new(0.2, 0.),
            &[(0.34, lo + 1.), (0., lo + 1.24)],
            7,
        );
        s.rod(
            SOOT,
            Vec3::new(-0.3, lo + 0.4, 0.16),
            Vec3::new(-1.3, lo, 0.2),
            0.08,
        );
    });
}

/// Beolgyo, on the south coast of Korea, where the ladies go to work on a plank. The mud's at `+z`.
pub(super) fn beolgyo(s: &mut Site) {
    let phase = s.phase.unwrap_or("listed");
    let half = [190., 160.];
    let edge = |p: Vec2| -12. + 8. * (0.035 * p.x).sin() - p.y;
    let high = |p: Vec2| {
        let d = edge(p);
        let q = Vec2::new(p.y - 74., p.x);
        let hill = 15. * ease(64., 118., d) * (0.8 + 0.2 * (0.05 * p.x).sin());
        if d < 0. {
            0.4 - 0.36 * gully(q)
        } else {
            0.4 + 1.8 * ease(0., 6., d) + hill
        }
    };
    ground(s, half, [112, 96], high, |p, y, steep| {
        let d = edge(p);
        if d < 0. {
            tone(mud(Vec2::new(p.y - 74., p.x)), -12)
        } else if d < 5. && phase == "listed" {
            [182, 178, 170]
        } else if y > 3.4 || steep > 0.4 {
            [94, 112, 66]
        } else {
            mix(
                [172, 156, 108],
                [142, 156, 92],
                0.5 + 0.6 * (0.09 * p.x).sin(),
            )
        }
    });
    let hi = |p: Vec2| high(p) + LOW;
    for i in 0..s.steps(190, 120, 120) {
        let p = Vec2::new(-150. + 300. * odd(i + 2), -128. + 80. * odd(i + 402));
        if edge(p) > 68. && (p / Vec2::from(half)).length() < 0.77 {
            tree(
                s,
                tone([72, 98, 58], (20. * odd(i)) as i32 - 10),
                p,
                high(p),
                6. + 5. * odd(i + 802),
            );
        }
    }
    // Reeds, which are where you'd be if you were a crab and had heard something.
    for i in 0..s.steps(420, 200, 0) {
        let p = Vec2::new(-130. + 64. * odd(i + 12), -10. + 60. * odd(i + 612));
        if edge(p) < -2. && gully(Vec2::new(p.y - 74., p.x)) < 0.4 {
            let c = tone([196, 170, 112], (20. * odd(i)) as i32 - 10);
            s.post(
                c,
                p,
                &[(0.6, hi(p) - 0.2), (0.8, hi(p) + 1.4), (0.2, hi(p) + 2.)],
                5,
            );
        }
    }
    for i in 0..34 {
        let p = Vec2::new(-60. + 170. * odd(i + 31), 40. + 64. * odd(i + 131));
        let c = if i % 3 == 0 { FEATHER } else { [112, 112, 118] };
        bird(s, c, p, TAU * odd(i + 231), hi(p) - 0.1, 0.8);
    }
    for i in 0..s.steps(200, 90, 0) {
        let p = Vec2::new(-90. + 220. * odd(i + 61), 20. + 90. * odd(i + 661));
        if gully(Vec2::new(p.y - 74., p.x)) < 0.3 && (p / Vec2::from(half)).length() < 0.77 {
            peep(s, p, i, hi(p) - 0.05);
        }
    }
    if phase == "quiet" {
        return;
    }
    let new = phase != "sleds";
    mud_houses(s, new, &hi);
    let coats = [
        [196, 72, 82],
        [92, 112, 152],
        [152, 92, 142],
        [226, 216, 196],
        [92, 132, 102],
    ];
    for i in 0..12 {
        let p = Vec2::new(-34. + 9.5 * i as f32, 8. + 34. * odd(i + 5));
        sled(
            s,
            p,
            PI / 2. + 1.1 * odd(i + 15) - 0.5,
            hi(p) - 0.04,
            coats[i % if new { 5 } else { 1 } + usize::from(!new) * 3],
        );
    }
    for i in 0..5 {
        let p = Vec2::new(60. + 9. * i as f32, 0.);
        sled(s, p, PI / 2., hi(p) - 0.04, coats[3]);
    }
    if new {
        // Concrete, down into the mud. It's a slide, for boats.
        s.block([186, 182, 174], [34., 6., 5., 34.], 0.4, 1.5);
        for (i, x) in [24., 44., 54.].into_iter().enumerate() {
            let p = Vec2::new(x, 16. + 3. * odd(i));
            s.placed(p, 1.4 + 0.2 * odd(i), |s| {
                let y = high(p) + LOW;
                s.taper(
                    [226, 226, 222],
                    [0., 0., 6., 1.5],
                    y - 0.2,
                    y + 0.9,
                    [8., 2.2],
                );
                s.block([82, 142, 182], [0., 0., 7.4, 2.24], y + 0.6, y + 0.8);
                s.block([226, 226, 222], [-1.4, 0., 1.8, 1.5], y + 0.8, y + 2.4);
            });
        }
        folk(
            s,
            &[(34., -6.), (35., -2.), (20., -22.), (-8., -24.)],
            hi(Vec2::new(34., -22.)),
        );
    } else {
        folk(
            s,
            &[(34., -20.), (12., -22.), (-8., -24.)],
            hi(Vec2::new(34., -22.)),
        );
    }
    if phase == "listed" {
        mud_path(s);
    }
}

fn mud_houses(s: &mut Site, new: bool, hi: &dyn Fn(Vec2) -> f32) {
    for i in 0..13 {
        let p = Vec2::new(
            -56. + 21. * (i % 7) as f32 + 5. * odd(i),
            -38. - 21. * (i / 7) as f32,
        );
        let y = hi(p);
        let roof = match (new, i % 3) {
            (false, _) => [186, 162, 112],
            (_, 0) => [62, 112, 168],
            (_, 1) => [72, 78, 86],
            _ => [196, 96, 72],
        };
        house(s, [[226, 216, 194], roof], [p.x, p.y, 8.4, 4.8], y, 2.3);
        // Every house has got a wall and some very big pots, with last winter's dinner in.
        s.block(
            [166, 156, 138],
            [p.x, p.y + 6.4, 11., 0.5],
            y - 0.6,
            y + 1.1,
        );
        for k in 0..3 {
            let q = Vec2::new(p.x + 5.6, p.y - 1. + 1.1 * k as f32);
            s.post(
                [112, 72, 52],
                q,
                &[(0.3, y - 0.2), (0.48, y + 0.5), (0.3, y + 0.9)],
                7,
            );
        }
    }
}

fn mud_path(s: &mut Site) {
    // And a path to look at it from, with a roof at the end, for when you've looked.
    for i in 0..13 {
        let p = Vec2::new(-66., -14. + 4. * i as f32);
        s.block([172, 142, 106], [p.x, p.y, 2.2, 4.], 2.6, 2.8);
        for x in [-1., 1.] {
            s.block(OAK, [p.x + x, p.y, 0.16, 0.16], -0.4, 3.8);
        }
    }
    s.block([172, 142, 106], [-66., 40., 8., 8.], 2.6, 2.84);
    for (x, z) in [(-3.4, -3.4), (3.4, -3.4), (3.4, 3.4), (-3.4, 3.4)] {
        s.block(OAK, [-66. + x, 40. + z, 0.3, 0.3], -0.4, 5.6);
    }
    s.ridged([72, 78, 86], [-66., 40., 9.4, 9.4], 5.5, 2.2);
    folk(
        s,
        &[(-66., 8.), (-66., 10.), (-64., 38.), (-68., 42.)],
        2.84,
    );
}
