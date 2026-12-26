//! Hōryū-ji's western precinct: a pagoda and a golden hall side by side in a square of covered
//! ways, older than any other wooden buildings. `+z` is the way in, from the south.
use super::tiered::Pagoda;
use super::*;

/// The middle of the court, from east to west.
const MID: f32 = -4.;
const PAGODA: Vec2 = Vec2::new(-18.5, 5.5);
const KONDO: Vec2 = Vec2::new(13.5, 5.);
/// The covered way's lines, on the west, the east and the south.
const WEST: f32 = MID - 41.5;
const EAST: f32 = MID + 41.5;
const SOUTH: f32 = 37.;
const NORTH: f32 = -22.;

pub(super) fn temple(s: &mut Site) {
    s.block(GRAVEL, [0., 0., 104., 136.], 0., LOW);
    five_storeys(s);
    kondo(s);
    middle_gate(s);
    let north = if s.phase == Some("first") {
        // A plain square, shut behind the two of them.
        way(s, [[WEST, NORTH], [EAST, NORTH]]);
        &[] as &[[[f32; 2]; 2]]
    } else {
        lecture_hall(s);
        // The ways now go round two towers to the hall behind.
        &[
            [[-37., NORTH], [-37., -45.]],
            [[-37., -45.], [-21., -45.]],
            [[WEST, NORTH], [-37., NORTH]],
            [[13., -45.], [31., -45.]],
            [[31., -45.], [31., NORTH]],
            [[31., NORTH], [EAST, NORTH]],
        ]
    };
    for &run in north {
        way(s, run);
    }
    way(s, [[WEST, SOUTH], [WEST, NORTH]]);
    way(s, [[EAST, NORTH], [EAST, SOUTH]]);
    way(s, [[EAST, SOUTH], [MID + 7., SOUTH]]);
    way(s, [[MID - 7., SOUTH], [WEST, SOUTH]]);
    for (i, p) in [
        [-2., -14.],
        [27., -8.],
        [-30., -12.],
        [22., 22.],
        [-32., 24.],
        [-8., -16.],
    ]
    .into_iter()
    .enumerate()
    {
        s.old_pine(p.into(), LOW - 0.2, 6. + 3. * spread(i * 3), i);
    }
    s.stone_lantern(Vec2::new(MID, 17.), LOW, 3.);
    s.cedars(Vec2::new(50., 66.), 90, [9., 13.], |p| {
        (p.y < -64.5 || p.x.abs() > 48.8 && p.y < 60.).then_some(LOW)
    });
}

/// A stretch of the covered way: slatted windows on the outside, open to the court.
fn way(s: &mut Site, [a, b]: [[f32; 2]; 2]) {
    let (a, b) = (Vec2::from(a), Vec2::from(b));
    let mid = 0.5 * (a + b);
    let size = (b - a).abs() + 4.6;
    s.block(GRANITE, [mid.x, mid.y, size.x, size.y], 0., LOW + 0.45);
    s.covered_way(TEMPLE, [a, b], 4.4, [LOW + 0.45, 3.1], true);
}

/// A stone base of two steps, `[l, w]` at the foot, with stairs on every side.
fn base(s: &mut Site, p: Vec2, [l, w]: [f32; 2]) -> f32 {
    let (a, b) = (LOW + 0.6, LOW + 1.5);
    s.block(GRANITE, [p.x, p.y, l, w], 0., a);
    s.block(GRANITE, [p.x, p.y, l - 2., w - 2.], 0., b);
    for v in [-1., 1.] {
        let z = p.y + v * 0.5 * w;
        let foot = Vec3::new(p.x, LOW, z + v * 0.8);
        s.climb(GRANITE, foot, Vec3::new(p.x, b, z - v), 3., 0.);
        let x = p.x + v * 0.5 * l;
        let foot = Vec3::new(x + v * 0.8, LOW, p.y);
        s.climb(GRANITE, foot, Vec3::new(x - v, b, p.y), 3., 0.);
    }
    b
}

/// The low lean-to round the ground floor that keeps the rain off.
fn lean_to(s: &mut Site, p: Vec2, [l, w]: [f32; 2], lo: f32) {
    let st = Style {
        roof: [138, 122, 98],
        laid: Finish::Timber,
        ..TEMPLE
    };
    s.shut_room(st, [p.x, p.y, l, w], [lo, lo + 2.6], 7);
    let cover = s.cover(st);
    s.placed(p, 0., |s| {
        let half = 0.5 * Vec2::new(l, w);
        let y = lo + 2.6;
        roof::skirt(&mut s.m, cover, half + 0.9, y, half - 1.6, y + 1.1);
        s.m.collide(Vec3::Y * (y + 0.4), Vec3::new(l + 1.4, 0.9, w + 1.4));
    });
}

/// The pagoda: thirty-two metres, with every storey a step smaller than the last. The top one is
/// half as wide as the bottom one.
fn five_storeys(s: &mut Site) {
    let lo = base(s, PAGODA, [13.6, 13.6]);
    lean_to(s, PAGODA, [9.4, 9.4], lo);
    let pagoda = Pagoda {
        st: TEMPLE,
        wide: &[6.4, 5.6, 4.8, 4., 3.2],
        step: 4.35,
        over: 3.9,
        mast: 9.4,
    };
    s.pagoda(pagoda, PAGODA, lo);
}

/// The golden hall: two roofs with one high room under them, where three bronze Buddhas sit.
fn kondo(s: &mut Site) {
    let lo = base(s, KONDO, [22.4, 19.4]);
    let [x, z] = KONDO.to_array();
    lean_to(s, KONDO, [17., 14.], lo);
    s.shut_room(TEMPLE, [x, z, 14., 10.8], [lo, lo + 4.6], 5);
    s.block(TEMPLE.post, [x, z, 17., 13.8], lo + 4.6, lo + 5.4);
    let cover = s.cover(TEMPLE);
    s.placed(KONDO, 0., |s| {
        let y = lo + 5.4;
        roof::skirt(
            &mut s.m,
            cover,
            Vec2::new(11., 9.4),
            y,
            Vec2::new(5.8, 4.3),
            y + 2.1,
        );
        s.m.collide(Vec3::Y * (y + 0.6), Vec3::new(20., 1.2, 17.));
    });
    let up = lo + 7.3;
    s.shut_room(TEMPLE, [x, z, 11., 8.], [up, up + 2.3], 4);
    if s.near() {
        for v in [-1., 1.] {
            for h in [0.5, 1.] {
                s.block(WOOD, [x, z + v * 4.7, 12.4, 0.14], up + h, up + h + 0.16);
                s.block(WOOD, [x + v * 6.2, z, 0.14, 9.4], up + h, up + h + 0.16);
            }
        }
        // Carved dragons climb the posts that hold the upper eaves.
        for (u, v) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
            let q = Vec2::new(x + u * 7.2, z + v * 5.7);
            let line = [(0.2, up - 0.6), (0.34, up + 1.), (0.2, up + 3.)];
            s.post(WOOD, q, &line, 6);
        }
    }
    s.block(TEMPLE.post, [x, z, 13.6, 10.6], up + 2.3, up + 3.);
    s.irimoya(TEMPLE, [x, z, 11., 8.], up + 3., [3.6, 4.6]);
}

/// The middle gate, with a row of posts down the middle where every other gate has a door.
fn middle_gate(s: &mut Site) {
    let lo = LOW + 0.9;
    s.block(GRANITE, [MID, SOUTH, 15., 11.6], 0., lo);
    for (from, to) in [(6.8, 5.6), (-6.8, -5.6)] {
        s.climb(
            GRANITE,
            Vec3::new(MID, LOW, SOUTH + from),
            Vec3::new(MID, lo, SOUTH + to),
            9.,
            0.,
        );
    }
    let at = [MID, SOUTH, 12., 8.4];
    s.posts(WOOD, at, [lo, lo + 4.4], [4, 3], 0.6);
    for u in [-3., 0., 3.] {
        for v in [-1.4, 1.4] {
            s.block(WOOD, [MID + u, SOUTH + v, 0.55, 0.55], lo, lo + 4.4);
        }
    }
    // A guardian in each of the end bays, one of them red and one of them black.
    for (u, c) in [(-4.5, [54, 48, 46]), (4.5, [158, 72, 52])] {
        s.standing(c, Vec2::new(MID + u, SOUTH + 2.6), Vec2::Y, lo, 3.6);
        s.block(LIME, [MID + u, SOUTH - 0.2, 3., 0.2], lo, lo + 4.);
    }
    s.block(WOOD, [MID, SOUTH, 14., 10.4], lo + 4.4, lo + 5.1);
    let cover = s.cover(TEMPLE);
    s.placed(Vec2::new(MID, SOUTH), 0., |s| {
        let y = lo + 5.1;
        roof::skirt(
            &mut s.m,
            cover,
            Vec2::new(9.4, 7.6),
            y,
            Vec2::new(5.4, 3.6),
            y + 1.8,
        );
        s.m.collide(Vec3::Y * (y + 0.6), Vec3::new(17., 1.2, 13.4));
    });
    let up = lo + 6.7;
    s.shut_room(TEMPLE, [MID, SOUTH, 10., 6.4], [up, up + 2.2], 4);
    s.block(WOOD, [MID, SOUTH, 12., 8.4], up + 2.2, up + 2.8);
    s.irimoya(TEMPLE, [MID, SOUTH, 10., 6.4], up + 2.8, [3.2, 4.2]);
}

/// The lecture hall of 990, and the two small towers for the sutras and the bell.
fn lecture_hall(s: &mut Site) {
    let lo = LOW + 0.9;
    let at = [MID, -51., 33., 16.4];
    s.block(GRANITE, [MID, -51., 37., 20.4], 0., lo);
    s.climb(
        GRANITE,
        Vec3::new(MID, LOW, -39.6),
        Vec3::new(MID, lo, -40.8),
        12.,
        0.,
    );
    s.shut_room(TEMPLE, at, [lo, lo + 5.], 9);
    s.block(WOOD, [MID, -51., 35.4, 18.8], lo + 5., lo + 5.7);
    s.irimoya(TEMPLE, at, lo + 5.7, [3., 6.4]);
    for x in [-36.5, 31.] {
        let at = [x, -34., 5.6, 8.];
        s.block(GRANITE, [x, -34., 8., 10.4], 0., LOW + 0.7);
        s.shut_room(TEMPLE, at, [LOW + 0.7, LOW + 4.4], 2);
        s.block(WOOD, [x, -34., 7.6, 10.], LOW + 4.4, LOW + 4.8);
        s.shut_room(TEMPLE, [x, -34., 5., 7.4], [LOW + 4.8, LOW + 7.], 2);
        s.irimoya(TEMPLE, [x, -34., 5., 7.4], LOW + 7., [1.8, 3.6]);
    }
}
