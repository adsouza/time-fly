//! The Tower of London: William's White Tower inside two rings of walls and towers.
//!
//! Local `+x` points a little south of east and `+z` south. Every tower and wall stands on its
//! OpenStreetMap outline; the White Tower's 36 by 32 m plan and 27 m walls are published, the
//! ring towers' heights estimates.
use super::*;

const RAG: Colour = [186, 178, 156];
const KENT: Colour = [168, 158, 136];
const PALE_TRIM: Colour = [232, 226, 208];
const LEAD: Colour = [112, 120, 126];
const GILT: Colour = [222, 178, 74];
const VOID: Colour = [58, 58, 60];
const RED_BRICK: Colour = [156, 92, 68];
const PLASTER: Colour = [236, 230, 214];
const OAK: Colour = [70, 54, 42];
const YARD: Colour = [178, 168, 148];
const GREEN: Colour = [106, 142, 70];

/// The plan's coordinates are the old site datum's, 11 m north of the footprint's middle.
fn v(x: f32, z: f32) -> Vec2 {
    Vec2::new(x, z + 11.)
}

/// The inner ring's towers from the Devereux clockwise: middle, radius, height.
const INNER: [(f32, f32, f32, f32); 13] = [
    (-71., -74.5, 6., 15.),
    (-29.1, -79.8, 5.5, 14.),
    (9.8, -86., 5.5, 14.),
    (41.8, -81.4, 6., 14.),
    (71.4, -72.6, 6., 16.),
    (73., -30.5, 4.6, 14.),
    (75.8, 10., 4.4, 14.),
    (78.6, 65., 4.9, 16.),
    (26.8, 75.2, 5.2, 16.),
    (-36.6, 56.3, 7.4, 17.),
    (-100.8, 35., 5.6, 17.),
    (-88., -20.6, 5.6, 15.),
    (-71., -74.5, 6., 15.),
];
/// The outer ring's bastions: middle, radius, height.
const OUTER: [(f32, f32, f32, f32); 6] = [
    (-79.6, -90., 9.4, 10.),
    (17., -111., 6., 8.),
    (93.4, -84.4, 11., 10.),
    (101.8, 89.7, 4.6, 9.),
    (83.4, 90.4, 4., 11.),
    (41., 91.6, 4.4, 10.),
];
/// The outer ring's wall, from Legge's Mount clockwise to the river front.
const OUTER_WALL: [(f32, f32); 9] = [
    (-79.6, -92.),
    (17., -113.),
    (93.4, -86.),
    (97.6, 88.),
    (83.4, 91.6),
    (36., 92.4),
    (-38., 70.),
    (-66., 78.),
    (-101., 66.),
];

pub(super) fn tower_of_london(s: &mut Site) {
    let wards: Vec<Vec2> = [
        (-88., -90.),
        (17., -116.),
        (97., -92.),
        (98., 92.),
        (36., 93.),
        (-40., 74.),
        (-104., 62.),
        (-104., 30.),
    ]
    .map(|(x, z)| v(x, z))
    .into();
    s.polygon(YARD, &wards, 0., 0.6);
    for [x, z, w, d] in [
        [-58., 0., 34., 56.],
        [-22., -34., 60., 20.],
        [38., -26., 14., 40.],
    ] {
        let c = v(x, z);
        s.block(GREEN, [c.x, c.y, w, d], 0., 0.68);
    }
    s.with_finish(Finish::Stone, |s| {
        ring(s);
        river_front(s);
    });
    white_tower(s);
    if s.phase.is_some() {
        queens_house(s);
        chapel(s);
    }
    if s.phase == Some("barracks") {
        barracks(s);
    }
}

fn ring(s: &mut Site) {
    for w in INNER.windows(2) {
        let [a, b] = [w[0], w[1]];
        // The stretch between the Lanthorne and the Wakefield towers is a low ruined wall.
        let h = if a.1 > 70. && b.1 > 50. { 6. } else { 9.5 };
        curtain(s, v(a.0, a.1), v(b.0, b.1), h, 2.6);
    }
    for t in &INNER[..12] {
        round_tower(s, *t);
    }
    for w in OUTER_WALL.windows(2) {
        curtain(s, v(w[0].0, w[0].1), v(w[1].0, w[1].1), 7., 2.);
    }
    curtain(s, v(-101., 66.), v(-104., 38.), 7., 2.);
    curtain(s, v(-104., 30.), v(-85., -84.), 7., 2.);
    for t in OUTER {
        round_tower(s, t);
    }
}

/// A length of wall with battlements on its outer edge.
fn curtain(s: &mut Site, a: Vec2, b: Vec2, h: f32, thick: f32) {
    castles::segment(&mut s.m, KENT, a, b, 0., h, thick);
    let run = b - a;
    let mut out = Vec2::new(run.y, -run.x).normalize();
    let mid = 0.5 * (a + b);
    if out.dot(mid) < 0. {
        out = -out;
    }
    let wall = Wall {
        at: mid + out * thick / 2.,
        out,
        lod: s.lod,
    };
    wall.merlons(s.m.part(KENT), run.length(), [h, 1.1], 1.3, 0.5);
}

/// A drum tower with a battlemented head and a row of slits.
fn round_tower(s: &mut Site, (x, z, r, h): (f32, f32, f32, f32)) {
    let c = v(x, z);
    s.turn(
        RAG,
        c.into(),
        &[
            (r * 1.06, 0.),
            (r, 2.),
            (r, h),
            (r - 0.6, h),
            (r - 0.6, h - 0.9),
        ],
    );
    if !s.full() {
        return;
    }
    let n = (TAU * r / 2.6).round() as usize;
    for i in 0..n {
        let wall = Wall::round(c, r, TAU * i as f32 / n as f32, s.lod);
        wall.bar(s.m.part(RAG), [-0.65, 0.65], [h, h + 1.1], [-0.6, 0.]);
        if i % 3 == 0 {
            for y in [0.35 * h, 0.68 * h] {
                let slit = Opening::new(0., 0.7, y, y + 1.7, Head::Pointed);
                wall.pane(s.m.part(VOID), slit, 0.08);
            }
        }
    }
}

/// St Thomas's Tower over Traitors' Gate, the Bloody Tower behind it, and the Byward Tower's
/// gate at the western end.
fn river_front(s: &mut Site) {
    let turned = |s: &mut Site, c: Vec2, yaw: f32, f: &dyn Fn(&mut Site)| {
        let mut own = Site {
            founded: false,
            m: Model::default(),
            lod: s.lod,
            phase: s.phase,
        };
        own.m.set_finish(Finish::Stone);
        f(&mut own);
        s.m.extend_placed(own.m, c, yaw);
    };
    turned(s, v(-53.8, 72.6), 0.3, &|s| {
        let body = [0., 0., 24., 9.];
        s.block(RAG, body, 0., 10.);
        s.battlements(RAG, body, 10., 1.);
        s.gabled(LEAD, [0., 0., 21., 6.], [10., 12.6]);
        for x in [-12., 12.] {
            s.turn(RAG, [x, 4.], &[(2.6, 0.), (2.6, 13.)]);
        }
        let [front, back, ..] = Wall::sides(body, s.lod);
        for (wall, _) in [front, back] {
            wall.pane(
                s.m.part(VOID),
                Opening::new(0., 12., 0.6, 5.2, Head::Flat),
                0.08,
            );
            for u in [-8.5, -4.2, 0., 4.2, 8.5] {
                let o = Opening::new(u, 1.1, 6.4, 8.8, Head::Pointed);
                s.window([VOID, PALE_TRIM], wall, o);
            }
        }
    });
    turned(s, v(-46.9, 48.8), 0.33, &|s| {
        let body = [0., 0., 9., 11.5];
        s.block(RAG, body, 0., 14.);
        s.battlements(RAG, body, 14., 1.);
        for (wall, _) in Wall::sides(body, s.lod) {
            wall.pane(
                s.m.part(VOID),
                Opening::new(0., 4., 0.6, 5.6, Head::Pointed),
                0.08,
            );
            s.window(
                [VOID, PALE_TRIM],
                wall,
                Opening::new(0., 1.6, 8.5, 11., Head::Flat),
            );
        }
    });
    turned(s, v(-101., 51.), -0.3, &|s| {
        for z in [-4.4, 4.4] {
            s.turn(
                RAG,
                [0., z],
                &[(3.6, 0.), (3.6, 13.5), (3., 13.5), (3., 12.8)],
            );
        }
        s.block(RAG, [0.6, 0., 6.4, 7.], 0., 12.);
        let gate = Wall::new([-2.6, 0.], [-1., 0.], s.lod);
        gate.pane(
            s.m.part(VOID),
            Opening::new(0., 2.6, 0.6, 5., Head::Pointed),
            0.08,
        );
    });
}

/// The White Tower: a square keep with an apse at its south-east corner, three square turrets
/// and a round one at the north-east.
fn white_tower(s: &mut Site) {
    let c = v(1.4, -2.2);
    let body = [c.x, c.y, 31.4, 36.4];
    let (x0, x1) = (c.x - 15.7, c.x + 15.7);
    let (z0, z1) = (c.y - 18.2, c.y + 18.2);
    s.with_finish(Finish::Stone, |s| {
        s.taper(PALE_TRIM, [c.x, c.y, 33.4, 38.4], 0., 3.4, [31.6, 36.6]);
        s.block(PALE_TRIM, body, 3.4, 25.6);
        // St John's Chapel's apse, and the round stair turret.
        s.turn(
            PALE_TRIM,
            [x1 - 0.3, z1 - 6.7],
            &[(6.4, 0.), (5.7, 3.4), (5.7, 25.6)],
        );
        s.turn(
            PALE_TRIM,
            [x1 - 1.6, z0 + 1.6],
            &[(4.6, 0.), (4.2, 3.4), (4.2, 32.6)],
        );
        for (at, r, faces, rows) in [
            (
                v(x1 - 0.3, z1 - 6.7),
                5.7,
                [-0.7, 0., 0.7],
                [6., 12.4, 18.8],
            ),
            (v(x1 - 1.6, z0 + 1.6), 4.2, [-1.6, -0.8, 0.], [9., 18., 28.]),
        ] {
            for angle in faces {
                let wall = Wall::round(at, r, angle, s.lod);
                for y in rows {
                    let light = Opening::new(0., 1.1, y, y + 2.6, Head::Round);
                    s.window([VOID, RAG], wall, light);
                }
            }
            s.roundel(RAG, at.into(), &[(r + 0.15, 25.), (r + 0.15, 25.5)]);
        }
        for [x, z] in [
            [x0 + 2.4, z0 + 2.4],
            [x0 + 2.4, z1 - 2.4],
            [x1 - 2.4, z1 - 2.4],
        ] {
            let turret = [x, z, 5.8, 5.8];
            s.block(PALE_TRIM, turret, 3.4, 31.8);
            s.course(RAG, turret, [25.4, 25.9], 0.15);
            s.battlements(PALE_TRIM, turret, 31.8, 0.9);
        }
        s.battlements(PALE_TRIM, body, 25.6, 1.5);
    });
    let roof = [c.x, c.y, 29., 34.];
    s.gabled(LEAD, roof, [24.6, 27.6]);
    for [x, z] in [
        [x0 + 2.4, z0 + 2.4],
        [x0 + 2.4, z1 - 2.4],
        [x1 - 2.4, z1 - 2.4],
        [x1 - 1.6, z0 + 1.6],
    ] {
        cupola(s, [x, z]);
    }
    if !s.near() {
        return;
    }
    for (i, (wall, len)) in Wall::sides(body, s.lod).into_iter().enumerate() {
        // Flat buttresses climb the walls between the windows.
        let n = if i < 2 { 4 } else { 5 };
        for u in bays(len - 7., n) {
            for (lo, hi) in [(7.4, 10.2), (13.2, 16.6), (19.4, 22.8)] {
                let o = Opening::new(u, 1.9, lo, hi, Head::Round);
                s.window([VOID, RAG], wall, o);
            }
            if s.full() {
                let edge = u + 0.5 * (len - 7.) / n as f32;
                wall.rib(s.m.part(RAG), [edge - 0.6, edge + 0.6], [3.4, 24.8], 0.3);
            }
        }
    }
    // The timber stair to the door, a storey up the south wall.
    s.block(OAK, [c.x - 8., z1 + 3., 7., 3.4], 0., 5.6);
    for k in 0..6 {
        let x = c.x - 2.8 + k as f32 * 1.6;
        s.block(OAK, [x, z1 + 3., 1.6, 2.4], 0., 5. - 0.8 * k as f32);
    }
    let south = Wall::new([c.x, z1], [0., 1.], s.lod);
    south.pane(
        s.m.part(OAK),
        Opening::new(-8., 1.8, 5.6, 8.8, Head::Round),
        0.1,
    );
}

/// A turret's cap: a plain cone until Henry VIII's lead onions of 1532, with their gilt vanes.
fn cupola(s: &mut Site, c: [f32; 2]) {
    if s.phase.is_none() {
        s.roundel(LEAD, c, &[(2.7, 31.8), (0., 35.4)]);
        return;
    }
    let onion = [
        (2.3, 31.8),
        (2.5, 32.6),
        (2.2, 33.5),
        (1.2, 34.2),
        (0.35, 34.6),
        (0.3, 35.),
    ];
    s.roundel(LEAD, c, &onion);
    s.roundel(GILT, c, &[(0.3, 35.), (0.06, 36.2)]);
}

/// The Queen's House: half-timbered gables round the corner of Tower Green.
fn queens_house(s: &mut Site) {
    for (x, z, w, d) in [
        (-91.4, 33.8, 5., 10.),
        (-86.5, 35.4, 5., 10.),
        (-81.7, 37., 5., 10.),
        (-76.6, 38.4, 5., 8.),
        (-90.3, 22., 8., 12.),
    ] {
        let c = v(x, z);
        let body = [c.x, c.y, w, d];
        s.block(PLASTER, body, 0., 8.);
        s.gabled(RED, [c.x, c.y, w + 0.4, d + 0.4], [8., 11.5]);
        for (wall, len) in Wall::sides(body, s.lod) {
            s.window_rows(
                [VOID, OAK],
                wall,
                len,
                &[(1.6, 3.2, Head::Flat), (4.8, 6.4, Head::Flat)],
                [2.6, 1.4],
            );
            for u in bays(len, s.steps(5, 0, 0)) {
                wall.rib(s.m.part(OAK), [u - 0.1, u + 0.1], [0.6, 8.], 0.09);
            }
        }
    }
}

/// The Chapel Royal of St Peter ad Vincula, 1520.
fn chapel(s: &mut Site) {
    let c = v(-57.4, -50.6);
    let nave = [c.x, c.y, 22., 13.];
    s.block(RAG, nave, 0., 7.);
    s.gabled(LEAD, [c.x, c.y, 22.4, 13.6], [7., 10.]);
    s.block(RAG, [c.x - 12.5, c.y + 1., 3.6, 3.6], 0., 12.);
    s.roundel(
        LEAD,
        [c.x - 12.5, c.y + 1.],
        &[(1.4, 12.), (1.4, 14.), (0., 16.)],
    );
    s.windows(
        [VOID, PALE_TRIM],
        nave,
        &[(2., 5.8, Head::Pointed)],
        [3.8, 2.],
    );
}

/// The nineteenth century's additions: the Waterloo Block, the Fusiliers' building, the hospital
/// and the older brick New Armouries.
fn barracks(s: &mut Site) {
    let c = v(2.3, -60.2);
    let mut own = Site {
        founded: false,
        m: Model::default(),
        lod: s.lod,
        phase: s.phase,
    };
    let body = [0., 0., 82., 17.];
    own.block(RAG, body, 0., 15.);
    own.battlements(RAG, body, 15., 1.);
    own.gabled(LEAD, [0., 0., 78., 13.], [15., 18.]);
    for (x, z) in [(-39.5, 5.), (39.5, 5.), (-39.5, -5.), (39.5, -5.)] {
        let turret = [x, z, 9., 9.];
        own.block(RAG, turret, 0., 19.);
        own.battlements(RAG, turret, 19., 1.);
    }
    for x in [-5.6, 5.6] {
        own.turn(RAG, [x, 9.], &[(2.4, 0.), (2.4, 20.)]);
    }
    let rows = [
        (1.8, 4.4, Head::Flat),
        (6.4, 9., Head::Flat),
        (10.8, 13.2, Head::Flat),
    ];
    own.windows([VOID, PALE_TRIM], body, &rows, [4.2, 1.7]);
    s.m.extend_placed(own.m, c, -0.06);
    for ([x, z, w, d], h, colour) in [
        ([56.9, -31.8, 16., 26.], 12., RED_BRICK),
        ([58., -1.6, 13., 23.], 11., RED_BRICK),
        ([68., 35.5, 9.5, 44.], 9., RED_BRICK),
        ([57., 18.8, 12., 11.], 9., RED_BRICK),
        ([56., 51., 9.5, 11.], 9., RED_BRICK),
    ] {
        let c = v(x, z);
        let body = [c.x, c.y, w, d];
        s.block(colour, body, 0., h);
        s.hipped(TILE, [c.x, c.y, w + 0.6, d + 0.6], [h, h + 4.]);
        let rows = [(1.6, 3.6, Head::Flat), (5.2, 7.2, Head::Flat)];
        s.windows([VOID, PALE_TRIM], body, &rows, [3.4, 1.3]);
        s.course(PALE_TRIM, body, [h - 0.5, h], 0.3);
    }
}
