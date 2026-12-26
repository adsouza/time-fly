//! Jongmyo's main hall: a room for every king's ghost in one long line, which had to be built
//! longer each time the kings ran out of rooms. `+z` is the way in, from the south-south-west.
use super::*;

const LOOK: Look = Look {
    post: [134, 62, 48],
    wall: [150, 96, 72],
    tile: TILE,
};
/// How wide one room is.
const ROOM: f32 = 3.72;
/// The hall's place along `z`.
const BACK: f32 = -27.;

pub(super) fn shrine(s: &mut Site) {
    s.block(TURFED, [0., 0., 128., 92.], 0., LOW);
    s.block(SAND, [0., 2., 110., 74.], 0., LOW + 0.1);
    // The stone stage in front of it is as big as a football field, and as bare.
    s.block(GRANITE, [0., -7., 102., 56.], 0., LOW + 1.1);
    s.block(GRANITE, [0., BACK, 104., 17.], 0., LOW + 2.);
    for x in [-22., 0., 22.] {
        s.climb(
            GRANITE,
            Vec3::new(x, LOW, 24.),
            Vec3::new(x, LOW + 1.1, 21.),
            4.,
            0.,
        );
        s.climb(
            GRANITE,
            Vec3::new(x, LOW + 1.1, -15.6),
            Vec3::new(x, LOW + 2., -18.4),
            3.,
            0.,
        );
    }
    s.block([150, 146, 138], [0., 2., 2.4, 42.], LOW, LOW + 1.22);
    if s.phase == Some("burnt") {
        s.charred([0., BACK, 7. * ROOM, 10.], LOW + 2.);
    } else {
        let rooms = match s.phase {
            Some("seven") => 7,
            Some("eleven") => 11,
            Some("fifteen") => 15,
            _ => 19,
        };
        long_hall(s, rooms);
    }
    s.walled_yard([0., 2., 112., 76.], 3.2, 12.);
    s.hall(LOOK, [0., 40., 11., 5.], LOW + 0.3, 3, [3.6, 3.]);
    for i in 0..s.steps(70, 45, 20) {
        let p =
            Vec2::new(spread(i * 17 + 5) - 0.5, spread(i * 29 + 11) - 0.5) * Vec2::new(122., 86.);
        if p.x.abs() > 58.5 || p.y < -38.5 {
            s.tree(p, LOW - 0.1, 7. + 4. * spread(i));
        }
    }
}

fn long_hall(s: &mut Site, rooms: usize) {
    let lo = LOW + 2.;
    let l = ROOM * rooms as f32;
    let (deep, tall) = (11.6, 4.6);
    s.block(LOOK.wall, [0., BACK - 5.6, l, 0.6], lo - 0.1, lo + tall);
    // The rooms stay shut behind a row of doors; the porch before them is in the dark.
    s.block(SHADE, [0., BACK - 2., l, 6.6], lo - 0.1, lo + tall);
    for i in 0..=rooms {
        let x = ROOM * i as f32 - 0.5 * l;
        let n = s.steps(10, 7, 5);
        s.post(
            LOOK.post,
            Vec2::new(x, BACK + 5.),
            &[(0.34, lo - 0.1), (0.3, lo + tall)],
            n,
        );
        if i < rooms {
            let door = [x + 0.5 * ROOM, BACK + 1.36, 2.4, 0.12];
            s.block(LOOK.post, door, lo, lo + 3.);
        }
    }
    let eaves = lo + tall;
    s.block(
        LOOK.post,
        [0., BACK, l + 0.6, deep],
        eaves - 0.3,
        eaves + 0.4,
    );
    roof(s, [0., l + 3.2, deep + 4.], eaves + 0.3, 5.6);
    for side in [-1., 1.] {
        // Side rooms under a lower roof, and wings that come forward.
        let x = side * (0.5 * l + 4.6);
        s.block(LOOK.wall, [x, BACK - 1., 8., 8.4], lo - 0.1, lo + 3.6);
        roof(s, [x, 9., deep + 1.], lo + 3.6, 4.);
        let x = side * (0.5 * l + 6.4);
        for z in [-20., -15.5, -11.] {
            for u in [-2., 2.] {
                s.block(LOOK.post, [x + u, z, 0.44, 0.44], LOW + 1., lo + 3.4);
            }
        }
        s.placed(Vec2::new(x, -15.4), 0.5 * PI, |s| {
            s.with_finish(Finish::RoofTile, |s| {
                s.gable(TILE, [0., 0., 12.4, 7.], lo + 3.4, 2.4);
            });
        });
    }
}

/// A plain long gable `[x, length, depth]` with a white ridge.
fn roof(s: &mut Site, [x, l, w]: [f32; 3], y: f32, rise: f32) {
    s.with_finish(Finish::RoofTile, |s| {
        s.gable(TILE, [x, BACK, l, w], y, rise)
    });
    s.block(
        LIME,
        [x, BACK, l + 0.2, 0.7],
        y + rise - 0.3,
        y + rise + 0.4,
    );
}
