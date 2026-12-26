//! Later houses: the great orphanage of Guadalajara with its painted dome, Luis Barragán's house in
//! Mexico City, and the old distillery at Tequila among its agaves.
use super::*;

/// The hospice's courts, metres east and north on the survey: `[east, east, north, north]`.
const COURTS: [[f32; 4]; 23] = [
    [-83., -68., 66., 81.],
    [-63., -49., 66., 81.],
    [-38., -28., 67., 82.],
    [-9., 10., 64., 81.],
    [20., 32., 64., 81.],
    [45., 62., 59., 84.],
    [-86., -73., 43., 55.],
    [-62., -54., 46., 56.],
    [-47., -35., 47., 56.],
    [-30., -18., 47., 56.],
    [-76., -48., 5., 33.],
    [-16., 29., -3., 44.],
    [46., 66., -1., 46.],
    [-83., -71., -18., -6.],
    [-60., -52., -18., -9.],
    [-46., -33., -18., -9.],
    [-28., -16., -17., -9.],
    [-80., -65., -43., -28.],
    [-60., -47., -42., -29.],
    [-36., -26., -42., -29.],
    [-5., 11., -40., -23.],
    [22., 34., -39., -22.],
    [47., 66., -43., -11.],
];
const HOSPICE: Plan = Plan {
    mid: Vec2::new(-9.5, 20.5),
    yaw: 90.,
};
const CANTERA: Colour = [226, 210, 176];
const STONE_TRIM: Colour = [190, 168, 132];
const FLAGS: Colour = [196, 176, 146];
const GOLD_TILE: Colour = [206, 164, 82];
const FIRE: Colour = [198, 74, 38];
const FLAME: Colour = [240, 156, 54];
/// The chapel: its middle, the reach of its long and short arms, and their half width.
const CHAPEL: [f32; 5] = [-33., 20.5, 26., 19., 6.5];

pub(super) fn hospicio(s: &mut Site) {
    let [e, n, long, short, half] = CHAPEL;
    let c = HOSPICE.at(e, n);
    let outline = [-0.5 * 165.4, -0.5 * 145.2, 0.5 * 165.4, 0.5 * 145.2];
    // Everything that is open to the sky, or that the chapel takes: `[x0, z0, x1, z1]`.
    let mut holes: Vec<[f32; 4]> = COURTS
        .iter()
        .map(|c| {
            let [a, b] = [HOSPICE.at(c[0], c[3]), HOSPICE.at(c[1], c[2])];
            [a.x, a.y, b.x, b.y]
        })
        .collect();
    holes.push([c.x - long, c.y - half, c.x + long, c.y + half]);
    holes.push([c.x - half, c.y - short, c.x + half, c.y + short]);
    // The way in from the west, through the first great court to the chapel.
    holes.push([outline[0] + 12., c.y - 2.4, c.x - long + 0.1, c.y + 2.4]);
    let cuts = |i: usize| {
        let mut v: Vec<f32> = holes.iter().flat_map(|h| [h[i], h[i + 2]]).collect();
        v.extend([outline[i], outline[i + 2]]);
        v.sort_by(f32::total_cmp);
        v.dedup_by(|a, b| (*a - *b).abs() < 0.05);
        v
    };
    let (xs, zs) = (cuts(0), cuts(1));
    for z in zs.windows(2) {
        let mid = 0.5 * (z[0] + z[1]);
        let mut start = None;
        for i in 0..xs.len() {
            let solid = i + 1 < xs.len() && {
                let x = 0.5 * (xs[i] + xs[i + 1]);
                let door = x < outline[0] + 12. && (mid - c.y).abs() < 2.4;
                !door
                    && !holes
                        .iter()
                        .any(|h| h[0] < x && x < h[2] && h[1] < mid && mid < h[3])
            };
            match (solid, start) {
                (true, None) => start = Some(xs[i]),
                (false, Some(a)) => {
                    let b = xs[i];
                    s.block(CANTERA, [0.5 * (a + b), mid, b - a, z[1] - z[0]], 0., 7.5);
                    start = None;
                }
                _ => {}
            }
        }
    }
    let mid = [
        0.5 * (outline[0] + outline[2]),
        0.5 * (outline[1] + outline[3]),
    ];
    for side in [-1., 1.] {
        s.block(
            STONE_TRIM,
            [mid[0], mid[1] + side * 72.75, 166., 0.5],
            6.9,
            7.56,
        );
        s.block(
            STONE_TRIM,
            [mid[0] + side * 82.85, mid[1], 0.5, 145.],
            6.9,
            7.56,
        );
    }
    for h in &holes[..COURTS.len()] {
        arcades(s, *h);
    }
    porch(s, outline[0], c.y);
    chapel(s, c);
}

/// A court's paving, and the round arches of the walks about it.
fn arcades(s: &mut Site, [x0, z0, x1, z1]: [f32; 4]) {
    let at = [0.5 * (x0 + x1), 0.5 * (z0 + z1), x1 - x0, z1 - z0];
    s.block(FLAGS, at, 0., 0.61);
    if !s.near() {
        return;
    }
    let mid = Vec2::new(at[0], at[1]);
    for (out, long, deep) in [
        (Vec2::X, at[3], at[2]),
        (Vec2::NEG_X, at[3], at[2]),
        (Vec2::Y, at[2], at[3]),
        (Vec2::NEG_Y, at[2], at[3]),
    ] {
        let n = (long / 3.9).floor().max(1.);
        let p = mid - out * (0.5 * deep);
        // The chapel's ends stand in the middle of the two great courts.
        let c = HOSPICE.at(CHAPEL[0], CHAPEL[1]);
        if out.x != 0. && long > 2.5 * CHAPEL[4] && (p.x - c.x).abs() < CHAPEL[2] {
            for side in [-1., 1.] {
                let v = side * (0.25 * long + 0.5 * CHAPEL[4]);
                s.lights(
                    SHADE,
                    point(p + Vec2::Y * v, 0.7),
                    out,
                    [2., 3.6],
                    [2.4, 4.4],
                );
            }
            continue;
        }
        s.lights(SHADE, point(p, 0.7), out, [n, long / n], [2.6, 4.4]);
    }
}

/// The front on the plaza: a porch of columns under a gable, and plain square windows either side.
fn porch(s: &mut Site, x: f32, z: f32) {
    for i in 0..6 {
        let p = Vec2::new(x - 3.4, z + 3.2 * (i as f32 - 2.5));
        s.post(CANTERA, p, &[(0.55, 0.), (0.46, 6.6)], s.steps(12, 8, 5));
    }
    s.block(STONE_TRIM, [x - 1.9, z, 4.6, 18.4], 6.6, 7.7);
    let out = Vec2::NEG_X;
    let gable = [Vec2::new(-9.2, 0.), Vec2::new(9.2, 0.), Vec2::new(0., 3.4)];
    s.relief(STONE_TRIM, Vec3::new(x + 0.4, 7.7, z), out, &gable, 4.6);
    for i in 0..12 {
        for side in [-1., 1.] {
            let at = Vec3::new(x - 0.03, 2.2, z + side * (14. + 4.9 * i as f32));
            s.patch(STONE_TRIM, at, out, [-1.05, 1.05], [-0.3, 3.1]);
            let pane = at - Vec3::X * 0.03;
            s.patch(SHADE, pane, out, [-0.75, 0.75], [0., 2.8]);
        }
    }
}

/// The chapel: a hollow cross under a dome on a drum of columns, 32.5 m to the top of its lantern.
fn chapel(s: &mut Site, c: Vec2) {
    let [_, _, long, short, half] = CHAPEL;
    let done = s.phase != Some("open");
    let painted = s.phase == Some("fire");
    let top = 15.;
    s.placed(c, 0., |s| {
        s.block(FLAGS, [0., 0., 2. * long, 2. * half], 0., 0.61);
        for side in [-1., 1.] {
            let z = side * 0.5 * (half + short);
            s.block(FLAGS, [0., z, 2. * half, short - half], 0., 0.61);
        }
        let t = 1.3;
        for (a, reach, turned) in [(long, long, false), (short, short, true)] {
            for end in [-1., 1.] {
                for side in [-1., 1.] {
                    // The side walls of each arm.
                    let u = end * 0.5 * (half + reach);
                    let v = side * (half - 0.5 * t);
                    let l = a - half;
                    let at = if turned { [v, u, t, l] } else { [u, v, l, t] };
                    s.block(CANTERA, at, 0.61, top);
                }
                // The end walls, with doors on the east and west.
                let p = end * (a - 0.5 * t);
                if turned {
                    s.block(CANTERA, [0., p, 2. * half - 2. * t, t], 0.61, top);
                } else {
                    for side in [-1., 1.] {
                        let z = side * (0.5 * (half - t) + 0.75);
                        s.block(CANTERA, [p, z, t, half - t - 1.5], 0.61, top);
                    }
                    s.block(CANTERA, [p, 0., t, 3.], 6., top);
                }
                if done {
                    let u = end * 0.5 * (half + a);
                    let l = a - half;
                    let at = if turned {
                        [0., u, 2. * half, l]
                    } else {
                        [u, 0., l, 2. * half]
                    };
                    s.block(STONE_TRIM, at, top, top + 0.9);
                    if painted {
                        let under = [at[0], at[1], at[2] - 2.8, at[3] - 2.8];
                        s.block(FIRE, under, top - 0.2, top);
                    }
                }
            }
        }
        if !done {
            scaffold(s, half);
            return;
        }
        dome(s, half, painted);
    });
}

fn dome(s: &mut Site, half: f32, painted: bool) {
    let r = half - 0.4;
    // The square over the crossing, with a round eye in it.
    s.ring(STONE_TRIM, Vec2::ZERO, [r - 0.7, half * 1.38], 15., 16.6);
    s.ring(CANTERA, Vec2::ZERO, [r - 0.7, r], 16.6, 22.);
    let n = s.steps(24, 12, 8);
    if s.near() {
        for i in 0..n {
            let p = radial(i, n) * (r + 1.1);
            s.post(CANTERA, p, &[(0.32, 16.6), (0.28, 22.)], 6);
        }
    }
    s.ring(STONE_TRIM, Vec2::ZERO, [r - 0.7, r + 1.6], 22., 22.9);
    let bowl = |r: f32, rise: f32| {
        move |u: f32, v: f32| {
            let (way, t) = (Vec2::from_angle(u * TAU), 0.5 * PI * v);
            point(way * r * t.cos(), 22.8 + rise * t.sin())
        }
    };
    let (rows, cols) = (s.steps(32, 20, 12), s.steps(8, 5, 3));
    s.shell(GOLD_TILE, rows, cols, bowl(r + 0.2, 7.));
    let inner = if painted { FIRE } else { LIMEWASH };
    s.shell(inner, rows, cols, bowl(r - 0.95, 6.3));
    if painted && s.near() {
        // A man in flames climbs away through the eye of the dome.
        for i in 0..14 {
            let a = Vec2::from_angle(TAU * i as f32 / 14.);
            let b = Vec2::from_angle(TAU * (i as f32 + 0.9) / 14.);
            s.rod(FLAME, point(a * 5., 23.8), point(b * 2.2, 28.), 0.22);
        }
        s.rod(
            SHADE,
            Vec3::new(-0.8, 27.6, 0.),
            Vec3::new(0.9, 28.2, 0.3),
            0.34,
        );
    }
    s.turn(
        CANTERA,
        [0., 0.],
        &[(1.3, 29.5), (1.2, 31.5), (0.5, 32.1), (0., 32.5)],
    );
}

/// Poles and planks over the crossing, waiting for the dome.
fn scaffold(s: &mut Site, half: f32) {
    for i in 0..8 {
        let p = radial(i, 8) * (half + 0.4);
        s.rod(TIMBER, point(p, 14.), point(p, 21.), 0.12);
        let q = radial(i + 1, 8) * (half + 0.4);
        for y in [17., 19.6] {
            s.rod(TIMBER, point(p, y), point(q, y), 0.1);
        }
    }
    s.ring(CANTERA, Vec2::ZERO, [half - 1.1, half * 1.38], 15., 16.);
}

const CEMENT: Colour = [184, 176, 162];
const PINK: Colour = [222, 74, 120];
const RUST: Colour = [178, 78, 48];
const WHITE: Colour = [240, 238, 230];
const LAWN: Colour = [88, 122, 60];
const BOARDS: Colour = [186, 148, 96];

/// The architect's house: a blank front of cement on the street (`+x`), a tall living room open to
/// its wild garden, and coloured walls round the roof. `+z` runs south.
pub(super) fn barragan(s: &mut Site) {
    // The middle of the house in the model, and its size.
    let [x, l, w] = [13., 17.6, 31.];
    let [front, back] = [x + 0.5 * l, x - 0.5 * l];
    // The garden and its walls.
    s.block(LAWN, [0.5 * (back - 22.), 0., back + 22., w], 0., 0.61);
    for side in [-1., 1.] {
        s.block(
            CEMENT,
            [0.5 * (back - 22.), side * (0.5 * w - 0.2), back + 22., 0.4],
            0.,
            3.6,
        );
    }
    s.block(CEMENT, [-21.8, 0., 0.4, w - 0.8], 0., 3.6);
    for i in 0..15 {
        let p = Vec2::new(
            -19.5 + 20. * spread(i * 3 + 1),
            (w - 5.) * (spread(i * 7 + 2) - 0.5),
        );
        // Leave the view from the great window open.
        if p.y.abs() < 3. || p.x > back - 2.5 {
            continue;
        }
        s.tree(p, 0.61, 4. + 5. * spread(i + 8));
    }
    // The living room, two floors high, with the wall-wide window to the garden.
    let room = [back + 4.6, 0., 9.2, 7.4];
    s.block(BOARDS, [room[0], room[1], room[2], room[3]], 0., 0.62);
    s.room(
        WHITE,
        room,
        0.4,
        [0.62, 5.6],
        [[5., 4.4], [0.; 2], [0.; 2], [0.; 2]],
    );
    s.block(SHADE, [back + 0.2, 0., 0.14, 0.14], 0.62, 5.02);
    s.block(SHADE, [back + 0.2, 0., 0.14, 5.], 2.7, 2.84);
    s.block(CEMENT, room, 5.6, 6.3);
    // The rest of the house round it: the studio on the north, the kitchen on the south.
    s.block(
        CEMENT,
        [0.5 * (front + back + 9.2), 0., front - back - 9.2, 7.4],
        0.,
        8.6,
    );
    let north = [x, -0.25 * w - 1.85, l, 0.5 * w - 3.7];
    s.block(CEMENT, north, 0., 6.2);
    s.block(
        CEMENT,
        [x + 2., 0.25 * w + 1.85, l - 4., 0.5 * w - 3.7],
        0.,
        9.2,
    );
    s.block(
        WHITE,
        [back + 2., 0.25 * w + 1.85, 4., 0.5 * w - 3.7],
        0.,
        6.4,
    );
    // The roof terrace, shut in by high walls of colour.
    let deck = [x + 2., 0.25 * w + 1.85, l - 4., 0.5 * w - 3.7];
    s.block(
        RUST,
        [deck[0], deck[1], deck[2] - 0.8, deck[3] - 0.8],
        9.2,
        9.3,
    );
    let [dx, dz] = [0.5 * deck[2] - 0.2, 0.5 * deck[3] - 0.2];
    s.block(PINK, [deck[0] - dx, deck[1], 0.4, deck[3]], 9.2, 12.);
    s.block(WHITE, [deck[0] + dx, deck[1], 0.4, deck[3]], 9.2, 12.);
    s.block(RUST, [deck[0], deck[1] - dz, deck[2] - 0.8, 0.4], 9.2, 12.4);
    s.block(PINK, [deck[0], deck[1] + dz, deck[2] - 0.8, 0.4], 9.2, 11.2);
    s.block(WHITE, [front - 3.4, -1., 3.2, 4.6], 8.6, 12.8);
    s.block(CEMENT, [front - 7., 1.8, 2., 1.6], 8.6, 12.2);
    // The street front: the library's great window of small panes stands out from it.
    let glass = [front + 0.25, 1.4, 0.5, 4.4];
    s.block(CEMENT, [glass[0], glass[1], 0.5, 4.9], 3.4, 3.65);
    s.with_finish(Finish::Glass, |s| s.block(GLASS, glass, 3.65, 6.6));
    s.block(CEMENT, [glass[0], glass[1], 0.5, 4.9], 6.6, 6.85);
    if s.near() {
        for i in 1..5 {
            let z = glass[1] + 4.4 * (i as f32 / 5. - 0.5);
            s.block(SHADE, [front + 0.53, z, 0.06, 0.09], 3.65, 6.6);
        }
        for y in [4.6, 5.6] {
            s.block(SHADE, [front + 0.53, glass[1], 0.06, 4.4], y, y + 0.09);
        }
        let face = Vec3::new(front + 0.03, 0., 0.);
        for (z, u, y) in [
            (6.2, 1.1, [0.1, 2.3]),
            (-9., 1.1, [0.1, 2.3]),
            (-12.6, 2.6, [0.1, 2.7]),
            (11.6, 2.6, [0.1, 2.7]),
            (8.4, 0.7, [5., 6.2]),
            (-6.6, 0.6, [4., 4.8]),
        ] {
            s.patch(TIMBER, face + Vec3::Z * z, Vec2::X, [-0.5 * u, 0.5 * u], y);
        }
    }
}

const OCHRE: Colour = [226, 172, 84];
const ADOBE: Colour = [198, 160, 118];
const AGAVE: Colour = [104, 146, 146];
const RED_EARTH: Colour = [158, 92, 64];
const COPPER: Colour = [184, 104, 62];
const CHIMNEY: Colour = [170, 92, 66];

/// La Rojeña: ranges about a yard under tiled roofs, with a field of blue agave behind. `+x` runs
/// along the bearing of 113 degrees and `-z` toward the field.
pub(super) fn distillery(s: &mut Site) {
    let early = s.phase == Some("early");
    let wall = if early { ADOBE } else { OCHRE };
    // The yard's middle, and the size of the whole about it.
    let [z, l, w] = [21., 54., 38.];
    let deep = 10.;
    s.block(FLAGS, [0., z, l - 2., w - 2.], 0., 0.61);
    let h = if early { 4. } else { 6. };
    let ranges = [
        ([0., z + 0.5 * (w - deep)], l, 0.),
        ([0., z - 0.5 * (w - deep)], l, PI),
        ([0.5 * (deep - l), z], w - 2. * deep, 0.5 * PI),
        ([0.5 * (l - deep), z], w - 2. * deep, -0.5 * PI),
    ];
    for (i, (at, long, turn)) in ranges.into_iter().enumerate() {
        s.placed(at.into(), turn, |s| {
            let way = if i < 2 { [3., 3.6] } else { [2.4, 2.9] };
            let doors = [[0.; 2], [0.; 2], way, if i == 1 { [0.; 2] } else { way }];
            s.room(wall, [0., 0., long, deep], 0.7, [0.61, h], doors);
            let half = 0.5 * long + if i < 2 { 0.5 } else { -0.05 };
            pitched(
                s,
                TILE,
                [-half, half],
                0.,
                0.5 * deep + 0.6,
                [h - 0.1, h + 2.8],
            );
            if i < 2 && s.near() {
                let n = 8;
                for k in 0..n {
                    let u = long * ((k as f32 + 0.5) / n as f32 - 0.5);
                    if u.abs() < 3. {
                        continue;
                    }
                    let p = Vec3::new(u, 0.5 * h - 0.4, 0.5 * deep + 0.03);
                    s.patch(SHADE, p, Vec2::Y, [-0.55, 0.55], [0., 1.7]);
                    let trim = p - Vec3::new(0., 0.25, 0.015);
                    s.patch(CREAM, trim, Vec2::Y, [-0.8, 0.8], [0., 2.2]);
                }
            }
        });
    }
    // In the yard: a pit for baking and a stone wheel, and later copper stills.
    if early {
        s.turn(EARTH, [-8., z], &[(2.6, 0.61), (2., 1.5), (0., 1.7)]);
    } else {
        for k in 0..3 {
            let p = [-9. + 4.6 * k as f32, z - 3.];
            let still = [
                (1.2, 0.61),
                (1.3, 2.2),
                (0.8, 3.1),
                (0.25, 3.5),
                (0.2, 4.3),
                (0., 4.4),
            ];
            s.turn(COPPER, p, &still);
        }
    }
    s.block(CREAM, [9., z + 3., 5., 5.], 0.61, 0.9);
    let axle = Vec3::new(9., 1.7, z + 3.);
    s.rod(GREY, axle - Vec3::X * 0.24, axle + Vec3::X * 0.24, 0.8);
    s.post(
        TIMBER,
        Vec2::new(9., z + 4.6),
        &[(0.14, 0.9), (0.14, 2.1)],
        6,
    );
    if !early {
        let at = [19., z - 0.5 * w - 3.4];
        s.block(CHIMNEY, [at[0], at[1], 3.4, 3.4], 0., 4.);
        s.turn(
            CHIMNEY,
            at,
            &[(1.3, 4.), (0.85, 21.), (1.1, 21.4), (1.1, 22.4), (0., 22.4)],
        );
    }
    // The field: rows of blue agave on red earth.
    let (zs, rows) = ([-42., -8.], 13);
    s.block(
        RED_EARTH,
        [0., 0.5 * (zs[0] + zs[1]), 74., zs[1] - zs[0]],
        0.,
        0.61,
    );
    for j in 0..rows {
        let v = zs[0] + (zs[1] - zs[0]) * (j as f32 + 0.5) / rows as f32;
        if !s.near() {
            s.taper(AGAVE, [0., v, 72., 0.6], 0.6, 1.5, [72., 1.3]);
            continue;
        }
        for i in 0..32 {
            let x = 2.25 * (i as f32 - 15.5) + 0.3 * (spread(i * 5 + j * 11) - 0.5);
            if (Vec2::new(x, v) - Vec2::new(19., z - 0.5 * w - 3.4)).length() < 4. {
                continue;
            }
            let k = 0.85 + 0.35 * spread(i * 3 + j * 17);
            agave(s, Vec2::new(x, v), k);
        }
    }
}

/// One plant: stiff pointed leaves spreading from the ground, two more at its heart.
fn agave(s: &mut Site, p: Vec2, k: f32) {
    let round = if s.full() { 7 } else { 4 };
    for i in 0..round + 2 {
        let out = Vec2::from_angle(TAU * i as f32 / round as f32 + p.x);
        let (reach, up) = if i < round { (0.85, 0.85) } else { (0.2, 1.15) };
        let side = point(out.perp() * 0.16, 0.);
        let foot = point(p + out * 0.08, 0.6);
        let tip = point(p + out * reach * k, 0.6 + up * k);
        let top = Vec3::new(-out.x, 0.9, -out.y);
        face(s.m.part(AGAVE), &[foot - side, foot + side, tip], top);
        face(s.m.part(AGAVE), &[foot - side, foot + side, tip], -top);
    }
}
