//! The pit at Messel: a lake in a volcano's crater 47 million years ago, whose mud turned to oily shale and
//! kept whole horses, bats and birds. It was dug for oil until 1971 and nearly filled with rubbish. The
//! works stand in one stage; in the next, a visitors' house of slabs like split shale. `+z` is the pit.
use super::*;

const SHALE: [Colour; 3] = [[74, 72, 64], [92, 88, 76], [58, 58, 54]];
const CONCRETE: Colour = [186, 182, 172];
const RUST: Colour = [150, 92, 66];
const BRICK: Colour = [154, 88, 68];

pub(super) fn pit(s: &mut Site) {
    match s.phase {
        Some("works") => works(s),
        _ => visitors(s),
    }
}

/// The retorts that cooked oil out of the shale, their chimneys, and a tip of what was left.
fn works(s: &mut Site) {
    let walls = Walls {
        wall: BRICK,
        trim: tone(BRICK, -22),
        roof: SLATE,
        pane: PANE,
    };
    s.block([112, 104, 92], [0., 0., 104., 62.], 0., 0.62);
    for i in 0..3 {
        let z = -16. + 14. * i as f32;
        s.block(BRICK, [-14., z, 46., 8.], 0., 9.);
        let n = s.steps(12, 8, 4);
        for k in 0..n {
            let x = -14. + 44. * ((k as f32 + 0.5) / n as f32 - 0.5);
            s.post(
                RUST,
                Vec2::new(x, z),
                &[(1.3, 9.), (1.3, 12.6), (0.5, 13.8)],
                s.steps(10, 7, 5),
            );
            for side in [-1., 1.] {
                let at = Vec3::new(x, 1.2, z + 4. * side);
                s.light(DARK, at, Vec2::new(0., side), [1.7, 2.6], false);
            }
        }
        s.beam(RUST, Vec3::new(-37., 14.6, z), Vec3::new(9., 14.6, z), 0.5);
        for x in [-37., 9.] {
            s.beam(RUST, Vec3::new(x, 0., z), Vec3::new(x, 14.6, z), 0.34);
        }
    }
    house(s, walls, [30., -14., 34., 16.], [10., 15.]);
    house(s, walls, [32., 14., 26., 11.], [7., 11.]);
    for (x, z, h) in [(18., -26., 44.), (-40., -26., 38.), (18., 24., 32.)] {
        s.block(BRICK, [x, z, 5., 5.], 0., 4.);
        s.post(
            BRICK,
            Vec2::new(x, z),
            &[(1.9, 4.), (1.1, h - 1.), (1.4, h - 0.8), (1.4, h)],
            s.steps(14, 10, 6),
        );
    }
    for x in [40., 48.] {
        s.post(
            RUST,
            Vec2::new(x, 27.),
            &[(3.2, 0.), (3.2, 5.6), (0.2, 6.6)],
            s.steps(16, 10, 6),
        );
    }
    // The tubs climb out of the pit on an inclined way.
    let foot = Vec3::new(-24., 0.7, 31.);
    let head = Vec3::new(-24., 12., 4.);
    for d in [-1.2, 1.2] {
        s.beam(OAK, foot + Vec3::X * d, head + Vec3::X * d, 0.3);
    }
    for i in 0..s.steps(6, 4, 2) {
        let t = (i as f32 + 0.6) / s.steps(6, 4, 2) as f32;
        let p = foot.lerp(head, t.min(1.));
        s.beam(OAK, p.with_y(0.), p, 0.24);
        s.block(RUST, [p.x, p.z, 1.6, 2.2], p.y + 0.3, p.y + 1.6);
    }
}

/// The visitors' house of 2010: long walls of raw concrete side by side like leaves of shale, with narrow
/// halls between them, and a deck beyond them that looks into the pit.
fn visitors(s: &mut Site) {
    s.block(GRAVEL, [0., 6., 74., 92.], 0., 0.62);
    if s.phase == Some("saved") {
        // Only a shelter and the deck, before the house.
        s.block(OAK, [0., -6., 14., 5.], 0., 3.);
        s.taper(SLATE, [0., -6., 15., 6.4], 3., 4., [15., 1.]);
    } else {
        for i in 0..7 {
            let x = -17. + 4.6 * i as f32;
            let long = [44., 58., 50., 62., 54., 60., 46.][i];
            let shift = [-4., 3., -2., 1., 5., -3., 2.][i];
            let top = [6.4, 8.6, 7.2, 10.4, 8., 9.4, 6.8][i];
            s.block(
                tone(CONCRETE, [0, -14, 8][i % 3]),
                [x, shift, 1., long],
                0.,
                top,
            );
            if i < 6 {
                // The hall between two walls, lower than both and set back from their ends.
                s.block([120, 118, 112], [x + 2.3, 1., 3.6, 42.], 0., 5.4);
                for side in [-1., 1.] {
                    let at = Vec3::new(x + 2.3, 0.7, 1. + side * 21.);
                    s.square_pane(PANE, at, Vec2::new(0., side), [3., 4.2]);
                }
            }
        }
    }
    deck(s);
    dig(s);
}

fn deck(s: &mut Site) {
    s.block([150, 122, 92], [0., 43., 16., 13.], 2., 2.4);
    for x in [-7., 0., 7.] {
        for z in [38., 48.6] {
            s.block(RUST, [x, z, 0.4, 0.4], 0., 2.);
        }
    }
    s.stairs([-12., 41., 8., 3.], 0.6, 2.4);
    for (a, b) in [
        ([-8., 49.5], [8., 49.5]),
        ([8., 36.5], [8., 49.5]),
        ([-8., 43.], [-8., 49.5]),
    ] {
        let at = |p: [f32; 2], y: f32| Vec3::new(p[0], y, p[1]);
        s.beam(RUST, at(a, 3.5), at(b, 3.5), 0.06);
        s.beam(RUST, at(a, 2.95), at(b, 2.95), 0.04);
    }
}

/// Shale stacked in steps, with plates split off it, as the diggers leave it. One of them
/// has the little horse on it.
fn dig(s: &mut Site) {
    let c = Vec2::new(28., 27.);
    for i in 0..5 {
        let w = 13. - 2.2 * i as f32;
        let lo = 0.7 * i as f32;
        s.block(
            SHALE[i % 3],
            [c.x, c.y - 0.5 * i as f32, w, w - 2.],
            lo,
            lo + 0.7,
        );
    }
    let n = s.steps(12, 6, 0);
    for i in 0..n {
        let v = radial(i, n) * (8. + 1.4 * unit(71, i as u32));
        let p = c + v;
        s.block(SHALE[i % 3], [p.x, p.y, 1.4, 1.], 0.6, 0.74);
    }
    if !s.near() {
        return;
    }
    // The plate stands on a frame: the backbone, neck, head, tail and folded legs.
    let at = Vec3::new(17., 0.9, 25.);
    s.block([196, 156, 92], [at.x, at.z - 0.12, 4.2, 0.2], 0.7, 3.9);
    let bone = |s: &mut Site, a: [f32; 2], b: [f32; 2], r: f32| {
        let p = |q: [f32; 2]| at + Vec3::new(q[0], q[1], 0.03);
        s.rod([64, 46, 34], p(a), p(b), r);
    };
    for (a, b, r) in [
        ([-0.9, 1.7], [0.6, 1.8], 0.1),
        ([0.6, 1.8], [1.2, 2.3], 0.09),
        ([1.2, 2.3], [1.7, 2.1], 0.13),
        ([-0.9, 1.7], [-1.7, 1.3], 0.05),
        ([-0.8, 1.6], [-0.4, 1.], 0.07),
        ([-0.4, 1.], [-1., 0.6], 0.05),
        ([0.5, 1.6], [0.9, 1.], 0.06),
        ([0.9, 1.], [0.3, 0.6], 0.05),
    ] {
        bone(s, a, b, r);
    }
    for i in 0..if s.full() { 8 } else { 0 } {
        let x = -0.6 + 0.15 * i as f32;
        bone(s, [x, 1.72], [x - 0.12, 1.24], 0.025);
    }
}
