//! Pisa's Campo dei Miracoli: the cathedral, its baptistery and its leaning bell tower, white
//! marble on a lawn.
//!
//! Local `+x` points north and `+z` east. The plans are OpenStreetMap's; the tower's measures
//! (55.86 m, 15.48 m across its foot, eight storeys) and the baptistery's (54.86 m, 34.13 m
//! across) are published. The tower leans south, `-x`.
use super::*;
use crate::geometry::Builder;
use crate::models::Collider;
use crate::parts::{lathe, lathe_sides};

const MARBLE: Colour = [231, 226, 211];
const SHADE: Colour = [150, 146, 138];
const BAND: Colour = [172, 172, 170];
const LEAD: Colour = [142, 148, 148];
const TERRACOTTA: Colour = [178, 104, 72];
const BRONZE: Colour = [72, 66, 52];
const LAWN: Colour = [104, 140, 68];
const PATH: Colour = [196, 186, 166];

/// The lawn's top (m).
const GROUND: f32 = 0.6;
const TOWER: Vec2 = Vec2::new(-29.1, 103.4);
const BAPTISTERY: Vec2 = Vec2::new(0., -92.3);
/// The cathedral's axis, its front, the end of its aisles and the middle of its transept.
const AXIS: f32 = 2.1;
const FRONT: f32 = -19.;
const CHOIR: f32 = 69.6;
const CROSSING: f32 = 46.3;

pub(super) fn campo_dei_miracoli(s: &mut Site) {
    lawn(s);
    cathedral(s);
    match s.phase {
        Some("cathedral") => {}
        // By 1178 three of the tower's storeys stood, and the baptistery's lowest.
        Some("rising") => {
            baptistery_ground(s);
            tower(s, 2, 0.);
        }
        phase => {
            baptistery_ground(s);
            baptistery_upper(s);
            let lean = match phase {
                Some("leaning") => 1.6,
                Some("steep") => 5.3,
                _ => 3.97,
            };
            tower(s, 6, lean);
        }
    }
}

fn lawn(s: &mut Site) {
    s.block(LAWN, [0., 0., 82., 230.], 0., GROUND);
    if !s.near() {
        return;
    }
    let part = s.m.part(PATH);
    // The paved ways round the cathedral and between the three doors.
    for [x, z, w, d] in [
        [AXIS, 28., 74., 104.],
        [AXIS, -47., 9., 56.],
        [-26., 40., 9., 150.],
        [36.5, 0., 6., 226.],
        [0., -92.3, 46., 46.],
        [-29.1, 103.4, 22., 22.],
    ] {
        let y = GROUND + 0.04;
        let (x0, x1) = ((x - w / 2.).max(-41.), (x + w / 2.).min(41.));
        let (z0, z1) = ((z - d / 2.).max(-115.), (z + d / 2.).min(115.));
        let ring = [
            Vec3::new(x0, y, z0),
            Vec3::new(x1, y, z0),
            Vec3::new(x1, y, z1),
            Vec3::new(x0, y, z1),
        ];
        face(part, &ring, Vec3::Y);
    }
}

/// A round gallery: columns on a ring of radius `r` from `y0` carrying round arches up to `y1`.
fn gallery(b: &mut Builder, r: f32, n: usize, [y0, y1]: [f32; 2], lod: Lod) {
    let bay = TAU * r / n as f32;
    for i in 0..n {
        let a = TAU * i as f32 / n as f32;
        let wall = Wall::round(Vec2::ZERO, r * (PI / n as f32).cos(), a, lod);
        let arch = Opening::new(0., 0.8 * bay, y0, y1 - 0.25 * bay, Head::Round);
        wall.arch(b, arch, [bay, y1], [-0.55, 0.]);
        let post = Vec2::from_angle(a + PI / n as f32) * (r - 0.27);
        column(b, post, 0.085 * bay + 0.06, [y0, y1 - 0.65 * bay], lod);
    }
}

/// Blind arches on a round wall of radius `r`: half columns, arches, and a dark lozenge or a
/// window in each.
fn blind_ring(m: &mut Model, r: f32, n: usize, [y0, y1]: [f32; 2], lod: Lod) {
    let bay = TAU * r / n as f32;
    for i in 0..n {
        let a = TAU * i as f32 / n as f32;
        let wall = Wall::round(Vec2::ZERO, r, a, lod);
        let arch = Opening::new(0., 0.76 * bay, y0, y1, Head::Round);
        wall.frame(m.part(MARBLE), arch, 0.1 * bay, 0.4);
        let lozenge = y1 - 0.62 * bay;
        let q = 0.13 * bay;
        let diamond =
            [(0., -q), (q, 0.), (0., q), (-q, 0.)].map(|(u, v)| wall.point(u, lozenge + v, 0.06));
        face(m.part(SHADE), &diamond, point(wall.out, 0.));
        let post = Vec2::from_angle(a + PI / n as f32) * (r + 0.1);
        column(m.part(MARBLE), post, 0.07 * bay, [y0, y1 - 0.45 * bay], lod);
    }
}

/// The bell tower: its blind ground storey, `galleries` open ones and, over all six, the belfry,
/// leaning `lean` degrees south.
fn tower(s: &mut Site, galleries: usize, lean: f32) {
    const LEVELS: [f32; 7] = [13., 19., 25., 31., 36.5, 42.2, 48.];
    let lod = s.lod;
    let n = s.steps(30, 15, 10);
    let mut m = Model::default();
    let sides = s.steps(40, 20, 10);
    // The stair's wall inside the galleries, its floors and cornices.
    let head = LEVELS[galleries];
    let mut drum = vec![
        (7.74, 0.),
        (7.74, 1.4),
        (7.4, 1.4),
        (7.4, 12.3),
        (7.9, 12.5),
    ];
    drum.push((7.9, LEVELS[0]));
    lathe(m.round_part(MARBLE), Vec2::ZERO, &drum, sides, 0.);
    lathe(
        m.round_part(BAND),
        Vec2::ZERO,
        &[(6.25, 12.), (6.25, head)],
        sides,
        0.,
    );
    blind_ring(&mut m, 7.4, n / 2, [1.4, 11.6], lod);
    let door = Opening::new(0., 1.9, 1.4, 5.2, Head::Flat);
    Wall::round(Vec2::ZERO, 7.4, -0.5 * PI, lod).pane(m.part(BRONZE), door, 0.1);
    for w in LEVELS[..=galleries].windows(2) {
        let [y0, y1] = [w[0], w[1]];
        if lod != Lod::Far {
            gallery(m.part(MARBLE), 7.5, n, [y0, y1 - 0.5], lod);
        }
        let cornice = [(6.2, y1 - 0.5), (7.6, y1 - 0.5), (7.9, y1 - 0.2), (7.9, y1)];
        lathe(m.part(MARBLE), Vec2::ZERO, &cornice, sides, 0.);
    }
    let mut boxes: Vec<(f32, f32, f32)> = LEVELS[..=galleries]
        .iter()
        .scan(0., |y0, &y1| Some((std::mem::replace(y0, y1), y1, 7.6)))
        .collect();
    if galleries == 6 {
        belfry(&mut m, lod);
        boxes.push((48., 55.8, 6.1));
    }
    // The whole shaft tips as one about its foot.
    let turn = Quat::from_rotation_z(lean.to_radians());
    let place = |p: Vec3| turn * p + point(TOWER, GROUND - 0.2);
    s.m.extend_tipped(m, place);
    for (y0, y1, r) in boxes {
        for (l, w) in [(2. * r, 0.9 * r), (1.5 * r, 1.5 * r), (0.9 * r, 2. * r)] {
            s.m.colliders.push(Collider {
                shell: None,
                yaw: 0.,
                centre: place(Vec3::Y * 0.5 * (y0 + y1)),
                half: Vec3::new(l, y1 - y0, w) * 0.5,
            });
        }
    }
}

/// The bell chamber of 1372, narrower than the shaft: six arches for its bells between smaller
/// ones, open at the top.
fn belfry(m: &mut Model, lod: Lod) {
    let sides = if lod == Lod::Full { 36 } else { 12 };
    let wall = [
        (5.95, 48.),
        (5.95, 54.4),
        (6.35, 54.7),
        (6.35, 55.4),
        (5.2, 55.4),
        (5.2, 54.4),
    ];
    lathe_sides(m.round_part(MARBLE), Vec2::ZERO, &wall, sides, 0.);
    lathe(
        m.part(SHADE),
        Vec2::ZERO,
        &[(5.2, 54.3), (5.2, 54.45)],
        sides,
        0.,
    );
    if lod == Lod::Far {
        return;
    }
    for i in 0..12 {
        let a = TAU * i as f32 / 12.;
        let (w, hi) = if i % 2 == 0 { (1.9, 53.4) } else { (0.9, 51.6) };
        let face = Wall::round(Vec2::ZERO, 5.95, a, lod);
        let o = Opening::new(0., w, 49.2, hi, Head::Round);
        face.pane(m.part(BRONZE), o, 0.06);
        face.frame(m.part(MARBLE), o, 0.25, 0.3);
        let post = Vec2::from_angle(a + PI / 12.) * 6.1;
        column(m.part(MARBLE), post, 0.2, [48., 54.4], lod);
    }
    // The rail round the deck of the shaft.
    let rail = [(7.7, 48.), (7.7, 49.), (7.6, 49.), (7.6, 48.)];
    lathe_sides(m.part(BAND), Vec2::ZERO, &rail, sides, 0.);
}

fn baptistery_ground(s: &mut Site) {
    let lod = s.lod;
    let y = GROUND;
    s.turn(
        PATH,
        BAPTISTERY.into(),
        &[
            (18.8, 0.),
            (18.8, y + 0.35),
            (18., y + 0.35),
            (18., y + 0.7),
        ],
    );
    s.turn(
        MARBLE,
        BAPTISTERY.into(),
        &[
            (16.6, y),
            (16.6, 12.9),
            (17.4, 13.2),
            (17.4, 13.7),
            (16.2, 13.7),
        ],
    );
    if !s.near() {
        return;
    }
    let mut m = Model::default();
    blind_ring(&mut m, 16.6, s.steps(20, 20, 10), [y + 0.7, 12.2], lod);
    for k in 0..4 {
        let door = Wall::round(Vec2::ZERO, 16.6, TAU * k as f32 / 4., lod);
        let o = Opening::new(0., 3., y + 0.7, 7.4, Head::Flat);
        door.pane(m.part(BRONZE), o, 0.14);
        door.frame(m.part(MARBLE), o, 0.6, 0.5);
    }
    s.m.extend_placed(m, BAPTISTERY, 0.);
}

/// The Gothic storeys over the ground floor, and the dome round the older cone, whose open tip
/// stands out of it under a cap of its own.
fn baptistery_upper(s: &mut Site) {
    let lod = s.lod;
    s.turn(
        MARBLE,
        BAPTISTERY.into(),
        &[
            (15.9, 13.7),
            (15.9, 20.6),
            (17., 20.8),
            (17., 21.2),
            (15.7, 21.2),
            (15.7, 31.6),
        ],
    );
    s.turn(MARBLE, BAPTISTERY.into(), &[(16.2, 31.6), (16.2, 32.2)]);
    dome(s);
    s.turn(
        MARBLE,
        BAPTISTERY.into(),
        &[(3.9, 44.), (3.6, 50.6), (4., 50.8), (4., 51.3)],
    );
    s.dome_on(LEAD, BAPTISTERY.into(), 51.3, 3.8, 3.2);
    s.roundel(BRONZE, BAPTISTERY.into(), &[(0.35, 54.3), (0.2, 55.2)]);
    if !s.near() {
        return;
    }
    let mut m = Model::default();
    gallery(m.part(MARBLE), 17., s.steps(60, 20, 20), [13.7, 18.], lod);
    // Thirty gables over the gallery, a pinnacle between each pair; twenty over the windows.
    crown(&mut m, 16.95, 30, [18., 5.2], lod);
    for i in 0..20 {
        let wall = Wall::round(Vec2::ZERO, 15.7, TAU * i as f32 / 20., lod);
        let o = Opening::new(0., 1.7, 22.8, 27.6, Head::Round);
        wall.pane(m.part(SHADE), o, 0.06);
        if lod == Lod::Full {
            wall.frame(m.part(MARBLE), o, 0.35, 0.25);
        }
    }
    crown(&mut m, 15.9, 20, [28., 5.6], lod);
    // Ribs on the dome.
    for i in 0..s.steps(12, 0, 0) {
        let at = Vec2::from_angle(TAU * (i as f32 + 0.5) / 12.);
        for w in DOME.windows(2) {
            let p = |(r, y): (f32, f32)| point(at * (r + 0.05), y + 0.05);
            wire(m.part(MARBLE), p(w[0]), p(w[1]), 0.22);
        }
    }
    s.m.extend_placed(m, BAPTISTERY, 0.);
}

/// A ring of `n` steep gables `[foot, rise]` with pinnacles between them.
fn crown(m: &mut Model, r: f32, n: usize, [y, rise]: [f32; 2], lod: Lod) {
    let bay = TAU * r / n as f32;
    for i in 0..n {
        let a = TAU * i as f32 / n as f32;
        let wall = Wall::round(Vec2::ZERO, r - 0.4, a, lod);
        wall.gable(m.part(MARBLE), [0., 0.86 * bay], [y, rise], 0.4);
        if lod != Lod::Full {
            continue;
        }
        let eye = Opening::new(0., 0.34 * bay, y + 0.3, y + 0.45 * rise, Head::Pointed);
        wall.pane(m.part(SHADE), eye, 0.46);
        let c = Vec2::from_angle(a + PI / n as f32) * (r - 0.2);
        let spire = [
            (0.09 * bay, y - 0.6),
            (0.09 * bay, y + 0.66 * rise),
            (0., y + 1.12 * rise),
        ];
        lathe(m.part(MARBLE), c, &spire, 4, PI / 4.);
    }
}

/// The dome's outline, radius and height.
const DOME: [(f32, f32); 6] = [
    (16.1, 32.2),
    (15.2, 36.6),
    (12.8, 40.7),
    (9.2, 43.9),
    (5.6, 46.),
    (3.7, 47.2),
];

/// The dome: red tiles on the side toward the sea, lead on the side toward the cathedral.
fn dome(s: &mut Site) {
    let n = s.steps(48, 24, 12);
    for half in 0..2 {
        let part = s.m.round_part(if half == 0 { LEAD } else { TERRACOTTA });
        for k in 0..n / 2 {
            let a = [k, k + 1].map(|k| PI * half as f32 + TAU * k as f32 / n as f32 + 0.35);
            let at =
                |i: usize, (r, y): (f32, f32)| point(BAPTISTERY + Vec2::from_angle(a[i]) * r, y);
            for w in DOME.windows(2) {
                let ring = [at(0, w[0]), at(1, w[0]), at(1, w[1]), at(0, w[1])];
                let mid = Vec2::from_angle(0.5 * (a[0] + a[1]));
                face(part, &ring, point(mid, 0.7));
            }
        }
    }
    for w in DOME.windows(2) {
        let r = w[0].0;
        let [lo, hi] = [w[0].1, w[1].1];
        for (l, d) in [(2., 0.9), (1.5, 1.5), (0.9, 2.)] {
            s.m.collide(
                point(BAPTISTERY, 0.5 * (lo + hi)),
                Vec3::new(l * r, hi - lo, d * r) * 0.95,
            );
        }
    }
}

/// Pisa's cathedral: five aisles behind a front of four open galleries, a three-aisled transept
/// ending in apses, and an oval dome.
fn cathedral(s: &mut Site) {
    let (mid, len) = (0.5 * (FRONT + CHOIR), CHOIR - FRONT);
    s.block(PATH, [AXIS, mid + 5., 40., len + 16.], 0., GROUND + 0.5);
    // The aisles under their sloping roofs, the nave over them.
    let aisles = [AXIS, mid, 35.6, len];
    s.block(MARBLE, aisles, 0., 19.);
    s.taper(LEAD, [AXIS, mid, 36.4, len], 19., 24., [17.4, len]);
    let nave = [AXIS, mid, 16.6, len];
    s.block(MARBLE, nave, 19., 30.);
    s.gabled(LEAD, [AXIS, mid, 17.4, len], [30., 34.]);
    // The transept, lower aisles either side of its nave, and an apse at each end.
    let across = [AXIS, CROSSING, 64.6, 24.6];
    s.block(MARBLE, across, 0., 17.);
    s.taper(LEAD, [AXIS, CROSSING, 65., 25.2], 17., 21., [65., 11.8]);
    s.block(MARBLE, [AXIS, CROSSING, 64.6, 11.4], 17., 27.);
    s.gabled(LEAD, [AXIS, CROSSING, 65., 12.], [27., 31.]);
    for x in [-27.4, 31.6] {
        apse(s, [x, CROSSING], 6., [16.5, 20.]);
    }
    apse(s, [AXIS, CHOIR], 8.4, [25.5, 30.]);
    dress(s, aisles, 19., 5.);
    dress(s, across, 17., 5.);
    clerestory(s, nave, [25., 28.6]);
    clerestory(s, [AXIS, CROSSING, 64.6, 11.4], [22., 25.4]);
    cathedral_dome(s);
    front(s);
}

/// An apse of radius `r` on the point `c`, its wall and its half cone of a roof.
fn apse(s: &mut Site, c: [f32; 2], r: f32, [eaves, tip]: [f32; 2]) {
    s.turn(
        MARBLE,
        c,
        &[
            (r, 0.),
            (r, eaves),
            (r + 0.4, eaves),
            (r + 0.4, eaves + 0.5),
        ],
    );
    s.turn(LEAD, c, &[(r + 0.4, eaves + 0.5), (0., tip)]);
    if !s.near() {
        return;
    }
    let mut m = Model::default();
    let lod = s.lod;
    let n = s.steps(16, 12, 8);
    blind_ring(&mut m, r, n, [GROUND + 0.5, 0.42 * eaves], lod);
    for k in [0.46, 0.73] {
        gallery(
            m.part(MARBLE),
            r + 0.55,
            n * 3 / 2,
            [k * eaves, (k + 0.23) * eaves],
            lod,
        );
    }
    s.m.extend_placed(m, c.into(), 0.);
}

/// Blind arches along the foot of a box's walls, pilasters over them, windows between, thin grey
/// courses through the marble and a cornice.
fn dress(s: &mut Site, rect: [f32; 4], top: f32, pitch: f32) {
    if !s.near() {
        return;
    }
    let lod = s.lod;
    let foot = GROUND + 0.5;
    for y in [0.32, 0.5, 0.68, 0.86] {
        s.course(BAND, rect, [y * top, y * top + 0.22], 0.05);
    }
    s.course(MARBLE, rect, [0.56 * top, 0.59 * top], 0.35);
    s.course(MARBLE, rect, [top - 0.7, top], 0.45);
    for (wall, len) in Wall::sides(rect, lod) {
        let n = (len / pitch).round() as usize;
        for u in bays(len, n) {
            let o = Opening::new(u, 0.74 * pitch, foot, 0.53 * top, Head::Round);
            let window = Opening::new(u, 0.8, 0.3 * top, 0.44 * top, Head::Round);
            wall.pane(s.m.part(SHADE), window, 0.07);
            let high = Opening::new(u, 0.8, 0.68 * top, 0.84 * top, Head::Round);
            wall.pane(s.m.part(SHADE), high, 0.07);
            if s.full() {
                wall.frame(s.m.part(MARBLE), o, 0.45, 0.3);
                let u = u + 0.5 * pitch;
                wall.rib(
                    s.m.part(MARBLE),
                    [u - 0.3, u + 0.3],
                    [0.59 * top, top - 0.7],
                    0.3,
                );
            }
        }
    }
}

/// The nave's row of windows over the aisles' roofs.
fn clerestory(s: &mut Site, rect: [f32; 4], [lo, hi]: [f32; 2]) {
    s.course(MARBLE, rect, [hi + 0.7, hi + 1.4], 0.35);
    let [x, z, w, d] = rect;
    // The ends are the front's and the apses'.
    let sides = Wall::sides([x, z, w, d], s.lod);
    let long = if w > d { &sides[..2] } else { &sides[2..] };
    for &(wall, len) in long {
        s.window_rows(
            [SHADE, MARBLE],
            wall,
            len,
            &[(lo, hi, Head::Round)],
            [4.4, 1.1],
        );
    }
}

/// The oval dome on its drum, girt by a small Gothic arcade with gables and pinnacles.
fn cathedral_dome(s: &mut Site) {
    let c = Vec2::new(AXIS + 0.2, CROSSING - 0.6);
    let n = s.steps(36, 18, 10);
    let lod = s.lod;
    let mut m = Model::default();
    let drum = [(8.6, 26.), (8.6, 37.2), (8.9, 37.4), (8.9, 38.)];
    lathe(m.round_part(MARBLE), Vec2::ZERO, &drum, n, 0.);
    let shell = [
        (8.5, 38.),
        (8.1, 41.),
        (6.9, 44.),
        (4.6, 46.6),
        (2., 48.),
        (0., 48.4),
    ];
    lathe_sides(m.round_part(LEAD), Vec2::ZERO, &shell, n, 0.);
    if lod != Lod::Far {
        gallery(m.part(MARBLE), 9.1, 24, [32.6, 36.2], lod);
        crown(&mut m, 9.1, 24, [36.2, 2.6], lod);
    }
    lathe(
        m.part(BRONZE),
        Vec2::ZERO,
        &[(0.5, 48.3), (0.7, 49.), (0.1, 50.6)],
        6,
        0.,
    );
    // An oval, longer along the nave.
    let place = |p: Vec3| Vec3::new(0.78 * p.x + c.x, p.y, p.z + c.y);
    s.m.extend_tipped(m, place);
    for (lo, hi, r) in [
        (30., 38., 8.8),
        (38., 42., 8.1),
        (42., 46., 6.2),
        (46., 50., 2.4),
    ] {
        for (l, w) in [(1.56, 1.2), (1.1, 1.8)] {
            s.m.collide(point(c, 0.5 * (lo + hi)), Vec3::new(l * r, hi - lo, w * r));
        }
    }
}

/// The west front: seven blind arches with three bronze doors, and four open galleries, the
/// upper two only as wide as the nave.
fn front(s: &mut Site) {
    let lod = s.lod;
    let wall = Wall::new([AXIS, FRONT], [0., -1.], lod);
    // The false wall the galleries stand before: it closes the aisles' slopes and the gable.
    let z = FRONT - 0.35;
    for (w, lo, hi) in [(35.6, 0., 19.), (16.6, 19., 30.)] {
        s.block(MARBLE, [AXIS, z, w, 0.7], lo, hi);
    }
    let part = s.m.part(MARBLE);
    let outer = Wall::new([AXIS, FRONT - 0.7], [0., -1.], lod);
    let tip = [(-17.8, 19.), (17.8, 19.), (8.3, 24.6), (-8.3, 24.6)];
    face(part, &tip.map(|(u, y)| outer.point(u, y, 0.)), Vec3::NEG_Z);
    outer.gable(part, [0., 17.6], [30., 5.4], 0.);
    if !s.near() {
        return;
    }
    let foot = GROUND + 0.5;
    for (i, u) in bays(35.6, 7).enumerate() {
        let o = Opening::new(u, 4., foot, 12.4, Head::Round);
        outer.frame(s.m.part(MARBLE), o, 0.55, 0.55);
        let door = [1, 3, 5].contains(&i);
        if door {
            let h = if i == 3 { 8.2 } else { 6.6 };
            let o = Opening::new(u, 0.3 * h, foot, h, Head::Flat);
            outer.pane(s.m.part(BRONZE), o, 0.1);
            outer.frame(s.m.part(MARBLE), o, 0.4, 0.3);
        } else {
            let y = 9.2;
            let diamond = [(0., -0.9), (0.9, 0.), (0., 0.9), (-0.9, 0.)]
                .map(|(du, dy)| outer.point(u + du, y + dy, 0.08));
            face(s.m.part(SHADE), &diamond, Vec3::NEG_Z);
        }
    }
    for (w, lo, hi) in [(35.6, 13., 19.6), (17., 19.6, 34.)] {
        s.m.collide(
            Vec3::new(AXIS, 0.5 * (lo + hi), FRONT - 1.6),
            Vec3::new(w, hi - lo, 2.),
        );
    }
    let galleries = [(35.6, 18, 13.6, 18.8), (16.8, 9, 24.4, 29.4)];
    for (w, n, lo, hi) in galleries {
        loggia(s, wall, w, n, [lo, hi]);
    }
    // The second and fourth galleries shorten toward the ends under the slopes.
    stepped_loggia(s, wall, 35.6, 18, [19., 24.2], [9., 0.55]);
    stepped_loggia(s, wall, 16.8, 9, [29.6, 34.8], [0., 0.6]);
    let part = s.m.part(MARBLE);
    for (w, y) in [(36.4, 13.), (36.4, 18.8), (17.8, 24.), (17.8, 29.3)] {
        wall.rib(part, [-w / 2., w / 2.], [y, y + 0.6], 3.);
    }
    // The Virgin on the gable.
    column(
        s.m.part(MARBLE),
        Vec2::new(AXIS, FRONT - 0.8),
        0.45,
        [35.2, 37.6],
        lod,
    );
}

/// An open gallery of `n` arches along `w` metres of the front, over a dark back.
fn loggia(s: &mut Site, wall: Wall, w: f32, n: usize, y: [f32; 2]) {
    let bay = w / n as f32;
    for u in bays(w, n) {
        loggia_bay(s, wall, u, bay, y);
    }
}

/// A gallery whose arches step down past `reach` from the middle, `slope` a metre.
fn stepped_loggia(
    s: &mut Site,
    wall: Wall,
    w: f32,
    n: usize,
    [lo, hi]: [f32; 2],
    [reach, slope]: [f32; 2],
) {
    let bay = w / n as f32;
    for u in bays(w, n) {
        let hi = hi - slope * (u.abs() + 0.5 * bay - reach).max(0.);
        if hi > lo + 1.2 {
            loggia_bay(s, wall, u, bay, [lo, hi]);
        }
    }
}

fn loggia_bay(s: &mut Site, wall: Wall, u: f32, bay: f32, [lo, hi]: [f32; 2]) {
    let lod = s.lod;
    let o = Opening::new(u, 0.8 * bay, lo, hi - 0.2 * bay, Head::Round);
    let part = s.m.part(MARBLE);
    wall.arch(part, o, [bay, hi], [1.9, 2.5]);
    for side in [-0.5, 0.5] {
        let c = wall.point(u + side * bay, 0., 2.2).xz();
        column(part, c, 0.17, [lo, hi - 0.6 * bay], lod);
    }
    let dim = Opening::new(u, 0.7 * bay, lo, hi - 0.4 * bay, Head::Round);
    wall.pane(s.m.part(BAND), dim, 0.78);
}
