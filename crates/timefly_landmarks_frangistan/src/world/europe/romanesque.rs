//! The abbey churches of Vézelay, Fontenay, Saint-Savin and Conques: round vaults and thick walls.
use super::fronts::{corners, cross, portal, shut, spire, tone};
use super::*;

const PANE: Colour = [74, 80, 92];
const CLEAR: [Colour; 2] = [[196, 210, 216], [214, 204, 172]];

/// A half circle of carving over a door in a wall at `x` that looks west, its foot at `y`: a figure
/// in the middle and rows of small ones on both sides, `gay` where the paint has lasted.
fn tympanum(s: &mut Site, c: Colour, x: f32, [y, r]: [f32; 2], gay: bool) {
    let out = Vec2::NEG_X;
    s.light(tone(c, -34), Vec3::new(x, y, 0.), out, [2. * r, r], false);
    s.block(tone(c, 6), [x - 0.1, 0., 0.3, 2.1 * r], y - 0.12 * r, y);
    if !s.near() {
        return;
    }
    let paint: [Colour; 3] = if gay {
        [[88, 112, 150], [170, 92, 66], [200, 170, 104]]
    } else {
        [tone(c, 4), tone(c, -8), tone(c, 14)]
    };
    let mut figure = |z: f32, lo: f32, h: f32, k: usize| {
        let line = [
            (0.2 * h, lo),
            (0.13 * h, lo + 0.72 * h),
            (0.09 * h, lo + 0.76 * h),
            (0.1 * h, lo + h),
        ];
        s.post(
            paint[k % 3],
            Vec2::new(x - 0.12, z),
            &line,
            s.steps(6, 4, 3),
        );
    };
    figure(0., y + 0.12 * r, 0.62 * r, 0);
    for i in 0..5 {
        for side in [-1., 1.] {
            let z = side * r * (0.3 + 0.13 * i as f32);
            figure(z, y + 0.06 * r, 0.3 * r, i + 1);
            if i < 4 {
                figure(z * 0.92, y + 0.4 * r, 0.24 * r, i + 2);
            }
        }
    }
}

pub(super) fn vezelay(s: &mut Site) {
    let mended = s.phase == Some("mended");
    let look = Look {
        stone: [212, 196, 162],
        inside: [228, 218, 196],
        roof: if mended { [122, 104, 92] } else { TILE },
        pane: PANE,
        glass: CLEAR,
        pointed: false,
        pictures: false,
    };
    let c = Church {
        look,
        west: -38.,
        bay: 6.,
        bays: 10,
        cross: 8.4,
        arm: 15.,
        wing: 0.,
        choir: 2,
        nave: 5.5,
        side: 11.4,
        chevet: 12.4,
        arcade: 8.4,
        aisle: 9.4,
        sill: 12.4,
        wall: 17.8,
        vault: 18.4,
        ridge: 24.6,
        facets: 7,
        chapel: 2.8,
        flying: usize::from(mended),
        gallery: false,
        outer: None,
    };
    s.with_finish(Finish::Stone, |s| {
        c.build(s);
        stripes(s, &c);
        narthex(s, look);
    });
}

/// The dark and light stones of the arches across the nave.
fn stripes(s: &mut Site, c: &Church) {
    if !s.near() {
        return;
    }
    let n = s.steps(14, 8, 0);
    for i in 0..=c.bays {
        let x = c.west + c.bay * i as f32;
        for k in 0..n {
            let p = |k: usize| {
                let u = Vec2::from_angle(PI * k as f32 / n as f32) * (c.nave - 0.35);
                Vec3::new(x, c.vault - c.nave + u.y - 0.1, u.x)
            };
            let stone = if k % 2 == 0 {
                [150, 112, 88]
            } else {
                [236, 228, 208]
            };
            s.rod(stone, p(k), p(k + 1), 0.4);
        }
    }
}

/// The great porch, as big as a church, with its carved inner door, its front and its towers.
fn narthex(s: &mut Site, look: Look) {
    let (x0, x1, half) = (-58., -38., 11.7);
    let mid = 0.5 * (x0 + x1);
    s.block(FLAGS, [mid, 0., x1 - x0, 2. * half], 0., LOW);
    for side in [-1., 1.] {
        s.block(look.stone, [mid, side * half, x1 - x0, 1.3], 0., 15.);
        for i in 0..3 {
            let x = x0 + 4. + 6. * i as f32;
            for d in [-1., 1.] {
                let at = Vec3::new(x, 8., side * half + 0.65 * d);
                s.light(PANE, at, Vec2::Y * d, [1.2, 4.], false);
            }
            s.block(look.stone, [x + 3., side * (half + 1.1), 1.2, 1.4], 0., 12.);
        }
    }
    s.block(look.inside, [mid, 0., x1 - x0, 2. * half], 15., 15.5);
    s.slopes(look.roof, [[x0, x1 + 1.]; 2], half + 0.8, [15.4, 22.]);
    // The inner wall and the door under Christ sending his friends out.
    portal(
        s,
        look,
        Vec2::new(x1 - 0.8, 0.),
        [3.8, 5.6],
        [2. * 5.6, 15., 1.6],
    );
    for side in [-1., 1.] {
        s.block(look.stone, [x1, side * 8.4, 1.6, 5.8], 0., 15.);
        s.light(
            OAK,
            Vec3::new(x1 - 0.8, LOW, side * 7.8),
            Vec2::NEG_X,
            [2., 4.4],
            false,
        );
    }
    s.roof_end(look.stone, x1 - 0.2, half, [15.4, 21.6], 1.2);
    tympanum(s, look.stone, x1 - 0.95, [6.8, 4.4], false);
    // The outside front.
    portal(
        s,
        look,
        Vec2::new(x0 - 2.4, 0.),
        [3.8, 6.4],
        [10., 12., 2.6],
    );
    tympanum(s, look.stone, x0 - 2.45, [7.2, 3.1], false);
    let tall = if s.phase == Some("built") { 16. } else { 26. };
    s.block(look.stone, [x0 - 1.2, 0., 2.4, 10.], 12., tall);
    if tall > 20. {
        s.roof_end(look.stone, x0 - 1.2, 5., [tall, tall + 4.6], 1.6);
        for i in 0..5 {
            let z = 1.7 * (i as f32 - 2.);
            let high = 8.6 - 0.9 * (i as f32 - 2.).abs();
            s.light(
                PANE,
                Vec3::new(x0 - 2.4, 14.6, z),
                Vec2::NEG_X,
                [1.1, high],
                true,
            );
        }
    } else {
        for z in [-2.6, 0., 2.6] {
            s.light(
                PANE,
                Vec3::new(x0 - 2.4, 12.4, z),
                Vec2::NEG_X,
                [1.2, 3.],
                false,
            );
        }
    }
    let top = if s.phase == Some("built") {
        [20., 20.]
    } else {
        [38., 20.]
    };
    for (side, top) in [(1., top[0]), (-1., top[1])] {
        let p = Vec2::new(x0 + 1.4, side * 8.4);
        s.block(look.stone, [p.x, p.y, 7.6, 7.], 0., top);
        shut(s, look, Vec2::new(p.x - 3.8, p.y), [2.2, 5.]);
        corners(s, look.stone, p, 3.4, 1.2, [0., top + 0.4, top + 0.4]);
        s.louvres(p, 3.6, [2., 1.4, 13., 4.6], false);
        if top > 30. {
            s.louvres(p, 3.6, [2., 1.4, 21.5, 5.6], true);
            s.louvres(p, 3.6, [2., 1.4, 29.6, 6.], true);
        } else {
            s.steep(look.roof, p, [5.4, top, top + 3.4], 4);
        }
    }
    // Saint Anthony's tower over the south arm.
    let p = Vec2::new(26.2, 11.);
    s.block(look.stone, [p.x, p.y, 7., 7.], 16., 31.);
    s.louvres(p, 3.5, [2., 1.4, 24., 5.], false);
    s.steep(look.roof, p, [5.2, 31., 35.], 4);
}

pub(super) fn savin(s: &mut Site) {
    let look = Look {
        stone: [206, 194, 166],
        inside: [226, 216, 192],
        roof: [150, 112, 88],
        pane: PANE,
        glass: CLEAR,
        pointed: false,
        pictures: false,
    };
    let c = Church {
        look,
        west: -28.,
        bay: 4.4,
        bays: 9,
        cross: 7.,
        arm: 15.5,
        wing: 0.,
        choir: 1,
        nave: 3.3,
        side: 8.2,
        chevet: 9.,
        arcade: 13.4,
        aisle: 14.2,
        sill: 15.,
        wall: 15.4,
        vault: 17.6,
        ridge: 21.4,
        facets: 5,
        chapel: 2.7,
        flying: 0,
        gallery: false,
        outer: None,
    };
    s.with_finish(Finish::Stone, |s| {
        c.build(s);
        // The tower before the nave, and the door under it.
        let p = Vec2::new(-33., 0.);
        portal(
            s,
            look,
            Vec2::new(p.x - 4.6, 0.),
            [2.6, 5.4],
            [9.2, 9., 9.2],
        );
        s.block(look.stone, [p.x, p.y, 9.2, 9.2], 9., 38.);
        for side in [-1., 1.] {
            s.block(look.stone, [p.x + 1.4, side * 6.4, 6.4, 3.8], 0., 12.);
        }
        corners(s, look.stone, p, 4.4, 1.5, [0., 38., 38.]);
        for (lo, high) in [(14., 5.), (22., 5.), (30., 6.)] {
            s.louvres(p, 4.6, [2., 1.7, lo, high], false);
        }
        if s.phase == Some("built") {
            s.steep(look.roof, p, [6.8, 38., 43.], 4);
        } else {
            spire(s, look.stone, p, [4.4, 38., 75.4]);
        }
        // A low square tower over the crossing.
        let q = Vec2::new(15.1, 0.);
        s.block(look.stone, [q.x, q.y, 7.4, 7.4], 17., 24.);
        s.louvres(q, 3.7, [2., 1.2, 19.6, 3.2], false);
        s.steep(look.roof, q, [5.6, 24., 27.4], 4);
    });
    s.with_finish(Finish::Plaster, |s| {
        marble(s, &c);
        murals(s, &c);
    });
}

/// The columns of the nave, painted to look like marble.
fn marble(s: &mut Site, c: &Church) {
    if !s.near() {
        return;
    }
    const VEINS: [Colour; 3] = [[206, 150, 128], [164, 172, 150], [214, 186, 136]];
    for i in 0..=c.bays {
        for side in [-1., 1.] {
            let p = Vec2::new(c.west + c.bay * i as f32, side * c.nave);
            let line = [(0.86, LOW), (0.76, LOW + 0.6), (0.76, 11.), (0.95, 11.9)];
            s.post(VEINS[i % 3], p, &line, s.steps(12, 8, 4));
        }
    }
}

/// The Bible's first stories on the round vault, in four rows of pictures: people in ochre, red and
/// green on pale ground.
fn murals(s: &mut Site, c: &Church) {
    if !s.near() {
        return;
    }
    const GROUND: [Colour; 3] = [[230, 208, 160], [216, 214, 182], [226, 190, 146]];
    const ROBES: [Colour; 5] = [
        [176, 82, 50],
        [198, 146, 66],
        [104, 128, 92],
        [222, 214, 196],
        [136, 66, 52],
    ];
    let spring = c.vault - c.nave;
    let at = |x: f32, turn: f32, d: f32| {
        let u = Vec2::from_angle(turn) * (c.nave - d);
        Vec3::new(x, spring + u.y - 0.1, u.x)
    };
    let mut patch = |c: Colour, x: [f32; 2], turn: [f32; 2], d: f32| {
        let quad = [
            at(x[0], turn[0], d),
            at(x[1], turn[0], d),
            at(x[1], turn[1], d),
            at(x[0], turn[1], d),
        ];
        face(s.m.part(c), &quad, Vec3::NEG_Y);
    };
    for row in 0..4 {
        // Feet toward the wall, heads toward the crown.
        let (foot, head) = (
            [0.34, 0.95, PI - 0.34, PI - 0.95][row],
            [0.9, 1.5, PI - 0.9, PI - 1.5][row],
        );
        let up = |t: f32| foot + (head - foot) * t;
        for bay in 0..c.bays {
            let x0 = c.west + c.bay * bay as f32 + 0.3;
            let long = c.bay - 0.6;
            for half in 0..2 {
                let (a, b) = ([up(0.), up(0.5)], [up(0.5), up(1.)]);
                patch(
                    GROUND[(bay + row) % 3],
                    [x0, x0 + long],
                    if half == 0 { a } else { b },
                    0.12,
                );
            }
            for k in 0..4 {
                let seed = row * 31 + bay * 7 + k;
                let x = x0 + long * (k as f32 + 0.3 + 0.4 * spread(seed)) / 4.;
                let robe = ROBES[(seed * 3 + k) % 5];
                let tall = 0.6 + 0.12 * spread(seed + 5);
                patch(robe, [x - 0.26, x + 0.26], [up(0.08), up(0.4)], 0.2);
                patch(robe, [x - 0.2, x + 0.2], [up(0.4), up(tall)], 0.2);
                patch(
                    [216, 172, 132],
                    [x - 0.11, x + 0.11],
                    [up(tall + 0.02), up(tall + 0.18)],
                    0.2,
                );
            }
        }
    }
}

pub(super) fn conques(s: &mut Site) {
    let phase = s.phase;
    let look = Look {
        stone: [196, 168, 122],
        inside: [216, 194, 154],
        roof: [104, 104, 108],
        pane: PANE,
        glass: if phase == Some("now") {
            [[222, 226, 226], [206, 212, 214]]
        } else {
            CLEAR
        },
        pointed: false,
        pictures: false,
    };
    let c = Church {
        look,
        west: -21.,
        bay: 4.2,
        bays: 5,
        cross: 7.4,
        arm: 19.,
        wing: 4.2,
        choir: 1,
        nave: 3.5,
        side: 8.6,
        chevet: 9.,
        arcade: 9.4,
        aisle: 14.6,
        sill: 16.6,
        wall: 19.4,
        vault: 22.1,
        ridge: 25.6,
        facets: 7,
        chapel: 2.4,
        flying: 0,
        gallery: true,
        outer: None,
    };
    s.with_finish(Finish::Stone, |s| {
        c.build(s);
        let x = -27.;
        portal(s, look, Vec2::new(x, 0.), [2.6, 4.6], [6.6, 10.4, 6.]);
        tympanum(s, look.stone, x - 0.12, [5.4, 3.2], true);
        s.block(look.stone, [x + 3., 0., 6., 6.6], 10.4, 20.);
        s.roof_end(look.stone, x + 1., 3.3, [20., 23.4], 2.);
        for z in [-1.6, 1.6] {
            s.light(PANE, Vec3::new(x, 11.4, z), Vec2::NEG_X, [1.2, 3.4], false);
        }
        s.round_window(
            look.stone,
            [PANE; 2],
            Vec3::new(x, 17., 0.),
            Vec2::NEG_X,
            1.2,
        );
        for z in [-6.2, 6.2] {
            let p = Vec2::new(x + 3., z);
            let top = if phase == Some("now") { 30. } else { 21. };
            s.block(look.stone, [p.x, p.y, 6., 5.8], 0., top);
            corners(s, look.stone, p, 2.7, 0.9, [0., top, top]);
            s.louvres(p, 3., [2., 1.1, 13., 3.4], false);
            if top > 25. {
                s.louvres(p, 3., [2., 1.1, 23.4, 4.4], false);
                s.steep(look.stone, p, [4.3, top, top + 9.], 4);
            } else {
                s.steep(look.roof, p, [4.4, top, top + 3.], 4);
            }
        }
        // The eight-sided lantern over the crossing.
        let [a, b, _] = c.stops();
        let q = Vec2::new(0.5 * (a + b), 0.);
        s.block(look.stone, [q.x, q.y, 7.4, 7.4], 21., 25.6);
        if phase != Some("built") {
            s.post(look.stone, q, &[(3.7, 25.), (3.7, 33.)], 8);
            for k in 0..8 {
                let out = radial(2 * k + 1, 16);
                s.light(DARK, point(q + out * 3.45, 27.4), out, [1.3, 4.4], true);
            }
            s.steep(look.roof, q, [4.2, 33., 43.], 8);
            cross(s, q, 43., 1.4);
        } else {
            s.steep(look.roof, q, [5.6, 25.6, 30.], 4);
        }
    });
}

pub(super) fn fontenay(s: &mut Site) {
    // The church stands north of its cloister, and the two are laid out about their middle.
    s.placed(Vec2::new(0., -20.), 0., abbey);
}

fn abbey(s: &mut Site) {
    let mill = s.phase == Some("mill");
    let look = Look {
        stone: [212, 200, 170],
        inside: [220, 210, 186],
        roof: [150, 98, 74],
        pane: PANE,
        glass: CLEAR,
        pointed: true,
        pictures: false,
    };
    let c = Church {
        look,
        west: -32.,
        bay: 5.6,
        bays: 8,
        cross: 8.,
        arm: 15.,
        wing: 0.,
        choir: 2,
        nave: 4.2,
        side: 9.8,
        chevet: 4.2,
        arcade: 8.,
        aisle: 9.,
        sill: 11.6,
        wall: 12.6,
        vault: 16.7,
        ridge: 20.4,
        facets: 0,
        chapel: 0.,
        flying: 0,
        gallery: false,
        outer: None,
    };
    s.block(TURF, [-1., 20., 70., 76.], 0., LOW - 0.02);
    s.with_finish(Finish::Stone, |s| {
        c.build(s);
        front(s, look);
        cloister(s, look, mill);
    });
    if s.near() {
        for (i, p) in [[-13., 24.5], [-3., 24.5], [-13., 35.5], [-3., 35.5]]
            .into_iter()
            .enumerate()
        {
            s.tree(Vec2::from(p), LOW, 3. + 0.4 * i as f32);
        }
    }
}

/// A plain front: one door and seven windows, no tower.
fn front(s: &mut Site, look: Look) {
    let x = -33.6;
    portal(s, look, Vec2::new(x, 0.), [2.6, 4.6], [9.4, 7., 1.8]);
    s.block(look.stone, [x + 0.9, 0., 1.8, 9.4], 7., 12.6);
    s.roof_end(look.stone, x + 0.9, 5.4, [12.6, 20.8], 1.8);
    for side in [-1., 1.] {
        s.block(look.stone, [x + 0.9, side * 7.4, 1.8, 5.6], 0., 9.4);
        s.block(look.stone, [x - 0.4, side * 4.9, 1.6, 1.2], 0., 11.);
        s.light(
            PANE,
            Vec3::new(x, 4., side * 7.4),
            Vec2::NEG_X,
            [1., 3.],
            false,
        );
    }
    for (y, n) in [(7.6, 4), (12.2, 3)] {
        for i in 0..n {
            let z = 1.9 * (i as f32 - 0.5 * (n - 1) as f32);
            for (d, c) in [(0., PANE), (1.86, look.glass[0])] {
                let out = if d == 0. { Vec2::NEG_X } else { Vec2::X };
                s.light(c, Vec3::new(x + d, y, z), out, [0.9, 3.2], false);
            }
        }
    }
}

/// The square walk of arches round a garden, with the monks' house on its east side.
fn cloister(s: &mut Site, look: Look, mill: bool) {
    let (x0, x1, z0, z1) = (-26., 10., 11., 48.);
    let deep = 4.4;
    let (mx, mz) = (0.5 * (x0 + x1), 0.5 * (z0 + z1));
    let garden = [x1 - x0 - 2. * deep, z1 - z0 - 2. * deep];
    for (at, out, long) in [
        (Vec2::new(mx, z0 + deep), Vec2::Y, garden[0]),
        (Vec2::new(mx, z1 - deep), Vec2::NEG_Y, garden[0]),
        (Vec2::new(x0 + deep, mz), Vec2::X, garden[1]),
        (Vec2::new(x1 - deep, mz), Vec2::NEG_X, garden[1]),
    ] {
        s.placed(at, facing(out), |s| {
            let n = 8;
            let bay = long / n as f32;
            if s.near() {
                for i in 0..n {
                    let u = long * ((i as f32 + 0.5) / n as f32 - 0.5);
                    s.bay(
                        look.stone,
                        Vec2::new(u, 0.),
                        LOW,
                        [bay - 1., 3.7, 4.8],
                        [1., 0.9],
                        false,
                    );
                    // Two smaller arches on a pair of columns within each.
                    s.post(
                        look.stone,
                        Vec2::new(u, 0.),
                        &[(0.2, LOW), (0.16, 3.1)],
                        s.steps(6, 4, 3),
                    );
                }
            } else {
                s.block(look.stone, [0., 0., long, 0.9], 0., 4.8);
                s.block(DARK, [0., 0.1, 0.9 * long, 0.9], 1., 3.6);
            }
            // The walk's floor, back wall and roof.
            let whole = long + 2. * deep;
            s.block(FLAGS, [0., -0.5 * deep, whole, deep], 0., LOW + 0.1);
            s.block(look.stone, [0., -deep, whole, 0.8], 0., 6.6);
            let quad = [
                Vec3::new(-0.5 * whole, 6.5, -deep),
                Vec3::new(0.5 * whole, 6.5, -deep),
                Vec3::new(0.5 * long, 4.8, 0.7),
                Vec3::new(-0.5 * long, 4.8, 0.7),
            ];
            face(s.m.part(look.roof), &quad, Vec3::Y);
            let under = quad.map(|p| p - Vec3::Y * 0.25);
            face(s.m.part(OAK), &under, Vec3::NEG_Y);
            s.m.collide(Vec3::new(0., 5.6, -0.5 * deep), Vec3::new(whole, 1.2, deep));
        });
    }
    let mut house = |[x, z, l, w]: [f32; 4], [wall, ridge]: [f32; 2]| {
        s.block(look.stone, [x, z, l, w], 0., wall);
        let cap = if l > w { [l, 0.3] } else { [0.3, w] };
        s.taper(look.roof, [x, z, l + 0.8, w + 0.8], wall, ridge, cap);
        let (long, out, near) = if l > w {
            (l, Vec2::Y, 0.5 * w)
        } else {
            (w, Vec2::X, 0.5 * l)
        };
        let n = (long / 4.2) as usize;
        for side in [-1., 1.] {
            for i in 0..n {
                let u = long * ((i as f32 + 0.5) / n as f32 - 0.5);
                let p = Vec2::new(x, z) + out * side * near + out.perp() * u;
                for (y, high) in [(2., 2.2), (0.62 * wall, 0.24 * wall)] {
                    if s.near() && (side > 0. || y > 5.) {
                        s.light(PANE, point(p, y), out * side, [0.9, high], false);
                    }
                }
            }
        }
    };
    // The room for sleeping over the room for talking, then the warm room, then the kitchens.
    house([17., 36., 13., 40.], [9.6, 16.4]);
    house([-8., 52.6, 36., 8.], [6.4, 10.4]);
    if mill {
        house([-31., 34., 9., 24.], [8., 12.]);
        s.post(
            [160, 96, 74],
            Vec2::new(-28., 53.),
            &[(1.4, 0.), (0.9, 24.)],
            8,
        );
    }
}
