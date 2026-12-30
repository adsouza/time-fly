//! Cesar Pelli's garden hall of 1984: moving stairs behind glass, along the back of the museum.
use super::*;

const NORTH_FACE: f32 = -11.6;
const TOP: f32 = 21.;
/// The height of the glass over the garden: the roof slopes up from it.
const EAVE: f32 = 16.6;
/// Where the slope ends, and the roof goes on level.
const FLAT: f32 = -7.6;
/// The floors of the rooms it leads to.
const FLOORS: [f32; 3] = [FLOOR, 5.6, 11.];
const DOORS: &[[f32; 3]] = &[[48., 51.4, 3.6], [52., 55.4, 3.6]];

pub(super) fn draw(s: &mut Site) {
    let [x0, x1, z1, _] = GOODWIN;
    let (a, b) = (x0 + 0.3, x1 - 0.3);
    if !s.near() {
        s.with_finish(Finish::Glass, |s| {
            s.block(GREY_GLASS, rect([x0, x1, NORTH_FACE, z1]), 0., EAVE);
        });
        s.block(ALUMINIUM, rect([x0, x1, FLAT, z1]), EAVE, TOP);
        return;
    }
    let m = &mut s.m;
    solid_box(m, TERRAZZO, v(x0, 0., NORTH_FACE), v(x1, FLOOR, z1));
    Screen {
        on_x: true,
        along: [x0, x1],
        at: NORTH_FACE + 0.1,
        y: [FLOOR, EAVE],
        cells: [s.steps(26, 13, 1), s.steps(8, 4, 1)],
        doors: DOORS,
    }
    .build(s, ALUMINIUM);
    for at in [a - 0.2, b + 0.2] {
        Screen {
            on_x: false,
            along: [NORTH_FACE, z1],
            at,
            y: [FLOOR, EAVE],
            cells: [4, s.steps(8, 4, 1)],
            doors: &[],
        }
        .build(s, ALUMINIUM);
        // Over it, under the slope of the roof.
        for k in 0..4 {
            let t = |k: usize| k as f32 / 4.;
            let z = |t: f32| NORTH_FACE + (FLAT - NORTH_FACE) * t;
            let y = |t: f32| EAVE + (TOP - EAVE) * t;
            let foot = v(at, EAVE, z(t(k + 1)));
            s.beam(ALUMINIUM, foot, foot.with_y(y(t(k + 1)) - 0.1), 0.05);
            let (lo, hi) = (v(at - 0.12, EAVE, z(t(k))), v(at + 0.12, y(t(k + 1)), z1));
            s.m.collide((lo + hi) / 2., hi - lo);
        }
    }
    roof(s);
    // The wall of the old building, with its ways.
    let back = Wall::new([(x0 + x1) / 2., z1], [0., -1.], s.lod);
    back.rib(s.m.part(LINING), [-19.7, 19.7], [15.6, TOP - 0.3], 0.02);
    // Landings before the ways, and the moving stairs between them.
    for (k, y) in FLOORS.into_iter().enumerate().skip(1) {
        solid_box(&mut s.m, LINING, v(a, y - 0.5, -7.4), v(39.6, y - 0.02, z1));
        deco_box(&mut s.m, TERRAZZO, v(a, y - 0.02, -7.4), v(39.6, y, z1));
        s.beam(ALUMINIUM, v(a, y + 1., -7.4), v(39.6, y + 1., -7.4), 0.05);
        let z = -8.6 - 1.4 * (k % 2) as f32;
        moving_stair(s, v(39.6 + 9.4, FLOORS[k - 1], z), v(39.6, y, z));
        // From the head of the stair back to the landing.
        deco_box(
            &mut s.m,
            TERRAZZO,
            v(38.2, y - 0.3, z - 0.6),
            v(39.6, y, -7.4),
        );
    }
    s.m.hang_doors(STEELWORK, true, DOORS, [NORTH_FACE + 0.1, 1.], FLOOR);
    let door = *s.m.doors.last().expect("the garden doors");
    s.m.light_doorway(&door);
    let room = [
        v(x0 - 0.1, FLOOR - 0.1, NORTH_FACE - 0.2),
        v(x1 + 0.1, TOP + 0.1, z1 + 1.),
    ];
    for x in [36., 51., 66.] {
        for y in [4.6, 14.] {
            daylight(s, 0.5, v(x, y, -9.), 14., room);
        }
    }
}

/// The sloping roof of bars, which a stop goes with, and its flat top.
fn roof(s: &mut Site) {
    let [x0, x1, z1, _] = GOODWIN;
    let (foot, head) = (v(0., EAVE, NORTH_FACE), v(0., TOP, FLAT));
    let n = s.steps(26, 13, 1);
    for k in 0..=n {
        let x = Vec3::X * (x0 + (x1 - x0) * k as f32 / n as f32);
        s.beam(ALUMINIUM, foot + x, head + x, 0.06);
    }
    for t in [0., 0.33, 0.67, 1.] {
        let p = foot.lerp(head, t);
        s.beam(ALUMINIUM, p + Vec3::X * x0, p + Vec3::X * x1, 0.06);
    }
    let mid = Vec3::X * (x0 + x1) / 2.;
    for k in 0..4 {
        let p = foot.lerp(head, (k as f32 + 0.5) / 4.) + mid;
        s.m.collide(p + v(0., 0.2, -0.1), v(x1 - x0, 1.3, 1.1));
    }
    solid_box(&mut s.m, LINING, v(x0, TOP - 0.3, FLAT), v(x1, TOP, z1));
}

/// A moving stair with its sides of glass and steel.
fn moving_stair(s: &mut Site, foot: Vec3, head: Vec3) {
    flight(s, STEELWORK, foot, head, 1.);
    for z in [-0.6, 0.6] {
        let up = v(0., 0.9, z);
        s.beam(ALUMINIUM, foot + up, head + up, 0.07);
        s.beam(
            ALUMINIUM,
            foot + v(0., -0.1, z),
            head + v(0., -0.1, z),
            0.16,
        );
    }
}
