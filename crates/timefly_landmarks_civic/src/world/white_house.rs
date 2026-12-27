//! The White House: James Hoban's house, its two porticoes and the wings that grew beside it.
//!
//! Local `+x` points east and `+z` south. The outlines, chimneys and wings are OpenStreetMap's.
use super::*;

const PAINT: Colour = [240, 239, 233];
const TRIM: Colour = [250, 249, 244];
const PANE: Colour = [70, 82, 92];
const ROOF: Colour = [150, 152, 150];
const DOOR: Colour = [94, 70, 48];
const LAWN: Colour = [98, 142, 66];
const DRIVE: Colour = [168, 164, 156];
const HEDGE: Colour = [62, 96, 52];
const EARTH: Colour = [168, 142, 108];
const BLUE: Colour = [44, 62, 118];

/// The house's walls, and their parapet's foot.
const HOUSE: [f32; 4] = [0., 0., 51.6, 26.4];
const EAVES: f32 = 16.4;
/// The state floor, a storey above the south lawn and level with the north drive.
const STATE: f32 = 4.2;

pub(super) fn white_house(s: &mut Site) {
    let since = match s.phase {
        Some("house") => 0,
        Some("porticoes") => 1,
        Some("wings") => 2,
        Some("balcony") => 3,
        _ => 4,
    };
    grounds(s);
    house(s);
    if since >= 1 {
        north_portico(s);
        south_portico(s, since >= 3);
        colonnade(s, -1.);
        if since < 4 {
            colonnade(s, 1.);
        }
    }
    if since >= 2 {
        west_wing(s);
    }
    match since {
        2 | 3 => {
            wing(s, [71., 6., 15., 27.], 8.6);
        }
        // The East Wing came down in October 2025; its site is a building yard.
        4 => {
            s.block(EARTH, [53., 9., 52., 40.], 0., 0.75);
            s.block(DRIVE, [58., 8., 34., 24.], 0., 1.3);
        }
        _ => {}
    }
}

fn grounds(s: &mut Site) {
    s.block(LAWN, [0., 0., 160., 84.], 0., 0.6);
    // The north side stands a storey higher: the drive climbs to the state floor's door.
    s.taper(LAWN, [0., -24., 78., 24.], 0.6, STATE - 0.5, [58., 20.]);
    s.block(DRIVE, [0., -20., 26., 14.], 0.6, STATE - 0.4);
    if !s.near() {
        return;
    }
    for x in [-1., 1.] {
        for z in [16., 19.] {
            s.block(HEDGE, [x * 22., z, 18., 1.2], 0.6, 1.6);
        }
    }
}

fn house(s: &mut Site) {
    let [x, z, w, d] = HOUSE;
    s.block(PAINT, HOUSE, 0., EAVES);
    s.course(TRIM, HOUSE, [STATE - 0.3, STATE], 0.15);
    s.course(TRIM, HOUSE, [EAVES - 0.9, EAVES], 0.55);
    balustrade(s, HOUSE, EAVES);
    s.block(PAINT, [x, z, 45., 19.4], EAVES, 19.9);
    s.hipped(ROOF, [x, z, 46., 20.4], [19.9, 21.4]);
    for (cx, cz) in [
        (-12.7, -8.1),
        (-6.6, -8.2),
        (6.8, -8.1),
        (12.5, -8.1),
        (-12.7, 6.6),
        (-4.7, 6.7),
        (4.5, 6.7),
        (12.3, 6.7),
    ] {
        s.block(PAINT, [cx, cz, 1.9, 2.4], 18., 23.);
    }
    if !s.near() {
        return;
    }
    s.windows(
        [PANE, TRIM],
        [x, z, 45., 19.4],
        &[(17.3, 18.9, Head::Flat)],
        [4.4, 1.2],
    );
    let sides = Wall::sides([x, z, w, d], s.lod);
    for (i, (wall, len)) in sides.into_iter().enumerate() {
        let n = if i < 2 { 11 } else { 5 };
        for (k, u) in bays(len - 2.4, n).enumerate() {
            let state = Opening::new(u, 1.5, STATE + 1., STATE + 4.6, Head::Flat);
            s.window([PANE, TRIM], wall, state);
            s.window(
                [PANE, TRIM],
                wall,
                Opening::new(u, 1.5, 11., 13.6, Head::Flat),
            );
            if i != 1 {
                s.window(
                    [PANE, TRIM],
                    wall,
                    Opening::new(u, 1.5, 1.2, 3., Head::Round),
                );
            }
            if s.full() {
                // Pointed and rounded hoods take turns over the state floor's windows.
                let part = s.m.part(TRIM);
                if k % 2 == 0 {
                    wall.gable(part, [u, 2.6], [STATE + 5.1, 0.8], 0.4);
                } else {
                    wall.pane(
                        part,
                        Opening::new(u, 2.6, STATE + 5.1, STATE + 6.4, Head::Round),
                        0.3,
                    );
                }
            }
        }
        // Giant pilasters between them.
        for k in 0..=s.steps(n, 0, 0) {
            let u = (len - 2.4) * (k as f32 / n as f32 - 0.5);
            wall.rib(
                s.m.part(TRIM),
                [u - 0.4, u + 0.4],
                [STATE, EAVES - 0.9],
                0.22,
            );
        }
    }
}

/// A balustrade round a flat roof.
fn balustrade(s: &mut Site, [x, z, w, d]: [f32; 4], y: f32) {
    if !s.near() {
        return;
    }
    for (wall, len) in Wall::sides([x, z, w, d], s.lod) {
        let part = s.m.part(TRIM);
        let half = 0.5 * len;
        wall.bar(part, [-half, half], [y + 1.2, y + 1.5], [-0.5, 0.]);
        wall.bar(part, [-half, half], [y, y + 0.3], [-0.5, 0.]);
        let n = s.steps((len / 1.1) as usize, (len / 4.) as usize, 0);
        for (i, u) in bays(len, n).enumerate() {
            let r = if i % 5 == 0 { 0.45 } else { 0.16 };
            wall.bar(s.m.part(TRIM), [u - r, u + r], [y, y + 1.2], [-0.4, -0.1]);
        }
    }
}

/// The north portico of 1830: four Ionic columns before the door, two more behind each end, and
/// a pediment.
fn north_portico(s: &mut Site) {
    let front = -HOUSE[3] / 2. - 12.;
    let mid = -HOUSE[3] / 2. - 6.;
    s.block(TRIM, [0., mid, 16.4, 12.6], STATE - 0.8, STATE);
    s.block(PAINT, [0., mid, 16.4, 12.6], EAVES - 1.8, EAVES + 0.2);
    let posts = [-7.2, -2.5, 2.5, 7.2].map(|x| (x, front + 0.9));
    for (x, z) in posts
        .into_iter()
        .chain([(-7.2, front + 6.4), (7.2, front + 6.4)])
    {
        ionic(s, [x, z], [STATE, EAVES - 1.8]);
    }
    let wall = Wall::new([0., front - 0.3], [0., -1.], s.lod);
    let part = s.m.part(PAINT);
    wall.gable(part, [0., 17.2], [EAVES + 0.2, 3.3], 0.2);
    let ridge = [EAVES + 0.2, EAVES + 3.4];
    s.gabled(ROOF, [0., mid, 16.8, 12.4], ridge);
    if s.near() {
        let north = Wall::new([0., -HOUSE[3] / 2.], [0., -1.], s.lod);
        let door = Opening::new(0., 2.2, STATE, STATE + 4.4, Head::Round);
        north.pane(s.m.part(DOOR), door, 0.3);
        north.frame(s.m.part(TRIM), door, 0.5, 0.45);
        s.roundel(
            [196, 160, 84],
            [0., mid],
            &[(0.2, 9.), (0.7, 9.4), (0.6, 10.8), (0.1, 11.4)],
        );
    }
}

/// An Ionic column with its base and scrolled head.
fn ionic(s: &mut Site, [x, z]: [f32; 2], [lo, hi]: [f32; 2]) {
    s.turn(
        TRIM,
        [x, z],
        &[
            (0.8, lo),
            (0.8, lo + 0.4),
            (0.62, lo + 0.5),
            (0.52, hi - 0.7),
        ],
    );
    s.block(TRIM, [x, z, 1.7, 1.2], hi - 0.7, hi);
}

/// The south portico of 1824: six columns round the bow, on an arcade, with stairs curving down
/// both sides; the balcony came in 1948.
fn south_portico(s: &mut Site, balcony: bool) {
    let c = [0., 12.];
    let rim = |r: f32, lo: f32, hi: f32| [(r, lo), (r, hi)];
    s.turn(PAINT, c, &rim(6.4, 0., EAVES - 1.8));
    s.turn(TRIM, c, &rim(9.4, STATE - 0.6, STATE));
    s.turn(PAINT, c, &rim(9.3, EAVES - 1.8, EAVES));
    s.turn(TRIM, c, &rim(9.7, EAVES - 0.7, EAVES));
    if balcony {
        s.turn(TRIM, c, &rim(9.2, 9.6, 9.9));
    }
    for k in 0..6 {
        let a = PI * (0.07 + 0.172 * k as f32);
        let p = Vec2::from(c) + Vec2::from_angle(a) * 8.5;
        ionic(s, p.into(), [STATE, EAVES - 1.8]);
        s.block(PAINT, [p.x, p.y, 1.5, 1.5], 0., STATE - 0.6);
    }
    if !s.near() {
        return;
    }
    let mut m = Model::default();
    let lod = s.lod;
    for k in 0..5 {
        let a = PI * (0.156 + 0.172 * k as f32);
        let bow = Wall::round(Vec2::ZERO, 6.4, a, lod);
        for (lo, hi) in [(0.7, 3.2), (STATE + 0.4, STATE + 4.4), (10.6, 13.6)] {
            bow.pane(
                m.part(PANE),
                Opening::new(0., 1.5, lo, hi, Head::Flat),
                0.12,
            );
        }
    }
    let rails = [(EAVES, 9.4, true), (9.9, 9., balcony)];
    for (y, r, _) in rails.iter().filter(|t| t.2) {
        for i in 0..s.steps(40, 14, 0) {
            let wall = Wall::round(Vec2::ZERO, *r, PI * (i as f32 + 0.5) / 40., lod);
            wall.bar(m.part(TRIM), [-0.14, 0.14], [*y, y + 1.1], [-0.3, 0.]);
            wall.bar(m.part(TRIM), [-0.4, 0.4], [y + 1.1, y + 1.35], [-0.4, 0.1]);
        }
    }
    s.m.extend_placed(m, c.into(), 0.);
    // The two stairs down to the lawn.
    for side in [-1., 1.] {
        for k in 0..8 {
            let a = 0.5 * PI - side * (0.32 + 0.12 * k as f32);
            let p = Vec2::from(c) + Vec2::from_angle(a) * 11.2;
            s.block(
                TRIM,
                [p.x, p.y, 2.2, 2.2],
                0.,
                STATE - 0.42 * (k + 1) as f32,
            );
        }
    }
}

/// Jefferson's low colonnade from the house to a wing, on side `side`.
fn colonnade(s: &mut Site, side: f32) {
    let body = [side * 45., 0.8, 38.6, 6.];
    s.block(PAINT, body, 0., 4.6);
    s.block(TRIM, [side * 45., 2.6, 39., 10.], 4.6, 5.3);
    if !s.near() {
        return;
    }
    for u in bays(38.6, 10) {
        let c = Vec2::new(side * 45. + u, 7.);
        column(s.0.m.part(TRIM), c, 0.32, [0.6, 4.6], s.0.lod);
    }
    let [south, north, ..] = Wall::sides(body, s.lod);
    for (wall, len) in [south, north] {
        s.window_rows(
            [PANE, TRIM],
            wall,
            len,
            &[(1.2, 3.8, Head::Round)],
            [3.86, 1.5],
        );
    }
}

/// An office wing: two low storeys, a cornice and a balustrade.
fn wing(s: &mut Site, body: [f32; 4], h: f32) {
    s.block(PAINT, body, 0., h);
    s.course(TRIM, body, [h - 0.5, h], 0.4);
    balustrade(s, body, h);
    let rows = [(1.4, 3.8, Head::Flat), (5., 6.8, Head::Flat)];
    s.windows([PANE, TRIM], body, &rows, [3.4, 1.4]);
}

/// The West Wing and the Oval Office at its south-east corner, by the Rose Garden.
fn west_wing(s: &mut Site) {
    wing(s, [-71.2, 17.4, 14.2, 38.8], 7.6);
    let c = [-68.4, 33.6];
    s.turn(PAINT, c, &[(5.6, 0.), (5.6, 7.2), (5.9, 7.3), (5.9, 7.9)]);
    s.dome_on(ROOF, c, 7.9, 5.6, 1.2);
    // The north door's porch.
    s.block(TRIM, [-71.2, -4.2, 8., 4.6], 5., 5.8);
    for x in [-74.6, -72.4, -70., -67.8] {
        column(s.0.m.part(TRIM), Vec2::new(x, -6.), 0.3, [0.6, 5.], s.0.lod);
    }
    if !s.near() {
        return;
    }
    let mut m = Model::default();
    for k in 0..5 {
        let wall = Wall::round(Vec2::ZERO, 5.6, 0.62 * k as f32 - 0.7, s.lod);
        let o = Opening::new(0., 1.6, 0.9, 5.4, Head::Flat);
        wall.pane(m.part(PANE), o, 0.1);
        wall.frame(m.part(TRIM), o, 0.25, 0.2);
    }
    s.m.extend_placed(m, c.into(), 0.);
    // The Rose Garden's beds.
    for z in [13.5, 27.] {
        s.block(HEDGE, [-46., z, 30., 1.4], 0.6, 1.4);
        s.block(BLUE, [-46., z + 1.3, 30., 0.8], 0.6, 1.1);
    }
}
