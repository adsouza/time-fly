//! Safranbolu, a town that saffron and the road to the Black Sea paid for: tall houses that lean out
//! over the lanes round the mosque of Köprülü Mehmed Pasha, so placed that none takes the sun from
//! another.
//!
//! `+x` is east, `+z` south.
use super::*;
use crate::world::masonry::arabia::pane;
use crate::world::masonry::maghreb::WAYS;
use crate::world::masonry::rumelia::{BEAM, LEAD, Look, PALE_STONE, RUBBLE, konak, pencil};

/// The houses: the middle, the length and width, and the turn. The first four are from the map, the
/// rest are guesses along the lanes.
const HOUSES: [[f32; 5]; 27] = [
    [1.9, 5.5, 18.6, 12.2, 0.09],
    [13.1, 22.1, 8.3, 8.3, 0.],
    [18., -46., 9., 10., 0.1],
    [-38., 28., 14., 10., -0.4],
    [-36., 8., 11., 12., 0.05],
    [-38., -10., 12., 10., -0.1],
    [-37., -28., 11., 11., 0.12],
    [-22., -44., 12., 10., 0.05],
    [-6., -43., 10., 11., -0.06],
    [34., -42., 12., 11., 0.2],
    [17., -27., 12., 10., -0.15],
    [33., -24., 11., 12., 0.05],
    [20., -11., 10., 9., 0.1],
    [36., -7., 12., 10., -0.08],
    [37., 9., 10., 12., 0.1],
    [24., 9., 9., 9., 0.],
    [30., 25., 12., 11., -0.12],
    [41., 41., 11., 10., 0.1],
    [24., 42., 12., 10., 0.05],
    [8., 37., 11., 10., -0.1],
    [-7., 40., 10., 11., 0.12],
    [-5., 24., 11., 9., 0.05],
    [-21., 24., 11., 10., -0.05],
    [-22., 41., 12., 10., 0.08],
    [-20., 7., 9., 10., 0.04],
    [-40., 44., 11., 9., 0.],
    [-43., -43., 10., 11., -0.1],
];

pub(super) fn town(s: &mut Site) {
    let first = s.phase == Some("market");
    s.block(FLAGS, [0., 0., 100., 100.], 0., LOW);
    for (i, [x, z, l, w, turn]) in HOUSES.into_iter().enumerate() {
        if first && i % 5 > 1 {
            continue;
        }
        let look = Look {
            foot: RUBBLE,
            wall: if first {
                [206, 184, 146]
            } else {
                [[236, 230, 214], [232, 222, 198], [226, 212, 188]][i % 3]
            },
            wood: [[96, 66, 44], [74, 58, 46]][i % 2],
        };
        let top = if first { 6. } else { 8.6 + 0.9 * spread(i * 3) };
        konak(s, look, [x, z, l, w], turn, [0., 3.4, top]);
        if !first && s.near() {
            bay_room(s, look, [x, z, l, w], turn, top);
        }
    }
    mosque(s);
    for i in 0..s.steps(12, 8, 4) {
        let p = Vec2::new(-46. + 8.2 * i as f32, if i % 2 == 0 { 32.6 } else { -35.4 });
        s.tree(p, LOW, 4.4 + 1.6 * spread(i));
    }
}

/// The best room stands out furthest, over the lane.
fn bay_room(s: &mut Site, look: Look, [x, z, l, w]: [f32; 4], turn: f32, top: f32) {
    s.placed(Vec2::new(x, z), turn, |s| {
        s.block(look.wall, [0., 0.5 * w + 0.8, 0.4 * l, 1.4], 3.6, top - 0.1);
        for y in [4.3, 6.9] {
            for u in [-0.13, 0., 0.13] {
                let at = Vec3::new(u * l, y, 0.5 * w + 1.5);
                pane(s, look.wood, at, Vec2::Y, [0.9, 1.5]);
                pane(
                    s,
                    NIGHT,
                    at + Vec3::new(0., 0.12, 0.05),
                    Vec2::Y,
                    [0.66, 1.26],
                );
            }
        }
        // Wooden props under it.
        for u in [-0.18, 0.18] {
            let foot = Vec3::new(u * l, 2.4, 0.5 * w);
            s.beam(look.wood, foot, foot + Vec3::new(0., 1.3, 1.4), 0.1);
        }
        s.block(RUBBLE, [0.3 * l, -0.2 * w, 0.8, 0.8], top, top + 3.2);
    });
}

/// Köprülü Mehmed Pasha's mosque of 1661: one big lead dome, a porch and a minaret.
fn mosque(s: &mut Site) {
    s.placed(Vec2::new(-8.6, -19.3), -0.23, |s| {
        s.with_finish(Finish::Stone, |s| {
            s.block(PALE_STONE, [0., -2., 15., 15.], 0., 9.);
            for (i, out) in WAYS.into_iter().enumerate() {
                for u in [-4., 0., 4.] {
                    let q = Vec2::new(0., -2.) + out * 7.5 + out.perp() * u;
                    if s.near() && i != 1 {
                        pane(s, NIGHT, point(q, 1.8), out, [1.3, 2.2]);
                        s.panel(NIGHT, q, out, [1.1, 1.9], 5.4);
                    }
                }
            }
        });
        s.post(
            PALE_STONE,
            Vec2::new(0., -2.),
            &[(6.9, 9.), (6.9, 10.6)],
            s.steps(12, 8, 6),
        );
        s.post(
            LEAD,
            Vec2::new(0., -2.),
            &[(7.1, 10.5), (6.2, 13.), (4., 15.2), (1.6, 16.3), (0., 16.6)],
            s.steps(20, 12, 7),
        );
        for x in [-5., 0., 5.] {
            s.bay(
                PALE_STONE,
                Vec2::new(x, 8.4),
                0.,
                [4., 3.8, 4.8],
                [1., 0.6],
                true,
            );
        }
        s.taper(LEAD, [0., 7.2, 15.6, 3.8], 4.8, 5.8, [15.6, 1.]);
        s.panel(BEAM, Vec2::new(0., 5.5), Vec2::Y, [1.8, 3.], LOW);
        pencil(s, PALE_STONE, Vec2::new(8.6, 4.6), [1.2, 27.], true);
    });
}
