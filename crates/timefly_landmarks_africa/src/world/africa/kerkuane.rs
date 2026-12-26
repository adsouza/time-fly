//! A quarter of Kerkuane, the Punic town by the sea that nobody built over. `+x` runs north and
//! `+z` east, to the shore.
use super::*;

const RED: Colour = [176, 96, 74];
const SAND: Colour = [206, 188, 148];
const WALL: Colour = [198, 176, 134];
/// The blocks: houses back to back, with a street round each block.
const HOUSE: [f32; 2] = [12., 13.];
const STREET: f32 = 4.;

pub(super) fn town(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        s.block(SAND, [0., 4., 92., 60.], 0., 0.62);
        rampart(s);
    });
    // Three blocks from north to south, each two houses deep and two long; one house gives way to
    // a small temple and its yard.
    for i in 0..3 {
        for k in 0..2 {
            let mid = Vec2::new(
                (i as f32 - 1.) * (2. * HOUSE[0] + STREET + 1.6),
                -8.5 + k as f32 * (2. * HOUSE[1] + STREET),
            );
            for (u, v) in [(-0.5, -0.5), (0.5, -0.5), (-0.5, 0.5), (0.5, 0.5)] {
                let p = mid + Vec2::new(u, v) * Vec2::from(HOUSE);
                let n = i * 8 + k * 4 + usize::from(u > 0.) + 2 * usize::from(v > 0.);
                if n == 10 {
                    shrine(s, p);
                } else {
                    // Each front door opens on the street at its end of the block.
                    s.placed(p, if u > 0. { 0. } else { PI }, |s| house(s, n));
                }
            }
        }
    }
}

/// A house round its yard. The street is at `+x`: a passage leads in, with the bath beside it.
fn house(s: &mut Site, n: usize) {
    let [l, w] = [HOUSE[0] - 0.1, HOUSE[1] - 0.1];
    let lo = 0.62;
    let floor = lo + 0.08;
    let town = s.phase == Some("town");
    let c = if town {
        [PLASTER, MUD, WALL][n % 3]
    } else {
        WALL
    };
    let yard = [-0.6, 0.6, 4.4, 4.6];
    let bath = [0.5 * l - 2.4, -0.5 * w + 2., 2.6, 2.2];
    if town {
        let h = 3.4 + 0.5 * spread(n);
        let hi = lo + h;
        // Rooms on four sides of the yard, and an upper room over some.
        let back = 0.5 * l + yard[0] - 0.5 * yard[2];
        s.block(c, [-0.5 * l + 0.5 * back, 0., back, w], lo, hi);
        for side in [-1., 1.] {
            let edge = yard[1] + side * 0.5 * yard[3];
            let deep = 0.5 * w - side * edge;
            s.block(
                c,
                [yard[0], edge + side * 0.5 * deep, yard[2], deep],
                lo,
                hi,
            );
        }
        let front = yard[0] + 0.5 * yard[2];
        let deep = 0.5 * l - front;
        for (a, b) in [(-0.5 * w, 0.), (1.3, 0.5 * w)] {
            s.block(c, [front + 0.5 * deep, 0.5 * (a + b), deep, b - a], lo, hi);
        }
        s.block(c, [front + 0.5 * deep, 0.65, deep, 1.3], lo + 2.3, hi);
        if n % 3 != 1 {
            let at = [-0.5 * l + 0.5 * back, -0.2 * w, back, 0.6 * w];
            s.block(c, at, hi, hi + 2.8);
            s.block(
                DARK,
                [at[0] + 0.5 * back + 0.02, at[1], 0.06, 0.8],
                hi + 0.7,
                hi + 1.9,
            );
        }
        if s.near() {
            for side in [-1., 1.] {
                let z = side * 0.5 * (w - 0.35);
                s.block(c, [0., z, l, 0.35], hi, hi + 0.5);
            }
            s.block(RED, [0.5 * l + 0.02, 3.9, 0.06, w * 0.3], lo, lo + 1.1);
            s.block(DARK, [0.5 * l + 0.02, -3., 0.06, 0.6], lo + 2., lo + 2.5);
        }
    } else {
        // Cut stones on end with rubble between, knee to chest high.
        let mean = if s.phase == Some("ruin") { 1.5 } else { 0.8 };
        s.block(PATCH, [0., 0., l - 0.8, w - 0.8], lo, floor);
        s.rooms_left(c, [0., 0., l, w], [1, 1], 0.45, [lo, mean]);
        let [x, z, a, b] = yard;
        s.rooms_left(c, [x, z, a, b], [1, 1], 0.4, [lo, mean]);
        if s.near() {
            for (u, v, turned) in [(4., 3., false), (-4., -2.6, true), (3.4, -1.4, true)] {
                let at = if turned {
                    [u, v, 0.4, 4.]
                } else {
                    [u, v, 4., 0.4]
                };
                s.broken(c, at, lo, 0.9 * mean);
            }
        }
        // Many baths came through whole: a seat to sit in, lined with red cement.
        let [x, z, a, b] = bath;
        s.room(RED, [x, z, a, b], 0.25, [lo, lo + 0.95], [NONE; 4]);
        s.block(RED, [x - 0.7, z, 0.9, b - 0.5], lo, lo + 0.5);
        s.block(RED, [x, z, a - 0.5, b - 0.5], lo, lo + 0.14);
    }
    // The well in the yard.
    s.ring(
        WALL,
        Vec2::new(yard[0] + 1.2, yard[1] + 1.2),
        [0.4, 0.65],
        lo,
        lo + 0.7,
    );
}

/// A small temple: an open yard, an altar and a porch of two columns.
fn shrine(s: &mut Site, p: Vec2) {
    let lo = 0.62;
    let [l, w] = HOUSE;
    let town = s.phase == Some("town");
    let c = if town { PLASTER } else { WALL };
    let wall = if town { 3. } else { 0.7 };
    let door = if town { [2., 2.4] } else { [2., 0.7] };
    let at = [p.x, p.y, l - 0.2, w - 0.2];
    s.room(c, at, 0.5, [lo, lo + wall], [door, NONE, NONE, NONE]);
    s.block(WALL, [p.x - 1., p.y, 1.4, 1.4], lo, lo + 1.);
    for side in [-1., 1.] {
        let q = p + Vec2::new(2., side * 1.8);
        if town {
            s.smooth_column(PLASTER, q, lo, [0.28, 3.4]);
        } else {
            s.stump(WALL, q, lo, [0.28, 3.4], 0.3);
        }
    }
    if town {
        s.block(c, [p.x + 3.7, p.y, 4., 6.], lo + 3.4, lo + 4.2);
        s.room(
            c,
            [p.x + 4., p.y, 3.2, 5.6],
            0.4,
            [lo, lo + 3.4],
            [[1.6, 2.6], NONE, NONE, NONE],
        );
    }
}

/// Two walls guarded the landward side, with a gate set askew between them.
fn rampart(s: &mut Site) {
    let town = s.phase == Some("town");
    let h = if town { 6.5 } else { 1.7 };
    let mut run = |x: f32, z: f32, l: f32, h: f32| {
        let at = [x, z, l, 1.9];
        if town {
            s.block(WALL, at, 0., h);
            s.teeth(WALL, at, h, 1.6);
        } else {
            s.broken(WALL, at, 0., h);
        }
    };
    run(-24., -29.5, 44., h);
    run(25., -29.5, 42., h);
    run(-20., -36., 52., 0.8 * h);
    run(30., -36., 32., 0.8 * h);
    for x in [-1.8, 5.8] {
        let top = if town { h + 2.5 } else { 2.4 };
        s.block(WALL, [x, -30.5, 4.2, 5.2], 0., top);
        if town {
            s.teeth(WALL, [x, -30.5, 4.2, 5.2], top, 1.6);
        }
    }
}
