//! The Old Fortress of Corfu: a rock with a wall round its head, a lighthouse on that, and a church like a
//! Greek temple below, which the British built for their soldiers. `+x` is east; the sea is on `+z` and `-z`.
use super::*;

const WALL: Colour = [196, 178, 142];
const HEAD: f32 = 44.;
/// The wall round the western peak, as the map has it.
const CROWN: [[f32; 2]; 12] = [
    [-5., 3.],
    [1., 4.],
    [7., 18.],
    [10., 23.],
    [22., 31.],
    [32., 31.],
    [29., 44.],
    [26., 46.],
    [6., 37.],
    [-2., 29.],
    [-8., 13.],
    [-8., 7.],
];
/// The sea wall on the south side.
const SEA: [[f32; 2]; 8] = [
    [-100., 100.],
    [-88., 104.],
    [-60., 114.],
    [-34., 122.],
    [-16., 122.],
    [14., 118.],
    [40., 110.],
    [66., 104.],
];

pub(super) fn fortress(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    s.block(SCRUB, [-15., 18., 182., 212.], 0., 0.62);
    let mid = Vec2::new(11., 25.);
    s.placed(mid, 0., |s| {
        let ring = |k: f32, more: f32| -> Vec<Vec2> {
            CROWN
                .iter()
                .map(|p| {
                    let v = Vec2::from(*p) - mid;
                    v * k + v.normalize_or(Vec2::X) * more
                })
                .collect()
        };
        let rings = [
            (ring(1., 32.), 0.),
            (ring(1., 18.), 17.),
            (ring(1., 9.), 32.),
            (ring(1., 1.5), HEAD),
        ];
        s.crag(&[SCRUB, ROCK, ROCK, SCRUB], &rings, 10., 0.02);
    });
    let crown = CROWN.map(Vec2::from);
    s.with_finish(Finish::Stone, |s| {
        ringed(
            s,
            WALL,
            &crown,
            [HEAD - 6., HEAD + 5.],
            1.4,
            phase == "first",
        );
        s.block(WALL, [15., 28., 8., 8.], HEAD - 1., HEAD + 9.);
    });
    if phase == "first" {
        // A small town of wooden roofs in the shelter of the rock.
        for i in 0..16 {
            let p = Vec2::new(-86. + 17. * (i % 5) as f32, 84. - 14. * (i / 5) as f32);
            if p.x > -40. && p.y < 74. {
                continue;
            }
            house(s, p, [9., 6.5], 4. + (i % 3) as f32, 0.1 * (i % 4) as f32);
        }
        s.with_finish(Finish::Stone, |s| {
            for w in SEA.windows(2) {
                s.strip(WALL, [w[0].into(), w[1].into()], [0., 7.], 1.8);
            }
        });
        return;
    }
    walls(s);
    if phase == "venice" {
        for i in 0..14 {
            let p = Vec2::new(-90. + 13. * (i % 5) as f32, 84. - 17. * (i / 5) as f32);
            house(s, p, [11., 8.], 7. + 2. * (i % 3) as f32, 0.);
        }
        long_house(s, [-59., -50., 48., 14.], 11.);
        return;
    }
    church(s);
    lighthouse(s);
    long_house(s, [-59., -50., 48., 14.], 11.);
    long_house(s, [-56., -80., 32., 10.], 8.);
    long_house(s, [-15., -81., 29., 9.], 8.);
    clock(s);
    for i in 0..14 {
        let a = 0.45 * i as f32;
        let p = Vec2::new(11., 25.) + Vec2::new(62. * a.cos(), 54. * a.sin());
        if p.y < 78. && p.x > -50. {
            s.cypress(p, 0., 7. + (i % 4) as f32);
        }
    }
}

fn house(s: &mut Site, p: Vec2, [l, w]: [f32; 2], high: f32, turn: f32) {
    s.placed(p, turn, |s| {
        s.block(PALE, [0., 0., l, w], 0., high);
        s.ridged(TILES, [0., 0., l + 0.8, w + 0.8], high, 0.3 * w);
        let [a, b] = [
            Vec2::new(-0.5 * l + 1., 0.5 * w + 0.05),
            Vec2::new(0.5 * l - 1., 0.5 * w + 0.05),
        ];
        let floors = ((high / 3.2) as usize).max(1);
        for f in 0..floors {
            panes(s, [a, b], Vec2::Y, &[[1.4 + 3.2 * f as f32, 1.3]], 3, 0.8);
        }
    });
}

fn long_house(s: &mut Site, [x, z, l, w]: [f32; 4], high: f32) {
    let c: Colour = [214, 186, 142];
    s.block(c, [x, z, l, w], 0., high);
    s.taper(
        TILES,
        [x, z, l + 1., w + 1.],
        high,
        high + 2.8,
        [l - w, 0.4],
    );
    for side in [-1., 1.] {
        let zz = z + side * (0.5 * w + 0.05);
        let ends = [
            Vec2::new(x - 0.5 * l + 1.4, zz),
            Vec2::new(x + 0.5 * l - 1.4, zz),
        ];
        let rows: &[[f32; 2]] = if high > 9. {
            &[[1.6, 2.], [6.4, 2.]]
        } else {
            &[[2.4, 2.]]
        };
        panes(s, ends, Vec2::new(0., side), rows, (l / 4.) as usize, 1.1);
    }
}

/// Thick Venetian walls that lean back, with a round moulding, on both sides of the rock.
fn walls(s: &mut Site) {
    let north = [
        [-100., -86.],
        [-80., -90.],
        [-40., -90.],
        [10., -88.],
        [44., -80.],
        [70., -70.],
    ];
    s.with_finish(Finish::Stone, |s| {
        for line in [&SEA[..], &north[..]] {
            for w in line.windows(2) {
                let [a, b] = [Vec2::from(w[0]), Vec2::from(w[1])];
                dry(s, WALL, [a, b], 9., 6.);
                s.strip(SHADE, [a, b], [8.9, 10.2], 3.);
            }
        }
        // The round tower of the Versiada looks over the southern water.
        let p = Vec2::new(-25., 114.);
        s.post(
            WALL,
            p,
            &[(8., 0.), (7.2, 11.), (7.6, 11.4), (7.6, 12.6)],
            s.steps(20, 14, 9),
        );
    });
}

/// St George's, six columns wide, with neither tower nor dome.
fn church(s: &mut Site) {
    s.placed(Vec2::new(38., 100.5), -0.17, |s| {
        let cream: Colour = [226, 206, 166];
        s.block(PALE, [0., 0., 40., 19.], 0., 1.5);
        s.block(cream, [3.6, 0., 30., 15.4], 1.4, 11.);
        s.block(PALE, [0., 0., 38.6, 17.4], 11., 13.2);
        s.gable(PALE, [0., 0., 38.8, 17.8], 13.2, 3.6);
        s.ridged(TILES, [0., 0., 38.2, 18.2], 13.3, 3.8);
        let west = -17.6;
        for z in bays(16.8, 6) {
            column(s, Vec2::new(west, z));
        }
        for x in [west + 3.] {
            for z in [-7., 7.] {
                column(s, Vec2::new(x, z));
            }
        }
        for side in [-1., 1.] {
            for u in bays(28., 7) {
                let v = Vec2::new(0., side);
                s.block(PALE, [3.6 + u, side * 7.9, 1., 0.5], 1.4, 11.);
                s.light(
                    PANE,
                    Vec3::new(5.6 + u, 5., side * 7.76),
                    v,
                    [1.2, 3.2],
                    false,
                );
            }
        }
        s.square_pane(OAK, Vec3::new(-11.46, 1.5, 0.), Vec2::NEG_X, [2.6, 5.]);
        cross(s, Vec2::new(west - 0.6, 0.), 16.8, 1.6);
    });
}

fn column(s: &mut Site, p: Vec2) {
    let line = [(0.85, 1.5), (0.66, 9.9), (1., 10.4), (1., 11.05)];
    s.post(PALE, p, &line, s.steps(14, 10, 6));
}

fn lighthouse(s: &mut Site) {
    let p = Vec2::new(25., 38.);
    let white: Colour = [236, 234, 226];
    s.block(white, [20., 38., 7., 5.], HEAD, HEAD + 4.);
    s.block(white, [p.x, p.y, 3.4, 3.4], HEAD, HEAD + 11.);
    s.block(PALE, [p.x, p.y, 4.4, 4.4], HEAD + 11., HEAD + 11.5);
    s.post(PANE, p, &[(1.1, HEAD + 11.4), (1.1, HEAD + 13.4)], 8);
    s.steep([92, 116, 104], p, [1.4, HEAD + 13.3, HEAD + 14.8], 8);
    // A great iron cross stands on the other end of the peak.
    let q = Vec2::new(0., 15.);
    s.beam(DARK, point(q, HEAD), point(q, HEAD + 13.), 0.24);
    let [a, b] = [q - 3. * Vec2::Y, q + 3. * Vec2::Y].map(|v| point(v, HEAD + 9.4));
    s.beam(DARK, a, b, 0.24);
}

fn clock(s: &mut Site) {
    let p = Vec2::new(-59., -10.);
    s.block(PALE, [p.x, p.y, 4.6, 4.6], 0., 13.);
    s.block(SHADE, [p.x, p.y, 5.2, 5.2], 12.8, 13.3);
    s.taper(TILES, [p.x, p.y, 5., 5.], 13.3, 15.6, [0.2, 0.2]);
    for v in SIDES {
        s.medal([240, 238, 228], point(p + v * 2.36, 10.4), v, 1.2);
        s.beam(
            DARK,
            point(p + v * 2.44, 10.4),
            point(p + v * 2.44, 11.3),
            0.06,
        );
    }
}
