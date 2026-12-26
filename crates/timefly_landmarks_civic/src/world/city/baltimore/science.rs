//! The Maryland Science Center: Edward Durell Stone's windowless brick of 1976, the round IMAX
//! theater and glass front of the 1980s, and the metal and glass halls of 2004.
//!
//! `+x` runs east and `+z` south. Plans are laid about the round theater's north-east corner and
//! then shifted so that each entry's own middle is its origin.
use super::*;

const CLAY: Colour = [158, 90, 68];
const JOINT: Colour = [128, 72, 56];
const SIDING: Colour = [160, 170, 176];
const RIB: Colour = [132, 143, 150];
const LAWN: Colour = [98, 128, 72];

/// The brick blocks' height, that of the lower ones, and the round theater's.
const BLOCK: f32 = 15.5;
const LOW: f32 = 11.4;
const DRUM: f32 = 20.5;
/// The round theater's middle and radius, and the curved lobby's reach round it. The lobby's
/// roof is 52 feet up.
const THEATER: Vec2 = Vec2::new(-20., 2.);
const THEATER_R: f32 = 15.2;
const LOBBY_R: f32 = 31.;
const LOBBY: f32 = 15.8;

pub(super) fn center(s: &mut Site) -> Option<()> {
    let (theater, lobby) = match s.phase? {
        "opened" => (false, false),
        "theater" => (true, false),
        "halls" => (true, true),
        _ => return None,
    };
    s.set_down([-8.5, -9.5], 0., |s| {
        brick(s, theater);
        if theater {
            round_theater(s);
            glass_front(s);
        }
        if lobby {
            curved_lobby(s);
        }
    });
    Some(())
}

/// A rectangle with its corners cut off.
fn octagon([x, z, l, w]: [f32; 4], cut: f32) -> [Vec2; 8] {
    let (l, w) = (l / 2., w / 2.);
    [
        [-l + cut, -w],
        [l - cut, -w],
        [l, -w + cut],
        [l, w - cut],
        [l - cut, w],
        [-l + cut, w],
        [-l, w - cut],
        [-l, -w + cut],
    ]
    .map(|p| Vec2::new(x, z) + Vec2::from(p))
}

/// The building of 1976: blank blocks of brick with cut corners, a square turret wherever two
/// meet, and the observatory's dome on the garden roof.
fn brick(s: &mut Site, theater: bool) {
    let blocks = [
        ([-3., 33.5, 29., 29.], LOW),
        ([3.5, 11.5, 17., 18.], BLOCK),
        ([18.5, 11.5, 17., 18.], BLOCK),
        ([18.5, 25.5, 16.5, 16.], BLOCK),
        ([33., 25.5, 16.5, 16.], BLOCK),
        ([45.5, 24.5, 13., 14.], LOW),
        ([38., 3., 27., 28.], LOW),
    ];
    for (plan, top) in blocks {
        let ring = octagon(plan, 3.6);
        s.polygon(CLAY, &ring, 0., top);
        if s.near() {
            let [x, z, l, w] = plan;
            // Joints in the brick at each floor, a pale coping, and the roof inside it.
            let band = octagon([x, z, l + 0.1, w + 0.1], 3.6);
            let mut y = 3.8;
            while y < top - 1. {
                prism(s.m.part(JOINT), &band, y, y + 0.14, true);
                y += 3.8;
            }
            let lip = octagon([x, z, l + 0.16, w + 0.16], 3.6);
            prism(s.m.part(METAL), &lip, top - 0.35, top + 0.04, true);
            let deck = octagon([x, z, l - 1., w - 1.], 3.4).map(|p| point(p, top + 0.1));
            let colour = if top == LOW { PAVED } else { ROOFING };
            face(s.m.part(colour), &deck, Vec3::Y);
        }
    }
    for [x, z] in [
        [11., 3.3],
        [26., 3.],
        [-1.7, 19.],
        [11., 18.],
        [26.5, 17.5],
        [40.6, 17.5],
        [52., 17.2],
        [-17.2, 34.],
        [-1.6, 47.],
        [12.5, 33.],
    ] {
        turret(s, [x, z]);
    }
    // The garden on the lower roof, and the dome of the observatory.
    for plan in [[-11., 40., 9., 4.], [-3., 28., 5., 6.], [-12., 27., 4., 9.]] {
        s.block(LAWN, plan, LOW, LOW + 0.5);
    }
    s.turn(WHITE, [5., 25.5], &[(3.2, LOW), (3.2, LOW + 1.4)]);
    s.dome_on(WHITE, [5., 25.5], LOW + 1.4, 3.2, 3.);
    // The first way in, from Key Highway.
    s.block(METAL, [12.6, 38.6, 13., 7.], 3.6, 4.3);
    s.skin(GLASS, |s, c| s.block(c, [12.6, 35.4, 11., 3.6], 0., 3.6));
    for x in [6.8, 18.4] {
        s.block(METAL, [x, 41.6, 0.4, 0.4], 0., 3.6);
    }
    if theater {
        // Brick closes the gap between the first building and the round theater.
        s.block(CLAY, [-9., 14., 12., 12.], 0., LOW);
    }
}

/// A square stair tower set cornerwise, under a low glass cap.
fn turret(s: &mut Site, p: [f32; 2]) {
    const SIDE: f32 = 4.8;
    const TOP: f32 = 18.4;
    s.set_down(p, PI / 4., |s| {
        s.block(CLAY, [0., 0., SIDE, SIDE], 0., TOP);
        s.block(
            METAL,
            [0., 0., SIDE + 0.1, SIDE + 0.1],
            TOP - 0.3,
            TOP + 0.1,
        );
        s.skin(GLASS, |s, c| {
            s.taper(c, [0., 0., 4., 4.], TOP + 0.1, TOP + 1.3, [0.3, 0.3])
        });
    });
}

fn round_theater(s: &mut Site) {
    let p = THEATER.into();
    s.turn(CLAY, p, &[(THEATER_R, 0.), (THEATER_R, DRUM)]);
    if !s.near() {
        return;
    }
    for y in [3.8, 7.6, 11.4, 15.2, 19.] {
        s.turn(
            JOINT,
            p,
            &[(THEATER_R + 0.05, y), (THEATER_R + 0.05, y + 0.14)],
        );
    }
    s.turn(
        METAL,
        p,
        &[
            (THEATER_R + 0.12, DRUM - 0.5),
            (THEATER_R + 0.12, DRUM + 0.3),
            (THEATER_R - 0.5, DRUM + 0.3),
            (THEATER_R - 0.5, DRUM + 0.1),
        ],
    );
    s.block(METAL, [p[0], p[1], 9., 10.], DRUM + 0.1, DRUM + 1.1);
}

/// White bars over panes from `a` to `b`, `bays` across and `floors` high, leaning `lean`
/// outward at the head.
fn glazing_bars(s: &mut Site, [a, b]: [Vec2; 2], [lo, hi]: [f32; 2], lean: f32, n: [usize; 2]) {
    let out = -(b - a).normalize().perp();
    let at = |t: f32, h: f32| point(a.lerp(b, t) + out * (0.07 + lean * h), lo + (hi - lo) * h);
    let [bays, floors] = n;
    for i in 0..=bays {
        let t = i as f32 / bays as f32;
        s.rod(METAL, at(t, 0.), at(t, 1.), 0.09);
    }
    for k in 0..=floors {
        let h = k as f32 / floors as f32;
        s.rod(METAL, at(0., h), at(1., h), 0.09);
    }
}

/// Three floors of glass in white frames, put up before the brick to face the harbor.
fn glass_front(s: &mut Site) {
    const TOP: f32 = 13.6;
    let plan = [
        [20., -7.],
        [20., -11.],
        [23.5, -14.5],
        [51., -14.5],
        [54., -12.],
        [51., -7.],
    ]
    .map(Vec2::from);
    s.skin(GLASS, |s, c| s.polygon(c, &plan, 0., TOP));
    let roof = plan.map(|p| point(p, TOP + 0.05));
    face(s.m.part(METAL), &roof, Vec3::Y);
    if s.near() {
        for (i, bays) in [(0, 1), (1, 2), (2, 11), (3, 2), (4, 2)] {
            glazing_bars(s, [plan[i], plan[i + 1]], [0., TOP], 0., [bays, 6]);
        }
    }
}

/// The lobby of 2004: a curved wall of glass that leans out over the plaza, with a tall metal fin
/// at one end and the door's canopy before it.
fn curved_lobby(s: &mut Site) {
    const LEAN: f32 = 1.6;
    let n = s.steps(14, 7, 4);
    let arc = |r: f32| -> Vec<Vec2> {
        (0..=n)
            .map(|i| THEATER + Vec2::from_angle(-1.66 + 1.32 * i as f32 / n as f32) * r)
            .collect()
    };
    let [foot, head, inner] = [LOBBY_R - LEAN, LOBBY_R, THEATER_R - 0.4].map(arc);
    for i in 0..n {
        let j = i + 1;
        let out = point((foot[i] + foot[j]) / 2. - THEATER, 0.);
        let [a, b] = [i, j].map(|i| point(foot[i], 0.));
        let [d, c] = [i, j].map(|i| point(head[i], LOBBY));
        s.skin(GLASS, |s, colour| {
            face(s.m.part(colour), &[a, b, c, d], out);
        });
        let roof = [head[i], head[j], inner[j], inner[i]].map(|p| point(p, LOBBY));
        face(s.m.part(METAL), &roof, Vec3::Y);
        if s.near() {
            glazing_bars(s, [foot[i], foot[j]], [0., LOBBY], LEAN, [1, 6]);
        }
        // The lean is followed in two steps.
        for (lo, hi, t) in [(0., LOBBY / 2., 0.25), (LOBBY / 2., LOBBY, 0.75)] {
            let wedge = [
                foot[i].lerp(head[i], t),
                foot[j].lerp(head[j], t),
                inner[j],
                inner[i],
            ];
            crate::parts::prism_colliders_in_rows(&mut s.m, &wedge, lo, hi, 6);
        }
    }
    for i in [0, n] {
        let ring = [
            point(foot[i], 0.),
            point(head[i], LOBBY),
            point(inner[i], LOBBY),
            point(inner[i], 0.),
        ];
        let way = point((inner[i] - foot[i]).perp(), 0.);
        face(s.m.part(SIDING), &ring, if i == 0 { -way } else { way });
        face(s.m.part(SIDING), &ring, if i == 0 { way } else { -way });
    }
    s.block(SIDING, [11.5, -8., 5., 9.], 0., 18.6);
    s.skin(GLASS, |s, c| s.block(c, [11.5, -12.6, 2.4, 0.3], 0.6, 17.4));
    s.block(CLAY, [15.5, -3., 9., 12.], 0., LOW);
    let door = THEATER + Vec2::from_angle(-0.83) * (LOBBY_R + 1.4);
    s.set_down(door.into(), -0.83 - PI / 2., |s| {
        s.block(SIDING, [0., 0., 8.4, 6.4], 4., 4.7);
        s.block(BRICK, [0., 2.6, 7.4, 0.6], 0., 0.6);
        s.skin(GLASS, |s, c| s.block(c, [0., 1.4, 7., 3.], 0., 4.));
        for x in [-3.8, 3.8] {
            s.block(METAL, [x, -2.6, 0.3, 0.3], 0., 4.);
        }
    });
}

/// The halls of 2004, north of the lobby: three wedges in ribbed metal that widen toward the
/// city, with walls of glass at their ends 40 feet high.
pub(super) fn dinosaur_halls(s: &mut Site) {
    // Each plan runs from its south-west corner to the south-east, north-east and north-west.
    let halls = [
        (
            [[-22.8, -29.5], [-9.5, -28.], [9., -70.], [-23.2, -75.6]],
            [13.4, 17.4],
        ),
        (
            [[-31.5, -21.], [-23.5, -23.], [-25., -62.5], [-47.5, -56.5]],
            [14.2, 15.6],
        ),
        (
            [[-34., -14.], [-31.5, -20.], [-40.5, -39.], [-48.5, -34.]],
            [12., 12.],
        ),
    ];
    s.set_down([19., 44.5], 0., |s| {
        for (i, (plan, tops)) in halls.into_iter().enumerate() {
            wedge(s, plan.map(Vec2::from), tops, i < 2);
        }
        // A low bay of glass looks out on the plaza.
        s.set_down([2.2, -46.5], -1.15, |s| {
            s.skin(GLASS, |s, c| s.block(c, [0., 0., 11., 4.], 0.6, 5.));
            s.block(SIDING, [0., 0., 11.5, 4.5], 5., 5.4);
            s.block(CLAY, [0., 0., 11.2, 4.2], 0., 0.6);
        });
    });
}

/// One hall, its roof climbing from `south` to `north`, its north end of glass if `glazed`.
fn wedge(s: &mut Site, plan: [Vec2; 4], [south, north]: [f32; 2], glazed: bool) {
    let [sw, se, ne, nw] = plan;
    let foot = plan.map(|p| point(p, 0.));
    let roof = [
        point(sw, south),
        point(se, south),
        point(ne, north),
        point(nw, north),
    ];
    let middle = (sw + se + ne + nw) / 4.;
    for i in 0..4 {
        let j = (i + 1) % 4;
        let out = point((plan[i] + plan[j]) / 2. - middle, 0.);
        let ring = [foot[i], foot[j], roof[j], roof[i]];
        if i == 2 && glazed {
            s.skin(GLASS, |s, c| face(s.m.part(c), &ring, out));
        } else {
            face(s.m.part(SIDING), &ring, out);
        }
    }
    for tri in [[0, 1, 2], [0, 2, 3]] {
        face(s.m.part(WHITE), &tri.map(|k| roof[k]), Vec3::Y);
    }
    let strips = 6;
    for k in 0..strips {
        let [a, b] = [k, k + 1].map(|k| k as f32 / strips as f32);
        let ring = [
            sw.lerp(nw, a),
            se.lerp(ne, a),
            se.lerp(ne, b),
            sw.lerp(nw, b),
        ];
        let top = south + (north - south) * (a + b) / 2.;
        crate::parts::prism_colliders_in_rows(&mut s.m, &ring, 0., top, 4);
    }
    if !s.near() {
        return;
    }
    // Ribs along the metal walls, and frames before the glass.
    let ribs = s.steps(16, 6, 0);
    for (a, b) in [(1, 2), (3, 0)] {
        let out = point((plan[a] + plan[b]) / 2. - middle, 0.).normalize() * 0.05;
        for k in 1..ribs {
            let t = k as f32 / ribs as f32;
            s.rod(
                RIB,
                foot[a].lerp(roof[a], t) + out,
                foot[b].lerp(roof[b], t) + out,
                0.05,
            );
        }
    }
    if glazed {
        let bays = ((ne - nw).length() / 2.7).round() as usize;
        glazing_bars(s, [nw, ne], [0., north], 0., [bays, 7]);
    }
}
