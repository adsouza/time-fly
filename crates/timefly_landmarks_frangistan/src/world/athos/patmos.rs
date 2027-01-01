//! The Monastery of St John on Patmos: a dark castle on top of a white town, begun in 1088 because of
//! pirates, with a church and its yards inside. `+x` is east.
use super::*;

const WALL: Colour = [146, 132, 116];
const PALE: Colour = [178, 162, 140];

/// The outer wall, as the map has it.
const LINE: [[f32; 2]; 18] = [
    [-9., -16.],
    [-11., -8.],
    [-26., -8.],
    [-27., -5.],
    [-33., -4.],
    [-30., 2.],
    [-33., 10.],
    [-28., 11.],
    [-29., 17.],
    [-23., 21.],
    [16., 32.],
    [28., 22.],
    [25., 21.],
    [33., 14.],
    [31., 4.],
    [34., -9.],
    [24., -15.],
    [8., -22.],
];

pub(super) fn monastery(s: &mut Site) {
    let now = s.phase.unwrap_or("now") == "now";
    s.block(SCRUB, [0., 4., 88., 76.], 0., 0.62);
    let line = LINE.map(Vec2::from);
    let mid = Vec2::new(1., 4.);
    let high = if now { 15. } else { 12. };
    let grown = |k: f32| line.map(|p| mid + (p - mid) * k);
    s.with_finish(Finish::Stone, |s| {
        // The wall leans in as it goes up: three steps, each a little smaller.
        s.polygon(WALL, &grown(1.05), 0., 0.3 * high);
        s.polygon(WALL, &grown(1.025), 0.3 * high, 0.62 * high);
        s.polygon(WALL, &line, 0.62 * high, high - 2.);
        ringed(s, WALL, &line, [high - 2., high], 1.1, true);
        for &(x, z) in &[(-9., -16.), (34., -9.), (16., 32.), (-29., 17.)] {
            // Leaning blocks hold up the corners.
            s.taper(PALE, [x, z, 7., 7.], 0., high - 1., [3., 3.]);
        }
    });
    let y = high - 1.95;
    s.polygon(LIME, &grown(0.94), y - 0.2, y);
    church(s, y);
    let rooms: &[([f32; 4], f32)] = if now {
        &[
            ([-22., 4., 10., 14.], 5.),
            ([-14., 17., 14., 7.], 6.4),
            ([20., 14., 10., 10.], 5.6),
            ([24., 0., 9., 12.], 4.4),
            ([15., -13., 13., 6.], 6.),
            ([0., -13., 9., 5.], 4.),
            ([10., 25., 11., 5.], 4.6),
        ]
    } else {
        &[([-22., 4., 8., 12.], 3.6), ([20., 14., 9., 8.], 4.)]
    };
    for (i, &([x, z, l, w], up)) in rooms.iter().enumerate() {
        let c = if i % 3 == 1 { PALE } else { LIME };
        s.block(c, [x, z, l, w], y, y + up);
        s.block(c, [x, z, l + 0.4, w + 0.4], y + up - 0.1, y + up + 0.35);
        for v in SIDES {
            let [long, half] = if v.x == 0. {
                [l, 0.5 * w]
            } else {
                [w, 0.5 * l]
            };
            let m = Vec2::new(x, z) + v * (half + 0.05);
            let side = v.perp() * (0.5 * long - 0.9);
            panes(
                s,
                [m - side, m + side],
                v,
                &[[y + 1.4, 1.3]],
                (long / 3.) as usize,
                0.8,
            );
        }
    }
    if now {
        arcade(s, y);
        bells(s, y);
    }
    // The gate is small, with a hole over it for hot oil.
    let g = Vec3::new(8., LOW, -22.9);
    s.block(PALE, [8., -21.6, 6., 2.4], 0., 6.4);
    s.light(DARK, g, Vec2::NEG_Y, [2., 3.], false);
    s.block(PALE, [8., -22.6, 2.6, 2.], high - 4., high + 0.6);
    for &(x, z) in &[(-32., -20.), (38., 28.), (-36., 30.), (34., -26.)] {
        // A few houses of the town that grew under the wall.
        for k in 0..3 {
            let q = Vec2::new(x + 4.4 * k as f32 - 4., z + 2.6 * (k % 2) as f32);
            s.block(LIME, [q.x, q.y, 4.8, 5.], 0., 3.6 + 1.3 * (k % 2) as f32);
            let at = point(q + Vec2::Y * 2.55, 1.6);
            s.square_pane([92, 128, 164], at, Vec2::Y, [0.9, 1.3]);
        }
    }
}

fn church(s: &mut Site, y: f32) {
    s.block(PALE, [2., 2., 14., 9.], y, y + 6.4);
    s.post(PALE, Vec2::new(9., 2.), &[(2.4, y), (2.4, y + 5.6)], 10);
    s.block(LIME, [2., 2., 14.4, 9.4], y + 6.2, y + 6.8);
    s.block(PALE, [2., 8.6, 9., 4.6], y, y + 4.6);
    let red: Colour = [178, 84, 66];
    byzantine_dome(s, [PALE, red], Vec2::new(3.4, 2.), 2.3, [y + 6.6, y + 9.6]);
    byzantine_dome(s, [PALE, red], Vec2::new(2.6, 8.6), 1.3, [y + 4.6, y + 6.4]);
    s.light(OAK, Vec3::new(-5.06, y, 2.), Vec2::NEG_X, [1.6, 2.8], false);
}

/// The two rows of arches of 1698 over the main yard.
fn arcade(s: &mut Site, y: f32) {
    for f in 0..2 {
        let foot = y + 3.6 * f as f32;
        for i in 0..5 {
            let z = -5.4 + 3.2 * i as f32;
            s.placed(Vec2::new(-9.4, z), 0.5 * std::f32::consts::PI, |s| {
                s.bay(
                    LIME,
                    Vec2::ZERO,
                    foot,
                    [2.4, foot + 3.3, foot + 3.6],
                    [0.8, 0.8],
                    false,
                );
            });
        }
    }
}

/// A wall with holes for five bells, on the roof beside the gate.
fn bells(s: &mut Site, y: f32) {
    let z = -9.;
    let base = y + 5.4;
    s.block(LIME, [6., z, 7., 1.2], y, base);
    for (row, n) in [(0, 3), (1, 2)] {
        let foot = base + 2.8 * row as f32;
        for u in bays(2.2 * n as f32, n) {
            s.bay(
                LIME,
                Vec2::new(6. + u, z),
                foot,
                [1.5, foot + 2.3, foot + 2.8],
                [0.7, 0.9],
                false,
            );
            let q = Vec2::new(6. + u, z);
            s.post(
                GOLD,
                q,
                &[(0.45, foot + 0.9), (0.3, foot + 1.5), (0.08, foot + 1.9)],
                8,
            );
        }
    }
    cross(s, Vec2::new(6., z), base + 5.5, 1.2);
}
