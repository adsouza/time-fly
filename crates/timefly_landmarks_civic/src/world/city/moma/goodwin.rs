//! Philip Goodwin and Edward Durell Stone's museum of 1939: a lobby that looks through to the
//! garden, a stair in the corner, and two floors of rooms behind the great pane of milky glass.
use super::rooms::{ENTRY, Rooms, floors};
use super::*;

const MILKY: Colour = [178, 192, 190];
const PANES: Colour = [66, 84, 94];
/// The lobby's front stands back under the floors over it.
const PORCH: f32 = 26.6;
const LOBBY: [f32; 2] = [FLOOR, 5.];
/// The two floors of rooms, and the roof the terrace is on.
const LOWER: [f32; 2] = [5.6, 10.4];
const UPPER: [f32; 2] = [11., 15.6];
const ROOF: f32 = 24.8;
const TOP: f32 = 33.;
/// Within the walls, the stairwell, and the wall between the stair and the rooms.
const INSIDE: [f32; 4] = [32.4, 70.3, -3.6, 29.7];
const WELL: [f32; 4] = [32.8, 39., -3., 9.];
const LANDING: f32 = 40.;
const DOORS: &[[f32; 3]] = &[[44.6, 47., 3.6], [47.4, 49.8, 3.6]];
pub(super) const GARDEN_DOORS: &[[f32; 3]] = &[[48., 51.4, 3.6], [52., 55.4, 3.6]];
/// The ways from the stair into the hall of 1984, on the lobby's floor and those over it.
const TO_HALL: &[[f32; 3]] = &[[44., 58., 4.4]];
const LANDINGS: [&[[f32; 3]]; 2] = [&[[34.6, 38.6, 9.2]], &[[34.6, 38.6, 14.6]]];

pub(super) fn draw(s: &mut Site, age: Age) {
    let open = s.near() && age < Age::Now;
    if open {
        lobby(s, age);
        upstairs(s, age);
        s.block(MARBLE, rect(GOODWIN), UPPER[1], ROOF);
        let [x0, x1, z0, z1] = INSIDE;
        let y = UPPER[1];
        deco_box(&mut s.m, LINING, v(x0, y - 0.03, z0), v(x1, y + 0.02, z1));
    } else {
        s.block(MARBLE, rect([31.6, 71.1, -4.4, PORCH]), 0., LOWER[0]);
        s.block(MARBLE, rect(GOODWIN), LOBBY[1], ROOF);
        let side = Wall::new([51.35, PORCH], [0., 1.], s.lod);
        for u in bays(37., s.steps(9, 5, 0)) {
            side.rib(s.m.part(PANES), [u - 1.8, u + 1.8], [0.9, 4.7], 0.05);
        }
    }
    front(s);
    back(s, age);
    terrace(s);
}

/// The flat front: a sheet of marble with the great pane in it, two long windows, and the canopy
/// over the doors, shaped like a piano's lid.
fn front(s: &mut Site) {
    if !s.near() {
        return;
    }
    let side = Wall::new([51.35, FRONT], [0., 1.], s.lod);
    let milky = s.m.part(MILKY);
    side.rib(milky, [-15.6, 16.6], [6.4, 15.2], 0.04);
    let n = s.steps(22, 11, 1);
    let b = s.m.part(STEELWORK);
    for k in 0..=n {
        let u = -15.6 + 32.2 * k as f32 / n as f32;
        side.rib(b, [u - 0.05, u + 0.05], [6.4, 15.2], 0.1);
    }
    for k in 0..=4 {
        let y = 6.4 + 2.2 * k as f32;
        side.rib(b, [-15.6, 16.6], [y - 0.05, y + 0.05], 0.09);
    }
    for y in [17., 20.9] {
        side.rib(s.m.part(PANES), [-18.4, 18.4], [y, y + 1.9], 0.05);
        let n = s.steps(24, 12, 1);
        let b = s.m.part(STEELWORK);
        for u in bays(36.8, n) {
            side.rib(b, [u - 0.04, u + 0.04], [y, y + 1.9], 0.1);
        }
    }
    // The lid: straight on the side away from the avenue, in two curves on the other.
    let mut lid = vec![v2(41.4, PORCH - 0.2), v2(41.4, 32.6), v2(45.5, 32.7)];
    let n = s.steps(12, 6, 2);
    lid.extend((1..=n).map(|k| {
        let t = k as f32 / n as f32;
        let ease = t * t * (3. - 2. * t);
        v2(45.5 + 8. * t, 32.7 - (32.7 - PORCH + 0.2) * ease)
    }));
    s.polygon(ALUMINIUM, &lid, 4.1, 4.4);
    for x in [42.2, 50.6] {
        s.block(ALUMINIUM, [x, 30., 0.16, 0.16], STREET, 4.1);
    }
}

/// The back, on the garden: white panels and long windows, or since 1984 what is over the hall.
fn back(s: &mut Site, age: Age) {
    let side = Wall::new([51.35, GOODWIN[2]], [0., -1.], s.lod);
    let from = if age == Age::Pelli { 23. } else { 6.6 };
    for y in [6.6, 11.8, 17., 20.9] {
        if s.near() && y >= from - 6. && (age != Age::Pelli || y > 20.) {
            side.rib(s.m.part(PANES), [-18.4, 18.4], [y, y + 1.9], 0.05);
            let n = s.steps(18, 9, 1);
            let b = s.m.part(STEELWORK);
            for u in bays(36.8, n) {
                side.rib(b, [u - 0.04, u + 0.04], [y, y + 1.9], 0.1);
            }
        }
    }
    if age == Age::Now && s.near() {
        side.rib(s.m.part(PANES), [-19., 19.], [1., 4.6], 0.05);
        let b = s.m.part(STEELWORK);
        for u in bays(38., 10) {
            side.rib(b, [u - 0.06, u + 0.06], [1., 4.6], 0.12);
        }
    }
}

/// The members' terrace on the roof, under a slab with round holes in it.
fn terrace(s: &mut Site) {
    let [x0, x1, z0, z1] = GOODWIN;
    s.block(MARBLE, rect([x0 + 1., x1 - 1., z0 + 1., 19.]), ROOF, TOP);
    s.roofing(rect([x0, x1, 19., z1]), ROOF);
    if !s.near() {
        s.block(MARBLE, rect([x0, x1, 19., z1]), 29.6, 30.1);
        return;
    }
    let glass = Wall::new([51.35, 19.], [0., 1.], s.lod);
    glass.rib(s.m.part(PANES), [-18., 18.], [25.4, 29.], 0.05);
    // The slab in strips round a row of eight square cells, and in each a ring for the porthole.
    let y = [29.6, 30.1];
    let (a, b) = (26.2, 29.);
    s.block(MARBLE, rect([x0, x1, 19., a]), y[0], y[1]);
    s.block(MARBLE, rect([x0, x1, b, z1]), y[0], y[1]);
    let n = 8;
    let step = (x1 - x0) / n as f32;
    let r = 1.15;
    let sides = s.steps(16, 8, 0);
    for k in 0..n {
        let x = x0 + step * (k as f32 + 0.5);
        let c = v2(x, (a + b) / 2.);
        let rim = |t: usize| c + Vec2::from_angle(TAU * t as f32 / sides as f32) * r;
        // Out to the cell's edge along the ray through each point of the rim.
        let edge = |t: usize| {
            let d = rim(t) - c;
            let reach = (step / 2. / d.x.abs().max(1e-3)).min((b - a) / 2. / d.y.abs().max(1e-3));
            c + d * reach
        };
        let part = s.m.part(MARBLE);
        for t in 0..sides {
            let (p, q, e, f) = (rim(t), rim(t + 1), edge(t), edge(t + 1));
            for (y, up) in [(y[1], Vec3::Y), (y[0], Vec3::NEG_Y)] {
                let mut quad = vec![point(p, y), point(e, y)];
                // A corner of the cell between two rays.
                if (e.x - f.x).abs() > 1e-3 && (e.y - f.y).abs() > 1e-3 {
                    let out = (e + f) / 2. - c;
                    quad.push(v(
                        c.x + step / 2. * out.x.signum(),
                        y,
                        c.y + (b - a) / 2. * out.y.signum(),
                    ));
                }
                quad.extend([point(f, y), point(q, y)]);
                face(part, &quad, up);
            }
            let quad = [
                point(p, y[0]),
                point(q, y[0]),
                point(q, y[1]),
                point(p, y[1]),
            ];
            face(part, &quad, point(c - (p + q) / 2., 0.));
        }
    }
    s.m.collide(v(51.35, 29.85, 24.75), v(x1 - x0, 0.5, z1 - 19.));
    let posts = bays(x1 - x0, 9);
    for u in posts {
        s.block(ALUMINIUM, [51.35 + u, z1 - 0.6, 0.2, 0.2], ROOF, y[0]);
    }
    let rail = Wall::new([51.35, z1 - 0.2], [0., 1.], s.lod);
    rail.bar(
        s.m.part(ALUMINIUM),
        [-19.6, 19.6],
        [ROOF + 1., ROOF + 1.08],
        [-0.05, 0.05],
    );
}

/// The lobby: doors on the street, glass on the garden, a desk, and the stair in the corner.
fn lobby(s: &mut Site, age: Age) {
    let [wx0, wx1, wz0, _] = GOODWIN;
    let [x0, x1, z0, _] = INSIDE;
    let y = LOBBY;
    solid_box(&mut s.m, TERRAZZO, v(wx0, 0., wz0), v(wx1, FLOOR, PORCH));
    for (a, b, c) in [
        (wx0, x0 - 0.08, MARBLE),
        (x0 - 0.08, x0, LINING),
        (x1, x1 + 0.08, LINING),
        (x1 + 0.08, wx1, MARBLE),
    ] {
        wall(&mut s.m, c, false, [wz0, PORCH], [a, b], y, &[]);
    }
    Screen {
        on_x: true,
        along: [x0, x1],
        at: PORCH - 0.2,
        y,
        cells: [s.steps(24, 12, 1), 3],
        doors: DOORS,
    }
    .build(s, STEELWORK);
    let m = &mut s.m;
    m.hang_doors(STEELWORK, true, DOORS, [PORCH - 0.2, -1.], FLOOR);
    if age == Age::Pelli {
        wall(m, LINING, true, [x0, x1], [wz0, z0], y, TO_HALL);
    } else {
        Screen {
            on_x: true,
            along: [x0, x1],
            at: z0 - 0.2,
            y,
            cells: [s.steps(20, 10, 1), 3],
            doors: GARDEN_DOORS,
        }
        .build(s, STEELWORK);
        s.m.hang_doors(STEELWORK, true, GARDEN_DOORS, [z0 - 0.2, 1.], FLOOR);
    }
    // The ticket desk, a bookstall, and columns.
    solid_box(
        &mut s.m,
        EBONY,
        v(57., FLOOR, 12.),
        v(64., FLOOR + 1.1, 13.2),
    );
    deco_box(
        &mut s.m,
        MARBLE,
        v(56.9, FLOOR + 1.1, 11.9),
        v(64.1, FLOOR + 1.18, 13.3),
    );
    for x in [46., 58.5] {
        for z in [4., 19.] {
            s.block(LINING, [x, z, 0.7, 0.7], FLOOR, y[1]);
        }
    }
    bench(s, [52., 8.], FLOOR, [3., 0.8]);
    statue(s, STEELWORK, v(66., FLOOR, 4.), 2.4, 2.);
    let room = [
        v(x0 - 0.1, y[0] - 0.1, wz0 - 0.3),
        v(x1 + 0.1, y[1] + 0.6, PORCH + 0.2),
    ];
    for x in [42., 53., 65.] {
        for z in [3., 19.] {
            lamp(s, 0.5, v(x, y[1] - 0.6, z), 13., room);
        }
    }
    for k in 0..s.m.doors.len() {
        let door = s.m.doors[k];
        if k % 2 == 0 {
            s.m.light_doorway(&door);
        }
    }
}

/// The stair and the two floors of rooms.
fn upstairs(s: &mut Site, age: Age) {
    let [x0, x1, z0, z1] = INSIDE;
    let shell = GOODWIN;
    let works = floors(false);
    for (k, (y, under)) in [(LOWER, LOBBY[1]), (UPPER, LOWER[1])]
        .into_iter()
        .enumerate()
    {
        let floor = y[0];
        slab(s, INSIDE, WELL, [under, floor]);
        // Round it the walls go on down, and over the porch the front does.
        for at in [
            [shell[0], x0, shell[2], shell[3]],
            [x1, shell[1], shell[2], shell[3]],
            [x0, x1, shell[2], z0],
            [x0, x1, z1, shell[3]],
        ] {
            s.block(MARBLE, rect(at), under, floor);
        }
        let ways: &[[f32; 3]] = if age == Age::Pelli { LANDINGS[k] } else { &[] };
        let hall = Hall {
            wing: shell,
            hall: INSIDE,
            y,
            top: y[1],
            ways: [ways, &[], &[], &[]],
            foot: floor,
            stone: MARBLE,
            lining: LINING,
            paving: OAK,
        };
        hall.walls(&mut s.m);
        let mid = (z0 + z1) / 2.;
        let entry = [mid + ENTRY[0], mid + ENTRY[1], floor + 3.2];
        let across = [LANDING, LANDING + 0.3];
        wall(&mut s.m, LINING, false, [z0, z1], across, y, &[entry]);
        let rooms = Rooms {
            area: [LANDING + 0.3, x1, z0, z1],
            y,
            entry: -1.,
            upper: k == 1,
        };
        rooms.draw(s, &works[k]);
        stair(s, k);
        let landing = [
            v(x0 - 0.1, under - 4.4, z0 - 1.),
            v(LANDING + 0.4, y[1] + 0.1, z1 + 0.1),
        ];
        for z in [2., 14., 25.] {
            daylight(s, 0.5, v(36.6, y[1] - 0.8, z), 11., landing);
        }
    }
}

/// One of the two flights up the well, along the outer wall, with a rail round the well over it.
fn stair(s: &mut Site, k: usize) {
    let [x0, x1, z0, z1] = WELL;
    let (from, to) = [(LOBBY[0], LOWER[0]), (LOWER[0], UPPER[0])][k];
    let x = x0 + 1.1;
    flight(s, TERRAZZO, v(x, from, z0 + 2.2), v(x, to, z1), 2.);
    if s.near() {
        let y = to + 1.;
        for (a, b) in [
            (v(x0 + 2.4, y, z1), v(x1, y, z1)),
            (v(x1, y, z1), v(x1, y, z0)),
            (v(x1, y, z0), v(x0, y, z0)),
        ] {
            s.beam(STEELWORK, a, b, 0.04);
            let n = s.steps(6, 3, 0);
            for j in 0..=n {
                let p = a.lerp(b, j as f32 / n as f32);
                s.beam(STEELWORK, p.with_y(to), p, 0.025);
            }
        }
    }
}
