//! Earthworks and masonry. Perimeters follow the plan, including the re-entrant corners.
use super::*;

fn circuit(s: &mut Site, c: Colour, ring: &[Vec2], lo: f32, hi: f32, width: f32) {
    for (&a, &b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
        castles::segment(&mut s.m, c, a, b, lo, hi, width);
        if s.full() {
            castles::segment(&mut s.m, PALE, a, b, hi, hi + 0.6, width * 0.44);
        }
    }
}

pub(super) fn goryokaku(s: &mut Site) {
    // Each projecting point has two flanks and a recessed curtain.
    let star = |r: f32| {
        (0..25)
            .map(|i| {
                let bearing = i / 5;
                let (turn, scale) = [
                    (0., 1.),
                    (0.19, 0.78),
                    (0.16, 0.64),
                    (0.84, 0.64),
                    (0.81, 0.78),
                ][i % 5];
                Vec2::from_angle(TAU * (bearing as f32 + turn) / 5.) * r * scale
            })
            .collect::<Vec<_>>()
    };
    s.polygon(WATER, &star(278.), 0., 0.65);
    s.polygon(GRASS, &star(224.), 0.5, 1.5);
    circuit(s, STONE, &star(221.), 0.6, 6., 9.);
    circuit(s, GRASS, &star(209.), 1.4, 6.4, 13.);
    for i in [0., 2., 3.] {
        let d = Vec2::from_angle((i + 0.5) * TAU / 5.);
        castles::segment(&mut s.m, BRICK, d * 109., d * 175., 1.6, 3., 7.);
        if s.near() {
            for j in 0..9 {
                let p = d * (112. + j as f32 * 7.);
                s.block(DARK, [p.x, p.y, 1.6, 1.6], 0.5, 3.4);
            }
        }
    }
    if s.near() {
        for i in 0..5 {
            let d = radial(i, 5);
            castles::segment(&mut s.m, PALE, d * 34., d * 167., 1.48, 1.64, 5.);
            if s.full() {
                for j in 0..18 {
                    let p = d * (60. + j as f32 * 6.) + d.perp() * 9.;
                    super::super::parts::lathe(
                        s.m.part([74, 112, 62]),
                        p,
                        &[(2., 1.6), (3.8, 5.), (0., 9.)],
                        7,
                        0.,
                    );
                }
            }
        }
    }
    if s.phase != Some("park") {
        for [x, z, l, w] in [
            [0., 0., 53., 24.],
            [-15., 21., 20., 21.],
            [18., -19., 17., 17.],
        ] {
            s.block(PALE, [x, z, l, w], 1.4, 6.);
            s.taper(TILE, [x, z, l + 4., w + 4.], 6., 11., [l - 11., 1.]);
        }
        s.turn(
            WHITE,
            [8., 0.],
            &[(3., 9.), (3., 15.), (4., 15.1), (0., 17.)],
        );
        if s.phase == Some("office") {
            s.block(BRICK, [-15., -34., 31., 12.], 1.5, 7.);
        }
    }
}
pub(super) fn citadelle_laferriere(s: &mut Site) {
    let outer = [
        [-84., 0.],
        [-28., -39.],
        [49., -34.],
        [78., -10.],
        [58., 39.],
        [-29., 44.],
    ]
    .map(Vec2::from);
    s.polygon([117, 103, 83], &outer, 0., 8.);
    circuit(s, STONE, &outer, 7., 24., 9.);
    let prow = [
        [-85., 0.],
        [-28., -39.],
        [-18., -22.],
        [-20., 30.],
        [-29., 44.],
    ]
    .map(Vec2::from);
    s.polygon([158, 132, 102], &prow, 6., 39.);
    s.turn(
        STONE,
        [56., -22.],
        &[(19., 0.), (16., 28.), (17., 29.), (17., 32.)],
    );
    s.block(PALE, [15., -21., 61., 15.], 8., 32.);
    s.taper(RED, [15., -21., 63., 17.], 32., 37., [49., 1.]);
    s.block(STONE, [7., 28., 47., 14.], 8., 19.);
    if s.near() {
        for i in 0..s.steps(13, 7, 0) {
            let t = (i as f32 + 0.5) / s.steps(13, 7, 1) as f32;
            for sign in [-1., 1.] {
                let p = outer[0].lerp(if sign < 0. { outer[1] } else { outer[5] }, t);
                for y in [17., 25., 33.] {
                    s.block(DARK, [p.x, p.y, 1.6, 2.], y, y + 2.);
                }
            }
        }
    }
}

fn house(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], base: f32, eaves: f32, rise: f32) {
    s.block(c, [x, z, l, w], base, eaves);
    let inset = l.min(w) * 0.8;
    s.taper(
        RED,
        [x, z, l + 1., w + 1.],
        eaves,
        eaves + rise,
        [l - inset, w - inset],
    );
    if s.full() {
        let bays = (l / 4.).floor() as usize;
        for i in 0..bays {
            let px = x + l * ((i as f32 + 0.5) / bays as f32 - 0.5);
            for face in [-1., 1.] {
                s.block(
                    DARK,
                    [px, z + face * w / 2., 1.3, 0.25],
                    eaves - 3.4,
                    eaves - 1.2,
                );
            }
        }
    }
}
pub(super) fn fort_jesus(s: &mut Site) {
    let plan = [
        [-65., -30.],
        [-48., -57.],
        [-23., -45.],
        [-23., -32.],
        [28., -32.],
        [32., -51.],
        [62., -40.],
        [54., -19.],
        [43., -17.],
        [43., 19.],
        [60., 20.],
        [62., 42.],
        [28., 53.],
        [25., 34.],
        [-24., 34.],
        [-26., 49.],
        [-55., 52.],
        [-62., 20.],
        [-44., 16.],
        [-44., -20.],
    ]
    .map(Vec2::from);
    s.polygon([193, 143, 102], &plan, 0., 5.);
    circuit(s, [181, 104, 67], &plan, 4., 14., 7.);
    for x in [-38., 36.] {
        house(s, PALE, [x, 0., 9., 34.], 5., 13., 3.);
    }
    house(s, WHITE, [3., -23., 43., 10.], 5., 15., 3.);
    s.turn(STONE, [8., 10.], &[(4., 5.), (4., 6.5)]);
}
pub(super) fn mehrangarh(s: &mut Site) {
    let hill = [
        [-211., 12.],
        [-171., -54.],
        [-54., -72.],
        [46., -97.],
        [163., -48.],
        [209., 14.],
        [90., 79.],
        [-62., 96.],
        [-127., 44.],
    ]
    .map(Vec2::from);
    s.polygon([159, 112, 76], &hill, 0., 21.);
    circuit(s, BRICK, &hill, 19., 36., 10.);
    for (i, p) in hill.iter().enumerate() {
        let centre = *p * 0.93;
        s.turn(
            [178, 108, 71],
            centre.to_array(),
            &[(17., 0.), (14., 37. + (i % 3) as f32 * 3.)],
        );
    }
    if s.phase.is_some() {
        return;
    }
    for [x, z, l, w, h] in [
        [-80., -26., 103., 28., 49.],
        [-74., 17., 87., 31., 55.],
        [0., -2., 46., 84., 62.],
        [68., -29., 81., 34., 57.],
        [89., 26., 92., 29., 49.],
    ] {
        s.block([210, 152, 104], [x, z, l, w], 21., h);
        s.block(PALE, [x, z, l + 1., w + 1.], h, h + 1.);
        for d in [-1., 1.] {
            let p = [x + d * (l * 0.5 - 5.), z + w * 0.4];
            s.turn(
                PALE,
                p,
                &[
                    (4., h),
                    (4., h + 6.),
                    (6., h + 6.4),
                    (4., h + 7.),
                    (3.5, h + 10.),
                    (0., h + 13.),
                ],
            );
            if s.near() {
                for i in 0..12 {
                    s.block(
                        DARK,
                        [x + l * (i as f32 - 5.5) / 12., z + d * w / 2., 2., 0.3],
                        h - 8.,
                        h - 3.,
                    );
                }
            }
        }
    }
}
pub(super) fn krak_des_chevaliers(s: &mut Site) {
    let ring = [
        [-108., -28.],
        [-55., -72.],
        [54., -62.],
        [100., -41.],
        [96., 48.],
        [33., 69.],
        [-76., 53.],
    ]
    .map(Vec2::from);
    for (scale, lo, hi) in [(1., 0., 14.), (0.65, 5., 29.)] {
        let pts = ring.map(|p| p * scale);
        s.polygon(STONE, &pts, lo, lo + 5.);
        circuit(s, PALE, &pts, lo + 4., hi, 9.);
        for p in pts {
            s.turn(
                PALE,
                p.to_array(),
                &[(12., lo), (10., hi + 4.), (11., hi + 5.), (11., hi + 6.)],
            );
        }
    }
    s.block(WHITE, [-13., -23., 72., 12.], 10., 33.);
    for z in [-24., 0., 24.] {
        s.taper(STONE, [47., z, 38., 27.], 8., 23., [21., 23.]);
        s.block(PALE, [47., z, 21., 23.], 23., 38.);
    }
}
pub(super) fn suomenlinna(s: &mut Site) {
    // Local +X points north. The King's Gate lies at the south end. Separate
    // waterfront platforms preserve the channel between the dock and the quay.
    let south = [
        [-770., -84.],
        [-638., -156.],
        [-488., -103.],
        [-330., -162.],
        [-241., -74.],
        [-307., 39.],
        [-468., 18.],
        [-556., 113.],
        [-720., 82.],
    ]
    .map(Vec2::from);
    let dock = [
        [-335., -130.],
        [-228., -331.],
        [66., -342.],
        [122., -217.],
        [-57., -186.],
        [-83., -107.],
        [124., -171.],
        [112., -52.],
        [-52., 57.],
        [-198., -20.],
    ]
    .map(Vec2::from);
    let north = [
        [35., 61.],
        [213., -39.],
        [350., -16.],
        [578., -70.],
        [710., 58.],
        [564., 182.],
        [427., 163.],
        [223., 263.],
        [91., 175.],
    ]
    .map(Vec2::from);
    let west = [
        [147., -227.],
        [210., -402.],
        [365., -361.],
        [428., -219.],
        [357., -93.],
        [219., -91.],
    ]
    .map(Vec2::from);
    for island in [&south[..], &dock, &north, &west] {
        s.polygon(GRASS, island, -5., 4.);
    }
    let line = [
        [-712., -45.],
        [-630., -136.],
        [-559., -92.],
        [-532., -44.],
        [-471., -70.],
        [-397., -119.],
        [-349., -91.],
        [-286., -118.],
        [-204., -278.],
        [53., -289.],
    ]
    .map(Vec2::from);
    for ab in line.windows(2) {
        castles::segment(&mut s.m, STONE, ab[0], ab[1], 3., 12., 23.);
        castles::segment(&mut s.m, GRASS, ab[0], ab[1], 12., 13., 22.);
    }
    let court = [
        [-216., -134.],
        [-178., -176.],
        [-96., -162.],
        [-112., -58.],
        [-190., -71.],
    ]
    .map(Vec2::from);
    circuit(s, PALE, &court, 3., 13., 12.);
    house(s, PALE, [-149., -148., 66., 14.], 4., 15., 4.);
    s.block(PALE, [-651., 51., 72., 30.], 3., 12.);
    if s.phase.is_some() {
        return;
    }
    castles::segment(
        &mut s.m,
        STONE,
        Vec2::new(5., 2.),
        Vec2::new(119., 81.),
        3.,
        7.,
        13.,
    );
    for [x, z, l, w] in [
        [192., -242., 18., 101.],
        [267., -285., 91., 18.],
        [354., -197., 19., 93.],
        [167., 124., 70., 24.],
        [304., 117., 25., 98.],
        [522., 7., 26., 123.],
        [606., 68., 28., 72.],
        [379., 44., 72., 21.],
    ] {
        house(s, BRICK, [x, z, l, w], 4., 15., 5.);
    }
    s.block(PALE, [445., 82., 44., 24.], 4., 21.);
    s.turn(
        WHITE,
        [445., 82.],
        &[(10., 21.), (10., 32.), (6., 39.), (4., 46.)],
    );
}
pub(super) fn malbork(s: &mut Site) {
    let precinct = [
        [-202., -59.],
        [56., -111.],
        [201., -79.],
        [185., 68.],
        [-107., 91.],
        [-202., 43.],
    ]
    .map(Vec2::from);
    circuit(s, BRICK, &precinct, 0., 11., 4.);
    for [x, z, l, w, h] in [
        [-104., -41., 112., 22., 29.],
        [-104., 39., 112., 23., 28.],
        [-150., 0., 20., 64., 31.],
        [-58., 0., 24., 69., 27.],
        [51., -70., 160., 29., 21.],
        [103., 2., 32., 123., 20.],
        [17., 54., 115., 26., 23.],
        [157., -13., 22., 117., 11.],
    ] {
        house(s, BRICK, [x, z, l, w], 0., h, w.min(l) * 0.46);
    }
    for [x, z, h] in [
        [-149., -43., 52.],
        [-52., 40., 31.],
        [103., -69., 32.],
        [181., 58., 23.],
    ] {
        s.block(BRICK, [x, z, 14., 14.], 0., h);
        s.taper(RED, [x, z, 16., 16.], h, h + 18., [0.5, 0.5]);
    }
}
pub(super) fn elmina(s: &mut Site) {
    let pts = [
        [-58., -10.],
        [-43., -43.],
        [35., -42.],
        [60., 20.],
        [25., 44.],
        [-38., 32.],
    ]
    .map(Vec2::from);
    s.polygon(PALE, &pts, 0., 4.);
    circuit(s, WHITE, &pts, 3., 11., 5.);
    for z in [-22., 20.] {
        house(s, WHITE, [0., z, 63., 12.], 4., 18., 4.);
    }
    house(s, WHITE, [-34., -3., 13., 45.], 4., 23., 4.);
    if s.phase.is_none() {
        house(s, WHITE, [29., 0., 14., 36.], 4., 20., 4.);
        s.block(WHITE, [0., 0., 12., 18.], 4., 13.);
        s.turn(WHITE, [37., 26.], &[(9., 0.), (7., 16.)]);
    }
}
pub(super) fn san_felipe_barajas(s: &mut Site) {
    for (i, [x, z, l, w]) in [
        [-65., 11., 58., 70.],
        [25., 0., 83., 59.],
        [61., -18., 56., 35.],
        [63., -19., 37., 22.],
    ]
    .into_iter()
    .enumerate()
    {
        if s.phase.is_some() && i < 2 {
            continue;
        }
        let pts = [
            [-1., -0.55],
            [-0.37, -1.],
            [0.88, -0.7],
            [1., 0.38],
            [0.25, 1.],
            [-0.72, 0.85],
        ]
        .map(|[u, v]| Vec2::new(x + u * l, z + v * w));
        let top = 10. + i as f32 * 8.;
        s.polygon([169, 122, 86], &pts, 0., top);
        circuit(s, PALE, &pts, top - 1., top + 1.6, 2.);
        s.turn(
            PALE,
            pts[2].to_array(),
            &[(1.6, top), (1.6, top + 4.), (0., top + 6.)],
        );
    }
    house(s, BRICK, [63., -18., 25., 12.], 34., 39., 4.);
}
pub(super) fn fort_denison(s: &mut Site) {
    let shore = [
        [-54., 0.],
        [-43., -14.],
        [27., -17.],
        [53., -6.],
        [44., 16.],
        [-11., 20.],
        [-43., 11.],
    ]
    .map(Vec2::from);
    s.polygon(STONE, &shore, -4., 3.);
    circuit(s, PALE, &shore, 2., 5., 1.5);
    s.turn(
        [201, 169, 128],
        [-33., 0.],
        &[(12., 3.), (10., 16.), (11., 16.5), (11., 19.)],
    );
    s.turn(DARK, [-33., 0.], &[(9., 19.), (9., 19.1)]);
    s.turn(WHITE, [-33., 0.], &[(2., 19.), (2., 23.), (0., 24.)]);
    house(s, PALE, [9., -7., 52., 11.], 3., 9., 2.);
    s.beam(WHITE, Vec3::new(28., 3., 6.), Vec3::new(28., 23., 6.), 0.25);
}

pub(super) fn fort_santiago(s: &mut Site) {
    let outline = [
        [-134., -32.],
        [-115., -86.],
        [-66., -52.],
        [120., -50.],
        [142., 1.],
        [94., 83.],
        [-66., 47.],
        [-121., 77.],
    ]
    .map(Vec2::from);
    let timber = s.phase.is_some();
    circuit(
        s,
        if timber { BRICK } else { STONE },
        &outline,
        0.,
        if timber { 5. } else { 10. },
        5.,
    );
    house(s, PALE, [24., -39., 114., 14.], 0., 10., 4.);
    if timber {
        return;
    }
    s.block(WATER, [-108., -2., 18., 102.], 0., 0.7);
    s.block(PALE, [-108., -4., 52., 10.], 0.7, 4.);
    for z in [-17., 9.] {
        s.block(STONE, [-77., z, 16., 17.], 0., 14.);
    }
    s.block(PALE, [-77., -4., 14., 11.], 9., 16.);
    s.taper(PALE, [-77., -4., 11., 12.], 16., 21., [3., 2.]);
    house(s, BRICK, [46., 39., 82., 15.], 0., 13., 4.);
    s.turn(STONE, [113., 7.], &[(24., 0.), (22., 13.)]);
}

pub(super) fn san_marcos(s: &mut Site) {
    s.block(GRASS, [0., 0., 159., 159.], 0., 0.65);
    for i in 0..4 {
        let d = radial(i, 4);
        let corner =
            [[34., 34.], [32., 57.], [73., 73.], [57., 32.]].map(|[a, b]| d * a + d.perp() * b);
        s.polygon([192, 166, 132], &corner, 0., 10.);
        let p = d * 68. + d.perp() * 68.;
        s.turn(
            WHITE,
            p.to_array(),
            &[(2.3, 10.), (2.3, 14.), (2.8, 14.3), (2., 16.), (0., 17.)],
        );
        let a = d * 42.;
        for sign in [-1., 1.] {
            let start = if i == 0 { 5. } else { 0. };
            castles::segment(
                &mut s.m,
                PALE,
                a + d.perp() * sign * start,
                a + d.perp() * sign * 43.,
                0.,
                9.,
                17.,
            );
        }
        castles::segment(
            &mut s.m,
            STONE,
            d * 50. + d.perp() * 34.,
            d * 50. - d.perp() * 34.,
            9.,
            10.6,
            1.5,
        );
    }
    s.block(PALE, [42., 0., 17., 10.], 6., 9.);
    s.block(BRICK, [64., 0., 30., 6.], 0.7, 1.8);
}
pub(super) fn bellver(s: &mut Site) {
    let c = Vec2::new(-17., 0.);
    s.ring(PALE, c, [20., 33.5], 0., 16.);
    for i in 0..3 {
        let p = c + Vec2::from_angle((2 * i + 1) as f32 * PI / 3.) * 31.;
        s.turn(PALE, p.to_array(), &[(8., 0.), (7., 20.)]);
    }
    s.ring(STONE, c, [17., 20.], 8., 9.);
    s.ring(STONE, c, [17., 20.], 15., 16.);
    for i in 0..20 {
        let p = c + radial(i, 20) * 19.;
        s.block(WHITE, [p.x, p.y, 0.8, 0.8], 0., 16.);
    }
    s.turn(
        PALE,
        [42., 0.],
        &[(12., 0.), (10., 29.), (11., 30.), (11., 32.)],
    );
    s.block(STONE, [24., 0., 19., 4.], 12., 15.);
    for i in 0..16 {
        let p = Vec2::new(42., 0.) + radial(i, 16) * 10.;
        s.block(PALE, [p.x, p.y, 1.8, 1.8], 32., 33.);
    }
}
pub(super) fn fasil_ghebbi(s: &mut Site) {
    let ring = [
        [-145., -50.],
        [-99., -99.],
        [90., -88.],
        [150., -5.],
        [93., 98.],
        [-112., 70.],
    ]
    .map(Vec2::from);
    circuit(s, STONE, &ring, 0., 6., 2.);
    // Fasilides's castle stood alone until his successors built beside it.
    let castles = if s.phase == Some("fasilides") { 1 } else { 6 };
    for (i, [x, z, l, w, h]) in [
        [-66., 14., 46., 35., 24.],
        [8., -39., 48., 26., 15.],
        [69., 14., 41., 26., 12.],
        [41., 56., 38., 18., 9.],
        [-70., -55., 22., 18., 11.],
        [103., -27., 18., 25., 9.],
    ]
    .into_iter()
    .take(castles)
    .enumerate()
    {
        s.block([163, 121, 83], [x, z, l, w], 0., h);
        for j in 0..4 {
            let p = [
                x + if j < 2 { l / 2. } else { -l / 2. },
                z + if j % 2 == 0 { w / 2. } else { -w / 2. },
            ];
            let top = if i < 2 { 0. } else { 4. };
            s.turn(STONE, p, &[(5., 0.), (5., h + 4.), (top, h + 9.)]);
        }
        if i == 0 {
            s.block(PALE, [x, z, 20., 17.], h, h + 8.);
        }
        if s.near() {
            for k in 0..6 {
                for side in [-1., 1.] {
                    s.block(
                        DARK,
                        [x + (k as f32 - 2.5) * l / 7., z + side * w / 2., 1.5, 0.4],
                        h - 5.,
                        h - 1.,
                    );
                }
            }
        }
    }
}
pub(super) fn el_morro(s: &mut Site) {
    let outer = [
        [-141., -8.],
        [-62., -49.],
        [84., -81.],
        [126., -40.],
        [99., -7.],
        [136., 47.],
        [75., 81.],
        [-42., 53.],
    ]
    .map(Vec2::from);
    s.polygon(STONE, &outer, 0., 9.);
    circuit(s, PALE, &outer, 9., 17., 8.);
    for z in [-27., 35.] {
        house(s, WHITE, [33., z, 114., 16.], 9., 20., 3.);
    }
    if s.phase.is_none() {
        s.turn(
            PALE,
            [-98., 0.],
            &[(11., 9.), (6., 33.), (7., 34.), (7., 35.), (4., 36.)],
        );
        s.turn(TILE, [-98., 0.], &[(4., 36.), (4., 40.), (0., 43.)]);
    }
}
pub(super) fn santa_teresa(s: &mut Site) {
    let pts = [
        [-93., -22.],
        [-17., -75.],
        [79., -54.],
        [91., 34.],
        [-38., 81.],
    ]
    .map(Vec2::from);
    s.polygon(GRASS, &pts, 0., 0.7);
    circuit(
        s,
        STONE,
        &pts,
        0.,
        if s.phase.is_some() { 2. } else { 8. },
        5.,
    );
    if s.phase.is_some() {
        return;
    }
    for p in pts {
        let d = p.normalize();
        s.polygon(
            STONE,
            &[
                p - d * 21.,
                p + d.perp() * 10.,
                p + d * 10.,
                p - d.perp() * 10.,
            ],
            0.,
            9.,
        );
    }
    for plan in [
        [-23., -37., 53., 10.],
        [35., -28., 35., 12.],
        [58., 4., 12., 42.],
        [-35., 27., 43., 13.],
        [-56., -5., 14., 30.],
    ] {
        house(s, PALE, plan, 0., 6., 3.);
    }
}
