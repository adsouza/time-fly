//! The middle of Vlkolínec: the bell tower of 1770, the well of 1860 and the log houses round them, which are
//! painted in colours like ice cream. `+x` is east. The houses stand where the real ones stand.
use super::*;

/// Middle, length and width, turn, and paint of every house.
const HOUSES: [([f32; 4], f32, Colour); 7] = [
    ([16., -11.5, 13.6, 7.], 0.05, [236, 226, 198]),
    ([4.6, -12., 9.4, 7.], 0.03, [150, 186, 208]),
    ([8., -2.4, 9.8, 5.], 0., [226, 178, 160]),
    ([-7., 13., 14., 6.], 0.07, [214, 200, 130]),
    ([-21.6, -9.6, 12., 4.8], 0.3, [170, 200, 160]),
    ([-19.6, 7.6, 7., 12.4], 0.1, [238, 232, 216]),
    ([14., 26., 11., 5.], -0.23, [196, 210, 222]),
];

pub(super) fn village(s: &mut Site) {
    let new = s.phase == Some("now");
    s.block(GRASS, [-2., 4., 58., 58.], 0., LOW);
    s.with_finish(Finish::Planking, |s| {
        for (i, (at, yaw, paint)) in HOUSES.into_iter().enumerate() {
            let c = if new { paint } else { LOGS };
            s.placed(Vec2::new(at[0], at[1]), yaw, |s| {
                house(s, [at[2], at[3]], c, i)
            });
        }
        bells(s);
        if new {
            well(s, Vec2::new(-5., -1.));
        }
    });
    // A small brook runs down a stone gutter in the middle of the street.
    let line = [
        [-4., -24.],
        [-6., -10.],
        [-9., 2.],
        [-11., 14.],
        [-10., 32.],
    ]
    .map(Vec2::from);
    for pair in line.windows(2) {
        s.strip(
            [150, 146, 136],
            [pair[0], pair[1]],
            [LOW - 0.1, LOW + 0.12],
            1.4,
        );
        s.strip(WATER, [pair[0], pair[1]], [LOW - 0.1, LOW + 0.16], 0.7);
    }
}

/// The logs lie on a foot of stones. A house turns its small gable to the street.
fn house(s: &mut Site, [l, w]: [f32; 2], c: Colour, i: usize) {
    s.block([146, 140, 128], [0., 0., l + 0.3, w + 0.3], 0., 1.1);
    log_room(s, c, [0., 0., l, w], 3.6);
    let [hi, wide] = [3.4 + 0.62 * l.min(w), 1.2];
    saddle(s, SHINGLE, [0., 0., l + wide, w + wide], [3.4, hi]);
    let v = if l > w { Vec2::X } else { Vec2::Y };
    for v in [v, -v] {
        let far = 0.5 * l.max(w) + 0.06;
        for u in [-1.2, 1.2] {
            let at = v * far + v.perp() * u;
            s.square_pane([244, 240, 228], point(at, 1.5), v, [1.1, 1.3]);
            s.square_pane(PANE, point(at + v * 0.05, 1.6), v, [0.8, 1.1]);
        }
    }
    let side = v.perp();
    let at = side * (0.5 * l.min(w) + 0.06);
    s.square_pane(OAK, point(at, LOW), side, [1.1, 2.1]);
    let p = v * (0.12 * l.max(w) + 0.3 * (i % 2) as f32);
    s.block([176, 166, 150], [p.x, p.y, 0.8, 0.8], hi - 1.2, hi + 0.8);
}

/// Two floors on a foot of stone, the upper one wider and closed with boards.
fn bells(s: &mut Site) {
    s.block([146, 140, 128], [0., 0., 4.6, 4.6], 0., 1.4);
    log_room(s, LOGS, [0., 0., 3.8, 3.8], 4.4);
    s.taper(SHINGLE, [0., 0., 5.8, 5.8], 3.8, 5.2, [3.6, 3.6]);
    s.taper(SHINGLE, [0., 0., 3.6, 3.6], 5., 8.2, [3.2, 3.2]);
    for v in SIDES {
        s.light(DARK, point(v * 1.76, 6.), v, [1.2, 1.5], false);
    }
    s.taper(SHINGLE, [0., 0., 4.8, 4.8], 8.2, 11.6, [0.2, 0.2]);
    s.light(
        OAK,
        Vec3::new(0., LOW + 0.3, 2.32),
        Vec2::Y,
        [1., 1.9],
        true,
    );
    s.beam(OAK, Vec3::new(0., 11.4, 0.), Vec3::new(0., 12.8, 0.), 0.08);
    s.beam(
        OAK,
        Vec3::new(-0.4, 12.4, 0.),
        Vec3::new(0.4, 12.4, 0.),
        0.07,
    );
}

fn well(s: &mut Site, p: Vec2) {
    s.block([146, 140, 128], [p.x, p.y, 2.6, 2.6], 0., LOW + 0.3);
    s.block(LOGS, [p.x, p.y, 1.8, 1.8], 0., LOW + 1.2);
    for x in [-0.95, 0.95] {
        s.block(OAK, [p.x + x, p.y, 0.18, 0.18], LOW, LOW + 2.5);
    }
    saddle(s, SHINGLE, [p.x, p.y, 2.8, 2.6], [LOW + 2.4, LOW + 3.6]);
    let y = LOW + 1.9;
    s.beam(
        OAK,
        Vec3::new(p.x - 0.9, y, p.y),
        Vec3::new(p.x + 0.9, y, p.y),
        0.24,
    );
}
