//! Wollman Rink, laid over an arm of the Pond, and the low curved house beside it whose roof is a
//! terrace at the level of the path.
//!
//! `+x` is uptown and `+z` toward Fifth Avenue.
use super::figures::person;
use super::*;

const ICE: Colour = [226, 236, 242];
const MARK: Colour = [120, 156, 196];
const BOARDS: Colour = [238, 238, 232];
const DECK: Colour = [150, 146, 140];
const BRICK: Colour = [158, 118, 92];
const RAIL: Colour = [70, 78, 84];

/// The edge of the ice.
const EDGE: [[f32; 2]; 18] = [
    [20., -32.],
    [25.5, -25.],
    [29., -14.],
    [31., -2.],
    [31.5, 10.],
    [30.5, 19.],
    [25., 25.],
    [15., 27.5],
    [2., 29.5],
    [-12., 32.],
    [-22., 31.],
    [-29., 26.],
    [-32., 17.],
    [-30.5, 6.],
    [-25., -4.],
    [-17., -14.5],
    [-5., -25.],
    [10., -31.5],
];
/// The house's inner and outer walls (`x, z` of each) from its south end to its north end.
const HOUSE: [[f32; 4]; 8] = [
    [25.3, -43.6, 32.5, -50.8],
    [31.8, -36.3, 38.7, -44.],
    [36.2, -29.2, 45.4, -34.8],
    [39.9, -18.6, 49.8, -26.7],
    [42.8, -10.5, 55.2, -11.7],
    [44.7, -2.2, 57.3, -0.5],
    [45.7, 6.3, 57.8, 8.7],
    [45.8, 12.7, 57.6, 15.8],
];

pub(super) fn wollman(s: &mut Site) {
    let y = GROUND;
    let edge = EDGE.map(Vec2::from);
    let out: Vec<Vec2> = edge.iter().map(|p| *p * 1.09).collect();
    s.with_finish(Finish::Asphalt, |s| s.polygon(DECK, &out, 0., y + 0.1));
    s.polygon(ICE, &edge, 0., y + 0.16);
    if s.near() {
        // The circles and lines under the ice.
        for (at, r) in [([0., 0.], 4.5), ([14., -14.], 3.), ([-15., 14.], 3.)] {
            s.ring(MARK, Vec2::from(at), [r - 0.12, r], y + 0.1, y + 0.17);
        }
    }
    for i in 0..edge.len() {
        let line = [edge[i], edge[(i + 1) % edge.len()]];
        s.strip(BOARDS, line, [y, y + 1.15], 0.22);
        if s.near() {
            s.strip([64, 104, 160], line, [y + 0.98, y + 1.16], 0.26);
        }
    }
    house(s);
    skaters(s);
    for at in [
        [33.5, -29.],
        [34.5, 21.],
        [-34., 24.],
        [-26., -13.],
        [4., -35.],
    ] {
        let foot = Vec3::new(at[0], y, at[1]);
        s.beam(RAIL, foot, foot + 11. * Vec3::Y, 0.13);
        s.block(
            [226, 228, 224],
            [at[0], at[1], 1.5, 0.5],
            y + 10.8,
            y + 11.3,
        );
    }
}

fn house(s: &mut Site) {
    let (floor, roof) = (GROUND, GROUND + 4.1);
    for w in HOUSE.windows(2) {
        let p = |i: usize, k: usize| Vec2::new(w[i][k], w[i][k + 1]);
        let [a, b, c, d] = [p(0, 0), p(0, 2), p(1, 2), p(1, 0)];
        s.with_finish(Finish::Brick, |s| {
            s.polygon(BRICK, &[a, b, c, d], 0., roof - 0.35)
        });
        s.with_finish(Finish::Stone, |s| {
            let grow = |p: Vec2, q: Vec2| p + (p - q).normalize() * 0.6;
            s.polygon(DECK, &[grow(a, b), b, c, grow(d, c)], roof - 0.35, roof);
        });
        // Glass doors under the terrace, and the terrace's railing.
        let face_out = (a - b).normalize();
        let long = a.distance(d);
        let wall = Wall::new(
            (0.5 * (a + d)).into(),
            (a - d).perp().normalize().into(),
            s.lod,
        );
        let wall = if (wall.point(0., 0., 1.) - wall.point(0., 0., 0.))
            .xz()
            .dot(face_out)
            < 0.
        {
            Wall::new(
                (0.5 * (a + d)).into(),
                (d - a).perp().normalize().into(),
                s.lod,
            )
        } else {
            wall
        };
        for u in bays(long, s.steps(4, 2, 1)) {
            let pane = Opening::new(u, 1.7, floor + 0.2, roof - 1., Head::Flat);
            wall.pane(s.m.glass_part([70, 104, 112]), pane, 0.05);
        }
        if s.near() {
            for up in [0.5, 1.] {
                s.rod(RAIL, point(a, roof + up), point(d, roof + up), 0.035);
            }
            s.rod(RAIL, point(a, roof), point(a, roof + 1.), 0.035);
        }
    }
}

/// Skaters, who all go round the same way.
fn skaters(s: &mut Site) {
    if !s.near() {
        return;
    }
    let coats: [Colour; 6] = [
        [186, 54, 52],
        [52, 92, 158],
        [226, 184, 72],
        [84, 132, 92],
        [214, 214, 210],
        [132, 74, 128],
    ];
    for i in 0..26_usize {
        let a = i as f32 * 2.4;
        let r = 7. + 15. * ((i * 37 % 26) as f32 / 26.);
        let at = Vec2::new(r * a.cos(), 2. + 0.95 * r * a.sin());
        let dress = [
            coats[i % 6],
            [[44, 48, 62], [70, 82, 110], [58, 54, 52]][i % 3],
        ];
        person(s, at, GROUND + 0.16, a + 0.5 * PI, dress);
    }
}
