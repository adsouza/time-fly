//! The Zaytuna mosque in the middle of Tunis: a hall on columns from Carthage, a court with a
//! gallery on every side, two ribbed domes, and the latest of its minarets.
//!
//! `+z` is toward Mecca, south-east.
use super::*;

const HONEYED: Colour = [214, 190, 148];
const STRIPE: Colour = [118, 86, 72];
/// Where the court ends and the hall begins, and the hall's half width.
const HALL: f32 = 6.;
const WIDE: f32 = 30.;
const BACK: f32 = 37.;
const COURT: [f32; 4] = [-2., -13., 46., 27.];

pub(super) fn mosque(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    s.block(FLAGS, [0., 0., 74., 77.], 0., LOW);
    let wall = if stage == "hall" { HONEYED } else { LIMEWASH };
    hall(s, wall, stage != "hall");
    court(s, wall, stage);
    match stage {
        "hafsid" => {
            minaret(s, 3.6, 22., GYPSUM);
        }
        "now" => minaret(s, 8., 35., HONEYED),
        "gallery" => minaret(s, 5.6, 27., GYPSUM),
        _ => {}
    }
    if stage == "gallery" || stage == "now" {
        loggia(s);
    }
}

fn hall(s: &mut Site, wall: Colour, bahu: bool) {
    let mid = 0.5 * (HALL + BACK);
    let deep = BACK - HALL;
    s.block(wall, [0., mid, 2. * WIDE, deep], 0., 8.);
    s.room(
        wall,
        [0., mid, 2. * WIDE, deep],
        0.5,
        [8., 8.9],
        [[0.; 2]; 4],
    );
    // The middle aisle stands higher than the fourteen beside it.
    s.block(wall, [0., mid, 5.4, deep], 8., 9.8);
    if s.near() {
        for i in -7..=7i32 {
            if i != 0 {
                let x = 3.95 * i as f32;
                s.taper(wall, [x, mid, 3.5, deep - 2.], 8., 8.7, [0.6, deep - 2.]);
            }
        }
        let ends = [Vec2::new(-24., HALL), Vec2::new(20., HALL)];
        s.blind(TIMBER, ends, Vec2::NEG_Y, 13, [LOW, 2.4, 4.6]);
        for side in [-1., 1.] {
            // Stone from the ruins, laid with a tower at the corner.
            let q = Vec2::new(side * WIDE, BACK - 2.);
            s.post(HONEYED, q, &[(2.4, 0.), (2.2, 8.6)], s.steps(12, 8, 5));
            for z in [12., 20., 28.] {
                s.panel(
                    TIMBER,
                    Vec2::new(side * WIDE, z),
                    Vec2::X * side,
                    [2., 3.6],
                    LOW,
                );
            }
        }
    }
    dome(s, Vec2::new(0., BACK - 4.), HONEYED);
    if bahu {
        dome(s, Vec2::new(0., HALL + 2.4), [204, 176, 134]);
        if s.near() {
            for (i, y) in [9.9, 10.7, 11.5].into_iter().enumerate() {
                let c = if i == 1 { GYPSUM } else { STRIPE };
                s.block(c, [0., HALL + 2.4, 6.9, 6.9], y, y + 0.36);
            }
        }
    }
}

/// A ribbed dome on a square and a drum with windows.
fn dome(s: &mut Site, p: Vec2, c: Colour) {
    let at = [p.x, p.y, 6.8, 6.8];
    s.block(c, at, 8., 12.);
    s.post(c, p, &[(3.1, 12.), (3.1, 14.)], s.steps(16, 10, 8));
    let ribs = s.steps(24, 0, 0);
    s.turn(
        c,
        p.into(),
        &[
            (2.9, 14.),
            (2.75, 15.4),
            (2.1, 16.7),
            (1.1, 17.4),
            (0., 17.6),
        ],
    );
    for i in 0..ribs {
        let way = radial(i, 24);
        let at = |r: f32, y: f32| point(p + way * r, y);
        s.rod(HONEYED, at(2.95, 14.), at(2.8, 15.4), 0.1);
        s.rod(HONEYED, at(2.8, 15.4), at(2.14, 16.7), 0.1);
    }
    for i in 0..s.steps(8, 8, 0) {
        let way = radial(i, 8);
        s.panel(NIGHT, p + way * 3.08, way, [0.7, 1.3], 12.3);
    }
}

/// The court and the galleries round it. The one along the hall came first.
fn court(s: &mut Site, wall: Colour, stage: &str) {
    let [x, z, l, w] = COURT;
    let whole = [x, z, l + 10., w + 10.];
    if stage == "hall" {
        s.room(
            wall,
            whole,
            1.,
            [0., 6.],
            [[2.4, 3.6], [2.4, 3.6], [2.4, 3.6], [0.; 2]],
        );
        return;
    }
    s.block([222, 214, 198], [x, z, l, w], 0., LOW + 0.06);
    ring(s, wall, whole, COURT, [5.6, 6.8]);
    s.room(
        wall,
        whole,
        0.9,
        [0., 7.4],
        [[2.4, 3.6], [2.4, 3.6], [2.4, 3.6], [0.; 2]],
    );
    if !s.near() {
        ring(s, wall, whole, COURT, [0., 5.6]);
        return;
    }
    let marble = [226, 218, 202];
    for (i, out) in WAYS.into_iter().enumerate() {
        let (long, deep) = if i % 2 == 0 { (w, l) } else { (l, w) };
        let n = (long / 3.8).round() as usize;
        let gap = long / n as f32;
        s.placed(Vec2::new(x, z) + out * 0.5 * deep, facing(-out), |s| {
            for k in 0..n {
                let u = gap * (k as f32 + 0.5) - 0.5 * long;
                s.bay(
                    marble,
                    Vec2::new(u, -0.3),
                    2.9,
                    [gap - 0.7, 4.8, 5.7],
                    [0.7, 0.6],
                    false,
                );
                s.post(
                    marble,
                    Vec2::new(u - 0.5 * gap, -0.3),
                    &[(0.26, 0.), (0.24, 2.6), (0.4, 2.95)],
                    s.steps(8, 5, 4),
                );
            }
        });
    }
}

fn minaret(s: &mut Site, wide: f32, hi: f32, c: Colour) {
    let tower = Minaret {
        at: Vec2::new(-28., -32.),
        wide,
        lo: 0.,
        hi,
        wall: c,
        net: if wide > 7. { [178, 146, 104] } else { HONEYED },
        band: if wide > 7. { GYPSUM } else { GLAZE },
    };
    tower.build(s);
    let y = tower.crown();
    let r = 0.27 * wide;
    s.taper(
        GLAZE,
        [tower.at.x, tower.at.y, 2. * r, 2. * r],
        y,
        y + 1.9 * r,
        [0.2, 0.2],
    );
    s.post(
        [206, 168, 74],
        tower.at,
        &[
            (0.12, y + 1.8 * r),
            (0.3, y + 1.8 * r + 0.5),
            (0., y + 1.8 * r + 1.4),
        ],
        6,
    );
}

/// The long white porch of 1637 along the street, up a flight of steps.
fn loggia(s: &mut Site) {
    let x = 33.;
    s.block(FLAGS, [x, -13., 5.4, 34.], 0., 2.);
    s.climb(
        FLAGS,
        Vec3::new(37.4, 0., -13.),
        Vec3::new(35.7, 2., -13.),
        30.,
        0.,
    );
    s.block(LIMEWASH, [x, -13., 5.6, 34.], 6.8, 7.8);
    if !s.near() {
        s.block(LIMEWASH, [x, -13., 5., 34.], 2., 6.8);
        return;
    }
    s.placed(Vec2::new(x + 2.4, -13.), facing(Vec2::X), |s| {
        for k in 0..9 {
            let u = 3.7 * (k as f32 - 4.);
            s.bay(
                [226, 218, 202],
                Vec2::new(u, 0.),
                4.4,
                [3.1, 6., 6.9],
                [0.6, 0.6],
                false,
            );
            s.post(
                GYPSUM,
                Vec2::new(u - 1.85, 0.),
                &[(0.27, 2.), (0.24, 4.1), (0.4, 4.5)],
                s.steps(8, 5, 4),
            );
        }
    });
}
