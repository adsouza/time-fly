//! 299 Queen Street West (Burke, Horwood and White, 1913): the Methodists' offices and presses,
//! then from 1987 Citytv and MuchMusic, whose news truck has burst out of its east wall since
//! 1993.
//!
//! `+x` runs up Queen Street (east by north) and `+z` south to Richmond Street. The outline is
//! OpenStreetMap's: a wing on each street, five floors on Queen and John and three on Richmond,
//! round a yard that is open to the east. The bays are counted from photographs, and the heights
//! are measured on them.
mod front;
#[cfg(test)]
mod tests;
mod truck;

use super::super::letters::Lettering;
use super::fronts::Front;
use super::*;
use front::*;

/// Glazed terracotta, its shaded tracery, and the dark caps of its piers.
const TERRACOTTA: Colour = [226, 212, 180];
const TRACERY: Colour = [190, 172, 138];
const CAP: Colour = [86, 66, 58];
/// The brick of the walls that no street sees, before and after they were painted.
const COMMON_BRICK: Colour = [156, 122, 96];
const PAINTED_BRICK: Colour = [92, 87, 91];
/// Window frames: red on the second floor, grey over it.
const RED_FRAME: Colour = [142, 44, 42];
const GREY_FRAME: Colour = [104, 112, 118];
const WHITE: Colour = [232, 234, 232];
const BLACK: Colour = [30, 30, 32];
const YARD: Colour = [124, 122, 118];

/// The wings: Queen Street's, John Street's and Richmond Street's, as `[x0, x1, z0, z1]`.
const QUEEN: [f32; 4] = [-27.9, 11.6, -32.8, -11.8];
const JOHN: [f32; 4] = [-27.9, -8.2, -32.8, 32.8];
const RICHMOND: [f32; 4] = [-8.2, 27.9, 4.5, 32.8];
/// Their roofs, and the string course over the second floor.
const ROOF: f32 = 20.2;
const LOW_ROOF: f32 = 11.;
const STRING: f32 = 10.2;

pub(super) fn draw(s: &mut Site) {
    let (studio, truck) = match s.phase {
        Some("studio") => (true, false),
        Some("truck") => (true, true),
        _ => (false, false),
    };
    let brick = if truck { PAINTED_BRICK } else { COMMON_BRICK };
    masses(s, brick);
    streets(s, studio);
    if s.near() {
        yard_windows(s);
        roofs(s, studio);
    }
    if studio {
        yard(s);
    }
    east_wall(s, brick);
    if truck {
        truck::burst(s);
    }
    // Terracotta is cast smooth, so it stays matte.
    s.m.finish_matte(|c| match c {
        COMMON_BRICK | PAINTED_BRICK => Finish::Brick,
        _ => Finish::Matte,
    });
}

/// `[x0, x1, z0, z1]` as a site's middle and size.
fn plan([x0, x1, z0, z1]: [f32; 4]) -> [f32; 4] {
    [(x0 + x1) / 2., (z0 + z1) / 2., x1 - x0, z1 - z0]
}

fn masses(s: &mut Site, brick: Colour) {
    for (wing, top) in [(QUEEN, ROOF), (JOHN, ROOF), (RICHMOND, LOW_ROOF)] {
        s.block(brick, plan(wing), 0., top);
        s.roofing(plan(wing), top);
    }
    // The low walls round the roofs, where no street sees them.
    for (a, b, top) in [
        ([11.3, -32.6], [11.3, -11.9], ROOF),
        ([11.5, -12.1], [-8.2, -12.1], ROOF),
        ([-8.5, -11.9], [-8.5, 32.6], ROOF),
        ([-8., 4.8], [27.8, 4.8], LOW_ROOF),
        ([27.6, 4.8], [27.6, 32.6], LOW_ROOF),
    ] {
        s.walling(brick, [a.into(), b.into()], 0.6, [top - 0.2, top + 0.8]);
    }
}

/// The fronts on the three streets, each from its left end as it is seen from the street.
fn streets(s: &mut Site, studio: bool) {
    let [w, e, n, south] = JOHN;
    let queen = Front::new([QUEEN[1], n], [w, n]);
    let john = Front::new([w, n], [w, south]);
    let richmond = Front::new([w, south], [e, south]);
    let low = Front::new([RICHMOND[0], south], [RICHMOND[1], south]);
    tall_front(s, &queen, 7, |bay| match bay {
        0 | 3 => Ground::Door,
        5 if studio => Ground::Shop(Some("MUCH")),
        _ if studio => Ground::Shop(None),
        _ => Ground::Office,
    });
    tall_front(s, &john, 12, |bay| match bay {
        1 if studio => Ground::Shop(Some("MUCH")),
        0..4 if studio => Ground::Shop(None),
        _ => Ground::Office,
    });
    tall_front(s, &richmond, 5, |_| Ground::Office);
    low_front(s, &low, 7);
}

/// Plain windows on the sides that look into the yard.
fn yard_windows(s: &mut Site) {
    let sides = [
        (Front::new([-8.2, -11.8], [11.6, -11.8]), 5, 5),
        (Front::new([-8.2, 4.5], [-8.2, -11.8]), 4, 5),
        (Front::new([27.9, 4.5], [-8.2, 4.5]), 9, 3),
    ];
    for (wall, bays, floors) in sides {
        let bay = wall.long / bays as f32;
        for i in 0..bays {
            let mid = bay * (i as f32 + 0.5);
            for floor in 0..floors {
                let lo = 1.7 + 3.7 * floor as f32;
                let across = [mid - 1.1, mid + 1.1];
                wall.quad(s, GREY_FRAME, across, [lo - 0.12, lo + 1.92], 0.05);
                for half in [[mid - 1., mid - 0.06], [mid + 0.06, mid + 1.]] {
                    s.skin(GLASS, |s, c| wall.quad(s, c, half, [lo, lo + 1.8], 0.08));
                }
            }
        }
    }
}

/// The lift house, and for the studios their dishes and mast.
fn roofs(s: &mut Site, studio: bool) {
    s.block(COMMON_BRICK, [-15., -20., 8., 6.], ROOF, 22.4);
    if !studio {
        return;
    }
    for ([x, z], r) in [([-3., -27.], 1.5), ([4., -25.], 1.25), ([-19., 14.], 1.5)] {
        dish(s, Vec3::new(x, ROOF + 0.1, z), r);
    }
}

/// A satellite dish on its post, looking up to the south.
fn dish(s: &mut Site, foot: Vec3, r: f32) {
    let look = Vec3::new(0.35, 0.75, 0.75).normalize();
    let hub = foot + Vec3::Y * (r * 0.55);
    s.beam(GREY_FRAME, foot, hub, 0.12);
    let side = look.cross(Vec3::X).normalize();
    let up = side.cross(look);
    let n = s.steps(16, 8, 6);
    let at = |t: f32, k: f32| {
        let spoke = side * (TAU * t).cos() + up * (TAU * t).sin();
        hub + spoke * (r * k) + look * (0.3 * r * k * k)
    };
    // Both its faces show.
    s.m.round_part(WHITE).sheet(2, n, at);
    s.m.round_part(WHITE)
        .sheet(2, n, |t, k| at(-t, k) - look * 0.02);
    s.rod(GREY_FRAME, hub, hub + look * (0.75 * r), 0.03);
}

/// The yard where the shows were filmed, behind a black railing.
fn yard(s: &mut Site) {
    let [x0, x1, z0, z1] = [12.1, 27.8, -32.6, 4.4];
    s.block(YARD, plan([x0, x1, z0, z1]), 0., 0.55);
    s.block(YARD, plan([-8.1, x0, -11.6, z1]), 0., 0.55);
    if !s.near() {
        return;
    }
    let corners = [[x0 + 0.4, z0 + 0.2], [x1 - 0.2, z0 + 0.2], [x1 - 0.2, z1]].map(Vec2::from);
    for side in corners.windows(2) {
        let long = side[0].distance(side[1]);
        for y in [0.75, 1.95] {
            s.rod(BLACK, point(side[0], y), point(side[1], y), 0.03);
        }
        let posts = s.steps((long / 0.5) as usize, (long / 2.) as usize, 1);
        for i in 0..=posts {
            let at = side[0].lerp(side[1], i as f32 / posts as f32);
            s.rod(BLACK, point(at, 0.5), point(at, 2.05), 0.02);
        }
    }
}

/// The wall over the yard: brick between brick piers, with the terracotta of Queen Street turned
/// round its corner.
fn east_wall(s: &mut Site, brick: Colour) {
    let wall = Front::new([11.6, -11.8], [11.6, -32.8]);
    let corner = [wall.long - 1.5, wall.long + 0.45];
    wall.block(s, TERRACOTTA, corner, [0., 0.45], [0., 22.1]);
    if !s.near() {
        return;
    }
    wall.block(
        s,
        CAP,
        [corner[0] - 0.1, corner[1]],
        [-0.7, 0.5],
        [22.1, 22.5],
    );
    for at in [0.7, 10.2] {
        wall.block(s, brick, [at - 0.7, at + 0.7], [0., 0.22], [0., 20.9]);
    }
    if brick != PAINTED_BRICK {
        return;
    }
    // The offices' balcony, cut into the top floor.
    for run in [[1.9, 9.4], [11., 18.3]] {
        wall.quad(s, WHITE, run, [16., 18.9], 0.06);
        let pane = [run[0] + 0.7, run[1] - 0.3];
        s.skin(GLASS, |s, c| wall.quad(s, c, pane, [16.2, 18.4], 0.09));
    }
    wall.block(s, BLACK, [1.3, 18.8], [0.2, 1.3], [15.5, 15.9]);
    wall.block(s, GREY_FRAME, [1.3, 18.8], [1.22, 1.28], [16.85, 16.92]);
}
