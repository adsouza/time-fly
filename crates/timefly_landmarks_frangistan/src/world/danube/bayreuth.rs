//! The Margravial Opera House of Bayreuth: a stone front as grand as Paris, before a long plain house with
//! a theatre of painted wood in it. `+x` is the front.
use super::*;

const STONE: Colour = [206, 180, 138];
const TRIM: Colour = [222, 202, 162];
const FRONT: f32 = 35.;

pub(super) fn opera(s: &mut Site) {
    s.block(FLAGS, [40., 0., 9., 30.], 0., LOW);
    s.with_finish(Finish::Stone, |s| {
        Range {
            walls: Walls {
                wall: STONE,
                trim: TRIM,
                roof: SLATE,
                pane: PANE,
            },
            plan: [-6., 0., 58., 28.],
            foot: 0.,
            eaves: 14.,
            ridge: 25.,
            top: Top::Hip,
            rows: &[[1.6, 2.], [5.4, 2.4], [10., 1.8]],
            wide: 1.3,
            bay: 5.2,
            arched: false,
            dormers: true,
            chimneys: 0,
        }
        .build(s);
        s.block(STONE, [27.5, 0., 15., 24.4], 0., 17.6);
        front(s);
    });
}

fn front(s: &mut Site) {
    let out = Vec2::X;
    let at = |y: f32, z: f32| Vec3::new(FRONT, y, z);
    // Rough stone below, with three doors.
    for y in [0.7, 1.9, 3.1, 4.3] {
        s.block(TRIM, [FRONT - 7., 0., 14.3, 24.7], y, y + 0.8);
    }
    s.block(TRIM, [FRONT - 7., 0., 15.2, 25.4], 5.4, 6.);
    for z in [-9.6_f32, -4.8, 0., 4.8, 9.6] {
        let door = z.abs() < 5.;
        s.light(TRIM, at(LOW, z) + Vec3::X * 0.2, out, [3.1, 4.7], false);
        s.light(
            if door { OAK } else { PANE },
            at(LOW, z) + Vec3::X * 0.26,
            out,
            [2.4, 4.2],
            false,
        );
        s.light(TRIM, at(7., z), out, [2.9, 4.6], false);
        s.light(PANE, at(7.2, z) + Vec3::X * 0.06, out, [2.1, 4.], false);
        s.square_pane(TRIM, at(12.7, z), out, [2.5, 2.7]);
        s.square_pane(PANE, at(13., z) + Vec3::X * 0.06, out, [1.8, 2.1]);
    }
    // Four tall columns stand on a balcony, two at each side of the middle.
    s.block(TRIM, [FRONT + 1.5, 0., 3.2, 15.4], 5.3, 6.1);
    for z in [-7.2, -2.4, 2.4, 7.2] {
        s.block(TRIM, [FRONT + 1.8, z, 1.5, 1.5], 0., 5.4);
        let p = Vec2::new(FRONT + 1.6, z);
        s.post(
            TRIM,
            p,
            &[
                (0.8, 6.1),
                (0.62, 6.6),
                (0.54, 14.4),
                (0.8, 15.6),
                (0.8, 15.8),
            ],
            s.steps(12, 8, 6),
        );
    }
    if s.near() {
        for z in [-4.8, 0., 4.8] {
            s.block(TRIM, [FRONT + 2.9, z, 0.24, 3.4], 6.9, 7.1);
            for u in bays(3.4, 7) {
                s.block(TRIM, [FRONT + 2.9, z + u, 0.16, 0.16], 6.1, 7.);
            }
        }
    }
    s.block(TRIM, [FRONT + 1., 0., 3., 16.4], 15.8, 17.6);
    s.block(TRIM, [27.5, 0., 15.8, 25.2], 17., 17.8);
    // The rail on the roof: Minerva, Apollo and six Muses.
    s.block(TRIM, [FRONT - 0.2, 0., 0.5, 24.8], 18.8, 19.1);
    for u in bays(24., if s.near() { 26 } else { 0 }) {
        s.block(TRIM, [FRONT - 0.2, u, 0.24, 0.24], 17.8, 18.9);
    }
    for z in [-11.6, -8.4, -5.4, -2., 2., 5.4, 8.4, 11.6] {
        s.block(TRIM, [FRONT - 0.2, z, 0.9, 0.9], 17.8, 19.3);
        s.figure([232, 220, 190], Vec2::new(FRONT - 0.2, z), 19.3, 2.5);
    }
    s.taper(SLATE, [26.6, 0., 14., 23.4], 17.8, 25., [5., 12.]);
}
