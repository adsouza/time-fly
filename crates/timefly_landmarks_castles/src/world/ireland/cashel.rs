//! The Rock of Cashel: a table of limestone over the plain of Tipperary, with a round tower, a small church
//! with steep stone roofs, and a cathedral that has lost its roof. `+x` is east along the cathedral and
//! `+z` south.
use super::*;

const CRAG: Colour = [170, 166, 152];
/// The sandstone of the round tower and of Cormac's Chapel.
const SAND: Colour = [198, 172, 130];
const SHADOW: Colour = [112, 96, 74];
/// Where the crossing of the cathedral stands in the landmark's own frame.
const AT: Vec2 = Vec2::new(10., 11.);
/// The head of the rock.
const TOP: f32 = 12.;
/// The head of the cathedral's walls, and its ridges, over the rock.
const EAVES: f32 = 11.5;
const RIDGE: f32 = 18.5;

/// The edge of the rock, which its wall follows.
const EDGE: [[f32; 2]; 22] = [
    [-15.7, 45.],
    [3.8, 43.1],
    [21.7, 39.4],
    [28.6, 37.6],
    [30., 29.],
    [38.2, 22.4],
    [41.4, 16.8],
    [45.8, -9.7],
    [44.7, -41.8],
    [41.5, -59.],
    [33.3, -77.7],
    [22.5, -76.9],
    [12.1, -73.1],
    [-1.5, -64.9],
    [-12.3, -57.],
    [-29.6, -40.3],
    [-56.2, -12.4],
    [-66.1, 3.8],
    [-66.6, 7.6],
    [-55.6, 34.5],
    [-49.1, 50.7],
    [-32., 48.],
];

pub(super) fn rock(s: &mut Site) {
    let phase = s.phase.unwrap_or("today").to_owned();
    // How far the story has gone.
    let age = [
        "tower",
        "chapel",
        "cathedral",
        "archbishops",
        "roofless",
        "fallen",
        "cross",
        "today",
    ]
    .iter()
    .position(|p| *p == phase)
    .unwrap_or(7);
    s.placed(AT, 0., |s| {
        crag(s);
        round_tower(s);
        s.with_finish(Finish::Stone, |s| {
            if age == 0 {
                first_churches(s);
            } else {
                chapel(s);
            }
            if age >= 2 {
                cathedral(s, age);
            }
            if age >= 3 {
                wall(s, age);
                vicars_choral(s, age);
            }
            crosses(s, age);
        });
        if age == 4 || age == 5 {
            let side = Wall::new([21., 6.], [0., 1.], s.lod);
            ivy(s, side, [-12., -2.], [TOP, TOP + 9.]);
            let west = Wall::new([-25.7, 0.], [-1., 0.], s.lod);
            ivy(s, west, [-6., 4.], [TOP, TOP + 15.]);
        }
    });
}

/// Ledges of bare limestone with grass between them: cliffs to the west and north, and a slope to
/// the town in the south.
fn crag(s: &mut Site) {
    let middle = Vec2::new(-10., -11.);
    let edge = EDGE.map(|p| Vec2::from(p) - middle);
    let height = |p: Vec2| -> f32 {
        let d = beyond(&edge, p) - 1.4;
        if d <= 0. {
            return TOP;
        }
        // How far the foot lies from the edge, on this side of the rock.
        let south = (p.normalize().dot(Vec2::new(0.35, 0.94)) * 0.5 + 0.5).powi(2);
        let t = d / (8.6 + 9. * south) + 0.1 * rough(p) * (0.4 * d).min(1.);
        let fall = 4. * t.clamp(0., 1.3);
        // Four ledges, each a drop with a little green shelf at its foot.
        let ledge = fall.floor() + (1.9 * fall.fract()).min(1.);
        TOP * (1. - 0.25 * (0.75 * ledge + 0.25 * fall)) + 0.5 * rough(1.6 * p) * (0.3 * d).min(1.)
    };
    s.placed(middle, 0., |s| {
        hill(s, Vec2::new(73., 84.), 1.9, height);
        for i in 0..s.steps(40, 22, 10) {
            let k = i * 7 % edge.len();
            let p = edge[k].lerp(edge[(k + 1) % edge.len()], spread(i * 3));
            let p = p + p.normalize() * (3. + 9. * spread(i * 5 + 1));
            s.boulder(CRAG, p, height(p) - 0.4, 0.7 + 1.2 * spread(i * 11));
        }
    });
}

/// The oldest building here: 28 m of dry sandstone with a stone cap and its door out of reach.
fn round_tower(s: &mut Site) {
    let p = Vec2::new(10.8, -21.);
    let line = [
        (2.9, TOP),
        (2.7, TOP + 0.8),
        (2.15, TOP + 24.2),
        (2.4, TOP + 24.3),
        (0., TOP + 28.),
    ];
    s.turn(SAND, p.into(), &line);
    let door = Wall::round(p, 2.66, 0.75, s.lod);
    s.window(
        [DARK, DRESSED],
        door,
        Opening::new(0., 0.8, TOP + 3.7, TOP + 5.5, Head::Round),
    );
    for k in 0..4 {
        let high = Wall::round(p, 2.2, 0.4 + 0.5 * PI * k as f32, s.lod);
        s.window(
            [DARK, DRESSED],
            high,
            Opening::new(0., 0.6, TOP + 21., TOP + 22.8, Head::Flat),
        );
    }
    for (a, y) in [(2.2, 9.), (4., 13.), (5.6, 17.)] {
        let light = Wall::round(p, 2.62 - 0.023 * y, a, s.lod);
        s.window(
            [DARK, DRESSED],
            light,
            Opening::new(0., 0.4, TOP + y, TOP + y + 1., Head::Flat),
        );
    }
}

/// What the kings gave to the Church: a bank round a yard, and a few churches of oak.
fn first_churches(s: &mut Site) {
    for ([x, z, l, w], a) in [
        ([4., 2., 13., 6.], 0.),
        ([-22., 8., 9., 5.], 0.2),
        ([-18., -14., 7., 4.6], -0.3),
        ([24., 12., 6., 4.4], 0.5),
    ] {
        s.placed(Vec2::new(x, z), a, |s| {
            s.block(OAK, [0., 0., l, w], TOP, TOP + 2.8);
            s.gabled(
                SHINGLE,
                [0., 0., l + 0.4, w + 0.9],
                [TOP + 2.6, TOP + 3. + 0.85 * w],
            );
            let end = Wall::new([-0.5 * l, 0.], [-1., 0.], s.lod);
            s.window(
                [DARK, OAK],
                end,
                Opening::new(0., 1., TOP, TOP + 2., Head::Flat),
            );
        });
    }
    let n = s.steps(36, 22, 12);
    let on = |i: usize| Vec2::new(-2., -2.) + radial(i, n) * Vec2::new(36., 31.);
    for i in 0..n {
        if i != 0 {
            s.walling(CRAG, [on(i), on(i + 1)], 1.8, [TOP, TOP + 1.7]);
        }
    }
}

/// Cormac's Chapel: twin towers where the nave meets the chancel, and steep roofs of stone.
fn chapel(s: &mut Site) {
    s.placed(Vec2::new(12.7, 14.), -15.4_f32.to_radians(), |s| {
        let parts = [
            ([0., 0., 11., 6.4], 7.2, 15.),
            ([8.1, 0.2, 5.4, 4.4], 5.2, 10.4),
        ];
        for ([x, z, l, w], eaves, ridge) in parts {
            s.block(SAND, [x, z, l, w], TOP, TOP + eaves);
            s.gabled(SAND, [x, z, l, w + 0.3], [TOP + eaves - 0.02, TOP + ridge]);
            s.course(
                DRESSED,
                [x, z, l, w],
                [TOP + eaves - 0.35, TOP + eaves],
                0.16,
            );
            // Two rows of small blind arches.
            for (wall, len) in &Wall::sides([x, z, l, w], s.lod)[..2] {
                for (lo, hi) in [(0.9, 2.9), (4., 0.86 * eaves)] {
                    for u in bays(*len, (len / 1.4) as usize) {
                        let o = Opening::new(u, 0.8, TOP + lo, TOP + hi, Head::Round);
                        s.window([SHADOW, SAND], *wall, o);
                    }
                }
            }
        }
        for (z, l, high, cap) in [(-5.3, 3.4, 17., true), (4.7, 3., 16., false)] {
            let rect = [4.2, z, l, l];
            s.block(SAND, rect, TOP, TOP + high);
            for k in 1..6 {
                let y = TOP + 2.8 * k as f32;
                s.course(DRESSED, rect, [y, y + 0.22], 0.12);
            }
            for (wall, _) in Wall::sides(rect, s.lod) {
                let o = Opening::new(0., 0.6, TOP + high - 3., TOP + high - 1.4, Head::Round);
                s.window([DARK, SAND], wall, o);
            }
            if cap {
                s.hipped(SAND, rect, [TOP + high - 0.02, TOP + high + 2.6]);
            } else {
                s.block(
                    DRESSED,
                    [4.2, z, l + 0.4, l + 0.4],
                    TOP + high - 0.1,
                    TOP + high + 0.8,
                );
            }
        }
        let door = Wall::new([-2.2, 3.2], [0., 1.], s.lod);
        s.window(
            [DARK, DRESSED],
            door,
            Opening::new(0., 1.3, TOP, TOP + 2.5, Head::Round),
        );
    });
}

/// One arm of the cathedral: two long walls with tall narrow windows, and a gable at its end.
struct Arm {
    /// Its middle, its length outward and its width.
    plan: [f32; 4],
    /// The way it runs from the crossing.
    out: Vec2,
    /// How many windows along each side and in its end, and how wide and tall those are.
    side: usize,
    end: usize,
    size: [f32; 2],
}

const THICK: f32 = 1.5;

impl Arm {
    fn build(&self, s: &mut Site, c: Colour, roofed: bool) {
        let [x, z, l, w] = self.plan;
        let mid = Vec2::new(x, z);
        let (long, wide) = if self.out.x != 0. { (l, w) } else { (w, l) };
        let across = self.out.perp();
        let tip = mid + self.out * 0.5 * (long - THICK);
        let [broad, tall] = self.size;
        let sill = TOP + 3.2;
        let holes = |n: usize, len: f32| -> Vec<Opening> {
            bays(len, n)
                .map(|u| Opening::new(u, broad, sill, sill + tall, Head::Pointed))
                .collect()
        };
        for k in [-1., 1.] {
            let edge = across * k * 0.5 * (wide - THICK);
            let line = [
                mid + edge - self.out * 0.5 * long,
                mid + edge + self.out * 0.5 * long,
            ];
            let wall = Pierced {
                line,
                thick: THICK,
                y: [TOP - 0.5, TOP + EAVES],
            };
            wall.build(s, c, &holes(self.side, long - 3.));
            stepped(s, c, line, TOP + EAVES, 1.2);
        }
        let half = 0.5 * wide - THICK;
        let line = [tip - across * half, tip + across * half];
        let wall = Pierced {
            line,
            thick: THICK,
            y: [TOP - 0.5, TOP + EAVES],
        };
        wall.build(s, c, &holes(self.end, 2. * half - 1.));
        let peak = TOP + RIDGE;
        let along = self.out.abs() * THICK + across.abs() * wide;
        s.gabled(
            c,
            [tip.x, tip.y, along.x, along.y],
            [TOP + EAVES - 0.02, peak + 0.3],
        );
        if s.near() {
            let face = Wall {
                at: tip + self.out * 0.5 * THICK,
                out: self.out,
                lod: s.lod,
            };
            let o = Opening::new(0., 1.1, TOP + EAVES + 1.2, TOP + EAVES + 3., Head::Pointed);
            s.window([DARK, DRESSED], face, o);
        }
        // Slim turrets at the two outer corners.
        for k in [-1., 1.] {
            let p = tip + across * k * (0.5 * wide - 0.7);
            let n = s.steps(10, 8, 6);
            let line = [
                (1.05, TOP),
                (1.05, TOP + EAVES + 3.),
                (0., TOP + EAVES + 5.2),
            ];
            s.post(c, p, &line, n);
        }
        let plan = if self.out.x != 0. {
            [x, z, long - THICK, wide - 1.6]
        } else {
            [x, z, wide - 1.6, long - THICK]
        };
        if roofed {
            let fill = [plan[0], plan[1], plan[2] - 1.2, plan[3] - 1.4];
            s.block(DARK, fill, TOP, TOP + EAVES);
            s.gabled(SLATE, plan, [TOP + EAVES - 0.2, peak]);
        }
    }
}

fn cathedral(s: &mut Site, age: usize) {
    let c = if age == 2 { NEW } else { OLD };
    let roofed = age < 4;
    let arms = [
        // The choir, twice as long as any other arm, has five windows a side.
        ([20.9, 0.1, 28.6, 11.8], Vec2::X, 5, 3, [1.3, 6.6]),
        ([0.2, 13.2, 13., 14.8], Vec2::Y, 1, 3, [1.3, 6.4]),
        ([0.9, -13.6, 12.2, 15.], Vec2::NEG_Y, 1, 3, [1.3, 6.4]),
        ([-10.6, -0.1, 10.2, 12.9], Vec2::NEG_X, 1, 1, [1.6, 5.6]),
    ];
    for (plan, out, side, end, size) in arms {
        let arm = Arm {
            plan,
            out,
            side,
            end,
            size,
        };
        arm.build(s, c, roofed);
    }
    // A porch to the south, and chapels against the transept.
    s.block(c, [-13., 8.8, 5.6, 5.8], TOP - 0.5, TOP + 6.4);
    s.gabled(c, [-13., 8.8, 5.6, 5.8], [TOP + 6.38, TOP + 9.4]);
    let porch = Wall::new([-13., 11.7], [0., 1.], s.lod);
    s.window(
        [DARK, DRESSED],
        porch,
        Opening::new(0., 2., TOP, TOP + 3.2, Head::Pointed),
    );
    crossing(s, c, age);
    if age >= 3 {
        west_tower(s, age);
    }
}

/// Four great arches, and from the 1400s a massive square tower over them.
fn crossing(s: &mut Site, c: Colour, age: usize) {
    let (x, z, half) = (0.6, 0., 6.2);
    let base = TOP + EAVES;
    let head = if age >= 3 { TOP + 25. } else { TOP + 19.6 };
    let pier = 2.6;
    for i in [-1., 1.] {
        for k in [-1., 1.] {
            let off = half - 0.5 * pier;
            s.block(c, [x + i * off, z + k * off, pier, pier], TOP - 0.5, base);
        }
    }
    let wide = 2. * (half - pier);
    let arch = Opening::new(0., wide, TOP, base - 0.6, Head::Pointed);
    for (wall, _) in Wall::sides([x, z, 2. * half, 2. * half], s.lod) {
        wall.arch(s.m.part(c), arch, [wide, base], [-pier, 0.]);
        let inner = Wall {
            at: wall.at - wall.out * pier,
            out: -wall.out,
            lod: s.lod,
        };
        inner.arch(s.m.part(c), arch, [wide, base], [-0.1, 0.]);
    }
    let rect = [x, z, 2. * half, 2. * half];
    s.room(c, rect, 1.8, [base, head], [[0.; 2]; 4]);
    s.block(c, [x, z, 9., 9.], head - 3., head - 2.4);
    for (wall, _) in Wall::sides(rect, s.lod) {
        for u in [-1.1, 1.1] {
            let o = Opening::new(u, 1., head - 5.6, head - 2.6, Head::Pointed);
            s.window([DARK, DRESSED], wall, o);
        }
    }
    s.course(DRESSED, rect, [head - 0.5, head], 0.25);
    crown(s, c, rect, head, if age >= 3 { 1.9 } else { 1.2 });
    // A round stair climbs one corner and looks out over the top.
    let n = s.steps(12, 8, 6);
    let stair = [(1.7, TOP), (1.7, head + 3.2), (0.4, head + 4.)];
    s.post(c, Vec2::new(x + half - 0.4, z - half + 0.2), &stair, n);
}

/// The archbishops' strong house at the west end: five floors, half of them down since the storm of 1848.
fn west_tower(s: &mut Site, age: usize) {
    let [x, z, l, w] = [-20.7, -0.1, 10.2, 13.];
    let high = 23.;
    let broken = age >= 5;
    let t = 2.1;
    for side in [-1., 1.] {
        let edge = x + side * 0.5 * (l - t);
        let top = if broken && side < 0. { 15. } else { high };
        let wall = Pierced {
            line: [Vec2::new(edge, z - 0.5 * w), Vec2::new(edge, z + 0.5 * w)],
            thick: t,
            y: [TOP - 0.5, TOP + top],
        };
        wall.build(s, OLD, &[]);
        let deep = z + side * 0.5 * (w - t);
        let top = if broken && side < 0. { 19. } else { high };
        s.block(OLD, [x, deep, l - 2. * t, t], TOP - 0.5, TOP + top);
        if broken {
            s.broken(
                OLD,
                [edge, z, t, w],
                TOP + if side < 0. { 14.9 } else { high - 0.1 },
                2.2,
            );
            s.broken(OLD, [x, deep, l - 2. * t, t], TOP + top - 0.1, 2.4);
        }
        let out = Wall::new([x + side * 0.5 * l, z], [side, 0.], s.lod);
        let flank = Wall::new([x, z + side * 0.5 * w], [0., side], s.lod);
        for y in [2.6, 7., 11.4, 15.8, 19.6] {
            if y < 14. || side > 0. || !broken {
                s.window(
                    [DARK, DRESSED],
                    out,
                    Opening::new(2.2, 0.8, TOP + y, TOP + y + 1.7, Head::Pointed),
                );
                s.window(
                    [DARK, DRESSED],
                    flank,
                    Opening::new(-1.4, 0.8, TOP + y, TOP + y + 1.7, Head::Pointed),
                );
            }
        }
    }
    if !broken {
        s.block(DARK, [x, z, l - 2. * t, w - 2. * t], TOP, TOP + high - 1.);
        crown(s, OLD, [x, z, l, w], TOP + high, 1.8);
        if age < 4 {
            s.gabled(
                SLATE,
                [x, z, l - 2.4, w - 2.4],
                [TOP + high - 0.4, TOP + high + 4.4],
            );
        }
    } else {
        s.strewn(OLD, [x - 9., z + 1., 6., 11.], TOP, s.steps(18, 10, 5), 1.3);
    }
}

/// The wall round the edge of the rock, with a tower at its south-west corner.
fn wall(s: &mut Site, age: usize) {
    for (i, p) in EDGE.into_iter().enumerate() {
        let ends = [Vec2::from(p), Vec2::from(EDGE[(i + 1) % EDGE.len()])];
        let high = if age == 3 {
            3.6
        } else {
            2. + 0.8 * spread(i * 3)
        };
        s.walling(OLD, ends, 0.9, [TOP - 2.5, TOP + high]);
        if age == 3 {
            stepped(s, OLD, ends, TOP + high, 1.1);
        }
    }
    let rect = [-47.6, 50.6, 5.8, 5.4];
    let high = if age == 3 { 9. } else { 7. };
    s.block(OLD, rect, TOP - 3., TOP + high);
    s.windows(
        [DARK, DRESSED],
        rect,
        &[(TOP + 3., TOP + 4.4, Head::Pointed)],
        [5., 0.7],
    );
    if age == 3 {
        crown(s, OLD, rect, TOP + high, 1.3);
    }
}

/// The hall of the men who sang the services, and the long house where they slept.
fn vicars_choral(s: &mut Site, age: usize) {
    let houses = [
        (Vec2::new(-5.8, 39.4), -6_f32, [20.8, 6.2], [7.4, 11.6]),
        (Vec2::new(14.6, 36.4), -11., [19., 6.], [6.4, 10.2]),
    ];
    for (at, turn, [l, w], [eaves, ridge]) in houses {
        s.placed(at, turn.to_radians(), |s| {
            let roofed = age == 3 || age == 7;
            let c = if age == 7 { LIMEWASH } else { OLD };
            let c = if at.x > 0. { c } else { OLD };
            let holes: Vec<_> = bays(l - 2., 4)
                .map(|u| Opening::new(u, 0.9, TOP + 4., TOP + 5.7, Head::Pointed))
                .collect();
            for k in [-1., 1.] {
                let edge = k * 0.5 * (w - 1.);
                let line = [Vec2::new(-0.5 * l, edge), Vec2::new(0.5 * l, edge)];
                let wall = Pierced {
                    line,
                    thick: 1.,
                    y: [TOP - 2., TOP + eaves],
                };
                wall.build(s, c, &holes);
                let end = [k * 0.5 * (l - 1.), 0., 1., w];
                s.block(c, end, TOP - 2., TOP + eaves);
                s.gabled(c, end, [TOP + eaves - 0.02, TOP + ridge + 0.3]);
            }
            if roofed {
                s.block(DARK, [0., 0., l - 2.4, w - 2.4], TOP, TOP + eaves);
                s.gabled(
                    SLATE,
                    [0., 0., l - 1.4, w + 0.5],
                    [TOP + eaves - 0.15, TOP + ridge],
                );
            }
            let chimney = [0.2 * l, -0.5 * w + 0.6, 1.8, 1.1];
            s.block(c, chimney, TOP + eaves - 1., TOP + ridge + 1.);
            let door = Wall::new([-0.3 * l, -0.5 * w], [0., -1.], s.lod);
            s.window(
                [OAK, DRESSED],
                door,
                Opening::new(0., 1.2, TOP, TOP + 2.2, Head::Pointed),
            );
        });
    }
}

/// St Patrick's Cross, of the 1100s, and the tall one the Scully family raised in the 1860s.
fn crosses(s: &mut Site, age: usize) {
    let cross = |s: &mut Site, p: Vec2, high: f32| {
        let k = high / 6.;
        s.taper(
            DRESSED,
            [p.x, p.y, 1.7 * k, 1.7 * k],
            TOP,
            TOP + 1.1 * k,
            [1.2 * k, 1.2 * k],
        );
        s.block(DRESSED, [p.x, p.y, 0.44 * k, 0.7 * k], TOP + k, TOP + high);
        s.block(
            DRESSED,
            [p.x, p.y, 0.4 * k, 2.5 * k],
            TOP + 4.2 * k,
            TOP + 4.9 * k,
        );
        if s.near() {
            let n = s.steps(12, 8, 6);
            for i in 0..n {
                let at = |i: usize| {
                    let v = radial(i, n) * 0.95 * k;
                    Vec3::new(p.x, TOP + 4.55 * k + v.y, p.y + v.x)
                };
                s.rod(DRESSED, at(i), at(i + 1), 0.13 * k);
            }
        }
    };
    if age >= 1 {
        cross(s, Vec2::new(-4., 29.), 2.6);
    }
    let tall = Vec2::new(26., -26.);
    if age == 6 {
        cross(s, tall, 7.);
    }
    if age == 7 {
        // Lightning broke it in 1976: a stump, and pieces in the grass.
        s.taper(
            DRESSED,
            [tall.x, tall.y, 2., 2.],
            TOP,
            TOP + 1.3,
            [1.4, 1.4],
        );
        s.block(DRESSED, [tall.x, tall.y, 0.5, 0.8], TOP + 1.2, TOP + 3.1);
        s.strewn(DRESSED, [tall.x + 2.4, tall.y, 3., 4.], TOP, 5, 0.8);
    }
    // The graves of the parish lie round the churches.
    if age >= 4 && s.near() {
        for i in 0..s.steps(60, 24, 0) {
            let p = Vec2::new(
                12. + 28. * spread(i * 5 + 2),
                -56. + 42. * spread(i * 7 + 4),
            );
            if p.distance(Vec2::new(10.8, -21.)) < 5. || p.distance(tall) < 4. {
                continue;
            }
            let h = 0.8 + 0.7 * spread(i * 3);
            s.block(DRESSED, [p.x, p.y, 0.2, 0.7], TOP, TOP + h);
        }
    }
}
