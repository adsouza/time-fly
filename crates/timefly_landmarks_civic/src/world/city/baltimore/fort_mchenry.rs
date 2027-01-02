//! Fort McHenry on Whetstone Point: a five-pointed star of brick, its barracks round a small
//! parade, and the flag that Francis Scott Key saw by the dawn's early light.
//!
//! Traced from the USDA orthophoto of 25 May 2023, whose pixels measure 0.22 m here: the points
//! below are its pixels, and [`at`] turns them into metres. Local `+x` is east, `+z` south.
use super::*;
use crate::parts::prism_colliders_in_rows;

const TURF: Colour = [104, 126, 68];
const BANK: Colour = [122, 134, 80];
const COPING: Colour = [176, 166, 150];
const ROOF: Colour = [148, 74, 62];
const SHINGLE: Colour = [104, 92, 80];
const PORCH: Colour = [224, 220, 208];
const IRON: Colour = [38, 40, 42];
const GRAVEL: Colour = [178, 170, 154];
const FLAG_RED: Colour = [176, 38, 48];
const FLAG_BLUE: Colour = [36, 48, 98];

const PIXEL_M: f32 = 0.22;
/// The foot of the outer wall round the star, from the north-west bastion on.
const STAR: [[f32; 2]; 25] = [
    [223., 243.],
    [327., 250.],
    [361., 299.],
    [521., 267.],
    [529., 205.],
    [618., 157.],
    [647., 257.],
    [606., 300.],
    [694., 453.],
    [755., 445.],
    [830., 519.],
    [738., 566.],
    [680., 545.],
    [565., 660.],
    [597., 722.],
    [553., 808.],
    [480., 745.],
    [480., 680.],
    [337., 612.],
    [297., 656.],
    [197., 641.],
    [230., 543.],
    [291., 533.],
    [301., 372.],
    [248., 343.],
];
/// The corners of the parade inside, from the way in round by the south.
const PARADE: [[f32; 2]; 5] = [
    [668., 500.],
    [512., 640.],
    [338., 560.],
    [342., 336.],
    [548., 306.],
];
/// The two sides of the sally port, where it passes the outer wall and where it meets the parade.
const PORT: [[[f32; 2]; 2]; 2] = [[[643., 364.], [582., 398.]], [[655., 385.], [596., 420.]]];
const RAVELIN: [[f32; 2]; 4] = [[706., 245.], [880., 244.], [795., 398.], [742., 350.]];
/// The breastwork of the outer battery, from its west end round by the point to the east.
const OUTER: [[f32; 2]; 15] = [
    [300., 710.],
    [310., 830.],
    [380., 805.],
    [470., 968.],
    [520., 985.],
    [560., 960.],
    [622., 832.],
    [672., 756.],
    [752., 768.],
    [796., 748.],
    [782., 640.],
    [845., 596.],
    [886., 566.],
    [936., 540.],
    [905., 494.],
];
/// Where its guns stand.
const GUNS: [[f32; 2]; 17] = [
    [417., 846.],
    [441., 890.],
    [502., 962.],
    [540., 960.],
    [572., 932.],
    [586., 902.],
    [617., 832.],
    [632., 804.],
    [652., 768.],
    [684., 742.],
    [716., 746.],
    [774., 738.],
    [772., 700.],
    [768., 660.],
    [780., 622.],
    [828., 594.],
    [918., 534.],
];

const RAMPART: f32 = 3.4;
const PARAPET: f32 = 4.9;
/// The flagstaff, and the height of its truck.
const STAFF: [f32; 2] = [569., 398.];
const TRUCK: f32 = 27.;

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    /// The new fort, with low barracks.
    First,
    /// The great flag of 1814.
    Banner,
    /// Second storeys on the barracks, and the first outer battery.
    Raised,
    /// The outer battery rearmed with Rodman guns.
    Rodman,
}

pub(super) fn at([u, v]: [f32; 2]) -> Vec2 {
    Vec2::new(u - 500., v - 500.) * PIXEL_M
}

/// A closed outline moved `by` metres toward its inside, its corners mitred.
fn inset(outline: &[Vec2], by: f32) -> Vec<Vec2> {
    let n = outline.len();
    (0..n)
        .map(|i| {
            let [before, here, after] =
                [outline[(i + n - 1) % n], outline[i], outline[(i + 1) % n]];
            let [a, b] = [(here - before).normalize(), (after - here).normalize()];
            // The star runs clockwise on the map, so its inside is on the right hand.
            let [na, nb] = [a.perp(), b.perp()];
            here + (na + nb) * by / (1. + na.dot(nb))
        })
        .collect()
}

/// The band between two lines round the star, open at the sally port.
fn band(outer: &[Vec2], inner: &[Vec2], cut: [[Vec2; 2]; 2]) -> Vec<Vec2> {
    // The port breaks the side after the eighth corner.
    let from_port = |line: &[Vec2]| -> Vec<Vec2> {
        (0..line.len())
            .map(|i| line[(i + 8) % line.len()])
            .collect()
    };
    let mut round = vec![cut[1][0]];
    round.extend(from_port(outer));
    round.push(cut[0][0]);
    round.push(cut[0][1]);
    round.extend(from_port(inner).into_iter().rev());
    round.push(cut[1][1]);
    round
}

pub(super) fn draw(s: &mut Site) -> Option<()> {
    let phase = match s.phase? {
        "first" => Phase::First,
        "banner" => Phase::Banner,
        "raised" => Phase::Raised,
        "rodman" => Phase::Rodman,
        _ => return None,
    };
    walls(s);
    barracks(s, phase);
    ravelin(s);
    if matches!(phase, Phase::Raised | Phase::Rodman) {
        outer_battery(s, phase);
    } else {
        wall_guns(s);
    }
    flag(s, phase);
    if s.near() {
        for p in [[762., 128.], [590., 32.], [628., 40.], [670., 56.]] {
            tree(s, at(p), if p[0] > 700. { 6. } else { 3.2 });
        }
    }
    Some(())
}

/// A stretch of the ring, solid up to `solid`. Its sides slant across the axes, so it takes finer
/// boxes than [`Site::polygon`]'s to keep the sally port open.
fn wall(s: &mut Site, c: Colour, outline: &[Vec2], [lo, hi]: [f32; 2], solid: f32) {
    prism(s.m.part(c), outline, lo, hi, true);
    prism_colliders_in_rows(&mut s.m, outline, lo, solid, 72);
}

fn walls(s: &mut Site) {
    let star = STAR.map(at);
    let port = PORT.map(|side| side.map(at));
    // Along the port's sides at `t` of the way in from the outer wall.
    let through = |a: f32, b: f32| port.map(|[o, i]| [o.lerp(i, a), o.lerp(i, b)]);

    // The brick scarp, a pale coping on it, then the earth of the parapet behind.
    let skin = inset(&star, 0.9);
    let earth = inset(&star, 5.4);
    wall(
        s,
        TOWN_BRICK,
        &band(&star, &skin, through(0., 0.066)),
        [0., PARAPET - 0.3],
        PARAPET,
    );
    let coping = band(&star, &skin, through(0., 0.066));
    prism(s.m.part(COPING), &coping, PARAPET - 0.3, PARAPET, true);
    wall(
        s,
        BANK,
        &band(&skin, &earth, through(0.066, 0.35)),
        [0., PARAPET - 0.15],
        PARAPET - 0.15,
    );
    // The rampart walk runs from there to the parade wall.
    let mut walk = vec![port[1][0].lerp(port[1][1], 0.35)];
    walk.extend((0..earth.len()).map(|i| earth[(i + 8) % earth.len()]));
    walk.extend([port[0][0].lerp(port[0][1], 0.35), port[0][1]]);
    walk.extend(PARADE.iter().rev().map(|p| at(*p)));
    walk.push(port[1][1]);
    wall(s, TURF, &walk, [0., RAMPART], RAMPART);

    // The parade: gravel, with a drop-shaped lawn in the middle.
    let mut parade: Vec<_> = PARADE.iter().map(|p| at(*p)).collect();
    parade.push(port[0][1]);
    parade.push(port[1][1]);
    s.polygon(GRAVEL, &parade, 0., 0.6);
    let lawn = [
        [505., 420.],
        [560., 420.],
        [568., 432.],
        [548., 490.],
        [500., 524.],
        [456., 508.],
        [442., 476.],
        [456., 442.],
    ];
    s.polygon(TURF, &lawn.map(at), 0.6, 0.72);
    // The way through the port, and its brick lining under a flat arch.
    let way = [port[0][0], port[1][0], port[1][1], port[0][1]];
    s.polygon(PAVED, &way, 0., 0.6);
    let head = [
        port[0][0].lerp(port[0][1], 0.3),
        port[1][0].lerp(port[1][1], 0.3),
        port[1][0].lerp(port[1][1], 0.85),
        port[0][0].lerp(port[0][1], 0.85),
    ];
    s.polygon(TOWN_BRICK, &head, 4.2, 5.6);
}

/// A brick house `[length, depth]` under a pitched roof, with a white porch along its front.
struct House {
    /// Its middle on the photograph, and the bearing of its length from `+x` toward `+z`.
    at: [f32; 2],
    turn_deg: f32,
    size: [f32; 2],
    /// Which side its porch is on, `+z` or `-z` of its own frame.
    front: f32,
}

const HOUSES: [House; 4] = [
    House {
        at: [481., 349.],
        turn_deg: -14.,
        size: [24., 8.2],
        front: 1.,
    },
    House {
        at: [368., 474.],
        turn_deg: 91.5,
        size: [18.4, 8.],
        front: -1.,
    },
    House {
        at: [416., 568.],
        turn_deg: 25.6,
        size: [26.8, 9.],
        front: -1.,
    },
    House {
        at: [574., 537.],
        turn_deg: -44.,
        size: [31., 9.6],
        front: -1.,
    },
];

fn barracks(s: &mut Site, phase: Phase) {
    let raised = matches!(phase, Phase::Raised | Phase::Rodman);
    let (eaves, ridge, floors) = if raised { (6.6, 9.2, 2) } else { (3.7, 7., 1) };
    let roof = if phase == Phase::Rodman {
        ROOF
    } else {
        SHINGLE
    };
    for house in &HOUSES {
        let [l, w] = house.size;
        s.set_down(at(house.at).into(), house.turn_deg.to_radians(), |s| {
            let porch = 2.2;
            let back = -house.front * porch * 0.5;
            s.block(TOWN_BRICK, [0., back, l, w - porch], 0., eaves);
            s.taper(
                roof,
                [0., 0., l + 0.6, w + 0.6],
                eaves,
                ridge,
                [l + 0.2, 0.3],
            );
            for x in [-l * 0.27, l * 0.27] {
                s.block(TOWN_BRICK, [x, back, 1.4, 0.9], ridge - 1.4, ridge + 1.3);
            }
            if s.near() {
                windows(s, house, eaves, floors, back);
                veranda(s, house, eaves, floors);
            }
        });
    }
    // The vaulted magazine, bombproof since 1814, across the north-west corner.
    s.set_down(at([378., 376.]).into(), 41f32.to_radians(), |s| {
        s.block(TOWN_BRICK, [0., 0., 12., 9.6], 0., 3.6);
        s.taper(SLATE, [0., 0., 12.4, 10.2], 3.6, 6.4, [11.8, 1.6]);
    });
    // Guardhouses flank the sally port, two small ones at first.
    let posts: &[([f32; 2], [f32; 2], f32)] = if raised {
        &[
            ([603., 366.], [11., 6.4], 4.6),
            ([632., 419.], [11., 6.4], 4.6),
            ([589., 340.], [5.6, 5.6], 5.4),
            ([646., 445.], [5.6, 5.6], 5.4),
        ]
    } else {
        &[([603., 368.], [6., 5.], 4.2), ([631., 417.], [6., 5.], 4.2)]
    };
    for &(p, [l, w], h) in posts {
        s.set_down(at(p).into(), -29f32.to_radians(), |s| {
            s.block(TOWN_BRICK, [0., 0., l, w], 0., h);
            s.taper(
                roof,
                [0., 0., l + 0.5, w + 0.5],
                h,
                h + 0.8,
                [l * 0.7, w * 0.4],
            );
        });
    }
}

fn windows(s: &mut Site, house: &House, eaves: f32, floors: usize, back: f32) {
    let [l, w] = house.size;
    let wall = w - 2.2;
    let bays = (l / 3.1).floor() as usize;
    let storey = eaves / floors as f32;
    for floor in 0..floors {
        let sill = storey * floor as f32 + 1.2;
        for i in 0..bays {
            let x = l * ((i as f32 + 0.5) / bays as f32 - 0.5);
            for side in [-1., 1.] {
                let z = back + side * (wall / 2. + 0.05);
                let door = side == house.front && i % 3 == 1;
                let foot = if door { sill - 1.1 } else { sill };
                let pane = [
                    (-0.55, foot),
                    (0.55, foot),
                    (0.55, sill + 1.5),
                    (-0.55, sill + 1.5),
                ];
                let colour = if door { PORCH } else { DARK };
                face(
                    s.m.part(colour),
                    &pane.map(|(u, y)| Vec3::new(x + u, y, z)),
                    Vec3::Z * side,
                );
            }
        }
    }
}

fn veranda(s: &mut Site, house: &House, eaves: f32, floors: usize) {
    let [l, w] = house.size;
    let z = house.front * (w / 2. - 0.25);
    let posts = s.steps((l / 3.1).round() as usize, 4, 2);
    for i in 0..=posts {
        let x = (l - 0.4) * (i as f32 / posts as f32 - 0.5);
        s.block(PORCH, [x, z, 0.28, 0.28], 0.6, eaves);
    }
    for floor in 0..floors {
        let y = eaves / floors as f32 * floor as f32;
        let deck = [0., house.front * (w / 2. - 1.1), l, 2.2];
        if floor > 0 {
            s.block(PORCH, deck, y - 0.25, y);
            s.block(PORCH, [0., z, l, 0.1], y + 0.85, y + 1.);
        } else {
            s.block(PAVED, deck, 0.6, 0.72);
        }
    }
}

fn ravelin(s: &mut Site) {
    let outline = RAVELIN.map(at);
    let bank = inset(&outline, 1.);
    let floor = inset(&outline, 5.);
    s.polygon(TOWN_BRICK, &outline, 0., 2.4);
    s.polygon(BANK, &bank, 2.4, 2.9);
    s.polygon(TURF, &floor, 2.9, 2.98);
    gun(s, at([797., 290.]), Vec2::new(0.35, -1.), 2.98, 1.);
}

/// The breastwork in lengths, with the guns behind it looking over the river.
fn outer_battery(s: &mut Site, phase: Phase) {
    for w in OUTER.windows(2) {
        let [a, b] = [at(w[0]), at(w[1])];
        let mid = (a + b) / 2.;
        let along = b - a;
        s.set_down(mid.into(), along.to_angle(), |s| {
            let l = along.length() + 1.6;
            s.taper(BANK, [0., 0., l, 5.4], 0., 1.9, [l - 0.6, 2.6]);
            // The brick face toward the fort.
            s.block(TOWN_BRICK, [0., -2., l - 0.8, 0.6], 0., 1.6);
        });
    }
    let bore = if phase == Phase::Rodman { 1.55 } else { 1.05 };
    let hub = at([560., 700.]);
    for (i, p) in GUNS.into_iter().enumerate() {
        let p = at(p);
        // Every gun looks away from the fort, square to the nearest length of the breastwork.
        let look = OUTER
            .windows(2)
            .map(|w| [at(w[0]), at(w[1])])
            .min_by(|a, b| {
                let far = |s: &[Vec2; 2]| ((s[0] + s[1]) / 2.).distance(p);
                far(a).total_cmp(&far(b))
            })
            .map(|[a, b]| (b - a).normalize().perp())
            .unwrap_or(Vec2::Y);
        let look = look * (p - hub).dot(look).signum();
        let back = p - look * 1.6;
        if i % 3 == 0 || s.near() {
            s.block(COPING, [back.x, back.y, 4.4, 4.4], 0., 0.75);
            gun(s, back, look, 0.75, bore);
        }
    }
}

/// The field pieces along the bastions' parapets before the outer battery took over.
fn wall_guns(s: &mut Site) {
    if !s.near() {
        return;
    }
    for (p, look) in [
        ([285., 290.], [-1., -0.6]),
        ([588., 220.], [0.5, -1.]),
        ([752., 505.], [1., 0.2]),
        ([770., 520.], [0.6, 1.]),
        ([528., 730.], [-0.6, 1.]),
        ([560., 740.], [1., 0.5]),
        ([262., 590.], [-1., 0.2]),
        ([285., 610.], [-0.3, 1.]),
    ] {
        gun(s, at(p), look.into(), RAMPART, 0.75);
    }
}

/// A gun on its carriage at `p`, `size` times a 24-pounder's, its muzzle toward `look`.
fn gun(s: &mut Site, p: Vec2, look: Vec2, y: f32, size: f32) {
    let look = look.normalize();
    s.set_down(p.into(), look.to_angle(), |s| {
        s.block(
            IRON,
            [-0.3 * size, 0., 2.6 * size, 0.9 * size],
            y,
            y + 0.9 * size,
        );
        let axis = y + 1.25 * size;
        let rings = [
            (-1.5, 0.),
            (-1.45, 0.3),
            (-0.9, 0.42),
            (0.1, 0.34),
            (1.9, 0.2),
            (1.95, 0.),
        ];
        let n = s.steps(10, 6, 4);
        let part = s.m.round_part(IRON);
        for w in rings.windows(2) {
            let [(x0, r0), (x1, r1)] = [w[0], w[1]];
            for i in 0..n {
                let ring = [(x0, r0, i), (x1, r1, i), (x1, r1, i + 1), (x0, r0, i + 1)].map(
                    |(x, r, i)| {
                        let q = radial(i, n) * r * size;
                        Vec3::new(x * size, axis + q.x, q.y)
                    },
                );
                let out = (radial(i, n) + radial(i + 1, n)).normalize();
                let out = Vec3::new((r0 - r1) * 0.5, out.x, out.y);
                for half in [[0, 1, 2], [0, 2, 3]] {
                    let t = half.map(|k| ring[k]);
                    if (t[1] - t[0]).cross(t[2] - t[0]).length_squared() > 1e-8 {
                        face(part, &t, out);
                    }
                }
            }
        }
        s.m.collide(
            Vec3::new(0.2 * size, axis, 0.),
            Vec3::new(3.4, 0.8, 0.8) * size,
        );
    });
}

/// The flag flies toward the north-east from a tall staff. In 1814 it is thirty feet by
/// forty-two, with fifteen stripes and fifteen stars.
fn flag(s: &mut Site, phase: Phase) {
    let p = at(STAFF);
    s.block(PORCH, [p.x, p.y, 1.8, 1.8], 0.6, 1.3);
    s.beam(
        PORCH,
        Vec3::new(p.x, 1., p.y),
        Vec3::new(p.x, TRUCK * 0.62, p.y),
        0.24,
    );
    s.beam(
        PORCH,
        Vec3::new(p.x, TRUCK * 0.55, p.y),
        Vec3::new(p.x, TRUCK, p.y),
        0.15,
    );
    let great = phase == Phase::Banner;
    let ([fly, hoist], stripes) = if great {
        ([12.8, 9.1], 15)
    } else {
        ([8.6, 5.8], 13)
    };
    let [folds, stripes_drawn] = [s.steps(12, 6, 2), if s.near() { stripes } else { 5 }];
    let top = TRUCK - 0.5;
    let way = Vec2::new(0.82, -0.57).normalize();
    let cloth = |u: f32, v: f32| {
        // Waves run out from the staff and grow toward the fly, which sags a little.
        let wave = (u * 9. - v).sin() * 0.55 * u;
        let q = p + way * (0.2 + u * fly) + way.perp() * wave;
        Vec3::new(q.x, top - v * hoist - 0.9 * u * u, q.y)
    };
    let side = point(way.perp(), 0.);
    let sheet = |s: &mut Site, colour: Colour, [u0, u1, v0, v1]: [f32; 4], lift: f32| {
        let part = s.m.part(colour);
        for i in 0..folds {
            let [a, b] = [i, i + 1].map(|k| u0 + (u1 - u0) * k as f32 / folds as f32);
            for sign in [-1., 1.] {
                let off = side * lift * sign;
                let ring =
                    [cloth(a, v0), cloth(b, v0), cloth(b, v1), cloth(a, v1)].map(|q| q + off);
                face(part, &ring[..3], side * sign);
                face(part, &[ring[0], ring[2], ring[3]], side * sign);
            }
        }
    };
    for i in 0..stripes_drawn {
        let v = |k: usize| k as f32 / stripes_drawn as f32;
        let colour = if i % 2 == 0 { FLAG_RED } else { MARBLE };
        sheet(s, colour, [0., 1., v(i), v(i + 1)], 0.02);
    }
    let union = [0., 0.4, 0., 8. / 15.];
    sheet(s, FLAG_BLUE, union, 0.07);
    if s.full() {
        // Five rows of stars, three to a row at first and six later.
        let columns = if great { 3 } else { 6 };
        let r = if great { 0.3 } else { 0.14 };
        for row in 0..5 {
            for column in 0..columns {
                let u = 0.4 * (column as f32 + 0.5) / columns as f32;
                let v = union[3] * (row as f32 + 0.5) / 5.;
                let c = cloth(u, v);
                for sign in [-1., 1.] {
                    let ring: Vec<_> = (0..5)
                        .map(|k| {
                            let q = radial(k, 5) * r;
                            c + point(way * q.x, q.y) + side * sign * 0.13
                        })
                        .collect();
                    face(s.m.part(WHITE), &ring, side * sign);
                }
            }
        }
    }
    let mid = cloth(0.5, 0.5);
    s.m.collide(
        mid,
        Vec3::new(fly * way.x.abs(), hoist, fly * way.y.abs()) * 0.92,
    );
}

fn tree(s: &mut Site, p: Vec2, r: f32) {
    let h = r * 2.8;
    s.block([96, 78, 60], [p.x, p.y, 0.55, 0.55], 0., h * 0.4);
    let profile = [
        (r * 0.28, h * 0.28),
        (r * 0.92, h * 0.45),
        (r * 1.0, h * 0.62),
        (r * 0.68, h * 0.84),
        (r * 0.12, h),
    ];
    s.roundel([74, 104, 56], [p.x, p.y], &profile);
    s.m.collide(Vec3::new(p.x, h * 0.58, p.y), Vec3::splat(r * 1.05));
}
