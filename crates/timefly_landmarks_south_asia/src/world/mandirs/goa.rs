//! Two churches of Old Goa: the Basilica of Bom Jesus, long since bare of its white plaster, and
//! the Sé Cathedral, which lost one of its two towers.
use super::*;

const LATERITE: Colour = [146, 84, 62];
const TRIM: Colour = [104, 94, 92];
const WHITEWASH: Colour = [240, 236, 224];
/// Daylight in a deep window, seen from inside.
const SKY_LIGHT: Colour = [176, 204, 220];
const ROOF: Colour = [158, 82, 58];

/// `+x` runs down the nave from the front, a little south of east.
pub(super) fn bom_jesus(s: &mut Site) {
    s.placed(Vec2::new(55., -21.), 0., basilica);
}

fn basilica(s: &mut Site) {
    let bare = s.phase == Some("bare");
    let c = if bare { LATERITE } else { WHITEWASH };
    front(s, c);
    let (x0, x1) = (-54., -20.);
    let mid = 0.5 * (x0 + x1);
    // The nave is one tall room that a fly can cross from end to end.
    s.block(TRIM, [mid, 0., x1 - x0, 20.4], 0., 0.62);
    let doors = [[3., 5.], [0., 0.], [0., 0.], [0., 0.]];
    s.room(c, [mid, 0., x1 - x0, 20.], 2.2, [0.62, 15.6], doors);
    pitched(s, [mid, 0., x1 - x0 + 0.8, 21.4], [15.6, 21.]);
    for i in 0..4 {
        let x = x0 + 5. + 7. * i as f32;
        for side in [-1., 1.] {
            if bare && (side < 0. || i < 2) {
                // Raking props hold up the walls.
                s.taper(c, [x, side * 11.4, 2., 3.], 0., 12., [2., 0.6]);
            }
            let at = Vec3::new(x + 3.5, 9.4, side * 10.02);
            s.lights(SHADE, at, Vec2::Y * side, [1., 2.], [1.8, 3.4]);
        }
    }
    // Inside, the walls are still white.
    for side in [-1., 1.] {
        s.block(WHITEWASH, [mid, side * 7.7, x1 - x0 - 4.6, 0.2], 0.62, 15.5);
        for i in 0..4 {
            let at = Vec3::new(x0 + 8.5 + 7. * i as f32, 9.4, side * 7.58);
            s.lights(SKY_LIGHT, at, Vec2::NEG_Y * side, [1., 2.], [1.8, 3.4]);
        }
    }
    altar(s, x1 - 2.6);
    // The chancel, a chapel on the north and the low tower at the back.
    s.block(c, [-11., 0., 18., 15.], 0., 16.4);
    pitched(s, [-11., 0., 18.6, 16.], [16.4, 21.]);
    s.block(c, [-15.6, -13., 9.8, 11.6], 0., 10.);
    pitched_across(s, [-15.6, -13., 10.4, 12.2], [10., 12.8]);
    s.block(c, [1.4, 0., 7., 8.4], 0., 19.);
    s.taper(ROOF, [1.4, 0., 7.6, 9.], 19., 22., [1., 1.]);
    professed_house(s, c);
}

/// The front: three storeys of dark stone frames, round windows and a carved gable.
fn front(s: &mut Site, c: Colour) {
    let x = -57.;
    let doors = [[-7., 2.4, 4.4], [0., 3., 6.], [7., 2.4, 4.4]];
    s.placed(Vec2::new(x, 0.), 0.5 * PI, |s| {
        let across = [[-7., 2.4, 4.4], [0., 3., 6.], [7., 2.4, 4.4]];
        debug_assert_eq!(across, doors);
        s.bays(c, [23., 4.], [0., 9.], &across);
    });
    s.block(c, [x, 0., 4., 23.], 9., 18.);
    s.block(c, [x, 0., 3.6, 11.], 18., 22.);
    s.taper(c, [x, 0., 3., 9.], 22., 24., [2.6, 3.]);
    s.block(TRIM, [x, 0., 0.6, 0.6], 24., 26.);
    s.block(TRIM, [x, 0., 0.5, 1.8], 24.9, 25.4);
    for side in [-1., 1.] {
        // Scrolled wings step down from the gable.
        s.taper(c, [x, side * 7.6, 2.6, 4.4], 18., 21.4, [2.4, 1.]);
        s.block(TRIM, [x, side * 10.6, 1.2, 1.2], 18., 20.6);
    }
    let out = x - 2.02;
    for y in [8.4, 13., 17.6] {
        s.block(TRIM, [x, 0., 4.7, 23.6], y, y + 0.7);
    }
    for z in [-11., -3.8, 3.8, 11.] {
        s.block(TRIM, [out, z, 0.5, 1.1], 0.8, 17.6);
    }
    let face = |z: f32, y: f32| Vec3::new(out, y, z);
    for z in [-7.2, 0., 7.2] {
        s.lights(SHADE, face(z, 9.7), Vec2::NEG_X, [1., 2.], [1.7, 2.8]);
        let hub = face(z, 15.4);
        let r = 1.05;
        let n = s.steps(20, 12, 8);
        for (c, r, deep) in [(TRIM, r + 0.35, 0.16), (SHADE, r, 0.22)] {
            let line: Vec<_> = (0..n).map(|k| radial(k, n) * r).collect();
            s.relief(c, hub, Vec2::NEG_X, &line, deep);
        }
    }
    s.block(TRIM, [x - 1.9, 0., 0.3, 4.6], 19.2, 21.4);
}

fn altar(s: &mut Site, x: f32) {
    s.block(GILT, [x, 0., 1.4, 12.], 0.62, 13.);
    s.block(GILT, [x - 0.8, 0., 0.6, 7.], 0.62, 5.);
    for side in [-1., 1.] {
        for z in [2.4, 5.2] {
            let p = Vec2::new(x - 1., side * z);
            s.post(GILT, p, &[(0.35, 0.62), (0.3, 10.)], s.steps(8, 6, 4));
        }
    }
    let p = Vec2::new(x - 1., 0.);
    s.cupola(GILT, p, 5., 1., 2.4);
    s.lights(
        SHADE,
        Vec3::new(x - 0.72, 8., 0.),
        Vec2::NEG_X,
        [1., 2.],
        [2.4, 3.],
    );
}

/// The two-storeyed house of the Jesuits: a court beside the nave, and a long wing that runs out
/// west past the church's front.
fn professed_house(s: &mut Site, c: Colour) {
    let hi = 10.4;
    for at in [
        [-39.4, 15.6, 40., 8.4],
        [-39.4, 42., 40., 15.],
        [-87., 25.8, 55.2, 11.8],
    ] {
        s.block(c, at, 0., hi);
        pitched(s, [at[0], at[1], at[2] + 0.6, at[3] + 0.6], [hi, 13.6]);
    }
    for at in [
        [-53.5, 27.1, 11.8, 14.7],
        [-22.4, 27.1, 6., 14.7],
        [-9.4, 33., 20., 38.6],
        [-108.4, 41., 12.2, 42.4],
    ] {
        s.block(c, at, 0., hi);
        pitched_across(s, [at[0], at[1], at[2] + 0.6, at[3] + 0.6], [hi, 13.5]);
    }
    s.block(TURF, [-36.5, 27.1, 22.2, 14.7], 0., 0.62);
    for y in [2., 7.] {
        for (x, z, out, n) in [
            (-114.52, 41., Vec2::NEG_X, 8.),
            (0.62, 33., Vec2::X, 7.),
            (-39.4, 49.52, Vec2::Y, 7.),
            (-81., 31.72, Vec2::Y, 8.),
            (-87., 19.88, Vec2::NEG_Y, 10.),
        ] {
            s.lights(SHADE, Vec3::new(x, y, z), out, [n, 5.], [1.5, 2.4]);
        }
    }
}

/// A tiled roof with its ridge along `x`.
fn pitched(s: &mut Site, [x, z, l, w]: [f32; 4], [lo, hi]: [f32; 2]) {
    s.gable(ROOF, [x, z, l, w], lo, hi - lo);
}

/// A tiled roof with its ridge along `z`.
fn pitched_across(s: &mut Site, [x, z, l, w]: [f32; 4], [lo, hi]: [f32; 2]) {
    s.placed(Vec2::new(x, z), 0.5 * PI, |s| {
        s.gable(ROOF, [0., 0., w, l], lo, hi - lo);
    });
}

/// `+x` runs out from the cathedral's front, a little north of east.
pub(super) fn cathedral(s: &mut Site) {
    s.placed(Vec2::new(11.5, 0.), 0., great_church);
}

fn great_church(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let c = WHITEWASH;
    if phase == "begun" {
        s.rooms_left(LATERITE, [-3., 0., 70., 34.], [1, 1], 2.4, [0., 7.]);
        for side in [-1., 1.] {
            s.broken(LATERITE, [-3., side * 8., 64., 1.8], 0., 5.);
        }
        return;
    }
    let (x0, x1) = (-32., 26.);
    let mid = 0.5 * (x0 + x1);
    s.block(TRIM, [mid, 0., x1 - x0, 37.], 0., 0.62);
    let doors = [[0., 0.], [4., 7.], [0., 0.], [0., 0.]];
    s.room(c, [mid, 0., x1 - x0, 37.], 2.2, [0.62, 13.], doors);
    for side in [-1., 1.] {
        s.taper(
            ROOF,
            [mid, side * 14., x1 - x0, 9.8],
            13.,
            15.,
            [x1 - x0, 7.],
        );
        for i in 0..6 {
            let x = x0 + 7. + 8.8 * i as f32;
            let p = Vec2::new(x, side * 7.6);
            s.post(c, p, &[(1.2, 0.62), (1.1, 14.6)], s.steps(10, 7, 4));
            let at = Vec3::new(x, 8.2, side * 18.52);
            s.lights(SHADE, at, Vec2::Y * side, [1., 2.], [1.7, 3.6]);
        }
        s.block(c, [mid, side * 8.4, x1 - x0, 1.2], 13., 19.);
    }
    pitched(s, [mid, 0., x1 - x0 + 0.6, 18.6], [19., 24.]);
    for x in [x0 + 0.6, x1 - 0.6] {
        s.block(c, [x, 0., 1.2, 15.6], 12.9, 19.);
    }
    s.block(GILT, [x0 + 3., 0., 1.6, 13.], 0.62, 15.);
    // The front, with its bell tower on the south.
    let x = 28.6;
    s.placed(Vec2::new(x, 0.), 0.5 * PI, |s| {
        let across = [[-6.6, 2.4, 4.6], [0., 3.4, 6.6], [6.6, 2.4, 4.6]];
        s.bays(c, [21., 5.], [0., 10.], &across);
    });
    s.block(c, [x, 0., 5., 21.], 10., 20.);
    s.taper(c, [x, 0., 4., 13.], 20., 26., [3.4, 5.]);
    s.block(TRIM, [x, 0., 0.6, 0.6], 26., 28.6);
    for y in [9.4, 19.4] {
        s.block(TRIM, [x, 0., 5.7, 21.6], y, y + 0.7);
    }
    let face = x + 2.52;
    for z in [-6.6, 0., 6.6] {
        let at = Vec3::new(face, 12., z);
        s.lights(SHADE, at, Vec2::X, [1., 2.], [2., 3.6]);
    }
    let towers: &[f32] = if phase == "towers" { &[1., -1.] } else { &[1.] };
    for side in towers {
        let z = side * 15.4;
        s.block(c, [x, z, 10., 10.], 0., 27.);
        s.taper(ROOF, [x, z, 10.8, 10.8], 27., 30.4, [1.4, 1.4]);
        for y in [9.4, 19.4, 26.4] {
            s.block(TRIM, [x, z, 10.7, 10.7], y, y + 0.7);
        }
        for out in [Vec2::X, Vec2::Y * *side, Vec2::NEG_X] {
            let at = point(Vec2::new(x, z) + out * 5.02, 21.2);
            s.lights(SHADE, at, out, [2., 3.6], [2., 4.2]);
        }
    }
    if phase != "towers" {
        s.block(c, [x, -14., 8., 7.], 0., 9.);
    }
    // The chancel at the back, low chapels along both sides and the outer rooms.
    s.block(c, [-43., 0., 22., 20.], 0., 17.);
    pitched(s, [-43., 0., 22.6, 20.8], [17., 22.]);
    for side in [-1., 1.] {
        s.block(c, [-7., side * 21.4, 48., 5.8], 0., 5.6);
        s.taper(ROOF, [-7., side * 21.4, 48.6, 6.4], 5.6, 6.4, [48., 3.]);
    }
    s.block(c, [-7., 31.4, 20., 14.], 0., 8.);
    pitched(s, [-7., 31.4, 20.6, 14.6], [8., 11.]);
    s.block(c, [-41.2, -22.6, 11., 25.], 0., 8.);
    pitched_across(s, [-41.2, -22.6, 11.6, 25.6], [8., 11.]);
}

impl Site<'_> {
    /// A wall `[wide, deep]` along `x` with square doorways, each its middle, width and height.
    fn bays(&mut self, c: Colour, [wide, deep]: [f32; 2], [lo, hi]: [f32; 2], doors: &[[f32; 3]]) {
        let mut from = -0.5 * wide;
        for &[u, w, h] in doors {
            let to = u - 0.5 * w;
            self.block(c, [0.5 * (from + to), 0., to - from, deep], lo, hi);
            self.block(c, [u, 0., w, deep], lo + h, hi);
            from = u + 0.5 * w;
        }
        let to = 0.5 * wide;
        self.block(c, [0.5 * (from + to), 0., to - from, deep], lo, hi);
    }
}
