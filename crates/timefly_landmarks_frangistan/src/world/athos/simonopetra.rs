//! Simonopetra on Mount Athos: seven floors of monastery hung round a rock, 330 metres over the sea, with
//! balconies that you can see through. `+x` is east and `+z` is south, where the drop is.
use super::*;

/// How high the head of the rock is over the ground below it.
const HEAD: f32 = 26.;
const WALLS: Colour = [214, 202, 176];
const ROOFS: Colour = [134, 116, 104];

pub(super) fn monastery(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    s.block(SCRUB, [0., 2., 126., 112.], 0., 0.62);
    let at = Vec2::new(-8., -4.);
    s.placed(at, 0., |s| {
        let ring = |k: f32| -> Vec<Vec2> {
            [
                (46., -10.),
                (34., -26.),
                (4., -34.),
                (-26., -22.),
                (-36., 4.),
                (-34., 30.),
                (-10., 32.),
                (18., 24.),
                (44., 12.),
            ]
            .map(|(x, z)| k * Vec2::new(x, z))
            .to_vec()
        };
        let rings = [(ring(1.24), 0.), (ring(1.08), 12.), (ring(0.86), HEAD)];
        s.crag(&[ROCK, [138, 132, 122], SCRUB], &rings, 9., 0.03);
    });
    church(s);
    // On the south and west the walls start far down and climb past the head of the rock.
    if phase == "old" {
        hung(
            s,
            Vec2::new(-10., 14.),
            -0.2,
            [26., 12.],
            [8., HEAD + 9.],
            false,
        );
        s.block(WALLS, [12., -12., 9., 9.], HEAD - 4., HEAD + 20.);
        s.taper(
            ROOFS,
            [12., -12., 10., 10.],
            HEAD + 19.9,
            HEAD + 23.,
            [0.4, 0.4],
        );
    } else {
        hung(
            s,
            Vec2::new(-10., 17.),
            -0.27,
            [31., 13.],
            [3., HEAD + 9.],
            true,
        );
        hung(
            s,
            Vec2::new(-34., 15.),
            1.95,
            [36., 12.],
            [2., HEAD + 7.],
            true,
        );
        s.block(WALLS, [12., -14., 7., 7.], HEAD - 4., HEAD + 13.);
        s.taper(
            ROOFS,
            [12., -14., 8., 8.],
            HEAD + 12.9,
            HEAD + 15.4,
            [0.4, 0.4],
        );
    }
    if phase == "now" {
        hung(
            s,
            Vec2::new(29., 0.),
            -0.19,
            [37., 12.],
            [8., HEAD + 10.],
            true,
        );
        hung(
            s,
            Vec2::new(-9., -23.),
            -0.75,
            [30., 11.],
            [HEAD - 8., HEAD + 5.],
            false,
        );
    }
    aqueduct(s);
    for (x, z, h) in [
        (40., -24., 11.),
        (46., -20., 9.),
        (-46., -18., 10.),
        (34., -32., 12.),
    ] {
        s.cypress(Vec2::new(x, z), 0., h);
    }
}

/// A wing whose long wall on `+z` drops down the rock, with a balcony on every upper floor.
fn hung(s: &mut Site, p: Vec2, turn: f32, [l, w]: [f32; 2], [lo, hi]: [f32; 2], open: bool) {
    s.placed(p, turn, |s| {
        s.with_finish(Finish::Stone, |s| {
            s.taper(
                WALLS,
                [0., 0., l + 2., w + 2.4],
                (lo - 4.).max(0.),
                HEAD - 4.,
                [l, w],
            );
        });
        s.block(WALLS, [0., 0., l, w], HEAD - 4.1, hi);
        s.taper(
            ROOFS,
            [0., 0., l + 1.6, w + 1.6],
            hi - 0.1,
            hi + 2.8,
            [l - w, 0.4],
        );
        let floors = ((hi - 14.) / 3.2) as usize;
        for v in [Vec2::Y, Vec2::NEG_Y] {
            for f in 0..floors {
                let y = hi - 2.6 - 3.2 * f as f32;
                if y < lo + 3. || (v.y < 0. && y < HEAD) {
                    continue;
                }
                // The battered foot stands out further the lower it is.
                let out = if y < HEAD - 4. {
                    1.2 * (HEAD - 4. - y) / (HEAD - lo).max(1.)
                } else {
                    0.
                };
                let z = v.y * (0.5 * w + 0.06 + out);
                let [a, b] = [Vec2::new(-0.5 * l + 1., z), Vec2::new(0.5 * l - 1., z)];
                if y > HEAD - 4. || f % 2 == 0 {
                    panes(s, [a, b], v, &[[y, 1.5]], (l / 2.7) as usize, 0.95);
                }
                if open && v.y > 0. && (1..5).contains(&f) && y > HEAD - 5. {
                    balcony(s, [a, b], v, y - 1.);
                }
            }
        }
    });
}

/// The small church in the yard, red with domes of lead.
fn church(s: &mut Site) {
    let red: Colour = [172, 92, 74];
    let y = HEAD;
    s.placed(Vec2::new(-5., -3.5), -0.16, |s| {
        s.block(red, [0., 0., 21., 9.], y - 1., y + 7.);
        s.post(red, Vec2::new(10.5, 0.), &[(3., y - 1.), (3., y + 6.4)], 10);
        s.steep(LEAD, Vec2::new(10.5, 0.), [3.4, y + 6.3, y + 7.8], 10);
        s.taper(LEAD, [0., 0., 21.8, 9.8], y + 6.9, y + 8.2, [17., 3.]);
        byzantine_dome(s, [red, LEAD], Vec2::new(3.6, 0.), 2.3, [y + 7.6, y + 11.]);
        for x in [-7., -2.4] {
            byzantine_dome(s, [red, LEAD], Vec2::new(x, 2.2), 1.1, [y + 7.4, y + 9.4]);
        }
    });
}

/// Two rows of arches that bring the water across the gap from the mountain.
fn aqueduct(s: &mut Site) {
    let [a, b] = [Vec2::new(37., -20.), Vec2::new(58., -44.)];
    let along = b - a;
    s.placed(0.5 * (a + b), along.y.atan2(along.x), |s| {
        let long = along.length();
        s.with_finish(Finish::Stone, |s| {
            for (lo, top, n) in [(0., 11., 4), (11., 20., 6)] {
                let step = long / n as f32;
                for i in 0..n {
                    let x = step * (i as f32 + 0.5) - 0.5 * long;
                    let wide = step - 1.6;
                    s.bay(
                        WALLS,
                        Vec2::new(x, 0.),
                        lo,
                        [wide, top - 1., top],
                        [1.6, 2.4],
                        false,
                    );
                }
            }
        });
    });
}
