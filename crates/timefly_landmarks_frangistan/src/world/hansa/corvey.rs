//! Corvey on the Weser: a church front of 885 like a castle, the only one of the emperor Charles's time
//! that still stands, and the long white abbey that was built against it nine hundred years later. `+x`
//! is the altar; the abbey lies on the north, `-z`.
use super::*;

const STONE: Colour = [180, 130, 104];
const PALE: Colour = [222, 208, 178];
/// The church's axis and the west front.
const AXIS: f32 = 56.;
const WEST: f32 = -40.;

pub(super) fn abbey(s: &mut Site) {
    let new = s.phase == Some("now");
    s.placed(Vec2::new(0., AXIS), 0., |s| {
        s.with_finish(Finish::Stone, |s| {
            front(s);
            if new {
                late_church(s);
            } else {
                old_church(s);
            }
        });
    });
    if new {
        palace(s);
    } else {
        old_yard(s);
    }
}

fn front(s: &mut Site) {
    let x = WEST + 6.5;
    let three = s.phase == Some("three");
    s.block(STONE, [x, 0., 13., 18.], 0., if three { 21. } else { 24. });
    s.block(
        STONE,
        [WEST - 0.8, 0., 2., 7.4],
        0.,
        if three { 26. } else { 24. },
    );
    let out = Vec2::NEG_X;
    let face = WEST - 1.8;
    for z in [-2.3, 0., 2.3] {
        s.light(DARK, Vec3::new(face, LOW, z), out, [1.7, 4.4], false);
        s.light(PANE, Vec3::new(face, 9.4, z), out, [1.1, 2.6], false);
        s.light(PANE, Vec3::new(face, 14.4, z), out, [1.2, 3.], false);
    }
    // The stone with the Latin words: "Guard this city, Lord, and let your angels keep its walls."
    s.square_pane([206, 160, 128], Vec3::new(face, 7., 0.), out, [1.7, 1.2]);
    for side in [-1., 1.] {
        let p = Vec2::new(WEST + 3., side * 6.4);
        if three {
            tower(s, [STONE, SLATE], p, 2.9, [25., 31.]);
            s.louvres(p, 2.9, [2., 0.8, 21.6, 2.], false);
        } else {
            twin(s, p);
        }
        for y in [4., 10., 16.] {
            let at = Vec3::new(WEST, y, side * 6.4);
            s.light(DARK, at, out, [0.7, 1.7], false);
            let at = Vec3::new(x + 1., y, side * 9.);
            s.light(PANE, at, Vec2::new(0., side), [1.2, 2.6], false);
        }
    }
    if three {
        // A broad square tower stood in the middle, higher than both.
        s.block(STONE, [x + 1., 0., 10.4, 10.4], 20., 31.);
        s.louvres(Vec2::new(x + 1., 0.), 5.2, [3., 1.1, 26., 2.8], false);
        s.taper(SLATE, [x + 1., 0., 11.2, 11.2], 31., 40., [0.1, 0.1]);
        s.ridged(SLATE, [x + 0.6, 0., 12.4, 18.6], 21., 5.);
    } else {
        // Two rows of small arches join the towers now.
        s.block(STONE, [WEST + 2.6, 0., 5.4, 7.4], 24., 32.);
        for (y, n) in [(24.4, 5), (28.2, 5)] {
            for z in bays(7., n) {
                let at = Vec3::new(WEST - 0.1, y, z);
                s.light(PLASTER, at, out, [1.2, 2.8], false);
                s.light(DARK, at - Vec3::X * 0.06, out, [0.86, 2.5], false);
            }
        }
        s.placed(Vec2::new(WEST + 2.6, 0.), 0.5 * PI, |s| {
            s.ridged(SLATE, [0., 0., 7.4, 5.8], 32., 3.6);
        });
    }
}

fn twin(s: &mut Site, p: Vec2) {
    let half = 2.9;
    s.block(STONE, [p.x, p.y, 2. * half, 2. * half], 0., 38.);
    for y in [24.4, 28.2, 32.6] {
        s.louvres(p, half, [2., 1.1, y, 2.7], false);
        s.block(
            PALE,
            [p.x, p.y, 2. * half + 0.4, 2. * half + 0.4],
            y - 0.5,
            y - 0.2,
        );
    }
    // A gable on each side, and a point of slate that starts between them.
    for out in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
        let foot = point(p + out * half, 38.);
        let across = point(out.perp() * half, 0.);
        let tip = foot + Vec3::Y * 4.4;
        face(
            s.m.part(STONE),
            &[foot - across, foot + across, tip],
            point(out, 0.),
        );
        s.light(DARK, foot + Vec3::Y * 0.6, out, [0.8, 1.8], false);
    }
    s.taper(
        SLATE,
        [p.x, p.y, 2. * half, 2. * half],
        38.,
        56.,
        [0.1, 0.1],
    );
    cross(s, p, 56., 1.8);
}

/// The church of the ninth century: a nave with aisles and a small round end.
fn old_church(s: &mut Site) {
    let (a, b) = (WEST + 13., 26.);
    let (mid, long) = (0.5 * (a + b), b - a);
    s.block(PLASTER, [mid, 0., long, 20.], 0., 6.6);
    s.block(PLASTER, [mid, 0., long, 10.], 6.6, 14.);
    s.ridged(TILES, [mid, 0., long + 0.6, 11.], 14., 5.4);
    for side in [-1., 1.] {
        s.taper(TILES, [mid, side * 7.6, long, 5.6], 6.6, 9.4, [long, 0.2]);
        for x in bays(long, 8) {
            let out = Vec2::new(0., side);
            s.light(
                PANE,
                Vec3::new(mid + x, 10.2, side * 5.),
                out,
                [1., 2.2],
                false,
            );
            s.light(
                PANE,
                Vec3::new(mid + x, 2.6, side * 10.),
                out,
                [1., 2.],
                false,
            );
        }
    }
    s.block(PLASTER, [b + 3., 0., 6., 8.4], 0., 11.);
    s.ridged(TILES, [b + 3., 0., 6.6, 9.2], 11., 4.4);
    let p = Vec2::new(b + 6., 0.);
    s.post(PLASTER, p, &[(4.2, 0.), (4.2, 9.)], s.steps(16, 10, 6));
    s.post(TILES, p, &[(4.6, 9.), (0., 12.4)], s.steps(16, 10, 6));
}

/// The church of 1671: one wide room with tall pointed windows, long after everyone else had stopped.
fn late_church(s: &mut Site) {
    let (a, b) = (WEST + 13., 26.);
    let (mid, long) = (0.5 * (a + b), b - a);
    s.block(PALE, [mid, 0., long, 18.], 0., 16.);
    s.ridged(SLATE, [mid, 0., long + 0.6, 19.], 16., 12.);
    for x in bays(long, 7) {
        for side in [-1., 1.] {
            let out = Vec2::new(0., side);
            s.light(
                PANE,
                Vec3::new(mid + x, 4., side * 9.),
                out,
                [2.4, 9.6],
                true,
            );
            if s.near() {
                let q = mid + x + 0.5 * long / 7.;
                s.block(STONE, [q, side * 9.7, 1., 1.5], 0., 12.6);
            }
        }
    }
    s.block(PALE, [b + 5., 0., 10., 9.], 0., 15.);
    s.ridged(SLATE, [b + 5., 0., 10.4, 9.8], 15., 7.);
    s.post(PALE, Vec2::new(b + 11., 0.), &[(4.6, 0.), (4.6, 15.)], 8);
    s.steep(SLATE, Vec2::new(b + 11., 0.), [5., 15., 22.], 8);
    s.light(PANE, Vec3::new(b + 15.3, 4., 0.), Vec2::X, [2., 9.], true);
    let p = Vec2::new(18., 0.);
    s.post(SLATE, p, &[(1.6, 27.), (1.6, 31.)], 8);
    s.steep(SLATE, p, [1.9, 31., 42.], 8);
}

/// The abbey of 1699 to 1721: two courts in a row, long plain ranges, and corner towers with bell caps.
fn palace(s: &mut Site) {
    let walls = Walls {
        wall: PLASTER,
        trim: STONE,
        roof: STONE_TILES,
        pane: PANE,
    };
    let range = |s: &mut Site, plan: [f32; 4]| {
        Range {
            walls,
            plan,
            foot: 0.,
            eaves: 11.4,
            ridge: 20.,
            top: Top::Hip,
            rows: &[[1.8, 2.6], [6.8, 2.8]],
            wide: 1.3,
            bay: 4.2,
            arched: false,
            dormers: true,
            chimneys: 3,
        }
        .build(s);
    };
    for x in [-34.5, 27.5] {
        range(s, [x, -10., 17., 112.]);
    }
    for z in [-58., -9., 38.] {
        range(s, [-3.5, z, 46., 16.]);
    }
    for z in [-33., 15.] {
        s.block(TURF, [-3.5, z, 44., 30.], 0., LOW);
        tree(s, Vec2::new(-3.5, z), 9., 0);
    }
    for x in [-44., 37.] {
        let z = -66.;
        let p = Vec2::new(x, z);
        s.block(PLASTER, [x, z, 8.4, 8.4], 0., 14.);
        s.windows(
            [PANE, STONE],
            [x, z, 8.4, 8.4],
            &[(1.8, 4.6, Head::Flat), (6.8, 9.6, Head::Flat)],
            [3.4, 1.2],
        );
        s.post(
            SLATE,
            p,
            &[
                (6.2, 14.),
                (5., 17.),
                (2.6, 19.4),
                (2.2, 22.),
                (2.6, 22.6),
                (0., 27.),
            ],
            8,
        );
    }
    // The gate on the west, with stone Charles and Louis at its sides.
    let at = Vec3::new(-43., LOW, -16.);
    s.light(STONE, at, Vec2::NEG_X, [5.4, 8.], false);
    s.light(DARK, at - Vec3::X * 0.06, Vec2::NEG_X, [3.6, 5.8], false);
}

const STONE_TILES: Colour = [150, 98, 78];

/// Houses and a cloister of the early abbey, of which only the plan is known.
fn old_yard(s: &mut Site) {
    let walls = Walls {
        wall: PLASTER,
        trim: STONE,
        roof: TILES,
        pane: PANE,
    };
    for plan in [
        [-26., 26., 9., 40.],
        [16., 26., 9., 40.],
        [-5., 9., 34., 8.],
        [-4., -26., 26., 9.],
        [-34., -34., 9., 24.],
        [26., -40., 9., 20.],
    ] {
        house(s, walls, plan, [7., 12.6]);
    }
    s.block(TURF, [-5., 29., 32., 32.], 0., LOW);
    for i in 0..9 {
        let p = Vec2::new(-20. + 11. * (i % 4) as f32, -48. - 7. * (i / 4) as f32);
        tree(s, p, 5. + (i % 3) as f32, i);
    }
}
