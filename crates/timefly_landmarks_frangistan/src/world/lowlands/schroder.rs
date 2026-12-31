//! The house that Truus Schröder and Gerrit Rietveld drew together in 1924: grey and white planes that
//! seem to slide past each other, held by lines of red, blue, yellow and black. Upstairs the walls were
//! slid away every morning. `+x` is the open end of the row and `+z` the street.
use super::*;

const WHITE: Colour = [236, 235, 228];
const GREY: Colour = [176, 178, 178];
const DEEP: Colour = [128, 131, 134];
const INK: Colour = [34, 34, 38];
const RED: Colour = [188, 44, 38];
const BLUE: Colour = [38, 74, 142];
const YELLOW: Colour = [232, 190, 48];
const GLASS: Colour = [74, 88, 98];

pub(super) fn house(s: &mut Site) {
    s.block(TURF, [0., 0., 17., 18.], 0., 0.62);
    s.block(FLAGS, [0.6, 0.4, 11., 11.6], 0., 0.7);
    // The last brick house of the row, which it leans on.
    s.block(BRICK, [-6.8, 0., 3., 10.], 0., 8.6);
    s.gabled(TILES, [-6.8, 0., 3., 10.4], [8.6, 11.8]);
    s.with_finish(Finish::Matte, |s| {
        s.block(WHITE, [-0.6, 0., 9.2, 6.8], 0., 6.);
        s.block(GREY, [-0.6, 0., 9.6, 7.2], 6., 6.3);
    });
    // The skylight over the stair.
    s.with_finish(Finish::Glass, |s| {
        s.block(GLASS, [-1.4, -0.4, 1.9, 1.7], 6.3, 7.3);
    });
    planes(s);
    openings(s);
    if s.near() {
        lines(s);
    }
}

fn planes(s: &mut Site) {
    s.with_finish(Finish::Matte, |s| {
        for (c, plan, lo, hi) in [
            // Balcony floors, and the slabs that stand up in front of them.
            (GREY, [1.2, 4.2, 5.4, 1.8], 3., 3.22),
            (WHITE, [2.9, 5.15, 2.2, 0.18], 2.7, 4.2),
            (GREY, [4.9, 0.6, 1.9, 4.4], 3., 3.22),
            (WHITE, [5.9, 1.5, 0.18, 2.6], 2.7, 4.2),
            (GREY, [-2.4, -4.1, 4., 1.5], 3., 3.22),
            (DEEP, [-2.9, -4.9, 2.4, 0.18], 2.7, 4.3),
            // The great white wall that turns the corner and stops short.
            (WHITE, [4.3, -2.6, 0.24, 2.9], 0., 6.9),
            (DEEP, [-4.7, 3.7, 1.6, 0.3], 0., 6.9),
            (GREY, [0.8, 3.62, 0.3, 0.9], 0., 6.6),
            // The roof reaches out over the corner window.
            (WHITE, [4.4, 2.6, 2.2, 3.4], 6., 6.22),
        ] {
            s.block(c, plan, lo, hi);
        }
    });
}

fn openings(s: &mut Site) {
    for (x, z, out, w, y, h) in [
        (-2.6, 3.4, Vec2::Y, 2.8, 0.9, 1.7),
        (2.2, 3.4, Vec2::Y, 2.6, 0.8, 1.9),
        (-2.4, 3.4, Vec2::Y, 3., 3.3, 2.4),
        (2.2, 3.4, Vec2::Y, 3., 3.3, 2.4),
        (4., 1.4, Vec2::X, 3., 3.3, 2.4),
        (4., 1.2, Vec2::X, 2.2, 0.9, 1.7),
        (-2.6, -3.4, Vec2::NEG_Y, 2.6, 3.3, 2.4),
        (1.4, -3.4, Vec2::NEG_Y, 1.6, 0.9, 1.6),
        (1.6, -3.4, Vec2::NEG_Y, 2., 3.6, 1.8),
    ] {
        let at = Vec3::new(x, y, z);
        s.square_pane(
            INK,
            at - Vec3::Y * 0.1 + point(out * 0.02, 0.),
            out,
            [w + 0.24, h + 0.2],
        );
        s.square_pane(GLASS, at + point(out * 0.06, 0.), out, [w, h]);
        let across = point(out.perp(), 0.);
        let bar = at + point(out * 0.14, 0.);
        for k in [-0.2, 0.2] {
            s.rod(
                INK,
                bar + across * k * w,
                bar + across * k * w + Vec3::Y * h,
                0.05,
            );
        }
    }
    s.square_pane(INK, Vec3::new(-1., LOW, -3.4), Vec2::NEG_Y, [1.1, 2.1]);
}

/// Posts and rails: each one its own colour, and none stops where another begins.
fn lines(s: &mut Site) {
    for (c, a, b, r) in [
        (YELLOW, [3.7, 0.7, 5.35], [3.7, 5.8, 5.35], 0.06),
        (RED, [5.6, 3.2, 3.], [5.6, 6., 3.], 0.06),
        (BLUE, [-4.2, 3.2, 4.5], [-4.2, 6.4, 4.5], 0.06),
        (INK, [-0.6, 3.22, 5.], [-0.6, 6., 5.], 0.05),
        (WHITE, [-0.6, 4.2, 5.05], [4., 4.2, 5.05], 0.05),
        (INK, [-0.6, 3.8, 5.05], [1.8, 3.8, 5.05], 0.05),
        (INK, [5.85, 4., -1.4], [5.85, 4., 0.3], 0.05),
        (RED, [-4.3, 4.1, -4.85], [-1.8, 4.1, -4.85], 0.06),
        (INK, [-0.5, 0.7, -4.8], [-0.5, 5.9, -4.8], 0.06),
        (WHITE, [4.4, 5.98, 4.1], [-1., 5.98, 4.1], 0.06),
    ] {
        s.rod(c, Vec3::from(a), Vec3::from(b), r);
    }
}
