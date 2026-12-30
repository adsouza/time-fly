//! Riverside Church on Morningside Heights, of 1930: a Gothic skin of Indiana limestone on a
//! steel frame, whose tower of 392 feet holds offices, classrooms and the biggest carillon there
//! is. Its parish house, of 1959, is a model of its own.
//!
//! `+x` runs from the tower along the nave (north by east) and `+z` to Claremont Avenue. The
//! plan is OpenStreetMap's, the numbers are the city's landmark report's, and the heights of the
//! tower's storeys are measured in photographs from the south-east. Guesses: the front to the
//! river repeats the one to Claremont Avenue behind its great door, and the statues are plain
//! pinnacles.
use super::*;
use crate::stained::PARIS;

const LIMESTONE: Colour = [198, 190, 172];
const SHADE: Colour = [172, 164, 148];
const ROOF: Colour = [118, 134, 144];
const COPPER: Colour = [122, 158, 142];
const PANES: Colour = [62, 74, 84];

/// The tower's middle, and half its base.
const TOWER: [f32; 2] = [-27.3, -3.3];
const BASE: f32 = 13.4;
/// The nave's middle line, half its width between the clerestories and to the aisles' walls.
const AXIS: f32 = -3.6;
const NAVE: f32 = 10.;
const AISLE: f32 = 13.9;
const EAVES: f32 = 31.;
const RIDGE: f32 = 42.5;
/// The nave's five bays, from the tower to the chancel's five sides.
const RUN: [f32; 2] = [-14., 39.];
const BAYS: usize = 5;

/// One storey of the tower.
struct Storey {
    /// Half its width, and where it starts and ends.
    half: f32,
    y: [f32; 2],
    /// How wide its corner piers are.
    pier: f32,
    /// How many windows each side has, and from where to where they go.
    windows: usize,
    lights: [f32; 2],
}

const STOREYS: [Storey; 5] = [
    Storey {
        half: 10.4,
        y: [51., 65.],
        pier: 5.4,
        windows: 2,
        lights: [53.5, 63.],
    },
    Storey {
        half: 9.6,
        y: [65., 81.5],
        pier: 5.,
        windows: 4,
        lights: [67., 79.6],
    },
    Storey {
        half: 8.8,
        y: [81.5, 91.],
        pier: 4.3,
        windows: 3,
        lights: [83., 89.4],
    },
    Storey {
        half: 7.8,
        y: [91., 104.],
        pier: 3.6,
        windows: 4,
        lights: [93., 102.],
    },
    Storey {
        half: 6.8,
        y: [104., 111.5],
        pier: 2.8,
        windows: 5,
        lights: [105.2, 110.2],
    },
];

pub(super) fn draw(s: &mut Site) {
    base(s);
    for storey in &STOREYS {
        climb(s, storey);
    }
    crown(s);
    nave(s);
    chancel(s);
    cloister(s);
}

/// The tower's foot: as wide as the church, with a deep arch round a rose in each long side, an
/// eight-sided stair turret at each corner and a terrace on top.
fn base(s: &mut Site) {
    let [x, z] = TOWER;
    s.with_finish(Finish::Stone, |s| {
        s.block(LIMESTONE, [x, z, 2. * BASE, 2. * BASE], 0., 40.);
        s.block(LIMESTONE, [x, z, 23.6, 23.6], 40., 51.);
    });
    let square = [x, z, 2. * BASE, 2. * BASE];
    s.course(SHADE, square, [23.4, 24.], 0.3);
    s.course(SHADE, square, [39.4, 40.4], 0.5);
    balustrade(s, [x, z], 11.9, 51.);
    for dx in [-1.0_f32, 1.] {
        for dz in [-1.0_f32, 1.] {
            // The turrets on Claremont Avenue go up past the terrace.
            let tall = if dz > 0. { 52.5 } else { 44. };
            let p = [x + dx * (BASE - 1.4), z + dz * (BASE - 1.2)];
            let line = [
                (3.3, 0.),
                (3.3, 24.),
                (3., 24.6),
                (3., tall - 2.),
                (3.25, tall - 1.6),
                (3.25, tall),
            ];
            s.with_finish(Finish::Stone, |s| turned(s, LIMESTONE, p, 8, &line));
            if s.near() {
                for k in 0..8 {
                    let way = TAU * k as f32 / 8.;
                    let wall = Wall::round(p.into(), 3., way, s.lod);
                    for y in [27., tall - 9.] {
                        let slit = Opening::new(0., 1., y, y + 5., Head::Round);
                        wall.pane(s.m.part(PANES), slit, 0.05);
                    }
                }
            }
        }
    }
    for (out, door) in [(1.0_f32, false), (-1., true)] {
        let wall = Wall::new([x, z + out * BASE], [0., out], s.lod);
        porch(s, &wall, door);
    }
    let south = Wall::new([x - BASE, z], [-1., 0.], s.lod);
    for u in [-6., 0., 6.] {
        let tall = Opening::new(u, 2.6, 26., 36.5, Head::Round);
        s.window([PANES, SHADE], south, tall);
        s.window(
            [PANES, SHADE],
            south,
            Opening::new(u, 2.6, 8., 19., Head::Round),
        );
    }
}

/// The great arch in the tower's side: five rings of moulding, a rose, a row of five windows
/// over it, and on the river side the main door.
fn porch(s: &mut Site, wall: &Wall, door: bool) {
    let rings = s.steps(5, 3, 1);
    for k in 0..rings {
        let grow = 0.75 * k as f32;
        let arch = Opening::new(0., 11. + 2. * grow, 0., 29. + grow, Head::Round);
        let off = 0.35 + 0.28 * k as f32;
        wall.frame(
            s.m.part(if k % 2 == 0 { LIMESTONE } else { SHADE }),
            arch,
            0.75,
            off,
        );
    }
    let within = Opening::new(0., 11., 0., 29., Head::Round);
    wall.pane(s.m.part(SHADE), within, 0.06);
    let glass = Tracery {
        bars: LIMESTONE,
        trim: LIMESTONE,
        glass: PARIS,
        lights: 2,
    };
    glass.rose(s, wall, [0., 22.6], 4.3, 12);
    if door {
        for u in [-1.75, 1.75] {
            let leaf = Opening::new(u, 2.6, 1., 8., Head::Pointed);
            wall.pane(s.m.part([92, 62, 44]), leaf, 0.12);
            hood(s, LIMESTONE, wall, [u, 1.], [2.6, 7.], Head::Pointed);
        }
        wall.gable(s.m.part(LIMESTONE), [0., 13.], [29.6, 5.], 1.5);
    } else {
        for u in [-3., 0., 3.] {
            glass.lancet(s, wall, [u, 5.], [2., 9.]);
        }
    }
    for u in facade::bays(12.5, 5) {
        let light = Opening::new(u, 1.6, 33.6, 38.4, Head::Round);
        s.window([PANES, SHADE], *wall, light);
    }
}

/// A stone railing round a square terrace.
fn balustrade(s: &mut Site, [x, z]: [f32; 2], half: f32, y: f32) {
    for (wall, long) in Wall::sides([x, z, 2. * half, 2. * half], s.lod) {
        rail(s, &wall, [-0.5 * long, 0.5 * long], y, COPPER);
    }
}

fn rail(s: &mut Site, wall: &Wall, [a, b]: [f32; 2], y: f32, c: Colour) {
    if !s.near() {
        return;
    }
    let part = s.m.part(c);
    wall.bar(part, [a, b], [y, y + 0.3], [-0.3, 0.3]);
    wall.bar(part, [a, b], [y + 1.2, y + 1.5], [-0.25, 0.25]);
    let n = ((b - a) / if s.full() { 0.9 } else { 2.4 }) as usize;
    let part = s.m.part(c);
    for u in facade::bays(b - a, n) {
        let u = u + 0.5 * (a + b);
        wall.bar(
            part,
            [u - 0.14, u + 0.14],
            [y + 0.3, y + 1.2],
            [-0.12, 0.12],
        );
    }
}

/// A storey of the tower: a core with a heavy pier at each corner and slighter ones between the
/// tall arched windows.
fn climb(s: &mut Site, t: &Storey) {
    let [x, z] = TOWER;
    let core = 0.9 * t.half;
    let [lo, hi] = t.y;
    s.with_finish(Finish::Stone, |s| {
        s.block(LIMESTONE, [x, z, 2. * core, 2. * core], lo, hi + 0.5);
        for dx in [-1.0_f32, 1.] {
            for dz in [-1.0_f32, 1.] {
                let at = t.half - 0.5 * t.pier;
                let rect = [x + dx * at, z + dz * at, t.pier, t.pier];
                let head = [0.9 * t.pier, 0.9 * t.pier];
                s.taper(LIMESTONE, rect, lo - 1.5, hi - 1., head);
            }
        }
    });
    let square = [x, z, 2. * core, 2. * core];
    s.course(SHADE, square, [hi - 0.5, hi + 0.2], 0.5);
    let clear = 2. * (t.half - t.pier);
    for (wall, _) in Wall::sides(square, s.lod) {
        let bay = clear / t.windows as f32;
        for u in facade::bays(clear, t.windows) {
            let light = Opening::new(u, 0.6 * bay, t.lights[0], t.lights[1], Head::Round);
            wall.pane(s.m.part(PANES), light, 0.05);
            if s.near() {
                wall.frame(s.m.part(SHADE), light, 0.14 * bay, 0.25);
            }
        }
        if s.near() {
            let part = s.m.part(LIMESTONE);
            for i in 0..=t.windows {
                let u = clear * (i as f32 / t.windows as f32 - 0.5);
                let half = 0.09 * bay;
                wall.rib(part, [u - half, u + half], [lo, hi - 0.4], 0.5);
            }
        }
    }
    // Pinnacles stand where each corner steps in.
    for dx in [-1.0_f32, 1.] {
        for dz in [-1.0_f32, 1.] {
            let edge = t.half - 0.7;
            for p in [[edge, edge - 0.62 * t.pier], [edge - 0.62 * t.pier, edge]] {
                let at = [x + dx * p[0], z + dz * p[1]];
                pinnacle(s, LIMESTONE, at, 1.1, [hi - 2.5, hi + 1., hi + 4.6]);
            }
        }
    }
}

/// The tower's head: a ring of tall pinnacles round a low cone.
fn crown(s: &mut Site) {
    let [x, z] = TOWER;
    let top = STOREYS[4].y[1];
    let half = STOREYS[4].half;
    turned(s, ROOF, [x, z], 8, &[(5.6, top), (0.3, top + 3.4)]);
    for (wall, _) in Wall::sides([x, z, 2. * half - 1.4, 2. * half - 1.4], s.lod) {
        rail(s, &wall, [-half + 0.7, half - 0.7], top, LIMESTONE);
        let p = wall.point(0., 0., 0.3);
        pinnacle(
            s,
            LIMESTONE,
            [p.x, p.z],
            1.5,
            [top - 0.6, top + 2.4, top + 8.],
        );
        for u in [-2.8, 2.8] {
            let p = wall.point(u, 0., 0.1);
            pinnacle(
                s,
                LIMESTONE,
                [p.x, p.z],
                0.8,
                [top - 0.6, top + 1.4, top + 4.2],
            );
        }
    }
    for dx in [-1.0_f32, 1.] {
        for dz in [-1.0_f32, 1.] {
            let p = [x + dx * (half - 1.1), z + dz * (half - 1.1)];
            pinnacle(s, LIMESTONE, p, 1.9, [top - 3., top + 2., top + 7.4]);
        }
    }
}

/// The nave's outline in its own frame: a hall whose windows are set deep between buttresses
/// that arches join under the eaves.
fn nave(s: &mut Site) {
    let hall = Hall {
        along: Along::X,
        run: RUN,
        across: [AXIS - NAVE, AXIS + NAVE],
        foot: 0.,
        eaves: EAVES,
        ridge: RIDGE,
        eave: 0.6,
    };
    hall.draw(s, LIMESTONE, ROOF, 0.);
    let [a, b] = RUN;
    let long = b - a;
    let bay = long / BAYS as f32;
    let glass = Tracery {
        bars: SHADE,
        trim: LIMESTONE,
        glass: PARIS,
        lights: 2,
    };
    for side in [-1.0_f32, 1.] {
        let wall = hall.wall(Vec2::Y * side, s.lod);
        s.with_finish(Finish::Stone, |s| {
            let z = AXIS + side * 0.5 * (NAVE + AISLE);
            s.block(LIMESTONE, [0.5 * (a + b), z, long, AISLE - NAVE], 0., 12.);
        });
        let roof = [
            Vec2::new(AXIS + side * AISLE, 12.),
            Vec2::new(AXIS + side * NAVE, 12.),
            Vec2::new(AXIS + side * NAVE, 14.6),
        ];
        extrude(s, LIMESTONE, Along::X, [a, b], &roof);
        let low = Wall {
            at: wall.at + wall.out * (AISLE - NAVE),
            ..wall
        };
        for u in facade::bays(long, BAYS) {
            glass.lancet(s, &wall, [u, 16.4], [4.6, 11.8]);
            let arch = Opening::new(u, bay - 2.2, 15., 29.6, Head::Round);
            wall.arch(s.m.part(LIMESTONE), arch, [bay, EAVES], [0., 1.9]);
            glass.lancet(s, &low, [u, 3.], [2.6, 5.2]);
            if s.near() {
                // The arcade over the aisle's windows.
                for v in facade::bays(bay - 3., 5) {
                    let slit = Opening::new(u + v, 0.8, 9.2, 11.4, Head::Pointed);
                    low.pane(s.m.part(PANES), slit, 0.05);
                }
            }
        }
        for i in 0..=BAYS {
            let u = long * (i as f32 / BAYS as f32 - 0.5);
            let stages = [[5.2, 9.], [3.9, 17.], [2.7, 26.], [1.9, EAVES - 0.6]];
            buttress(
                s,
                LIMESTONE,
                &wall,
                u.clamp(0.9 - 0.5 * long, 0.5 * long),
                1.9,
                &stages,
            );
        }
        wall.bar(
            s.m.part(SHADE),
            [-0.5 * long, 0.5 * long],
            [30.6, EAVES],
            [0., 2.1],
        );
        let edge = Wall {
            at: wall.at + wall.out * 1.7,
            ..wall
        };
        rail(s, &edge, [-0.5 * long, 0.5 * long], EAVES, COPPER);
    }
}

/// The chancel's five sides under a roof hipped to the ridge, where an angel blows a trumpet,
/// and the low rooms round it.
fn chancel(s: &mut Site) {
    let c = Vec2::new(RUN[1], AXIS);
    let corner = |k: usize, r: f32| c + Vec2::from_angle(PI * (k as f32 / 5. - 0.5)) * r;
    let grow = 1. / (PI / 10.).cos();
    let ring: Vec<Vec2> = (0..=5).map(|k| corner(k, NAVE)).collect();
    s.with_finish(Finish::Stone, |s| {
        s.polygon(LIMESTONE, &ring, 0., EAVES);
        s.block(LIMESTONE, [44.4, AXIS, 11., 2. * AISLE], 0., 12.);
    });
    let part = s.m.part(ROOF);
    let tip = point(c, RIDGE);
    for k in 0..5 {
        let [a, b] = [corner(k, 1.06 * NAVE), corner(k + 1, 1.06 * NAVE)];
        let out = point(0.5 * (a + b) - c, 0.) + Vec3::Y * NAVE;
        face(part, &[point(a, EAVES), point(b, EAVES), tip], out);
    }
    for i in 0..6 {
        let half = NAVE * (1. - (i as f32 + 0.5) / 6.);
        let y = EAVES + (RIDGE - EAVES) * (i as f32 + 0.5) / 6.;
        let high = (RIDGE - EAVES) / 6.;
        let at = Vec3::new(c.x + 0.45 * half, y, c.y);
        s.m.collide(at, Vec3::new(0.9 * half, high, 1.8 * half));
    }
    let glass = Tracery {
        bars: SHADE,
        trim: LIMESTONE,
        glass: PARIS,
        lights: 2,
    };
    for k in 0..5 {
        let mid = 0.5 * (corner(k, NAVE) + corner(k + 1, NAVE));
        let wall = Wall {
            at: mid,
            out: (mid - c).normalize(),
            lod: s.lod,
        };
        glass.lancet(s, &wall, [0., 16.4], [2.9, 11.8]);
        if k > 0 {
            let way = corner(k, 1.) - c;
            let ends = [c + way * (NAVE - 0.3), c + way * (NAVE + 2.4) * grow];
            s.strip(LIMESTONE, ends, [0., 28.], 1.5);
            let p = c + way * (NAVE + 1.4);
            pinnacle(s, LIMESTONE, p.into(), 1.2, [28., 31.5, 34.5]);
        }
    }
    s.figure(COPPER, Vec2::new(c.x + 0.2, c.y), RIDGE - 0.1, 3.4);
    // The two stair turrets where the chancel starts.
    for side in [-1.0_f32, 1.] {
        let p = [RUN[1] + 0.5, AXIS + side * (NAVE + 1.6)];
        s.with_finish(Finish::Stone, |s| {
            turned(
                s,
                LIMESTONE,
                p,
                8,
                &[(1.7, 0.), (1.7, 34.5), (1.95, 35.), (1.95, 35.6)],
            );
        });
        turned(s, LIMESTONE, p, 8, &[(1.8, 35.6), (0.1, 39.5)]);
    }
}

/// The low cloister that leads to Claremont Avenue.
fn cloister(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        s.block(LIMESTONE, [-24.5, 16.6, 32.4, 12.6], 0., 7.4);
        s.block(LIMESTONE, [-20.1, 31.6, 5.6, 17.8], 0., 6.4);
    });
    let roof = [
        Vec2::new(-23.3, 6.4),
        Vec2::new(-16.9, 6.4),
        Vec2::new(-20.1, 9.2),
    ];
    extrude(s, ROOF, Along::Z, [22.4, 40.6], &roof);
    for out in [-1.0_f32, 1.] {
        let wall = Wall::new([-20.1 + out * 2.8, 31.6], [out, 0.], s.lod);
        for u in facade::bays(17.8, 4) {
            let light = Opening::new(u, 2.2, 1.6, 5.2, Head::Pointed);
            s.window([PANES, SHADE], wall, light);
        }
    }
    let street = Wall::new([-20.1, 40.4], [0., 1.], s.lod);
    s.window(
        [DARK, SHADE],
        street,
        Opening::new(0., 2.4, 0.4, 4.6, Head::Pointed),
    );
}

/// The parish house south of the tower: seven tall floors whose windows stand in upright strips
/// under round arches.
pub(super) fn parish_house(s: &mut Site) {
    const TOP: f32 = 37.;
    let body = [0., 0., 44.8, 41.2];
    s.with_finish(Finish::Stone, |s| {
        s.block(LIMESTONE, body, 0., TOP);
        s.block(LIMESTONE, [6., 0., 26., 14.], TOP, 42.5);
    });
    s.course(SHADE, body, [TOP - 0.6, TOP + 0.3], 0.3);
    s.course(SHADE, body, [8.6, 9.2], 0.25);
    for (i, (wall, long)) in Wall::sides(body, s.lod).into_iter().enumerate() {
        // The side against the tower has none.
        if i == 2 {
            continue;
        }
        let n = 6;
        let bay = long / n as f32;
        for u in facade::bays(long, n) {
            let strip = Opening::new(u, 0.52 * bay, 10.2, 30.6, Head::Round);
            if !s.near() {
                wall.pane(s.m.part(PANES), strip, 0.05);
                continue;
            }
            wall.frame(s.m.part(SHADE), strip, 0.3, 0.25);
            for k in 0..5 {
                let y = 10.6 + 4. * k as f32;
                let head = if k == 4 { Head::Round } else { Head::Flat };
                let light = Opening::new(u, 0.5 * bay, y, y + 3.3, head);
                wall.pane(s.m.part(PANES), light, 0.06);
            }
            for y in [2.6, 32.8] {
                let light = Opening::new(u, 0.5 * bay, y, y + 2.8, Head::Flat);
                s.window([PANES, SHADE], wall, light);
            }
        }
    }
}
