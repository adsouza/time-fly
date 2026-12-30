//! The Loeb Boathouse at the head of the Lake: its long dining porch over the water, its hall under
//! a copper roof and its row boats; and Calvert Vaux's wooden boathouse before it.
//!
//! `+x` runs along the shore and `-z` out over the water.
use super::figures::limb;
use super::ranges::Range;
use super::*;

const CREAM: (Colour, Finish) = ([224, 212, 186], Finish::Matte);
const COPPER: (Colour, Finish) = ([134, 168, 150], Finish::PaintedSteel);
const TRIM: Colour = [240, 236, 224];
const PANE: Colour = [70, 92, 96];
const BRICKS: Colour = [156, 96, 74];
const AWNING: Colour = [150, 98, 66];
const PLANK: Colour = [128, 104, 78];
const SHINGLE: (Colour, Finish) = ([112, 86, 70], Finish::Timber);
const OCHRE: (Colour, Finish) = ([196, 152, 92], Finish::Timber);

pub(super) fn boathouse(s: &mut Site) {
    let y = GRASS;
    // The landing: planks over the water's edge.
    s.with_finish(Finish::Planking, |s| {
        s.block(PLANK, [-14., -12.8, 46., 5.6], 0., y + 0.35);
        s.block(PLANK, [-46., -6.5, 24., 3.], 0., y + 0.25);
    });
    if s.phase == Some("vaux") {
        vaux(s);
    } else {
        loeb(s);
    }
    boats(s);
}

fn loeb(s: &mut Site) {
    let y = GRASS;
    let hall = Range {
        line: &[[17.4, -15.], [17.4, 18.]],
        half: 8.6,
        foot: 0.,
        eaves: y + 3.7,
        ridge: y + 7.2,
        over: 1.,
    };
    let wing = Range {
        line: &[[-31., 5.5], [8.8, 5.5]],
        half: 4.4,
        foot: 0.,
        eaves: y + 3.6,
        ridge: y + 5.8,
        over: 0.8,
    };
    for range in [&hall, &wing] {
        range.draw(s, [CREAM, COPPER]);
        range.windows(s, [PANE, TRIM], 3., [1.7, y + 0.7, y + 2.9], Head::Flat);
    }
    // Its cupola, and the brick chimney of the kitchen.
    s.block(CREAM.0, [17.4, 1.5, 2., 2.], y + 6.4, y + 8.);
    s.with_finish(COPPER.1, |s| {
        s.taper(COPPER.0, [17.4, 1.5, 2.8, 2.8], y + 8., y + 9.2, [0.1, 0.1])
    });
    s.with_finish(Finish::Brick, |s| {
        s.block(BRICKS, [-12., 6.5, 1.5, 1.1], y + 3., y + 7.)
    });
    // The porch, open on the Lake between white columns.
    s.block(CREAM.0, [-12.5, -2., 40., 7.], y + 3.35, y + 3.6);
    s.with_finish(COPPER.1, |s| {
        s.block(COPPER.0, [-12.5, -9.8, 42., 9.4], y + 3.2, y + 3.55)
    });
    s.block(TRIM, [-12.5, -14.4, 42., 0.35], y + 2.85, y + 3.25);
    let n = 14;
    for x in bays(40.5, n).map(|u| u - 12.5) {
        s.block(TRIM, [x, -14.2, 0.42, 0.42], y + 0.35, y + 2.9);
        if s.near() {
            s.block(TRIM, [x, -14.2, 0.66, 0.66], y + 0.35, y + 0.75);
            // Boxes of flowers hang between the columns.
            s.block(
                [92, 120, 64],
                [x + 1.45, -14.5, 1.7, 0.4],
                y + 1.15,
                y + 1.45,
            );
            s.block(
                [214, 142, 62],
                [x + 1.45, -14.6, 1.5, 0.3],
                y + 1.4,
                y + 1.6,
            );
        }
    }
    for i in 0..s.steps(42, 21, 6) {
        // Striped awnings over the water.
        let n = s.steps(42, 21, 6) as f32;
        let (x0, x1) = (-33.5 + 42. * i as f32 / n, -33.5 + 42. * (i + 1) as f32 / n);
        let c = if i % 2 == 0 { AWNING } else { TRIM };
        let quad = [
            Vec3::new(x0, y + 3.2, -14.4),
            Vec3::new(x1, y + 3.2, -14.4),
            Vec3::new(x1, y + 2.55, -15.9),
            Vec3::new(x0, y + 2.55, -15.9),
        ];
        face(s.m.part(c), &quad, Vec3::new(0., 1., -0.4));
        face(s.m.part(c), &quad, Vec3::new(0., -1., 0.4));
    }
    if s.near() {
        for x in bays(38., 9).map(|u| u - 12.5) {
            for z in [-11.8, -8.6] {
                s.roundel(
                    TRIM,
                    [x, z],
                    &[
                        (0.08, y + 0.35),
                        (0.07, y + 1.05),
                        (0.6, y + 1.07),
                        (0.6, y + 1.12),
                        (0., y + 1.13),
                    ],
                );
            }
        }
    }
    let pole = Vec3::new(5.5, y, -4.);
    s.beam(TRIM, pole, pole + 12.5 * Vec3::Y, 0.07);
    s.beam(
        TRIM,
        pole + Vec3::new(-1.6, 9., 0.),
        pole + Vec3::new(1.6, 9., 0.),
        0.05,
    );
    s.block([176, 48, 52], [6.4, -4., 1.7, 0.05], y + 11.3, y + 12.3);
}

/// Two floors of painted timber with steep roofs, a turret at each end and a gallery over the
/// boats.
fn vaux(s: &mut Site) {
    let y = GRASS;
    let house = Range {
        line: &[[-20., -3.], [16., -3.]],
        half: 4.6,
        foot: 0.,
        eaves: y + 5.4,
        ridge: y + 9.6,
        over: 0.9,
    };
    house.draw(s, [OCHRE, SHINGLE]);
    house.windows(
        s,
        [PANE, [112, 58, 44]],
        2.6,
        [1.2, y + 3.3, y + 4.9],
        Head::Pointed,
    );
    house.windows(
        s,
        [PANE, [112, 58, 44]],
        2.6,
        [1.3, y + 0.6, y + 2.5],
        Head::Flat,
    );
    for x in [-20., 16.] {
        s.with_finish(OCHRE.1, |s| {
            s.block(OCHRE.0, [x, -5.4, 4.4, 4.4], 0., y + 7.2)
        });
        s.with_finish(SHINGLE.1, |s| {
            s.taper(
                SHINGLE.0,
                [x, -5.4, 5.6, 5.6],
                y + 7.1,
                y + 12.2,
                [0.1, 0.1],
            )
        });
        s.beam(
            TRIM,
            Vec3::new(x, y + 12., -5.4),
            Vec3::new(x, y + 13.4, -5.4),
            0.05,
        );
    }
    let porch = [-2., -10., 32., 5.];
    s.with_finish(Finish::Planking, |s| s.block(PLANK, porch, y + 3., y + 3.2));
    s.with_finish(SHINGLE.1, |s| {
        s.block(SHINGLE.0, [-2., -9.6, 33., 6.2], y + 5.6, y + 5.8)
    });
    for x in bays(31.5, 9).map(|u| u - 2.) {
        s.block([112, 58, 44], [x, -12.3, 0.24, 0.24], y + 0.35, y + 5.6);
        if s.near() {
            s.block(TRIM, [x + 1.7, -12.3, 3.3, 0.08], y + 3.95, y + 4.05);
            s.block(TRIM, [x + 1.7, -12.3, 3.3, 0.05], y + 3.5, y + 3.56);
        }
    }
}

/// Row boats nose to tail at the landing.
fn boats(s: &mut Site) {
    if !s.near() {
        return;
    }
    let old = s.phase == Some("vaux");
    for i in 0..18_usize {
        let x = -36.5 - 1.28 * i as f32;
        let z = -10.4 + 0.25 * (i % 3) as f32;
        let y = GRASS - 0.12;
        let c = if old { [150, 112, 70] } else { [186, 190, 190] };
        let hull = [
            (Vec3::new(x, y + 0.26, z - 2.1), 0.1),
            (Vec3::new(x, y + 0.16, z - 1.3), 0.42),
            (Vec3::new(x, y + 0.14, z + 0.2), 0.52),
            (Vec3::new(x, y + 0.18, z + 1.6), 0.4),
        ];
        // `limb` rounds about a level line; the boat lies along `z`, so it is turned.
        s.placed(Vec2::new(x, z), 0.5 * PI, |s| {
            let laid: Vec<(Vec3, f32)> = hull
                .iter()
                .map(|&(p, r)| (Vec3::new(p.z - z, p.y, 0.), r))
                .collect();
            limb(s, &laid, c);
            s.block([92, 72, 54], [0., 0., 2.6, 0.72], y + 0.52, y + 0.68);
            for u in [-0.8, 0.5] {
                s.block([170, 134, 92], [u, 0., 0.28, 0.9], y + 0.66, y + 0.74);
            }
        });
    }
}
