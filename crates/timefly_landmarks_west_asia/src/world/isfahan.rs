//! Isfahan's great square (Naqsh-e Jahan), laid out from 1598, and the Sheikh Lotfollah Mosque on
//! its east side. The Shah Mosque at its south end is [`super::shah_mosque`].
//!
//! In the square's frame `+x` runs up its length to the bazaar gate in the north and `+z` is
//! east. The fronts of its four ranges, the palace, the gate, the goals and today's pool stand
//! where they are mapped; heights are the builder's.
use super::*;
use timefly_landmarks_kit::world::masonry::pishtak;

fn beside<'a>(s: &Site<'a>) -> Site<'a> {
    Site::new(s.lod, None, false)
}

const BRICK_PALE: Colour = [205, 170, 122];
const PLASTER: Colour = [232, 222, 200];
const SAND: Colour = [206, 184, 146];
const TURQUOISE: Colour = [52, 158, 176];
const LAPIS: Colour = [34, 72, 146];
const CREAM: Colour = [218, 190, 146];
const TIMBER: Colour = [120, 82, 52];
const LEAF: Colour = [84, 122, 62];

/// The open ground: its south, north, west and east edges (`x`, `x`, `z`, `z`).
const OPEN: [f32; 4] = [-262.5, 248.5, -78., 85.];
/// The mid line up the square's length.
const AXIS: f32 = 3.5;
/// How deep the south, north, west and east ranges of shops are.
const DEEP: [f32; 4] = [13., 15., 13., 12.];
/// The height of the first shops, and of the two storeys that replaced them.
const LOW: f32 = 5.2;
const HIGH: f32 = 10.4;
/// The doorways through the ranges: the Shah Mosque's gate, the bazaar's (`z`), the palace's and
/// the Sheikh Lotfollah Mosque's (`x`).
const GAPS: [[f32; 2]; 4] = [[-17., 18.], [-4., 17.], [-82.5, -52.5], [-78., -58.]];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "naqsh-e-jahan" => square(s),
        "sheikh-lotfollah" => sheikh_lotfollah(s),
        _ => return None,
    }
    Some(())
}

/// A side of the square: its front's ends, the way out over the open ground, and its depth.
struct Side {
    from: Vec2,
    to: Vec2,
    out: Vec2,
    deep: f32,
}

fn sides() -> [Side; 4] {
    let [south, north, west, east] = OPEN;
    let v = Vec2::new;
    // The long ranges run on behind the ends of the short ones.
    let (lo, hi) = (south - DEEP[0], north + DEEP[1]);
    [
        (v(south, west), v(south, east), Vec2::X, DEEP[0]),
        (v(north, west), v(north, east), Vec2::NEG_X, DEEP[1]),
        (v(lo, west), v(hi, west), Vec2::Y, DEEP[2]),
        (v(lo, east), v(hi, east), Vec2::NEG_Y, DEEP[3]),
    ]
    .map(|(from, to, out, deep)| Side {
        from,
        to,
        out,
        deep,
    })
}

/// The square: open sand for markets, parades and polo between the ranges of shops.
fn square(s: &mut Site) {
    let first = s.phase == Some("laid-out");
    let today = s.phase == Some("garden");
    let [south, north, west, east] = OPEN;
    let ground = [
        0.5 * (south + north),
        0.5 * (west + east),
        north - south,
        east - west,
    ];
    s.block(if today { PALE } else { SAND }, ground, 0., 0.6);
    for (side, gap) in sides().iter().zip(GAPS) {
        let along = (side.to - side.from).normalize();
        // The gap's ends as distances along this front.
        let [a, b] = gap.map(|g| (g - side.from.dot(along)).abs());
        let whole = side.from.distance(side.to);
        // Only the palace's gate stood when the square was first laid out.
        if first && gap != GAPS[2] {
            range(s, side, [0., whole], LOW);
        } else {
            for span in [[0., a], [b, whole]] {
                range(s, side, span, if first { LOW } else { HIGH });
            }
        }
    }
    palace(s, first);
    if !first {
        let mut gate = beside(s);
        pishtak(&mut gate, [0., 0.], [20., 9., 19.], 1., true);
        gate.block(LAPIS, [0., -1.9, 19., 0.4], 8., 14.);
        // The bazaar's gate looks south down the square.
        let at = Vec2::new(north + 9.5, 0.5 * (GAPS[1][0] + GAPS[1][1]));
        s.m.extend_placed(gate.0.m, at, PI * 0.5);
    }
    for x in [-232., 225.] {
        for z in [-3.7, 3.7] {
            s.roundel(WHITE, [x, AXIS + z], &[(0.5, 0.), (0.42, 2.6), (0., 3.)]);
        }
    }
    if today {
        garden(s);
    } else {
        channel(s);
    }
}

/// A run of shops along a side, from `span[0]` to `span[1]` metres along its front.
fn range(s: &mut Site, side: &Side, span: [f32; 2], top: f32) {
    let along = (side.to - side.from).normalize();
    let (a, b) = (side.from + along * span[0], side.from + along * span[1]);
    let centre = 0.5 * (a + b) - side.out * side.deep * 0.5;
    let size = (b - a).abs() + side.out.abs() * side.deep;
    s.block(BRICK_PALE, [centre.x, centre.y, size.x, size.y], 0., top);
    if !s.near() {
        // From afar the shops are a line of shade under the brick.
        let face = 0.5 * (a + b) + side.out * 0.05;
        let size = (b - a).abs() + side.out.abs() * 0.2;
        s.block(DARK, [face.x, face.y, size.x, size.y], 0.8, 3.4);
        return;
    }
    let n = ((span[1] - span[0]) / 5.2).round().max(1.);
    let bay = (b - a) / n;
    let storeys = if top > LOW { 2 } else { 1 };
    for i in 0..n as usize {
        let mid = a + bay * (i as f32 + 0.5);
        for storey in 0..storeys {
            let foot = 0.7 + 5.1 * storey as f32;
            // Plastered arches, the shops' openings dark within them.
            for (wide, high, proud, c) in [(0.84, 4.2, 0.06, PLASTER), (0.6, 3.3, 0.12, DARK)] {
                let at = |u: f32, y: f32| {
                    point(mid + bay * u * wide + side.out * proud, foot + y * high)
                };
                let arch = [
                    at(-0.5, 0.),
                    at(0.5, 0.),
                    at(0.5, 0.62),
                    at(0.32, 0.84),
                    at(0., 1.),
                    at(-0.32, 0.84),
                    at(-0.5, 0.62),
                ];
                face(s.m.part(c), &arch, point(side.out, 0.));
                // A plain back against the wall keeps the model a closed solid.
                let back = [at(-0.5, 0.), at(-0.5, 1.), at(0.5, 1.), at(0.5, 0.)];
                let inset = point(side.out * proud, 0.);
                face(s.m.part(c), &back.map(|p| p - inset), -point(side.out, 0.));
            }
        }
    }
}

/// Ali Qapu, the palace's gate: from 1598 a gatehouse, later a tower of six floors behind a
/// terrace whose roof stands on eighteen timber columns.
fn palace(s: &mut Site, first: bool) {
    let x = 0.5 * (GAPS[2][0] + GAPS[2][1]);
    s.block(BRICK_PALE, [x, -87., 30., 18.], 0., 13.);
    s.block(PLASTER, [x, -77.95, 9., 0.3], 0.7, 7.4);
    s.block(DARK, [x, -77.9, 6.4, 0.4], 0.7, 6.4);
    if s.near() {
        for dx in [-11.5, -7.5, 7.5, 11.5] {
            for y in [1.4, 7.4] {
                s.block(PLASTER, [x + dx, -77.95, 2.8, 0.3], y, y + 4.2);
                s.block(DARK, [x + dx, -77.9, 1.9, 0.4], y, y + 3.2);
            }
        }
    }
    if first {
        return;
    }
    s.block(BRICK_PALE, [x, -92., 28., 8.], 13., 33.);
    s.block(PLASTER, [x, -92., 10., 7.], 33., 36.);
    for row in 0..3 {
        s.colonnade(
            TIMBER,
            [x, -79. - 3.6 * row as f32, 26.],
            13.,
            23.5,
            5,
            0.55,
        );
    }
    s.block(TIMBER, [x, -83.4, 30., 10.2], 23.5, 25.2);
    if s.near() {
        for dx in [-9., 0., 9.] {
            s.block(DARK, [x + dx, -87.95, 4., 0.3], 13.5, 19.5);
            s.block(DARK, [x + dx, -87.95, 3., 0.3], 27., 31.);
        }
    }
}

/// The water channel round the square and the trees beyond it, as Pietro della Valle saw them in
/// 1617.
fn channel(s: &mut Site) {
    let [south, north, west, east] = OPEN;
    let v = Vec2::new;
    let inset = 7.;
    for (side, gap) in sides().iter().zip(GAPS) {
        let along = (side.to - side.from).abs().normalize();
        // Bridged before each gate.
        let (lo, hi) = if along.x > 0. {
            (south + inset, north - inset)
        } else {
            (west + inset, east - inset)
        };
        let across = side.from * side.out.abs() + side.out * inset;
        let mid = 0.5 * (gap[0] + gap[1]);
        for [a, b] in [[lo, mid - 6.], [mid + 6., hi]] {
            let c = across + along * 0.5 * (a + b);
            let size = along * (b - a) + side.out.abs() * 3.;
            s.block(WATER, [c.x, c.y, size.x, size.y], 0., 0.85);
        }
    }
    trees(
        s,
        v(south + 12., west + 12.),
        v(north - 12., east - 12.),
        12.,
    );
}

/// Today's lawns and long pool.
fn garden(s: &mut Site) {
    s.block(PLASTER, [-67., AXIS + 7., 83., 33.], 0., 0.8);
    s.block(WATER, [-67., AXIS + 7., 80., 30.], 0., 1.);
    for [x0, x1, near] in [
        [-222., -120., 6.],
        [-108., -26., 27.],
        [-14., 95., 6.],
        [105., 214., 6.],
    ] {
        for side in [-1., 1.] {
            let (a, b): (f32, f32) = (near, 52.);
            let z = AXIS + side * 0.5 * (a + b);
            s.block(GRASS, [0.5 * (x0 + x1), z, x1 - x0, b - a], 0., 0.8);
        }
    }
    let [south, north, west, east] = OPEN;
    let v = Vec2::new;
    trees(
        s,
        v(south + 16., west + 16.),
        v(north - 16., east - 16.),
        24.,
    );
}

/// Trees round the rectangle from `lo` to `hi`, about `apart` metres from one to the next.
fn trees(s: &mut Site, lo: Vec2, hi: Vec2, apart: f32) {
    let corners = [lo, Vec2::new(hi.x, lo.y), hi, Vec2::new(lo.x, hi.y)];
    for i in 0..4 {
        let (a, b) = (corners[i], corners[(i + 1) % 4]);
        let n = (a.distance(b) / apart).round() as usize;
        for k in 0..n {
            let p = a.lerp(b, k as f32 / n as f32);
            // The ways to the four gates stay open.
            let across = if i % 2 == 0 { p.x } else { p.y };
            let gaps = [[2, 3], [0, 1]][i % 2].map(|g: usize| GAPS[g]);
            if gaps
                .iter()
                .any(|[from, to]| (from - 1.0..to + 1.0).contains(&across))
            {
                continue;
            }
            let p = p.to_array();
            // Sizes vary a little from tree to tree.
            let r = 2.6 + 0.35 * ((k * 5 + i) % 4) as f32;
            s.block(TIMBER, [p[0], p[1], 0.5, 0.5], 0., 3.);
            s.roundel(
                LEAF,
                p,
                &[(r * 0.5, 2.6), (r, 4.4), (r * 0.8, 6.6), (0., 5.6 + r)],
            );
        }
    }
}

/// The Sheikh Lotfollah Mosque (1603–1619), the court's own: no minaret and no court, one chamber
/// turned to Mecca under a cream-tiled dome, and a portal on the square (`-z`). The outline is
/// the mapped one.
fn sheikh_lotfollah(s: &mut Site) {
    let plan = [
        [-22.5, -9.],
        [-21.5, -20.],
        [17., -20.],
        [21., -3.],
        [4., 22.],
    ];
    s.polygon(BRICK_PALE, &plan.map(Vec2::from), 0., 9.);
    let hall = [[-14.5, 1.], [0., -13.5], [14.5, 1.], [0., 15.5]];
    s.polygon(BRICK_PALE, &hall.map(Vec2::from), 0., 15.);
    let mut front = beside(s);
    pishtak(&mut front, [0., 0.], [19., 5., 17.], 1., true);
    s.m.extend_placed(front.0.m, Vec2::new(-2., -20.), PI);
    let dome = [0., 1.];
    s.turn(LAPIS, dome, &[(10.3, 15.), (10.3, 18.5)]);
    s.turn(
        CREAM,
        dome,
        &[
            (10.4, 18.5),
            (11., 21.5),
            (10.2, 25.),
            (7.6, 28.4),
            (3.8, 30.8),
            (0., 32.),
        ],
    );
    if s.near() {
        for (r, y) in [(10.45, 15.6), (10.45, 17.6)] {
            s.roundel(PLASTER, dome, &[(r, y), (r, y + 0.5)]);
        }
        // Arabesques climbing the dome.
        let n = s.steps(16, 8, 0);
        let bulge = [(11.2, 21.5), (10.4, 25.), (7.8, 28.4), (4., 30.9)];
        for i in 0..n {
            for (k, pair) in bulge.windows(2).enumerate() {
                let centre = Vec2::from(dome);
                let a = point(centre + radial(i + k, n) * pair[0].0, pair[0].1);
                let b = point(centre + radial(i + k + 1, n) * pair[1].0, pair[1].1);
                wire(
                    s.m.part(if k % 2 == 0 { TURQUOISE } else { WHITE }),
                    a,
                    b,
                    0.14,
                );
            }
        }
    }
}
