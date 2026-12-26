//! Tak'alik Ab'aj: a low pyramid faced with river stones between the lands of the Olmecs and the
//! Maya, with a row of carved stones before it. `+x` runs a little south of east.
use super::*;

const COBBLE: Colour = [142, 138, 128];
const CLAY: Colour = [170, 110, 74];

pub(super) fn plaza(s: &mut Site) {
    let phase = s.phase;
    let (first, wild, now) = (
        phase == Some("first"),
        phase == Some("wild"),
        phase == Some("now"),
    );
    let c = match phase {
        Some("first") => CLAY,
        Some("wild") => OVERGROWN,
        Some("now") => GRASS,
        _ => COBBLE,
    };
    // Structure 12 in the east and Structure 11 in the west, across the plaza.
    for (x, l, w, h, front) in [
        (30., 40., 56., if first { 3. } else { 5.6 }, Side::West),
        (-36., 32., 40., if first { 2.4 } else { 4.4 }, Side::East),
    ] {
        s.with_finish(Finish::Stone, |s| {
            s.tiers(c, [x, 0., l, w], [0., h], 3, [l - 12., w - 12.]);
            let stair = if now { COBBLE } else { c };
            for side in [
                front,
                if front == Side::West {
                    Side::East
                } else {
                    Side::West
                },
            ] {
                let head = Vec2::new(x, 0.) + side.out() * (0.5 * l - 6.5);
                s.flight(stair, head, side, [0., h + 0.05], [6.2, 11.]);
            }
        });
        if first || phase == Some("whole") {
            // A temple of posts and palm leaves on top.
            let at = [x, 0., 9., 14.];
            s.block(CLAY, [x, 0., 11., 16.], h, h + 0.5);
            let door = [2., 2.1];
            let doors = if front == Side::West {
                [door, [0.; 2], [0.; 2], [0.; 2]]
            } else {
                [[0.; 2], door, [0.; 2], [0.; 2]]
            };
            s.room(CREAM, at, 0.4, [h + 0.5, h + 3.1], doors);
            s.thatched([x, 0., 11., 16.], [h + 3., 4.2]);
        } else if wild {
            s.taper(c, [x, 0., l - 14., w - 14.], h, h + 1.4, [6., 12.]);
        }
    }
    let stone = COBBLE;
    if !first {
        // Seven carved stones seven metres apart, each with its altar.
        for i in 0..7 {
            let z = (i as f32 - 3.) * 7.;
            let p = Vec2::new(6.4, z);
            let h = [1.4, 1.8, 2.2, 2.3, 2., 1.6, 1.4][i];
            if wild && i % 2 == 0 {
                s.block(stone, [p.x, p.y, 1.2, h], 0., 0.8);
            } else {
                s.stela(stone, p, [0.8, 1.], h);
            }
            s.beast(stone, p - Vec2::X * 2.4, 0.8, 0.75);
            if now {
                s.shelter([p.x - 1., p.y, 5.6, 4.6], [0., 3., 1.6]);
            }
        }
    }
    // The barrel figure and a colossal head cut again into a seated man.
    s.beast(stone, Vec2::new(-14., -13.), 0.9, 1.84);
    s.beast(stone, Vec2::new(-14., 13.), 1., 1.6);
    if now {
        for (p, h) in [
            (Vec2::new(-10., -25.), 15.),
            (Vec2::new(20., 33.), 17.),
            (Vec2::new(-42., 27.), 16.),
            (Vec2::new(48., -32.), 14.),
        ] {
            s.tree(p, 0., h);
        }
    }
    if wild {
        s.forest([0., 0., 108., 68.], 64, [12., 24.], |p| {
            let on = |x: f32, l: f32, w: f32| (p.x - x).abs() < 0.5 * l && p.y.abs() < 0.5 * w;
            (!on(30., 42., 58.) && !on(-36., 34., 42.)).then_some(0.)
        });
    }
}
