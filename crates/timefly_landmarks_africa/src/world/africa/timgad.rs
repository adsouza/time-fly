//! The three-way arch at the western end of Timgad's main street. `+x` runs east along the street,
//! into the city.
use super::*;

const STONE: Colour = [214, 184, 134];
const WORN_STONE: Colour = [190, 160, 114];
const RED: Colour = [168, 92, 72];
const STREET: Colour = [168, 160, 146];
/// The street's paving, which the arch stands on.
const LO: f32 = 0.62;
const TOP: f32 = LO + 12.;
/// How far each side arch lies from the middle one, and where the columns stand across the front.
const SIDE: f32 = 4.75;
const POSTS: [f32; 4] = [-6.9, -2.75, 2.75, 6.9];

pub(super) fn gate(s: &mut Site) {
    let ruin = s.phase == Some("ruin");
    let c = if ruin { WORN_STONE } else { STONE };
    s.with_finish(Finish::Stone, |s| {
        s.block(STREET, [0., 0., 58., 5.6], 0., LO);
        if s.full() {
            // The slabs were laid askew to the street, to save wheels from the joints.
            for i in 0..26 {
                let x = -27. + 2.16 * i as f32;
                let a = Vec3::new(x - 1., LO, -2.7);
                let b = Vec3::new(x + 1., LO, 2.7);
                wire(s.m.part(WORN_STONE), a, b, 0.025);
            }
        }
        for z in POSTS {
            s.block(c, [0., z, 5.2, 1.5], 0., 1.);
        }
        let top = if ruin { 8.9 } else { 9.1 };
        let openings = [[-SIDE, 2.4, 3.75], [0., 4.2, 6.], [SIDE, 2.4, 3.75]];
        s.gateway(c, Vec2::ZERO, [LO, LO + top], [15., 3.1], &openings);
        for side in [-1., 1.] {
            front(s, c, side, ruin);
        }
        if ruin {
            s.broken(c, [0., 0., 2.8, 14.4], LO + top, 1.5);
            s.block(c, [0., -2., 2.6, 4.], LO + top, TOP - 0.2);
            s.strewn(c, [7., 1., 16., 15.], 0., s.steps(26, 12, 5), 1.1);
        } else {
            s.block(c, [0., 0., 3.4, 15.2], LO + 9.1, LO + 9.5);
            s.block(c, [0., 0., 2.9, 14.6], LO + 9.5, TOP - 0.35);
            s.block(c, [0., 0., 3.3, 15.], TOP - 0.35, TOP);
        }
    });
    porches(s);
}

/// One face: four columns on tall feet, a round pediment over each side arch, and a framed niche
/// below it.
fn front(s: &mut Site, c: Colour, side: f32, ruin: bool) {
    let x = side * 2.15;
    for (i, z) in POSTS.into_iter().enumerate() {
        s.block(c, [x, z, 1.1, 1.1], LO, LO + 2.3);
        let p = Vec2::new(x, z);
        if ruin && (side < 0. || i > 1) {
            s.stump(MARBLE, p, LO + 2.3, [0.36, 5.8], 0.2 + 0.4 * spread(i));
            continue;
        }
        s.order_column(MARBLE, Order::Corinthian, p, LO + 2.3, [0.36, 5.8], 1.);
        s.block(c, [x - side * 0.1, z, 1.2, 1.2], LO + 8.1, LO + 9.1);
    }
    for z in [-SIDE, SIDE] {
        let at = |y: f32| Vec3::new(side * 1.55, y, z);
        let out = Vec2::X * side;
        // The niche for a statue, between two small red columns.
        let niche = arch(1.2, 2.3, false, s.steps(5, 3, 2));
        s.relief(DARK, at(LO + 5.1), out, &niche, 0.05);
        if s.near() {
            for u in [-0.95, 0.95] {
                let p = Vec2::new(side * 1.85, z + u);
                s.block(c, [p.x, p.y, 0.6, 0.5], LO + 4.6, LO + 5.);
                s.smooth_column(RED, p, LO + 5., [0.13, 2.4]);
            }
            s.block(c, [side * 1.8, z, 0.6, 2.6], LO + 7.4, LO + 7.7);
        }
        if ruin {
            continue;
        }
        // The round pediment is part of a circle wider than it is high.
        let n = s.steps(8, 5, 3);
        let line: Vec<_> = (0..=n)
            .map(|i| {
                let t = 2. * i as f32 / n as f32 - 1.;
                Vec2::new(2.65 * t, 0.35 + 1.25 * (1. - t * t))
            })
            .chain(
                [Vec2::new(-2.65, 0.), Vec2::new(2.65, 0.)]
                    .into_iter()
                    .rev(),
            )
            .collect();
        s.relief(c, at(LO + 9.1), out, &line, 1.15);
        s.m.collide(
            at(LO + 9.8) + Vec3::X * side * 0.55,
            Vec3::new(1.1, 1.3, 5.),
        );
    }
}

/// The columns of the walks along both sides of the street.
fn porches(s: &mut Site) {
    let ruin = s.phase == Some("ruin");
    let c = if ruin { WORN } else { STONE };
    for side in [-1., 1.] {
        let z = side * 4.4;
        for (a, b) in [(-27., -9.), (9., 27.)] {
            s.with_finish(Finish::Stone, |s| {
                s.block(
                    c,
                    [0.5 * (a + b), z + side * 1.2, b - a + 1., 3.6],
                    0.,
                    LO + 0.25,
                );
                let ends = [Vec2::new(a, z), Vec2::new(b, z)];
                let share = match s.phase {
                    Some("arch") => 1.,
                    Some("ruin") => 0.22,
                    _ if a > 0. && side > 0. => 1.,
                    _ => 0.45,
                };
                s.row(c, ends, 7, LO + 0.25, [0.27, 3.9], share);
                if s.phase == Some("arch") {
                    let beam = [0.5 * (a + b), z, b - a + 0.7, 0.6];
                    s.block(c, beam, LO + 4.15, LO + 4.75);
                }
            });
            if s.phase == Some("arch") {
                // A tiled roof leans back on the shops' front wall.
                let (x, l) = (0.5 * (a + b), b - a + 1.);
                let line = [
                    Vec2::new(z - side * 0.5, LO + 4.75),
                    Vec2::new(z + side * 3.2, LO + 5.9),
                    Vec2::new(z + side * 3.2, LO + 6.1),
                    Vec2::new(z - side * 0.5, LO + 4.95),
                ];
                s.with_finish(Finish::RoofTile, |s| {
                    crate::parts::slab(s.m.part(CLAY_TILE), x - 0.5 * l, x + 0.5 * l, &line);
                });
                s.m.collide(
                    Vec3::new(x, LO + 5.4, z + side * 1.35),
                    Vec3::new(l, 1., 3.7),
                );
                s.block(PLASTER, [x, z + side * 3., l, 0.5], 0., LO + 5.7);
                if s.near() {
                    for i in 0..4 {
                        let u = a + 2.2 + 4.5 * i as f32;
                        s.block(TIMBER, [u, z + side * 2.72, 1.8, 0.1], LO, LO + 2.6);
                    }
                }
            }
        }
    }
}
